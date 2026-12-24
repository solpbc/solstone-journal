// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
#[cfg(not(windows))]
use std::task::{Context, Poll};
#[cfg(not(windows))]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    Json, Router,
    extract::{Request, State},
    middleware::Next,
    response::Response,
    routing::get,
};
use serde::Serialize;
use solstone_core_local_endpoint::RuntimeRecord;
#[cfg(not(windows))]
use solstone_core_local_endpoint::SocketLease;
#[cfg(not(windows))]
use tokio::net::{UnixStream, unix::SocketAddr};

#[derive(Clone, Default)]
pub(crate) struct TcpPrograms(Arc<Mutex<BTreeMap<String, Program>>>);
#[derive(Clone, Serialize)]
struct Program {
    program: String,
    count: u64,
    last_seen: u64,
}

impl TcpPrograms {
    fn observe(&self, headers: &axum::http::HeaderMap, now: u64) {
        if headers
            .keys()
            .any(|name| name.as_str().starts_with("sec-fetch-"))
        {
            return;
        }
        let product = headers
            .get("user-agent")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split_whitespace().next())
            .unwrap_or("unknown");
        let product = product.to_owned();
        let mut programs = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let row = programs.entry(product.clone()).or_insert(Program {
            program: product,
            count: 0,
            last_seen: 0,
        });
        row.count += 1;
        row.last_seen = now;
    }
}

pub(crate) async fn count_tcp(
    State(programs): State<TcpPrograms>,
    request: Request,
    next: Next,
) -> Response {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    programs.observe(request.headers(), now);
    next.run(request).await
}

pub(crate) fn routes(programs: TcpPrograms, record: Arc<Mutex<RuntimeRecord>>) -> Router {
    Router::new()
        .route(
            "/app/health/api/local-programs",
            get(move || {
                let programs = programs.clone();
                async move {
                    let items = programs
                        .0
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .values()
                        .cloned()
                        .collect::<Vec<_>>();
                    (
                        [(axum::http::header::CACHE_CONTROL, "no-store")],
                        Json(serde_json::json!({"total": items.len(), "items": items})),
                    )
                }
            }),
        )
        .route(
            solstone_core_local_endpoint::RUNTIME_ROUTE,
            get(move || {
                let record = record.clone();
                async move { Json(record.lock().unwrap_or_else(|e| e.into_inner()).clone()) }
            }),
        )
}

pub(crate) fn runtime_record(journal: &Path, port: u16, socket: Option<&Path>) -> RuntimeRecord {
    use solstone_core_system::process::{
        InspectResult, ProcessInstanceSource, SystemProcessInstanceSource,
    };
    let birth = match SystemProcessInstanceSource.inspect(std::process::id()) {
        InspectResult::Present { instance, .. } => {
            serde_json::to_value(instance.birth).unwrap_or_default()
        }
        _ => serde_json::Value::Null,
    };
    RuntimeRecord {
        generation: std::env::var(solstone_core_local_endpoint::GENERATION_ENV)
            .unwrap_or_else(|_| solstone_core_local_endpoint::fresh_generation()),
        pid: std::process::id(),
        process_start_time: birth,
        journal_root: std::fs::canonicalize(journal).unwrap_or_else(|_| journal.to_owned()),
        tcp_port: port,
        socket_path: socket.unwrap_or_else(|| Path::new("")).to_owned(),
    }
}

