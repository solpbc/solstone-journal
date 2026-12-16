// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-local forwarding for bridge-opened opaque byte streams.
//!
//! Each activation pairs one in-process duplex rendezvous channel with its
//! MCP listener. Its forwarder keeps the connector through every carrier
//! generation.

use std::path::Path;
use std::sync::Arc;

use ring::rand::{SecureRandom as _, SystemRandom};
use tokio::io::{AsyncRead, AsyncWrite, DuplexStream};
use tokio::sync::{Semaphore, mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{Duration, Instant, sleep, timeout, timeout_at};

use crate::{
    McpBridgeCarrierError, McpBridgeSession, McpEndpointOwnerContext, McpEndpointTlsService,
};

const PUBLIC_STREAM_TASK_LIMIT: usize = 255;
const HANDOFF_CHANNEL_CAPACITY: usize = 64;
const _: () = assert!(HANDOFF_CHANNEL_CAPACITY < PUBLIC_STREAM_TASK_LIMIT);
const DUPLEX_BUFFER_BYTES: usize = 64 * 1024;
const LOOPBACK_CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const COPY_BUFFER_BYTES: usize = 16 * 1024;
const CONNECTED_BACKOFF_RESET_AFTER: Duration = Duration::from_secs(60);
pub(crate) const FORWARDER_SHUTDOWN_BOUND: Duration = Duration::from_secs(2);

pub(crate) struct InProcessListener(mpsc::Receiver<DuplexStream>);

impl InProcessListener {
    pub(crate) async fn accept(&mut self) -> Option<DuplexStream> {
        self.0.recv().await
    }
}

#[derive(Clone)]
pub(crate) struct InProcessConnector(mpsc::Sender<DuplexStream>);

impl InProcessConnector {
    pub(crate) async fn connect(&self) -> std::io::Result<DuplexStream> {
        let permit = self.0.reserve().await.map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::ConnectionRefused,
                "in-process MCP listener closed",
            )
        })?;
        let (client_end, server_end) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
        permit.send(server_end);
        Ok(client_end)
    }
}

pub(crate) fn in_process_channel() -> (InProcessListener, InProcessConnector) {
    let (sender, receiver) = mpsc::channel(HANDOFF_CHANNEL_CAPACITY);
    (InProcessListener(receiver), InProcessConnector(sender))
}

/// Wait out one failed reconnect. A refusal the account service explains (a
/// missing subscription, or a request it did not accept) holds for its fixed
/// delay and leaves the backoff alone; any other failure takes the short
/// jittered backoff and doubles it.
async fn wait_after_failed_connect(
    error: &McpBridgeCarrierError,
    journal_root: &Path,
    address: Option<&str>,
    legs: (&str, &str, &str),
    shutdown: &mut watch::Receiver<bool>,
    backoff_cap_seconds: &mut u64,
) {
    if let Some((hold, delay)) = crate::bridge_carrier::registration_hold(error) {
        log::warn!("bridge forwarder: registration held; waiting before reconnect");
        let next_attempt = jiff::Timestamp::now()
            + jiff::SignedDuration::try_from(delay).unwrap_or(jiff::SignedDuration::from_secs(300));
        crate::owner_state::write_mcp_hold_state(journal_root, hold, address, legs, next_attempt);
        tokio::select! {
            changed = shutdown.changed() => {
                let _ = changed;
            }
            _ = crate::sme_account_replace::wait_out_hold(journal_root, hold, delay) => {}
        }
    } else {
        log::warn!("bridge forwarder: reconnect attempt failed; backing off");
        wait_for_retry(shutdown, *backoff_cap_seconds).await;
        *backoff_cap_seconds = backoff_cap_seconds.saturating_mul(2).min(60);
    }
}

