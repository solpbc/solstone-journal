// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Live tests for the Core ML Cohere backend on a Mac with the helper built
//! and the pinned model set on disk. Each test returns early, passing, unless
//! `SOLSTONE_COHERE_COREML_MODEL_DIR` names that model directory.
//!
//! `SOLSTONE_COHERE_COREML_REPLAY` adds a replay: a JSON-lines file of
//! `{"id", "wav", "start", "end", "language"}` windows (16 kHz mono 16-bit
//! WAV, sample offsets). Results go to the JSON-lines file named by
//! `SOLSTONE_COHERE_COREML_OUT`, with the first `Ready` and each language's
//! first payload beside it for the contract fixtures.

#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use solstone_core_speech_wire::{
    CoreMlWorkerSession, ErrorCode, NativePrecision, SpeechWorkerError, validate_decode_payload,
};
use solstone_core_system::speech_routing::resolve_cohere_coreml_helper;
use solstone_core_transcribe::cohere_coreml::{
    MODEL_FILES, open_request, open_session, session_limits,
};

const PROFILE: &str = "cohere-nano-coreml";

fn model_dir() -> Option<PathBuf> {
    std::env::var_os("SOLSTONE_COHERE_COREML_MODEL_DIR").map(PathBuf::from)
}

fn helper() -> PathBuf {
    resolve_cohere_coreml_helper().expect("build the helper or set SOLSTONE_COHERE_COREML_HELPER")
}

/// Hard-link the model set into a scratch directory so one file can be swapped.
fn mirror(model_dir: &Path) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for &(path, _, _) in &MODEL_FILES {
        let target = dir.path().join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::hard_link(model_dir.join(path), target).unwrap();
    }
    dir
}

#[test]
fn live_tampered_or_missing_files_fail_closed() {
    let Some(model_dir) = model_dir() else { return };
    let helper = helper();
    let cancel = || false;

    // Same size, different bytes: only the helper's digest check can tell.
    let tampered = mirror(&model_dir);
    let victim = tampered
        .path()
        .join("cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json");
    let mut bytes = fs::read(&victim).unwrap();
    fs::remove_file(&victim).unwrap();
    bytes[0] ^= 0x20;
    fs::write(&victim, &bytes).unwrap();
    let request = open_request(tampered.path(), PROFILE, "en").unwrap();
    let refused = CoreMlWorkerSession::<()>::open(&helper, request, (), session_limits(), &cancel);
    assert_eq!(
        refused.err(),
        Some(SpeechWorkerError::WorkerFailed {
            code: ErrorCode::VerificationFailed,
            retryable: false
        })
    );
    assert_eq!(
        fs::read(&victim).unwrap(),
        bytes,
        "the helper never repairs"
    );

    // A missing compiled-model file: refused by the helper even when the
    // caller skips the pre-spawn check, and nothing is fetched to replace it.
    let missing = mirror(&model_dir);
    let gone = missing
        .path()
        .join("cohere_alignment_head.mlmodelc/weights/weight.bin");
    fs::remove_file(&gone).unwrap();
    let request = open_request(missing.path(), PROFILE, "en").unwrap();
    let refused =
        CoreMlWorkerSession::<()>::open(&helper, request.clone(), (), session_limits(), &cancel);
    assert_eq!(
        refused.err(),
        Some(SpeechWorkerError::WorkerFailed {
            code: ErrorCode::VerificationFailed,
            retryable: false
        })
    );
    assert!(!gone.exists());
    assert_eq!(
        open_session(&helper, request, (), &cancel).err(),
        Some(SpeechWorkerError::VerificationFailed("model_files"))
    );
}

#[test]
fn live_unknown_language_is_refused() {
    let Some(model_dir) = model_dir() else { return };
    let request = open_request(&model_dir, PROFILE, "xx").unwrap();
    assert!(open_session(&helper(), request, (), &|| false).is_err());
}

struct ReplayRow {
    id: String,
    wav: PathBuf,
    start: usize,
    end: usize,
    language: String,
}

fn replay_row(line: &str) -> ReplayRow {
    let value: serde_json::Value = serde_json::from_str(line).unwrap();
    let text = |key: &str| value[key].as_str().unwrap().to_owned();
    let offset = |key: &str| usize::try_from(value[key].as_u64().unwrap()).unwrap();
    ReplayRow {
        id: text("id"),
        wav: PathBuf::from(text("wav")),
        start: offset("start"),
        end: offset("end"),
        language: text("language"),
    }
}

