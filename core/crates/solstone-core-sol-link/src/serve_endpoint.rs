// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The private endpoint `link serve` binds for this account: a Unix socket in
//! the account's `0700` runtime directory, or a named pipe with an owner-only
//! DACL. Each accepted peer is checked against this account before a byte is
//! read, then handed to the bridge's ordinary HTTP path.

use std::io;
use std::path::{Path, PathBuf};

use spl_transport::journal_bridge::AuthenticatedConnections;

/// The endpoint name for one pairing: stable per bundle directory, so status
/// and `link open` find it, and distinct per pairing, so two links can serve
/// at once.
pub(crate) fn endpoint_for_bundle(bundle_dir: &Path) -> io::Result<PathBuf> {
    let canonical = std::fs::canonicalize(bundle_dir)?;
    let digest = <sha2::Sha256 as sha2::Digest>::digest(canonical.to_string_lossy().as_bytes());
    let tag = digest[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    platform::endpoint_named(&tag)
}

/// A bound endpoint that is not yet accepting.
pub(crate) struct BoundEndpoint {
    path: PathBuf,
    listener: platform::Listener,
}

/// An endpoint accepting connections. [`RunningEndpoint::stop`] stops it
/// before the bridge shuts down.
pub(crate) struct RunningEndpoint {
    path: PathBuf,
    task: tokio::task::JoinHandle<()>,
    _lease: platform::Lease,
}

impl BoundEndpoint {
    /// Claim `path`. Fails when the path is unusable or another listener holds
    /// it, such as a second `link serve` for the same pairing. Call inside the
    /// serve runtime.
    pub(crate) fn bind(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_owned(),
            listener: platform::bind(path)?,
        })
    }

    /// Start accepting, admitting only peers that run as this account.
    pub(crate) fn serve(
        self,
        runtime: &tokio::runtime::Handle,
        connections: AuthenticatedConnections,
    ) -> io::Result<RunningEndpoint> {
        self.serve_with(runtime, connections, platform::PEER_IS_OWNER)
    }

    pub(crate) fn serve_with(
        self,
        runtime: &tokio::runtime::Handle,
        connections: AuthenticatedConnections,
        admit: platform::PeerCheck,
    ) -> io::Result<RunningEndpoint> {
        let _entered = runtime.enter();
        let (accepting, lease) = platform::start(self.listener)?;
        let task = runtime.spawn(platform::accept_loop(accepting, connections, admit));
        Ok(RunningEndpoint {
            path: self.path,
            task,
            _lease: lease,
        })
    }
}

impl RunningEndpoint {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Stop accepting and give up the name.
    pub(crate) fn stop(self) {
        self.task.abort();
    }
}

impl Drop for RunningEndpoint {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[cfg(any(all(test, feature = "full-tests"), feature = "access-test-hooks"))]
static TEST_DIRECTORY: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Put Unix endpoints for this process under `directory` instead of the
/// account's runtime directory, so tests leave nothing behind there.
#[cfg(any(all(test, feature = "full-tests"), feature = "access-test-hooks"))]
pub fn set_test_directory(directory: &Path) {
    *TEST_DIRECTORY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(directory.to_owned());
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(all(test, feature = "full-tests"), feature = "access-test-hooks")
))]
fn test_directory() -> Option<PathBuf> {
    TEST_DIRECTORY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    not(any(all(test, feature = "full-tests"), feature = "access-test-hooks"))
))]
fn test_directory() -> Option<PathBuf> {
    None
}

/// Wait briefly after a failed accept, so a persistent failure such as running
/// out of descriptors cannot spin.
const ACCEPT_RETRY: std::time::Duration = std::time::Duration::from_millis(50);

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod platform {
    use std::io;
    use std::os::fd::{AsFd, BorrowedFd};
    use std::path::{Path, PathBuf};

    use solstone_core_local_endpoint::SocketLease;
    use spl_transport::journal_bridge::AuthenticatedConnections;

    pub(crate) type Listener = SocketLease;
    pub(crate) type Lease = SocketLease;
    pub(crate) type PeerCheck = fn(BorrowedFd<'_>) -> bool;
    pub(crate) const PEER_IS_OWNER: PeerCheck = solstone_core_local_endpoint::peer_is_owner;

    pub(crate) fn endpoint_named(tag: &str) -> io::Result<PathBuf> {
        let directory = match super::test_directory() {
            Some(directory) => directory,
            None => solstone_core_local_endpoint::runtime_directory()?,
        };
        let path = directory.join(format!("link-{tag}.sock"));
        solstone_core_local_endpoint::validate_socket_path(&path)?;
        Ok(path)
    }

    pub(crate) fn bind(path: &Path) -> io::Result<SocketLease> {
        SocketLease::bind_companion(path)
    }

    pub(crate) fn start(lease: SocketLease) -> io::Result<(tokio::net::UnixListener, SocketLease)> {
        let listener = tokio::net::UnixListener::from_std(lease.listener.try_clone()?)?;
        Ok((listener, lease))
    }

    pub(crate) async fn accept_loop(
        listener: tokio::net::UnixListener,
        connections: AuthenticatedConnections,
        admit: PeerCheck,
    ) {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    // A stranger's stream is closed before a byte is read.
                    if !admit(stream.as_fd()) {
                        continue;
                    }
                    if connections.serve(stream).await.is_err() {
                        return;
                    }
                }
                Err(_) => tokio::time::sleep(super::ACCEPT_RETRY).await,
            }
        }
    }
}

