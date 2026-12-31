// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end subprocess integration tests for `solstone-core-speech-wire`.
//!
//! Uses `harness = false` so the test binary can double as a deterministic
//! mock `solstone-speech-worker` child process (including under `open_verified`,
//! which launches the verified executable with zero CLI arguments and a cleared
//! environment) while emitting standard libtest summary output compatible with
//! `solstone-ci` across Linux, macOS, and Windows.

use std::env;
use std::fs;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_speech_wire::text::normalize_sherpa_output;
use solstone_core_speech_wire::{
    AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, CloseAck, ComponentMember,
    ComponentMemberRole, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload, DecodeRequest,
    DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame, HelperProtocol,
    MAX_REQUEST_BODY_BYTES, MessageKind, ModelMember, ModelRole, NativePrecision, OpenRequest,
    PROTOCOL_MAGIC, PROTOCOL_VERSION, ReadyResponse, SAMPLE_RATE, SpeechComponentManifest,
    SpeechWorkerClient, SpeechWorkerError, SpeechWorkerLimits, SpeechWorkerSession,
    VerifiedMemberDigest, decode_pcm_f32le, encode_pcm_f32le, read_frame,
    read_worker_request_frame, sha256_hex, validate_decode_payload, validate_open_request,
    verify_disjoint_roots, verify_installed_component, write_frame,
};
use tempfile::tempdir;

const MOCK_COMPONENT_ID: &str = "mock-speech-worker-test";
const MOCK_MODE_ENV: &str = "SOLSTONE_TEST_MOCK_WORKER_MODE";
const MOCK_EXIT_MARKER_ENV: &str = "SOLSTONE_TEST_EXIT_MARKER";
const MOCK_WORKER_SHA_ENV: &str = "SOLSTONE_TEST_WORKER_SHA";
const MOCK_ORT_SHA_ENV: &str = "SOLSTONE_TEST_ORT_SHA";
/// Which of its pipes the mock worker leaves open in a second process.
const MOCK_HELD_PIPE_ENV: &str = "SOLSTONE_TEST_HELD_PIPE";
/// The file that second process writes just before it lets the pipe go.
const MOCK_PIPE_MARKER_ENV: &str = "SOLSTONE_TEST_PIPE_MARKER";
/// How long the pipe stays held after the mock worker is dead.
const HELD_PIPE_TIME: Duration = Duration::from_millis(300);
/// What the "stderr_exact" mock writes: more than one of the client's reads.
const STDERR_EXACT_BYTES: usize = 10_000;
const SECRET_SENTINEL: &str = "SECRET_SPEECH_PAYLOAD_SENTINEL_9f3c";

fn hex_sha(fill: char) -> String {
    std::iter::repeat_n(fill, 64).collect()
}

// ============================================================================
// Mock Worker Entry Point (runs in child subprocesses)
// ============================================================================

fn detect_mock_worker_mode() -> Option<String> {
    if let Ok(mode) = env::var(MOCK_MODE_ENV) {
        return Some(mode);
    }
    // `open_verified` spawns the verified component binary with zero args and
    // a cleared environment, with `cwd == component_root`. Recognize our own
    // test manifest marker so the copied test binary acts as the mock worker.
    if env::args_os().len() == 1
        && let Ok(bytes) = fs::read(COMPONENT_MANIFEST_FILENAME)
        && let Ok(manifest) = serde_json::from_slice::<SpeechComponentManifest>(&bytes)
        && manifest.component_id == MOCK_COMPONENT_ID
    {
        return Some("open_verified_happy".to_owned());
    }
    None
}

fn send_worker_err(
    out: &mut dyn Write,
    request_id: Option<u64>,
    code: ErrorCode,
    retryable: bool,
    message: impl Into<String>,
) {
    let err = ErrorResponse::new(request_id, code, retryable, message);
    if let Ok(frame) = Frame::encode_json(MessageKind::ErrorResponse, &err, Vec::new()) {
        let _ = write_frame(out, &frame, 0);
    }
}

/// Leave one of this worker's own pipes open in a second process, so that the
/// client's thread on that pipe can't finish when the worker dies. (On Windows
/// the second process inherits all three.)
fn hold_one_pipe_in_a_second_process(pipe: &str) {
    let mut cmd = Command::new(env::current_exe().unwrap());
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env(MOCK_MODE_ENV, "hold_pipe");
    match pipe {
        "stdin" => cmd.stdin(Stdio::inherit()),
        "stdout" => cmd.stdout(Stdio::inherit()),
        _ => cmd.stderr(Stdio::inherit()),
    };
    // A pipe back to this worker breaks when this worker is gone.
    if pipe == "stdout" {
        cmd.stderr(Stdio::piped());
    } else {
        cmd.stdout(Stdio::piped());
    }
    // Forgotten, not dropped, so this worker's end stays open until it dies.
    std::mem::forget(cmd.spawn().expect("spawn pipe holder"));
}

/// The second process: outlive the worker by `HELD_PIPE_TIME`.
fn run_pipe_holder() -> ! {
    let mut worker: Box<dyn Write> = if env::var(MOCK_HELD_PIPE_ENV).as_deref() == Ok("stdout") {
        Box::new(io::stderr())
    } else {
        Box::new(io::stdout())
    };
    while worker
        .write_all(b"\n")
        .and_then(|()| worker.flush())
        .is_ok()
    {
        thread::sleep(Duration::from_millis(10));
    }
    thread::sleep(HELD_PIPE_TIME);
    fs::write(env::var(MOCK_PIPE_MARKER_ENV).unwrap(), b"released").unwrap();
    std::process::exit(0);
}

