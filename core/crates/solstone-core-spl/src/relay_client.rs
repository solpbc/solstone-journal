// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The relay listen client and its TLS-only tunnel dispatcher.

use std::{
    collections::HashSet,
    future::Future,
    io,
    pin::Pin,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bytes::Bytes;
use thiserror::Error;
use tokio::{
    task::JoinSet,
    time::{Instant, sleep, sleep_until},
};

/// The production interval between acknowledged relay-listener Pings.
pub(crate) const LISTEN_PING_INTERVAL: Duration = Duration::from_secs(30);
/// The absolute deadline for one relay-listener Ping acknowledgement.
pub(crate) const LISTEN_PING_ACK_TIMEOUT: Duration = Duration::from_secs(10);
/// The continuously acknowledged duration required before resetting reconnect backoff.
pub(crate) const LISTEN_ACK_STABILITY_WINDOW: Duration = Duration::from_secs(60);
/// The longest a finished tunnel reads on while the relay answers its close.
pub(crate) const TUNNEL_CLOSE_DRAIN: Duration = Duration::from_secs(2);
/// Default interval for polling `token_source` for rotated credentials during listen and backoff.
pub(crate) const DEFAULT_TOKEN_CHECK_INTERVAL: Duration = Duration::from_secs(2);

use crate::relay_websocket::ListenEvent;
use crate::{
    BufferedWsReader, CallosumEmit, ListenControl, RelayAdmissionGate, RelayHealth,
    RelayHealthState, RelayTunnelFailure, RelayTunnelFailureSignal, RelayWebSocket,
    RelayWebSocketError, RelayWebSocketReader, RelayWebSocketWriter, ServiceToken, TunnelRoute,
    WsByteSink, WsByteSource, WsClosed, classify_relay_tunnel_failure, pipe_tunnel,
    relay_tunnel_url, route_tunnel_prefix, schedule_reconnect,
};

/// A stream accepted by the local private listener.
pub trait LoopbackStream: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + Unpin {}

impl<T> LoopbackStream for T where T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + Unpin {}

/// The object-safe future returned by a local-loopback dialer.
pub type LoopbackConnect =
    Pin<Box<dyn Future<Output = io::Result<Box<dyn LoopbackStream>>> + Send>>;

/// The concrete seam for the local private listener.
pub trait LoopbackDialer: Send + Sync {
    /// Opens a loopback stream for one TLS tunnel.
    fn connect(&self) -> LoopbackConnect;
}

/// Object-safe listen-socket reader used by [`RelayClient`] and test doubles.
pub(crate) trait ListenReader: Send + 'static {
    /// Reads one listen-channel event, retaining raw Pong payloads.
    fn next_listen_event(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<ListenEvent, WsClosed>> + Send + '_>>;

    /// Reads the next data-bearing WebSocket message, skipping control frames.
    fn next_message(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Bytes>, WsClosed>> + Send + '_>>;
}

/// Object-safe listen-socket writer used by [`RelayClient`] and test doubles.
pub(crate) trait ListenWriter: Send + 'static {
    /// Sends a WebSocket Ping carrying the acknowledgement nonce.
    fn send_ping(
        &mut self,
        payload: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>>;

    /// Sends one data-bearing WebSocket message.
    fn send(
        &mut self,
        bytes: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>>;

    /// Closes the write half.
    fn close(&mut self) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>>;
}

type RelaySocket = (Box<dyn ListenReader>, Box<dyn ListenWriter>);
type RelayConnect = Pin<Box<dyn Future<Output = Result<RelaySocket, RelayWebSocketError>> + Send>>;

/// The swappable seam for opening a relay listen or tunnel WebSocket.
pub(crate) trait RelayConnector: Send + Sync {
    /// Connects one authenticated relay WebSocket and splits it.
    fn connect(&self, url: &str, token: &ServiceToken) -> RelayConnect;
}

struct DefaultRelayConnector;

impl RelayConnector for DefaultRelayConnector {
    fn connect(&self, url: &str, token: &ServiceToken) -> RelayConnect {
        let url = url.to_owned();
        let token = token.clone();
        Box::pin(async move {
            let websocket = RelayWebSocket::connect(&url, &token).await?;
            let (reader, writer) = websocket.split();
            Ok((
                Box::new(reader) as Box<dyn ListenReader>,
                Box::new(writer) as Box<dyn ListenWriter>,
            ))
        })
    }
}

impl ListenReader for RelayWebSocketReader {
    fn next_listen_event(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<ListenEvent, WsClosed>> + Send + '_>> {
        Box::pin(async move { RelayWebSocketReader::next_listen_event(self).await })
    }

    fn next_message(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Bytes>, WsClosed>> + Send + '_>> {
        Box::pin(async move { WsByteSource::next_message(self).await })
    }
}

impl ListenWriter for RelayWebSocketWriter {
    fn send_ping(
        &mut self,
        payload: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        Box::pin(async move { RelayWebSocketWriter::send_ping(self, payload).await })
    }

    fn send(
        &mut self,
        bytes: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        Box::pin(async move { WsByteSink::send(self, bytes).await })
    }

    fn close(&mut self) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        Box::pin(async move { WsByteSink::close(self).await })
    }
}

impl<'a> WsByteSource for Box<dyn ListenReader + 'a> {
    fn next_message(&mut self) -> impl Future<Output = Result<Option<Bytes>, WsClosed>> + Send {
        ListenReader::next_message(self.as_mut())
    }
}

impl<'a> WsByteSink for Box<dyn ListenWriter + 'a> {
    fn send(&mut self, bytes: Bytes) -> impl Future<Output = Result<(), WsClosed>> + Send {
        ListenWriter::send(self.as_mut(), bytes)
    }

    fn close(&mut self) -> impl Future<Output = Result<(), WsClosed>> + Send {
        ListenWriter::close(self.as_mut())
    }
}

use std::path::PathBuf;

/// The outcome of reading the service token for an individual attempt.
pub enum AttemptToken {
    /// A valid non-empty service token was read.
    Present(ServiceToken),
    /// The service token file has not been provisioned.
    Missing,
    /// The service token file could not be read.
    Unreadable,
    /// The service token file was not a JSON object or contained invalid JSON.
    Malformed,
}

/// Dynamic source for loading the service token on each attempt.
pub trait AttemptTokenSource: Send + Sync {
    /// Reads the service token for a single listen or tunnel attempt.
    fn read_for_attempt(&self) -> AttemptToken;

    /// Non-consuming observation used for background rotation checks while parked
    /// or waiting on reconnect backoff. Returns `None` by default so one-shot
    /// scripted test sources are not drained by background watch ticks;
    /// [`JournalAttemptTokenSource`] overrides this to read the live disk token.
    fn peek_for_rotation(&self) -> Option<AttemptToken> {
        None
    }
}

/// Token source backed by the journal's on-disk link credentials.
pub struct JournalAttemptTokenSource {
    journal_root: PathBuf,
}

impl JournalAttemptTokenSource {
    /// Creates a token source for a journal root.
    #[must_use]
    pub fn new(journal_root: PathBuf) -> Self {
        Self { journal_root }
    }
}

impl AttemptTokenSource for JournalAttemptTokenSource {
    fn read_for_attempt(&self) -> AttemptToken {
        match crate::link_state_files::load_link_service_token(&self.journal_root) {
            crate::LinkServiceTokenRead::Present(token) => {
                AttemptToken::Present(ServiceToken::new(token.as_str().to_owned()))
            }
            crate::LinkServiceTokenRead::Missing => AttemptToken::Missing,
            crate::LinkServiceTokenRead::Unreadable => AttemptToken::Unreadable,
            crate::LinkServiceTokenRead::Malformed => AttemptToken::Malformed,
        }
    }

    fn peek_for_rotation(&self) -> Option<AttemptToken> {
        Some(self.read_for_attempt())
    }
}

/// Token source returning a static token on every read.
pub struct StaticAttemptTokenSource {
    token: ServiceToken,
}

impl StaticAttemptTokenSource {
    /// Creates a static token source for tests and fixtures.
    #[must_use]
    pub fn new(token: ServiceToken) -> Self {
        Self { token }
    }
}

impl AttemptTokenSource for StaticAttemptTokenSource {
    fn read_for_attempt(&self) -> AttemptToken {
        AttemptToken::Present(self.token.clone())
    }
}

/// Configuration that is fixed for one relay-client lifetime.
pub struct RelayClientConfig {
    /// The persisted home instance identifier used in relay URL query strings.
    pub instance_id: String,
    /// The configured HTTP(S) or WebSocket relay endpoint.
    pub relay_endpoint: String,
    /// Listen and tunnel attempts do not read `service_token`.
    pub service_token: ServiceToken,
    /// Dynamic token source read once per listen and tunnel attempt.
    pub token_source: Arc<dyn AttemptTokenSource>,
    /// The absolute bound for collecting the four-byte dispatch prefix.
    pub dispatch_read_deadline: Duration,
    /// The interval between acknowledged relay-listener Ping frames.
    pub ping_interval: Duration,
    /// The absolute deadline for a relay-listener Pong acknowledgement.
    pub ping_ack_timeout: Duration,
    /// The continuously acknowledged duration required before resetting backoff.
    pub ack_stability_window: Duration,
    /// Maximum concurrently-prefix-peeking relay tunnels.
    pub global_admission_ceiling: usize,
}

/// Class-only relay-client failures.
///
/// These errors deliberately retain neither URLs nor upstream error strings:
/// every relay URL contains the service credential in its query string.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum RelayError {
    /// The relay refused or could not establish the listen WebSocket.
    #[error("relay listen connection failed")]
    ListenConnection,
}

#[derive(Clone)]
pub struct RelayClient {
    inner: Arc<RelayClientInner>,
}

struct RelayClientInner {
    config: RelayClientConfig,
    emit: Arc<dyn CallosumEmit>,
    dialer: Arc<dyn LoopbackDialer>,
    connector: Arc<dyn RelayConnector>,
    admission: Arc<RelayAdmissionGate>,
    health: Mutex<RelayHealth>,
    accepting_tunnels: AtomicBool,
    disconnect_announced: AtomicBool,
    tunnels: tokio::sync::Mutex<JoinSet<()>>,
    in_flight_tunnel_ids: Arc<Mutex<HashSet<String>>>,
    token_check_interval_ms: AtomicU64,
}

/// Why the listen link ended, as the `reason` on its `disconnect` event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListenEnd {
    /// No usable service token to connect with.
    ServiceTokenUnavailable,
    /// The relay refused the connection or could not be reached. Health
    /// carries the classified error.
    ConnectFailed,
    /// A ping could not be written before its deadline.
    PingNotSent,
    /// The relay did not answer a ping before its deadline.
    PingUnanswered,
    /// The relay closed the link, or reading from it failed.
    LinkClosed,
    /// This service stopped the client.
    Stopped,
}

impl ListenEnd {
    const fn as_str(self) -> &'static str {
        match self {
            Self::ServiceTokenUnavailable => "service_token_unavailable",
            Self::ConnectFailed => "connect_failed",
            Self::PingNotSent => "ping_not_sent",
            Self::PingUnanswered => "ping_unanswered",
            Self::LinkClosed => "link_closed",
            Self::Stopped => "stopped",
        }
    }
}

/// The result of one listen attempt after it has ended and must reconnect.
struct ListenAttemptEnd {
    end: ListenEnd,
    reset_backoff: bool,
    last_attempted_token: Option<ServiceToken>,
}

impl RelayClient {
    /// Constructs a relay listener around the frozen U4 seams.
    #[must_use]
    pub fn new(
        config: RelayClientConfig,
        emit: Arc<dyn CallosumEmit>,
        dialer: Arc<dyn LoopbackDialer>,
    ) -> Self {
        Self::compose(config, emit, dialer, Arc::new(DefaultRelayConnector))
    }

    #[cfg(test)]
    fn new_with_connector(
        config: RelayClientConfig,
        emit: Arc<dyn CallosumEmit>,
        dialer: Arc<dyn LoopbackDialer>,
        connector: Arc<dyn RelayConnector>,
    ) -> Self {
        Self::compose(config, emit, dialer, connector)
    }

