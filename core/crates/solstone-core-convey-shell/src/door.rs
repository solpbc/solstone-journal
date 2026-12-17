// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Host-side paired-device door transport.

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Method, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Router};
use rustls::pki_types::{CertificateDer, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    CertificateError, DigitallySignedStruct, DistinguishedName, Error as RustlsError,
    RootCertStore, SignatureScheme,
};
use serde_json::{Map, json};
use socket2::{SockRef, TcpKeepalive};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use solstone_core_convey_http::serve::{mux_builder, serve_connection};
use solstone_core_sol_link::ca::{CaError, IssuedServerCertificate, issue_server_certificate};
use solstone_core_sol_link::committed::{CommittedIdentity, load_committed_identity};
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsRead, read_authorized_clients,
};
use solstone_core_sol_link::pairing::nonces::{
    NonceStore, direct_pairing_window_open, relay_pairing_nonce_open,
};
use solstone_core_sol_link::{
    DeviceDoorAuthorization, DeviceDoorVerifier, spawn_authorization_refresh,
};
use spl_home::{CarrierCounts, DEFAULT_DECODER_BUFFER_BYTES, HomeConfig, MuxLimits, RefusalCounts};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex as AsyncMutex, watch};
use tokio::time::{Sleep, sleep};

use solstone_core_system::direct_door::{
    DirectDoorError, DirectDoorOutcome, DirectDoorPublishResult, peek_direct_door_generation,
    publish_direct_door,
};

use crate::relay_admission::{RelayAdmissionClaim, RelayAdmissionRegistry, RelayNonceIdentity};
use crate::session::{SessionState, classify_session};
use crate::{DoorOutcome, DoorWithheldReason};

// The opt-in desktop build and the listener suite share the same transport.
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
use solstone_core_sol_link::generations::carriers::Registry;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
mod dual;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
mod linked;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
use dual::serve_carrier;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub(crate) use linked::{RekeyContext, migration::route as migration_route};
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
#[cfg_attr(windows, path = "door/installed_windows.rs")]
mod installed;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub use installed::install_managed_link_store;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
mod removal;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub(crate) use removal::RemovalContext;

// Builds without the dual listener retain the uninstalled writer.
#[cfg(not(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
)))]
#[derive(Clone)]
pub(crate) struct RemovalContext;

#[cfg(not(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
)))]
impl RemovalContext {
    pub(crate) async fn remove(
        _: Option<Extension<Self>>,
        journal: &std::path::Path,
        cid: &str,
        _: bool,
        locale: &str,
        _: impl FnOnce(
            &std::path::Path,
            &str,
            &str,
            &[solstone_core_sol_link::ledger::ClientEntry],
        ) -> Option<Response>
        + Send
        + 'static,
    ) -> Result<bool, Response> {
        crate::paired_device::remove_paired_device(journal, cid)
            .map(|outcome| outcome.authorized_removed)
            .map_err(|error| crate::network::unpair_mutation_refusal(error, locale))
    }
}

#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod measure_tests;
#[cfg(any(
    test,
    all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    )
))]
mod preauth;
mod recovery;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
mod selection;
#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod selection_tests;

const MAX_CONCURRENT_STREAMS: usize = 16;
const AUTHORIZATION_REFRESH_INTERVAL: Duration = Duration::from_millis(500);
const PAIRING_REAPER_INTERVAL: Duration = Duration::from_millis(250);
// `HomeStream::poll_shutdown` queues the SPL close frame but does not wait for
// the carrier driver to flush it. Give that local queue one reaper tick to
// drain before closing a one-shot pairing carrier.
const PAIRING_CARRIER_DRAIN_GRACE: Duration = Duration::from_millis(250);
// A peer may pre-open an unrelated logical stream and never send a request.
// Close independently of stream bookkeeping after success, the failure cap,
// or a stale admission. The same bound gives a newly stale carrier time to
// receive the route-level refusal before its transport is retired, while four
// peers still cannot retain every cert-less carrier slot indefinitely.
const PAIRING_CLOSE_DEADLINE: Duration = Duration::from_secs(5);
const MAX_PAIRING_CARRIERS: usize = 4;
const MAX_PAIRING_FAILURES: usize = 3;
// A per-stream refusal resets one stream and deliberately leaves the carrier
// up, so nothing wakes this loop when one happens and the tally is only ever
// read by polling it. ⛔ Reporting at carrier end alone is not enough: the
// carrier that is refusing is still open while the owner is watching uploads
// fail, which is exactly when the record has to already exist.
const REFUSAL_REPORT_INTERVAL: Duration = Duration::from_secs(5);
const CARRIER_PING_CHECK_INTERVAL: Duration = Duration::from_secs(2);
/// `SessionPolicy.deferralLimit` in the Swift client: how long it will tolerate
/// a late PONG before calling the path lost. A PING behind a full send buffer
/// during a bulk upload is legitimately late for most of this window, so a
/// shorter bar here would fire on every large upload.
const CLIENT_DEFERRAL_LIMIT_MS: u64 = 30_000;
// The refusal class a well-behaved peer provokes by holding more concurrent
// streams than a carrier admits. The other three classes mean a misbehaving
// peer or a local accounting failure; they stay in the log rather than on the
// owner's device row, which exists to answer one question.
const STREAM_LIMIT_REASON_CODE: &str = "stream_limit";

/// A stream accepted under direct or exact relay pairing authority.
#[derive(Clone, Debug)]
pub(crate) enum PairingAdmission {
    Direct,
    Relay(RelayNonceIdentity),
}

impl PairingAdmission {
    fn is_live(&self, store: &NonceStore, now: i64) -> bool {
        match self {
            Self::Direct => direct_pairing_window_open(store, now),
            Self::Relay(identity) => relay_pairing_nonce_open(store, identity.nonce_value(), now),
        }
    }
}

pub(super) struct DoorStartOptions {
    pub journal_root: std::path::PathBuf,
    pub port: u16,
    pub network_ipv4: Option<Ipv4Addr>,
    pub handshake_timeout: Duration,
    pub stream_stall_timeout: Duration,
    pub router: Router,
    pub carrier_loop_iterations: Arc<AtomicU64>,
    pub handshake_authorization_read_ticks: Arc<AtomicU64>,
    pub authorization_sender: watch::Sender<DeviceDoorAuthorization>,
    pub relay_admissions: Arc<RelayAdmissionRegistry>,
}

pub(super) struct DoorStart {
    pub outcome: DoorOutcome,
    pub refresh_task: Option<tokio::task::JoinHandle<()>>,
    pub accept_task: Option<tokio::task::JoinHandle<()>>,
    network_carriers: Option<Arc<recovery::Carriers>>,
    pub pairing_reaper_task: Option<tokio::task::JoinHandle<()>>,
    pub pairing_cap_refusals: Option<Arc<AtomicU64>>,
}

impl DoorStart {
    fn abort(&self) {
        if let Some(carriers) = &self.network_carriers {
            carriers.request_stop();
        }
        if let Some(task) = &self.refresh_task {
            task.abort();
        }
        if let Some(task) = &self.accept_task {
            task.abort();
        }
        if let Some(task) = &self.pairing_reaper_task {
            task.abort();
        }
    }

    /// Stop admission and join the listener, workers, and accepted network
    /// carriers before the port or restored identity is used again.
    async fn retire(mut self) {
        self.abort();
        for task in [
            self.accept_task.take(),
            self.refresh_task.take(),
            self.pairing_reaper_task.take(),
        ]
        .into_iter()
        .flatten()
        {
            let _ = task.await;
        }
        if let Some(carriers) = self.network_carriers.take() {
            carriers.stop_and_join().await;
        }
    }
}

type Retirement = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Starts the paired-device door at process boot and again after first-run
/// finalize. Python starts the listener from `/init/finalize`; native used to
/// try only at serve() and then leave a withheld door down for the life of
/// the process.
pub(super) struct DoorLifecycle {
    retiring: AsyncMutex<Option<Retirement>>,
    parts: DoorStartParts,
    running: Mutex<Option<DoorStart>>,
    stopped: AtomicBool,
    recovery_paused: AtomicBool,
    selected_port: AtomicU16,
    loopback_carriers: Arc<recovery::Carriers>,
    target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    rebinding: AsyncMutex<()>,
    local_network_change: AsyncMutex<()>,
}

struct DoorStartParts {
    journal_root: PathBuf,
    port: u16,
    network_ipv4: Option<Ipv4Addr>,
    handshake_timeout: Duration,
    stream_stall_timeout: Duration,
    router: Router,
    carrier_loop_iterations: Arc<AtomicU64>,
    handshake_authorization_read_ticks: Arc<AtomicU64>,
    authorization_sender: watch::Sender<DeviceDoorAuthorization>,
    relay_admissions: Arc<RelayAdmissionRegistry>,
}

impl DoorStartParts {
    fn from_options(options: DoorStartOptions) -> Self {
        Self {
            journal_root: options.journal_root,
            port: options.port,
            network_ipv4: options.network_ipv4,
            handshake_timeout: options.handshake_timeout,
            stream_stall_timeout: options.stream_stall_timeout,
            router: options.router,
            carrier_loop_iterations: options.carrier_loop_iterations,
            handshake_authorization_read_ticks: options.handshake_authorization_read_ticks,
            authorization_sender: options.authorization_sender,
            relay_admissions: options.relay_admissions,
        }
    }

    fn to_options(&self) -> DoorStartOptions {
        DoorStartOptions {
            journal_root: self.journal_root.clone(),
            port: self.port,
            network_ipv4: self.network_ipv4,
            handshake_timeout: self.handshake_timeout,
            stream_stall_timeout: self.stream_stall_timeout,
            router: self.router.clone(),
            carrier_loop_iterations: self.carrier_loop_iterations.clone(),
            handshake_authorization_read_ticks: self.handshake_authorization_read_ticks.clone(),
            authorization_sender: self.authorization_sender.clone(),
            relay_admissions: self.relay_admissions.clone(),
        }
    }
}

impl DoorLifecycle {
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    pub(super) fn reserve_root(
        root: &std::path::Path,
        port: u16,
    ) -> Result<Arc<()>, crate::ConveyServeError> {
        recovery::Carriers::reserve_root(root, port)
    }
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    pub(super) fn adopt(&self, owner: Arc<()>) {
        self.loopback_carriers.adopt(owner);
    }

    pub(super) fn new(options: DoorStartOptions) -> Arc<Self> {
        let target_use = solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(
            &options.journal_root,
        );
        Self::with_target_use(options, target_use)
    }

    pub(super) fn with_target_use(
        mut options: DoorStartOptions,
        target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    ) -> Arc<Self> {
        let selected_port = AtomicU16::new(options.port);
        Arc::new_cyclic(|door| {
            // A route holds a weak reference so the lifecycle never owns itself.
            options.router = options.router.layer(Extension(door.clone()));
            Self {
                retiring: Default::default(),
                parts: DoorStartParts::from_options(options),
                running: Mutex::new(None),
                stopped: AtomicBool::new(false),
                recovery_paused: AtomicBool::new(false),
                selected_port,
                loopback_carriers: Arc::new(recovery::Carriers::new()),
                target_use,
                rebinding: AsyncMutex::new(()),
                local_network_change: AsyncMutex::new(()),
            }
        })
    }

    // Calls are serialized by rebinding. Keep the join itself across
    // cancellation, including the old listener's network workers.
    async fn finish_retiring(&self, next: Option<DoorStart>) {
        let mut pending = self.retiring.lock().await;
        if let Some(wait) = pending.as_mut() {
            wait.await;
            *pending = None;
        }
        if let Some(listener) = next {
            let wait = pending.insert(Box::pin(listener.retire()));
            wait.await;
            *pending = None;
        }
    }

    async fn retire_listener(&self) {
        self.finish_retiring(None).await;
        let previous = self.running.lock().expect("door lifecycle lock").take();
        self.finish_retiring(previous).await;
    }

    async fn finish_rebind_drain(&self) -> bool {
        self.finish_retiring(None).await;
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        if self.loopback_carriers.needs_drain() {
            return !self.is_stopped() && self.loopback_carriers.drain_for_rebind().await;
        }
        true
    }

    pub(crate) fn journal_root(&self) -> &std::path::Path {
        &self.parts.journal_root
    }

    /// `Some(true)` when bound past loopback, `Some(false)` on loopback alone.
    pub(crate) fn listening_on_network(&self) -> Option<bool> {
        self.bound_addr().map(|address| !address.ip().is_loopback())
    }

    pub(crate) fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

