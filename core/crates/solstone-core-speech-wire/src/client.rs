// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded-timeout, cancellable subprocess client for `solstone-speech-worker`.
//!
//! Security and lifecycle guarantees:
//! - Verifies the installed component manifest, member hashes, and root
//!   disjointness before spawning.
//! - Launches the worker with zero CLI arguments and a cleared environment
//!   (`ORT_DISABLE_TELEMETRY=1`; Windows preserves only `SystemRoot`; `PATH`,
//!   `TEMP`, `TMP`, `LD_*`, `DYLD_*`, and `ORT_DYLIB_PATH` are always omitted).
//! - Uses dedicated stdin writer, stdout frame reader, and bounded stderr
//!   drainer threads so large PCM windows (e.g. 960 KiB) or chatty stderr can
//!   never deadlock pipe buffers.
//! - Enforces a shared atomic response-body ceiling (initialized to `0` before
//!   `ReadyResponse`, then clamped to `limits.max_output_bytes.min(ready.max_output_bytes)`).
//! - Owns an opaque caller-supplied RAII lease `L` (`Option<L>`) and guarantees
//!   that on any error, timeout, cancellation, close, or drop, `stdin_tx` and
//!   `stdout_rx` drop first, the child is killed and unconditionally reaped
//!   (`wait()`), all I/O threads are joined, and `lease` drops strictly AFTER
//!   the worker has exited.
//! - All `Display` errors are strictly content-free (never echoing raw stderr
//!   or worker-supplied `ErrorResponse.message` strings).

use std::fmt;
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::component::{
    ComponentVerifyError, SpeechComponentManifest, VerifiedComponent, verify_disjoint_roots,
    verify_installed_component,
};
use crate::frame::{
    DEFAULT_MAX_OUTPUT_BYTES, Frame, FrameError, MAX_REQUEST_BODY_BYTES, MessageKind, SAMPLE_RATE,
    encode_pcm_f32le, read_frame_checked, write_frame,
};
use crate::protocol::{
    CloseRequest, DecodePayload, DecodeRequest, DecodeResponseHeader, ErrorCode, ErrorResponse,
    OpenRequest, ReadyResponse, validate_decode_payload, validate_open_request,
    validate_ready_response_with_cap,
};

const POLL_SLICE: Duration = Duration::from_millis(25);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpeechWorkerLimits {
    pub startup_timeout: Duration,
    pub decode_timeout: Duration,
    pub shutdown_timeout: Duration,
    pub max_output_bytes: usize,
    pub max_stderr_bytes: usize,
}

impl Default for SpeechWorkerLimits {
    fn default() -> Self {
        Self {
            startup_timeout: Duration::from_secs(30),
            decode_timeout: Duration::from_secs(60),
            shutdown_timeout: Duration::from_secs(5),
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            max_stderr_bytes: 64 * 1024,
        }
    }
}