    fn compose(
        config: RelayClientConfig,
        emit: Arc<dyn CallosumEmit>,
        dialer: Arc<dyn LoopbackDialer>,
        connector: Arc<dyn RelayConnector>,
    ) -> Self {
        let admission = Arc::new(RelayAdmissionGate::new(config.global_admission_ceiling));
        Self {
            inner: Arc::new(RelayClientInner {
                config,
                emit,
                dialer,
                connector,
                admission,
                health: Mutex::new(RelayHealth::new()),
                accepting_tunnels: AtomicBool::new(true),
                disconnect_announced: AtomicBool::new(false),
                tunnels: tokio::sync::Mutex::new(JoinSet::new()),
                in_flight_tunnel_ids: Arc::new(Mutex::new(HashSet::new())),
                token_check_interval_ms: AtomicU64::new(
                    u64::try_from(DEFAULT_TOKEN_CHECK_INTERVAL.as_millis()).unwrap_or(2_000),
                ),
            }),
        }
    }

    /// Overrides how often `RelayClient` polls `token_source` for rotated
    /// credentials during an active listen session or reconnect sleep.
    #[must_use]
    pub fn with_token_check_interval(self, interval: Duration) -> Self {
        let millis = u64::try_from(interval.as_millis())
            .unwrap_or(u64::MAX)
            .max(1);
        self.inner
            .token_check_interval_ms
            .store(millis, Ordering::Relaxed);
        self
    }

    fn token_check_interval(&self) -> Duration {
        Duration::from_millis(
            self.inner
                .token_check_interval_ms
                .load(Ordering::Relaxed)
                .max(1),
        )
    }

    /// Runs the listen WebSocket and reconnects after every disconnected attempt.
    ///
    /// `stop` intentionally only stops paired tunnels. The supervisor owns this
    /// task and aborts it after calling `stop`, which is what closes the listen
    /// WebSocket on a posture transition.
    pub async fn run(&self) -> Result<(), RelayError> {
        let mut reconnect_base = Duration::ZERO;
        loop {
            let attempt = self.run_once().await;
            if attempt.reset_backoff {
                reconnect_base = Duration::ZERO;
            }
            self.announce_disconnect(attempt.end);
            let schedule = schedule_reconnect(reconnect_base, jitter_sample())
                .map_err(|_| RelayError::ListenConnection)?;
            reconnect_base = schedule.next_base;
            if self
                .sleep_until_reconnect_or_token_change(
                    schedule.delay,
                    attempt.last_attempted_token.as_ref(),
                )
                .await
            {
                reconnect_base = Duration::ZERO;
            }
        }
    }

    async fn sleep_until_reconnect_or_token_change(
        &self,
        delay: Duration,
        last_attempted_token: Option<&ServiceToken>,
    ) -> bool {
        let deadline = Instant::now() + delay;
        let poll = self.token_check_interval();
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return false;
            }
            if remaining <= poll {
                sleep(remaining).await;
                return false;
            }
            sleep(poll).await;
            if let Some(AttemptToken::Present(next)) =
                self.inner.config.token_source.peek_for_rotation()
                && last_attempted_token != Some(&next)
            {
                return true;
            }
        }
    }

    /// Cancels and awaits all tunnel work without closing the listen WebSocket.
    pub async fn stop(&self) {
        self.inner.accepting_tunnels.store(false, Ordering::Release);
        let mut tunnels = self.inner.tunnels.lock().await;
        tunnels.shutdown().await;
        drop(tunnels);
        self.announce_disconnect(ListenEnd::Stopped);
    }

    async fn run_once(&self) -> ListenAttemptEnd {
        let mut reset_backoff_earned = false;
        self.begin_listen_attempt();
        let mut service_token = match self.inner.config.token_source.read_for_attempt() {
            AttemptToken::Present(token) => token,
            AttemptToken::Missing | AttemptToken::Unreadable | AttemptToken::Malformed => {
                self.record_listen_failure(RelayTunnelFailure::ServiceTokenRejected);
                return ListenAttemptEnd {
                    end: ListenEnd::ServiceTokenUnavailable,
                    reset_backoff: false,
                    last_attempted_token: None,
                };
            }
        };
        let listen_url = relay_tunnel_url(
            &self.inner.config.relay_endpoint,
            "/session/listen",
            &self.inner.config.instance_id,
        );
        let (mut reader, mut writer) = match self
            .inner
            .connector
            .connect(&listen_url, &service_token)
            .await
        {
            Ok(websocket) => {
                lock_unpoisoned(&self.inner.health).mark_listen_upgraded();
                websocket
            }
            Err(error) => {
                let failure = match error {
                    RelayWebSocketError::Status(404) => {
                        RelayTunnelFailure::RelayTunnelRejected { status: 404 }
                    }
                    RelayWebSocketError::Status(status) => {
                        classify_relay_tunnel_failure(RelayTunnelFailureSignal::HttpStatus(status))
                    }
                    RelayWebSocketError::Request | RelayWebSocketError::Connection => {
                        classify_relay_tunnel_failure(RelayTunnelFailureSignal::TransportFailure)
                    }
                };
                self.record_listen_failure(failure);
                return ListenAttemptEnd {
                    end: ListenEnd::ConnectFailed,
                    reset_backoff: false,
                    last_attempted_token: Some(service_token),
                };
            }
        };
        let mut nonce_sequence = 0_u64;
        let initial_nonce = next_ping_nonce(&mut nonce_sequence);
        let mut outstanding_nonce = Some(initial_nonce.clone());
        let mut ack_deadline = Instant::now() + self.inner.config.ping_ack_timeout;
        let mut next_ping_at = Instant::now() + self.inner.config.ping_interval;
        let mut first_ack_at = None;
        let mut generation_acknowledged = false;
        let mut pending_rotation: Option<(ServiceToken, RelayConnect)> = None;
        let mut token_check_at = Instant::now() + self.token_check_interval();
        let mut next_rotation_retry_at = Instant::now();
        let mut rotation_backoff_base = Duration::ZERO;
        let mut last_failed_rotation_token: Option<ServiceToken> = None;

        if !send_ping_before_deadline(&mut writer, initial_nonce, ack_deadline).await {
            return ListenAttemptEnd {
                end: ListenEnd::PingNotSent,
                reset_backoff: false,
                last_attempted_token: Some(service_token),
            };
        }

        loop {
            let mut old_socket_end = None;
            tokio::select! {
                _ = sleep_until(next_ping_at), if outstanding_nonce.is_none() => {
                    let nonce = next_ping_nonce(&mut nonce_sequence);
                    ack_deadline = Instant::now() + self.inner.config.ping_ack_timeout;
                    outstanding_nonce = Some(nonce.clone());
                    if !send_ping_before_deadline(&mut writer, nonce, ack_deadline).await {
                        old_socket_end = Some(ListenEnd::PingNotSent);
                    }
                }
                _ = sleep_until(ack_deadline), if outstanding_nonce.is_some() => {
                    old_socket_end = Some(ListenEnd::PingUnanswered);
                }
                _ = sleep_until(token_check_at), if pending_rotation.is_none() => {
                    let now = Instant::now();
                    token_check_at = now + self.token_check_interval();
                    if let Some(AttemptToken::Present(next)) =
                        self.inner.config.token_source.peek_for_rotation()
                        && next != service_token
                    {
                        if last_failed_rotation_token.as_ref() != Some(&next) {
                            // A newer credential landed on disk; clear prior rotation backoff.
                            rotation_backoff_base = Duration::ZERO;
                            last_failed_rotation_token = None;
                            next_rotation_retry_at = now;
                        }
                        if now >= next_rotation_retry_at {
                            let connect = self.inner.connector.connect(&listen_url, &next);
                            pending_rotation = Some((next, connect));
                        }
                    }
                }
                rotation = async {
                    pending_rotation
                        .as_mut()
                        .expect("guarded by pending_rotation.is_some()")
                        .1
                        .as_mut()
                        .await
                }, if pending_rotation.is_some() => {
                    let (next_token, _) = pending_rotation
                        .take()
                        .expect("guarded by pending_rotation.is_some()");
                    match rotation {
                        Ok((new_reader, new_writer)) => {
                            // Make-before-break: the replacement socket is already
                            // upgraded on the relay before releasing the old socket,
                            // preserving live tunnels and avoiding a 503 gap.
                            reader = new_reader;
                            writer = new_writer;
                            service_token = next_token;
                            rotation_backoff_base = Duration::ZERO;
                            last_failed_rotation_token = None;
                            {
                                let mut health = lock_unpoisoned(&self.inner.health);
                                health.begin_listen_attempt();
                                health.mark_listen_upgraded();
                            }
                            self.emit_listen_replaced();
                            let nonce = next_ping_nonce(&mut nonce_sequence);
                            outstanding_nonce = Some(nonce.clone());
                            ack_deadline = Instant::now() + self.inner.config.ping_ack_timeout;
                            next_ping_at = Instant::now() + self.inner.config.ping_interval;
                            first_ack_at = None;
                            generation_acknowledged = false;
                            next_rotation_retry_at = Instant::now();
                            token_check_at = Instant::now() + self.token_check_interval();
                            if !send_ping_before_deadline(&mut writer, nonce, ack_deadline).await {
                                return ListenAttemptEnd {
                                    end: ListenEnd::PingNotSent,
                                    reset_backoff: reset_backoff_earned,
                                    last_attempted_token: Some(service_token),
                                };
                            }
                        }
                        Err(error) => {
                            // Surface 401/403 so immediate credential renewal or suspension state
                            // is not masked, while keeping the still-valid active socket open.
                            if let RelayWebSocketError::Status(status @ (401 | 403)) = error {
                                let failure = classify_relay_tunnel_failure(
                                    RelayTunnelFailureSignal::HttpStatus(status),
                                );
                                self.record_listen_failure(failure);
                            }
                            last_failed_rotation_token = Some(next_token);
                            if let Ok(schedule) =
                                schedule_reconnect(rotation_backoff_base, jitter_sample())
                            {
                                rotation_backoff_base = schedule.next_base;
                                next_rotation_retry_at = Instant::now() + schedule.delay;
                            } else {
                                next_rotation_retry_at = Instant::now() + Duration::from_secs(60);
                            }
                            token_check_at = Instant::now() + self.token_check_interval();
                        }
                    }
                }
                event = reader.next_listen_event() => match event {
                    Ok(ListenEvent::Message(message)) => {
                        if let ListenControl::Incoming { tunnel_id } = crate::parse_listen_control(message) {
                            self.accept_tunnel_offer(tunnel_id).await;
                        }
                    }
                    Ok(ListenEvent::Pong(pong)) => {
                        let acknowledged_at = Instant::now();
                        if outstanding_nonce.as_ref() == Some(&pong) && acknowledged_at <= ack_deadline {
                            outstanding_nonce = None;
                            let acknowledged_at_ms = now_ms();
                            self.record_listener_ack(!generation_acknowledged, acknowledged_at_ms);
                            generation_acknowledged = true;
                            if let Some(first_ack_at) = first_ack_at {
                                if stability_window_reached(
                                    first_ack_at,
                                    acknowledged_at,
                                    self.inner.config.ack_stability_window,
                                ) {
                                    reset_backoff_earned = true;
                                }
                            } else {
                                first_ack_at = Some(acknowledged_at);
                            }
                            next_ping_at = Instant::now() + self.inner.config.ping_interval;
                        }
                    }
                    Err(_) => {
                        old_socket_end = Some(ListenEnd::LinkClosed);
                    }
                }
            }
            if let Some(old_socket_end) = old_socket_end {
                // When the relay closes the old socket ("replaced") while the replacement
                // upgrade is already in flight, finish awaiting the replacement and promote it
                // seamlessly instead of dropping the new socket and reconnecting.
                if let Some((next_token, connect)) = pending_rotation.take() {
                    match connect.await {
                        Ok((new_reader, new_writer)) => {
                            reader = new_reader;
                            writer = new_writer;
                            service_token = next_token;
                            rotation_backoff_base = Duration::ZERO;
                            last_failed_rotation_token = None;
                            {
                                let mut health = lock_unpoisoned(&self.inner.health);
                                health.begin_listen_attempt();
                                health.mark_listen_upgraded();
                            }
                            self.emit_listen_replaced();
                            let nonce = next_ping_nonce(&mut nonce_sequence);
                            outstanding_nonce = Some(nonce.clone());
                            ack_deadline = Instant::now() + self.inner.config.ping_ack_timeout;
                            next_ping_at = Instant::now() + self.inner.config.ping_interval;
                            first_ack_at = None;
                            generation_acknowledged = false;
                            next_rotation_retry_at = Instant::now();
                            token_check_at = Instant::now() + self.token_check_interval();
                            if !send_ping_before_deadline(&mut writer, nonce, ack_deadline).await {
                                return ListenAttemptEnd {
                                    end: ListenEnd::PingNotSent,
                                    reset_backoff: reset_backoff_earned,
                                    last_attempted_token: Some(service_token),
                                };
                            }
                            continue;
                        }
                        Err(error) => {
                            let failure = match error {
                                RelayWebSocketError::Status(404) => {
                                    RelayTunnelFailure::RelayTunnelRejected { status: 404 }
                                }
                                RelayWebSocketError::Status(status) => {
                                    classify_relay_tunnel_failure(
                                        RelayTunnelFailureSignal::HttpStatus(status),
                                    )
                                }
                                RelayWebSocketError::Request | RelayWebSocketError::Connection => {
                                    classify_relay_tunnel_failure(
                                        RelayTunnelFailureSignal::TransportFailure,
                                    )
                                }
                            };
                            self.record_listen_failure(failure);
                            return ListenAttemptEnd {
                                end: old_socket_end,
                                reset_backoff: reset_backoff_earned,
                                last_attempted_token: Some(next_token),
                            };
                        }
                    }
                }
                return ListenAttemptEnd {
                    end: old_socket_end,
                    reset_backoff: reset_backoff_earned,
                    last_attempted_token: Some(service_token),
                };
            }
        }
    }

    async fn accept_tunnel_offer(&self, tunnel_id: String) {
        if !self.inner.accepting_tunnels.load(Ordering::Acquire) {
            self.emit_tunnel_close(&tunnel_id);
            return;
        }
        if !lock_unpoisoned(&self.inner.in_flight_tunnel_ids).insert(tunnel_id.clone()) {
            return;
        }
        self.emit_tunnel_pair(&tunnel_id);
        self.start_tunnel_after_admission_check(tunnel_id).await;
    }

    async fn start_tunnel_after_admission_check(&self, tunnel_id: String) {
        let mut tunnels = self.inner.tunnels.lock().await;
        while tunnels.try_join_next().is_some() {}
        if !self.inner.accepting_tunnels.load(Ordering::Acquire) {
            lock_unpoisoned(&self.inner.in_flight_tunnel_ids).remove(&tunnel_id);
            self.emit_tunnel_close(&tunnel_id);
            return;
        }
        let client = self.clone();
        let lifecycle = TunnelLifecycle::new(
            client.clone(),
            tunnel_id.clone(),
            Arc::clone(&self.inner.in_flight_tunnel_ids),
        );
        tunnels.spawn(async move {
            client.handle_tunnel(tunnel_id, lifecycle).await;
        });
    }

    async fn handle_tunnel(&self, tunnel_id: String, _lifecycle: TunnelLifecycle) {
        let service_token = match self.inner.config.token_source.read_for_attempt() {
            AttemptToken::Present(token) => token,
            AttemptToken::Missing | AttemptToken::Unreadable | AttemptToken::Malformed => {
                self.record_failure(RelayTunnelFailure::ServiceTokenRejected);
                return;
            }
        };
        let url = relay_tunnel_url(
            &self.inner.config.relay_endpoint,
            &format!("/tunnel/{tunnel_id}"),
            &self.inner.config.instance_id,
        );
        let websocket = self.inner.connector.connect(&url, &service_token).await;
        let (reader, mut writer) = match websocket {
            Ok(websocket) => websocket,
            Err(error) => {
                self.record_connect_failure(error);
                return;
            }
        };
        self.record_tunnel_success();
        let mut buffered = BufferedWsReader::new(reader);

        let Some(mut admission) = GlobalAdmission::acquire(Arc::clone(&self.inner.admission))
        else {
            self.record_admission_saturated();
            let _ = writer.close().await;
            return;
        };
        let prefix = buffered
            .peek_bounded(4, self.inner.config.dispatch_read_deadline)
            .await;
        let prefix = match prefix {
            Ok(prefix) => prefix,
            Err(_) => {
                self.record_failure(RelayTunnelFailure::RelayTunnelUnreachable);
                let _ = writer.close().await;
                return;
            }
        };

        match route_tunnel_prefix(&prefix) {
            TunnelRoute::TlsLoopback => {
                admission.release();
                match self.inner.dialer.connect().await {
                    Ok(loopback) => {
                        let _ = pipe_tunnel(&mut buffered, &mut writer, loopback).await;
                    }
                    Err(_) => {
                        self.record_failure(RelayTunnelFailure::LocalPrivateListenerUnreachable)
                    }
                }
            }
            TunnelRoute::Unsupported | TunnelRoute::NeedMorePrefix => {
                self.emit_unknown_prefix(&prefix);
            }
        }

        // The tunnel is finished; its admission slot is free before the close.
        admission.release();
        let _ = writer.close().await;
        // A dialer may still be uploading when the journal ends the tunnel, for
        // instance right after refusing it. Read on until the relay answers the
        // close, so the refusal already sent is not lost to an aborted socket.
        buffered.drain_until_closed(TUNNEL_CLOSE_DRAIN).await;
    }

    fn begin_listen_attempt(&self) {
        self.inner
            .disconnect_announced
            .store(false, Ordering::Release);
        {
            let mut health = lock_unpoisoned(&self.inner.health);
            health.begin_listen_attempt();
            health.set_state(RelayHealthState::Connecting);
        }
        self.inner.emit.emit("connecting", serde_json::json!({}));
        self.emit_health();
    }

    fn announce_disconnect(&self, end: ListenEnd) {
        if !self.inner.disconnect_announced.swap(true, Ordering::AcqRel) {
            lock_unpoisoned(&self.inner.health).set_state(RelayHealthState::Reconnecting);
            self.inner
                .emit
                .emit("disconnect", serde_json::json!({"reason": end.as_str()}));
            self.emit_health();
        }
    }

    /// A renewed credential moved the listen link to a new socket. Without this
    /// the next `connected` reads as a reconnect whose drop went unlogged.
    fn emit_listen_replaced(&self) {
        self.inner.emit.emit(
            "listen_replaced",
            serde_json::json!({"reason": "credential_renewed"}),
        );
    }

    fn record_listen_failure(&self, failure: RelayTunnelFailure) {
        lock_unpoisoned(&self.inner.health).record_listen_failure(failure, now_ms());
        self.emit_health();
    }

    fn record_tunnel_success(&self) {
        lock_unpoisoned(&self.inner.health).record_tunnel_success(now_ms());
        self.emit_health();
    }

    fn record_listener_ack(&self, first_for_generation: bool, timestamp_ms: u64) {
        {
            let mut health = lock_unpoisoned(&self.inner.health);
            health.record_listener_ack(timestamp_ms);
            if first_for_generation {
                health.clear_on_first_acknowledgement();
                health.set_state(RelayHealthState::Connected);
            }
        }
        if first_for_generation {
            self.inner.emit.emit("connected", serde_json::json!({}));
        }
        self.emit_health();
    }

    fn record_connect_failure(&self, error: RelayWebSocketError) {
        let failure = match error {
            RelayWebSocketError::Status(status) => {
                classify_relay_tunnel_failure(RelayTunnelFailureSignal::HttpStatus(status))
            }
            RelayWebSocketError::Request | RelayWebSocketError::Connection => {
                classify_relay_tunnel_failure(RelayTunnelFailureSignal::TransportFailure)
            }
        };
        self.record_failure(failure);
    }

    fn record_failure(&self, failure: RelayTunnelFailure) {
        lock_unpoisoned(&self.inner.health).record_tunnel_failure(failure, now_ms());
        self.emit_health();
    }

    fn record_admission_saturated(&self) {
        let count = self.inner.admission.saturated_count();
        {
            let mut health = lock_unpoisoned(&self.inner.health);
            health.set_relay_admission_saturated_count(count);
        }
        self.inner.emit.emit(
            "admission_saturated",
            serde_json::json!({"reason": "relay_admission_saturated", "count": count}),
        );
        self.emit_health();
    }

    fn emit_unknown_prefix(&self, prefix: &Bytes) {
        self.inner.emit.emit(
            "tunnel_unknown_prefix",
            serde_json::json!({"prefix": prefix_hex(prefix)}),
        );
    }

    fn emit_tunnel_pair(&self, tunnel_id: &str) {
        self.inner
            .emit
            .emit("tunnel_pair", serde_json::json!({"tunnel_id": tunnel_id}));
    }

    fn emit_tunnel_close(&self, tunnel_id: &str) {
        self.inner
            .emit
            .emit("tunnel_close", serde_json::json!({"tunnel_id": tunnel_id}));
        self.emit_health();
    }

    fn emit_health(&self) {
        let payload = {
            let mut health = lock_unpoisoned(&self.inner.health);
            health.set_relay_admission_saturated_count(self.inner.admission.saturated_count());
            health.payload()
        };
        self.inner.emit.emit("health", payload);
    }
}

