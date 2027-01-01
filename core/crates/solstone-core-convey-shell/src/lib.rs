// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! # Native Convey shell design
//!
//! ## D1: product shape — shell library and journal-host process
//!
//! This crate owns the HTTP shell routes, their frozen reference contract, and
//! `run_convey`, which binds loopback listeners and drives the accept loop.
//! `solstone-core` only parses arguments and resolves the journal path. Like
//! `solstone-core-convey-http`, this server-shaped crate is excluded from the
//! iOS canary: phones are clients, never hosts.
//!
//! ## D2: session state is distinct from transport admission
//!
//! `solstone-core-convey-http::gate::require_access` admits the closed,
//! accept-time transport identity. `session::classify_session` instead models
//! journal onboarding as unestablished, established, or corrupt. These two
//! gates deliberately share neither type nor implementation.
//!
//! ## D3: named default-deny exemptions
//!
//! The session gate has a small enumerable exemption inventory for root assets
//! and unmatched paths. Every registered route is gated by default; app-local
//! static files are deliberately not top-level-static exemptions.
//!
//! ## D4: fixed native registry inventory
//!
//! The app definitions and Lucide mapping are compiled into this crate as a
//! fixed native inventory, and the build generates the same table into the
//! shell's script bundle, so a page caches it with the code. `/api/shell` names
//! which of those apps the router serves. The side rail's top group is home,
//! then the pins read from the journal on each `/api/shell` request, then more. The chat-bar
//! placeholder uses its stable default, not live state.
//!
//! ## D5: generated, dependency-free asset embedding
//!
//! `build.rs` emits auditable `include_bytes!` entries for the full top-level
//! static tree plus selected app workspace assets. It also concatenates the
//! shell page's stylesheets and scripts, unchanged and in order, into one file
//! each (`build-support/convey_shell_bundle.rs`), and gzips every compressible
//! dashboard file once, so no request spends a worker compressing it. This avoids a proc-macro asset crate
//! while retaining byte-identical source assets where appropriate; Thinking and Network use
//! intentionally shrunken crate-local copies.
//!
//! ## D6: every registry app is a native workspace
//!
//! Each app in the registry serves its own native routes. A bare `/app/{app}`
//! path for a registry app permanently redirects to `/app/{app}/`; any other
//! `/app/...` path no app route claims is the HTML 404 fallback.
//!
//! ## D7: host transport has one indispensable listener and one capability
//!
//! `serve` returns an error only when loopback cannot bind: local Convey is the
//! process's reason to exist. The paired-device door is independently useful
//! but optional, so it is always recorded as a [`DoorOutcome`] in the handle.
//! The `host` feature is defence in depth: `check-rust-ios` compiles this
//! crate for iOS, which is not a promise that an iOS app hosts Convey.
//!
//! ## D8: paired-device admission is connection-scoped and durable
//!
//! Each carrier receives a fresh verifier and identity cell, leaving room for
//! a second refusal-classification field. The door uses explicit mux limits
//! (documented beside their configuration): they constrain one carrier only,
//! never the uncapped population of carriers. Handshake admission fails closed;
//! after admission, only a definite `Present` removal closes a carrier, so a
//! transient unreadable ledger cannot discard otherwise unrecoverable material.
//! Server leaves are fresh with a 30-day residual lifetime; the pinned mTLS
//! client validates the CA fingerprint but not certificate validity.
//!
//! ## D9: Body store health and canonical entry paths
//!
//! The native Body store-health reader classifies a positive import claim
//! paired with an absent, unreadable, or empty aggregate as `Torn`; the
//! Python reference instead treats a missing aggregate as empty data and
//! answers 2xx. This diagnostic divergence is intentional during the
//! migration and is not owner-visible yet: the client is unchanged and the
//! five stub data routes still answer with a refusal.
//!
//! `/app/body` without its trailing slash reaches the generic app
//! catch-all, which permanently redirects to `/app/body/`. Every registry
//! app uses that same bare-path redirect; the slashed form is the native
//! shell entry point.

#[cfg(all(pseudo_locale_window, not(debug_assertions)))]
compile_error!("pseudo_locale_window must never be compiled into release builds");

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod browser_access;
#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod local_endpoint;
mod window_catalog;

#[cfg(feature = "host")]
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use std::path::Path as FsPath;
use std::path::PathBuf;
use std::sync::Arc;

#[cfg(feature = "host")]
use std::io;
#[cfg(feature = "host")]
use std::net::SocketAddr;
#[cfg(feature = "host")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(feature = "host")]
use std::time::Duration;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Path, RawQuery};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
#[cfg(feature = "host")]
use axum::routing::put;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;
use solstone_core_journal_config::{owner_zone, zone_label, zone_name};
#[cfg(feature = "host")]
use solstone_core_sol_link::DeviceDoorAuthorization;
#[cfg(feature = "host")]
use solstone_core_thinking::confidential::OperationRegistry;

#[cfg(feature = "host")]
mod agents_enable;
mod asset_cache;
#[cfg(test)]
mod asset_references;
pub mod assets;
#[cfg(all(feature = "host", feature = "journal-pds", not(target_os = "ios")))]
mod atmosphere;
#[cfg(feature = "host")]
pub mod authorization_gate;
mod badges;
mod body;
mod change_once;
mod clients;
#[cfg(feature = "host")]
mod dashboard_lock;
mod device_migration;
#[cfg(test)]
mod devices_source_retired;
#[cfg(test)]
#[allow(dead_code)]
pub(crate) mod test_log {
    use std::sync::{Mutex, MutexGuard, Once, OnceLock};
    use std::thread::ThreadId;

    struct CrateTestLogger;

    static LOGGER: CrateTestLogger = CrateTestLogger;
    static LOGGER_INIT: Once = Once::new();
    // Thread-scoped error records so concurrent tests read only their own errors.
    static ERRORS: OnceLock<Mutex<Vec<(ThreadId, String)>>> = OnceLock::new();
    // Serialized process-wide warning sink for multi-threaded async tests.
    static WARN_CAPTURE_LOCK: Mutex<()> = Mutex::new(());
    static WARN_SINK: OnceLock<Mutex<Option<Vec<String>>>> = OnceLock::new();

    impl log::Log for CrateTestLogger {
        fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
            metadata.level() <= log::Level::Warn
        }

        fn log(&self, record: &log::Record<'_>) {
            if !self.enabled(record.metadata()) {
                return;
            }
            let message = record.args().to_string();
            if record.level() == log::Level::Error {
                ERRORS
                    .get_or_init(|| Mutex::new(Vec::new()))
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push((std::thread::current().id(), message.clone()));
            }
            if let Some(sink) = WARN_SINK.get()
                && let Some(entries) = sink.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
            {
                entries.push(message);
            }
        }

        fn flush(&self) {}
    }

    fn ensure_installed() {
        LOGGER_INIT.call_once(|| {
            log::set_logger(&LOGGER).expect("install convey-shell test logger");
            log::set_max_level(log::LevelFilter::Warn);
        });
    }

    pub(crate) fn install_for_current_thread() {
        ensure_installed();
        let thread = std::thread::current().id();
        if let Some(errors) = ERRORS.get() {
            errors
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .retain(|(id, _)| *id != thread);
        }
    }

    pub(crate) fn current_thread_errors() -> Vec<String> {
        let thread = std::thread::current().id();
        ERRORS
            .get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|(id, _)| *id == thread)
            .map(|(_, message)| message.clone())
            .collect()
    }

    pub(crate) struct WarnCapture {
        _guard: MutexGuard<'static, ()>,
    }

    impl WarnCapture {
        pub(crate) fn take(&self) -> Vec<String> {
            let mut slot = WARN_SINK
                .get_or_init(|| Mutex::new(Some(Vec::new())))
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            slot.as_mut().map(std::mem::take).unwrap_or_default()
        }
    }

    impl Drop for WarnCapture {
        fn drop(&mut self) {
            if let Some(sink) = WARN_SINK.get() {
                *sink.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
    }

    pub(crate) fn capture_warnings() -> WarnCapture {
        ensure_installed();
        let guard = WARN_CAPTURE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut slot = WARN_SINK
            .get_or_init(|| Mutex::new(None))
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *slot = Some(Vec::new());
        drop(slot);
        WarnCapture { _guard: guard }
    }
}
#[cfg(feature = "host")]
mod door;
#[cfg(feature = "host")]
#[cfg(all(test, feature = "full-tests"))]
mod embedded_producer_tests;
mod entities;
mod export;
#[cfg(all(test, not(feature = "tiles-dev")))]
mod tiles_absent_tests;
#[cfg(feature = "tiles-dev")]
mod tiles_routes;
pub use export::prepared_export_path;
#[cfg(feature = "tiles-dev")]
pub use tiles_routes::register_tile_reader;
mod form_body_guard;
mod items;
mod kept_answer;
mod last_change;
#[cfg(feature = "host")]
mod link_health_cache;
#[cfg(feature = "host")]
mod local_network;
#[cfg(feature = "host")]
mod loopback_guard;
#[cfg(test)]
mod message_parts_tests;
#[cfg(feature = "host")]
mod network;
#[cfg(all(test, unix, feature = "host"))]
mod network_forget_tests;
#[cfg(feature = "host")]
mod network_status;
#[cfg(feature = "host")]
mod network_writes;
mod notifications;
#[cfg(feature = "host")]
mod owner_notices;
#[cfg(feature = "host")]
mod pair_window_manager;
#[cfg(feature = "host")]
mod paired_device;
mod pinned;
#[cfg(feature = "host")]
mod pinned_write;
pub mod recovery_drain;
pub mod recovery_watch;
pub mod registry;
mod relay_access;
mod relay_admission;
#[cfg(feature = "host")]
mod security_advisory;
#[cfg(feature = "host")]
mod service_handoffs;
#[cfg(feature = "host")]
pub mod session;
pub mod session_gate;
mod setup_host;
mod year;
mod year_threads;
pub use setup_host::PackagedSpeechSetup;
#[cfg(feature = "host")]
#[cfg(all(test, feature = "full-tests"))]
mod backup_answer_places_tests;
mod folder_segments;
mod folders_source;
pub mod open_link;
mod photos_library;
mod shared_sources;
#[cfg(test)]
mod shell_bundle_tests;
pub mod source_link;
mod sources_catalog;
mod speakers;
#[cfg(feature = "test-hooks")]
pub mod speakers_attribution;
#[cfg(not(feature = "test-hooks"))]
mod speakers_attribution;
mod speakers_calendar;
mod speakers_cli_discovery;
mod speakers_cli_entities;
mod speakers_cli_maintenance;
mod speakers_cli_owner;
mod speakers_cli_reads;
mod speakers_discovery;
mod speakers_discovery_write;
mod speakers_dismissals;
mod speakers_known;
mod speakers_media;
mod speakers_npz;
mod speakers_owner;
#[cfg(feature = "test-hooks")]
pub mod speakers_owner_write;
#[cfg(not(feature = "test-hooks"))]
mod speakers_owner_write;
mod speakers_quality;
mod speakers_review;
mod speakers_source;
mod sse;
#[cfg(test)]
mod status_mark;
mod system;
#[cfg(feature = "host")]
mod thinking;
#[cfg(all(test, feature = "full-tests"))]
mod thinking_chatgpt_route_tests;
mod thinking_install;
pub use thinking_install::{
    prepare_mobile_local_installer, request_stop_mobile_local_installer,
    stop_mobile_local_installer,
};
#[cfg(feature = "host")]
mod thinking_pace;
#[cfg(feature = "host")]
mod thinking_sol_reads;
#[cfg(all(test, feature = "host"))]
mod thinking_sol_reads_contract;
mod timing;
mod weekly_heads_up;
#[cfg(feature = "host")]
mod windows_firewall;
#[cfg(feature = "host")]
pub use agents_enable::{SmeOperationsOverride, SmePoll, SmePollOutcome, SmeRuntimeOverride};
#[cfg(feature = "host")]
pub use network_writes::{
    FreePrivateNetworkOverride, FreeSplRuntimeOverride, HostLabelOverride,
    NetworkOperationsOverride, RenewalWake, SplDisableFailureOverride, SplEnrollment, SplPoll,
    SplPollOutcome, SplRuntimeOverride,
};
#[cfg(feature = "host")]
pub use thinking::{
    AccessClientHandle, AccessSnapshot, ConfidentialAccess, ConfidentialPoll,
    ConfidentialRuntimeOverride, EndpointCheckOverride, PollOutcome,
};

use assets::lookup;
use registry::{ShellPayload, served_app, shell_payload, shell_payload_with_agents};

/// Journal filesystem root shared with converted app route handlers.
#[derive(Clone)]
pub(crate) struct JournalRoot(pub PathBuf);

/// Optional fixed display clock for standalone read-only serving.
#[derive(Clone, Copy)]
pub(crate) struct FixedClock(pub(crate) Option<jiff::Timestamp>);

/// Optional hosted-generation provenance carried to handlers that launch a
/// service-like helper. Unhosted Convey keeps the existing ordinary path.
#[derive(Clone)]
pub(crate) struct HostedLaunchContext(
    pub(crate) Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
);

#[cfg(windows)]
#[derive(Clone)]
pub(crate) struct DiscoveryGenerationContext(pub solstone_core_system::process::ChildLaunchContext);

/// Reason the paired-device door was not made available at startup.
#[cfg(feature = "host")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoorWithheldReason {
    JournalUnavailable,
    Unestablished,
    Corrupt,
    CommittedIdentityUnavailable,
}

/// Observable paired-device door startup outcome.
#[cfg(feature = "host")]
#[derive(Debug)]
pub enum DoorOutcome {
    Bound(SocketAddr),
    BindFailed { port: u16, source: io::Error },
    Withheld(DoorWithheldReason),
}

/// Inputs to the host listener lifecycle. The router is deliberately prebuilt.
#[cfg(feature = "host")]
pub struct ConveyServeOptions {
    pub journal_root: PathBuf,
    pub loopback_port: u16,
    pub door_port: u16,
    pub handshake_timeout: Duration,
    pub stream_stall_timeout: Duration,
    pub router: Router,
    pub carrier_loop_iterations: Arc<AtomicU64>,
    pub handshake_authorization_read_ticks: Arc<AtomicU64>,
}

/// Live host listener set. Call [`Self::shutdown`] in test and embedded lifecycles.
#[cfg(feature = "host")]
pub struct ConveyServeHandle {
    loopback_ipv4: SocketAddr,
    loopback_ipv6: SocketAddr,
    door_outcome: DoorOutcome,
    door: Arc<door::DoorLifecycle>,
    loopback_task: tokio::task::JoinHandle<()>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    owner_socket: Option<local_endpoint::OwnerSocket>,
    link_health_task: tokio::task::JoinHandle<()>,
    weekly_heads_up_task: tokio::task::JoinHandle<()>,
    local_network_task: tokio::task::JoinHandle<()>,
    service_token_renewal_task: tokio::task::JoinHandle<()>,
    sign_in_holder_task: tokio::task::JoinHandle<()>,
}

#[cfg(feature = "host")]
impl ConveyServeHandle {
    pub fn loopback_ipv4_addr(&self) -> SocketAddr {
        self.loopback_ipv4
    }
    pub fn loopback_ipv6_addr(&self) -> SocketAddr {
        self.loopback_ipv6
    }
    pub fn door_outcome(&self) -> &DoorOutcome {
        &self.door_outcome
    }
    /// Latest door bind, including a door that opened after first-run finalize.
    pub fn live_door_addr(&self) -> Option<SocketAddr> {
        self.door.bound_addr()
    }
    pub fn shutdown(&self) {
        self.loopback_task.abort();
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        if let Some(socket) = &self.owner_socket {
            socket.shutdown();
        }
        self.door.shutdown();
        self.link_health_task.abort();
        self.weekly_heads_up_task.abort();
        self.local_network_task.abort();
        self.service_token_renewal_task.abort();
        self.sign_in_holder_task.abort();
    }

    /// Signal shutdown and wait for the paired listener to release the journal.
    pub async fn shutdown_and_join_door(self) {
        self.shutdown();
        self.door.shutdown_and_wait().await;
    }

    pub async fn stop_authorization_refresh(&mut self) {
        self.door.stop_authorization_refresh().await;
    }
    /// Testable lifecycle control for proving request-level confinement does
    /// not depend on the background pairing reaper.
    pub async fn stop_pairing_reaper(&mut self) {
        self.door.stop_pairing_reaper().await;
    }
    /// Test-visible equivalent of the cap-refusal log line.
    pub fn pairing_cap_refusals(&self) -> u64 {
        self.door.pairing_cap_refusals()
    }
    pub async fn await_forever(self) -> ! {
        std::future::pending().await
    }
}

/// Failure to establish the indispensable loopback listener.
#[cfg(feature = "host")]
#[derive(Debug)]
pub enum ConveyServeError {
    LoopbackBind { port: u16, source: io::Error },
    PairingWindowCleanup(solstone_core_sol_link::pairing::nonces::NonceStoreError),
    EmbeddedRoot(solstone_core_journal_io::JournalRootError),
    EmbeddedPayload(String),
}

#[cfg(feature = "host")]
impl std::fmt::Display for ConveyServeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LoopbackBind { port, source } => write!(
                formatter,
                "could not bind loopback port {port}: {source}. convey may already be running, including under another login. the default port is shared across logins"
            ),
            Self::EmbeddedPayload(error) => write!(formatter, "embedded payload: {error}"),
            Self::EmbeddedRoot(error) => write!(formatter, "embedded journal root: {error}"),
            Self::PairingWindowCleanup(error) => {
                write!(
                    formatter,
                    "could not retire stale relay pairing windows: {error}"
                )
            }
        }
    }
}

#[cfg(feature = "host")]
impl std::error::Error for ConveyServeError {}

/// App-owned serving lifecycle. There is no unauthenticated loopback listener:
/// local owner requests must arrive through the embedding app's private IPC.
#[cfg(feature = "host")]
pub struct EmbeddedConveyHandle {
    owner_router: Router,
    service_handoffs: Arc<service_handoffs::ServiceHandoffs>,
    door: Arc<door::DoorLifecycle>,
    door_recovery: recovery_drain::RecoveryHooks,
    local_network_task: tokio::task::JoinHandle<()>,
    link_health_task: tokio::task::JoinHandle<()>,
    service_token_renewal_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    weekly_heads_up_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    location_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    sign_in_holder_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    speech_pack_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    speech_pack_service:
        Option<Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    ocr_pack_task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    ocr_pack_service: Option<Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>>,
    renewal_shutdown: tokio::sync::watch::Sender<bool>,
    backup_deps: solstone_core_backup_web::BackupWebDeps,
    /// The journal whose calendar background work this handle retires.
    calendar_root: Arc<solstone_core_journal_io::JournalRoot>,
}

/// Clone-only stop signal; task and runtime ownership remains in the serving handle.
#[cfg(feature = "host")]
#[derive(Clone)]
pub struct EmbeddedConveyStop {
    door: Arc<door::DoorLifecycle>,
    local_network: Option<tokio::task::AbortHandle>,
    link_health: Option<tokio::task::AbortHandle>,
    renewal: tokio::sync::watch::Sender<bool>,
}

/// Publish cancellation before exposing the embedded listener. The callback
/// receives signals only; the constructor retains the actual serving owner.
#[cfg(feature = "host")]
pub struct EmbeddedStartup {
    pub packaged_speech: Option<Arc<dyn PackagedSpeechSetup>>,
    pub brain_startup: Option<Arc<solstone_core_callosum::BrainStartupCapture>>,
    pub backup_offload_dispatch: Option<solstone_core_backup_web::OffloadDispatchProbe>,
    pub backup_verification: Option<solstone_core_backup_web::VerificationSubmitter>,
    pub settings_sync: Option<solstone_core_settings_web::SourceSyncDelegate>,
    pub cancelled: Arc<dyn Fn() -> bool + Send + Sync>,
    pub stop_ready: Arc<
        dyn Fn(EmbeddedConveyStop, solstone_core_backup_web::BackupRouteLifetime) + Send + Sync,
    >,
}

#[cfg(feature = "host")]
impl EmbeddedConveyStop {
    /// Close ingress and request support-task cancellation without joining.
    pub fn request_stop(&self) {
        if let Some(task) = &self.local_network {
            task.abort();
        }
        if let Some(task) = &self.link_health {
            task.abort();
        }
        self.renewal.send_replace(true);
        self.door.shutdown();
    }
}

#[cfg(feature = "host")]
impl EmbeddedConveyHandle {
    pub fn stop_handle(&self) -> EmbeddedConveyStop {
        EmbeddedConveyStop {
            door: Arc::clone(&self.door),
            local_network: Some(self.local_network_task.abort_handle()),
            link_health: Some(self.link_health_task.abort_handle()),
            renewal: self.renewal_shutdown.clone(),
        }
    }

    /// Share the exact operation ownership used by the embedded Home and backup routes.
    pub fn backup_dependencies(&self) -> solstone_core_backup_web::BackupWebDeps {
        self.backup_deps.clone()
    }

    /// Execute a request already admitted by the embedding app's owner boundary.
    /// Never expose this method through a network listener or public IPC endpoint.
    pub async fn request_owner(
        &self,
        mut request: axum::http::Request<axum::body::Body>,
    ) -> axum::response::Response {
        use solstone_core_convey_http::identity::AccessBasis;
        use tower::ServiceExt;
        request.extensions_mut().insert(AccessBasis::Localhost);
        self.owner_router.clone().oneshot(request).await.unwrap()
    }

    pub fn live_door_addr(&self) -> Option<SocketAddr> {
        self.door.bound_addr()
    }

    pub fn shutdown(&self) {
        self.stop_handle().request_stop();
    }

    /// Stop app-owned services and join any active token renewal before the
    /// embedding app releases its journal or runtime.
    pub async fn shutdown_and_wait(&self) {
        self.shutdown();
        self.service_handoffs.join().await;
        self.door.shutdown_and_wait().await;
        self.door_recovery.clear();
        join_embedded_renewal(&self.service_token_renewal_task).await;
        join_embedded_renewal(&self.weekly_heads_up_task).await;
        join_embedded_renewal(&self.location_task).await;
        join_embedded_renewal(&self.sign_in_holder_task).await;
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        {
            join_embedded_renewal(&self.speech_pack_task).await;
            if let Some(service) = self.speech_pack_service.clone() {
                let _ = tokio::task::spawn_blocking(move || {
                    service.shutdown_and_join_bounded(Duration::from_secs(3));
                })
                .await;
            }
            if let Some(service) = self.ocr_pack_service.clone() {
                // Request transfer cancellation BEFORE awaiting ocr_pack_task so a slow or
                // stalled HTTP transfer never blocks app shutdown.
                let svc_cancel = Arc::clone(&service);
                let _ = tokio::task::spawn_blocking(move || {
                    svc_cancel.request_cancel_for_shutdown();
                })
                .await;
            }
            {
                let mut task_slot = self.ocr_pack_task.lock().await;
                if let Some(task) = task_slot.as_mut()
                    && tokio::time::timeout(Duration::from_secs(3), &mut *task)
                        .await
                        .is_err()
                {
                    task.abort();
                }
                task_slot.take();
            }
            if let Some(service) = self.ocr_pack_service.clone() {
                let _ = tokio::task::spawn_blocking(move || {
                    service.shutdown_and_join_bounded(Duration::from_secs(3));
                })
                .await;
            }
        }
        // The transcript calendar folds days on its own threads, each taking
        // the journal. Stop and join them here so none can run after the
        // embedding app releases its journal.
        let calendar_root = Arc::clone(&self.calendar_root);
        let _ = tokio::task::spawn_blocking(move || {
            solstone_core_transcripts_web::retire_calendar_root(&calendar_root);
        })
        .await;
    }
}

#[cfg(feature = "host")]
async fn join_embedded_renewal(slot: &tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>) {
    // Retain ownership across a cancelled waiter, and make concurrent waiters
    // observe completion rather than an empty slot while work is still active.
    let mut task = slot.lock().await;
    if let Some(task) = task.as_mut() {
        let _ = task.await;
    }
    task.take();
}

#[cfg(feature = "host")]
impl Drop for EmbeddedConveyHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Serve the existing authenticated device protocol inside an app process.
/// Setup, pairing, authorization, revocation and route semantics are shared
/// with desktop Convey; only the local owner transport is supplied by the app.
#[cfg(feature = "host")]
pub async fn bind_embedded_device_door(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    bind_embedded_with_dependencies(journal_root, address, None, None, None, import_route).await
}

