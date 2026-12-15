// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout};

use crate::CallosumEnvelope;

use super::frame::encode_envelope;
use super::framing::{ReadFrame, read_frame, reader};
use super::{
    SERVER_BROADCAST_CAPACITY, SERVER_CLIENT_OUTBOUND_CAPACITY, SERVER_SEND_TIMEOUT,
    SERVER_STOP_JOIN_TIMEOUT,
};

#[cfg(unix)]
type ServerListener = UnixListener;
#[cfg(unix)]
type ServerStream = UnixStream;
#[cfg(unix)]
type ServerReadHalf = tokio::net::unix::OwnedReadHalf;
#[cfg(unix)]
type ServerWriteHalf = tokio::net::unix::OwnedWriteHalf;
#[cfg(windows)]
type ServerListener = interprocess::local_socket::tokio::Listener;
#[cfg(windows)]
type ServerStream = interprocess::local_socket::tokio::Stream;
#[cfg(windows)]
type ServerReadHalf = interprocess::local_socket::tokio::RecvHalf;
#[cfg(windows)]
type ServerWriteHalf = interprocess::local_socket::tokio::SendHalf;

/// Failure to bind a local Callosum socket server.
#[derive(Debug)]
pub enum CallosumSocketServerError {
    Io(std::io::Error),
}

impl fmt::Display for CallosumSocketServerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Callosum socket server unavailable: {error}"),
        }
    }
}

impl Error for CallosumSocketServerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
        }
    }
}

/// Async Callosum local-transport broadcast server.
pub struct CallosumSocketServer {
    pub(crate) inner: Arc<ServerInner>,
}

pub(crate) struct ServerInner {
    #[cfg(test)]
    skip_endpoint_cleanup: bool,
    pub(crate) socket_path: PathBuf,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    runtime_endpoint: std::sync::OnceLock<solstone_core_local_endpoint::SocketLease>,
    #[cfg(unix)]
    local_root: Option<Arc<solstone_core_journal_io::JournalRoot>>,
    #[cfg(unix)]
    local_registration: std::sync::OnceLock<crate::unix_endpoint::LocalRegistration>,
    #[cfg(unix)]
    legacy_identity: std::sync::OnceLock<(u64, u64)>,
    #[cfg(any(target_os = "linux", target_os = "android"))]
    bound_endpoint: Mutex<Option<solstone_core_journal_io::socket_endpoint::JournalSocketEndpoint>>,
    pub(crate) broadcasts: mpsc::Sender<DispatchItem>,
    pub(crate) registry: Mutex<ClientRegistry>,
    pub(crate) shutdown: watch::Sender<bool>,
    pub(crate) tasks: Mutex<Vec<JoinHandle<()>>>,
    retired_clients: Mutex<Vec<JoinHandle<()>>>,
    stop_join: tokio::sync::Mutex<()>,
    stop_complete: AtomicBool,
    pub(crate) next_client_id: AtomicU64,
    pub(crate) stopped: AtomicBool,
    pub(crate) malformed_frame_drops: AtomicU64,
    pub(crate) broadcast_saturation_drops: AtomicU64,
    pub(crate) stalled_client_evictions: AtomicU64,
    pub(crate) unauthenticated_connection_drops: AtomicU64,
    pub(crate) snapshot_source: Mutex<
        Option<Arc<dyn Fn() -> crate::local_inference::LocalInferenceSnapshotOffer + Send + Sync>>,
    >,
    #[cfg(all(test, not(windows)))]
    pub(crate) test_snapshot_secret: Mutex<Option<[u8; crate::local_inference::MAC_LEN]>>,
    /// Clients whose kernel peer credentials name this account. Only they get a
    /// local-inference credential; any other peer keeps ordinary envelopes only.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub(crate) private_peers: Mutex<std::collections::HashSet<u64>>,
    #[cfg(windows)]
    pub(crate) pipe_secret: [u8; crate::windows::PIPE_CHALLENGE_LEN],
    #[cfg(any(test, feature = "test-hooks"))]
    pub(crate) hooks: Option<Arc<ServerTestHooks>>,
}

#[derive(Clone, Debug)]
pub(crate) enum OutboundFrame {
    Live(Vec<u8>),
    RetainedReplay(Vec<u8>),
}

impl OutboundFrame {
    pub(crate) fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Live(bytes) | Self::RetainedReplay(bytes) => bytes,
        }
    }
}

#[derive(Clone)]
struct RetainedFrame {
    line: Vec<u8>,
    expires_at: Instant,
}

#[derive(Default)]
pub(crate) struct ClientRegistry {
    pub(crate) clients: HashMap<u64, ClientEntry>,
    retained_status: Option<RetainedFrame>,
    retained_epoch: u64,
}

#[derive(Debug)]
pub(crate) enum DispatchItem {
    Broadcast(CallosumEnvelope),
    BroadcastRetained {
        envelope: CallosumEnvelope,
        expires_at: Instant,
        epoch: u64,
    },
}

pub(crate) struct ClientEntry {
    pub(crate) outbound: mpsc::Sender<OutboundFrame>,
    pub(crate) shutdown: watch::Sender<bool>,
    /// The peer's process id where the platform reports it: telemetry that
    /// names a client in the eviction log, never an admission input.
    pub(crate) peer_pid: Option<u32>,
    // Removal transfers this handle to the server's retained join set.
    pub(crate) _task: JoinHandle<()>,
}

fn new_server_inner(
    socket_path: PathBuf,
    #[cfg(any(target_os = "linux", target_os = "android"))] bound_endpoint: Option<
        solstone_core_journal_io::socket_endpoint::JournalSocketEndpoint,
    >,
    #[cfg(unix)] local_root: Option<Arc<solstone_core_journal_io::JournalRoot>>,
    #[cfg(windows)] pipe_secret: [u8; crate::windows::PIPE_CHALLENGE_LEN],
    #[cfg(any(test, feature = "test-hooks"))] hooks: Option<Arc<ServerTestHooks>>,
) -> (Arc<ServerInner>, mpsc::Receiver<DispatchItem>) {
    let (broadcasts, broadcast_rx) = mpsc::channel(SERVER_BROADCAST_CAPACITY);
    let (shutdown, _) = watch::channel(false);
    let inner = Arc::new(ServerInner {
        #[cfg(test)]
        skip_endpoint_cleanup: false,
        socket_path,
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        runtime_endpoint: std::sync::OnceLock::new(),
        #[cfg(unix)]
        local_root,
        #[cfg(unix)]
        local_registration: std::sync::OnceLock::new(),
        #[cfg(unix)]
        legacy_identity: std::sync::OnceLock::new(),
        #[cfg(any(target_os = "linux", target_os = "android"))]
        bound_endpoint: Mutex::new(bound_endpoint),
        broadcasts,
        registry: Mutex::new(ClientRegistry::default()),
        shutdown,
        tasks: Mutex::new(Vec::new()),
        retired_clients: Mutex::new(Vec::new()),
        stop_join: tokio::sync::Mutex::new(()),
        stop_complete: AtomicBool::new(false),
        next_client_id: AtomicU64::new(1),
        stopped: AtomicBool::new(false),
        malformed_frame_drops: AtomicU64::new(0),
        broadcast_saturation_drops: AtomicU64::new(0),
        stalled_client_evictions: AtomicU64::new(0),
        unauthenticated_connection_drops: AtomicU64::new(0),
        snapshot_source: Mutex::new(None),
        #[cfg(all(test, not(windows)))]
        test_snapshot_secret: Mutex::new(None),
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        private_peers: Mutex::new(std::collections::HashSet::new()),
        #[cfg(windows)]
        pipe_secret,
        #[cfg(any(test, feature = "test-hooks"))]
        hooks,
    });
    (inner, broadcast_rx)
}

impl CallosumSocketServer {
    /// Bind the platform endpoint and begin accepting clients.
    pub async fn bind(socket_path: impl AsRef<Path>) -> Result<Self, CallosumSocketServerError> {
        Self::bind_inner(
            socket_path.as_ref().to_path_buf(),
            #[cfg(any(target_os = "linux", target_os = "android"))]
            None,
            None,
        )
        .await
    }