fn run_mock_worker(mode: &str) -> ! {
    if mode == "hold_pipe" {
        run_pipe_holder();
    }

    let mut stdin = BufReader::new(io::stdin().lock());
    let mut stdout = BufWriter::new(io::stdout().lock());

    // In `open_verified_happy` mode, assert strict environment isolation.
    if mode == "open_verified_happy" {
        if env::var("ORT_DISABLE_TELEMETRY").as_deref() != Ok("1") {
            send_worker_err(
                &mut stdout,
                None,
                ErrorCode::RuntimeLoadFailed,
                false,
                "missing ORT_DISABLE_TELEMETRY=1",
            );
            std::process::exit(11);
        }
        for forbidden in [
            "PATH",
            "Path",
            "TEMP",
            "TMP",
            "LD_LIBRARY_PATH",
            "LD_PRELOAD",
            "DYLD_LIBRARY_PATH",
            "DYLD_FRAMEWORK_PATH",
            "DYLD_INSERT_LIBRARIES",
            "ORT_DYLIB_PATH",
        ] {
            if env::var_os(forbidden).is_some() {
                send_worker_err(
                    &mut stdout,
                    None,
                    ErrorCode::RuntimeLoadFailed,
                    false,
                    format!("forbidden env present: {forbidden}"),
                );
                std::process::exit(12);
            }
        }
    }

    if mode == "startup_hang" {
        thread::sleep(Duration::from_secs(30));
        std::process::exit(0);
    }

    if mode == "startup_error_secret" {
        let _ = read_worker_request_frame(&mut stdin, None);
        send_worker_err(
            &mut stdout,
            None,
            ErrorCode::VerificationFailed,
            false,
            format!("secret leak test: {SECRET_SENTINEL}"),
        );
        std::process::exit(5);
    }

    let (worker_sha, ort_sha) = if mode == "open_verified_happy" {
        let manifest: SpeechComponentManifest =
            serde_json::from_slice(&fs::read(COMPONENT_MANIFEST_FILENAME).unwrap()).unwrap();
        let w = manifest
            .files
            .iter()
            .find(|m| m.role == ComponentMemberRole::WorkerExecutable)
            .unwrap()
            .sha256
            .clone();
        let o = manifest
            .files
            .iter()
            .find(|m| m.role == ComponentMemberRole::OnnxRuntimeLibrary)
            .unwrap()
            .sha256
            .clone();
        (w, o)
    } else {
        (
            env::var(MOCK_WORKER_SHA_ENV).unwrap_or_else(|_| hex_sha('1')),
            env::var(MOCK_ORT_SHA_ENV).unwrap_or_else(|_| hex_sha('2')),
        )
    };

    let mut active_profile: Option<String> = None;
    let mut active_max_window: Option<u32> = None;
    let mut last_req_id: u64 = 0;

    loop {
        let frame = match read_worker_request_frame(&mut stdin, active_max_window) {
            Ok(Some(f)) => f,
            Ok(None) => std::process::exit(0),
            Err(err) => {
                send_worker_err(&mut stdout, None, err.code, false, err.message);
                std::process::exit(4);
            }
        };

        match frame.kind {
            MessageKind::OpenRequest => {
                let open: OpenRequest = match frame.decode_header() {
                    Ok(o) => o,
                    Err(e) => {
                        send_worker_err(&mut stdout, None, e.to_error_code(), false, e.to_string());
                        std::process::exit(4);
                    }
                };
                if let Err(e) = validate_open_request(&open) {
                    send_worker_err(
                        &mut stdout,
                        None,
                        ErrorCode::BadRequest,
                        false,
                        e.to_string(),
                    );
                    std::process::exit(4);
                }

                if let Ok(pipe) = env::var(MOCK_HELD_PIPE_ENV) {
                    hold_one_pipe_in_a_second_process(&pipe);
                }
                if mode == "stderr_exact" {
                    io::stderr()
                        .write_all(&[b'e'; STDERR_EXACT_BYTES])
                        .expect("write exact stderr");
                }

                let max_out = match mode {
                    "small_output_cap_exceeded" => 256u32,
                    "ready_zero_output_cap" => 0u32,
                    _ => DEFAULT_MAX_OUTPUT_BYTES as u32,
                };
                let ready = ReadyResponse {
                    protocol_version: PROTOCOL_VERSION,
                    helper_protocol: open.helper_protocol,
                    profile_id: open.profile_id.clone(),
                    generation_id: open.generation_id.clone(),
                    adapter: open.adapter,
                    worker_version: "0.1.0-mock".to_owned(),
                    worker_sha256: if mode == "bad_worker_sha" {
                        hex_sha('e')
                    } else {
                        worker_sha.clone()
                    },
                    sherpa_version: "2.0.3".to_owned(),
                    ort_version: "1.31.0".to_owned(),
                    ort_sha256: if mode == "bad_ort_sha" {
                        hex_sha('f')
                    } else {
                        ort_sha.clone()
                    },
                    provider: "cpu".to_owned(),
                    memory_profile: None,
                    telemetry_disabled: true,
                    threads: open.num_threads,
                    sample_rate: open.sample_rate,
                    max_window_samples: open.max_window_samples,
                    max_output_bytes: max_out,
                    member_digests: open
                        .members
                        .iter()
                        .map(|m| VerifiedMemberDigest {
                            role: m.role,
                            filename: m.filename.clone(),
                            size_bytes: m.size_bytes,
                            sha256: m.sha256.clone(),
                        })
                        .collect(),
                    pid: std::process::id(),
                };
                let resp = Frame::encode_json(MessageKind::ReadyResponse, &ready, Vec::new())
                    .expect("encode ready");
                write_frame(&mut stdout, &resp, 0).expect("write ready");

                active_profile = Some(open.profile_id);
                active_max_window = Some(open.max_window_samples);

                if mode == "decode_hang_ignore_stdin" {
                    // Never read stdin again so a large (> pipe buffer) PCM write blocks.
                    thread::sleep(Duration::from_secs(30));
                    std::process::exit(0);
                }
            }
            MessageKind::DecodeRequest => {
                let req: DecodeRequest = match frame.decode_header() {
                    Ok(r) => r,
                    Err(e) => {
                        send_worker_err(&mut stdout, None, e.to_error_code(), false, e.to_string());
                        std::process::exit(4);
                    }
                };
                let Some(profile) = active_profile.as_deref() else {
                    send_worker_err(
                        &mut stdout,
                        Some(req.request_id),
                        ErrorCode::NotReady,
                        false,
                        "not ready",
                    );
                    std::process::exit(4);
                };
                if req.request_id == 0 || req.request_id <= last_req_id {
                    send_worker_err(
                        &mut stdout,
                        Some(req.request_id),
                        ErrorCode::BadRequest,
                        false,
                        "non-monotonic request_id",
                    );
                    std::process::exit(4);
                }
                if req.profile_id != profile {
                    send_worker_err(
                        &mut stdout,
                        Some(req.request_id),
                        ErrorCode::BadRequest,
                        false,
                        "profile_id mismatch",
                    );
                    std::process::exit(4);
                }
                let max_win = active_max_window.unwrap() as usize;
                if let Err(e) = decode_pcm_f32le(&req, &frame.body, max_win) {
                    send_worker_err(
                        &mut stdout,
                        Some(req.request_id),
                        e.to_error_code(),
                        false,
                        e.to_string(),
                    );
                    std::process::exit(4);
                }
                last_req_id = req.request_id;

                match mode {
                    "concurrent_reply_spam" => {
                        // Flood stdout with valid frames so stdout_tx (capacity 2) saturates
                        // and stdout_thread blocks on send() while client terminates.
                        let spam_hdr = DecodeResponseHeader {
                            request_id: 999,
                            profile_id: req.profile_id,
                            audio_sha256: req.audio_sha256,
                            samples_len: req.samples_len,
                            elapsed_ms: 1,
                        };
                        let spam_body = serde_json::to_vec(&DecodePayload {
                            precision: NativePrecision::TokenOnset,
                            text: String::new(),
                            fragments: Vec::new(),
                            suppression: None,
                        })
                        .unwrap();
                        let spam_frame =
                            Frame::encode_json(MessageKind::DecodeResponse, &spam_hdr, spam_body)
                                .unwrap();
                        for _ in 0..10_000 {
                            if write_frame(&mut stdout, &spam_frame, DEFAULT_MAX_OUTPUT_BYTES)
                                .is_err()
                            {
                                break;
                            }
                        }
                        std::process::exit(0);
                    }
                    "decode_crash_eof" => std::process::exit(77),
                    "decode_spkw_magic" => {
                        let _ = stdout.write_all(b"SPKW\x00\x01\x00\x04\x00\x00\x00\x02{}");
                        let _ = stdout.flush();
                        std::process::exit(0);
                    }
                    "decode_wrong_req_id" => {
                        let hdr = DecodeResponseHeader {
                            request_id: req.request_id + 10,
                            profile_id: req.profile_id,
                            audio_sha256: req.audio_sha256,
                            samples_len: req.samples_len,
                            elapsed_ms: 1,
                        };
                        let body = serde_json::to_vec(&DecodePayload {
                            precision: NativePrecision::TokenOnset,
                            text: String::new(),
                            fragments: Vec::new(),
                            suppression: None,
                        })
                        .unwrap();
                        let resp =
                            Frame::encode_json(MessageKind::DecodeResponse, &hdr, body).unwrap();
                        let _ = write_frame(&mut stdout, &resp, DEFAULT_MAX_OUTPUT_BYTES);
                        continue;
                    }
                    "decode_wrong_audio_sha" => {
                        let hdr = DecodeResponseHeader {
                            request_id: req.request_id,
                            profile_id: req.profile_id,
                            audio_sha256: hex_sha('0'),
                            samples_len: req.samples_len,
                            elapsed_ms: 1,
                        };
                        let body = serde_json::to_vec(&DecodePayload {
                            precision: NativePrecision::TokenOnset,
                            text: String::new(),
                            fragments: Vec::new(),
                            suppression: None,
                        })
                        .unwrap();
                        let resp =
                            Frame::encode_json(MessageKind::DecodeResponse, &hdr, body).unwrap();
                        let _ = write_frame(&mut stdout, &resp, DEFAULT_MAX_OUTPUT_BYTES);
                        continue;
                    }
                    "small_output_cap_exceeded" => {
                        // Worker advertised ready.max_output_bytes = 256, now send 512 bytes.
                        let hdr = DecodeResponseHeader {
                            request_id: req.request_id,
                            profile_id: req.profile_id,
                            audio_sha256: req.audio_sha256,
                            samples_len: req.samples_len,
                            elapsed_ms: 1,
                        };
                        let long_text = "a".repeat(420);
                        let body = serde_json::to_vec(&DecodePayload {
                            precision: NativePrecision::TokenOnset,
                            text: long_text.clone(),
                            fragments: vec![DecodedFragment {
                                join: long_text,
                                start_sample: 0,
                                end_sample: 0,
                                confidence: None,
                            }],
                            suppression: None,
                        })
                        .unwrap();
                        assert!(body.len() > 256);
                        let resp =
                            Frame::encode_json(MessageKind::DecodeResponse, &hdr, body).unwrap();
                        let _ = write_frame(&mut stdout, &resp, DEFAULT_MAX_OUTPUT_BYTES);
                        continue;
                    }
                    "stderr_flood_ok" | "stderr_flood_err" => {
                        let mut err_out = io::stderr().lock();
                        let line = format!("worker-stderr-noise {SECRET_SENTINEL}\n");
                        for _ in 0..4096 {
                            // The client reads on past its cap, so this never fails.
                            err_out
                                .write_all(line.as_bytes())
                                .expect("stderr stays open");
                        }
                        let _ = err_out.flush();
                        if mode == "stderr_flood_err" {
                            send_worker_err(
                                &mut stdout,
                                Some(req.request_id),
                                ErrorCode::InferenceFailed,
                                true,
                                format!("decode failed: {SECRET_SENTINEL}"),
                            );
                            std::process::exit(6);
                        }
                    }
                    "decode_slow_for_cancel" => {
                        thread::sleep(Duration::from_secs(10));
                        std::process::exit(0);
                    }
                    _ => {}
                }

                // Normal deterministic decode using real `normalize_sherpa_output`
                // including bare `"▁"` token folding and Telugu NFC composition.
                let raw_text = format!("win{} \u{0c15}\u{0c46}\u{0c56}", req.request_id);
                let payload = normalize_sherpa_output(
                    &raw_text,
                    &[
                        format!("▁win{}", req.request_id),
                        "▁".to_owned(),
                        "\u{0c15}\u{0c46}".to_owned(),
                        "\u{0c56}".to_owned(),
                    ],
                    &[0.01, 0.02, 0.03, 0.04],
                    &[],
                    req.samples_len,
                )
                .unwrap();
                validate_decode_payload(&payload, req.samples_len).unwrap();
                let body = serde_json::to_vec(&payload).unwrap();
                let hdr = DecodeResponseHeader {
                    request_id: req.request_id,
                    profile_id: req.profile_id,
                    audio_sha256: req.audio_sha256,
                    samples_len: req.samples_len,
                    elapsed_ms: 2,
                };
                let resp = Frame::encode_json(MessageKind::DecodeResponse, &hdr, body).unwrap();
                write_frame(&mut stdout, &resp, DEFAULT_MAX_OUTPUT_BYTES).unwrap();
            }
            MessageKind::CloseRequest => {
                if mode == "close_hang" {
                    thread::sleep(Duration::from_secs(30));
                    std::process::exit(0);
                }
                if mode == "close_wrong_reply" {
                    send_worker_err(
                        &mut stdout,
                        None,
                        ErrorCode::BadRequest,
                        false,
                        "not an acknowledgement",
                    );
                    thread::sleep(Duration::from_secs(30));
                    std::process::exit(0);
                }
                let ack =
                    Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new()).unwrap();
                let _ = write_frame(&mut stdout, &ack, 0);
                if mode == "close_ack_then_hang" {
                    thread::sleep(Duration::from_secs(30));
                }
                if mode == "close_ack_then_fail" {
                    std::process::exit(9);
                }
                if let Ok(marker) = env::var(MOCK_EXIT_MARKER_ENV) {
                    // Sleep briefly after CloseAck so the parent MUST wait for process
                    // exit before dropping the lease witness.
                    thread::sleep(Duration::from_millis(50));
                    let _ = fs::write(marker, b"exited");
                }
                std::process::exit(0);
            }
            _ => {
                send_worker_err(
                    &mut stdout,
                    None,
                    ErrorCode::BadRequest,
                    false,
                    "unexpected kind",
                );
                std::process::exit(4);
            }
        }
    }
}

