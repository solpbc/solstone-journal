// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end subprocess integration tests for Simplified Mandarin Zipformer-2
//! transducer sessions (`sherpa-zipformer-transducer-v1`): 5-member
//! `OpenRequest` ordering (`expected_vocab_size = 5000`, `expected_subsampling_factor = None`),
//! real `normalize_sherpa_output_for_adapter` CJK/Han-English token alignment on
//! a 40 ms grid, 30 s / 1.5 s window cut crossing an English proper name alongside
//! unspaced Han and verbatim spoken clock times, restored seek offsets across VAD
//! silence gaps, fail-closed `WindowOnly` refusal, old `speech-worker-v1` refusal,
//! and dark catalog / dormant hosted-v2 invariants.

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
        MemberRole, PackMember, ProfileDescriptor, SpeechPackCatalog, X_ASR_ZH_EN_EXT2_FAMILY_ID,
        X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
    };
    use solstone_core_speech_wire::text::normalize_sherpa_output_for_adapter;
    use solstone_core_speech_wire::{
        AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, CloseAck,
        ComponentMember, ComponentMemberRole, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload,
        DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
        HelperProtocol, MessageKind, ModelRole, NativePrecision, OpenRequest, PROTOCOL_VERSION,
        ReadyResponse, SAMPLE_RATE, SpeechComponentManifest, VerifiedMemberDigest,
        read_worker_request_frame, sha256_hex, write_frame,
    };
    use solstone_core_system::speech_routing::{
        COMPILED_HOSTED_SPEECH_CAPABILITIES, GenerationLease, HostedSpeechCapability,
        HostedV2Precision, HostedV2SampleInput, InstalledPackGeneration, NativeSpeechRuntimeProbe,
        SpeechComponentPin, SpeechComponentStatus, VerifiedPackMember,
        host_speech_component_target,
    };
    use solstone_core_transcribe::test_hooks::{
        SpeechAdapterErrorDto, SpeechAdapterRecognizer, statements_from_span_dtos,
        transcribe_retained_interval_dtos,
    };
    use tempfile::tempdir;

    const MOCK_PREFIX: &str = "mandarin-adapter-mock-";
    const EVENTS_FILENAME: &str = "mock-mandarin-worker-events.log";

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

    fn worker_filename() -> &'static str {
        if cfg!(windows) {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        }
    }

    fn ort_filename() -> &'static str {
        if cfg!(target_os = "macos") {
            "libonnxruntime.1.31.0.dylib"
        } else if cfg!(windows) {
            "onnxruntime.dll"
        } else {
            "libonnxruntime.so.1.31.0"
        }
    }

    fn normalize_zipformer_window(
        raw_text: &str,
        tokens: &[&str],
        timestamps_s: &[f32],
        samples_len: u32,
    ) -> DecodePayload {
        let tok_strings: Vec<String> = tokens.iter().map(|s| (*s).to_owned()).collect();
        normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            raw_text,
            &tok_strings,
            timestamps_s,
            &[],
            samples_len,
        )
        .expect("synthetic Mandarin window normalization must succeed")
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
                        "zh-happy-30s-and-cut" => match call {
                            // Call 0: 12 s interval -> single window with spoken clock + CJK punct + pH.
                            0 => normalize_zipformer_window(
                                " 明天上午九点二十五， 核对 pH 指标。",
                                &[
                                    " 明", " 天", " 上", " 午", " 九", " 点", " 二", " 十", " 五",
                                    " ，", " 核", " 对", " p", "H", " 指", " 标", " 。",
                                ],
                                &[
                                    0.40, 0.56, 0.72, 0.88, 1.04, 1.20, 1.36, 1.52, 1.68, 1.84,
                                    2.00, 2.16, 2.40, 2.56, 2.80, 2.96, 3.12,
                                ],
                                req.samples_len,
                            ),
                            // Calls 1 & 2: 40 s continuous interval -> [0..30s] and [28.5..40s]
                            // with English proper name "East Bay" directly crossing the 30.0 s cut.
                            1 => normalize_zipformer_window(
                                " 三点十五分抵达， 路线经过 East Bay",
                                &[
                                    " 三", " 点", " 十", " 五", " 分", " 抵", " 达", " ，", " 路",
                                    " 线", " 经", " 过", " East", " Bay",
                                ],
                                &[
                                    1.20, 1.36, 1.52, 1.68, 1.84, 2.00, 2.16, 2.32, 28.60, 28.76,
                                    28.92, 29.08, 29.36, 29.76,
                                ],
                                req.samples_len,
                            ),
                            2 => normalize_zipformer_window(
                                " 路线经过 East Bay 站点， 检查 docker 状态。",
                                &[
                                    " 路", " 线", " 经", " 过", " East", " Bay", " 站", " 点",
                                    " ，", " 检", " 查", " doc", "ker", " 状", " 态", " 。",
                                ],
                                &[
                                    0.10, 0.26, 0.42, 0.58, 0.86, 1.26, 1.72, 1.88, 2.04, 2.40,
                                    2.56, 2.80, 2.96, 3.24, 3.40, 3.56,
                                ],
                                req.samples_len,
                            ),
                            // Call 3 & 4: two VAD intervals separated by a 6.0 s excised silence gap
                            // verifying original-timeline seek restoration and inter-interval seam.
                            3 => normalize_zipformer_window(
                                " 样品记录已保存。",
                                &[" 样", " 品", " 记", " 录", " 已", " 保", " 存", " 。"],
                                &[0.40, 0.56, 0.72, 0.88, 1.04, 1.20, 1.36, 1.52],
                                req.samples_len,
                            ),
                            _ => normalize_zipformer_window(
                                " West Park 备忘完成。",
                                &[" West", " Park", " 备", " 忘", " 完", " 成", " 。"],
                                &[0.40, 0.80, 1.20, 1.36, 1.52, 1.68, 1.84],
                                req.samples_len,
                            ),
                        },
                        "zh-fallback-english-and-han" => match call {
                            // 40 s interval -> [0..30s] and [28.5..40s], zero shared overlap anchors,
                            // fallback cut lands between English "East" and "Bay".
                            0 => normalize_zipformer_window(
                                " 起点在 East",
                                &[" 起", " 点", " 在", " East"],
                                &[10.00, 10.20, 10.40, 29.00],
                                req.samples_len,
                            ),
                            1 => normalize_zipformer_window(
                                " Bay 南侧",
                                &[" Bay", " 南", " 侧"],
                                &[1.00, 1.40, 1.60],
                                req.samples_len,
                            ),
                            // Second 40 s interval: fallback cut lands between unspaced Han "中文" and "记录".
                            2 => normalize_zipformer_window(
                                " 中文",
                                &[" 中", " 文"],
                                &[10.00, 10.40],
                                req.samples_len,
                            ),
                            _ => normalize_zipformer_window(
                                " 记录",
                                &[" 记", " 录"],
                                &[1.00, 1.40],
                                req.samples_len,
                            ),
                        },
                        "zh-window-only-refusal" => DecodePayload {
                            precision: NativePrecision::WindowOnly,
                            text: "不应静默降级".to_owned(),
                            fragments: vec![DecodedFragment {
                                join: "不应静默降级".to_owned(),
                                start_sample: 0,
                                end_sample: req.samples_len,
                                confidence: None,
                            }],
                        },
                        other => panic!("unexpected mock scenario: {other}"),
                    };

                    let body = serde_json::to_vec(&resp_payload).unwrap();
                    let resp_hdr = DecodeResponseHeader {
                        request_id: req.request_id,
                        profile_id: active_profile.clone().unwrap(),
                        audio_sha256: sha256_hex(&frame.body),
                        samples_len: req.samples_len,
                        elapsed_ms: 4,
                    };
                    let rf =
                        Frame::encode_json(MessageKind::DecodeResponse, &resp_hdr, body).unwrap();
                    write_frame(&mut stdout, &rf, DEFAULT_MAX_OUTPUT_BYTES).unwrap();
                    let _ = stdout.flush();
                }
                MessageKind::CloseRequest => {
                    append_event(&active_gen_dir, "CLOSE_REQUEST");
                    let ack = CloseAck {};
                    let rf = Frame::encode_json(MessageKind::CloseAck, &ack, Vec::new()).unwrap();
                    write_frame(&mut stdout, &rf, 0).unwrap();
                    let _ = stdout.flush();
                    std::process::exit(0);
                }
                other => {
                    send_err(
                        &mut stdout,
                        None,
                        ErrorCode::BadRequest,
                        false,
                        format!("unexpected message {other:?}"),
                    );
                    std::process::exit(5);
                }
            }
        }
    }

    struct MandarinFixture {
        _tmp: tempfile::TempDir,
        data_root: PathBuf,
        gen_dir: PathBuf,
        events_log: PathBuf,
        pin: SpeechComponentPin,
        catalog: SpeechPackCatalog,
        zh_family: FamilyDescriptor,
    }

    fn make_mandarin_family() -> (FamilyDescriptor, Vec<(&'static str, Vec<u8>)>) {
        let unit = "speech-x-asr-zh-en-ext2";
        let encoder = b"mock-xasr-encoder-graph".to_vec();
        let decoder = b"mock-xasr-decoder-graph".to_vec();
        let joiner = b"mock-xasr-joiner-graph".to_vec();
        let weights = b"mock-xasr-encoder-weights".to_vec();
        let tokens = b"<blk> 0\n".to_vec();
        let notice = b"Mandarin Apache-2.0 synthetic test notice\n".to_vec();
        let family = FamilyDescriptor {
            schema: 1,
            unit: unit.to_owned(),
            family_id: X_ASR_ZH_EN_EXT2_FAMILY_ID.to_owned(),
            revision: "r1".to_owned(),
            upstream_repo: "https://huggingface.co/GilgameshWind/X-ASR-zh-en".to_owned(),
            upstream_revision: "689ff18c".to_owned(),
            upstream_base_repo: Some("https://github.com/Gilgamesh-J/X-ASR".to_owned()),
            upstream_base_revision: Some("838297cd".to_owned()),
            adapter: PackAdapterKind::SherpaZipformerTransducerV1,
            helper_protocol: PackHelperProtocol::SpeechWorkerV1,
            sample_rate_hz: SAMPLE_RATE,
            max_window_samples: 480_000,
            expected_vocab_size: Some(5000),
            expected_subsampling_factor: None,
            profiles: vec![ProfileDescriptor {
                profile_id: X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID.to_owned(),
                language_tag: "zh-Hans".to_owned(),
                graph_member: "encoder.int8.onnx".to_owned(),
                decoder_member: Some("decoder.onnx".to_owned()),
                joiner_member: Some("joiner.int8.onnx".to_owned()),
            }],
            members: vec![
                PackMember {
                    filename: "encoder.int8.weights".to_owned(),
                    role: MemberRole::Weights,
                    origin_key: format!("assets/{unit}/r1/encoder.int8.weights"),
                    size_bytes: weights.len() as u64,
                    sha256: sha256_hex(&weights),
                },
                PackMember {
                    filename: "encoder.int8.onnx".to_owned(),
                    role: MemberRole::EncoderGraph,
                    origin_key: format!("assets/{unit}/r1/encoder.int8.onnx"),
                    size_bytes: encoder.len() as u64,
                    sha256: sha256_hex(&encoder),
                },
                PackMember {
                    filename: "decoder.onnx".to_owned(),
                    role: MemberRole::DecoderGraph,
                    origin_key: format!("assets/{unit}/r1/decoder.onnx"),
                    size_bytes: decoder.len() as u64,
                    sha256: sha256_hex(&decoder),
                },
                PackMember {
                    filename: "joiner.int8.onnx".to_owned(),
                    role: MemberRole::JoinerGraph,
                    origin_key: format!("assets/{unit}/r1/joiner.int8.onnx"),
                    size_bytes: joiner.len() as u64,
                    sha256: sha256_hex(&joiner),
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
            ("encoder.int8.weights", weights),
            ("encoder.int8.onnx", encoder),
            ("decoder.onnx", decoder),
            ("joiner.int8.onnx", joiner),
            ("tokens.txt", tokens),
            ("NOTICE.txt", notice),
        ];
        (family, files)
    }

    fn build_fixture(scenario: &str, adapters: Vec<AdapterKind>) -> MandarinFixture {
        let tmp = tempdir().unwrap();
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let gen_dir = cache_root.join("gen-zh-r1");
        fs::create_dir_all(&data_root).unwrap();
        fs::create_dir_all(&gen_dir).unwrap();

        let (zh_family, zh_files) = make_mandarin_family();
        for (name, bytes) in &zh_files {
            fs::write(gen_dir.join(name), bytes).unwrap();
        }
        let catalog = SpeechPackCatalog::from_families(vec![zh_family.clone()]).unwrap();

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
        MandarinFixture {
            _tmp: tmp,
            data_root,
            gen_dir,
            events_log,
            pin,
            catalog,
            zh_family,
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

    fn t01_mandarin_transducer_open_30s_english_cut_clock_and_seek_restoration() {
        let fx = build_fixture("zh-happy-30s-and-cut", v2_adapters());
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.zh_family,
            X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
            &fx.gen_dir,
        );

        let mut session = recognizer
            .open_session("zh-Hans", X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, &lease)
            .expect("Mandarin Zipformer open_session should succeed");

        // 1. 12 s single-window interval: verbatim clock + zero stray post-comma space + pH.
        let pcm_12s = vec![0.0_f32; 12 * SAMPLE_RATE as usize];
        let rec_12s = session
            .recognize_window(&pcm_12s, &|| false)
            .expect("12 s Mandarin interval should succeed");
        assert_eq!(rec_12s.text, "明天上午九点二十五，核对 pH 指标。");
        assert!(
            rec_12s
                .spans
                .iter()
                .all(|s| s.precision == "token" && (s.end - s.start).abs() < 1e-6),
            "expected native TokenOnset spans: {:?}",
            rec_12s.spans
        );
        let prov = session.provenance();
        assert_eq!(prov.spoken_tag, "zh-Hans");
        assert_eq!(prov.timing_precision, "token_starts");
        assert_eq!(prov.profile_id, X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID);
        assert_eq!(
            session.model_info().compute_type,
            "speech-worker-v1/sherpa-zipformer-transducer-v1"
        );
        let stmts_12s = statements_from_span_dtos(&rec_12s.spans);
        assert!(!stmts_12s.is_empty());
        assert!(
            stmts_12s.iter().all(|s| s["timing_granularity"] == "token"),
            "statements must preserve token granularity: {stmts_12s:?}"
        );
        assert!(
            stmts_12s
                .iter()
                .filter_map(|s| s["text"].as_str())
                .collect::<String>()
                .contains("九点二十五")
        );

        // 2. 40 s continuous interval -> 2 overlapping windows ([0..30s] & [28.5..40s])
        //    with English proper name "East Bay" crossing the 30.0 s cut alongside unspaced Han
        //    and spoken clock "三点十五分".
        let pcm_40s = vec![0.0_f32; 40 * SAMPLE_RATE as usize];
        let rec_40s = session
            .recognize_window(&pcm_40s, &|| false)
            .expect("40 s Mandarin interval should succeed");
        assert_eq!(
            rec_40s.text,
            "三点十五分抵达，路线经过 East Bay 站点，检查 docker 状态。"
        );
        // Verify East Bay appears exactly once (no duplication across 30s overlap cut)
        // and docker continuation subwords stay joined.
        assert_eq!(rec_40s.text.matches("East Bay").count(), 1);
        assert!(rec_40s.text.contains("三点十五分"));
        assert!(rec_40s.text.contains("docker"));
        // Verify monotonic seek offsets across the 30 s window boundary.
        let mut prev_start = -1.0_f64;
        for sp in &rec_40s.spans {
            assert_eq!(sp.precision, "token");
            assert!(
                sp.start >= prev_start - 1e-6,
                "non-monotonic span start: {sp:?} after {prev_start}"
            );
            prev_start = sp.start;
        }
        let stmts_40s = statements_from_span_dtos(&rec_40s.spans);
        assert!(stmts_40s.iter().all(|s| s["timing_granularity"] == "token"));

        // 3. Retained multi-interval timeline restoration across a 6.0 s excised VAD silence gap.
        let audio_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
        let restored = transcribe_retained_interval_dtos(
            &audio_20s,
            vec![(0.5, 4.0), (10.0, 15.0)],
            |slice| session.recognize_window(slice, &|| false),
        )
        .expect("retained interval restoration should succeed");
        assert!(restored.text.contains("样品记录已保存。"));
        assert!(restored.text.contains("West Park 备忘完成。"));
        let restored_stmts = statements_from_span_dtos(&restored.spans);
        assert_eq!(restored_stmts.len(), 2, "{restored_stmts:?}");
        assert!(
            restored_stmts
                .iter()
                .all(|s| s["timing_granularity"] == "token")
        );
        assert!(
            restored_stmts[0]["start"].as_f64().unwrap() < 4.0,
            "{restored_stmts:?}"
        );
        assert!(
            (restored_stmts[1]["start"].as_f64().unwrap() - 7.4).abs() < 1e-6,
            "second interval must restore onto original timeline (midpoint 7.0s + 0.40s = 7.40s): {restored_stmts:?}"
        );
        drop(session);

        // Verify exact 5-member OpenRequest metadata & canonical role order.
        let events = read_events(&fx.events_log);
        assert!(
            events.contains(
                "SPAWN:sherpa-zipformer-transducer-v1:480000:Some(5000):None:external_weights:encoder.int8.weights,encoder_graph:encoder.int8.onnx,decoder_graph:decoder.onnx,joiner_graph:joiner.int8.onnx,tokens:tokens.txt"
            ),
            "unexpected OpenRequest event log:\n{events}"
        );
        assert!(events.contains("DECODE:0:192000"), "{events}");
        assert!(events.contains("DECODE:1:480000"), "{events}");
        assert!(events.contains("DECODE:2:184000"), "{events}");
    }

    fn t02_mandarin_fallback_cuts_preserve_english_space_and_unspaced_han() {
        let fx = build_fixture("zh-fallback-english-and-han", v2_adapters());
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.zh_family,
            X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
            &fx.gen_dir,
        );
        let mut session = recognizer
            .open_session("zh-Hans", X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, &lease)
            .unwrap();
        let pcm_40s = vec![0.0_f32; 40 * SAMPLE_RATE as usize];

        let rec_en_cut = session
            .recognize_window(&pcm_40s, &|| false)
            .expect("English fallback cut should succeed");
        assert_eq!(rec_en_cut.text, "起点在 East Bay 南侧");

        let rec_han_cut = session
            .recognize_window(&pcm_40s, &|| false)
            .expect("Han fallback cut should succeed");
        assert_eq!(rec_han_cut.text, "中文记录");
    }

    fn t03_window_only_downgrade_fails_closed_for_mandarin_transducer() {
        let fx = build_fixture("zh-window-only-refusal", v2_adapters());
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.zh_family,
            X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
            &fx.gen_dir,
        );
        let mut session = recognizer
            .open_session("zh-Hans", X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, &lease)
            .unwrap();
        let pcm_5s = vec![0.0_f32; 5 * SAMPLE_RATE as usize];
        let err = session
            .recognize_window(&pcm_5s, &|| false)
            .expect_err("WindowOnly payload must fail closed on transducer");
        match err {
            SpeechAdapterErrorDto::DecodeFailed { detail, .. } => {
                assert_eq!(detail, "speech_worker_precision_mismatch");
            }
            other => panic!("expected speech_worker_precision_mismatch, got {other:?}"),
        }
    }

    fn t04_old_v1_helper_rejects_mandarin_pre_install_and_dark_invariants_hold() {
        // 1. Old v1 CTC-only helper fails closed at BOTH probe status and open_session layers.
        let fx_v1 = build_fixture("zh-v1-refusal", vec![AdapterKind::SherpaNemoCtcV1]);
        let probe = NativeSpeechRuntimeProbe::with_pin(fx_v1.data_root.clone(), fx_v1.pin.clone());
        let status = probe.inspect_component_status(&fx_v1.zh_family, None);
        assert!(
            matches!(
                status,
                SpeechComponentStatus::IntegrityFailed {
                    code,
                    repairable: false,
                    ..
                } if code == "speech_runtime_adapter_unsupported"
            ),
            "expected speech_runtime_adapter_unsupported from v1 probe, got {status:?}"
        );

        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx_v1.data_root.clone(),
            fx_v1.pin.clone(),
            fx_v1.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx_v1.zh_family,
            X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
            &fx_v1.gen_dir,
        );
        let err = recognizer
            .open_session("zh-Hans", X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, &lease)
            .err()
            .expect("v1 helper must reject Mandarin before spawn");
        match err {
            SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, .. } => {
                assert_eq!(reason, "speech_pack_unsupported_adapter");
            }
            other => panic!("expected speech_pack_unsupported_adapter, got {other:?}"),
        }
        assert!(
            !fx_v1.events_log.exists(),
            "v1 rejection must happen before any worker spawn"
        );

        // 2. Production default helper pin is promoted to speech-worker-v2 (all 4 adapters),
        //    failing closed on missing runtime (not unsupported adapter) in an empty data_root.
        if let Some(prod_pin) = SpeechComponentPin::production_default() {
            assert_eq!(
                prod_pin.manifest().adapters,
                vec![
                    AdapterKind::SherpaNemoCtcV1,
                    AdapterKind::SherpaNemoTransducerV1,
                    AdapterKind::SherpaZipformerTransducerV1,
                    AdapterKind::SherpaOmnilingualCtcV1,
                ]
            );
            let empty_data = tempdir().unwrap();
            assert_eq!(
                prod_pin.verify_manifest_bytes_only(empty_data.path()),
                Err("speech_runtime_missing")
            );
            let prod_rec = SpeechAdapterRecognizer::with_component_pin(
                empty_data.path().to_path_buf(),
                prod_pin,
                fx_v1.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let err = prod_rec
                .open_session("zh-Hans", X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, &lease)
                .err()
                .expect("missing v2 runtime in empty data_root must fail closed");
            match err {
                SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, .. } => {
                    assert_eq!(reason, "speech_pack_failed_runtime");
                }
                other => panic!("expected speech_pack_failed_runtime, got {other:?}"),
            }
            assert!(
                !fx_v1.events_log.exists(),
                "missing v2 runtime must not spawn any worker"
            );
            assert!(
                fs::read_dir(empty_data.path()).unwrap().next().is_none(),
                "missing v2 runtime check must leave empty data_root untouched"
            );
        }

        // 3. Empty-default LocalPilot, dark catalog, and dormant hosted-v2 invariants.
        let unenrolled = ReleaseCatalog::default();
        assert!(!unenrolled.has_any_additional_offer());
        let unenrolled_eval = unenrolled
            .evaluate("zh-Hans", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(unenrolled_eval.offer_state, OfferState::PilotDark);
        assert_eq!(unenrolled_eval.route_tier, RouteTier::PilotDark);

        let cfg: serde_json::Map<String, serde_json::Value> =
            serde_json::from_value(serde_json::json!({"transcribe": {"pilots": ["zh-Hans"]}}))
                .unwrap();
        let dark = catalog_with_journal_pilots(&ReleaseCatalog::dark(), &cfg);
        assert!(!dark.has_any_additional_offer());
        let dark_eval = dark
            .evaluate("zh-Hans", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(dark_eval.offer_state, OfferState::NotOffered);
        assert_eq!(dark_eval.route_tier, RouteTier::UnsupportedRelease);

        let prod = catalog_with_journal_pilots(&ReleaseCatalog::default(), &cfg);
        assert!(prod.has_any_additional_offer());
        let eval = prod
            .evaluate("zh-Hans", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(eval.offer_state, OfferState::PilotEnrolled);
        assert_eq!(eval.route_tier, RouteTier::LocalPilot);

        assert!(COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty());
        let valid_zh_cap = HostedSpeechCapability {
            image_pcr_sha256: "a".repeat(64),
            language_tag: "zh-Hans".to_owned(),
            profile_id: X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID.to_owned(),
            max_window_samples: 480_000,
            overlap_samples: 24_000,
            sample_rate: SAMPLE_RATE,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            protocol_version: 2,
        };
        assert!(valid_zh_cap.is_valid());
        let over_cap = HostedSpeechCapability {
            max_window_samples: 480_001,
            ..valid_zh_cap
        };
        assert!(!over_cap.is_valid());
    }

    type TestFn = (&'static str, fn());

    const TESTS: &[TestFn] = &[
        (
            "t01_mandarin_transducer_open_30s_english_cut_clock_and_seek_restoration",
            t01_mandarin_transducer_open_30s_english_cut_clock_and_seek_restoration,
        ),
        (
            "t02_mandarin_fallback_cuts_preserve_english_space_and_unspaced_han",
            t02_mandarin_fallback_cuts_preserve_english_space_and_unspaced_han,
        ),
        (
            "t03_window_only_downgrade_fails_closed_for_mandarin_transducer",
            t03_window_only_downgrade_fails_closed_for_mandarin_transducer,
        ),
        (
            "t04_old_v1_helper_rejects_mandarin_pre_install_and_dark_invariants_hold",
            t04_old_v1_helper_rejects_mandarin_pre_install_and_dark_invariants_hold,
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
