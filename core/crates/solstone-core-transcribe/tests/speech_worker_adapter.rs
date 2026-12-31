// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end subprocess integration tests for `LiveAdditionalSpeechRecognizer`
//! (`SPCH` v1 adapter, windowing, `WindowOnly` fallback, spacing, withdrawal
//! asymmetry, strict raw precision enforcement, paired lease release ordering,
//! prompt drop under `CloseRequest` hang, and content-free redaction).

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn main() {}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod desktop {
    use std::env;
    use std::fs::{self, OpenOptions};
    use std::io::{self, BufReader, BufWriter, Write};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use solstone_core_journal_config::speech_language::ReleaseCatalog;
    use solstone_core_speech_packs::{
        AdapterKind as PackAdapterKind, FamilyDescriptor, HelperProtocol as PackHelperProtocol,
        MemberRole, PackMember, ProfileDescriptor, SpeechPackCatalog,
    };
    use solstone_core_speech_wire::{
        AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, CloseAck,
        ComponentMember, ComponentMemberRole, DEFAULT_MAX_OUTPUT_BYTES, DecodePayload,
        DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
        HelperProtocol, MemoryProfile, MessageKind, NativePrecision, OpenRequest, PROTOCOL_VERSION,
        ReadyResponse, SAMPLE_RATE, SpeechComponentManifest, SpeechWorkerLimits, Suppression,
        VerifiedMemberDigest, read_worker_request_frame, sha256_hex, write_frame,
    };
    use solstone_core_system::process::{JobStatus, RecordingJob};
    use solstone_core_system::speech_routing::{
        ComponentInstallOutcome, ComponentInstallRequest, ComponentMissingPlan, ComponentUseGuard,
        GenerationLease, HostSpeechComponentInstaller, InstalledPackGeneration, SpeechComponentPin,
        VerifiedPackMember, host_speech_component_target,
    };
    use solstone_core_transcribe::test_hooks::{
        RecordingJobsDriver, RecordingSeen, SpeechAdapterErrorDto, SpeechAdapterRecognizer,
        SpeechRecognitionDto, SpeechSpanDto, memory_for_next_recording, statements_from_span_dtos,
        transcribe_retained_interval_dtos,
    };
    use tempfile::tempdir;

    const MOCK_PREFIX: &str = "adapter-mock-";
    const SECRET_STDERR: &str = "SECRET_ADAPTER_STDERR_CANARY_8a41";
    const SECRET_ERR_MSG: &str = "SECRET_ADAPTER_WORKER_MSG_4c92";
    const EVENTS_FILENAME: &str = "mock-worker-events.log";

    fn hex_sha(fill: char) -> String {
        std::iter::repeat_n(fill, 64).collect()
    }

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
            confidence: Some(0.95),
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

    fn suppressed(reason: Suppression) -> DecodePayload {
        DecodePayload {
            precision: NativePrecision::TokenOnset,
            text: String::new(),
            fragments: Vec::new(),
            suppression: Some(reason),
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
                    append_event(&active_gen_dir, "SPAWN");
                    let sent: serde_json::Map<String, serde_json::Value> =
                        frame.decode_header().unwrap();
                    for field in sent.keys() {
                        append_event(&active_gen_dir, &format!("OPEN_FIELD:{field}"));
                    }
                    if let Some(tag) = sent.get("language_tag") {
                        append_event(&active_gen_dir, &format!("OPEN_LANGUAGE:{tag}"));
                    }

                    if scenario == "redaction-startup-runtime" {
                        eprintln!("mock stderr leak {SECRET_STDERR} dir={active_gen_dir}");
                        let _ = io::stderr().flush();
                        send_err(
                            &mut stdout,
                            None,
                            ErrorCode::RuntimeLoadFailed,
                            false,
                            format!("failed loading runtime: {SECRET_ERR_MSG} at {active_gen_dir}"),
                        );
                        std::process::exit(5);
                    }
                    if scenario == "redaction-startup-model" {
                        eprintln!("mock stderr leak {SECRET_STDERR} dir={active_gen_dir}");
                        let _ = io::stderr().flush();
                        send_err(
                            &mut stdout,
                            None,
                            ErrorCode::ModelLoadFailed,
                            false,
                            format!("bad graph bytes: {SECRET_ERR_MSG} at {active_gen_dir}"),
                        );
                        std::process::exit(6);
                    }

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
                        memory_profile: (scenario == "low-ram").then_some(MemoryProfile::LowRam),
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

                    if scenario == "redaction-decode" {
                        eprintln!("decode stderr leak {SECRET_STDERR} dir={active_gen_dir}");
                        let _ = io::stderr().flush();
                        send_err(
                            &mut stdout,
                            Some(req.request_id),
                            ErrorCode::InferenceFailed,
                            false,
                            format!("onnx fault: {SECRET_ERR_MSG} at {active_gen_dir}"),
                        );
                        std::process::exit(7);
                    }

                    if scenario == "close-hang-cancel" {
                        // Sleep longer than test cancel poll so checkpoint cancels mid-decode.
                        thread::sleep(Duration::from_secs(5));
                    }

                    let dur_s = f64::from(req.samples_len) / f64::from(SAMPLE_RATE);
                    let resp_payload = match scenario {
                        "ko-words" if call == 0 => payload(
                            NativePrecision::WordInterval,
                            vec![
                                frag("오늘", 1., 1.4),
                                frag(" 저녁", 28.8, 29.2),
                                frag(" 같이", 29.3, 29.6),
                            ],
                        ),
                        "ko-words" if call == 1 => payload(
                            NativePrecision::WordInterval,
                            vec![
                                frag("저녁", 0.3, 0.6),
                                frag(" 같이", 0.65, 1.1),
                                frag(" 먹자", 2., 2.4),
                            ],
                        ),
                        "ko-words" if call == 2 => payload(
                            NativePrecision::WordInterval,
                            vec![frag("오늘", 1., 1.4), frag(" 서울", 29., 29.5)],
                        ),
                        "ko-words" if call == 3 => {
                            payload(NativePrecision::WordInterval, vec![frag("서울.", 0.5, 1.)])
                        }
                        "ko-words" if call == 4 || call == 6 => payload(
                            NativePrecision::WordInterval,
                            vec![
                                frag("오늘", 1., 1.4),
                                frag(" 네", if call == 4 { 29.2 } else { 29.3 }, 29.6),
                            ],
                        ),
                        "ko-words" if call == 5 || call == 7 => payload(
                            NativePrecision::WordInterval,
                            vec![frag("네.", if call == 5 { 0.8 } else { 0.7 }, 1.1)],
                        ),
                        "ko-words" => {
                            payload(NativePrecision::TokenOnset, vec![frag("저녁", 0.3, 0.3)])
                        }
                        "happy-slow-exit" => match call {
                            // Interval 0 (20 s -> 2 overlapping windows: [0..15], [13.5..20])
                            0 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("నష్టం", 1.0, 1.0),
                                    frag(" ఉన్న", 13.8, 13.8),
                                    frag(" మాట", 14.3, 14.3),
                                ],
                            ),
                            1 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("ఉన్న", 0.3, 0.3),
                                    frag(" మాట", 0.8, 0.8),
                                    frag(" హోమాలు", 2.0, 2.0),
                                ],
                            ),
                            // Interval 1 (short single window)
                            _ => payload(NativePrecision::TokenOnset, vec![frag("మళ్ళీ", 0.4, 0.4)]),
                        },
                        "window-only-3win" => {
                            // First call (call 0) triggers zero-overlap retry.
                            // Calls 1, 2, 3 are the 3 non-overlapping windows [0..15], [15..30], [30..33].
                            // Call 4 is a subsequent short interval (already overlap=0, no retry).
                            let text = match call {
                                0 => "మొదటి ప్రయత్నం",
                                1 => "వార్త ఒకటి",
                                2 => "వార్త రెండు",
                                3 => "వార్త మూడు",
                                _ => "తరువాత",
                            };
                            payload(NativePrecision::WindowOnly, vec![frag(text, 0.0, dur_s)])
                        }
                        "cross-interval-te" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 0.1, 0.1)]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("హోమాలు", 0.1, 0.1)]),
                        },
                        "midword-onset-first-half" => match call {
                            0 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("ఇది", 1.0, 1.0),
                                    frag(" అటు", 13.6, 13.6),
                                    frag("వంటిది", 13.8, 13.8),
                                ],
                            ),
                            _ => payload(
                                NativePrecision::TokenOnset,
                                vec![frag("వంటిది", 0.30, 0.30), frag(" కాదా", 2.0, 2.0)],
                            ),
                        },
                        "midword-onset-second-half" => match call {
                            0 => payload(
                                NativePrecision::TokenOnset,
                                vec![
                                    frag("ఇది", 1.0, 1.0),
                                    frag(" అటు", 14.1, 14.1),
                                    frag("వంటిది", 14.3, 14.3),
                                ],
                            ),
                            _ => payload(
                                NativePrecision::TokenOnset,
                                vec![frag("వంటిది", 0.80, 0.80), frag(" కాదా", 2.0, 2.0)],
                            ),
                        },
                        "midword-interval-first-half" => match call {
                            0 => payload(
                                NativePrecision::TokenInterval,
                                vec![
                                    frag("ఇది", 1.0, 1.2),
                                    frag(" అటు", 13.6, 13.75),
                                    frag("వంటిది", 13.8, 14.0),
                                ],
                            ),
                            _ => payload(
                                NativePrecision::TokenInterval,
                                vec![frag("వంటిది", 0.30, 0.50), frag(" కాదా", 2.0, 2.4)],
                            ),
                        },
                        "midword-interval-second-half" => match call {
                            0 => payload(
                                NativePrecision::TokenInterval,
                                vec![
                                    frag("ఇది", 1.0, 1.2),
                                    frag(" అటు", 14.1, 14.25),
                                    frag("వంటిది", 14.3, 14.5),
                                ],
                            ),
                            _ => payload(
                                NativePrecision::TokenInterval,
                                vec![frag("వంటిది", 0.80, 1.0), frag(" కాదా", 2.0, 2.4)],
                            ),
                        },
                        "silent-win0" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("హోమాలు", 2.0, 2.0)]),
                        },
                        "fallback-discard-win0" => match call {
                            // Window 0 has a single unit AFTER committed_end (14.25 s) -> keep_left == 0.
                            // Window 1 has a distinct non-matching unit after committed_start -> fallback cut.
                            0 => payload(NativePrecision::TokenOnset, vec![frag("కథ", 14.6, 14.6)]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("హోమాలు", 2.0, 2.0)]),
                        },
                        "fallback-2win" => match call {
                            // No overlap match: Window 0 unit before committed_end (14.25 s),
                            // Window 1 unit at >= 0.75 s (owned by cur_win, skip_right == 0).
                            0 => payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 2.0, 2.0)]),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("హోమాలు", 1.0, 1.0)]),
                        },
                        "fallback-then-aligned-3win" => {
                            // 3 overlapping windows: [0..15], [13.5..28.5], [27..33]
                            // Use TokenInterval with start=27.70 (dist 0.05 to cut 27.75) and
                            // end=28.05 (dist 0.30 to cut 27.75) so before-match strictly beats
                            // after-match UNLESS `drops_leading_space` sees `' '` on `acc[1].text`!
                            match call {
                                0 => payload(
                                    NativePrecision::TokenInterval,
                                    vec![frag("నష్టం", 2.0, 2.3)],
                                ),
                                1 => payload(
                                    NativePrecision::TokenInterval,
                                    vec![frag("హోమాలు", 14.20, 14.55)],
                                ),
                                _ => payload(
                                    NativePrecision::TokenInterval,
                                    vec![frag("హోమాలు", 0.70, 1.05), frag(" చివర", 2.0, 2.4)],
                                ),
                            }
                        }
                        "overclaim-word" => {
                            payload(NativePrecision::WordInterval, vec![frag("నష్టం", 0.1, 0.5)])
                        }
                        "mixed-onset-interval" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 1.0, 1.0)]),
                            _ => payload(
                                NativePrecision::TokenInterval,
                                vec![frag("హోమాలు", 1.0, 1.5)],
                            ),
                        },
                        "mixed-onset-windowonly" => match call {
                            0 => payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 1.0, 1.0)]),
                            _ => {
                                payload(NativePrecision::WindowOnly, vec![frag("హోమాలు", 0.0, dur_s)])
                            }
                        },
                        "close-hang-precision" => {
                            payload(NativePrecision::WordInterval, vec![frag("నష్టం", 0.1, 0.5)])
                        }
                        // 0: runaway, 1: its retry recovers. 2: runaway, 3: its retry runs away
                        // again. 4: a window too short to retry. 5: token limit, never retried.
                        "runaway-retry" => match call {
                            0 | 2 | 3 | 4 => suppressed(Suppression::Runaway),
                            1 => payload(
                                NativePrecision::TokenOnset,
                                vec![frag("నష్టం", 0.5, 0.5), frag(" మాట", 2.0, 2.0)],
                            ),
                            5 => suppressed(Suppression::MaxTokens),
                            _ => payload(NativePrecision::TokenOnset, vec![frag("మళ్ళీ", 0.4, 0.4)]),
                        },
                        "seam-nested" if call == 0 => payload(
                            NativePrecision::WordInterval,
                            vec![frag("오늘", 1., 1.4), frag(" 저녁", 28.8, 29.9)],
                        ),
                        "seam-nested" if call == 1 => payload(
                            NativePrecision::WordInterval,
                            vec![
                                frag("저녁", 0.3, 0.6),
                                frag(" 같이", 0.65, 1.1),
                                frag(" 먹자", 2., 2.4),
                            ],
                        ),
                        // Two words that overlap inside one window: the worker's own output is
                        // malformed, and that stays fatal.
                        "seam-nested" => payload(
                            NativePrecision::WordInterval,
                            vec![frag("오늘", 0.5, 1.0), frag(" 저녁", 0.8, 1.2)],
                        ),
                        _ => payload(NativePrecision::TokenOnset, vec![frag("నష్టం", 0.2, 0.2)]),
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
                    if scenario == "dies-after-decode" {
                        // Stands in for a warm worker killed while idle.
                        append_event(&active_gen_dir, "DIED");
                        std::process::exit(0);
                    }
                }
                MessageKind::CloseRequest => {
                    append_event(&active_gen_dir, "CLOSE_REQUEST");
                    if scenario.starts_with("close-hang-") {
                        // Hang forever on CloseRequest to prove faulted/cancelled drop skips close().
                        thread::sleep(Duration::from_secs(30));
                        std::process::exit(99);
                    }
                    let ack = Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new())
                        .unwrap();
                    let _ = write_frame(&mut stdout, &ack, 0);
                    let _ = stdout.flush();
                    if matches!(scenario, "happy-slow-exit" | "same-every-call" | "low-ram") {
                        thread::sleep(Duration::from_millis(120));
                    }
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

    // =========================================================================
    // Test fixtures (sealed component dir + sealed model gen dir + leases)
    // =========================================================================

    struct TestFixture {
        _tmp: tempfile::TempDir,
        data_root: PathBuf,
        gen_dir: PathBuf,
        events_log: PathBuf,
        pin: SpeechComponentPin,
        catalog: SpeechPackCatalog,
        family: FamilyDescriptor,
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

    fn make_family(
        revision: &str,
        graph_bytes: &[u8],
        weights_bytes: &[u8],
        tokens_bytes: &[u8],
    ) -> FamilyDescriptor {
        let notice_bytes = b"IndicConformer test notice\n";
        let unit = "speech-pack-indic-600m-ext2";
        FamilyDescriptor {
            schema: 1,
            unit: unit.to_owned(),
            family_id: "indic-600m-ext2".to_owned(),
            revision: revision.to_owned(),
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
                    origin_key: format!("assets/{unit}/{revision}/te.int8.onnx"),
                    size_bytes: graph_bytes.len() as u64,
                    sha256: sha256_hex(graph_bytes),
                },
                PackMember {
                    filename: "indic-conformer-600m.int8.weights".to_owned(),
                    role: MemberRole::Weights,
                    origin_key: format!(
                        "assets/{unit}/{revision}/indic-conformer-600m.int8.weights"
                    ),
                    size_bytes: weights_bytes.len() as u64,
                    sha256: sha256_hex(weights_bytes),
                },
                PackMember {
                    filename: "tokens.txt".to_owned(),
                    role: MemberRole::Tokenizer,
                    origin_key: format!("assets/{unit}/{revision}/tokens.txt"),
                    size_bytes: tokens_bytes.len() as u64,
                    sha256: sha256_hex(tokens_bytes),
                },
                PackMember {
                    filename: "NOTICE.txt".to_owned(),
                    role: MemberRole::Notice,
                    origin_key: format!("assets/{unit}/{revision}/NOTICE.txt"),
                    size_bytes: notice_bytes.len() as u64,
                    sha256: sha256_hex(notice_bytes),
                },
            ],
        }
    }

    fn build_fixture(scenario: &str) -> TestFixture {
        let tmp = tempdir().unwrap();
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let gen_dir = cache_root.join("gen-r1");
        fs::create_dir_all(&data_root).unwrap();
        fs::create_dir_all(&gen_dir).unwrap();

        let graph_bytes = b"mock-graph-r1";
        let weights_bytes = b"mock-weights-r1";
        let tokens_bytes = b"<blk> 0\n";
        fs::write(gen_dir.join("te.int8.onnx"), graph_bytes).unwrap();
        fs::write(
            gen_dir.join("indic-conformer-600m.int8.weights"),
            weights_bytes,
        )
        .unwrap();
        fs::write(gen_dir.join("tokens.txt"), tokens_bytes).unwrap();
        fs::write(gen_dir.join("NOTICE.txt"), b"IndicConformer test notice\n").unwrap();

        let mut family = make_family("r1", graph_bytes, weights_bytes, tokens_bytes);
        if scenario == "ko-words" || scenario == "seam-nested" {
            family.adapter = PackAdapterKind::SherpaCohereV1;
            family.profiles[0].language_tag = "ko".into();
            family.profiles[0].profile_id = "cohere-ko".into();
            family.profiles[0].decoder_member = Some("decoder.onnx".into());
            family.members[0].role = MemberRole::EncoderGraph;
            family.max_window_samples = 480000;
            for (filename, role) in [
                ("decoder.onnx", MemberRole::DecoderGraph),
                ("alignment.json", MemberRole::Alignment),
            ] {
                assert!(SpeechPackCatalog::from_families(vec![family.clone()]).is_err());
                let bytes = filename.as_bytes();
                fs::write(gen_dir.join(filename), bytes).unwrap();
                family.members.push(PackMember {
                    filename: filename.into(),
                    role,
                    origin_key: format!("assets/{}/r1/{filename}", family.unit),
                    size_bytes: bytes.len() as u64,
                    sha256: sha256_hex(bytes),
                });
            }
        }
        let catalog = SpeechPackCatalog::from_families(vec![family.clone()]).unwrap();

        let self_exe = env::current_exe().unwrap();
        let worker_bytes = fs::read(&self_exe).unwrap();
        let ort_bytes = b"mock-ort-runtime-bytes-v1";
        let license_bytes = b"AGPL-3.0-only\n";
        let notice_bytes = b"Third-party notices\n";
        let source_bytes = b"Source directions\n";
        let manifest = SpeechComponentManifest {
            schema: COMPONENT_MANIFEST_SCHEMA.to_owned(),
            component_id: format!("{MOCK_PREFIX}{scenario}"),
            target: host_speech_component_target().unwrap().to_owned(),
            helper_protocol: HelperProtocol::SpeechWorkerV1,
            protocol_version: PROTOCOL_VERSION,
            adapters: vec![if scenario == "ko-words" || scenario == "seam-nested" {
                AdapterKind::SherpaCohereV1
            } else {
                AdapterKind::SherpaNemoCtcV1
            }],
            worker_version: "0.1.0".to_owned(),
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
        TestFixture {
            _tmp: tmp,
            data_root,
            gen_dir,
            events_log,
            pin,
            catalog,
            family,
        }
    }

    struct LeaseDropObserver {
        dropped: Arc<AtomicBool>,
        saw_exiting_marker: Arc<AtomicBool>,
        events_log: PathBuf,
        /// Shared, as an installed lease holds its own lock file.
        _held: fs::File,
    }

    fn use_lock(events_log: &Path, name: &str) -> fs::File {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(events_log.with_file_name(name))
            .unwrap()
    }

    fn hold_use_lock(events_log: &Path, name: &str) -> fs::File {
        let file = use_lock(events_log, name);
        file.lock_shared().unwrap();
        file
    }

    const COMPONENT_LOCK: &str = "component.use.lock";
    const GENERATION_LOCK: &str = "generation.use.lock";

    /// Which of the component and generation an installer could take for itself now.
    fn could_be_replaced(fx: &TestFixture) -> [bool; 2] {
        [COMPONENT_LOCK, GENERATION_LOCK]
            .map(|name| use_lock(&fx.events_log, name).try_lock().is_ok())
    }

    impl Drop for LeaseDropObserver {
        fn drop(&mut self) {
            let log = fs::read_to_string(&self.events_log).unwrap_or_default();
            if log.contains("EXITING") {
                self.saw_exiting_marker.store(true, Ordering::SeqCst);
            }
            self.dropped.store(true, Ordering::SeqCst);
        }
    }

    struct TrackingLeaseInstaller {
        acquire_calls: Arc<AtomicUsize>,
        comp_dropped: Arc<AtomicBool>,
        comp_saw_exiting: Arc<AtomicBool>,
        events_log: PathBuf,
    }

    impl HostSpeechComponentInstaller for TrackingLeaseInstaller {
        fn inspect_missing(
            &self,
            pin: &SpeechComponentPin,
            _data_root: &Path,
        ) -> ComponentMissingPlan {
            ComponentMissingPlan {
                resumable_bytes: 0,
                disk_required_bytes: pin.estimated_disk_required_bytes(0),
            }
        }

        fn ensure_installed(&self, _request: ComponentInstallRequest) -> ComponentInstallOutcome {
            ComponentInstallOutcome::Failed("unexpected_install_call")
        }

        fn acquire_use_lease(
            &self,
            _pin: &SpeechComponentPin,
            _data_root: &Path,
            _cache_root: Option<&Path>,
        ) -> Result<Option<ComponentUseGuard>, &'static str> {
            self.acquire_calls.fetch_add(1, Ordering::SeqCst);
            Ok(Some(Box::new(LeaseDropObserver {
                dropped: Arc::clone(&self.comp_dropped),
                saw_exiting_marker: Arc::clone(&self.comp_saw_exiting),
                events_log: self.events_log.clone(),
                _held: hold_use_lock(&self.events_log, COMPONENT_LOCK),
            })))
        }
    }

    fn make_lease(
        family: &FamilyDescriptor,
        gen_dir: Option<PathBuf>,
        revision: Option<String>,
        with_members: bool,
        guard: Arc<dyn Send + Sync>,
    ) -> GenerationLease {
        let verified_members = if with_members {
            family
                .members
                .iter()
                .map(|m| VerifiedPackMember {
                    filename: m.filename.clone(),
                    size_bytes: m.size_bytes,
                    sha256: m.sha256.clone(),
                })
                .collect()
        } else {
            Vec::new()
        };
        GenerationLease::new(
            InstalledPackGeneration {
                generation_id: family.descriptor_digest(),
                family_id: family.family_id.clone(),
                profile_id: family.profiles[0].profile_id.clone(),
                host_bundle_path: gen_dir,
                revision,
                verified_members,
            },
            guard,
        )
    }

    fn noop_guard() -> Arc<dyn Send + Sync> {
        Arc::new(())
    }

    fn read_events(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    // =========================================================================
    // Tests (AC1 + AC3)
    // =========================================================================

    fn t01_production_dark_fails_closed_with_zero_side_effects() {
        let qualified = matches!(
            (std::env::consts::OS, std::env::consts::ARCH),
            ("linux", "x86_64" | "aarch64")
                | ("macos", "aarch64")
                | ("windows", "x86_64" | "aarch64")
        );
        assert_eq!(
            SpeechComponentPin::production_default().is_some(),
            qualified
        );
        let recognizer = SpeechAdapterRecognizer::production_dark()
            .expect("production_dark must succeed cleanly");
        let fx = build_fixture("happy-slow-exit");
        let empty_data = tempdir().unwrap();
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let err = match recognizer.open_session("te", "indic-600m-ext2-r1-te", &lease) {
            Ok(_) => panic!("dark recognizer must fail closed"),
            Err(err) => err,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_failed_runtime",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "dark open_session must not spawn a worker"
        );
        assert!(
            !empty_data.path().join("components").exists(),
            "dark open_session must not create components dir"
        );
    }

    struct LeaseFlags {
        acquire_calls: Arc<AtomicUsize>,
        comp_dropped: Arc<AtomicBool>,
        comp_saw_exiting: Arc<AtomicBool>,
        gen_dropped: Arc<AtomicBool>,
        gen_saw_exiting: Arc<AtomicBool>,
    }

    impl LeaseFlags {
        fn new() -> Self {
            Self {
                acquire_calls: Arc::new(AtomicUsize::new(0)),
                comp_dropped: Arc::new(AtomicBool::new(false)),
                comp_saw_exiting: Arc::new(AtomicBool::new(false)),
                gen_dropped: Arc::new(AtomicBool::new(false)),
                gen_saw_exiting: Arc::new(AtomicBool::new(false)),
            }
        }

        fn installer(&self, fx: &TestFixture) -> Arc<TrackingLeaseInstaller> {
            Arc::new(TrackingLeaseInstaller {
                acquire_calls: Arc::clone(&self.acquire_calls),
                comp_dropped: Arc::clone(&self.comp_dropped),
                comp_saw_exiting: Arc::clone(&self.comp_saw_exiting),
                events_log: fx.events_log.clone(),
            })
        }

        fn lease(&self, fx: &TestFixture) -> GenerationLease {
            make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                Arc::new(LeaseDropObserver {
                    dropped: Arc::clone(&self.gen_dropped),
                    saw_exiting_marker: Arc::clone(&self.gen_saw_exiting),
                    events_log: fx.events_log.clone(),
                    _held: hold_use_lock(&fx.events_log, GENERATION_LOCK),
                }),
            )
        }

        fn any_released(&self) -> bool {
            self.comp_dropped.load(Ordering::SeqCst) || self.gen_dropped.load(Ordering::SeqCst)
        }

        /// Both leases released, each only after the worker wrote its EXITING marker.
        fn assert_released_after_exit(&self, when: &str) {
            assert!(
                self.comp_dropped.load(Ordering::SeqCst) && self.gen_dropped.load(Ordering::SeqCst),
                "{when}: both leases must be released"
            );
            assert!(
                self.comp_saw_exiting.load(Ordering::SeqCst)
                    && self.gen_saw_exiting.load(Ordering::SeqCst),
                "{when}: both leases must stay held until strictly after child exit"
            );
        }
    }

    fn tracked_recognizer(fx: &TestFixture, flags: &LeaseFlags) -> SpeechAdapterRecognizer {
        SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        )
        .with_installer(flags.installer(fx))
    }

    fn count_lines(log: &str, line: &str) -> usize {
        log.lines().filter(|l| *l == line).count()
    }

    fn decode_one_interval(
        recognizer: &SpeechAdapterRecognizer,
        lease: &GenerationLease,
    ) -> String {
        let mut session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", lease)
            .expect("open_session should succeed");
        session
            .recognize_window(&vec![0.0_f32; 2 * SAMPLE_RATE as usize], &|| false)
            .expect("decode should succeed")
            .text
    }

    fn t02_single_process_reuse_close_request_and_paired_lease_release_after_exit() {
        // 1. One recording: one worker across a 2-window interval and a second interval.
        let fx = build_fixture("happy-slow-exit");
        let flags = LeaseFlags::new();
        let recognizer = tracked_recognizer(&fx, &flags);
        let lease = flags.lease(&fx);
        {
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session should succeed");
            assert_eq!(flags.acquire_calls.load(Ordering::SeqCst), 1);

            // Multi-window interval (20 s -> 2 overlapping windows)
            let pcm_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
            let rec1 = session
                .recognize_window(&pcm_20s, &|| false)
                .expect("multi-window decode should succeed");
            assert_eq!(rec1.text, "నష్టం ఉన్న మాట హోమాలు");

            // Second short interval reuses the same worker process
            let pcm_2s = vec![0.0_f32; 2 * SAMPLE_RATE as usize];
            let rec2 = session
                .recognize_window(&pcm_2s, &|| false)
                .expect("second interval should reuse session");
            assert_eq!(rec2.text, "మళ్ళీ");
            assert!(
                rec2.spans[0].text.starts_with(' '),
                "second non-empty interval must prepend leading space for SherpaNemoCtcV1"
            );

            let info = session.model_info();
            assert_eq!(info.model, "indic-600m-ext2-r1-te");
            assert_eq!(info.device, "cpu");
            assert_eq!(info.compute_type, "speech-worker-v1/sherpa-nemo-ctc-v1");
            let prov = session.provenance();
            assert_eq!(prov.spoken_tag, "te");
            assert_eq!(prov.timing_precision, "token_starts");
            assert_eq!(prov.profile_id, "indic-600m-ext2-r1-te");
        }

        // 2. The finished recording's worker stays warm: nothing closed, nothing released, even
        //    though the caller drops its own hold on the generation lease.
        drop(lease);
        assert!(!flags.any_released(), "a warm worker keeps both leases");
        assert!(!read_events(&fx.events_log).contains("CLOSE_REQUEST"));

        // 3. The next recording with the same worker configuration reuses it.
        let lease2 = flags.lease(&fx);
        assert_eq!(decode_one_interval(&recognizer, &lease2), "మళ్ళీ");
        drop(lease2);
        assert_eq!(flags.acquire_calls.load(Ordering::SeqCst), 1);

        // 4. `flush` closes it and releases both leases strictly after the child exits.
        recognizer.flush();
        flags.assert_released_after_exit("flush");
        let log = read_events(&fx.events_log);
        assert_eq!(
            count_lines(&log, "SPAWN"),
            1,
            "one worker for both recordings: {log}"
        );
        assert_eq!(count_lines(&log, "CLOSE_REQUEST"), 1, "{log}");
        assert_eq!(
            log.lines().filter(|l| l.starts_with("DECODE:")).count(),
            4,
            "2 windows + 1 interval + the second recording's interval: {log}"
        );

        // 5. Idle teardown: released on its own, after the child exits.
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let recognizer =
            tracked_recognizer(&fx, &flags).with_idle_timeout(Some(Duration::from_millis(200)));
        let lease = flags.lease(&fx);
        decode_one_interval(&recognizer, &lease);
        drop(lease);
        assert!(!flags.any_released());
        let deadline = Instant::now() + Duration::from_secs(20);
        while !(flags.comp_dropped.load(Ordering::SeqCst)
            && flags.gen_dropped.load(Ordering::SeqCst))
            && Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(20));
        }
        flags.assert_released_after_exit("idle timeout");
        assert!(read_events(&fx.events_log).contains("CLOSE_REQUEST"));
        drop(recognizer);

        // 6. Dropping the last recognizer clone closes the warm worker.
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let recognizer = tracked_recognizer(&fx, &flags);
        let clone = recognizer.clone();
        let lease = flags.lease(&fx);
        decode_one_interval(&recognizer, &lease);
        drop(lease);
        drop(recognizer);
        assert!(!flags.any_released(), "a live clone keeps the warm worker");
        drop(clone);
        flags.assert_released_after_exit("recognizer drop");

        // 7. With reuse off, each session closes its worker as it drops.
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let recognizer = tracked_recognizer(&fx, &flags).with_idle_timeout(None);
        let lease = flags.lease(&fx);
        decode_one_interval(&recognizer, &lease);
        assert!(flags.comp_dropped.load(Ordering::SeqCst));
        assert!(flags.comp_saw_exiting.load(Ordering::SeqCst));
        drop(lease);
        flags.assert_released_after_exit("immediate close");
        decode_one_interval(&recognizer, &flags.lease(&fx));
        let log = read_events(&fx.events_log);
        assert_eq!(count_lines(&log, "SPAWN"), 2, "{log}");
        assert_eq!(count_lines(&log, "CLOSE_REQUEST"), 2, "{log}");

        // 8. Default `with_component_pin` wires the real `SpeechComponentInstallerAdapter`: the
        //    OS shared C2 `.use.lock` stays held while the worker is warm and is free after flush.
        let default_rec = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let default_lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            Arc::new(()),
        );
        let c2_lock_target = fx
            .data_root
            .join("components")
            .join("speech-worker")
            .join(".locks")
            .join(format!("{}.use", fx.pin.manifest_sha256()));
        let try_exclusive = || {
            solstone_core_journal_io::hold_lock(
                &c2_lock_target,
                solstone_core_journal_io::LockOptions {
                    timeout: Duration::ZERO,
                    ..solstone_core_journal_io::LockOptions::default()
                },
            )
        };
        {
            let _session = default_rec
                .open_session("te", "indic-600m-ext2-r1-te", &default_lease)
                .expect("default real C2 open_session should succeed");
            assert!(
                try_exclusive().is_err(),
                "exclusive C2 lock must fail while the real adapter holds the shared use lease"
            );
        }
        assert!(
            try_exclusive().is_err(),
            "the warm worker keeps the shared C2 use lease"
        );
        default_rec.flush();
        let exclusive_after =
            try_exclusive().expect("exclusive C2 lock must succeed right after flush");
        drop(exclusive_after);
    }

    fn t09_warm_reuse_matches_cold_output_and_closes_on_key_change() {
        // Same recordings through a warm and a cold recognizer give identical recognitions.
        let decode_twice = |idle: Option<Duration>| {
            // A mock whose answer doesn't depend on how many windows its process has decoded.
            let fx = build_fixture("same-every-call");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            )
            .with_idle_timeout(idle);
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut outputs = Vec::new();
            for _ in 0..2 {
                let mut session = recognizer
                    .open_session("te", "indic-600m-ext2-r1-te", &lease)
                    .unwrap();
                outputs.push(
                    session
                        .recognize_window(&vec![0.0_f32; 20 * SAMPLE_RATE as usize], &|| false)
                        .unwrap(),
                );
            }
            recognizer.flush();
            (outputs, count_lines(&read_events(&fx.events_log), "SPAWN"))
        };
        let (warm, warm_spawns) = decode_twice(Some(Duration::from_secs(60)));
        let (cold, cold_spawns) = decode_twice(None);
        assert_eq!((warm_spawns, cold_spawns), (1, 2));
        assert_eq!(
            warm, cold,
            "a reused worker must transcribe exactly like a fresh one"
        );

        // A different worker configuration closes the warm worker before the next spawn.
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let recognizer = tracked_recognizer(&fx, &flags);
        let lease = flags.lease(&fx);
        decode_one_interval(&recognizer, &lease);
        let other_limits = SpeechWorkerLimits {
            decode_timeout: Duration::from_secs(91),
            ..SpeechWorkerLimits::default()
        };
        decode_one_interval(&recognizer.clone().with_limits(other_limits), &lease);
        let log = read_events(&fx.events_log);
        let order: Vec<&str> = log
            .lines()
            .filter(|l| matches!(*l, "SPAWN" | "CLOSE_REQUEST" | "EXITING"))
            .collect();
        assert_eq!(
            order,
            vec!["SPAWN", "CLOSE_REQUEST", "EXITING", "SPAWN"],
            "the mismatched warm worker must exit before another spawns: {log}"
        );
        assert_eq!(flags.acquire_calls.load(Ordering::SeqCst), 2);
        recognizer.flush();
    }

    fn t10_runaway_window_is_retried_once_without_its_last_half_second() {
        let fx = build_fixture("runaway-retry");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        )
        .with_idle_timeout(None);
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let ten_s = vec![0.0_f32; 10 * SAMPLE_RATE as usize];
        let mut session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", &lease)
            .unwrap();

        // Recovered by the retry, with offsets unshifted.
        let rec = session.recognize_window(&ten_s, &|| false).unwrap();
        assert_eq!(rec.text, "నష్టం మాట");
        assert_eq!(rec.spans.len(), 2);
        assert!((rec.spans[0].start - 0.5).abs() < 1e-9);
        assert!((rec.spans[1].start - 2.0).abs() < 1e-9);

        // Runs away again: blank, after exactly one retry.
        let rec = session.recognize_window(&ten_s, &|| false).unwrap();
        assert!(rec.text.is_empty() && rec.spans.is_empty());

        // Too short to retry, and a token-limit stop: one decode each.
        let short = vec![0.0_f32; 3 * SAMPLE_RATE as usize / 2];
        assert!(
            session
                .recognize_window(&short, &|| false)
                .unwrap()
                .text
                .is_empty()
        );
        assert!(
            session
                .recognize_window(&ten_s, &|| false)
                .unwrap()
                .text
                .is_empty()
        );
        drop(session);

        let decodes: Vec<String> = read_events(&fx.events_log)
            .lines()
            .filter(|l| l.starts_with("DECODE:"))
            .map(str::to_owned)
            .collect();
        assert_eq!(
            decodes,
            vec![
                "DECODE:0:160000",
                "DECODE:1:152000",
                "DECODE:2:160000",
                "DECODE:3:152000",
                "DECODE:4:24000",
                "DECODE:5:160000",
            ]
        );
    }

    fn t11_a_warm_worker_that_died_idle_is_replaced_once() {
        let fx = build_fixture("dies-after-decode");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        // Recording 1 decodes; its worker then dies while parked warm.
        assert_eq!(decode_one_interval(&recognizer, &lease), "నష్టం");
        // Recording 2 checks out the dead worker, replaces it, and still transcribes.
        let mut session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", &lease)
            .unwrap();
        let pcm = vec![0.0_f32; 2 * SAMPLE_RATE as usize];
        assert_eq!(
            session.recognize_window(&pcm, &|| false).unwrap().text,
            "నష్టం"
        );
        // The replacement is a fresh worker: when it dies too, that stays fatal.
        let err = session.recognize_window(&pcm, &|| false).unwrap_err();
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::DecodeFailed {
                reason: "speech_worker_process_exited" | "speech_worker_io_failed",
                ..
            }
        ));
        drop(session);
        recognizer.flush();
        let log = read_events(&fx.events_log);
        assert_eq!(count_lines(&log, "SPAWN"), 2, "{log}");
        assert_eq!(count_lines(&log, "DIED"), 2, "{log}");
    }

    fn t12_a_word_nested_across_a_seam_keeps_the_recording_an_intra_window_overlap_does_not() {
        let fx = build_fixture("seam-nested");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default().with_language_pack("ko", "indic-600m-ext2", "cohere-ko"),
        )
        .with_idle_timeout(None);
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let mut session = recognizer.open_session("ko", "cohere-ko", &lease).unwrap();
        let rec = session
            .recognize_window(&vec![0.0_f32; 33 * SAMPLE_RATE as usize], &|| false)
            .expect("a seam disagreement must not fail the recording");
        assert_eq!(rec.text, "오늘 저녁 같이 먹자");
        assert_eq!(rec.spans.len(), 4);
        // The left window's long "저녁" ends where the right window's "같이" starts, and
        // "같이" takes the rest of that interval.
        assert_eq!((rec.spans[1].start, rec.spans[1].end), (28.8, 29.15));
        assert_eq!((rec.spans[2].start, rec.spans[2].end), (29.15, 29.9));
        for pair in rec.spans.windows(2) {
            assert!(pair[0].start < pair[0].end && pair[0].end <= pair[1].start);
        }
        assert!(rec.spans.iter().all(|span| span.start < span.end));
        // An overlap inside a single window is still the worker's fault, and still fatal.
        let err = session
            .recognize_window(&vec![0.0_f32; 2 * SAMPLE_RATE as usize], &|| false)
            .unwrap_err();
        assert!(
            matches!(
                err,
                SpeechAdapterErrorDto::DecodeFailed {
                    reason: "speech_worker_protocol_violation",
                    ..
                }
            ),
            "{err:?}"
        );
    }

    fn t13_a_low_memory_worker_is_never_kept_warm() {
        let fx = build_fixture("low-ram");
        let flags = LeaseFlags::new();
        // Reuse is on by default; the worker reports a low-memory profile.
        let recognizer = tracked_recognizer(&fx, &flags);
        for recording in 1..=2 {
            let lease = flags.lease(&fx);
            assert_eq!(decode_one_interval(&recognizer, &lease), "నష్టం");
            drop(lease);
            flags.assert_released_after_exit(&format!("recording {recording}"));
            assert_eq!(flags.acquire_calls.load(Ordering::SeqCst), recording);
            flags.comp_dropped.store(false, Ordering::SeqCst);
            flags.comp_saw_exiting.store(false, Ordering::SeqCst);
            flags.gen_dropped.store(false, Ordering::SeqCst);
            flags.gen_saw_exiting.store(false, Ordering::SeqCst);
            fs::remove_file(&fx.events_log).ok();
        }
    }

    fn t14_only_the_shared_pack_is_told_the_language() {
        // A v2 worker refuses a field it doesn't know, and the old Vietnamese pack would read a
        // "vi" tag as Korean.
        let catalog = SpeechPackCatalog::compiled().unwrap();
        for (language, family_id, scenario, tag) in [
            ("hi", "indic-600m-ext2", "happy", None),
            ("ko", "ko-nano-ext", "ko-words", None),
            ("vi", "vi-nano-ext", "ko-words", None),
            ("ko", "cohere-nano-ext", "ko-words", Some("ko")),
            ("vi", "cohere-nano-ext", "ko-words", Some("vi")),
            ("ar", "cohere-nano-ext", "ko-words", Some("ar")),
            // The model has names of its own for these two.
            ("en-US", "cohere-nano-ext", "ko-words", Some("en")),
            ("es-419", "cohere-nano-ext", "ko-words", Some("es")),
        ] {
            let fx = build_fixture(scenario);
            let family = catalog.family(family_id).unwrap();
            let profile = &family
                .profiles
                .iter()
                .find(|profile| profile.language_tag == language)
                .unwrap()
                .profile_id;
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                catalog.clone(),
                ReleaseCatalog::default(),
            );
            let mut lease = make_lease(
                family,
                Some(fx.gen_dir.clone()),
                Some(family.revision.clone()),
                true,
                noop_guard(),
            );
            lease.generation.profile_id.clone_from(profile);
            drop(
                recognizer
                    .open_session(language, profile, &lease)
                    .unwrap_or_else(|err| panic!("{language}: {err:?}")),
            );
            let log = read_events(&fx.events_log);
            assert_eq!(
                count_lines(&log, "OPEN_FIELD:profile_id"),
                1,
                "{language}: {log}"
            );
            assert_eq!(count_lines(&log, "OPEN_FIELD:memory_profile"), 0, "{log}");
            let sent: Vec<_> = log
                .lines()
                .filter(|line| line.contains("OPEN_LANGUAGE:"))
                .collect();
            let expected: Vec<_> = tag
                .iter()
                .map(|tag| format!("OPEN_LANGUAGE:\"{tag}\""))
                .collect();
            assert_eq!(sent, expected, "{family_id} for {language}");
        }
    }

    /// What the loop printed, readable while it runs.
    #[derive(Clone, Default)]
    struct Printed(Arc<std::sync::Mutex<Vec<u8>>>);

    impl Write for Printed {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Printed {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }

        fn has(&self, status: JobStatus) -> bool {
            self.text()
                .lines()
                .any(|l| JobStatus::parse(l) == Some(status))
        }

        fn wait_for(&self, status: JobStatus) {
            let deadline = Instant::now() + Duration::from_secs(20);
            while !self.has(status) {
                assert!(Instant::now() < deadline, "no {status:?}: {}", self.text());
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// One process's recordings: the pipe to send more on, and what it answered.
    struct Series {
        pipe: Option<io::PipeWriter>,
        printed: Printed,
        run: Option<thread::JoinHandle<u8>>,
    }

    impl Series {
        fn start(
            recognizer: SpeechAdapterRecognizer,
            host_total_bytes: Option<u64>,
            watched: Vec<PathBuf>,
            idle: Duration,
            mut record: impl FnMut(&SpeechAdapterRecognizer, RecordingSeen) -> u8 + Send + 'static,
        ) -> Self {
            let (read, write) = io::pipe().unwrap();
            #[cfg(unix)]
            let read = fs::File::from(std::os::fd::OwnedFd::from(read));
            #[cfg(windows)]
            let read = fs::File::from(std::os::windows::io::OwnedHandle::from(read));
            let driver =
                RecordingJobsDriver::new(read, recognizer, host_total_bytes, watched, idle);
            let printed = Printed::default();
            let mut output = printed.clone();
            let run = thread::spawn(move || driver.run(&mut output, &mut record));
            Self {
                pipe: Some(write),
                printed,
                run: Some(run),
            }
        }

        fn send(&mut self, sequence: u64) {
            self.send_with(
                sequence,
                Some(format!("{{\"number\":{sequence}}}")),
                Some((sequence * 10).to_string()),
            );
        }

        fn send_with(&mut self, sequence: u64, meta: Option<String>, wait: Option<String>) {
            let job = RecordingJob {
                sequence,
                arguments: vec![format!("recording-{sequence}")],
                segment_meta: meta,
                queue_wait_ms: wait,
            };
            let pipe = self.pipe.as_mut().unwrap();
            pipe.write_all(&job.encode().unwrap()).unwrap();
        }

        fn close_pipe(&mut self) {
            drop(self.pipe.take());
        }

        fn code(&mut self) -> u8 {
            self.run.take().unwrap().join().expect("job loop")
        }
    }

    const LONG: Duration = Duration::from_secs(60);

    fn t15_a_process_s_later_recordings_use_its_warm_worker_and_their_own_values() {
        // What Sense gives a new process. Only the first recording may ever see it.
        temp_env::with_vars(
            [
                ("SEGMENT_META", Some("{\"number\":0}")),
                ("SOL_QUEUE_WAIT_MS", Some("7")),
            ],
            later_recordings_use_their_own_values,
        );
    }

    fn peak_rss_kib() -> Option<u64> {
        let status = fs::read_to_string("/proc/self/status").ok()?;
        let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
        line.split_whitespace().next()?.parse().ok()
    }

    fn later_recordings_use_their_own_values() {
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        // Each recording takes a lease of its own and drops it when it ends. While the
        // process waits, only the worker still holds the first.
        let mut first = Some(flags.lease(&fx));
        let (family, gen_dir) = (fx.family.clone(), fx.gen_dir.clone());
        let (send, seen) = std::sync::mpsc::channel();
        let mut series = Series::start(
            tracked_recognizer(&fx, &flags),
            None,
            Vec::new(),
            LONG,
            move |recognizer, recording| {
                let lease = first.take().unwrap_or_else(|| {
                    let revision = Some("r1".to_owned());
                    make_lease(&family, Some(gen_dir.clone()), revision, true, noop_guard())
                });
                decode_one_interval(recognizer, &lease);
                if recording.arguments == ["first"] {
                    std::hint::black_box(vec![1_u8; 256 * 1024 * 1024]);
                }
                let _ = send.send((recording, peak_rss_kib()));
                0
            },
        );
        series.printed.wait_for(JobStatus::Finished(0));
        for sequence in [1, 2, 3] {
            thread::sleep(Duration::from_millis(2_500));
            assert!(
                !flags.any_released(),
                "the waiting worker keeps both leases"
            );
            assert_eq!(could_be_replaced(&fx), [false, false]);
            if sequence == 3 {
                series.send_with(sequence, None, None);
            } else {
                series.send(sequence);
            }
            series.printed.wait_for(JobStatus::Finished(sequence));
            assert!(series.printed.has(JobStatus::Started(sequence)));
        }
        series.close_pipe();
        assert_eq!(series.code(), 0);
        flags.assert_released_after_exit("pipe closed");
        assert_eq!(could_be_replaced(&fx), [true, true]);
        let log = read_events(&fx.events_log);
        assert_eq!(count_lines(&log, "SPAWN"), 1, "{log}");
        assert_eq!(flags.acquire_calls.load(Ordering::SeqCst), 1);
        let text = series.printed.text();
        assert_eq!(text.matches("worker cold").count(), 1, "{text}");
        assert_eq!(text.matches("worker warm").count(), 3, "{text}");

        let (seen, peaks): (Vec<RecordingSeen>, Vec<_>) = seen.iter().unzip();
        assert_eq!(seen.len(), 4);
        assert_eq!(seen[0].queue_wait_ms, Some(7));
        assert_eq!(seen[0].segment_meta.as_ref().unwrap()["number"], 0);
        for (sequence, recording) in seen.iter().enumerate().take(3).skip(1) {
            assert_eq!(recording.arguments, [format!("recording-{sequence}")]);
            assert_eq!(recording.queue_wait_ms, Some(sequence as u64 * 10));
            let meta = recording.segment_meta.as_ref().expect("its own metadata");
            assert_eq!(meta["number"], sequence);
        }
        // One sent without them has none, not the first one's.
        assert_eq!(seen[3].queue_wait_ms, None);
        assert_eq!(seen[3].segment_meta, None);
        if cfg!(target_os = "linux") {
            let peaks: Vec<u64> = peaks.into_iter().flatten().collect();
            assert_eq!(peaks.len(), 4);
            let largest = peaks[0] - 128 * 1024;
            assert!(peaks[1..].iter().all(|peak| *peak < largest), "{peaks:?}");
        }
    }

    /// Run one recording, let `change` act while the process waits, and return whether the
    /// wait ended by itself.
    fn wait_ends_after(
        watched: Vec<PathBuf>,
        idle: Duration,
        change: impl FnOnce(&mut Series),
    ) -> bool {
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let mut lease = Some(flags.lease(&fx));
        let mut series = Series::start(
            tracked_recognizer(&fx, &flags),
            None,
            watched,
            idle,
            move |recognizer, _| {
                // The recording's own lease ends with it, so only the worker's is left.
                decode_one_interval(recognizer, &lease.take().unwrap());
                0
            },
        );
        series.printed.wait_for(JobStatus::Finished(0));
        assert!(!flags.any_released());
        assert_eq!(could_be_replaced(&fx), [false, false]);
        change(&mut series);
        let deadline = Instant::now() + Duration::from_secs(4);
        let run = series.run.as_ref().unwrap();
        while !run.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let ended = run.is_finished();
        series.close_pipe();
        assert_eq!(series.code(), 0);
        flags.assert_released_after_exit("wait ended");
        assert_eq!(could_be_replaced(&fx), [true, true]);
        ended
    }

    fn t16_a_wait_ends_on_idle_close_or_changed_settings_and_nothing_else() {
        assert!(wait_ends_after(
            Vec::new(),
            Duration::from_millis(500),
            |_| {}
        ));
        assert!(wait_ends_after(Vec::new(), LONG, Series::close_pipe));
        // The same rule watches the settings and the installed packs.
        let dir = tempdir().unwrap();
        let settings = dir.path().join("journal.json");
        let state = dir.path().join("state.json");
        let watched = vec![settings.clone(), state.clone()];
        fs::write(&settings, "{}").unwrap();
        assert!(wait_ends_after(watched.clone(), LONG, |_| {
            fs::write(&settings, "{\"changed\":true}").unwrap();
        }));
        assert!(wait_ends_after(watched.clone(), LONG, |_| {
            fs::write(&state, "{}").unwrap();
        }));
        assert!(wait_ends_after(watched.clone(), LONG, |_| {
            fs::remove_file(&state).unwrap();
        }));
        assert!(!wait_ends_after(watched, LONG, |_| {
            let same = fs::read(&settings).unwrap();
            fs::write(&settings, same).unwrap();
        }));
    }

    fn t17_a_change_during_a_recording_or_a_worker_that_may_not_stay_ends_the_process() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let finished = |scenario: &str, host: Option<u64>, touch: bool| {
            let fx = build_fixture(scenario);
            let flags = LeaseFlags::new();
            let lease = flags.lease(&fx);
            let dir = tempdir().unwrap();
            let settings = dir.path().join("journal.json");
            fs::write(&settings, "{}").unwrap();
            let changed = settings.clone();
            let mut series = Series::start(
                tracked_recognizer(&fx, &flags),
                host,
                vec![settings],
                LONG,
                move |recognizer, _| {
                    let mut session = recognizer
                        .open_session("te", "indic-600m-ext2-r1-te", &lease)
                        .expect("open_session should succeed");
                    session
                        .recognize_window(&vec![0.0_f32; 2 * SAMPLE_RATE as usize], &|| false)
                        .expect("decode should succeed");
                    if touch {
                        fs::write(&changed, "{\"changed\":true}").unwrap();
                    }
                    0
                },
            );
            let deadline = Instant::now() + Duration::from_secs(3);
            while !series.run.as_ref().unwrap().is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
            let waited = series.printed.has(JobStatus::Finished(0));
            series.close_pipe();
            assert_eq!(series.code(), 0);
            flags.assert_released_after_exit("process ended");
            waited
        };
        assert!(finished("same-every-call", Some(16 * GIB), false));
        assert!(!finished("same-every-call", Some(16 * GIB), true));
        assert!(!finished("low-ram", Some(16 * GIB), false));
        // This worker reports no memory profile, so the computer's own memory decides.
        assert!(!finished("same-every-call", Some(8 * GIB), false));
    }

    fn t18_a_recording_that_does_not_succeed_ends_the_process_with_its_code() {
        for code in [1, 69] {
            let fx = build_fixture("same-every-call");
            let flags = LeaseFlags::new();
            let lease = flags.lease(&fx);
            let mut series = Series::start(
                tracked_recognizer(&fx, &flags),
                None,
                Vec::new(),
                LONG,
                move |recognizer, recording| {
                    decode_one_interval(recognizer, &lease);
                    if recording.arguments == ["first"] {
                        0
                    } else {
                        code
                    }
                },
            );
            series.printed.wait_for(JobStatus::Finished(0));
            series.send(1);
            assert_eq!(series.code(), code);
            assert!(!series.printed.has(JobStatus::Finished(1)));
            flags.assert_released_after_exit("failed recording");
        }
        // A decode fault and a cancelled decode each close the worker they had.
        for (scenario, cancel) in [("redaction-decode", false), ("close-hang-cancel", true)] {
            let fx = build_fixture(scenario);
            let flags = LeaseFlags::new();
            let lease = flags.lease(&fx);
            let mut series = Series::start(
                tracked_recognizer(&fx, &flags),
                None,
                Vec::new(),
                LONG,
                move |recognizer, _| {
                    let mut session = recognizer
                        .open_session("te", "indic-600m-ext2-r1-te", &lease)
                        .expect("open_session should succeed");
                    let pcm = vec![0.0_f32; 2 * SAMPLE_RATE as usize];
                    assert!(session.recognize_window(&pcm, &|| cancel).is_err());
                    drop(session);
                    u8::from(!recognizer.is_warm())
                },
            );
            assert_eq!(series.code(), 1, "{scenario}: no worker stays warm");
            assert!(flags.comp_dropped.load(Ordering::SeqCst), "{scenario}");
            assert!(flags.gen_dropped.load(Ordering::SeqCst), "{scenario}");
        }
    }

    fn t19_an_idle_worker_is_closed_before_memory_holds_the_next_recording() {
        let fx = build_fixture("same-every-call");
        let flags = LeaseFlags::new();
        let recognizer = tracked_recognizer(&fx, &flags);
        let readings = std::cell::Cell::new(0);
        // Free memory rises once the worker is gone.
        let available = || {
            readings.set(readings.get() + 1);
            Some(if flags.comp_dropped.load(Ordering::SeqCst) {
                5
            } else {
                3
            })
        };
        assert_eq!(
            memory_for_next_recording(&recognizer, Some(4), &available),
            Some(3),
            "with no worker to close, the reading stands"
        );
        assert_eq!(readings.replace(0), 1);
        let lease = flags.lease(&fx);
        decode_one_interval(&recognizer, &lease);
        drop(lease);
        assert_eq!(
            memory_for_next_recording(&recognizer, Some(3), &available),
            Some(3)
        );
        assert!(recognizer.is_warm(), "enough memory leaves it warm");
        assert_eq!(
            memory_for_next_recording(&recognizer, Some(4), &available),
            Some(5)
        );
        flags.assert_released_after_exit("made room");
    }

    fn t20_the_idle_limit_starts_with_the_wait_and_a_closed_pipe_does_not() {
        // Recognition ends well before the recording does. The limit is shorter than that.
        let idle = Duration::from_millis(700);
        let slow = |close_during: bool| {
            let fx = build_fixture("same-every-call");
            let flags = LeaseFlags::new();
            let lease = flags.lease(&fx);
            let (decoded, after_decode) = std::sync::mpsc::channel();
            let (send_warm, warm) = std::sync::mpsc::channel();
            let mut series = Series::start(
                tracked_recognizer(&fx, &flags),
                None,
                Vec::new(),
                idle,
                move |recognizer, _| {
                    decode_one_interval(recognizer, &lease);
                    decoded.send(()).unwrap();
                    thread::sleep(Duration::from_millis(1_500));
                    send_warm.send(recognizer.is_warm()).unwrap();
                    0
                },
            );
            after_decode.recv().unwrap();
            if close_during {
                series.close_pipe();
            }
            let still_warm = warm.recv().unwrap();
            let waiting = Instant::now();
            assert_eq!(series.code(), 0);
            flags.assert_released_after_exit("recording ended");
            (
                still_warm,
                series.printed.has(JobStatus::Finished(0)),
                waiting.elapsed(),
            )
        };
        let (warm, waited, wait) = slow(false);
        assert!(warm && waited);
        assert!(wait >= idle - Duration::from_millis(100), "{wait:?}");
        let (warm, waited, _) = slow(true);
        assert!(
            !warm && !waited,
            "a closed pipe closes the idle worker at once"
        );
    }

    fn t03_multi_window_window_only_auto_switches_to_zero_overlap_and_preserves_all_3_windows() {
        let fx = build_fixture("window-only-3win");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let mut session = recognizer
            .open_session("te", "indic-600m-ext2-r1-te", &lease)
            .expect("open_session");

        let pcm_33s = vec![0.0_f32; 33 * SAMPLE_RATE as usize];
        let rec = session
            .recognize_window(&pcm_33s, &|| false)
            .expect("WindowOnly 3-window retry should succeed");
        assert_eq!(rec.text, "వార్త ఒకటి వార్త రెండు వార్త మూడు");
        assert_eq!(rec.spans.len(), 3);
        assert!(rec.spans.iter().all(|s| s.precision == "segment"));
        assert!((rec.spans[0].start - 0.0).abs() < 1e-6);
        assert!((rec.spans[0].end - 15.0).abs() < 1e-6);
        assert!((rec.spans[1].start - 15.0).abs() < 1e-6);
        assert!((rec.spans[1].end - 30.0).abs() < 1e-6);
        assert!((rec.spans[2].start - 30.0).abs() < 1e-6);
        assert!((rec.spans[2].end - 33.0).abs() < 1e-6);
        assert_eq!(session.provenance().timing_precision, "segment");

        // Subsequent 16 s interval uses overlap=0 immediately (no wasted overlapped call).
        let pcm_16s = vec![0.0_f32; 16 * SAMPLE_RATE as usize];
        let rec2 = session
            .recognize_window(&pcm_16s, &|| false)
            .expect("subsequent WindowOnly interval should not retry");
        assert_eq!(rec2.spans.len(), 2);
        drop(session);

        let log = read_events(&fx.events_log);
        // Call 0 (overlapped trigger) + calls 1,2,3 (zero-overlap 33s) + calls 4,5 (zero-overlap 16s) = 6
        let decodes = log.lines().filter(|l| l.starts_with("DECODE:")).count();
        assert_eq!(
            decodes, 6,
            "expected 1 trigger + 3 retry + 2 direct decodes: {log}"
        );
    }

    fn t04_cross_interval_and_intra_interval_spacing_plus_midword_and_cjk_negative_twins() {
        // (a) Cross-interval < 0.8 s pause -> single statement + combined.text `"నష్టం హోమాలు"`
        {
            let fx = build_fixture("cross-interval-te");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 4 * SAMPLE_RATE as usize];
            let combined = transcribe_retained_interval_dtos(
                &audio,
                vec![(0.0, 0.5), (0.9, 1.5)], // pause = 0.4 s (< 0.8 s)
                |slice| session.recognize_window(slice, &|| false),
            )
            .expect("transcribe_retained_intervals");
            assert_eq!(combined.text, "నష్టం హోమాలు");
            assert!(!combined.text.contains("  "));
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 1);
            assert_eq!(stmts[0]["text"], "నష్టం హోమాలు");
        }

        // (b) Cross-interval >= 0.8 s pause -> two clean trimmed statements
        {
            let fx = build_fixture("cross-interval-te");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let audio = vec![0.0_f32; 4 * SAMPLE_RATE as usize];
            let combined = transcribe_retained_interval_dtos(
                &audio,
                vec![(0.0, 0.5), (2.0, 3.0)], // pause = 1.5 s (>= 0.8 s)
                |slice| session.recognize_window(slice, &|| false),
            )
            .expect("transcribe_retained_intervals");
            let stmts = statements_from_span_dtos(&combined.spans);
            assert_eq!(stmts.len(), 2);
            assert_eq!(stmts[0]["text"], "నష్టం");
            assert_eq!(stmts[1]["text"], "హోమాలు");
        }

        // (c) All 4 mid-word BPE continuation negative twins (TokenOnset & TokenInterval x both halves)
        for scenario in [
            "midword-onset-first-half",
            "midword-onset-second-half",
            "midword-interval-first-half",
            "midword-interval-second-half",
        ] {
            let fx = build_fixture(scenario);
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let pcm_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
            let rec = session
                .recognize_window(&pcm_20s, &|| false)
                .unwrap_or_else(|e| panic!("{scenario} failed: {e:?}"));
            assert_eq!(
                rec.text, "ఇది అటువంటిది కాదా",
                "{scenario} must never split mid-word BPE continuation"
            );
        }

        // (d) Silent window 0 and window-0-discarded fallback (keep_left == 0): no leading whitespace!
        for scenario in ["silent-win0", "fallback-discard-win0"] {
            let fx = build_fixture(scenario);
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let pcm_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
            let rec = session
                .recognize_window(&pcm_20s, &|| false)
                .unwrap_or_else(|e| panic!("{scenario} failed: {e:?}"));
            assert_eq!(rec.text, "హోమాలు", "{scenario}");
            assert!(
                !rec.spans[0].text.starts_with(char::is_whitespace),
                "{scenario} span 0 must not leak leading whitespace: {:?}",
                rec.spans[0].text
            );
        }

        // (e) Fallback-cut (keep_left > 0 && skip_right == 0) AND overlap == 0 2-window intervals.
        // An overlap as long as the helper's 240_000-sample limit decodes back to back.
        for (overlap, second_call) in [(24_000usize, 104_000), (0, 80_000), (240_000, 80_000)] {
            let fx = build_fixture("fallback-2win");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            )
            .with_overlap_samples(overlap);
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let pcm_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
            let rec = session
                .recognize_window(&pcm_20s, &|| false)
                .expect("fallback/non-overlap 2win");
            assert_eq!(
                rec.text, "నష్టం హోమాలు",
                "overlap={overlap} must not glue words across seam"
            );
            drop(session);
            let log = read_events(&fx.events_log);
            let decodes: Vec<_> = log.lines().filter(|l| l.starts_with("DECODE:")).collect();
            assert_eq!(
                decodes,
                ["DECODE:0:240000", &format!("DECODE:1:{second_call}")],
                "overlap={overlap}"
            );
        }

        // (f) 3-window fallback-then-aligned interval (tests AtomicUnit.text sync for drops_leading_space!)
        {
            let fx = build_fixture("fallback-then-aligned-3win");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let pcm_33s = vec![0.0_f32; 33 * SAMPLE_RATE as usize];
            let rec = session
                .recognize_window(&pcm_33s, &|| false)
                .expect("3-window fallback-then-aligned");
            assert_eq!(
                rec.text, "నష్టం హోమాలు చివర",
                "3-window fallback-then-aligned must preserve space inserted at W0->W1 seam"
            );
        }

        // (g) Unspaced CJK negative twin in transcribe_retained_intervals
        {
            let audio = vec![0.0_f32; 4 * SAMPLE_RATE as usize];
            let mut idx = 0usize;
            let combined =
                transcribe_retained_interval_dtos(&audio, vec![(0.0, 0.5), (0.9, 1.5)], |_slice| {
                    let word = if idx == 0 { "你好" } else { "世界" };
                    idx += 1;
                    Ok(SpeechRecognitionDto {
                        spans: vec![SpeechSpanDto {
                            text: word.to_owned(),
                            start: 0.1,
                            end: 0.2,
                            probability: Some(0.99),
                            precision: "token".to_owned(),
                        }],
                        text: word.to_owned(),
                    })
                })
                .expect("CJK intervals");
            assert_eq!(
                combined.text, "你好世界",
                "unspaced CJK token intervals must concatenate without an inserted ASCII space"
            );
        }
    }

    fn t05_retained_predecessor_and_withdrawal_asymmetry() {
        let fx = build_fixture("happy-slow-exit");
        let r1_family = fx.family.clone();
        let r2_family = make_family("r2", b"mock-graph-r2", b"mock-weights-r2", b"<blk> 0\n");
        let r2_digest = r2_family.descriptor_digest();
        assert_ne!(r1_family.descriptor_digest(), r2_digest);

        // 1. Retained r1 succeeds even when catalog's current r2 is withdrawn!
        let mut cat_r2_withdrawn =
            SpeechPackCatalog::from_families(vec![r2_family.clone()]).unwrap();
        cat_r2_withdrawn.withdraw_family_revision(&r2_family.family_id, "r2");
        cat_r2_withdrawn.withdraw_descriptor_digest(&r2_digest);
        let rec_r2_withdrawn = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r2_withdrawn,
            ReleaseCatalog::default(),
        );
        let lease_r1 = make_lease(
            &r1_family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        {
            let mut session = rec_r2_withdrawn
                .open_session("te", "indic-600m-ext2-r1-te", &lease_r1)
                .expect("retained r1 must still open when r2 is withdrawn");
            let out = session
                .recognize_window(&vec![0.0_f32; 15 * SAMPLE_RATE as usize], &|| false)
                .expect("decode on retained r1");
            assert_eq!(out.text, "నష్టం ఉన్న మాట");
        }
        // Close the warm worker now, so its teardown can't write to the log removed next.
        drop(rec_r2_withdrawn);

        // 2. Withdrawn r1 by digest under admitted r2 fails closed without spawning.
        let _ = fs::remove_file(&fx.events_log);
        let mut cat_r1_digest_withdrawn =
            SpeechPackCatalog::from_families(vec![r2_family.clone()]).unwrap();
        cat_r1_digest_withdrawn.withdraw_descriptor_digest(r1_family.descriptor_digest());
        let rec = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r1_digest_withdrawn,
            ReleaseCatalog::default(),
        );
        let err = match rec.open_session("te", "indic-600m-ext2-r1-te", &lease_r1) {
            Ok(_) => panic!("withdrawn r1 by digest must fail closed"),
            Err(e) => e,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_withdrawn",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "must not spawn on withdrawn r1 digest"
        );

        // 3. Withdrawn r1 by (family_id, "r1") under admitted r2 fails closed without spawning.
        let mut cat_r1_rev_withdrawn =
            SpeechPackCatalog::from_families(vec![r2_family.clone()]).unwrap();
        cat_r1_rev_withdrawn.withdraw_family_revision(&r1_family.family_id, "r1");
        let rec = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r1_rev_withdrawn,
            ReleaseCatalog::default(),
        );
        let err = match rec.open_session("te", "indic-600m-ext2-r1-te", &lease_r1) {
            Ok(_) => panic!("withdrawn r1 by revision must fail closed"),
            Err(e) => e,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_withdrawn",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "must not spawn on withdrawn r1 revision"
        );

        // 4. Current-digest mismatched-revision negative twin:
        //    catalog withdraws (family_id, "r2"), lease supplies r2 digest with revision="r1".
        let mut cat_r2_rev_withdrawn =
            SpeechPackCatalog::from_families(vec![r2_family.clone()]).unwrap();
        cat_r2_rev_withdrawn.withdraw_family_revision(&r2_family.family_id, "r2");
        let rec = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r2_rev_withdrawn,
            ReleaseCatalog::default(),
        );
        let mismatched_rev_lease = make_lease(
            &r2_family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let err = match rec.open_session("te", "indic-600m-ext2-r1-te", &mismatched_rev_lease) {
            Ok(_) => panic!("mismatched revision on current digest must fail closed"),
            Err(e) => e,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_generation_digest_mismatch",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "must not spawn on mismatched revision"
        );

        // 5. Unpopulated/mismatched generation_id without verified_members fails closed without spawn.
        let cat_r2 = SpeechPackCatalog::from_families(vec![r2_family]).unwrap();
        let rec = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            cat_r2,
            ReleaseCatalog::default(),
        );
        let unpopulated_r1_lease = make_lease(
            &r1_family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            false,
            noop_guard(),
        );
        let err = match rec.open_session("te", "indic-600m-ext2-r1-te", &unpopulated_r1_lease) {
            Ok(_) => panic!("predecessor lease without verified_members must fail closed"),
            Err(e) => e,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_generation_digest_mismatch",
                ..
            }
        ));
        assert!(
            !fx.events_log.exists(),
            "must not spawn without verified_members"
        );
    }

    fn t06_strict_raw_precision_and_non_vacuous_prompt_drop_under_close_hang() {
        // 1. Over-claimed WordInterval, TokenOnset+TokenInterval, and first-interval TokenOnset+WindowOnly
        for scenario in [
            "overclaim-word",
            "mixed-onset-interval",
            "mixed-onset-windowonly",
        ] {
            let fx = build_fixture(scenario);
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let pcm_20s = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
            let err = session
                .recognize_window(&pcm_20s, &|| false)
                .expect_err("must reject precision mismatch");
            assert!(
                matches!(
                    err,
                    SpeechAdapterErrorDto::DecodeFailed {
                        reason: "speech_worker_precision_mismatch",
                        ..
                    }
                ),
                "{scenario} returned unexpected {err:?}"
            );
            drop(session);
            if scenario == "mixed-onset-windowonly" {
                let log = read_events(&fx.events_log);
                let decodes = log.lines().filter(|l| l.starts_with("DECODE:")).count();
                assert_eq!(
                    decodes, 2,
                    "mixed-onset-windowonly must NOT trigger WindowOnly retry pass: {log}"
                );
            }
        }

        // 2. Non-vacuous prompt drop on precision mismatch under CloseRequest hang (shutdown_timeout = 3 s)
        {
            let fx = build_fixture("close-hang-precision");
            let comp_dropped = Arc::new(AtomicBool::new(false));
            let comp_saw_exiting = Arc::new(AtomicBool::new(false));
            let acquire_calls = Arc::new(AtomicUsize::new(0));
            let installer = Arc::new(TrackingLeaseInstaller {
                acquire_calls,
                comp_dropped: Arc::clone(&comp_dropped),
                comp_saw_exiting,
                events_log: fx.events_log.clone(),
            });
            let limits = SpeechWorkerLimits {
                shutdown_timeout: Duration::from_secs(3),
                ..SpeechWorkerLimits::default()
            };
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            )
            .with_installer(installer)
            .with_limits(limits);
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );

            let started = Instant::now();
            {
                let mut session = recognizer
                    .open_session("te", "indic-600m-ext2-r1-te", &lease)
                    .expect("open_session");
                let err = session
                    .recognize_window(&vec![0.0_f32; SAMPLE_RATE as usize], &|| false)
                    .expect_err("precision mismatch");
                assert!(matches!(
                    err,
                    SpeechAdapterErrorDto::DecodeFailed {
                        reason: "speech_worker_precision_mismatch",
                        ..
                    }
                ));
                assert!(!comp_dropped.load(Ordering::SeqCst));
            }
            let elapsed = started.elapsed();
            assert!(
                elapsed < Duration::from_secs(1),
                "faulted drop must bypass 3s shutdown_timeout; took {elapsed:?}"
            );
            assert!(comp_dropped.load(Ordering::SeqCst));
            let log = read_events(&fx.events_log);
            assert!(
                !log.contains("CLOSE_REQUEST"),
                "faulted drop must kill immediately without CloseRequest: {log}"
            );
        }

        // 3. Non-vacuous prompt drop on pre-IPC AND mid-decode cancellation under CloseRequest hang
        for pre_cancel in [true, false] {
            let fx = build_fixture("close-hang-cancel");
            let comp_dropped = Arc::new(AtomicBool::new(false));
            let comp_saw_exiting = Arc::new(AtomicBool::new(false));
            let installer = Arc::new(TrackingLeaseInstaller {
                acquire_calls: Arc::new(AtomicUsize::new(0)),
                comp_dropped: Arc::clone(&comp_dropped),
                comp_saw_exiting,
                events_log: fx.events_log.clone(),
            });
            let limits = SpeechWorkerLimits {
                shutdown_timeout: Duration::from_secs(3),
                ..SpeechWorkerLimits::default()
            };
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            )
            .with_installer(installer)
            .with_limits(limits);
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );

            let cancel_flag = Arc::new(AtomicBool::new(pre_cancel));
            let cancel_bg = Arc::clone(&cancel_flag);
            let cancel_handle = if !pre_cancel {
                Some(thread::spawn(move || {
                    thread::sleep(Duration::from_millis(80));
                    cancel_bg.store(true, Ordering::SeqCst);
                }))
            } else {
                None
            };

            let started = Instant::now();
            {
                let mut session = recognizer
                    .open_session("te", "indic-600m-ext2-r1-te", &lease)
                    .expect("open_session");
                let err = session
                    .recognize_window(&vec![0.0_f32; SAMPLE_RATE as usize], &|| {
                        cancel_flag.load(Ordering::SeqCst)
                    })
                    .expect_err("must cancel");
                assert_eq!(err, SpeechAdapterErrorDto::Cancelled);
            }
            if let Some(h) = cancel_handle {
                h.join().unwrap();
            }
            let elapsed = started.elapsed();
            assert!(
                elapsed < Duration::from_secs(1),
                "cancelled drop (pre_cancel={pre_cancel}) must bypass 3s shutdown_timeout; took {elapsed:?}"
            );
            assert!(comp_dropped.load(Ordering::SeqCst));
            let log = read_events(&fx.events_log);
            assert!(
                !log.contains("CLOSE_REQUEST"),
                "cancelled drop must kill immediately without CloseRequest: {log}"
            );
        }
    }

    fn t07_missing_and_non_utf8_bundle_paths_fail_closed_without_spawn() {
        let fx = build_fixture("happy-slow-exit");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default(),
        );

        let missing_lease = make_lease(&fx.family, None, Some("r1".to_owned()), true, noop_guard());
        let err = match recognizer.open_session("te", "indic-600m-ext2-r1-te", &missing_lease) {
            Ok(_) => panic!("missing bundle path must fail closed"),
            Err(e) => e,
        };
        assert!(matches!(
            err,
            SpeechAdapterErrorDto::PrerequisiteUnavailable {
                reason: "speech_pack_bundle_path_missing",
                ..
            }
        ));
        assert!(!fx.events_log.exists());

        #[cfg(unix)]
        {
            use std::ffi::OsString;
            use std::os::unix::ffi::OsStringExt;
            let bad = PathBuf::from(OsString::from_vec(vec![b'/', b't', b'm', b'p', b'/', 0xff]));
            let bad_lease = make_lease(
                &fx.family,
                Some(bad),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let err = match recognizer.open_session("te", "indic-600m-ext2-r1-te", &bad_lease) {
                Ok(_) => panic!("non-utf8 bundle path must fail closed"),
                Err(e) => e,
            };
            assert!(matches!(
                err,
                SpeechAdapterErrorDto::PrerequisiteUnavailable {
                    reason: "speech_pack_bundle_path_non_utf8",
                    ..
                }
            ));
            assert!(!fx.events_log.exists());
        }
    }

    fn t08_redaction_canary_strips_stderr_and_worker_messages() {
        // 1. Startup RuntimeLoadFailed -> PrerequisiteUnavailable("speech_pack_failed_runtime")
        {
            let fx = build_fixture("redaction-startup-runtime");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let err = match recognizer.open_session("te", "indic-600m-ext2-r1-te", &lease) {
                Ok(_) => panic!("must fail on RuntimeLoadFailed"),
                Err(e) => e,
            };
            let SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, detail } = err else {
                panic!("expected PrerequisiteUnavailable, got {err:?}");
            };
            assert_eq!(reason, "speech_pack_failed_runtime");
            let gen_str = fx.gen_dir.to_string_lossy();
            for hay in [reason, detail.as_str()] {
                assert!(!hay.contains(SECRET_STDERR));
                assert!(!hay.contains(SECRET_ERR_MSG));
                assert!(!hay.contains(gen_str.as_ref()));
            }
        }

        // 2. Startup ModelLoadFailed -> PrerequisiteUnavailable("speech_pack_failed_integrity")
        {
            let fx = build_fixture("redaction-startup-model");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let err = match recognizer.open_session("te", "indic-600m-ext2-r1-te", &lease) {
                Ok(_) => panic!("must fail on ModelLoadFailed"),
                Err(e) => e,
            };
            let SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, detail } = err else {
                panic!("expected PrerequisiteUnavailable, got {err:?}");
            };
            assert_eq!(reason, "speech_pack_failed_integrity");
            let gen_str = fx.gen_dir.to_string_lossy();
            for hay in [reason, detail.as_str()] {
                assert!(!hay.contains(SECRET_STDERR));
                assert!(!hay.contains(SECRET_ERR_MSG));
                assert!(!hay.contains(gen_str.as_ref()));
            }
        }

        // 3. Decode InferenceFailed -> DecodeFailed("speech_worker_decode_failed")
        {
            let fx = build_fixture("redaction-decode");
            let recognizer = SpeechAdapterRecognizer::with_component_pin(
                fx.data_root.clone(),
                fx.pin.clone(),
                fx.catalog.clone(),
                ReleaseCatalog::default(),
            );
            let lease = make_lease(
                &fx.family,
                Some(fx.gen_dir.clone()),
                Some("r1".to_owned()),
                true,
                noop_guard(),
            );
            let mut session = recognizer
                .open_session("te", "indic-600m-ext2-r1-te", &lease)
                .expect("open_session");
            let err = session
                .recognize_window(&vec![0.0_f32; SAMPLE_RATE as usize], &|| false)
                .expect_err("must fail on InferenceFailed");
            let SpeechAdapterErrorDto::DecodeFailed { reason, detail } = err else {
                panic!("expected DecodeFailed, got {err:?}");
            };
            assert_eq!(reason, "speech_worker_decode_failed");
            let gen_str = fx.gen_dir.to_string_lossy();
            for hay in [reason, detail.as_str()] {
                assert!(!hay.contains(SECRET_STDERR));
                assert!(!hay.contains(SECRET_ERR_MSG));
                assert!(!hay.contains(gen_str.as_ref()));
            }
        }

        // Suppress unused helper warning if needed.
        let _ = hex_sha('0');
    }

    fn korean_words_across_overlap() {
        let fx = build_fixture("ko-words");
        let recognizer = SpeechAdapterRecognizer::with_component_pin(
            fx.data_root.clone(),
            fx.pin.clone(),
            fx.catalog.clone(),
            ReleaseCatalog::default().with_language_pack("ko", "indic-600m-ext2", "cohere-ko"),
        );
        let lease = make_lease(
            &fx.family,
            Some(fx.gen_dir.clone()),
            Some("r1".to_owned()),
            true,
            noop_guard(),
        );
        let mut session = recognizer.open_session("ko", "cohere-ko", &lease).unwrap();
        let pcm = vec![0.0_f32; 33 * SAMPLE_RATE as usize];
        let rec = session.recognize_window(&pcm, &|| false).unwrap();
        assert_eq!(rec.text, "오늘 저녁 같이 먹자");
        assert_eq!(rec.spans.len(), 4);
        assert!(
            rec.spans
                .windows(2)
                .all(|pair| pair[0].end <= pair[1].start)
        );
        assert!((rec.spans[3].start - 30.5).abs() < 0.001);
        assert_eq!(session.provenance().timing_precision, "word_bounds");
        let rec = session.recognize_window(&pcm, &|| false).unwrap();
        assert_eq!(rec.text.trim(), "오늘 서울.");
        assert_eq!(rec.spans.len(), 2);
        assert_eq!(rec.spans[1].text, " 서울.");
        assert_eq!((rec.spans[1].start, rec.spans[1].end), (29., 29.5));
        for _ in 0..2 {
            let rec = session.recognize_window(&pcm, &|| false).unwrap();
            assert_eq!(rec.text.trim(), "오늘 네.");
            assert_eq!(rec.spans.len(), 2);
            assert_eq!(rec.spans[1].text, " 네.");
            assert!(rec.spans[1].start < rec.spans[1].end);
        }
        let error = session.recognize_window(&pcm, &|| false).unwrap_err();
        assert!(matches!(
            error,
            SpeechAdapterErrorDto::DecodeFailed {
                reason: "speech_worker_precision_mismatch",
                ..
            }
        ));
    }

    type TestFn = (&'static str, fn());

    const TESTS: &[TestFn] = &[
        ("korean_words_across_overlap", korean_words_across_overlap),
        (
            "t01_production_dark_fails_closed_with_zero_side_effects",
            t01_production_dark_fails_closed_with_zero_side_effects,
        ),
        (
            "t02_single_process_reuse_close_request_and_paired_lease_release_after_exit",
            t02_single_process_reuse_close_request_and_paired_lease_release_after_exit,
        ),
        (
            "t03_multi_window_window_only_auto_switches_to_zero_overlap_and_preserves_all_3_windows",
            t03_multi_window_window_only_auto_switches_to_zero_overlap_and_preserves_all_3_windows,
        ),
        (
            "t04_cross_interval_and_intra_interval_spacing_plus_midword_and_cjk_negative_twins",
            t04_cross_interval_and_intra_interval_spacing_plus_midword_and_cjk_negative_twins,
        ),
        (
            "t05_retained_predecessor_and_withdrawal_asymmetry",
            t05_retained_predecessor_and_withdrawal_asymmetry,
        ),
        (
            "t06_strict_raw_precision_and_non_vacuous_prompt_drop_under_close_hang",
            t06_strict_raw_precision_and_non_vacuous_prompt_drop_under_close_hang,
        ),
        (
            "t07_missing_and_non_utf8_bundle_paths_fail_closed_without_spawn",
            t07_missing_and_non_utf8_bundle_paths_fail_closed_without_spawn,
        ),
        (
            "t08_redaction_canary_strips_stderr_and_worker_messages",
            t08_redaction_canary_strips_stderr_and_worker_messages,
        ),
        (
            "t09_warm_reuse_matches_cold_output_and_closes_on_key_change",
            t09_warm_reuse_matches_cold_output_and_closes_on_key_change,
        ),
        (
            "t10_runaway_window_is_retried_once_without_its_last_half_second",
            t10_runaway_window_is_retried_once_without_its_last_half_second,
        ),
        (
            "t11_a_warm_worker_that_died_idle_is_replaced_once",
            t11_a_warm_worker_that_died_idle_is_replaced_once,
        ),
        (
            "t12_a_word_nested_across_a_seam_keeps_the_recording_an_intra_window_overlap_does_not",
            t12_a_word_nested_across_a_seam_keeps_the_recording_an_intra_window_overlap_does_not,
        ),
        (
            "t13_a_low_memory_worker_is_never_kept_warm",
            t13_a_low_memory_worker_is_never_kept_warm,
        ),
        (
            "t14_only_the_shared_pack_is_told_the_language",
            t14_only_the_shared_pack_is_told_the_language,
        ),
        (
            "t15_a_process_s_later_recordings_use_its_warm_worker_and_their_own_values",
            t15_a_process_s_later_recordings_use_its_warm_worker_and_their_own_values,
        ),
        (
            "t16_a_wait_ends_on_idle_close_or_changed_settings_and_nothing_else",
            t16_a_wait_ends_on_idle_close_or_changed_settings_and_nothing_else,
        ),
        (
            "t17_a_change_during_a_recording_or_a_worker_that_may_not_stay_ends_the_process",
            t17_a_change_during_a_recording_or_a_worker_that_may_not_stay_ends_the_process,
        ),
        (
            "t18_a_recording_that_does_not_succeed_ends_the_process_with_its_code",
            t18_a_recording_that_does_not_succeed_ends_the_process_with_its_code,
        ),
        (
            "t19_an_idle_worker_is_closed_before_memory_holds_the_next_recording",
            t19_an_idle_worker_is_closed_before_memory_holds_the_next_recording,
        ),
        (
            "t20_the_idle_limit_starts_with_the_wait_and_a_closed_pipe_does_not",
            t20_the_idle_limit_starts_with_the_wait_and_a_closed_pipe_does_not,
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