impl crate::RelayStop for RelayClient {
    type Error = std::convert::Infallible;

    async fn stop(&mut self) -> Result<(), Self::Error> {
        RelayClient::stop(self).await;
        Ok(())
    }
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(value) => value,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn now_ms() -> u64 {
    let duration = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(_) => Duration::ZERO,
    };
    u64::try_from(duration.as_millis()).map_or(u64::MAX, std::convert::identity)
}

fn stability_window_reached(first_ack: Instant, current_ack: Instant, window: Duration) -> bool {
    current_ack.saturating_duration_since(first_ack) >= window
}

async fn send_ping_before_deadline(
    writer: &mut Box<dyn ListenWriter>,
    nonce: Bytes,
    deadline: Instant,
) -> bool {
    tokio::select! {
        result = ListenWriter::send_ping(writer.as_mut(), nonce) => result.is_ok(),
        _ = sleep_until(deadline) => false,
    }
}

fn next_ping_nonce(sequence: &mut u64) -> Bytes {
    let duration = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(_) => Duration::ZERO,
    };
    let nonce = duration.as_nanos().try_into().unwrap_or(u64::MAX) ^ *sequence;
    *sequence = sequence.wrapping_add(1);
    Bytes::copy_from_slice(&nonce.to_be_bytes())
}

fn jitter_sample() -> f64 {
    let duration = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(_) => Duration::ZERO,
    };
    f64::from(duration.subsec_nanos()) / 1_000_000_000.0
}