/// The samples of a 16 kHz mono 16-bit PCM WAV file.
fn read_wav(path: &Path) -> Vec<f32> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    let mut at = 12;
    let mut format_ok = false;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let len = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = &bytes[at + 8..(at + 8 + len).min(bytes.len())];
        if id == b"fmt " {
            let channels = u16::from_le_bytes([body[2], body[3]]);
            let rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
            let bits = u16::from_le_bytes([body[14], body[15]]);
            format_ok = channels == 1 && rate == 16_000 && bits == 16;
        } else if id == b"data" {
            assert!(format_ok, "{} is not 16 kHz mono 16-bit", path.display());
            return body
                .chunks_exact(2)
                .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])) / 32_768.0)
                .collect();
        }
        at += 8 + len + (len & 1);
    }
    panic!("{} has no data chunk", path.display());
}

#[test]
fn live_replay() {
    let Some(model_dir) = model_dir() else { return };
    let Some(replay) = std::env::var_os("SOLSTONE_COHERE_COREML_REPLAY") else {
        return;
    };
    let out_path = PathBuf::from(std::env::var_os("SOLSTONE_COHERE_COREML_OUT").unwrap());
    let out_dir = out_path.parent().unwrap().to_owned();
    let mut out = fs::File::create(&out_path).unwrap();
    let rows: Vec<ReplayRow> = fs::read_to_string(replay)
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(replay_row)
        .collect();
    let helper = helper();
    let cancel = || false;
    let mut audio: BTreeMap<PathBuf, Vec<f32>> = BTreeMap::new();
    let mut session: Option<(String, CoreMlWorkerSession<()>)> = None;
    let mut failures = 0usize;

    for row in &rows {
        if session.as_ref().is_none_or(|(tag, _)| *tag != row.language) {
            if let Some((_, open)) = session.take() {
                assert_eq!(open.close().unwrap().exit_code, Some(0));
            }
            let started = Instant::now();
            let request = open_request(&model_dir, PROFILE, &row.language).unwrap();
            let mut opened = open_session(&helper, request, (), &cancel).unwrap();
            let open_ms = started.elapsed().as_millis();
            let ready = opened.ready().clone();
            let ready_file = out_dir.join("ready.json");
            if !ready_file.exists() {
                fs::write(&ready_file, serde_json::to_vec_pretty(&ready).unwrap()).unwrap();
            }
            writeln!(
                out,
                "{}",
                serde_json::json!({"event": "open", "language": row.language, "open_ms": open_ms, "pid": ready.pid})
            )
            .unwrap();
            // Too short and silent windows decode to nothing and leave the
            // session open.
            for quiet in [vec![0.0_f32; 1], vec![0.0_f32; 320_000]] {
                let result = opened.decode_with_cancel(&quiet, &cancel).unwrap();
                assert!(result.payload.text.is_empty() && result.payload.fragments.is_empty());
            }
            session = Some((row.language.clone(), opened));
        }
        let (_, live) = session.as_mut().unwrap();
        let samples = audio
            .entry(row.wav.clone())
            .or_insert_with(|| read_wav(&row.wav));
        let window = &samples[row.start..row.end];
        let started = Instant::now();
        let result = live.decode_with_cancel(window, &cancel);
        let elapsed_ms = started.elapsed().as_millis();
        let Ok(result) = result else {
            failures += 1;
            writeln!(
                out,
                "{}",
                serde_json::json!({"id": row.id, "error": format!("{:?}", result.err())})
            )
            .unwrap();
            // A failed decode stops the helper; reopen for the next window.
            session = None;
            continue;
        };
        let payload = &result.payload;
        let valid = validate_decode_payload(payload, u32::try_from(window.len()).unwrap()).is_ok();
        let on_grid = payload.precision != NativePrecision::WordInterval
            || payload
                .fragments
                .iter()
                .all(|f| f.start_sample % 160 == 0 && f.end_sample % 160 == 0);
        if !valid || !on_grid {
            failures += 1;
        }
        let first_payload = out_dir.join(format!("payload-{}.json", row.language));
        if !first_payload.exists() && !payload.text.is_empty() {
            fs::write(&first_payload, serde_json::to_vec_pretty(payload).unwrap()).unwrap();
        }
        writeln!(
            out,
            "{}",
            serde_json::json!({
                "id": row.id,
                "language": row.language,
                "samples": window.len(),
                "elapsed_ms": elapsed_ms,
                "precision": payload.precision,
                "text": payload.text,
                "fragments": payload.fragments.len(),
                "first_start": payload.fragments.first().map(|f| f.start_sample),
                "last_end": payload.fragments.last().map(|f| f.end_sample),
                "valid": valid,
                "on_grid": on_grid,
            })
        )
        .unwrap();
    }
    if let Some((_, open)) = session.take() {
        assert_eq!(open.close().unwrap().exit_code, Some(0));
    }
    assert_eq!(failures, 0, "see {}", out_path.display());
}