#[cfg(feature = "host")]
pub async fn bind_embedded_device_door_with_payload(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    payload_root: PathBuf,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    bind_embedded_with_dependencies(
        journal_root,
        address,
        Some(payload_root),
        None,
        None,
        import_route,
    )
    .await
}

/// The host supplies the routes and their read-only counter together.
/// A shell without the endpoint has no dependency on its suggestion store.
pub struct AgentViews {
    pub routes: Router,
    pub pending: fn(&FsPath) -> Option<usize>,
}

#[cfg(test)]
fn test_agent_views() -> AgentViews {
    AgentViews {
        routes: Router::new(),
        pending: solstone_core_mcp_endpoint::suggestions::owner::pending_suggestion_count,
    }
}

/// Compose app-owned routes using the same optional agent owner surface as the
/// desktop host. The device authorization gate still admits every network call.
#[cfg(feature = "host")]
pub async fn bind_embedded_device_door_with_routes(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    payload_root: Option<PathBuf>,
    agents_routes: AgentViews,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    bind_embedded_with_dependencies(
        journal_root,
        address,
        payload_root,
        Some(agents_routes),
        None,
        import_route,
    )
    .await
}

#[cfg(feature = "host")]
pub async fn bind_embedded_device_door_with_routes_and_startup(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    payload_root: Option<PathBuf>,
    agents_routes: AgentViews,
    startup: EmbeddedStartup,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    bind_embedded_with_dependencies(
        journal_root,
        address,
        payload_root,
        Some(agents_routes),
        Some(startup),
        import_route,
    )
    .await
}

/// Compose native backup routes and the door using the app's actual retained root.
#[cfg(feature = "host")]
pub async fn bind_embedded_device_door_with_root(
    root: Arc<solstone_core_journal_io::JournalRoot>,
    address: std::net::SocketAddrV4,
    payload_root: Option<PathBuf>,
    agents_routes: AgentViews,
    startup: EmbeddedStartup,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    root.revalidate_canonical_binding()
        .map_err(ConveyServeError::EmbeddedRoot)?;
    let journal_root = root.canonical_path().to_path_buf();
    let roots = payload_root
        .map(|payload| thinking_sol_reads::TalentRoots::from_payload_root(&payload))
        .transpose()
        .map_err(ConveyServeError::EmbeddedPayload)?;
    let mut backup_deps = solstone_core_backup_web::BackupWebDeps::with_root(root.clone())
        .map_err(ConveyServeError::EmbeddedRoot)?;
    backup_deps.verification_submitter = startup.backup_verification.clone();
    backup_deps.offload_dispatch_probe = startup.backup_offload_dispatch.clone();
    let speech_bundle = SpeechShellBundle::production_host(&journal_root, false);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_speech = speech_bundle.live_service.clone();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_ocr = speech_bundle.live_ocr.clone();
    let app = router_with_roots_and_options(
        journal_root.clone(),
        None,
        Some(agents_routes),
        roots,
        Some(backup_deps.clone()),
        import_route,
        startup.packaged_speech.clone(),
        None,
        false,
        speech_bundle,
    );
    root.revalidate_canonical_binding()
        .map_err(ConveyServeError::EmbeddedRoot)?;
    bind_embedded_router(
        journal_root,
        address,
        app,
        backup_deps,
        Some(startup),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_speech,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_ocr,
    )
    .await
}

#[cfg(feature = "host")]
async fn bind_embedded_with_dependencies(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    payload_root: Option<PathBuf>,
    agents_routes: Option<AgentViews>,
    startup: Option<EmbeddedStartup>,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    let roots = payload_root
        .map(|payload| thinking_sol_reads::TalentRoots::from_payload_root(&payload))
        .transpose()
        .map_err(ConveyServeError::EmbeddedPayload)?;
    let mut backup_deps = solstone_core_backup_web::BackupWebDeps::new(journal_root.clone());
    backup_deps.verification_submitter =
        startup.as_ref().and_then(|s| s.backup_verification.clone());
    backup_deps.offload_dispatch_probe = startup
        .as_ref()
        .and_then(|s| s.backup_offload_dispatch.clone());
    let speech_bundle = SpeechShellBundle::production_host(&journal_root, false);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_speech = speech_bundle.live_service.clone();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_ocr = speech_bundle.live_ocr.clone();
    let app = router_with_roots_and_options(
        journal_root.clone(),
        None,
        agents_routes,
        roots,
        Some(backup_deps.clone()),
        import_route,
        startup
            .as_ref()
            .and_then(|startup| startup.packaged_speech.clone()),
        None,
        false,
        speech_bundle,
    );
    bind_embedded_router(
        journal_root,
        address,
        app,
        backup_deps,
        startup,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_speech,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_ocr,
    )
    .await
}

#[cfg(feature = "host")]
#[allow(clippy::too_many_arguments)]
async fn bind_embedded_router(
    journal_root: PathBuf,
    address: std::net::SocketAddrV4,
    app: Router,
    backup_deps: solstone_core_backup_web::BackupWebDeps,
    startup: Option<EmbeddedStartup>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))] live_speech: Option<
        Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>,
    >,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))] live_ocr: Option<
        Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>,
    >,
) -> Result<EmbeddedConveyHandle, ConveyServeError> {
    use solstone_core_sol_link::ledger::AuthorizedClientsRead;
    use tokio::sync::watch;

    let binding = backup_deps
        .retained_root()
        .map_err(ConveyServeError::EmbeddedRoot)?;
    let calendar_root = Arc::clone(&binding);
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let population = door::DoorLifecycle::reserve_root(&journal_root, address.port())?;
    let relay_admissions = relay_admission::admission_registry_for(&journal_root);
    relay_admissions.clear();
    if !solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(&journal_root)
    {
        #[cfg(unix)]
        solstone_core_sol_link::pairing::nonces::NonceStore::cancel_all_relay_windows_bound(
            Arc::clone(&binding),
            pair_window_manager::unix_seconds(),
        )
        .map_err(ConveyServeError::PairingWindowCleanup)?;
        #[cfg(windows)]
        pair_window_manager::cleanup_relay_windows_on_startup(
            &journal_root,
            pair_window_manager::unix_seconds(),
        )
        .map_err(ConveyServeError::PairingWindowCleanup)?;
    }
    let (sender, receiver) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let cache: link_health_cache::RelayHealthCacheStore = Arc::new(std::sync::Mutex::new(None));
    let renewal_status = solstone_core_spl::RenewalStatusStore::new();
    let renewal_wake = Arc::new(tokio::sync::Notify::new());
    let (renewal_shutdown, renewal_stop) = tokio::sync::watch::channel(false);
    let service_handoffs = Arc::new(service_handoffs::ServiceHandoffs::new(
        Arc::clone(&binding),
        Some(renewal_stop.clone()),
    ));
    let cancelled = startup
        .as_ref()
        .map(|startup| Arc::clone(&startup.cancelled))
        .unwrap_or_else(|| Arc::new(|| false));
    let admission = EmbeddedAdmission {
        stopped: renewal_stop.clone(),
        cancelled,
    };
    let app = match startup
        .as_ref()
        .and_then(|startup| startup.settings_sync.clone())
    {
        Some(delegate) => app.layer(Extension(delegate)),
        None => app,
    };
    let router = app
        .layer(Extension(Arc::clone(&service_handoffs)))
        .layer(Extension(cache.clone()))
        .layer(Extension(renewal_status.clone()))
        .layer(Extension(network_writes::RenewalWake(Arc::clone(
            &renewal_wake,
        ))))
        .layer(axum::middleware::from_fn_with_state(
            admission.clone(),
            embedded_admission_gate,
        ));
    let door_router = authorization_gate::authorized_router_with_router(
        router.clone(),
        journal_root.clone(),
        receiver,
    );
    let service_root = journal_root.clone();
    let door = door::DoorLifecycle::with_target_use(
        door::DoorStartOptions {
            journal_root,
            port: address.port(),
            network_ipv4: Some(*address.ip()),
            handshake_timeout: Duration::from_secs(10),
            stream_stall_timeout: Duration::from_secs(60),
            router: door_router
                .into_inner()
                .layer(axum::middleware::from_fn_with_state(
                    binding.clone(),
                    embedded_root_gate,
                )),
            carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
            authorization_sender: sender,
            relay_admissions,
        },
        backup_deps.target_use_owner(),
    );
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    door.adopt(population);
    let pause_door = Arc::clone(&door);
    let resume_door = Arc::clone(&door);
    let pause_runtime = tokio::runtime::Handle::current();
    let resume_runtime = pause_runtime.clone();
    let door_recovery = recovery_drain::register_recovery_hooks(
        "paired-device-door",
        Arc::clone(&binding),
        move |journal| pause_runtime.block_on(pause_door.pause_for_recovery(journal)),
        move |journal| resume_runtime.block_on(resume_door.resume_after_recovery(journal)),
    );
    let owner_router = router
        .merge(local_network::routes(door.clone()))
        .layer(axum::middleware::from_fn_with_state(
            door.clone(),
            door::open_after_finalize,
        ))
        .layer(axum::middleware::from_fn_with_state(
            binding.clone(),
            embedded_root_gate,
        ))
        .layer(axum::middleware::from_fn_with_state(
            admission.clone(),
            embedded_admission_gate,
        ));
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let owner_router = owner_router
        .layer(Extension(Arc::downgrade(&door)))
        .layer(Extension(door::RemovalContext::owner(&door)));
    // Only the private owner rail receives the retained prefix. Paired device
    // routes above retain their existing ordinary event behavior and admission.
    let owner_router = match startup
        .as_ref()
        .and_then(|startup| startup.brain_startup.clone())
    {
        Some(capture) => owner_router.layer(Extension(capture)),
        None => owner_router,
    };
    if let Some(startup) = &startup {
        (startup.stop_ready)(
            EmbeddedConveyStop {
                door: Arc::clone(&door),
                local_network: None,
                link_health: None,
                renewal: renewal_shutdown.clone(),
            },
            backup_deps.lifetime(),
        );
    }
    let _ = door.ensure_started().await;
    let local_network_task = tokio::spawn(local_network::watch(door.clone()));
    system::start_update_check(service_root.clone());
    security_advisory::start(service_root.clone());
    let (link_health_task, service_token_renewal_task) = start_relay_health_tasks(
        service_root.clone(),
        cache,
        renewal_status,
        renewal_wake,
        Some((Arc::clone(&binding), renewal_stop.clone())),
    );
    let producer_root = Arc::clone(&binding);
    let producer_active: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || {
        !*admission.stopped.borrow()
            && !(admission.cancelled)()
            && binding.revalidate_canonical_binding().is_ok()
    });
    let push_portal = std::env::var("SERVICES_PORTAL_URL")
        .unwrap_or_else(|_| agents_enable::DEFAULT_PORTAL_URL.to_owned())
        .trim_end_matches('/')
        .to_owned();
    let weekly_heads_up_task =
        tokio::spawn(weekly_heads_up::subscribe_weekly_heads_up_until_stopped(
            Arc::clone(&producer_root),
            push_portal.clone(),
            renewal_stop.clone(),
            Arc::clone(&producer_active),
        ));
    // The running journal holds mail sign-ins a computer with no key store
    // keeps only in memory.
    let sign_in_holder_task = solstone_core_settings_web::start_sign_in_holder(
        service_root.clone(),
        Some(renewal_stop.clone()),
        owner_notices::mail_keyring(service_root.clone(), push_portal, producer_active.clone()),
    );
    let location_recovery =
        recovery_watch::RecoveryWatch::new("map-maintenance", Arc::clone(&producer_root));
    let location_changes = location_recovery.subscribe();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let speech_pack_stop = renewal_stop.clone();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let ocr_pack_stop = renewal_stop.clone();
    let location_task = tokio::spawn(async move {
        let _recovery = location_recovery;
        solstone_core_map_web::run_maintenance_until_stopped(
            producer_root,
            renewal_stop,
            producer_active,
            location_changes,
        )
        .await;
    });
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let speech_pack_task = live_speech.as_ref().map(|service| {
        tokio::spawn(speech_pack_coordinator_task(
            Arc::clone(service),
            speech_pack_stop,
        ))
    });
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let ocr_pack_task = live_ocr.as_ref().map(|service| {
        tokio::spawn(ocr_pack_coordinator_task(
            Arc::clone(service),
            ocr_pack_stop,
        ))
    });
    let handle = EmbeddedConveyHandle {
        service_handoffs,
        owner_router,
        door,
        door_recovery,
        local_network_task,
        link_health_task,
        service_token_renewal_task: tokio::sync::Mutex::new(Some(service_token_renewal_task)),
        weekly_heads_up_task: tokio::sync::Mutex::new(Some(weekly_heads_up_task)),
        location_task: tokio::sync::Mutex::new(Some(location_task)),
        sign_in_holder_task: tokio::sync::Mutex::new(Some(sign_in_holder_task)),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        speech_pack_task: tokio::sync::Mutex::new(speech_pack_task),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        speech_pack_service: live_speech,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        ocr_pack_task: tokio::sync::Mutex::new(ocr_pack_task),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        ocr_pack_service: live_ocr,
        renewal_shutdown,
        backup_deps,
        calendar_root,
    };
    if *handle.renewal_shutdown.borrow()
        || startup
            .as_ref()
            .is_some_and(|startup| (startup.cancelled)())
    {
        handle.shutdown();
    }
    if let Some(startup) = startup {
        (startup.stop_ready)(handle.stop_handle(), handle.backup_deps.lifetime());
    }
    Ok(handle)
}

#[cfg(feature = "host")]
#[derive(Clone)]
struct EmbeddedAdmission {
    stopped: tokio::sync::watch::Receiver<bool>,
    cancelled: Arc<dyn Fn() -> bool + Send + Sync>,
}

#[cfg(feature = "host")]
async fn embedded_admission_gate(
    axum::extract::State(admission): axum::extract::State<EmbeddedAdmission>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if *admission.stopped.borrow() || (admission.cancelled)() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error":"server_stopping"})),
        )
            .into_response();
    }
    next.run(request).await
}

#[cfg(feature = "host")]
async fn embedded_root_gate(
    axum::extract::State(root): axum::extract::State<Arc<solstone_core_journal_io::JournalRoot>>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if root.revalidate_canonical_binding().is_err() {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(serde_json::json!({"error":"journal_root_changed"})),
        )
            .into_response();
    }
    next.run(request).await
}

#[cfg(feature = "host")]
fn start_relay_health_tasks(
    journal_root: PathBuf,
    cache: link_health_cache::RelayHealthCacheStore,
    renewal_status: solstone_core_spl::RenewalStatusStore,
    renewal_wake: Arc<tokio::sync::Notify>,
    embedded: Option<(
        Arc<solstone_core_journal_io::JournalRoot>,
        tokio::sync::watch::Receiver<bool>,
    )>,
) -> (tokio::task::JoinHandle<()>, tokio::task::JoinHandle<()>) {
    let link_health_task = tokio::spawn(link_health_cache::subscribe_relay_health(
        journal_root.clone(),
        cache.clone(),
        Some(Arc::clone(&renewal_wake)),
    ));
    let renewal_health_cache = cache.clone();
    let renewal_config = solstone_core_spl::RenewalConfig::production(
        journal_root.clone(),
        Arc::new(move || {
            let cache = renewal_health_cache
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
                .unwrap_or(0);
            link_health_cache::service_token_health_from_cache(cache.as_ref(), now_ms)
        }),
    )
    .with_status_store(renewal_status)
    .with_wake(renewal_wake);
    let service_token_renewal_task = match embedded {
        Some((root, shutdown)) => tokio::spawn(
            solstone_core_spl::run_embedded_service_token_renewal(root, renewal_config, shutdown),
        ),
        None => solstone_core_spl::spawn_service_token_renewal(renewal_config),
    };
    (link_health_task, service_token_renewal_task)
}

/// Bind loopback and, when available, the paired-device door.
///
/// The loopback port is machine-wide and shared across logins. A second copy,
/// including one started under another login, must fail this bind rather than
/// isolate per user.
#[cfg(feature = "host")]
pub async fn serve(options: ConveyServeOptions) -> Result<ConveyServeHandle, ConveyServeError> {
    use solstone_core_sol_link::ledger::AuthorizedClientsRead;
    use tokio::sync::watch;

    let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let door_router = authorization_gate::DoorRouter::unconfined(options.router.clone());
    bind_with_authorization(options, door_router, authorization_sender).await
}

#[cfg(feature = "host")]
pub async fn bind_with_authorization(
    options: ConveyServeOptions,
    door_router: authorization_gate::DoorRouter,
    authorization_sender: tokio::sync::watch::Sender<DeviceDoorAuthorization>,
) -> Result<ConveyServeHandle, ConveyServeError> {
    use solstone_core_convey_http::listener::bind_loopback;

    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let population =
        door::DoorLifecycle::reserve_root(&options.journal_root, options.loopback_port)?;
    let relay_admissions = relay_admission::admission_registry_for(&options.journal_root);
    relay_admissions.clear();
    pair_window_manager::cleanup_relay_windows_on_startup(
        &options.journal_root,
        pair_window_manager::unix_seconds(),
    )
    .map_err(ConveyServeError::PairingWindowCleanup)?;

    let listeners = bind_loopback(options.loopback_port)
        .await
        .map_err(|source| ConveyServeError::LoopbackBind {
            port: options.loopback_port,
            source,
        })?;
    let loopback_ipv4 = listeners
        .ipv4_addr()
        .map_err(|source| ConveyServeError::LoopbackBind {
            port: options.loopback_port,
            source,
        })?;
    let loopback_ipv6 = listeners
        .ipv6_addr()
        .map_err(|source| ConveyServeError::LoopbackBind {
            port: options.loopback_port,
            source,
        })?;
    let link_health_cache = std::sync::Arc::new(std::sync::Mutex::new(None));
    let renewal_status = solstone_core_spl::RenewalStatusStore::new();
    let renewal_wake = Arc::new(tokio::sync::Notify::new());
    let (link_health_task, service_token_renewal_task) = start_relay_health_tasks(
        options.journal_root.clone(),
        link_health_cache.clone(),
        renewal_status.clone(),
        Arc::clone(&renewal_wake),
        None,
    );
    let push_portal = std::env::var("SERVICES_PORTAL_URL")
        .unwrap_or_else(|_| agents_enable::DEFAULT_PORTAL_URL.to_owned())
        .trim_end_matches('/')
        .to_owned();
    let weekly_heads_up_task = tokio::spawn(weekly_heads_up::subscribe_weekly_heads_up(
        options.journal_root.clone(),
        push_portal.clone(),
    ));
    // The running journal holds mail sign-ins a computer with no key store
    // keeps only in memory.
    let sign_in_holder_task = solstone_core_settings_web::start_sign_in_holder(
        options.journal_root.clone(),
        None,
        owner_notices::mail_keyring(options.journal_root.clone(), push_portal, Arc::new(|| true)),
    );
    let door = door::DoorLifecycle::new(door::DoorStartOptions {
        journal_root: options.journal_root.clone(),
        port: options.door_port,
        network_ipv4: None,
        handshake_timeout: options.handshake_timeout,
        stream_stall_timeout: options.stream_stall_timeout,
        router: door_router
            .into_inner()
            .layer(Extension(link_health_cache.clone()))
            .layer(Extension(renewal_status.clone()))
            .layer(Extension(network_writes::RenewalWake(Arc::clone(
                &renewal_wake,
            )))),
        carrier_loop_iterations: options.carrier_loop_iterations,
        handshake_authorization_read_ticks: options.handshake_authorization_read_ticks,
        authorization_sender,
        relay_admissions,
    });
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    door.adopt(population);
    let loopback_router = options
        .router
        .clone()
        .merge(local_network::routes(door.clone()))
        .layer(Extension(link_health_cache))
        .layer(Extension(renewal_status))
        .layer(Extension(network_writes::RenewalWake(renewal_wake)))
        .layer(axum::middleware::from_fn_with_state(
            door.clone(),
            door::open_after_finalize,
        ));
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let loopback_router = loopback_router
        .layer(Extension(Arc::downgrade(&door)))
        .layer(Extension(door::RemovalContext::owner(&door)));
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let (loopback_router, owner_socket) = {
        let programs = local_endpoint::TcpPrograms::default();
        let socket_path = solstone_core_local_endpoint::socket_for_journal(&options.journal_root)
            .unwrap_or_else(|error| {
                log::warn!("journal socket path unavailable; keeping TCP access: {error}");
                None
            });
        let record = local_endpoint::runtime_record(
            &options.journal_root,
            loopback_ipv4.port(),
            socket_path.as_deref(),
        );
        let live_record = Arc::new(std::sync::Mutex::new(record.clone()));
        let access =
            browser_access::BrowserAccess::load(&options.journal_root, loopback_ipv4.port());
        let router = loopback_router
            .merge(local_endpoint::routes(
                programs.clone(),
                live_record.clone(),
            ))
            .merge(browser_access::setting_routes(access.clone()));
        // Before the two ways in part, so that they share the names.
        let router = change_once::apply(router);
        // Minting a link is the socket's alone: only the owner's account reaches it.
        let socket_router = router
            .clone()
            .merge(browser_access::socket_routes(access.clone()));
        #[cfg(all(
            any(target_os = "linux", target_os = "macos"),
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
        ))]
        let socket_router = socket_router.merge(door.local_invitation_routes());
        let socket = local_endpoint::start(
            &options.journal_root,
            &record,
            socket_router,
            #[cfg(all(
                windows,
                any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
            ))]
            door.local_invitation_routes(),
        );
        access.set_socket_live(browser_access::can_close(socket.is_some()));
        if socket.is_none() {
            live_record
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .socket_path = PathBuf::new();
        }
        (
            router
                .layer(axum::middleware::from_fn_with_state(
                    access,
                    browser_access::gate,
                ))
                .layer(axum::middleware::from_fn_with_state(
                    programs,
                    local_endpoint::count_tcp,
                )),
            socket,
        )
    };
    let loopback_task =
        tokio::spawn(async move { serve_loopback(listeners, loopback_router).await });
    let _ = door.ensure_started().await;
    let local_network_task = tokio::spawn(local_network::watch(door.clone()));
    system::start_update_check(options.journal_root.clone());
    security_advisory::start(options.journal_root.clone());
    // A pending restore withholds ordinary journal access before a door is started.
    let door_outcome = door.clone_outcome().unwrap_or(DoorOutcome::Withheld(
        DoorWithheldReason::JournalUnavailable,
    ));
    Ok(ConveyServeHandle {
        loopback_ipv4,
        loopback_ipv6,
        door_outcome,
        door,
        loopback_task,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        owner_socket,
        link_health_task,
        weekly_heads_up_task,
        local_network_task,
        service_token_renewal_task,
        sign_in_holder_task,
    })
}

#[cfg(feature = "host")]
async fn serve_loopback(
    listeners: solstone_core_convey_http::listener::LoopbackListeners,
    router: Router,
) {
    use solstone_core_convey_http::serve::tcp_builder;
    // The guard is layered on this listener alone; the door serves the shared
    // routes without it.
    let router = loopback_guard::apply_layer(router);
    loop {
        // The browser-authorization gate supplies the owner basis per request,
        // after admission. On Windows it may also ask whose connection this is.
        #[cfg(windows)]
        let Ok((stream, peer)) = listeners.accept_peer().await else {
            continue;
        };
        #[cfg(not(windows))]
        let Ok((stream, _)) = listeners.accept().await else {
            continue;
        };
        let router = router.clone();
        tokio::spawn(async move {
            let builder = tcp_builder();
            #[cfg(windows)]
            let served = match stream.local_addr() {
                Ok(server) => {
                    solstone_core_convey_http::serve::serve_connection_with(
                        stream,
                        router,
                        browser_access::TcpConnection::new(server, peer),
                        &builder,
                    )
                    .await
                }
                Err(error) => {
                    log::debug!("convey loopback connection has no address: {error}");
                    return;
                }
            };
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            let served = solstone_core_convey_http::serve::serve_connection_unstamped(
                stream, router, &builder,
            )
            .await;
            // Elsewhere (no browser-authorization gate) every connection here is
            // `Localhost`, the owner.
            #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
            let served = solstone_core_convey_http::serve::serve_connection(
                stream,
                router,
                solstone_core_convey_http::identity::AccessBasis::Localhost,
                &builder,
            )
            .await;
            if let Err(error) = served {
                log::debug!("convey loopback connection failed: {error}");
            }
        });
    }
}