fn prefix_hex(prefix: &Bytes) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(prefix.len().saturating_mul(2));
    for byte in prefix {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

struct GlobalAdmission {
    gate: Arc<RelayAdmissionGate>,
    held: bool,
}

struct TunnelLifecycle {
    client: RelayClient,
    tunnel_id: String,
    in_flight_tunnel_ids: Arc<Mutex<HashSet<String>>>,
}

impl TunnelLifecycle {
    fn new(
        client: RelayClient,
        tunnel_id: String,
        in_flight_tunnel_ids: Arc<Mutex<HashSet<String>>>,
    ) -> Self {
        Self {
            client,
            tunnel_id,
            in_flight_tunnel_ids,
        }
    }
}

impl Drop for TunnelLifecycle {
    fn drop(&mut self) {
        lock_unpoisoned(&self.in_flight_tunnel_ids).remove(&self.tunnel_id);
        self.client.emit_tunnel_close(&self.tunnel_id);
    }
}

impl GlobalAdmission {
    fn acquire(gate: Arc<RelayAdmissionGate>) -> Option<Self> {
        // Built only once the slot is taken: dropping a guard gives a slot back.
        if !gate.try_acquire() {
            return None;
        }
        Some(Self { gate, held: true })
    }

    fn release(&mut self) {
        if self.held {
            self.gate.release();
            self.held = false;
        }
    }
}

impl Drop for GlobalAdmission {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
struct FakeListenReader {
    events: tokio::sync::mpsc::UnboundedReceiver<Result<ListenEvent, WsClosed>>,
}

#[cfg(test)]
struct FakeListenWriter {
    pings: tokio::sync::mpsc::UnboundedSender<Bytes>,
    closed: Arc<AtomicBool>,
}

#[cfg(test)]
struct FakeSocketHandle {
    events: tokio::sync::mpsc::UnboundedSender<Result<ListenEvent, WsClosed>>,
    pings: tokio::sync::mpsc::UnboundedReceiver<Bytes>,
    closed: Arc<AtomicBool>,
}

#[cfg(test)]
impl FakeSocketHandle {
    async fn recv_ping(&mut self) -> Result<Bytes, ()> {
        self.pings.recv().await.ok_or(())
    }

    fn push_pong(&self, nonce: Bytes) {
        let _ = self.events.send(Ok(ListenEvent::Pong(nonce)));
    }

    fn push_message(&self, bytes: impl Into<Bytes>) {
        let _ = self.events.send(Ok(ListenEvent::Message(bytes.into())));
    }

    fn close_read(&self) {
        let _ = self.events.send(Err(WsClosed));
    }

    async fn answer_one_ping(&mut self) -> Result<(), ()> {
        let nonce = self.recv_ping().await?;
        self.push_pong(nonce);
        Ok(())
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }
}

#[cfg(test)]
enum FakeConnectorItem {
    Socket(FakeListenReader, FakeListenWriter),
    GatedSocket(
        tokio::sync::oneshot::Receiver<()>,
        FakeListenReader,
        FakeListenWriter,
    ),
    Status(u16),
    Transport,
}

#[cfg(test)]
struct FakeConnector {
    items: Mutex<std::collections::VecDeque<FakeConnectorItem>>,
    observations: Mutex<Vec<(String, String)>>,
}

#[cfg(test)]
impl FakeConnector {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            items: Mutex::new(std::collections::VecDeque::new()),
            observations: Mutex::new(Vec::new()),
        })
    }

    fn push_socket(self: &Arc<Self>) -> FakeSocketHandle {
        let (event_tx, event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ping_tx, ping_rx) = tokio::sync::mpsc::unbounded_channel();
        let closed = Arc::new(AtomicBool::new(false));
        lock_unpoisoned(&self.items).push_back(FakeConnectorItem::Socket(
            FakeListenReader { events: event_rx },
            FakeListenWriter {
                pings: ping_tx,
                closed: Arc::clone(&closed),
            },
        ));
        FakeSocketHandle {
            events: event_tx,
            pings: ping_rx,
            closed,
        }
    }

    fn push_gated_socket(self: &Arc<Self>) -> (tokio::sync::oneshot::Sender<()>, FakeSocketHandle) {
        let (gate_tx, gate_rx) = tokio::sync::oneshot::channel();
        let (event_tx, event_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ping_tx, ping_rx) = tokio::sync::mpsc::unbounded_channel();
        let closed = Arc::new(AtomicBool::new(false));
        lock_unpoisoned(&self.items).push_back(FakeConnectorItem::GatedSocket(
            gate_rx,
            FakeListenReader { events: event_rx },
            FakeListenWriter {
                pings: ping_tx,
                closed: Arc::clone(&closed),
            },
        ));
        (
            gate_tx,
            FakeSocketHandle {
                events: event_tx,
                pings: ping_rx,
                closed,
            },
        )
    }

    fn push_status(self: &Arc<Self>, status: u16) {
        lock_unpoisoned(&self.items).push_back(FakeConnectorItem::Status(status));
    }

    fn push_transport(self: &Arc<Self>) {
        lock_unpoisoned(&self.items).push_back(FakeConnectorItem::Transport);
    }

    fn observations(&self) -> Vec<(String, String)> {
        lock_unpoisoned(&self.observations).clone()
    }
}

#[cfg(test)]
impl ListenReader for FakeListenReader {
    fn next_listen_event(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<ListenEvent, WsClosed>> + Send + '_>> {
        Box::pin(async move { self.events.recv().await.unwrap_or(Err(WsClosed)) })
    }

    fn next_message(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Bytes>, WsClosed>> + Send + '_>> {
        Box::pin(async move {
            loop {
                match self.events.recv().await.unwrap_or(Err(WsClosed)) {
                    Ok(ListenEvent::Message(bytes)) => return Ok(Some(bytes)),
                    Ok(ListenEvent::Pong(_)) => {}
                    Err(error) => return Err(error),
                }
            }
        })
    }
}

#[cfg(test)]
impl ListenWriter for FakeListenWriter {
    fn send_ping(
        &mut self,
        payload: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        let pings = self.pings.clone();
        Box::pin(async move { pings.send(payload).map_err(|_| WsClosed) })
    }

    fn send(
        &mut self,
        _bytes: Bytes,
    ) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        Box::pin(async { Ok(()) })
    }

    fn close(&mut self) -> Pin<Box<dyn Future<Output = Result<(), WsClosed>> + Send + '_>> {
        self.closed.store(true, Ordering::Release);
        Box::pin(async { Ok(()) })
    }
}

