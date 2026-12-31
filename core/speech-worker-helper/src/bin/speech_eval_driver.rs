// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Standalone qualification driver for `solstone-speech-worker`.
//!
//! Spawns a staged `solstone-speech-worker` over inherited stdin/stdout pipes,
//! executes `Open` -> `Ready` -> `Decode*` -> `Close` on 16 kHz mono WAV inputs
//! (windowed at 15 s / 1.5 s overlap), and runs built-in negative security and
//! corruption checks against exact expected `ErrorCode` values.

use std::env;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_speech_wire::{
    AdapterKind, CloseRequest, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload, DecodeRequest,
    DecodeResponseHeader, ErrorCode, ErrorResponse, Frame, HelperProtocol, MAX_REQUEST_BODY_BYTES,
    MemoryProfile, MessageKind, ModelMember, ModelRole, OpenRequest, PROTOCOL_MAGIC,
    PROTOCOL_VERSION, ReadyResponse, SAMPLE_RATE, encode_pcm_f32le, read_frame,
    validate_decode_payload, validate_ready_response, write_frame,
};

fn hash_file(path: &Path) -> Result<(u64, String), String> {
    let mut f = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let d = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in d {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok((total, hex))
}

/// Minimal 16-bit PCM / 32-bit float mono 16 kHz WAV reader for cleared public fixtures.
fn read_wav_f32_mono_16k(path: &Path) -> Result<Vec<f32>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(format!("not a WAV file: {}", path.display()));
    }
    let mut pos = 12usize;
    let mut audio_format = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        pos += 8;
        if pos + size > bytes.len() {
            return Err("truncated WAV chunk".to_owned());
        }
        if id == b"fmt " && size >= 16 {
            audio_format = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            channels = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]);
            sample_rate = u32::from_le_bytes([
                bytes[pos + 4],
                bytes[pos + 5],
                bytes[pos + 6],
                bytes[pos + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([bytes[pos + 14], bytes[pos + 15]]);
        } else if id == b"data" {
            data_slice = Some(&bytes[pos..pos + size]);
        }
        pos += size + (size & 1);
    }

    if sample_rate != SAMPLE_RATE || channels != 1 {
        return Err(format!(
            "expected 16kHz mono WAV, got {sample_rate} Hz / {channels} ch in {}",
            path.display()
        ));
    }
    let data = data_slice.ok_or_else(|| "WAV missing data chunk".to_owned())?;
    let mut out = Vec::new();
    match (audio_format, bits_per_sample) {
        (1, 16) => {
            for c in data.chunks_exact(2) {
                let v = i16::from_le_bytes([c[0], c[1]]);
                out.push(f32::from(v) / 32768.0);
            }
        }
        (3, 32) => {
            for c in data.chunks_exact(4) {
                out.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
        }
        _ => {
            return Err(format!(
                "unsupported WAV format={audio_format} bits={bits_per_sample}"
            ));
        }
    }
    Ok(out)
}

fn spawn_worker(worker_exe: &Path, poison_env: bool) -> Result<std::process::Child, String> {
    let mut cmd = Command::new(worker_exe);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("ORT_DYLIB_PATH");
    if poison_env {
        cmd.env("LD_LIBRARY_PATH", "/nonexistent/poison/dir")
            .env("DYLD_LIBRARY_PATH", "/nonexistent/poison/dir");
    } else {
        cmd.env_remove("LD_LIBRARY_PATH")
            .env_remove("DYLD_LIBRARY_PATH");
    }
    cmd.spawn()
        .map_err(|e| format!("spawn {}: {e}", worker_exe.display()))
}

fn make_open_request(
    profile_id: &str,
    model_dir: &Path,
    graph_name: &str,
    weights_name: &str,
    tokens_name: &str,
    threads: u16,
    window_samples: u32,
) -> Result<OpenRequest, String> {
    let (g_sz, g_sha) = hash_file(&model_dir.join(graph_name))?;
    let (w_sz, w_sha) = hash_file(&model_dir.join(weights_name))?;
    let (t_sz, t_sha) = hash_file(&model_dir.join(tokens_name))?;
    let gen_dir_utf8 = OpenRequest::validate_generation_path(model_dir)
        .map_err(|e| format!("invalid generation path: {e}"))?;
    Ok(OpenRequest {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        profile_id: profile_id.to_owned(),
        generation_id: None,
        adapter: AdapterKind::SherpaNemoCtcV1,
        generation_dir: gen_dir_utf8,
        members: vec![
            ModelMember {
                role: ModelRole::Graph,
                filename: graph_name.to_owned(),
                size_bytes: g_sz,
                sha256: g_sha,
            },
            ModelMember {
                role: ModelRole::ExternalWeights,
                filename: weights_name.to_owned(),
                size_bytes: w_sz,
                sha256: w_sha,
            },
            ModelMember {
                role: ModelRole::Tokens,
                filename: tokens_name.to_owned(),
                size_bytes: t_sz,
                sha256: t_sha,
            },
        ],
        num_threads: threads,
        sample_rate: SAMPLE_RATE,
        max_window_samples: window_samples,
        expected_vocab_size: Some(5633),
        expected_subsampling_factor: Some(8),
        memory_profile: None,
        language_tag: None,
    })
}

fn run_negative_suite(
    worker_exe: &Path,
    model_dir: &Path,
    graph_name: &str,
    weights_name: &str,
    tokens_name: &str,
) -> Result<serde_json::Value, String> {
    let mut checks = Vec::new();

    // 1. In-bounds DecodeRequest before Open/Ready must hit the session-state guard (NotReady).
    {
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (pcm_bytes, sha) = encode_pcm_f32le(&[0.0; 160], 240_000).unwrap();
        let req = DecodeRequest {
            request_id: 1,
            profile_id: "indic-600m-ext2-r1-te".to_owned(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let frame = Frame::encode_json(MessageKind::DecodeRequest, &req, pcm_bytes).unwrap();
        let _ = write_frame(&mut stdin, &frame, MAX_REQUEST_BODY_BYTES);
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg1 read: {e}"))?
            .ok_or("neg1 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::NotReady,
            "neg1 must return NotReady, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "decode_before_ready", "passed": true, "expected_code": "not_ready", "code": err.code, "msg": err.message}));
    }

    // 1b. Oversized frame (> MAX_REQUEST_BODY_BYTES) must be rejected pre-allocation as TooLarge.
    {
        use std::io::Write as _;
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let hdr = br#"{"request_id":1,"profile_id":"indic-600m-ext2-r1-te","sample_rate":16000,"samples_len":1,"audio_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;
        let mut raw = Vec::new();
        raw.extend_from_slice(&PROTOCOL_MAGIC);
        raw.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        raw.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        raw.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        raw.extend_from_slice(hdr);
        raw.extend_from_slice(&((MAX_REQUEST_BODY_BYTES as u32) + 4).to_be_bytes());
        let _ = stdin.write_all(&raw);
        let _ = stdin.flush();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg1b read: {e}"))?
            .ok_or("neg1b expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::TooLarge,
            "neg1b must return TooLarge, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "oversize_frame_rejected", "passed": true, "expected_code": "too_large", "code": err.code, "msg": err.message}));
    }

    // 2. Corrupt 1-byte digest mismatch on tokens.txt must be refused before ORT load.
    {
        let mut open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        open.members[2].sha256 = "0".repeat(64);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg2 read: {e}"))?
            .ok_or("neg2 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::VerificationFailed,
            "neg2 must return VerificationFailed, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "digest_mismatch_tokens", "passed": true, "expected_code": "verification_failed", "code": err.code}));
    }

    // 3. Missing weights declaration (external-data escape check) must be refused before ORT load.
    {
        let mut open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        open.members
            .retain(|m| m.role != ModelRole::ExternalWeights);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg3 read: {e}"))?
            .ok_or("neg3 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::VerificationFailed,
            "neg3 must return VerificationFailed, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "undeclared_external_weights", "passed": true, "expected_code": "verification_failed", "code": err.code, "msg": err.message}));
    }

    // 4. Path traversal filename in member list must be refused.
    {
        let mut open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        open.members[0].filename = "../te.int8.onnx".to_owned();
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg4 read: {e}"))?
            .ok_or("neg4 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::BadRequest,
            "neg4 must return BadRequest, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "path_traversal_member", "passed": true, "expected_code": "bad_request", "code": err.code}));
    }

    // 5. Generation dir overlapping executable component root must be refused.
    {
        let mut open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        open.generation_dir = OpenRequest::validate_generation_path(worker_exe.parent().unwrap())
            .map_err(|e| format!("worker parent invalid: {e}"))?;
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg5 read: {e}"))?
            .ok_or("neg5 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::VerificationFailed,
            "neg5 must return VerificationFailed, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "exec_root_overlap_refused", "passed": true, "expected_code": "verification_failed", "code": err.code}));
    }

    // 6. Poisoned LD_LIBRARY_PATH / DYLD_LIBRARY_PATH is ignored, canonical profile binds,
    //    and non-finite float rejection fires inside the active session.
    {
        let open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        let mut child = spawn_worker(worker_exe, true)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg6 read: {e}"))?
            .ok_or("neg6 expected ready frame")?;
        assert_eq!(resp.kind, MessageKind::ReadyResponse);
        let ready: ReadyResponse = resp.decode_header().unwrap();
        validate_ready_response(&open, &ready).map_err(|e| e.to_string())?;
        let mut bad_body = vec![0u8; 4 * 4];
        bad_body[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
        let bad_sha = solstone_core_speech_wire::sha256_hex(&bad_body);
        let bad_req = DecodeRequest {
            request_id: 1,
            profile_id: open.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 4,
            audio_sha256: bad_sha,
        };
        let bad_frame = Frame::encode_json(MessageKind::DecodeRequest, &bad_req, bad_body).unwrap();
        write_frame(&mut stdin, &bad_frame, MAX_REQUEST_BODY_BYTES).unwrap();
        let err_resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg6b read: {e}"))?
            .ok_or("neg6b expected error frame")?;
        assert_eq!(err_resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::BadRequest,
            "neg6b must return BadRequest, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "ambient_lib_env_ignored", "passed": true, "profile_id": ready.profile_id, "ort_version": ready.ort_version, "telemetry_disabled": ready.telemetry_disabled}));
        checks.push(json!({"case": "nonfinite_pcm_rejected", "passed": true, "expected_code": "bad_request", "code": err.code}));
    }

    // 7. Duplicate OpenRequest on an open session must return AlreadyOpen.
    {
        let open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg7 ready read: {e}"))?
            .ok_or("neg7 expected ready frame")?;
        assert_eq!(resp.kind, MessageKind::ReadyResponse);
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let err_resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg7 dup open read: {e}"))?
            .ok_or("neg7 expected error frame")?;
        assert_eq!(err_resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::AlreadyOpen,
            "neg7 must return AlreadyOpen, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "duplicate_open_rejected", "passed": true, "expected_code": "already_open", "code": err.code}));
    }

    // 8. DecodeRequest with mismatched profile_id must be rejected as BadRequest.
    {
        let open = make_open_request(
            "indic-600m-ext2-r1-te",
            model_dir,
            graph_name,
            weights_name,
            tokens_name,
            2,
            240_000,
        )?;
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg8 ready read: {e}"))?
            .ok_or("neg8 expected ready frame")?;
        assert_eq!(resp.kind, MessageKind::ReadyResponse);
        let (pcm_bytes, sha) = encode_pcm_f32le(&[0.0; 160], 240_000).unwrap();
        let bad_req = DecodeRequest {
            request_id: 1,
            profile_id: "indic-600m-ext2-r1-hi".to_owned(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let bad_frame =
            Frame::encode_json(MessageKind::DecodeRequest, &bad_req, pcm_bytes).unwrap();
        write_frame(&mut stdin, &bad_frame, MAX_REQUEST_BODY_BYTES).unwrap();
        drop(stdin);
        let err_resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg8 mismatch read: {e}"))?
            .ok_or("neg8 expected error frame")?;
        assert_eq!(err_resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_resp.decode_header().unwrap();
        assert_eq!(
            err.code,
            ErrorCode::BadRequest,
            "neg8 must return BadRequest, got {err:?}"
        );
        let status = child.wait().unwrap();
        assert!(!status.success());
        checks.push(json!({"case": "profile_id_mismatch_rejected", "passed": true, "expected_code": "bad_request", "code": err.code, "msg": err.message}));
    }

    Ok(json!(checks))
}

struct TransducerOpenSpec<'a> {
    adapter: AdapterKind,
    profile_id: &'a str,
    model_dir: &'a Path,
    encoder_name: &'a str,
    weights_name: Option<&'a str>,
    decoder_name: &'a str,
    joiner_name: &'a str,
    tokens_name: &'a str,
    threads: u16,
    window_samples: u32,
    expected_vocab_size: Option<u32>,
    expected_subsampling_factor: Option<u32>,
}

fn make_transducer_open_request(spec: &TransducerOpenSpec<'_>) -> Result<OpenRequest, String> {
    let (e_sz, e_sha) = hash_file(&spec.model_dir.join(spec.encoder_name))?;
    let (d_sz, d_sha) = hash_file(&spec.model_dir.join(spec.decoder_name))?;
    let (j_sz, j_sha) = hash_file(&spec.model_dir.join(spec.joiner_name))?;
    let (t_sz, t_sha) = hash_file(&spec.model_dir.join(spec.tokens_name))?;
    let mut members = vec![ModelMember {
        role: ModelRole::EncoderGraph,
        filename: spec.encoder_name.to_owned(),
        size_bytes: e_sz,
        sha256: e_sha,
    }];
    if let Some(w_name) = spec.weights_name {
        let (w_sz, w_sha) = hash_file(&spec.model_dir.join(w_name))?;
        members.push(ModelMember {
            role: ModelRole::ExternalWeights,
            filename: w_name.to_owned(),
            size_bytes: w_sz,
            sha256: w_sha,
        });
    }
    members.push(ModelMember {
        role: ModelRole::DecoderGraph,
        filename: spec.decoder_name.to_owned(),
        size_bytes: d_sz,
        sha256: d_sha,
    });
    members.push(ModelMember {
        role: ModelRole::JoinerGraph,
        filename: spec.joiner_name.to_owned(),
        size_bytes: j_sz,
        sha256: j_sha,
    });
    members.push(ModelMember {
        role: ModelRole::Tokens,
        filename: spec.tokens_name.to_owned(),
        size_bytes: t_sz,
        sha256: t_sha,
    });
    let gen_dir_utf8 = OpenRequest::validate_generation_path(spec.model_dir)
        .map_err(|e| format!("invalid generation path: {e}"))?;
    Ok(OpenRequest {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        profile_id: spec.profile_id.to_owned(),
        generation_id: None,
        adapter: spec.adapter,
        generation_dir: gen_dir_utf8,
        members,
        num_threads: spec.threads,
        sample_rate: SAMPLE_RATE,
        max_window_samples: spec.window_samples,
        expected_vocab_size: spec.expected_vocab_size,
        expected_subsampling_factor: spec.expected_subsampling_factor,
        memory_profile: None,
        language_tag: None,
    })
}

struct OmnilingualOpenSpec<'a> {
    profile_id: &'a str,
    model_dir: &'a Path,
    graph_name: &'a str,
    weights_name: Option<&'a str>,
    tokens_name: &'a str,
    threads: u16,
    window_samples: u32,
    expected_vocab_size: Option<u32>,
}

fn make_omnilingual_open_request(spec: &OmnilingualOpenSpec<'_>) -> Result<OpenRequest, String> {
    let (g_sz, g_sha) = hash_file(&spec.model_dir.join(spec.graph_name))?;
    let (t_sz, t_sha) = hash_file(&spec.model_dir.join(spec.tokens_name))?;
    let mut members = vec![ModelMember {
        role: ModelRole::Graph,
        filename: spec.graph_name.to_owned(),
        size_bytes: g_sz,
        sha256: g_sha,
    }];
    if let Some(w_name) = spec.weights_name {
        let (w_sz, w_sha) = hash_file(&spec.model_dir.join(w_name))?;
        members.push(ModelMember {
            role: ModelRole::ExternalWeights,
            filename: w_name.to_owned(),
            size_bytes: w_sz,
            sha256: w_sha,
        });
    }
    members.push(ModelMember {
        role: ModelRole::Tokens,
        filename: spec.tokens_name.to_owned(),
        size_bytes: t_sz,
        sha256: t_sha,
    });
    let gen_dir_utf8 = OpenRequest::validate_generation_path(spec.model_dir)
        .map_err(|e| format!("invalid generation path: {e}"))?;
    Ok(OpenRequest {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        profile_id: spec.profile_id.to_owned(),
        generation_id: None,
        adapter: AdapterKind::SherpaOmnilingualCtcV1,
        generation_dir: gen_dir_utf8,
        members,
        num_threads: spec.threads,
        sample_rate: SAMPLE_RATE,
        max_window_samples: spec.window_samples,
        expected_vocab_size: spec.expected_vocab_size,
        expected_subsampling_factor: None,
        memory_profile: None,
        language_tag: None,
    })
}

struct CohereOpenSpec<'a> {
    profile_id: &'a str,
    model_dir: &'a Path,
    encoder_name: &'a str,
    decoder_name: &'a str,
    weights_name: &'a str,
    tokens_name: &'a str,
    alignment_name: &'a str,
    threads: u16,
    window_samples: u32,
    memory_profile: Option<MemoryProfile>,
    language_tag: Option<String>,
}

fn parse_memory_profile_flag(raw: &str) -> MemoryProfile {
    match raw {
        "balanced" => MemoryProfile::Balanced,
        "low-ram" | "low_ram" => MemoryProfile::LowRam,
        other => {
            eprintln!("invalid --memory-profile value '{other}' (expected balanced or low-ram)");
            std::process::exit(2);
        }
    }
}

fn make_cohere_open_request(spec: &CohereOpenSpec<'_>) -> Result<OpenRequest, String> {
    let (e_sz, e_sha) = hash_file(&spec.model_dir.join(spec.encoder_name))?;
    let (d_sz, d_sha) = hash_file(&spec.model_dir.join(spec.decoder_name))?;
    let (w_sz, w_sha) = hash_file(&spec.model_dir.join(spec.weights_name))?;
    let (t_sz, t_sha) = hash_file(&spec.model_dir.join(spec.tokens_name))?;
    let (a_sz, a_sha) = hash_file(&spec.model_dir.join(spec.alignment_name))?;
    let gen_dir_utf8 = OpenRequest::validate_generation_path(spec.model_dir)
        .map_err(|e| format!("invalid generation path: {e}"))?;
    Ok(OpenRequest {
        protocol_version: PROTOCOL_VERSION,
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        profile_id: spec.profile_id.to_owned(),
        generation_id: None,
        adapter: AdapterKind::SherpaCohereV1,
        generation_dir: gen_dir_utf8,
        members: vec![
            ModelMember {
                role: ModelRole::EncoderGraph,
                filename: spec.encoder_name.to_owned(),
                size_bytes: e_sz,
                sha256: e_sha,
            },
            ModelMember {
                role: ModelRole::DecoderGraph,
                filename: spec.decoder_name.to_owned(),
                size_bytes: d_sz,
                sha256: d_sha,
            },
            ModelMember {
                role: ModelRole::ExternalWeights,
                filename: spec.weights_name.to_owned(),
                size_bytes: w_sz,
                sha256: w_sha,
            },
            ModelMember {
                role: ModelRole::Tokens,
                filename: spec.tokens_name.to_owned(),
                size_bytes: t_sz,
                sha256: t_sha,
            },
            ModelMember {
                role: ModelRole::Alignment,
                filename: spec.alignment_name.to_owned(),
                size_bytes: a_sz,
                sha256: a_sha,
            },
        ],
        num_threads: spec.threads,
        sample_rate: SAMPLE_RATE,
        max_window_samples: spec.window_samples,
        expected_vocab_size: Some(14965),
        expected_subsampling_factor: Some(8),
        memory_profile: spec.memory_profile,
        language_tag: spec.language_tag.clone(),
    })
}

fn run_negative_suite_for_open(
    worker_exe: &Path,
    base_open: &OpenRequest,
) -> Result<serde_json::Value, String> {
    let mut checks = Vec::new();
    let other_profile = if base_open.profile_id == "indic-600m-ext2-r1-hi" {
        "indic-600m-ext2-r1-te"
    } else {
        "indic-600m-ext2-r1-hi"
    };

    // 1. DecodeRequest before Open/Ready -> NotReady.
    {
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (pcm_bytes, sha) =
            encode_pcm_f32le(&[0.0; 160], base_open.max_window_samples as usize).unwrap();
        let req = DecodeRequest {
            request_id: 1,
            profile_id: base_open.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let frame = Frame::encode_json(MessageKind::DecodeRequest, &req, pcm_bytes).unwrap();
        let _ = write_frame(&mut stdin, &frame, MAX_REQUEST_BODY_BYTES);
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg1 read: {e}"))?
            .ok_or("neg1 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::NotReady);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "decode_before_ready", "passed": true, "code": err.code}));
    }

    // 2. Corrupt tokens digest -> VerificationFailed.
    {
        let mut open = base_open.clone();
        let tok = open
            .members
            .iter_mut()
            .find(|m| m.role == ModelRole::Tokens)
            .ok_or("missing tokens member")?;
        tok.sha256 = "0".repeat(64);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg2 read: {e}"))?
            .ok_or("neg2 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::VerificationFailed);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "digest_mismatch_tokens", "passed": true, "code": err.code}));
    }

    // 3. Missing ExternalWeights when graph uses external data -> VerificationFailed
    //    (or BadRequest on Cohere, where ExternalWeights is structurally required in OpenRequest).
    if base_open
        .members
        .iter()
        .any(|m| m.role == ModelRole::ExternalWeights)
    {
        let mut open = base_open.clone();
        open.members
            .retain(|m| m.role != ModelRole::ExternalWeights);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg3 read: {e}"))?
            .ok_or("neg3 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        let expected_code = if base_open.adapter == AdapterKind::SherpaCohereV1 {
            ErrorCode::BadRequest
        } else {
            ErrorCode::VerificationFailed
        };
        assert_eq!(err.code, expected_code);
        assert!(!child.wait().unwrap().success());
        checks
            .push(json!({"case": "undeclared_external_weights", "passed": true, "code": err.code}));
    }

    // 4. Path traversal filename -> BadRequest.
    {
        let mut open = base_open.clone();
        open.members[0].filename = format!("../{}", open.members[0].filename);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg4 read: {e}"))?
            .ok_or("neg4 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::BadRequest);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "path_traversal_member", "passed": true, "code": err.code}));
    }

    // 5. Poisoned env ignored + non-finite PCM rejected + profile mismatch rejected.
    {
        let open = base_open.clone();
        let mut child = spawn_worker(worker_exe, true)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg5 read: {e}"))?
            .ok_or("neg5 expected ready frame")?;
        assert_eq!(resp.kind, MessageKind::ReadyResponse);
        let ready: ReadyResponse = resp.decode_header().unwrap();
        validate_ready_response(&open, &ready).map_err(|e| e.to_string())?;
        let mut bad_body = vec![0u8; 4 * 4];
        bad_body[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
        let bad_sha = solstone_core_speech_wire::sha256_hex(&bad_body);
        let bad_req = DecodeRequest {
            request_id: 1,
            profile_id: open.profile_id.clone(),
            sample_rate: SAMPLE_RATE,
            samples_len: 4,
            audio_sha256: bad_sha,
        };
        let bad_frame = Frame::encode_json(MessageKind::DecodeRequest, &bad_req, bad_body).unwrap();
        write_frame(&mut stdin, &bad_frame, MAX_REQUEST_BODY_BYTES).unwrap();
        let err_resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg5b read: {e}"))?
            .ok_or("neg5b expected error frame")?;
        assert_eq!(err_resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::BadRequest);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "ambient_lib_env_ignored", "passed": true, "ort_version": ready.ort_version, "telemetry_disabled": ready.telemetry_disabled}));
        checks.push(json!({"case": "nonfinite_pcm_rejected", "passed": true, "code": err.code}));
    }

    // 6. Profile mismatch -> BadRequest.
    {
        let open = base_open.clone();
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg6 ready read: {e}"))?
            .ok_or("neg6 expected ready frame")?;
        assert_eq!(resp.kind, MessageKind::ReadyResponse);
        let (pcm_bytes, sha) =
            encode_pcm_f32le(&[0.0; 160], base_open.max_window_samples as usize).unwrap();
        let bad_req = DecodeRequest {
            request_id: 1,
            profile_id: other_profile.to_owned(),
            sample_rate: SAMPLE_RATE,
            samples_len: 160,
            audio_sha256: sha,
        };
        let bad_frame =
            Frame::encode_json(MessageKind::DecodeRequest, &bad_req, pcm_bytes).unwrap();
        write_frame(&mut stdin, &bad_frame, MAX_REQUEST_BODY_BYTES).unwrap();
        drop(stdin);
        let err_resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg6 mismatch read: {e}"))?
            .ok_or("neg6 expected error frame")?;
        assert_eq!(err_resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = err_resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::BadRequest);
        assert!(!child.wait().unwrap().success());
        checks.push(
            json!({"case": "profile_id_mismatch_rejected", "passed": true, "code": err.code}),
        );
    }

    // 7. Corrupt decoder digest (transducer) -> VerificationFailed.
    if base_open
        .members
        .iter()
        .any(|m| m.role == ModelRole::DecoderGraph)
    {
        let mut open = base_open.clone();
        if let Some(dec) = open
            .members
            .iter_mut()
            .find(|m| m.role == ModelRole::DecoderGraph)
        {
            dec.sha256 = "0".repeat(64);
        }
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg7 read: {e}"))?
            .ok_or("neg7 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::VerificationFailed);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "digest_mismatch_decoder", "passed": true, "code": err.code}));
    }

    // 8. Oversize frame rejected.
    {
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut hdr = Vec::with_capacity(24);
        let body_hdr = b"{}";
        hdr.extend_from_slice(&PROTOCOL_MAGIC);
        hdr.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        hdr.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        hdr.extend_from_slice(&(body_hdr.len() as u32).to_be_bytes());
        hdr.extend_from_slice(body_hdr);
        hdr.extend_from_slice(&((MAX_REQUEST_BODY_BYTES as u32) + 4096).to_be_bytes());
        let _ = stdin.write_all(&hdr);
        let _ = stdin.flush();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg8 read: {e}"))?
            .ok_or("neg8 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::TooLarge);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "oversize_frame_rejected", "passed": true, "code": err.code}));
    }

    // 9. Exec root == generation_dir refused -> VerificationFailed.
    {
        let mut open = base_open.clone();
        let worker_dir = worker_exe.parent().ok_or("worker has no parent")?;
        open.generation_dir = worker_dir.to_string_lossy().into_owned();
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg9 read: {e}"))?
            .ok_or("neg9 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::VerificationFailed);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "exec_root_overlap_refused", "passed": true, "code": err.code}));
    }

    // 10. Duplicate OpenRequest -> BadRequest.
    {
        let open = base_open.clone();
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let ready = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg10 ready: {e}"))?
            .ok_or("neg10 expected ready")?;
        assert_eq!(ready.kind, MessageKind::ReadyResponse);
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg10 dup: {e}"))?
            .ok_or("neg10 expected error")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::AlreadyOpen);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "duplicate_open_rejected", "passed": true, "code": err.code}));
    }

    // 11. Omnilingual CTC wrong expected_vocab_size -> VerificationFailed before ORT open.
    if base_open.adapter == AdapterKind::SherpaOmnilingualCtcV1 {
        let mut open = base_open.clone();
        let wrong_vocab = match base_open.expected_vocab_size {
            Some(10288) => 9865,
            _ => 10288,
        };
        open.expected_vocab_size = Some(wrong_vocab);
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg11 read: {e}"))?
            .ok_or("neg11 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::VerificationFailed);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "wrong_vocab_rejected", "passed": true, "expected_code": "verification_failed", "code": err.code}));
    }

    // 12. Omnilingual CTC active-session oversize window (max_window_samples + 1) -> TooLarge.
    if base_open.adapter == AdapterKind::SherpaOmnilingualCtcV1 {
        let open = base_open.clone();
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        let ready = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg12 ready: {e}"))?
            .ok_or("neg12 expected ready")?;
        assert_eq!(ready.kind, MessageKind::ReadyResponse);
        let over_samples = open.max_window_samples + 1;
        let hdr_json = format!(
            "{{\"request_id\":1,\"profile_id\":\"{}\",\"sample_rate\":{},\"samples_len\":{},\"audio_sha256\":\"{}\"}}",
            open.profile_id,
            SAMPLE_RATE,
            over_samples,
            "a".repeat(64)
        );
        let mut raw = Vec::new();
        raw.extend_from_slice(&PROTOCOL_MAGIC);
        raw.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        raw.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        raw.extend_from_slice(&(hdr_json.len() as u32).to_be_bytes());
        raw.extend_from_slice(hdr_json.as_bytes());
        raw.extend_from_slice(&(over_samples * 4).to_be_bytes());
        let _ = stdin.write_all(&raw);
        let _ = stdin.flush();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg12 oversize: {e}"))?
            .ok_or("neg12 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::TooLarge);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "session_window_oversize_rejected", "passed": true, "expected_code": "too_large", "code": err.code, "samples_len": over_samples}));
    }

    // 13. Omnilingual CTC OpenRequest with max_window_samples > 160_000 (10s cap) -> BadRequest.
    if base_open.adapter == AdapterKind::SherpaOmnilingualCtcV1 {
        let mut open = base_open.clone();
        open.max_window_samples = 160_001;
        let mut child = spawn_worker(worker_exe, false)?;
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let frame = Frame::encode_json(MessageKind::OpenRequest, &open, Vec::new()).unwrap();
        write_frame(&mut stdin, &frame, 0).unwrap();
        drop(stdin);
        let resp = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
            .map_err(|e| format!("neg13 read: {e}"))?
            .ok_or("neg13 expected error frame")?;
        assert_eq!(resp.kind, MessageKind::ErrorResponse);
        let err: ErrorResponse = resp.decode_header().unwrap();
        assert_eq!(err.code, ErrorCode::BadRequest);
        assert!(!child.wait().unwrap().success());
        checks.push(json!({"case": "omnilingual_open_window_cap_rejected", "passed": true, "expected_code": "bad_request", "code": err.code, "max_window_samples": open.max_window_samples}));
    }

    Ok(json!(checks))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--cohere") {
        if args.len() < 11 {
            eprintln!(
                "usage: speech-eval-driver --cohere <worker-exe> <model-dir> <encoder> <decoder> <weights> <tokens> <alignment> <profile-id> <threads> [--window-sec 30] [--memory-profile balanced|low-ram] [--language-tag TAG] [--run-negatives] <wav1> [wav2 ...]"
            );
            std::process::exit(2);
        }
        let worker_exe = PathBuf::from(&args[2]);
        let model_dir = PathBuf::from(&args[3]);
        let encoder_name = &args[4];
        let decoder_name = &args[5];
        let weights_name = &args[6];
        let tokens_name = &args[7];
        let alignment_name = &args[8];
        let profile_id = &args[9];
        let threads: u16 = args[10].parse().expect("threads u16");

        let mut window_sec: u32 = 30;
        let mut memory_profile: Option<MemoryProfile> = None;
        let mut language_tag: Option<String> = None;
        let mut run_negatives = false;
        let mut wavs = Vec::new();
        let mut idx = 11usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--window-sec" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --window-sec");
                        std::process::exit(2);
                    });
                    window_sec = raw.parse().unwrap_or_else(|_| {
                        eprintln!("invalid --window-sec value: {raw}");
                        std::process::exit(2);
                    });
                    if !(2..=30).contains(&window_sec) {
                        eprintln!("--window-sec must be in 2..=30 for Cohere, got {window_sec}");
                        std::process::exit(2);
                    }
                }
                "--memory-profile" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --memory-profile");
                        std::process::exit(2);
                    });
                    memory_profile = Some(parse_memory_profile_flag(raw));
                }
                "--language-tag" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --language-tag");
                        std::process::exit(2);
                    });
                    language_tag = Some(raw.clone());
                }
                "--run-negatives" => run_negatives = true,
                other => wavs.push(PathBuf::from(other)),
            }
            idx += 1;
        }
        let window_samples = window_sec * SAMPLE_RATE;
        let open = make_cohere_open_request(&CohereOpenSpec {
            profile_id,
            model_dir: &model_dir,
            encoder_name,
            decoder_name,
            weights_name,
            tokens_name,
            alignment_name,
            threads,
            window_samples,
            memory_profile,
            language_tag,
        })
        .expect("make cohere open request");
        let neg_report = if run_negatives {
            Some(run_negative_suite_for_open(&worker_exe, &open).expect("negative suite"))
        } else {
            None
        };
        run_eval_session(&worker_exe, &open, window_samples, &wavs, neg_report);
        return;
    }

    if args.get(1).map(String::as_str) == Some("--omnilingual") {
        if args.len() < 9 {
            eprintln!(
                "usage: speech-eval-driver --omnilingual <worker-exe> <model-dir> <graph> <weights|none> <tokens> <profile-id> <threads> [--window-sec 10] [--vocab 9865|none] [--run-negatives] <wav1> [wav2 ...]"
            );
            std::process::exit(2);
        }
        let worker_exe = PathBuf::from(&args[2]);
        let model_dir = PathBuf::from(&args[3]);
        let graph_name = &args[4];
        let weights_name = (args[5] != "none").then_some(args[5].as_str());
        let tokens_name = &args[6];
        let profile_id = &args[7];
        let threads: u16 = args[8].parse().expect("threads u16");

        let mut window_sec: u32 = 10;
        let mut expected_vocab: Option<u32> = Some(9865);
        let mut memory_profile: Option<MemoryProfile> = None;
        let mut run_negatives = false;
        let mut wavs = Vec::new();
        let mut idx = 9usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--window-sec" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --window-sec");
                        std::process::exit(2);
                    });
                    window_sec = raw.parse().unwrap_or_else(|_| {
                        eprintln!("invalid --window-sec value: {raw}");
                        std::process::exit(2);
                    });
                    if !(2..=10).contains(&window_sec) {
                        eprintln!(
                            "--window-sec must be in 2..=10 for omnilingual CTC, got {window_sec}"
                        );
                        std::process::exit(2);
                    }
                }
                "--vocab" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --vocab");
                        std::process::exit(2);
                    });
                    if raw == "none" {
                        expected_vocab = None;
                    } else {
                        expected_vocab = Some(raw.parse().unwrap_or_else(|_| {
                            eprintln!("invalid --vocab value: {raw}");
                            std::process::exit(2);
                        }));
                    }
                }
                "--memory-profile" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --memory-profile");
                        std::process::exit(2);
                    });
                    memory_profile = Some(parse_memory_profile_flag(raw));
                }
                "--language-tag" => {
                    eprintln!("--language-tag is only supported in --cohere mode");
                    std::process::exit(2);
                }
                "--run-negatives" => run_negatives = true,
                other => wavs.push(PathBuf::from(other)),
            }
            idx += 1;
        }
        let window_samples = window_sec * SAMPLE_RATE;
        let mut open = make_omnilingual_open_request(&OmnilingualOpenSpec {
            profile_id,
            model_dir: &model_dir,
            graph_name,
            weights_name,
            tokens_name,
            threads,
            window_samples,
            expected_vocab_size: expected_vocab,
        })
        .expect("make omnilingual open request");
        open.memory_profile = memory_profile;
        let neg_report = if run_negatives {
            Some(run_negative_suite_for_open(&worker_exe, &open).expect("negative suite"))
        } else {
            None
        };
        run_eval_session(&worker_exe, &open, window_samples, &wavs, neg_report);
        return;
    }

    if args.get(1).map(String::as_str) == Some("--transducer") {
        if args.len() < 12 {
            eprintln!(
                "usage: speech-eval-driver --transducer <nemo|zipformer> <worker-exe> <model-dir> <encoder> <weights|none> <decoder> <joiner> <tokens> <profile-id> <threads> [--window-sec 30] [--vocab N] [--subsampling N] [--run-negatives] <wav1> [wav2 ...]"
            );
            std::process::exit(2);
        }
        let adapter = match args[2].as_str() {
            "nemo" => AdapterKind::SherpaNemoTransducerV1,
            "zipformer" => AdapterKind::SherpaZipformerTransducerV1,
            other => {
                eprintln!("unsupported transducer kind: {other}");
                std::process::exit(2);
            }
        };
        let worker_exe = PathBuf::from(&args[3]);
        let model_dir = PathBuf::from(&args[4]);
        let encoder_name = &args[5];
        let weights_name = (args[6] != "none").then_some(args[6].as_str());
        let decoder_name = &args[7];
        let joiner_name = &args[8];
        let tokens_name = &args[9];
        let profile_id = &args[10];
        let threads: u16 = args[11].parse().expect("threads u16");

        let mut window_sec: u32 = 30;
        let mut expected_vocab: Option<u32> = None;
        let mut expected_subsampling: Option<u32> = None;
        let mut memory_profile: Option<MemoryProfile> = None;
        let mut run_negatives = false;
        let mut wavs = Vec::new();
        let mut idx = 12usize;
        while idx < args.len() {
            match args[idx].as_str() {
                "--window-sec" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --window-sec");
                        std::process::exit(2);
                    });
                    window_sec = raw.parse().unwrap_or_else(|_| {
                        eprintln!("invalid --window-sec value: {raw}");
                        std::process::exit(2);
                    });
                    if !(2..=30).contains(&window_sec) {
                        eprintln!("--window-sec must be in 2..=30, got {window_sec}");
                        std::process::exit(2);
                    }
                }
                "--vocab" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --vocab");
                        std::process::exit(2);
                    });
                    expected_vocab = Some(raw.parse().unwrap_or_else(|_| {
                        eprintln!("invalid --vocab value: {raw}");
                        std::process::exit(2);
                    }));
                }
                "--subsampling" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --subsampling");
                        std::process::exit(2);
                    });
                    expected_subsampling = Some(raw.parse().unwrap_or_else(|_| {
                        eprintln!("invalid --subsampling value: {raw}");
                        std::process::exit(2);
                    }));
                }
                "--memory-profile" => {
                    idx += 1;
                    let raw = args.get(idx).unwrap_or_else(|| {
                        eprintln!("missing value after --memory-profile");
                        std::process::exit(2);
                    });
                    memory_profile = Some(parse_memory_profile_flag(raw));
                }
                "--language-tag" => {
                    eprintln!("--language-tag is only supported in --cohere mode");
                    std::process::exit(2);
                }
                "--run-negatives" => run_negatives = true,
                other => wavs.push(PathBuf::from(other)),
            }
            idx += 1;
        }
        let window_samples = window_sec * SAMPLE_RATE;
        let mut open = make_transducer_open_request(&TransducerOpenSpec {
            adapter,
            profile_id,
            model_dir: &model_dir,
            encoder_name,
            weights_name,
            decoder_name,
            joiner_name,
            tokens_name,
            threads,
            window_samples,
            expected_vocab_size: expected_vocab,
            expected_subsampling_factor: expected_subsampling,
        })
        .expect("make transducer open request");
        open.memory_profile = memory_profile;
        let neg_report = if run_negatives {
            Some(run_negative_suite_for_open(&worker_exe, &open).expect("negative suite"))
        } else {
            None
        };
        run_eval_session(&worker_exe, &open, window_samples, &wavs, neg_report);
        return;
    }

    if args.len() < 7 {
        eprintln!(
            "usage: speech-eval-driver <worker-exe> <model-dir> <graph-file> <weights-file> <tokens-file> <threads> [--run-negatives] <wav1> [wav2 ...]"
        );
        std::process::exit(2);
    }
    let worker_exe = PathBuf::from(&args[1]);
    let model_dir = PathBuf::from(&args[2]);
    let graph_name = &args[3];
    let weights_name = &args[4];
    let tokens_name = &args[5];
    let threads: u16 = args[6].parse().expect("threads u16");

    let mut memory_profile: Option<MemoryProfile> = None;
    let mut run_negatives = false;
    let mut wavs = Vec::new();
    let mut idx = 7usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--memory-profile" => {
                idx += 1;
                let raw = args.get(idx).unwrap_or_else(|| {
                    eprintln!("missing value after --memory-profile");
                    std::process::exit(2);
                });
                memory_profile = Some(parse_memory_profile_flag(raw));
            }
            "--language-tag" => {
                eprintln!("--language-tag is only supported in --cohere mode");
                std::process::exit(2);
            }
            "--run-negatives" => run_negatives = true,
            other => wavs.push(PathBuf::from(other)),
        }
        idx += 1;
    }

    let neg_report = if run_negatives {
        match run_negative_suite(
            &worker_exe,
            &model_dir,
            graph_name,
            weights_name,
            tokens_name,
        ) {
            Ok(v) => Some(v),
            Err(e) => {
                eprintln!("negative suite failed: {e}");
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    let window_samples: u32 = 15 * SAMPLE_RATE;
    let lang_suffix = graph_name.trim_end_matches(".int8.onnx");
    let canonical_profile_id = format!("indic-600m-ext2-r1-{lang_suffix}");
    let mut open = make_open_request(
        &canonical_profile_id,
        &model_dir,
        graph_name,
        weights_name,
        tokens_name,
        threads,
        window_samples,
    )
    .expect("make open request");
    open.memory_profile = memory_profile;
    run_eval_session(&worker_exe, &open, window_samples, &wavs, neg_report);
}

fn run_eval_session(
    worker_exe: &Path,
    open: &OpenRequest,
    window_samples: u32,
    wavs: &[PathBuf],
    neg_report: Option<serde_json::Value>,
) {
    let overlap_samples: usize = 24_000; // 1.5 s
    let open_start = Instant::now();

    let mut child = spawn_worker(worker_exe, false).expect("spawn worker");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    let open_frame = Frame::encode_json(MessageKind::OpenRequest, open, Vec::new()).unwrap();
    write_frame(&mut stdin, &open_frame, 0).expect("write open");
    let ready_frame = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
        .expect("read ready")
        .expect("ready frame present");
    if ready_frame.kind != MessageKind::ReadyResponse {
        let err: ErrorResponse = ready_frame.decode_header().unwrap();
        eprintln!("worker open failed: {err:?}");
        std::process::exit(1);
    }
    let ready: ReadyResponse = ready_frame.decode_header().unwrap();
    validate_ready_response(open, &ready).expect("validate ready");
    let open_ms = open_start.elapsed().as_millis() as u64;

    let mut req_id = 0u64;
    let mut clip_results = Vec::new();
    let mut total_audio_sec = 0.0_f64;
    let mut total_decode_ms = 0u64;

    for wav in wavs {
        let pcm = read_wav_f32_mono_16k(wav).expect("read wav");
        let audio_sec = pcm.len() as f64 / f64::from(SAMPLE_RATE);
        total_audio_sec += audio_sec;

        // Plan windows matching 15s / 1.5s step (stride = 13.5s).
        let cap = window_samples as usize;
        let mut windows = Vec::new();
        if pcm.len() <= cap {
            windows.push((0usize, pcm.len(), 0usize, pcm.len()));
        } else {
            let stride = cap - overlap_samples;
            let mut start = 0usize;
            while start < pcm.len() {
                let end = (start + cap).min(pcm.len());
                let commit_start = if start == 0 {
                    0
                } else {
                    start + overlap_samples / 2
                };
                let commit_end = if end == pcm.len() {
                    end
                } else {
                    end - overlap_samples / 2
                };
                windows.push((start, end, commit_start, commit_end));
                if end == pcm.len() {
                    break;
                }
                start += stride;
            }
        }

        let clip_t0 = Instant::now();
        let mut merged_fragments = Vec::new();
        let mut win_records = Vec::new();
        let last_win_idx = windows.len().saturating_sub(1);
        for (win_idx, &(ws, we, cs, ce)) in windows.iter().enumerate() {
            let is_last = win_idx == last_win_idx;
            req_id += 1;
            let slice = &pcm[ws..we];
            let (body, sha) = encode_pcm_f32le(slice, cap).expect("encode pcm");
            let req = DecodeRequest {
                request_id: req_id,
                profile_id: open.profile_id.clone(),
                sample_rate: SAMPLE_RATE,
                samples_len: slice.len() as u32,
                audio_sha256: sha.clone(),
            };
            let frame = Frame::encode_json(MessageKind::DecodeRequest, &req, body).unwrap();
            write_frame(&mut stdin, &frame, MAX_REQUEST_BODY_BYTES).expect("write decode");
            let resp_frame = read_frame(&mut stdout, DEFAULT_MAX_OUTPUT_BYTES)
                .expect("read decode")
                .expect("decode response");
            if resp_frame.kind != MessageKind::DecodeResponse {
                let err: ErrorResponse = resp_frame.decode_header().unwrap();
                eprintln!("worker decode error on {}: {err:?}", wav.display());
                std::process::exit(1);
            }
            let hdr: DecodeResponseHeader = resp_frame.decode_header().unwrap();
            assert_eq!(hdr.request_id, req_id);
            assert_eq!(hdr.profile_id, open.profile_id);
            assert_eq!(hdr.audio_sha256, sha);
            assert_eq!(hdr.samples_len, slice.len() as u32);
            let payload: DecodePayload = serde_json::from_slice(&resp_frame.body).unwrap();
            validate_decode_payload(&payload, slice.len() as u32).expect("validate payload");
            total_decode_ms += hdr.elapsed_ms;
            for frag in &payload.fragments {
                let global_start = ws + frag.start_sample as usize;
                let global_end = ws + frag.end_sample as usize;
                let in_window = if is_last {
                    global_start >= cs && global_start <= ce
                } else {
                    global_start >= cs && global_start < ce
                };
                if in_window {
                    merged_fragments.push(json!({
                        "join": frag.join,
                        "start_sample": global_start,
                        "end_sample": global_end,
                    }));
                }
            }
            win_records.push(json!({
                "slice_start": ws,
                "slice_end": we,
                "elapsed_ms": hdr.elapsed_ms,
                "precision": payload.precision,
                "fragment_count": payload.fragments.len(),
                "suppression": payload.suppression,
                "text": payload.text,
                "fragments": payload.fragments,
            }));
        }
        let text: String = merged_fragments
            .iter()
            .filter_map(|f| f["join"].as_str())
            .collect::<String>()
            .trim()
            .to_owned();
        clip_results.push(json!({
            "input": wav.file_name().unwrap().to_string_lossy(),
            "audio_seconds": audio_sec,
            "wall_ms": clip_t0.elapsed().as_millis() as u64,
            "windows": win_records,
            "text": text,
            "fragment_count": merged_fragments.len(),
        }));
    }

    let close_frame =
        Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap();
    write_frame(&mut stdin, &close_frame, 0).expect("write close");
    let ack = read_frame(&mut stdout, 0)
        .expect("read close ack")
        .expect("close ack");
    assert_eq!(ack.kind, MessageKind::CloseAck);
    drop(stdin);
    let status = child.wait().expect("wait worker");
    assert!(status.success(), "worker exited with {status:?}");

    let output = json!({
        "ready": ready,
        "open_ms": open_ms,
        "total_audio_seconds": total_audio_sec,
        "total_decode_ms": total_decode_ms,
        "decode_rtf": if total_audio_sec > 0.0 { (total_decode_ms as f64 / 1000.0) / total_audio_sec } else { 0.0 },
        "negative_checks": neg_report,
        "clips": clip_results,
    });
    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}