// ============================================================================
// Test Helpers
// ============================================================================

struct LeaseWitness {
    dropped: Arc<AtomicBool>,
    expected_marker_before_drop: Option<PathBuf>,
    marker_present_at_drop: Arc<AtomicBool>,
}

impl LeaseWitness {
    fn new(
        expected_marker_before_drop: Option<PathBuf>,
    ) -> (Self, Arc<AtomicBool>, Arc<AtomicBool>) {
        let dropped = Arc::new(AtomicBool::new(false));
        let marker_present = Arc::new(AtomicBool::new(false));
        (
            Self {
                dropped: Arc::clone(&dropped),
                expected_marker_before_drop,
                marker_present_at_drop: Arc::clone(&marker_present),
            },
            dropped,
            marker_present,
        )
    }
}

impl Drop for LeaseWitness {
    fn drop(&mut self) {
        if let Some(path) = &self.expected_marker_before_drop
            && path.is_file()
        {
            self.marker_present_at_drop.store(true, Ordering::SeqCst);
        }
        self.dropped.store(true, Ordering::SeqCst);
    }
}

fn create_generation_dir(parent: &Path, name: &str) -> (PathBuf, OpenRequest) {
    let dir = parent.join(name);
    fs::create_dir_all(&dir).unwrap();
    let graph = b"mock-graph-bytes";
    let weights = b"mock-weights-bytes";
    let tokens = b"<blk> 0\n";
    fs::write(dir.join("te.int8.onnx"), graph).unwrap();
    fs::write(dir.join("hi.int8.onnx"), b"hi-sibling").unwrap();
    fs::write(dir.join("indic-conformer-600m.int8.weights"), weights).unwrap();
    fs::write(dir.join("tokens.txt"), tokens).unwrap();
    fs::write(dir.join("NOTICE.txt"), b"MIT").unwrap();
    fs::write(dir.join(".generation.json"), b"{}").unwrap();

    let open = OpenRequest {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        profile_id: "indic-600m-ext2-r1-te".to_owned(),
        generation_id: Some(hex_sha('9')),
        adapter: AdapterKind::SherpaNemoCtcV1,
        generation_dir: SpeechWorkerClient::validate_generation_path(&dir).unwrap(),
        members: vec![
            ModelMember {
                role: ModelRole::Graph,
                filename: "te.int8.onnx".to_owned(),
                size_bytes: graph.len() as u64,
                sha256: sha256_hex(graph),
            },
            ModelMember {
                role: ModelRole::ExternalWeights,
                filename: "indic-conformer-600m.int8.weights".to_owned(),
                size_bytes: weights.len() as u64,
                sha256: sha256_hex(weights),
            },
            ModelMember {
                role: ModelRole::Tokens,
                filename: "tokens.txt".to_owned(),
                size_bytes: tokens.len() as u64,
                sha256: sha256_hex(tokens),
            },
        ],
        num_threads: 2,
        sample_rate: SAMPLE_RATE,
        max_window_samples: 240_000,
        expected_vocab_size: Some(5633),
        expected_subsampling_factor: Some(8),
        memory_profile: None,
        language_tag: None,
    };
    (dir, open)
}