    pub(crate) fn bind_failed(&self) -> bool {
        !self.stopped.load(Ordering::Acquire)
            && matches!(self.clone_outcome(), Some(DoorOutcome::BindFailed { .. }))
    }

    pub(crate) async fn lock_local_network_change(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.local_network_change.lock().await
    }

    pub(crate) fn try_lock_local_network_change(
        &self,
    ) -> Result<tokio::sync::MutexGuard<'_, ()>, tokio::sync::TryLockError> {
        self.local_network_change.try_lock()
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub(crate) fn set_recovery_paused_for_test(&self, paused: bool) {
        self.recovery_paused.store(paused, Ordering::Release);
    }

    /// Close the running listener and start it again, so a changed
    /// local-network choice takes effect now. Carriers from the network close
    /// with the old listener; loopback carriers (this computer, the relay
    /// bridge) carry on.
    pub(crate) async fn rebind(&self) -> bool {
        let _rebinding = self.rebinding.lock().await;
        if self.stopped.load(Ordering::Acquire) || self.recovery_paused.load(Ordering::Acquire) {
            return false;
        }
        let Ok(_target_use) = self.target_use.begin() else {
            return false;
        };
        self.retire_listener().await;
        self.parts.relay_admissions.clear_door_port();
        if !self.finish_rebind_drain().await {
            return false;
        }
        let started =
            start_with_carriers(self.parts.to_options(), Arc::clone(&self.loopback_carriers)).await;
        let ok = self.install_started(started).await;
        match self.clone_outcome() {
            Some(DoorOutcome::Bound(address)) => {
                eprintln!("convey: paired-device door listening on {address}");
            }
            Some(DoorOutcome::BindFailed { port, source }) => {
                eprintln!("convey: paired-device door could NOT bind port {port}: {source}");
            }
            Some(DoorOutcome::Withheld(_)) | None => {}
        }
        match self.publish_record() {
            Ok(DirectDoorPublishResult::Published) => {}
            Ok(DirectDoorPublishResult::RejectedStale) => {
                eprintln!(
                    "convey: direct-door record not republished after rebind: stale generation"
                );
            }
            Err(error) => {
                eprintln!("convey: failed to republish direct-door record after rebind: {error}");
            }
        }
        ok
    }

    pub(super) async fn ensure_started(&self) -> bool {
        let _rebinding = self.rebinding.lock().await;
        if self.stopped.load(Ordering::Acquire) || self.recovery_paused.load(Ordering::Acquire) {
            return false;
        }
        let Ok(_target_use) = self.target_use.begin() else {
            return false;
        };
        if self.is_bound() {
            return !self.stopped.load(Ordering::Acquire);
        }
        if !self.finish_rebind_drain().await {
            return false;
        }
        let started =
            start_with_carriers(self.parts.to_options(), Arc::clone(&self.loopback_carriers)).await;
        self.install_started(started).await
    }

    async fn install_started(&self, started: DoorStart) -> bool {
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        if matches!(started.outcome, DoorOutcome::Withheld(_)) && self.loopback_carriers.managed() {
            // Existing loopback peers may span a successful rebind only.
            // Close their proof view and drain before retrying with a fresh one.
            self.loopback_carriers.request_stop();
            if !self.is_stopped() {
                self.loopback_carriers.drain_for_rebind().await;
            }
        }
        let (ok, retired) = {
            let mut running = self.running.lock().expect("door lifecycle lock");
            if self.stopped.load(Ordering::Acquire) || self.recovery_paused.load(Ordering::Acquire)
            {
                self.loopback_carriers.request_stop();
                self.parts.relay_admissions.clear_door_port();
                (false, Some(started))
            } else if running
                .as_ref()
                .is_some_and(|current| matches!(&current.outcome, DoorOutcome::Bound(_)))
            {
                (true, Some(started))
            } else {
                let ok = matches!(started.outcome, DoorOutcome::Bound(_));
                if ok || running.is_none() {
                    if let DoorOutcome::Bound(address) = &started.outcome {
                        self.selected_port.store(address.port(), Ordering::Release);
                        self.parts.relay_admissions.set_door_port(address.port());
                    } else {
                        self.parts.relay_admissions.clear_door_port();
                    }
                    (ok, running.replace(started))
                } else {
                    (false, Some(started))
                }
            }
        };
        self.finish_retiring(retired).await;
        ok
    }

    pub(super) fn is_bound(&self) -> bool {
        self.bound_addr().is_some()
    }

    pub(super) fn bound_addr(&self) -> Option<SocketAddr> {
        if self.stopped.load(Ordering::Acquire) {
            return None;
        }
        let running = self.running.lock().expect("door lifecycle lock");
        match running.as_ref().map(|current| &current.outcome) {
            Some(DoorOutcome::Bound(address)) => Some(*address),
            _ => None,
        }
    }

    /// Publish the running door's outcome to `health/direct-door.json` at the record's
    /// current generation. Boot publishes from `run_convey`; a door that opens later, after
    /// first-run finalize, has to publish itself or the record keeps reading withheld while
    /// the listener is live.
    pub(super) fn publish_record(&self) -> Result<DirectDoorPublishResult, DirectDoorError> {
        let outcome = match self.clone_outcome() {
            Some(DoorOutcome::Bound(address)) => DirectDoorOutcome::Bound {
                port: address.port(),
            },
            Some(DoorOutcome::BindFailed { port, .. }) => DirectDoorOutcome::BindFailed { port },
            Some(DoorOutcome::Withheld(_)) | None => DirectDoorOutcome::Withheld {
                port: self.parts.port,
            },
        };
        let generation = peek_direct_door_generation(&self.parts.journal_root)?;
        publish_direct_door(&self.parts.journal_root, generation, outcome)
    }

    pub(super) fn clone_outcome(&self) -> Option<DoorOutcome> {
        let running = self.running.lock().expect("door lifecycle lock");
        running
            .as_ref()
            .map(|current| clone_outcome(&current.outcome))
    }

    pub(super) fn pairing_cap_refusals(&self) -> u64 {
        let running = self.running.lock().expect("door lifecycle lock");
        running
            .as_ref()
            .and_then(|current| current.pairing_cap_refusals.as_ref())
            .map_or(0, |counter| counter.load(Ordering::Acquire))
    }

    pub(super) async fn stop_authorization_refresh(&self) {
        let task = {
            let mut running = self.running.lock().expect("door lifecycle lock");
            running
                .as_mut()
                .and_then(|current| current.refresh_task.take())
        };
        let Some(task) = task else {
            return;
        };
        task.abort();
        match task.await {
            Ok(()) | Err(_) => {}
        }
    }

    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    pub(super) async fn stop_pairing_reaper(&self) {
        self.loopback_carriers.stop_pairing_reaper().await;
    }
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    pub(super) async fn stop_pairing_reaper(&self) {
        let task = {
            let mut running = self.running.lock().expect("door lifecycle lock");
            running
                .as_mut()
                .and_then(|current| current.pairing_reaper_task.take())
        };
        let Some(task) = task else {
            return;
        };
        task.abort();
        match task.await {
            Ok(()) | Err(_) => {}
        }
    }

    pub(super) fn shutdown(&self) {
        let running = self.running.lock().expect("door lifecycle lock");
        if self.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        self.loopback_carriers.request_stop();
        if let Some(current) = running.as_ref() {
            current.abort();
        }
        self.parts.relay_admissions.clear_door_port();
    }
}

fn clone_outcome(outcome: &DoorOutcome) -> DoorOutcome {
    match outcome {
        DoorOutcome::Bound(address) => DoorOutcome::Bound(*address),
        DoorOutcome::Withheld(reason) => DoorOutcome::Withheld(reason.clone()),
        DoorOutcome::BindFailed { port, source } => DoorOutcome::BindFailed {
            port: *port,
            source: std::io::Error::new(source.kind(), format!("{source}")),
        },
    }
}

/// After a successful `/init/finalize` or `action=finalize`, start the door that boot withheld.
pub(super) async fn open_after_finalize(
    axum::extract::State(door): axum::extract::State<Arc<DoorLifecycle>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let (is_finalize, request) = if method == Method::POST && path == "/init/finalize" {
        (true, request)
    } else if method == Method::POST && path == "/init/api/action" {
        let (parts, body) = request.into_parts();
        match axum::body::to_bytes(body, 64 * 1024).await {
            Ok(bytes) => {
                let is_finalize = serde_json::from_slice::<serde_json::Value>(&bytes)
                    .ok()
                    .and_then(|v| {
                        v.get("action")
                            .and_then(serde_json::Value::as_str)
                            .map(|a| a == "finalize")
                    })
                    .unwrap_or(false);
                let restored = Request::from_parts(parts, Body::from(bytes));
                (is_finalize, restored)
            }
            Err(_) => {
                let restored = Request::from_parts(parts, Body::empty());
                (false, restored)
            }
        }
    } else {
        (false, request)
    };
    let response = next.run(request).await;
    if !is_finalize || !response.status().is_success() {
        return response;
    }
    if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
        door.journal_root(),
    ) {
        return response;
    }
    if door.ensure_started().await {
        if let Some(address) = door.bound_addr() {
            eprintln!("convey: paired-device door listening on {address}");
        }
        // The record is the operator's signal that linked devices can reach this journal;
        // a door that opened here must not leave boot's withheld record behind.
        match door.publish_record() {
            Ok(DirectDoorPublishResult::Published) => {}
            Ok(DirectDoorPublishResult::RejectedStale) => {
                eprintln!(
                    "convey: direct-door record not republished after finalize: stale generation"
                );
            }
            Err(error) => {
                eprintln!("convey: failed to republish direct-door record after finalize: {error}");
            }
        }
        return response;
    }
    solstone_core_convey_http::envelope::error_envelope(
        "convey_operation_failed",
        "Setup was saved, but secure network access did not start.",
        "the paired-device door did not start",
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

trait PairingDelay: Send + Sync {
    fn delay(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

struct TokioPairingDelay;

impl PairingDelay for TokioPairingDelay {
    fn delay(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(sleep(duration))
    }
}

struct PairingCarrierState {
    pair_lock: AsyncMutex<()>,
    in_flight: AtomicUsize,
    active_streams: AtomicUsize,
    failures: AtomicUsize,
    successful_response_pending: AtomicBool,
    dispatch_sealed: AtomicBool,
    close_deadline_armed: AtomicBool,
    close_after_response: AtomicBool,
    close_sender: watch::Sender<bool>,
    delay: Arc<dyn PairingDelay>,
}

impl PairingCarrierState {
    fn new(delay: Arc<dyn PairingDelay>) -> (Arc<Self>, watch::Receiver<bool>) {
        let (close_sender, close_receiver) = watch::channel(false);
        (
            Arc::new(Self {
                pair_lock: AsyncMutex::new(()),
                in_flight: AtomicUsize::new(0),
                active_streams: AtomicUsize::new(0),
                failures: AtomicUsize::new(0),
                successful_response_pending: AtomicBool::new(false),
                dispatch_sealed: AtomicBool::new(false),
                close_deadline_armed: AtomicBool::new(false),
                close_after_response: AtomicBool::new(false),
                close_sender,
                delay,
            }),
            close_receiver,
        )
    }

    fn close(&self) {
        let _ = self.close_sender.send(true);
    }

    fn arm_close_deadline(self: &Arc<Self>) {
        if !self.close_deadline_armed.swap(true, Ordering::AcqRel) {
            let deadline_state = Arc::clone(self);
            tokio::spawn(async move {
                deadline_state.delay.delay(PAIRING_CLOSE_DEADLINE).await;
                deadline_state.close();
            });
        }
    }

    async fn dispatch_pair<F>(self: &Arc<Self>, dispatch: F) -> Response
    where
        F: Future<Output = Response>,
    {
        // Count from queue admission, not lock acquisition: the reaper must
        // preserve a request waiting behind another ceremony.
        self.in_flight.fetch_add(1, Ordering::AcqRel);
        let _in_flight = InFlightPair(&self.in_flight);
        let _lock = self.pair_lock.lock().await;
        if self.dispatch_sealed.load(Ordering::Acquire) {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        }
        let response = dispatch.await;
        record_pair_dispatch(self, response.status()).await;
        response
    }
}

struct PairingCarrierRegistry {
    active: AtomicUsize,
    refusals: Arc<AtomicU64>,
    next_id: AtomicU64,
    carriers: Mutex<std::collections::HashMap<u64, PairingCarrier>>,
    delay: Arc<dyn PairingDelay>,
}

struct PairingCarrier {
    state: std::sync::Weak<PairingCarrierState>,
    admission: PairingAdmission,
}

impl PairingCarrierRegistry {
    fn new(delay: Arc<dyn PairingDelay>) -> Self {
        Self {
            active: AtomicUsize::new(0),
            refusals: Arc::new(AtomicU64::new(0)),
            next_id: AtomicU64::new(0),
            carriers: Mutex::new(std::collections::HashMap::new()),
            delay,
        }
    }

    fn admit(
        &self,
        admission: PairingAdmission,
    ) -> Option<(u64, Arc<PairingCarrierState>, watch::Receiver<bool>)> {
        if self
            .active
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active < MAX_PAIRING_CARRIERS).then_some(active + 1)
            })
            .is_err()
        {
            return None;
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (state, receiver) = PairingCarrierState::new(self.delay.clone());
        self.carriers
            .lock()
            .expect("pairing carrier registry lock")
            .insert(
                id,
                PairingCarrier {
                    state: Arc::downgrade(&state),
                    admission,
                },
            );
        Some((id, state, receiver))
    }

    fn release(&self, id: u64) {
        self.carriers
            .lock()
            .expect("pairing carrier registry lock")
            .remove(&id);
        self.active.fetch_sub(1, Ordering::AcqRel);
    }

    fn cap_refusals(&self) -> Arc<AtomicU64> {
        self.refusals.clone()
    }

    fn reap_closed_windows(&self, journal_root: &std::path::Path, now: i64) {
        let store = NonceStore::new(journal_root);
        let mut carriers = self.carriers.lock().expect("pairing carrier registry lock");
        carriers.retain(|_, entry| {
            let Some(carrier) = entry.state.upgrade() else {
                return false;
            };
            if !entry.admission.is_live(&store, now)
                && carrier.in_flight.load(Ordering::Acquire) == 0
                && !carrier.successful_response_pending.load(Ordering::Acquire)
            {
                carrier.arm_close_deadline();
            }
            true
        });
    }
}

/// Identity observed from the accepted leaf. Keeping this as a struct leaves one
/// per-connection refusal-classification state without parallel state.
#[derive(Clone, Debug)]
struct AcceptedIdentity {
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    digest: [u8; 32],
    cid: LinkedDeviceCid,
    leaf_spki: Vec<u8>,
}

type IdentityCell = Arc<Mutex<Option<AcceptedIdentity>>>;

/// `DeviceDoorVerifier` plus accept-local successful client identity capture.
struct DoorIdentityVerifier {
    inner: Arc<DeviceDoorVerifier>,
    identity: IdentityCell,
    certless_pairing_admitted: bool,
}

impl std::fmt::Debug for DoorIdentityVerifier {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DoorIdentityVerifier")
            .finish_non_exhaustive()
    }
}

