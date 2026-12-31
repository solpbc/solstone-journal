// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Subprocess tests for `CoreMlWorkerSession` against a mock Core ML helper.
//!
//! `harness = false`: the test binary doubles as the mock helper. The session
//! launches the helper with no arguments, a cleared environment and the model
//! directory as its working directory, so the mock recognises itself by a
//! marker file there, which also names the behaviour to play.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use solstone_core_speech_wire::{
    COREML_MAX_WINDOW_SAMPLES, CloseAck, CoreMlAdapter, CoreMlComputeUnits, CoreMlDecoderVariant,
    CoreMlMember, CoreMlOpenRequest, CoreMlReadyResponse, CoreMlWorkerSession, DecodePayload,
    DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
    MessageKind, NativePrecision, PROTOCOL_VERSION, SAMPLE_RATE, SpeechWorkerError,
    SpeechWorkerLimits, read_worker_request_frame, validate_decode_payload, write_frame,
};

const MARKER: &str = "mock-coreml-helper.mode";
const ENV_DUMP: &str = "mock-coreml-helper.env";

// ============================================================================
// Mock helper (runs in the child)
// ============================================================================

fn detect_mock_mode() -> Option<String> {
    if env::args_os().len() != 1 {
        return None;
    }
    fs::read_to_string(MARKER).ok()
}

fn send<T: serde::Serialize>(out: &mut dyn Write, kind: MessageKind, header: &T, body: Vec<u8>) {
    let frame = Frame::encode_json(kind, header, body).unwrap();
    write_frame(out, &frame, usize::MAX).unwrap();
    out.flush().unwrap();
}

fn ready_for(open: &CoreMlOpenRequest, mode: &str) -> CoreMlReadyResponse {
    CoreMlReadyResponse {
        protocol_version: PROTOCOL_VERSION,
        adapter: open.adapter,
        profile_id: open.profile_id.clone(),
        model_revision: open.model_revision.clone(),
        decoder_variant: open.decoder_variant,
        worker_version: "1.0.0".to_owned(),
        fluidaudio_version: "0.18.8".to_owned(),
        provider: "coreml".to_owned(),
        encoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
        decoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
        alignment_compute_units: if mode == "gpu_alignment" {
            CoreMlComputeUnits::CpuAndGpu
        } else {
            CoreMlComputeUnits::CpuOnly
        },
        cache_length: 256,
        language_tag: open.language_tag.clone(),
        sample_rate: open.sample_rate,
        max_window_samples: open.max_window_samples,
        max_output_bytes: 4 * 1024 * 1024,
        member_digests: open.members.clone(),
        pid: std::process::id(),
    }
}

fn run_mock_helper(mode: &str) -> ! {
    let env_dump: BTreeMap<String, String> = env::vars().collect();
    fs::write(ENV_DUMP, serde_json::to_vec(&env_dump).unwrap()).unwrap();

    let mut input = BufReader::new(io::stdin().lock());
    let mut output = BufWriter::new(io::stdout().lock());
    let mut window = None;
    loop {
        let Ok(Some(frame)) = read_worker_request_frame(&mut input, window) else {
            std::process::exit(0);
        };
        match frame.kind {
            MessageKind::OpenRequest => {
                let open: CoreMlOpenRequest = frame.decode_header().unwrap();
                if mode == "refuse_open" {
                    let error = ErrorResponse::new(
                        None,
                        ErrorCode::VerificationFailed,
                        false,
                        "model file verification failed",
                    );
                    send(&mut output, MessageKind::ErrorResponse, &error, Vec::new());
                    std::process::exit(1);
                }
                window = Some(open.max_window_samples);
                send(
                    &mut output,
                    MessageKind::ReadyResponse,
                    &ready_for(&open, mode),
                    Vec::new(),
                );
            }
            MessageKind::DecodeRequest => {
                let request: DecodeRequest = frame.decode_header().unwrap();
                if mode == "fail_decode" {
                    let error = ErrorResponse::new(
                        Some(request.request_id),
                        ErrorCode::InferenceFailed,
                        false,
                        "speech decode failed",
                    );
                    send(&mut output, MessageKind::ErrorResponse, &error, Vec::new());
                    continue;
                }
                let header = DecodeResponseHeader {
                    request_id: request.request_id,
                    profile_id: request.profile_id.clone(),
                    audio_sha256: request.audio_sha256.clone(),
                    samples_len: request.samples_len,
                    elapsed_ms: 1,
                };
                let payload = DecodePayload {
                    precision: NativePrecision::WordInterval,
                    text: "hello world".to_owned(),
                    fragments: vec![
                        DecodedFragment {
                            join: "hello".to_owned(),
                            start_sample: 160,
                            end_sample: 3_200,
                            confidence: None,
                        },
                        DecodedFragment {
                            join: " world".to_owned(),
                            start_sample: 3_200,
                            end_sample: request.samples_len,
                            confidence: None,
                        },
                    ],
                    suppression: None,
                };
                send(
                    &mut output,
                    MessageKind::DecodeResponse,
                    &header,
                    serde_json::to_vec(&payload).unwrap(),
                );
            }
            MessageKind::CloseRequest => {
                send(&mut output, MessageKind::CloseAck, &CloseAck {}, Vec::new());
                std::process::exit(0);
            }
            _ => std::process::exit(2),
        }
    }
}