#[cfg(test)]
impl RelayConnector for FakeConnector {
    fn connect(&self, url: &str, token: &ServiceToken) -> RelayConnect {
        lock_unpoisoned(&self.observations).push((url.to_owned(), token.as_str().to_owned()));
        let item = lock_unpoisoned(&self.items).pop_front();
        Box::pin(async move {
            match item {
                Some(FakeConnectorItem::Socket(reader, writer)) => Ok((
                    Box::new(reader) as Box<dyn ListenReader>,
                    Box::new(writer) as Box<dyn ListenWriter>,
                )),
                Some(FakeConnectorItem::GatedSocket(gate_rx, reader, writer)) => {
                    let _ = gate_rx.await;
                    Ok((
                        Box::new(reader) as Box<dyn ListenReader>,
                        Box::new(writer) as Box<dyn ListenWriter>,
                    ))
                }
                Some(FakeConnectorItem::Status(status)) => Err(RelayWebSocketError::Status(status)),
                Some(FakeConnectorItem::Transport) | None => Err(RelayWebSocketError::Connection),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::HashSet,
        sync::{Arc, Mutex, atomic::Ordering},
        time::Duration,
    };

    use super::{
        AttemptToken, AttemptTokenSource, FakeConnector, GlobalAdmission, LoopbackConnect,
        LoopbackDialer, RelayClient, RelayClientConfig, RelayConnector, StaticAttemptTokenSource,
        TunnelLifecycle, lock_unpoisoned, prefix_hex, stability_window_reached,
    };
    use bytes::Bytes;
    use tokio::{
        io::{AsyncReadExt, DuplexStream},
        sync::{Notify, oneshot},
        time::timeout,
    };

    use crate::{CallosumEmit, ServiceToken};

    struct Emitter {
        events: Mutex<Vec<(String, serde_json::Value)>>,
        changed: Notify,
    }

    impl Default for Emitter {
        fn default() -> Self {
            Self {
                events: Mutex::new(Vec::new()),
                changed: Notify::new(),
            }
        }
    }

    impl Emitter {
        fn snapshot(&self) -> Vec<(String, serde_json::Value)> {
            match self.events.lock() {
                Ok(events) => events.clone(),
                Err(poisoned) => poisoned.into_inner().clone(),
            }
        }

        async fn wait_for_event(&self, expected: &str) {
            loop {
                let notified = self.changed.notified();
                if self
                    .events
                    .lock()
                    .is_ok_and(|events| events.iter().any(|(event, _)| event == expected))
                {
                    return;
                }
                notified.await;
            }
        }

        async fn wait_for_health_predicate(
            &self,
            predicate: impl Fn(&serde_json::Value) -> bool,
        ) -> serde_json::Value {
            loop {
                let notified = self.changed.notified();
                if let Ok(events) = self.events.lock()
                    && let Some((_, fields)) = events
                        .iter()
                        .rev()
                        .find(|(event, fields)| event == "health" && predicate(fields))
                {
                    return fields.clone();
                }
                notified.await;
            }
        }
    }

    impl CallosumEmit for Emitter {
        fn emit(&self, event: &'static str, fields: serde_json::Value) {
            match self.events.lock() {
                Ok(mut events) => events.push((event.to_owned(), fields)),
                Err(poisoned) => poisoned.into_inner().push((event.to_owned(), fields)),
            }
            self.changed.notify_waiters();
        }
    }

    struct Dialer {
        peer: Mutex<Option<oneshot::Sender<DuplexStream>>>,
    }

    impl Dialer {
        fn new(peer: oneshot::Sender<DuplexStream>) -> Self {
            Self {
                peer: Mutex::new(Some(peer)),
            }
        }
    }

    impl LoopbackDialer for Dialer {
        fn connect(&self) -> LoopbackConnect {
            let (client, peer) = tokio::io::duplex(1024);
            let sender = match self.peer.lock() {
                Ok(mut peer_slot) => peer_slot.take(),
                Err(poisoned) => poisoned.into_inner().take(),
            };
            Box::pin(async move {
                if let Some(sender) = sender {
                    let _ = sender.send(peer);
                }
                Ok(Box::new(client) as Box<dyn super::LoopbackStream>)
            })
        }
    }

    struct ScriptedAttemptTokenSource {
        tokens: Mutex<std::collections::VecDeque<AttemptToken>>,
        calls: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl ScriptedAttemptTokenSource {
        fn new(tokens: Vec<AttemptToken>) -> (Arc<Self>, Arc<std::sync::atomic::AtomicUsize>) {
            let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            (
                Arc::new(Self {
                    tokens: Mutex::new(tokens.into()),
                    calls: Arc::clone(&calls),
                }),
                calls,
            )
        }
    }

    impl AttemptTokenSource for ScriptedAttemptTokenSource {
        fn read_for_attempt(&self) -> AttemptToken {
            self.calls.fetch_add(1, Ordering::SeqCst);
            lock_unpoisoned(&self.tokens)
                .pop_front()
                .unwrap_or(AttemptToken::Missing)
        }
    }

    fn client_config(address: std::net::SocketAddr, token: &str) -> RelayClientConfig {
        let service_token = ServiceToken::new(token.to_owned());
        RelayClientConfig {
            // Effectively never for tests asserting exact event sequences; the
            // heartbeat cadence test shortens these explicitly.
            ping_interval: Duration::from_secs(3600),
            ping_ack_timeout: Duration::from_secs(2),
            ack_stability_window: Duration::from_secs(3600),
            instance_id: "home-instance".to_owned(),
            relay_endpoint: format!("http://{address}"),
            token_source: Arc::new(StaticAttemptTokenSource::new(service_token.clone())),
            service_token,
            dispatch_read_deadline: Duration::from_secs(1),
            global_admission_ceiling: 1,
        }
    }

    fn dummy_addr() -> std::net::SocketAddr {
        "127.0.0.1:9".parse().expect("dummy address")
    }

    #[test]
    fn prefix_logging_is_bounded_hex_not_utf8_or_transport_text() {
        assert_eq!(
            prefix_hex(&Bytes::from_static(&[0, 0xff, 0x16, 0x03])),
            "00ff1603"
        );
    }

    #[test]
    fn listener_stability_uses_the_exact_monotonic_boundary() {
        let first_ack = tokio::time::Instant::now();
        let window = Duration::from_secs(60);

        assert!(!stability_window_reached(
            first_ack,
            first_ack + window - Duration::from_nanos(1),
            window,
        ));
        assert!(stability_window_reached(
            first_ack,
            first_ack + window,
            window,
        ));
    }

    #[test]
    fn global_admission_releases_on_drop_and_explicit_early_release() {
        let gate = Arc::new(crate::RelayAdmissionGate::new(2));
        // Another tunnel's slot: the count can't go below zero, so a slot given
        // back twice only shows while someone else holds one.
        let other = GlobalAdmission::acquire(Arc::clone(&gate));
        assert!(other.is_some());

        let mut guard = GlobalAdmission::acquire(Arc::clone(&gate));
        assert!(guard.is_some());
        assert_eq!(gate.count(), 2);
        if let Some(guard) = guard.as_mut() {
            guard.release();
        }
        assert_eq!(gate.count(), 1);
        drop(guard);
        assert_eq!(gate.count(), 1);

        let guard = GlobalAdmission::acquire(Arc::clone(&gate));
        assert!(guard.is_some());
        assert_eq!(gate.count(), 2);
        drop(guard);
        assert_eq!(gate.count(), 1);

        drop(other);
        assert_eq!(gate.count(), 0);
    }

    #[test]
    fn a_refused_global_admission_leaves_the_held_slot_counted() {
        let gate = Arc::new(crate::RelayAdmissionGate::new(1));
        let held = GlobalAdmission::acquire(Arc::clone(&gate));
        assert!(held.is_some());

        for refusals in 1..=3 {
            assert!(GlobalAdmission::acquire(Arc::clone(&gate)).is_none());
            assert_eq!(gate.count(), 1, "held slots after refusal {refusals}");
            assert_eq!(gate.saturated_count(), refusals);
        }

        drop(held);
        assert_eq!(gate.count(), 0);
        assert!(GlobalAdmission::acquire(Arc::clone(&gate)).is_some());
        assert_eq!(gate.saturated_count(), 3);
    }

    #[tokio::test]
    async fn refused_tunnels_close_and_report_without_freeing_the_held_slot() {
        let connector = FakeConnector::new();
        let sockets = [connector.push_socket(), connector.push_socket()];
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let held = GlobalAdmission::acquire(Arc::clone(&client.inner.admission));
        assert!(held.is_some());

        for (tunnel_id, socket) in ["first", "second"].into_iter().zip(&sockets) {
            let lifecycle = TunnelLifecycle::new(
                client.clone(),
                tunnel_id.to_owned(),
                Arc::clone(&client.inner.in_flight_tunnel_ids),
            );
            client.handle_tunnel(tunnel_id.to_owned(), lifecycle).await;
            assert!(socket.is_closed(), "{tunnel_id} was not closed");
            assert_eq!(client.inner.admission.count(), 1, "after {tunnel_id}");
        }

        let reports: Vec<_> = emitter
            .snapshot()
            .into_iter()
            .filter(|(event, _)| event == "admission_saturated")
            .map(|(_, fields)| fields)
            .collect();
        assert_eq!(
            reports,
            [1, 2].map(
                |count| serde_json::json!({"reason": "relay_admission_saturated", "count": count})
            )
        );
        drop(held);
        assert_eq!(client.inner.admission.count(), 0);
    }

    #[test]
    fn tunnel_lifecycle_drop_releases_its_coalescing_id() -> Result<(), String> {
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new(
            client_config(
                "127.0.0.1:9".parse().map_err(|_| "test address invalid")?,
                "token",
            ),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(peer_sender)),
        );
        let ids = Arc::new(Mutex::new(HashSet::from(["reusable".to_owned()])));
        drop(TunnelLifecycle::new(
            client,
            "reusable".to_owned(),
            Arc::clone(&ids),
        ));

        assert!(!lock_unpoisoned(&ids).contains("reusable"));
        Ok(())
    }

    #[tokio::test]
    async fn stop_race_after_pair_emits_one_terminal_close_and_health() -> Result<(), String> {
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new(
            client_config(
                "127.0.0.1:9".parse().map_err(|_| "test address invalid")?,
                "token",
            ),
            emission,
            Arc::new(Dialer::new(peer_sender)),
        );

        client.emit_tunnel_pair("race");
        client
            .inner
            .accepting_tunnels
            .store(false, std::sync::atomic::Ordering::Release);
        client
            .start_tunnel_after_admission_check("race".to_owned())
            .await;

        assert_eq!(
            emitter.snapshot(),
            vec![
                (
                    "tunnel_pair".to_owned(),
                    serde_json::json!({"tunnel_id": "race"})
                ),
                (
                    "tunnel_close".to_owned(),
                    serde_json::json!({"tunnel_id": "race"})
                ),
                (
                    "health".to_owned(),
                    serde_json::json!({
                        "state": "connecting",
                        "listen_generation": 0,
                        "last_successful_relay_tunnel_at": null,
                        "last_relay_tunnel_error": null,
                        "last_relay_tunnel_error_at": null,
                        "relay_tunnel_error_status": null,
                        "relay_admission_saturated_count": 0,
                        "last_relay_listener_ack_at": null,
                        "last_relay_listener_ack_generation": null,
                    }),
                ),
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn listener_requires_a_matching_pong_before_reporting_connected() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run_once().await })
        };

        let nonce = timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "initial ping was not observed".to_owned())?
            .map_err(|_| "initial ping sender dropped".to_owned())?;
        assert_eq!(nonce.len(), 8);
        let pre_ack = emitter.snapshot();
        assert!(pre_ack.iter().all(|(event, _)| event != "connected"));
        let health = pre_ack
            .iter()
            .rev()
            .find_map(|(event, fields)| (event == "health").then_some(fields))
            .ok_or_else(|| "missing pre-ack health".to_owned())?;
        assert_eq!(health["state"], "connecting");
        assert!(health["last_relay_listener_ack_at"].is_null());
        assert!(health["last_relay_listener_ack_generation"].is_null());

        listen.push_pong(nonce);
        timeout(Duration::from_secs(1), emitter.wait_for_event("connected"))
            .await
            .map_err(|_| "matching pong did not connect listener".to_owned())?;
        let connected_health = emitter
            .snapshot()
            .into_iter()
            .rev()
            .find_map(|(event, fields)| {
                (event == "health" && fields["state"] == "connected").then_some(fields)
            })
            .ok_or_else(|| "missing connected health".to_owned())?;
        assert!(connected_health["last_relay_listener_ack_at"].is_u64());
        assert_eq!(connected_health["last_relay_listener_ack_generation"], 1);

        running.abort();
        let _ = running.await;
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn wrong_pongs_and_control_traffic_do_not_extend_the_ack_deadline() -> Result<(), String>
    {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.ping_ack_timeout = Duration::from_millis(80);
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "initial ping was not observed".to_owned())?
            .map_err(|_| "initial ping sender dropped".to_owned())?;
        for _ in 0..4 {
            tokio::time::advance(Duration::from_millis(40)).await;
            listen.push_pong(Bytes::from_static(b"wrong"));
            listen.push_message(&b"{\"type\":\"ignored\"}"[..]);
        }
        tokio::time::advance(Duration::from_millis(80)).await;
        timeout(
            Duration::from_millis(150),
            emitter.wait_for_event("disconnect"),
        )
        .await
        .map_err(|_| "missed acknowledgement did not disconnect".to_owned())?;
        let events = emitter.snapshot();
        assert_eq!(disconnect_reasons(&events), ["ping_unanswered"]);
        assert!(events.iter().all(|(event, _)| event != "connected"));
        assert!(
            events
                .iter()
                .any(|(event, fields)| { event == "health" && fields["state"] == "reconnecting" })
        );

        run.abort();
        let _ = run.await;
        Ok(())
    }

    #[tokio::test]
    async fn listener_ack_before_stability_window_does_not_reset_backoff() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let mut config = client_config(dummy_addr(), "test-token");
        config.ping_interval = Duration::from_millis(60);
        config.ping_ack_timeout = Duration::from_millis(30);
        config.ack_stability_window = Duration::from_millis(120);
        let client = RelayClient::new_with_connector(
            config,
            Arc::new(Emitter::default()) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run_once().await })
        };
        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "initial ping was not observed".to_owned())?
            .map_err(|_| "initial ping sender dropped".to_owned())?;
        listen.close_read();

        let attempt = timeout(Duration::from_secs(2), running)
            .await
            .map_err(|_| "under-window listener did not end".to_owned())?
            .map_err(|_| "under-window listener task failed".to_owned())?;
        assert!(!attempt.reset_backoff);
        Ok(())
    }

    #[tokio::test]
    async fn continuously_acknowledged_listener_earns_backoff_reset() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let mut config = client_config(dummy_addr(), "test-token");
        config.ping_interval = Duration::from_millis(60);
        config.ping_ack_timeout = Duration::from_millis(30);
        config.ack_stability_window = Duration::from_millis(120);
        let client = RelayClient::new_with_connector(
            config,
            Arc::new(Emitter::default()) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run_once().await })
        };
        for _ in 0..3 {
            timeout(Duration::from_secs(1), listen.answer_one_ping())
                .await
                .map_err(|_| "acknowledged ping was not observed".to_owned())?
                .map_err(|_| "acknowledged ping sender dropped".to_owned())?;
        }
        listen.close_read();

        let attempt = timeout(Duration::from_secs(2), running)
            .await
            .map_err(|_| "acknowledged listener did not end".to_owned())?
            .map_err(|_| "acknowledged listener task failed".to_owned())?;
        assert!(attempt.reset_backoff);
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn replacement_generation_keeps_old_ack_but_stays_connecting_until_its_pong()
    -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut first = connector.push_socket();
        let mut replacement = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), first.answer_one_ping())
            .await
            .map_err(|_| "first generation ping was not observed".to_owned())?
            .map_err(|_| "first generation ping sender dropped".to_owned())?;
        timeout(Duration::from_secs(1), emitter.wait_for_event("connected"))
            .await
            .map_err(|_| "first generation did not connect".to_owned())?;
        first.close_read();
        timeout(Duration::from_secs(3), replacement.recv_ping())
            .await
            .map_err(|_| "replacement generation did not begin".to_owned())?
            .map_err(|_| "replacement signal dropped".to_owned())?;
        let replacement_health = emitter
            .snapshot()
            .into_iter()
            .rev()
            .find_map(|(event, fields)| {
                (event == "health"
                    && fields["listen_generation"] == 2
                    && fields["state"] == "connecting")
                    .then_some(fields)
            })
            .ok_or_else(|| "missing unacknowledged replacement health".to_owned())?;
        assert!(replacement_health["last_relay_listener_ack_at"].is_u64());
        assert_eq!(replacement_health["last_relay_listener_ack_generation"], 1);

        client.stop().await;
        run.abort();
        let _ = run.await;
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn tunnel_offers_coalesce_across_listener_generations() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut first_listen = connector.push_socket();
        let tunnel = connector.push_socket();
        let mut replacement_listen = connector.push_socket();
        let mut extra = connector.push_socket();
        let (peer_sender, mut peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), first_listen.answer_one_ping())
            .await
            .map_err(|_| "first listen ping was not observed".to_owned())?
            .map_err(|_| "first listen ping sender dropped".to_owned())?;
        for _ in 0..2 {
            first_listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"shared\"}"[..]);
        }
        tunnel.push_message(Bytes::from_static(&[0x16, 0x03, 0x01, 0x00]));
        let mut peer = timeout(Duration::from_secs(2), &mut peer_receiver)
            .await
            .map_err(|_| "shared tunnel did not reach loopback".to_owned())?
            .map_err(|_| "loopback peer dropped".to_owned())?;
        let mut prefix = [0_u8; 4];
        peer.read_exact(&mut prefix)
            .await
            .map_err(|_| "loopback prefix read failed".to_owned())?;
        assert_eq!(prefix, [0x16, 0x03, 0x01, 0x00]);
        first_listen.close_read();
        timeout(Duration::from_secs(3), replacement_listen.answer_one_ping())
            .await
            .map_err(|_| "replacement listener did not begin".to_owned())?
            .map_err(|_| "replacement listener ping dropped".to_owned())?;
        replacement_listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"shared\"}"[..]);
        let duplicate_opened = timeout(Duration::from_millis(250), extra.recv_ping())
            .await
            .is_ok();
        assert!(!duplicate_opened, "duplicate offer opened a second tunnel");
        assert_eq!(
            emitter
                .snapshot()
                .iter()
                .filter(|(event, fields)| event == "tunnel_pair" && fields["tunnel_id"] == "shared")
                .count(),
            1
        );

        client.stop().await;
        run.abort();
        let _ = run.await;
        Ok(())
    }

    #[tokio::test]
    async fn listener_dispatches_tls_to_loopback_and_replays_the_peeked_prefix()
    -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let tunnel = connector.push_socket();
        let (peer_sender, mut peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "known-service-token"),
            emission,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen ping was not observed".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        tunnel.push_message(Bytes::from_static(&[0x16, 0x03]));
        tunnel.push_message(Bytes::from_static(&[0x01, 0x00]));

        let mut peer = timeout(Duration::from_secs(2), &mut peer_receiver)
            .await
            .map_err(|_| "loopback dial timed out".to_owned())?
            .map_err(|_| "loopback dial was dropped".to_owned())?;
        let mut received = [0_u8; 4];
        peer.read_exact(&mut received)
            .await
            .map_err(|_| "loopback read failed".to_owned())?;
        assert_eq!(received, [0x16, 0x03, 0x01, 0x00]);
        assert_eq!(client.inner.admission.count(), 0);

        client.stop().await;
        let events_after_stop = emitter.snapshot();
        let tail = events_after_stop
            .get(events_after_stop.len().saturating_sub(4)..)
            .ok_or_else(|| "missing cancelled tunnel event tail".to_owned())?;
        if tail.len() != 4 {
            return Err("cancelled tunnel event tail had an unexpected length".to_owned());
        }
        assert_eq!(
            tail[0],
            (
                "tunnel_close".to_owned(),
                serde_json::json!({"tunnel_id": "tls"})
            )
        );
        assert_eq!(tail[1].0, "health");
        assert_eq!(
            tail[2],
            (
                "disconnect".to_owned(),
                serde_json::json!({"reason": "stopped"})
            )
        );
        assert_eq!(tail[3].0, "health");
        running.abort();
        let _ = running.await;
        Ok(())
    }

    // Falsified by dropping the tunnel as soon as its write half closes: the relay is still
    // sending the dialer's upload, the socket is aborted, and the refusal written just before
    // can be lost on the way to the dialer.
    #[tokio::test(start_paused = true)]
    async fn a_finished_tunnel_reads_on_until_the_relay_closes() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let tunnel = connector.push_socket();
        let (peer_sender, mut peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "known-service-token"),
            emission,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };
        let tunnel_closed = |events: &[(String, serde_json::Value)]| {
            events.iter().any(|(name, _)| name == "tunnel_close")
        };

        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen ping was not observed".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        tunnel.push_message(Bytes::from_static(&[0x16, 0x03, 0x01, 0x00]));
        let peer = timeout(Duration::from_secs(2), &mut peer_receiver)
            .await
            .map_err(|_| "loopback dial timed out".to_owned())?
            .map_err(|_| "loopback dial was dropped".to_owned())?;

        // The journal refuses and hangs up while the dialer is still uploading.
        drop(peer);
        timeout(Duration::from_secs(2), async {
            while !tunnel.is_closed() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .map_err(|_| "the tunnel never closed its write half".to_owned())?;
        tunnel.push_message(Bytes::from_static(b"upload"));
        tokio::time::sleep(Duration::from_millis(300)).await;
        if tunnel_closed(&emitter.snapshot()) {
            return Err("the tunnel was dropped before the relay closed".to_owned());
        }

        tunnel.close_read();
        timeout(Duration::from_secs(1), async {
            while !tunnel_closed(&emitter.snapshot()) {
                emitter.changed.notified().await;
            }
        })
        .await
        .map_err(|_| "the tunnel did not end after the relay closed".to_owned())?;

        client.stop().await;
        running.abort();
        let _ = running.await;
        Ok(())
    }

    #[tokio::test]
    async fn unsupported_prefixes_close_as_the_same_unknown_route() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let tunnel = connector.push_socket();
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "known-service-token"),
            emission,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen ping was not observed".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"unknown\"}"[..]);
        tunnel.push_message(Bytes::from_static(b"RETI"));
        timeout(Duration::from_secs(2), async {
            loop {
                if tunnel.is_closed() {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .map_err(|_| "unknown prefix did not close".to_owned())?;
        assert_eq!(client.inner.admission.count(), 0);
        let formatted = {
            let events = match emitter.events.lock() {
                Ok(events) => events,
                Err(poisoned) => poisoned.into_inner(),
            };
            format!("{events:?}")
        };
        assert!(formatted.contains("52455449"));
        assert!(!formatted.contains("known-service-token"));

        client.stop().await;
        running.abort();
        let _ = running.await;
        Ok(())
    }

    #[tokio::test]
    async fn short_prefix_error_releases_the_global_admission_slot() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let tunnel = connector.push_socket();
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "known-service-token"),
            emission,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen ping was not observed".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        timeout(Duration::from_secs(1), emitter.wait_for_event("connected"))
            .await
            .map_err(|_| "listener did not connect before the short prefix".to_owned())?;
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"short\"}"[..]);
        tunnel.push_message(Bytes::from_static(b"no"));
        tunnel.close_read();
        timeout(
            Duration::from_secs(2),
            emitter.wait_for_event("tunnel_close"),
        )
        .await
        .map_err(|_| "short-prefix tunnel did not finish".to_owned())?;
        {
            let mut tunnels = client.inner.tunnels.lock().await;
            let joined = tunnels.try_join_next();
            assert!(joined.is_some());
        }
        assert_eq!(client.inner.admission.count(), 0);
        let events = emitter.snapshot();
        assert!(events.contains(&(
            "tunnel_pair".to_owned(),
            serde_json::json!({"tunnel_id": "short"}),
        )));
        assert!(events.windows(2).any(|events| {
            events[0]
                == (
                    "tunnel_close".to_owned(),
                    serde_json::json!({"tunnel_id": "short"}),
                )
                && events[1].0 == "health"
        }));

        client.stop().await;
        running.abort();
        let _ = running.await;
        Ok(())
    }

    /// A quiet but acknowledged listener refreshes health at every Ping/Pong.
    #[tokio::test(start_paused = true)]
    async fn a_quiet_connected_listener_keeps_refreshing_its_health_snapshot() -> Result<(), String>
    {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.ping_interval = Duration::from_millis(120);
        config.ping_ack_timeout = Duration::from_millis(40);
        config.ack_stability_window = Duration::from_millis(240);
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        for _ in 0..4 {
            timeout(Duration::from_secs(1), listen.answer_one_ping())
                .await
                .map_err(|_| "quiet listener ping was not observed".to_owned())?
                .map_err(|_| "quiet listener ping sender dropped".to_owned())?;
            tokio::task::yield_now().await;
            tokio::time::advance(Duration::from_millis(120)).await;
        }
        let health_emits = emitter
            .snapshot()
            .into_iter()
            .filter(|(event, _)| event == "health")
            .count();
        run.abort();

        if health_emits < 4 {
            return Err(format!(
                "a quiet connected listener stopped refreshing health: {health_emits} emits"
            ));
        }
        Ok(())
    }

    fn disconnect_reasons(events: &[(String, serde_json::Value)]) -> Vec<String> {
        events
            .iter()
            .filter(|(event, _)| event == "disconnect")
            .map(|(_, fields)| fields["reason"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    fn listen_replacements(events: &[(String, serde_json::Value)]) -> usize {
        events
            .iter()
            .filter(|(event, fields)| {
                event == "listen_replaced" && fields["reason"] == "credential_renewed"
            })
            .count()
    }

    #[tokio::test]
    async fn a_link_the_relay_closes_says_so() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };
        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen websocket did not connect".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        timeout(Duration::from_secs(2), emitter.wait_for_event("connected"))
            .await
            .map_err(|_| "connected event did not arrive".to_owned())?;

        drop(listen);
        timeout(Duration::from_secs(2), emitter.wait_for_event("disconnect"))
            .await
            .map_err(|_| "closing the link did not disconnect".to_owned())?;
        let reasons = disconnect_reasons(&emitter.snapshot());
        run.abort();
        let _ = run.await;
        assert_eq!(reasons.first().map(String::as_str), Some("link_closed"));
        Ok(())
    }

    #[tokio::test]
    async fn stop_emits_final_disconnect_and_health_before_run_task_cancellation()
    -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        let (peer_sender, _peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let emission: Arc<dyn CallosumEmit> = emitter.clone();
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "known-service-token"),
            emission,
            Arc::new(Dialer::new(peer_sender)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        timeout(Duration::from_secs(1), listen.answer_one_ping())
            .await
            .map_err(|_| "listen websocket did not connect".to_owned())?
            .map_err(|_| "listen ping sender dropped".to_owned())?;
        timeout(Duration::from_secs(2), emitter.wait_for_event("connected"))
            .await
            .map_err(|_| "connected event did not arrive".to_owned())?;
        let ack_at = emitter
            .snapshot()
            .into_iter()
            .find_map(|(event, fields)| {
                (event == "health" && fields["state"] == "connected")
                    .then(|| fields["last_relay_listener_ack_at"].as_u64())
                    .flatten()
            })
            .ok_or_else(|| "connected health omitted listener acknowledgement".to_owned())?;

        client.stop().await;
        let events_after_stop = emitter.snapshot();
        let tail = events_after_stop
            .get(events_after_stop.len().saturating_sub(2)..)
            .ok_or_else(|| "missing disconnect event tail".to_owned())?;
        if tail.len() != 2 {
            return Err("disconnect event tail had an unexpected length".to_owned());
        }
        assert_eq!(
            tail[0],
            (
                "disconnect".to_owned(),
                serde_json::json!({"reason": "stopped"})
            )
        );
        assert_eq!(
            tail[1],
            (
                "health".to_owned(),
                serde_json::json!({
                    "state": "reconnecting",
                    "listen_generation": 1,
                    "last_successful_relay_tunnel_at": null,
                    "last_relay_tunnel_error": null,
                    "last_relay_tunnel_error_at": null,
                    "relay_tunnel_error_status": null,
                    "relay_admission_saturated_count": 0,
                    "last_relay_listener_ack_at": ack_at,
                    "last_relay_listener_ack_generation": 1,
                }),
            )
        );
        assert!(!listen.is_closed());

        running.abort();
        let _ = running.await;
        assert_eq!(emitter.snapshot(), events_after_stop);
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn refused_listen_emits_reconnecting_service_token_rejected() -> Result<(), String> {
        let connector = FakeConnector::new();
        connector.push_status(401);
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Under pause, run executes run_once(), fails connect, calls announce_disconnect(),
        // schedules backoff, and hits sleep(delay).
        let reconnecting = emitter
            .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
            .await;
        running.abort();
        let _ = running.await;

        assert_eq!(disconnect_reasons(&emitter.snapshot()), ["connect_failed"]);
        assert_eq!(
            reconnecting["last_relay_tunnel_error"],
            "service_token_rejected"
        );
        assert!(reconnecting["last_relay_tunnel_error_at"].is_u64());
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn listen_and_tunnel_http_status_reasons() -> Result<(), String> {
        // Case 1: Listen 402 -> relay_tunnel_rejected, status 402
        {
            let connector = FakeConnector::new();
            connector.push_status(402);
            let emitter = Arc::new(Emitter::default());
            let client = RelayClient::new_with_connector(
                client_config(dummy_addr(), "test-token"),
                Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
                Arc::new(Dialer::new(oneshot::channel().0)),
                connector,
            );
            let running = {
                let client = client.clone();
                tokio::spawn(async move { client.run().await })
            };
            let reconnecting = emitter
                .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
                .await;
            running.abort();
            let _ = running.await;
            assert_eq!(
                reconnecting["last_relay_tunnel_error"],
                "relay_tunnel_rejected"
            );
            assert_eq!(reconnecting["relay_tunnel_error_status"], 402);
        }

        // Case 2: Listen 404 -> relay_tunnel_rejected, status 404 (not home_missing_mobile)
        {
            let connector = FakeConnector::new();
            connector.push_status(404);
            let emitter = Arc::new(Emitter::default());
            let client = RelayClient::new_with_connector(
                client_config(dummy_addr(), "test-token"),
                Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
                Arc::new(Dialer::new(oneshot::channel().0)),
                connector,
            );
            let running = {
                let client = client.clone();
                tokio::spawn(async move { client.run().await })
            };
            let reconnecting = emitter
                .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
                .await;
            running.abort();
            let _ = running.await;
            assert_eq!(
                reconnecting["last_relay_tunnel_error"],
                "relay_tunnel_rejected"
            );
            assert_eq!(reconnecting["relay_tunnel_error_status"], 404);
        }

        // Case 3: Listen transport failure -> relay_tunnel_unreachable
        {
            let connector = FakeConnector::new();
            connector.push_transport();
            let emitter = Arc::new(Emitter::default());
            let client = RelayClient::new_with_connector(
                client_config(dummy_addr(), "test-token"),
                Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
                Arc::new(Dialer::new(oneshot::channel().0)),
                connector,
            );
            let running = {
                let client = client.clone();
                tokio::spawn(async move { client.run().await })
            };
            let reconnecting = emitter
                .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
                .await;
            running.abort();
            let _ = running.await;
            assert_eq!(
                reconnecting["last_relay_tunnel_error"],
                "relay_tunnel_unreachable"
            );
            assert_eq!(
                reconnecting["relay_tunnel_error_status"],
                serde_json::Value::Null
            );
        }

        // Case 4: Listen connects, tunnel offer, tunnel 404 -> home_missing_mobile
        {
            let connector = FakeConnector::new();
            let listen = connector.push_socket();
            connector.push_status(404);
            let emitter = Arc::new(Emitter::default());
            let client = RelayClient::new_with_connector(
                client_config(dummy_addr(), "test-token"),
                Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
                Arc::new(Dialer::new(oneshot::channel().0)),
                connector,
            );
            let running = {
                let client = client.clone();
                tokio::spawn(async move { client.run().await })
            };
            listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
            let tunnel_err_health = emitter
                .wait_for_health_predicate(|fields| {
                    fields["last_relay_tunnel_error"] == "home_missing_mobile"
                })
                .await;
            running.abort();
            let _ = running.await;
            assert_eq!(
                tunnel_err_health["last_relay_tunnel_error"],
                "home_missing_mobile"
            );
            assert_eq!(
                tunnel_err_health["relay_tunnel_error_status"],
                serde_json::Value::Null
            );
        }
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn second_generation_ack_clears_a_refused_listen() -> Result<(), String> {
        let connector = FakeConnector::new();
        connector.push_status(401);
        let mut second_listen = connector.push_socket();
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Generation 1 fails
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
            .await;

        // Advance 2s to cross reconnect backoff sleep
        tokio::time::advance(Duration::from_secs(2)).await;

        // Generation 2 connects and sends initial ping
        let nonce = timeout(Duration::from_secs(1), second_listen.recv_ping())
            .await
            .map_err(|_| "ping timeout")?
            .map_err(|_| "ping dropped")?;
        second_listen.push_pong(nonce);

        let connected = emitter
            .wait_for_health_predicate(|fields| fields["state"] == "connected")
            .await;
        running.abort();
        let _ = running.await;

        assert_eq!(connected["state"], "connected");
        assert_eq!(
            connected["last_relay_tunnel_error"],
            serde_json::Value::Null
        );
        assert_eq!(
            connected["last_relay_tunnel_error_at"],
            serde_json::Value::Null
        );
        assert_eq!(
            connected["relay_tunnel_error_status"],
            serde_json::Value::Null
        );
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn tunnel_token_rejection_after_upgrade_survives_the_first_ack() -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        connector.push_status(401); // Tunnel connect rejection
        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        let nonce = timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "ping timeout")?
            .map_err(|_| "ping dropped")?;

        // Before answering pong, trigger incoming tunnel offer
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        emitter
            .wait_for_health_predicate(|fields| {
                fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;

        // Now answer pong (first ack)
        listen.push_pong(nonce);
        let connected = emitter
            .wait_for_health_predicate(|fields| fields["state"] == "connected")
            .await;
        running.abort();
        let _ = running.await;

        assert_eq!(
            connected["last_relay_tunnel_error"],
            "service_token_rejected"
        );
        assert!(connected["last_relay_tunnel_error_at"].is_u64());
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn later_generation_ack_clears_an_earlier_token_rejection() -> Result<(), String> {
        let (source, _) = ScriptedAttemptTokenSource::new(vec![
            AttemptToken::Present(ServiceToken::new("token-1".to_owned())), // Gen N listen
            AttemptToken::Present(ServiceToken::new("token-1".to_owned())), // Gen N tunnel
            AttemptToken::Present(ServiceToken::new("token-1".to_owned())), // Gen N+1 listen
            AttemptToken::Present(ServiceToken::new("token-2".to_owned())), // Gen N+2 listen
        ]);

        let connector = FakeConnector::new();
        let mut gen_n_listen = connector.push_socket();
        connector.push_status(401); // Gen N tunnel 401
        connector.push_status(401); // Gen N+1 listen 401
        let mut gen_n2_listen = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.token_source = source;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Gen N ping
        let nonce = timeout(Duration::from_secs(1), gen_n_listen.recv_ping())
            .await
            .map_err(|_| "ping timeout")?
            .map_err(|_| "ping dropped")?;
        gen_n_listen.push_pong(nonce);
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "connected")
            .await;

        // Tunnel offer on Gen N
        gen_n_listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        emitter
            .wait_for_health_predicate(|fields| {
                fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;

        // Drop Gen N listener
        drop(gen_n_listen);
        emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "reconnecting" && fields["listen_generation"] == 1
            })
            .await;

        // Advance 2s to Gen N+1
        tokio::time::advance(Duration::from_secs(2)).await;

        // Gen N+1 fails with 401, goes back to reconnecting
        emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "reconnecting" && fields["listen_generation"] == 2
            })
            .await;

        // Advance 2s to Gen N+2
        tokio::time::advance(Duration::from_secs(2)).await;

        // Gen N+2 connects
        let nonce2 = timeout(Duration::from_secs(1), gen_n2_listen.recv_ping())
            .await
            .map_err(|_| "ping2 timeout")?
            .map_err(|_| "ping2 dropped")?;
        gen_n2_listen.push_pong(nonce2);

        let connected = emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "connected" && fields["listen_generation"] == 3
            })
            .await;
        running.abort();
        let _ = running.await;

        assert_eq!(
            connected["last_relay_tunnel_error"],
            serde_json::Value::Null
        );
        assert_eq!(
            connected["last_relay_tunnel_error_at"],
            serde_json::Value::Null
        );
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn tunnel_token_rejection_after_the_first_ack_survives_a_later_ack() -> Result<(), String>
    {
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();
        connector.push_status(401); // Tunnel 401
        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.ping_interval = Duration::from_millis(100);
        config.ping_ack_timeout = Duration::from_millis(50);
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // First ping
        let nonce1 = timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "ping1 timeout")?
            .map_err(|_| "ping1 dropped")?;
        listen.push_pong(nonce1);
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "connected")
            .await;

        // Trigger tunnel offer and 401 failure
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        emitter
            .wait_for_health_predicate(|fields| {
                fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;

        // Advance to second ping
        tokio::time::advance(Duration::from_millis(100)).await;
        let nonce2 = timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "ping2 timeout")?
            .map_err(|_| "ping2 dropped")?;
        let count_before_pong = emitter.snapshot().len();
        listen.push_pong(nonce2);
        timeout(Duration::from_secs(1), async {
            loop {
                let notified = emitter.changed.notified();
                if emitter.snapshot().len() > count_before_pong {
                    break;
                }
                notified.await;
            }
        })
        .await
        .map_err(|_| "new health event was not emitted after pong".to_owned())?;
        let latest_health = emitter
            .snapshot()
            .into_iter()
            .rev()
            .find_map(|(event, fields)| (event == "health").then_some(fields))
            .ok_or_else(|| "missing health event".to_owned())?;
        running.abort();
        let _ = running.await;

        assert_eq!(
            latest_health["last_relay_tunnel_error"],
            "service_token_rejected"
        );
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn each_listen_attempt_presents_the_token_read_for_that_attempt() -> Result<(), String> {
        let (source, calls) = ScriptedAttemptTokenSource::new(vec![
            AttemptToken::Present(ServiceToken::new("token-1".to_owned())),
            AttemptToken::Present(ServiceToken::new("token-2".to_owned())),
        ]);
        let connector = FakeConnector::new();
        connector.push_status(401);
        let _listen2 = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.token_source = source;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // First attempt fails with 401
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
            .await;

        // Advance 2s to cross backoff sleep
        tokio::time::advance(Duration::from_secs(2)).await;

        emitter
            .wait_for_health_predicate(|fields| fields["listen_generation"] == 2)
            .await;
        running.abort();
        let _ = running.await;

        let obs = connector.observations();
        assert_eq!(obs.len(), 2);
        assert!(!obs[0].0.contains("token-1"));
        assert_eq!(obs[0].1, "token-1");
        assert!(!obs[1].0.contains("token-2"));
        assert_eq!(obs[1].1, "token-2");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn open_listener_presents_a_new_token_on_the_next_tunnel() -> Result<(), String> {
        let (source, _) = ScriptedAttemptTokenSource::new(vec![
            AttemptToken::Present(ServiceToken::new("token-1".to_owned())),
            AttemptToken::Present(ServiceToken::new("token-2".to_owned())),
        ]);
        let connector = FakeConnector::new();
        let listen = connector.push_socket();
        let _tunnel = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.token_source = source;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Generation 1 connects on token-1
        emitter
            .wait_for_health_predicate(|fields| fields["listen_generation"] == 1)
            .await;

        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);

        // Wait for tunnel connect to register in connector
        loop {
            if connector.observations().len() == 2 {
                break;
            }
            tokio::task::yield_now().await;
        }

        running.abort();
        let _ = running.await;

        assert!(!listen.is_closed());
        let obs = connector.observations();
        assert_eq!(obs.len(), 2);
        assert!(obs[0].0.contains("/session/listen"));
        assert!(!obs[0].0.contains("token-1"));
        assert_eq!(obs[0].1, "token-1");
        assert!(obs[1].0.contains("/tunnel/tls"));
        assert!(!obs[1].0.contains("token-2"));
        assert_eq!(obs[1].1, "token-2");
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn missing_and_malformed_token_reads_do_not_reach_the_connector() -> Result<(), String> {
        let (source, _) = ScriptedAttemptTokenSource::new(vec![
            AttemptToken::Missing,
            AttemptToken::Malformed,
            AttemptToken::Present(ServiceToken::new("test-service-token".to_owned())),
            AttemptToken::Missing,
        ]);
        let connector = FakeConnector::new();
        let mut listen = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "test-token");
        config.service_token = ServiceToken::new("seed-token".to_owned());
        config.token_source = source;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Attempt 1: Missing
        emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "reconnecting"
                    && fields["listen_generation"] == 1
                    && fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;
        assert_eq!(connector.observations().len(), 0);

        // Advance 2s to Attempt 2: Malformed
        tokio::time::advance(Duration::from_secs(2)).await;
        emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "reconnecting"
                    && fields["listen_generation"] == 2
                    && fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;
        assert_eq!(connector.observations().len(), 0);

        // Advance 2s to Attempt 3: Present(test-service-token)
        tokio::time::advance(Duration::from_secs(2)).await;
        let nonce = timeout(Duration::from_secs(1), listen.recv_ping())
            .await
            .map_err(|_| "ping timeout")?
            .map_err(|_| "ping dropped")?;
        listen.push_pong(nonce);

        emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "connected" && fields["listen_generation"] == 3
            })
            .await;
        let obs = connector.observations();
        assert_eq!(obs.len(), 1);
        assert_eq!(obs[0].1, "test-service-token");
        assert!(!obs[0].1.contains("seed-token"));

        // Offer tunnel; read is Missing
        listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        let tunnel_missing = emitter
            .wait_for_health_predicate(|fields| {
                fields["listen_generation"] == 3
                    && fields["state"] == "connected"
                    && fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;

        running.abort();
        let _ = running.await;

        assert_eq!(connector.observations().len(), 1);
        assert_eq!(
            tunnel_missing["last_relay_tunnel_error"],
            "service_token_rejected"
        );
        assert_eq!(client.inner.config.service_token.as_str(), "seed-token");
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn next_generation_without_a_listen_refusal_clears_the_token_rejection()
    -> Result<(), String> {
        let connector = FakeConnector::new();
        let mut gen_n_listen = connector.push_socket();
        connector.push_status(401); // Tunnel 401
        let mut gen_n1_listen = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let client = RelayClient::new_with_connector(
            client_config(dummy_addr(), "test-token"),
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            connector,
        );
        let running = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Gen N connects and pongs
        let nonce = timeout(Duration::from_secs(1), gen_n_listen.recv_ping())
            .await
            .map_err(|_| "ping timeout")?
            .map_err(|_| "ping dropped")?;
        gen_n_listen.push_pong(nonce);
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "connected")
            .await;

        // Tunnel offer -> 401
        gen_n_listen.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"tls\"}"[..]);
        emitter
            .wait_for_health_predicate(|fields| {
                fields["last_relay_tunnel_error"] == "service_token_rejected"
            })
            .await;

        // Drop Gen N listener
        drop(gen_n_listen);
        emitter
            .wait_for_health_predicate(|fields| fields["state"] == "reconnecting")
            .await;

        // Advance 2s to Gen N+1
        tokio::time::advance(Duration::from_secs(2)).await;

        let nonce2 = timeout(Duration::from_secs(1), gen_n1_listen.recv_ping())
            .await
            .map_err(|_| "ping2 timeout")?
            .map_err(|_| "ping2 dropped")?;
        gen_n1_listen.push_pong(nonce2);

        let connected = emitter
            .wait_for_health_predicate(|fields| {
                fields["state"] == "connected" && fields["listen_generation"] == 2
            })
            .await;
        running.abort();
        let _ = running.await;

        assert_eq!(
            connected["last_relay_tunnel_error"],
            serde_json::Value::Null
        );
        assert_eq!(
            connected["last_relay_tunnel_error_at"],
            serde_json::Value::Null
        );
        Ok(())
    }

    struct LiveCellTokenSource {
        token: Mutex<AttemptToken>,
    }

    impl LiveCellTokenSource {
        fn new(initial: &str) -> Arc<Self> {
            Arc::new(Self {
                token: Mutex::new(AttemptToken::Present(ServiceToken::new(initial.to_owned()))),
            })
        }

        fn set(&self, next: &str) {
            *self.token.lock().expect("token lock") =
                AttemptToken::Present(ServiceToken::new(next.to_owned()));
        }
    }

    impl AttemptTokenSource for LiveCellTokenSource {
        fn read_for_attempt(&self) -> AttemptToken {
            match &*self.token.lock().expect("token lock") {
                AttemptToken::Present(t) => AttemptToken::Present(t.clone()),
                AttemptToken::Missing => AttemptToken::Missing,
                AttemptToken::Unreadable => AttemptToken::Unreadable,
                AttemptToken::Malformed => AttemptToken::Malformed,
            }
        }

        fn peek_for_rotation(&self) -> Option<AttemptToken> {
            Some(self.read_for_attempt())
        }
    }

    #[tokio::test(start_paused = true)]
    async fn background_token_rotation_rolls_listener_make_before_break_preserving_live_tunnel()
    -> Result<(), String> {
        let source = LiveCellTokenSource::new("cred-v1");
        let connector = FakeConnector::new();
        let mut listen_v1 = connector.push_socket();
        let tunnel = connector.push_socket();
        // Transient 503 failure on first rotation attempt keeps listen_v1 alive.
        connector.push_status(503);
        // 403 surfaces relay_suspended on health while keeping listen_v1 open.
        connector.push_status(403);
        // Next rotation succeeds cleanly with cred-v2.
        let mut listen_v2 = connector.push_socket();

        let (peer_sender, mut peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "cred-v1");
        config.token_source = Arc::clone(&source) as Arc<dyn AttemptTokenSource>;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(peer_sender)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        )
        .with_token_check_interval(Duration::from_millis(200));

        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Gen 1 connects & acknowledges ping.
        let n1 = timeout(Duration::from_secs(1), listen_v1.recv_ping())
            .await
            .map_err(|_| "ping1 timeout")?
            .map_err(|_| "ping1 dropped")?;
        listen_v1.push_pong(n1);
        emitter
            .wait_for_health_predicate(|f| f["state"] == "connected" && f["listen_generation"] == 1)
            .await;

        // Open a live tunnel on gen 1 and verify bytes flow before rotation.
        listen_v1.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"live-t1\"}"[..]);
        tunnel.push_message(Bytes::from_static(&[0x16, 0x03, 0x01, 0x00]));
        let mut peer = timeout(Duration::from_secs(2), &mut peer_receiver)
            .await
            .map_err(|_| "loopback dial timeout")?
            .map_err(|_| "loopback dial dropped")?;
        let mut prefix = [0_u8; 4];
        peer.read_exact(&mut prefix)
            .await
            .map_err(|_| "prefix read failed")?;
        assert_eq!(prefix, [0x16, 0x03, 0x01, 0x00]);

        // Rotate on-disk token to cred-v2: first attempt gets 503 (keeps listen_v1 open).
        source.set("cred-v2");
        tokio::time::advance(Duration::from_millis(250)).await;
        tokio::task::yield_now().await;
        assert!(
            !tunnel.is_closed(),
            "live tunnel must survive transient rotation 503"
        );
        let after_first_503 = connector.observations().len();
        // Backoff prevents 400ms tight spin on the same failed token.
        tokio::time::advance(Duration::from_millis(450)).await;
        tokio::task::yield_now().await;
        assert_eq!(
            connector.observations().len(),
            after_first_503,
            "failed rotation must back off instead of spinning every 400ms"
        );

        // Second attempt gets 403 after ~1s backoff -> surfaces relay_suspended on health while keeping live tunnel.
        tokio::time::advance(Duration::from_secs(2)).await;
        emitter
            .wait_for_health_predicate(|f| f["last_relay_tunnel_error"] == "relay_suspended")
            .await;
        assert!(
            !tunnel.is_closed(),
            "live tunnel stays open until explicitly dropped"
        );

        // Third attempt upgrades listen_v2 seamlessly after ~2s backoff (gen 2) and ack clears relay_suspended.
        tokio::time::advance(Duration::from_secs(4)).await;
        let n2 = timeout(Duration::from_secs(2), listen_v2.recv_ping())
            .await
            .map_err(|_| "ping2 timeout")?
            .map_err(|_| "ping2 dropped")?;
        listen_v2.push_pong(n2);
        let gen2 = emitter
            .wait_for_health_predicate(|f| f["state"] == "connected" && f["listen_generation"] == 2)
            .await;
        assert_eq!(gen2["last_relay_tunnel_error"], serde_json::Value::Null);
        assert_eq!(gen2["last_relay_listener_ack_generation"], 2);

        // Live tunnel still carries bytes after listener rollover and zero disconnect events fired!
        tunnel.push_message(Bytes::from_static(b"after-rollover"));
        let mut after = [0_u8; 14];
        peer.read_exact(&mut after)
            .await
            .map_err(|_| "post-rollover read failed")?;
        assert_eq!(&after, b"after-rollover");
        assert!(
            !emitter
                .snapshot()
                .iter()
                .any(|(event, _)| event == "disconnect"),
            "seamless rollover must not emit false disconnect"
        );
        assert_eq!(listen_replacements(&emitter.snapshot()), 1);

        let obs = connector.observations();
        assert_eq!(obs.last().map(|(_, tok)| tok.as_str()), Some("cred-v2"));

        client.stop().await;
        run.abort();
        let _ = run.await;
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn reconnect_sleep_wakes_immediately_only_when_token_changes() -> Result<(), String> {
        let source = LiveCellTokenSource::new("expired-cred");
        let connector = FakeConnector::new();
        // Repeated 401 failures build up backoff.
        connector.push_status(401);
        connector.push_status(401);
        connector.push_status(401);
        let mut recovered = connector.push_socket();

        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "expired-cred");
        config.token_source = Arc::clone(&source) as Arc<dyn AttemptTokenSource>;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(oneshot::channel().0)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        )
        .with_token_check_interval(Duration::from_millis(200));

        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        // Let 3 failed attempts occur with the SAME token (normal backoff grows past 2s).
        for _ in 0..20 {
            tokio::time::advance(Duration::from_millis(500)).await;
            tokio::task::yield_now().await;
            if connector.observations().len() >= 3 {
                break;
            }
        }
        assert_eq!(
            connector.observations().len(),
            3,
            "same token must not spin every 200ms"
        );

        // Now write a brand-new credential -> must wake on the next 200ms poll tick!
        source.set("fresh-cred");
        tokio::time::advance(Duration::from_millis(250)).await;
        let nonce = timeout(Duration::from_secs(1), recovered.recv_ping())
            .await
            .map_err(|_| "recovered ping timeout")?
            .map_err(|_| "recovered ping dropped")?;
        recovered.push_pong(nonce);
        emitter
            .wait_for_health_predicate(|f| f["state"] == "connected")
            .await;
        assert_eq!(
            connector.observations().last().map(|(_, t)| t.as_str()),
            Some("fresh-cred")
        );

        client.stop().await;
        run.abort();
        let _ = run.await;
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn make_before_break_promotes_inflight_replacement_when_old_socket_closes_first()
    -> Result<(), String> {
        let source = LiveCellTokenSource::new("cred-v1");
        let connector = FakeConnector::new();
        let mut listen_v1 = connector.push_socket();
        let tunnel = connector.push_socket();
        // Replacement listener is gated so old socket Close(1000 "replaced") arrives while
        // the replacement upgrade is still in flight.
        let (release_v2, mut listen_v2) = connector.push_gated_socket();

        let (peer_sender, mut peer_receiver) = oneshot::channel();
        let emitter = Arc::new(Emitter::default());
        let mut config = client_config(dummy_addr(), "cred-v1");
        config.token_source = Arc::clone(&source) as Arc<dyn AttemptTokenSource>;
        let client = RelayClient::new_with_connector(
            config,
            Arc::clone(&emitter) as Arc<dyn CallosumEmit>,
            Arc::new(Dialer::new(peer_sender)),
            Arc::clone(&connector) as Arc<dyn RelayConnector>,
        )
        .with_token_check_interval(Duration::from_millis(200));

        let run = {
            let client = client.clone();
            tokio::spawn(async move { client.run().await })
        };

        let n1 = timeout(Duration::from_secs(2), listen_v1.recv_ping())
            .await
            .map_err(|_| "ping1 timeout")?
            .map_err(|_| "ping1 dropped")?;
        listen_v1.push_pong(n1);
        emitter
            .wait_for_health_predicate(|f| f["state"] == "connected" && f["listen_generation"] == 1)
            .await;

        // Open a live tunnel on listen_v1.
        listen_v1.push_message(&b"{\"type\":\"incoming\",\"tunnel_id\":\"live-race\"}"[..]);
        tunnel.push_message(Bytes::from_static(&[0x16, 0x03, 0x01, 0x00]));
        let mut peer = timeout(Duration::from_secs(2), &mut peer_receiver)
            .await
            .map_err(|_| "loopback dial timeout")?
            .map_err(|_| "loopback dial dropped")?;
        let mut prefix = [0_u8; 4];
        peer.read_exact(&mut prefix)
            .await
            .map_err(|_| "prefix read failed")?;
        assert_eq!(prefix, [0x16, 0x03, 0x01, 0x00]);

        // Rotate token -> pending_rotation starts dialing listen_v2 and blocks on gate.
        source.set("cred-v2");
        tokio::time::advance(Duration::from_millis(250)).await;
        tokio::task::yield_now().await;
        assert_eq!(connector.observations().len(), 3);

        // Relay closes listen_v1 BEFORE listen_v2 completes!
        listen_v1.close_read();
        tokio::task::yield_now().await;

        // Now listen_v2 upgrade resolves -> must be promoted without dropping or emitting disconnect.
        let _ = release_v2.send(());
        let n2 = timeout(Duration::from_secs(2), listen_v2.recv_ping())
            .await
            .map_err(|_| "ping2 timeout")?
            .map_err(|_| "ping2 dropped")?;
        listen_v2.push_pong(n2);
        emitter
            .wait_for_health_predicate(|f| f["state"] == "connected" && f["listen_generation"] == 2)
            .await;

        assert_eq!(
            connector.observations().len(),
            3,
            "must promote the in-flight listen_v2 socket instead of dialing a third socket"
        );
        assert!(
            !emitter
                .snapshot()
                .iter()
                .any(|(event, _)| event == "disconnect"),
            "replacement close race must not emit false disconnect"
        );
        assert_eq!(listen_replacements(&emitter.snapshot()), 1);
        tunnel.push_message(Bytes::from_static(b"still-alive"));
        let mut after = [0_u8; 11];
        peer.read_exact(&mut after)
            .await
            .map_err(|_| "tunnel read after race failed")?;
        assert_eq!(&after, b"still-alive");

        client.stop().await;
        run.abort();
        let _ = run.await;
        Ok(())
    }
}
