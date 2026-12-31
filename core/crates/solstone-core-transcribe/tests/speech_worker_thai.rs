// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end subprocess integration tests for Thai Pathumma NeMo transducer
//! sessions (`sherpa-nemo-transducer-v1`): 5-member `OpenRequest` ordering,
//! 30 s windowing ceiling, mixed Thai/English seam spacing, fail-closed
//! `WindowOnly` precision rejection, retained-predecessor reopening, and
//! backward compatibility with `speech-worker-v1` (CTC-only) component pins.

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

    use solstone_core_journal_config::speech_language::ReleaseCatalog;
    use solstone_core_speech_packs::{
        AdapterKind as PackAdapterKind, FamilyDescriptor, HelperProtocol as PackHelperProtocol,
        MemberRole, PATHUMMA_0_6B_EXT2_FAMILY_ID, PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, PackMember,
        ProfileDescriptor, SpeechPackCatalog,
    };
    use solstone_core_speech_wire::{
        AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, CloseAck,
        ComponentMember, ComponentMemberRole, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload,
        DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
        HelperProtocol, MessageKind, ModelRole, NativePrecision, OpenRequest, PROTOCOL_VERSION,
        ReadyResponse, SAMPLE_RATE, SpeechComponentManifest, VerifiedMemberDigest,
        read_worker_request_frame, sha256_hex, write_frame,
    };
    use solstone_core_system::speech_routing::{
        GenerationLease, InstalledPackGeneration, SpeechComponentPin, VerifiedPackMember,
        host_speech_component_target,
    };
    use solstone_core_transcribe::test_hooks::{
        SpeechAdapterErrorDto, SpeechAdapterRecognizer, statements_from_span_dtos,
        transcribe_retained_interval_dtos,
    };
    use tempfile::tempdir;

    const MOCK_PREFIX: &str = "thai-adapter-mock-";
    const EVENTS_FILENAME: &str = "mock-thai-worker-events.log";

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

    fn frag(join: &str, start_s: f64, end_s: f64) -> DecodedFragment {
        DecodedFragment {
            join: join.to_owned(),
            start_sample: (start_s * f64::from(SAMPLE_RATE)).round() as u32,
            end_sample: (end_s * f64::from(SAMPLE_RATE)).round() as u32,
            confidence: None,
        }
    }

    fn payload(precision: NativePrecision, frags: Vec<DecodedFragment>) -> DecodePayload {
        let text = frags
            .iter()
            .map(|f| f.join.as_str())
            .collect::<String>()
            .trim()
            .to_owned();
        DecodePayload {
            precision,
            text,
            fragments: frags,
            suppression: None,
        }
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
                            "SPAWN:{}:{}:{}",
                            open.adapter.as_str(),
                            open.max_window_samples,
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
                    let dur_s = f64::from(req.samples_len) / f64::from(SAMPLE_RATE);

                    let resp_payload = match scenario {
                        "thai-happy-30s" => match call {
                            // Call 0: 25 s interval -> fits in one 30 s window.
                            0 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("จอง", 1.0, 1.0),
                                    frag("สิบ", 1.2, 1.2),
                                    frag("ที่", 1.5, 1.5),
                                    frag("ห้อง", 1.8, 1.8),
                                    frag("แอร์", 2.1, 2.1),
                                ],
                            ),
                            // Calls 1 & 2: 42 s interval -> [0..30] and [28.5..42] with 1.5 s overlap.
                            1 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("กฎหมาย", 2.0, 2.0),
                                    frag("ระหว่าง", 28.8, 28.8),
                                    frag("ประเทศ", 29.2, 29.2),
                                ],
                            ),
                            2 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("ระหว่าง", 0.3, 0.3),
                                    frag("ประเทศ", 0.7, 0.7),
                                    frag("หลาย", 3.0, 3.0),
                                    frag("ฉบับ", 3.4, 3.4),
                                ],
                            ),
                            _ => {
                                payload(NativePrecision::TokenOnset, vec![frag("จานนึง", 0.5, 0.5)])
                            }
                        },
                        "thai-unspaced-fallback" => match call {
                            // 42 s interval -> [0..30], [28.5..42], no matching overlap token.
                            0 => {
                                payload(NativePrecision::TokenOnset, vec![frag("เหตุ", 10.0, 10.0)])
                            }
                            _ => payload(NativePrecision::TokenOnset, vec![frag("ผล", 2.0, 2.0)]),
                        },
                        "thai-english-seam-fallback" => match call {
                            0 => {
                                payload(NativePrecision::TokenOnset, vec![frag("Wild", 10.0, 10.0)])
                            }
                            _ => payload(NativePrecision::TokenOnset, vec![frag("Card", 2.0, 2.0)]),
                        },
                        "thai-mixed-thai-to-latin" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![frag("ค่า", 10.0, 10.0)]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("pH", 2.0, 2.0)]),
                        },
                        "thai-mixed-latin-to-thai" => match call {
                            0 => {
                                payload(NativePrecision::TokenOnset, vec![frag("fkp", 10.0, 10.0)])
                            }
                            _ => payload(NativePrecision::TokenOnset, vec![frag("ซึ่งมี", 2.0, 2.0)]),
                        },
                        "thai-latin-bpe-overlap" => match call {
                            // Mid-word English subword continuation inside the 1.5 s overlap:
                            // cut lands between "buf" and "fer" inside "buffer".
                            0 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("ค่า", 1.0, 1.0),
                                    frag(" buf", 28.6, 28.6),
                                    frag("fer", 28.8, 28.8),
                                ],
                            ),
                            _ => payload(
                                NativePrecision::TokenOnset,
                                vec![frag("fer", 0.3, 0.3), frag(" ok", 2.0, 2.0)],
                            ),
                        },
                        "thai-inter-interval-thai" => match call {
                            0 => {
                                payload(NativePrecision::TokenOnset, vec![frag("จองสิบที่", 0.1, 0.1)])
                            }
                            _ => {
                                payload(NativePrecision::TokenOnset, vec![frag("ห้องแอร์", 0.1, 0.1)])
                            }
                        },
                        "thai-inter-interval-english" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![frag("Wild", 0.1, 0.1)]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("Card", 0.1, 0.1)]),
                        },
                        "thai-window-only" => {
                            payload(NativePrecision::WindowOnly, vec![frag("จานนึง", 0.0, dur_s)])
                        }
                        "v1-ctc-only" => {
                            payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 0.5, 0.5)])
                        }
                        _ => payload(NativePrecision::TokenOnset, vec![frag("จานนึง", 0.2, 0.2)]),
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

    struct ThaiFixture {
        _tmp: tempfile::TempDir,
        data_root: PathBuf,
        gen_dir: PathBuf,
        events_log: PathBuf,
        pin: SpeechComponentPin,
        catalog: SpeechPackCatalog,
        thai_family: FamilyDescriptor,
        indic_family: FamilyDescriptor,
        indic_gen_dir: PathBuf,
    }

    fn make_thai_family(
        revision: &str,
        tag: &str,
    ) -> (FamilyDescriptor, Vec<(&'static str, Vec<u8>)>) {
        let unit = "speech-pathumma-0.6b-ext2";
        let encoder = format!("mock-encoder-{tag}").into_bytes();
        let weights = format!("mock-weights-{tag}").into_bytes();
        let decoder = format!("mock-decoder-{tag}").into_bytes();
        let joiner = format!("mock-joiner-{tag}").into_bytes();
        let tokens = b"<blk> 0\n".to_vec();
        let notice = b"Pathumma test notice\n".to_vec();
        let family = FamilyDescriptor {
            schema: 1,
            unit: unit.to_owned(),
            family_id: PATHUMMA_0_6B_EXT2_FAMILY_ID.to_owned(),
            revision: revision.to_owned(),
            upstream_repo: "https://huggingface.co/nectec/Pathumma-asr-rnnt-0.6b".to_owned(),
            upstream_revision: format!("rev-{tag}"),
            upstream_base_repo: None,
            upstream_base_revision: None,
            adapter: PackAdapterKind::SherpaNemoTransducerV1,
            helper_protocol: PackHelperProtocol::SpeechWorkerV1,
            sample_rate_hz: SAMPLE_RATE,
            max_window_samples: 480_000,
            expected_vocab_size: Some(2048),
            expected_subsampling_factor: Some(8),
            profiles: vec![ProfileDescriptor {
                profile_id: PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID.to_owned(),
                language_tag: "th".to_owned(),
                graph_member: "encoder.int8.onnx".to_owned(),
                decoder_member: Some("decoder.onnx".to_owned()),
                joiner_member: Some("joiner.onnx".to_owned()),
            }],
            members: vec![
                PackMember {
                    filename: "encoder.int8.onnx".to_owned(),
                    role: MemberRole::EncoderGraph,
                    origin_key: format!("assets/{unit}/{revision}/encoder.int8.onnx"),
                    size_bytes: encoder.len() as u64,
                    sha256: sha256_hex(&encoder),
                },
                PackMember {
                    filename: "encoder.int8.weights".to_owned(),
                    role: MemberRole::Weights,
                    origin_key: format!("assets/{unit}/{revision}/encoder.int8.weights"),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(&weights),
                },
                PackMember {
                    filename: "decoder.onnx".to_owned(),
                    role: MemberRole::DecoderGraph,
                    origin_key: format!("assets/{unit}/{revision}/decoder.onnx"),
                    size_bytes: decoder.len() as u64,
                    sha256: sha256_hex(&decoder),
                },
                PackMember {
                    filename: "joiner.onnx".to_owned(),
                    role: MemberRole::JoinerGraph,
                    origin_key: format!("assets/{unit}/{revision}/joiner.onnx"),
                    size_bytes: joiner.len() as u64,
                    sha256: sha256_hex(&joiner),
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
            ("encoder.int8.onnx", encoder),
            ("encoder.int8.weights", weights),
            ("decoder.onnx", decoder),
            ("joiner.onnx", joiner),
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

    fn build_fixture(scenario: &str, adapters: Vec<AdapterKind>) -> ThaiFixture {
        let tmp = tempdir().unwrap();
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let gen_dir = cache_root.join("gen-thai-r1");
        let indic_gen_dir = cache_root.join("gen-indic-r1");
        fs::create_dir_all(&data_root).unwrap();
        fs::create_dir_all(&gen_dir).unwrap();
        fs::create_dir_all(&indic_gen_dir).unwrap();

        let (thai_family, thai_files) = make_thai_family("r1", "r1");
        for (name, bytes) in &thai_files {
            fs::write(gen_dir.join(name), bytes).unwrap();
        }
        let (indic_family, indic_files) = make_indic_family();
        for (name, bytes) in &indic_files {
            fs::write(indic_gen_dir.join(name), bytes).unwrap();
        }
        let catalog =
            SpeechPackCatalog::from_families(vec![thai_family.clone(), indic_family.clone()])
                .unwrap();

        let self_exe = env::current_exe().unwrap();
        let worker_bytes = fs::read(&self_exe).unwrap();
        let ort_bytes = b"mock-ort-runtime-bytes-v2";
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
            enabled_ops: "test".to_owned(),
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
        ThaiFixture {
            _tmp: tmp,
            data_root,
            gen_dir,
            events_log,
            pin,
            catalog,
            thai_family,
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

    fn v2_adapters() -> Vec<AdapterKind> {
        vec![
            AdapterKind::SherpaNemoCtcV1,
            AdapterKind::SherpaNemoTransducerV1,
            AdapterKind::SherpaZipformerTransducerV1,
        ]
    }

    fn read_events(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    fn t01_thai_transducer_open_decode_30s_window_provenance_and_retained_predecessor() {
        let fx = build_fixture("thai-happy-30s", v2_adapters());
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.thai_family,
            PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
            &fx.gen_dir,
        );

        {
            let mut session = recognizer
                .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                .expect("Thai transducer open_session should succeed");

            // 25 s interval fits inside the 30 s transducer ceiling in 1 decode call.
            let pcm_25s = vec![0.0_f32; 25 * SAMPLE_RATE as usize];
            let rec1 = session
                .recognize_window(&pcm_25s, &|| false)
                .expect("25 s single-window decode");
            assert_eq!(rec1.text, "จองสิบที่ห้องแอร์");

            // 42 s interval splits into two overlapping 30 s windows ([0..30], [28.5..42]).
            let pcm_42s = vec![0.0_f32; 42 * SAMPLE_RATE as usize];
            let rec2 = session
                .recognize_window(&pcm_42s, &|| false)
                .expect("42 s 2-window decode");
            assert_eq!(
                rec2.text, "กฎหมายระหว่างประเทศหลายฉบับ",
                "Thai 30 s overlap stitch must preserve unspaced Thai without inserting spaces"
            );

            let info = session.model_info();
            assert_eq!(info.model, PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID);
            assert_eq!(info.device, "cpu");
            assert_eq!(
                info.compute_type,
                "speech-worker-v1/sherpa-nemo-transducer-v1"
            );
            let prov = session.provenance();
            assert_eq!(prov.spoken_tag, "th");
            assert_eq!(prov.timing_precision, "token_starts");
            assert_eq!(prov.profile_id, PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID);
        }

        let log = read_events(&fx.events_log);
        let spawn_line = log
            .lines()
            .find(|l| l.starts_with("SPAWN:"))
            .expect("spawn event");
        assert_eq!(
            spawn_line,
            "SPAWN:sherpa-nemo-transducer-v1:480000:encoder_graph:encoder.int8.onnx,external_weights:encoder.int8.weights,decoder_graph:decoder.onnx,joiner_graph:joiner.onnx,tokens:tokens.txt",
            "OpenRequest must carry all 5 transducer roles in canonical order with 480_000 window"
        );
        let decodes: Vec<&str> = log.lines().filter(|l| l.starts_with("DECODE:")).collect();
        assert_eq!(
            decodes,
            vec![
                "DECODE:0:400000", // 25 s -> 1 call
                "DECODE:1:480000", // 42 s window 0 [0..30]
                "DECODE:2:216000", // 42 s window 1 [28.5..42] = 13.5 s
            ],
            "unexpected decode cadence: {log}"
        );

        // Retained predecessor path: catalog advances to withdrawn r2, retained r1 still opens
        // with all 5 verified members resolved from the lease!
        let (r2_family, _) = make_thai_family("r2", "r2");
        let r2_digest = r2_family.descriptor_digest();
        let mut cat_r2_withdrawn = SpeechPackCatalog::from_families(vec![r2_family]).unwrap();
        cat_r2_withdrawn.withdraw_family_revision(PATHUMMA_0_6B_EXT2_FAMILY_ID, "r2");
        cat_r2_withdrawn.withdraw_descriptor_digest(&r2_digest);
        let pred_recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r2_withdrawn,
            ReleaseCatalog::default(),
        );
        let mut pred_session = pred_recognizer
            .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
            .expect("retained Thai r1 must still open when r2 is withdrawn");
        let rec3 = pred_session
            .recognize_window(&vec![0.0_f32; 5 * SAMPLE_RATE as usize], &|| false)
            .expect("retained r1 decode");
        assert_eq!(rec3.text, "จองสิบที่ห้องแอร์");
    }

    fn t02_thai_mixed_script_and_english_seam_spacing_across_windows_and_intervals() {
        // 1. Window fallback & 0-overlap seams across 42 s (30 s windows).
        for (scenario, expected) in [
            ("thai-unspaced-fallback", "เหตุผล"),
            ("thai-english-seam-fallback", "Wild Card"),
            ("thai-mixed-thai-to-latin", "ค่า pH"),
            ("thai-mixed-latin-to-thai", "fkp ซึ่งมี"),
        ] {
            for overlap in [24_000usize, 0usize] {
                let fx = build_fixture(scenario, v2_adapters());
                let recognizer = SpeechAdapterRecognizer::with_component_pin(
                    fx.data_root.clone(),
                    fx.pin.clone(),
                    fx.catalog.clone(),
                    ReleaseCatalog::default(),
                )
                .with_overlap_samples(overlap);
                let lease = make_lease(
                    &fx.thai_family,
                    PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
                    &fx.gen_dir,
                );
                let mut session = recognizer
                    .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                    .expect("open_session");
                let pcm_42s = vec![0.0_f32; 42 * SAMPLE_RATE as usize];
                let rec = session
                    .recognize_window(&pcm_42s, &|| false)
                    .unwrap_or_else(|e| panic!("{scenario} overlap={overlap}: {e:?}"));
                assert_eq!(
                    rec.text, expected,
                    "{scenario} (overlap={overlap}) produced unexpected text"
                );
                assert!(!rec.text.contains("  "), "{scenario} leaked double space");
            }
        }

        // 2. Latin BPE subword continuation inside overlap must NOT split `"buffer"` into `"buf fer"`.
        {
            let fx = build_fixture("thai-latin-bpe-overlap", v2_adapters());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.thai_family,
                PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                .expect("open_session");
            let pcm_42s = vec![0.0_f32; 42 * SAMPLE_RATE as usize];
            let rec = session
                .recognize_window(&pcm_42s, &|| false)
                .expect("overlap BPE continuation");
            assert_eq!(rec.text, "ค่า buffer ok");
        }

        // 3. Inter-interval short pause (< 0.8 s): unspaced Thai stays unspaced, English adds space.
        for (scenario, expected) in [
            ("thai-inter-interval-thai", "จองสิบที่ห้องแอร์"),
            ("thai-inter-interval-english", "Wild Card"),
        ] {
            let fx = build_fixture(scenario, v2_adapters());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.thai_family,
                PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 4 * SAMPLE_RATE as usize];
            let combined = transcribe_retained_interval_dtos(
                &audio,
                vec![(0.0, 0.5), (0.9, 1.5)], // 0.4 s gap (< 0.8 s)
                |slice| session.recognize_window(slice, &|| false),
            )
            .expect("inter-interval");
            assert_eq!(combined.text, expected, "{scenario}");
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 1, "{scenario}");
            assert_eq!(stmts[0]["text"], expected, "{scenario}");
        }

        // 4. Inter-interval silence gap (3.5 s >= 0.8 s) splits cleanly and preserves original timestamps.
        {
            let fx = build_fixture("thai-inter-interval-thai", v2_adapters());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.thai_family,
                PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 10 * SAMPLE_RATE as usize];
            let combined = transcribe_retained_interval_dtos(
                &audio,
                vec![(0.5, 2.0), (5.5, 7.0)], // 3.5 s silence excised
                |slice| session.recognize_window(slice, &|| false),
            )
            .expect("silence-separated intervals");
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 2);
            assert_eq!(stmts[0]["text"], "จองสิบที่");
            assert_eq!(stmts[1]["text"], "ห้องแอร์");
            // Without silence reduction, `recognition_intervals` partitions the full
            // 10 s audio at the 3.5 s pause midpoint (3.75 s): interval 0 is [0.0..3.75]
            // (0.0 + 0.1 = 0.1 s) and interval 1 is [3.75..10.0] (3.75 + 0.1 = 3.85 s).
            let s0 = stmts[0]["start"].as_f64().unwrap();
            let s1 = stmts[1]["start"].as_f64().unwrap();
            assert!((s0 - 0.1).abs() < 1e-3, "expected s0 ~= 0.1, got {s0}");
            assert!((s1 - 3.85).abs() < 1e-3, "expected s1 ~= 3.85, got {s1}");
        }
    }

    fn t03_transducer_window_only_fails_closed_on_single_and_multi_window() {
        for duration_s in [5usize, 42usize] {
            let fx = build_fixture("thai-window-only", v2_adapters());
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.thai_family,
                PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
                &fx.gen_dir,
            );
            let mut session = recognizer
                .open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &lease)
                .expect("open_session");
            let pcm = vec![0.0_f32; duration_s * SAMPLE_RATE as usize];
            let err = session
                .recognize_window(&pcm, &|| false)
                .expect_err("transducer WindowOnly must fail closed");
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

            // Must fail on the very first window without retrying zero-overlap!
            let log = read_events(&fx.events_log);
            let decodes = log.lines().filter(|l| l.starts_with("DECODE:")).count();
            assert_eq!(
                decodes, 1,
                "duration_s={duration_s} transducer WindowOnly must not retry: {log}"
            );
        }
    }

    fn t04_old_v1_component_manifest_and_production_default_refuse_thai_without_spawn() {
        // 1. Old v1 helper manifest declaring only SherpaNemoCtcV1:
        //    Indic Telugu succeeds while Thai transducer fails closed with zero worker spawn.
        let fx = build_fixture("v1-ctc-only", vec![AdapterKind::SherpaNemoCtcV1]);
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );

        let thai_lease = make_lease(
            &fx.thai_family,
            PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID,
            &fx.gen_dir,
        );
        let err =
            match recognizer.open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &thai_lease) {
                Ok(_) => panic!("v1 CTC-only helper must refuse Thai transducer"),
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
            "refused Thai adapter must not spawn v1 helper"
        );

        let indic_lease = make_lease(&fx.indic_family, "indic-600m-ext2-r1-te", &fx.indic_gen_dir);
        let mut indic_session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", &indic_lease)
            .expect("v1 CTC-only helper must still open Indic Telugu");
        let rec = indic_session
            .recognize_window(&vec![0.0_f32; 2 * SAMPLE_RATE as usize], &|| false)
            .expect("v1 Indic decode");
        assert_eq!(rec.text, "నష్టం");
        drop(indic_session);

        // 2. Compiled production_default() is promoted to speech-worker-v2 (all 4 adapters):
        //    an empty data_root fails closed on missing runtime (not unsupported adapter) with zero spawn.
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
                match prod_rec.open_session("th", PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, &thai_lease)
                {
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

    type TestFn = (&'static str, fn());

    const TESTS: &[TestFn] = &[
        (
            "t01_thai_transducer_open_decode_30s_window_provenance_and_retained_predecessor",
            t01_thai_transducer_open_decode_30s_window_provenance_and_retained_predecessor,
        ),
        (
            "t02_thai_mixed_script_and_english_seam_spacing_across_windows_and_intervals",
            t02_thai_mixed_script_and_english_seam_spacing_across_windows_and_intervals,
        ),
        (
            "t03_transducer_window_only_fails_closed_on_single_and_multi_window",
            t03_transducer_window_only_fails_closed_on_single_and_multi_window,
        ),
        (
            "t04_old_v1_component_manifest_and_production_default_refuse_thai_without_spawn",
            t04_old_v1_component_manifest_and_production_default_refuse_thai_without_spawn,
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