// ============================================================================
// Tests (run in the parent)
// ============================================================================

fn open_request(model_dir: &Path) -> CoreMlOpenRequest {
    CoreMlOpenRequest {
        protocol_version: PROTOCOL_VERSION,
        adapter: CoreMlAdapter::FluidaudioCohereV1,
        profile_id: "cohere-nano-coreml".to_owned(),
        model_dir: model_dir.to_str().unwrap().to_owned(),
        model_revision: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f".to_owned(),
        decoder_variant: CoreMlDecoderVariant::V5int8,
        members: vec![CoreMlMember {
            path: "encoder.mlmodelc/weights/weight.bin".to_owned(),
            size_bytes: 1,
            sha256: "a".repeat(64),
        }],
        sample_rate: SAMPLE_RATE,
        max_window_samples: COREML_MAX_WINDOW_SAMPLES,
        language_tag: "en".to_owned(),
    }
}

fn limits() -> SpeechWorkerLimits {
    SpeechWorkerLimits {
        decode_timeout: Duration::from_secs(20),
        ..SpeechWorkerLimits::default()
    }
}

fn model_dir(mode: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(MARKER), mode).unwrap();
    dir
}

fn open(dir: &Path) -> Result<CoreMlWorkerSession<()>, SpeechWorkerError> {
    let helper = env::current_exe().unwrap();
    CoreMlWorkerSession::open(&helper, open_request(dir), (), limits(), &|| false)
}

fn open_decode_close_with_only_home_in_the_helper_env() {
    let dir = model_dir("happy");
    let mut session = open(dir.path()).unwrap();
    assert_eq!(
        session.ready().alignment_compute_units,
        CoreMlComputeUnits::CpuOnly
    );
    let samples = vec![0.01_f32; 16_000];
    let result = session.decode_with_cancel(&samples, &|| false).unwrap();
    assert_eq!(result.payload.text, "hello world");
    assert_eq!(
        validate_decode_payload(&result.payload, u32::try_from(samples.len()).unwrap()),
        Ok(())
    );
    let second = session.decode_with_cancel(&samples, &|| false).unwrap();
    assert_eq!(second.header.request_id, result.header.request_id + 1);
    let stats = session.close().unwrap();
    assert_eq!(stats.exit_code, Some(0));

    let seen: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(dir.path().join(ENV_DUMP)).unwrap()).unwrap();
    let mut expected = BTreeMap::new();
    if let Ok(home) = env::var("HOME") {
        expected.insert("HOME".to_owned(), home);
    }
    // The parent's PATH (and everything else) is gone; HOME alone survives so
    // the compiled Neural Engine plan persists across launches.
    assert!(env::var_os("PATH").is_some());
    assert_eq!(seen, expected);
}