impl DoorIdentityVerifier {
    fn new(
        inner: Arc<DeviceDoorVerifier>,
        identity: IdentityCell,
        certless_pairing_admitted: bool,
    ) -> Self {
        Self {
            inner,
            identity,
            certless_pairing_admitted,
        }
    }
}

impl ClientCertVerifier for DoorIdentityVerifier {
    fn offer_client_auth(&self) -> bool {
        true
    }
    fn client_auth_mandatory(&self) -> bool {
        !self.certless_pairing_admitted
    }
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.inner.root_hint_subjects()
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, RustlsError> {
        self.inner
            .verify_client_cert(end_entity, intermediates, now)?;
        let cid = LinkedDeviceCid::try_from(
            format!("sha256:{}", spl_core::ca::sha256_hex(end_entity.as_ref())).as_str(),
        )
        .map_err(|_| {
            RustlsError::InvalidCertificate(CertificateError::ApplicationVerificationFailure)
        })?;
        let leaf_spki = solstone_core_sol_link::ca::leaf_spki_from_der(end_entity.as_ref()).ok_or(
            RustlsError::InvalidCertificate(CertificateError::ApplicationVerificationFailure),
        )?;
        let mut identity = self.identity.lock().map_err(|_| {
            RustlsError::InvalidCertificate(CertificateError::ApplicationVerificationFailure)
        })?;
        match identity.as_ref() {
            Some(existing) if existing.cid != cid => Err(RustlsError::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            )),
            Some(_) => Ok(ClientCertVerified::assertion()),
            None => {
                *identity = Some(AcceptedIdentity {
                    cid,
                    leaf_spki,
                    #[cfg(all(
                        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                        any(target_os = "linux", target_os = "macos", windows)
                    ))]
                    digest: spl_core::ca::sha256(end_entity.as_ref()),
                });
                Ok(ClientCertVerified::assertion())
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, RustlsError> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, RustlsError> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
    fn requires_raw_public_keys(&self) -> bool {
        self.inner.requires_raw_public_keys()
    }
}