fn create_sealed_mock_component(dir: &Path) -> SpeechComponentManifest {
    fs::create_dir_all(dir).unwrap();
    let self_exe = env::current_exe().unwrap();
    let worker_name = if cfg!(windows) {
        "solstone-speech-worker.exe"
    } else {
        "solstone-speech-worker"
    };
    let ort_name = if cfg!(windows) {
        "onnxruntime.dll"
    } else if cfg!(target_os = "macos") {
        "libonnxruntime.1.31.0.dylib"
    } else {
        "libonnxruntime.so.1.31.0"
    };

    let worker_dst = dir.join(worker_name);
    fs::copy(&self_exe, &worker_dst).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&worker_dst).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&worker_dst, perms).unwrap();
    }
    let worker_bytes = fs::read(&worker_dst).unwrap();

    let ort_bytes = b"mock-ort-binary";
    let lic_bytes = b"AGPL-3.0-only";
    let notice_bytes = b"third-party-notices";
    let src_bytes = b"source-directions";
    fs::write(dir.join(ort_name), ort_bytes).unwrap();
    fs::write(dir.join("LICENSE"), lic_bytes).unwrap();
    fs::write(dir.join("THIRD_PARTY_NOTICES.txt"), notice_bytes).unwrap();
    fs::write(dir.join("SOURCE-DIRECTIONS.md"), src_bytes).unwrap();

    let manifest = SpeechComponentManifest {
        schema: COMPONENT_MANIFEST_SCHEMA.to_owned(),
        component_id: MOCK_COMPONENT_ID.to_owned(),
        target: "test-host".to_owned(),
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        protocol_version: PROTOCOL_VERSION,
        adapters: vec![AdapterKind::SherpaNemoCtcV1],
        worker_version: "0.1.0-mock".to_owned(),
        sherpa_onnx_version: "2.0.3".to_owned(),
        onnxruntime_version: "1.31.0".to_owned(),
        min_os: "test".to_owned(),
        compiler: "test".to_owned(),
        provider: "cpu".to_owned(),
        enabled_ops: "mock".to_owned(),
        compressed_bytes: Some(1234),
        files: vec![
            ComponentMember {
                role: ComponentMemberRole::WorkerExecutable,
                path: worker_name.to_owned(),
                bytes: worker_bytes.len() as u64,
                sha256: sha256_hex(&worker_bytes),
                executable: true,
            },
            ComponentMember {
                role: ComponentMemberRole::OnnxRuntimeLibrary,
                path: ort_name.to_owned(),
                bytes: ort_bytes.len() as u64,
                sha256: sha256_hex(ort_bytes),
                executable: false,
            },
            ComponentMember {
                role: ComponentMemberRole::License,
                path: "LICENSE".to_owned(),
                bytes: lic_bytes.len() as u64,
                sha256: sha256_hex(lic_bytes),
                executable: false,
            },
            ComponentMember {
                role: ComponentMemberRole::ThirdPartyNotices,
                path: "THIRD_PARTY_NOTICES.txt".to_owned(),
                bytes: notice_bytes.len() as u64,
                sha256: sha256_hex(notice_bytes),
                executable: false,
            },
            ComponentMember {
                role: ComponentMemberRole::SourceDirections,
                path: "SOURCE-DIRECTIONS.md".to_owned(),
                bytes: src_bytes.len() as u64,
                sha256: sha256_hex(src_bytes),
                executable: false,
            },
        ],
    };
    fs::write(
        dir.join(COMPONENT_MANIFEST_FILENAME),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    manifest
}

fn spawn_mock(mode: &str, exit_marker: Option<&Path>) -> std::process::Child {
    mock_command(mode, exit_marker)
        .spawn()
        .expect("spawn mock worker")
}

fn mock_command(mode: &str, exit_marker: Option<&Path>) -> Command {
    let mut cmd = Command::new(env::current_exe().unwrap());
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env(MOCK_MODE_ENV, mode)
        .env(MOCK_WORKER_SHA_ENV, hex_sha('1'))
        .env(MOCK_ORT_SHA_ENV, hex_sha('2'));
    if let Some(m) = exit_marker {
        cmd.env(MOCK_EXIT_MARKER_ENV, m);
    }
    cmd
}