/// Run the production Convey server until its process is terminated; port zero is unsupported.
#[cfg(feature = "host")]
pub fn run_convey(
    journal_root: PathBuf,
    port: u16,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    run_convey_with_hosted_parent(
        journal_root,
        port,
        None,
        #[cfg(windows)]
        generation,
    )
}

/// Run Convey with an optional birth-admitted hosted parent lifetime.
#[cfg(feature = "host")]
pub fn run_convey_with_hosted_parent(
    journal_root: PathBuf,
    port: u16,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    run_convey_with_hosted_parent_and_routes(
        journal_root,
        port,
        hosted_parent,
        None,
        #[cfg(windows)]
        generation,
    )
}

/// Run Convey with an optional, compile-time-gated local owner surface.
#[cfg(feature = "host")]
pub fn run_convey_with_hosted_parent_and_routes(
    journal_root: PathBuf,
    port: u16,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    agents_routes: Option<AgentViews>,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("convey could not inspect current executable: {error}"))?;
    let executable_dir = executable
        .parent()
        .ok_or_else(|| format!("convey executable has no parent: {}", executable.display()))?;
    let _roots = crate::thinking_sol_reads::TalentRoots::from_executable_dir(executable_dir)?;
    run_convey_bound(
        journal_root,
        port,
        hosted_parent,
        agents_routes,
        #[cfg(windows)]
        generation,
    )
}

/// Like [`run_convey`], but resolves packaged talent roots from `executable_dir`.
#[cfg(feature = "host")]
pub fn run_convey_from_executable_dir(
    journal_root: PathBuf,
    port: u16,
    executable_dir: &std::path::Path,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    let _roots = crate::thinking_sol_reads::TalentRoots::from_executable_dir(executable_dir)?;
    run_convey_bound(
        journal_root,
        port,
        None,
        None,
        #[cfg(windows)]
        generation,
    )
}

#[cfg(feature = "host")]
fn run_convey_bound(
    journal_root: PathBuf,
    port: u16,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    agents_routes: Option<AgentViews>,
    #[cfg(windows)] discovery_generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    use solstone_core_journal_config::read_direct_door_port;
    use solstone_core_sol_link::ledger::AuthorizedClientsRead;
    use solstone_core_system::direct_door::{
        DirectDoorOutcome, DirectDoorPublishResult, peek_direct_door_generation,
        publish_direct_door, withhold_direct_door,
    };
    use solstone_core_system::lifecycle::HostedServiceShutdownEvidence;
    use tokio::sync::watch;

    if port == 0 {
        return Err("convey --port 0 is not supported; choose a concrete loopback port".to_owned());
    }
    let direct_port = read_direct_door_port(&journal_root).map_err(|error| error.to_string())?;
    let generation = peek_direct_door_generation(&journal_root)
        .map_err(|error| format!("convey: failed to read direct-door generation: {error}"))?;
    let runtime = BoundedRuntime::new_convey("convey")?;
    let stop_runtime = StopWaitRuntime::new("convey")?;
    let (authorization_sender, authorization_receiver) = watch::channel(
        DeviceDoorAuthorization::from(AuthorizedClientsRead::Missing),
    );
    let speech_bundle = SpeechShellBundle::production_host(&journal_root, false);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_speech = speech_bundle.live_service.clone();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let live_ocr = speech_bundle.live_ocr.clone();
    let loopback_router = {
        // Setup retains this executor to join native restore work on status, retry and stop.
        let _entered = runtime.enter();
        router_with_roots_and_options(
            journal_root.clone(),
            hosted_parent.clone(),
            agents_routes,
            None,
            None,
            None,
            None,
            None,
            false,
            speech_bundle,
        )
    };
    // Location search documents follow the segments they come from; see
    // `solstone-core-location::projection`.
    solstone_core_map_web::start_maintenance(journal_root.clone());
    #[cfg(windows)]
    let loopback_router = loopback_router.layer(Extension(DiscoveryGenerationContext(
        discovery_generation.clone(),
    )));
    #[cfg(windows)]
    let loopback_router = loopback_router.layer(Extension(
        solstone_core_transcripts_web::SenseLaunchContext {
            generation: discovery_generation.clone(),
            hosted_parent: hosted_parent.clone(),
        },
    ));
    let door_router = authorization_gate::authorized_router_with_router(
        loopback_router.clone(),
        journal_root.clone(),
        authorization_receiver,
    );
    let handle = runtime
        .block_on(bind_with_authorization(
            ConveyServeOptions {
                journal_root: journal_root.clone(),
                loopback_port: port,
                door_port: direct_port,
                // spl_transport::connection::HANDSHAKE_TIMEOUT is the shipped symmetric 10 s budget.
                handshake_timeout: Duration::from_secs(10),
                stream_stall_timeout: Duration::from_secs(60),
                router: loopback_router,
                carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
                handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
            },
            door_router,
            authorization_sender,
        ))
        .map_err(|error| error.to_string())?;
    // Spawn the speech-pack and OCR-pack coordinators ONLY AFTER bind_with_authorization
    // succeeds so early loopback bind failures never leak orphan background tasks. RAII guard
    // guarantees clean coordinator stop and bounded worker join on every exit path.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let mut speech_guard = (live_speech.is_some() || live_ocr.is_some()).then(|| {
        let _entered = runtime.enter();
        SpeechPackCoordinatorGuard::spawn(live_speech, live_ocr)
    });
    // The door outcome is the ONLY signal an operator gets that linked devices can
    // reach this journal, and until now `serve` computed it and `run_convey` dropped
    // it on the floor -- so a door that refused was indistinguishable from one that
    // never existed. That is the exact failure this door was built to end, and the
    // library-level tests could not see it because they read `door_outcome()` directly.
    match handle.door_outcome() {
        DoorOutcome::Bound(address) => {
            eprintln!("convey: paired-device door listening on {address}");
        }
        DoorOutcome::BindFailed { port, source } => {
            eprintln!(
                "convey: paired-device door could NOT bind port {port}: {source} -- linked devices cannot reach this journal"
            );
        }
        DoorOutcome::Withheld(reason) => {
            let detail = match reason {
                DoorWithheldReason::JournalUnavailable => "use this computer for setup or recovery",
                DoorWithheldReason::Unestablished => "solstone journal setup is not complete",
                DoorWithheldReason::Corrupt => "journal config is corrupt",
                DoorWithheldReason::CommittedIdentityUnavailable => {
                    "the committed link identity under journal/link could not be loaded"
                }
            };
            eprintln!(
                "convey: paired-device door withheld: {detail} -- linked devices cannot reach this journal"
            );
        }
    }
    let publish_outcome = match handle.door_outcome() {
        DoorOutcome::Bound(address) => DirectDoorOutcome::Bound {
            port: address.port(),
        },
        DoorOutcome::BindFailed { port, .. } => DirectDoorOutcome::BindFailed { port: *port },
        DoorOutcome::Withheld(_) => DirectDoorOutcome::Withheld { port: direct_port },
    };
    match publish_direct_door(&journal_root, generation, publish_outcome) {
        Ok(DirectDoorPublishResult::Published) => {}
        Ok(DirectDoorPublishResult::RejectedStale) => {
            return finish_convey_shutdown(
                || {
                    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                    if let Some(guard) = speech_guard.as_mut() {
                        guard.shutdown_sync();
                    }
                },
                || {
                    handle.shutdown();
                    drop(handle);
                },
                runtime,
                || Err("convey: direct-door publish rejected as stale".to_owned()),
            );
        }
        Err(error) => {
            return finish_convey_shutdown(
                || {
                    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                    if let Some(guard) = speech_guard.as_mut() {
                        guard.shutdown_sync();
                    }
                },
                || {
                    handle.shutdown();
                    drop(handle);
                },
                runtime,
                || {
                    Err(format!(
                        "convey: failed to publish direct-door record: {error}"
                    ))
                },
            );
        }
    }
    if let Err(error) = write_port_file(&journal_root, handle.loopback_ipv4_addr().port()) {
        return finish_convey_shutdown(
            || {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                if let Some(guard) = speech_guard.as_mut() {
                    guard.shutdown_sync();
                }
            },
            || {
                handle.shutdown();
                drop(handle);
            },
            runtime,
            || {
                let _ = withhold_direct_door(&journal_root, generation, direct_port);
                Err(error)
            },
        );
    }
    if let Some(parent) = hosted_parent {
        stop_runtime.wait_for_hosted_stop(&parent);
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        let drained = {
            handle.shutdown();
            runtime.block_on(async {
                tokio::time::timeout(
                    CONVEY_RUNTIME_SHUTDOWN_TIMEOUT,
                    handle.door.shutdown_and_wait(),
                )
                .await
                .is_ok()
            })
        };
        #[cfg(not(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        )))]
        let drained = true;
        return finish_convey_shutdown(
            || {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                if let Some(guard) = speech_guard.as_mut() {
                    guard.shutdown_sync();
                }
                // Stop archive children (restic) before the process goes, rather than
                // leave them running after it; a few seconds bounds the wait.
                let _ = solstone_core_backup_web::stop_archive_work(Duration::from_secs(5));
            },
            || {
                // `ConveyServeHandle::shutdown` synchronously aborts every listener
                // task and has no fallible result; Convey has no separate runner once
                // those tasks have been aborted.
                handle.shutdown();
                drop(handle);
            },
            runtime,
            || {
                let artifact_cleanup = withhold_direct_door(&journal_root, generation, direct_port)
                    .map_err(|error| {
                        format!("convey: failed to withhold direct-door record: {error}")
                    })
                    .and_then(|result| match result {
                        DirectDoorPublishResult::Published => remove_port_file(&journal_root),
                        DirectDoorPublishResult::RejectedStale => {
                            Err("convey: direct-door withdrawal rejected as stale".to_owned())
                        }
                    });
                parent
                    .finish_parent_loss(HostedServiceShutdownEvidence {
                        listener_stopped: drained,
                        service_runner_stopped: drained,
                        operational_artifacts_cleaned: artifact_cleanup.is_ok(),
                    })
                    .map_err(|error| format!("convey: parent-loss coordination failed: {error}"))?;
                artifact_cleanup?;
                if !drained {
                    return Err("paired door has not drained".into());
                }
                Ok(())
            },
        );
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        stop_runtime.wait_for_signal_stop();
        finish_convey_shutdown(
            || {
                if let Some(guard) = speech_guard.as_mut() {
                    guard.shutdown_sync();
                }
            },
            || {
                handle.shutdown();
                drop(handle);
            },
            runtime,
            || remove_port_file(&journal_root),
        )
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        stop_runtime.wait_for_signal_stop();
        finish_convey_shutdown(
            || {
                #[cfg(windows)]
                if let Some(guard) = speech_guard.as_mut() {
                    guard.shutdown_sync();
                }
            },
            || {
                handle.shutdown();
                drop(handle);
            },
            runtime,
            || remove_port_file(&journal_root),
        )
    }
}

/// Maximum time Convey waits for in-flight async worker and `spawn_blocking`
/// threads to finish after listeners stop before detaching them for process exit.
#[cfg(feature = "host")]
const CONVEY_RUNTIME_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

/// RAII owner of Convey's two-worker Tokio runtime that always shuts down with a
/// bounded timeout — covering both async workers and the `spawn_blocking` pool —
/// even on early error returns or panic unwinds.
#[cfg(feature = "host")]
struct BoundedRuntime {
    runtime: Option<tokio::runtime::Runtime>,
    shutdown_timeout: Duration,
}

#[cfg(feature = "host")]
impl BoundedRuntime {
    fn new_convey(label: &str) -> Result<Self, String> {
        Self::new_convey_with_timeout(label, CONVEY_RUNTIME_SHUTDOWN_TIMEOUT)
    }

    fn new_convey_with_timeout(label: &str, shutdown_timeout: Duration) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| format!("{label} could not create its Tokio runtime: {error}"))?;
        Ok(Self {
            runtime: Some(runtime),
            shutdown_timeout,
        })
    }

    fn enter(&self) -> tokio::runtime::EnterGuard<'_> {
        self.runtime
            .as_ref()
            .expect("convey server runtime not yet shut down")
            .enter()
    }

    fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.runtime
            .as_ref()
            .expect("convey server runtime not yet shut down")
            .block_on(future)
    }

    fn shutdown(mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_timeout(self.shutdown_timeout);
        }
    }
}

#[cfg(feature = "host")]
impl Drop for BoundedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_timeout(self.shutdown_timeout);
        }
    }
}

/// Dedicated single-thread Tokio runtime that owns signal, timer, and parent-loss
/// waiting on the main thread so wedged server workers can never starve shutdown
/// triggers.
#[cfg(feature = "host")]
struct StopWaitRuntime {
    runtime: tokio::runtime::Runtime,
    #[cfg(unix)]
    terminate: Option<tokio::signal::unix::Signal>,
}

#[cfg(feature = "host")]
impl StopWaitRuntime {
    fn new(label: &str) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("{label} could not create its stop runtime: {error}"))?;
        #[cfg(unix)]
        let terminate = {
            let _entered = runtime.enter();
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok()
        };
        Ok(Self {
            runtime,
            #[cfg(unix)]
            terminate,
        })
    }

    fn wait_for_hosted_stop(
        self,
        parent: &Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>,
    ) -> solstone_core_system::lifecycle::ParentLossReason {
        use solstone_core_system::lifecycle::ParentLossReason;

        #[cfg(unix)]
        let mut terminate = self.terminate;
        self.runtime.block_on(async move {
            tokio::select! {
                reason = parent.await_parent_loss() => reason,
                _ = parent.await_retire_expected_request() => ParentLossReason::ExitedOrReused,
                _ = wait_for_termination_signal(
                    #[cfg(unix)]
                    terminate.as_mut(),
                ) => ParentLossReason::ExitedOrReused,
            }
        })
    }

    fn wait_for_signal_stop(self) {
        #[cfg(unix)]
        let mut terminate = self.terminate;
        self.runtime.block_on(async move {
            tokio::select! {
                _ = wait_for_termination_signal(
                    #[cfg(unix)]
                    terminate.as_mut(),
                ) => {},
                _ = tokio::signal::ctrl_c() => {},
            }
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn wait_with<F: std::future::Future<Output = ()>>(self, future: F) {
        self.runtime.block_on(future);
    }
}

struct SpeechShellBundle {
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    control: Arc<dyn solstone_core_system::speech_routing::HostSpeechPackControl>,
    wake_coordinator: Arc<solstone_core_system::speech_routing::SpeechWakeCoordinator>,
    wake_sink: Option<Arc<dyn solstone_core_system::speech_routing::SpeechWakeSink>>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    live_service: Option<Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>>,
    ocr_backend: Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    live_ocr: Option<Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>>,
}

impl SpeechShellBundle {
    fn dark() -> Self {
        Self::dark_with_read_only(false)
    }

    fn dark_read_only() -> Self {
        Self::dark_with_read_only(true)
    }

    fn dark_with_read_only(read_only: bool) -> Self {
        Self {
            catalog: solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
            readiness: Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
            control: Arc::new(solstone_core_system::speech_routing::DarkHostSpeechPackControl),
            wake_coordinator: Arc::new(
                solstone_core_system::speech_routing::SpeechWakeCoordinator::new(),
            ),
            wake_sink: None,
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            live_service: None,
            ocr_backend: Arc::new(solstone_core_system::ocr_packs::DarkHostOcrPackBackend {
                read_only,
            }),
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            live_ocr: None,
        }
    }

    #[cfg(feature = "host")]
    fn production_host(journal_root: &FsPath, read_only: bool) -> Self {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        {
            let (ocr_backend, live_ocr): (
                Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
                Option<Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>>,
            ) = match solstone_core_system::ocr_packs::LiveHostOcrPackService::production_host(
                journal_root.to_path_buf(),
                read_only,
            ) {
                Ok(service) => {
                    let live = (!read_only).then(|| Arc::clone(&service));
                    (service, live)
                }
                Err(_) => (
                    Arc::new(solstone_core_system::ocr_packs::DarkHostOcrPackBackend { read_only }),
                    None,
                ),
            };
            let catalog = solstone_core_journal_config::speech_language::ReleaseCatalog::default();
            match solstone_core_system::speech_routing::LiveHostSpeechPackService::production_host(
                journal_root.to_path_buf(),
                catalog.clone(),
                read_only,
            ) {
                Ok(service) => {
                    let control: Arc<
                        dyn solstone_core_system::speech_routing::HostSpeechPackControl,
                    > = if read_only {
                        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechPackControl)
                    } else {
                        service.clone()
                    };
                    let wake_coordinator = service.wake_coordinator().clone();
                    let wake_sink = Some(service.wake_sink().clone());
                    let live_service = (!read_only).then(|| Arc::clone(&service));
                    Self {
                        catalog,
                        readiness: service,
                        control,
                        wake_coordinator,
                        wake_sink,
                        live_service,
                        ocr_backend,
                        live_ocr,
                    }
                }
                Err(_) => {
                    let mut dark = Self::dark_with_read_only(read_only);
                    dark.ocr_backend = ocr_backend;
                    dark.live_ocr = live_ocr;
                    dark
                }
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = journal_root;
            Self::dark_with_read_only(read_only)
        }
    }
}

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
struct SpeechPackCoordinatorGuard {
    stop: tokio::sync::watch::Sender<bool>,
    speech_task: Option<tokio::task::JoinHandle<()>>,
    speech_service: Option<Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>>,
    ocr_task: Option<tokio::task::JoinHandle<()>>,
    ocr_service: Option<Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>>,
    stopped: bool,
}

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
impl SpeechPackCoordinatorGuard {
    fn spawn(
        speech_service: Option<
            Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>,
        >,
        ocr_service: Option<Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>>,
    ) -> Self {
        let (stop, stop_rx) = tokio::sync::watch::channel(false);
        let speech_task = speech_service.as_ref().map(|service| {
            tokio::spawn(speech_pack_coordinator_task(
                Arc::clone(service),
                stop_rx.clone(),
            ))
        });
        let ocr_task = ocr_service
            .as_ref()
            .map(|service| tokio::spawn(ocr_pack_coordinator_task(Arc::clone(service), stop_rx)));
        Self {
            stop,
            speech_task,
            speech_service,
            ocr_task,
            ocr_service,
            stopped: false,
        }
    }

    fn shutdown_sync(&mut self) {
        if self.stopped {
            return;
        }
        self.stopped = true;
        let _ = self.stop.send(true);
        if let Some(task) = self.speech_task.take() {
            task.abort();
        }
        if let Some(task) = self.ocr_task.take() {
            task.abort();
        }
        if let Some(service) = &self.speech_service {
            let _ = service.shutdown_and_join_bounded(Duration::from_secs(3));
        }
        if let Some(service) = &self.ocr_service {
            let _ = service.shutdown_and_join_bounded(Duration::from_secs(3));
        }
    }
}

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
impl Drop for SpeechPackCoordinatorGuard {
    fn drop(&mut self) {
        self.shutdown_sync();
    }
}

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
async fn ocr_pack_coordinator_task(
    service: Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>,
    mut stop: tokio::sync::watch::Receiver<bool>,
) {
    use solstone_core_callosum::{
        CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
    };
    use solstone_core_system::ocr_packs::{
        OCR_PACK_DEMAND_EVENT, OCR_PACK_DEMAND_TRACT, OcrPackReconcileStepOutcome,
    };
    use tokio::time::Instant;

    if *stop.borrow() || service.is_read_only() {
        return;
    }

    // Boot startup reconciliation (retires stale jobs/metered overrides, finishes deferred GC)
    // followed by one convergence step for the journal's configured language.
    let svc_boot = Arc::clone(&service);
    let mut needs_retry = tokio::task::spawn_blocking(move || {
        svc_boot.reconcile_startup();
        matches!(
            svc_boot.reconcile_active_pack_step(),
            OcrPackReconcileStepOutcome::TransientOffline
        )
    })
    .await
    .unwrap_or(false);

    let run_step = |svc: &Arc<solstone_core_system::ocr_packs::LiveHostOcrPackService>| {
        let svc = Arc::clone(svc);
        async move {
            tokio::task::spawn_blocking(move || {
                matches!(
                    svc.reconcile_active_pack_step(),
                    OcrPackReconcileStepOutcome::TransientOffline
                )
            })
            .await
            .unwrap_or(false)
        }
    };

    let wake = service.wake_notify();
    let socket_path = service.journal_root().join("health").join("callosum.sock");
    let mut connection = Some({
        let mut conn = CallosumSocketConnection::new(&socket_path, serde_json::Map::new());
        conn.start();
        conn
    });
    let mut backoff_secs: u64 = 5;
    let mut last_step = Instant::now();

    loop {
        if *stop.borrow() {
            break;
        }
        let reconnect_wait = connection.is_none();
        // A deadline, not a wait: every message on the bus comes back around this loop, so a
        // wait started here would begin again every few seconds.
        let retry_at = last_step + Duration::from_secs(backoff_secs);

        let run_now = tokio::select! {
            _ = stop.changed() => false,
            _ = wake.notified() => {
                backoff_secs = 5;
                true
            }
            message = async {
                match connection.as_mut() {
                    Some(conn) => conn.next_event().await,
                    None => std::future::pending().await,
                }
            } => match message {
                Some(CallosumReceiveEvent::Continuity {
                    phase: CallosumConnectionPhase::Connected,
                    ..
                }) => {
                    backoff_secs = 5;
                    true
                }
                Some(CallosumReceiveEvent::Envelope { envelope, .. })
                    if envelope.tract == OCR_PACK_DEMAND_TRACT
                        && envelope.event == OCR_PACK_DEMAND_EVENT =>
                {
                    backoff_secs = 5;
                    true
                }
                Some(_) => false,
                None => {
                    connection = None;
                    false
                }
            },
            _ = tokio::time::sleep(Duration::from_secs(2)), if reconnect_wait => {
                let mut conn = CallosumSocketConnection::new(&socket_path, serde_json::Map::new());
                conn.start();
                connection = Some(conn);
                false
            }
            _ = tokio::time::sleep_until(retry_at), if needs_retry => {
                backoff_secs = (backoff_secs.saturating_mul(2)).min(60);
                true
            }
        };
        if run_now && !*stop.borrow() {
            needs_retry = run_step(&service).await;
            last_step = Instant::now();
        }
    }
}

/// When to next look for recordings waiting for words, if nothing asks sooner: when a wake is due
/// again, and otherwise every ten minutes for a wake nobody here sent or saw lost. A pass can end
/// early and leave its wake due, so passes keep half a minute apart.
#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
fn next_wake_pass(
    last: tokio::time::Instant,
    repeat_at: Option<std::time::Instant>,
) -> tokio::time::Instant {
    let steady = last + Duration::from_secs(10 * 60);
    repeat_at.map_or(steady, |due| {
        tokio::time::Instant::from_std(due)
            .max(last + Duration::from_secs(30))
            .min(steady)
    })
}

#[cfg(all(
    feature = "host",
    any(target_os = "linux", target_os = "macos", windows)
))]
async fn speech_pack_coordinator_task(
    service: Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>,
    mut stop: tokio::sync::watch::Receiver<bool>,
) {
    use solstone_core_callosum::{
        CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
    };
    use solstone_core_system::speech_routing::{
        SPEECH_PACK_DEMAND_EVENT, SPEECH_PACK_DEMAND_TRACT, reconcile_journal_speech_state,
    };
    use std::sync::{Mutex, PoisonError};
    use tokio::time::Instant;

    if *stop.borrow() || service.is_read_only() {
        return;
    }

    // Retries can repeat every few seconds, so a failure is named once until it changes.
    let last_error = Arc::new(Mutex::new(None::<String>));
    let run_reconcile =
        |svc: &Arc<solstone_core_system::speech_routing::LiveHostSpeechPackService>| {
            let svc = Arc::clone(svc);
            let last_error = Arc::clone(&last_error);
            async move {
                let _ = tokio::task::spawn_blocking(move || {
                    let error = match reconcile_journal_speech_state(
                        &svc,
                        None,
                        solstone_core_journal_io::LockOptions::default(),
                    ) {
                        Ok(report) => report.superseded_pack_error.map(str::to_owned),
                        Err(code) => Some(code),
                    };
                    let mut last = last_error.lock().unwrap_or_else(PoisonError::into_inner);
                    if let Some(code) = error.as_deref().filter(|_| *last != error) {
                        log::warn!("speech pack upkeep did not finish and will be retried: {code}");
                    }
                    *last = error;
                })
                .await;
            }
        };

    // Boot convergence before entering steady-state Callosum event loop.
    run_reconcile(&service).await;
    let mut last_reconcile = Instant::now();
    let mut last_wake = last_reconcile;
    let mut looked_before = true;

    let wake_retry = service.wake_retry_notify();
    let socket_path = service.journal_root().join("health").join("callosum.sock");
    let mut connection = Some({
        let mut conn = CallosumSocketConnection::new(&socket_path, serde_json::Map::new());
        conn.start();
        conn
    });
    let mut backoff_secs: u64 = 5;

    loop {
        if *stop.borrow() {
            break;
        }
        let needs_retry = service.has_pending_retry_or_wake();
        let reconnect_wait = connection.is_none();
        // Deadlines, not waits: every message on the bus comes back around this loop, and one
        // arrives every few seconds, so a longer wait started here would never finish.
        let retry_at = last_reconcile + Duration::from_secs(backoff_secs);
        let wake_at = next_wake_pass(last_wake, service.wake_coordinator().next_repeat_at());

        let reconcile = tokio::select! {
            _ = stop.changed() => false,
            _ = wake_retry.notified() => {
                backoff_secs = 5;
                true
            }
            message = async {
                match connection.as_mut() {
                    Some(conn) => conn.next_event().await,
                    None => std::future::pending().await,
                }
            } => match message {
                Some(CallosumReceiveEvent::Continuity {
                    phase: CallosumConnectionPhase::Connected,
                    ..
                }) => {
                    backoff_secs = 5;
                    true
                }
                Some(CallosumReceiveEvent::Envelope { envelope, .. })
                    if envelope.tract == SPEECH_PACK_DEMAND_TRACT
                        && envelope.event == SPEECH_PACK_DEMAND_EVENT =>
                {
                    backoff_secs = 5;
                    true
                }
                Some(_) => false,
                None => {
                    connection = None;
                    false
                }
            },
            _ = tokio::time::sleep(Duration::from_secs(2)), if reconnect_wait => {
                let mut conn = CallosumSocketConnection::new(&socket_path, serde_json::Map::new());
                conn.start();
                connection = Some(conn);
                false
            }
            _ = tokio::time::sleep_until(retry_at), if needs_retry => {
                backoff_secs = (backoff_secs.saturating_mul(2)).min(60);
                true
            }
            _ = tokio::time::sleep_until(wake_at) => {
                let svc = Arc::clone(&service);
                let looked = tokio::task::spawn_blocking(move || svc.wake_waiting_recordings())
                    .await
                    .unwrap_or(false);
                if looked_before && !looked {
                    log::warn!("the look for recordings waiting for words did not finish and will be tried again");
                }
                looked_before = looked;
                last_wake = Instant::now();
                false
            }
        };
        if reconcile && !*stop.borrow() {
            run_reconcile(&service).await;
            last_reconcile = Instant::now();
            last_wake = last_reconcile;
        }
    }
}