async fn start_with_carriers(
    options: DoorStartOptions,
    loopback_carriers: Arc<recovery::Carriers>,
) -> DoorStart {
    let withheld = match classify_session(&options.journal_root) {
        SessionState::Established => None,
        SessionState::Unestablished => Some(DoorWithheldReason::Unestablished),
        SessionState::Corrupt { .. } => Some(DoorWithheldReason::Corrupt),
    };
    if let Some(reason) = withheld {
        return DoorStart {
            outcome: DoorOutcome::Withheld(reason),
            refresh_task: None,
            accept_task: None,
            network_carriers: None,
            pairing_reaper_task: None,
            pairing_cap_refusals: None,
        };
    }
    let identity = match load_committed_identity(&options.journal_root) {
        Ok(identity) => identity,
        Err(error) => {
            log::warn!("paired-device door withheld: committed identity unavailable: {error}");
            return DoorStart {
                outcome: DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable),
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let proofs = {
        if loopback_carriers.managed() {
            let home = options.journal_root.clone();
            let jid = identity.instance_id().to_owned();
            let population = loopback_carriers.clone();
            if !matches!(
                tokio::task::spawn_blocking(move || population.reopen(&home, &jid)).await,
                Ok(Ok(()))
            ) {
                log::error!("paired-device door withheld: installed journal unavailable");
                return DoorStart {
                    outcome: DoorOutcome::Withheld(DoorWithheldReason::JournalUnavailable),
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                };
            }
        }
        loopback_carriers.proofs()
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let transport = if proofs.as_ref().is_some_and(|service| {
        !solstone_core_journal_io::JournalRoot::open(&options.journal_root)
            .is_ok_and(|root| service.matches(&root, identity.instance_id()))
    }) {
        None
    } else {
        loopback_carriers.transport_for(identity.instance_id())
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let Some(transport) = transport else {
        log::error!("paired-device door withheld: transport initialization failed");
        return DoorStart {
            outcome: DoorOutcome::Withheld(DoorWithheldReason::JournalUnavailable),
            refresh_task: None,
            accept_task: None,
            network_carriers: None,
            pairing_cap_refusals: None,
            pairing_reaper_task: None,
        };
    };
    // On Windows the door listens on this computer alone until the owner opens it
    // to the network; listening wider is what raises the firewall prompt.
    let bind_ip = if crate::local_network::resolve_for_door(&options.journal_root).open {
        options.network_ipv4.unwrap_or(Ipv4Addr::UNSPECIFIED)
    } else {
        Ipv4Addr::LOCALHOST
    };
    // Deliberately no SO_REUSEPORT: the Rust door exclusively owns this port.
    // Sharing it would split the owner's live device connections.
    let listener = match TcpListener::bind(SocketAddr::from((bind_ip, options.port))).await {
        Ok(listener) => listener,
        Err(source) => {
            log::error!(
                "paired-device door could not bind port {}: {source}",
                options.port
            );
            return DoorStart {
                outcome: DoorOutcome::BindFailed {
                    port: options.port,
                    source,
                },
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    let bound = match listener.local_addr() {
        Ok(address) => address,
        Err(source) => {
            log::error!(
                "paired-device door could not inspect bound port {}: {source}",
                options.port
            );
            return DoorStart {
                outcome: DoorOutcome::BindFailed {
                    port: options.port,
                    source,
                },
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    // An app binds its LAN door to one selected interface, rather than every
    // interface. Retain the same authenticated door on loopback for the relay
    // and its exact-socket pairing admissions. Desktop wildcard and loopback
    // listeners already cover that address.
    let loopback_listener = if bind_ip != Ipv4Addr::UNSPECIFIED && bind_ip != Ipv4Addr::LOCALHOST {
        match TcpListener::bind((Ipv4Addr::LOCALHOST, bound.port())).await {
            Ok(listener) => Some(listener),
            Err(source) => {
                return DoorStart {
                    outcome: DoorOutcome::BindFailed {
                        port: bound.port(),
                        source,
                    },
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                };
            }
        }
    } else {
        None
    };
    let label = match solstone_core_sol_link::mark::mark_words_from_jid(identity.instance_id()) {
        Ok(label) => label,
        Err(error) => {
            log::error!("paired-device door could not derive mark words: {error}");
            return DoorStart {
                outcome: DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable),
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    let issued = match issue_server_certificate(identity.ca(), &label, unix_seconds()) {
        Ok(issued) => issued,
        Err(error) => {
            log::error!("paired-device door could not mint server certificate: {error}");
            return DoorStart {
                outcome: DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable),
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    // `spl_transport::tls::mtls_config` pins the CA fingerprint and checks the
    // server leaf's validity dates and server-auth usage. Admission renews the
    // leaf before its 30-day validity window ends.
    let mut roots = RootCertStore::empty();
    if roots
        .add(CertificateDer::from(identity.certificate_der().to_vec()))
        .is_err()
    {
        return DoorStart {
            outcome: DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable),
            refresh_task: None,
            accept_task: None,
            network_carriers: None,
            pairing_reaper_task: None,
            pairing_cap_refusals: None,
        };
    }
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier = match rustls::server::WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots),
        provider,
    )
    .build()
    {
        Ok(verifier) => verifier,
        Err(error) => {
            log::error!("paired-device door could not build client verifier: {error}");
            return DoorStart {
                outcome: DoorOutcome::Withheld(DoorWithheldReason::CommittedIdentityUnavailable),
                refresh_task: None,
                accept_task: None,
                network_carriers: None,
                pairing_reaper_task: None,
                pairing_cap_refusals: None,
            };
        }
    };
    // [check] This refresh adopts the sender supplied to bind_with_authorization
    // for carrier-loop revocation observation. The gate resolves its ledger
    // directly; serve() callers use the plain router and a disposable channel.
    let authorized_clients_path = AuthorizationLedger::new(&options.journal_root)
        .authorized_clients_path()
        .to_path_buf();
    let authorization = options.authorization_sender.subscribe();
    let refresh_task = spawn_authorization_refresh(
        AuthorizationLedger::new(&options.journal_root),
        options.authorization_sender,
        AUTHORIZATION_REFRESH_INTERVAL,
    );
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    let (pairing_registry, pairing_reaper_task) = {
        let registry = Arc::new(PairingCarrierRegistry::new(Arc::new(TokioPairingDelay)));
        let task = tokio::spawn(pairing_reaper(
            options.journal_root.clone(),
            registry.clone(),
        ));
        (registry, Some(task))
    };
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let (pairing_registry, pairing_reaper_task) =
        (loopback_carriers.pairing(&options.journal_root), None);
    let config = Arc::new(DoorConnectionConfig {
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        dual: dual::Config {
            #[cfg(test)]
            hold_presence: Default::default(),
            population: Arc::downgrade(&loopback_carriers),
            proofs,
            #[cfg(test)]
            buffered: Default::default(),
            #[cfg(test)]
            reporting: Default::default(),
            #[cfg(test)]
            closed: watch::channel(None).0,
            target: solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(
                &options.journal_root,
            ),
            live: loopback_carriers.live(),
            transport,
        },
        server_identity: Arc::new(Mutex::new(ServerIdentity { identity, issued })),
        verifier,
        authorization,
        handshake_timeout: options.handshake_timeout,
        journal_root: options.journal_root,
        authorized_clients_path,
        carrier_loop_iterations: options.carrier_loop_iterations,
        handshake_authorization_read_ticks: options.handshake_authorization_read_ticks,
        pairing_registry: pairing_registry.clone(),
        relay_admissions: options.relay_admissions,
    });
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    {
        *loopback_carriers.connection.lock().unwrap() = Arc::downgrade(&config);
    }
    let network_carriers = Arc::new(recovery::Carriers::new());
    let accept_task = tokio::spawn(accept_loop(
        listener,
        loopback_listener,
        options.router,
        config,
        options.stream_stall_timeout,
        loopback_carriers,
        Arc::clone(&network_carriers),
    ));
    DoorStart {
        outcome: DoorOutcome::Bound(bound),
        refresh_task: Some(refresh_task),
        accept_task: Some(accept_task),
        network_carriers: Some(network_carriers),
        pairing_reaper_task,
        pairing_cap_refusals: Some(pairing_registry.cap_refusals()),
    }
}

struct DoorConnectionConfig {
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    dual: dual::Config,
    server_identity: Arc<Mutex<ServerIdentity>>,
    verifier: Arc<dyn ClientCertVerifier>,
    authorization: watch::Receiver<DeviceDoorAuthorization>,
    handshake_timeout: Duration,
    journal_root: PathBuf,
    authorized_clients_path: PathBuf,
    carrier_loop_iterations: Arc<AtomicU64>,
    handshake_authorization_read_ticks: Arc<AtomicU64>,
    pairing_registry: Arc<PairingCarrierRegistry>,
    relay_admissions: Arc<RelayAdmissionRegistry>,
}

struct ServerIdentity {
    identity: CommittedIdentity,
    issued: IssuedServerCertificate,
}

impl ServerIdentity {
    fn for_admission(
        &mut self,
        now: i64,
    ) -> Result<
        (
            Vec<CertificateDer<'static>>,
            rustls::pki_types::PrivateKeyDer<'static>,
        ),
        CaError,
    > {
        if self.issued.needs_renewal(now) {
            let label =
                solstone_core_sol_link::mark::mark_words_from_jid(self.identity.instance_id())
                    .map_err(|_| {
                        CaError::InvalidCa("could not derive mark words from identity instance id")
                    })?;
            self.issued = issue_server_certificate(self.identity.ca(), &label, now)?;
        }
        Ok((
            vec![
                self.issued.certificate_der(),
                CertificateDer::from(self.identity.certificate_der().to_vec()),
            ],
            self.issued.private_key(),
        ))
    }
}

#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
async fn server_identity_for_admission(
    identity: Arc<Mutex<ServerIdentity>>,
    now: i64,
) -> Result<
    (
        Vec<CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    ),
    String,
> {
    tokio::task::spawn_blocking(move || {
        identity
            .lock()
            .map_err(|_| "server certificate lock poisoned".to_owned())?
            .for_admission(now)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("server certificate task failed: {error}"))?
}

/// Counts every byte read from the carrier's socket, so a close can say
/// whether the peer sent anything after the handshake.
#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
struct CountingIo<S> {
    inner: S,
    read: Arc<AtomicU64>,
}

#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
impl<S> CountingIo<S> {
    fn new(inner: S) -> Self {
        Self {
            inner,
            read: Arc::new(AtomicU64::new(0)),
        }
    }

    fn counter(&self) -> Arc<AtomicU64> {
        self.read.clone()
    }
}

#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
impl<S: AsyncRead + Unpin> AsyncRead for CountingIo<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let before = buffer.filled().len();
        let result = Pin::new(&mut self.inner).poll_read(context, buffer);
        if matches!(result, Poll::Ready(Ok(()))) {
            let read = buffer.filled().len().saturating_sub(before);
            self.read
                .fetch_add(u64::try_from(read).unwrap_or(u64::MAX), Ordering::AcqRel);
        }
        result
    }
}

#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
impl<S: AsyncWrite + Unpin> AsyncWrite for CountingIo<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(context, bytes)
    }
    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffers: &[std::io::IoSlice<'_>],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write_vectored(context, buffers)
    }
    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }
    fn poll_flush(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(context)
    }
    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(context)
    }
}

/// When one carrier's handshake started and finished, and where its read
/// counter stood at that moment.
#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
struct CarrierMeasure {
    handshake_started: std::time::Instant,
    established: std::time::Instant,
    established_wall: jiff::Timestamp,
    counter: Arc<AtomicU64>,
    snapshot: u64,
    streams: u64,
}

#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
impl CarrierMeasure {
    /// One peer-opened stream was accepted on this carrier.
    fn note_stream(&mut self) {
        self.streams = self.streams.saturating_add(1);
    }

    /// What the close line adds for this carrier, as of `now`.
    fn close_context(&self, peer: &str, now: std::time::Instant) -> CarrierCloseContext {
        let millis = |duration: Duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        CarrierCloseContext {
            peer: peer.to_owned(),
            established_at: solstone_core_time::utc_z(
                self.established_wall,
                solstone_core_time::Precision::Millis,
            ),
            handshake_ms: millis(
                self.established
                    .saturating_duration_since(self.handshake_started),
            ),
            age_ms: millis(now.saturating_duration_since(self.established)),
            streams: self.streams,
            bytes_in_after_handshake: self
                .counter
                .load(Ordering::Acquire)
                .saturating_sub(self.snapshot),
        }
    }
}

/// `HomeConnection::accept`, plus the measurements a carrier's close line
/// reports.
///
/// The byte snapshot is taken after the handshake and **before** the carrier
/// driver is spawned, so nothing the driver reads can land before it. The
/// driver is spawned at once, exactly as `HomeConnection::accept` does, so
/// every later step (including a pairing-cap refusal's `close()`) runs in the
/// same order as before.
#[cfg(any(
    test,
    not(all(
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ))
))]
async fn accept_measured<S>(
    io: CountingIo<S>,
    config: HomeConfig,
) -> Result<(spl_home::HomeConnection, CarrierMeasure), spl_home::HomeError>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let counter = io.counter();
    let handshake_started = std::time::Instant::now();
    let (connection, driver) = spl_home::HomeConnection::accept_with_driver(io, config).await?;
    let snapshot = counter.load(Ordering::Acquire);
    let established = std::time::Instant::now();
    let established_wall = jiff::Timestamp::now();
    tokio::spawn(driver);
    Ok((
        connection,
        CarrierMeasure {
            handshake_started,
            established,
            established_wall,
            counter,
            snapshot,
            streams: 0,
        },
    ))
}

async fn pairing_reaper(journal_root: PathBuf, registry: Arc<PairingCarrierRegistry>) {
    #[cfg(feature = "glow-dev")]
    let mut next_cleanup = std::time::Instant::now();
    loop {
        sleep(PAIRING_REAPER_INTERVAL).await;
        #[cfg(feature = "glow-dev")]
        if std::time::Instant::now() >= next_cleanup {
            next_cleanup = std::time::Instant::now() + Duration::from_secs(60);
            let root = journal_root.clone();
            let _ = tokio::task::spawn_blocking(move || {
                if solstone_core_ingest::reap_staging(&root).is_err() {
                    log::warn!("glow staging cleanup deferred");
                }
            })
            .await;
        }
        registry.reap_closed_windows(&journal_root, unix_seconds());
    }
}

struct InFlightPair<'a>(&'a AtomicUsize);

impl Drop for InFlightPair<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

async fn constrain_pair_dispatch(
    State(state): State<Arc<PairingCarrierState>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if !crate::authorization_gate::PAIR_PATHS.contains(&request.uri().path())
        || request.method() != Method::POST
    {
        return next.run(request).await;
    }
    state
        .dispatch_pair(async move {
            // The pairing mutex may have queued us across driver exit.
            if request
                .extensions()
                .get::<solstone_core_sol_link::generations::carriers::Work>()
                .is_some_and(|w| !w.live())
            {
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
            next.run(request).await
        })
        .await
}

async fn record_pair_dispatch(state: &Arc<PairingCarrierState>, status: StatusCode) {
    if status.is_success() {
        state.failures.store(0, Ordering::Release);
        // Consuming the nonce makes this carrier look stale to the reaper before
        // the mux and TLS drivers have finished delivering the successful
        // response. Preserve it until the stream writer finishes, then close
        // this one-shot carrier so it cannot retain a pairing slot.
        state
            .successful_response_pending
            .store(true, Ordering::Release);
        state.close_after_response.store(true, Ordering::Release);
        state.arm_close_deadline();
        return;
    }
    let failures = state.failures.fetch_add(1, Ordering::AcqRel) + 1;
    if failures >= MAX_PAIRING_FAILURES {
        // Seal while holding the dispatch lock. A queued fourth request checks
        // this state after acquiring that same lock, so it cannot start a new
        // ceremony while the carrier drains or a sibling stream remains open.
        state.dispatch_sealed.store(true, Ordering::Release);
        state.close_after_response.store(true, Ordering::Release);
        state.arm_close_deadline();
        return;
    }
    if status == StatusCode::GONE {
        state.delay.delay(Duration::from_secs(1)).await;
    }
}

async fn accept_loop(
    listener: TcpListener,
    loopback_listener: Option<TcpListener>,
    router: Router,
    config: Arc<DoorConnectionConfig>,
    stream_stall_timeout: Duration,
    loopback_carriers: Arc<recovery::Carriers>,
    network_carriers: Arc<recovery::Carriers>,
) {
    // Network carriers retire with this listener. Loopback carriers survive an
    // ordinary rebind, and are joined separately for recovery or owner Stop.
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            accepted = async {
                match &loopback_listener {
                    Some(listener) => listener.accept().await,
                    None => std::future::pending().await,
                }
            } => accepted,
        };
        let Ok((stream, peer)) = accepted else {
            continue;
        };
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        {
            let accepted = tokio::time::Instant::now();
            // Consume the one-shot claim before waiting. A rejected socket
            // must not leave its address available to a replacement peer.
            let claim = config.relay_admissions.take(peer);
            let Some(attempt) = preauth::reserve(peer, accepted, config.handshake_timeout) else {
                continue;
            };
            let router = router.clone();
            let config = config.clone();
            let population = if peer.ip().is_loopback() {
                &loopback_carriers
            } else {
                &network_carriers
            };
            population.spawn(move |scope| {
                Box::pin(async move {
                    let Some(slot) = attempt.enter().await else {
                        return;
                    };
                    dual::configure_socket(&stream);
                    serve_carrier(
                        stream,
                        Some(peer),
                        router,
                        config,
                        stream_stall_timeout,
                        (slot, claim),
                        scope,
                    )
                    .await
                })
            });
        }
        #[cfg(not(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        )))]
        {
            let router = router.clone();
            let config = config.clone();
            let carrier = async move {
                serve_carrier(stream, Some(peer), router, config, stream_stall_timeout).await
            };
            if peer.ip().is_loopback() {
                loopback_carriers.spawn(carrier);
            } else {
                network_carriers.spawn(carrier);
            }
        }
    }
}

/// Names the dialing peer in carrier warnings, which land only in the owner's
/// own journal log. A relay-bridged carrier's socket peer is the local bridge,
/// not the device, so it is named `via-relay` when a pairing admission proves
/// it. Loopback alone does not: an app on this computer dials it too.
fn carrier_peer_label(peer: Option<SocketAddr>, relay_bridged: bool) -> String {
    match (relay_bridged, peer) {
        (true, _) => "via-relay".to_owned(),
        (false, Some(address)) => address.to_string(),
        (false, None) => "unknown".to_owned(),
    }
}

