// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Versioned `SPCH` v1 wire protocol, closed adapter/profile contracts,
//! pre-ORT ONNX external-data header verification, sealed component
//! verification, and bounded-timeout cancellable subprocess session client
//! for out-of-process local speech recognition workers.
//!
//! This crate intentionally contains zero `unsafe` code, zero dynamic-loader
//! dependencies, and zero async runtime dependencies so both static musl
//! journal binaries and native helper binaries can share it directly.

pub mod client;
pub mod component;
pub mod coreml;
pub mod frame;
pub mod onnx_inspect;
pub mod protocol;
pub mod text;

pub use client::{
    CloseStats, DecodeResult, SpeechWorkerClient, SpeechWorkerError, SpeechWorkerLimits,
    SpeechWorkerSession,
};
pub use component::{
    COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, ComponentMember, ComponentMemberRole,
    ComponentVerifyError, MAX_COMPONENT_MANIFEST_BYTES, SpeechComponentManifest, VerifiedComponent,
    validate_component_manifest, verify_disjoint_roots, verify_installed_component,
};
pub use coreml::{
    COREML_MAX_MEMBERS, COREML_MAX_PATH_DEPTH, COREML_MAX_WINDOW_SAMPLES,
    COREML_MIN_STARTUP_TIMEOUT, COREML_PROVIDER, CoreMlAdapter, CoreMlComputeUnits,
    CoreMlDecoderVariant, CoreMlMember, CoreMlOpenRequest, CoreMlReadyResponse,
    CoreMlWorkerSession, is_safe_relative_member_path, validate_coreml_open_request,
    validate_coreml_ready_response_with_cap,
};
pub use frame::{
    DEFAULT_MAX_OUTPUT_BYTES, Frame, FrameError, MAX_HEADER_BYTES, MAX_REQUEST_BODY_BYTES,
    MessageKind, PROTOCOL_MAGIC, PROTOCOL_VERSION, SAMPLE_RATE, WorkerFrameError, decode_pcm_f32le,
    encode_pcm_f32le, read_frame, read_frame_checked, read_worker_request_frame, sha256_hex,
    write_frame,
};
pub use onnx_inspect::{
    ExternalDataRef, OnnxGraphSummary, OnnxInspectError, inspect_and_verify_onnx_graph,
    verify_adapter_graph_metadata, verify_expected_model_metadata,
};
pub use protocol::{
    AdapterKind, COHERE_LANGUAGE_TAGS, CloseAck, CloseRequest, DecodePayload, DecodeRequest,
    DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, HelperProtocol,
    LOW_RAM_HOST_THRESHOLD_BYTES, MemoryProfile, ModelMember, ModelRole, NativePrecision,
    OpenRequest, ReadyResponse, Suppression, ValidationError, VerifiedMemberDigest,
    is_safe_plain_filename, is_valid_cohere_language_tag, is_valid_profile_id, is_valid_sha256_hex,
    max_fragments_for_window, resolve_memory_profile, validate_decode_payload,
    validate_open_request, validate_ready_response, validate_ready_response_with_cap,
};
pub use text::{normalize_sherpa_output, normalize_sherpa_output_for_adapter};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::io::Cursor;
    use std::path::Path;

    use tempfile::tempdir;

    use crate::text::normalize_sherpa_output;
    use crate::*;

    fn hex_sha(fill: char) -> String {
        std::iter::repeat_n(fill, 64).collect()
    }

    fn abs_test_dir() -> String {
        if cfg!(windows) {
            r"C:\solstone-test\gen".to_owned()
        } else {
            "/tmp/solstone-test/gen".to_owned()
        }
    }

    fn sample_open() -> OpenRequest {
        OpenRequest {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            profile_id: "indic-600m-ext2-r1-te".to_owned(),
            generation_id: Some(hex_sha('9')),
            adapter: AdapterKind::SherpaNemoCtcV1,
            generation_dir: abs_test_dir(),
            members: vec![
                ModelMember {
                    role: ModelRole::Graph,
                    filename: "te.int8.onnx".to_owned(),
                    size_bytes: 1_971_905,
                    sha256: hex_sha('a'),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "indic-conformer-600m.int8.weights".to_owned(),
                    size_bytes: 656_665_408,
                    sha256: hex_sha('b'),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: 68_875,
                    sha256: hex_sha('c'),
                },
            ],
            num_threads: 4,
            sample_rate: SAMPLE_RATE,
            max_window_samples: 240_000,
            expected_vocab_size: Some(5633),
            expected_subsampling_factor: Some(8),
            memory_profile: None,
            language_tag: None,
        }
    }

    #[test]
    fn cohere_members_and_window() {
        let mut req = sample_open();
        let mut alignment = req.members[2].clone();
        alignment.filename = "alignment.json".into();
        alignment.role = ModelRole::Alignment;
        req.members.push(alignment);
        assert!(validate_open_request(&req).is_err());
        req.adapter = AdapterKind::SherpaCohereV1;
        req.members[0].role = ModelRole::EncoderGraph;
        let mut decoder = req.members[0].clone();
        decoder.role = ModelRole::DecoderGraph;
        decoder.filename = "decoder.onnx".into();
        req.members.push(decoder);
        req.max_window_samples = 480000;
        validate_open_request(&req).unwrap();
        for i in 0..req.members.len() {
            let mut missing = req.clone();
            missing.members.remove(i);
            assert!(validate_open_request(&missing).is_err());
        }
        req.max_window_samples += 1;
        assert!(validate_open_request(&req).is_err());
        req.max_window_samples -= 1;
        let mut joiner = req.members[0].clone();
        joiner.role = ModelRole::JoinerGraph;
        joiner.filename = "joiner.onnx".into();
        req.members.push(joiner);
        assert!(validate_open_request(&req).is_err());
    }

    #[test]
    fn cohere_word_intervals() {
        let words = ["한글".to_string(), "test!".to_string()];
        let make = |text: &str, durations: &[f32]| {
            normalize_sherpa_output_for_adapter(
                AdapterKind::SherpaCohereV1,
                text,
                &words,
                &[0.0, 0.25],
                durations,
                16000,
            )
        };
        let payload = make("한글 test!", &[0.25, 0.5]).unwrap();
        assert_eq!(payload.precision, NativePrecision::WordInterval);
        assert_eq!(payload.fragments[1].join, " test!");
        assert_eq!(payload.fragments[1].end_sample, 12000);
        validate_decode_payload(&payload, 16000).unwrap();
        for start in [3999, 12000] {
            let mut bad = payload.clone();
            bad.fragments[1].start_sample = start;
            assert!(validate_decode_payload(&bad, 16000).is_err());
        }
        assert!(make("한글test!", &[0.25, 0.5]).is_err());
        for invalid in [&[0.25][..], &[0.25, 0.0], &[0.3, 0.5], &[0.25, 1.0]] {
            assert!(make("한글 test!", invalid).is_err());
        }
    }

    #[test]
    fn cohere_swapped_graphs() {
        for (name, role, wrong) in [
            ("encoder", ModelRole::EncoderGraph, ModelRole::DecoderGraph),
            ("decoder", ModelRole::DecoderGraph, ModelRole::EncoderGraph),
        ] {
            let summary = OnnxGraphSummary {
                ir_version: 8,
                opset_imports: vec![(String::new(), 17)],
                metadata: [
                    ("model_type", "cohere-transcribe-2.0-nano"),
                    ("graph_role", name),
                    ("subsampling_factor", "8"),
                    ("vocab_size", "14965"),
                ]
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
                external_tensor_count: 1,
                external_locations: ["model.weights".into()].into(),
                max_external_end_by_location: [("model.weights".into(), 42)].into(),
                primary_output_shape: None,
            };
            let verify = |r| {
                verify_adapter_graph_metadata(
                    AdapterKind::SherpaCohereV1,
                    r,
                    &summary,
                    Some(14965),
                    Some(8),
                )
            };
            verify(role).unwrap();
            assert!(verify(wrong).is_err());
        }
    }

    fn sample_ready(open: &OpenRequest) -> ReadyResponse {
        ReadyResponse {
            protocol_version: PROTOCOL_VERSION,
            helper_protocol: open.helper_protocol,
            profile_id: open.profile_id.clone(),
            generation_id: open.generation_id.clone(),
            adapter: open.adapter,
            worker_version: "0.1.0".to_owned(),
            worker_sha256: hex_sha('1'),
            sherpa_version: "2.0.3".to_owned(),
            ort_version: "1.31.0".to_owned(),
            ort_sha256: hex_sha('2'),
            provider: "cpu".to_owned(),
            memory_profile: None,
            telemetry_disabled: true,
            threads: open.num_threads,
            sample_rate: open.sample_rate,
            max_window_samples: open.max_window_samples,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES as u32,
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
            pid: 42,
        }
    }

    fn encode_varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }

    fn encode_len_field(field: u64, payload: &[u8], out: &mut Vec<u8>) {
        encode_varint((field << 3) | 2, out);
        encode_varint(payload.len() as u64, out);
        out.extend_from_slice(payload);
    }

    fn encode_varint_field(field: u64, val: u64, out: &mut Vec<u8>) {
        encode_varint(field << 3, out);
        encode_varint(val, out);
    }

    fn encode_string_entry(k: &str, v: &str) -> Vec<u8> {
        let mut out = Vec::new();
        encode_len_field(1, k.as_bytes(), &mut out);
        encode_len_field(2, v.as_bytes(), &mut out);
        out
    }

    fn encode_opset(domain: &str, version: u64) -> Vec<u8> {
        let mut out = Vec::new();
        if !domain.is_empty() {
            encode_len_field(1, domain.as_bytes(), &mut out);
        }
        encode_varint_field(2, version, &mut out);
        out
    }

    fn encode_external_tensor(
        loc: Option<&str>,
        offset: Option<&str>,
        length: Option<&str>,
    ) -> Vec<u8> {
        let mut t = Vec::new();
        if let Some(l) = loc {
            encode_len_field(13, &encode_string_entry("location", l), &mut t);
        }
        if let Some(o) = offset {
            encode_len_field(13, &encode_string_entry("offset", o), &mut t);
        }
        if let Some(len) = length {
            encode_len_field(13, &encode_string_entry("length", len), &mut t);
        }
        encode_varint_field(14, 1, &mut t);
        t
    }

    fn encode_model(
        graph: Option<&[u8]>,
        opsets: &[(&str, u64)],
        meta: &[(&str, &str)],
    ) -> Vec<u8> {
        let mut m = Vec::new();
        encode_varint_field(1, 9, &mut m);
        if let Some(g) = graph {
            encode_len_field(7, g, &mut m);
        }
        for &(domain, ver) in opsets {
            encode_len_field(8, &encode_opset(domain, ver), &mut m);
        }
        for &(k, v) in meta {
            encode_len_field(14, &encode_string_entry(k, v), &mut m);
        }
        m
    }

    #[test]
    fn frame_roundtrip_per_phase_caps_and_spkw_rejection() {
        let mut buf = Vec::new();
        let frames = vec![
            Frame::encode_json(MessageKind::OpenRequest, &sample_open(), Vec::new()).unwrap(),
            Frame::encode_json(
                MessageKind::ReadyResponse,
                &sample_ready(&sample_open()),
                Vec::new(),
            )
            .unwrap(),
            Frame::encode_json(
                MessageKind::DecodeRequest,
                &DecodeRequest {
                    request_id: 1,
                    profile_id: "indic-600m-ext2-r1-te".to_owned(),
                    sample_rate: SAMPLE_RATE,
                    samples_len: 1,
                    audio_sha256: hex_sha('d'),
                },
                vec![0, 0, 0, 0],
            )
            .unwrap(),
            Frame::encode_json(
                MessageKind::DecodeResponse,
                &DecodeResponseHeader {
                    request_id: 1,
                    profile_id: "indic-600m-ext2-r1-te".to_owned(),
                    audio_sha256: hex_sha('d'),
                    samples_len: 1,
                    elapsed_ms: 5,
                },
                b"{}".to_vec(),
            )
            .unwrap(),
            Frame::encode_json(MessageKind::CloseRequest, &CloseRequest {}, Vec::new()).unwrap(),
            Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new()).unwrap(),
            Frame::encode_json(
                MessageKind::ErrorResponse,
                &ErrorResponse::new(None, ErrorCode::NotReady, false, "not ready"),
                Vec::new(),
            )
            .unwrap(),
        ];
        for f in &frames {
            write_frame(&mut buf, f, MAX_REQUEST_BODY_BYTES).unwrap();
        }
        let mut cur = Cursor::new(&buf);
        for expected in &frames {
            let got = read_frame(&mut cur, MAX_REQUEST_BODY_BYTES)
                .unwrap()
                .expect("frame");
            assert_eq!(&got, expected);
        }
        assert!(
            read_frame(&mut cur, MAX_REQUEST_BODY_BYTES)
                .unwrap()
                .is_none()
        );

        // Reject SPKW magic.
        let mut spkw = buf[..16].to_vec();
        spkw[0..4].copy_from_slice(b"SPKW");
        assert!(matches!(
            read_frame(&mut Cursor::new(&spkw), MAX_REQUEST_BODY_BYTES),
            Err(FrameError::BadMagic([b'S', b'P', b'K', b'W']))
        ));

        // Reject zero-length header.
        let mut zero_hdr = Vec::new();
        zero_hdr.extend_from_slice(&PROTOCOL_MAGIC);
        zero_hdr.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        zero_hdr.extend_from_slice(&(MessageKind::CloseRequest as u16).to_be_bytes());
        zero_hdr.extend_from_slice(&0u32.to_be_bytes());
        assert!(matches!(
            read_frame(&mut Cursor::new(&zero_hdr), 0),
            Err(FrameError::InvalidHeaderJson)
        ));

        // Pre-allocation rejection of u32::MAX body length (must not attempt 4 GiB alloc!).
        let mut huge_body = Vec::new();
        let hdr = b"{}";
        huge_body.extend_from_slice(&PROTOCOL_MAGIC);
        huge_body.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        huge_body.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        huge_body.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        huge_body.extend_from_slice(hdr);
        huge_body.extend_from_slice(&u32::MAX.to_be_bytes());
        let err =
            read_worker_request_frame(&mut Cursor::new(&huge_body), Some(240_000)).unwrap_err();
        assert_eq!(err.code, ErrorCode::TooLarge);

        // Header-only CloseRequest with non-zero body must reject pre-allocation as TooLarge.
        let mut bad_close = Vec::new();
        bad_close.extend_from_slice(&PROTOCOL_MAGIC);
        bad_close.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        bad_close.extend_from_slice(&(MessageKind::CloseRequest as u16).to_be_bytes());
        bad_close.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        bad_close.extend_from_slice(hdr);
        bad_close.extend_from_slice(&4u32.to_be_bytes());
        let err =
            read_worker_request_frame(&mut Cursor::new(&bad_close), Some(240_000)).unwrap_err();
        assert_eq!(err.code, ErrorCode::TooLarge);

        // In-bounds DecodeRequest before Open/Ready hits session-state guard (NotReady, not TooLarge!).
        let mut dec_buf = Vec::new();
        write_frame(&mut dec_buf, &frames[2], MAX_REQUEST_BODY_BYTES).unwrap();
        let err = read_worker_request_frame(&mut Cursor::new(&dec_buf), None).unwrap_err();
        assert_eq!(err.code, ErrorCode::NotReady);

        // Duplicate OpenRequest when session already open hits AlreadyOpen.
        let mut open_buf = Vec::new();
        write_frame(&mut open_buf, &frames[0], 0).unwrap();
        let err =
            read_worker_request_frame(&mut Cursor::new(&open_buf), Some(240_000)).unwrap_err();
        assert_eq!(err.code, ErrorCode::AlreadyOpen);

        // DecodeRequest exceeding active max_window_samples * 4 rejects pre-allocation as TooLarge.
        let mut over_win = Vec::new();
        over_win.extend_from_slice(&PROTOCOL_MAGIC);
        over_win.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        over_win.extend_from_slice(&(MessageKind::DecodeRequest as u16).to_be_bytes());
        over_win.extend_from_slice(&(hdr.len() as u32).to_be_bytes());
        over_win.extend_from_slice(hdr);
        over_win.extend_from_slice(&(100u32 * 4 + 4).to_be_bytes());
        let err = read_worker_request_frame(&mut Cursor::new(&over_win), Some(100)).unwrap_err();
        assert_eq!(err.code, ErrorCode::TooLarge);
    }

    #[test]
    fn pcm_encoding_and_decoding_reject_nonfinite_uppercase_and_tampered_digest() {
        let samples = [0.0_f32, 0.25, -0.5, 1.0];
        let (bytes, sha) = encode_pcm_f32le(&samples, 16).unwrap();
        let req = DecodeRequest {
            request_id: 1,
            profile_id: "indic-600m-ext2-r1-te".to_owned(),
            sample_rate: SAMPLE_RATE,
            samples_len: samples.len() as u32,
            audio_sha256: sha.clone(),
        };
        assert_eq!(decode_pcm_f32le(&req, &bytes, 16).unwrap(), samples);

        assert!(matches!(
            encode_pcm_f32le(&[], 16),
            Err(FrameError::EmptyAudio)
        ));
        assert!(matches!(
            encode_pcm_f32le(&[0.0; 17], 16),
            Err(FrameError::AudioTooLong { .. })
        ));
        assert!(matches!(
            encode_pcm_f32le(&[0.0, f32::NAN], 16),
            Err(FrameError::NonFiniteSample { index: 1 })
        ));
        assert!(matches!(
            encode_pcm_f32le(&[f32::INFINITY], 16),
            Err(FrameError::NonFiniteSample { index: 0 })
        ));
        assert!(matches!(
            encode_pcm_f32le(&[f32::NEG_INFINITY], 16),
            Err(FrameError::NonFiniteSample { index: 0 })
        ));

        // Uppercase SHA-256 rejected.
        let mut upper_req = req.clone();
        upper_req.audio_sha256 = sha.to_ascii_uppercase();
        assert!(matches!(
            decode_pcm_f32le(&upper_req, &bytes, 16),
            Err(FrameError::DigestMismatch)
        ));

        // 1-byte tampered payload rejected.
        let mut tampered = bytes.clone();
        tampered[0] ^= 0x01;
        assert!(matches!(
            decode_pcm_f32le(&req, &tampered, 16),
            Err(FrameError::DigestMismatch)
        ));

        // samples_len * 4 overflow on 32-bit/u32::MAX rejected safely.
        let mut overflow_req = req;
        overflow_req.samples_len = u32::MAX;
        assert!(matches!(
            decode_pcm_f32le(&overflow_req, &bytes, usize::MAX),
            Err(FrameError::BodyLengthMismatch { .. })
        ));
    }

    #[test]
    fn closed_wire_casing_open_ready_and_2a_layout_compatibility() {
        assert_eq!(
            serde_json::to_string(&AdapterKind::SherpaNemoCtcV1).unwrap(),
            "\"sherpa-nemo-ctc-v1\""
        );
        assert_eq!(
            serde_json::to_string(&HelperProtocol::SpeechWorkerV1).unwrap(),
            "\"speech-worker-v1\""
        );
        assert_eq!(
            serde_json::to_string(&ModelRole::ExternalWeights).unwrap(),
            "\"external_weights\""
        );
        assert_eq!(
            serde_json::to_string(&NativePrecision::TokenOnset).unwrap(),
            "\"token_onset\""
        );
        assert_eq!(
            serde_json::to_string(&ErrorCode::VerificationFailed).unwrap(),
            "\"verification_failed\""
        );

        // Missing required helper_protocol fails deserialization.
        let open = sample_open();
        let mut val = serde_json::to_value(&open).unwrap();
        val.as_object_mut().unwrap().remove("helper_protocol");
        assert!(serde_json::from_value::<OpenRequest>(val).is_err());

        // Unknown JSON field rejected.
        let mut val = serde_json::to_value(&open).unwrap();
        val.as_object_mut()
            .unwrap()
            .insert("extra".to_owned(), serde_json::json!(1));
        assert!(serde_json::from_value::<OpenRequest>(val).is_err());

        // 2A-shaped 5-member sealed dir + .generation.json works with 3 runtime members.
        let gen_tmp = tempdir().unwrap();
        fs::write(gen_tmp.path().join("te.int8.onnx"), b"graph-te").unwrap();
        fs::write(gen_tmp.path().join("hi.int8.onnx"), b"graph-hi").unwrap();
        fs::write(
            gen_tmp.path().join("indic-conformer-600m.int8.weights"),
            b"weights",
        )
        .unwrap();
        fs::write(gen_tmp.path().join("tokens.txt"), b"tokens").unwrap();
        fs::write(gen_tmp.path().join("NOTICE.txt"), b"MIT notice").unwrap();
        fs::write(gen_tmp.path().join(".generation.json"), b"{}").unwrap();
        let mut open_2a = open.clone();
        open_2a.generation_dir =
            OpenRequest::validate_generation_path(gen_tmp.path()).expect("valid utf8 abs path");
        validate_open_request(&open_2a).unwrap();

        // Relative path rejected.
        assert!(OpenRequest::validate_generation_path(Path::new("relative/dir")).is_err());
        assert_eq!(
            SpeechWorkerClient::validate_generation_path(Path::new("relative/dir")),
            Err(SpeechWorkerError::InvalidPath("not_absolute"))
        );

        // Non-UTF-8 path on Unix produces typed InvalidPath (no lossy replacement).
        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            let non_utf8 = Path::new(OsStr::from_bytes(b"/tmp/\xffinvalid"));
            assert!(OpenRequest::validate_generation_path(non_utf8).is_err());
            assert_eq!(
                SpeechWorkerClient::validate_generation_path(non_utf8),
                Err(SpeechWorkerError::InvalidPath("non_utf8"))
            );
        }

        // OpenRequest role cardinality and filename guards.
        let mut no_graph = open.clone();
        no_graph.members.retain(|m| m.role != ModelRole::Graph);
        assert!(validate_open_request(&no_graph).is_err());

        let mut dup_weights = open.clone();
        dup_weights.members.push(ModelMember {
            role: ModelRole::ExternalWeights,
            filename: "w2.weights".to_owned(),
            size_bytes: 10,
            sha256: hex_sha('e'),
        });
        assert!(validate_open_request(&dup_weights).is_err());

        for bad_name in [
            "", ".", "..", ".hidden", "trail.", "trail ", "a..b", "a/b", "a\\b", "C:a",
        ] {
            assert!(
                !is_safe_plain_filename(bad_name),
                "should reject {bad_name:?}"
            );
        }
        assert!(is_safe_plain_filename("indic-conformer-600m.int8.weights"));

        // ReadyResponse validation checks.
        let ready = sample_ready(&open);
        validate_ready_response(&open, &ready).unwrap();

        let mut bad_ready = ready.clone();
        bad_ready.max_output_bytes = 0;
        assert!(validate_ready_response(&open, &bad_ready).is_err());

        let mut over_ready = ready.clone();
        over_ready.max_output_bytes = 1024;
        assert!(validate_ready_response_with_cap(&open, &over_ready, 512).is_err());

        let mut bad_tel = ready.clone();
        bad_tel.telemetry_disabled = false;
        assert!(validate_ready_response(&open, &bad_tel).is_err());

        let mut bad_prov = ready.clone();
        bad_prov.provider = "cuda".to_owned();
        assert!(validate_ready_response(&open, &bad_prov).is_err());

        let mut bad_gen = ready;
        bad_gen.generation_id = Some(hex_sha('8'));
        assert!(validate_ready_response(&open, &bad_gen).is_err());
    }

    #[test]
    fn text_normalization_handles_bare_sp_cross_nfc_control_tokens_and_content_free_errors() {
        // Bare "▁" token must fold into pending_space (never blank fragment or glued words!).
        let bare = normalize_sherpa_output(
            "hello world",
            &["▁hello".to_owned(), "▁".to_owned(), "world".to_owned()],
            &[0.1, 0.2, 0.3],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(bare.precision, NativePrecision::TokenOnset);
        assert_eq!(bare.text, "hello world");
        assert_eq!(bare.fragments.len(), 2);
        assert_eq!(bare.fragments[0].join, "hello");
        assert_eq!(bare.fragments[1].join, " world");
        validate_decode_payload(&bare, 16_000).unwrap();

        // Bare "▁"-only input emits empty text and empty fragments.
        let bare_only = normalize_sherpa_output(
            "   ",
            &["▁".to_owned(), "▁".to_owned()],
            &[0.1, 0.2],
            &[],
            16_000,
        )
        .unwrap();
        assert!(bare_only.text.is_empty());
        assert!(bare_only.fragments.is_empty());
        validate_decode_payload(&bare_only, 16_000).unwrap();

        // Non-vacuous space-prefixed control token before non-▁ token.
        let ctrl_gap = normalize_sherpa_output(
            "hello <unk> world",
            &["▁hello".to_owned(), "▁<unk>".to_owned(), "world".to_owned()],
            &[0.1, 0.2, 0.3],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(ctrl_gap.text, "hello world");
        assert_eq!(ctrl_gap.fragments.len(), 2);
        validate_decode_payload(&ctrl_gap, 16_000).unwrap();

        // Control-only returns empty text and empty fragments.
        let ctrl_only = normalize_sherpa_output(
            "<unk> <s>",
            &["<unk>".to_owned(), "<s>".to_owned()],
            &[0.1, 0.2],
            &[],
            16_000,
        )
        .unwrap();
        assert!(ctrl_only.text.is_empty());
        assert!(ctrl_only.fragments.is_empty());

        // Trailing <sil> tokens and <|lang|><sil> control-only sequences.
        let trailing_sil = normalize_sherpa_output(
            "高危人群<sil><sil><sil>",
            &[
                "高".to_owned(),
                "危".to_owned(),
                "人".to_owned(),
                "群".to_owned(),
                "<sil>".to_owned(),
                "<sil>".to_owned(),
                "<sil>".to_owned(),
            ],
            &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(trailing_sil.precision, NativePrecision::TokenOnset);
        assert_eq!(trailing_sil.text, "高危人群");
        assert_eq!(trailing_sil.fragments.len(), 4);
        validate_decode_payload(&trailing_sil, 16_000).unwrap();

        let lang_sil = normalize_sherpa_output(
            "<|zh|><sil>",
            &["<|zh|>".to_owned(), "<sil>".to_owned()],
            &[0.1, 0.2],
            &[],
            16_000,
        )
        .unwrap();
        assert!(lang_sil.text.is_empty());
        assert!(lang_sil.fragments.is_empty());

        // Space token followed by `<unk>` preserves single inter-word space.
        let space_unk = normalize_sherpa_output(
            "မှာ <unk>၅၀၀",
            &[
                "မှ".to_owned(),
                "ာ".to_owned(),
                " ".to_owned(),
                "<unk>".to_owned(),
                "၅".to_owned(),
                "၀".to_owned(),
                "၀".to_owned(),
            ],
            &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(space_unk.precision, NativePrecision::TokenOnset);
        assert_eq!(space_unk.text, "မှာ ၅၀၀");
        validate_decode_payload(&space_unk, 16_000).unwrap();

        // Preserves bare `<`/`>` and ordinary `[text]`.
        let brackets = normalize_sherpa_output(
            "a < b [note]",
            &[
                "▁a".to_owned(),
                "▁<".to_owned(),
                "▁b".to_owned(),
                "▁[note]".to_owned(),
            ],
            &[0.1, 0.2, 0.3, 0.4],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(brackets.text, "a < b [note]");
        validate_decode_payload(&brackets, 16_000).unwrap();

        // Cross-fragment non-NFC merge (Latin e + combining acute, AND Telugu కె + ౖ -> కై).
        let nfc_latin = normalize_sherpa_output(
            "e\u{0301}",
            &["▁e".to_owned(), "\u{0301}".to_owned()],
            &[0.1, 0.2],
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(nfc_latin.precision, NativePrecision::TokenOnset);
        assert_eq!(nfc_latin.text, "\u{00e9}");
        assert_eq!(nfc_latin.fragments.len(), 1);
        assert_eq!(
            nfc_latin.fragments[0].start_sample,
            nfc_latin.fragments[0].end_sample
        );
        assert_eq!(nfc_latin.fragments[0].start_sample, 1600);
        validate_decode_payload(&nfc_latin, 16_000).unwrap();

        let nfc_telugu = normalize_sherpa_output(
            "\u{0c15}\u{0c46}\u{0c56}",
            &["▁\u{0c15}\u{0c46}".to_owned(), "\u{0c56}".to_owned()],
            &[0.1, 0.25],
            &[0.1, 0.1],
            16_000,
        )
        .unwrap();
        assert_eq!(nfc_telugu.precision, NativePrecision::TokenInterval);
        assert_eq!(nfc_telugu.text, "\u{0c15}\u{0c48}");
        assert_eq!(nfc_telugu.fragments.len(), 1);
        assert_eq!(nfc_telugu.fragments[0].start_sample, 1600);
        assert_eq!(nfc_telugu.fragments[0].end_sample, 5600);
        validate_decode_payload(&nfc_telugu, 16_000).unwrap();

        // Negative validation twins + content-free sentinel check.
        let sentinel = "SECRET_SENTINEL";
        let blank_frag = DecodePayload {
            precision: NativePrecision::TokenOnset,
            text: sentinel.to_owned(),
            fragments: vec![
                DecodedFragment {
                    join: sentinel.to_owned(),
                    start_sample: 0,
                    end_sample: 0,
                    confidence: None,
                },
                DecodedFragment {
                    join: "   ".to_owned(),
                    start_sample: 100,
                    end_sample: 100,
                    confidence: None,
                },
            ],
            suppression: None,
        };
        let err = validate_decode_payload(&blank_frag, 16_000).unwrap_err();
        assert!(!err.to_string().contains(sentinel));

        let untrimmed = DecodePayload {
            precision: NativePrecision::TokenOnset,
            text: format!(" {sentinel} "),
            fragments: vec![DecodedFragment {
                join: format!(" {sentinel} "),
                start_sample: 0,
                end_sample: 0,
                confidence: None,
            }],
            suppression: None,
        };
        let err = validate_decode_payload(&untrimmed, 16_000).unwrap_err();
        assert!(!err.to_string().contains(sentinel));

        let non_nfc = DecodePayload {
            precision: NativePrecision::TokenOnset,
            text: format!("{sentinel}e\u{0301}"),
            fragments: vec![DecodedFragment {
                join: format!("{sentinel}e\u{0301}"),
                start_sample: 0,
                end_sample: 0,
                confidence: None,
            }],
            suppression: None,
        };
        let err = validate_decode_payload(&non_nfc, 16_000).unwrap_err();
        assert!(!err.to_string().contains(sentinel));

        let mismatch = DecodePayload {
            precision: NativePrecision::TokenOnset,
            text: sentinel.to_owned(),
            fragments: vec![DecodedFragment {
                join: "other".to_owned(),
                start_sample: 0,
                end_sample: 0,
                confidence: None,
            }],
            suppression: None,
        };
        let err = validate_decode_payload(&mismatch, 16_000).unwrap_err();
        assert!(!err.to_string().contains(sentinel));
    }

    #[test]
    fn onnx_inspector_enforces_proto3_safety_across_initializers_attributes_subgraphs_and_domains()
    {
        let mut admitted = BTreeMap::new();
        admitted.insert("indic-conformer-600m.int8.weights".to_owned(), 100_000u64);

        // Positive case matching real te.int8.onnx shape: dotted weights filename,
        // duplicate identical opsets [("", 16), ("", 16)], top-level Constant AttributeProto.t (field 5).
        let mut graph = Vec::new();
        encode_len_field(
            5,
            &encode_external_tensor(
                Some("indic-conformer-600m.int8.weights"),
                Some("0"),
                Some("4096"),
            ),
            &mut graph,
        );
        let mut attr_t = Vec::new();
        encode_len_field(
            5,
            &encode_external_tensor(
                Some("indic-conformer-600m.int8.weights"),
                Some("4096"),
                Some("8192"),
            ),
            &mut attr_t,
        );
        let mut const_node = Vec::new();
        encode_len_field(5, &attr_t, &mut const_node);
        encode_len_field(1, &const_node, &mut graph);

        let model = encode_model(
            Some(&graph),
            &[("", 16), ("", 16)],
            &[("vocab_size", "5633"), ("subsampling_factor", "8")],
        );
        let summary = inspect_and_verify_onnx_graph(&model, &admitted).unwrap();
        assert_eq!(summary.external_tensor_count, 2);
        assert_eq!(
            summary
                .max_external_end_by_location
                .get("indic-conformer-600m.int8.weights"),
            Some(&12288)
        );
        verify_expected_model_metadata(&summary, Some(5633), Some(8)).unwrap();
        assert!(verify_expected_model_metadata(&summary, Some(9999), Some(8)).is_err());

        // 1. Custom domain in opset_import.
        let bad_opset = encode_model(Some(&graph), &[("com.microsoft", 1)], &[]);
        assert!(inspect_and_verify_onnx_graph(&bad_opset, &admitted).is_err());

        // 2. Custom NodeProto.domain (field 7) under clean opset_import.
        let mut bad_node = Vec::new();
        encode_len_field(7, b"com.microsoft", &mut bad_node);
        let mut g_bad_node = Vec::new();
        encode_len_field(1, &bad_node, &mut g_bad_node);
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&g_bad_node), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        // 3. Hostile external tensor inside top-level Constant AttributeProto.t (field 5).
        let mut bad_attr_t = Vec::new();
        encode_len_field(
            5,
            &encode_external_tensor(Some("/etc/passwd"), Some("0"), Some("16")),
            &mut bad_attr_t,
        );
        let mut n_bad_t = Vec::new();
        encode_len_field(5, &bad_attr_t, &mut n_bad_t);
        let mut g_bad_t = Vec::new();
        encode_len_field(1, &n_bad_t, &mut g_bad_t);
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&g_bad_t), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        // 4. Hostile external tensor inside AttributeProto.tensors (field 10).
        let mut bad_attr_tensors = Vec::new();
        encode_len_field(
            10,
            &encode_external_tensor(Some("../secret.bin"), Some("0"), Some("16")),
            &mut bad_attr_tensors,
        );
        let mut n_bad_ts = Vec::new();
        encode_len_field(5, &bad_attr_tensors, &mut n_bad_ts);
        let mut g_bad_ts = Vec::new();
        encode_len_field(1, &n_bad_ts, &mut g_bad_ts);
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&g_bad_ts), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        // 5. Hostile external tensor inside nested AttributeProto.g (field 6) & graphs (field 11).
        for attr_field in [6u64, 11u64] {
            let mut sub_g = Vec::new();
            encode_len_field(
                5,
                &encode_external_tensor(
                    Some("indic-conformer-600m.int8.weights"),
                    Some("99999"),
                    Some("10"),
                ),
                &mut sub_g,
            );
            let mut sub_attr = Vec::new();
            encode_len_field(attr_field, &sub_g, &mut sub_attr);
            let mut parent_n = Vec::new();
            encode_len_field(5, &sub_attr, &mut parent_n);
            let mut parent_g = Vec::new();
            encode_len_field(1, &parent_n, &mut parent_g);
            assert!(
                inspect_and_verify_onnx_graph(
                    &encode_model(Some(&parent_g), &[("", 16)], &[]),
                    &admitted
                )
                .is_err()
            );
        }

        // 6. ModelProto.training_info (field 20) & ModelProto.functions (field 25).
        for bad_field in [20u64, 25u64] {
            let mut m = encode_model(Some(&graph), &[("", 16)], &[]);
            encode_len_field(bad_field, b"\x08\x01", &mut m);
            assert!(inspect_and_verify_onnx_graph(&m, &admitted).is_err());
        }

        // 7. Repeated field-7 GraphProto rejected.
        let mut m_dup_graph = encode_model(Some(&graph), &[("", 16)], &[]);
        encode_len_field(7, &graph, &mut m_dup_graph);
        assert!(inspect_and_verify_onnx_graph(&m_dup_graph, &admitted).is_err());

        // 8. Empty opset_import or missing graph rejected.
        assert!(
            inspect_and_verify_onnx_graph(&encode_model(Some(&graph), &[], &[]), &admitted)
                .is_err()
        );
        assert!(
            inspect_and_verify_onnx_graph(&encode_model(None, &[("", 16)], &[]), &admitted)
                .is_err()
        );

        // 9. SparseTensorProto (GraphProto field 15 & AttributeProto fields 22/23) rejected.
        let mut g_sparse = Vec::new();
        encode_len_field(15, b"\x08\x01", &mut g_sparse);
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&g_sparse), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );
        for sp_field in [22u64, 23u64] {
            let mut a = Vec::new();
            encode_len_field(sp_field, b"\x08\x01", &mut a);
            let mut n = Vec::new();
            encode_len_field(5, &a, &mut n);
            let mut g = Vec::new();
            encode_len_field(1, &n, &mut g);
            assert!(
                inspect_and_verify_onnx_graph(&encode_model(Some(&g), &[("", 16)], &[]), &admitted)
                    .is_err()
            );
        }

        // 10. Duplicate external_data key, duplicate metadata_props key, bad data_location,
        //     external_data on DEFAULT data_location, missing location, overflow.
        let mut dup_ext = Vec::new();
        encode_len_field(
            13,
            &encode_string_entry("location", "indic-conformer-600m.int8.weights"),
            &mut dup_ext,
        );
        encode_len_field(
            13,
            &encode_string_entry("location", "/etc/passwd"),
            &mut dup_ext,
        );
        encode_varint_field(14, 1, &mut dup_ext);
        let mut g_dup = Vec::new();
        encode_len_field(5, &dup_ext, &mut g_dup);
        assert!(
            inspect_and_verify_onnx_graph(&encode_model(Some(&g_dup), &[("", 16)], &[]), &admitted)
                .is_err()
        );

        let dup_meta = encode_model(
            Some(&graph),
            &[("", 16)],
            &[("vocab_size", "5633"), ("vocab_size", "5633")],
        );
        assert!(inspect_and_verify_onnx_graph(&dup_meta, &admitted).is_err());

        let mut bad_loc_enum = Vec::new();
        encode_varint_field(14, 2, &mut bad_loc_enum);
        let mut g_enum = Vec::new();
        encode_len_field(5, &bad_loc_enum, &mut g_enum);
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&g_enum), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        let mut ext_on_default = Vec::new();
        encode_len_field(
            13,
            &encode_string_entry("location", "indic-conformer-600m.int8.weights"),
            &mut ext_on_default,
        );
        let mut g_def = Vec::new();
        encode_len_field(5, &ext_on_default, &mut g_def);
        assert!(
            inspect_and_verify_onnx_graph(&encode_model(Some(&g_def), &[("", 16)], &[]), &admitted)
                .is_err()
        );

        let mut no_loc = Vec::new();
        encode_len_field(
            5,
            &encode_external_tensor(None, Some("0"), Some("16")),
            &mut no_loc,
        );
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&no_loc), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        let mut overflow = Vec::new();
        encode_len_field(
            5,
            &encode_external_tensor(
                Some("indic-conformer-600m.int8.weights"),
                Some("18446744073709551615"),
                Some("1"),
            ),
            &mut overflow,
        );
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&overflow), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );

        // 11. Subgraph nesting depth > 16 fails closed.
        let mut nested = Vec::new();
        for _ in 0..18 {
            let mut a = Vec::new();
            encode_len_field(6, &nested, &mut a);
            let mut n = Vec::new();
            encode_len_field(5, &a, &mut n);
            let mut g = Vec::new();
            encode_len_field(1, &n, &mut g);
            nested = g;
        }
        assert!(
            inspect_and_verify_onnx_graph(
                &encode_model(Some(&nested), &[("", 16)], &[]),
                &admitted
            )
            .is_err()
        );
    }

    fn write_test_component(dir: &Path, include_win_crt: bool) -> SpeechComponentManifest {
        let mut files = Vec::new();
        let mut add = |role: ComponentMemberRole, rel: &str, data: &[u8], exec: bool| {
            let full = dir.join(rel);
            if let Some(p) = full.parent() {
                fs::create_dir_all(p).unwrap();
            }
            fs::write(&full, data).unwrap();
            #[cfg(unix)]
            if exec {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&full).unwrap().permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&full, perms).unwrap();
            }
            files.push(ComponentMember {
                role,
                path: rel.to_owned(),
                bytes: data.len() as u64,
                sha256: sha256_hex(data),
                executable: exec,
            });
        };

        let worker_name = if include_win_crt {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        };
        let ort_name = if include_win_crt {
            "onnxruntime.dll"
        } else {
            "libonnxruntime.so.1.31.0"
        };
        add(
            ComponentMemberRole::WorkerExecutable,
            worker_name,
            b"worker-bin",
            true,
        );
        add(
            ComponentMemberRole::OnnxRuntimeLibrary,
            ort_name,
            b"ort-shared-lib",
            !include_win_crt,
        );
        if include_win_crt {
            add(
                ComponentMemberRole::CrtRuntimeLibrary,
                "vcruntime140.dll",
                b"vcrt-bytes",
                false,
            );
            add(
                ComponentMemberRole::CrtRuntimeLibrary,
                "msvcp140.dll",
                b"msvcp-bytes!",
                false,
            );
        }
        add(
            ComponentMemberRole::License,
            "LICENSE",
            b"AGPL-3.0-only",
            false,
        );
        add(
            ComponentMemberRole::ThirdPartyNotices,
            "THIRD_PARTY_NOTICES.txt",
            b"sherpa+deps",
            false,
        );
        add(
            ComponentMemberRole::SourceDirections,
            "SOURCE-DIRECTIONS.md",
            b"source-directions",
            false,
        );

        let manifest = SpeechComponentManifest {
            schema: COMPONENT_MANIFEST_SCHEMA.to_owned(),
            component_id: "speech-worker-v1-test".to_owned(),
            target: if include_win_crt {
                "windows-x86_64".to_owned()
            } else {
                "linux-x86_64".to_owned()
            },
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            protocol_version: PROTOCOL_VERSION,
            adapters: vec![AdapterKind::SherpaNemoCtcV1],
            worker_version: "0.1.0".to_owned(),
            sherpa_onnx_version: "2.0.3".to_owned(),
            onnxruntime_version: if include_win_crt { "1.25.0" } else { "1.31.0" }.to_owned(),
            min_os: if include_win_crt {
                "windows-11"
            } else {
                "glibc-2.28"
            }
            .to_owned(),
            compiler: "test".to_owned(),
            provider: "cpu".to_owned(),
            enabled_ops: "indic-37-ops".to_owned(),
            compressed_bytes: Some(4_785_686),
            files,
        };
        fs::write(
            dir.join(COMPONENT_MANIFEST_FILENAME),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        manifest
    }

    #[test]
    fn component_manifest_windows_crt_bytes_tamper_and_root_isolation() {
        // Windows-shaped component with CrtRuntimeLibrary DLLs.
        let win_dir = tempdir().unwrap();
        let win_manifest = write_test_component(win_dir.path(), true);
        validate_component_manifest(&win_manifest).unwrap();
        assert_eq!(win_manifest.uncompressed_runtime_bytes(), 10 + 14 + 10 + 12);
        assert_eq!(win_manifest.notices_bytes(), 13 + 11 + 17);
        assert_eq!(win_manifest.compressed_download_bytes(), Some(4_785_686));
        let verified = verify_installed_component(win_dir.path(), &win_manifest).unwrap();
        assert_eq!(verified.manifest, win_manifest);

        // Missing SourceDirections fails validation.
        let mut no_sd = win_manifest.clone();
        no_sd
            .files
            .retain(|m| m.role != ComponentMemberRole::SourceDirections);
        assert!(validate_component_manifest(&no_sd).is_err());

        // Notice marked executable == true fails validation.
        let mut exec_notice = win_manifest.clone();
        exec_notice
            .files
            .iter_mut()
            .find(|m| m.role == ComponentMemberRole::License)
            .unwrap()
            .executable = true;
        assert!(validate_component_manifest(&exec_notice).is_err());

        // Disallowed subdirectory fails validation.
        let mut bad_sub = win_manifest.clone();
        bad_sub.files.push(ComponentMember {
            role: ComponentMemberRole::ThirdPartyNotices,
            path: "bin/extra.txt".to_owned(),
            bytes: 4,
            sha256: hex_sha('f'),
            executable: false,
        });
        assert!(validate_component_manifest(&bad_sub).is_err());

        // Undeclared extra DLL fails on-disk verification.
        fs::write(win_dir.path().join("rogue.dll"), b"evil").unwrap();
        assert!(verify_installed_component(win_dir.path(), &win_manifest).is_err());
        fs::remove_file(win_dir.path().join("rogue.dll")).unwrap();

        // Unexpected empty subdirectory fails on-disk verification.
        fs::create_dir(win_dir.path().join("empty_sub")).unwrap();
        assert!(verify_installed_component(win_dir.path(), &win_manifest).is_err());
        fs::remove_dir(win_dir.path().join("empty_sub")).unwrap();

        // 1-byte tampered runtime binary fails verification.
        fs::write(win_dir.path().join("onnxruntime.dll"), b"ort-shared-liX").unwrap();
        assert!(verify_installed_component(win_dir.path(), &win_manifest).is_err());
        fs::write(win_dir.path().join("onnxruntime.dll"), b"ort-shared-lib").unwrap();
        verify_installed_component(win_dir.path(), &win_manifest).unwrap();

        // Oversized component-manifest.json fails verification.
        fs::write(
            win_dir.path().join(COMPONENT_MANIFEST_FILENAME),
            vec![b' '; (MAX_COMPONENT_MANIFEST_BYTES as usize) + 1],
        )
        .unwrap();
        assert!(verify_installed_component(win_dir.path(), &win_manifest).is_err());

        // Root disjointness with spaces + overlap refusals.
        let parent = tempdir().unwrap();
        let comp_space = parent.path().join("installed component dir");
        let model_space = parent.path().join("model cache dir");
        let child_inside = comp_space.join("nested");
        fs::create_dir_all(&child_inside).unwrap();
        fs::create_dir_all(&model_space).unwrap();
        verify_disjoint_roots(&comp_space, &model_space).unwrap();
        assert!(verify_disjoint_roots(&comp_space, &comp_space).is_err());
        assert!(verify_disjoint_roots(&comp_space, &child_inside).is_err());
        assert!(verify_disjoint_roots(&child_inside, &comp_space).is_err());

        // Unix-specific non-executable worker & symlink rejections.
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            let unix_dir = tempdir().unwrap();
            let unix_manifest = write_test_component(unix_dir.path(), false);
            verify_installed_component(unix_dir.path(), &unix_manifest).unwrap();

            // Strip execute bit on worker.
            let wpath = unix_dir.path().join("solstone-speech-worker");
            let mut perms = fs::metadata(&wpath).unwrap().permissions();
            perms.set_mode(0o644);
            fs::set_permissions(&wpath, perms).unwrap();
            assert!(verify_installed_component(unix_dir.path(), &unix_manifest).is_err());

            // Symlinked component root fails verify_installed_component and verify_disjoint_roots.
            let link_root = parent.path().join("comp_symlink");
            symlink(unix_dir.path(), &link_root).unwrap();
            assert!(verify_installed_component(&link_root, &unix_manifest).is_err());
            assert!(verify_disjoint_roots(&link_root, &model_space).is_err());
        }
    }

    #[test]
    fn build_command_strips_ambient_loader_and_path_env() {
        let dir = tempdir().unwrap();
        let manifest = write_test_component(dir.path(), cfg!(windows));
        let verified = verify_installed_component(dir.path(), &manifest).unwrap();
        let cmd = SpeechWorkerClient::build_command(&verified);

        assert_eq!(cmd.get_program(), verified.worker_executable.as_os_str());
        assert_eq!(cmd.get_current_dir(), Some(verified.root.as_path()));
        assert_eq!(cmd.get_args().count(), 0);

        let envs: BTreeMap<String, Option<String>> = cmd
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|s| s.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert_eq!(
            envs.get("ORT_DISABLE_TELEMETRY").and_then(|v| v.as_deref()),
            Some("1")
        );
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
            assert!(
                !envs.contains_key(forbidden),
                "forbidden env {forbidden} present in worker command"
            );
        }
        #[cfg(windows)]
        {
            if std::env::var_os("SystemRoot").is_some() {
                assert!(envs.contains_key("SystemRoot"));
            }
        }
    }

    #[test]
    fn transducer_open_request_roles_are_closed_per_adapter() {
        let transducer_members = || {
            vec![
                ModelMember {
                    role: ModelRole::EncoderGraph,
                    filename: "encoder.int8.onnx".to_owned(),
                    size_bytes: 1_649_504,
                    sha256: hex_sha('1'),
                },
                ModelMember {
                    role: ModelRole::ExternalWeights,
                    filename: "encoder.int8.weights".to_owned(),
                    size_bytes: 650_874_624,
                    sha256: hex_sha('2'),
                },
                ModelMember {
                    role: ModelRole::DecoderGraph,
                    filename: "decoder.onnx".to_owned(),
                    size_bytes: 31_505_103,
                    sha256: hex_sha('3'),
                },
                ModelMember {
                    role: ModelRole::JoinerGraph,
                    filename: "joiner.onnx".to_owned(),
                    size_bytes: 9_520_292,
                    sha256: hex_sha('4'),
                },
                ModelMember {
                    role: ModelRole::Tokens,
                    filename: "tokens.txt".to_owned(),
                    size_bytes: 31_888,
                    sha256: hex_sha('5'),
                },
            ]
        };

        for adapter in [
            AdapterKind::SherpaNemoTransducerV1,
            AdapterKind::SherpaZipformerTransducerV1,
        ] {
            let mut req = OpenRequest {
                adapter,
                profile_id: "pathumma-0.6b-ext2-r1-th".to_owned(),
                max_window_samples: 480_000,
                expected_vocab_size: Some(2048),
                expected_subsampling_factor: Some(8),
                members: transducer_members(),
                ..sample_open()
            };
            validate_open_request(&req).expect("valid 5-member transducer request");

            // 4-member transducer without external_weights is also valid.
            let mut no_weights = req.clone();
            no_weights
                .members
                .retain(|m| m.role != ModelRole::ExternalWeights);
            validate_open_request(&no_weights).expect("4-member inline transducer valid");

            // Missing joiner fails closed.
            let mut missing_joiner = req.clone();
            missing_joiner
                .members
                .retain(|m| m.role != ModelRole::JoinerGraph);
            assert!(validate_open_request(&missing_joiner).is_err());

            // Missing decoder fails closed.
            let mut missing_decoder = req.clone();
            missing_decoder
                .members
                .retain(|m| m.role != ModelRole::DecoderGraph);
            assert!(validate_open_request(&missing_decoder).is_err());

            // Duplicate encoder fails closed.
            let mut dup_encoder = req.clone();
            dup_encoder.members.push(ModelMember {
                role: ModelRole::EncoderGraph,
                filename: "encoder2.onnx".to_owned(),
                size_bytes: 128,
                sha256: hex_sha('6'),
            });
            assert!(validate_open_request(&dup_encoder).is_err());

            // >1 ExternalWeights fails closed.
            let mut dup_weights = req.clone();
            dup_weights.members.push(ModelMember {
                role: ModelRole::ExternalWeights,
                filename: "weights2.bin".to_owned(),
                size_bytes: 128,
                sha256: hex_sha('7'),
            });
            assert!(validate_open_request(&dup_weights).is_err());

            // Mixing CTC Graph role into transducer fails closed.
            req.members.push(ModelMember {
                role: ModelRole::Graph,
                filename: "extra.onnx".to_owned(),
                size_bytes: 128,
                sha256: hex_sha('8'),
            });
            assert!(validate_open_request(&req).is_err());
        }

        // CTC rejects stray transducer roles (never silently ignored).
        for stray_role in [
            ModelRole::EncoderGraph,
            ModelRole::DecoderGraph,
            ModelRole::JoinerGraph,
        ] {
            let mut ctc = sample_open();
            ctc.members.push(ModelMember {
                role: stray_role,
                filename: "stray.onnx".to_owned(),
                size_bytes: 128,
                sha256: hex_sha('e'),
            });
            assert!(validate_open_request(&ctc).is_err());
        }
    }

    #[test]
    fn adapter_routed_onnx_metadata_and_contrib_domain_checks() {
        let empty_ext = BTreeMap::new();
        let make_summary = |meta: &[(&str, &str)]| {
            let bytes = encode_model(Some(&[]), &[("", 17)], meta);
            inspect_and_verify_onnx_graph(&bytes, &empty_ext).unwrap()
        };

        // NeMo transducer: encoder carries vocab_size + subsampling_factor + model_type;
        // decoder/joiner carry empty metadata {}.
        let nemo_enc = make_summary(&[
            ("vocab_size", "2048"),
            ("subsampling_factor", "8"),
            ("model_type", "EncDecRNNTBPEModel"),
        ]);
        let empty_meta = make_summary(&[]);
        verify_adapter_graph_metadata(
            AdapterKind::SherpaNemoTransducerV1,
            ModelRole::EncoderGraph,
            &nemo_enc,
            Some(2048),
            Some(8),
        )
        .unwrap();
        verify_adapter_graph_metadata(
            AdapterKind::SherpaNemoTransducerV1,
            ModelRole::DecoderGraph,
            &empty_meta,
            Some(2048),
            Some(8),
        )
        .unwrap();
        verify_adapter_graph_metadata(
            AdapterKind::SherpaNemoTransducerV1,
            ModelRole::JoinerGraph,
            &empty_meta,
            Some(2048),
            Some(8),
        )
        .unwrap();
        // Absent vocab_size on NeMo encoder fails when expected_vocab_size is Some.
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaNemoTransducerV1,
                ModelRole::EncoderGraph,
                &empty_meta,
                Some(2048),
                Some(8),
            )
            .is_err()
        );
        // Contradictory model_type on NeMo encoder fails.
        let bad_nemo = make_summary(&[
            ("vocab_size", "2048"),
            ("subsampling_factor", "8"),
            ("model_type", "zipformer2"),
        ]);
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaNemoTransducerV1,
                ModelRole::EncoderGraph,
                &bad_nemo,
                Some(2048),
                Some(8),
            )
            .is_err()
        );

        // Zipformer transducer: encoder carries model_type=zipformer2 (no vocab_size),
        // decoder carries vocab_size=5000.
        let zip_enc = make_summary(&[("model_type", "zipformer2")]);
        let zip_dec = make_summary(&[("vocab_size", "5000"), ("context_size", "2")]);
        verify_adapter_graph_metadata(
            AdapterKind::SherpaZipformerTransducerV1,
            ModelRole::EncoderGraph,
            &zip_enc,
            Some(5000),
            None,
        )
        .unwrap();
        verify_adapter_graph_metadata(
            AdapterKind::SherpaZipformerTransducerV1,
            ModelRole::DecoderGraph,
            &zip_dec,
            Some(5000),
            None,
        )
        .unwrap();
        verify_adapter_graph_metadata(
            AdapterKind::SherpaZipformerTransducerV1,
            ModelRole::JoinerGraph,
            &empty_meta,
            Some(5000),
            None,
        )
        .unwrap();
        // Missing vocab_size on Zipformer decoder fails when expected_vocab_size is Some.
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaZipformerTransducerV1,
                ModelRole::DecoderGraph,
                &empty_meta,
                Some(5000),
                None,
            )
            .is_err()
        );
        // Contradictory model_type on Zipformer encoder fails.
        let bad_zip = make_summary(&[("model_type", "EncDecRNNTBPEModel")]);
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaZipformerTransducerV1,
                ModelRole::EncoderGraph,
                &bad_zip,
                Some(5000),
                None,
            )
            .is_err()
        );
        // Mismatched (adapter, role) fails closed.
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaNemoCtcV1,
                ModelRole::EncoderGraph,
                &nemo_enc,
                Some(2048),
                Some(8),
            )
            .is_err()
        );
        // Contrib op domain (e.g. com.microsoft::DynamicQuantizeLSTM) rejected pre-ORT.
        let contrib = encode_model(Some(&[]), &[("", 17), ("com.microsoft", 1)], &[]);
        assert!(inspect_and_verify_onnx_graph(&contrib, &empty_ext).is_err());
    }

    #[test]
    fn double_bare_sentencepiece_space_preserves_token_onset_and_real_mismatch_falls_back() {
        // Real FLEURS Thai mixed-English shape: raw_text contains double ASCII space ("ina  fern")
        // from adjacent bare "▁" + "▁f". Must normalize to single space and keep TokenOnset.
        let tokens: Vec<String> = ["▁in", "a", "▁", "▁f", "er", "n"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let ts = [0.10_f32, 0.18, 0.24, 0.30, 0.38, 0.46];
        let payload = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaNemoTransducerV1,
            "ina  fern",
            &tokens,
            &ts,
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(payload.precision, NativePrecision::TokenOnset);
        assert_eq!(payload.text, "ina fern");
        assert_eq!(payload.fragments.len(), 5);
        validate_decode_payload(&payload, 16_000).unwrap();

        // Negative twin: a genuine word omission/mismatch between raw_text and tokens still
        // falls back to WindowOnly rather than masking content divergence.
        let mismatch = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaNemoTransducerV1,
            "ina fern extra",
            &tokens,
            &ts,
            &[],
            16_000,
        )
        .unwrap();
        assert_eq!(mismatch.precision, NativePrecision::WindowOnly);
        assert_eq!(mismatch.text, "ina fern extra");
    }

    fn encode_tensor_dim(dim_value: Option<u64>, dim_param: Option<&str>) -> Vec<u8> {
        let mut d = Vec::new();
        if let Some(v) = dim_value {
            encode_varint_field(1, v, &mut d);
        }
        if let Some(p) = dim_param {
            encode_len_field(2, p.as_bytes(), &mut d);
        }
        d
    }

    fn encode_tensor_output_value_info(
        name: &str,
        dims: &[(Option<u64>, Option<&str>)],
    ) -> Vec<u8> {
        let mut shape = Vec::new();
        for &(v, p) in dims {
            encode_len_field(1, &encode_tensor_dim(v, p), &mut shape);
        }
        let mut tensor_type = Vec::new();
        encode_varint_field(1, 1, &mut tensor_type); // elem_type = FLOAT
        encode_len_field(2, &shape, &mut tensor_type);
        let mut type_proto = Vec::new();
        encode_len_field(1, &tensor_type, &mut type_proto);
        let mut vi = Vec::new();
        encode_len_field(1, name.as_bytes(), &mut vi);
        encode_len_field(2, &type_proto, &mut vi);
        vi
    }

    fn encode_non_tensor_output_value_info(name: &str) -> Vec<u8> {
        // TypeProto with field 4 (sequence_type) instead of field 1 (tensor_type).
        let mut type_proto = Vec::new();
        encode_len_field(4, &[0x08, 0x01], &mut type_proto);
        let mut vi = Vec::new();
        encode_len_field(1, name.as_bytes(), &mut vi);
        encode_len_field(2, &type_proto, &mut vi);
        vi
    }

    #[test]
    fn omnilingual_ctc_wire_contract_roles_rank3_onnx_and_starter_bounded_nfc() {
        // 1. Wire casing and WindowOnly downgrade policy.
        assert_eq!(
            serde_json::to_string(&AdapterKind::SherpaOmnilingualCtcV1).unwrap(),
            "\"sherpa-omnilingual-ctc-v1\""
        );
        assert_eq!(
            AdapterKind::SherpaOmnilingualCtcV1.as_str(),
            "sherpa-omnilingual-ctc-v1"
        );
        assert!(!AdapterKind::SherpaOmnilingualCtcV1.is_transducer());
        assert!(AdapterKind::SherpaNemoCtcV1.allows_window_only_downgrade());
        assert!(!AdapterKind::SherpaNemoTransducerV1.allows_window_only_downgrade());
        assert!(!AdapterKind::SherpaZipformerTransducerV1.allows_window_only_downgrade());
        assert!(!AdapterKind::SherpaOmnilingualCtcV1.allows_window_only_downgrade());

        // 2. OpenRequest role-cardinality positive + negative twins.
        let mut omni_open = sample_open();
        omni_open.adapter = AdapterKind::SherpaOmnilingualCtcV1;
        omni_open.profile_id = "nara-sar-ext2-r1-my".to_owned();
        omni_open.max_window_samples = 160_000;
        omni_open.expected_vocab_size = Some(9865);
        omni_open.expected_subsampling_factor = None;
        validate_open_request(&omni_open).unwrap();

        let mut no_graph = omni_open.clone();
        no_graph.members.retain(|m| m.role != ModelRole::Graph);
        assert!(validate_open_request(&no_graph).is_err());

        let mut with_enc = omni_open.clone();
        with_enc.members[0].role = ModelRole::EncoderGraph;
        assert!(validate_open_request(&with_enc).is_err());

        let mut two_weights = omni_open.clone();
        two_weights.members.push(ModelMember {
            role: ModelRole::ExternalWeights,
            filename: "extra.weights".to_owned(),
            size_bytes: 64,
            sha256: hex_sha('f'),
        });
        assert!(validate_open_request(&two_weights).is_err());

        // Hard 10-second (160_000-sample) ceiling enforced at OpenRequest validation for omnilingual CTC.
        let mut over_10s = omni_open.clone();
        over_10s.max_window_samples = 160_001;
        assert!(validate_open_request(&over_10s).is_err());
        assert_eq!(
            AdapterKind::SherpaOmnilingualCtcV1.max_window_samples_upper_bound(),
            160_000
        );

        // 3. ONNX primary_output_shape parsing & unconditional rank-3 guard.
        let empty_ext = BTreeMap::new();
        let make_graph_with_outputs = |outputs: &[Vec<u8>]| {
            let mut g = Vec::new();
            for o in outputs {
                encode_len_field(12, o, &mut g);
            }
            g
        };

        // Valid rank-3 [1, frames, 9865] with quantizer-only metadata passes with Some(9865) and None.
        let ok_g = make_graph_with_outputs(&[encode_tensor_output_value_info(
            "logits",
            &[(Some(1), None), (None, Some("frames")), (Some(9865), None)],
        )]);
        let ok_model = encode_model(
            Some(&ok_g),
            &[("", 17)],
            &[("onnx.infer", "onnxruntime.quant")],
        );
        let ok_sum = inspect_and_verify_onnx_graph(&ok_model, &empty_ext).unwrap();
        assert_eq!(
            ok_sum.primary_output_shape,
            Some(vec![Some(1), None, Some(9865)])
        );
        verify_adapter_graph_metadata(
            AdapterKind::SherpaOmnilingualCtcV1,
            ModelRole::Graph,
            &ok_sum,
            Some(9865),
            None,
        )
        .unwrap();
        verify_adapter_graph_metadata(
            AdapterKind::SherpaOmnilingualCtcV1,
            ModelRole::Graph,
            &ok_sum,
            None,
            None,
        )
        .unwrap();

        // Wrong vocab (10288 vs 9865) fails closed.
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaOmnilingualCtcV1,
                ModelRole::Graph,
                &ok_sum,
                Some(10288),
                None,
            )
            .is_err()
        );

        // Wrong graph role (EncoderGraph) fails closed.
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaOmnilingualCtcV1,
                ModelRole::EncoderGraph,
                &ok_sum,
                Some(9865),
                None,
            )
            .is_err()
        );

        // Rank-1 [9865], Rank-2 [1, 9865], Rank-4 [1, frames, 10288, 9865], and dynamic dims[2]
        // ALL fail closed even when expected_vocab_size == None!
        for bad_dims in [
            vec![(Some(9865), None)],
            vec![(Some(1), None), (Some(9865), None)],
            vec![
                (Some(1), None),
                (None, Some("frames")),
                (Some(10288), None),
                (Some(9865), None),
            ],
            vec![
                (Some(1), None),
                (None, Some("frames")),
                (None, Some("vocab")),
            ],
        ] {
            let g =
                make_graph_with_outputs(&[encode_tensor_output_value_info("logits", &bad_dims)]);
            let m = encode_model(Some(&g), &[("", 17)], &[]);
            let sum = inspect_and_verify_onnx_graph(&m, &empty_ext).unwrap();
            for exp in [Some(9865), None] {
                assert!(
                    verify_adapter_graph_metadata(
                        AdapterKind::SherpaOmnilingualCtcV1,
                        ModelRole::Graph,
                        &sum,
                        exp,
                        None,
                    )
                    .is_err(),
                    "bad_dims={bad_dims:?} exp={exp:?} must fail closed"
                );
            }
        }

        // Missing output[0] fails closed even when expected_vocab_size == None.
        let no_out_model = encode_model(Some(&[]), &[("", 17)], &[]);
        let no_out_sum = inspect_and_verify_onnx_graph(&no_out_model, &empty_ext).unwrap();
        assert_eq!(no_out_sum.primary_output_shape, None);
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaOmnilingualCtcV1,
                ModelRole::Graph,
                &no_out_sum,
                None,
                None,
            )
            .is_err()
        );

        // Non-tensor output[0] followed by valid rank-3 output[1] must NOT fall through.
        let fallback_g = make_graph_with_outputs(&[
            encode_non_tensor_output_value_info("bad0"),
            encode_tensor_output_value_info(
                "logits",
                &[(Some(1), None), (None, Some("frames")), (Some(9865), None)],
            ),
        ]);
        let fallback_sum = inspect_and_verify_onnx_graph(
            &encode_model(Some(&fallback_g), &[("", 17)], &[]),
            &empty_ext,
        )
        .unwrap();
        assert_eq!(fallback_sum.primary_output_shape, None);
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaOmnilingualCtcV1,
                ModelRole::Graph,
                &fallback_sum,
                Some(9865),
                None,
            )
            .is_err()
        );

        // Subgraph output at depth 1 must NOT populate top-level primary_output_shape.
        let mut sub_attr = Vec::new();
        encode_len_field(6, &ok_g, &mut sub_attr);
        let mut if_node = Vec::new();
        encode_len_field(5, &sub_attr, &mut if_node);
        let mut outer_g = Vec::new();
        encode_len_field(1, &if_node, &mut outer_g);
        let sub_sum = inspect_and_verify_onnx_graph(
            &encode_model(Some(&outer_g), &[("", 17)], &[]),
            &empty_ext,
        )
        .unwrap();
        assert_eq!(sub_sum.primary_output_shape, None);

        // Malformed Dimension (both dim_value + dim_param including empty dim_param, dim_value == 0, negative int64) rejected at inspect.
        for bad_dim in [
            (Some(9865), Some("vocab")),
            (Some(9865), Some("")),
            (Some(0), None),
            (Some(u64::MAX), None),
        ] {
            let g =
                make_graph_with_outputs(&[encode_tensor_output_value_info("logits", &[bad_dim])]);
            assert!(
                inspect_and_verify_onnx_graph(
                    &encode_model(Some(&g), &[("", 17)], &[]),
                    &empty_ext
                )
                .is_err()
            );
        }

        // Contradictory or non-numeric metadata["vocab_size"] or metadata["model_type"] fails closed
        // even when expected_vocab_size == None.
        for bad_vocab_str in ["10288", "not-a-number"] {
            let bad_meta_vocab = inspect_and_verify_onnx_graph(
                &encode_model(Some(&ok_g), &[("", 17)], &[("vocab_size", bad_vocab_str)]),
                &empty_ext,
            )
            .unwrap();
            for exp in [Some(9865), None] {
                assert!(
                    verify_adapter_graph_metadata(
                        AdapterKind::SherpaOmnilingualCtcV1,
                        ModelRole::Graph,
                        &bad_meta_vocab,
                        exp,
                        None,
                    )
                    .is_err(),
                    "metadata vocab_size={bad_vocab_str:?} exp={exp:?} must fail closed"
                );
            }
        }
        let bad_meta_type = inspect_and_verify_onnx_graph(
            &encode_model(Some(&ok_g), &[("", 17)], &[("model_type", "nemo_ctc")]),
            &empty_ext,
        )
        .unwrap();
        assert!(
            verify_adapter_graph_metadata(
                AdapterKind::SherpaOmnilingualCtcV1,
                ModelRole::Graph,
                &bad_meta_type,
                Some(9865),
                None,
            )
            .is_err()
        );

        // 4. Starter-bounded UAX #15 NFC merge across multi-mark Myanmar CTC & non-starter triples.
        for (raw, toks) in [
            // Real non-starter-bridged triple from nara-sar vocab: CCC(0329)=220 < CCC(0306)=230,
            // pairwise NFC, yet whole triple composes to U+012D + U+0329.
            ("i\u{0329}\u{0306}", vec!["i", "\u{0329}", "\u{0306}"]),
            // 3-mark Myanmar cascade: CCC 9, 9, 7 -> reorders U+1037 ahead of both U+103A.
            (
                "\u{1000}\u{103A}\u{103A}\u{1037}",
                vec!["\u{1000}", "\u{103A}", "\u{103A}", "\u{1037}"],
            ),
            // Myanmar asat + virama + dot-below (CCC 9, 9, 7).
            (
                "\u{1000}\u{103A}\u{1039}\u{1037}",
                vec!["\u{1000}", "\u{103A}", "\u{1039}", "\u{1037}"],
            ),
            // Character-level Burmese + literal space ID 4 + double space + <unk> + genuine Latin.
            (
                "\u{1019}\u{103C}\u{1014}\u{103A}  <unk>Atlas",
                vec![
                    "\u{1019}", "\u{103C}", "\u{1014}", "\u{103A}", " ", " ", "<unk>", "A", "t",
                    "l", "a", "s",
                ],
            ),
        ] {
            let owned: Vec<String> = toks.into_iter().map(str::to_owned).collect();
            let ts: Vec<f32> = (0..owned.len()).map(|i| 0.04 + i as f32 * 0.02).collect();
            let out = normalize_sherpa_output_for_adapter(
                AdapterKind::SherpaOmnilingualCtcV1,
                raw,
                &owned,
                &ts,
                &[],
                16_000,
            )
            .unwrap();
            assert_eq!(out.precision, NativePrecision::TokenOnset, "raw={raw:?}");
            validate_decode_payload(&out, 16_000).unwrap();
        }
    }

    #[test]
    fn v3_wire_backward_compatibility_and_deny_unknown_fields() {
        // 1. Default OpenRequest omits both new optional fields so published v1-v3
        //    workers (compiled with deny_unknown_fields) receive identical JSON keys.
        let open = sample_open();
        let serialized = serde_json::to_value(&open).unwrap();
        let obj = serialized.as_object().unwrap();
        assert!(!obj.contains_key("memory_profile"));
        assert!(!obj.contains_key("language_tag"));

        // 2. Independently authored pre-change v3 JSON literals lacking the new fields
        //    deserialize cleanly and pass validation.
        let gen_dir = abs_test_dir();
        let legacy_open_json = serde_json::json!({
            "protocol_version": 1,
            "helper_protocol": "speech-worker-v1",
            "profile_id": "indic-600m-ext2-r1-te",
            "generation_id": hex_sha('9'),
            "adapter": "sherpa-nemo-ctc-v1",
            "generation_dir": gen_dir,
            "members": [
                {
                    "role": "graph",
                    "filename": "te.int8.onnx",
                    "size_bytes": 1971905,
                    "sha256": hex_sha('a')
                },
                {
                    "role": "external_weights",
                    "filename": "indic-conformer-600m.int8.weights",
                    "size_bytes": 656665408,
                    "sha256": hex_sha('b')
                },
                {
                    "role": "tokens",
                    "filename": "tokens.txt",
                    "size_bytes": 68875,
                    "sha256": hex_sha('c')
                }
            ],
            "num_threads": 4,
            "sample_rate": 16000,
            "max_window_samples": 240000,
            "expected_vocab_size": 5633,
            "expected_subsampling_factor": 8
        });
        let parsed_open: OpenRequest = serde_json::from_value(legacy_open_json.clone()).unwrap();
        assert_eq!(parsed_open.memory_profile, None);
        assert_eq!(parsed_open.language_tag, None);
        validate_open_request(&parsed_open).unwrap();

        let legacy_ready_json = serde_json::json!({
            "protocol_version": 1,
            "helper_protocol": "speech-worker-v1",
            "profile_id": "indic-600m-ext2-r1-te",
            "generation_id": hex_sha('9'),
            "adapter": "sherpa-nemo-ctc-v1",
            "worker_version": "0.1.0",
            "worker_sha256": hex_sha('1'),
            "sherpa_version": "e08581f0079f56b6579d33e36ee4bc92c78fce8f",
            "ort_version": "1.32.0",
            "ort_sha256": hex_sha('2'),
            "provider": "cpu",
            "telemetry_disabled": true,
            "threads": 4,
            "sample_rate": 16000,
            "max_window_samples": 240000,
            "max_output_bytes": 4194304,
            "member_digests": [
                {
                    "role": "graph",
                    "filename": "te.int8.onnx",
                    "size_bytes": 1971905,
                    "sha256": hex_sha('a')
                },
                {
                    "role": "external_weights",
                    "filename": "indic-conformer-600m.int8.weights",
                    "size_bytes": 656665408,
                    "sha256": hex_sha('b')
                },
                {
                    "role": "tokens",
                    "filename": "tokens.txt",
                    "size_bytes": 68875,
                    "sha256": hex_sha('c')
                }
            ],
            "pid": 4242
        });
        let parsed_ready: ReadyResponse =
            serde_json::from_value(legacy_ready_json.clone()).unwrap();
        assert_eq!(parsed_ready.memory_profile, None);
        validate_ready_response(&parsed_open, &parsed_ready).unwrap();

        // 3. Negative twin: unknown fields are still rejected on both structs.
        let mut bad_open = legacy_open_json;
        bad_open
            .as_object_mut()
            .unwrap()
            .insert("unknown_future_field".to_owned(), serde_json::json!(true));
        assert!(serde_json::from_value::<OpenRequest>(bad_open).is_err());

        let mut bad_ready = legacy_ready_json;
        bad_ready
            .as_object_mut()
            .unwrap()
            .insert("unknown_future_field".to_owned(), serde_json::json!(1));
        assert!(serde_json::from_value::<ReadyResponse>(bad_ready).is_err());
    }

    #[test]
    fn memory_profile_serde_resolution_and_ready_validation() {
        // Serde snake_case round-trip and negative twins.
        assert_eq!(
            serde_json::to_value(MemoryProfile::Balanced).unwrap(),
            serde_json::json!("balanced")
        );
        assert_eq!(
            serde_json::to_value(MemoryProfile::LowRam).unwrap(),
            serde_json::json!("low_ram")
        );
        assert_eq!(
            serde_json::from_value::<MemoryProfile>(serde_json::json!("balanced")).unwrap(),
            MemoryProfile::Balanced
        );
        assert_eq!(
            serde_json::from_value::<MemoryProfile>(serde_json::json!("low_ram")).unwrap(),
            MemoryProfile::LowRam
        );
        assert!(serde_json::from_value::<MemoryProfile>(serde_json::json!("low-ram")).is_err());
        assert!(serde_json::from_value::<MemoryProfile>(serde_json::json!("fast")).is_err());

        // Resolution across explicit override, <= 8 GiB threshold, > 8 GiB, zero, and unknown.
        let gib = 1024 * 1024 * 1024u64;
        assert_eq!(
            resolve_memory_profile(Some(MemoryProfile::LowRam), Some(64 * gib)),
            MemoryProfile::LowRam
        );
        assert_eq!(
            resolve_memory_profile(Some(MemoryProfile::Balanced), Some(4 * gib)),
            MemoryProfile::Balanced
        );
        assert_eq!(
            resolve_memory_profile(None, Some(8 * gib)),
            MemoryProfile::LowRam
        );
        assert_eq!(
            resolve_memory_profile(None, Some(4 * gib)),
            MemoryProfile::LowRam
        );
        assert_eq!(
            resolve_memory_profile(None, Some(8 * gib + 1)),
            MemoryProfile::Balanced
        );
        assert_eq!(
            resolve_memory_profile(None, Some(16 * gib)),
            MemoryProfile::Balanced
        );
        assert_eq!(
            resolve_memory_profile(None, Some(0)),
            MemoryProfile::Balanced
        );
        assert_eq!(resolve_memory_profile(None, None), MemoryProfile::Balanced);

        // validate_ready_response across all 6 (open, ready) combinations including auto-detect.
        let open_auto = sample_open();
        let mut ready = sample_ready(&open_auto);
        ready.memory_profile = None;
        validate_ready_response(&open_auto, &ready).unwrap();
        ready.memory_profile = Some(MemoryProfile::Balanced);
        validate_ready_response(&open_auto, &ready).unwrap();
        ready.memory_profile = Some(MemoryProfile::LowRam);
        validate_ready_response(&open_auto, &ready).unwrap();

        let mut open_low = sample_open();
        open_low.memory_profile = Some(MemoryProfile::LowRam);
        ready.memory_profile = Some(MemoryProfile::LowRam);
        validate_ready_response(&open_low, &ready).unwrap();
        ready.memory_profile = Some(MemoryProfile::Balanced);
        assert!(validate_ready_response(&open_low, &ready).is_err());
        ready.memory_profile = None;
        assert!(validate_ready_response(&open_low, &ready).is_err());
    }

    #[test]
    fn cohere_language_tag_allowlist_and_adapter_guards() {
        let mut cohere_req = sample_open();
        cohere_req.adapter = AdapterKind::SherpaCohereV1;
        cohere_req.max_window_samples = 480_000;
        cohere_req.members[0].role = ModelRole::EncoderGraph;
        let mut decoder = cohere_req.members[0].clone();
        decoder.role = ModelRole::DecoderGraph;
        decoder.filename = "decoder.onnx".into();
        let mut alignment = cohere_req.members[2].clone();
        alignment.role = ModelRole::Alignment;
        alignment.filename = "alignment.json".into();
        cohere_req.members.push(decoder);
        cohere_req.members.push(alignment);

        // None remains valid (legacy default).
        cohere_req.language_tag = None;
        validate_open_request(&cohere_req).unwrap();

        // All 14 allowed lowercase ISO tags pass on SherpaCohereV1.
        for tag in COHERE_LANGUAGE_TAGS {
            let mut req = cohere_req.clone();
            req.language_tag = Some(tag.to_owned());
            validate_open_request(&req).unwrap_or_else(|e| panic!("tag {tag} failed: {e}"));
        }

        // Negative twins on SherpaCohereV1 (including upstream sherpa's "auto").
        for bad in ["", "auto", " en ", "EN", "<|en|>", "xx", "en-US", "ko\0"] {
            let mut req = cohere_req.clone();
            req.language_tag = Some(bad.to_owned());
            assert!(
                validate_open_request(&req).is_err(),
                "invalid Cohere language_tag {bad:?} must be rejected"
            );
        }

        // Non-Cohere adapters reject language_tag even when the tag is in the Cohere list.
        let mut ctc_req = sample_open();
        ctc_req.language_tag = Some("en".to_owned());
        assert!(validate_open_request(&ctc_req).is_err());

        let mut omni_req = sample_open();
        omni_req.adapter = AdapterKind::SherpaOmnilingualCtcV1;
        omni_req.max_window_samples = 160_000;
        omni_req.language_tag = Some("en".to_owned());
        assert!(validate_open_request(&omni_req).is_err());

        for adapter in [
            AdapterKind::SherpaNemoTransducerV1,
            AdapterKind::SherpaZipformerTransducerV1,
        ] {
            let mut td_req = sample_open();
            td_req.adapter = adapter;
            td_req.members[0].role = ModelRole::EncoderGraph;
            let mut dec = td_req.members[0].clone();
            dec.role = ModelRole::DecoderGraph;
            dec.filename = "decoder.onnx".into();
            let mut joi = td_req.members[0].clone();
            joi.role = ModelRole::JoinerGraph;
            joi.filename = "joiner.onnx".into();
            td_req.members.push(dec);
            td_req.members.push(joi);
            td_req.language_tag = Some("en".to_owned());
            assert!(validate_open_request(&td_req).is_err());
        }
    }

    #[test]
    fn suppression_is_optional_on_the_wire_and_only_rides_an_empty_window() {
        // A published v1-v3 worker never sends the field.
        let legacy: DecodePayload =
            serde_json::from_str(r#"{"precision":"word_interval","text":"","fragments":[]}"#)
                .unwrap();
        assert_eq!(legacy.suppression, None);
        // `None` serializes exactly as before.
        assert_eq!(
            serde_json::to_string(&legacy).unwrap(),
            r#"{"precision":"word_interval","text":"","fragments":[]}"#
        );
        for (wire, value) in [
            ("silence", Suppression::Silence),
            ("runaway", Suppression::Runaway),
            ("max_tokens", Suppression::MaxTokens),
        ] {
            let json = format!(
                r#"{{"precision":"word_interval","text":"","fragments":[],"suppression":"{wire}"}}"#
            );
            let payload: DecodePayload = serde_json::from_str(&json).unwrap();
            assert_eq!(payload.suppression, Some(value));
            assert_eq!(serde_json::to_string(&payload).unwrap(), json);
            validate_decode_payload(&payload, 16_000).unwrap();
        }
        assert!(
            serde_json::from_str::<DecodePayload>(
                r#"{"precision":"word_interval","text":"","fragments":[],"suppression":"loop"}"#
            )
            .is_err()
        );

        let with_text = DecodePayload {
            precision: NativePrecision::WordInterval,
            text: "hi".to_owned(),
            fragments: vec![DecodedFragment {
                join: "hi".to_owned(),
                start_sample: 0,
                end_sample: 1_600,
                confidence: None,
            }],
            suppression: Some(Suppression::Runaway),
        };
        assert!(validate_decode_payload(&with_text, 16_000).is_err());
    }
}