fn ready_without_cpu_alignment_is_refused() {
    let dir = model_dir("gpu_alignment");
    assert_eq!(
        open(dir.path()).err(),
        Some(SpeechWorkerError::ProtocolViolation("ready_invariant"))
    );
}

fn helper_refusing_its_files_fails_the_open() {
    let dir = model_dir("refuse_open");
    assert_eq!(
        open(dir.path()).err(),
        Some(SpeechWorkerError::WorkerFailed {
            code: ErrorCode::VerificationFailed,
            retryable: false
        })
    );
}

fn decode_error_stops_the_helper() {
    let dir = model_dir("fail_decode");
    let mut session = open(dir.path()).unwrap();
    assert!(matches!(
        session.decode_with_cancel(&[0.01; 1_600], &|| false),
        Err(SpeechWorkerError::WorkerFailed {
            code: ErrorCode::InferenceFailed,
            ..
        })
    ));
    assert!(session.is_terminated());
    assert_eq!(
        session.decode_with_cancel(&[0.01; 1_600], &|| false).err(),
        Some(SpeechWorkerError::SessionClosed)
    );
}

fn oversized_window_and_relative_helper_never_spawn() {
    let dir = model_dir("happy");
    let mut session = open(dir.path()).unwrap();
    let too_long = vec![0.0_f32; COREML_MAX_WINDOW_SAMPLES as usize + 1];
    assert!(session.decode_with_cancel(&too_long, &|| false).is_err());
    assert!(
        CoreMlWorkerSession::open(
            Path::new("relative-helper"),
            open_request(dir.path()),
            (),
            limits(),
            &|| false
        )
        .is_err()
    );
}

type TestFn = fn();

const TESTS: &[(&str, TestFn)] = &[
    (
        "open_decode_close_with_only_home_in_the_helper_env",
        open_decode_close_with_only_home_in_the_helper_env,
    ),
    (
        "ready_without_cpu_alignment_is_refused",
        ready_without_cpu_alignment_is_refused,
    ),
    (
        "helper_refusing_its_files_fails_the_open",
        helper_refusing_its_files_fails_the_open,
    ),
    (
        "decode_error_stops_the_helper",
        decode_error_stops_the_helper,
    ),
    (
        "oversized_window_and_relative_helper_never_spawn",
        oversized_window_and_relative_helper_never_spawn,
    ),
];

fn main() {
    if let Some(mode) = detect_mock_mode() {
        run_mock_helper(&mode);
    }
    let mut list_only = false;
    let mut exact = false;
    let mut filters: Vec<String> = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" => list_only = true,
            "--exact" => exact = true,
            "--test-threads" | "--format" | "--color" => {
                let _ = args.next();
            }
            s if s.starts_with('-') => {}
            filter => filters.push(filter.to_owned()),
        }
    }
    let selected: Vec<&(&str, TestFn)> = TESTS
        .iter()
        .filter(|(name, _)| {
            filters.is_empty()
                || filters.iter().any(|f| {
                    if exact {
                        f == name
                    } else {
                        name.contains(f.as_str())
                    }
                })
        })
        .collect();
    if list_only {
        for (name, _) in &selected {
            println!("{name}: test");
        }
        return;
    }
    println!("\nrunning {} tests", selected.len());
    let started = Instant::now();
    let mut failed = 0usize;
    for (name, func) in &selected {
        if std::panic::catch_unwind(func).is_ok() {
            println!("test {name} ... ok");
        } else {
            println!("test {name} ... FAILED");
            failed += 1;
        }
    }
    println!(
        "\ntest result: {}. {} passed; {failed} failed; 0 ignored; 0 measured; {} filtered out; finished in {:.2}s\n",
        if failed == 0 { "ok" } else { "FAILED" },
        selected.len() - failed,
        TESTS.len() - selected.len(),
        started.elapsed().as_secs_f64()
    );
    if failed > 0 {
        std::process::exit(101);
    }
}