/// Content-free typed error surface for `SpeechWorkerClient` / `SpeechWorkerSession`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpeechWorkerError {
    InvalidPath(&'static str),
    VerificationFailed(&'static str),
    SpawnFailed,
    Timeout(&'static str),
    Cancelled(&'static str),
    ProtocolViolation(&'static str),
    WorkerFailed { code: ErrorCode, retryable: bool },
    ProcessExited,
    SessionClosed,
    Io(&'static str),
}

impl fmt::Display for SpeechWorkerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath(reason) => write!(f, "speech worker invalid path: {reason}"),
            Self::VerificationFailed(reason) => {
                write!(f, "speech worker verification failed: {reason}")
            }
            Self::SpawnFailed => f.write_str("speech worker spawn failed"),
            Self::Timeout(phase) => write!(f, "speech worker timed out during {phase}"),
            Self::Cancelled(phase) => write!(f, "speech worker cancelled during {phase}"),
            Self::ProtocolViolation(reason) => {
                write!(f, "speech worker protocol violation: {reason}")
            }
            Self::WorkerFailed { code, retryable } => {
                write!(
                    f,
                    "speech worker returned error {code:?} (retryable={retryable})"
                )
            }
            Self::ProcessExited => f.write_str("speech worker exited unexpectedly"),
            Self::SessionClosed => f.write_str("speech worker session is closed"),
            Self::Io(phase) => write!(f, "speech worker I/O failure during {phase}"),
        }
    }
}

impl std::error::Error for SpeechWorkerError {}

impl From<ComponentVerifyError> for SpeechWorkerError {
    fn from(_: ComponentVerifyError) -> Self {
        Self::VerificationFailed("component_or_root_check")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecodeResult {
    pub header: DecodeResponseHeader,
    pub payload: DecodePayload,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CloseStats {
    pub exit_code: Option<i32>,
    pub stderr_bytes_captured: usize,
    pub stderr_truncated: bool,
}

pub struct SpeechWorkerClient;

impl SpeechWorkerClient {
    /// Validate a host generation directory path as absolute UTF-8 without lossy conversion.
    pub fn validate_generation_path(path: &Path) -> Result<String, SpeechWorkerError> {
        let Some(utf8) = path.to_str() else {
            return Err(SpeechWorkerError::InvalidPath("non_utf8"));
        };
        if utf8.is_empty() || utf8.contains('\0') {
            return Err(SpeechWorkerError::InvalidPath("empty_or_nul"));
        }
        if !path.is_absolute() {
            return Err(SpeechWorkerError::InvalidPath("not_absolute"));
        }
        Ok(utf8.to_owned())
    }

    /// Build a strictly isolated `Command` for a verified speech worker executable.
    #[must_use]
    pub fn build_command(verified: &VerifiedComponent) -> Command {
        let mut cmd = Command::new(&verified.worker_executable);
        cmd.current_dir(&verified.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_clear()
            .env("ORT_DISABLE_TELEMETRY", "1");
        #[cfg(windows)]
        {
            if let Some(sys_root) = std::env::var_os("SystemRoot") {
                cmd.env("SystemRoot", sys_root);
            }
        }
        cmd
    }
}

enum OutboundMsg {
    Frame {
        frame: Frame,
        max_body_bytes: usize,
        done: SyncSender<Result<(), FrameError>>,
    },
}

enum InboundMsg {
    Frame(Frame),
    Eof,
    Error(FrameError),
}

/// How much the worker wrote to stderr, up to the cap, and whether it wrote
/// more. The text itself is never kept.
#[derive(Clone, Copy, Default)]
pub(crate) struct StderrCount {
    bytes: usize,
    truncated: bool,
}

pub struct SpeechWorkerSession<L> {
    live: LiveHandles<L>,
    limits: SpeechWorkerLimits,
    ready: ReadyResponse,
    next_request_id: u64,
}

/// The running worker, its channels and threads, and the lease on what it
/// reads. Owned from spawn to exit, and stopped only by `terminate`.
pub(crate) struct LiveHandles<L> {
    child: Option<Child>,
    stdin_tx: Option<SyncSender<OutboundMsg>>,
    stdout_rx: Option<Receiver<InboundMsg>>,
    stdin_thread: Option<JoinHandle<()>>,
    stdout_thread: Option<JoinHandle<()>>,
    stderr_thread: Option<JoinHandle<StderrCount>>,
    output_cap: Arc<AtomicUsize>,
    lease: Option<L>,
}

impl<L> LiveHandles<L> {
    /// Whether the worker has been stopped and reaped.
    pub(crate) const fn is_terminated(&self) -> bool {
        self.child.is_none()
    }

    /// Stop the worker and release the lease. Does nothing the second time.
    pub(crate) fn terminate(&mut self) -> StderrCount {
        // 1) Drop both channel endpoints BEFORE killing/joining so neither
        //    writer nor reader thread can ever deadlock on a full channel.
        drop(self.stdin_tx.take());
        drop(self.stdout_rx.take());

        // 2) Kill and unconditionally reap the worker child process. Neither call
        //    does anything to one that `close` already reaped.
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }

        // 3) Join all I/O threads (unblocked once the child exits and closes pipes).
        if let Some(handle) = self.stdin_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stdout_thread.take() {
            let _ = handle.join();
        }
        let stderr = self
            .stderr_thread
            .take()
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();

        // 4) Drop the generation lease strictly AFTER child reap and thread joins.
        drop(self.lease.take());
        stderr
    }

    /// Wait for the worker to exit by itself. `None` if it hasn't by `deadline`.
    fn wait_for_exit(&mut self, deadline: Instant) -> Option<ExitStatus> {
        let child = self.child.as_mut()?;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Some(status),
                Ok(None) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(10));
                }
                Ok(None) | Err(_) => return None,
            }
        }
    }
}

impl<L> Drop for LiveHandles<L> {
    fn drop(&mut self) {
        self.terminate();
    }
}

pub(crate) fn spawn_io_threads<L>(
    mut child: Child,
    limits: SpeechWorkerLimits,
    lease: L,
) -> Result<LiveHandles<L>, SpeechWorkerError> {
    let stdin = match child.stdin.take() {
        Some(s) => s,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            drop(lease);
            return Err(SpeechWorkerError::Io("stdin_missing"));
        }
    };
    let stdout = match child.stdout.take() {
        Some(s) => s,
        None => {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
            drop(lease);
            return Err(SpeechWorkerError::Io("stdout_missing"));
        }
    };
    let stderr = match child.stderr.take() {
        Some(s) => s,
        None => {
            drop(stdin);
            drop(stdout);
            let _ = child.kill();
            let _ = child.wait();
            drop(lease);
            return Err(SpeechWorkerError::Io("stderr_missing"));
        }
    };

    let (stdin_tx, stdin_rx) = mpsc::sync_channel::<OutboundMsg>(2);
    let (stdout_tx, stdout_rx) = mpsc::sync_channel::<InboundMsg>(2);
    // Start output body cap at 0 until ReadyResponse is validated; then clamp
    // to limits.max_output_bytes.min(ready.max_output_bytes).
    let output_cap = Arc::new(AtomicUsize::new(0));
    let output_cap_reader = Arc::clone(&output_cap);

    let stdin_thread = thread::spawn(move || {
        let mut writer = stdin;
        while let Ok(OutboundMsg::Frame {
            frame,
            max_body_bytes,
            done,
        }) = stdin_rx.recv()
        {
            let res = write_frame(&mut writer, &frame, max_body_bytes);
            let failed = res.is_err();
            let _ = done.send(res);
            if failed {
                break;
            }
        }
    });

    let stdout_thread = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let read_res = read_frame_checked(&mut reader, |kind, body_len| {
                // Load the shared output cap AFTER reading the frame header so
                // any cap update installed upon ReadyResponse validation is
                // guaranteed visible for the subsequent DecodeResponse.
                let limit = match kind {
                    MessageKind::DecodeResponse => output_cap_reader.load(Ordering::Acquire),
                    MessageKind::ReadyResponse
                    | MessageKind::CloseAck
                    | MessageKind::ErrorResponse => 0,
                    MessageKind::OpenRequest
                    | MessageKind::DecodeRequest
                    | MessageKind::CloseRequest => {
                        return Err(FrameError::UnknownKind(kind as u16));
                    }
                };
                if body_len > limit {
                    return Err(FrameError::BodyTooLarge {
                        actual: body_len,
                        limit,
                    });
                }
                Ok(())
            });
            match read_res {
                Ok(Some(frame)) => {
                    if stdout_tx.send(InboundMsg::Frame(frame)).is_err() {
                        break;
                    }
                }
                Ok(None) => {
                    let _ = stdout_tx.send(InboundMsg::Eof);
                    break;
                }
                Err(err) => {
                    let _ = stdout_tx.send(InboundMsg::Error(err));
                    break;
                }
            }
        }
    });

    let max_stderr = limits.max_stderr_bytes;
    let stderr_thread = thread::spawn(move || {
        let mut reader = stderr;
        let mut buf = [0u8; 4096];
        let mut count = StderrCount::default();
        // Keep reading past the cap so a chatty worker never blocks on a full pipe.
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => return count,
                Ok(n) => {
                    let counted = n.min(max_stderr - count.bytes);
                    count.bytes += counted;
                    count.truncated |= counted < n;
                }
            }
        }
    });

    Ok(LiveHandles {
        child: Some(child),
        stdin_tx: Some(stdin_tx),
        stdout_rx: Some(stdout_rx),
        stdin_thread: Some(stdin_thread),
        stdout_thread: Some(stdout_thread),
        stderr_thread: Some(stderr_thread),
        output_cap,
        lease: Some(lease),
    })
}