fn tight_limits() -> SpeechWorkerLimits {
    SpeechWorkerLimits {
        startup_timeout: Duration::from_secs(5),
        decode_timeout: Duration::from_millis(300),
        // Nothing waits for this unless the worker hangs at close.
        shutdown_timeout: Duration::from_secs(5),
        max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        max_stderr_bytes: 4096,
    }
}

// ============================================================================
// Integration Tests
// ============================================================================

fn t01_open_verified_happy_path_multi_window_and_env_isolation() {
    let tmp = tempdir().unwrap();
    let comp_dir = tmp.path().join("installed component");
    let manifest = create_sealed_mock_component(&comp_dir);
    let (_gen_dir, open) = create_generation_dir(tmp.path(), "model generation dir");

    let (lease, dropped, _) = LeaseWitness::new(None);
    let mut session =
        SpeechWorkerSession::open_verified(&comp_dir, &manifest, open, lease, tight_limits())
            .expect("open_verified must succeed");
    let pid = session.ready().pid;
    assert!(pid > 0);
    assert!(!dropped.load(Ordering::SeqCst));

    // Reuse one worker process across 3 sequential decode windows.
    for idx in 1..=3u64 {
        let pcm = vec![0.0_f32; 1600];
        let res = session.decode(&pcm).expect("decode window");
        assert_eq!(res.header.request_id, idx);
        assert_eq!(res.payload.text, format!("win{idx} \u{0c15}\u{0c48}"));
        assert_eq!(res.payload.precision, NativePrecision::TokenOnset);
        assert!(!dropped.load(Ordering::SeqCst));
    }

    let stats = session.close().expect("clean close");
    assert_eq!(stats.exit_code, Some(0));
    assert!(dropped.load(Ordering::SeqCst));

    // Prove lease drops strictly AFTER child exit using post-CloseAck exit marker.
    let marker = tmp.path().join("worker-exited.marker");
    let (_gen2, open2) = create_generation_dir(tmp.path(), "model gen 2");
    let (lease2, dropped2, marker_seen) = LeaseWitness::new(Some(marker.clone()));
    let child = spawn_mock("normal", Some(&marker));
    let session2 = SpeechWorkerSession::from_child(
        child,
        open2,
        Some(hex_sha('1')),
        Some(hex_sha('2')),
        lease2,
        SpeechWorkerLimits {
            shutdown_timeout: Duration::from_secs(3),
            ..tight_limits()
        },
    )
    .expect("from_child");
    let stats2 = session2.close().expect("close with delayed exit");
    assert_eq!(stats2.exit_code, Some(0));
    assert!(dropped2.load(Ordering::SeqCst));
    assert!(
        marker_seen.load(Ordering::SeqCst),
        "lease MUST drop strictly after worker process has exited"
    );
}

fn t02_shared_worker_frame_state_guards_over_real_pipe() {
    let tmp = tempdir().unwrap();
    let (_gen_dir, open) = create_generation_dir(tmp.path(), "gen");

    // 1. In-bounds DecodeRequest before Open -> NotReady (not TooLarge).
    {
        let mut child = spawn_mock("normal", None);
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (pcm, sha) = encode_pcm_f32le(&[0.0; 160], 240_000).unwrap();
        let req = DecodeRequest {
            request_id: 1,
            profile_id: open.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let frame = Frame::encode_json(MessageKind::DecodeRequest, &req, pcm).unwrap();
        write_frame(&mut stdin, &frame, MAX_REQUEST_BODY_BYTES).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .unwrap()
            .unwrap();
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::NotReady);
        assert!(!child.wait().unwrap().success());
    }

    // 2. Oversized body_len before Open -> TooLarge pre-allocation.
    {
        let mut child = spawn_mock("normal", None);
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let hdr = b"{}";
        let mut raw = Vec::new();
        raw.extend_from_slice(&PROTOCOL_MAGIC);
        raw.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        raw.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        raw.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        raw.extend_from_slice(hdr);
        raw.extend_from_slice(&((MAX_REQUEST_BODY_BYTES as u32) + 8).to_be_bytes());
        stdin.write_all(&raw).unwrap();
        stdin.flush().unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .unwrap()
            .unwrap();
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::TooLarge);
        assert!(!child.wait().unwrap().success());
    }

    // 3. Duplicate OpenRequest -> AlreadyOpen.
    {
        let mut child = spawn_mock("normal", None);
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let open_frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &open_frame, 0).unwrap();
        let ready = read_frame(&mut stdout, 0).unwrap().unwrap();
        assert_eq!(ready.kind, MessageKind::ReadyResponse);
        write_frame(&mut stdin, &open_frame, 0).unwrap();
        drop(stdin);
        let err_f = read_frame(&mut stdout, 0).unwrap().unwrap();
        assert_eq!(err_f.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_f.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::AlreadyOpen);
        assert!(!child.wait().unwrap().success());
    }

    // 4. Profile mismatch -> BadRequest.
    {
        let mut child = spawn_mock("normal", None);
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let open_frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &open_frame, 0).unwrap();
        let ready = read_frame(&mut stdout, 0).unwrap().unwrap();
        assert_eq!(ready.kind, MessageKind::ReadyResponse);
        let (pcm, sha) = encode_pcm_f32le(&[0.0; 160], 240_000).unwrap();
        let bad = DecodeRequest {
            request_id: 1,
            profile_id: "indic-600m-ext2-r1-hi".to_owned(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let frame = Frame::encode_json(MessageKind::DecodeRequest, &bad, pcm).unwrap();
        write_frame(&mut stdin, &frame, MAX_REQUEST_BODY_BYTES).unwrap();
        drop(stdin);
        let err_f = read_frame(&mut stdout, 0).unwrap().unwrap();
        assert_eq!(err_f.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_f.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::BadRequest);
        assert!(!child.wait().unwrap().success());
    }
}

fn t03_large_payload_decode_hang_timeout_reap_and_poison() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");
    let (lease, dropped, _) = LeaseWitness::new(None);
    let child = spawn_mock("decode_hang_ignore_stdin", None);
    let mut session = SpeechWorkerSession::from_child(
        child,
        open,
        Some(hex_sha('1')),
        Some(hex_sha('2')),
        lease,
        tight_limits(),
    )
    .expect("from_child");

    // 320 KiB PCM exceeds OS pipe buffers on Linux, macOS, and Windows.
    let large_pcm = vec![0.125_f32; 80_000];
    let t0 = Instant::now();
    let err = session.decode(&large_pcm).unwrap_err();
    let elapsed = t0.elapsed();
    assert_eq!(err, SpeechWorkerError::Timeout("decode"));
    assert!(
        elapsed < Duration::from_secs(3),
        "large-payload hang must terminate promptly, took {elapsed:?}"
    );
    assert!(dropped.load(Ordering::SeqCst));
    assert!(session.is_terminated());
    assert_eq!(
        session.decode(&[0.0; 16]),
        Err(SpeechWorkerError::SessionClosed)
    );
    assert_eq!(session.close(), Err(SpeechWorkerError::SessionClosed));
}