/// Forward the initial paired session and recover later carriers only when
/// their account authority still names that exact TLS service.
///
/// This retains the listener and its certificate state through an ordinary
/// lease or transport loss. A reconnect cannot silently switch to a different
/// public hostname: the carrier is checked against `tls` before it can expose
/// a stream.
pub(crate) async fn run_bound_session(
    owner: McpEndpointOwnerContext,
    tls: Arc<McpEndpointTlsService>,
    initial_session: McpBridgeSession,
    connector: InProcessConnector,
    shutdown: &mut watch::Receiver<bool>,
) -> Result<(), McpBridgeCarrierError> {
    let mut backoff_cap_seconds = 1_u64;
    let mut next_session = Some(initial_session);
    loop {
        if shutdown_requested(shutdown) {
            return Ok(());
        }
        let session = match next_session.take() {
            Some(session) => {
                log::info!("bridge forwarder: initial session connected");
                session
            }
            None => {
                match owner
                    .connect_mcp_bridge_for_tls(tls.as_ref(), shutdown)
                    .await
                {
                    Ok(session) => {
                        log::info!("bridge forwarder: carrier reconnected");
                        session
                    }
                    Err(McpBridgeCarrierError::Cancelled) if shutdown_requested(shutdown) => {
                        return Ok(());
                    }
                    Err(ref error) => {
                        wait_after_failed_connect(
                            error,
                            owner.journal_path(),
                            Some(tls.authorized_hostname()),
                            ("done", "done", "waiting"),
                            shutdown,
                            &mut backoff_cap_seconds,
                        )
                        .await;
                        continue;
                    }
                }
            }
        };
        let connected_at = Instant::now();
        let _ = forward_generation(session, &connector, shutdown).await;
        if shutdown_requested(shutdown) {
            return Ok(());
        }
        log::warn!("bridge forwarder: carrier ended unexpectedly; scheduling reconnect");
        if connected_at.elapsed() >= CONNECTED_BACKOFF_RESET_AFTER {
            backoff_cap_seconds = 1;
        }
        wait_for_retry(shutdown, backoff_cap_seconds).await;
        backoff_cap_seconds = (backoff_cap_seconds.saturating_mul(2)).min(60);
    }
}

async fn forward_generation(
    session: McpBridgeSession,
    connector: &InProcessConnector,
    shutdown: &mut watch::Receiver<bool>,
) -> Result<(), McpBridgeCarrierError> {
    let permits = Arc::new(Semaphore::new(PUBLIC_STREAM_TASK_LIMIT));
    let (generation_cancel, generation_shutdown) = watch::channel(false);
    let mut tasks = JoinSet::new();
    let generation_result = loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow_and_update() {
                    break Ok(());
                }
            }
            accepted = session.accept_public() => {
                let stream = match accepted {
                    Ok(stream) => stream,
                    Err(error) => break Err(error),
                };
                let Ok(permit) = Arc::clone(&permits).try_acquire_owned() else {
                    // Dropping the opaque stream sends one SPL reset; the carrier
                    // and every sibling remain live.
                    drop(stream);
                    continue;
                };
                let task_connector = connector.clone();
                let task_shutdown = generation_shutdown.clone();
                tasks.spawn(async move {
                    let _permit = permit;
                    forward_stream(stream, task_connector, task_shutdown).await;
                });
            }
            joined = tasks.join_next(), if !tasks.is_empty() => {
                let _ = joined;
            }
        }
    };
    generation_cancel.send_replace(true);
    let session_result = session.shutdown().await;
    join_generation_tasks(&mut tasks).await;
    generation_result.and(session_result)
}

pub(crate) async fn forward_stream(
    mut public: impl AsyncRead + AsyncWrite + Unpin,
    connector: InProcessConnector,
    mut shutdown: watch::Receiver<bool>,
) {
    let mut local = tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
            return;
        }
        connected = timeout(LOOPBACK_CONNECT_TIMEOUT, connector.connect()) => {
            match connected {
                Ok(Ok(stream)) => stream,
                Ok(Err(_)) | Err(_) => return,
            }
        }
    };
    let copy = tokio::io::copy_bidirectional_with_sizes(
        &mut public,
        &mut local,
        COPY_BUFFER_BYTES,
        COPY_BUFFER_BYTES,
    );
    tokio::pin!(copy);
    tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
        }
        _ = &mut copy => {}
    }
}