fn send_frame_bounded(
    stdin_tx: &SyncSender<OutboundMsg>,
    frame: Frame,
    max_body_bytes: usize,
    deadline: Instant,
    phase: &'static str,
    should_cancel: &dyn Fn() -> bool,
) -> Result<(), SpeechWorkerError> {
    if should_cancel() {
        return Err(SpeechWorkerError::Cancelled(phase));
    }
    let (done_tx, done_rx) = mpsc::sync_channel(1);
    stdin_tx
        .send(OutboundMsg::Frame {
            frame,
            max_body_bytes,
            done: done_tx,
        })
        .map_err(|_| SpeechWorkerError::ProcessExited)?;

    loop {
        if should_cancel() {
            return Err(SpeechWorkerError::Cancelled(phase));
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(SpeechWorkerError::Timeout(phase));
        }
        let wait = (deadline - now).min(POLL_SLICE);
        match done_rx.recv_timeout(wait) {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(_)) => return Err(SpeechWorkerError::Io(phase)),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return Err(SpeechWorkerError::ProcessExited),
        }
    }
}

fn recv_frame_bounded(
    stdout_rx: &Receiver<InboundMsg>,
    deadline: Instant,
    phase: &'static str,
    should_cancel: &dyn Fn() -> bool,
) -> Result<Frame, SpeechWorkerError> {
    loop {
        if should_cancel() {
            return Err(SpeechWorkerError::Cancelled(phase));
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(SpeechWorkerError::Timeout(phase));
        }
        let wait = (deadline - now).min(POLL_SLICE);
        match stdout_rx.recv_timeout(wait) {
            Ok(InboundMsg::Frame(frame)) => return Ok(frame),
            Ok(InboundMsg::Eof) => return Err(SpeechWorkerError::ProcessExited),
            Ok(InboundMsg::Error(FrameError::BodyTooLarge { .. })) => {
                return Err(SpeechWorkerError::ProtocolViolation("body_too_large"));
            }
            Ok(InboundMsg::Error(FrameError::HeaderTooLarge { .. })) => {
                return Err(SpeechWorkerError::ProtocolViolation("header_too_large"));
            }
            Ok(InboundMsg::Error(FrameError::BadMagic(_))) => {
                return Err(SpeechWorkerError::ProtocolViolation("bad_magic"));
            }
            Ok(InboundMsg::Error(FrameError::Eof)) => {
                return Err(SpeechWorkerError::ProcessExited);
            }
            Ok(InboundMsg::Error(_)) => {
                return Err(SpeechWorkerError::ProtocolViolation("malformed_frame"));
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return Err(SpeechWorkerError::ProcessExited),
        }
    }
}

/// The error an `ErrorResponse` frame stands for.
fn worker_failure(resp: &Frame) -> SpeechWorkerError {
    match resp.decode_header::<ErrorResponse>() {
        Ok(err) => SpeechWorkerError::WorkerFailed {
            code: err.code,
            retryable: err.retryable,
        },
        Err(_) => SpeechWorkerError::ProtocolViolation("error_json_invalid"),
    }
}

impl<L> SpeechWorkerSession<L> {
    /// Verify the installed component and root disjointness, spawn the isolated
    /// worker, and execute `OpenRequest -> ReadyResponse` within `startup_timeout`.
    pub fn open_verified(
        component_dir: &Path,
        expected_manifest: &SpeechComponentManifest,
        open_req: OpenRequest,
        lease: L,
        limits: SpeechWorkerLimits,
    ) -> Result<Self, SpeechWorkerError> {
        Self::open_verified_with_cancel(
            component_dir,
            expected_manifest,
            open_req,
            lease,
            limits,
            &|| false,
        )
    }

    /// Cancellable variant of `open_verified`.
    pub fn open_verified_with_cancel(
        component_dir: &Path,
        expected_manifest: &SpeechComponentManifest,
        open_req: OpenRequest,
        lease: L,
        limits: SpeechWorkerLimits,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<Self, SpeechWorkerError> {
        let verified = verify_installed_component(component_dir, expected_manifest)?;
        let gen_path = Path::new(&open_req.generation_dir);
        if validate_open_request(&open_req).is_err() {
            return Err(SpeechWorkerError::ProtocolViolation("invalid_open_request"));
        }
        verify_disjoint_roots(&verified.root, gen_path)?;
        if should_cancel() {
            return Err(SpeechWorkerError::Cancelled("startup"));
        }

        let mut cmd = SpeechWorkerClient::build_command(&verified);
        let child = cmd.spawn().map_err(|_| SpeechWorkerError::SpawnFailed)?;

        Self::from_child_with_cancel(
            child,
            open_req,
            Some(verified.worker_sha256),
            Some(verified.ort_sha256),
            lease,
            limits,
            should_cancel,
        )
    }

    /// Attach to an already-spawned worker `Child` and execute `OpenRequest -> ReadyResponse`.
    pub fn from_child(
        child: Child,
        open_req: OpenRequest,
        expected_worker_sha256: Option<String>,
        expected_ort_sha256: Option<String>,
        lease: L,
        limits: SpeechWorkerLimits,
    ) -> Result<Self, SpeechWorkerError> {
        Self::from_child_with_cancel(
            child,
            open_req,
            expected_worker_sha256,
            expected_ort_sha256,
            lease,
            limits,
            &|| false,
        )
    }

    /// Cancellable variant of `from_child`.
    pub fn from_child_with_cancel(
        child: Child,
        open_req: OpenRequest,
        expected_worker_sha256: Option<String>,
        expected_ort_sha256: Option<String>,
        lease: L,
        limits: SpeechWorkerLimits,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<Self, SpeechWorkerError> {
        if validate_open_request(&open_req).is_err() {
            let mut c = child;
            let _ = c.kill();
            let _ = c.wait();
            drop(lease);
            return Err(SpeechWorkerError::ProtocolViolation("invalid_open_request"));
        }

        // Every early return below drops `live`, which stops the worker before
        // its lease goes.
        let live = spawn_io_threads(child, limits, lease)?;

        let resp = exchange_open(&live, &open_req, limits.startup_timeout, should_cancel)?;

        let ready: ReadyResponse = resp
            .decode_header()
            .map_err(|_| SpeechWorkerError::ProtocolViolation("ready_json_invalid"))?;
        let max_allowed = limits.max_output_bytes.min(DEFAULT_MAX_OUTPUT_BYTES);
        if validate_ready_response_with_cap(&open_req, &ready, max_allowed).is_err() {
            return Err(SpeechWorkerError::ProtocolViolation("ready_invariant"));
        }
        if let Some(expected_w) = &expected_worker_sha256
            && &ready.worker_sha256 != expected_w
        {
            return Err(SpeechWorkerError::VerificationFailed("worker_sha_mismatch"));
        }
        if let Some(expected_o) = &expected_ort_sha256
            && &ready.ort_sha256 != expected_o
        {
            return Err(SpeechWorkerError::VerificationFailed("ort_sha_mismatch"));
        }

        install_output_cap(&live, &limits, ready.max_output_bytes);

        Ok(Self {
            live,
            limits,
            ready,
            next_request_id: 1,
        })
    }

    #[must_use]
    pub const fn ready(&self) -> &ReadyResponse {
        &self.ready
    }

    #[must_use]
    pub const fn is_terminated(&self) -> bool {
        self.live.child.is_none()
    }

    /// Decode a single 16 kHz mono `f32` PCM window on the open worker.
    pub fn decode(&mut self, samples: &[f32]) -> Result<DecodeResult, SpeechWorkerError> {
        self.decode_with_cancel(samples, &|| false)
    }

    /// Cancellable variant of `decode`, polling `should_cancel` across both
    /// write and read phases.
    pub fn decode_with_cancel(
        &mut self,
        samples: &[f32],
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<DecodeResult, SpeechWorkerError> {
        if self.is_terminated() {
            return Err(SpeechWorkerError::SessionClosed);
        }
        let result = self.decode_live(samples, should_cancel);
        if result.is_err() {
            // The worker's state is unknown after any failure, so it gets no more windows.
            self.live.terminate();
        }
        result
    }

    /// One decode on a live worker. The caller stops the worker on any error.
    fn decode_live(
        &mut self,
        samples: &[f32],
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<DecodeResult, SpeechWorkerError> {
        let req_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        decode_on_live(
            &self.live,
            &self.limits,
            &self.ready.profile_id,
            self.ready.max_window_samples,
            req_id,
            samples,
            should_cancel,
        )
    }

    /// Gracefully close the worker within `shutdown_timeout`, falling back to
    /// forced termination and unconditional reap, then releasing the lease.
    pub fn close(mut self) -> Result<CloseStats, SpeechWorkerError> {
        if self.is_terminated() {
            return Err(SpeechWorkerError::SessionClosed);
        }
        close_live(&mut self.live, &self.limits)
    }
}

/// Send the session's open header and return its `ReadyResponse` frame within
/// `startup_timeout`. An `ErrorResponse` or any other kind is an error.
pub(crate) fn exchange_open<L, T: serde::Serialize>(
    live: &LiveHandles<L>,
    open_req: &T,
    startup_timeout: Duration,
    should_cancel: &dyn Fn() -> bool,
) -> Result<Frame, SpeechWorkerError> {
    let deadline = Instant::now() + startup_timeout;
    let open_frame = Frame::encode_json(MessageKind::OpenRequest, open_req, Vec::new())
        .map_err(|_| SpeechWorkerError::ProtocolViolation("open_encode_failed"))?;
    send_frame_bounded(
        live.stdin_tx.as_ref().expect("live stdin_tx"),
        open_frame,
        0,
        deadline,
        "startup",
        should_cancel,
    )?;
    let resp = recv_frame_bounded(
        live.stdout_rx.as_ref().expect("live stdout_rx"),
        deadline,
        "startup",
        should_cancel,
    )?;
    match resp.kind {
        MessageKind::ReadyResponse => Ok(resp),
        MessageKind::ErrorResponse => Err(worker_failure(&resp)),
        _ => Err(SpeechWorkerError::ProtocolViolation(
            "unexpected_ready_kind",
        )),
    }
}

/// Clamp the stdout reader's body cap to
/// `limits.max_output_bytes.min(ready_max_output_bytes)` once ready is validated.
pub(crate) fn install_output_cap<L>(
    live: &LiveHandles<L>,
    limits: &SpeechWorkerLimits,
    ready_max_output_bytes: u32,
) {
    let effective_cap = limits
        .max_output_bytes
        .min(ready_max_output_bytes as usize)
        .min(DEFAULT_MAX_OUTPUT_BYTES);
    live.output_cap.store(effective_cap, Ordering::Release);
}

/// One decode on a live worker. The caller stops the worker on any error.
pub(crate) fn decode_on_live<L>(
    live: &LiveHandles<L>,
    limits: &SpeechWorkerLimits,
    profile_id: &str,
    max_window_samples: u32,
    req_id: u64,
    samples: &[f32],
    should_cancel: &dyn Fn() -> bool,
) -> Result<DecodeResult, SpeechWorkerError> {
    let max_samples = max_window_samples as usize;
    let (pcm_bytes, audio_sha256) = encode_pcm_f32le(samples, max_samples)
        .map_err(|_| SpeechWorkerError::ProtocolViolation("invalid_pcm_input"))?;

    let samples_len = u32::try_from(samples.len())
        .map_err(|_| SpeechWorkerError::ProtocolViolation("samples_len_overflow"))?;
    let req = DecodeRequest {
        request_id: req_id,
        profile_id: profile_id.to_owned(),
        sample_rate: SAMPLE_RATE,
        samples_len,
        audio_sha256: audio_sha256.clone(),
    };
    let frame = Frame::encode_json(MessageKind::DecodeRequest, &req, pcm_bytes)
        .map_err(|_| SpeechWorkerError::ProtocolViolation("decode_encode_failed"))?;

    let deadline = Instant::now() + limits.decode_timeout;
    let max_req_body = (max_window_samples as usize)
        .saturating_mul(4)
        .min(MAX_REQUEST_BODY_BYTES);
    send_frame_bounded(
        live.stdin_tx.as_ref().expect("active stdin_tx"),
        frame,
        max_req_body,
        deadline,
        "decode",
        should_cancel,
    )?;
    let resp = recv_frame_bounded(
        live.stdout_rx.as_ref().expect("active stdout_rx"),
        deadline,
        "decode",
        should_cancel,
    )?;

    match resp.kind {
        MessageKind::DecodeResponse => {
            let header: DecodeResponseHeader = resp
                .decode_header()
                .map_err(|_| SpeechWorkerError::ProtocolViolation("decode_hdr_invalid"))?;
            if header.request_id != req_id
                || header.profile_id != profile_id
                || header.audio_sha256 != audio_sha256
                || header.samples_len != samples_len
            {
                return Err(SpeechWorkerError::ProtocolViolation("decode_hdr_mismatch"));
            }
            let effective_cap = live.output_cap.load(Ordering::Acquire);
            if resp.body.len() > effective_cap {
                return Err(SpeechWorkerError::ProtocolViolation("body_too_large"));
            }
            let payload: DecodePayload = serde_json::from_slice(&resp.body)
                .map_err(|_| SpeechWorkerError::ProtocolViolation("payload_json_invalid"))?;
            if validate_decode_payload(&payload, samples_len).is_err() {
                return Err(SpeechWorkerError::ProtocolViolation("payload_invariant"));
            }
            Ok(DecodeResult { header, payload })
        }
        MessageKind::ErrorResponse => Err(worker_failure(&resp)),
        _ => Err(SpeechWorkerError::ProtocolViolation(
            "unexpected_decode_kind",
        )),
    }
}

/// Gracefully close a live worker within `shutdown_timeout`, falling back to
/// forced termination and unconditional reap, then releasing the lease.
pub(crate) fn close_live<L>(
    live: &mut LiveHandles<L>,
    limits: &SpeechWorkerLimits,
) -> Result<CloseStats, SpeechWorkerError> {
    let deadline = Instant::now() + limits.shutdown_timeout;
    let close_frame = Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new())
        .map_err(|_| SpeechWorkerError::ProtocolViolation("close_encode_failed"))?;

    let mut clean_ack = false;
    if send_frame_bounded(
        live.stdin_tx.as_ref().expect("active stdin_tx"),
        close_frame,
        0,
        deadline,
        "shutdown",
        &|| false,
    )
    .is_ok()
        && let Ok(resp) = recv_frame_bounded(
            live.stdout_rx.as_ref().expect("active stdout_rx"),
            deadline,
            "shutdown",
            &|| false,
        )
        && resp.kind == MessageKind::CloseAck
    {
        clean_ack = true;
    }

    // Drop stdin so the child sees EOF and exits cleanly.
    drop(live.stdin_tx.take());
    drop(live.stdout_rx.take());

    let exit = if clean_ack {
        live.wait_for_exit(deadline)
    } else {
        None
    };
    let stderr = live.terminate();

    if !clean_ack {
        return Err(SpeechWorkerError::Timeout("shutdown"));
    }
    match exit {
        Some(status) if status.success() => Ok(CloseStats {
            exit_code: status.code(),
            stderr_bytes_captured: stderr.bytes,
            stderr_truncated: stderr.truncated,
        }),
        _ => Err(SpeechWorkerError::ProcessExited),
    }
}

/// Helper for callers translating `io::Error` without leaking OS detail strings.
#[must_use]
pub const fn classify_io_error(_err: &io::Error, phase: &'static str) -> SpeechWorkerError {
    SpeechWorkerError::Io(phase)
}