    /// Bind native IPC using the journal already captured by its host.
    #[cfg(unix)]
    pub async fn bind_journal(
        root: Arc<solstone_core_journal_io::JournalRoot>,
    ) -> Result<Self, CallosumSocketServerError> {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        return Self::bind_in_process(root, None).await;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            #[cfg(target_os = "android")]
            let private = Some(
                root.canonical_path()
                    .parent()
                    .ok_or_else(|| {
                        CallosumSocketServerError::Io(std::io::Error::other(
                            "private socket parent missing",
                        ))
                    })?
                    .join("callosum.sock"),
            );
            #[cfg(target_os = "linux")]
            let private: Option<PathBuf> = None;
            let endpoint =
                solstone_core_journal_io::socket_endpoint::JournalSocketEndpoint::prepare(
                    root,
                    private.as_deref(),
                )
                .map_err(CallosumSocketServerError::Io)?;
            Self::bind_inner(endpoint.target().to_path_buf(), Some(endpoint), None).await
        }
        #[cfg(not(any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios"
        )))]
        {
            let _ = root;
            Err(CallosumSocketServerError::Io(std::io::Error::from(
                std::io::ErrorKind::Unsupported,
            )))
        }
    }

    #[cfg(all(
        unix,
        any(target_os = "macos", target_os = "ios", test, feature = "test-hooks")
    ))]
    async fn bind_in_process(
        root: Arc<solstone_core_journal_io::JournalRoot>,
        #[cfg(any(test, feature = "test-hooks"))] hooks: Option<Arc<ServerTestHooks>>,
        #[cfg(not(any(test, feature = "test-hooks")))] _hooks: Option<()>,
    ) -> Result<Self, CallosumSocketServerError> {
        root.revalidate_canonical_binding()
            .map_err(|error| CallosumSocketServerError::Io(std::io::Error::other(error)))?;
        let path = root.canonical_path().join("health/callosum.sock");
        let (inner, broadcast_rx) = new_server_inner(
            path,
            #[cfg(any(target_os = "linux", target_os = "android"))]
            None,
            Some(Arc::clone(&root)),
            #[cfg(any(test, feature = "test-hooks"))]
            hooks,
        );
        let (incoming, receiver) = mpsc::channel(SERVER_CLIENT_OUTBOUND_CAPACITY);
        let active_inner = Arc::downgrade(&inner);
        let active_incoming = incoming.clone();
        let accepting_inner = Arc::downgrade(&inner);
        let registration = crate::unix_endpoint::LocalRegistration::register(
            root,
            move || {
                active_inner.upgrade().is_some_and(|owner| {
                    !owner.stopped.load(Ordering::Acquire) && !active_incoming.is_closed()
                })
            },
            move |stream| {
                let owner = accepting_inner
                    .upgrade()
                    .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotConnected))?;
                if owner.stopped.load(Ordering::Acquire) || !bound_root_valid(&owner) {
                    return Err(std::io::Error::from(std::io::ErrorKind::NotConnected));
                }
                incoming.try_send(stream).map_err(|failure| {
                    std::io::Error::from(match failure {
                        mpsc::error::TrySendError::Full(_) => std::io::ErrorKind::WouldBlock,
                        mpsc::error::TrySendError::Closed(_) => std::io::ErrorKind::NotConnected,
                    })
                })
            },
        )
        .map_err(CallosumSocketServerError::Io)?;
        inner.local_registration.set(registration).map_err(|_| {
            CallosumSocketServerError::Io(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
        })?;
        track_task(
            &inner,
            tokio::spawn(run_dispatcher(Arc::clone(&inner), broadcast_rx)),
        );
        track_task(
            &inner,
            tokio::spawn(run_local_accept_loop(Arc::clone(&inner), receiver)),
        );
        Ok(Self { inner })
    }

    #[cfg(all(unix, any(test, feature = "test-hooks")))]
    #[doc(hidden)]
    pub async fn bind_local_with_test_hooks(
        root: Arc<solstone_core_journal_io::JournalRoot>,
        hooks: Arc<ServerTestHooks>,
    ) -> Result<Self, CallosumSocketServerError> {
        Self::bind_in_process(root, Some(hooks)).await
    }

    async fn bind_inner(
        socket_path: PathBuf,
        #[cfg(any(target_os = "linux", target_os = "android"))] mut bound_endpoint: Option<
            solstone_core_journal_io::socket_endpoint::JournalSocketEndpoint,
        >,
        #[cfg(any(test, feature = "test-hooks"))] hooks: Option<Arc<ServerTestHooks>>,
        #[cfg(not(any(test, feature = "test-hooks")))] _hooks: Option<()>,
    ) -> Result<Self, CallosumSocketServerError> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let logical_path = socket_path.clone();
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let socket_path = match &bound_endpoint {
            Some(endpoint) => endpoint
                .prepare_bind()
                .map_err(CallosumSocketServerError::Io)?,
            None => crate::endpoint_path(&socket_path)
                .map_err(CallosumSocketServerError::Io)?
                .into_owned(),
        };
        #[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
        let socket_path = crate::endpoint_path(&socket_path)
            .map_err(CallosumSocketServerError::Io)?
            .into_owned();
        #[cfg(windows)]
        crate::windows::resolve_pipe_namespace(&socket_path)
            .map_err(CallosumSocketServerError::Io)?;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let legacy_endpoint = bound_endpoint.is_none();
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let legacy_endpoint = true;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let runtime_endpoint = (legacy_endpoint && socket_path != logical_path)
            .then(|| solstone_core_local_endpoint::SocketLease::bind_companion(&socket_path))
            .transpose()
            .map_err(CallosumSocketServerError::Io)?;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let legacy_endpoint = legacy_endpoint && runtime_endpoint.is_none();
        if legacy_endpoint && let Some(parent) = socket_path.parent() {
            fs::create_dir_all(parent).map_err(CallosumSocketServerError::Io)?;
        }
        #[cfg(unix)]
        let mut legacy_identity: Option<(u64, u64)> = None;
        #[cfg(unix)]
        let listener = {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if let Some(endpoint) = &runtime_endpoint {
                UnixListener::from_std(
                    endpoint
                        .listener
                        .try_clone()
                        .map_err(CallosumSocketServerError::Io)?,
                )
            } else if legacy_endpoint {
                bind_legacy_unix_staged(&socket_path).map(|(listener, identity)| {
                    legacy_identity = Some(identity);
                    listener
                })
            } else {
                UnixListener::bind(&socket_path)
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            if legacy_endpoint {
                bind_legacy_unix_staged(&socket_path).map(|(listener, identity)| {
                    legacy_identity = Some(identity);
                    listener
                })
            } else {
                UnixListener::bind(&socket_path)
            }
        }
        .map_err(|error| {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if legacy_endpoint && socket_path.ends_with("health/callosum.sock") {
                log::error!("Callosum could not bind its journal-local socket: {error}; a journal on a drive without Unix sockets needs SOLSTONE_JOURNAL_SOCKET in a private runtime directory");
            }
            CallosumSocketServerError::Io(error)
        })?;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        if let Some(endpoint) = bound_endpoint.as_mut() {
            endpoint.bound().map_err(CallosumSocketServerError::Io)?;
        }
        #[cfg(windows)]
        let (listener, pipe_secret) =
            bind_windows_listener(&socket_path).map_err(CallosumSocketServerError::Io)?;
        let (inner, broadcast_rx) = new_server_inner(
            socket_path,
            #[cfg(any(target_os = "linux", target_os = "android"))]
            bound_endpoint,
            #[cfg(unix)]
            None,
            #[cfg(windows)]
            pipe_secret,
            #[cfg(any(test, feature = "test-hooks"))]
            hooks,
        );
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let Some(endpoint) = runtime_endpoint {
            let _ = inner.runtime_endpoint.set(endpoint);
        }
        #[cfg(unix)]
        if let Some(identity) = legacy_identity {
            let _ = inner.legacy_identity.set(identity);
        }
        track_task(
            &inner,
            tokio::spawn(run_dispatcher(Arc::clone(&inner), broadcast_rx)),
        );
        track_task(
            &inner,
            tokio::spawn(run_accept_loop(Arc::clone(&inner), listener)),
        );
        Ok(Self { inner })
    }

    /// Queue an envelope for broadcast. Success means queued, not delivered.
    pub fn broadcast(&self, mut envelope: CallosumEnvelope) -> bool {
        if self.inner.stopped.load(Ordering::Acquire) || !bound_root_valid(&self.inner) {
            return false;
        }
        stamp_timestamp(&mut envelope);
        queue_dispatch_item(&self.inner, DispatchItem::Broadcast(envelope))
    }

    /// Queue a status envelope for broadcast and retain it for `ttl` so newly
    /// connected clients receive the latest snapshot immediately without
    /// waiting for the next periodic tick.
    ///
    /// Retention fails closed: if the broadcast queue is saturated or closed,
    /// any previously retained status is cleared so callers never observe a
    /// stale healthy frame after a dropped update.
    pub fn broadcast_retained_status(&self, mut envelope: CallosumEnvelope, ttl: Duration) -> bool {
        if self.inner.stopped.load(Ordering::Acquire) || !bound_root_valid(&self.inner) {
            return false;
        }
        stamp_timestamp(&mut envelope);
        let epoch = {
            let mut registry = lock(&self.inner.registry);
            registry.retained_epoch = registry.retained_epoch.wrapping_add(1);
            registry.retained_epoch
        };
        let expires_at = Instant::now() + ttl;
        let queued = queue_dispatch_item(
            &self.inner,
            DispatchItem::BroadcastRetained {
                envelope,
                expires_at,
                epoch,
            },
        );
        if !queued {
            let mut registry = lock(&self.inner.registry);
            if registry.retained_epoch == epoch {
                registry.retained_epoch = registry.retained_epoch.wrapping_add(1);
                registry.retained_status = None;
            }
        }
        queued
    }

    /// Clear any retained status frame and invalidate older queued retained
    /// updates so they cannot resurrect it when dispatched.
    pub fn clear_retained_status(&self) {
        let mut registry = lock(&self.inner.registry);
        registry.retained_epoch = registry.retained_epoch.wrapping_add(1);
        registry.retained_status = None;
    }

    /// Number of clients currently in the broadcast set.
    #[must_use]
    pub fn client_count(&self) -> usize {
        lock(&self.inner.registry).clients.len()
    }

    /// Count malformed JSON, schema, and UTF-8 frames dropped by peer readers.
    #[must_use]
    pub fn malformed_frame_drops(&self) -> u64 {
        self.inner.malformed_frame_drops.load(Ordering::Acquire)
    }

    /// Count broadcasts rejected because the server's global queue was full.
    #[must_use]
    pub fn broadcast_saturation_drops(&self) -> u64 {
        self.inner
            .broadcast_saturation_drops
            .load(Ordering::Acquire)
    }

    /// Count clients evicted for a full outbound queue or timed-out write.
    #[must_use]
    pub fn stalled_client_evictions(&self) -> u64 {
        self.inner.stalled_client_evictions.load(Ordering::Acquire)
    }

    /// Count local peers rejected before they join the Callosum broadcast set
    /// (named-pipe handshake failures on Windows and mismatched kernel peer UIDs
    /// on Unix), as well as refused local-inference requests.
    #[must_use]
    pub fn unauthenticated_connection_drops(&self) -> u64 {
        self.inner
            .unauthenticated_connection_drops
            .load(Ordering::Acquire)
    }

    /// Stop immediately, dropping undelivered server and client output.
    pub async fn stop(&self) {
        let _join = self.inner.stop_join.lock().await;
        if self.inner.stop_complete.load(Ordering::Acquire) {
            return;
        }
        self.inner.stopped.store(true, Ordering::Release);
        #[cfg(unix)]
        if let Some(registration) = self.inner.local_registration.get() {
            registration.close();
        }
        // Unlike connection stop, server stop intentionally abandons every queued frame.
        let _ = self.inner.shutdown.send(true);
        let clients = {
            let mut registry = lock(&self.inner.registry);
            registry.retained_epoch = registry.retained_epoch.wrapping_add(1);
            registry.retained_status = None;
            std::mem::take(&mut registry.clients)
        };
        let mut tasks = JoiningTasks {
            owner: &self.inner,
            tasks: std::mem::take(&mut *lock(&self.inner.tasks)),
        };
        for entry in clients.into_values() {
            let _ = entry.shutdown.send(true);
            tasks.tasks.push(entry._task);
        }
        tasks.tasks.append(&mut *lock(&self.inner.retired_clients));

        let deadline = Instant::now() + SERVER_STOP_JOIN_TIMEOUT;
        while let Some(task) = tasks.tasks.last_mut() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if timeout(remaining, &mut *task).await.is_err() {
                task.abort();
                let _ = task.await;
            }
            tasks.tasks.pop();
        }
        self.cleanup_endpoint();
        self.inner.stop_complete.store(true, Ordering::Release);
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub async fn bind_with_test_hooks(
        socket_path: impl AsRef<Path>,
        hooks: Arc<ServerTestHooks>,
    ) -> Result<Self, CallosumSocketServerError> {
        Self::bind_inner(
            socket_path.as_ref().to_path_buf(),
            #[cfg(any(target_os = "linux", target_os = "android"))]
            None,
            Some(hooks),
        )
        .await
    }

    #[cfg(all(test, unix))]
    pub(crate) fn new_routing_test() -> (Self, mpsc::Receiver<DispatchItem>) {
        let (mut inner, broadcast_rx) = new_server_inner(
            PathBuf::from("test/routing/callosum.sock"),
            #[cfg(any(target_os = "linux", target_os = "android"))]
            None,
            None,
            None,
        );
        Arc::get_mut(&mut inner)
            .expect("new owner is unique")
            .skip_endpoint_cleanup = true;
        (Self { inner }, broadcast_rx)
    }

    /// Register a closure providing active local-inference snapshots.
    ///
    /// The current-user DACL and remote-client rejection protect cross-user/cross-identity
    /// and remote-network access—not same-SID malware, which is trusted once admitted.
    /// The closure is called once per accepted request, outside the mutex, and is not cached.
    /// Replacing it is visible to the next request.
    pub fn set_local_inference_snapshot_source<F>(&self, source: F)
    where
        F: Fn() -> crate::local_inference::LocalInferenceSnapshotOffer + Send + Sync + 'static,
    {
        *lock(&self.inner.snapshot_source) = Some(Arc::new(source));
    }

    fn cleanup_endpoint(&self) {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let Some(endpoint) = self.inner.runtime_endpoint.get() {
            endpoint.cleanup();
            return;
        }
        #[cfg(unix)]
        if self.inner.local_registration.get().is_some() {
            return;
        }
        #[cfg(any(target_os = "linux", target_os = "android"))]
        if let Some(endpoint) = lock(&self.inner.bound_endpoint).as_mut() {
            endpoint.cleanup();
            return;
        }
        #[cfg(test)]
        if self.inner.skip_endpoint_cleanup {
            return;
        }
        #[cfg(unix)]
        if let Some(expected) = self.inner.legacy_identity.get().copied() {
            use std::os::unix::fs::MetadataExt as _;
            if fs::symlink_metadata(&self.inner.socket_path)
                .is_ok_and(|meta| (meta.dev(), meta.ino()) == expected)
            {
                cleanup_endpoint(&self.inner.socket_path);
            }
            return;
        }
        cleanup_endpoint(&self.inner.socket_path);
    }

    /// Clear the registered local-inference snapshot provider.
    pub fn clear_local_inference_snapshot_source(&self) {
        *lock(&self.inner.snapshot_source) = None;
    }

    #[cfg(all(test, not(windows)))]
    #[doc(hidden)]
    pub fn set_test_snapshot_secret(&self, secret: Option<[u8; crate::local_inference::MAC_LEN]>) {
        *lock(&self.inner.test_snapshot_secret) = secret;
    }
}

