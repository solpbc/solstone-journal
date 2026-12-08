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
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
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

struct StderrCapture {
    bytes: Vec<u8>,
    truncated: bool,
}

pub struct SpeechWorkerSession<L> {
    child: Option<Child>,
    stdin_tx: Option<SyncSender<OutboundMsg>>,
    stdout_rx: Option<Receiver<InboundMsg>>,
    stdin_thread: Option<JoinHandle<()>>,
    stdout_thread: Option<JoinHandle<()>>,
    stderr_thread: Option<JoinHandle<()>>,
    stderr_capture: Arc<Mutex<StderrCapture>>,
    output_cap: Arc<AtomicUsize>,
    limits: SpeechWorkerLimits,
    ready: ReadyResponse,
    next_request_id: u64,
    lease: Option<L>,
    terminated: bool,
}

struct LiveHandles<L> {
    child: Option<Child>,
    stdin_tx: Option<SyncSender<OutboundMsg>>,
    stdout_rx: Option<Receiver<InboundMsg>>,
    stdin_thread: Option<JoinHandle<()>>,
    stdout_thread: Option<JoinHandle<()>>,
    stderr_thread: Option<JoinHandle<()>>,
    stderr_capture: Arc<Mutex<StderrCapture>>,
    output_cap: Arc<AtomicUsize>,
    lease: Option<L>,
}

impl<L> LiveHandles<L> {
    fn terminate(&mut self) {
        // 1) Drop both channel endpoints BEFORE killing/joining so neither
        //    writer nor reader thread can ever deadlock on a full channel.
        drop(self.stdin_tx.take());
        drop(self.stdout_rx.take());

        // 2) Kill and unconditionally reap the worker child process.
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
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }

        // 4) Drop the generation lease strictly AFTER child reap and thread joins.
        drop(self.lease.take());
    }
}

impl<L> Drop for LiveHandles<L> {
    fn drop(&mut self) {
        self.terminate();
    }
}