#[cfg(not(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
)))]
async fn serve_carrier(
    stream: TcpStream,
    peer: Option<SocketAddr>,
    router: Router,
    config: Arc<DoorConnectionConfig>,
    stream_stall_timeout: Duration,
) {
    let keepalive = TcpKeepalive::new()
        .with_time(Duration::from_secs(30))
        .with_interval(Duration::from_secs(10))
        .with_retries(3);
    if let Err(error) = SockRef::from(&stream).set_tcp_keepalive(&keepalive) {
        log::debug!("paired-device door could not configure TCP keepalive: {error}");
    }
    // Every response is small writes a device is waiting on; never hold one
    // back for the peer's delayed acknowledgement.
    if let Err(error) = stream.set_nodelay(true) {
        log::debug!("paired-device door could not disable Nagle: {error}");
    }
    let store = NonceStore::new(&config.journal_root);
    let now = unix_seconds();
    let relay_admission = peer.and_then(|address| config.relay_admissions.take(address));
    let carrier_peer = carrier_peer_label(peer, relay_admission.is_some());
    let (pairing_admission, certless_pairing_admitted) = match relay_admission {
        Some(RelayAdmissionClaim::Current(identity))
            if relay_pairing_nonce_open(&store, identity.nonce_value(), now) =>
        {
            (Some(PairingAdmission::Relay(identity)), true)
        }
        // A trusted relay bridge remains relay-typed even when its exact
        // authority has gone stale. It must fail closed rather than inherit an
        // unrelated direct window that happens to be live at the same time.
        Some(RelayAdmissionClaim::Current(identity) | RelayAdmissionClaim::Stale(identity)) => {
            (Some(PairingAdmission::Relay(identity)), true)
        }
        None if direct_pairing_window_open(&store, now) => (Some(PairingAdmission::Direct), true),
        None => (None, false),
    };
    let identity: IdentityCell = Arc::new(Mutex::new(None));
    let path = config.authorized_clients_path.clone();
    #[cfg(debug_assertions)]
    config
        .handshake_authorization_read_ticks
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let authorization = match tokio::time::timeout(
        Duration::from_millis(1000),
        tokio::task::spawn_blocking(move || read_authorized_clients(&path)),
    )
    .await
    {
        Ok(Ok(posture)) => DeviceDoorAuthorization::from(posture),
        Err(_) => {
            log::warn!("paired-device handshake authorization read timed out after 1000 ms");
            DeviceDoorAuthorization::from(AuthorizedClientsRead::Unreadable)
        }
        Ok(Err(error)) => {
            log::warn!("paired-device handshake authorization read task failed: {error}");
            DeviceDoorAuthorization::from(AuthorizedClientsRead::Unreadable)
        }
    };
    let device_verifier = Arc::new(DeviceDoorVerifier::new(
        config.verifier.clone(),
        authorization,
    ));
    let (certificate_chain, private_key) =
        match server_identity_for_admission(config.server_identity.clone(), unix_seconds()).await {
            Ok(material) => material,
            Err(error) => {
                log::warn!(
                    "paired-device carrier certificate unavailable peer={carrier_peer}: {error}"
                );
                return;
            }
        };
    let home_config = HomeConfig {
        certificate_chain,
        private_key,
        client_cert_verifier: Arc::new(DoorIdentityVerifier::new(
            device_verifier,
            identity.clone(),
            certless_pairing_admitted,
        )),
        // The seventeenth peer-opened stream (wire id 33) is refused with
        // `refuse(StreamLimit)` rather than tearing down the carrier. Per
        // carrier: 16 x 1 MiB inbound + 16 x
        // MAX_STAGED_WRITE_BYTES_PER_STREAM + the 16,777,223-byte decoder
        // ceiling on a growing Vec = 50,331,655 bytes, about 48 MiB. The
        // cert-less pairing population is separately capped at four carriers
        // (201,326,620 bytes); linked-device carriers remain independent, so N
        // saturated authorized carriers retain N x 50,331,655 bytes.
        mux_limits: MuxLimits {
            max_concurrent_streams: MAX_CONCURRENT_STREAMS,
            decoder_buffer_bytes: DEFAULT_DECODER_BUFFER_BYTES,
        },
    };
    let (mut connection, mut measure) = match tokio::time::timeout(
        config.handshake_timeout,
        accept_measured(CountingIo::new(stream), home_config),
    )
    .await
    {
        Ok(Ok(accepted)) => accepted,
        Ok(Err(error)) => {
            // warn, not debug: this is the one line that explains a client-observed
            // connection drop from the server's side, and production runs at the
            // `warn` default (main.rs `install_logger`) with no per-module override.
            log::warn!("paired-device carrier TLS/mux failed peer={carrier_peer}: {error}");
            return;
        }
        Err(_) => {
            log::warn!("paired-device carrier handshake timed out peer={carrier_peer}");
            return;
        }
    };
    let Some(basis) = capture_to_basis(&identity, peer, certless_pairing_admitted) else {
        log::debug!("paired-device carrier completed without an accepted identity");
        return;
    };
    let pairing_carrier = matches!(basis, AccessBasis::PairingPeer { .. });
    let pairing_control = if pairing_carrier {
        let admission = pairing_admission
            .clone()
            .expect("pairing basis requires a pairing admission");
        match config.pairing_registry.admit(admission) {
            Some(control) => Some(control),
            None => {
                // TLS has completed at this point. Refuse without writing a
                // mux response so the fifth pairing tunnel cannot hang or
                // masquerade as a TLS admission failure.
                log::warn!("pairing carrier cap reached; closing cert-less carrier");
                config
                    .pairing_registry
                    .refusals
                    .fetch_add(1, Ordering::AcqRel);
                let _ = connection.close();
                return;
            }
        }
    } else {
        None
    };
    let cid = linked_device_cid(&basis);
    if let Some(cid) = &cid {
        record_completed_handshake(&config.journal_root, cid);
    }
    // The publisher feeds the door's carrier loop. Neither the gate nor the verifier consumes it for decisions.
    let mut authorization = config.authorization.clone();
    // `subscribe()` precedes `refresh_once()`, so this clone can inherit a
    // successful change that predates this carrier's fresh ledger handshake.
    authorization.mark_unchanged();
    let mut authorization_watch_open = true;
    let mut pairing_close = pairing_control
        .as_ref()
        .map(|(_, _, receiver)| receiver.clone());
    let mut reported_refusals = RefusalCounts::default();
    let mut refusal_report = tokio::time::interval_at(
        tokio::time::Instant::now() + REFUSAL_REPORT_INTERVAL,
        REFUSAL_REPORT_INTERVAL,
    );
    refusal_report.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut last_pings_answered = connection.carrier_counts().pings_answered;
    let mut ping_check = tokio::time::interval_at(
        tokio::time::Instant::now() + CARRIER_PING_CHECK_INTERVAL,
        CARRIER_PING_CHECK_INTERVAL,
    );
    ping_check.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        #[cfg(debug_assertions)]
        config
            .carrier_loop_iterations
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        tokio::select! {
            stream = connection.accept_stream() => {
                let Ok(stream) = stream else { break; };
                measure.note_stream();
                let router = router.clone();
                let basis = basis.clone();
                let pairing_admission = pairing_admission.clone();
                let pairing_state = pairing_control.as_ref().map(|(_, state, _)| state.clone());
                if let Some(state) = &pairing_state {
                    state.active_streams.fetch_add(1, Ordering::AcqRel);
                }
                let stream_pairing_admission = matches!(&basis, AccessBasis::PairingPeer { .. })
                    .then(|| match &pairing_admission {
                        Some(PairingAdmission::Direct)
                            if direct_pairing_window_open(
                                &NonceStore::new(&config.journal_root),
                                unix_seconds(),
                            ) => Some(PairingAdmission::Direct),
                        Some(PairingAdmission::Relay(identity)) => {
                            Some(PairingAdmission::Relay(identity.clone()))
                        }
                        Some(PairingAdmission::Direct) | None => None,
                    })
                    .flatten();
                tokio::spawn(async move {
                    let builder = mux_builder();
                    // A 60 s production bound is injected through `serve` for tests.
                    // Every non-zero successful write (including one enabled by a returned
                    // window credit during a slow 2 MiB transfer) resets this deadline.
                    let stream = StallBoundStream::new(stream, stream_stall_timeout);
                    let router = pairing_state.as_ref().map_or(router.clone(), |state| {
                        router.layer(middleware::from_fn_with_state(
                            state.clone(),
                            constrain_pair_dispatch,
                        ))
                    });
                    let router = match stream_pairing_admission {
                        Some(admission) => router.layer(Extension(admission)),
                        None => router,
                    };
                    if let Err(error) = serve_connection(stream, router, basis, &builder).await {
                        // warn, not debug: see the TLS/mux-failed warn above — same reasoning.
                        log::warn!("paired-device door stream failed: {error}");
                    }
                    if let Some(state) = pairing_state {
                        let remaining = state.active_streams.fetch_sub(1, Ordering::AcqRel) - 1;
                        if remaining == 0 && state.close_after_response.load(Ordering::Acquire) {
                        state.delay.delay(PAIRING_CARRIER_DRAIN_GRACE).await;
                        state.close();
                        }
                    }
                });
            }
            changed = authorization.changed(), if authorization_watch_open => {
                match changed {
                    Ok(()) => {
                        if cid.as_ref().is_some_and(|cid| {
                            close_for_revocation(authorization.borrow().as_read(), cid)
                        }) {
                            let _ = connection.close();
                            break;
                        }
                    }
                    Err(_) => {
                        // The authorization publisher is closed (the refresh task stopped
                        // or panicked). Disable this arm rather than closing or spinning:
                        // the handshake and request gate resolve the ledger directly.
                        authorization_watch_open = false;
                    }
                }
            }
            changed = async {
                match &mut pairing_close {
                    Some(receiver) => receiver.changed().await,
                    None => std::future::pending().await,
                }
            } => {
                if changed.is_ok() {
                    let _ = connection.close();
                }
                break;
            }
            _ = refusal_report.tick() => {
                report_carrier_refusals(
                    &config,
                    cid.as_ref(),
                    connection.refusals(),
                    &mut reported_refusals,
                );
            }
            _ = ping_check.tick() => {
                if let Some(cid) = &cid {
                    let answered = connection.carrier_counts().pings_answered;
                    if answered > last_pings_answered {
                        last_pings_answered = answered;
                        if let Some(stamp) = solstone_core_sol_link::begin_live_device_note(
                            &config.journal_root,
                            cid.as_str(),
                        ) {
                            let journal_root = config.journal_root.clone();
                            let cid = cid.as_str().to_owned();
                            let _ = tokio::task::spawn_blocking(move || {
                                solstone_core_sol_link::complete_live_device_persist(
                                    &journal_root,
                                    &cid,
                                    &stamp,
                                );
                            })
                            .await;
                        }
                    }
                }
            }
        }
    }
    // The carrier is gone; catch anything refused since the last tick.
    report_carrier_refusals(
        &config,
        cid.as_ref(),
        connection.refusals(),
        &mut reported_refusals,
    );
    let close_context = measure.close_context(&carrier_peer, std::time::Instant::now());
    report_carrier_close(
        cid.as_ref(),
        connection.carrier_counts(),
        Some(&close_context),
    );
    if let Some((id, _, _)) = pairing_control {
        config.pairing_registry.release(id);
    }
}

/// Turns sustained SPL write-credit starvation into one stream-local timeout.
struct StallBoundStream<S> {
    inner: S,
    timeout: Duration,
    stalled: Option<Pin<Box<Sleep>>>,
}

impl<S> StallBoundStream<S> {
    fn new(inner: S, timeout: Duration) -> Self {
        Self {
            inner,
            timeout,
            stalled: None,
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for StallBoundStream<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(context, buffer)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for StallBoundStream<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        match Pin::new(&mut self.inner).poll_write(context, bytes) {
            Poll::Ready(Ok(written)) => {
                if written > 0 {
                    self.stalled = None;
                }
                Poll::Ready(Ok(written))
            }
            Poll::Ready(Err(error)) => {
                self.stalled = None;
                Poll::Ready(Err(error))
            }
            Poll::Pending => {
                if self.stalled.is_none() {
                    self.stalled = Some(Box::pin(sleep(self.timeout)));
                }
                if self
                    .stalled
                    .as_mut()
                    .expect("sleep created")
                    .as_mut()
                    .poll(context)
                    .is_ready()
                {
                    self.stalled = None;
                    Poll::Ready(Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        "SPL stream write credit stalled",
                    )))
                } else {
                    Poll::Pending
                }
            }
        }
    }
    fn poll_flush(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(context)
    }
    fn poll_shutdown(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(context)
    }
}

/// Record the streams this carrier has refused since the last report.
///
/// The door reads a running tally rather than being notified per refusal, so
/// this writes the **increase** and advances `reported`. Writing the total
/// would compound the count on every tick.
/// Whether a carrier's ending is worth an operator's attention.
///
/// Abnormal endings always are. A normal ending is only notable when this side
/// had gone silent for longer than the client's own tolerance, because below
/// that the client itself would not have minded.
fn carrier_close_is_notable(counts: CarrierCounts) -> bool {
    counts.close.is_abnormal()
        || counts
            .longest_gap_ms
            .is_some_and(|gap| gap >= CLIENT_DEFERRAL_LIMIT_MS)
}

/// One line per carrier end, naming why it ended and whether this side was
/// answering while it lasted.
///
/// Nothing recorded either of these before, so a carrier that went quiet and
/// one nobody asked looked identical afterwards, and two investigations three
/// days apart each had to infer which had happened.
///
/// ⚠ `warn` only when the ending was abnormal or this side had gone silent
/// longer than the client's own 30 s deferral limit; `debug` otherwise. The
/// journal runs at the `warn` default, so an unconditional `warn` here would
/// be one line per disconnect for every client, forever.
fn report_carrier_close(
    cid: Option<&LinkedDeviceCid>,
    counts: CarrierCounts,
    context: Option<&CarrierCloseContext>,
) {
    let level = if carrier_close_is_notable(counts) {
        log::Level::Warn
    } else {
        log::Level::Debug
    };
    if log::log_enabled!(level) {
        log::log!(level, "{}", carrier_close_line(cid, counts, context));
    }
}