fn t04_concurrent_reply_timeout_never_deadlocks() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");
    let (lease, dropped, _) = LeaseWitness::new(None);
    let child = spawn_mock("concurrent_reply_spam", None);
    let mut session = SpeechWorkerSession::from_child(
        child,
        open,
        Some(hex_sha('1')),
        Some(hex_sha('2')),
        lease,
        tight_limits(),
    )
    .expect("from_child");

    let t0 = Instant::now();
    let err = session.decode(&[0.0; 16]).unwrap_err();
    assert_eq!(
        err,
        SpeechWorkerError::ProtocolViolation("decode_hdr_mismatch")
    );
    assert!(t0.elapsed() < Duration::from_secs(3));
    assert!(dropped.load(Ordering::SeqCst));
    assert!(session.is_terminated());
}

fn t05_mid_decode_and_startup_cancellation() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Startup cancellation.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("startup_hang", None);
        let start = Instant::now();
        let res = SpeechWorkerSession::from_child_with_cancel(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                startup_timeout: Duration::from_secs(10),
                ..tight_limits()
            },
            &|| start.elapsed() >= Duration::from_millis(80),
        );
        assert!(matches!(res, Err(SpeechWorkerError::Cancelled("startup"))));
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Mid-decode cancellation.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("decode_slow_for_cancel", None);
        let mut session = SpeechWorkerSession::from_child(
            child,
            open,
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                decode_timeout: Duration::from_secs(10),
                ..tight_limits()
            },
        )
        .expect("from_child");
        let start = Instant::now();
        let err = session
            .decode_with_cancel(&[0.0; 32], &|| start.elapsed() >= Duration::from_millis(80))
            .unwrap_err();
        assert_eq!(err, SpeechWorkerError::Cancelled("decode"));
        assert!(start.elapsed() < Duration::from_secs(2));
        assert!(dropped.load(Ordering::SeqCst));
        assert!(session.is_terminated());
    }
}

fn t06_worker_smaller_ready_max_output_bytes_enforced_pre_alloc() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");
    let (lease, dropped, _) = LeaseWitness::new(None);
    let child = spawn_mock("small_output_cap_exceeded", None);
    let mut session = SpeechWorkerSession::from_child(
        child,
        open,
        Some(hex_sha('1')),
        Some(hex_sha('2')),
        lease,
        SpeechWorkerLimits {
            max_output_bytes: 4 * 1024 * 1024,
            ..tight_limits()
        },
    )
    .expect("open with ready.max_output_bytes=256");
    assert_eq!(session.ready().max_output_bytes, 256);

    let err = session.decode(&[0.0; 32]).unwrap_err();
    assert_eq!(err, SpeechWorkerError::ProtocolViolation("body_too_large"));
    assert!(dropped.load(Ordering::SeqCst));
    assert!(session.is_terminated());
    assert_eq!(
        session.decode(&[0.0; 32]),
        Err(SpeechWorkerError::SessionClosed)
    );
}

fn t07_startup_hang_sha_mismatch_and_content_free_worker_error() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Startup timeout.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("startup_hang", None);
        let res = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                startup_timeout: Duration::from_millis(200),
                ..tight_limits()
            },
        );
        assert!(matches!(res, Err(SpeechWorkerError::Timeout("startup"))));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Worker SHA mismatch.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("bad_worker_sha", None);
        let res = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        );
        assert!(matches!(
            res,
            Err(SpeechWorkerError::VerificationFailed("worker_sha_mismatch"))
        ));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // ORT SHA mismatch.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("bad_ort_sha", None);
        let res = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        );
        assert!(matches!(
            res,
            Err(SpeechWorkerError::VerificationFailed("ort_sha_mismatch"))
        ));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Startup ErrorResponse containing SECRET_SENTINEL must not leak into Display.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("startup_error_secret", None);
        let err = match SpeechWorkerSession::from_child(
            child,
            open,
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        ) {
            Ok(_) => panic!("expected WorkerFailed"),
            Err(e) => e,
        };
        assert_eq!(
            err,
            SpeechWorkerError::WorkerFailed {
                code: ErrorCode::VerificationFailed,
                retryable: false,
            }
        );
        assert!(!err.to_string().contains(SECRET_SENTINEL));
        assert!(dropped.load(Ordering::SeqCst));
    }
}

fn t08_close_hang_mid_decode_crash_protocol_violations_and_drop_cleanup() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Close hang.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("close_hang", None);
        let session = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                shutdown_timeout: Duration::from_millis(200),
                ..tight_limits()
            },
        )
        .unwrap();
        let t0 = Instant::now();
        assert_eq!(session.close(), Err(SpeechWorkerError::Timeout("shutdown")));
        assert!(t0.elapsed() < Duration::from_secs(2));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Mid-decode crash / EOF.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("decode_crash_eof", None);
        let mut session = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        )
        .unwrap();
        assert_eq!(
            session.decode(&[0.0; 16]),
            Err(SpeechWorkerError::ProcessExited)
        );
        assert!(dropped.load(Ordering::SeqCst));
        assert!(session.is_terminated());
    }

    // Protocol violations: SPKW magic, wrong request_id, wrong audio_sha256.
    for (mode, expected_reason) in [
        ("decode_spkw_magic", "bad_magic"),
        ("decode_wrong_req_id", "decode_hdr_mismatch"),
        ("decode_wrong_audio_sha", "decode_hdr_mismatch"),
    ] {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock(mode, None);
        let mut session = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        )
        .unwrap();
        assert_eq!(
            session.decode(&[0.0; 16]),
            Err(SpeechWorkerError::ProtocolViolation(expected_reason))
        );
        assert!(dropped.load(Ordering::SeqCst));
        assert!(session.is_terminated());
    }

    // ReadyResponse max_output_bytes == 0 rejected.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("ready_zero_output_cap", None);
        let res = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        );
        assert!(matches!(
            res,
            Err(SpeechWorkerError::ProtocolViolation("ready_invariant"))
        ));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Drop without calling close() kills and reaps cleanly.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("close_hang", None);
        let session = SpeechWorkerSession::from_child(
            child,
            open,
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        )
        .unwrap();
        assert!(!dropped.load(Ordering::SeqCst));
        drop(session);
        assert!(dropped.load(Ordering::SeqCst));
    }
}