pub(crate) async fn join_generation_tasks(tasks: &mut JoinSet<()>) {
    let deadline = Instant::now() + FORWARDER_SHUTDOWN_BOUND;
    while !tasks.is_empty() {
        if timeout_at(deadline, tasks.join_next()).await.is_err() {
            tasks.abort_all();
            while tasks.join_next().await.is_some() {}
            return;
        }
    }
}

async fn wait_for_retry(shutdown: &mut watch::Receiver<bool>, cap_seconds: u64) {
    let delay = full_jitter_delay(cap_seconds);
    tokio::select! {
        changed = shutdown.changed() => {
            let _ = changed;
        }
        _ = sleep(delay) => {}
    }
}

fn full_jitter_delay(cap_seconds: u64) -> Duration {
    let cap_seconds = cap_seconds.clamp(1, 60);
    let limit = u64::MAX - (u64::MAX % cap_seconds);
    let rng = SystemRandom::new();
    for _ in 0..8 {
        let mut bytes = [0_u8; 8];
        if rng.fill(&mut bytes).is_err() {
            break;
        }
        let sample = u64::from_be_bytes(bytes);
        if sample < limit {
            return Duration::from_secs((sample % cap_seconds) + 1);
        }
    }
    Duration::from_secs(cap_seconds)
}