/// A cancelled Stop waiter returns every unjoined handle to the same owner.
struct JoiningTasks<'a> {
    owner: &'a ServerInner,
    tasks: Vec<JoinHandle<()>>,
}

impl Drop for JoiningTasks<'_> {
    fn drop(&mut self) {
        lock(&self.owner.tasks).append(&mut self.tasks);
    }
}

impl Drop for CallosumSocketServer {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(registration) = self.inner.local_registration.get() {
            registration.close();
        }
        if !self.inner.stopped.swap(true, Ordering::AcqRel) {
            let _ = self.inner.shutdown.send(true);
            let clients = {
                let mut registry = lock(&self.inner.registry);
                registry.retained_epoch = registry.retained_epoch.wrapping_add(1);
                registry.retained_status = None;
                std::mem::take(&mut registry.clients)
            };
            for entry in clients.into_values() {
                let _ = entry.shutdown.send(true);
            }
            self.cleanup_endpoint();
        }
    }
}

#[cfg(unix)]
fn admit_unix_peer(
    inner: &Arc<ServerInner>,
    stream: ServerStream,
    peer_pid: Option<u32>,
    peer_admitted: bool,
) {
    if !peer_admitted {
        record_unauthenticated_peer(inner, peer_pid);
        drop(stream);
        return;
    }
    let id = inner.next_client_id.fetch_add(1, Ordering::Relaxed);
    start_client(Arc::clone(inner), id, stream, peer_pid);
}

#[cfg(unix)]
async fn run_accept_loop(inner: Arc<ServerInner>, listener: ServerListener) {
    use std::os::fd::AsFd as _;

    let mut shutdown = inner.shutdown.subscribe();
    loop {
        tokio::select! {
            biased;
            changed = shutdown.changed() => {
                let _ = changed;
                return;
            }
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => {
                    if inner.stopped.load(Ordering::Acquire) {
                        return;
                    }
                    let peer_pid = unix_peer_pid(&stream);
                    let admitted = solstone_core_journal_io::unix_peer::unix_peer_is_current_user(
                        stream.as_fd(),
                    );
                    admit_unix_peer(&inner, stream, peer_pid, admitted);
                }
                Err(_) => return,
            },
        }
    }
}

#[cfg(unix)]
struct LegacyStagingCleanup {
    staged_socket: PathBuf,
    staging_dir: PathBuf,
}

#[cfg(unix)]
impl Drop for LegacyStagingCleanup {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.staged_socket);
        let _ = fs::remove_dir(&self.staging_dir);
    }
}