pub(crate) struct OwnerSocket {
    #[cfg(not(windows))]
    pub lease: SocketLease,
    pub task: tokio::task::JoinHandle<()>,
}
impl OwnerSocket {
    pub fn shutdown(&self) {
        self.task.abort();
        #[cfg(not(windows))]
        self.lease.cleanup();
    }
}
impl Drop for OwnerSocket {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The owner's pipe admits only the local account. Pairing also requires
/// a positive check of the connected process's token.
#[cfg(windows)]
pub(crate) fn start(
    journal: &Path,
    _record: &RuntimeRecord,
    router: Router,
    #[cfg(any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")))]
    invitations: Router,
) -> Option<OwnerSocket> {
    let result = solstone_core_local_endpoint::socket_for_journal(journal).and_then(|name| {
        name.map(|name| {
            start_pipe(
                &name,
                router,
                #[cfg(any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")))]
                invitations,
            )
        })
        .transpose()
    });
    match result {
        Ok(socket) => socket,
        Err(error) => {
            log::warn!("journal pipe unavailable; keeping TCP access: {error}");
            None
        }
    }
}

#[cfg(windows)]
pub(crate) fn start_pipe(
    name: &Path,
    router: Router,
    #[cfg(any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")))]
    invitations: Router,
) -> std::io::Result<OwnerSocket> {
    use solstone_core_convey_http::{
        identity::AccessBasis,
        serve::{serve_connection, tcp_builder},
    };
    let mut listener = solstone_core_local_endpoint::PipeListener::bind(name)?;
    #[cfg(any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")))]
    let with_pairing = router.clone().merge(invitations);
    let task = tokio::spawn(async move {
        loop {
            let stream = match listener.accept().await {
                Ok(stream) => stream,
                Err(error) => {
                    log::warn!("journal pipe accept failed: {error}");
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    continue;
                }
            };
            #[cfg(any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")))]
            let router = if solstone_core_local_endpoint::pipe_client_is_owner(&stream) {
                &with_pairing
            } else {
                &router
            };
            let router = router.clone();
            tokio::spawn(async move {
                if let Err(error) =
                    serve_connection(stream, router, AccessBasis::Localhost, &tcp_builder()).await
                {
                    log::debug!("journal pipe connection failed: {error}");
                }
            });
        }
    });
    Ok(OwnerSocket { task })
}

/// The wait after a first failed accept. It doubles from here.
#[cfg(not(windows))]
const ACCEPT_RETRY_MIN: Duration = Duration::from_millis(100);
/// The longest wait before accepting is tried again.
#[cfg(not(windows))]
const ACCEPT_RETRY_MAX: Duration = Duration::from_secs(1);

/// Serves the owner's connections for as long as the lease holds the socket.
/// A failed accept waits and is tried again: commands go on finding this
/// socket, so ending here would leave them one that nobody answers.
#[cfg(not(windows))]
async fn serve_socket<A>(mut accept: A, owner: u32, router: Router)
where
    A: FnMut(&mut Context<'_>) -> Poll<std::io::Result<(UnixStream, SocketAddr)>>,
{
    use solstone_core_convey_http::{
        identity::AccessBasis,
        serve::{serve_connection, tcp_builder},
    };
    let mut wait = ACCEPT_RETRY_MIN;
    loop {
        let stream = match std::future::poll_fn(&mut accept).await {
            Ok((stream, _)) => stream,
            Err(error) => {
                // Said once for a run of failures, not once a try.
                if wait == ACCEPT_RETRY_MIN {
                    log::warn!("journal socket accept failed; trying again: {error}");
                }
                tokio::time::sleep(wait).await;
                wait = (wait * 2).min(ACCEPT_RETRY_MAX);
                continue;
            }
        };
        wait = ACCEPT_RETRY_MIN;
        if !stream.peer_cred().is_ok_and(|peer| peer.uid() == owner) {
            continue;
        }
        let router = router.clone();
        tokio::spawn(async move {
            if let Err(error) =
                serve_connection(stream, router, AccessBasis::Localhost, &tcp_builder()).await
            {
                log::debug!("journal socket connection failed: {error}");
            }
        });
    }
}

#[cfg(not(windows))]
pub(crate) fn start(journal: &Path, record: &RuntimeRecord, router: Router) -> Option<OwnerSocket> {
    let result = (|| -> std::io::Result<Option<OwnerSocket>> {
        let Some(path) = solstone_core_local_endpoint::socket_for_journal(journal)? else {
            return Ok(None);
        };
        let lease = SocketLease::bind(&path)?;
        let listener = tokio::net::UnixListener::from_std(lease.listener.try_clone()?)?;
        lease.publish(record)?;
        let task = tokio::spawn(serve_socket(
            move |cx| listener.poll_accept(cx),
            solstone_core_local_endpoint::owner_uid(),
            router,
        ));
        Ok(Some(OwnerSocket { lease, task }))
    })();
    match result {
        Ok(socket) => socket,
        Err(error) => {
            log::warn!("journal socket unavailable; keeping TCP access: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_fetches_are_excluded_and_programs_share_the_product_token() {
        let programs = TcpPrograms::default();
        let mut headers = axum::http::HeaderMap::new();
        headers.insert("user-agent", "a-client/1.2 details".parse().unwrap());
        programs.observe(&headers, 1);
        headers.insert("user-agent", "a-client/1.2 other".parse().unwrap());
        programs.observe(&headers, 2);
        headers.insert("sec-fetch-mode", "cors".parse().unwrap());
        programs.observe(&headers, 3);
        let rows = programs.0.lock().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows["a-client/1.2"].count, 2);
        assert_eq!(rows["a-client/1.2"].last_seen, 2);
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(not(windows))]
mod socket_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use solstone_core_local_endpoint::{owner_uid, record_path};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    fn out_of_descriptors() -> std::io::Error {
        std::io::Error::from_raw_os_error(nix::libc::EMFILE)
    }

    /// The owner's socket as `start` makes it, whose first `failures` accepts
    /// fail, with the number of accepts tried.
    fn socket(
        place: &tempfile::TempDir,
        failures: usize,
        owner: u32,
    ) -> (PathBuf, OwnerSocket, Arc<AtomicUsize>) {
        std::fs::set_permissions(place.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let path = place.path().join("s");
        let lease = SocketLease::bind(&path).unwrap();
        let listener =
            tokio::net::UnixListener::from_std(lease.listener.try_clone().unwrap()).unwrap();
        lease
            .publish(&runtime_record(place.path(), 1, Some(&path)))
            .unwrap();
        let failed = Arc::new(AtomicUsize::new(0));
        let count = failed.clone();
        let task = tokio::spawn(serve_socket(
            move |cx| {
                if count.load(Ordering::SeqCst) < failures {
                    count.fetch_add(1, Ordering::SeqCst);
                    return Poll::Ready(Err(out_of_descriptors()));
                }
                listener.poll_accept(cx)
            },
            owner,
            Router::new().route("/ping", get(|| async { "pong" })),
        ));
        (path, OwnerSocket { lease, task }, failed)
    }

    /// Everything the socket says to one command.
    async fn command(path: &Path) -> String {
        let mut stream = UnixStream::connect(path).await.unwrap();
        // A refused peer can be closed before this is written.
        let _ = stream
            .write_all(b"GET /ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await;
        let mut said = Vec::new();
        let _ = stream.read_to_end(&mut said).await;
        String::from_utf8(said).unwrap()
    }

    #[tokio::test]
    async fn a_command_is_answered_after_accepting_has_failed() {
        let place = tempfile::tempdir().unwrap();
        let (path, socket, failed) = socket(&place, 3, owner_uid());
        for _ in 0..2 {
            let said = tokio::time::timeout(Duration::from_secs(30), command(&path))
                .await
                .expect("the socket answers");
            assert!(said.starts_with("HTTP/1.1 200"), "{said}");
            assert!(said.ends_with("pong"), "{said}");
        }
        assert_eq!(failed.load(Ordering::SeqCst), 3);
        assert!(!socket.task.is_finished());
    }

    #[tokio::test(start_paused = true)]
    async fn accepting_that_never_works_again_is_tried_once_a_second() {
        let place = tempfile::tempdir().unwrap();
        let (_, socket, failed) = socket(&place, usize::MAX, owner_uid());
        // 0, 100, 300, 700 and 1500 ms, and then every second.
        tokio::time::sleep(Duration::from_millis(1_550)).await;
        assert_eq!(failed.load(Ordering::SeqCst), 5);
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(failed.load(Ordering::SeqCst), 65);
        assert!(!socket.task.is_finished());
    }

    #[tokio::test(start_paused = true)]
    async fn the_wait_starts_over_once_accepting_has_worked() {
        let place = tempfile::tempdir().unwrap();
        let path = place.path().join("s");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let _command = std::os::unix::net::UnixStream::connect(&path).unwrap();
        // Fails three times, takes the connection, and fails from then on.
        let failed = Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = failed.clone();
        let mut taken = false;
        let task = tokio::spawn(serve_socket(
            move |cx| {
                let mut seen = seen.lock().unwrap();
                if seen.len() == 3 && !taken {
                    let accepted = listener.poll_accept(cx);
                    taken = accepted.is_ready();
                    return accepted;
                }
                seen.push(tokio::time::Instant::now());
                Poll::Ready(Err(out_of_descriptors()))
            },
            owner_uid(),
            Router::new(),
        ));
        while failed.lock().unwrap().len() < 6 {
            assert!(!task.is_finished(), "it goes on accepting");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        task.abort();
        let failed = failed.lock().unwrap();
        let waits = [(0, 100), (1, 200), (3, 100), (4, 200)];
        for (nth, wait) in waits {
            let waited = failed[nth + 1] - failed[nth];
            assert_eq!(waited, Duration::from_millis(wait), "after failure {nth}");
        }
    }

    #[tokio::test]
    async fn another_accounts_connection_is_still_closed_unanswered_after_a_failure() {
        let place = tempfile::tempdir().unwrap();
        let (path, socket, failed) = socket(&place, 1, owner_uid().wrapping_add(1));
        for _ in 0..2 {
            let said = tokio::time::timeout(Duration::from_secs(30), command(&path))
                .await
                .expect("the connection is closed");
            assert_eq!(said, "");
        }
        assert_eq!(failed.load(Ordering::SeqCst), 1);
        assert!(!socket.task.is_finished());
    }

    #[tokio::test(start_paused = true)]
    async fn shutdown_ends_a_socket_that_is_waiting_to_accept_again() {
        let place = tempfile::tempdir().unwrap();
        let (path, mut socket, failed) = socket(&place, usize::MAX, owner_uid());
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(path.exists() && record_path(&path).exists());
        socket.shutdown();
        let ended = (&mut socket.task).await;
        assert!(ended.is_err_and(|error| error.is_cancelled()));
        let tried = failed.load(Ordering::SeqCst);
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(failed.load(Ordering::SeqCst), tried);
        assert!(!path.exists() && !record_path(&path).exists());
    }
}