fn shutdown_requested(shutdown: &watch::Receiver<bool>) -> bool {
    *shutdown.borrow() || shutdown.has_changed().is_err()
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use super::*;

    #[test]
    fn jitter_caps_are_closed_and_never_zero() {
        for cap in [0, 1, 2, 4, 8, 16, 32, 60, 61, u64::MAX] {
            let delay = full_jitter_delay(cap);
            assert!(delay >= Duration::from_secs(1));
            assert!(delay <= Duration::from_secs(60));
        }
    }

    fn journal_with_state_directory() -> tempfile::TempDir {
        let journal = tempfile::tempdir().expect("fixture journal");
        std::fs::create_dir_all(journal.path().join("mcp-endpoint")).expect("state directory");
        journal
    }

    async fn settle() {
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
    }

    async fn assert_a_reconnect_hold(failure: McpBridgeCarrierError, status: &str) {
        let journal = journal_with_state_directory();
        let root = journal.path().to_path_buf();
        let (_keep, mut shutdown) = watch::channel(false);
        let task = tokio::spawn(async move {
            let mut backoff_cap_seconds = 4_u64;
            wait_after_failed_connect(
                &failure,
                &root,
                Some("aaaqeaye.solstone.me"),
                ("done", "done", "waiting"),
                &mut shutdown,
                &mut backoff_cap_seconds,
            )
            .await;
            backoff_cap_seconds
        });
        settle().await;
        let state = crate::owner_state::read_mcp_owner_state(journal.path()).expect("owner state");
        assert_eq!(state.status, status);
        assert_eq!(state.address.as_deref(), Some("aaaqeaye.solstone.me"));

        tokio::time::advance(Duration::from_secs(299)).await;
        settle().await;
        assert!(!task.is_finished(), "the hold ended inside five minutes");

        tokio::time::advance(Duration::from_secs(2)).await;
        settle().await;
        assert_eq!(task.await.expect("task"), 4);
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_subscription_holds_a_reconnect_five_minutes_and_keeps_the_backoff() {
        assert_a_reconnect_hold(
            McpBridgeCarrierError::NeedsSubscription,
            "needs_subscription",
        )
        .await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_the_service_did_not_accept_holds_a_reconnect_five_minutes_too() {
        assert_a_reconnect_hold(McpBridgeCarrierError::NotAccepted, "not_accepted").await;
    }

    #[tokio::test(start_paused = true)]
    async fn any_other_reconnect_failure_keeps_the_short_backoff_and_doubles_it() {
        for (error, before, after) in [
            (McpBridgeCarrierError::Account, 1_u64, 2_u64),
            (McpBridgeCarrierError::Connect, 8, 16),
            (McpBridgeCarrierError::Tls, 60, 60),
        ] {
            let journal = journal_with_state_directory();
            let root = journal.path().to_path_buf();
            let (_keep, mut shutdown) = watch::channel(false);
            let mut backoff_cap_seconds = before;
            tokio::time::timeout(
                Duration::from_secs(61),
                wait_after_failed_connect(
                    &error,
                    &root,
                    None,
                    ("waiting", "waiting", "waiting"),
                    &mut shutdown,
                    &mut backoff_cap_seconds,
                ),
            )
            .await
            .expect("a short backoff never exceeds sixty seconds");
            assert_eq!(backoff_cap_seconds, after, "{error}");
            assert!(
                crate::owner_state::read_mcp_owner_state(journal.path()).is_none(),
                "{error} wrote a subscription state"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_shutdown_request_ends_the_subscription_hold() {
        let journal = journal_with_state_directory();
        let root = journal.path().to_path_buf();
        let (send, mut shutdown) = watch::channel(false);
        let task = tokio::spawn(async move {
            let mut backoff_cap_seconds = 1_u64;
            wait_after_failed_connect(
                &McpBridgeCarrierError::NeedsSubscription,
                &root,
                None,
                ("waiting", "waiting", "waiting"),
                &mut shutdown,
                &mut backoff_cap_seconds,
            )
            .await;
        });
        settle().await;
        assert!(!task.is_finished());
        send.send_replace(true);
        settle().await;
        assert!(task.is_finished());
    }
}

#[cfg(test)]
mod duplex_tests {
    use super::*;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    #[tokio::test]
    async fn in_process_channels_isolate_stream_multi_buffer_and_stop_within_shutdown_bound() {
        let (mut first_listener, first_connector) = in_process_channel();
        let (mut second_listener, second_connector) = in_process_channel();
        let (stop, shutdown) = watch::channel(false);

        timeout(Duration::from_secs(5), async {
            for (use_first, tag) in [(true, 1_u8), (false, 2_u8), (true, 3_u8)] {
                let (listener, connector) = if use_first {
                    (&mut first_listener, &first_connector)
                } else {
                    (&mut second_listener, &second_connector)
                };
                let (mut caller, stream) = tokio::io::duplex(64);
                let task =
                    tokio::spawn(forward_stream(stream, connector.clone(), shutdown.clone()));
                let mut server = listener.accept().await.expect("paired stream");
                caller.write_u8(tag).await.unwrap();
                assert_eq!(server.read_u8().await.unwrap(), tag);
                server.write_u8(tag + 1).await.unwrap();
                assert_eq!(caller.read_u8().await.unwrap(), tag + 1);
                // Abrupt drop closes the paired stream cleanly.
                drop((caller, server));
                task.await.unwrap();
            }

            // Concurrent bidirectional transfer strictly larger than 2 * DUPLEX_BUFFER_BYTES plus half-close.
            let total = DUPLEX_BUFFER_BYTES * 4;
            let client_payload: Vec<u8> = (0..total).map(|i| (i.wrapping_mul(29)) as u8).collect();
            let server_payload: Vec<u8> = (0..total)
                .map(|i| (i.wrapping_mul(13) ^ 0x5A) as u8)
                .collect();
            let (caller, stream) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
            let task = tokio::spawn(forward_stream(
                stream,
                first_connector.clone(),
                shutdown.clone(),
            ));
            let server = first_listener.accept().await.expect("large stream");
            let (mut caller_r, mut caller_w) = tokio::io::split(caller);
            let (mut server_r, mut server_w) = tokio::io::split(server);
            let c_send = client_payload.clone();
            let s_send = server_payload.clone();
            let cw = tokio::spawn(async move {
                caller_w.write_all(&c_send).await.unwrap();
                caller_w.shutdown().await.unwrap();
            });
            let sr = tokio::spawn(async move {
                let mut got = Vec::with_capacity(total);
                server_r.read_to_end(&mut got).await.unwrap();
                got
            });
            let sw = tokio::spawn(async move {
                server_w.write_all(&s_send).await.unwrap();
                server_w.shutdown().await.unwrap();
            });
            let cr = tokio::spawn(async move {
                let mut got = Vec::with_capacity(total);
                caller_r.read_to_end(&mut got).await.unwrap();
                got
            });
            cw.await.unwrap();
            assert_eq!(sr.await.unwrap(), client_payload);
            sw.await.unwrap();
            assert_eq!(cr.await.unwrap(), server_payload);
            task.await.unwrap();

            // Active stream shuts down strictly within FORWARDER_SHUTDOWN_BOUND.
            let (mut caller, stream) = tokio::io::duplex(64);
            let task = tokio::spawn(forward_stream(stream, second_connector, shutdown));
            let _server = second_listener.accept().await.expect("active stream");
            let started = Instant::now();
            stop.send_replace(true);
            timeout(FORWARDER_SHUTDOWN_BOUND, task)
                .await
                .expect("forward_stream must exit within shutdown bound")
                .unwrap();
            assert!(started.elapsed() < FORWARDER_SHUTDOWN_BOUND);
            assert_eq!(caller.read(&mut [0]).await.unwrap(), 0);
        })
        .await
        .expect("streams stayed isolated, transferred cleanly, and stopped");
    }

    #[tokio::test(start_paused = true)]
    async fn stalled_accept_loop_times_out_past_handoff_capacity_and_honors_shutdown() {
        let (_stalled_listener, connector) = in_process_channel();
        let mut held = Vec::with_capacity(HANDOFF_CHANNEL_CAPACITY);
        for _ in 0..HANDOFF_CHANNEL_CAPACITY {
            held.push(connector.connect().await.expect("slot within capacity"));
        }
        assert_eq!(connector.0.capacity(), 0);

        let (stop, shutdown) = watch::channel(false);
        let (mut timed_out_caller, timed_out_stream) = tokio::io::duplex(64);
        let timed_out_task = tokio::spawn(forward_stream(
            timed_out_stream,
            connector.clone(),
            shutdown.clone(),
        ));
        for _ in 0..4 {
            tokio::task::yield_now().await;
        }
        assert!(!timed_out_task.is_finished());
        tokio::time::advance(LOOPBACK_CONNECT_TIMEOUT).await;
        timed_out_task.await.unwrap();
        assert_eq!(timed_out_caller.read(&mut [0]).await.unwrap(), 0);

        let (mut cancelled_caller, cancelled_stream) = tokio::io::duplex(64);
        let cancelled_task = tokio::spawn(forward_stream(cancelled_stream, connector, shutdown));
        for _ in 0..4 {
            tokio::task::yield_now().await;
        }
        assert!(!cancelled_task.is_finished());
        stop.send_replace(true);
        cancelled_task.await.unwrap();
        assert_eq!(cancelled_caller.read(&mut [0]).await.unwrap(), 0);
        drop(held);
    }

    #[tokio::test]
    async fn dropped_listener_terminates_forward_stream_cleanly() {
        let (listener, connector) = in_process_channel();
        drop(listener);
        let (_keep, shutdown) = watch::channel(false);
        let (mut caller, stream) = tokio::io::duplex(64);
        timeout(
            Duration::from_secs(1),
            forward_stream(stream, connector, shutdown),
        )
        .await
        .expect("forward_stream exits immediately after listener drop");
        assert_eq!(caller.read(&mut [0]).await.unwrap(), 0);
    }

    #[tokio::test]
    async fn multi_generation_carrier_keeps_connector_and_listener_open() {
        let (mut listener, connector) = in_process_channel();
        for generation in 1_u8..=2_u8 {
            let (gen_cancel, gen_shutdown) = watch::channel(false);
            let mut tasks = JoinSet::new();
            let (mut caller, stream) = tokio::io::duplex(64);
            let task_connector = connector.clone();
            tasks.spawn(async move {
                forward_stream(stream, task_connector, gen_shutdown).await;
            });
            let mut server = listener
                .accept()
                .await
                .expect("listener remains open across generations");
            caller.write_u8(generation).await.unwrap();
            assert_eq!(server.read_u8().await.unwrap(), generation);
            gen_cancel.send_replace(true);
            join_generation_tasks(&mut tasks).await;
            drop((caller, server));
        }
        drop(connector);
        assert!(listener.accept().await.is_none());
    }
}