#[cfg(unix)]
fn bind_legacy_unix_staged(socket_path: &Path) -> std::io::Result<(UnixListener, (u64, u64))> {
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::{
        DirBuilderExt as _, FileTypeExt as _, MetadataExt as _, PermissionsExt as _,
    };

    match fs::symlink_metadata(socket_path) {
        Ok(meta) if meta.file_type().is_socket() => {}
        Ok(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "callosum socket path is occupied by a non-socket entry",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    let parent = socket_path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "socket path has no parent",
        )
    })?;
    let mut nonce = [0_u8; 4];
    getrandom::fill(&mut nonce).map_err(|error| std::io::Error::other(error.to_string()))?;
    let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
    // Fixed 13-byte suffix `/.c<8hex>/s` fits whenever `"/callosum.sock"` (14 bytes) fits.
    let staging_dir = parent.join(format!(".c{hex}"));
    let staged_socket = staging_dir.join("s");
    let limit = if cfg!(any(target_os = "macos", target_os = "ios")) {
        104
    } else {
        108
    };
    if staged_socket.as_os_str().as_bytes().len() >= limit {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("staging socket path must be shorter than {limit} bytes"),
        ));
    }

    fs::DirBuilder::new().mode(0o700).create(&staging_dir)?;
    let _cleanup = LegacyStagingCleanup {
        staged_socket: staged_socket.clone(),
        staging_dir: staging_dir.clone(),
    };
    fs::set_permissions(&staging_dir, fs::Permissions::from_mode(0o700))?;
    let std_listener = std::os::unix::net::UnixListener::bind(&staged_socket)?;
    fs::set_permissions(&staged_socket, fs::Permissions::from_mode(0o600))?;
    fs::rename(&staged_socket, socket_path)?;
    let meta = fs::symlink_metadata(socket_path)?;
    std_listener.set_nonblocking(true)?;
    let listener = UnixListener::from_std(std_listener)?;
    Ok((listener, (meta.dev(), meta.ino())))
}

#[cfg(windows)]
async fn run_accept_loop(inner: Arc<ServerInner>, listener: ServerListener) {
    use interprocess::local_socket::traits::{StreamCommon as _, tokio::Listener as _};

    let mut shutdown = inner.shutdown.subscribe();
    loop {
        tokio::select! {
            biased;
            changed = shutdown.changed() => {
                let _ = changed;
                return;
            }
            accepted = listener.accept() => match accepted {
                Ok(mut stream) => {
                    if inner.stopped.load(Ordering::Acquire) {
                        return;
                    }
                    let peer_pid = stream.peer_creds().ok().and_then(|credentials| credentials.pid());
                    if !authenticate_windows_peer(&mut stream, &inner.pipe_secret, peer_pid).await {
                        record_unauthenticated_peer(&inner, peer_pid);
                        continue;
                    }
                    let id = inner.next_client_id.fetch_add(1, Ordering::Relaxed);
                    start_client(Arc::clone(&inner), id, stream, peer_pid);
                }
                Err(_) => return,
            },
        }
    }
}

#[cfg(unix)]
fn unix_peer_pid(stream: &ServerStream) -> Option<u32> {
    stream
        .peer_cred()
        .ok()
        .and_then(|credentials| credentials.pid())
        .and_then(|pid| u32::try_from(pid).ok())
}

fn bound_root_valid(inner: &ServerInner) -> bool {
    #[cfg(not(unix))]
    let _ = inner;
    #[cfg(unix)]
    if let Some(root) = &inner.local_root {
        return root.revalidate_canonical_binding().is_ok();
    }
    true
}

#[cfg(all(
    unix,
    any(target_os = "macos", target_os = "ios", test, feature = "test-hooks")
))]
async fn run_local_accept_loop(
    inner: Arc<ServerInner>,
    mut incoming: mpsc::Receiver<std::os::unix::net::UnixStream>,
) {
    #[cfg(any(test, feature = "test-hooks"))]
    if inner
        .hooks
        .as_ref()
        .is_some_and(|hooks| hooks.close_local_accept.load(Ordering::Acquire))
    {
        return;
    }
    #[cfg(any(test, feature = "test-hooks"))]
    if inner
        .hooks
        .as_ref()
        .is_some_and(|hooks| hooks.hold_local_accept.load(Ordering::Acquire))
    {
        std::future::pending::<()>().await;
    }
    let mut shutdown = inner.shutdown.subscribe();
    loop {
        if inner.stopped.load(Ordering::Acquire) {
            return;
        }
        tokio::select! {
            biased;
            _ = shutdown.changed() => return,
            stream = incoming.recv() => {
                let Some(stream) = stream else { return; };
                if let Ok(stream) = UnixStream::from_std(stream) {
                    let id = inner.next_client_id.fetch_add(1, Ordering::Relaxed);
                    let peer_pid = unix_peer_pid(&stream);
                    start_client(Arc::clone(&inner), id, stream, peer_pid);
                }
            }
        }
    }
}

pub(crate) fn start_client(
    inner: Arc<ServerInner>,
    id: u64,
    stream: ServerStream,
    peer_pid: Option<u32>,
) {
    let mut registry = lock(&inner.registry);
    if inner.stopped.load(Ordering::Acquire) || !bound_root_valid(&inner) {
        return;
    }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if super::local_inference_client::peer_is_this_account(&stream) {
        lock(&inner.private_peers).insert(id);
    }
    let (outbound, outbound_rx) = mpsc::channel(SERVER_CLIENT_OUTBOUND_CAPACITY);
    let (shutdown, shutdown_rx) = watch::channel(false);
    let (registered, registered_rx) = oneshot::channel();
    if let Some(retained) = registry.retained_status.as_ref() {
        if Instant::now() < retained.expires_at {
            let _ = outbound.try_send(OutboundFrame::RetainedReplay(retained.line.clone()));
        } else {
            registry.retained_status = None;
        }
    }
    let task = tokio::spawn(run_client(
        Arc::clone(&inner),
        id,
        stream,
        outbound_rx,
        shutdown_rx,
        registered_rx,
    ));
    registry.clients.insert(
        id,
        ClientEntry {
            outbound,
            shutdown,
            peer_pid,
            _task: task,
        },
    );
    // The peer may have already written a frame by the time accept returns.
    // Do not let its reader process that frame until this client is in the
    // broadcast map, otherwise a response can race past its own subscriber.
    let _ = registered.send(());
}

async fn run_dispatcher(inner: Arc<ServerInner>, mut broadcasts: mpsc::Receiver<DispatchItem>) {
    let mut shutdown = inner.shutdown.subscribe();
    loop {
        tokio::select! {
            biased;
            changed = shutdown.changed() => {
                let _ = changed;
                return;
            }
            item = broadcasts.recv() => {
                let Some(item) = item else { return; };
                dispatch_one(&inner, item);
            }
        }
    }
}

pub(crate) fn dispatch_one(inner: &ServerInner, item: DispatchItem) {
    let (line, clients) = match item {
        DispatchItem::Broadcast(message) => {
            let Ok(line) = encode_envelope(&message) else {
                return;
            };
            let clients: Vec<(u64, mpsc::Sender<OutboundFrame>)> = lock(&inner.registry)
                .clients
                .iter()
                .map(|(id, entry)| (*id, entry.outbound.clone()))
                .collect();
            (line, clients)
        }
        DispatchItem::BroadcastRetained {
            envelope,
            expires_at,
            epoch,
        } => {
            let encoded = encode_envelope(&envelope);
            let mut registry = lock(&inner.registry);
            let line = match encoded {
                Ok(line) => {
                    if registry.retained_epoch == epoch {
                        if !inner.stopped.load(Ordering::Acquire)
                            && bound_root_valid(inner)
                            && Instant::now() < expires_at
                        {
                            registry.retained_status = Some(RetainedFrame {
                                line: line.clone(),
                                expires_at,
                            });
                        } else {
                            registry.retained_status = None;
                        }
                    }
                    line
                }
                Err(_) => {
                    if registry.retained_epoch == epoch {
                        registry.retained_status = None;
                    }
                    return;
                }
            };
            let clients: Vec<(u64, mpsc::Sender<OutboundFrame>)> = registry
                .clients
                .iter()
                .map(|(id, entry)| (*id, entry.outbound.clone()))
                .collect();
            (line, clients)
        }
    };
    for (id, outbound) in clients {
        if matches!(
            outbound.try_send(OutboundFrame::Live(line.clone())),
            Err(mpsc::error::TrySendError::Full(_))
        ) {
            evict_client(inner, id, ClientStall::QueueFull);
        }
    }
}

