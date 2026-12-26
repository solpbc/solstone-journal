// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end subprocess integration tests for dark Burmese omnilingual CTC
//! sessions (`sherpa-omnilingual-ctc-v1`): 3-member `OpenRequest`, 10 s
//! (`160_000`-sample) windowing ceiling, real wire normalization & validation
//! over character-level CTC sequences, doubled-asat seam reconciliation,
//! mixed Myanmar/Latin seam spacing, short `< 400`-sample empty windows,
//! fail-closed `WindowOnly` rejection, retained-predecessor reopening, `v1`
//! pin refusal, shipping dark invariants, and offline embedded `NOTICE.txt`.

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod desktop {
    use std::env;
    use std::fs::{self, OpenOptions};
    use std::io::{self, BufReader, BufWriter, Write};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Instant;

    use solstone_core_journal_config::speech_language::{
        ActiveSpeechLane, OfferState, ReleaseCatalog, RouteTier, catalog_with_journal_pilots,
    };
    use solstone_core_speech_packs::{
        AdapterKind as PackAdapterKind, FamilyDescriptor, HelperProtocol as PackHelperProtocol,
        HostSpeechPackConfig, HostSpeechPackManager, JournalScope, MemberRole,
        NARA_SAR_EXT2_FAMILY_ID, NARA_SAR_EXT2_R1_MY_PROFILE_ID, NARA_SAR_EXT2_R1_NOTICE_BYTES,
        NoticeSource, PackDemand, PackMember, ProfileDescriptor, SpeechPackCatalog,
        SpeechPackPaths,
    };
    use solstone_core_speech_wire::text::normalize_sherpa_output_for_adapter;
    use solstone_core_speech_wire::{
        AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, CloseAck,
        ComponentMember, ComponentMemberRole, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload,
        DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
        HelperProtocol, MessageKind, ModelRole, NativePrecision, OpenRequest, PROTOCOL_VERSION,
        ReadyResponse, SAMPLE_RATE, SpeechComponentManifest, VerifiedMemberDigest,
        read_worker_request_frame, sha256_hex, validate_decode_payload, write_frame,
    };
    use solstone_core_system::speech_routing::{
        COMPILED_HOSTED_SPEECH_CAPABILITIES, GenerationLease, InstalledPackGeneration,
        SpeechComponentPin, VerifiedPackMember, host_speech_component_target,
    };
    use solstone_core_transcribe::test_hooks::{
        SpeechAdapterErrorDto, SpeechAdapterRecognizer, SpeechSpanDto, statements_from_span_dtos,
        transcribe_retained_interval_dtos,
    };
    use tempfile::tempdir;
    use unicode_normalization::is_nfc;

    const MOCK_PREFIX: &str = "burmese-adapter-mock-";
    const EVENTS_FILENAME: &str = "mock-burmese-worker-events.log";

    fn append_event(gen_dir: &str, line: &str) {
        if let Some(parent) = Path::new(gen_dir).parent() {
            let log_path = parent.join(EVENTS_FILENAME);
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log_path) {
                let _ = writeln!(f, "{line}");
                let _ = f.flush();
            }
        }
    }

    fn send_err(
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

    fn detect_mock_scenario() -> Option<String> {
        if env::args_os().len() == 1
            && let Ok(bytes) = fs::read(COMPONENT_MANIFEST_FILENAME)
            && let Ok(manifest) = serde_json::from_slice::<SpeechComponentManifest>(&bytes)
            && let Some(rest) = manifest.component_id.strip_prefix(MOCK_PREFIX)
        {
            return Some(rest.to_owned());
        }
        None
    }

    fn role_tag(role: ModelRole) -> &'static str {
        match role {
            ModelRole::Graph => "graph",
            ModelRole::EncoderGraph => "encoder_graph",
            ModelRole::DecoderGraph => "decoder_graph",
            ModelRole::JoinerGraph => "joiner_graph",
            ModelRole::ExternalWeights => "external_weights",
            ModelRole::Tokens => "tokens",
            ModelRole::Alignment => "alignment",
        }
    }

    /// Normalize raw character-level CTC tokens through the REAL wire normalizer and validator.
    fn normalized_omnilingual_payload(tokens: &[(&str, f32)], samples_len: u32) -> DecodePayload {
        let raw_text: String = tokens.iter().map(|(t, _)| *t).collect();
        let tok_vec: Vec<String> = tokens.iter().map(|(t, _)| (*t).to_owned()).collect();
        let ts_vec: Vec<f32> = tokens.iter().map(|(_, ts)| *ts).collect();
        let payload = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaOmnilingualCtcV1,
            &raw_text,
            &tok_vec,
            &ts_vec,
            &[],
            samples_len,
        )
        .expect("real omnilingual wire normalization");
        validate_decode_payload(&payload, samples_len).expect("real decode payload validation");
        payload
    }

    fn run_mock_worker(scenario: &str) -> ! {
        let manifest: SpeechComponentManifest =
            serde_json::from_slice(&fs::read(COMPONENT_MANIFEST_FILENAME).unwrap()).unwrap();
        let worker_sha = manifest
            .files
            .iter()
            .find(|m| m.role == ComponentMemberRole::WorkerExecutable)
            .unwrap()
            .sha256
            .clone();
        let ort_sha = manifest
            .files
            .iter()
            .find(|m| m.role == ComponentMemberRole::OnnxRuntimeLibrary)
            .unwrap()
            .sha256
            .clone();

        let mut stdin = BufReader::new(io::stdin().lock());
        let mut stdout = BufWriter::new(io::stdout().lock());
        let mut active_profile: Option<String> = None;
        let mut active_max_window: Option<u32> = None;
        let mut active_gen_dir = String::new();
        let mut decode_call_idx: usize = 0;

        loop {
            let frame = match read_worker_request_frame(&mut stdin, active_max_window) {
                Ok(Some(f)) => f,
                Ok(None) => {
                    append_event(&active_gen_dir, "EOF_EXIT");
                    std::process::exit(0);
                }
                Err(err) => {
                    send_err(&mut stdout, None, err.code, false, err.message);
                    std::process::exit(4);
                }
            };

            match frame.kind {
                MessageKind::OpenRequest => {
                    let open: OpenRequest = frame.decode_header().unwrap();
                    active_gen_dir = open.generation_dir.clone();
                    let roles = open
                        .members
                        .iter()
                        .map(|m| format!("{}:{}", role_tag(m.role), m.filename))
                        .collect::<Vec<_>>()
                        .join(",");
                    append_event(
                        &active_gen_dir,
                        &format!(
                            "SPAWN:{}:{}:{:?}:{:?}:{}",
                            open.adapter.as_str(),
                            open.max_window_samples,
                            open.expected_vocab_size,
                            open.expected_subsampling_factor,
                            roles
                        ),
                    );

                    active_profile = Some(open.profile_id.clone());
                    active_max_window = Some(open.max_window_samples);
                    let ready = ReadyResponse {
                        protocol_version: PROTOCOL_VERSION,
                        helper_protocol: open.helper_protocol,
                        profile_id: open.profile_id,
                        generation_id: open.generation_id,
                        adapter: open.adapter,
                        worker_version: manifest.worker_version.clone(),
                        worker_sha256: worker_sha.clone(),
                        sherpa_version: manifest.sherpa_onnx_version.clone(),
                        ort_version: manifest.onnxruntime_version.clone(),
                        ort_sha256: ort_sha.clone(),
                        provider: "cpu".to_owned(),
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
                        pid: std::process::id(),
                    };
                    let rf =
                        Frame::encode_json(MessageKind::ReadyResponse, &ready, Vec::new()).unwrap();
                    write_frame(&mut stdout, &rf, 0).unwrap();
                    let _ = stdout.flush();
                }
                MessageKind::DecodeRequest => {
                    let req: DecodeRequest = frame.decode_header().unwrap();
                    let call = decode_call_idx;
                    decode_call_idx += 1;
                    append_event(
                        &active_gen_dir,
                        &format!("DECODE:{call}:{}", req.samples_len),
                    );

                    let resp_payload = match scenario {
                        "burmese-happy-10s" => match call {
                            // Call 0: 7 s interval -> 1 window <= 160_000 samples,
                            // includes 3-mark non-NFC CTC cascade (U+103A, U+103A, U+1037).
                            0 => normalized_omnilingual_payload(
                                &[
                                    ("မ", 0.40),
                                    ("ြ", 0.42),
                                    ("န", 0.44),
                                    ("\u{103A}", 0.46),
                                    ("မ", 0.48),
                                    ("ာ", 0.50),
                                    (" ", 0.60),
                                    ("က", 0.70),
                                    ("\u{103A}", 0.72),
                                    ("\u{103A}", 0.74),
                                    ("\u{1037}", 0.76),
                                ],
                                req.samples_len,
                            ),
                            // Calls 1 & 2: 16 s interval -> [0..10.0s] and [8.5..16.0s], cut at 9.25s.
                            // Synthetic doubled-asat seam around 9.25s must reconcile cleanly to ကြောင်း!
                            1 => normalized_omnilingual_payload(
                                &[
                                    ("ဒ", 8.70),
                                    ("ီ", 8.74),
                                    ("အ", 8.90),
                                    ("က", 9.04),
                                    ("ြ", 9.06),
                                    ("ေ", 9.08),
                                    ("ာ", 9.10),
                                    ("င", 9.16),
                                    ("်", 9.22),
                                    ("း", 9.28),
                                ],
                                req.samples_len,
                            ),
                            2 => normalized_omnilingual_payload(
                                &[
                                    ("အ", 0.42),
                                    ("က", 0.56),
                                    ("ြ", 0.58),
                                    ("ေ", 0.60),
                                    ("ာ", 0.62),
                                    ("င", 0.68),
                                    ("်", 0.74),
                                    ("း", 0.80),
                                    ("သ", 1.40),
                                    ("ေ", 1.42),
                                    ("ာ", 1.44),
                                    ("တ", 1.80),
                                ],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[("မ", 0.20), ("ြ", 0.22), ("န", 0.24), ("်", 0.26)],
                                req.samples_len,
                            ),
                        },
                        "burmese-my-my-fallback" => match call {
                            0 => normalized_omnilingual_payload(
                                &[
                                    ("မ", 2.00),
                                    ("ြ", 2.02),
                                    ("န", 2.04),
                                    ("်", 2.06),
                                    ("မ", 2.08),
                                    ("ာ", 2.10),
                                ],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[("ဘ", 2.00), ("ာ", 2.02), ("သ", 2.04), ("ာ", 2.06)],
                                req.samples_len,
                            ),
                        },
                        "burmese-my-to-latin" => match call {
                            0 => normalized_omnilingual_payload(
                                &[
                                    ("မ", 2.00),
                                    ("ြ", 2.02),
                                    ("န", 2.04),
                                    ("်", 2.06),
                                    ("မ", 2.08),
                                    ("ာ", 2.10),
                                ],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[("U", 2.00), ("S", 2.02), ("G", 2.04), ("S", 2.06)],
                                req.samples_len,
                            ),
                        },
                        "burmese-latin-to-my" => match call {
                            0 => normalized_omnilingual_payload(
                                &[
                                    ("A", 2.00),
                                    ("p", 2.02),
                                    ("p", 2.04),
                                    ("l", 2.06),
                                    ("e", 2.08),
                                ],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[
                                    ("မ", 2.00),
                                    ("ြ", 2.02),
                                    ("န", 2.04),
                                    ("်", 2.06),
                                    ("မ", 2.08),
                                    ("ာ", 2.10),
                                ],
                                req.samples_len,
                            ),
                        },
                        "burmese-latin-to-latin" => match call {
                            0 => normalized_omnilingual_payload(
                                &[("U", 2.00), ("S", 2.02), ("G", 2.04), ("S", 2.06)],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[
                                    ("A", 2.00),
                                    ("p", 2.02),
                                    ("p", 2.04),
                                    ("l", 2.06),
                                    ("e", 2.08),
                                ],
                                req.samples_len,
                            ),
                        },
                        "burmese-latin-to-punc" => match call {
                            0 => normalized_omnilingual_payload(
                                &[("U", 2.00), ("S", 2.02), ("G", 2.04), ("S", 2.06)],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(&[("။", 2.00)], req.samples_len),
                        },
                        "burmese-inter-interval-my" => match call {
                            0 => normalized_omnilingual_payload(
                                &[
                                    ("မ", 0.10),
                                    ("ြ", 0.12),
                                    ("န", 0.14),
                                    ("်", 0.16),
                                    ("မ", 0.18),
                                    ("ာ", 0.20),
                                ],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[("ဘ", 0.10), ("ာ", 0.12), ("သ", 0.14), ("ာ", 0.16)],
                                req.samples_len,
                            ),
                        },
                        "burmese-inter-interval-latin" => match call {
                            0 => normalized_omnilingual_payload(
                                &[("U", 0.10), ("S", 0.12), ("G", 0.14), ("S", 0.16)],
                                req.samples_len,
                            ),
                            _ => normalized_omnilingual_payload(
                                &[
                                    ("A", 0.10),
                                    ("p", 0.12),
                                    ("p", 0.14),
                                    ("l", 0.16),
                                    ("e", 0.18),
                                ],
                                req.samples_len,
                            ),
                        },
                        "burmese-short-empty-latin" => {
                            if req.samples_len < 400 {
                                normalized_omnilingual_payload(&[], req.samples_len)
                            } else if call == 1 {
                                normalized_omnilingual_payload(
                                    &[("U", 0.10), ("S", 0.12), ("G", 0.14), ("S", 0.16)],
                                    req.samples_len,
                                )
                            } else {
                                normalized_omnilingual_payload(
                                    &[
                                        ("A", 0.10),
                                        ("p", 0.12),
                                        ("p", 0.14),
                                        ("l", 0.16),
                                        ("e", 0.18),
                                    ],
                                    req.samples_len,
                                )
                            }
                        }
                        "burmese-short-empty-my" => {
                            if req.samples_len < 400 {
                                normalized_omnilingual_payload(&[], req.samples_len)
                            } else if call == 1 {
                                normalized_omnilingual_payload(
                                    &[
                                        ("မ", 0.10),
                                        ("ြ", 0.12),
                                        ("န", 0.14),
                                        ("်", 0.16),
                                        ("မ", 0.18),
                                        ("ာ", 0.20),
                                    ],
                                    req.samples_len,
                                )
                            } else {
                                normalized_omnilingual_payload(
                                    &[("ဘ", 0.10), ("ာ", 0.12), ("သ", 0.14), ("ာ", 0.16)],
                                    req.samples_len,
                                )
                            }
                        }
                        "burmese-window-only" => DecodePayload {
                            precision: NativePrecision::WindowOnly,
                            text: "မြန်မာ".to_owned(),
                            fragments: vec![DecodedFragment {
                                join: "မြန်မာ".to_owned(),
                                start_sample: 0,
                                end_sample: req.samples_len,
                                confidence: None,
                            }],
                        },
                        "v1-ctc-only" => DecodePayload {
                            precision: NativePrecision::TokenOnset,
                            text: "నష్టం".to_owned(),
                            fragments: vec![DecodedFragment {
                                join: "నష్టం".to_owned(),
                                start_sample: 8000,
                                end_sample: 8000,
                                confidence: None,
                            }],
                        },
                        _ => normalized_omnilingual_payload(&[("မ", 0.20)], req.samples_len),
                    };

                    let body = serde_json::to_vec(&resp_payload).unwrap();
                    let hdr = DecodeResponseHeader {
                        request_id: req.request_id,
                        profile_id: active_profile.clone().unwrap(),
                        audio_sha256: req.audio_sha256,
                        samples_len: req.samples_len,
                        elapsed_ms: 1,
                    };
                    let rf = Frame::encode_json(MessageKind::DecodeResponse, &hdr, body).unwrap();
                    write_frame(&mut stdout, &rf, DEFAULT_MAX_OUTPUT_BYTES).unwrap();
                    let _ = stdout.flush();
                }
                MessageKind::CloseRequest => {
                    append_event(&active_gen_dir, "CLOSE_REQUEST");
                    let ack = Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new())
                        .unwrap();
                    let _ = write_frame(&mut stdout, &ack, 0);
                    let _ = stdout.flush();
                    append_event(&active_gen_dir, "EXITING");
                    std::process::exit(0);
                }
                _ => {
                    send_err(
                        &mut stdout,
                        None,
                        ErrorCode::BadRequest,
                        false,
                        "unexpected frame kind",
                    );
                    std::process::exit(8);
                }
            }
        }
    }

    fn worker_filename() -> &'static str {
        if cfg!(windows) {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        }
    }

    fn ort_filename() -> &'static str {
        if cfg!(windows) {
            "onnxruntime.dll"
        } else if cfg!(target_os = "macos") {
            "libonnxruntime.dylib"
        } else {
            "libonnxruntime.so"
        }
    }

    struct BurmeseFixture {
        _tmp: tempfile::TempDir,
        data_root: PathBuf,
        gen_dir: PathBuf,
        events_log: PathBuf,
        pin: SpeechComponentPin,
        catalog: SpeechPackCatalog,
        burmese_family: FamilyDescriptor,
        indic_family: FamilyDescriptor,
        indic_gen_dir: PathBuf,
    }

    fn make_burmese_family(
        revision: &str,
        tag: &str,
    ) -> (FamilyDescriptor, Vec<(&'static str, Vec<u8>)>) {
        let unit = "speech-nara-sar-ext2";
        let graph = format!("mock-nara-graph-{tag}").into_bytes();
        let weights = format!("mock-nara-weights-{tag}").into_bytes();
        let tokens = b"<s> 0\n".to_vec();
        let notice = b"Nara SAR test notice\n".to_vec();
        let family = FamilyDescriptor {
            schema: 1,
            unit: unit.to_owned(),
            family_id: NARA_SAR_EXT2_FAMILY_ID.to_owned(),
            revision: revision.to_owned(),
            upstream_repo: "https://huggingface.co/YeeNyunn/nara-sar".to_owned(),
            upstream_revision: format!("rev-{tag}"),
            upstream_base_repo: Some("https://huggingface.co/facebook/omniASR-CTC-300M".to_owned()),
            upstream_base_revision: Some("apache-2.0".to_owned()),
            adapter: PackAdapterKind::SherpaOmnilingualCtcV1,
            helper_protocol: PackHelperProtocol::SpeechWorkerV1,
            sample_rate_hz: SAMPLE_RATE,
            max_window_samples: 160_000,
            expected_vocab_size: Some(9865),
            expected_subsampling_factor: None,
            profiles: vec![ProfileDescriptor {
                profile_id: NARA_SAR_EXT2_R1_MY_PROFILE_ID.to_owned(),
                language_tag: "my".to_owned(),
                graph_member: "acoustic.int8.onnx".to_owned(),
                decoder_member: None,
                joiner_member: None,
            }],
            members: vec![
                PackMember {
                    filename: "acoustic.int8.onnx".to_owned(),
                    role: MemberRole::ModelGraph,
                    origin_key: format!("assets/{unit}/{revision}/acoustic.int8.onnx"),
                    size_bytes: graph.len() as u64,
                    sha256: sha256_hex(&graph),
                },
                PackMember {
                    filename: "acoustic.int8.weights".to_owned(),
                    role: MemberRole::Weights,
                    origin_key: format!("assets/{unit}/{revision}/acoustic.int8.weights"),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(&weights),
                },
                PackMember {
                    filename: "tokens.txt".to_owned(),
                    role: MemberRole::Tokenizer,
                    origin_key: format!("assets/{unit}/{revision}/tokens.txt"),
                    size_bytes: tokens.len() as u64,
                    sha256: sha256_hex(&tokens),
                },
                PackMember {
                    filename: "NOTICE.txt".to_owned(),
                    role: MemberRole::Notice,
                    origin_key: format!("assets/{unit}/{revision}/NOTICE.txt"),
                    size_bytes: notice.len() as u64,
                    sha256: sha256_hex(&notice),
                },
            ],
        };
        let files = vec![
            ("acoustic.int8.onnx", graph),
            ("acoustic.int8.weights", weights),
            ("tokens.txt", tokens),
            ("NOTICE.txt", notice),
        ];
        (family, files)
    }

    fn make_indic_family() -> (FamilyDescriptor, Vec<(&'static str, Vec<u8>)>) {
        let unit = "speech-pack-indic-600m-ext2";
        let graph = b"mock-indic-graph-r1".to_vec();
        let weights = b"mock-indic-weights-r1".to_vec();
        let tokens = b"<blk> 0\n".to_vec();
        let notice = b"Indic test notice\n".to_vec();
        let family = FamilyDescriptor {
            schema: 1,
            unit: unit.to_owned(),
            family_id: "indic-600m-ext2".to_owned(),
            revision: "r1".to_owned(),
            upstream_repo: "ai4bharat/indic-conformer-600m-multilingual".to_owned(),
            upstream_revision: "rev-test".to_owned(),
            upstream_base_repo: None,
            upstream_base_revision: None,
            adapter: PackAdapterKind::SherpaNemoCtcV1,
            helper_protocol: PackHelperProtocol::SpeechWorkerV1,
            sample_rate_hz: SAMPLE_RATE,
            max_window_samples: 240_000,
            expected_vocab_size: Some(5633),
            expected_subsampling_factor: Some(8),
            profiles: vec![ProfileDescriptor {
                profile_id: "indic-600m-ext2-r1-te".to_owned(),
                language_tag: "te".to_owned(),
                graph_member: "te.int8.onnx".to_owned(),
                decoder_member: None,
                joiner_member: None,
            }],
            members: vec![
                PackMember {
                    filename: "te.int8.onnx".to_owned(),
                    role: MemberRole::ModelGraph,
                    origin_key: format!("assets/{unit}/r1/te.int8.onnx"),
                    size_bytes: graph.len() as u64,
                    sha256: sha256_hex(&graph),
                },
                PackMember {
                    filename: "indic-conformer-600m.int8.weights".to_owned(),
                    role: MemberRole::Weights,
                    origin_key: format!("assets/{unit}/r1/indic-conformer-600m.int8.weights"),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(&weights),
                },
                PackMember {
                    filename: "tokens.txt".to_owned(),
                    role: MemberRole::Tokenizer,
                    origin_key: format!("assets/{unit}/r1/tokens.txt"),
                    size_bytes: tokens.len() as u64,
                    sha256: sha256_hex(&tokens),
                },
                PackMember {
                    filename: "NOTICE.txt".to_owned(),
                    role: MemberRole::Notice,
                    origin_key: format!("assets/{unit}/r1/NOTICE.txt"),
                    size_bytes: notice.len() as u64,
                    sha256: sha256_hex(&notice),
                },
            ],
        };
        let files = vec![
            ("te.int8.onnx", graph),
            ("indic-conformer-600m.int8.weights", weights),
            ("tokens.txt", tokens),
            ("NOTICE.txt", notice),
        ];
        (family, files)
    }

    fn build_fixture(scenario: &str, adapters: Vec<AdapterKind>) -> BurmeseFixture {
        let tmp = tempdir().unwrap();
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let gen_dir = cache_root.join("gen-burmese-r1");
        let indic_gen_dir = cache_root.join("gen-indic-r1");
        fs::create_dir_all(&data_root).unwrap();
        fs::create_dir_all(&gen_dir).unwrap();
        fs::create_dir_all(&indic_gen_dir).unwrap();

        let (burmese_family, burmese_files) = make_burmese_family("r1", "r1");
        for (name, bytes) in &burmese_files {
            fs::write(gen_dir.join(name), bytes).unwrap();
        }
        let (indic_family, indic_files) = make_indic_family();
        for (name, bytes) in &indic_files {
            fs::write(indic_gen_dir.join(name), bytes).unwrap();
        }
        let catalog =
            SpeechPackCatalog::from_families(vec![burmese_family.clone(), indic_family.clone()])
                .unwrap();

        let self_exe = env::current_exe().unwrap();
        let worker_bytes = fs::read(&self_exe).unwrap();
        let ort_bytes = b"mock-ort-runtime-bytes-v2-55ops";
        let license_bytes = b"AGPL-3.0-only\n";
        let notice_bytes = b"Third-party notices\n";
        let source_bytes = b"Source directions\n";
        let manifest = SpeechComponentManifest {
            schema: COMPONENT_MANIFEST_SCHEMA.to_owned(),
            component_id: format!("{MOCK_PREFIX}{scenario}"),
            target: host_speech_component_target().unwrap().to_owned(),
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            protocol_version: PROTOCOL_VERSION,
            adapters,
            worker_version: "0.2.0".to_owned(),
            sherpa_onnx_version: "2.0.3".to_owned(),
            onnxruntime_version: "1.31.0".to_owned(),
            min_os: "test".to_owned(),
            compiler: "rustc".to_owned(),
            provider: "cpu".to_owned(),
            enabled_ops: "ort-1.25.0-cpu-speech-55ops".to_owned(),
            compressed_bytes: None,
            files: vec![
                ComponentMember {
                    path: worker_filename().to_owned(),
                    role: ComponentMemberRole::WorkerExecutable,
                    bytes: worker_bytes.len() as u64,
                    sha256: sha256_hex(&worker_bytes),
                    executable: true,
                },
                ComponentMember {
                    path: ort_filename().to_owned(),
                    role: ComponentMemberRole::OnnxRuntimeLibrary,
                    bytes: ort_bytes.len() as u64,
                    sha256: sha256_hex(ort_bytes),
                    executable: cfg!(windows),
                },
                ComponentMember {
                    path: "notices/LICENSE.txt".to_owned(),
                    role: ComponentMemberRole::License,
                    bytes: license_bytes.len() as u64,
                    sha256: sha256_hex(license_bytes),
                    executable: false,
                },
                ComponentMember {
                    path: "notices/THIRD-PARTY-NOTICES.txt".to_owned(),
                    role: ComponentMemberRole::ThirdPartyNotices,
                    bytes: notice_bytes.len() as u64,
                    sha256: sha256_hex(notice_bytes),
                    executable: false,
                },
                ComponentMember {
                    path: "notices/SOURCE-DIRECTIONS.txt".to_owned(),
                    role: ComponentMemberRole::SourceDirections,
                    bytes: source_bytes.len() as u64,
                    sha256: sha256_hex(source_bytes),
                    executable: false,
                },
            ],
        };
        let manifest_bytes = serde_json::to_vec_pretty(&manifest).unwrap();
        let pin = SpeechComponentPin::from_manifest_json(&manifest_bytes).unwrap();
        let comp_dir = pin.component_dir(&data_root);
        fs::create_dir_all(comp_dir.join("notices")).unwrap();
        let worker_path = comp_dir.join(worker_filename());
        fs::copy(&self_exe, &worker_path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&worker_path).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&worker_path, perms).unwrap();
        }
        fs::write(comp_dir.join(ort_filename()), ort_bytes).unwrap();
        fs::write(comp_dir.join("notices/LICENSE.txt"), license_bytes).unwrap();
        fs::write(
            comp_dir.join("notices/THIRD-PARTY-NOTICES.txt"),
            notice_bytes,
        )
        .unwrap();
        fs::write(comp_dir.join("notices/SOURCE-DIRECTIONS.txt"), source_bytes).unwrap();
        fs::write(comp_dir.join(COMPONENT_MANIFEST_FILENAME), &manifest_bytes).unwrap();

        let events_log = cache_root.join(EVENTS_FILENAME);
        BurmeseFixture {
            _tmp: tmp,
            data_root,
            gen_dir,
            events_log,
            pin,
            catalog,
            burmese_family,
            indic_family,
            indic_gen_dir,
        }
    }

    fn make_lease(family: &FamilyDescriptor, profile_id: &str, gen_dir: &Path) -> GenerationLease {
        let verified_members = family
            .members
            .iter()
            .map(|m| VerifiedPackMember {
                filename: m.filename.clone(),
                size_bytes: m.size_bytes,
                sha256: m.sha256.clone(),
            })
            .collect();
        GenerationLease::new(
            InstalledPackGeneration {
                generation_id: family.descriptor_digest(),
                family_id: family.family_id.clone(),
                profile_id: profile_id.to_owned(),
                host_bundle_path: Some(gen_dir.to_path_buf()),
                revision: Some(family.revision.clone()),
                verified_members,
            },
            Arc::new(()),
        )
    }

    fn v2_4adapter_list() -> Vec<AdapterKind> {
        vec![
            AdapterKind::SherpaNemoCtcV1,
            AdapterKind::SherpaNemoTransducerV1,
            AdapterKind::SherpaZipformerTransducerV1,
            AdapterKind::SherpaOmnilingualCtcV1,
        ]
    }

    fn read_events(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    fn t01_burmese_open_10s_cap_doubled_asat_seam_and_retained_predecessor() {
        let fx = build_fixture("burmese-happy-10s", v2_4adapter_list());
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.burmese_family,
            NARA_SAR_EXT2_R1_MY_PROFILE_ID,
            &fx.gen_dir,
        );

        {
            let mut session = recognizer
                .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                .expect("Burmese omnilingual CTC open_session should succeed");

            // 7 s interval fits inside the 10 s (160_000-sample) ceiling in 1 decode call
            // and normalizes a 3-mark non-NFC cascade into canonical NFC.
            let pcm_7s = vec![0.0_f32; 7 * SAMPLE_RATE as usize];
            let rec1 = session
                .recognize_window(&pcm_7s, &|| false)
                .expect("7 s single-window decode");
            assert!(is_nfc(&rec1.text), "rec1 must be NFC: {:?}", rec1.text);
            assert_eq!(rec1.text, "မြန်မာ က\u{1037}\u{103A}\u{103A}");
            for span in &rec1.spans {
                assert_eq!(
                    span.start, span.end,
                    "TokenOnset span must have start == end"
                );
            }

            // 16 s interval splits into two <= 160_000 windows ([0..10.0s], [8.5..16.0s]),
            // reconciles the doubled-asat seam to ကြောင်း without splitting သော.
            let pcm_16s = vec![0.0_f32; 16 * SAMPLE_RATE as usize];
            let rec2 = session
                .recognize_window(&pcm_16s, &|| false)
                .expect("16 s 2-window decode");
            assert!(is_nfc(&rec2.text), "rec2 must be NFC: {:?}", rec2.text);
            assert!(
                !rec2.text.contains("််"),
                "doubled asat leaked: {:?}",
                rec2.text
            );
            assert_eq!(rec2.text, "ဒီအကြောင်းသောတ");
            let mut prev_start = 0.0_f64;
            for span in &rec2.spans {
                assert!(span.start >= prev_start, "non-monotonic spans");
                assert_eq!(span.start, span.end, "TokenOnset preserved across stitch");
                prev_start = span.start;
            }
            let stmts = statements_from_span_dtos(&rec2.spans);
            assert_eq!(stmts.len(), 1);
            assert_eq!(stmts[0]["text"], "ဒီအကြောင်းသောတ");

            let info = session.model_info();
            assert_eq!(info.model, NARA_SAR_EXT2_R1_MY_PROFILE_ID);
            assert_eq!(info.device, "cpu");
            assert_eq!(
                info.compute_type,
                "speech-worker-v1/sherpa-omnilingual-ctc-v1"
            );
            let prov = session.provenance();
            assert_eq!(prov.spoken_tag, "my");
            assert_eq!(prov.timing_precision, "token_starts");
            assert_eq!(prov.profile_id, NARA_SAR_EXT2_R1_MY_PROFILE_ID);
        }

        let log = read_events(&fx.events_log);
        let spawn_line = log
            .lines()
            .find(|l| l.starts_with("SPAWN:"))
            .expect("spawn event");
        assert_eq!(
            spawn_line,
            "SPAWN:sherpa-omnilingual-ctc-v1:160000:Some(9865):None:graph:acoustic.int8.onnx,external_weights:acoustic.int8.weights,tokens:tokens.txt",
            "OpenRequest must carry all 3 CTC members with 160_000 window, Some(9865) vocab, None subsampling"
        );
        let decodes: Vec<&str> = log.lines().filter(|l| l.starts_with("DECODE:")).collect();
        assert_eq!(
            decodes,
            vec![
                "DECODE:0:112000", // 7 s -> 1 call
                "DECODE:1:160000", // 16 s window 0 [0..10.0 s]
                "DECODE:2:120000", // 16 s window 1 [8.5..16.0 s] = 7.5 s
            ],
            "every Burmese decode window must stay <= 160_000 samples: {log}"
        );

        // Retained predecessor path: catalog advances to withdrawn r2, retained r1 still opens
        // with all 3 runtime members resolved from the lease!
        let (r2_family, _) = make_burmese_family("r2", "r2");
        let r2_digest = r2_family.descriptor_digest();
        let mut cat_r2_withdrawn = SpeechPackCatalog::from_families(vec![r2_family]).unwrap();
        cat_r2_withdrawn.withdraw_family_revision(NARA_SAR_EXT2_FAMILY_ID, "r2");
        cat_r2_withdrawn.withdraw_descriptor_digest(&r2_digest);
        let pred_recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r2_withdrawn,
            ReleaseCatalog::default(),
        );
        let mut pred_session = pred_recognizer
            .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
            .expect("retained Burmese r1 must still open when r2 is withdrawn");
        let rec3 = pred_session
            .recognize_window(&vec![0.0_f32; 5 * SAMPLE_RATE as usize], &|| false)
            .expect("retained r1 decode");
        assert_eq!(rec3.text, "မြန်မာ က\u{1037}\u{103A}\u{103A}");
    }

    fn t02_burmese_mixed_latin_seams_punctuation_and_inter_interval_pauses() {
        for (scenario, expected) in [
            ("burmese-my-my-fallback", "မြန်မာဘာသာ"),
            ("burmese-my-to-latin", "မြန်မာ USGS"),
            ("burmese-latin-to-my", "Apple မြန်မာ"),
            ("burmese-latin-to-latin", "USGS Apple"),
            ("burmese-latin-to-punc", "USGS။"),
        ] {
            for overlap in [24_000usize, 0usize] {
                let fx = build_fixture(scenario, v2_4adapter_list());
                let recognizer = SpeechAdapterRecognizer::with_component_pin(
                    fx.data_root.clone(),
                    fx.pin.clone(),
                    fx.catalog.clone(),
                    ReleaseCatalog::default(),
                )
                .with_overlap_samples(overlap);
                let lease = make_lease(
                    &fx.burmese_family,
                    NARA_SAR_EXT2_R1_MY_PROFILE_ID,
                    &fx.gen_dir,
                );
                let mut session = recognizer
                    .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                    .expect("open_session");
                let pcm_16s = vec![0.0_f32; 16 * SAMPLE_RATE as usize];
                let rec = session
                    .recognize_window(&pcm_16s, &|| false)
                    .unwrap_or_else(|e| panic!("{scenario} overlap={overlap}: {e:?}"));
                assert_eq!(
                    rec.text, expected,
                    "{scenario} (overlap={overlap}) produced unexpected text"
                );
                assert!(!rec.text.contains("  "), "{scenario} leaked double space");
            }
        }

        // Inter-interval short pause (< 0.8 s): Myanmar+Myanmar stays unspaced, Latin+Latin adds space.
        for (scenario, expected) in [
            ("burmese-inter-interval-my", "မြန်မာဘာသာ"),
            ("burmese-inter-interval-latin", "USGS Apple"),
        ] {
            let fx = build_fixture(scenario, v2_4adapter_list());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.burmese_family,
                NARA_SAR_EXT2_R1_MY_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 4 * SAMPLE_RATE as usize];
            let combined =
                transcribe_retained_interval_dtos(&audio, vec![(0.0, 0.5), (0.9, 1.5)], |slice| {
                    session.recognize_window(slice, &|| false)
                })
                .expect("inter-interval");
            assert_eq!(combined.text, expected, "{scenario}");
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 1, "{scenario}");
            assert_eq!(stmts[0]["text"], expected, "{scenario}");
        }

        // Long silence gap (3.5 s >= 0.8 s) splits into 2 statements with restored timestamps.
        {
            let fx = build_fixture("burmese-inter-interval-my", v2_4adapter_list());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.burmese_family,
                NARA_SAR_EXT2_R1_MY_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 10 * SAMPLE_RATE as usize];
            let combined =
                transcribe_retained_interval_dtos(&audio, vec![(0.5, 2.0), (5.5, 7.0)], |slice| {
                    session.recognize_window(slice, &|| false)
                })
                .expect("silence-separated intervals");
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 2);
            assert_eq!(stmts[0]["text"], "မြန်မာ");
            assert_eq!(stmts[1]["text"], "ဘာသာ");
            let s0 = stmts[0]["start"].as_f64().unwrap();
            let s1 = stmts[1]["start"].as_f64().unwrap();
            assert!((s0 - 0.1).abs() < 1e-3, "expected s0 ~= 0.1, got {s0}");
            assert!((s1 - 3.85).abs() < 1e-3, "expected s1 ~= 3.85, got {s1}");
        }
    }

    fn t03_burmese_short_empty_windows_leading_and_interleaved_preserve_precision_and_seams() {
        for (scenario, expected_joined, expect_leading_space_on_second) in [
            ("burmese-short-empty-latin", "USGS Apple", true),
            ("burmese-short-empty-my", "မြန်မာဘာသာ", false),
        ] {
            let fx = build_fixture(scenario, v2_4adapter_list());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.burmese_family,
                NARA_SAR_EXT2_R1_MY_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                .expect("open_session");

            // Leading 320-sample (< 400 minimum) empty window before first speech.
            let short_pcm = vec![0.0_f32; 320];
            let rec0 = session
                .recognize_window(&short_pcm, &|| false)
                .expect("leading 320-sample empty window must not fault");
            assert!(rec0.text.is_empty());
            assert!(rec0.spans.is_empty());
            assert_eq!(session.provenance().timing_precision, "token_starts");

            // First spoken window.
            let spoken_pcm = vec![0.0_f32; SAMPLE_RATE as usize];
            let rec1 = session
                .recognize_window(&spoken_pcm, &|| false)
                .expect("first spoken window");
            assert!(!rec1.spans.is_empty());
            assert_eq!(session.provenance().timing_precision, "token_starts");

            // Interleaved 320-sample empty window between two spoken windows.
            let rec2 = session
                .recognize_window(&short_pcm, &|| false)
                .expect("interleaved 320-sample empty window must not fault");
            assert!(rec2.text.is_empty());
            assert!(rec2.spans.is_empty());
            assert_eq!(session.provenance().timing_precision, "token_starts");

            // Second spoken window must preserve last_emitted_char across the empty window.
            let rec3 = session
                .recognize_window(&spoken_pcm, &|| false)
                .expect("second spoken window");
            assert!(!rec3.spans.is_empty());
            assert_eq!(
                rec3.spans[0].text.starts_with(' '),
                expect_leading_space_on_second,
                "{scenario}: unexpected leading space on {:?}",
                rec3.spans[0].text
            );
            assert_eq!(session.provenance().timing_precision, "token_starts");

            let mut all_spans: Vec<SpeechSpanDto> = rec1.spans;
            for mut s in rec3.spans {
                s.start += 0.4;
                s.end += 0.4;
                all_spans.push(s);
            }
            let stmts = statements_from_span_dtos(&all_spans);
            assert_eq!(stmts.len(), 1, "{scenario}");
            assert_eq!(stmts[0]["text"], expected_joined, "{scenario}");
            drop(session);

            let log = read_events(&fx.events_log);
            let decodes: Vec<&str> = log.lines().filter(|l| l.starts_with("DECODE:")).collect();
            assert_eq!(
                decodes,
                vec![
                    "DECODE:0:320",
                    "DECODE:1:16000",
                    "DECODE:2:320",
                    "DECODE:3:16000",
                ],
                "{scenario}: unexpected decode sequence {log}"
            );
        }
    }

    fn t04_burmese_window_only_fails_closed_without_retry() {
        for duration_s in [5usize, 16usize] {
            let fx = build_fixture("burmese-window-only", v2_4adapter_list());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.burmese_family,
                NARA_SAR_EXT2_R1_MY_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &lease)
                .expect("open_session");
            let pcm = vec![0.0_f32; duration_s * SAMPLE_RATE as usize];
            let err = session
                .recognize_window(&pcm, &|| false)
                .expect_err("Burmese omnilingual CTC WindowOnly must fail closed");
            assert!(
                matches!(
                    err,
                    SpeechAdapterErrorDto::DecodeFailed {
                        reason: "speech_worker_precision_mismatch",
                        ..
                    }
                ),
                "duration_s={duration_s} returned unexpected {err:?}"
            );
            drop(session);

            let log = read_events(&fx.events_log);
            let decodes = log.lines().filter(|l| l.starts_with("DECODE:")).count();
            assert_eq!(
                decodes, 1,
                "duration_s={duration_s} omnilingual WindowOnly must not retry: {log}"
            );
        }
    }

    fn t05_v1_pin_refuses_burmese_while_v2_4adapter_and_indic_preserved() {
        let fx = build_fixture("v1-ctc-only", vec![AdapterKind::SherpaNemoCtcV1]);
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );

        let burmese_lease = make_lease(
            &fx.burmese_family,
            NARA_SAR_EXT2_R1_MY_PROFILE_ID,
            &fx.gen_dir,
        );
        let err =
            match recognizer.open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &burmese_lease) {
                Ok(_) => panic!("v1 CTC-only helper must refuse Burmese omnilingual CTC"),
                Err(e) => e,
            };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_unsupported_adapter",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "refused Burmese adapter must not spawn v1 helper"
        );

        // Same v1 helper still opens Indic Telugu cleanly (and Indic retains downgrade policy).
        assert!(AdapterKind::SherpaNemoCtcV1.allows_window_only_downgrade());
        assert!(!AdapterKind::SherpaOmnilingualCtcV1.allows_window_only_downgrade());
        let indic_lease = make_lease(&fx.indic_family, "indic-600m-ext2-r1-te", &fx.indic_gen_dir);
        let mut indic_session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", &indic_lease)
            .expect("v1 CTC-only helper must still open Indic Telugu");
        let rec = indic_session
            .recognize_window(&vec![0.0_f32; 2 * SAMPLE_RATE as usize], &|| false)
            .expect("v1 Indic decode");
        assert_eq!(rec.text, "నష్టం");
        drop(indic_session);

        // Compiled production_default() is promoted to speech-worker-v2 (all 4 adapters):
        // an empty data_root fails closed on missing runtime (not unsupported adapter) with zero spawn.
        if let Some(prod_pin) = SpeechComponentPin::production_default() {
            assert_eq!(
                prod_pin.manifest().adapters,
                vec![
                    AdapterKind::SherpaNemoCtcV1,
                    AdapterKind::SherpaNemoTransducerV1,
                    AdapterKind::SherpaZipformerTransducerV1,
                    AdapterKind::SherpaOmnilingualCtcV1,
                ],
                "production_default must pin unified speech-worker-v2 with all 4 adapters"
            );
            let empty_data = tempdir().unwrap();
            assert_eq!(
                prod_pin.verify_manifest_bytes_only(empty_data.path()),
                Err("speech_runtime_missing")
            );
            let events_before = fs::read_to_string(&fx.events_log).unwrap_or_default();
            let prod_rec = SpeechAdapterRecognizer::with_component_pin(
                empty_data.path().to_path_buf(),
                prod_pin,
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let err =
                match prod_rec.open_session("my", NARA_SAR_EXT2_R1_MY_PROFILE_ID, &burmese_lease) {
                    Ok(_) => panic!("missing v2 runtime in empty data_root must fail closed"),
                    Err(e) => e,
                };
            assert!(matches!(
                err,
                SpeechAdapterErrorDto::PrerequisiteUnavailable {
                    reason: "speech_pack_failed_runtime",
                    ..
                }
            ));
            assert_eq!(
                fs::read_to_string(&fx.events_log).unwrap_or_default(),
                events_before,
                "missing v2 runtime must not spawn any worker"
            );
            assert!(
                fs::read_dir(empty_data.path()).unwrap().next().is_none(),
                "missing v2 runtime check must leave empty data_root untouched"
            );
        }
    }

    fn t06_burmese_shipping_dark_invariants_hosted_empty_and_offline_embedded_notice() {
        assert!(
            COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty(),
            "hosted capabilities must remain empty"
        );
        // Unenrolled production default stays strictly PilotDark.
        let prod = ReleaseCatalog::default();
        assert!(!prod.has_any_additional_offer());
        let my_eval = prod
            .evaluate("my", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("my cataloged");
        assert_eq!(my_eval.offer_state, OfferState::PilotDark);
        assert_eq!(my_eval.route_tier, RouteTier::PilotDark);
        assert!(!my_eval.is_selectable());

        // Dark catalog refuses Burmese even when named in transcribe.pilots.
        let cfg: serde_json::Map<String, serde_json::Value> =
            serde_json::from_value(serde_json::json!({"transcribe": {"pilots": ["my"]}})).unwrap();
        let dark_enrolled = catalog_with_journal_pilots(&ReleaseCatalog::dark(), &cfg);
        assert!(!dark_enrolled.has_any_additional_offer());
        let dark_eval = dark_enrolled
            .evaluate("my", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("my cataloged");
        assert_eq!(dark_eval.offer_state, OfferState::NotOffered);
        assert_eq!(dark_eval.route_tier, RouteTier::UnsupportedRelease);

        // Explicit per-journal enrollment admits Burmese as LocalPilot on qualified desktop targets.
        let prod_enrolled = catalog_with_journal_pilots(&prod, &cfg);
        assert!(prod_enrolled.has_any_additional_offer());
        let enrolled_eval = prod_enrolled
            .evaluate("my", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("my cataloged");
        assert_eq!(enrolled_eval.offer_state, OfferState::PilotEnrolled);
        assert_eq!(enrolled_eval.route_tier, RouteTier::LocalPilot);
        assert!(enrolled_eval.is_selectable());

        // Offline pre-install notice reader serves compiled NOTICE.txt with zero FS writes.
        let tmp = tempdir().unwrap();
        let cache = tmp.path().join("cache");
        let state = tmp.path().join("state");
        let paths = SpeechPackPaths::new(cache.clone(), state.clone());
        let catalog = SpeechPackCatalog::compiled().expect("compiled catalog");
        let mgr = HostSpeechPackManager::new(HostSpeechPackConfig::new(
            paths,
            JournalScope::new("inst-burmese-test", "journal-burmese-test"),
            catalog,
        ));
        let notice = mgr
            .read_notices(&PackDemand::new(
                "my",
                NARA_SAR_EXT2_FAMILY_ID,
                NARA_SAR_EXT2_R1_MY_PROFILE_ID,
            ))
            .expect("offline embedded Burmese notice");
        assert_eq!(notice.source, NoticeSource::CatalogEmbedded);
        assert_eq!(notice.size_bytes, 16_999);
        assert_eq!(
            notice.size_bytes,
            NARA_SAR_EXT2_R1_NOTICE_BYTES.len() as u64
        );
        assert_eq!(
            sha256_hex(notice.text.as_bytes()),
            "3124cacd0de7722b905f056cf40cfa00aabff92f8b342bc616dc3213e42eec6c"
        );
        assert!(!cache.exists(), "offline notice read must not create cache");
        assert!(!state.exists(), "offline notice read must not create state");
    }

    type TestFn = (&'static str, fn());

    const TESTS: &[TestFn] = &[
        (
            "t01_burmese_open_10s_cap_doubled_asat_seam_and_retained_predecessor",
            t01_burmese_open_10s_cap_doubled_asat_seam_and_retained_predecessor,
        ),
        (
            "t02_burmese_mixed_latin_seams_punctuation_and_inter_interval_pauses",
            t02_burmese_mixed_latin_seams_punctuation_and_inter_interval_pauses,
        ),
        (
            "t03_burmese_short_empty_windows_leading_and_interleaved_preserve_precision_and_seams",
            t03_burmese_short_empty_windows_leading_and_interleaved_preserve_precision_and_seams,
        ),
        (
            "t04_burmese_window_only_fails_closed_without_retry",
            t04_burmese_window_only_fails_closed_without_retry,
        ),
        (
            "t05_v1_pin_refuses_burmese_while_v2_4adapter_and_indic_preserved",
            t05_v1_pin_refuses_burmese_while_v2_4adapter_and_indic_preserved,
        ),
        (
            "t06_burmese_shipping_dark_invariants_hosted_empty_and_offline_embedded_notice",
            t06_burmese_shipping_dark_invariants_hosted_empty_and_offline_embedded_notice,
        ),
    ];

    pub(crate) fn run_main() {
        if let Some(scenario) = detect_mock_scenario() {
            run_mock_worker(&scenario);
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
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn main() {
    desktop::run_main();
}