#[cfg(windows)]
pub(crate) mod platform {
    use std::io;
    use std::path::{Path, PathBuf};

    use solstone_core_local_endpoint::PipeListener;
    use spl_transport::journal_bridge::AuthenticatedConnections;
    use tokio::net::windows::named_pipe::NamedPipeServer;

    pub(crate) type Listener = PipeListener;
    /// The pipe name goes away with its last instance; nothing to clean up.
    pub(crate) type Lease = ();
    pub(crate) type PeerCheck = fn(&NamedPipeServer) -> bool;
    pub(crate) const PEER_IS_OWNER: PeerCheck = solstone_core_local_endpoint::pipe_client_is_owner;

    pub(crate) fn endpoint_named(tag: &str) -> io::Result<PathBuf> {
        let sid = solstone_core_local_endpoint::owner_sid()?;
        Ok(PathBuf::from(format!(
            r"\\.\pipe\solstone-link-{sid}-{tag}"
        )))
    }

    pub(crate) fn bind(path: &Path) -> io::Result<PipeListener> {
        PipeListener::bind(path)
    }

    pub(crate) fn start(listener: PipeListener) -> io::Result<(PipeListener, ())> {
        Ok((listener, ()))
    }

    pub(crate) async fn accept_loop(
        mut listener: PipeListener,
        connections: AuthenticatedConnections,
        admit: PeerCheck,
    ) {
        loop {
            match listener.accept().await {
                Ok(pipe) => {
                    // A stranger's pipe is closed before a byte is read.
                    if !admit(&pipe) {
                        continue;
                    }
                    if connections.serve(pipe).await.is_err() {
                        return;
                    }
                }
                Err(_) => tokio::time::sleep(super::ACCEPT_RETRY).await,
            }
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub(crate) mod platform {
    use std::io;
    use std::path::{Path, PathBuf};

    use spl_transport::journal_bridge::AuthenticatedConnections;

    pub(crate) type Listener = std::convert::Infallible;
    pub(crate) type Lease = ();
    pub(crate) type PeerCheck = fn() -> bool;
    pub(crate) const PEER_IS_OWNER: PeerCheck = || false;

    fn unsupported() -> io::Error {
        io::Error::from(io::ErrorKind::Unsupported)
    }

    pub(crate) fn endpoint_named(_tag: &str) -> io::Result<PathBuf> {
        Err(unsupported())
    }

    pub(crate) fn bind(_path: &Path) -> io::Result<Listener> {
        Err(unsupported())
    }

    pub(crate) fn start(listener: Listener) -> io::Result<(Listener, ())> {
        match listener {}
    }

    pub(crate) async fn accept_loop(
        listener: Listener,
        _connections: AuthenticatedConnections,
        _admit: PeerCheck,
    ) {
        match listener {}
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod tests {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use solstone_core_sol_client::seam::LinkServeAccess;
    use spl_transport::TransportError;
    use spl_transport::client::DialedCarrier;
    use spl_transport::journal_bridge::{self, CarrierOpener, JournalBridgeConfig};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;
    use crate::serve::{StatusTracker, SystemStatusClock, bridge_names, bridge_policy_for};

    struct CountingOpener(Arc<AtomicUsize>);

    impl CarrierOpener for CountingOpener {
        fn proxy_headers(
            &self,
            upstream_headers: &[(String, String)],
        ) -> Result<Vec<(String, String)>, TransportError> {
            Ok(upstream_headers.to_vec())
        }

        fn dial_carrier(
            &self,
        ) -> Pin<Box<dyn Future<Output = Result<DialedCarrier, TransportError>> + Send + '_>>
        {
            self.0.fetch_add(1, Ordering::SeqCst);
            Box::pin(async { Err(TransportError::NoEndpoint) })
        }
    }

    // The lease creates the endpoint directory itself, owner-only.
    fn scratch_endpoint(scratch: &tempfile::TempDir) -> PathBuf {
        set_test_directory(&scratch.path().join("run"));
        let bundle = scratch.path().join("bundle");
        std::fs::create_dir_all(&bundle).expect("bundle dir");
        endpoint_for_bundle(&bundle).expect("endpoint name")
    }

    async fn start_private_bridge(dials: Arc<AtomicUsize>) -> journal_bridge::JournalBridgeHandle {
        let tracker = Arc::new(StatusTracker::new(Arc::new(SystemStatusClock)));
        journal_bridge::start(JournalBridgeConfig {
            opener: Arc::new(CountingOpener(dials)),
            bridge_names: bridge_names(),
            endpoint_hosts: Vec::new(),
            policy: bridge_policy_for(0, LinkServeAccess::Private, tracker),
        })
        .await
        .expect("bridge starts")
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    async fn exchange(endpoint: &Path, request: &[u8]) -> Vec<u8> {
        let mut stream = tokio::net::UnixStream::connect(endpoint)
            .await
            .expect("connect");
        let _ = stream.write_all(request).await;
        let mut response = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(10), stream.read_to_end(&mut response))
            .await
            .expect("endpoint answered or closed");
        response
    }

    #[cfg(windows)]
    async fn exchange(endpoint: &Path, request: &[u8]) -> Vec<u8> {
        let mut pipe = tokio::net::windows::named_pipe::ClientOptions::new()
            .open(endpoint)
            .expect("open pipe");
        let _ = pipe.write_all(request).await;
        let mut response = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(10), pipe.read_to_end(&mut response))
            .await
            .expect("endpoint answered or closed");
        response
    }

    const STATUS_REQUEST: &[u8] =
        b"GET /_solstone/link/status HTTP/1.1\r\nConnection: close\r\n\r\n";

    #[test]
    fn a_peer_the_check_refuses_is_closed_before_any_byte_is_read() {
        let scratch = tempfile::tempdir().expect("scratch");
        let endpoint = scratch_endpoint(&scratch);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime");
        let dials = Arc::new(AtomicUsize::new(0));
        let bridge = runtime.block_on(start_private_bridge(dials.clone()));
        let refuse: platform::PeerCheck = |_| false;
        let running = {
            let _entered = runtime.enter();
            BoundEndpoint::bind(&endpoint)
                .expect("bind")
                .serve_with(runtime.handle(), bridge.authenticated_connections(), refuse)
                .expect("serve")
        };

        let response = runtime.block_on(exchange(&endpoint, STATUS_REQUEST));
        assert!(response.is_empty(), "a refused peer got bytes back");
        assert_eq!(dials.load(Ordering::SeqCst), 0);
        let status = bridge.status();
        assert_eq!(status.active_requests, 0);

        running.stop();
        runtime.block_on(bridge.shutdown_and_wait());
    }

    #[test]
    fn the_production_check_admits_this_account_and_answers_status() {
        let scratch = tempfile::tempdir().expect("scratch");
        let endpoint = scratch_endpoint(&scratch);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime");
        let dials = Arc::new(AtomicUsize::new(0));
        let bridge = runtime.block_on(start_private_bridge(dials.clone()));
        let running = {
            let _entered = runtime.enter();
            BoundEndpoint::bind(&endpoint)
                .expect("bind")
                .serve(runtime.handle(), bridge.authenticated_connections())
                .expect("serve")
        };

        let response = runtime.block_on(exchange(&endpoint, STATUS_REQUEST));
        let text = String::from_utf8_lossy(&response);
        assert!(text.starts_with("HTTP/1.1 200"), "{text}");
        assert_eq!(dials.load(Ordering::SeqCst), 0);

        running.stop();
        runtime.block_on(bridge.shutdown_and_wait());
    }

    #[test]
    fn a_held_endpoint_cannot_be_bound_twice() {
        let scratch = tempfile::tempdir().expect("scratch");
        let endpoint = scratch_endpoint(&scratch);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let _entered = runtime.enter();
        let first = BoundEndpoint::bind(&endpoint).expect("first bind");
        assert!(BoundEndpoint::bind(&endpoint).is_err());
        drop(first);
    }

    #[test]
    fn each_pairing_gets_its_own_stable_endpoint() {
        let scratch = tempfile::tempdir().expect("scratch");
        set_test_directory(&scratch.path().join("run"));
        let one = scratch.path().join("one");
        let two = scratch.path().join("two");
        std::fs::create_dir_all(&one).expect("one");
        std::fs::create_dir_all(&two).expect("two");
        let first = endpoint_for_bundle(&one).expect("one");
        assert_eq!(first, endpoint_for_bundle(&one).expect("one again"));
        assert_ne!(first, endpoint_for_bundle(&two).expect("two"));
        #[cfg(windows)]
        assert!(
            first
                .to_string_lossy()
                .starts_with(r"\\.\pipe\solstone-link-S-")
        );
    }
}