async fn run_client(
    inner: Arc<ServerInner>,
    id: u64,
    stream: ServerStream,
    mut outbound: mpsc::Receiver<OutboundFrame>,
    mut shutdown: watch::Receiver<bool>,
    registered: oneshot::Receiver<()>,
) {
    if registered.await.is_err() {
        return;
    }
    let (read_half, mut write_half) = split_stream(stream);
    let mut reader = reader(read_half);
    let mut accum = crate::local_inference::FrameAccum::new();
    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                let _ = changed;
                break;
            }
            line = read_frame(&mut reader, &mut accum) => match line {
                Ok(frame) => {
                    if !route_client_frame(&inner, id, frame) {
                        break;
                    }
                }
                Err(_) => break,
            },
            frame = outbound.recv() => match frame {
                Some(frame) => {
                    let is_retained_replay = matches!(frame, OutboundFrame::RetainedReplay(_));
                    let result = timeout(
                        SERVER_SEND_TIMEOUT,
                        write_client_line(&inner, id, &mut write_half, frame.as_bytes()),
                    )
                    .await;
                    let stall = match result {
                        Ok(Ok(())) => None,
                        Ok(Err(_)) => Some(ClientStall::WriteFailed),
                        Err(_) => Some(ClientStall::WriteTimedOut),
                    };
                    if let Some(stall) = stall {
                        if stall == ClientStall::WriteFailed {
                            route_after_hang_up(&inner, id, &mut reader, &mut accum).await;
                            if is_retained_replay {
                                // Fire-and-close one-shot senders close without
                                // reading; failing the eager retained replay is
                                // not a stalled-client eviction.
                                break;
                            }
                        }
                        evict_client(&inner, id, stall);
                        break;
                    }
                }
                None => break,
            },
        }
    }
    remove_client(&inner, id);
}

/// A peer that wrote and then hung up can leave frames unread when a
/// broadcast to it is written first and fails. Its writes reached this side
/// before it closed, so read them through to the end and route them before
/// the client goes. The bound covers a peer that stopped reading but not
/// writing.
async fn route_after_hang_up(
    inner: &Arc<ServerInner>,
    id: u64,
    reader: &mut tokio::io::BufReader<ServerReadHalf>,
    accum: &mut crate::local_inference::FrameAccum,
) {
    let _ = timeout(SERVER_SEND_TIMEOUT, async {
        while let Ok(frame) = read_frame(reader, accum).await {
            if !route_client_frame(inner, id, frame) {
                break;
            }
        }
    })
    .await;
}

pub(crate) fn route_client_frame(inner: &Arc<ServerInner>, id: u64, frame: ReadFrame) -> bool {
    if !bound_root_valid(inner) {
        return false;
    }
    match frame {
        ReadFrame::Envelope(mut envelope) => {
            stamp_timestamp(&mut envelope);
            queue_broadcast(inner, envelope);
            true
        }
        ReadFrame::PrivateRequest(request) => {
            accept_private_request(inner, id, request);
            true
        }
        ReadFrame::PrivateResponse(_) | ReadFrame::PrivateRejected => {
            record_malformed(inner);
            false
        }
        ReadFrame::Whitespace => true,
        ReadFrame::Malformed | ReadFrame::InvalidUtf8 => {
            record_malformed(inner);
            true
        }
        ReadFrame::Eof => false,
    }
}

/// The key for a private reply to client `id`, or `None` when this client gets none.
///
/// Windows admits a peer by the pipe DACL and its handshake with the pipe secret,
/// and that secret keys the reply. Linux and macOS admit a peer by its kernel
/// credentials: only a client running as this account is answered, and the client
/// checks the server's credentials the same way. Its reply key is a fixed label, so
/// on Linux and macOS the reply MAC is an integrity check, not the authentication.
fn private_reply_key(
    _inner: &ServerInner,
    _id: u64,
) -> Option<[u8; crate::local_inference::MAC_LEN]> {
    #[cfg(windows)]
    {
        Some(_inner.pipe_secret)
    }
    #[cfg(not(windows))]
    {
        #[cfg(test)]
        if let Some(secret) = *_inner.test_snapshot_secret.lock().unwrap() {
            return Some(secret);
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if lock(&_inner.private_peers).contains(&_id) {
            return Some(crate::local_inference::UNIX_REPLY_KEY);
        }
        None
    }
}

fn accept_private_request(
    inner: &Arc<ServerInner>,
    id: u64,
    request: crate::local_inference::LocalInferencePrivateRequest,
) {
    let Some(secret) = private_reply_key(inner, id) else {
        record_refused_private_request(inner);
        return;
    };
    let source_opt = {
        let lock = lock(&inner.snapshot_source);
        lock.clone()
    };
    let reply_bytes = match source_opt {
        None => crate::local_inference::encode_response_frame(
            &secret,
            crate::local_inference::PRIVATE_KIND_UNAVAILABLE,
            request.correlation,
            &request.nonce,
            0,
            0,
            &[],
        ),
        Some(source) => match source() {
            crate::local_inference::LocalInferenceSnapshotOffer::Unavailable => {
                crate::local_inference::encode_response_frame(
                    &secret,
                    crate::local_inference::PRIVATE_KIND_UNAVAILABLE,
                    request.correlation,
                    &request.nonce,
                    0,
                    0,
                    &[],
                )
            }
            crate::local_inference::LocalInferenceSnapshotOffer::Ready(snapshot) => {
                crate::local_inference::encode_response_frame(
                    &secret,
                    crate::local_inference::PRIVATE_KIND_CREDENTIAL,
                    request.correlation,
                    &request.nonce,
                    snapshot.generation(),
                    snapshot.port(),
                    snapshot.token(),
                )
            }
        },
    };
    enqueue_client_bytes(inner, id, reply_bytes);
}

pub(crate) fn enqueue_client_bytes(inner: &ServerInner, id: u64, bytes: Vec<u8>) {
    let sender = {
        let registry = lock(&inner.registry);
        registry
            .clients
            .get(&id)
            .map(|entry| entry.outbound.clone())
    };
    if let Some(sender) = sender {
        let sent = sender.try_send(OutboundFrame::Live(bytes));
        if matches!(sent, Err(mpsc::error::TrySendError::Full(_))) {
            evict_client(inner, id, ClientStall::QueueFull);
        }
    }
}

async fn write_client_line(
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(unused_variables))]
    inner: &ServerInner,
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(unused_variables))] id: u64,
    write_half: &mut ServerWriteHalf,
    line: &[u8],
) -> std::io::Result<()> {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(hooks) = &inner.hooks
        && hooks.blocked_client.load(Ordering::Acquire) == id
    {
        struct ActiveWrite<'a>(&'a AtomicU64);
        impl Drop for ActiveWrite<'_> {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::AcqRel);
            }
        }
        hooks.active_blocked_writes.fetch_add(1, Ordering::AcqRel);
        let _active = ActiveWrite(&hooks.active_blocked_writes);
        hooks.write_started.notify_waiters();
        std::future::pending::<()>().await;
    }
    write_half.write_all(line).await
}

#[cfg(unix)]
fn split_stream(stream: ServerStream) -> (ServerReadHalf, ServerWriteHalf) {
    stream.into_split()
}

#[cfg(windows)]
fn split_stream(stream: ServerStream) -> (ServerReadHalf, ServerWriteHalf) {
    use interprocess::local_socket::traits::tokio::Stream as _;

    stream.split()
}

#[cfg(unix)]
fn cleanup_endpoint(socket_path: &Path) {
    let _ = fs::remove_file(socket_path);
}

#[cfg(windows)]
fn cleanup_endpoint(_: &Path) {
    // Named-pipe lifetime is tied to listener and stream handles; there is no socket file to unlink.
}

#[cfg(windows)]
pub(super) fn bind_windows_listener(
    socket_path: &Path,
) -> std::io::Result<(ServerListener, [u8; crate::windows::PIPE_CHALLENGE_LEN])> {
    use interprocess::local_socket::{ListenerOptions, ToFsName};
    use interprocess::os::windows::local_socket::{ListenerOptionsExt as _, NamedPipe};

    let pipe_name = crate::windows::pipe_name(socket_path)?;
    let secret = crate::windows::create_or_read_secret(socket_path)?;
    let descriptor = crate::windows::current_user_pipe_security_descriptor()?;
    let name = pipe_name.to_fs_name::<NamedPipe>()?;
    // interprocess 2.4.3 source proof:
    // src/os/windows/named_pipe/local_socket/tokio/listener.rs:23-28 starts with
    // PipeListenerOptions::new(); src/os/windows/named_pipe/listener/options.rs:81-94 defaults
    // accept_remote to false; src/os/windows/named_pipe/listener/create_instance.rs:93-103 ORs
    // PIPE_REJECT_REMOTE_CLIENTS when that field is false. The high-level API has no setter.
    let listener = ListenerOptions::new()
        .name(name)
        .security_descriptor(descriptor)
        .create_tokio()?;
    Ok((listener, secret))
}

#[cfg(windows)]
pub(super) async fn authenticate_windows_peer(
    stream: &mut ServerStream,
    secret: &[u8; crate::windows::PIPE_CHALLENGE_LEN],
    peer_pid: Option<u32>,
) -> bool {
    use tokio::time::timeout;

    let mut challenge = [0_u8; crate::windows::PIPE_CHALLENGE_LEN];
    if getrandom::fill(&mut challenge).is_err() {
        return false;
    }
    let greeting = crate::windows::server_greeting(challenge);
    let mut proof = [0_u8; crate::windows::PIPE_HANDSHAKE_LEN];
    let result = timeout(SERVER_SEND_TIMEOUT, async {
        stream.write_all(&greeting).await?;
        stream.read_exact(&mut proof).await
    })
    .await;
    matches!(result, Ok(Ok(_))) && windows_peer_is_admitted(secret, &greeting, &proof, peer_pid)
}

