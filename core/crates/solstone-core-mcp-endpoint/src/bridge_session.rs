// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded SPL mux session over a completed journal-to-bridge carrier.
//!
//! Stream 1 is private lease control. Only later bridge-opened streams reach
//! the caller, so the control channel has no public byte-stream capability.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use ring::rand::{SecureRandom as _, SystemRandom};
use spl_core::frame::{Frame, RECOMMENDED_CHUNK};
use spl_core::mux::INITIAL_WINDOW;
use spl_home::{HomeError, MuxAcceptor, MuxEvent, MuxLimits, MuxOutput, ResetReason};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{Duration, Instant, sleep, sleep_until, timeout_at};
use tokio_rustls::client::TlsStream;

use crate::McpBridgeCarrierError;
use crate::McpEndpointOwnerContext;
use crate::account_wire::refresh_mcp_bridge_authority;
use crate::bridge_carrier::{BridgeAuthority, BridgeBinding};

const CONTROL_STREAM_ID: u32 = 1;
const PUBLIC_STREAM_CAPACITY: usize = 255;
const MAX_TRACKED_PUBLIC_STREAMS: usize = PUBLIC_STREAM_CAPACITY * 2;
const DRIVER_COMMAND_CAPACITY: usize = 512;
const STREAM_SIGNAL_CAPACITY: usize = 1;
const CARRIER_READ_BYTES: usize = 4_096;
const RENEW_FETCH_LEAD_SECONDS: i64 = 180;
/// When this journal will ANSWER a bridge renewal challenge.
///
/// 🔴 This is deliberately the fetch lead and **not** the bridge's own
/// `RENEWAL_WINDOW` (120s), and the difference is the whole defect this
/// constant exists to prevent. Measured on the deployed endpoint 2026-09-02:
/// with both sides at 120s the two windows were *coincident* rather than
/// nested, so they carried zero tolerance for the fact that each side maps
/// wall-clock seconds onto its own monotonic anchor and rounds to whole
/// seconds. The bridge's challenge therefore landed a hair "early", the
/// journal rejected it, and in-band renewal succeeded **0 times out of 6**.
///
/// 🔒 The receiver must be at least as permissive as the sender. The earliest
/// instant this journal could possibly answer is the instant it fetched a
/// successor authority, so that is the instant from which it accepts a
/// challenge. Any bridge window inside the fetch lead is then nested with room
/// to spare instead of balanced on a shared boundary.
const RENEW_CHALLENGE_LEAD_SECONDS: i64 = RENEW_FETCH_LEAD_SECONDS;
const CONTROL_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_CONTROL_FRAME_BYTES: usize = 65_536 + 4;

const STREAM_LIVE: u8 = 0;
const STREAM_RESET: u8 = 1;
const STREAM_GONE: u8 = 2;

/// An authenticated bridge session. Only bridge-opened public streams emerge.
pub struct McpBridgeSession {
    accepts: AsyncMutex<mpsc::Receiver<McpPublicStream>>,
    commands: mpsc::Sender<DriverCommand>,
    cancel: watch::Sender<bool>,
    driver: JoinHandle<()>,
    renewal: JoinHandle<()>,
}

/// An opaque bounded bidirectional byte stream for one public SPL stream.
pub struct McpPublicStream {
    id: u32,
    signals: mpsc::Receiver<StreamSignal>,
    commands: mpsc::Sender<DriverCommand>,
    command_wakers: Arc<CommandWakers>,
    state: Arc<StreamStatus>,
    read_buffer: VecDeque<u8>,
    read_eof: bool,
    write_shutdown: bool,
}

enum DriverCommand {
    Write { stream_id: u32, bytes: Vec<u8> },
    Wake,
    CloseSession,
}

enum StreamSignal {
    Data(Vec<u8>),
    ReadEof,
    Reset,
    Gone,
}

struct StreamStatus {
    state: AtomicU8,
    outbound_staged: AtomicUsize,
    inbound_buffered: AtomicUsize,
    consumed: AtomicUsize,
    close_requested: AtomicBool,
    cancel_requested: AtomicBool,
    write_waker: Mutex<Option<Waker>>,
}

impl StreamStatus {
    fn new() -> Self {
        Self {
            state: AtomicU8::new(STREAM_LIVE),
            outbound_staged: AtomicUsize::new(0),
            inbound_buffered: AtomicUsize::new(0),
            consumed: AtomicUsize::new(0),
            close_requested: AtomicBool::new(false),
            cancel_requested: AtomicBool::new(false),
            write_waker: Mutex::new(None),
        }
    }

    fn reserve_write(&self, requested: usize, waker: &Waker) -> usize {
        let mut staged = self.outbound_staged.load(Ordering::Acquire);
        loop {
            let available = RECOMMENDED_CHUNK.saturating_sub(staged);
            if available == 0 {
                if let Ok(mut slot) = self.write_waker.lock() {
                    *slot = Some(waker.clone());
                    // Re-check under the same mutex that `wake_writer()` takes:
                    // every state transition (`STREAM_RESET`/`STREAM_GONE`) or
                    // `outbound_staged` release happens-before `wake_writer()`.
                    if self.state.load(Ordering::Acquire) != STREAM_LIVE {
                        *slot = None;
                        return 0;
                    }
                    staged = self.outbound_staged.load(Ordering::Acquire);
                    if RECOMMENDED_CHUNK.saturating_sub(staged) > 0 {
                        *slot = None;
                        continue;
                    }
                }
                return 0;
            }
            let granted = requested.min(available);
            match self.outbound_staged.compare_exchange_weak(
                staged,
                staged + granted,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return granted,
                Err(current) => staged = current,
            }
        }
    }

    fn wake_writer(&self) {
        let waker = self
            .write_waker
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn release_write(&self, bytes: usize) {
        if bytes > 0 {
            self.outbound_staged.fetch_sub(bytes, Ordering::AcqRel);
        }
        self.wake_writer();
    }

    fn record_consumed(&self, bytes: usize) {
        self.inbound_buffered.fetch_sub(bytes, Ordering::AcqRel);
        let _ = self
            .consumed
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |current| {
                current.checked_add(bytes)
            });
    }

    fn take_consumed(&self) -> usize {
        self.consumed.swap(0, Ordering::AcqRel)
    }

    fn reserve_inbound(&self, bytes: usize) -> bool {
        let mut buffered = self.inbound_buffered.load(Ordering::Acquire);
        loop {
            let Some(next) = buffered.checked_add(bytes) else {
                return false;
            };
            if next > INITIAL_WINDOW {
                return false;
            }
            match self.inbound_buffered.compare_exchange_weak(
                buffered,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(current) => buffered = current,
            }
        }
    }
}

/// At most one parked writer per public stream may wait for command capacity.
struct CommandWakers {
    entries: Mutex<Vec<(u32, Waker)>>,
}

impl CommandWakers {
    fn register(&self, stream_id: u32, waker: &Waker) -> bool {
        let Ok(mut entries) = self.entries.lock() else {
            return false;
        };
        if let Some((_, registered)) = entries.iter_mut().find(|(id, _)| *id == stream_id) {
            *registered = waker.clone();
            true
        } else if entries.len() < PUBLIC_STREAM_CAPACITY {
            entries.push((stream_id, waker.clone()));
            true
        } else {
            false
        }
    }

    fn remove(&self, stream_id: u32) {
        let Ok(mut entries) = self.entries.lock() else {
            return;
        };
        if let Some(index) = entries.iter().position(|(id, _)| *id == stream_id) {
            entries.swap_remove(index);
        }
    }

    fn wake_stream(&self, stream_id: u32) {
        let waker = self.entries.lock().ok().and_then(|mut entries| {
            entries
                .iter()
                .position(|(id, _)| *id == stream_id)
                .map(|index| entries.swap_remove(index).1)
        });
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn wake_all(&self) {
        let wakers: Vec<Waker> = match self.entries.lock() {
            Ok(mut entries) => entries.drain(..).map(|(_, waker)| waker).collect(),
            Err(_) => return,
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

struct DriverStream {
    tx: mpsc::Sender<StreamSignal>,
    signals: VecDeque<StreamSignal>,
    state: Arc<StreamStatus>,
    peer_closed: bool,
    local_closed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DriverExitReason {
    ExternalShutdown,
    InternalShutdown,
    CloseCommand,
    CommandChannelClosed,
    LeaseExpired,
    ControlDeadline,
    ControlFrameInvalid,
    ControlClosedOrReset,
    RenewalChannelClosed,
    RenewalMismatch,
    RenewalResponseFailed,
    RenewalAdvanceUnavailable,
    CarrierReadIo,
    CarrierWriteIo,
    CarrierEof,
    MuxFeedError,
    MuxInvariantError,
    StreamCapacityExceeded,
    AcceptQueueUnavailable,
    StagedWriteOverflow,
    ClockMappingFailed,
}

fn log_driver_exit(reason: DriverExitReason) {
    match reason {
        DriverExitReason::ExternalShutdown | DriverExitReason::InternalShutdown => {
            log::info!("mcp bridge session: carrier stopped on shutdown");
        }
        DriverExitReason::CloseCommand | DriverExitReason::CommandChannelClosed => {
            log::info!("mcp bridge session: carrier closed locally");
        }
        DriverExitReason::LeaseExpired => {
            log::warn!("mcp bridge session: bridge lease expired; ending session");
        }
        DriverExitReason::ControlDeadline => {
            log::warn!(
                "mcp bridge session: lease renewal control deadline expired; ending session"
            );
        }
        DriverExitReason::ControlFrameInvalid => {
            log::warn!("mcp bridge session: invalid lease renewal control frame; ending session");
        }
        DriverExitReason::ControlClosedOrReset => {
            log::warn!("mcp bridge session: control stream closed or reset; ending session");
        }
        DriverExitReason::RenewalChannelClosed => {
            log::warn!("mcp bridge session: renewal fetcher exited; ending session");
        }
        DriverExitReason::RenewalMismatch => {
            log::warn!("mcp bridge session: renewal successor mismatched session; ending session");
        }
        DriverExitReason::RenewalResponseFailed => {
            log::warn!("mcp bridge session: renewal response build failed; ending session");
        }
        DriverExitReason::RenewalAdvanceUnavailable => {
            log::warn!("mcp bridge session: renewal advance channel unavailable; ending session");
        }
        DriverExitReason::CarrierReadIo => {
            log::warn!("mcp bridge session: carrier read failed; ending session");
        }
        DriverExitReason::CarrierWriteIo => {
            log::warn!("mcp bridge session: carrier write failed; ending session");
        }
        DriverExitReason::CarrierEof => {
            log::warn!("mcp bridge session: carrier closed by peer; ending session");
        }
        DriverExitReason::MuxFeedError => {
            log::warn!("mcp bridge session: mux framing refused carrier input; ending session");
        }
        DriverExitReason::MuxInvariantError => {
            log::warn!("mcp bridge session: mux invariant refusal; ending session");
        }
        DriverExitReason::StreamCapacityExceeded => {
            log::warn!("mcp bridge session: public stream capacity exceeded; ending session");
        }
        DriverExitReason::AcceptQueueUnavailable => {
            log::warn!(
                "mcp bridge session: public stream accept queue unavailable; ending session"
            );
        }
        DriverExitReason::StagedWriteOverflow => {
            log::warn!("mcp bridge session: staged write exceeded chunk bound; ending session");
        }
        DriverExitReason::ClockMappingFailed => {
            log::warn!("mcp bridge session: lease expiry clock mapping failed; ending session");
        }
    }
}

struct ControlState {
    bytes: Vec<u8>,
    deadline: Option<Instant>,
    response: Option<(Vec<u8>, BridgeAuthority)>,
}

impl ControlState {
    fn append(&mut self, bytes: Vec<u8>, expiry: Instant) -> Result<Option<Vec<u8>>, ()> {
        if self.response.is_some() {
            return Err(());
        }
        if self.bytes.is_empty() {
            self.deadline = Some((Instant::now() + CONTROL_EXCHANGE_TIMEOUT).min(expiry));
        }
        if self.bytes.len().saturating_add(bytes.len()) > MAX_CONTROL_FRAME_BYTES {
            return Err(());
        }
        self.bytes.extend_from_slice(&bytes);
        if self.bytes.len() < 4 {
            return Ok(None);
        }
        let length = u32::from_be_bytes(self.bytes[..4].try_into().map_err(|_| ())?) as usize;
        if length > MAX_CONTROL_FRAME_BYTES - 4 {
            return Err(());
        }
        let total = length + 4;
        if self.bytes.len() < total {
            return Ok(None);
        }
        if self.bytes.len() != total {
            return Err(());
        }
        Ok(Some(std::mem::take(&mut self.bytes)))
    }
}

/// Start the pinned mux session after the first PoP exchange has succeeded.
pub(crate) fn start_bridge_session(
    carrier: TlsStream<tokio::net::TcpStream>,
    authority: BridgeAuthority,
    renewal_owner: McpEndpointOwnerContext,
    external_shutdown: watch::Receiver<bool>,
) -> Result<McpBridgeSession, McpBridgeCarrierError> {
    let acceptor =
        MuxAcceptor::new(MuxLimits::default()).map_err(|_| McpBridgeCarrierError::Pop)?;
    let (accept_tx, accept_rx) = mpsc::channel(PUBLIC_STREAM_CAPACITY);
    let (command_tx, command_rx) = mpsc::channel(DRIVER_COMMAND_CAPACITY);
    let (renewal_tx, renewal_rx) = mpsc::channel(1);
    let (advance_tx, advance_rx) = mpsc::channel(1);
    let (cancel, internal_shutdown) = watch::channel(false);
    let command_wakers = Arc::new(CommandWakers {
        entries: Mutex::new(Vec::with_capacity(PUBLIC_STREAM_CAPACITY)),
    });
    let binding = authority.binding();
    let epoch = MonotonicEpoch::new(jiff::Timestamp::now().as_second());
    let proof_key = renewal_owner.proof_keypair();
    let renewal = tokio::spawn(run_renewal_fetcher(
        renewal_owner,
        binding,
        authority.expires_at(),
        epoch,
        internal_shutdown.clone(),
        renewal_tx,
        advance_rx,
    ));
    let driver_commands = command_tx.clone();
    let driver = tokio::spawn(run_driver(
        carrier,
        acceptor,
        authority,
        epoch,
        accept_tx,
        driver_commands,
        command_rx,
        Arc::clone(&command_wakers),
        external_shutdown,
        internal_shutdown,
        cancel.clone(),
        renewal_rx,
        advance_tx,
        proof_key,
    ));
    Ok(McpBridgeSession {
        accepts: AsyncMutex::new(accept_rx),
        commands: command_tx,
        cancel,
        driver,
        renewal,
    })
}

impl McpBridgeSession {
    /// Wait for the next bridge-opened public stream after private control is live.
    pub async fn accept_public(&self) -> Result<McpPublicStream, McpBridgeCarrierError> {
        self.accepts
            .lock()
            .await
            .recv()
            .await
            .ok_or(McpBridgeCarrierError::Io)
    }

    /// Stop the carrier task and all of its public streams.
    pub async fn shutdown(mut self) -> Result<(), McpBridgeCarrierError> {
        self.cancel.send_replace(true);
        let _ = self.commands.try_send(DriverCommand::CloseSession);
        let deadline = Instant::now() + Duration::from_secs(2);
        match timeout_at(deadline, &mut self.driver).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(McpBridgeCarrierError::Io),
            Err(_) => {
                self.driver.abort();
                let _ = (&mut self.driver).await;
                Err(McpBridgeCarrierError::Io)
            }
        }?;
        match timeout_at(deadline, &mut self.renewal).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(McpBridgeCarrierError::Io),
            Err(_) => {
                self.renewal.abort();
                let _ = (&mut self.renewal).await;
                Err(McpBridgeCarrierError::Io)
            }
        }
    }
}

impl Drop for McpBridgeSession {
    fn drop(&mut self) {
        self.cancel.send_replace(true);
        let _ = self.commands.try_send(DriverCommand::CloseSession);
        self.driver.abort();
        self.renewal.abort();
    }
}

impl McpPublicStream {
    fn new(
        id: u32,
        signals: mpsc::Receiver<StreamSignal>,
        commands: mpsc::Sender<DriverCommand>,
        command_wakers: Arc<CommandWakers>,
        state: Arc<StreamStatus>,
    ) -> Self {
        Self {
            id,
            signals,
            commands,
            command_wakers,
            state,
            read_buffer: VecDeque::new(),
            read_eof: false,
            write_shutdown: false,
        }
    }

    fn stream_error(&self) -> Option<io::Error> {
        match self.state.state.load(Ordering::Acquire) {
            STREAM_RESET => Some(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "stream reset",
            )),
            STREAM_GONE => Some(io::Error::new(io::ErrorKind::BrokenPipe, "carrier closed")),
            _ => None,
        }
    }

    fn read_error(&self) -> Option<io::Error> {
        match self.state.state.load(Ordering::Acquire) {
            STREAM_RESET => Some(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "stream reset",
            )),
            STREAM_GONE => Some(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "carrier closed",
            )),
            _ => None,
        }
    }