/// Ordered Convey shutdown: stop child work, abort listeners, shut down the
/// server runtime within its bound, and only then clean up operational artifacts
/// and publish hosted shutdown witnesses.
#[cfg(feature = "host")]
fn finish_convey_shutdown<T>(
    before_stop: impl FnOnce(),
    stop_listeners: impl FnOnce(),
    server_runtime: BoundedRuntime,
    after_runtime_stopped: impl FnOnce() -> T,
) -> T {
    before_stop();
    stop_listeners();
    server_runtime.shutdown();
    after_runtime_stopped()
}

#[cfg(feature = "host")]
async fn wait_for_termination_signal(
    #[cfg(unix)] terminate: Option<&mut tokio::signal::unix::Signal>,
) {
    #[cfg(unix)]
    if let Some(signal) = terminate {
        let _ = signal.recv().await;
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(feature = "host")]
fn write_port_file(journal_root: &FsPath, port: u16) -> Result<(), String> {
    let health = journal_root.join("health");
    std::fs::create_dir_all(&health)
        .map_err(|error| format!("convey could not create health directory: {error}"))?;
    static NEXT_PORT_TEMP: AtomicU64 = AtomicU64::new(0);
    let target = health.join("convey.port");
    let temporary = health.join(format!(
        ".convey.port.{}.{}.tmp",
        std::process::id(),
        NEXT_PORT_TEMP.fetch_add(1, Ordering::Relaxed),
    ));
    std::fs::write(&temporary, port.to_string())
        .and_then(|()| std::fs::rename(&temporary, &target))
        .map_err(|error| {
            let _ = std::fs::remove_file(&temporary);
            format!("convey could not write its port file: {error}")
        })
}

#[cfg(feature = "host")]
fn remove_port_file(journal_root: &FsPath) -> Result<(), String> {
    let path = journal_root.join("health/convey.port");
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("convey could not remove port file: {error}")),
    }
}

#[cfg(all(test, feature = "host"))]
fn uninstalled_network_test_router(journal_root: PathBuf) -> Router {
    let app = router(journal_root);
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let app = app.layer(Extension(door::RemovalContext::fixture()));
    app
}

pub fn router(journal_root: PathBuf) -> Router {
    router_with_hosted_parent(journal_root, None, None)
}

fn router_with_hosted_parent(
    journal_root: PathBuf,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    agents_routes: Option<AgentViews>,
) -> Router {
    router_with_roots(
        journal_root,
        hosted_parent,
        agents_routes,
        None,
        None,
        None,
        None,
    )
}

/// Compose the production routes with an explicitly packaged app payload.
pub fn router_with_payload_root(
    journal_root: PathBuf,
    payload_root: &std::path::Path,
) -> Result<Router, String> {
    let roots = thinking_sol_reads::TalentRoots::from_payload_root(payload_root)?;
    Ok(router_with_roots(
        journal_root,
        None,
        None,
        Some(roots),
        None,
        None,
        None,
    ))
}

#[derive(Clone)]
struct ReadOnlyGuardState {
    allow_hosts: Arc<[String]>,
}

async fn read_only_guard(
    axum::extract::State(state): axum::extract::State<ReadOnlyGuardState>,
    request: axum::http::Request<Body>,
    next: axum::middleware::Next,
) -> Response {
    if !solstone_core_convey_http::loopback_guard::host_allowed_with_extras(
        request.uri(),
        request.headers(),
        &state.allow_hosts,
    ) {
        let locale = window_catalog::request_locale(request.headers());
        return solstone_core_convey_http::envelope::error_envelope(
            "host_not_allowed",
            window_catalog::text(locale, "journal.window.shell.guard.host.detail"),
            "",
            StatusCode::FORBIDDEN,
        )
        .into_response();
    }
    let method = request.method();
    let path = request.uri().path();
    let trimmed = if path.len() > 1 {
        path.trim_end_matches('/')
    } else {
        path
    };
    let blocked_get_path = matches!(
        trimmed,
        "/app/export/api/estimate"
            | "/app/import/api/journal-archive/export"
            | "/api/push/vapid-key"
            | "/init"
    ) || trimmed.starts_with("/init/");
    if !matches!(*method, axum::http::Method::GET | axum::http::Method::HEAD) || blocked_get_path {
        let locale = window_catalog::request_locale(request.headers());
        let mut response = solstone_core_convey_http::envelope::error_envelope(
            "read_only",
            window_catalog::text(locale, "journal.window.shell.guard.read.only"),
            "",
            StatusCode::METHOD_NOT_ALLOWED,
        )
        .into_response();
        response
            .headers_mut()
            .insert(header::ALLOW, header::HeaderValue::from_static("GET, HEAD"));
        return response;
    }
    next.run(request).await
}

/// Compose the single Convey router wrapped in the outer read-only guard.
///
/// Startup sweeps and background reapers are suppressed, and process-global
/// read-only lock mode is not mutated here (only `run_convey_read_only*`
/// enables it for a dedicated read-only server process).
pub fn read_only_router(
    journal_root: PathBuf,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Router {
    read_only_router_with_roots(journal_root, None, fixed_now, allow_hosts)
}

/// Like [`read_only_router`], resolving packaged talent roots from `payload_root`.
pub fn read_only_router_with_payload_root(
    journal_root: PathBuf,
    payload_root: &std::path::Path,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Result<Router, String> {
    let roots = thinking_sol_reads::TalentRoots::from_payload_root(payload_root)?;
    Ok(read_only_router_with_roots(
        journal_root,
        Some(roots),
        fixed_now,
        allow_hosts,
    ))
}

/// Test hook: compose the full Convey router with an injected speech-pack catalog, readiness,
/// control, and wake bundle across all five Convey surfaces and navigation badges.
#[cfg(any(test, feature = "test-hooks"))]
#[allow(clippy::too_many_arguments)]
pub fn router_with_speech_packs_for_test(
    journal_root: PathBuf,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    control: Arc<dyn solstone_core_system::speech_routing::HostSpeechPackControl>,
    wake_coordinator: Arc<solstone_core_system::speech_routing::SpeechWakeCoordinator>,
    wake_sink: Option<Arc<dyn solstone_core_system::speech_routing::SpeechWakeSink>>,
) -> Router {
    let speech = SpeechShellBundle {
        catalog,
        readiness,
        control,
        wake_coordinator,
        wake_sink,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_service: None,
        ocr_backend: Arc::new(solstone_core_system::ocr_packs::DarkHostOcrPackBackend {
            read_only: false,
        }),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_ocr: None,
    };
    router_with_roots_and_options(
        journal_root,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        false,
        speech,
    )
}

/// Test hook: compose the read-only Convey router with an injected read-only speech-pack catalog
/// and readiness bundle (`DarkHostSpeechPackControl`, zero coordinator task, zero disk writes).
#[cfg(any(test, feature = "test-hooks"))]
pub fn read_only_router_with_speech_packs_for_test(
    journal_root: PathBuf,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Router {
    let speech = SpeechShellBundle {
        catalog,
        readiness,
        control: Arc::new(solstone_core_system::speech_routing::DarkHostSpeechPackControl),
        wake_coordinator: Arc::new(
            solstone_core_system::speech_routing::SpeechWakeCoordinator::new(),
        ),
        wake_sink: None,
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_service: None,
        ocr_backend: Arc::new(solstone_core_system::ocr_packs::DarkHostOcrPackBackend {
            read_only: true,
        }),
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        live_ocr: None,
    };
    read_only_router_with_roots_and_speech(journal_root, None, fixed_now, allow_hosts, speech)
}

/// Test hook: compose the full Convey router with an injected OCR pack backend across Settings and Health.
#[cfg(any(test, feature = "test-hooks"))]
pub fn router_with_ocr_packs_for_test(
    journal_root: PathBuf,
    ocr_backend: Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
) -> Router {
    let mut bundle = SpeechShellBundle::dark();
    bundle.ocr_backend = ocr_backend;
    router_with_roots_and_options(
        journal_root,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        false,
        bundle,
    )
}

/// Test hook: compose the read-only Convey router with an injected read-only OCR pack backend.
#[cfg(any(test, feature = "test-hooks"))]
pub fn read_only_router_with_ocr_packs_for_test(
    journal_root: PathBuf,
    ocr_backend: Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Router {
    let mut bundle = SpeechShellBundle::dark_read_only();
    bundle.ocr_backend = ocr_backend;
    read_only_router_with_roots_and_speech(journal_root, None, fixed_now, allow_hosts, bundle)
}

fn read_only_router_with_roots(
    journal_root: PathBuf,
    payload_roots: Option<thinking_sol_reads::TalentRoots>,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Router {
    read_only_router_with_roots_and_speech(
        journal_root,
        payload_roots,
        fixed_now,
        allow_hosts,
        SpeechShellBundle::dark_read_only(),
    )
}

fn read_only_router_with_roots_and_speech(
    journal_root: PathBuf,
    payload_roots: Option<thinking_sol_reads::TalentRoots>,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
    speech: SpeechShellBundle,
) -> Router {
    let state = ReadOnlyGuardState {
        allow_hosts: Arc::from(allow_hosts),
    };
    router_with_roots_and_options(
        journal_root,
        None,
        None,
        payload_roots,
        None,
        None,
        None,
        fixed_now,
        true,
        speech,
    )
    .layer(axum::middleware::from_fn_with_state(state, read_only_guard))
}

/// Offline read-only preparation: reconcile per-day location search documents
/// against `journal_root` and return a structured JSON summary.
pub fn prepare_read_only(journal_root: &FsPath) -> Result<Value, String> {
    if !journal_root.is_dir() {
        return Err(format!(
            "convey --prepare-read-only: journal directory not found: {}",
            journal_root.display()
        ));
    }
    let mut reconciler = solstone_core_location::Reconciler::default();
    let report = solstone_core_location::reconcile_journal(journal_root, &mut reconciler).map_err(
        |error| format!("convey --prepare-read-only: location reconciliation failed: {error}"),
    )?;
    if !report.failures.is_empty() {
        return Err(format!(
            "convey --prepare-read-only: location reconciliation reported {} failure(s): {}",
            report.failures.len(),
            report.failures.join("; ")
        ));
    }
    Ok(serde_json::json!({
        "status": "ok",
        "checked": report.checked,
        "written": report.written,
        "removed": report.removed,
        "failures": report.failures,
        "failure_count": report.failures.len(),
        "unread": report.unread,
    }))
}

#[cfg(feature = "host")]
fn validate_read_only_journal(journal_root: &FsPath) -> Result<(), String> {
    match session::classify_session(journal_root) {
        session::SessionState::Established => Ok(()),
        session::SessionState::Unestablished => Err(format!(
            "convey --read-only: journal at {} is not established (missing completed config/journal.json)",
            journal_root.display()
        )),
        session::SessionState::Corrupt { detail } => Err(format!("convey --read-only: {detail}")),
    }
}

/// Running standalone read-only Convey TCP listener handle.
#[cfg(feature = "host")]
pub struct ReadOnlyConveyHandle {
    addr: SocketAddr,
    shutdown_tx: tokio::sync::watch::Sender<bool>,
    accept_task: tokio::task::JoinHandle<()>,
}

#[cfg(feature = "host")]
impl ReadOnlyConveyHandle {
    /// Bound socket address of the read-only HTTP/1 listener.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stop accepting new connections and await accept-loop exit.
    pub async fn shutdown(self) {
        let _ = self.shutdown_tx.send(true);
        let _ = self.accept_task.await;
    }

    /// Synchronously abort the accept loop without awaiting a potentially wedged
    /// server runtime.
    fn abort(self) {
        let _ = self.shutdown_tx.send(true);
        self.accept_task.abort();
    }
}

/// Bind a standalone read-only Convey HTTP/1 listener on `(bind, port)`.
///
/// Validates that `journal_root` is established before binding, mounts the
/// read-only router without startup sweeps, and serves connections with
/// `AccessBasis::Localhost` without writing any journal files.
#[cfg(feature = "host")]
pub async fn bind_read_only(
    journal_root: PathBuf,
    bind: std::net::IpAddr,
    port: u16,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Result<ReadOnlyConveyHandle, String> {
    bind_read_only_with_roots(journal_root, bind, port, fixed_now, allow_hosts, None).await
}

#[cfg(feature = "host")]
async fn bind_read_only_with_roots(
    journal_root: PathBuf,
    bind: std::net::IpAddr,
    port: u16,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
    payload_roots: Option<thinking_sol_reads::TalentRoots>,
) -> Result<ReadOnlyConveyHandle, String> {
    validate_read_only_journal(&journal_root)?;
    let speech = SpeechShellBundle::production_host(&journal_root, true);
    let router = read_only_router_with_roots_and_speech(
        journal_root,
        payload_roots,
        fixed_now,
        allow_hosts,
        speech,
    );
    bind_read_only_router(router, bind, port).await
}

#[cfg(feature = "host")]
async fn bind_read_only_router(
    router: Router,
    bind: std::net::IpAddr,
    port: u16,
) -> Result<ReadOnlyConveyHandle, String> {
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(bind, port))
        .await
        .map_err(|error| format!("convey --read-only: could not bind {bind}:{port}: {error}"))?;
    let addr = listener
        .local_addr()
        .map_err(|error| format!("convey --read-only: could not read bound address: {error}"))?;
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
    let accept_task = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                }
                accepted = listener.accept() => {
                    let (stream, _) = match accepted {
                        Ok(pair) => pair,
                        Err(error) => {
                            log::debug!("convey --read-only accept error: {error}");
                            tokio::time::sleep(Duration::from_millis(10)).await;
                            continue;
                        }
                    };
                    let app = router.clone();
                    tokio::spawn(async move {
                        let builder = solstone_core_convey_http::serve::tcp_builder();
                        if let Err(error) = solstone_core_convey_http::serve::serve_connection(
                            stream,
                            app,
                            solstone_core_convey_http::identity::AccessBasis::Localhost,
                            &builder,
                        )
                        .await
                        {
                            log::debug!("convey --read-only connection failed: {error}");
                        }
                    });
                }
            }
        }
    });
    Ok(ReadOnlyConveyHandle {
        addr,
        shutdown_tx,
        accept_task,
    })
}

/// Run standalone read-only Convey until terminated, resolving packaged talent
/// roots from the current executable directory.
#[cfg(feature = "host")]
pub fn run_convey_read_only(
    journal_root: PathBuf,
    bind: std::net::IpAddr,
    port: u16,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| {
        format!("convey --read-only could not inspect current executable: {error}")
    })?;
    let executable_dir = executable
        .parent()
        .ok_or_else(|| format!("convey executable has no parent: {}", executable.display()))?;
    run_convey_read_only_from_executable_dir(
        journal_root,
        bind,
        port,
        fixed_now,
        allow_hosts,
        executable_dir,
    )
}

/// Like [`run_convey_read_only`], resolving packaged talent roots from `executable_dir`.
#[cfg(feature = "host")]
pub fn run_convey_read_only_from_executable_dir(
    journal_root: PathBuf,
    bind: std::net::IpAddr,
    port: u16,
    fixed_now: Option<jiff::Timestamp>,
    allow_hosts: Vec<String>,
    executable_dir: &FsPath,
) -> Result<(), String> {
    if port == 0 {
        return Err(
            "convey --read-only --port 0 is not supported; choose a concrete port".to_owned(),
        );
    }
    let roots = crate::thinking_sol_reads::TalentRoots::from_executable_dir(executable_dir)?;
    validate_read_only_journal(&journal_root)?;
    struct ReadOnlyLockGuard(bool);
    impl Drop for ReadOnlyLockGuard {
        fn drop(&mut self) {
            solstone_core_journal_io::set_read_only_locks(self.0);
        }
    }
    let _read_only_lock_guard =
        ReadOnlyLockGuard(solstone_core_journal_io::read_only_locks_enabled());
    solstone_core_journal_io::set_read_only_locks(true);
    let runtime = BoundedRuntime::new_convey("convey --read-only")?;
    let stop_runtime = StopWaitRuntime::new("convey --read-only")?;
    let handle = runtime.block_on(bind_read_only_with_roots(
        journal_root,
        bind,
        port,
        fixed_now,
        allow_hosts,
        Some(roots),
    ))?;
    eprintln!("convey (read-only): listening on {}", handle.addr());
    stop_runtime.wait_for_signal_stop();
    finish_convey_shutdown(|| {}, || handle.abort(), runtime, || Ok(()))
}

/// Test hook: run Convey's 2-worker server runtime, dedicated stop-wait runtime,
/// and bounded shutdown lifecycle against a caller-supplied router.
#[cfg(all(feature = "host", feature = "test-hooks"))]
pub fn run_convey_router_until_signal_for_test(
    router: Router,
    on_ready: impl FnOnce(SocketAddr),
    on_after_shutdown: impl FnOnce(),
) -> Result<(), String> {
    let runtime = BoundedRuntime::new_convey("convey-test")?;
    let stop_runtime = StopWaitRuntime::new("convey-test")?;
    let handle = runtime.block_on(bind_read_only_router(
        router,
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
        0,
    ))?;
    on_ready(handle.addr());
    stop_runtime.wait_for_signal_stop();
    finish_convey_shutdown(
        || {},
        || handle.abort(),
        runtime,
        || {
            on_after_shutdown();
            Ok(())
        },
    )
}

fn router_with_roots(
    journal_root: PathBuf,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    agents_routes: Option<AgentViews>,
    payload_roots: Option<thinking_sol_reads::TalentRoots>,
    backup_deps: Option<solstone_core_backup_web::BackupWebDeps>,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
    packaged_speech: Option<Arc<dyn PackagedSpeechSetup>>,
) -> Router {
    router_with_roots_and_options(
        journal_root,
        hosted_parent,
        agents_routes,
        payload_roots,
        backup_deps,
        import_route,
        packaged_speech,
        None,
        false,
        SpeechShellBundle::dark(),
    )
}