#[cfg(windows)]
fn windows_peer_is_admitted(
    secret: &[u8; crate::windows::PIPE_CHALLENGE_LEN],
    greeting: &[u8; crate::windows::PIPE_HANDSHAKE_LEN],
    proof: &[u8; crate::windows::PIPE_HANDSHAKE_LEN],
    _peer_pid: Option<u32>,
) -> bool {
    // PID is only optional telemetry. Admission is strictly the nonce/HMAC result.
    crate::windows::verify_client_proof(secret, greeting, proof)
}

#[cfg(any(windows, unix))]
fn record_unauthenticated_peer(inner: &ServerInner, peer_pid: Option<u32>) {
    let count = inner
        .unauthenticated_connection_drops
        .fetch_add(1, Ordering::AcqRel)
        .saturating_add(1);
    if count.is_power_of_two() {
        log::warn!(
            "callosum wire: rejected unauthenticated local peer; count={count}, peer_pid={peer_pid:?}"
        );
    }
}

fn queue_broadcast(inner: &ServerInner, envelope: CallosumEnvelope) -> bool {
    queue_dispatch_item(inner, DispatchItem::Broadcast(envelope))
}

fn queue_dispatch_item(inner: &ServerInner, item: DispatchItem) -> bool {
    match inner.broadcasts.try_send(item) {
        Ok(()) => true,
        Err(mpsc::error::TrySendError::Full(_)) => {
            if inner
                .broadcast_saturation_drops
                .fetch_add(1, Ordering::AcqRel)
                == 0
            {
                log::warn!("callosum wire: broadcast queue saturated; dropping events");
            }
            false
        }
        Err(mpsc::error::TrySendError::Closed(_)) => false,
    }
}

pub(crate) fn stamp_timestamp(envelope: &mut CallosumEnvelope) {
    if envelope.ts.is_none() {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_millis() as i64);
        envelope.ts = Some(millis);
    }
}

fn record_refused_private_request(inner: &ServerInner) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if inner
        .unauthenticated_connection_drops
        .fetch_add(1, Ordering::AcqRel)
        == 0
    {
        log::warn!("callosum wire: refused a local-inference request from another account");
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = inner;
}

fn record_malformed(inner: &ServerInner) {
    let _ = inner.malformed_frame_drops.fetch_add(1, Ordering::AcqRel);
}

/// Why a client was evicted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClientStall {
    /// Its outbound queue held a full `SERVER_CLIENT_OUTBOUND_CAPACITY` frames.
    QueueFull,
    /// One write took longer than `SERVER_SEND_TIMEOUT`.
    WriteTimedOut,
    /// A write returned an error: the peer hung up rather than stalled.
    WriteFailed,
}

impl ClientStall {
    const fn as_str(self) -> &'static str {
        match self {
            Self::QueueFull => "outbound-queue-full",
            Self::WriteTimedOut => "write-timed-out",
            Self::WriteFailed => "write-failed",
        }
    }
}

fn evict_client(inner: &ServerInner, id: u64, stall: ClientStall) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    lock(&inner.private_peers).remove(&id);
    let mut registry = lock(&inner.registry);
    let Some(entry) = registry.clients.remove(&id) else {
        return;
    };
    let _ = entry.shutdown.send(true);
    let peer_pid = entry.peer_pid;
    let mut retired = lock(&inner.retired_clients);
    retired.retain(|task| !task.is_finished());
    retired.push(entry._task);
    let count = inner
        .stalled_client_evictions
        .fetch_add(1, Ordering::AcqRel)
        .saturating_add(1);
    // Only a server's first eviction used to log, as one line naming nobody,
    // so a health timeout logged beside it could not tell whose subscription
    // was dropped. Name the client and the reason, and keep the log bounded
    // the way rejected peers are.
    if count.is_power_of_two() {
        log::warn!("{}", eviction_line(id, peer_pid, stall, count));
    }
}

fn eviction_line(id: u64, peer_pid: Option<u32>, stall: ClientStall, count: u64) -> String {
    let peer_pid = peer_pid.map_or_else(|| "unknown".to_owned(), |pid| pid.to_string());
    let action = match stall {
        ClientStall::WriteFailed => "dropping client that hung up",
        ClientStall::QueueFull | ClientStall::WriteTimedOut => "evicting stalled client",
    };
    format!(
        "callosum wire: {action}; client={id}, peer_pid={peer_pid}, reason={}, count={count}",
        stall.as_str()
    )
}

fn remove_client(inner: &ServerInner, id: u64) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    lock(&inner.private_peers).remove(&id);
    let mut registry = lock(&inner.registry);
    if let Some(entry) = registry.clients.remove(&id) {
        let mut retired = lock(&inner.retired_clients);
        retired.retain(|task| !task.is_finished());
        retired.push(entry._task);
    }
}