    fn wake_driver(&self) {
        let _ = self.commands.try_send(DriverCommand::Wake);
    }
}

impl AsyncRead for McpPublicStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        read_buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            if let Some(error) = self.read_error() {
                self.read_buffer.clear();
                return Poll::Ready(Err(error));
            }
            if !self.read_buffer.is_empty() {
                let count = read_buf.remaining().min(self.read_buffer.len());
                let bytes: Vec<u8> = self.read_buffer.drain(..count).collect();
                read_buf.put_slice(&bytes);
                self.state.record_consumed(count);
                self.wake_driver();
                return Poll::Ready(Ok(()));
            }
            if self.read_eof {
                return Poll::Ready(Ok(()));
            }
            match Pin::new(&mut self.signals).poll_recv(context) {
                Poll::Ready(Some(StreamSignal::Data(bytes))) => self.read_buffer.extend(bytes),
                Poll::Ready(Some(StreamSignal::ReadEof)) => self.read_eof = true,
                Poll::Ready(Some(StreamSignal::Reset)) => {
                    self.read_buffer.clear();
                    self.state.state.store(STREAM_RESET, Ordering::Release);
                }
                Poll::Ready(Some(StreamSignal::Gone)) | Poll::Ready(None) => {
                    self.read_buffer.clear();
                    self.state.state.store(STREAM_GONE, Ordering::Release);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl AsyncWrite for McpPublicStream {
    fn poll_write(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if let Some(error) = this.stream_error() {
            return Poll::Ready(Err(error));
        }
        if this.write_shutdown {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "stream writer closed",
            )));
        }
        if bytes.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let staged = this.state.reserve_write(bytes.len(), context.waker());
        if staged == 0 {
            if let Some(error) = this.stream_error() {
                return Poll::Ready(Err(error));
            }
            return Poll::Pending;
        }
        match this.commands.try_send(DriverCommand::Write {
            stream_id: this.id,
            bytes: bytes[..staged].to_vec(),
        }) {
            Ok(()) => Poll::Ready(Ok(staged)),
            Err(mpsc::error::TrySendError::Full(_)) => {
                this.state.release_write(staged);
                let registered = this.command_wakers.register(this.id, context.waker());
                if let Some(error) = this.stream_error() {
                    this.command_wakers.remove(this.id);
                    return Poll::Ready(Err(error));
                }
                if this.commands.is_closed() {
                    this.command_wakers.remove(this.id);
                    return Poll::Ready(Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "carrier closed",
                    )));
                }
                if !registered || this.commands.capacity() > 0 {
                    if registered {
                        this.command_wakers.remove(this.id);
                    }
                    context.waker().wake_by_ref();
                }
                Poll::Pending
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                this.state.release_write(staged);
                Poll::Ready(Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "carrier closed",
                )))
            }
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.stream_error()
            .map_or(Poll::Ready(Ok(())), |error| Poll::Ready(Err(error)))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Some(error) = this.stream_error() {
            return Poll::Ready(Err(error));
        }
        this.write_shutdown = true;
        this.state.close_requested.store(true, Ordering::Release);
        this.wake_driver();
        Poll::Ready(Ok(()))
    }
}

impl Drop for McpPublicStream {
    fn drop(&mut self) {
        self.command_wakers.remove(self.id);
        if !self.write_shutdown {
            self.state.cancel_requested.store(true, Ordering::Release);
        }
        self.signals.close();
        self.wake_driver();
    }
}

#[derive(Clone, Copy)]
struct MonotonicEpoch {
    wall_anchor: i64,
    monotonic_anchor: Instant,
}

impl MonotonicEpoch {
    fn new(wall_anchor: i64) -> Self {
        Self {
            wall_anchor,
            monotonic_anchor: Instant::now(),
        }
    }

    fn at(self, epoch_seconds: i64) -> Option<Instant> {
        let seconds = epoch_seconds.checked_sub(self.wall_anchor)?;
        if seconds <= 0 {
            return Some(self.monotonic_anchor);
        }
        self.monotonic_anchor
            .checked_add(Duration::from_secs(u64::try_from(seconds).ok()?))
    }
}

enum RenewalUpdate {
    Success(BridgeAuthority),
}

async fn run_renewal_fetcher(
    owner: McpEndpointOwnerContext,
    binding: BridgeBinding,
    mut current_expiry: i64,
    epoch: MonotonicEpoch,
    mut shutdown: watch::Receiver<bool>,
    updates: mpsc::Sender<RenewalUpdate>,
    mut advances: mpsc::Receiver<i64>,
) {
    loop {
        let Some(fetch_at) = epoch.at(current_expiry.saturating_sub(RENEW_FETCH_LEAD_SECONDS))
        else {
            return;
        };
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow_and_update() { return; }
            }
            _ = sleep_until(fetch_at) => {}
        }
        let mut retries = 0u8;
        loop {
            let Some(expiry) = epoch.at(current_expiry) else {
                return;
            };
            if Instant::now() >= expiry || *shutdown.borrow() {
                return;
            }
            let result = refresh_mcp_bridge_authority(&owner, &mut shutdown).await;
            let accepted = match &result {
                Ok(successor) => {
                    let accepted = binding.accepts_successor(successor, current_expiry);
                    if !accepted {
                        // The three binding fields and the expiry ordering are the
                        // only reasons this can fail; none of them is loggable.
                        log::warn!(
                            "mcp bridge lease renewal: the account returned a successor this binding will not accept"
                        );
                    }
                    accepted
                }
                Err(_) => {
                    log::warn!(
                        "mcp bridge lease renewal: could not fetch a successor authority from the account service"
                    );
                    false
                }
            };
            match result {
                Ok(successor) if accepted => {
                    log::info!("mcp bridge lease renewal: successor authority accepted");
                    if updates
                        .send(RenewalUpdate::Success(successor))
                        .await
                        .is_err()
                    {
                        return;
                    }
                    match advances.recv().await {
                        Some(next_expiry) if next_expiry > current_expiry => {
                            current_expiry = next_expiry;
                            break;
                        }
                        _ => return,
                    }
                }
                Err(ref err) => {
                    if let Some((hold, delay)) = crate::bridge_carrier::registration_hold(err) {
                        let next_attempt = jiff::Timestamp::now()
                            + jiff::SignedDuration::try_from(delay)
                                .unwrap_or(jiff::SignedDuration::from_secs(300));
                        crate::owner_state::write_mcp_hold_state(
                            owner.journal_path(),
                            hold,
                            Some(binding.hostname()),
                            ("done", "done", "waiting"),
                            next_attempt,
                        );
                        tokio::select! {
                            changed = shutdown.changed() => {
                                if changed.is_err() || *shutdown.borrow_and_update() { return; }
                            }
                            _ = crate::sme_account_replace::wait_out_hold(
                                owner.journal_path(),
                                hold,
                                delay,
                            ) => {}
                        }
                        continue;
                    }
                }
                _ => {}
            }
            let cap = 1u64 << u32::from(retries.min(3));
            retries = retries.saturating_add(1);
            tokio::select! {
                changed = shutdown.changed() => {
                    if changed.is_err() || *shutdown.borrow_and_update() { return; }
                }
                _ = sleep(renewal_backoff_delay(cap.min(15))) => {}
            }
        }
    }
}

fn renewal_backoff_delay(cap_seconds: u64) -> Duration {
    let mut bytes = [0u8; 8];
    if SystemRandom::new().fill(&mut bytes).is_err() {
        return Duration::from_secs(1);
    }
    Duration::from_secs(1 + u64::from_be_bytes(bytes) % cap_seconds.max(1))
}