/// What a measured carrier adds to its close line, after the fields every
/// close carries.
///
/// - `peer` is the dialing address, or `via-relay` for a relay carrier that
///   arrived with a pairing admission. A linked device's relay carrier has
///   none, so it shows the bridge's loopback address, which the relay service
///   logs as `tunnel_bridge peer=` when it dials.
/// - `established_at` is when the handshake completed, in UTC to the
///   millisecond, so it can be matched against the peer's own log.
/// - `handshake_ms` runs from the start of the TLS accept to its completion.
///   It excludes the authorized-clients read that precedes TLS.
/// - `age_ms` runs from handshake completion to the close.
/// - `streams` counts the peer-opened streams this side accepted. It does not
///   depend on how TLS records are split.
/// - `bytes_in_after_handshake` counts socket bytes read after handshake
///   completion. Bytes that shared a read with the client Finished count
///   toward the handshake instead. A graceful close (`close_notify`) and other
///   post-handshake TLS records add bytes too, so read it together with
///   `reason=`.
///
/// `streams=0 answered=0 bytes_in_after_handshake=0` with `PeerReadFailed`
/// means the peer sent no application data after the handshake, beyond any
/// that shared a read with the client Finished.
///
/// None of these carry a token, a key or a tunnel id.
#[derive(Clone, Debug, PartialEq, Eq)]
// why: the dual-listener build reports its closes without this context, so it
// constructs none; the type stays shared so both builds call one reporter.
#[cfg_attr(
    all(
        not(test),
        feature = "spl2",
        any(target_os = "linux", target_os = "macos", windows)
    ),
    allow(dead_code)
)]
struct CarrierCloseContext {
    peer: String,
    established_at: String,
    handshake_ms: u64,
    age_ms: u64,
    streams: u64,
    bytes_in_after_handshake: u64,
}

fn carrier_close_line(
    cid: Option<&LinkedDeviceCid>,
    counts: CarrierCounts,
    context: Option<&CarrierCloseContext>,
) -> String {
    let cid = cid.map_or("-", |cid| cid.as_str());
    let answered = counts.pings_answered;
    // A gap is only meaningful against the peer's own ping cadence, so the two
    // are reported together and neither is reported alone.
    let current = counts
        .current_gap_ms
        .map_or_else(|| "never".to_owned(), |gap| gap.to_string());
    let longest = counts
        .longest_gap_ms
        .map_or_else(|| "never".to_owned(), |gap| gap.to_string());
    let mut line = format!(
        "paired-device carrier closed cid={cid} reason={:?} answered={answered} gap_ms={current} longest_gap_ms={longest}",
        counts.close
    );
    if let Some(context) = context {
        line.push_str(&format!(
            " peer={} established_at={} handshake_ms={} age_ms={} streams={} bytes_in_after_handshake={}",
            context.peer,
            context.established_at,
            context.handshake_ms,
            context.age_ms,
            context.streams,
            context.bytes_in_after_handshake
        ));
    }
    line
}

#[cfg(not(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
)))]
fn report_carrier_refusals(
    config: &DoorConnectionConfig,
    cid: Option<&LinkedDeviceCid>,
    current: RefusalCounts,
    reported: &mut RefusalCounts,
) {
    if current == *reported {
        return;
    }
    let stream_limit = current.stream_limit.saturating_sub(reported.stream_limit);
    // warn, not debug: a refused stream reaches the client as a closed stream
    // with no status and reached this side as nothing at all until spl-rust
    // started counting. Production runs at the `warn` default.
    log::warn!(
        "paired-device carrier refused streams: stream_limit={} flow_control={} protocol={} internal={}",
        current.stream_limit,
        current.flow_control,
        current.protocol,
        current.internal
    );
    // A cert-less pairing carrier has no device row to attribute this to; the
    // log line above is the whole record for it.
    let Some(cid) = cid.filter(|_| stream_limit > 0) else {
        *reported = current;
        return;
    };
    match AuthorizationLedger::new(&config.journal_root).record_transport_refusal(
        cid.as_str(),
        STREAM_LIMIT_REASON_CODE,
        stream_limit,
    ) {
        // `Ok(false)` means the device is no longer in the ledger, which no
        // amount of retrying fixes.
        Ok(_) => *reported = current,
        // ⛔ Do not advance the baseline here. The next tick recomputes the
        // same delta and tries again; advancing past a failed write would drop
        // the count silently, which is the exact failure this record exists to
        // end. The warn above repeating is the intended cost -- a journal that
        // cannot write its own device ledger is worth seeing more than once.
        Err(error) => log::debug!("paired-device refusal record failed: {error}"),
    }
}

fn record_completed_handshake(journal_root: &std::path::Path, cid: &LinkedDeviceCid) {
    solstone_core_sol_link::seed_live_device_handshake(journal_root, cid.as_str());
    let mut extra = Map::new();
    extra.insert("fingerprint".to_owned(), json!(cid.as_str()));
    let envelope = CallosumEnvelope {
        tract: "link".to_owned(),
        event: "last_seen".to_owned(),
        ts: None,
        extra,
    };
    let Ok(mut line) = serde_json::to_string(&envelope) else {
        return;
    };
    line.push('\n');
    // The native door has no honest tunnel identifier, so it is intentionally omitted.
    let sender = CallosumOneShotSender::new(
        journal_root.join("health/callosum.sock"),
        Duration::from_secs(1),
    );
    if sender.send_line(&line).is_err() {
        log::debug!("paired-device Callosum last-seen notification unavailable");
    }
}

fn capture_to_basis(
    identity: &IdentityCell,
    peer: Option<SocketAddr>,
    certless_pairing_admitted: bool,
) -> Option<AccessBasis> {
    match identity.lock().ok()?.clone() {
        Some(accepted) => Some(AccessBasis::LinkedDevice {
            carrier: carrier_from_peer(peer),
            cid: accepted.cid,
            leaf_spki: accepted.leaf_spki,
        }),
        None if certless_pairing_admitted => Some(AccessBasis::PairingPeer {
            carrier: carrier_from_peer(peer),
        }),
        None => None,
    }
}

fn unix_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock is after epoch")
        .as_secs()
        .try_into()
        .expect("Unix seconds fit i64")
}

fn linked_device_cid(basis: &AccessBasis) -> Option<LinkedDeviceCid> {
    match basis {
        AccessBasis::LinkedDevice { cid, .. } => Some(cid.clone()),
        // A cert-less pairing carrier has no device identity to refresh or revoke.
        AccessBasis::PairingPeer { .. } => None,
        AccessBasis::Localhost => None,
    }
}

fn close_for_revocation(posture: &AuthorizedClientsRead, cid: &LinkedDeviceCid) -> bool {
    // The handshake fails closed on every non-`Present` posture it reads from the ledger itself.
    // Once a device is authenticated, only a definite `Present` removal observed on this arm
    // ends its carrier: a transient malformed/unreadable read must not discard captured material
    // that exists nowhere else, and a dead publication now ends no carrier at all.
    matches!(posture, AuthorizedClientsRead::Present(entries) if !entries.iter().any(|entry| entry.fingerprint == cid.as_str()))
}