#[allow(clippy::too_many_arguments)]
fn router_with_roots_and_options(
    journal_root: PathBuf,
    hosted_parent: Option<Arc<solstone_core_system::lifecycle::HostedServiceParentRuntime>>,
    agents_routes: Option<AgentViews>,
    payload_roots: Option<thinking_sol_reads::TalentRoots>,
    backup_deps: Option<solstone_core_backup_web::BackupWebDeps>,
    import_route: Option<Arc<solstone_core_import_web::ImportRouteSlot>>,
    packaged_speech: Option<Arc<dyn PackagedSpeechSetup>>,
    fixed_now: Option<jiff::Timestamp>,
    read_only: bool,
    speech: SpeechShellBundle,
) -> Router {
    let include_agents = agents_routes.is_some();
    let agent_reviews = agents_routes
        .as_ref()
        .map(|views| solstone_core_facets_web::AgentReviewCount(views.pending));
    let dashboard_lock_changed = Arc::new(tokio::sync::Notify::new());
    let mut shell = if include_agents {
        shell_payload_with_agents(true)
    } else {
        shell_payload()
    };
    if read_only {
        shell.apps.retain(|app| app.name != registry::ARCHIVE);
    }
    let shell = Arc::new(shell);
    let route_journal_root = Arc::new(JournalRoot(journal_root.clone()));
    let operation_registry = Arc::new(OperationRegistry::default());
    let agents_consent_cancel = {
        let registry = Arc::clone(&operation_registry);
        solstone_core_convey_http::request::PendingAgentsConsentCancel::new(move || {
            agents_enable::cancel_pending(&registry);
        })
    };
    let relay_admissions = relay_admission::admission_registry_for(&journal_root);
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    let relay_access = relay_admissions.access.clone();
    #[cfg(not(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    )))]
    let relay_access = Arc::new(solstone_core_spl::relay_access::RelayAccessCache::new());
    let pair_windows = Arc::new(pair_window_manager::PairWindowManager::new(
        relay_admissions,
        relay_access.clone(),
    ));
    let mut backup_deps = backup_deps
        .unwrap_or_else(|| solstone_core_backup_web::BackupWebDeps::new(journal_root.clone()));
    backup_deps.read_only |= read_only;
    let target_use = backup_deps.target_use_owner();
    let setup_host = Arc::new(
        setup_host::ConveySetupHost::new(backup_deps.clone())
            .with_packaged_speech(packaged_speech.clone()),
    );
    // Home reads the same speech row as setup: the engine this journal uses, not always Parakeet.
    let home_setup_reader = {
        let host = Arc::clone(&setup_host);
        let reader: solstone_core_home::first_minutes::SetupProgressReader =
            Arc::new(move |journal| {
                let downloads = solstone_core_sol_link::http::SetupHost::project_downloads(
                    host.as_ref(),
                    journal,
                )?;
                solstone_core_sol_link::setup_progress::read_setup_progress_with_downloads(
                    journal, downloads,
                )
            });
        Some(reader)
    };
    let home_clock = match fixed_now {
        Some(ts) => solstone_core_home_web::Clock::fixed(ts),
        None => solstone_core_home_web::Clock::system(),
    };
    let search = badges::search_problem_reader(backup_deps.clone());
    let home_routes = solstone_core_home_web::routes_with_backup_deps_and_speech(
        backup_deps.clone(),
        home_clock,
        source_link::reference_is_moment,
        speech.catalog.clone(),
    )
    .layer(Extension(Arc::clone(&search)));
    let home_routes = match home_setup_reader {
        Some(reader) => home_routes.layer(Extension(reader)),
        None => home_routes,
    };
    let mut routes = Router::new()
        .route("/", get(root))
        .route("/favicon.ico", get(favicon))
        .route("/static/{*path}", get(static_asset))
        .route("/api/shell", get(shell_api))
        .route("/api/streams/labels", get(streams_labels_api))
        .merge(badges::routes_with_speech(
            backup_deps.clone(),
            import_route.clone(),
            search,
            speech.catalog.clone(),
            Arc::clone(&speech.readiness),
            agent_reviews,
        ));
    #[cfg(feature = "host")]
    {
        routes = routes
            .merge(dashboard_lock::routes(dashboard_lock_changed.clone()))
            .route("/api/shell/pins", put(pinned_write::put_pins))
            .route("/api/shell/pin-offers", put(pinned_write::put_pin_offers));
    }
    #[cfg(feature = "tiles-dev")]
    let tiles_pins = std::sync::Arc::new(std::sync::Mutex::new(
        solstone_core_tiles::pins::PinRevisionCache::new(),
    ));
    let mut routes = routes
        .route(
            "/api/system/about",
            get(|| async {
                axum::Json(solstone_core_about::host_about(env!("CARGO_PKG_VERSION")))
            }),
        )
        .route(
            "/api/system/status",
            get({
                let journal_root = journal_root.clone();
                let revisions = std::sync::Arc::new(std::sync::Mutex::new(Default::default()));
                #[cfg(feature = "tiles-dev")]
                let tiles_pins = tiles_pins.clone();
                move |fixed_clock: Option<axum::Extension<FixedClock>>| {
                    system::status(
                        journal_root.clone(),
                        revisions.clone(),
                        #[cfg(feature = "tiles-dev")]
                        tiles_pins.clone(),
                        fixed_clock.and_then(|axum::Extension(clock)| clock.0),
                    )
                }
            }),
        )
        .route("/api/system/updates/automatic", post(system::set_automatic))
        .route("/api/system/updates/retry", post(system::retry_automatic))
        .route("/api/system/restart", post(system::restart_journal))
        .route(
            "/sse/events",
            if read_only {
                // No supervisor or bus stands behind a read-only journal.
                let journal_root = journal_root.clone();
                let policy_changed = dashboard_lock_changed.clone();
                get(move || sse::read_only_events(journal_root.clone(), policy_changed.clone()))
            } else {
                get({
                    let journal_root = journal_root.clone();
                    let policy_changed = dashboard_lock_changed.clone();
                    move |capture: Option<
                        Extension<Arc<solstone_core_callosum::BrainStartupCapture>>,
                    >| {
                        sse::events(
                            journal_root.clone(),
                            capture.map(|Extension(capture)| capture),
                            policy_changed.clone(),
                        )
                    }
                })
            },
        );
    for prefix in network::NETWORK_ROUTE_PREFIXES {
        routes = routes
            .merge(network::direct_routes(prefix, pair_windows.clone()))
            .merge(network::router(
                route_journal_root.clone(),
                prefix,
                operation_registry.clone(),
                pair_windows.clone(),
            ))
            .merge(clients::router(prefix, pair_windows.clone()));
    }
    let routes = routes
        .layer(Extension(network_writes::HostLabel(
            network_writes::local_host_label(),
        )))
        .route("/app/devices", get(clients::redirect_app))
        .route("/app/devices/", get(clients::redirect_app))
        .route(
            "/app/network/api/access-highlight/{occurrence}",
            get(owner_notices::network_access_highlight),
        )
        .route("/app/devices/workspace", get(clients::redirect_workspace))
        .route("/app/status", get(redirect_status_app))
        .route("/app/status/", get(redirect_status_app))
        .route("/app/today", get(redirect_today_app))
        .route("/app/today/", get(redirect_today_app))
        .merge(if include_agents {
            Router::new()
                .route("/app/agents/", get(agents_shell))
                .route("/app/agents/workspace", get(agents_workspace))
        } else {
            Router::new()
        })
        .merge(agents_enable::router(
            "/app/agents",
            operation_registry.clone(),
        ))
        .merge(agents_routes.map(|views| views.routes).unwrap_or_default())
        .merge({
            #[cfg(all(feature="journal-pds",not(target_os="ios")))]
            { atmosphere::router(&journal_root,read_only,operation_registry.clone()) }
            #[cfg(not(all(feature="journal-pds",not(target_os="ios"))))]
            { Router::new() }
        })
        .merge({
            #[cfg(feature = "tiles-dev")]
            {
                tiles_routes::router(journal_root.clone(), tiles_pins.clone(), read_only)
            }
            #[cfg(not(feature = "tiles-dev"))]
            {
                Router::new()
            }
        })
        .merge(solstone_core_ingest::api_router(journal_root.clone()))
        .merge({
            let push_portal = std::env::var("SERVICES_PORTAL_URL")
                .unwrap_or_else(|_| agents_enable::DEFAULT_PORTAL_URL.to_owned())
                .trim_end_matches('/')
                .to_owned();
            solstone_core_push::api_router(journal_root.clone(), push_portal)
        })
        .route("/app/speakers/", get(speakers::shell))
        .route("/app/speakers/{day}", get(speakers::shell_for_day))
        .route("/app/speakers/workspace", get(speakers::workspace))
        .route(
            "/app/speakers/static/who_is_this.js",
            get(speakers::who_is_this),
        )
        .route("/app/speakers/api/state", get(speakers::state))
        .route(
            "/app/speakers/api/index",
            get(speakers_calendar::index).layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route("/app/speakers/api/grid", get(speakers_calendar::grid))
        .route("/app/speakers/api/quality", get(speakers_quality::quality))
        .route(
            "/app/speakers/api/owner/status",
            get(speakers_owner::status),
        )
        .route(
            "/app/speakers/api/discovery/cache",
            get(speakers_discovery::cache),
        )
        .route(
            "/app/speakers/api/discovery/cluster/{cluster_id}/presence",
            get(speakers_discovery::presence),
        )
        .route(
            "/app/speakers/api/discovery/resolve-statement",
            get(speakers_discovery::resolve_statement),
        )
        .route(
            "/app/speakers/api/people/search",
            get(speakers_media::people_search),
        )
        .route(
            "/app/speakers/api/serve_audio/{day}/{*rel_path}",
            get(speakers_media::serve_audio),
        )
        .route(
            "/app/speakers/api/speakers/known",
            get(speakers_known::known),
        )
        .route(
            "/app/speakers/api/speakers/{day}/{stream}/{segment_key}",
            get(speakers_review::segment_speakers),
        )
        .route(
            "/app/speakers/api/review/{day}/{stream}/{segment_key}/{source}",
            get(speakers_review::review),
        )
        .route(
            "/app/speakers/api/stats/{month}",
            get(speakers_calendar::stats),
        )
        .route(
            "/app/speakers/api/segments/{day}",
            get(speakers_calendar::segments),
        )
        .route(
            "/app/speakers/api/segments-cli/{day}",
            get(speakers_cli_reads::segments),
        )
        .route(
            "/app/speakers/api/review-cli/{day}/{stream}/{segment_key}/{source}",
            get(speakers_cli_reads::review),
        )
        .route("/app/speakers/api/status", get(speakers_cli_reads::status))
        .route(
            "/app/speakers/api/suggest",
            get(speakers_cli_reads::suggest),
        )
        .route(
            "/app/speakers/api/name-variants/keep-separate",
            get(speakers_cli_reads::keep_separate),
        )
        .route(
            "/app/speakers/api/discovery/dismissals",
            get(speakers_cli_reads::dismissals),
        )
        .route(
            "/app/speakers/api/owner/tag-cli",
            post(speakers_cli_owner::tag),
        )
        .route(
            "/app/speakers/api/owner/confirm-cli",
            post(speakers_cli_owner::confirm),
        )
        .route(
            "/app/speakers/api/owner/reject-cli",
            post(speakers_cli_owner::reject),
        )
        .route(
            "/app/speakers/api/discovery/identify-cli",
            post(speakers_cli_discovery::update_required),
        )
        .route(
            "/app/speakers/api/discovery/identify/operations",
            get(speakers_cli_discovery::operations),
        )
        .route(
            "/app/speakers/api/discovery/identify/operations/{operation_id}",
            get(speakers_cli_discovery::operation),
        )
        .route(
            "/app/speakers/api/bootstrap",
            post(speakers_cli_maintenance::bootstrap),
        )
        .route(
            "/app/speakers/api/resolve-names",
            post(speakers_cli_maintenance::resolve_names),
        )
        .route(
            "/app/speakers/api/seed-from-imports",
            post(speakers_cli_maintenance::seed_from_imports),
        )
        .route(
            "/app/speakers/api/backfill",
            post(speakers_cli_maintenance::backfill),
        )
        .route(
            "/app/speakers/api/backfill/operations/{operation_id}",
            get(speakers_cli_maintenance::backfill_status),
        )
        .route(
            "/app/speakers/api/backfill/operations/{operation_id}/resume",
            post(speakers_cli_maintenance::backfill_resume),
        )
        .route(
            "/app/speakers/api/repair",
            post(speakers_cli_maintenance::repair),
        )
        .route(
            "/app/speakers/api/repair/operations/{operation_id}",
            get(speakers_cli_maintenance::repair_status),
        )
        .route(
            "/app/speakers/api/repair/operations/{operation_id}/resume",
            post(speakers_cli_maintenance::repair_resume),
        )
        .route(
            "/app/speakers/api/backfill-last-seen",
            post(speakers_cli_maintenance::backfill_last_seen),
        )
        .route(
            "/app/speakers/api/reset-voice",
            post(speakers_cli_maintenance::reset_voice),
        )
        .route(
            "/app/speakers/api/wipe",
            post(speakers_cli_maintenance::wipe),
        )
        .route(
            "/app/speakers/api/attribute-segment",
            post(speakers_cli_maintenance::attribute),
        )
        .route(
            "/app/speakers/api/assign-attribution",
            post(speakers_attribution::assign),
        )
        .route(
            "/app/speakers/api/confirm-attribution",
            post(speakers_attribution::confirm),
        )
        .route(
            "/app/speakers/api/correct-attribution",
            post(speakers_attribution::correct),
        )
        .route(
            "/app/speakers/api/propagate-correction",
            post(speakers_attribution::propagate),
        )
        .route(
            "/app/speakers/api/discovery/identify",
            post(speakers_discovery_write::identify),
        )
        .route(
            "/app/speakers/api/voice/identify",
            post(speakers_discovery_write::identify_voice),
        )
        .route(
            "/app/speakers/api/discovery/identify/undo",
            post(speakers_discovery_write::undo),
        )
        .route(
            "/app/speakers/api/discovery/dismiss",
            post(speakers_discovery_write::dismiss),
        )
        .route(
            "/app/speakers/api/discovery/scan",
            post(speakers_discovery_write::scan),
        )
        .route(
            "/app/speakers/api/owner/detect",
            post(speakers_owner_write::detect),
        )
        .route(
            "/app/speakers/api/owner/build-from-tags",
            post(speakers_owner_write::build_from_tags),
        )
        .route(
            "/app/speakers/api/owner/rebuild",
            post(speakers_owner_write::rebuild),
        )
        .route(
            "/app/speakers/api/owner/confirm",
            post(speakers_owner_write::confirm),
        )
        .route(
            "/app/speakers/api/owner/reject",
            post(speakers_owner_write::reject),
        )
        .route(
            "/app/speakers/api/owner/set-aside",
            post(speakers_owner_write::set_aside),
        )
        .route(
            "/app/speakers/api/owner/undo",
            post(speakers_owner_write::undo),
        )
        .route(
            "/app/speakers/api/owner/classify",
            post(speakers_owner_write::classify),
        )
        .route(
            "/app/speakers/api/owner/ready",
            post(speakers_owner_write::ready),
        )
        .route(
            "/app/speakers/api/merge-names",
            post(speakers_cli_entities::merge_names),
        )
        .route(
            "/app/speakers/api/link-import",
            post(speakers_cli_entities::link_import),
        )
        .route("/app/entities/", get(entities::shell))
        .route("/app/entities/workspace", get(entities::workspace))
        .route("/app/more/", get(more_shell))
        .route("/app/more/workspace", get(more_workspace))
        .route("/app/more/static/{*rest}", get(more_static))
        .route("/app/sources/", get(sources_shell))
        .route("/app/sources/email", get(sources_shell))
        .route("/app/sources/email/", get(sources_shell))
        .route("/app/sources/home-assistant", get(sources_shell))
        .route("/app/sources/lunchmoney", get(sources_shell))
        .route("/app/sources/home-assistant/", get(sources_shell))
        .route("/app/sources/lunchmoney/", get(sources_shell))
        .route("/app/sources/bluesky", get(sources_shell))
        .route("/app/sources/bluesky/", get(sources_shell))
        .route("/app/sources/photos", get(sources_shell))
        .route("/app/sources/photos/", get(sources_shell))
        .route("/app/sources/folders/{folder_id}", get(sources_shell))
        .route("/app/sources/folders/{folder_id}/", get(sources_shell))
        .route("/app/sources/granola", get(sources_shell))
        .route("/app/sources/granola/", get(sources_shell))
        .route("/app/sources/plaud", get(sources_shell))
        .route("/app/sources/plaud/", get(sources_shell))
        .route("/app/sources/oura", get(oura_sources_shell))
        .route("/app/sources/oura/", get(oura_sources_shell))
        .route("/app/sources/garmin", get(garmin_sources_shell))
        .route("/app/sources/garmin/", get(garmin_sources_shell))
        .route("/app/sources/workspace", get(sources_workspace))
        .route("/app/sources/static/{*rest}", get(sources_static))
        .merge(photos_library::router())
        .merge(folders_source::router())
        .merge(sources_catalog::router(import_route.clone()))
        .merge(solstone_core_entities::api_router(journal_root.clone()))
        .merge(solstone_core_settings_web::routes_with_speech_packs_and_ocr(
            journal_root.clone(),
            target_use.clone(),
            solstone_core_journal_io::LockOptions::default(),
            solstone_core_settings_web::SpeechPacksService {
                catalog: speech.catalog.clone(),
                readiness: Arc::clone(&speech.readiness),
                control: Arc::clone(&speech.control),
                hosted_caps: solstone_core_system::speech_routing::HostedSpeechCapabilities::production_default(),
                wake_coordinator: Arc::clone(&speech.wake_coordinator),
                wake_sink: speech.wake_sink.clone(),
                os: std::env::consts::OS,
                arch: std::env::consts::ARCH,
            },
            solstone_core_settings_web::OcrPacksService {
                backend: Arc::clone(&speech.ocr_backend),
            },
        ))
        .merge(solstone_core_health_web::routes_with_clock_speech_and_ocr(
            journal_root.clone(),
            match fixed_now {
                Some(ts) => solstone_core_health_web::Clock::fixed(ts),
                None => solstone_core_health_web::Clock::real(),
            },
            speech.catalog.clone(),
            Arc::clone(&speech.readiness),
            Arc::clone(&speech.ocr_backend),
        ))
        .merge(solstone_core_archive_web::routes())
        .merge(solstone_core_profile_web::routes(journal_root.clone()))
        .merge(solstone_core_stats_web::routes_with_talent_roots(
            journal_root.clone(),
            match fixed_now {
                Some(ts) => solstone_core_stats_web::Clock::new(move || ts),
                None => solstone_core_stats_web::Clock::real(),
            },
            payload_roots
                .as_ref()
                .map(|roots| roots.config_directories()),
        ))
        .merge(home_routes)
        .merge({
            let backup = solstone_core_backup_web::routes_with_deps(backup_deps);
            #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
            let backup = atmosphere::protect_backup_routes(backup);
            backup
        })
        .merge({
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            let bundles = match read_only {
                // Some of what it only shows asks a drive, and nothing there
                // is for anybody else.
                true => Router::new(),
                false => solstone_core_bundles_web::routes(journal_root.clone()),
            };
            // A phone's journal has no drives to keep anything on.
            #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
            let bundles = Router::new();
            bundles
        })
        .route("/app/body/", get(body::shell))
        .route("/app/body/trends", get(body::trends))
        .route("/app/body/{day}", get(body::shell_for_day))
        .route("/app/body/workspace", get(body::workspace))
        .route("/app/body/background", get(body::background))
        .merge(solstone_core_convey_body::api_router(journal_root.clone()))
        .merge(items::router_with_clock(journal_root.clone(), fixed_now))
        .merge(year::router_with_clock(journal_root.clone(), fixed_now))
        .merge(notifications::router())
        .merge(export::router(
            journal_root.clone(),
            if read_only {
                export::ExportService::new_read_only(journal_root.clone())
            } else {
                export::ExportService::new(journal_root.clone())
            },
        ))
        .merge(match import_route {
            Some(route) => solstone_core_import_web::routes_with_embedded_without_archive_export(
                journal_root.clone(),
                route,
            ),
            None if read_only => solstone_core_import_web::routes_without_archive_export_read_only(
                journal_root.clone(),
            ),
            None => solstone_core_import_web::routes_without_archive_export(journal_root.clone()),
        })
        .merge({
            let transcripts_clock = match fixed_now {
                Some(ts) => solstone_core_transcripts_web::Clock::fixed(ts),
                None => solstone_core_transcripts_web::Clock::system(),
            };
            if read_only {
                solstone_core_transcripts_web::router_read_only_with_speech(
                    journal_root.clone(),
                    transcripts_clock,
                    || asset_response("/static/shell.html"),
                    speech.catalog.clone(),
                    Arc::clone(&speech.readiness),
                )
            } else {
                solstone_core_transcripts_web::router_with_speech(
                    journal_root.clone(),
                    transcripts_clock,
                    || asset_response("/static/shell.html"),
                    speech.catalog.clone(),
                    Arc::clone(&speech.readiness),
                )
            }
        })
        .merge(solstone_core_map_web::router(journal_root.clone(), || {
            asset_response("/static/shell.html")
        }))
        .route(
            "/app/{app}",
            get(move |app: Path<String>, query: RawQuery| app_bare(app, query, include_agents))
                .fallback(not_found),
        )
        .route("/app/{app}/", get(not_found).fallback(not_found))
        .route("/app/{app}/{*tail}", get(not_found).fallback(not_found))
        .merge(solstone_core_records_web::api_router(journal_root.clone()))
        .merge(match payload_roots {
            Some(roots) => thinking::router_with_roots_and_speech(
                route_journal_root.clone(),
                roots,
                speech.catalog.clone(),
                Arc::clone(&speech.readiness),
            ),
            None => thinking::router_with_speech(
                route_journal_root.clone(),
                speech.catalog.clone(),
                Arc::clone(&speech.readiness),
            ),
        })
        .merge(solstone_core_sol_link::http::init_router_with_host(
            journal_root.clone(),
            setup_host,
        ))
        .merge(solstone_core_facets_web::routes(
            journal_root.clone(),
            match fixed_now {
                Some(ts) => {
                    let facets_root = journal_root.clone();
                    solstone_core_facets_web::Clock::new(move || {
                        ts.to_zoned_datetime(owner_zone(&facets_root))
                    })
                }
                None => solstone_core_facets_web::Clock::owner(journal_root.clone()),
            },
        ))
        .merge(solstone_core_support_web::routes(journal_root.clone()))
        .merge(source_link::source_link_router(
            journal_root.clone(),
            Arc::new(source_link::FilesystemReads),
        ))
        .merge(open_link::open_link_router(journal_root.clone()))
        .layer(Extension(shell))
        .layer(Extension(route_journal_root))
        .layer(Extension(agents_consent_cancel))
        .layer(Extension(HostedLaunchContext(hosted_parent)))
        .layer(Extension(FixedClock(fixed_now)));
    let routes = match agent_reviews {
        Some(reader) => routes.layer(Extension(reader)),
        None => routes,
    };
    // Each hashed asset path answers through these same routes, inside the gates.
    let routes = routes
        .clone()
        .merge(asset_cache::hashed_routes(routes))
        .route_layer(axum::middleware::from_fn(asset_cache::refuse_unknown_hash));
    let track_journal_root = journal_root.clone();
    let document_root = journal_root.clone();
    let routes = session_gate::apply_layer_with_owner(
        routes,
        journal_root,
        include_agents,
        read_only,
        target_use,
    );
    shared_sources::track_requests(form_body_guard::apply_layer(routes), track_journal_root)
        .fallback(not_found)
        .layer(axum::middleware::from_fn(timing::measure))
        .layer(axum::middleware::from_fn_with_state(
            (document_root, read_only),
            asset_cache::apply,
        ))
}

pub(crate) fn asset_response(path: &str) -> Response {
    asset_response_with_status(path, StatusCode::OK)
}

pub(crate) fn asset_response_with_status(path: &str, status: StatusCode) -> Response {
    let Some(asset) = lookup(path) else {
        return not_found_response();
    };
    #[cfg(not(test))]
    {
        Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, asset.content_type)
            .body(asset.to_body())
            .expect("embedded asset response builds")
    }
    #[cfg(test)]
    {
        let (body, probe) = asset.to_body_with_probe();
        let mut response = Response::builder()
            .status(status)
            .header(header::CONTENT_TYPE, asset.content_type)
            .body(body)
            .expect("embedded asset response builds");
        if let Some(probe) = probe {
            response.extensions_mut().insert(probe);
        }
        response
    }
}

pub(crate) use solstone_core_convey_http::window_catalog::not_found_response;

// The front door serves the shell itself: one redirect hop less on every open
// of the root, phones included. The page moves its address to the home view
// before any script reads it.
async fn root() -> Response {
    asset_response("/static/shell.html")
}

async fn favicon() -> Response {
    asset_response("/favicon.ico")
}

async fn static_asset(Path(path): Path<String>) -> Response {
    asset_response(&format!("/static/{path}"))
}

async fn agents_shell() -> Response {
    asset_response("/static/shell.html")
}

async fn agents_workspace() -> Response {
    asset_response("/app/agents/workspace")
}

fn english_window_message(id: &str) -> String {
    window_catalog::text(window_catalog::ENGLISH, id)
}