#[allow(
    clippy::too_many_arguments,
    reason = "the mux remains in one cancellation-owned task"
)]
async fn run_driver(
    carrier: TlsStream<tokio::net::TcpStream>,
    mut acceptor: MuxAcceptor,
    mut authority: BridgeAuthority,
    epoch: MonotonicEpoch,
    accepts: mpsc::Sender<McpPublicStream>,
    command_tx: mpsc::Sender<DriverCommand>,
    mut commands: mpsc::Receiver<DriverCommand>,
    command_wakers: Arc<CommandWakers>,
    mut external_shutdown: watch::Receiver<bool>,
    mut internal_shutdown: watch::Receiver<bool>,
    cancel: watch::Sender<bool>,
    mut renewals: mpsc::Receiver<RenewalUpdate>,
    advances: mpsc::Sender<i64>,
    proof_key: Arc<ring::signature::Ed25519KeyPair>,
) {
    let (mut reader, mut writer) = tokio::io::split(carrier);
    let mut streams = HashMap::<u32, DriverStream>::new();
    let mut pending_writes = HashMap::<u32, Vec<u8>>::new();
    let mut ready = VecDeque::<u32>::new();
    let mut closing = HashSet::<u32>::new();
    let mut control_open = false;
    let mut control_events = VecDeque::<Vec<u8>>::new();
    let mut control = ControlState {
        bytes: Vec::new(),
        deadline: None,
        response: None,
    };
    let mut successor = None;
    let mut saw_renewal_window_bytes = false;
    let mut bytes = [0u8; CARRIER_READ_BYTES];
    let Some(mut expiry) = epoch.at(authority.expires_at()) else {
        log_driver_exit(DriverExitReason::ClockMappingFailed);
        cancel.send_replace(true);
        commands.close();
        command_wakers.wake_all();
        return;
    };
    log::info!("mcp bridge session: carrier driver started");

    let exit_reason = 'driver: loop {
        let control_deadline = control.deadline.unwrap_or(expiry);
        tokio::select! {
            changed = external_shutdown.changed() => {
                if changed.is_err() || *external_shutdown.borrow_and_update() {
                    break DriverExitReason::ExternalShutdown;
                }
            }
            changed = internal_shutdown.changed() => {
                if changed.is_err() || *internal_shutdown.borrow_and_update() {
                    break DriverExitReason::InternalShutdown;
                }
            }
            _ = sleep_until(expiry) => break DriverExitReason::LeaseExpired,
            _ = sleep_until(control_deadline), if control.deadline.is_some() => {
                break DriverExitReason::ControlDeadline;
            }
            update = renewals.recv() => {
                let Some(RenewalUpdate::Success(candidate)) = update else {
                    break DriverExitReason::RenewalChannelClosed;
                };
                if successor.is_some() || !authority.renewal_matches(&candidate) {
                    break DriverExitReason::RenewalMismatch;
                }
                successor = Some(candidate);
            }
            read = reader.read(&mut bytes) => {
                let Ok(read) = read else {
                    break DriverExitReason::CarrierReadIo;
                };
                // ⚠ Distinguishes "the bridge's challenge never arrived" from
                // "it arrived and the mux did not surface it as control data".
                // ⛔ Recorded here and reported after the `select!`: a `log::`
                // call inside another macro's token stream is not structurally
                // inspectable, so the diagnostic contract rightly refuses one.
                saw_renewal_window_bytes = read > 0
                    && epoch
                        .at(authority
                            .expires_at()
                            .saturating_sub(RENEW_CHALLENGE_LEAD_SECONDS))
                        .is_some_and(|challenge_at| Instant::now() >= challenge_at);
                let output = if read == 0 {
                    acceptor.finish_eof()
                } else {
                    let Ok(output) = acceptor.feed(&bytes[..read]) else {
                        break DriverExitReason::MuxFeedError;
                    };
                    output
                };
                if let Err(reason) = write_output(
                    output,
                    &mut control_open,
                    &mut streams,
                    &mut pending_writes,
                    &mut ready,
                    &mut closing,
                    &accepts,
                    &command_tx,
                    &command_wakers,
                    &mut control_events,
                    &mut writer,
                )
                .await
                {
                    break reason;
                }
                if read == 0 {
                    break DriverExitReason::CarrierEof;
                }
            }
            command = commands.recv() => {
                let Some(command) = command else {
                    break DriverExitReason::CommandChannelClosed;
                };
                command_wakers.wake_all();
                match command {
                    DriverCommand::Write { stream_id, bytes } => {
                        if let Err(reason) = stage_driver_write(
                            &streams,
                            &mut pending_writes,
                            &mut ready,
                            stream_id,
                            bytes,
                        ) {
                            break reason;
                        }
                    }
                    DriverCommand::Wake => {}
                    DriverCommand::CloseSession => break DriverExitReason::CloseCommand,
                }
            }
        }

        if saw_renewal_window_bytes {
            saw_renewal_window_bytes = false;
            log::debug!("mcp bridge lease renewal: carrier bytes read inside the renewal window");
        }

        while let Some(control_bytes) = control_events.pop_front() {
            let challenge_at = epoch
                .at(authority
                    .expires_at()
                    .saturating_sub(RENEW_CHALLENGE_LEAD_SECONDS))
                .unwrap_or(expiry);
            if Instant::now() < challenge_at {
                // ⛔ This used to `break 'driver`, which tore the whole session
                // down — dropping the owner's endpoint entirely — because an
                // authenticated peer was fractionally early. The bounded
                // response is to drop the frame: the bridge's attempt then
                // times out exactly as an unanswered challenge already does,
                // and a working session survives a clock difference.
                log::warn!(
                    "mcp bridge lease renewal: control bytes arrived before this lease's renewal window; frame dropped"
                );
                control.deadline = None;
                continue;
            }
            log::debug!("mcp bridge lease renewal: draining a control event");
            let frame = match control.append(control_bytes, expiry) {
                Ok(frame) => frame,
                Err(()) => {
                    log::warn!(
                        "mcp bridge lease renewal: the challenge frame exceeded its bound; ending the session"
                    );
                    break 'driver DriverExitReason::ControlFrameInvalid;
                }
            };
            let Some(frame) = frame else {
                log::debug!(
                    "mcp bridge lease renewal: control frame still incomplete; waiting for more bytes"
                );
                continue;
            };
            let Some(next) = successor.take() else {
                // No placeholder response and no later response to this challenge.
                // The bridge is now waiting on a reply that will never come, so
                // say so: this is the difference between a renewal that failed
                // and one that was never attempted.
                log::warn!(
                    "mcp bridge lease renewal: a challenge arrived with no successor authority ready; no response will be sent"
                );
                control.deadline = None;
                continue;
            };
            let response = match authority.renewal_response(
                &next,
                proof_key.as_ref(),
                &frame,
                jiff::Timestamp::now().as_second(),
            ) {
                Ok(response) => response,
                Err(_) => {
                    log::warn!(
                        "mcp bridge lease renewal: could not build a renewal response for the challenge; ending the session"
                    );
                    break 'driver DriverExitReason::RenewalResponseFailed;
                }
            };
            log::info!("mcp bridge lease renewal: renewal response staged for the bridge");
            control.response = Some((response, next));
        }

        if let Err(reason) = flush_control_response(
            &mut acceptor,
            &mut authority,
            &mut expiry,
            epoch,
            &mut control,
            &advances,
            &mut control_open,
            &mut streams,
            &mut pending_writes,
            &mut ready,
            &mut closing,
            &accepts,
            &command_tx,
            &command_wakers,
            &mut control_events,
            &mut writer,
        )
        .await
        {
            break reason;
        }

        flush_stream_signals(&mut streams, &pending_writes);

        if let Err(reason) = process_stream_requests(
            &mut acceptor,
            &mut streams,
            &mut pending_writes,
            &mut ready,
            &mut closing,
            &mut control_open,
            &accepts,
            &command_tx,
            &command_wakers,
            &mut control_events,
            &mut writer,
        )
        .await
        {
            break reason;
        }

        if let Err(reason) = flush_ready(
            &mut acceptor,
            &mut streams,
            &mut pending_writes,
            &mut ready,
            &mut closing,
            &mut control_open,
            &accepts,
            &command_tx,
            &command_wakers,
            &mut control_events,
            &mut writer,
        )
        .await
        {
            break reason;
        }

        if let Err(reason) = reclaim_dropped_local_closed(
            &mut acceptor,
            &mut streams,
            &mut pending_writes,
            &mut ready,
            &mut closing,
            &mut control_open,
            &accepts,
            &command_tx,
            &command_wakers,
            &mut control_events,
            &mut writer,
        )
        .await
        {
            break reason;
        }

        reap_completed_streams(&mut streams, &pending_writes, &mut ready, &closing);
    };
    log_driver_exit(exit_reason);
    cancel.send_replace(true);
    commands.close();
    for (_, stream) in streams {
        stream.state.state.store(STREAM_GONE, Ordering::Release);
        stream.state.wake_writer();
        let _ = stream.tx.try_send(StreamSignal::Gone);
    }
    command_wakers.wake_all();
}

fn has_pending_local_close(
    stream: &DriverStream,
    pending_writes: &HashMap<u32, Vec<u8>>,
    stream_id: u32,
) -> bool {
    !stream.local_closed
        && (stream.state.close_requested.load(Ordering::Acquire)
            || stream.state.outbound_staged.load(Ordering::Acquire) > 0
            || pending_writes.contains_key(&stream_id))
}

fn stage_driver_write(
    streams: &HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    stream_id: u32,
    bytes: Vec<u8>,
) -> Result<(), DriverExitReason> {
    let live_writable = streams.get(&stream_id).is_some_and(|stream| {
        stream.state.state.load(Ordering::Acquire) == STREAM_LIVE && !stream.local_closed
    });
    if !live_writable {
        return Ok(());
    }
    if let Some(existing) = pending_writes.get_mut(&stream_id) {
        if existing.len().saturating_add(bytes.len()) > RECOMMENDED_CHUNK {
            return Err(DriverExitReason::StagedWriteOverflow);
        }
        existing.extend_from_slice(&bytes);
        if !ready.contains(&stream_id) {
            ready.push_back(stream_id);
        }
    } else {
        if bytes.len() > RECOMMENDED_CHUNK {
            return Err(DriverExitReason::StagedWriteOverflow);
        }
        pending_writes.insert(stream_id, bytes);
        if !ready.contains(&stream_id) {
            ready.push_back(stream_id);
        }
    }
    Ok(())
}

fn queue_signal(
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &HashMap<u32, Vec<u8>>,
    stream_id: u32,
    signal: StreamSignal,
) {
    let Some(stream) = streams.get_mut(&stream_id) else {
        return;
    };
    if stream.tx.is_closed() {
        stream.signals.clear();
        if !has_pending_local_close(stream, pending_writes, stream_id)
            && !(stream.local_closed && stream.peer_closed)
        {
            stream.state.cancel_requested.store(true, Ordering::Release);
        }
        return;
    }
    if let StreamSignal::Data(bytes) = &signal
        && !stream.state.reserve_inbound(bytes.len())
    {
        stream.state.cancel_requested.store(true, Ordering::Release);
        return;
    }
    if stream.signals.is_empty() {
        match stream.tx.try_send(signal) {
            Ok(()) => {}
            Err(mpsc::error::TrySendError::Full(signal)) => stream.signals.push_back(signal),
            Err(mpsc::error::TrySendError::Closed(_)) => {
                stream.signals.clear();
                if !has_pending_local_close(stream, pending_writes, stream_id)
                    && !(stream.local_closed && stream.peer_closed)
                {
                    stream.state.cancel_requested.store(true, Ordering::Release);
                }
            }
        }
    } else {
        stream.signals.push_back(signal);
    }
}

