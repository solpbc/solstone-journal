// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! AC16: prove the standalone native transcribe binary composes its helper seams.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;

use serde_json::{Value, json};
#[cfg(target_os = "linux")]
use solstone_core_local::install::{manifest, pins};
#[cfg(target_os = "linux")]
use solstone_core_parakeet_wire::{
    DEFAULT_MAX_AUDIO_SECONDS, DEFAULT_MAX_OUTPUT_BYTES, DEFAULT_MAX_REQUEST_BODY_BYTES, Frame,
    HealthResponse, HealthStatus, MessageKind, NormalizedTranscript, NormalizedWord, SAMPLE_RATE,
    TranscribePcmRequest, TranscribePcmResponse, read_frame, sha256_hex,
    transport::unix::{UnixSocketLease, peer_is_this_account, resolve_unix_socket_path},
    write_frame,
};

const TRANSCRIBE: &str = env!("CARGO_BIN_EXE_solstone-transcribe");
const VAD_STUB: &str = env!("CARGO_BIN_EXE_solstone-transcribe-vad-stub");
const SPEAKERS_STUB: &str = env!("CARGO_BIN_EXE_solstone-transcribe-speakers-stub");

#[cfg(target_os = "linux")]
#[test]
fn standalone_binary_reaches_transcript_publication_with_stubbed_onnx_helpers() {
    let temporary = tempfile::tempdir().expect("temporary journal");
    let journal = temporary.path();
    let segment = journal.join("chronicle/20260810/audio/120000_1");
    fs::create_dir_all(&segment).expect("segment directory");
    let audio = segment.join("audio.wav");
    fs::copy(fixture_audio(), &audio).expect("copy parakeet sample");

    let assets = journal.join("model-assets");
    fs::create_dir_all(&assets).expect("model assets directory");
    for name in [
        "firered_vad.onnx",
        "wespeaker-resnet34-256.onnx",
        "pyannote-segmentation-3.0.onnx",
    ] {
        fs::copy(model_asset(name), assets.join(name)).expect("copy model asset");
    }

    install_parakeet_model(journal);
    let server = ParakeetStub::start(journal);
    assert!(
        !journal.join("health/parakeet-cpp.port").exists(),
        "framed IPC path uses Unix socket without a loopback port file"
    );

    let output = Command::new(TRANSCRIBE)
        .arg("--backend")
        .arg("parakeet-cpp")
        .arg(&audio)
        .env("SOLSTONE_JOURNAL", journal)
        .env("SOL_SKIP_SUPERVISOR_CHECK", "1")
        .env("SOLSTONE_VAD_BINARY", VAD_STUB)
        .env("SOLSTONE_SPEAKERS_ANALYZE_BINARY", SPEAKERS_STUB)
        .env("SOLSTONE_TRANSCRIBE_MODEL_ASSETS_DIR", &assets)
        .output()
        .expect("start standalone transcribe binary");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    server.join();

    let jsonl = audio.with_extension("jsonl");
    let npz = audio.with_extension("npz");
    assert!(jsonl.is_file(), "transcript must be published");
    assert!(npz.is_file(), "embedding sidecar must be published");
    assert!(
        audio.is_file(),
        "successful transcription must retain owner media"
    );

    let mut lines = BufReader::new(fs::File::open(jsonl).expect("open JSONL")).lines();
    let header: Value = serde_json::from_str(&lines.next().expect("header line").expect("header"))
        .expect("header JSON");
    assert_eq!(header["_solstone_processing"]["state"], "analyzed");
    let statement: Value =
        serde_json::from_str(&lines.next().expect("statement line").expect("statement"))
            .expect("statement JSON");
    assert_eq!(statement["text"], "Hello world.");
}

/// A recording goes to Parakeet only where its model is installed.
#[cfg(target_os = "linux")]
fn install_parakeet_model(journal: &Path) {
    let key = pins::parakeet_artifact_key(std::env::consts::OS, std::env::consts::ARCH)
        .expect("host supports Parakeet");
    let paths = pins::parakeet_paths(journal, &key);
    let model = PathBuf::from(paths["model_path"].as_str().expect("model path"));
    let root = model.parent().expect("model directory");
    fs::create_dir_all(root).expect("model directory");
    fs::write(&model, b"parakeet model").expect("model fixture");
    let built = manifest::build_manifest(
        "parakeet",
        "parakeet-model",
        "target",
        json!({"pin_identity": pins::parakeet_model_identity()}),
        manifest::inventory_for_tree(root, "model").expect("model inventory"),
        None,
        None,
    )
    .expect("model manifest");
    manifest::write_manifest(&manifest::artifact_manifest_path(root), &built)
        .expect("write model manifest");
}