fn spawn_io_threads<L>(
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

    let stderr_capture = Arc::new(Mutex::new(StderrCapture {
        bytes: Vec::new(),
        truncated: false,
    }));
    let stderr_capture_clone = Arc::clone(&stderr_capture);
    let max_stderr = limits.max_stderr_bytes;
    let stderr_thread = thread::spawn(move || {
        let mut reader = stderr;
        let mut buf = [0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(mut cap) = stderr_capture_clone.lock() {
                        let remaining = max_stderr.saturating_sub(cap.bytes.len());
                        if remaining > 0 {
                            let take = n.min(remaining);
                            cap.bytes.extend_from_slice(&buf[..take]);
                            if take < n {
                                cap.truncated = true;
                            }
                        } else {
                            cap.truncated = true;
                        }
                    }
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
        stderr_capture,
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

        // `LiveHandles` guarantees child kill+reap + thread joins BEFORE `lease`
        // drops on any early return from startup!
        let mut live = spawn_io_threads(child, limits, lease)?;

        let deadline = Instant::now() + limits.startup_timeout;
        let open_frame = Frame::encode_json(MessageKind::OpenRequest, &open_req, Vec::new())
            .map_err(|_| SpeechWorkerError::ProtocolViolation("open_encode_failed"))?;

        if let Err(err) = send_frame_bounded(
            live.stdin_tx.as_ref().expect("live stdin_tx"),
            open_frame,
            0,
            deadline,
            "startup",
            should_cancel,
        ) {
            live.terminate();
            return Err(err);
        }

        let resp = match recv_frame_bounded(
            live.stdout_rx.as_ref().expect("live stdout_rx"),
            deadline,
            "startup",
            should_cancel,
        ) {
            Ok(f) => f,
            Err(err) => {
                live.terminate();
                return Err(err);
            }
        };

        let ready = match resp.kind {
            MessageKind::ReadyResponse => {
                let parsed: ReadyResponse = match resp.decode_header() {
                    Ok(r) => r,
                    Err(_) => {
                        live.terminate();
                        return Err(SpeechWorkerError::ProtocolViolation("ready_json_invalid"));
                    }
                };
                let max_allowed = limits.max_output_bytes.min(DEFAULT_MAX_OUTPUT_BYTES);
                if validate_ready_response_with_cap(&open_req, &parsed, max_allowed).is_err() {
                    live.terminate();
                    return Err(SpeechWorkerError::ProtocolViolation("ready_invariant"));
                }
                if let Some(expected_w) = &expected_worker_sha256
                    && &parsed.worker_sha256 != expected_w
                {
                    live.terminate();
                    return Err(SpeechWorkerError::VerificationFailed("worker_sha_mismatch"));
                }
                if let Some(expected_o) = &expected_ort_sha256
                    && &parsed.ort_sha256 != expected_o
                {
                    live.terminate();
                    return Err(SpeechWorkerError::VerificationFailed("ort_sha_mismatch"));
                }
                parsed
            }
            MessageKind::ErrorResponse => {
                let err_resp: Result<ErrorResponse, _> = resp.decode_header();
                live.terminate();
                return match err_resp {
                    Ok(er) => Err(SpeechWorkerError::WorkerFailed {
                        code: er.code,
                        retryable: er.retryable,
                    }),
                    Err(_) => Err(SpeechWorkerError::ProtocolViolation("error_json_invalid")),
                };
            }
            _ => {
                live.terminate();
                return Err(SpeechWorkerError::ProtocolViolation(
                    "unexpected_ready_kind",
                ));
            }
        };

        // Clamp stdout reader body cap to limits.max_output_bytes.min(ready.max_output_bytes).
        let effective_cap = limits
            .max_output_bytes
            .min(ready.max_output_bytes as usize)
            .min(DEFAULT_MAX_OUTPUT_BYTES);
        live.output_cap.store(effective_cap, Ordering::Release);

        // Move handles out of LiveHandles so Drop on LiveHandles becomes a no-op.
        Ok(Self {
            child: live.child.take(),
            stdin_tx: live.stdin_tx.take(),
            stdout_rx: live.stdout_rx.take(),
            stdin_thread: live.stdin_thread.take(),
            stdout_thread: live.stdout_thread.take(),
            stderr_thread: live.stderr_thread.take(),
            stderr_capture: Arc::clone(&live.stderr_capture),
            output_cap: Arc::clone(&live.output_cap),
            limits,
            ready,
            next_request_id: 1,
            lease: live.lease.take(),
            terminated: false,
        })
    }

    #[must_use]
    pub const fn ready(&self) -> &ReadyResponse {
        &self.ready
    }

    #[must_use]
    pub const fn is_terminated(&self) -> bool {
        self.terminated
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
        if self.terminated {
            return Err(SpeechWorkerError::SessionClosed);
        }
        let max_samples = self.ready.max_window_samples as usize;
        let (pcm_bytes, audio_sha256) = match encode_pcm_f32le(samples, max_samples) {
            Ok(pair) => pair,
            Err(_) => {
                self.terminate();
                return Err(SpeechWorkerError::ProtocolViolation("invalid_pcm_input"));
            }
        };
        let req_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);

        let samples_len = u32::try_from(samples.len()).map_err(|_| {
            self.terminate();
            SpeechWorkerError::ProtocolViolation("samples_len_overflow")
        })?;
        let req = DecodeRequest {
            request_id: req_id,
            profile_id: self.ready.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len,
            audio_sha256: audio_sha256.clone(),
        };
        let frame = match Frame::encode_json(MessageKind::DecodeRequest, &req, pcm_bytes) {
            Ok(f) => f,
            Err(_) => {
                self.terminate();
                return Err(SpeechWorkerError::ProtocolViolation("decode_encode_failed"));
            }
        };

        let deadline = Instant::now() + self.limits.decode_timeout;
        let max_req_body = (self.ready.max_window_samples as usize)
            .saturating_mul(4)
            .min(MAX_REQUEST_BODY_BYTES);
        if let Err(err) = send_frame_bounded(
            self.stdin_tx.as_ref().expect("active stdin_tx"),
            frame,
            max_req_body,
            deadline,
            "decode",
            should_cancel,
        ) {
            self.terminate();
            return Err(err);
        }

        let resp = match recv_frame_bounded(
            self.stdout_rx.as_ref().expect("active stdout_rx"),
            deadline,
            "decode",
            should_cancel,
        ) {
            Ok(f) => f,
            Err(err) => {
                self.terminate();
                return Err(err);
            }
        };

        match resp.kind {
            MessageKind::DecodeResponse => {
                let header: DecodeResponseHeader = match resp.decode_header() {
                    Ok(h) => h,
                    Err(_) => {
                        self.terminate();
                        return Err(SpeechWorkerError::ProtocolViolation("decode_hdr_invalid"));
                    }
                };
                if header.request_id != req_id
                    || header.profile_id != self.ready.profile_id
                    || header.audio_sha256 != audio_sha256
                    || header.samples_len != samples_len
                {
                    self.terminate();
                    return Err(SpeechWorkerError::ProtocolViolation("decode_hdr_mismatch"));
                }
                let effective_cap = self.output_cap.load(Ordering::Acquire);
                if resp.body.len() > effective_cap {
                    self.terminate();
                    return Err(SpeechWorkerError::ProtocolViolation("body_too_large"));
                }
                let payload: DecodePayload = match serde_json::from_slice(&resp.body) {
                    Ok(p) => p,
                    Err(_) => {
                        self.terminate();
                        return Err(SpeechWorkerError::ProtocolViolation("payload_json_invalid"));
                    }
                };
                if validate_decode_payload(&payload, samples_len).is_err() {
                    self.terminate();
                    return Err(SpeechWorkerError::ProtocolViolation("payload_invariant"));
                }
                Ok(DecodeResult { header, payload })
            }
            MessageKind::ErrorResponse => {
                let err_resp: Result<ErrorResponse, _> = resp.decode_header();
                self.terminate();
                match err_resp {
                    Ok(er) => Err(SpeechWorkerError::WorkerFailed {
                        code: er.code,
                        retryable: er.retryable,
                    }),
                    Err(_) => Err(SpeechWorkerError::ProtocolViolation("error_json_invalid")),
                }
            }
            _ => {
                self.terminate();
                Err(SpeechWorkerError::ProtocolViolation(
                    "unexpected_decode_kind",
                ))
            }
        }
    }

    /// Gracefully close the worker within `shutdown_timeout`, falling back to
    /// forced termination and unconditional reap, then releasing the lease.
    pub fn close(mut self) -> Result<CloseStats, SpeechWorkerError> {
        if self.terminated {
            return Err(SpeechWorkerError::SessionClosed);
        }
        let deadline = Instant::now() + self.limits.shutdown_timeout;
        let close_frame =
            Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new())
                .map_err(|_| SpeechWorkerError::ProtocolViolation("close_encode_failed"))?;

        let mut clean_ack = false;
        if send_frame_bounded(
            self.stdin_tx.as_ref().expect("active stdin_tx"),
            close_frame,
            0,
            deadline,
            "shutdown",
            &|| false,
        )
        .is_ok()
            && let Ok(resp) = recv_frame_bounded(
                self.stdout_rx.as_ref().expect("active stdout_rx"),
                deadline,
                "shutdown",
                &|| false,
            )
            && resp.kind == MessageKind::CloseAck
        {
            clean_ack = true;
        }

        // Drop stdin so the child sees EOF and exits cleanly.
        drop(self.stdin_tx.take());
        drop(self.stdout_rx.take());

        let mut exit_code: Option<i32> = None;
        let mut clean_exit = false;
        if let Some(mut child) = self.child.take() {
            if clean_ack {
                loop {
                    match child.try_wait() {
                        Ok(Some(status)) => {
                            exit_code = status.code();
                            clean_exit = status.success();
                            break;
                        }
                        Ok(None) => {
                            if Instant::now() >= deadline {
                                let _ = child.kill();
                                let _ = child.wait();
                                break;
                            }
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            break;
                        }
                    }
                }
            } else {
                let _ = child.kill();
                let _ = child.wait();
            }
        }

        if let Some(handle) = self.stdin_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stdout_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }

        // Release generation lease strictly AFTER child exit and thread joins.
        drop(self.lease.take());
        self.terminated = true;

        let (stderr_bytes_captured, stderr_truncated) = self
            .stderr_capture
            .lock()
            .map(|c| (c.bytes.len(), c.truncated))
            .unwrap_or((0, false));

        if !clean_ack {
            return Err(SpeechWorkerError::Timeout("shutdown"));
        }
        if !clean_exit {
            return Err(SpeechWorkerError::ProcessExited);
        }
        Ok(CloseStats {
            exit_code,
            stderr_bytes_captured,
            stderr_truncated,
        })
    }

    fn terminate(&mut self) {
        if self.terminated {
            return;
        }
        // 1) Drop both channel endpoints BEFORE kill/join so neither thread
        //    can deadlock on a bounded SyncSender.
        drop(self.stdin_tx.take());
        drop(self.stdout_rx.take());

        // 2) Kill and unconditionally reap the worker process.
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }

        // 3) Join all I/O threads cleanly.
        if let Some(handle) = self.stdin_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stdout_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.stderr_thread.take() {
            let _ = handle.join();
        }

        // 4) Drop the generation lease strictly AFTER reap + thread joins.
        drop(self.lease.take());
        self.terminated = true;
    }
}

impl<L> Drop for SpeechWorkerSession<L> {
    fn drop(&mut self) {
        self.terminate();
    }
}

/// Helper for callers translating `io::Error` without leaking OS detail strings.
#[must_use]
pub const fn classify_io_error(_err: &io::Error, phase: &'static str) -> SpeechWorkerError {
    SpeechWorkerError::Io(phase)
}