fn flush_stream_signals(
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &HashMap<u32, Vec<u8>>,
) {
    for (&stream_id, stream) in streams.iter_mut() {
        if stream.tx.is_closed() {
            stream.signals.clear();
            if !has_pending_local_close(stream, pending_writes, stream_id)
                && !(stream.local_closed && stream.peer_closed)
            {
                stream.state.cancel_requested.store(true, Ordering::Release);
            }
            continue;
        }
        while let Some(signal) = stream.signals.pop_front() {
            match stream.tx.try_send(signal) {
                Ok(()) => {}
                Err(mpsc::error::TrySendError::Full(signal)) => {
                    stream.signals.push_front(signal);
                    break;
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    stream.signals.clear();
                    if !has_pending_local_close(stream, pending_writes, stream_id)
                        && !(stream.local_closed && stream.peer_closed)
                    {
                        stream.state.cancel_requested.store(true, Ordering::Release);
                    }
                    break;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn process_stream_requests<W: AsyncWrite + Unpin>(
    acceptor: &mut MuxAcceptor,
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    control_open: &mut bool,
    accepts: &mpsc::Sender<McpPublicStream>,
    command_tx: &mpsc::Sender<DriverCommand>,
    command_wakers: &Arc<CommandWakers>,
    control_events: &mut VecDeque<Vec<u8>>,
    writer: &mut W,
) -> Result<(), DriverExitReason> {
    let stream_ids: Vec<u32> = streams.keys().copied().collect();
    for stream_id in stream_ids {
        let Some((state, peer_closed, local_closed)) = streams.get(&stream_id).map(|stream| {
            (
                Arc::clone(&stream.state),
                stream.peer_closed,
                stream.local_closed,
            )
        }) else {
            continue;
        };
        if state.cancel_requested.swap(false, Ordering::AcqRel) {
            match acceptor.reset(stream_id, ResetReason::Cancel) {
                Ok(output) => {
                    write_output(
                        output,
                        control_open,
                        streams,
                        pending_writes,
                        ready,
                        closing,
                        accepts,
                        command_tx,
                        command_wakers,
                        control_events,
                        writer,
                    )
                    .await?;
                }
                Err(HomeError::Closed) => {}
                Err(_) => return Err(DriverExitReason::MuxInvariantError),
            }
            retire_closed_stream(
                streams,
                pending_writes,
                ready,
                closing,
                command_wakers,
                stream_id,
                0,
            );
            continue;
        }
        let consumed = state.take_consumed();
        if consumed > 0 {
            match acceptor.consume(stream_id, consumed) {
                Ok(output) => {
                    write_output(
                        output,
                        control_open,
                        streams,
                        pending_writes,
                        ready,
                        closing,
                        accepts,
                        command_tx,
                        command_wakers,
                        control_events,
                        writer,
                    )
                    .await?;
                }
                Err(HomeError::Closed) => {
                    if !(peer_closed && local_closed) {
                        retire_closed_stream(
                            streams,
                            pending_writes,
                            ready,
                            closing,
                            command_wakers,
                            stream_id,
                            0,
                        );
                        continue;
                    }
                }
                Err(_) => return Err(DriverExitReason::MuxInvariantError),
            }
        }
        if !local_closed
            && state.close_requested.load(Ordering::Acquire)
            && state.outbound_staged.load(Ordering::Acquire) == 0
            && !pending_writes.contains_key(&stream_id)
        {
            closing.insert(stream_id);
            if !ready.contains(&stream_id) {
                ready.push_back(stream_id);
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn flush_control_response<W: AsyncWrite + Unpin>(
    acceptor: &mut MuxAcceptor,
    authority: &mut BridgeAuthority,
    expiry: &mut Instant,
    epoch: MonotonicEpoch,
    control: &mut ControlState,
    advances: &mpsc::Sender<i64>,
    control_open: &mut bool,
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    accepts: &mpsc::Sender<McpPublicStream>,
    command_tx: &mpsc::Sender<DriverCommand>,
    command_wakers: &Arc<CommandWakers>,
    control_events: &mut VecDeque<Vec<u8>>,
    writer: &mut W,
) -> Result<(), DriverExitReason> {
    let Some((response, next)) = control.response.take() else {
        return Ok(());
    };
    let output = match acceptor.try_send_data(CONTROL_STREAM_ID, response.clone()) {
        Ok(Some(output)) => output,
        Ok(None) => {
            control.response = Some((response, next));
            return Ok(());
        }
        Err(_) => return Err(DriverExitReason::ControlClosedOrReset),
    };
    write_output(
        output,
        control_open,
        streams,
        pending_writes,
        ready,
        closing,
        accepts,
        command_tx,
        command_wakers,
        control_events,
        writer,
    )
    .await?;
    let next_expiry = next.expires_at();
    let Some(next_deadline) = epoch.at(next_expiry) else {
        return Err(DriverExitReason::ClockMappingFailed);
    };
    *authority = next;
    *expiry = next_deadline;
    control.deadline = None;
    if advances.try_send(next_expiry).is_err() {
        return Err(DriverExitReason::RenewalAdvanceUnavailable);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn flush_ready<W: AsyncWrite + Unpin>(
    acceptor: &mut MuxAcceptor,
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    control_open: &mut bool,
    accepts: &mpsc::Sender<McpPublicStream>,
    command_tx: &mpsc::Sender<DriverCommand>,
    command_wakers: &Arc<CommandWakers>,
    control_events: &mut VecDeque<Vec<u8>>,
    writer: &mut W,
) -> Result<(), DriverExitReason> {
    let rounds = ready.len();
    for _ in 0..rounds {
        let Some(stream_id) = ready.pop_front() else {
            break;
        };
        if streams
            .get(&stream_id)
            .is_some_and(|stream| stream.state.state.load(Ordering::Acquire) != STREAM_LIVE)
        {
            if let Some(bytes) = pending_writes.remove(&stream_id)
                && let Some(stream) = streams.get(&stream_id)
            {
                stream.state.release_write(bytes.len());
            }
            closing.remove(&stream_id);
            continue;
        }
        let Some(bytes) = pending_writes.remove(&stream_id) else {
            if closing.remove(&stream_id)
                && streams.get(&stream_id).is_some_and(|stream| {
                    !stream.local_closed
                        && stream.state.outbound_staged.load(Ordering::Acquire) == 0
                })
            {
                match acceptor.close_write(stream_id) {
                    Ok(output) => {
                        if let Some(stream) = streams.get_mut(&stream_id) {
                            stream.local_closed = true;
                            stream.state.close_requested.store(false, Ordering::Release);
                        }
                        write_output(
                            output,
                            control_open,
                            streams,
                            pending_writes,
                            ready,
                            closing,
                            accepts,
                            command_tx,
                            command_wakers,
                            control_events,
                            writer,
                        )
                        .await?;
                    }
                    Err(HomeError::Closed) => {
                        retire_closed_stream(
                            streams,
                            pending_writes,
                            ready,
                            closing,
                            command_wakers,
                            stream_id,
                            0,
                        );
                    }
                    Err(_) => return Err(DriverExitReason::MuxInvariantError),
                }
            }
            continue;
        };
        match acceptor.try_send_data(stream_id, bytes.clone()) {
            Ok(Some(output)) => {
                write_output(
                    output,
                    control_open,
                    streams,
                    pending_writes,
                    ready,
                    closing,
                    accepts,
                    command_tx,
                    command_wakers,
                    control_events,
                    writer,
                )
                .await?;
                let should_close = if let Some(stream) = streams.get(&stream_id) {
                    stream.state.release_write(bytes.len());
                    let closing_now = closing.remove(&stream_id);
                    // Acquire `close_requested` BEFORE `outbound_staged`: `poll_shutdown`
                    // sets `write_shutdown = true` and stores `close_requested = true`
                    // (Release) after the final `poll_write`, so observing `close_requested`
                    // first guarantees `outbound_staged` reflects every staged chunk.
                    !stream.local_closed
                        && (closing_now || stream.state.close_requested.load(Ordering::Acquire))
                        && stream.state.outbound_staged.load(Ordering::Acquire) == 0
                } else {
                    closing.remove(&stream_id);
                    false
                };
                if should_close {
                    match acceptor.close_write(stream_id) {
                        Ok(output) => {
                            if let Some(stream) = streams.get_mut(&stream_id) {
                                stream.local_closed = true;
                                stream.state.close_requested.store(false, Ordering::Release);
                            }
                            write_output(
                                output,
                                control_open,
                                streams,
                                pending_writes,
                                ready,
                                closing,
                                accepts,
                                command_tx,
                                command_wakers,
                                control_events,
                                writer,
                            )
                            .await?;
                        }
                        Err(HomeError::Closed) => {
                            retire_closed_stream(
                                streams,
                                pending_writes,
                                ready,
                                closing,
                                command_wakers,
                                stream_id,
                                0,
                            );
                        }
                        Err(_) => return Err(DriverExitReason::MuxInvariantError),
                    }
                }
            }
            Ok(None) => {
                pending_writes.insert(stream_id, bytes);
                ready.push_back(stream_id);
            }
            Err(HomeError::Closed) => {
                match acceptor.reset(stream_id, ResetReason::Cancel) {
                    Ok(output) => {
                        write_output(
                            output,
                            control_open,
                            streams,
                            pending_writes,
                            ready,
                            closing,
                            accepts,
                            command_tx,
                            command_wakers,
                            control_events,
                            writer,
                        )
                        .await?;
                    }
                    Err(HomeError::Closed) => {}
                    Err(_) => return Err(DriverExitReason::MuxInvariantError),
                }
                retire_closed_stream(
                    streams,
                    pending_writes,
                    ready,
                    closing,
                    command_wakers,
                    stream_id,
                    bytes.len(),
                );
            }
            Err(_) => return Err(DriverExitReason::MuxInvariantError),
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn reclaim_dropped_local_closed<W: AsyncWrite + Unpin>(
    acceptor: &mut MuxAcceptor,
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    control_open: &mut bool,
    accepts: &mpsc::Sender<McpPublicStream>,
    command_tx: &mpsc::Sender<DriverCommand>,
    command_wakers: &Arc<CommandWakers>,
    control_events: &mut VecDeque<Vec<u8>>,
    writer: &mut W,
) -> Result<(), DriverExitReason> {
    let abandoned: Vec<u32> = streams
        .iter()
        .filter_map(|(&stream_id, stream)| {
            (stream.local_closed && !stream.peer_closed && stream.tx.is_closed())
                .then_some(stream_id)
        })
        .collect();
    for stream_id in abandoned {
        match acceptor.reset(stream_id, ResetReason::Cancel) {
            Ok(output) => {
                write_output(
                    output,
                    control_open,
                    streams,
                    pending_writes,
                    ready,
                    closing,
                    accepts,
                    command_tx,
                    command_wakers,
                    control_events,
                    writer,
                )
                .await?;
            }
            Err(HomeError::Closed) => {}
            Err(_) => return Err(DriverExitReason::MuxInvariantError),
        }
        retire_closed_stream(
            streams,
            pending_writes,
            ready,
            closing,
            command_wakers,
            stream_id,
            0,
        );
    }
    Ok(())
}

fn reap_completed_streams(
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &HashSet<u32>,
) {
    let completed: Vec<u32> = streams
        .iter()
        .filter_map(|(&stream_id, stream)| {
            (stream.peer_closed
                && stream.local_closed
                && (stream.signals.is_empty() || stream.tx.is_closed())
                && !pending_writes.contains_key(&stream_id)
                && !closing.contains(&stream_id))
            .then_some(stream_id)
        })
        .collect();
    for stream_id in completed {
        streams.remove(&stream_id);
        ready.retain(|id| *id != stream_id);
    }
}

fn retire_closed_stream(
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    command_wakers: &CommandWakers,
    stream_id: u32,
    staged_bytes: usize,
) {
    let pending_bytes = pending_writes
        .remove(&stream_id)
        .map_or(0, |bytes| bytes.len());
    ready.retain(|id| *id != stream_id);
    closing.remove(&stream_id);
    let Some(stream) = streams.remove(&stream_id) else {
        return;
    };
    stream.state.state.store(STREAM_RESET, Ordering::Release);
    stream.state.release_write(staged_bytes + pending_bytes);
    command_wakers.wake_stream(stream_id);
    let _ = stream.tx.try_send(StreamSignal::Reset);
}

#[allow(clippy::too_many_arguments)]
async fn write_output<W: AsyncWrite + Unpin>(
    output: MuxOutput,
    control_open: &mut bool,
    streams: &mut HashMap<u32, DriverStream>,
    pending_writes: &mut HashMap<u32, Vec<u8>>,
    ready: &mut VecDeque<u32>,
    closing: &mut HashSet<u32>,
    accepts: &mpsc::Sender<McpPublicStream>,
    command_tx: &mpsc::Sender<DriverCommand>,
    command_wakers: &Arc<CommandWakers>,
    control_events: &mut VecDeque<Vec<u8>>,
    writer: &mut W,
) -> Result<(), DriverExitReason> {
    if write_mux_frames(writer, &output.frames).await.is_err() {
        return Err(DriverExitReason::CarrierWriteIo);
    }
    for event in output.events {
        match event {
            MuxEvent::Opened { stream_id } if !*control_open => {
                if stream_id != CONTROL_STREAM_ID {
                    return Err(DriverExitReason::ControlFrameInvalid);
                }
                *control_open = true;
            }
            MuxEvent::Opened { stream_id } => {
                let active_public = streams
                    .values()
                    .filter(|stream| !(stream.peer_closed && stream.local_closed))
                    .count();
                if stream_id == CONTROL_STREAM_ID
                    || active_public >= PUBLIC_STREAM_CAPACITY
                    || streams.len() >= MAX_TRACKED_PUBLIC_STREAMS
                {
                    return Err(DriverExitReason::StreamCapacityExceeded);
                }
                let (tx, rx) = mpsc::channel(STREAM_SIGNAL_CAPACITY);
                let state = Arc::new(StreamStatus::new());
                let handle = McpPublicStream::new(
                    stream_id,
                    rx,
                    command_tx.clone(),
                    Arc::clone(command_wakers),
                    Arc::clone(&state),
                );
                if accepts.try_send(handle).is_err() {
                    return Err(DriverExitReason::AcceptQueueUnavailable);
                }
                streams.insert(
                    stream_id,
                    DriverStream {
                        tx,
                        signals: VecDeque::new(),
                        state,
                        peer_closed: false,
                        local_closed: false,
                    },
                );
            }
            MuxEvent::Data {
                stream_id: CONTROL_STREAM_ID,
                bytes,
            } => {
                let queued = control_events
                    .iter()
                    .try_fold(bytes.len(), |total, pending| {
                        total.checked_add(pending.len())
                    });
                if queued.is_none_or(|total| total > MAX_CONTROL_FRAME_BYTES) {
                    return Err(DriverExitReason::ControlFrameInvalid);
                }
                log::debug!("mcp bridge lease renewal: control bytes received from the bridge");
                control_events.push_back(bytes);
            }
            MuxEvent::ReadClosed {
                stream_id: CONTROL_STREAM_ID,
            }
            | MuxEvent::Reset {
                stream_id: CONTROL_STREAM_ID,
                ..
            } => {
                log::warn!(
                    "mcp bridge lease renewal: the bridge closed or reset the control stream; ending the session"
                );
                return Err(DriverExitReason::ControlClosedOrReset);
            }
            MuxEvent::Data { stream_id, bytes } => queue_signal(
                streams,
                pending_writes,
                stream_id,
                StreamSignal::Data(bytes),
            ),
            MuxEvent::ReadClosed { stream_id } => {
                if let Some(stream) = streams.get_mut(&stream_id) {
                    stream.peer_closed = true;
                }
                queue_signal(streams, pending_writes, stream_id, StreamSignal::ReadEof)
            }
            MuxEvent::Reset { stream_id, .. } => {
                retire_closed_stream(
                    streams,
                    pending_writes,
                    ready,
                    closing,
                    command_wakers,
                    stream_id,
                    0,
                );
            }
            MuxEvent::PeerGone { .. } => {}
        }
    }
    Ok(())
}

async fn write_mux_frames<W: AsyncWrite + Unpin>(
    writer: &mut W,
    frames: &[Frame],
) -> Result<(), McpBridgeCarrierError> {
    for frame in frames {
        let bytes = frame.encode().map_err(|_| McpBridgeCarrierError::Pop)?;
        writer
            .write_all(&bytes)
            .await
            .map_err(|_| McpBridgeCarrierError::Io)?;
    }
    writer.flush().await.map_err(|_| McpBridgeCarrierError::Io)
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use super::*;
    use spl_core::frame::{
        FLAG_CLOSE, FLAG_DATA, FLAG_OPEN, FLAG_RESET, FrameDecoder, RESET_CANCEL,
    };
    use std::sync::atomic::AtomicBool;
    use std::task::{Wake, Waker};

    struct FlagWaker(AtomicBool);

    impl Wake for FlagWaker {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::Release);
        }
    }

    struct DriverHarness {
        acceptor: MuxAcceptor,
        accept_tx: mpsc::Sender<McpPublicStream>,
        accept_rx: mpsc::Receiver<McpPublicStream>,
        command_tx: mpsc::Sender<DriverCommand>,
        command_rx: mpsc::Receiver<DriverCommand>,
        command_wakers: Arc<CommandWakers>,
        writer: Vec<u8>,
        control_open: bool,
        streams: HashMap<u32, DriverStream>,
        pending_writes: HashMap<u32, Vec<u8>>,
        ready: VecDeque<u32>,
        closing: HashSet<u32>,
        control_events: VecDeque<Vec<u8>>,
    }

    impl DriverHarness {
        async fn new_with_control() -> Self {
            let acceptor = MuxAcceptor::new(MuxLimits::default()).expect("default limits work");
            let (accept_tx, accept_rx) = mpsc::channel(PUBLIC_STREAM_CAPACITY);
            let (command_tx, command_rx) = mpsc::channel(DRIVER_COMMAND_CAPACITY);
            let command_wakers = Arc::new(CommandWakers {
                entries: Mutex::new(Vec::new()),
            });
            let mut harness = Self {
                acceptor,
                accept_tx,
                accept_rx,
                command_tx,
                command_rx,
                command_wakers,
                writer: Vec::new(),
                control_open: false,
                streams: HashMap::new(),
                pending_writes: HashMap::new(),
                ready: VecDeque::new(),
                closing: HashSet::new(),
                control_events: VecDeque::new(),
            };
            harness
                .feed_frame(Frame::new(CONTROL_STREAM_ID, FLAG_OPEN, Vec::new()))
                .await
                .expect("control stream opens");
            harness
        }

        async fn feed_frame(&mut self, frame: Frame) -> Result<(), DriverExitReason> {
            let encoded = frame.encode().expect("frame encodes");
            let output = self
                .acceptor
                .feed(&encoded)
                .map_err(|_| DriverExitReason::MuxFeedError)?;
            write_output(
                output,
                &mut self.control_open,
                &mut self.streams,
                &mut self.pending_writes,
                &mut self.ready,
                &mut self.closing,
                &self.accept_tx,
                &self.command_tx,
                &self.command_wakers,
                &mut self.control_events,
                &mut self.writer,
            )
            .await
        }

        async fn open_public(&mut self, stream_id: u32) -> McpPublicStream {
            self.feed_frame(Frame::new(stream_id, FLAG_OPEN, Vec::new()))
                .await
                .expect("public open succeeds");
            let public = self.accept_rx.try_recv().expect("public handle queued");
            assert_eq!(public.id, stream_id);
            public
        }

        fn drain_commands(&mut self) -> Result<(), DriverExitReason> {
            while let Ok(command) = self.command_rx.try_recv() {
                self.command_wakers.wake_all();
                match command {
                    DriverCommand::Write { stream_id, bytes } => {
                        stage_driver_write(
                            &self.streams,
                            &mut self.pending_writes,
                            &mut self.ready,
                            stream_id,
                            bytes,
                        )?;
                    }
                    DriverCommand::Wake => {}
                    DriverCommand::CloseSession => return Err(DriverExitReason::CloseCommand),
                }
            }
            Ok(())
        }

        async fn tick(&mut self) -> Result<(), DriverExitReason> {
            flush_stream_signals(&mut self.streams, &self.pending_writes);
            process_stream_requests(
                &mut self.acceptor,
                &mut self.streams,
                &mut self.pending_writes,
                &mut self.ready,
                &mut self.closing,
                &mut self.control_open,
                &self.accept_tx,
                &self.command_tx,
                &self.command_wakers,
                &mut self.control_events,
                &mut self.writer,
            )
            .await?;
            flush_ready(
                &mut self.acceptor,
                &mut self.streams,
                &mut self.pending_writes,
                &mut self.ready,
                &mut self.closing,
                &mut self.control_open,
                &self.accept_tx,
                &self.command_tx,
                &self.command_wakers,
                &mut self.control_events,
                &mut self.writer,
            )
            .await?;
            reclaim_dropped_local_closed(
                &mut self.acceptor,
                &mut self.streams,
                &mut self.pending_writes,
                &mut self.ready,
                &mut self.closing,
                &mut self.control_open,
                &self.accept_tx,
                &self.command_tx,
                &self.command_wakers,
                &mut self.control_events,
                &mut self.writer,
            )
            .await?;
            reap_completed_streams(
                &mut self.streams,
                &self.pending_writes,
                &mut self.ready,
                &self.closing,
            );
            Ok(())
        }

        fn drain_wire_frames(&mut self) -> Vec<Frame> {
            let mut decoder = FrameDecoder::new();
            let bytes = std::mem::take(&mut self.writer);
            decoder.feed(&bytes);
            decoder.drain().expect("wire frames decode cleanly")
        }
    }

    /// The bridge's own renewal window, mirrored here so this crate can assert
    /// the relationship rather than assume it.
    ///
    /// ⚠ Mirrored rather than imported: this crate does not depend on
    /// `spl-bridge`, and the peer is a separately released binary. That is
    /// exactly why the two constants drifted into coincidence unnoticed —
    /// nothing compared them.
    const BRIDGE_RENEWAL_WINDOW_SECONDS: i64 = 120;

    /// 🔴 The window this journal accepts a challenge in must strictly CONTAIN
    /// the window the bridge sends one in — not merely equal it.
    ///
    /// With both at 120s the two boundaries coincided, and since each side maps
    /// wall-clock seconds onto its own monotonic anchor and rounds to whole
    /// seconds, the bridge's challenge landed fractionally "early" every time.
    /// Measured on the deployed endpoint: in-band renewal succeeded 0 times out
    /// of 6, the lease ran to expiry on every cycle, and the endpoint went dark
    /// for roughly two minutes in every ten with the journal process healthy.
    #[test]
    fn the_accept_window_strictly_contains_the_bridge_send_window() {
        // ✅ `const` blocks: these are compile-time facts, so a violation should
        // fail the BUILD rather than wait for anyone to run the test.
        const {
            assert!(
                RENEW_CHALLENGE_LEAD_SECONDS > BRIDGE_RENEWAL_WINDOW_SECONDS,
                "the journal must start accepting challenges strictly before the bridge starts sending them; equal leads leave zero tolerance for two independent wall-to-monotonic mappings"
            );
        }
        // ⚠ And it may not run ahead of the successor fetch: accepting a
        // challenge this journal cannot yet answer buys nothing.
        const {
            assert!(
                RENEW_CHALLENGE_LEAD_SECONDS <= RENEW_FETCH_LEAD_SECONDS,
                "the accept window may not open before a successor authority could exist"
            );
        }
    }

    fn frame(body: &[u8]) -> Vec<u8> {
        let mut bytes = u32::try_from(body.len())
            .expect("fixture length fits")
            .to_be_bytes()
            .to_vec();
        bytes.extend_from_slice(body);
        bytes
    }

    #[test]
    fn control_frame_is_fragment_bounded_and_has_no_trailing_bytes() {
        let expiry = Instant::now() + Duration::from_secs(30);
        let mut control = ControlState {
            bytes: Vec::new(),
            deadline: None,
            response: None,
        };
        let expected = frame(br#"{"nonce":"fixture"}"#);
        assert!(
            control
                .append(expected[..2].to_vec(), expiry)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            control.append(expected[2..].to_vec(), expiry).unwrap(),
            Some(expected)
        );
        assert!(control.deadline.is_some());
        assert!(
            control
                .append(vec![0; MAX_CONTROL_FRAME_BYTES + 1], expiry)
                .is_err()
        );
        assert!(control.append(vec![0, 0, 0, 1, 0, 1], expiry).is_err());
    }

    #[test]
    fn monotonic_expiry_mapping_uses_its_first_wall_sample_only() {
        let epoch = MonotonicEpoch::new(1_000);
        let expiry = epoch.at(1_120).expect("future expiry maps");
        let later = epoch.at(1_121).expect("later expiry maps");
        assert!(later > expiry);
        assert_eq!(epoch.at(999), Some(epoch.monotonic_anchor));
    }

    #[test]
    fn outbound_staging_never_exceeds_one_recommended_chunk() {
        let status = StreamStatus::new();
        let waker = Waker::noop();
        assert_eq!(
            status.reserve_write(RECOMMENDED_CHUNK + 1, waker),
            RECOMMENDED_CHUNK
        );
        assert_eq!(status.reserve_write(1, waker), 0);
        status.release_write(RECOMMENDED_CHUNK);
        assert_eq!(status.reserve_write(1, waker), 1);
    }

    #[test]
    fn inbound_staging_never_exceeds_the_pinned_receive_window() {
        let status = StreamStatus::new();
        assert!(status.reserve_inbound(INITIAL_WINDOW));
        assert!(!status.reserve_inbound(1));
        status.record_consumed(1);
        assert!(status.reserve_inbound(1));
    }

    #[tokio::test]
    async fn reset_stream_discards_a_staged_write_before_any_data_frame() {
        let mut acceptor = MuxAcceptor::new(MuxLimits::default()).expect("default limits work");
        let (accept_tx, _accept_rx) = mpsc::channel(PUBLIC_STREAM_CAPACITY);
        let (command_tx, _command_rx) = mpsc::channel(DRIVER_COMMAND_CAPACITY);
        let command_wakers = Arc::new(CommandWakers {
            entries: Mutex::new(Vec::new()),
        });
        let state = Arc::new(StreamStatus::new());
        let waker = Waker::noop();
        assert_eq!(state.reserve_write(1, waker), 1);
        state.state.store(STREAM_RESET, Ordering::Release);
        let (tx, _rx) = mpsc::channel(STREAM_SIGNAL_CAPACITY);
        let mut streams = HashMap::from([(
            3,
            DriverStream {
                tx,
                signals: VecDeque::new(),
                state: Arc::clone(&state),
                peer_closed: false,
                local_closed: false,
            },
        )]);
        let mut pending_writes = HashMap::from([(3, vec![7])]);
        let mut ready = VecDeque::from([3]);
        let mut closing = HashSet::new();
        let mut control_open = true;
        let mut control_events = VecDeque::new();
        let (mut writer, _reader) = tokio::io::duplex(1024);

        assert!(
            flush_ready(
                &mut acceptor,
                &mut streams,
                &mut pending_writes,
                &mut ready,
                &mut closing,
                &mut control_open,
                &accept_tx,
                &command_tx,
                &command_wakers,
                &mut control_events,
                &mut writer,
            )
            .await
            .is_ok()
        );
        assert!(pending_writes.is_empty());
        assert_eq!(state.outbound_staged.load(Ordering::Acquire), 0);
    }

    #[tokio::test]
    async fn closed_public_stream_discards_a_racing_staged_write_without_ending_the_carrier() {
        let mut harness = DriverHarness::new_with_control().await;
        let _public3 = harness.open_public(3).await;

        let output = harness
            .acceptor
            .close_write(3)
            .expect("stream three can close");
        write_output(
            output,
            &mut harness.control_open,
            &mut harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            &mut harness.closing,
            &harness.accept_tx,
            &harness.command_tx,
            &harness.command_wakers,
            &mut harness.control_events,
            &mut harness.writer,
        )
        .await
        .expect("close frame writes");
        let state = Arc::clone(&harness.streams.get(&3).expect("stream three").state);
        assert_eq!(state.reserve_write(1, Waker::noop()), 1);
        harness.pending_writes.insert(3, vec![7]);
        harness.ready.push_back(3);

        flush_ready(
            &mut harness.acceptor,
            &mut harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            &mut harness.closing,
            &mut harness.control_open,
            &harness.accept_tx,
            &harness.command_tx,
            &harness.command_wakers,
            &mut harness.control_events,
            &mut harness.writer,
        )
        .await
        .expect("carrier stays live");
        assert!(harness.pending_writes.is_empty());
        assert!(!harness.streams.contains_key(&3));
        assert_eq!(state.outbound_staged.load(Ordering::Acquire), 0);
        assert_eq!(state.state.load(Ordering::Acquire), STREAM_RESET);

        // Stream 5: already fully removed from MuxAcceptor so BOTH try_send_data
        // and follow-up acceptor.reset return HomeError::Closed.
        let _public5 = harness.open_public(5).await;
        let _ = harness
            .acceptor
            .reset(5, ResetReason::Cancel)
            .expect("reset removes stream five");
        let state5 = Arc::clone(&harness.streams.get(&5).expect("stream five").state);
        assert_eq!(state5.reserve_write(3, Waker::noop()), 3);
        harness.pending_writes.insert(5, vec![1, 2, 3]);
        harness.ready.push_back(5);
        harness.closing.insert(5);

        flush_ready(
            &mut harness.acceptor,
            &mut harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            &mut harness.closing,
            &mut harness.control_open,
            &harness.accept_tx,
            &harness.command_tx,
            &harness.command_wakers,
            &mut harness.control_events,
            &mut harness.writer,
        )
        .await
        .expect("carrier stays live when try_send_data and reset both see Closed");
        assert!(harness.pending_writes.is_empty());
        assert!(!harness.streams.contains_key(&5));
        assert!(!harness.closing.contains(&5));
        assert_eq!(state5.outbound_staged.load(Ordering::Acquire), 0);
        assert_eq!(state5.state.load(Ordering::Acquire), STREAM_RESET);

        // Stream 7: already removed from MuxAcceptor with empty pending_writes and
        // closing populated so flush_ready enters acceptor.close_write -> Err(HomeError::Closed).
        let _public7 = harness.open_public(7).await;
        let _ = harness
            .acceptor
            .reset(7, ResetReason::Cancel)
            .expect("reset removes stream seven");
        let state7 = Arc::clone(&harness.streams.get(&7).expect("stream seven").state);
        harness.ready.push_back(7);
        harness.closing.insert(7);

        flush_ready(
            &mut harness.acceptor,
            &mut harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            &mut harness.closing,
            &mut harness.control_open,
            &harness.accept_tx,
            &harness.command_tx,
            &harness.command_wakers,
            &mut harness.control_events,
            &mut harness.writer,
        )
        .await
        .expect("carrier stays live when close_write sees Closed with empty pending_writes");
        assert!(harness.pending_writes.is_empty());
        assert!(!harness.streams.contains_key(&7));
        assert!(!harness.closing.contains(&7));
        assert_eq!(state7.state.load(Ordering::Acquire), STREAM_RESET);

        // Sibling stream 9 still opens cleanly on the same carrier.
        let _public9 = harness.open_public(9).await;
        assert!(harness.streams.contains_key(&9));
    }

    #[tokio::test]
    async fn control_stream_one_is_internal_and_stream_three_is_the_first_public_handle() {
        let mut harness = DriverHarness::new_with_control().await;
        assert!(harness.control_open);
        assert!(harness.accept_rx.try_recv().is_err());

        let public = harness.open_public(3).await;
        assert_eq!(harness.streams.len(), 1);
        assert_eq!(public.id, 3);
    }

    #[tokio::test]
    async fn peer_reset_retires_stream_wakes_parked_writer_and_keeps_carrier_live() {
        let mut harness = DriverHarness::new_with_control().await;
        let mut stream3 = harness.open_public(3).await;
        let mut sibling5 = harness.open_public(5).await;

        // Park a writer on write_waker while pending_writes is still empty (simulating
        // a full chunk sitting in commands not yet moved to pending_writes), and verify
        // STREAM_RESET is already visible at the exact instant the waker fires.
        struct StateObservingWaker {
            woken: AtomicBool,
            state_at_wake: AtomicU8,
            status: Arc<StreamStatus>,
        }
        impl std::task::Wake for StateObservingWaker {
            fn wake(self: Arc<Self>) {
                self.state_at_wake
                    .store(self.status.state.load(Ordering::Acquire), Ordering::Release);
                self.woken.store(true, Ordering::Release);
            }
        }
        let state3 = Arc::clone(&harness.streams.get(&3).expect("stream 3").state);
        let observer = Arc::new(StateObservingWaker {
            woken: AtomicBool::new(false),
            state_at_wake: AtomicU8::new(STREAM_LIVE),
            status: Arc::clone(&state3),
        });
        let waker = Waker::from(Arc::clone(&observer));
        assert_eq!(
            state3.reserve_write(RECOMMENDED_CHUNK, &waker),
            RECOMMENDED_CHUNK
        );
        assert_eq!(state3.reserve_write(1, &waker), 0);
        assert!(!observer.woken.load(Ordering::Acquire));

        harness
            .feed_frame(Frame::reset(3, RESET_CANCEL))
            .await
            .expect("peer reset stays stream-local");

        assert!(!harness.streams.contains_key(&3));
        assert!(
            observer.woken.load(Ordering::Acquire),
            "parked write_waker must wake on MuxEvent::Reset even with empty pending_writes"
        );
        assert_eq!(
            observer.state_at_wake.load(Ordering::Acquire),
            STREAM_RESET,
            "STREAM_RESET must be stored before write_waker is woken"
        );
        // After STREAM_RESET with outbound_staged still full, reserve_write must NOT leave a
        // waker stranded and poll_write must fail immediately with ConnectionReset.
        let late_flag = Arc::new(FlagWaker(AtomicBool::new(false)));
        let late_waker = Waker::from(Arc::clone(&late_flag));
        assert_eq!(state3.reserve_write(1, &late_waker), 0);
        assert!(
            state3.write_waker.lock().expect("lock").is_none(),
            "reserve_write on a reset stream must not park a waker"
        );
        let mut cx = Context::from_waker(&late_waker);
        let write_poll = Pin::new(&mut stream3).poll_write(&mut cx, b"x");
        match write_poll {
            Poll::Ready(Err(err)) => assert_eq!(err.kind(), io::ErrorKind::ConnectionReset),
            other => panic!("expected ConnectionReset on reset stream, got {other:?}"),
        }
        let read_err = stream3
            .read(&mut [0u8; 8])
            .await
            .expect_err("reset stream errors on read");
        assert_eq!(read_err.kind(), io::ErrorKind::ConnectionReset);

        // Dropping stream3 sets cancel_requested and wakes driver; carrier stays live.
        drop(stream3);
        harness.drain_commands().expect("commands drain");
        harness.tick().await.expect("tick survives post-reset drop");

        // Sibling stream 5 remains healthy.
        harness
            .feed_frame(Frame::new(5, FLAG_DATA, b"alive".to_vec()))
            .await
            .expect("sibling data arrives");
        let mut buf = [0u8; 5];
        sibling5.read_exact(&mut buf).await.expect("sibling reads");
        assert_eq!(&buf, b"alive");
    }

    #[tokio::test]
    async fn process_stream_requests_handles_closed_acceptor_on_consume_and_cancel() {
        let mut harness = DriverHarness::new_with_control().await;
        let mut stream3 = harness.open_public(3).await;
        // Peer sends two DATA chunks + CLOSE while stream 3 also closes write half,
        // so MuxAcceptor removes stream 3 while stream.signals still holds queued ReadEof.
        harness
            .feed_frame(Frame::new(3, FLAG_DATA, b"abcd".to_vec()))
            .await
            .expect("chunk 1");
        harness
            .feed_frame(Frame::new(3, FLAG_DATA | FLAG_CLOSE, b"efgh".to_vec()))
            .await
            .expect("chunk 2 + close");
        stream3.shutdown().await.expect("local shutdown");
        harness.drain_commands().expect("drain");
        harness.tick().await.expect("close_write flushes");
        // Stream 3 is now removed from MuxAcceptor (peer_closed && local_closed),
        // yet still tracked in harness.streams because chunk 2 + ReadEof remain queued.
        assert!(harness.streams.contains_key(&3));
        assert!(harness.streams[&3].peer_closed && harness.streams[&3].local_closed);

        // Read first 4 bytes -> sets consumed = 4; process_stream_requests calls
        // acceptor.consume -> Err(HomeError::Closed), must NOT kill carrier or set STREAM_RESET,
        // and flush_stream_signals moves chunk 2 into stream.tx.
        let mut first = [0u8; 4];
        stream3.read_exact(&mut first).await.expect("first 4 bytes");
        assert_eq!(&first, b"abcd");
        harness.drain_commands().expect("drain wake");
        harness
            .tick()
            .await
            .expect("consume on mux-closed draining stream must not end carrier");

        // Remaining bytes + clean EOF still arrive (not ConnectionReset).
        let mut second = [0u8; 4];
        stream3
            .read_exact(&mut second)
            .await
            .expect("second 4 bytes after consume on mux-closed stream");
        assert_eq!(&second, b"efgh");
        harness.drain_commands().expect("drain");
        harness
            .tick()
            .await
            .expect("flush ReadEof and reap completed stream 3");
        assert!(!harness.streams.contains_key(&3));
        assert_eq!(
            stream3
                .read(&mut [0u8; 4])
                .await
                .expect("clean EOF after stream reaped"),
            0
        );

        // Second sub-case: stream 5 removed from MuxAcceptor while still in harness.streams,
        // then cancel_requested fires inside process_stream_requests -> acceptor.reset returns Closed.
        let stream5 = harness.open_public(5).await;
        let _ = harness
            .acceptor
            .reset(5, ResetReason::Cancel)
            .expect("remove stream 5 from acceptor");
        assert!(harness.streams.contains_key(&5));
        drop(stream5); // sets cancel_requested = true
        harness.drain_commands().expect("drain");
        harness
            .tick()
            .await
            .expect("cancel_requested on already-removed acceptor stream must not end carrier");
        assert!(!harness.streams.contains_key(&5));
    }

    #[tokio::test]
    async fn bidirectional_close_both_orderings_deliver_clean_eof_without_duplicate_close() {
        let mut harness = DriverHarness::new_with_control().await;

        // Ordering A: ReadClosed first, then local close_write.
        let mut stream3 = harness.open_public(3).await;
        harness
            .feed_frame(Frame::new(3, FLAG_DATA | FLAG_CLOSE, b"req3".to_vec()))
            .await
            .expect("peer data+close");
        let mut req = [0u8; 4];
        stream3.read_exact(&mut req).await.expect("read req3");
        assert_eq!(&req, b"req3");
        harness.drain_commands().expect("drain wake");
        harness.tick().await.expect("flush ReadEof");
        assert_eq!(stream3.read(&mut [0u8; 4]).await.expect("clean EOF"), 0);
        stream3.write_all(b"resp3").await.expect("write resp3");
        stream3.shutdown().await.expect("shutdown resp3");
        harness.drain_commands().expect("drain");
        harness.tick().await.expect("flush resp3+close");
        assert!(!harness.streams.contains_key(&3));
        let frames = harness.drain_wire_frames();
        assert!(
            frames
                .iter()
                .any(|f| f.stream_id == 3 && f.flags == FLAG_DATA && f.payload == b"resp3")
        );
        assert_eq!(
            frames
                .iter()
                .filter(|f| f.stream_id == 3 && f.flags == FLAG_CLOSE)
                .count(),
            1
        );
        assert!(
            !frames
                .iter()
                .any(|f| f.stream_id == 3 && f.flags == FLAG_RESET)
        );

        // Ordering B: local close_write first, then intervening driver tick + peer Data, then ReadClosed.
        let mut stream5 = harness.open_public(5).await;
        stream5.write_all(b"resp5").await.expect("write resp5");
        stream5.shutdown().await.expect("shutdown resp5");
        harness.drain_commands().expect("drain");
        harness.tick().await.expect("flush resp5+close");
        assert!(harness.streams.contains_key(&5));
        assert!(harness.streams[&5].local_closed);
        assert!(!harness.streams[&5].peer_closed);

        // Intervening driver tick while local_closed && !peer_closed must NOT re-fire close_write.
        harness.tick().await.expect("intervening tick stays clean");
        assert!(harness.streams.contains_key(&5));
        assert_eq!(
            harness.streams[&5].state.state.load(Ordering::Acquire),
            STREAM_LIVE
        );

        // Peer sends Data then ReadClosed.
        harness
            .feed_frame(Frame::new(5, FLAG_DATA, b"tail".to_vec()))
            .await
            .expect("peer data after local close");
        harness.tick().await.expect("tick after peer data");
        harness
            .feed_frame(Frame::new(5, FLAG_CLOSE, Vec::new()))
            .await
            .expect("peer close");
        harness.tick().await.expect("tick while tail still unread");

        let mut tail = [0u8; 4];
        stream5.read_exact(&mut tail).await.expect("read tail");
        assert_eq!(&tail, b"tail");
        harness.drain_commands().expect("drain wake");
        harness
            .tick()
            .await
            .expect("flush ReadEof and reap completed stream 5");
        assert!(!harness.streams.contains_key(&5));
        assert_eq!(
            stream5
                .read(&mut [0u8; 4])
                .await
                .expect("clean EOF on ordering B"),
            0
        );

        let frames = harness.drain_wire_frames();
        assert_eq!(
            frames
                .iter()
                .filter(|f| f.stream_id == 5 && f.flags == FLAG_CLOSE)
                .count(),
            1,
            "close_write must be emitted exactly once"
        );
        assert!(
            !frames
                .iter()
                .any(|f| f.stream_id == 5 && f.flags == FLAG_RESET)
        );
    }

    #[tokio::test]
    async fn poll_shutdown_waits_for_queued_write_before_emitting_close() {
        let mut harness = DriverHarness::new_with_control().await;
        let mut stream3 = harness.open_public(3).await;

        stream3
            .write_all(b"full-response")
            .await
            .expect("stage write");
        stream3.shutdown().await.expect("request close");

        // Run a driver tick BEFORE popping DriverCommand::Write from command_rx
        // (simulating reader.read or another stream waking select! first).
        harness.tick().await.expect("tick while write still queued");
        assert!(
            !harness.streams[&3].local_closed,
            "close_write must wait until outbound_staged == 0"
        );
        assert!(harness.drain_wire_frames().is_empty());

        // Now pop DriverCommand::Write and tick: DATA arrives strictly before CLOSE.
        harness.drain_commands().expect("pop write");
        harness.tick().await.expect("flush write then close");
        assert!(harness.streams[&3].local_closed);
        let frames = harness.drain_wire_frames();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].flags, FLAG_DATA);
        assert_eq!(frames[0].payload, b"full-response");
        assert_eq!(frames[1].flags, FLAG_CLOSE);
    }

    #[tokio::test]
    async fn drop_after_poll_write_and_poll_shutdown_preserves_response_delivery() {
        let mut harness = DriverHarness::new_with_control().await;

        // Sub-case A: OPEN|DATA|CLOSE leaves ReadEof queued in stream.signals behind Data.
        let mut stream3 = harness.open_public(3).await;
        harness
            .feed_frame(Frame::new(3, FLAG_DATA | FLAG_CLOSE, b"get".to_vec()))
            .await
            .expect("peer data+close");
        assert!(!harness.streams[&3].signals.is_empty());
        stream3.write_all(b"http-200-a").await.expect("write a");
        stream3.shutdown().await.expect("shutdown a");
        // Drop immediately before draining ReadEof or flushing writes.
        drop(stream3);
        harness.drain_commands().expect("drain a");
        harness.tick().await.expect("flush a");
        assert!(!harness.streams.contains_key(&3));
        let frames_a = harness.drain_wire_frames();
        assert_eq!(frames_a.len(), 2);
        assert_eq!(frames_a[0].flags, FLAG_DATA);
        assert_eq!(frames_a[0].payload, b"http-200-a");
        assert_eq!(frames_a[1].flags, FLAG_CLOSE);

        // Sub-case B: stream.signals empty at drop time, then peer ReadClosed arrives
        // via queue_signal before flush_ready runs.
        let mut stream5 = harness.open_public(5).await;
        assert!(harness.streams[&5].signals.is_empty());
        stream5.write_all(b"http-200-b").await.expect("write b");
        stream5.shutdown().await.expect("shutdown b");
        drop(stream5);
        // Peer ReadClosed arrives before commands are popped / flush_ready runs.
        harness
            .feed_frame(Frame::new(5, FLAG_CLOSE, Vec::new()))
            .await
            .expect("peer close via queue_signal");
        harness.drain_commands().expect("drain b");
        harness.tick().await.expect("flush b");
        assert!(!harness.streams.contains_key(&5));
        let frames_b = harness.drain_wire_frames();
        assert_eq!(frames_b.len(), 2);
        assert_eq!(frames_b[0].flags, FLAG_DATA);
        assert_eq!(frames_b[0].payload, b"http-200-b");
        assert_eq!(frames_b[1].flags, FLAG_CLOSE);
    }

    #[tokio::test]
    async fn dropped_half_open_and_completed_streams_reap_in_one_tick() {
        let mut harness = DriverHarness::new_with_control().await;

        // Sub-case A: local_closed && !peer_closed with EMPTY stream.signals -> drop emits RESET after CLOSE.
        let mut stream3 = harness.open_public(3).await;
        stream3.write_all(b"body3").await.expect("write 3");
        stream3.shutdown().await.expect("shutdown 3");
        harness.drain_commands().expect("drain 3");
        harness.tick().await.expect("flush 3");
        let pre_frames = harness.drain_wire_frames();
        assert_eq!(pre_frames.len(), 2);
        assert_eq!(pre_frames[1].flags, FLAG_CLOSE);
        assert!(harness.streams[&3].signals.is_empty());
        assert!(harness.streams[&3].local_closed && !harness.streams[&3].peer_closed);

        drop(stream3);
        harness.drain_commands().expect("wake on drop 3");
        harness
            .tick()
            .await
            .expect("reclaim empty-queue dropped half-open stream");
        assert!(!harness.streams.contains_key(&3));
        let post_frames = harness.drain_wire_frames();
        assert_eq!(post_frames.len(), 1);
        assert_eq!(post_frames[0].stream_id, 3);
        assert_eq!(post_frames[0].flags, FLAG_RESET);

        // Sub-case B: local_closed && !peer_closed with NON-EMPTY stream.signals -> same single-tick reclaim.
        let mut stream5 = harness.open_public(5).await;
        harness
            .feed_frame(Frame::new(5, FLAG_DATA, b"d1".to_vec()))
            .await
            .expect("d1");
        harness
            .feed_frame(Frame::new(5, FLAG_DATA, b"d2".to_vec()))
            .await
            .expect("d2 queued in signals");
        assert!(!harness.streams[&5].signals.is_empty());
        stream5.shutdown().await.expect("shutdown 5");
        harness.drain_commands().expect("drain 5");
        harness.tick().await.expect("flush close 5");
        let _ = harness.drain_wire_frames();
        drop(stream5);
        harness.drain_commands().expect("wake 5");
        harness
            .tick()
            .await
            .expect("reclaim queued-signal dropped half-open stream");
        assert!(!harness.streams.contains_key(&5));
        let post_frames5 = harness.drain_wire_frames();
        assert_eq!(post_frames5.len(), 1);
        assert_eq!(post_frames5[0].stream_id, 5);
        assert_eq!(post_frames5[0].flags, FLAG_RESET);

        // Sub-case C: peer_closed && local_closed with ReadEof still queued -> drop closes signals and reaps cleanly in one tick.
        let mut stream7 = harness.open_public(7).await;
        harness
            .feed_frame(Frame::new(7, FLAG_DATA | FLAG_CLOSE, b"d7".to_vec()))
            .await
            .expect("d7+close");
        stream7.shutdown().await.expect("shutdown 7");
        harness.drain_commands().expect("drain 7");
        harness.tick().await.expect("close 7");
        let _ = harness.drain_wire_frames();
        assert!(harness.streams.contains_key(&7));
        assert!(!harness.streams[&7].signals.is_empty());
        drop(stream7);
        assert!(
            harness.streams[&7].tx.is_closed(),
            "Drop must call signals.close() before waking driver"
        );
        harness.drain_commands().expect("wake 7");
        harness
            .tick()
            .await
            .expect("single tick reaps completed stream 7");
        assert!(!harness.streams.contains_key(&7));
        assert!(harness.drain_wire_frames().is_empty());

        // Sub-case D: !peer_closed, write_all + shutdown + drop BEFORE flush_ready ->
        // flush_ready emits DATA then CLOSE (setting local_closed = true), and
        // reclaim_dropped_local_closed emits RESET in the same tick and removes the stream.
        let mut stream9 = harness.open_public(9).await;
        stream9.write_all(b"body9").await.expect("write 9");
        stream9.shutdown().await.expect("shutdown 9");
        drop(stream9);
        harness.drain_commands().expect("drain 9");
        harness
            .tick()
            .await
            .expect("flush_ready + reclaim_dropped_local_closed in one tick");
        assert!(!harness.streams.contains_key(&9));
        let frames9 = harness.drain_wire_frames();
        assert_eq!(frames9.len(), 3);
        assert_eq!(frames9[0].stream_id, 9);
        assert_eq!(frames9[0].flags, FLAG_DATA);
        assert_eq!(frames9[0].payload, b"body9");
        assert_eq!(frames9[1].stream_id, 9);
        assert_eq!(frames9[1].flags, FLAG_CLOSE);
        assert_eq!(frames9[2].stream_id, 9);
        assert_eq!(frames9[2].flags, FLAG_RESET);
    }

    #[tokio::test]
    async fn sequential_and_draining_streams_respect_active_capacity_and_hard_cap() {
        let mut harness = DriverHarness::new_with_control().await;

        // 265 sequential open + bidirectional close cycles never hit PUBLIC_STREAM_CAPACITY (255).
        for i in 0..265u32 {
            let id = 3 + i * 2;
            let mut stream = harness.open_public(id).await;
            harness
                .feed_frame(Frame::new(id, FLAG_CLOSE, Vec::new()))
                .await
                .expect("peer close");
            stream.shutdown().await.expect("local close");
            harness.drain_commands().expect("drain");
            harness.tick().await.expect("reap");
            let _ = harness.drain_wire_frames();
        }
        assert!(harness.streams.is_empty());

        // Hold PUBLIC_STREAM_CAPACITY streams where 1 is mux-closed-but-draining -> opening
        // one more active stream succeeds because active count is PUBLIC_STREAM_CAPACITY - 1.
        let base_id = 3 + 265 * 2;
        let mut held = Vec::new();
        let mut draining = harness.open_public(base_id).await;
        harness
            .feed_frame(Frame::new(base_id, FLAG_DATA | FLAG_CLOSE, b"x".to_vec()))
            .await
            .expect("draining data+close");
        draining.shutdown().await.expect("draining close");
        harness.drain_commands().expect("drain");
        harness.tick().await.expect("close draining");
        let _ = harness.drain_wire_frames();
        assert!(harness.streams.contains_key(&base_id));
        held.push(draining);

        for offset in 1..=(PUBLIC_STREAM_CAPACITY as u32) {
            let id = base_id + offset * 2;
            held.push(harness.open_public(id).await);
        }
        assert_eq!(harness.streams.len(), PUBLIC_STREAM_CAPACITY + 1);

        // Hard upper bound MAX_TRACKED_PUBLIC_STREAMS fails closed.
        let mut next_id = base_id + (PUBLIC_STREAM_CAPACITY as u32 + 1) * 2;
        while harness.streams.len() < MAX_TRACKED_PUBLIC_STREAMS {
            let (tx, _rx) = mpsc::channel(STREAM_SIGNAL_CAPACITY);
            harness.streams.insert(
                next_id,
                DriverStream {
                    tx,
                    signals: VecDeque::new(),
                    state: Arc::new(StreamStatus::new()),
                    peer_closed: true,
                    local_closed: true,
                },
            );
            next_id += 2;
        }
        // Close one active stream in acceptor so MuxAcceptor emits MuxEvent::Opened,
        // exercising write_output's MAX_TRACKED_PUBLIC_STREAMS guard.
        let active_id = base_id + 2;
        let _ = harness.acceptor.reset(active_id, ResetReason::Cancel);
        harness
            .streams
            .get_mut(&active_id)
            .expect("active")
            .peer_closed = true;
        harness
            .streams
            .get_mut(&active_id)
            .expect("active")
            .local_closed = true;
        let err = harness
            .feed_frame(Frame::new(next_id, FLAG_OPEN, Vec::new()))
            .await
            .expect_err("exceeding MAX_TRACKED_PUBLIC_STREAMS must fail closed");
        assert_eq!(err, DriverExitReason::StreamCapacityExceeded);
        drop(held);
    }

    #[tokio::test]
    async fn consecutive_small_writes_coalesce_stale_writes_ignore_and_overflow_fails_closed() {
        let mut harness = DriverHarness::new_with_control().await;
        let mut stream3 = harness.open_public(3).await;

        // Exhaust send credit (INITIAL_WINDOW) so a subsequent write remains in pending_writes.
        let full = vec![b'x'; RECOMMENDED_CHUNK];
        let chunks = INITIAL_WINDOW / RECOMMENDED_CHUNK;
        for _ in 0..chunks {
            stream3.write_all(&full).await.expect("fill window");
            harness.drain_commands().expect("drain");
            harness.tick().await.expect("send chunk");
            let _ = harness.drain_wire_frames();
        }

        // Now send credit is 0: write two consecutive small chunks before credit returns.
        stream3.write_all(b"part1-").await.expect("part1");
        harness.drain_commands().expect("stage part1");
        harness.tick().await.expect("part1 waits for credit");
        assert_eq!(
            harness.pending_writes.get(&3).map(Vec::as_slice),
            Some(b"part1-".as_slice())
        );

        stream3.write_all(b"part2").await.expect("part2");
        harness.drain_commands().expect("coalesce part2");
        assert_eq!(
            harness.pending_writes.get(&3).map(Vec::as_slice),
            Some(b"part1-part2".as_slice())
        );
        assert_eq!(
            harness.ready.iter().filter(|&&id| id == 3).count(),
            1,
            "coalescing must not duplicate stream_id in ready"
        );

        // Grant send credit -> coalesced payload flushes in order and outbound_staged returns to 0.
        harness
            .feed_frame(Frame::window(3, 64))
            .await
            .expect("window credit");
        harness.tick().await.expect("flush coalesced write");
        assert!(harness.pending_writes.is_empty());
        assert_eq!(
            harness.streams[&3]
                .state
                .outbound_staged
                .load(Ordering::Acquire),
            0
        );
        let frames = harness.drain_wire_frames();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].flags, FLAG_DATA);
        assert_eq!(frames[0].payload, b"part1-part2");

        // Exceeding RECOMMENDED_CHUNK fails closed with StagedWriteOverflow.
        harness.pending_writes.insert(3, vec![1; RECOMMENDED_CHUNK]);
        let overflow = stage_driver_write(
            &harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            3,
            vec![2],
        );
        assert_eq!(overflow, Err(DriverExitReason::StagedWriteOverflow));
        harness.pending_writes.clear();
        harness.ready.clear();

        // Stale write for an already-retired stream is ignored cleanly.
        assert!(
            stage_driver_write(
                &harness.streams,
                &mut harness.pending_writes,
                &mut harness.ready,
                999,
                b"stale".to_vec(),
            )
            .is_ok()
        );
        assert!(harness.pending_writes.is_empty());
        assert!(harness.ready.is_empty());
    }

    #[tokio::test]
    async fn mux_invariant_refusal_and_control_close_still_end_carrier() {
        let mut harness = DriverHarness::new_with_control().await;
        let _stream3 = harness.open_public(3).await;
        // Recording more consumed bytes than debited triggers HomeError::Refused -> MuxInvariantError.
        harness.streams[&3]
            .state
            .consumed
            .store(16, Ordering::Release);
        let err = harness
            .tick()
            .await
            .expect_err("over-consume invariant violation must end carrier");
        assert_eq!(err, DriverExitReason::MuxInvariantError);

        // Control stream close and reset both end carrier.
        let mut h_close = DriverHarness::new_with_control().await;
        let err_close = h_close
            .feed_frame(Frame::new(CONTROL_STREAM_ID, FLAG_CLOSE, Vec::new()))
            .await
            .expect_err("control close must end carrier");
        assert_eq!(err_close, DriverExitReason::ControlClosedOrReset);

        let mut h_reset = DriverHarness::new_with_control().await;
        let err_reset = h_reset
            .feed_frame(Frame::reset(CONTROL_STREAM_ID, RESET_CANCEL))
            .await
            .expect_err("control reset must end carrier");
        assert_eq!(err_reset, DriverExitReason::ControlClosedOrReset);
    }

    #[tokio::test]
    async fn flush_ready_defers_close_when_woken_writer_stages_final_chunk_and_shutdown() {
        struct StageFinalChunkOnWake {
            status: Arc<StreamStatus>,
            woken: AtomicBool,
        }
        impl Wake for StageFinalChunkOnWake {
            fn wake(self: Arc<Self>) {
                // Simulate a woken writer immediately staging a final chunk and requesting shutdown.
                assert_eq!(self.status.reserve_write(3, Waker::noop()), 3);
                self.status.close_requested.store(true, Ordering::Release);
                self.woken.store(true, Ordering::Release);
            }
        }

        let mut harness = DriverHarness::new_with_control().await;
        let _stream3 = harness.open_public(3).await;
        let state3 = Arc::clone(&harness.streams[&3].state);
        let hook = Arc::new(StageFinalChunkOnWake {
            status: Arc::clone(&state3),
            woken: AtomicBool::new(false),
        });
        let waker = Waker::from(Arc::clone(&hook));
        assert_eq!(
            state3.reserve_write(RECOMMENDED_CHUNK, &waker),
            RECOMMENDED_CHUNK
        );
        // Park the waker on full outbound_staged.
        assert_eq!(state3.reserve_write(1, &waker), 0);
        harness
            .pending_writes
            .insert(3, vec![b'a'; RECOMMENDED_CHUNK]);
        harness.ready.push_back(3);

        flush_ready(
            &mut harness.acceptor,
            &mut harness.streams,
            &mut harness.pending_writes,
            &mut harness.ready,
            &mut harness.closing,
            &mut harness.control_open,
            &harness.accept_tx,
            &harness.command_tx,
            &harness.command_wakers,
            &mut harness.control_events,
            &mut harness.writer,
        )
        .await
        .expect("flush_ready succeeds");

        assert!(hook.woken.load(Ordering::Acquire));
        assert!(
            !harness.streams[&3].local_closed,
            "flush_ready must not emit FLAG_CLOSE while final chunk is staged"
        );
        assert!(state3.close_requested.load(Ordering::Acquire));
        assert_eq!(state3.outbound_staged.load(Ordering::Acquire), 3);
        let frames = harness.drain_wire_frames();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].flags, FLAG_DATA);
        assert_eq!(frames[0].payload.len(), RECOMMENDED_CHUNK);
    }

    #[tokio::test]
    async fn command_wakers_wake_on_reset_and_carrier_close() {
        struct StateOnWake {
            woken: AtomicBool,
            state_at_wake: AtomicU8,
            status: Arc<StreamStatus>,
        }
        impl Wake for StateOnWake {
            fn wake(self: Arc<Self>) {
                self.state_at_wake
                    .store(self.status.state.load(Ordering::Acquire), Ordering::Release);
                self.woken.store(true, Ordering::Release);
            }
        }

        let mut harness = DriverHarness::new_with_control().await;
        let mut stream3 = harness.open_public(3).await;
        let mut stream5 = harness.open_public(5).await;
        let state3 = Arc::clone(&harness.streams[&3].state);

        // Fill command_tx completely so poll_write hits TrySendError::Full and parks in command_wakers.
        while harness.command_tx.try_send(DriverCommand::Wake).is_ok() {}
        assert_eq!(harness.command_tx.capacity(), 0);

        let observer3 = Arc::new(StateOnWake {
            woken: AtomicBool::new(false),
            state_at_wake: AtomicU8::new(STREAM_LIVE),
            status: Arc::clone(&state3),
        });
        let waker3 = Waker::from(Arc::clone(&observer3));
        let mut cx3 = Context::from_waker(&waker3);
        assert!(matches!(
            Pin::new(&mut stream3).poll_write(&mut cx3, b"abc"),
            Poll::Pending
        ));

        let flag5 = Arc::new(FlagWaker(AtomicBool::new(false)));
        let waker5 = Waker::from(Arc::clone(&flag5));
        let mut cx5 = Context::from_waker(&waker5);
        assert!(matches!(
            Pin::new(&mut stream5).poll_write(&mut cx5, b"def"),
            Poll::Pending
        ));

        // Reset stream 3 -> retire_closed_stream wakes stream 3 in command_wakers with STREAM_RESET set.
        harness
            .feed_frame(Frame::reset(3, RESET_CANCEL))
            .await
            .expect("peer reset stays stream-local");
        assert!(observer3.woken.load(Ordering::Acquire));
        assert_eq!(
            observer3.state_at_wake.load(Ordering::Acquire),
            STREAM_RESET
        );
        assert!(!flag5.0.load(Ordering::Acquire));
        match Pin::new(&mut stream3).poll_write(&mut cx3, b"abc") {
            Poll::Ready(Err(err)) => assert_eq!(err.kind(), io::ErrorKind::ConnectionReset),
            other => panic!("expected ConnectionReset after reset, got {other:?}"),
        }

        // Drop a parked stream -> its command_wakers slot is removed rather than leaked.
        let mut stream7 = harness.open_public(7).await;
        let flag7 = Arc::new(FlagWaker(AtomicBool::new(false)));
        let waker7 = Waker::from(Arc::clone(&flag7));
        let mut cx7 = Context::from_waker(&waker7);
        assert!(matches!(
            Pin::new(&mut stream7).poll_write(&mut cx7, b"ghi"),
            Poll::Pending
        ));
        assert!(
            harness
                .command_wakers
                .entries
                .lock()
                .expect("lock")
                .iter()
                .any(|(id, _)| *id == 7)
        );
        drop(stream7);
        assert!(
            !harness
                .command_wakers
                .entries
                .lock()
                .expect("lock")
                .iter()
                .any(|(id, _)| *id == 7),
            "dropping a parked stream must remove its command_wakers entry"
        );

        // Saturated command_wakers must still self-wake rather than parking permanently.
        let mut stream9 = harness.open_public(9).await;
        {
            let mut entries = harness.command_wakers.entries.lock().expect("lock");
            let mut synthetic_id = 10_001u32;
            while entries.len() < PUBLIC_STREAM_CAPACITY {
                entries.push((synthetic_id, Waker::noop().clone()));
                synthetic_id += 2;
            }
        }
        let flag9 = Arc::new(FlagWaker(AtomicBool::new(false)));
        let waker9 = Waker::from(Arc::clone(&flag9));
        let mut cx9 = Context::from_waker(&waker9);
        assert!(matches!(
            Pin::new(&mut stream9).poll_write(&mut cx9, b"jkl"),
            Poll::Pending
        ));
        assert!(
            flag9.0.load(Ordering::Acquire),
            "when command_wakers is saturated, poll_write must self-wake instead of parking silently"
        );

        // Carrier shutdown closes command channel and wakes remaining command_wakers.
        harness.command_rx.close();
        harness.command_wakers.wake_all();
        assert!(flag5.0.load(Ordering::Acquire));
        match Pin::new(&mut stream5).poll_write(&mut cx5, b"def") {
            Poll::Ready(Err(err)) => assert_eq!(err.kind(), io::ErrorKind::BrokenPipe),
            other => panic!("expected BrokenPipe after carrier close, got {other:?}"),
        }
    }
}
