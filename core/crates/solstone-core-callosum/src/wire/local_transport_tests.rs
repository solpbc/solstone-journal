// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]
#![cfg(all(test, feature = "full-tests"))]

use super::*;
use crate::{CallosumOneShotSender, CallosumSocketConnection, UnixEndpoint};
use serde_json::{Map, json};
use solstone_core_journal_io::JournalRoot;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{Duration, sleep};

struct Fixture {
    directory: tempfile::TempDir,
    root: Arc<JournalRoot>,
    path: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = Arc::new(JournalRoot::open(directory.path()).unwrap());
        let path = root.canonical_path().join("health/callosum.sock");
        Self {
            directory,
            root,
            path,
        }
    }

    async fn server(&self, hooks: Arc<ServerTestHooks>) -> CallosumSocketServer {
        CallosumSocketServer::bind_local_with_test_hooks(Arc::clone(&self.root), hooks)
            .await
            .unwrap()
    }
}

fn envelope(event: &str) -> CallosumEnvelope {
    serde_json::from_value(json!({"tract":"control","event":event,"ref":"original-ref"})).unwrap()
}

async fn clients(server: &CallosumSocketServer, expected: usize) {
    timeout(Duration::from_secs(2), async {
        while server.client_count() != expected {
            sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap();
}

async fn confirmed(sender: CallosumOneShotSender, event: &'static str) {
    let line = format!("{}\n", serde_json::to_string(&envelope(event)).unwrap());
    tokio::task::spawn_blocking(move || sender.send_line_confirmed(&line))
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn local_transport_preserves_real_echo_reference_and_successor_custody() {
    let fixture = Fixture::new();
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    let server = CallosumSocketServer::bind_journal(Arc::clone(&fixture.root))
        .await
        .unwrap();
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    let server = fixture.server(Arc::new(ServerTestHooks::default())).await;
    assert!(!fixture.path.exists());
    assert_eq!(
        crate::local_unix_listener_status(&fixture.path).unwrap(),
        Some(true)
    );
    assert!(
        CallosumSocketServer::bind_local_with_test_hooks(
            Arc::clone(&fixture.root),
            Arc::new(ServerTestHooks::default())
        )
        .await
        .is_err()
    );
    let sender = CallosumOneShotSender::new(&fixture.path, Duration::from_secs(1));
    let mut subscriber = CallosumSocketConnection::new(&fixture.path, Map::new());
    subscriber.start();
    clients(&server, 1).await;
    confirmed(sender.clone(), "published").await;
    let received = timeout(Duration::from_secs(1), subscriber.next_message())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(received.event, "published");
    assert_eq!(received.extra["ref"], "original-ref");
    assert!(received.ts.is_some());
    subscriber.stop().await;
    server.stop().await;
    let successor = fixture.server(Arc::new(ServerTestHooks::default())).await;
    server.stop().await;
    drop(server);
    confirmed(sender, "successor").await;
    successor.stop().await;
    assert!(!fixture.path.exists());
}

#[tokio::test(flavor = "current_thread")]
async fn a_message_sent_just_before_hanging_up_reaches_subscribers() {
    use std::io::Write;

    let fixture = Fixture::new();
    let server = fixture.server(Arc::new(ServerTestHooks::default())).await;
    let mut subscriber = CallosumSocketConnection::new(&fixture.path, Map::new());
    subscriber.start();
    clients(&server, 1).await;
    const PEERS: usize = 20;
    for peer in 0..PEERS {
        let mut stream = UnixEndpoint::new(&fixture.path)
            .connect_local()
            .unwrap()
            .unwrap();
        clients(&server, 2).await;
        let line = serde_json::to_string(&envelope(&format!("departing-{peer}"))).unwrap();
        // Send, hang up and have a broadcast queued for the departed peer, all
        // before the server runs again, so its write to the peer can fail
        // before the peer's message is read.
        stream.write_all(format!("{line}\n").as_bytes()).unwrap();
        drop(stream);
        assert!(server.broadcast(envelope("crossing")));
        clients(&server, 1).await;
    }
    let mut delivered = std::collections::BTreeSet::new();
    timeout(Duration::from_secs(5), async {
        while delivered.len() < PEERS {
            let message = subscriber.next_message().await.unwrap();
            if let Some(peer) = message.event.strip_prefix("departing-") {
                delivered.insert(peer.to_owned());
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("delivered only {} of {PEERS}", delivered.len()));
    subscriber.stop().await;
    server.stop().await;
}

#[tokio::test(flavor = "current_thread")]
async fn local_transport_joins_held_write_after_cancelled_stop_waiter() {
    let fixture = Fixture::new();
    let hooks = Arc::new(ServerTestHooks::default());
    let server = fixture.server(Arc::clone(&hooks)).await;
    let stream = UnixEndpoint::new(&fixture.path)
        .connect_local()
        .unwrap()
        .unwrap();
    clients(&server, 1).await;
    hooks.block_client(1);
    let started = hooks.wait_for_write();
    tokio::pin!(started);
    assert!(server.broadcast(envelope("held")));
    timeout(Duration::from_secs(1), &mut started).await.unwrap();
    assert!(
        timeout(Duration::from_millis(10), server.stop())
            .await
            .is_err()
    );
    assert_eq!(hooks.active_blocked_writes(), 1);
    server.stop().await;
    assert_eq!(hooks.active_blocked_writes(), 0);
    drop(stream);
}

async fn named_listener(path: &Path) -> UnixListener {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let listener = UnixListener::bind(path).unwrap();
    // Prove the planted fallback is reachable, then consume only this control.
    let control = UnixStream::connect(path).await.unwrap();
    let accepted = listener.accept().await.unwrap().0;
    drop((control, accepted));
    listener
}

async fn refuses_fallback(
    endpoint: &UnixEndpoint,
    sender: &CallosumOneShotSender,
    listener: &UnixListener,
) {
    assert!(endpoint.connect_local().is_err());
    assert!(
        sender
            .send_line("{\"tract\":\"control\",\"event\":\"refused\"}\n")
            .is_err()
    );
    let mut async_client = CallosumSocketConnection::new(endpoint.path(), Map::new());
    // Starting the task while the selected registration still exists captures
    // that exact address even if the owner disappears during retry.
    async_client.start();
    assert!(
        timeout(Duration::from_millis(40), listener.accept())
            .await
            .is_err()
    );
    async_client.stop().await;
}

#[tokio::test(flavor = "current_thread")]
async fn local_transport_full_closed_and_stopped_refuse_working_named_fallback() {
    for refusal in ["full", "closed", "stopped"] {
        let fixture = Fixture::new();
        let hooks = Arc::new(ServerTestHooks::default());
        hooks.hold_local_accept();
        let server = fixture.server(hooks).await;
        let endpoint = UnixEndpoint::new(&fixture.path);
        let sender = CallosumOneShotSender::new(&fixture.path, Duration::from_millis(50));
        let mut queued = Vec::new();
        match refusal {
            "full" => {
                for _ in 0..SERVER_CLIENT_OUTBOUND_CAPACITY {
                    let mut stream = endpoint.connect_local().unwrap().unwrap();
                    stream.set_nonblocking(true).unwrap();
                    let mut byte = [0];
                    assert_eq!(
                        std::io::Read::read(&mut stream, &mut byte)
                            .unwrap_err()
                            .kind(),
                        std::io::ErrorKind::WouldBlock
                    );
                    queued.push(stream);
                }
            }
            "closed" => {
                let accept = lock(&server.inner.tasks).pop().unwrap();
                accept.abort();
                assert!(accept.await.unwrap_err().is_cancelled());
            }
            "stopped" => server.inner.stopped.store(true, Ordering::Release),
            _ => unreachable!(),
        }
        let listener = named_listener(&fixture.path).await;
        refuses_fallback(&endpoint, &sender, &listener).await;
        // Force Stop to perform its real join even for the stopped control.
        server.stop().await;
        for mut stream in queued {
            let mut byte = [0];
            assert_eq!(std::io::Read::read(&mut stream, &mut byte).unwrap(), 0);
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn local_transport_original_root_refuses_registration_connection_and_dispatch() {
    let fixture = Fixture::new();
    let server = fixture.server(Arc::new(ServerTestHooks::default())).await;
    let endpoint = UnixEndpoint::new(&fixture.path);
    let sender = CallosumOneShotSender::new(&fixture.path, Duration::from_millis(50));
    let stream = endpoint.connect_local().unwrap().unwrap();
    stream.set_nonblocking(true).unwrap();
    let mut stream = UnixStream::from_std(stream).unwrap();
    clients(&server, 1).await;
    let original = fixture.directory.path().with_extension("original");
    fs::rename(fixture.directory.path(), &original).unwrap();
    fs::create_dir(fixture.directory.path()).unwrap();
    assert!(
        CallosumSocketServer::bind_local_with_test_hooks(
            Arc::clone(&fixture.root),
            Arc::new(ServerTestHooks::default())
        )
        .await
        .is_err()
    );
    assert!(
        fs::read_dir(fixture.directory.path())
            .unwrap()
            .next()
            .is_none()
    );
    let listener = named_listener(&fixture.path).await;
    refuses_fallback(&endpoint, &sender, &listener).await;
    stream
        .write_all(b"{\"tract\":\"control\",\"event\":\"late\"}\n")
        .await
        .unwrap();
    let mut byte = [0];
    assert_eq!(
        timeout(Duration::from_secs(1), stream.read(&mut byte))
            .await
            .unwrap()
            .unwrap(),
        0
    );
    assert!(!server.broadcast(envelope("late")));
    server.stop().await;
    assert!(
        fixture.path.exists(),
        "old owner must not unlink the replacement listener"
    );
    fs::remove_dir_all(original).unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn selected_local_address_stays_local_after_drop_while_desktop_named_still_works() {
    let fixture = Fixture::new();
    let server = fixture.server(Arc::new(ServerTestHooks::default())).await;
    let endpoint = UnixEndpoint::new(&fixture.path);
    let sender = CallosumOneShotSender::new(&fixture.path, Duration::from_millis(50));
    let mut async_client = CallosumSocketConnection::new(&fixture.path, Map::new());
    drop(server);
    let listener = named_listener(&fixture.path).await;
    async_client.start();
    assert!(endpoint.connect_local().is_err());
    assert!(
        sender
            .send_line("{\"tract\":\"control\",\"event\":\"refused\"}\n")
            .is_err()
    );
    assert!(
        timeout(Duration::from_millis(40), listener.accept())
            .await
            .is_err()
    );
    async_client.stop().await;
    drop(listener);
    fs::remove_file(&fixture.path).unwrap();
    let desktop = CallosumSocketServer::bind(&fixture.path).await.unwrap();
    confirmed(
        CallosumOneShotSender::new(&fixture.path, Duration::from_secs(1)),
        "desktop",
    )
    .await;
    desktop.stop().await;
}

// Linux and macOS hand the local-inference credential to a client running as
// this account over the ordinary journal socket while serving envelopes, and
// drop peer admission state on disconnect and eviction.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[tokio::test(flavor = "current_thread")]
async fn unix_private_snapshot_reaches_this_account_async_sync_and_cleans_up() {
    use crate::{
        LocalInferenceReadError, LocalInferenceSnapshot, LocalInferenceSnapshotOffer,
        local_inference_refresh, request_local_inference_snapshot,
        request_local_inference_snapshot_sync,
    };

    let directory = tempfile::tempdir_in("/var/tmp").unwrap();
    let socket = directory.path().join("health/callosum.sock");
    let server = CallosumSocketServer::bind(&socket).await.unwrap();
    let deadline = || std::time::Instant::now() + Duration::from_secs(2);
    assert_eq!(
        request_local_inference_snapshot(&socket, deadline())
            .await
            .unwrap_err(),
        LocalInferenceReadError::Unavailable
    );

    server.set_local_inference_snapshot_source(|| {
        LocalInferenceSnapshotOffer::Ready(
            LocalInferenceSnapshot::try_new(3, 8181, b"unix-private-token").unwrap(),
        )
    });
    let snapshot = request_local_inference_snapshot(&socket, deadline())
        .await
        .unwrap();
    assert_eq!(
        (snapshot.generation(), snapshot.port(), snapshot.token()),
        (3, 8181, &b"unix-private-token"[..])
    );

    let sync_socket = socket.clone();
    let synced = tokio::task::spawn_blocking(move || {
        std::thread::spawn(move || request_local_inference_snapshot_sync(&sync_socket, deadline()))
            .join()
            .unwrap()
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(synced.token(), b"unix-private-token");

    // local_inference_refresh works both inside an entered runtime (via a plain
    // scoped thread) and directly from a thread with no entered runtime.
    let journal_path = directory.path().to_path_buf();
    let mut plain_refresh = local_inference_refresh(&journal_path).expect("desktop refresh");
    let plain_result = tokio::task::spawn_blocking(move || {
        std::thread::spawn(move || plain_refresh(deadline()))
            .join()
            .unwrap()
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(plain_result, (3, 8181, "unix-private-token".to_owned()));

    let entered_journal = directory.path().to_path_buf();
    let entered_result = tokio::task::spawn_blocking(move || {
        let mut refresh = local_inference_refresh(&entered_journal).expect("desktop refresh");
        refresh(deadline())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(entered_result, (3, 8181, "unix-private-token".to_owned()));

    // Transient client ids are removed from private_peers on disconnect.
    timeout(Duration::from_secs(2), async {
        while !lock(&server.inner.private_peers).is_empty() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("private_peers cleared after disconnect");

    // Eviction also removes the client id from private_peers.
    let held = UnixStream::connect(&socket).await.unwrap();
    timeout(Duration::from_secs(2), async {
        while lock(&server.inner.private_peers).len() != 1 {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("connected peer admitted");
    let client_id = *lock(&server.inner.private_peers).iter().next().unwrap();
    evict_client(&server.inner, client_id, ClientStall::QueueFull);
    assert!(lock(&server.inner.private_peers).is_empty());
    drop(held);

    assert_eq!(server.unauthenticated_connection_drops(), 0);
    server.stop().await;
}