fn carrier_from_peer(peer: Option<SocketAddr>) -> Carrier {
    match peer.map(|address| address.ip()) {
        Some(IpAddr::V4(address)) if address.is_loopback() => Carrier::ViaSpl,
        Some(IpAddr::V6(address))
            if address.is_loopback()
                || address.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback()) =>
        {
            Carrier::ViaSpl
        }
        Some(_) | None => Carrier::Direct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn admission_renews_expired_leaf_under_the_same_ca_and_recovers_after_issuance_failure() {
        use solstone_core_sol_link::ca::generate_ca;
        use solstone_core_sol_link::ca::jid_from_spki;
        let journal = tempfile::TempDir::new().expect("journal");
        let root = journal.path();
        let ca = generate_ca().expect("CA");
        std::fs::create_dir_all(root.join("link/ca")).expect("directory");
        std::fs::write(root.join("link/ca/cert.pem"), ca.certificate_pem()).expect("cert");
        std::fs::write(root.join("link/ca/private.pem"), ca.private_key_pem()).expect("key");
        std::fs::write(root.join("link/state.json"), json!({"instance_id": jid_from_spki(ca.spki_der()).expect("jid"), "home_label": "Home"}).to_string()).expect("state");
        let identity = load_committed_identity(root).expect("identity");
        let started = unix_seconds();
        let label = solstone_core_sol_link::mark::mark_words_from_jid(identity.instance_id())
            .expect("label");
        let issued =
            issue_server_certificate(identity.ca(), &label, started).expect("startup leaf");
        let cache = Arc::new(Mutex::new(ServerIdentity { identity, issued }));
        let (original, _) = server_identity_for_admission(cache.clone(), started)
            .await
            .expect("startup admission");
        let future = started + 31 * 86_400;
        let (_, expired) =
            x509_parser::parse_x509_certificate(original[0].as_ref()).expect("old leaf");
        assert!(
            !expired
                .validity()
                .is_valid_at(x509_parser::time::ASN1Time::from_timestamp(future).expect("time"))
        );
        let (left, right) = tokio::join!(
            server_identity_for_admission(cache.clone(), future),
            server_identity_for_admission(cache.clone(), future)
        );
        let (renewed, _) = left.expect("future admission");
        assert_eq!(renewed, right.expect("concurrent admission").0);
        assert_ne!(original[0], renewed[0]);
        assert_eq!(original[1], renewed[1]);
        let (_, leaf) =
            x509_parser::parse_x509_certificate(renewed[0].as_ref()).expect("renewed leaf");
        let (_, root_cert) = x509_parser::parse_x509_certificate(renewed[1].as_ref()).expect("CA");
        assert!(
            leaf.validity()
                .is_valid_at(x509_parser::time::ASN1Time::from_timestamp(future).expect("time"))
        );
        leaf.verify_signature(Some(root_cert.public_key()))
            .expect("same CA signs the renewed leaf");
        assert!(
            server_identity_for_admission(cache.clone(), i64::MAX)
                .await
                .is_err()
        );
        assert_eq!(
            server_identity_for_admission(cache.clone(), future)
                .await
                .expect("admission after failure")
                .0,
            renewed
        );
        let (backwards, _) = server_identity_for_admission(cache, started)
            .await
            .expect("backwards clock renewal");
        let (_, leaf) =
            x509_parser::parse_x509_certificate(backwards[0].as_ref()).expect("backwards leaf");
        assert!(
            leaf.validity()
                .is_valid_at(x509_parser::time::ASN1Time::from_timestamp(started).expect("time"))
        );
    }

    /// The owner's local-network choice moves the live door between loopback
    /// and every address, and back, without a restart.
    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test]
    async fn local_network_choice_rebinds_the_door_between_loopback_and_the_network() {
        use solstone_core_sol_link::ca::{generate_ca, jid_from_spki};
        #[cfg(not(target_vendor = "apple"))]
        let selected = Ipv4Addr::new(127, 0, 0, 2);
        // Darwin requires each loopback alias to be assigned. Use a real local
        // interface so the separate relay-loopback listener is still exercised.
        #[cfg(target_vendor = "apple")]
        let selected = {
            use solstone_core_sol_link::pairing::addresses::{
                RawInterfaceSource, SystemInterfaceSource,
            };
            SystemInterfaceSource
                .enumerate()
                .expect("local interfaces")
                .into_iter()
                .find_map(|entry| match entry.address {
                    std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => {
                        std::net::TcpListener::bind((ip, 0)).ok().map(|_| ip)
                    }
                    _ => None,
                })
                .expect("host fixture needs a bindable non-loopback IPv4 interface")
        };
        for interface in [None, Some(selected)] {
            let journal = tempfile::TempDir::new_in(std::env::temp_dir()).expect("journal creates");
            let root = journal.path();
            let ca = generate_ca().expect("CA");
            std::fs::create_dir_all(root.join("link/ca")).expect("CA directory");
            std::fs::write(root.join("link/ca/cert.pem"), ca.certificate_pem()).expect("CA cert");
            std::fs::write(root.join("link/ca/private.pem"), ca.private_key_pem()).expect("CA key");
            std::fs::write(
            root.join("link/state.json"),
            serde_json::json!({"instance_id": jid_from_spki(ca.spki_der()).expect("JID"), "home_label": "Home"})
                .to_string(),
        )
        .expect("state");
            std::fs::create_dir_all(root.join("config")).expect("config directory");
            std::fs::write(
                root.join("config/journal.json"),
                br#"{"setup":{"completed_at":1},"pairing":{"local_network":false}}"#,
            )
            .expect("config");
            // This fixture later binds every interface. A loopback-only probe
            // can select a port already occupied on another local interface.
            let port = std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
                .and_then(|probe| probe.local_addr())
                .expect("free port")
                .port();
            let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
                AuthorizedClientsRead::Missing,
            ));
            let lifecycle = DoorLifecycle::new(DoorStartOptions {
                journal_root: root.to_path_buf(),
                port,
                network_ipv4: interface,
                handshake_timeout: Duration::from_secs(1),
                stream_stall_timeout: Duration::from_secs(1),
                router: Router::new(),
                carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
                handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
                authorization_sender,
                relay_admissions: Arc::new(RelayAdmissionRegistry::new()),
            });

            assert!(lifecycle.ensure_started().await, "door starts");
            assert_eq!(
                lifecycle.bound_addr(),
                Some(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
            );
            assert_eq!(lifecycle.listening_on_network(), Some(false));

            crate::local_network::save(root, true).expect("open saves");
            assert!(lifecycle.rebind().await, "door rebinds open");
            assert_eq!(
                lifecycle.bound_addr(),
                Some(SocketAddr::from((
                    interface.unwrap_or(Ipv4Addr::UNSPECIFIED),
                    port
                )))
            );
            assert_eq!(
                lifecycle.listening_on_network(),
                Some(!interface.unwrap_or(Ipv4Addr::UNSPECIFIED).is_loopback())
            );
            #[cfg(not(all(
                any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                any(target_os = "linux", target_os = "macos", windows)
            )))]
            {
                // Both the selected interface and relay forwarding target are live.
                tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                    .await
                    .expect("relay loopback accepts");
                tokio::net::TcpStream::connect((interface.unwrap_or(Ipv4Addr::LOCALHOST), port))
                    .await
                    .expect("selected network accepts");
            }
            #[cfg(all(
                any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                any(target_os = "linux", target_os = "macos", windows)
            ))]
            {
                let relay =
                    selection_tests::offered((Ipv4Addr::LOCALHOST, port).into(), Some(0)).await;
                let direct = selection_tests::offered(
                    (interface.unwrap_or(Ipv4Addr::LOCALHOST), port).into(),
                    Some(1),
                )
                .await;
                assert_eq!(relay.0, direct.0);
            }
            crate::local_network::save(root, false).expect("close saves");
            assert!(lifecycle.rebind().await, "door rebinds closed");
            assert_eq!(
                lifecycle.bound_addr(),
                Some(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
            );
            lifecycle.shutdown();
            assert!(!lifecycle.rebind().await, "a stopped door stays stopped");
        }
    }

    #[test]
    fn carrier_warnings_name_the_peer_the_relay_or_unknown() {
        let v4 = SocketAddr::from(([192, 168, 1, 20], 52_000));
        let v6 = SocketAddr::V6(std::net::SocketAddrV6::new(
            "fe80::1".parse().expect("link-local"),
            52_001,
            0,
            3,
        ));
        assert_eq!(carrier_peer_label(Some(v4), false), "192.168.1.20:52000");
        assert_eq!(carrier_peer_label(Some(v6), false), "[fe80::1%3]:52001");
        assert_eq!(carrier_peer_label(Some(v4), true), "via-relay");
        assert_eq!(carrier_peer_label(None, false), "unknown");
    }

    #[test]
    fn stream_budget_memory_bounds_match_spl_constants() {
        let per_stream =
            spl_core::mux::INITIAL_WINDOW + spl_home::MAX_STAGED_WRITE_BYTES_PER_STREAM;
        let per_carrier = MAX_CONCURRENT_STREAMS * per_stream + DEFAULT_DECODER_BUFFER_BYTES;

        assert_eq!(per_carrier, 50_331_655);
        assert_eq!(MAX_PAIRING_CARRIERS * per_carrier, 201_326_620);
    }

    #[tokio::test]
    async fn completed_start_cannot_publish_after_shutdown() {
        let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let relay_admissions = Arc::new(RelayAdmissionRegistry::new());
        let lifecycle = DoorLifecycle::new(DoorStartOptions {
            journal_root: PathBuf::from("/var/tmp/solstone-door-stopped-unit"),
            port: 0,
            network_ipv4: None,
            handshake_timeout: Duration::from_secs(1),
            stream_stall_timeout: Duration::from_secs(1),
            router: Router::new(),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
            authorization_sender,
            relay_admissions: Arc::clone(&relay_admissions),
        });
        lifecycle.shutdown();

        assert!(
            !lifecycle
                .install_started(DoorStart {
                    outcome: DoorOutcome::Bound("127.0.0.1:47657".parse().expect("Door address")),
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                })
                .await
        );
        assert_eq!(lifecycle.bound_addr(), None);
        assert_eq!(relay_admissions.door_availability(), None);
    }

    #[tokio::test]
    async fn door_opened_after_finalize_republishes_the_record_boot_left_withheld() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("temporary journal creates");
        let port = 47659;
        solstone_core_system::direct_door::initialize_direct_door(journal.path(), port)
            .expect("boot-time withheld record");
        let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let lifecycle = DoorLifecycle::new(DoorStartOptions {
            journal_root: journal.path().to_path_buf(),
            port,
            network_ipv4: None,
            handshake_timeout: Duration::from_secs(1),
            stream_stall_timeout: Duration::from_secs(1),
            router: Router::new(),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
            authorization_sender,
            relay_admissions: Arc::new(RelayAdmissionRegistry::new()),
        });
        let record_path = journal.path().join("health").join("direct-door.json");
        let read_state = || -> serde_json::Value {
            serde_json::from_slice(&std::fs::read(&record_path).expect("record readable"))
                .expect("record is JSON")
        };
        assert_eq!(read_state()["state"], "withheld");

        assert!(
            lifecycle
                .install_started(DoorStart {
                    outcome: DoorOutcome::Bound(
                        format!("127.0.0.1:{port}").parse().expect("Door address")
                    ),
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                })
                .await
        );
        // Installing the running door does not touch the record; publishing does.
        assert_eq!(read_state()["state"], "withheld");
        assert_eq!(
            lifecycle.publish_record().expect("record publishes"),
            DirectDoorPublishResult::Published
        );
        let after = read_state();
        assert_eq!(after["state"], "bound");
        assert_eq!(after["port"], port);
    }

    #[tokio::test]
    async fn losing_concurrent_start_does_not_advance_the_running_door_generation() {
        let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let relay_admissions = Arc::new(RelayAdmissionRegistry::new());
        let lifecycle = DoorLifecycle::new(DoorStartOptions {
            journal_root: PathBuf::from("/var/tmp/solstone-door-concurrent-start-unit"),
            port: 0,
            network_ipv4: None,
            handshake_timeout: Duration::from_secs(1),
            stream_stall_timeout: Duration::from_secs(1),
            router: Router::new(),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
            authorization_sender,
            relay_admissions: Arc::clone(&relay_admissions),
        });
        let first_address = "127.0.0.1:47657".parse().expect("first Door address");
        assert!(
            lifecycle
                .install_started(DoorStart {
                    outcome: DoorOutcome::Bound(first_address),
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                })
                .await
        );
        let first_generation = relay_admissions
            .door_availability()
            .expect("first Door generation");

        assert!(
            lifecycle
                .install_started(DoorStart {
                    outcome: DoorOutcome::Bound(
                        "127.0.0.1:47658".parse().expect("losing Door address")
                    ),
                    refresh_task: None,
                    accept_task: None,
                    network_carriers: None,
                    pairing_reaper_task: None,
                    pairing_cap_refusals: None,
                })
                .await
        );

        assert_eq!(lifecycle.bound_addr(), Some(first_address));
        assert!(relay_admissions.is_current(first_generation));
    }

    #[test]
    fn ac5_peer_mode_vectors() {
        assert_eq!(
            carrier_from_peer(Some("127.0.0.1:1".parse().unwrap())),
            Carrier::ViaSpl
        );
        assert_eq!(
            carrier_from_peer(Some("[::ffff:127.0.0.1]:1".parse().unwrap())),
            Carrier::ViaSpl
        );
        assert_eq!(
            carrier_from_peer(Some("192.0.2.1:1".parse().unwrap())),
            Carrier::Direct
        );
        assert_eq!(carrier_from_peer(None), Carrier::Direct);
    }

    #[test]
    fn certless_window_stamps_a_pairing_basis_but_closed_window_does_not() {
        let identity = Arc::new(Mutex::new(None));
        assert!(matches!(
            capture_to_basis(&identity, Some("127.0.0.1:1".parse().unwrap()), true),
            Some(AccessBasis::PairingPeer { .. })
        ));
        assert!(capture_to_basis(&identity, Some("127.0.0.1:1".parse().unwrap()), false).is_none());
    }

    #[test]
    fn revocation_only_closes_definite_present_removal() {
        let cid = LinkedDeviceCid::try_from(
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .unwrap();
        assert!(!close_for_revocation(&AuthorizedClientsRead::Missing, &cid));
        assert!(!close_for_revocation(
            &AuthorizedClientsRead::Unreadable,
            &cid
        ));
        assert!(!close_for_revocation(
            &AuthorizedClientsRead::Malformed,
            &cid
        ));
        assert!(!close_for_revocation(
            &AuthorizedClientsRead::DuplicateCid,
            &cid
        ));
        assert!(close_for_revocation(
            &AuthorizedClientsRead::Present(Vec::new()),
            &cid
        ));
    }

    #[test]
    fn revocation_closes_only_the_removed_cid_on_direct_and_via_spl_carriers() {
        use solstone_core_sol_link::ledger::{ClientEntry, ClientRole};

        let removed = LinkedDeviceCid::try_from(
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .unwrap();
        let retained = LinkedDeviceCid::try_from(
            "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        )
        .unwrap();
        let posture = AuthorizedClientsRead::Present(vec![ClientEntry::new(
            retained.as_str(),
            "retained",
            "2026-09-01T00:00:00Z",
            "instance",
            ClientRole::Roleless,
        )]);

        for carrier in [Carrier::Direct, Carrier::ViaSpl] {
            let removed_basis = AccessBasis::LinkedDevice {
                carrier,
                cid: removed.clone(),
                leaf_spki: vec![0x30, 0x00],
            };
            let retained_basis = AccessBasis::LinkedDevice {
                carrier,
                cid: retained.clone(),
                leaf_spki: vec![0x30, 0x00],
            };
            assert!(close_for_revocation(
                &posture,
                &linked_device_cid(&removed_basis).unwrap()
            ));
            assert!(!close_for_revocation(
                &posture,
                &linked_device_cid(&retained_basis).unwrap()
            ));
        }
    }
}

#[cfg(test)]
mod access_tests {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::middleware;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use tower::ServiceExt;

    use super::{
        PAIRING_CLOSE_DEADLINE, PairingAdmission, PairingCarrierRegistry, PairingCarrierState,
        PairingDelay, constrain_pair_dispatch, linked_device_cid, record_pair_dispatch,
    };
    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};

    const VALID_CID: &str =
        "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn carrier_basis_handling_keeps_linked_identity_and_accepts_pairing_peers() {
        let linked = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(VALID_CID).unwrap(),
            leaf_spki: vec![0x30, 0x00],
        };
        assert_eq!(linked_device_cid(&linked).unwrap().as_str(), VALID_CID);

        assert!(
            linked_device_cid(&AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            })
            .is_none()
        );
    }

    #[derive(Default)]
    struct RecordingDelay(Mutex<Vec<Duration>>);

    impl PairingDelay for RecordingDelay {
        fn delay(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
            self.0.lock().expect("delay recorder lock").push(duration);
            Box::pin(std::future::ready(()))
        }
    }

    struct PendingDelay;

    impl PairingDelay for PendingDelay {
        fn delay(&self, _duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
            Box::pin(std::future::pending())
        }
    }

    #[tokio::test]
    async fn pair_dispatch_cap_counts_pair_failures_and_records_only_410_backoff() {
        let delay = Arc::new(RecordingDelay::default());
        let (state, close) = PairingCarrierState::new(delay.clone());
        // Non-pair failures never reach record_pair_dispatch; this direct
        // helper assertion models the guarded middleware's early return.
        assert_eq!(state.failures.load(std::sync::atomic::Ordering::Acquire), 0);
        record_pair_dispatch(&state, StatusCode::SERVICE_UNAVAILABLE).await;
        assert_eq!(state.failures.load(std::sync::atomic::Ordering::Acquire), 1);
        record_pair_dispatch(&state, StatusCode::GONE).await;
        assert_eq!(
            delay.0.lock().expect("delay recorder lock").as_slice(),
            &[Duration::from_secs(1)]
        );
        state
            .active_streams
            .store(1, std::sync::atomic::Ordering::Release);
        record_pair_dispatch(&state, StatusCode::OK).await;
        tokio::task::yield_now().await;
        assert_eq!(state.failures.load(std::sync::atomic::Ordering::Acquire), 0);
        assert!(
            state
                .successful_response_pending
                .load(std::sync::atomic::Ordering::Acquire),
            "successful pairing remains live until its response reaches the client"
        );
        assert!(
            state
                .close_after_response
                .load(std::sync::atomic::Ordering::Acquire),
            "successful pairing closes its one-shot carrier after the response"
        );
        assert!(
            *close.borrow(),
            "the injected hard deadline closes despite unrelated stream state"
        );
        state
            .successful_response_pending
            .store(false, std::sync::atomic::Ordering::Release);
        record_pair_dispatch(&state, StatusCode::GONE).await;
        record_pair_dispatch(&state, StatusCode::GONE).await;
        record_pair_dispatch(&state, StatusCode::GONE).await;
        assert!(
            state
                .close_after_response
                .load(std::sync::atomic::Ordering::Acquire)
        );
        assert_eq!(
            delay.0.lock().expect("delay recorder lock").as_slice(),
            &[
                Duration::from_secs(1),
                Duration::from_secs(5),
                Duration::from_secs(1),
                Duration::from_secs(1)
            ],
            "the closing third failure skips backoff and reuses the armed hard deadline"
        );
    }

    #[tokio::test]
    async fn third_failure_seals_dispatch_and_closes_despite_a_stalled_sibling_stream() {
        let (state, close) = PairingCarrierState::new(Arc::new(RecordingDelay::default()));
        state
            .active_streams
            .store(1, std::sync::atomic::Ordering::Release);

        for _ in 0..3 {
            let response = state
                .dispatch_pair(async { StatusCode::BAD_REQUEST.into_response() })
                .await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }

        let fourth_ran = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ran = fourth_ran.clone();
        let fourth = state
            .dispatch_pair(async move {
                ran.store(true, std::sync::atomic::Ordering::Release);
                StatusCode::OK.into_response()
            })
            .await;
        assert_eq!(fourth.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(
            !fourth_ran.load(std::sync::atomic::Ordering::Acquire),
            "a fourth pairing ceremony is never dispatched"
        );
        tokio::task::yield_now().await;
        assert!(
            *close.borrow(),
            "the hard deadline closes even while a sibling stream stays active"
        );
    }

    #[tokio::test]
    async fn pair_dispatch_rechecks_after_waiting_for_the_previous_ceremony() {
        use solstone_core_sol_link::generations::{
            carriers::Registry, publication::admission::Identity,
        };
        use std::sync::atomic::{AtomicUsize, Ordering};
        let registry = Registry::default();
        let (lease, _stop) = registry
            .generation(Identity {
                id: [1; 16],
                cid: [2; 32],
            })
            .unwrap();
        let (state, _) = PairingCarrierState::new(Arc::new(RecordingDelay::default()));
        let calls = Arc::new(AtomicUsize::new(0));
        let handler = calls.clone();
        let path = crate::authorization_gate::PAIR_PATHS[0];
        let app = Router::new()
            .route(
                path,
                axum::routing::post(move || async move {
                    handler.fetch_add(1, Ordering::SeqCst);
                    StatusCode::BAD_REQUEST
                }),
            )
            .layer(middleware::from_fn_with_state(
                state.clone(),
                constrain_pair_dispatch,
            ));
        let req = || {
            Request::post(path)
                .extension(lease.work())
                .body(Body::empty())
                .unwrap()
        };
        assert_eq!(
            app.clone().oneshot(req()).await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );
        let held = state.pair_lock.lock().await;
        let mut queued = std::pin::pin!(app.oneshot(req()));
        std::future::poll_fn(|cx| {
            assert!(queued.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        assert_eq!(state.in_flight.load(Ordering::Acquire), 1);
        lease.disconnect();
        drop(held);
        assert_eq!(
            queued.await.unwrap().status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn non_pair_endpoint_failure_does_not_increment_the_pair_dispatch_cap() {
        let (state, _) = PairingCarrierState::new(Arc::new(RecordingDelay::default()));
        let app = Router::new()
            .route(
                "/ordinary-failure",
                get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
            )
            .layer(middleware::from_fn_with_state(
                state.clone(),
                constrain_pair_dispatch,
            ));
        let response = app
            .oneshot(
                Request::get("/ordinary-failure")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(state.failures.load(std::sync::atomic::Ordering::Acquire), 0);
    }

    #[tokio::test]
    async fn reaper_skips_an_in_flight_pair_then_arms_a_bounded_close() {
        let temporary = tempfile::TempDir::new_in("/var/tmp").expect("temporary journal");
        let delay = Arc::new(RecordingDelay::default());
        let registry = PairingCarrierRegistry::new(delay.clone());
        let (_, state, close) = registry
            .admit(PairingAdmission::Direct)
            .expect("carrier admission");
        state
            .in_flight
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        registry.reap_closed_windows(temporary.path(), 0);
        tokio::task::yield_now().await;
        assert!(!*close.borrow(), "in-flight pairing survives the reaper");
        assert!(
            delay.0.lock().expect("delay recorder lock").is_empty(),
            "the reaper does not arm a deadline while a request is in flight"
        );
        state
            .in_flight
            .fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        registry.reap_closed_windows(temporary.path(), 0);
        tokio::task::yield_now().await;
        assert!(
            *close.borrow(),
            "idle pairing carrier closes after its bound"
        );
        assert_eq!(
            delay.0.lock().expect("delay recorder lock").as_slice(),
            &[PAIRING_CLOSE_DEADLINE],
            "the stale carrier gets one bounded route-refusal opportunity"
        );
    }

    #[tokio::test]
    async fn successful_pair_response_is_not_reaped_before_peer_closure() {
        let temporary = tempfile::TempDir::new_in("/var/tmp").expect("temporary journal");
        let registry = PairingCarrierRegistry::new(Arc::new(PendingDelay));
        let (_, state, close) = registry
            .admit(PairingAdmission::Direct)
            .expect("carrier admission");
        let held_lock = state.pair_lock.lock().await;
        let queued = state.clone();
        let dispatch = tokio::spawn(async move {
            queued
                .dispatch_pair(async { StatusCode::OK.into_response() })
                .await
        });

        tokio::task::yield_now().await;
        assert_eq!(
            state.in_flight.load(std::sync::atomic::Ordering::Acquire),
            1,
            "a request waiting for the pair lock is already in flight"
        );
        registry.reap_closed_windows(temporary.path(), 0);
        assert!(!*close.borrow(), "the reaper preserves the queued request");

        drop(held_lock);
        let _ = dispatch.await.expect("queued dispatch completes");
        registry.reap_closed_windows(temporary.path(), 0);
        assert!(
            !*close.borrow(),
            "the reaper preserves a successful response until its peer closes"
        );
    }
}

#[cfg(test)]
mod carrier_close_report_tests {
    use super::{
        CLIENT_DEFERRAL_LIMIT_MS, CarrierCloseContext, CarrierMeasure, CountingIo, Duration,
        Ordering, carrier_close_is_notable, carrier_close_line,
    };
    use spl_home::{CarrierClose, CarrierCounts};

    fn counts(close: CarrierClose, longest_gap_ms: Option<u64>) -> CarrierCounts {
        CarrierCounts {
            pings_answered: if longest_gap_ms.is_some() { 4 } else { 0 },
            current_gap_ms: longest_gap_ms,
            longest_gap_ms,
            close,
        }
    }

    #[test]
    fn an_ordinary_disconnect_is_not_notable() {
        // Every mobile client that backgrounds produces one of these. At warn
        // it would be a line per disconnect, forever.
        assert!(!carrier_close_is_notable(counts(
            CarrierClose::PeerEof { truncated: false },
            Some(800)
        )));
        assert!(!carrier_close_is_notable(counts(
            CarrierClose::LocalClose,
            Some(1_200)
        )));
    }

    #[test]
    fn a_carrier_nobody_pinged_is_not_notable() {
        // Relay-path carriers never ping. They must not read as silent.
        assert!(!carrier_close_is_notable(counts(
            CarrierClose::PeerEof { truncated: false },
            None
        )));
    }

    #[test]
    fn a_clean_ending_after_a_long_silence_is_notable() {
        assert!(carrier_close_is_notable(counts(
            CarrierClose::PeerEof { truncated: false },
            Some(CLIENT_DEFERRAL_LIMIT_MS)
        )));
    }

    #[test]
    fn a_silence_the_client_itself_would_tolerate_is_not_notable() {
        // Below the client's own deferral limit it would not have called the
        // path lost, so neither do we. A shorter bar fires on bulk uploads.
        assert!(!carrier_close_is_notable(counts(
            CarrierClose::PeerEof { truncated: false },
            Some(CLIENT_DEFERRAL_LIMIT_MS - 1)
        )));
    }

    #[test]
    fn an_abnormal_ending_is_notable_however_short_the_gap() {
        assert!(carrier_close_is_notable(counts(
            CarrierClose::PeerReadFailed,
            Some(5)
        )));
        assert!(carrier_close_is_notable(counts(
            CarrierClose::WriteFailed,
            None
        )));
    }

    #[test]
    fn an_unmeasured_close_keeps_the_line_it_always_had() {
        assert_eq!(
            carrier_close_line(None, counts(CarrierClose::PeerReadFailed, None), None),
            "paired-device carrier closed cid=- reason=PeerReadFailed answered=0 gap_ms=never longest_gap_ms=never"
        );
    }

    #[test]
    fn a_measured_close_appends_route_timing_and_traffic() {
        let context = CarrierCloseContext {
            peer: "via-relay".to_owned(),
            established_at: "2026-12-16T17:03:04.123Z".to_owned(),
            handshake_ms: 42,
            age_ms: 61_000,
            streams: 3,
            bytes_in_after_handshake: 517,
        };
        assert_eq!(
            carrier_close_line(
                None,
                counts(CarrierClose::PeerReadFailed, Some(900)),
                Some(&context)
            ),
            "paired-device carrier closed cid=- reason=PeerReadFailed answered=4 gap_ms=900 longest_gap_ms=900 \
             peer=via-relay established_at=2026-12-16T17:03:04.123Z handshake_ms=42 age_ms=61000 \
             streams=3 bytes_in_after_handshake=517"
        );
    }

    #[tokio::test]
    async fn only_bytes_read_after_the_snapshot_count_as_after_the_handshake() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let (mut peer, local) = tokio::io::duplex(64);
        let mut local = CountingIo::new(local);
        let mut buffer = [0_u8; 32];
        peer.write_all(b"handshake").await.expect("peer writes");
        local
            .read_exact(&mut buffer[..9])
            .await
            .expect("handshake bytes read");

        let handshake_started = std::time::Instant::now();
        let established = handshake_started + Duration::from_millis(250);
        let counter = local.counter();
        let mut measure = CarrierMeasure {
            handshake_started,
            established,
            established_wall: jiff::Timestamp::from_millisecond(1_797_440_584_123)
                .expect("timestamp"),
            snapshot: counter.load(Ordering::Acquire),
            counter,
            streams: 0,
        };
        let at_handshake = measure.close_context("192.0.2.7:50123", established);
        assert_eq!(at_handshake.bytes_in_after_handshake, 0);

        peer.write_all(b"after-tls").await.expect("peer writes");
        local
            .read_exact(&mut buffer[..9])
            .await
            .expect("post-handshake bytes read");
        // Writes are not reads; they must not count.
        local.write_all(b"reply").await.expect("local writes");
        measure.note_stream();
        measure.note_stream();

        let closed = measure.close_context(
            "192.0.2.7:50123",
            established + Duration::from_millis(1_500),
        );
        assert_eq!(
            closed,
            CarrierCloseContext {
                peer: "192.0.2.7:50123".to_owned(),
                established_at: "2026-12-16T17:03:04.123Z".to_owned(),
                handshake_ms: 250,
                age_ms: 1_500,
                streams: 2,
                bytes_in_after_handshake: 9,
            }
        );
    }
}