fn track_task(inner: &ServerInner, task: JoinHandle<()>) {
    lock(&inner.tasks).push(task);
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub struct ServerTestHooks {
    close_local_accept: AtomicBool,
    hold_local_accept: AtomicBool,
    blocked_client: AtomicU64,
    active_blocked_writes: AtomicU64,
    write_started: tokio::sync::Notify,
}

#[cfg(any(test, feature = "test-hooks"))]
impl ServerTestHooks {
    pub fn close_local_accept(&self) {
        self.close_local_accept.store(true, Ordering::Release);
    }
    pub fn hold_local_accept(&self) {
        self.hold_local_accept.store(true, Ordering::Release);
    }
    pub fn block_client(&self, id: u64) {
        self.blocked_client.store(id, Ordering::Release);
    }

    pub async fn wait_for_write(&self) {
        self.write_started.notified().await;
    }

    pub fn active_blocked_writes(&self) -> u64 {
        self.active_blocked_writes.load(Ordering::Acquire)
    }
}

#[cfg(any(test, feature = "test-hooks"))]
impl Default for ServerTestHooks {
    fn default() -> Self {
        Self {
            close_local_accept: AtomicBool::new(false),
            hold_local_accept: AtomicBool::new(false),
            blocked_client: AtomicU64::new(0),
            active_blocked_writes: AtomicU64::new(0),
            write_started: tokio::sync::Notify::new(),
        }
    }
}

#[cfg(unix)]
#[cfg(all(test, feature = "full-tests"))]
#[path = "local_transport_tests.rs"]
mod local_transport_tests;

#[cfg(test)]
mod eviction_line_tests {
    use super::{ClientStall, eviction_line};

    #[test]
    fn an_eviction_names_the_client_its_process_and_why() {
        assert_eq!(
            eviction_line(7, Some(10080), ClientStall::WriteTimedOut, 1),
            "callosum wire: evicting stalled client; client=7, peer_pid=10080, reason=write-timed-out, count=1"
        );
        assert_eq!(
            eviction_line(3, None, ClientStall::QueueFull, 4),
            "callosum wire: evicting stalled client; client=3, peer_pid=unknown, reason=outbound-queue-full, count=4"
        );
        assert_eq!(
            eviction_line(1, None, ClientStall::WriteFailed, 2),
            "callosum wire: dropping client that hung up; client=1, peer_pid=unknown, reason=write-failed, count=2"
        );
    }
}

#[cfg(all(test, windows, feature = "full-tests"))]
mod windows_native_tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use interprocess::local_socket::traits::StreamCommon as _;
    use interprocess::local_socket::{ConnectOptions, ToFsName};
    use interprocess::os::windows::local_socket::NamedPipe;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::time::{sleep, timeout};

    use super::{CallosumSocketServer, windows_peer_is_admitted};
    use crate::CallosumOneShotSender;
    use crate::windows::{
        PIPE_CHALLENGE_LEN, PIPE_HANDSHAKE_LEN, client_proof, pipe_name, read_secret,
        server_greeting,
    };
    use crate::windows::{current_user_pipe_sddl, current_user_pipe_security_descriptor};

    fn socket_path(label: &str) -> (PathBuf, crate::windows::namespace_fixture::Guard) {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "solstone-callosum-windows-{label}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(path.join("health")).expect("create Callosum test health directory");
        let socket = path.join("health").join("callosum.sock");
        let namespace = crate::windows::namespace_fixture::Guard::register(&socket);
        (socket, namespace)
    }

    fn remove_socket_parent(socket_path: &Path) {
        let Some(health) = socket_path.parent() else {
            return;
        };
        let Some(root) = health.parent() else {
            return;
        };
        let _ = fs::remove_dir_all(root);
    }

    async fn connect_authenticated(
        socket_path: &Path,
    ) -> interprocess::local_socket::tokio::Stream {
        let name = pipe_name(socket_path)
            .expect("derive Windows pipe name")
            .to_fs_name::<NamedPipe>()
            .expect("parse Windows pipe name");
        let mut stream = ConnectOptions::new()
            .name(name)
            .connect_tokio()
            .await
            .expect("connect test pipe");
        let secret = read_secret(socket_path).expect("read test secret");
        let mut greeting = [0_u8; PIPE_HANDSHAKE_LEN];
        stream
            .read_exact(&mut greeting)
            .await
            .expect("read server greeting");
        let proof = client_proof(&secret, &greeting).expect("construct client proof");
        stream.write_all(&proof).await.expect("write client proof");
        stream
    }

    async fn wait_for_clients(server: &CallosumSocketServer, count: usize) {
        timeout(Duration::from_secs(2), async {
            while server.client_count() != count {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("server client count reached expected value");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test(flavor = "current_thread")]
    async fn windows_async_snapshot_reaches_blocking_inference_without_second_handoff() {
        use solstone_core_local::{
            GenerateInput, GenerateResult, LocalInferenceAuthority, LoopbackAddr, Platform,
        };
        use std::io::{Read, Write};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let http = std::thread::spawn(move || {
            let mut completions = 0;
            while std::time::Instant::now() < deadline {
                let (mut stream, _) = match listener.accept() {
                    Ok(pair) => pair,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(e) => panic!("HTTP accept: {e}"),
                };
                // On Windows an accepted socket inherits the listener's non-blocking
                // mode, so its reads would return WouldBlock before the request lands
                // instead of honouring the read timeout below.
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                let mut bytes = Vec::new();
                while !bytes.windows(4).any(|b| b == b"\r\n\r\n") {
                    let mut chunk = [0; 1024];
                    let count = stream.read(&mut chunk).unwrap();
                    assert!(count > 0 && bytes.len() + count <= 16 * 1024);
                    bytes.extend_from_slice(&chunk[..count]);
                }
                let header_end = bytes.windows(4).position(|b| b == b"\r\n\r\n").unwrap() + 4;
                let request = String::from_utf8(bytes[..header_end].to_vec()).unwrap();
                let content_length = request
                    .lines()
                    .filter_map(|line| line.split_once(':'))
                    .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                    .map(|(_, length)| length.trim().parse::<usize>().unwrap())
                    .unwrap_or(0);
                assert!(content_length < 16 * 1024);
                while bytes.len() < header_end + content_length {
                    let mut chunk = [0; 1024];
                    let count = stream.read(&mut chunk).unwrap();
                    assert!(count > 0);
                    bytes.extend_from_slice(&chunk[..count]);
                }
                let path = request.split_whitespace().nth(1).unwrap();
                if path != "/health" {
                    assert!(
                        request
                            .to_ascii_lowercase()
                            .contains("authorization: bearer async-private-token\r\n")
                    );
                }
                let body = match path {
                    "/health" => r#"{"loaded_model":"local/qwen3.5-4b"}"#,
                    "/props" => r#"{"n_ctx":16384,"total_slots":1}"#,
                    "/tokenize" => r#"{"tokens":[1,2]}"#,
                    "/v1/chat/completions" => {
                        completions += 1;
                        r#"{"choices":[{"message":{"content":"hello"},"finish_reason":"stop"}]}"#
                    }
                    _ => panic!("unexpected HTTP endpoint"),
                };
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).unwrap();
                if completions == 1 {
                    break;
                }
            }
            completions
        });
        let (socket, _namespace) = socket_path("async-inference");
        let server = CallosumSocketServer::bind(&socket).await.unwrap();
        let reads = Arc::new(AtomicUsize::new(0));
        let count = reads.clone();
        server.set_local_inference_snapshot_source(move || {
            count.fetch_add(1, Ordering::SeqCst);
            crate::LocalInferenceSnapshotOffer::Ready(
                crate::LocalInferenceSnapshot::try_new(9, port, b"async-private-token").unwrap(),
            )
        });
        let snapshot = crate::request_local_inference_snapshot(&socket, deadline)
            .await
            .unwrap();
        let journal = socket.parent().unwrap().parent().unwrap().to_path_buf();
        let result = tokio::task::spawn_blocking(move || {
            assert!(tokio::runtime::Handle::try_current().is_ok());
            let mut authority = LocalInferenceAuthority::new(
                snapshot.generation(),
                snapshot.port(),
                String::from_utf8(snapshot.token().to_vec()).unwrap(),
                None,
            );
            let input = GenerateInput {
                schema: solstone_core_local::local_generate_input_schema().into(),
                journal_path: journal.display().to_string(),
                bind_address: LoopbackAddr::IPV4_LOOPBACK,
                default_model_id: "local/qwen3.5-4b".into(),
                platform: Platform::Windows,
                contents: serde_json::json!("hello"),
                overflow_text: None,
                system_instruction: None,
                temperature: 0.3,
                max_output_tokens: 32,
                json_output: false,
                json_schema: None,
                timeout_s: Some(
                    deadline
                        .saturating_duration_since(std::time::Instant::now())
                        .as_secs_f64(),
                ),
                exclusive_admission: false,
                attempt_index: 0,
            };
            solstone_core_local::generate_with_authority(input, Some(&mut authority))
        })
        .await
        .unwrap();
        server.stop().await;
        assert!(matches!(result, GenerateResult::Success(_)), "{result:?}");
        assert_eq!(reads.load(Ordering::SeqCst), 1);
        assert_eq!(http.join().unwrap(), 1);
        remove_socket_parent(&socket);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test(flavor = "current_thread")]
    async fn windows_private_async_sync_round_trip_keeps_subscriber_separate() {
        use crate::{
            LocalInferenceSnapshot, LocalInferenceSnapshotOffer, request_local_inference_snapshot,
            request_local_inference_snapshot_sync,
        };
        use tokio::io::AsyncBufReadExt;

        let (socket, _namespace) = socket_path("private-round-trip");
        let server = CallosumSocketServer::bind(&socket).await.unwrap();
        server.set_local_inference_snapshot_source(|| {
            LocalInferenceSnapshotOffer::Ready(
                LocalInferenceSnapshot::try_new(1, 8181, b"first-private-token").unwrap(),
            )
        });
        let mut observer = tokio::io::BufReader::new(connect_authenticated(&socket).await);
        wait_for_clients(&server, 1).await;
        let first = request_local_inference_snapshot(
            &socket,
            std::time::Instant::now() + Duration::from_secs(2),
        )
        .await
        .unwrap();
        assert_eq!(first.generation(), 1);
        assert_eq!(first.token(), b"first-private-token");

        server.set_local_inference_snapshot_source(|| {
            LocalInferenceSnapshotOffer::Ready(
                LocalInferenceSnapshot::try_new(2, 8181, b"second-private-token").unwrap(),
            )
        });
        // An ordinary thread has no entered Tokio runtime. The server keeps making progress.
        let (send, receive) = tokio::sync::oneshot::channel();
        let sync_socket = socket.clone();
        let worker = std::thread::spawn(move || {
            let result = request_local_inference_snapshot_sync(
                &sync_socket,
                std::time::Instant::now() + Duration::from_secs(2),
            );
            let _ = send.send(result);
        });
        let second = timeout(Duration::from_secs(3), receive)
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        worker.join().unwrap();
        assert_eq!(second.generation(), 2);
        assert_eq!(second.port(), first.port());
        assert_eq!(second.token(), b"second-private-token");

        let marker = crate::CallosumEnvelope {
            tract: "observe".into(),
            event: "private-test-control".into(),
            ts: None,
            extra: Default::default(),
        };
        assert!(server.broadcast(marker.clone()));
        let mut line = Vec::new();
        timeout(
            Duration::from_secs(2),
            observer.read_until(b'\n', &mut line),
        )
        .await
        .unwrap()
        .unwrap();
        let received: crate::CallosumEnvelope = serde_json::from_slice(&line).unwrap();
        assert_eq!(received.event, marker.event);
        assert!(
            !line
                .windows(b"private-token".len())
                .any(|bytes| bytes == b"private-token")
        );
        server.clear_local_inference_snapshot_source();
        assert_eq!(
            request_local_inference_snapshot(
                &socket,
                std::time::Instant::now() + Duration::from_secs(2)
            )
            .await
            .unwrap_err(),
            crate::LocalInferenceReadError::Unavailable
        );
        drop(observer);
        server.stop().await;
        remove_socket_parent(&socket);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[tokio::test(flavor = "current_thread")]
    async fn windows_private_async_sync_deadlines_bound_a_silent_pipe_peer() {
        use crate::{
            LocalInferenceReadError, request_local_inference_snapshot,
            request_local_inference_snapshot_sync,
        };
        use interprocess::local_socket::traits::tokio::Listener as _;
        let (socket, _namespace) = socket_path("private-silent");
        let (listener, _) = super::bind_windows_listener(&socket).unwrap();
        let peer = tokio::spawn(async move {
            let mut streams = Vec::new();
            loop {
                streams.push(listener.accept().await.unwrap());
            }
        });
        let async_result = timeout(
            Duration::from_secs(3),
            request_local_inference_snapshot(
                &socket,
                std::time::Instant::now() + Duration::from_millis(250),
            ),
        )
        .await
        .unwrap();
        assert_eq!(async_result.unwrap_err(), LocalInferenceReadError::Timeout);
        let (send, receive) = tokio::sync::oneshot::channel();
        let sync_socket = socket.clone();
        let worker = std::thread::spawn(move || {
            let result = request_local_inference_snapshot_sync(
                &sync_socket,
                std::time::Instant::now() + Duration::from_millis(250),
            );
            let _ = send.send(result);
        });
        let sync_result = timeout(Duration::from_secs(3), receive)
            .await
            .unwrap()
            .unwrap();
        worker.join().unwrap();
        assert_eq!(sync_result.unwrap_err(), LocalInferenceReadError::Timeout);
        peer.abort();
        let _ = peer.await;
        remove_socket_parent(&socket);
    }

    #[test]
    fn windows_native_literal_sid_descriptor_constructs_current_user_only_does_not_cover_two_windows_identity_denial()
     {
        let sddl = current_user_pipe_sddl().expect("resolve current user SID");
        assert!(sddl.starts_with("O:S-1-"));
        assert!(sddl.contains("D:P(A;;GA;;;S-1-"));
        assert!(!sddl.contains(";;;OW"));
        current_user_pipe_security_descriptor().expect("deserialize protected literal-SID DACL");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn windows_native_first_instance_collision_does_not_cover_listener_handle_noninheritance()
    {
        let (socket, _namespace) = socket_path("collision");
        let first = CallosumSocketServer::bind(&socket)
            .await
            .expect("bind first named-pipe listener");
        assert!(CallosumSocketServer::bind(&socket).await.is_err());
        first.stop().await;
        remove_socket_parent(&socket);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn windows_native_peer_pid_retrieval_is_telemetry_only_and_does_not_cover_remote_client_rejection()
     {
        let (socket, _namespace) = socket_path("peer-pid");
        let server = CallosumSocketServer::bind(&socket)
            .await
            .expect("bind named-pipe listener");
        let stream = connect_authenticated(&socket).await;
        assert!(
            stream
                .peer_creds()
                .expect("retrieve peer credentials")
                .pid()
                .is_some()
        );
        wait_for_clients(&server, 1).await;
        drop(stream);
        server.stop().await;
        remove_socket_parent(&socket);
    }

    #[test]
    fn windows_native_implausible_peer_pid_with_valid_hmac_is_admitted_and_does_not_cover_two_windows_identity_denial()
     {
        let secret = [7_u8; PIPE_CHALLENGE_LEN];
        let greeting = server_greeting([9_u8; PIPE_CHALLENGE_LEN]);
        let proof = client_proof(&secret, &greeting).expect("construct valid proof");
        assert!(windows_peer_is_admitted(
            &secret,
            &greeting,
            &proof,
            Some(u32::MAX)
        ));
    }

    #[test]
    fn windows_native_plausible_peer_pid_with_invalid_hmac_is_rejected_and_does_not_cover_two_windows_identity_denial()
     {
        let secret = [7_u8; PIPE_CHALLENGE_LEN];
        let greeting = server_greeting([9_u8; PIPE_CHALLENGE_LEN]);
        let mut proof = client_proof(&secret, &greeting).expect("construct valid proof");
        proof[5] ^= 1;
        assert!(!windows_peer_is_admitted(
            &secret,
            &greeting,
            &proof,
            Some(1)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn windows_native_live_pipe_handshake_admits_valid_hmac_and_does_not_cover_remote_client_rejection()
     {
        let (socket, _namespace) = socket_path("handshake");
        let server = CallosumSocketServer::bind(&socket)
            .await
            .expect("bind named-pipe listener");
        let stream = connect_authenticated(&socket).await;
        wait_for_clients(&server, 1).await;
        drop(stream);
        server.stop().await;
        remove_socket_parent(&socket);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn windows_native_one_shot_round_trip_does_not_cover_listener_handle_noninheritance() {
        let (socket, _namespace) = socket_path("one-shot");
        let server = CallosumSocketServer::bind(&socket)
            .await
            .expect("bind named-pipe listener");
        let mut observer = connect_authenticated(&socket).await;
        wait_for_clients(&server, 1).await;
        let sender = CallosumOneShotSender::new(&socket, Duration::from_secs(2));
        tokio::task::spawn_blocking(move || {
            sender.send_line("{\"tract\":\"windows\",\"event\":\"one-shot\"}\n")
        })
        .await
        .expect("join one-shot sender")
        .expect("send one-shot line");
        let mut line = [0_u8; 256];
        let received = timeout(Duration::from_secs(2), observer.read(&mut line))
            .await
            .expect("read one-shot broadcast")
            .expect("one-shot broadcast read succeeds");
        assert!(
            std::str::from_utf8(&line[..received])
                .expect("broadcast is UTF-8")
                .contains("\"event\":\"one-shot\"")
        );
        drop(observer);
        server.stop().await;
        remove_socket_parent(&socket);
    }
}

#[cfg(all(test, unix))]
mod unix_hardening_tests {
    use super::*;
    use tokio::io::AsyncReadExt as _;

    #[tokio::test(flavor = "current_thread")]
    async fn admit_unix_peer_rejects_unauthenticated_peer_with_eof_and_metric() {
        let (inner, _rx) = new_server_inner(
            PathBuf::from("/nonexistent/callosum.sock"),
            #[cfg(any(target_os = "linux", target_os = "android"))]
            None,
            None,
            None,
        );
        let server = CallosumSocketServer { inner };
        let (mut client, accepted) = UnixStream::pair().expect("socket pair");
        assert_eq!(server.unauthenticated_connection_drops(), 0);
        admit_unix_peer(&server.inner, accepted, Some(4242), false);
        assert_eq!(server.unauthenticated_connection_drops(), 1);
        assert!(lock(&server.inner.registry).clients.is_empty());
        let mut buf = [0_u8; 8];
        assert_eq!(client.read(&mut buf).await.unwrap(), 0);
        server.stop().await;
    }

    #[tokio::test(flavor = "current_thread")]
    async fn bind_legacy_unix_staged_rejects_non_sockets_broken_symlinks_and_overlong_paths() {
        let dir = tempfile::tempdir().unwrap();
        let regular = dir.path().join("callosum.sock");
        fs::write(&regular, b"keep").unwrap();
        let err = bind_legacy_unix_staged(&regular).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&regular).unwrap(), b"keep");
        fs::remove_file(&regular).unwrap();

        let broken = dir.path().join("callosum.sock");
        std::os::unix::fs::symlink(dir.path().join("missing"), &broken).unwrap();
        let err = bind_legacy_unix_staged(&broken).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert!(
            fs::symlink_metadata(&broken)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fs::remove_file(&broken).unwrap();

        // Short custom filename whose parent pushes `/.c<8hex>/s` (13 bytes) to >= sun_path limit.
        let limit = if cfg!(any(target_os = "macos", target_os = "ios")) {
            104
        } else {
            108
        };
        let parent_len = limit - 13;
        let fake_parent = PathBuf::from(format!("/{}", "x".repeat(parent_len - 1)));
        let short_name = fake_parent.join("s.sock");
        assert!(short_name.as_os_str().len() < limit);
        let err = bind_legacy_unix_staged(&short_name).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(target_os = "linux")]
mod unix_umask_full_tests {
    use super::*;
    use std::os::unix::fs::MetadataExt as _;

    #[test]
    fn legacy_bind_sets_0600_under_umask_000_cleans_staging_and_guards_successor_drop() {
        if let Some(target) = std::env::var_os("SOLSTONE_TEST_CALLOSUM_UMASK_DIR") {
            nix::sys::stat::umask(nix::sys::stat::Mode::empty());
            let dir = PathBuf::from(target);
            let sock = dir.join("callosum.sock");
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                let first = CallosumSocketServer::bind(&sock).await.expect("first bind");
                let first_meta = fs::symlink_metadata(&sock).unwrap();
                assert_eq!(first_meta.mode() & 0o777, 0o600);
                let leftovers = fs::read_dir(&dir)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|e| e.file_name().to_string_lossy().starts_with(".c"))
                    .count();
                assert_eq!(leftovers, 0);

                let second = CallosumSocketServer::bind(&sock)
                    .await
                    .expect("replace bind");
                let second_meta = fs::symlink_metadata(&sock).unwrap();
                assert_eq!(second_meta.mode() & 0o777, 0o600);
                assert_ne!(
                    (first_meta.dev(), first_meta.ino()),
                    (second_meta.dev(), second_meta.ino())
                );
                first.stop().await;
                let still = fs::symlink_metadata(&sock).expect("successor preserved");
                assert_eq!(
                    (still.dev(), still.ino()),
                    (second_meta.dev(), second_meta.ino())
                );
                second.stop().await;
                assert!(!sock.exists());
            });
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("wire::server::unix_umask_full_tests::legacy_bind_sets_0600_under_umask_000_cleans_staging_and_guards_successor_drop")
            .arg("--nocapture")
            .env_remove("SOLSTONE_JOURNAL_SOCKET")
            .env("SOLSTONE_TEST_CALLOSUM_UMASK_DIR", dir.path())
            .status()
            .expect("spawn umask 000 child");
        assert!(status.success(), "child failed: {status}");
    }
}