fn t09_stderr_flood_bounded_and_content_free() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Success path with >256 KiB stderr noise.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("stderr_flood_ok", None);
        let mut session = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                decode_timeout: Duration::from_secs(5),
                max_stderr_bytes: 4096,
                ..tight_limits()
            },
        )
        .unwrap();
        let res = session
            .decode(&[0.0; 1600])
            .expect("decode succeeds despite stderr flood");
        assert_eq!(res.header.request_id, 1);
        let stats = session.close().expect("close");
        assert_eq!(stats.stderr_bytes_captured, 4096);
        assert!(stats.stderr_truncated);
        assert!(dropped.load(Ordering::SeqCst));
    }

    // Error path with >256 KiB stderr noise + secret in worker error message.
    {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let child = spawn_mock("stderr_flood_err", None);
        let mut session = SpeechWorkerSession::from_child(
            child,
            open,
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                decode_timeout: Duration::from_secs(5),
                max_stderr_bytes: 4096,
                ..tight_limits()
            },
        )
        .unwrap();
        let err = session.decode(&[0.0; 1600]).unwrap_err();
        assert_eq!(
            err,
            SpeechWorkerError::WorkerFailed {
                code: ErrorCode::InferenceFailed,
                retryable: true,
            }
        );
        assert!(!err.to_string().contains(SECRET_SENTINEL));
        assert!(dropped.load(Ordering::SeqCst));
    }
}

fn t10_open_verified_pre_spawn_refusals_and_special_filesystem_entries() {
    let tmp = tempdir().unwrap();
    let comp_dir = tmp.path().join("component");
    let manifest = create_sealed_mock_component(&comp_dir);
    let (gen_dir, open) = create_generation_dir(tmp.path(), "generation");
    verify_disjoint_roots(&comp_dir, &gen_dir).unwrap();

    // 1. Tampered component member refuses before spawning and drops lease.
    {
        let lic = comp_dir.join("LICENSE");
        let orig = fs::read(&lic).unwrap();
        fs::write(&lic, b"TAMPERED").unwrap();
        let (lease, dropped, _) = LeaseWitness::new(None);
        let res = SpeechWorkerSession::open_verified(
            &comp_dir,
            &manifest,
            open.clone(),
            lease,
            tight_limits(),
        );
        assert!(matches!(res, Err(SpeechWorkerError::VerificationFailed(_))));
        assert!(dropped.load(Ordering::SeqCst));
        fs::write(&lic, orig).unwrap();
    }

    // 2. Overlapping generation_dir inside component root refuses pre-spawn.
    {
        let mut bad_open = open.clone();
        bad_open.generation_dir = SpeechWorkerClient::validate_generation_path(&comp_dir).unwrap();
        let (lease, dropped, _) = LeaseWitness::new(None);
        let res = SpeechWorkerSession::open_verified(
            &comp_dir,
            &manifest,
            bad_open,
            lease,
            tight_limits(),
        );
        assert!(matches!(res, Err(SpeechWorkerError::VerificationFailed(_))));
        assert!(dropped.load(Ordering::SeqCst));
    }

    // 3. Unix: POSIX FIFO at component-manifest.json and member path fails fast without blocking.
    #[cfg(unix)]
    {
        let fifo_comp = tmp.path().join("fifo_manifest_comp");
        let fifo_manifest = create_sealed_mock_component(&fifo_comp);
        let mf_path = fifo_comp.join(COMPONENT_MANIFEST_FILENAME);
        fs::remove_file(&mf_path).unwrap();
        let st = Command::new("mkfifo")
            .arg(&mf_path)
            .status()
            .expect("mkfifo");
        assert!(st.success(), "mkfifo failed");
        let t0 = Instant::now();
        assert!(verify_installed_component(&fifo_comp, &fifo_manifest).is_err());
        assert!(t0.elapsed() < Duration::from_secs(1));

        let fifo_member_comp = tmp.path().join("fifo_member_comp");
        let fifo_member_manifest = create_sealed_mock_component(&fifo_member_comp);
        let lic_path = fifo_member_comp.join("LICENSE");
        fs::remove_file(&lic_path).unwrap();
        let st = Command::new("mkfifo")
            .arg(&lic_path)
            .status()
            .expect("mkfifo");
        assert!(st.success(), "mkfifo failed");
        let t1 = Instant::now();
        assert!(verify_installed_component(&fifo_member_comp, &fifo_member_manifest).is_err());
        assert!(t1.elapsed() < Duration::from_secs(1));
    }

    // 4. Windows: unprivileged NTFS directory junction fails verify_installed_component
    //    and verify_disjoint_roots.
    #[cfg(windows)]
    {
        let junction_comp = tmp.path().join("junction_comp");
        let status = Command::new("cmd")
            .args([
                "/d",
                "/c",
                "mklink",
                "/J",
                junction_comp.to_str().unwrap(),
                comp_dir.to_str().unwrap(),
            ])
            .status()
            .expect("cmd mklink /J");
        assert!(status.success(), "mklink /J failed");
        assert!(verify_installed_component(&junction_comp, &manifest).is_err());
        assert!(verify_disjoint_roots(&junction_comp, &gen_dir).is_err());
        let _ = fs::remove_dir(&junction_comp);
    }
}

fn t11_lease_waits_for_every_io_thread() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Each case ends the session its own way with one pipe still held after the
    // worker is dead, so exactly one I/O thread is left to join.
    for (case, mode, held_pipe) in [
        ("failed_startup", "bad_worker_sha", "stderr"),
        ("decode_timeout", "decode_hang_ignore_stdin", "stdin"),
        ("drop", "normal", "stdout"),
        ("clean_close", "normal", "stderr"),
    ] {
        let marker = tmp.path().join(format!("{case}.marker"));
        let (lease, dropped, released_before_drop) = LeaseWitness::new(Some(marker.clone()));
        let child = mock_command(mode, None)
            .env(MOCK_HELD_PIPE_ENV, held_pipe)
            .env(MOCK_PIPE_MARKER_ENV, &marker)
            .spawn()
            .expect("spawn mock worker");
        let opened = SpeechWorkerSession::from_child(
            child,
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            tight_limits(),
        );
        match case {
            "failed_startup" => assert_eq!(
                opened.err(),
                Some(SpeechWorkerError::VerificationFailed("worker_sha_mismatch"))
            ),
            "decode_timeout" => {
                let mut session = opened.unwrap();
                // More than a pipe holds, so the stdin thread is blocked in its write.
                assert_eq!(
                    session.decode(&vec![0.125_f32; 80_000]),
                    Err(SpeechWorkerError::Timeout("decode"))
                );
            }
            "drop" => drop(opened.unwrap()),
            _ => assert_eq!(opened.unwrap().close().unwrap().exit_code, Some(0)),
        }
        assert!(dropped.load(Ordering::SeqCst), "{case}: lease kept");
        assert!(
            released_before_drop.load(Ordering::SeqCst),
            "{case}: lease dropped before the {held_pipe} thread was joined"
        );
    }
}