#[cfg(target_os = "linux")]
fn fixture_audio() -> PathBuf {
    repository_root().join("core/fixtures/parakeet_sample.wav")
}

#[cfg(target_os = "linux")]
fn model_asset(name: &str) -> PathBuf {
    repository_root().join("core/models/assets").join(name)
}

#[cfg(target_os = "linux")]
fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf()
}

#[cfg(target_os = "linux")]
struct ParakeetStub {
    thread: thread::JoinHandle<()>,
}

#[cfg(target_os = "linux")]
impl ParakeetStub {
    fn start(journal: &Path) -> Self {
        let journal = journal.to_path_buf();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<()>(1);
        let thread = thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .enable_time()
                .build()
                .expect("tokio rt");
            rt.block_on(async move {
                let resolved = resolve_unix_socket_path(&journal).expect("resolve socket");
                let lease = UnixSocketLease::bind(&resolved).await.expect("bind socket");
                ready_tx.send(()).expect("signal ready");
                let (mut stream, _) = lease.listener().accept().await.expect("accept client");
                assert!(peer_is_this_account(&stream));
                let health_req = read_frame(&mut stream, DEFAULT_MAX_REQUEST_BODY_BYTES)
                    .await
                    .expect("read health");
                assert_eq!(health_req.kind, MessageKind::HealthRequest);
                let health_resp = Frame::encode_json(
                    MessageKind::HealthResponse,
                    &HealthResponse {
                        status: HealthStatus::Ready,
                        abi_version: 10,
                        lib_version: "0.6.1-stub".to_owned(),
                        backend: "cpu".to_owned(),
                        device: "cpu".to_owned(),
                        threads: 1,
                        pid: std::process::id(),
                        max_audio_seconds: DEFAULT_MAX_AUDIO_SECONDS,
                        max_request_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
                        max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
                    },
                    Vec::new(),
                )
                .expect("encode health");
                write_frame(&mut stream, &health_resp, DEFAULT_MAX_OUTPUT_BYTES)
                    .await
                    .expect("write health");

                while let Ok(req_frame) =
                    read_frame(&mut stream, DEFAULT_MAX_REQUEST_BODY_BYTES).await
                {
                    assert_eq!(req_frame.kind, MessageKind::TranscribePcmRequest);
                    let header: TranscribePcmRequest =
                        req_frame.decode_header().expect("decode pcm header");
                    assert_eq!(header.sample_rate, SAMPLE_RATE);
                    assert_eq!(req_frame.body.len(), header.samples_len as usize * 4);
                    let digest = sha256_hex(&req_frame.body);
                    assert_eq!(header.audio_sha256, digest);
                    let transcript = NormalizedTranscript {
                        text: "Hello world.".to_owned(),
                        frame_sec: 0.08,
                        duration: f64::from(header.samples_len) / f64::from(SAMPLE_RATE),
                        words: vec![
                            NormalizedWord {
                                word: "Hello".to_owned(),
                                start: 0.0,
                                end: 0.3,
                                conf: Some(0.99),
                            },
                            NormalizedWord {
                                word: "world.".to_owned(),
                                start: 0.3,
                                end: 0.7,
                                conf: Some(0.99),
                            },
                        ],
                    };
                    let body = serde_json::to_vec(&transcript).expect("encode transcript");
                    let resp = Frame::encode_json(
                        MessageKind::TranscribePcmResponse,
                        &TranscribePcmResponse {
                            request_id: header.request_id,
                            audio_sha256: digest,
                            duration_sec: f64::from(header.samples_len) / f64::from(SAMPLE_RATE),
                            elapsed_ms: 1,
                        },
                        body,
                    )
                    .expect("encode pcm response");
                    write_frame(&mut stream, &resp, DEFAULT_MAX_OUTPUT_BYTES)
                        .await
                        .expect("write pcm response");
                }
            });
        });
        ready_rx.recv().expect("stub bound");
        Self { thread }
    }

    fn join(self) {
        self.thread.join().expect("parakeet stub thread");
    }
}