/// The shell's per-request part. The app table ships in the shell's script
/// bundle; this names which of those apps this router serves, in order, with
/// the journal's version, clock and the owner's pins.
async fn shell_api(
    locale: Option<axum::Extension<ResponseLocale>>,
    fixed_clock: Option<axum::Extension<FixedClock>>,
    Extension(shell): Extension<Arc<ShellPayload>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let mut payload = serde_json::Map::new();
    payload.insert(
        "app_names".to_string(),
        Value::Array(
            shell
                .apps
                .iter()
                .filter(|app| !session_gate::hidden_app(app.name, &journal.0))
                .map(|app| Value::String(app.name.to_owned()))
                .collect(),
        ),
    );
    payload.insert(
        "version".to_string(),
        Value::String(shell.version.to_owned()),
    );
    let zone = owner_zone(&journal.0);
    let fixed_now = fixed_clock.and_then(|Extension(clock)| clock.0);
    let now = fixed_now
        .unwrap_or_else(jiff::Timestamp::now)
        .to_zoned_datetime(zone.clone());
    let label = zone_label(Some(&zone), now.offset().seconds());
    // `today` is for clients with no zone table of their own, like the
    // `solstone` CLI: the journal's day key, which this computer's may not be.
    let mut clock = serde_json::Map::new();
    clock.insert("tz".to_string(), serde_json::json!(zone_name(&zone)));
    clock.insert("label".to_string(), Value::String(label));
    clock.insert(
        "week_start".to_string(),
        serde_json::json!(
            solstone_core_journal_config::owner_week_start(&journal.0).to_sunday_zero_offset()
        ),
    );
    clock.insert(
        "today".to_string(),
        Value::String(solstone_core_time::day_key(now.date())),
    );
    if let Some(ts) = fixed_now {
        clock.insert("now_ms".to_string(), serde_json::json!(ts.as_millisecond()));
    }
    payload.insert("clock".to_string(), Value::Object(clock));
    match pinned::read_shell_pin_state(&journal.0) {
        Ok(mut state) => {
            // Left out of a journal that only reads, whatever was pinned before.
            if !shell.apps.iter().any(|app| app.name == registry::ARCHIVE) {
                state.pinned.retain(|view| view != registry::ARCHIVE);
                state
                    .pin_offers_seen
                    .retain(|view| view != registry::ARCHIVE);
            }
            payload.insert(
                "pinned".to_string(),
                Value::Array(state.pinned.into_iter().map(Value::String).collect()),
            );
            payload.insert(
                "pin_offers_seen".to_string(),
                Value::Array(
                    state
                        .pin_offers_seen
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        Err(error) => {
            return solstone_core_convey_http::envelope::error_envelope(
                "corrupt_config",
                window_catalog::text(
                    locale,
                    "journal.window.shell.error.your.settings.couldn.t.be.read",
                ),
                error.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response();
        }
    }
    payload.insert(
        "portal_language".to_string(),
        solstone_core_journal_config::read_configured_language(&journal.0)
            .and_then(solstone_core_journal_config::portal_language)
            .map_or(Value::Null, Value::String),
    );
    Json(Value::Object(payload)).into_response()
}

async fn more_shell() -> Response {
    asset_response("/static/shell.html")
}

async fn more_workspace() -> Response {
    asset_response("/app/more/workspace")
}

async fn more_static(Path(rest): Path<String>) -> Response {
    asset_response(&format!("/app/more/static/{rest}"))
}

async fn sources_shell() -> Response {
    asset_response("/static/shell.html")
}

async fn oura_sources_shell() -> Response {
    desktop_source_shell_for(solstone_core_settings_web::OURA_AVAILABLE)
}

async fn garmin_sources_shell() -> Response {
    desktop_source_shell_for(solstone_core_settings_web::GARMIN_AVAILABLE)
}

fn desktop_source_shell_for(available: bool) -> Response {
    if !available {
        return StatusCode::NOT_FOUND.into_response();
    }
    asset_response("/static/shell.html")
}

async fn sources_workspace() -> Response {
    asset_response("/app/sources/workspace")
}

async fn sources_static(Path(rest): Path<String>) -> Response {
    asset_response(&format!("/app/sources/static/{rest}"))
}

/// What each stream is called, for every page. It reads the whole stream
/// registry, which a long import can make tens of thousands of files, so it
/// never runs on an async worker.
async fn streams_labels_api(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(journal): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    spawn_blocking_response(OwnerReadRole::StreamLabels, move || {
        stream_labels(locale, &journal.0)
    })
    .await
}

fn stream_labels(locale: &str, journal: &std::path::Path) -> Response {
    use solstone_core_home::provenance::{
        LabelTableStatus, load_stream_labels, rendered_stream_labels, rendered_stream_says,
    };
    let table = load_stream_labels(journal);
    let status = match table.status {
        LabelTableStatus::Failed => {
            return Json(serde_json::json!({ "status": "failed" })).into_response();
        }
        LabelTableStatus::Complete => "complete",
        LabelTableStatus::Partial => "partial",
    };
    Json(serde_json::json!({
        "status": status,
        "labels": rendered_stream_labels(locale, &table),
        "says": rendered_stream_says(&table),
    }))
    .into_response()
}

/// A bare app path redirects to the app's root and keeps its query, so a link
/// that carries context into an app still carries it after the redirect.
async fn app_bare(
    Path(app): Path<String>,
    RawQuery(query): RawQuery,
    include_agents: bool,
) -> Response {
    if served_app(&app, include_agents).is_some() {
        let location = match query.filter(|query| !query.is_empty()) {
            Some(query) => format!("/app/{app}/?{query}"),
            None => format!("/app/{app}/"),
        };
        return Redirect::permanent(&location).into_response();
    }
    not_found_response()
}

async fn redirect_status_app(RawQuery(query): RawQuery) -> Response {
    let location = match query.filter(|query| !query.is_empty()) {
        Some(query) => format!("/app/health/?{query}"),
        None => "/app/health/".to_owned(),
    };
    Redirect::permanent(&location).into_response()
}

async fn redirect_today_app(RawQuery(query): RawQuery) -> Response {
    let location = match query.filter(|query| !query.is_empty()) {
        Some(query) => format!("/app/home/?{query}"),
        None => "/app/home/".to_owned(),
    };
    Redirect::permanent(&location).into_response()
}

async fn not_found() -> Response {
    not_found_response()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use serde_json::Value;
    use tower::ServiceExt;

    use super::{prepare_read_only, read_only_router, router};
    use crate::registry::APP_REGISTRY;

    #[cfg(all(
        feature = "host",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[test]
    fn waiting_recordings_are_looked_for_when_a_wake_is_due_and_every_ten_minutes() {
        use std::time::{Duration, Instant};

        let last = Instant::now();
        let seconds = |repeat_after: Option<u64>| {
            let last_pass = tokio::time::Instant::from_std(last);
            let due = repeat_after.map(|after| last + Duration::from_secs(after));
            (super::next_wake_pass(last_pass, due) - last_pass).as_secs()
        };
        assert_eq!(seconds(None), 600);
        assert_eq!(seconds(Some(120)), 120);
        // Left due by a pass that ended early.
        assert_eq!(seconds(Some(0)), 30);
        assert_eq!(seconds(Some(6 * 60 * 60)), 600);
    }

    #[cfg(pseudo_locale_window)]
    #[test]
    fn pseudo_locale_window_shell_assets_and_tables_are_bracketed() {
        fn assert_bracketed_clean(label: &str, s: impl AsRef<str>, allowed: &[&str]) {
            let s = s.as_ref();
            assert!(
                s.contains('\u{27e6}') && s.contains('\u{27e7}'),
                "missing pseudo-locale brackets in {label}: {s:?}"
            );
            let mut rest = String::new();
            let mut depth = 0usize;
            for ch in s.chars() {
                if ch == '\u{27e6}' {
                    depth += 1;
                    rest.push(' ');
                } else if ch == '\u{27e7}' {
                    depth = depth.saturating_sub(1);
                    rest.push(' ');
                } else if depth == 0 {
                    rest.push(ch);
                }
            }
            assert_eq!(depth, 0, "unbalanced brackets in {label}: {s:?}");
            for token in rest.split(|c: char| !c.is_ascii_alphanumeric()) {
                if token.len() >= 2 && !allowed.contains(&token) {
                    panic!("unbracketed token {token:?} in {label}: {s:?}");
                }
            }
        }
        fn strip_html_tags(html: &str) -> String {
            let mut out = String::with_capacity(html.len());
            let mut in_tag = false;
            for ch in html.chars() {
                if ch == '<' {
                    in_tag = true;
                    out.push(' ');
                } else if ch == '>' {
                    in_tag = false;
                    out.push(' ');
                } else if !in_tag {
                    out.push(ch);
                }
            }
            out
        }
        let shell_html = String::from_utf8(crate::assets::served_bytes("/static/shell.html"))
            .expect("shell html utf8");
        assert!(
            shell_html.contains('\u{27e6}') && shell_html.contains('\u{27e7}'),
            "expected pseudo-locale brackets in built shell.html"
        );
        let tables = crate::assets::copy_tables(crate::window_catalog::ENGLISH);
        assert!(
            tables.network.contains('\u{27e6}') && tables.speakers.contains('\u{27e6}'),
            "expected pseudo-locale brackets in COPY_TABLES"
        );
        let registry = crate::registry::shell_registry();
        assert!(registry.apps.len() >= 25);
        for app in &registry.apps {
            if !app.label.is_empty() {
                assert_bracketed_clean(app.name, &app.label, &["solstone"]);
            }
        }
        let nf = crate::window_catalog::not_found(crate::window_catalog::ENGLISH);
        assert_bracketed_clean("not_found", strip_html_tags(&nf), &[]);
        let redir = solstone_core_convey_http::window_catalog::redirect_body(
            "/app/home/",
            crate::window_catalog::ENGLISH,
        );
        assert_bracketed_clean("redirect_body", strip_html_tags(&redir), &["app", "home"]);
        let thinking = solstone_core_thinking_copy::lanes(crate::window_catalog::ENGLISH);
        assert!(!thinking.is_empty());
        for lane in &thinking {
            assert_bracketed_clean("thinking.lane", &lane.label, &[]);
        }
    }

    #[tokio::test]
    async fn embedded_stats_uses_validated_payload_generators_and_owner_overrides() {
        let journal = tempfile::TempDir::new().unwrap();
        let payload = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000},"talent_overrides":{"talent.system.disabled":{"disabled":true}}}"#,
        )
        .unwrap();
        fs::write(journal.path().join("stats.json"), br#"{"fixture":42}"#).unwrap();
        for anchor in [
            "solstone/talent/journal/contract/bundle.json",
            "solstone/think/contract/layout.json",
            "solstone/think/templates/segment_preamble.md",
        ] {
            let path = payload.path().join(anchor);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{}").unwrap();
        }
        for relative in [
            "solstone/talent/fixture.md",
            "solstone/talent/disabled.md",
            "solstone/apps/fixtureapp/talent/day.md",
        ] {
            let path = payload.path().join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(
                path,
                "{\n\"type\":\"generate\",\"max_output_tokens\":512,\"output\":\"md\"\n}\nfixture",
            )
            .unwrap();
        }
        let response =
            super::router_with_payload_root(journal.path().to_path_buf(), payload.path())
                .unwrap()
                .oneshot(
                    Request::get("/app/stats/api/stats")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(body["stats"]["fixture"], 42);
        let generators = body["generators"].as_object().unwrap();
        assert_eq!(generators.len(), 2);
        assert!(generators.contains_key("fixture"));
        assert!(generators.contains_key("fixtureapp:day"));
        assert!(!generators.contains_key("disabled"));
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn renewal_drain_retains_active_work_across_concurrent_and_cancelled_waiters() {
        use std::{future::Future, task::Poll};
        let (release, blocked) = tokio::sync::oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            let _ = blocked.await;
        });
        let slot = tokio::sync::Mutex::new(Some(task));
        let mut first = Box::pin(super::join_embedded_renewal(&slot));
        let mut second = Box::pin(super::join_embedded_renewal(&slot));
        assert!(
            std::future::poll_fn(|cx| Poll::Ready(first.as_mut().poll(cx)))
                .await
                .is_pending()
        );
        assert!(
            std::future::poll_fn(|cx| Poll::Ready(second.as_mut().poll(cx)))
                .await
                .is_pending()
        );
        drop(first);
        assert!(
            std::future::poll_fn(|cx| Poll::Ready(second.as_mut().poll(cx)))
                .await
                .is_pending()
        );
        release.send(()).unwrap();
        second.await;
        assert!(slot.lock().await.is_none());
    }

    #[tokio::test]
    async fn stream_labels_serve_words_with_what_they_say_and_fail_whole() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("journal root");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .expect("journal config");
        fs::create_dir_all(journal.path().join("streams")).expect("streams directory");
        fs::write(
            journal.path().join("streams/s1.json"),
            br#"{"name":"s1","kind":"observer","host":null,"platform":null,"created_at":1,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:1","source":"audio"}"#,
        )
        .expect("stream record");
        let read = |app: axum::Router| async move {
            let response = app
                .oneshot(
                    Request::get("/api/streams/labels")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK);
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            serde_json::from_slice::<Value>(&body).expect("json")
        };
        let app = super::router_with_hosted_parent(journal.path().to_path_buf(), None, None);
        let body = read(app.clone()).await;
        assert_eq!(body["status"], "complete");
        assert!(body["labels"]["s1"].is_string());
        assert_eq!(body["says"]["s1"]["what"], "audio");
        assert_eq!(body["says"]["s1"]["imported"], false);
        fs::write(journal.path().join("streams/broken.json"), b"{").expect("broken record");
        let body = read(app).await;
        assert_eq!(body["status"], "failed");
        assert!(body.get("labels").is_none() && body.get("says").is_none());
    }

    #[test]
    fn activities_remains_a_known_native_app() {
        assert!(crate::registry::known_app("activities").is_some());
    }

    #[tokio::test]
    async fn sources_shell_and_workspace_are_served() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("journal root");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .expect("journal config");
        let app = router(journal.path().to_path_buf());
        for path in [
            "/app/sources/",
            "/app/sources/email",
            "/app/sources/email/",
            "/app/sources/home-assistant",
            "/app/sources/lunchmoney",
            "/app/sources/home-assistant/",
            "/app/sources/lunchmoney/",
            "/app/sources/bluesky",
            "/app/sources/bluesky/",
            "/app/sources/folders/f-1",
            "/app/sources/folders/f-1/",
            "/app/sources/granola",
            "/app/sources/granola/",
            "/app/sources/plaud",
            "/app/sources/plaud/",
            "/app/sources/workspace",
            "/app/sources/static/selective_sync_frame.js",
            "/app/sources/static/email_source.js",
            "/app/sources/static/home_assistant.js",
            "/app/sources/static/lunchmoney.js",
            "/app/sources/static/bluesky_source.js",
            "/app/sources/static/photos_source.js",
            "/app/sources/static/folder_photos_source.js",
            "/app/sources/static/granola_source.js",
            "/app/sources/static/plaud_source.js",
            "/app/sources/static/oura_source.js",
            "/app/sources/static/garmin_source.js",
            "/app/sources/static/sources.js",
        ] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            let text = String::from_utf8(body.to_vec()).expect("utf-8");
            assert!(!text.contains("404 Not Found"), "{path}");
            if path.ends_with("workspace") {
                assert!(text.contains("id=\"sources-root\""), "{path}");
            }
        }
        for path in ["/app/sources/oura", "/app/sources/oura/"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(
                response.status(),
                super::desktop_source_shell_for(solstone_core_settings_web::OURA_AVAILABLE)
                    .status(),
                "{path}"
            );
        }
        // `/app/sources/garmin` follows `GARMIN_AVAILABLE` on live routes and returns 404 when unavailable.
        let expected_garmin_status = if solstone_core_settings_web::GARMIN_AVAILABLE {
            StatusCode::OK
        } else {
            StatusCode::NOT_FOUND
        };
        for path in ["/app/sources/garmin", "/app/sources/garmin/"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(response.status(), expected_garmin_status, "{path}");
        }
        assert_eq!(
            super::desktop_source_shell_for(true).status(),
            StatusCode::OK
        );
        assert_eq!(
            super::desktop_source_shell_for(false).status(),
            StatusCode::NOT_FOUND
        );
        // `/app/sources/photos` always serves the shell on a fresh journal, with a capable device,
        // and when `photos_library.enabled: false` (so the detail view can render its state).
        for path in ["/app/sources/photos", "/app/sources/photos/"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
        }
        solstone_core_photos_library::record_capable_device(
            journal.path(),
            "sha256:capable-iphone",
            Some("Test iPhone"),
            Some("iphone"),
        )
        .expect("record capable iphone");
        for path in ["/app/sources/photos", "/app/sources/photos/"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
        }
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000},"photos_library":{"enabled":false}}"#,
        )
        .expect("journal config with photos disabled");
        for path in ["/app/sources/photos", "/app/sources/photos/"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("router responds");
            assert_eq!(response.status(), StatusCode::OK, "{path}");
        }
    }

    #[tokio::test]
    async fn menu_counts_the_whole_available_queue_once() {
        use serde_json::json;
        use solstone_core_mcp_endpoint::suggestions::store;

        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for dir in ["config", "entities/ada", "facets"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .unwrap();
        fs::write(
            root.join("entities/ada/entity.json"),
            br#"{"id":"ada","name":"Ada Elm","type":"Person"}"#,
        )
        .unwrap();
        fs::write(
            root.join("facets/review-candidates.jsonl"),
            br#"{"name":"garden","name_key":"garden","status":"open","count":5,"window_days":14,"evidence":{"samples":[]}}"#,
        )
        .unwrap();
        fs::create_dir_all(store::records_dir(root)).unwrap();
        // The last baseline no longer matches. The other cards span two pages.
        for n in 1..=22 {
            let id = format!("sc_{n:032x}");
            let card = json!({
                "id":id, "schema":1, "status":"pending", "kind":"name", "basis":"owner_said",
                "reason":"Garden", "operation_id":id, "request_sha256":format!("{n:064x}"),
                "similarity_key":id, "authority_id":"bearer:garden", "label":"Garden",
                "source":format!("{n:08x}"), "created_at":"2026-04-10T10:00:00Z",
                "updated_at":"2026-04-10T10:00:00Z", "tool_result":{},
                "target":{"entity_id":"ada"}, "value":{"text":"Ada E.","mode":"also_known_as"},
                "baseline":{"name":if n == 22 { "Ada Fir" } else { "Ada Elm" },
                    "type":"Person","aka":null,"blocked":null,"owner_answers":[]}
            });
            fs::write(store::record_path(root, &id), card.to_string()).unwrap();
        }
        for (case, expected) in [
            ("unmounted", json!(1)),
            ("mounted", json!(22)),
            ("corrupt", Value::Null),
            ("absent", json!(1)),
            ("inaccessible", Value::Null),
        ] {
            let mounted = case != "unmounted";
            match case {
                "corrupt" => fs::write(store::records_dir(root).join("broken.json"), b"{").unwrap(),
                "absent" => fs::rename(store::suggestions_dir(root), root.join("old")).unwrap(),
                "inaccessible" => fs::write(store::suggestions_dir(root), b"").unwrap(),
                _ => {}
            }
            let app = super::router_with_hosted_parent(
                root.to_owned(),
                None,
                mounted.then(super::test_agent_views),
            );
            for (path, key) in [
                ("/app/curation/api/summary", "to_review"),
                ("/api/shell/badges", "curation"),
            ] {
                let response = app
                    .clone()
                    .oneshot(Request::get(path).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::OK);
                let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
                let body: Value = serde_json::from_slice(&bytes).unwrap();
                assert_eq!(body.get(key), Some(&expected), "{path}");
                if key == "curation" {
                    assert!(body["home"]["issues"].is_number());
                }
            }
        }
    }

    #[tokio::test]
    async fn every_served_app_redirects_its_bare_path_including_the_mounted_agents_app() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("journal root");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000},"bundles":{"released":true}}"#,
        )
        .expect("journal config");
        for include_agents in [false, true] {
            let app = super::router_with_hosted_parent(
                journal.path().to_path_buf(),
                None,
                include_agents.then(super::test_agent_views),
            );
            for definition in crate::registry::served_apps(include_agents) {
                let path = format!("/app/{}", definition.name);
                let response = app
                    .clone()
                    .oneshot(Request::get(&path).body(Body::empty()).expect("request"))
                    .await
                    .expect("router responds");
                assert_eq!(
                    response.status(),
                    StatusCode::PERMANENT_REDIRECT,
                    "{path} (agents mounted: {include_agents})"
                );
                assert_eq!(
                    response
                        .headers()
                        .get(header::LOCATION)
                        .and_then(|value| value.to_str().ok()),
                    Some(format!("{path}/").as_str()),
                    "{path}"
                );
            }
            let agents = app
                .clone()
                .oneshot(
                    Request::get("/app/agents")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("router responds");
            let expected = if include_agents {
                StatusCode::PERMANENT_REDIRECT
            } else {
                StatusCode::NOT_FOUND
            };
            assert_eq!(
                agents.status(),
                expected,
                "agents mounted: {include_agents}"
            );
        }
    }

    #[tokio::test]
    async fn a_bare_app_redirect_keeps_its_query() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("journal root");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .expect("journal config");
        let app = super::router_with_hosted_parent(journal.path().to_path_buf(), None, None);
        let query = "voice_day=20260731&voice_stream=field&voice_segment_key=090000_300&voice_source=audio&voice_sentence_id=3";
        let response = app
            .oneshot(
                Request::get(format!("/app/speakers?{query}"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            response
                .headers()
                .get(header::LOCATION)
                .and_then(|value| value.to_str().ok()),
            Some(format!("/app/speakers/?{query}").as_str())
        );
    }

    #[tokio::test]
    async fn no_registry_app_is_served_a_not_implemented_response() {
        let journal = tempfile::TempDir::new_in("/var/tmp").expect("journal root");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::write(
            journal.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .expect("journal config");
        let app = router(journal.path().to_path_buf());

        for definition in APP_REGISTRY {
            for path in [
                format!("/app/{}/", definition.name),
                format!("/app/{}/workspace", definition.name),
            ] {
                let response = app
                    .clone()
                    .oneshot(Request::get(&path).body(Body::empty()).expect("request"))
                    .await
                    .expect("router responds");
                assert_ne!(response.status(), StatusCode::NOT_IMPLEMENTED, "{path}");
            }
        }
    }

    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    #[tokio::test]
    async fn converted_transcripts_and_search_routes_are_real_and_unserved_paths_are_404() {
        let root = std::env::temp_dir().join(format!(
            "solstone-convey-shell-transcripts-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .unwrap();
        let analyzed = root.join("chronicle/20260731/field/090000_300");
        fs::create_dir_all(&analyzed).unwrap();
        fs::write(analyzed.join("audio.flac"), b"raw").unwrap();
        fs::write(analyzed.join("audio.jsonl"), b"{\"start\":\"00:00:01\"}\n").unwrap();
        let deleted = root.join("chronicle/20260731/field/090001_300");
        fs::create_dir_all(deleted.join("talents")).unwrap();
        fs::write(deleted.join("audio.flac"), b"raw").unwrap();
        fs::write(deleted.join("audio.jsonl"), b"{}\n").unwrap();
        fs::write(deleted.join("stream.json"), b"{}").unwrap();
        fs::write(deleted.join("talents/sense.json"), b"{}").unwrap();

        assert!(!APP_REGISTRY.iter().any(|app| app.name == "transcripts"));
        assert!(APP_REGISTRY.iter().any(|app| app.name == "memories"));
        let app = router(root.clone());
        let reprocess = app
            .clone()
            .oneshot(
                Request::post("/app/transcripts/api/segment/20260731/field/090000_300/reprocess")
                    .body(Body::from(r#"{"modality":"audio"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reprocess.status(), StatusCode::BAD_REQUEST);
        let reprocess_body: Value =
            serde_json::from_slice(&to_bytes(reprocess.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(reprocess_body["reason_code"], "invalid_operation_for_state");

        let deleted = app
            .clone()
            .oneshot(
                Request::delete("/app/transcripts/api/segment/20260731/field/090001_300")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::OK);
        let deleted: Value =
            serde_json::from_slice(&to_bytes(deleted.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert!(deleted["trash"]["id"].is_string(), "{deleted}");

        for (path, expected) in [
            ("/app/memories/", StatusCode::OK),
            ("/app/memories/workspace", StatusCode::OK),
            ("/app/memories/20260731", StatusCode::OK),
            ("/app/transcripts/", StatusCode::TEMPORARY_REDIRECT),
            ("/app/transcripts/api/open-day", StatusCode::OK),
            ("/app/transcripts/workspace", StatusCode::OK),
            ("/app/transcripts/20260731", StatusCode::TEMPORARY_REDIRECT),
            ("/app/transcripts/api/index", StatusCode::OK),
            ("/app/transcripts/api/stats/202607", StatusCode::OK),
            ("/app/transcripts/api/ranges/20260731", StatusCode::OK),
            ("/app/transcripts/api/segments/20260731", StatusCode::OK),
            ("/app/transcripts/api/day/20260731", StatusCode::OK),
            ("/app/transcripts/api/read/20260731", StatusCode::OK),
            (
                "/app/transcripts/api/segment/20260731/field/090000_300",
                StatusCode::OK,
            ),
            (
                "/app/transcripts/api/serve_file/20260731/field/090000_300/audio.flac",
                StatusCode::OK,
            ),
            ("/app/search/", StatusCode::OK),
            ("/app/search", StatusCode::PERMANENT_REDIRECT),
            ("/app/health", StatusCode::PERMANENT_REDIRECT),
            ("/app/health/", StatusCode::OK),
            ("/app/search/workspace", StatusCode::OK),
            ("/app/search/api/agents?day=20260731", StatusCode::OK),
            (
                "/app/search/api/read?path=config/journal.json",
                StatusCode::OK,
            ),
        ] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), expected, "{path}");
        }
        let search = app
            .clone()
            .oneshot(
                Request::get("/app/search/api/search?q=native-route-registration-probe")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(search.status(), StatusCode::NOT_FOUND);

        for path in ["/app/chat/", "/app/chat/api/state"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
        }

        let missing = app
            .oneshot(
                Request::get("/native-route-registration-probe")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            missing.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
        assert_eq!(
            to_bytes(missing.into_body(), usize::MAX).await.unwrap().as_ref(),
            b"<!doctype html>\n<html lang=en>\n<title>404 Not Found</title>\n<h1>Not Found</h1>\n<p>The requested URL was not found on the server. If you entered the URL manually please check your spelling and try again.</p>\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn status_app_alias_redirects_permanently_when_established_and_stays_session_gated() {
        let unestablished = tempfile::TempDir::new_in("/var/tmp").unwrap();
        let gated_app = router(unestablished.path().to_path_buf());
        for path in ["/app/status", "/app/status/"] {
            let response = gated_app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::FOUND, "{path}");
            assert_eq!(response.headers()[header::LOCATION], "/init", "{path}");
        }

        let established = tempfile::TempDir::new_in("/var/tmp").unwrap();
        fs::create_dir_all(established.path().join("config")).unwrap();
        fs::write(
            established.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .unwrap();
        let app = router(established.path().to_path_buf());
        for (path, expected_location) in [
            ("/app/status", "/app/health/"),
            ("/app/status/", "/app/health/"),
            ("/app/status?day=20261124", "/app/health/?day=20261124"),
            ("/app/status/?day=20261124", "/app/health/?day=20261124"),
        ] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT, "{path}");
            assert_eq!(
                response.headers()[header::LOCATION],
                expected_location,
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn today_app_alias_redirects_permanently_when_established_and_stays_session_gated() {
        let unestablished = tempfile::TempDir::new_in("/var/tmp").unwrap();
        let gated_app = router(unestablished.path().to_path_buf());
        for path in ["/app/today", "/app/today/"] {
            for request in [
                Request::get(path).body(Body::empty()).unwrap(),
                Request::post(path).body(Body::empty()).unwrap(),
            ] {
                let method = request.method().clone();
                let response = gated_app.clone().oneshot(request).await.unwrap();
                assert_eq!(response.status(), StatusCode::FOUND, "{method} {path}");
                assert_eq!(
                    response.headers()[header::LOCATION],
                    "/init",
                    "{method} {path}"
                );
            }
        }

        let established = established_temp_journal();
        let app = router(established.path().to_path_buf());
        for (path, expected_location) in [
            ("/app/today", "/app/home/"),
            ("/app/today/", "/app/home/"),
            ("/app/today?", "/app/home/"),
            ("/app/today/?", "/app/home/"),
            ("/app/today?day=20261205", "/app/home/?day=20261205"),
            ("/app/today/?day=20261205", "/app/home/?day=20261205"),
        ] {
            for request in [
                Request::get(path).body(Body::empty()).unwrap(),
                Request::head(path).body(Body::empty()).unwrap(),
            ] {
                let method = request.method().clone();
                let response = app.clone().oneshot(request).await.unwrap();
                assert_eq!(
                    response.status(),
                    StatusCode::PERMANENT_REDIRECT,
                    "{method} {path}"
                );
                assert_eq!(
                    response.headers()[header::LOCATION],
                    expected_location,
                    "{method} {path}"
                );
            }
        }

        for path in ["/app/today", "/app/today/"] {
            let response = app
                .clone()
                .oneshot(Request::post(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "POST {path}"
            );
        }

        for path in ["/app/today/foo", "/app/today/api/pulse"] {
            let response = app
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND, "GET {path}");
        }
    }

    fn established_temp_journal() -> tempfile::TempDir {
        // Windows opens a journal only by a path with its drive letter.
        let scratch = if cfg!(windows) {
            std::env::temp_dir()
        } else {
            std::path::PathBuf::from("/var/tmp")
        };
        let dir = tempfile::TempDir::new_in(scratch).unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(
            dir.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600},"timezone":"UTC"}"#,
        )
        .unwrap();
        dir
    }

    #[tokio::test]
    async fn read_only_guard_enforces_host_precedence_methods_blocked_gets_and_sse() {
        let journal = established_temp_journal();
        let app = read_only_router(
            journal.path().to_path_buf(),
            None,
            vec!["demo.solstone.app".to_owned(), "[2001:db8::1]".to_owned()],
        );

        // Host-before-method precedence: disallowed or missing Host returns 403 even on POST or /init.
        for (method, path, host) in [
            ("POST", "/api/shell/pins", Some("evil.example")),
            ("GET", "/init", Some("evil.example")),
            ("GET", "/api/shell", None),
            ("GET", "/api/shell", Some("2001:db8::1")),
        ] {
            let mut builder = Request::builder().method(method).uri(path);
            if let Some(h) = host {
                builder = builder.header(header::HOST, h);
            }
            let response = app
                .clone()
                .oneshot(builder.body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::FORBIDDEN,
                "{method} {path} {host:?}"
            );
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(body["reason_code"], "host_not_allowed");
        }

        // Configured plain and bracketed IPv6 extra hosts succeed.
        for host in [
            "localhost",
            "demo.solstone.app",
            "DEMO.SOLSTONE.APP:443",
            "[2001:db8::1]",
            "[2001:DB8::1]:8080",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::get("/api/shell")
                        .header(header::HOST, host)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "host {host}");
        }

        // Non-GET/HEAD methods return 405 with Allow: GET, HEAD and reason_code "read_only" (never 403).
        for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri("/api/shell/pins")
                        .header(header::HOST, "localhost")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "{method}"
            );
            assert_eq!(response.headers()[header::ALLOW], "GET, HEAD", "{method}");
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(body["reason_code"], "read_only", "{method}");
        }

        // Blocked GET/HEAD paths (including trailing-slash variants) return 405 read_only.
        for method in ["GET", "HEAD"] {
            for path in [
                "/app/export/api/estimate",
                "/app/export/api/estimate/",
                "/app/import/api/journal-archive/export",
                "/app/import/api/journal-archive/export/",
                "/api/push/vapid-key",
                "/api/push/vapid-key/",
                "/init",
                "/init/",
                "/init/api/state",
            ] {
                let response = app
                    .clone()
                    .oneshot(
                        Request::builder()
                            .method(method)
                            .uri(path)
                            .header(header::HOST, "localhost")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(
                    response.status(),
                    StatusCode::METHOD_NOT_ALLOWED,
                    "{method} {path}"
                );
                assert_eq!(response.headers()[header::ALLOW], "GET, HEAD");
                if method == "GET" {
                    let body: Value = serde_json::from_slice(
                        &to_bytes(response.into_body(), usize::MAX).await.unwrap(),
                    )
                    .unwrap();
                    assert_eq!(body["reason_code"], "read_only", "{method} {path}");
                }
            }
        }

        // GET /api/push/paired-alerts is strictly read-only (200, zero writes); POST stays 405 read_only.
        let mut get_paired = Request::get("/api/push/paired-alerts")
            .header(header::HOST, "localhost")
            .body(Body::empty())
            .unwrap();
        get_paired
            .extensions_mut()
            .insert(solstone_core_convey_http::identity::AccessBasis::Localhost);
        let paired_get = app.clone().oneshot(get_paired).await.unwrap();
        assert_eq!(paired_get.status(), StatusCode::OK);
        assert!(!journal.path().join("config/push-alert-pause.json").exists());
        assert!(
            !journal
                .path()
                .join("config/push-registry.json.lock")
                .exists()
        );
        let paired_post = app
            .clone()
            .oneshot(
                Request::post("/api/push/paired-alerts")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(paired_post.status(), StatusCode::METHOD_NOT_ALLOWED);

        // /sse/events stays live and returns text/event-stream (not 204 or 405).
        let sse = app
            .oneshot(
                Request::get("/sse/events")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(sse.status(), StatusCode::OK);
        let content_type = sse
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(
            content_type.starts_with("text/event-stream"),
            "unexpected SSE content-type: {content_type}"
        );
    }

    async fn first_continuity(app: Router) -> String {
        use futures_util::StreamExt;
        let response = app
            .oneshot(
                Request::get("/sse/events")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let mut body = response.into_body().into_data_stream();
        let mut wire = String::new();
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while !wire.contains("event: continuity") || !wire.ends_with("\n\n") {
                let chunk = body.next().await.expect("stream open").unwrap();
                wire.push_str(std::str::from_utf8(&chunk).unwrap());
            }
        })
        .await
        .expect("continuity arrives");
        let frame = wire
            .split("\n\n")
            .find(|f| f.contains("event: continuity"))
            .unwrap();
        let data = frame
            .lines()
            .find_map(|l| l.strip_prefix("data: "))
            .unwrap();
        serde_json::from_str::<Value>(data).unwrap()["state"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    #[tokio::test]
    async fn read_only_live_stream_is_a_journal_at_rest_and_the_owner_stream_is_the_bus() {
        let journal = established_temp_journal();
        let read_only = read_only_router(journal.path().to_path_buf(), None, Vec::new());
        assert_eq!(first_continuity(read_only).await, "connected");
        // No supervisor runs here either; the owner's stream reports its bus as it is.
        let owner = router(journal.path().to_path_buf());
        assert_ne!(first_continuity(owner).await, "connected");
    }

    #[tokio::test]
    async fn read_only_notification_reads_are_mounted_and_versioned() {
        use solstone_core_convey_http::identity::AccessBasis;

        let journal = established_temp_journal();
        let text = solstone_core_push::owner_notice::NoticeText {
            title: "read only title".to_owned(),
            body: "kept".to_owned(),
            open: Some("/app/settings".to_owned()),
            history_target: None,
            record_as_event: false,
        };
        assert_eq!(
            solstone_core_push::owner_notice::raise(
                journal.path(),
                "https://portal.test",
                "disk_low:journal",
                &text,
                time::OffsetDateTime::UNIX_EPOCH,
            ),
            solstone_core_push::owner_notice::Transition::Raised
        );
        let app = read_only_router(journal.path().to_path_buf(), None, Vec::new());
        let get = |path: String| {
            let app = app.clone();
            async move {
                let mut request = Request::get(&path)
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap();
                request.extensions_mut().insert(AccessBasis::Localhost);
                let response = app.oneshot(request).await.unwrap();
                let status = response.status();
                let body: Value = serde_json::from_slice(
                    &to_bytes(response.into_body(), usize::MAX).await.unwrap(),
                )
                .unwrap();
                (status, body)
            }
        };
        let (status, listed) = get("/api/notifications".to_owned()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(listed["protocol_version"], 1);
        assert_eq!(listed["items"][0]["title"], "read only title");
        let id = listed["items"][0]["id"].as_str().unwrap().to_owned();
        let generation = listed["generation"].as_str().unwrap().to_owned();
        let (status, detail) = get(format!("/api/notifications/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(detail["protocol_version"], 1);
        assert_eq!(detail["item"]["title"], "read only title");
        let (status, changes) = get(format!(
            "/api/notifications/changes?generation={generation}&since=0&wait=0"
        ))
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(changes["protocol_version"], 1);
        for (method, path) in [
            ("DELETE", format!("/api/notifications/{id}")),
            ("POST", "/api/notifications/device".to_owned()),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(&path)
                        .header(header::HOST, "localhost")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "{method}"
            );
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(body["reason_code"], "read_only", "{method}");
        }
    }

    #[tokio::test]
    async fn device_notification_honors_shell_guards_and_wakes_sse_silently() {
        use std::sync::Arc;

        use futures_util::StreamExt;
        use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
        use solstone_core_sol_link::DeviceDoorAuthorization;
        use solstone_core_sol_link::ledger::{
            AuthorizationLedger, AuthorizedClientsRead, ClientEntry, ClientRole,
        };
        use tokio::sync::watch;

        let cid_str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid = LinkedDeviceCid::try_from(cid_str).expect("valid cid");
        let linked = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid,
            leaf_spki: vec![0x30, 0x00],
        };
        let now = time::OffsetDateTime::now_utc();
        let at = format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            now.year(),
            u8::from(now.month()),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
        let payload = serde_json::json!({
            "event_id": "55555555555555555555555555555501",
            "kind": "mac_update",
            "at": at,
            "read": false,
        })
        .to_string();

        // 1. session_gate redirects an unestablished journal to /init.
        let unestablished = tempfile::TempDir::new_in("/var/tmp").expect("temp dir");
        let app_unestablished = router(unestablished.path().to_path_buf());
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.clone()))
            .unwrap();
        req.extensions_mut().insert(linked.clone());
        let resp = app_unestablished.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FOUND);
        assert_eq!(
            resp.headers()
                .get(header::LOCATION)
                .and_then(|v| v.to_str().ok()),
            Some("/init")
        );

        // 2. form_body_guard refuses text/plain on the composed router.
        let journal = established_temp_journal();
        let app_shell = router(journal.path().to_path_buf());
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Body::from(payload.clone()))
            .unwrap();
        req.extensions_mut().insert(linked.clone());
        let resp = app_shell.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert_eq!(body["reason_code"], "unsupported_media_type");

        // 3. authorized_router enforces PairingPeer 403, revoked 403 pl_revoked,
        //    malformed ledger 503 service_busy, and allows an authorized linked device.
        let (_tx, rx) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let door_app =
            crate::authorization_gate::authorized_router(journal.path().to_path_buf(), rx)
                .into_inner();
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.clone()))
            .unwrap();
        req.extensions_mut().insert(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        });
        let resp = door_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.clone()))
            .unwrap();
        req.extensions_mut().insert(linked.clone());
        let resp = door_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert_eq!(body["reason_code"], "pl_revoked");

        let ledger_path = journal.path().join("link/authorized_clients.json");
        fs::create_dir_all(ledger_path.parent().unwrap()).unwrap();
        fs::write(&ledger_path, b"not json").unwrap();
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.clone()))
            .unwrap();
        req.extensions_mut().insert(linked.clone());
        let resp = door_app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert_eq!(body["reason_code"], "service_busy");
        fs::remove_file(&ledger_path).unwrap();

        // Authorize the device and verify a silent SSE changed frame with no owner_notice card.
        let ca_dir = journal.path().join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            journal.path().join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();
        let mut ledger = AuthorizationLedger::new(journal.path());
        ledger
            .add(ClientEntry::new(
                cid_str,
                "Studio Mac",
                "2026-08-01T00:00:00Z",
                "inst-1",
                ClientRole::Roleless,
            ))
            .expect("authorize");

        let before = solstone_core_push::notification_listener_count(journal.path());
        let sse_resp = crate::sse::events(
            journal.path().to_path_buf(),
            None,
            Arc::new(tokio::sync::Notify::new()),
        )
        .await;
        let mut stream = sse_resp.into_body().into_data_stream();
        let reader = tokio::spawn(async move {
            let mut wire = String::new();
            tokio::time::timeout(std::time::Duration::from_secs(3), async {
                while !wire.contains("event: changed") {
                    let chunk = stream.next().await.expect("stream open").unwrap();
                    wire.push_str(std::str::from_utf8(&chunk).unwrap());
                }
                wire
            })
            .await
        });
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            while solstone_core_push::notification_listener_count(journal.path()) == before {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("sse listener armed");

        let mut req = Request::builder()
            .method("POST")
            .uri("/api/notifications/device")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload))
            .unwrap();
        req.extensions_mut().insert(linked);
        let resp = door_app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), usize::MAX).await.unwrap()).unwrap();
        assert_eq!(body["id"].as_str().unwrap().len(), 32);

        let wire = reader.await.expect("reader").expect("changed frame");
        assert!(wire.contains("event: changed"), "{wire}");
        assert!(!wire.contains("owner_notice"), "{wire}");
        assert!(!wire.contains("Studio Mac"), "{wire}");
    }

    #[tokio::test]
    async fn read_only_fixed_clock_propagates_across_shell_and_mounted_apps() {
        let journal = established_temp_journal();
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let activities_dir = journal.path().join("facets/work/activities");
        fs::create_dir_all(&activities_dir).unwrap();
        let record = |day: &str| {
            format!(
                r#"{{"id":"act-{day}","facet":"work","day":"{day}","type":"activity","summary":"Walk","start":"09:00","end":"09:30","segments":["090000_300"]}}"#
            )
        };
        fs::write(
            activities_dir.join("20260610.jsonl"),
            format!("{}\n", record("20260610")),
        )
        .unwrap();
        fs::write(
            activities_dir.join("20260701.jsonl"),
            format!("{}\n", record("20260701")),
        )
        .unwrap();

        let june: jiff::Timestamp = "2026-06-15T12:00:00Z".parse().unwrap();
        let aug: jiff::Timestamp = "2026-08-01T12:00:00Z".parse().unwrap();

        let app_live = read_only_router(journal.path().to_path_buf(), None, vec![]);
        let live_shell: Value = serde_json::from_slice(
            &to_bytes(
                app_live
                    .oneshot(
                        Request::get("/api/shell")
                            .header(header::HOST, "localhost")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap()
                    .into_body(),
                usize::MAX,
            )
            .await
            .unwrap(),
        )
        .unwrap();
        assert!(live_shell["clock"].get("now_ms").is_none());

        let app_june = read_only_router(journal.path().to_path_buf(), Some(june), vec![]);
        let app_aug = read_only_router(journal.path().to_path_buf(), Some(aug), vec![]);

        let get_json = |app: Router, uri: &'static str| async move {
            let response = app
                .oneshot(
                    Request::get(uri)
                        .header(header::HOST, "localhost")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{uri}");
            serde_json::from_slice::<Value>(
                &to_bytes(response.into_body(), usize::MAX).await.unwrap(),
            )
            .unwrap()
        };

        // /api/shell
        let shell_june = get_json(app_june.clone(), "/api/shell").await;
        assert_eq!(shell_june["clock"]["today"], "20260615");
        assert_eq!(shell_june["clock"]["now_ms"], june.as_millisecond());
        let shell_aug = get_json(app_aug.clone(), "/api/shell").await;
        assert_eq!(shell_aug["clock"]["today"], "20260801");
        assert_eq!(shell_aug["clock"]["now_ms"], aug.as_millisecond());

        // /app/speakers/api/state
        assert_eq!(
            get_json(app_june.clone(), "/app/speakers/api/state").await["today"],
            "20260615"
        );
        assert_eq!(
            get_json(app_aug.clone(), "/app/speakers/api/state").await["today"],
            "20260801"
        );

        // /app/year/api/view excludes days after fixed_now
        let year_june = get_json(app_june.clone(), "/app/year/api/view?year=2026").await;
        let year_aug = get_json(app_aug.clone(), "/app/year/api/view?year=2026").await;
        let june_days = year_june["layers"]["activities"].as_object().unwrap();
        let aug_days = year_aug["layers"]["activities"].as_object().unwrap();
        assert!(june_days.contains_key("20260610"));
        assert!(!june_days.contains_key("20260701"));
        assert!(aug_days.contains_key("20260610"));
        assert!(aug_days.contains_key("20260701"));

        // /app/transcripts/api/open-day uses transcripts_web Clock
        let open_june = get_json(app_june.clone(), "/app/transcripts/api/open-day").await;
        let open_aug = get_json(app_aug.clone(), "/app/transcripts/api/open-day").await;
        assert_ne!(open_june, open_aug);

        // /app/home/api/pulse, /app/health/api/state, and /api/shell/badges all answer 200 under fixed clock
        let _ = get_json(app_june.clone(), "/app/home/api/pulse").await;
        let _ = get_json(app_june.clone(), "/app/health/api/state").await;
        let _ = get_json(app_june.clone(), "/api/shell/badges").await;

        // /app/activities/ (facets-web clock) redirects to fixed_now's day
        let act_june = app_june
            .oneshot(
                Request::get("/app/activities/")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(act_june.status(), StatusCode::FOUND);
        assert_eq!(
            act_june.headers()[header::LOCATION],
            "/app/activities/20260615"
        );

        let act_aug = app_aug
            .oneshot(
                Request::get("/app/activities/")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(act_aug.status(), StatusCode::FOUND);
        assert_eq!(
            act_aug.headers()[header::LOCATION],
            "/app/activities/20260801"
        );
    }

    #[test]
    fn prepare_read_only_reconciles_location_and_surfaces_failures() {
        let missing = tempfile::TempDir::new_in("/var/tmp").unwrap();
        let nonexistent = missing.path().join("does-not-exist");
        assert!(prepare_read_only(&nonexistent).is_err());

        let journal = established_temp_journal();
        let seg_dir = journal
            .path()
            .join("chronicle/20261001/phone_mobile-segment/140000_300");
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(
            seg_dir.join("location.jsonl"),
            concat!(
                r#"{"schema":"solstone.location/1","platform":"ios","auth":"full","accuracy":"full"}"#,
                "\n",
                r#"{"schema":"solstone.location.fix/1","ts":"2026-10-01T20:00:10Z","lat":39.7555,"lon":-105.2211,"h_acc":10.0}"#,
                "\n",
                r#"{"schema":"solstone.location.fix/1","ts":"2026-10-01T20:04:10Z","lat":39.7556,"lon":-105.2212,"h_acc":10.0}"#,
                "\n",
            ),
        )
        .unwrap();

        let summary = prepare_read_only(journal.path()).expect("reconcile succeeds");
        assert_eq!(summary["status"], "ok");
        assert_eq!(summary["failure_count"], 0);
        assert!(summary["written"].as_u64().unwrap() >= 1);

        // Corrupt places.json causes reconcile_journal to record a failure, surfaced as Err.
        let places_dir = journal.path().join("solstone/apps/map");
        fs::create_dir_all(&places_dir).unwrap();
        fs::write(places_dir.join("places.json"), b"{not valid json").unwrap();
        let err = prepare_read_only(journal.path()).unwrap_err();
        assert!(
            err.contains("places"),
            "expected failure message to surface places error, got: {err}"
        );
    }

    #[cfg(all(
        feature = "host",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[tokio::test]
    async fn ocr_packs_convey_end_to_end_and_read_only_contract() {
        use axum::http::Method;
        use solstone_core_system::ocr_packs::{HostOcrPackBackend, LiveHostOcrPackService};

        async fn req_json(
            app: Router,
            method: Method,
            uri: &str,
            body: Option<serde_json::Value>,
        ) -> (StatusCode, serde_json::Value) {
            let mut builder = Request::builder()
                .method(method)
                .uri(uri)
                .header("host", "127.0.0.1:8765");
            let mut req = if let Some(payload) = body {
                builder = builder.header("content-type", "application/json");
                builder.body(Body::from(payload.to_string())).unwrap()
            } else {
                builder.body(Body::empty()).unwrap()
            };
            req.extensions_mut()
                .insert(solstone_core_convey_http::identity::AccessBasis::Localhost);
            let resp = app.oneshot(req).await.unwrap();
            let status = resp.status();
            let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
            let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
            (status, json)
        }

        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path().join("journal");
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"setup":{"completed_at":1},"identity":{"language":"en-US"}}"#,
        )
        .unwrap();

        let svc = LiveHostOcrPackService::for_fixture_test(
            journal.clone(),
            tmp.path().join("cache"),
            tmp.path().join("state"),
            "inst-ocr-test",
            false,
            false,
            100 * 1024 * 1024,
            false,
        );
        let app = super::router_with_ocr_packs_for_test(journal.clone(), svc.clone());

        // 1. Default en-US: applicable=false, visible=false, zero cache dir created.
        let (st, settings_en) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{settings_en}");
        assert_eq!(settings_en["applicable"], false);
        let (st, health_en) =
            req_json(app.clone(), Method::GET, "/app/health/api/ocr-packs", None).await;
        assert_eq!(st, StatusCode::OK, "{health_en}");
        assert_eq!(health_en["applicable"], false);
        assert_eq!(health_en["visible"], false);
        assert!(!tmp.path().join("cache").exists());

        // 2. Switch identity.language to `te`: Settings applicable=true, state=not_installed.
        let (st, _) = req_json(
            app.clone(),
            Method::PUT,
            "/app/settings/api/config",
            Some(serde_json::json!({
                "section": "identity",
                "data": { "language": "te" }
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        let (st, settings_te) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{settings_te}");
        assert_eq!(settings_te["applicable"], true);
        assert_eq!(settings_te["pack_id"], "te");
        assert_eq!(settings_te["state"], "not_installed");
        let binding = settings_te["journal_binding_id"]
            .as_str()
            .expect("binding id")
            .to_owned();

        // 3. Notices work via embedded fallback even before download.
        let (st, notices_before) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs/notices/te",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{notices_before}");
        assert_eq!(notices_before["source"], "embedded_fallback");

        // 4. Config rejects `disabled_packs` via PUT (must go through remove/install).
        let (st, bad_cfg) = req_json(
            app.clone(),
            Method::PUT,
            "/app/settings/api/config",
            Some(serde_json::json!({
                "section": "ocr",
                "data": { "packs": { "disabled_packs": ["te"] } }
            })),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_cfg}");

        // 5. Config accepts `ocr.packs.auto_download = false`, and projects it.
        let (st, _) = req_json(
            app.clone(),
            Method::PUT,
            "/app/settings/api/config",
            Some(serde_json::json!({
                "section": "ocr",
                "data": { "packs": { "auto_download": false } }
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (st, cfg_after) =
            req_json(app.clone(), Method::GET, "/app/settings/api/config", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(cfg_after["ocr"]["packs"]["auto_download"], false);

        // 6. Install through Settings -> completes Ready, Health stays calm (visible=false).
        let (st, inst) = req_json(
            app.clone(),
            Method::POST,
            "/app/settings/api/ocr-packs/install",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": binding,
                "allow_metered": false
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{inst}");
        svc.join_background_workers();

        let (st, settings_ready) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{settings_ready}");
        assert_eq!(settings_ready["state"], "ready");
        assert_eq!(settings_ready["auto_download"], false);

        let (st, health_ready) =
            req_json(app.clone(), Method::GET, "/app/health/api/ocr-packs", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(health_ready["applicable"], true);
        assert_eq!(health_ready["visible"], false);

        let (st, notices_after) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs/notices/te",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{notices_after}");
        assert_eq!(notices_after["source"], "installed_generation");

        // 7. Cancel when not running returns 409 stale_operation.
        let (st, cancel_stale) = req_json(
            app.clone(),
            Method::POST,
            "/app/settings/api/ocr-packs/cancel",
            Some(serde_json::json!({
                "tag": "te",
                "expected_operation_id": "op-stale",
                "expected_journal_binding_id": binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{cancel_stale}");
        assert_eq!(cancel_stale["reason_code"], "stale_operation");

        // 8. Remove persists disabled_packs + reclaims bytes, then retry returns 409 journal_opted_out.
        let (st, removed) = req_json(
            app.clone(),
            Method::POST,
            "/app/settings/api/ocr-packs/remove",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{removed}");
        assert!(removed["reclaimed_bytes"].as_u64().unwrap_or(0) > 0);
        assert_eq!(removed["deferred_reclaim"], false);

        let (st, retry_opted_out) = req_json(
            app.clone(),
            Method::POST,
            "/app/settings/api/ocr-packs/retry",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{retry_opted_out}");
        assert_eq!(retry_opted_out["reason_code"], "journal_opted_out");

        // 9. Read-only router serves GETs cleanly, rejects POST with 405 read_only, zero disk writes.
        let ro_cache = tmp.path().join("ro-cache");
        let ro_state = tmp.path().join("ro-state");
        let ro_svc = LiveHostOcrPackService::for_fixture_test(
            journal.clone(),
            ro_cache.clone(),
            ro_state.clone(),
            "inst-ocr-ro",
            true,
            false,
            100 * 1024 * 1024,
            false,
        );
        let ro_binding = ro_svc.journal_binding_id(&journal).unwrap();
        let ro_app = super::read_only_router_with_ocr_packs_for_test(
            journal.clone(),
            ro_svc,
            None,
            vec!["127.0.0.1".to_owned()],
        );

        let (st, ro_settings) = req_json(
            ro_app.clone(),
            Method::GET,
            "/app/settings/api/ocr-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{ro_settings}");
        assert_eq!(ro_settings["read_only"], true);
        let (st, ro_health) = req_json(
            ro_app.clone(),
            Method::GET,
            "/app/health/api/ocr-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{ro_health}");
        let (st, ro_post) = req_json(
            ro_app,
            Method::POST,
            "/app/settings/api/ocr-packs/install",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": ro_binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::METHOD_NOT_ALLOWED, "{ro_post}");
        assert_eq!(ro_post["reason_code"], "read_only");
        assert!(!ro_cache.exists());
        assert!(!ro_state.exists());

        // 10. Low-disk install fails synchronously with 409 low_disk (never false 200 OK).
        let low_svc = LiveHostOcrPackService::for_fixture_test(
            journal.clone(),
            tmp.path().join("low-cache"),
            tmp.path().join("low-state"),
            "inst-ocr-low",
            false,
            false,
            16,
            false,
        );
        let low_binding = low_svc.journal_binding_id(&journal).unwrap();
        let low_app = super::router_with_ocr_packs_for_test(journal.clone(), low_svc);
        let (st, low_resp) = req_json(
            low_app,
            Method::POST,
            "/app/settings/api/ocr-packs/install",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": low_binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{low_resp}");
        assert_eq!(low_resp["reason_code"], "low_disk");
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod bounded_stop_tests {
    #[cfg(feature = "host")]
    use std::io::{Read, Write};
    #[cfg(feature = "host")]
    use std::net::{IpAddr, Ipv4Addr, TcpStream};
    #[cfg(feature = "host")]
    use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
    #[cfg(feature = "host")]
    use std::time::{Duration, Instant};

    #[cfg(feature = "host")]
    use axum::Router;
    #[cfg(feature = "host")]
    use axum::routing::get;

    #[cfg(feature = "host")]
    use super::{BoundedRuntime, StopWaitRuntime, bind_read_only_router, finish_convey_shutdown};

    #[cfg(feature = "host")]
    struct WedgeGate {
        state: Mutex<(usize, bool)>,
        cvar: Condvar,
    }

    #[cfg(feature = "host")]
    impl WedgeGate {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                state: Mutex::new((0, true)),
                cvar: Condvar::new(),
            })
        }

        // A failed wait panics while holding this lock. Recovering from the
        // poison lets the drop guard still release the wedged workers, so the
        // test fails on its own instead of aborting the whole test binary.
        fn lock(&self) -> MutexGuard<'_, (usize, bool)> {
            self.state.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn enter_and_block(&self) {
            let mut guard = self.lock();
            guard.0 += 1;
            self.cvar.notify_all();
            while guard.1 {
                guard = self
                    .cvar
                    .wait(guard)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }

        fn wait_entered(&self, count: usize, timeout: Duration) {
            let deadline = Instant::now() + timeout;
            let mut guard = self.lock();
            while guard.0 < count {
                let remaining = deadline.saturating_duration_since(Instant::now());
                assert!(
                    !remaining.is_zero(),
                    "timed out waiting for {count} wedged workers (saw {})",
                    guard.0
                );
                let (next, _) = self
                    .cvar
                    .wait_timeout(guard, remaining)
                    .unwrap_or_else(PoisonError::into_inner);
                guard = next;
            }
        }

        fn release(&self) {
            let mut guard = self.lock();
            guard.1 = false;
            self.cvar.notify_all();
        }
    }

    #[cfg(feature = "host")]
    struct ReleaseOnDrop(Arc<WedgeGate>);

    #[cfg(feature = "host")]
    impl Drop for ReleaseOnDrop {
        fn drop(&mut self) {
            self.0.release();
        }
    }

    #[cfg(feature = "host")]
    #[test]
    fn convey_idle_bounded_stop_completes_well_under_timeout() {
        let runtime = BoundedRuntime::new_convey("convey-idle-test").expect("server runtime");
        let stop_runtime = StopWaitRuntime::new("convey-idle-test").expect("stop runtime");
        let app = Router::new().route("/ok", get(|| async { "ok" }));
        let handle = runtime
            .block_on(bind_read_only_router(
                app,
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                0,
            ))
            .expect("bind");

        let started = Instant::now();
        stop_runtime.wait_with(async {});
        finish_convey_shutdown(|| {}, || handle.abort(), runtime, || ());
        let elapsed = started.elapsed();

        assert!(
            elapsed < Duration::from_secs(1),
            "idle bounded stop should not wait out the 2 s shutdown budget, took {elapsed:?}"
        );
    }

    #[cfg(feature = "host")]
    #[test]
    fn convey_read_only_bounded_stop_escapes_wedged_workers() {
        let gate = WedgeGate::new();
        let release_guard = ReleaseOnDrop(Arc::clone(&gate));

        let runtime = BoundedRuntime::new_convey_with_timeout(
            "convey-ro-wedge-test",
            Duration::from_millis(250),
        )
        .expect("server runtime");
        let stop_runtime = StopWaitRuntime::new("convey-ro-wedge-test").expect("stop runtime");

        let handler_gate = Arc::clone(&gate);
        let app = Router::new().route(
            "/wedge",
            get(move || {
                let gate = Arc::clone(&handler_gate);
                async move {
                    gate.enter_and_block();
                    "done"
                }
            }),
        );
        let handle = runtime
            .block_on(bind_read_only_router(
                app,
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                0,
            ))
            .expect("bind");
        let addr = handle.addr();

        // Wedge one worker with a request and the other with a task spawned
        // from this thread. The worker that takes the request is the one
        // polling the I/O driver, and once it blocks nothing polls the driver
        // again, so a second request might never be accepted. A spawn from
        // outside the runtime wakes the idle worker directly.
        let client = std::thread::spawn(move || {
            if let Ok(mut stream) = TcpStream::connect(addr) {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.write_all(
                    b"GET /wedge HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                );
                let _ = stream.flush();
                let mut sink = [0u8; 16];
                let _ = stream.read(&mut sink);
            }
        });
        gate.wait_entered(1, Duration::from_secs(5));
        {
            let _entered = runtime.enter();
            let task_gate = Arc::clone(&gate);
            drop(tokio::spawn(async move { task_gate.enter_and_block() }));
        }
        gate.wait_entered(2, Duration::from_secs(5));

        // Prove the dedicated stop runtime's timer driver still advances while
        // both server workers are wedged, then prove bounded teardown returns
        // without hanging in `handle.shutdown().await` or runtime drop.
        stop_runtime.wait_with(async {
            tokio::time::sleep(Duration::from_millis(20)).await;
        });
        let started = Instant::now();
        finish_convey_shutdown(|| {}, || handle.abort(), runtime, || ());
        let elapsed = started.elapsed();

        drop(release_guard);
        let _ = client.join();

        assert!(
            elapsed >= Duration::from_millis(200),
            "expected wedged workers to hold shutdown for the 250 ms budget, elapsed={elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(2),
            "read-only bounded stop hung past its 250 ms budget, elapsed={elapsed:?}"
        );
    }

    #[cfg(feature = "host")]
    #[test]
    fn convey_hosted_shutdown_stops_runtime_before_post_shutdown_cleanup() {
        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let runtime =
            BoundedRuntime::new_convey_with_timeout("convey-order-test", Duration::from_secs(2))
                .expect("server runtime");

        let started_gate = WedgeGate::new();
        let release_blocker = ReleaseOnDrop(Arc::clone(&started_gate));
        let blocker_gate = Arc::clone(&started_gate);
        let task_events = Arc::clone(&events);
        runtime.block_on(async {
            tokio::task::spawn_blocking(move || {
                blocker_gate.enter_and_block();
                std::thread::sleep(Duration::from_millis(25));
                task_events
                    .lock()
                    .expect("events")
                    .push("runtime_task_finished");
            });
        });
        started_gate.wait_entered(1, Duration::from_secs(5));

        let before_events = Arc::clone(&events);
        let stop_events = Arc::clone(&events);
        let after_events = Arc::clone(&events);
        finish_convey_shutdown(
            move || {
                before_events.lock().expect("events").push("before_stop");
            },
            move || {
                stop_events.lock().expect("events").push("stop_listeners");
                drop(release_blocker);
            },
            runtime,
            move || {
                after_events
                    .lock()
                    .expect("events")
                    .push("after_runtime_stopped");
            },
        );

        let recorded = events.lock().expect("events").clone();
        assert_eq!(
            recorded,
            vec![
                "before_stop",
                "stop_listeners",
                "runtime_task_finished",
                "after_runtime_stopped",
            ]
        );
    }

    #[cfg(all(
        feature = "host",
        feature = "runtime-fetch-test",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[tokio::test]
    async fn ac6_all_five_convey_surfaces_badges_and_read_only_observe_shared_live_speech_service()
    {
        use std::collections::BTreeMap;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::thread;

        use crate::{
            read_only_router_with_speech_packs_for_test, router_with_speech_packs_for_test,
        };
        use axum::body::{Body, to_bytes};
        use axum::http::{Method, Request, StatusCode};
        use serde_json::Value;
        use sha2::{Digest, Sha256};
        use solstone_core_convey_http::identity::AccessBasis;
        use solstone_core_journal_config::speech_language::{ReleaseCatalog, SpeechLanguageOrigin};
        use solstone_core_system::speech_routing::{
            LiveHostSpeechPackService, MeteredConnectionState, SpeechWakeCoordinator,
            SpeechWakeEnvelope, SpeechWakeSink, bind_intent_at_admission, hash_raw_file,
            journal_binding_id_for, unit_for_segment_raw,
        };
        use tower::ServiceExt;

        struct NoopSink;
        impl SpeechWakeSink for NoopSink {
            fn emit_wake(&self, _envelope: &SpeechWakeEnvelope) -> Result<(), String> {
                Ok(())
            }
        }

        let notice = b"IndicConformer test notice\n".to_vec();
        let notice_sha = format!("{:x}", Sha256::digest(&notice));
        let weights = b"weights-ac6-0123456789".to_vec();
        let graph = b"graph-ac6-te".to_vec();
        let tokens = b"0 <blk>\n1 a\n".to_vec();
        let sha = |b: &[u8]| format!("{:x}", Sha256::digest(b));
        let unit = "speech-pack-indic-600m-ext2";
        let mut files = BTreeMap::new();
        files.insert(format!("assets/{unit}/r1/weights.bin"), weights.clone());
        files.insert(format!("assets/{unit}/r1/te.onnx"), graph.clone());
        files.insert(format!("assets/{unit}/r1/tokens.txt"), tokens.clone());
        files.insert(format!("assets/{unit}/r1/NOTICE.txt"), notice.clone());
        let recipe = format!(
            r#"
schema = 1
unit = "{unit}"
family_id = "indic-600m-ext2"
revision = "r1"
upstream_repo = "example/indic"
upstream_revision = "rev-r1"
adapter = "sherpa-nemo-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 480000

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.onnx"

[[members]]
filename = "weights.bin"
role = "weights"
origin_key = "assets/{unit}/r1/weights.bin"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.onnx"
role = "model_graph"
origin_key = "assets/{unit}/r1/te.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/{unit}/r1/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/{unit}/r1/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
            weights.len(),
            sha(&weights),
            graph.len(),
            sha(&graph),
            tokens.len(),
            sha(&tokens),
            notice.len(),
            notice_sha,
        );

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let st_clone = Arc::clone(&stop);
        let server_thread = thread::spawn(move || {
            while !st_clone.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let files_c = files.clone();
                        thread::spawn(move || {
                            let mut buf = [0u8; 4096];
                            let Ok(n) = stream.read(&mut buf) else { return };
                            let req = String::from_utf8_lossy(&buf[..n]);
                            let path = req
                                .lines()
                                .next()
                                .unwrap_or("")
                                .split_whitespace()
                                .nth(1)
                                .unwrap_or("/")
                                .trim_start_matches('/')
                                .to_owned();
                            if let Some(body) = files_c.get(&path) {
                                let hdr = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len()
                                );
                                let _ = stream.write_all(hdr.as_bytes());
                                let _ = stream.write_all(body);
                            }
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });

        let tmp = tempfile::TempDir::new().unwrap();
        let journal = tmp.path().join("journal");
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::create_dir_all(journal.join("health")).unwrap();
        let now = jiff::Timestamp::now();
        std::fs::write(
            journal.join("config/journal.json"),
            serde_json::to_vec(&serde_json::json!({
                "setup": {"completed_at": now.as_second()},
                "identity": {"language": "te"},
                "transcribe": {"language": "te"}
            }))
            .unwrap(),
        )
        .unwrap();

        // Seed one audio file + bound intent for Transcripts segment inspection.
        let seg_dir = journal.join("chronicle/20261208/field/090000_300");
        std::fs::create_dir_all(&seg_dir).unwrap();
        let raw_path = seg_dir.join("clip.wav");
        std::fs::write(&raw_path, b"RIFF0000WAVEfmt ").unwrap();
        let digest = hash_raw_file(&raw_path).unwrap();
        let raw_unit =
            unit_for_segment_raw("20261208", "field", "090000_300", "clip.wav", false).unwrap();
        let _ = bind_intent_at_admission(
            &journal,
            &raw_unit,
            "clip.wav",
            &digest.sha256,
            digest.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();

        let catalog = ReleaseCatalog::default();
        let cache_root = tmp.path().join("cache");
        let state_root = tmp.path().join("state");
        let live = LiveHostSpeechPackService::for_loopback_test(
            journal.clone(),
            cache_root.clone(),
            state_root.clone(),
            "inst-ac6",
            catalog.clone(),
            &recipe,
            format!("http://127.0.0.1:{port}"),
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );

        let app = router_with_speech_packs_for_test(
            journal.clone(),
            catalog.clone(),
            live.clone(),
            live.clone(),
            live.wake_coordinator().clone(),
            Some(live.wake_sink().clone()),
        );

        let req_json = |router: Router, method: Method, uri: &str, body: Option<Value>| {
            let uri = uri.to_owned();
            async move {
                let mut builder = Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("host", "127.0.0.1");
                let bytes = match body {
                    Some(v) => {
                        builder = builder.header("content-type", "application/json");
                        Body::from(v.to_string())
                    }
                    None => Body::empty(),
                };
                let mut req = builder.body(bytes).unwrap();
                req.extensions_mut().insert(AccessBasis::Localhost);
                let resp = router.oneshot(req).await.unwrap();
                let status = resp.status();
                let raw = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
                let parsed: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
                (status, parsed)
            }
        };

        // 1. Home has nothing to say about a language this computer transcribes.
        let (st, pulse) = req_json(app.clone(), Method::GET, "/app/home/api/pulse", None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(pulse["language_note"].is_null());

        // 2. Settings + Health + Transcripts + Thinking + Badges all observe NotInstalledAuto before install.
        let (st, tr) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/transcribe",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let te_pack = tr["speech_packs"]["packs"]
            .as_array()
            .and_then(|packs| packs.iter().find(|pack| pack["tag"] == "te"))
            .expect("Telugu's pack");
        assert_eq!(te_pack["state"], "not_installed_auto");

        let (st, health_sp) = req_json(
            app.clone(),
            Method::GET,
            "/app/health/api/speech-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(health_sp["visible"], true);
        assert_eq!(health_sp["items"][0]["state"], "not_installed_auto");

        let (st, seg) = req_json(
            app.clone(),
            Method::GET,
            "/app/transcripts/api/segment/20261208/field/090000_300",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(seg["audio_speech"]["default_language"]["tag"], "te");
        assert_eq!(
            seg["audio_speech"]["sources"][0]["wait"]["state"],
            "not_installed_auto"
        );

        let (st, _) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/speech-packs/notices/te",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);

        let (st, think_prov) = req_json(
            app.clone(),
            Method::GET,
            "/app/thinking/api/providers",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            think_prov["confidential_fallback"]["local_speech_state"],
            "will_download_on_first_recording"
        );

        let (st, badges_before) =
            req_json(app.clone(), Method::GET, "/api/shell/badges", None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(badges_before["home"].is_object());

        // 3. Install through Settings -> all surfaces observe Ready!
        let binding = journal_binding_id_for(&journal);
        let (st, inst) = req_json(
            app.clone(),
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{inst}");
        live.manager().join_background_workers();

        let (st, health_after) = req_json(
            app.clone(),
            Method::GET,
            "/app/health/api/speech-packs",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(health_after["items"][0]["state"], "ready");

        let (st, notices_resp) = req_json(
            app.clone(),
            Method::GET,
            "/app/settings/api/speech-packs/notices/te",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{notices_resp}");
        assert_eq!(notices_resp["tag"], "te");
        assert!(
            notices_resp["text"]
                .as_str()
                .is_some_and(|t| t.contains("IndicConformer"))
        );

        let (st, think_after) = req_json(
            app.clone(),
            Method::GET,
            "/app/thinking/api/providers",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            think_after["confidential_fallback"]["local_speech_state"],
            "ready"
        );

        let (st, pulse_after) =
            req_json(app.clone(), Method::GET, "/app/home/api/pulse", None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(pulse_after["language_note"].is_null());

        // 4. Read-only router with set_read_only_locks(true) serves GETs cleanly, rejects POST with
        //    405 read_only, and writes ZERO files under fresh state_root.
        let ro_state_root = tmp.path().join("ro-state");
        let ro_live = LiveHostSpeechPackService::for_loopback_test(
            journal.clone(),
            tmp.path().join("ro-cache"),
            ro_state_root.clone(),
            "inst-ac6-ro",
            catalog.clone(),
            &recipe,
            format!("http://127.0.0.1:{port}"),
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            true,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let ro_app = read_only_router_with_speech_packs_for_test(
            journal.clone(),
            catalog,
            ro_live,
            Some(now),
            vec!["127.0.0.1".to_owned()],
        );

        struct ResetRoLocks(bool);
        impl Drop for ResetRoLocks {
            fn drop(&mut self) {
                solstone_core_journal_io::set_read_only_locks(self.0);
            }
        }
        let _reset = ResetRoLocks(solstone_core_journal_io::read_only_locks_enabled());
        solstone_core_journal_io::set_read_only_locks(true);

        for uri in [
            "/app/home/api/pulse",
            "/app/settings/api/transcribe",
            "/app/health/api/speech-packs",
            "/app/thinking/api/providers",
            "/api/shell/badges",
        ] {
            let (st, _) = req_json(ro_app.clone(), Method::GET, uri, None).await;
            assert_eq!(st, StatusCode::OK, "read-only GET {uri} failed");
        }
        let (st, body) = req_json(
            ro_app,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(serde_json::json!({
                "tag": "te",
                "expected_journal_binding_id": binding
            })),
        )
        .await;
        assert_eq!(st, StatusCode::METHOD_NOT_ALLOWED, "{body}");
        assert_eq!(body["reason_code"], "read_only");
        assert!(
            !ro_state_root.exists(),
            "read-only mode must create zero files under state_root"
        );

        stop.store(true, Ordering::Release);
        let _ = server_thread.join();
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn embedded_and_standalone_routers_mount_renewal_status_and_wake_extensions() {
        use axum::Extension;
        use axum::body::Body;
        use axum::http::{Request, StatusCode};
        use axum::routing::get;

        async fn check_extensions(
            status: Option<Extension<solstone_core_spl::RenewalStatusStore>>,
            wake: Option<Extension<crate::network_writes::RenewalWake>>,
        ) -> StatusCode {
            if status.is_some() && wake.is_some() {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }

        // 1. Embedded startup path (`bind_embedded_router`): probe owner router directly.
        let embedded_dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(embedded_dir.path().join("config")).unwrap();
        std::fs::write(
            embedded_dir.path().join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"direct\"}}\n",
        )
        .unwrap();
        let backup =
            solstone_core_backup_web::BackupWebDeps::new(embedded_dir.path().to_path_buf());
        let app = Router::new().route("/probe-extensions", get(check_extensions));
        let handle = super::bind_embedded_router(
            embedded_dir.path().to_path_buf(),
            std::net::SocketAddrV4::new(std::net::Ipv4Addr::LOCALHOST, 0),
            app,
            backup,
            None,
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            None,
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            None,
        )
        .await
        .expect("embedded bind");
        let resp = handle
            .request_owner(
                Request::builder()
                    .uri("/probe-extensions")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        assert_eq!(resp.status(), StatusCode::OK);
        handle.shutdown();

        // 2. Standalone startup path (`serve` / `bind_with_authorization`): probe via loopback.
        let standalone_dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(standalone_dir.path().join("config")).unwrap();
        std::fs::write(
            standalone_dir.path().join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"direct\"}}\n",
        )
        .unwrap();
        let standalone_app = Router::new().route("/probe-extensions", get(check_extensions));
        let served = super::serve(super::ConveyServeOptions {
            journal_root: standalone_dir.path().to_path_buf(),
            loopback_port: 0,
            door_port: 0,
            handshake_timeout: Duration::from_secs(5),
            stream_stall_timeout: Duration::from_secs(5),
            router: standalone_app,
            carrier_loop_iterations: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            handshake_authorization_read_ticks: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        })
        .await
        .expect("standalone serve");
        let addr = served.loopback_ipv4_addr();
        let response = tokio::task::spawn_blocking(move || {
            let agent = solstone_core_https::agent_config()
                .http_status_as_error(false)
                .build()
                .new_agent();
            agent
                .get(&format!("http://{addr}/probe-extensions"))
                .call()
                .expect("loopback request")
                .status()
                .as_u16()
        })
        .await
        .expect("blocking join");
        assert_eq!(response, 200);
        served.shutdown();
    }
}