fn t12_close_classifies_a_bad_reply_and_a_bad_exit() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    // Only a worker that acknowledges and then hangs is given until the deadline.
    for (mode, shutdown_timeout, expected) in [
        (
            "close_wrong_reply",
            Duration::from_secs(20),
            SpeechWorkerError::Timeout("shutdown"),
        ),
        (
            "close_ack_then_hang",
            Duration::from_secs(2),
            SpeechWorkerError::ProcessExited,
        ),
        (
            "close_ack_then_fail",
            Duration::from_secs(20),
            SpeechWorkerError::ProcessExited,
        ),
    ] {
        let (lease, dropped, _) = LeaseWitness::new(None);
        let session = SpeechWorkerSession::from_child(
            spawn_mock(mode, None),
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                shutdown_timeout,
                ..tight_limits()
            },
        )
        .unwrap();
        let t0 = Instant::now();
        assert_eq!(session.close(), Err(expected), "{mode}");
        let elapsed = t0.elapsed();
        assert!(elapsed < Duration::from_secs(10), "{mode}: {elapsed:?}");
        if mode == "close_ack_then_hang" {
            assert!(elapsed >= shutdown_timeout, "{mode}: {elapsed:?}");
        }
        assert!(dropped.load(Ordering::SeqCst), "{mode}");
    }
}

fn t13_stderr_count_below_at_and_over_the_cap() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");

    for (cap, captured, truncated) in [
        (STDERR_EXACT_BYTES + 1, STDERR_EXACT_BYTES, false),
        (STDERR_EXACT_BYTES, STDERR_EXACT_BYTES, false),
        (STDERR_EXACT_BYTES - 1, STDERR_EXACT_BYTES - 1, true),
        (0, 0, true),
    ] {
        let (lease, _dropped, _) = LeaseWitness::new(None);
        let stats = SpeechWorkerSession::from_child(
            spawn_mock("stderr_exact", None),
            open.clone(),
            Some(hex_sha('1')),
            Some(hex_sha('2')),
            lease,
            SpeechWorkerLimits {
                max_stderr_bytes: cap,
                ..tight_limits()
            },
        )
        .unwrap()
        .close()
        .unwrap();
        assert_eq!(
            (stats.stderr_bytes_captured, stats.stderr_truncated),
            (captured, truncated),
            "cap {cap}"
        );
    }
}

fn t14_refused_audio_stops_the_worker() {
    let tmp = tempdir().unwrap();
    let (_gen, open) = create_generation_dir(tmp.path(), "gen");
    let (lease, dropped, _) = LeaseWitness::new(None);
    let mut session = SpeechWorkerSession::from_child(
        spawn_mock("normal", None),
        open,
        Some(hex_sha('1')),
        Some(hex_sha('2')),
        lease,
        tight_limits(),
    )
    .unwrap();
    assert_eq!(
        session.decode(&[]),
        Err(SpeechWorkerError::ProtocolViolation("invalid_pcm_input"))
    );
    assert!(dropped.load(Ordering::SeqCst));
    assert!(session.is_terminated());
    assert_eq!(
        session.decode(&[0.0; 16]),
        Err(SpeechWorkerError::SessionClosed)
    );
}

// ============================================================================
// Minimal libtest-compatible Custom Harness
// ============================================================================

type TestFn = (&'static str, fn());

const TESTS: &[TestFn] = &[
    (
        "t01_open_verified_happy_path_multi_window_and_env_isolation",
        t01_open_verified_happy_path_multi_window_and_env_isolation,
    ),
    (
        "t02_shared_worker_frame_state_guards_over_real_pipe",
        t02_shared_worker_frame_state_guards_over_real_pipe,
    ),
    (
        "t03_large_payload_decode_hang_timeout_reap_and_poison",
        t03_large_payload_decode_hang_timeout_reap_and_poison,
    ),
    (
        "t04_concurrent_reply_timeout_never_deadlocks",
        t04_concurrent_reply_timeout_never_deadlocks,
    ),
    (
        "t05_mid_decode_and_startup_cancellation",
        t05_mid_decode_and_startup_cancellation,
    ),
    (
        "t06_worker_smaller_ready_max_output_bytes_enforced_pre_alloc",
        t06_worker_smaller_ready_max_output_bytes_enforced_pre_alloc,
    ),
    (
        "t07_startup_hang_sha_mismatch_and_content_free_worker_error",
        t07_startup_hang_sha_mismatch_and_content_free_worker_error,
    ),
    (
        "t08_close_hang_mid_decode_crash_protocol_violations_and_drop_cleanup",
        t08_close_hang_mid_decode_crash_protocol_violations_and_drop_cleanup,
    ),
    (
        "t09_stderr_flood_bounded_and_content_free",
        t09_stderr_flood_bounded_and_content_free,
    ),
    (
        "t10_open_verified_pre_spawn_refusals_and_special_filesystem_entries",
        t10_open_verified_pre_spawn_refusals_and_special_filesystem_entries,
    ),
    (
        "t11_lease_waits_for_every_io_thread",
        t11_lease_waits_for_every_io_thread,
    ),
    (
        "t12_close_classifies_a_bad_reply_and_a_bad_exit",
        t12_close_classifies_a_bad_reply_and_a_bad_exit,
    ),
    (
        "t13_stderr_count_below_at_and_over_the_cap",
        t13_stderr_count_below_at_and_over_the_cap,
    ),
    (
        "t14_refused_audio_stops_the_worker",
        t14_refused_audio_stops_the_worker,
    ),
];

fn main() {
    if let Some(mode) = detect_mock_worker_mode() {
        run_mock_worker(&mode);
    }

    let mut list_only = false;
    let mut exact = false;
    let mut filters: Vec<String> = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" => list_only = true,
            "--exact" => exact = true,
            "--nocapture" | "--show-output" | "--quiet" | "-q" => {}
            "--test-threads" | "--format" | "--color" => {
                let _ = args.next();
            }
            s if s.starts_with("--test-threads=")
                || s.starts_with("--format=")
                || s.starts_with("--color=") => {}
            s if s.starts_with('-') => {}
            filter => filters.push(filter.to_owned()),
        }
    }

    let selected: Vec<&TestFn> = TESTS
        .iter()
        .filter(|(name, _)| {
            if filters.is_empty() {
                true
            } else if exact {
                filters.iter().any(|f| f == name)
            } else {
                filters.iter().any(|f| name.contains(f.as_str()))
            }
        })
        .collect();

    if list_only {
        for (name, _) in &selected {
            println!("{name}: test");
        }
        return;
    }

    let filtered_out = TESTS.len() - selected.len();
    println!("\nrunning {} tests", selected.len());
    let started = Instant::now();
    let mut passed = 0usize;
    let mut failed = 0usize;

    for (name, func) in selected {
        let res = std::panic::catch_unwind(func);
        match res {
            Ok(()) => {
                println!("test {name} ... ok");
                passed += 1;
            }
            Err(_) => {
                println!("test {name} ... FAILED");
                failed += 1;
            }
        }
    }

    let status_word = if failed == 0 { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {status_word}. {passed} passed; {failed} failed; 0 ignored; 0 measured; {filtered_out} filtered out; finished in {:.2}s\n",
        started.elapsed().as_secs_f64()
    );
    if failed > 0 {
        std::process::exit(101);
    }
}
