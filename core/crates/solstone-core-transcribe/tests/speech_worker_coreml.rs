// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Speech through the bundled Core ML helper, against a mock helper: which
//! language it is asked for, where recordings are cut, when the pack's lease is released, and
//! what happens to windows the helper blanks or can't time.
//!
//! `harness = false`: the test binary doubles as the mock helper. It is
//! launched with no arguments and the model directory as its working
//! directory, and recognises itself by a file there that names the behaviour
//! to play.

#[cfg(not(unix))]
fn main() {}

#[cfg(unix)]
mod unix {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufReader, BufWriter, Write};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;
    use solstone_core_speech_packs as sp;
    use solstone_core_speech_wire::{
        CloseAck, CoreMlComputeUnits, CoreMlOpenRequest, CoreMlReadyResponse, DecodePayload,
        DecodeRequest, DecodeResponseHeader, DecodedFragment, ErrorCode, ErrorResponse, Frame,
        FrameError, MessageKind, NativePrecision, PROTOCOL_VERSION, SAMPLE_RATE, Suppression,
        read_worker_request_frame, write_frame,
    };
    use solstone_core_system::speech_routing::{GenerationLease, InstalledPackGeneration};
    use solstone_core_transcribe::cohere_coreml::MODEL_FILES;
    use solstone_core_transcribe::test_hooks::{
        SpeechAdapterErrorDto, SpeechAdapterRecognizer, SpeechRecognitionDto,
        statements_from_span_dtos,
    };

    const MODE: &str = "mock-helper.mode";
    const EVENTS: &str = "mock-helper.events";
    const SECOND: usize = SAMPLE_RATE as usize;

    // ========================================================================
    // Mock helper (runs in the child)
    // ========================================================================

    fn record(line: &str) {
        let mut events = OpenOptions::new()
            .create(true)
            .append(true)
            .open(EVENTS)
            .unwrap();
        writeln!(events, "{line}").unwrap();
    }

    fn send(out: &mut dyn Write, frame: Result<Frame, FrameError>) {
        write_frame(out, &frame.unwrap(), usize::MAX).unwrap();
        out.flush().unwrap();
    }

    fn ready_for(open: &CoreMlOpenRequest) -> CoreMlReadyResponse {
        CoreMlReadyResponse {
            protocol_version: PROTOCOL_VERSION,
            adapter: open.adapter,
            profile_id: open.profile_id.clone(),
            model_revision: open.model_revision.clone(),
            decoder_variant: open.decoder_variant,
            worker_version: "1.1.0".to_owned(),
            fluidaudio_version: "0.18.8".to_owned(),
            provider: "coreml".to_owned(),
            encoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
            decoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
            alignment_compute_units: CoreMlComputeUnits::CpuOnly,
            cache_length: 256,
            language_tag: open.language_tag.clone(),
            sample_rate: open.sample_rate,
            max_window_samples: open.max_window_samples,
            max_output_bytes: 4 * 1024 * 1024,
            member_digests: open.members.clone(),
            pid: std::process::id(),
        }
    }

    /// Two words that fill the window right up to its end.
    fn timed(samples_len: u32) -> DecodePayload {
        let word = |join: &str, start_sample, end_sample| DecodedFragment {
            join: join.to_owned(),
            start_sample,
            end_sample,
            confidence: None,
        };
        DecodePayload {
            precision: NativePrecision::WordInterval,
            text: "하나 둘".to_owned(),
            fragments: vec![word("하나", 0, 1_600), word(" 둘", 1_600, samples_len)],
            suppression: None,
        }
    }

    fn untimed(samples_len: u32) -> DecodePayload {
        DecodePayload {
            precision: NativePrecision::WindowOnly,
            text: "통째로".to_owned(),
            fragments: vec![DecodedFragment {
                join: "통째로".to_owned(),
                start_sample: 0,
                end_sample: samples_len,
                confidence: None,
            }],
            suppression: None,
        }
    }

    fn blanked() -> DecodePayload {
        DecodePayload {
            precision: NativePrecision::WordInterval,
            text: String::new(),
            fragments: Vec::new(),
            suppression: Some(Suppression::MaxTokens),
        }
    }

    fn run_mock_helper(mode: &str) -> ! {
        let mut input = BufReader::new(io::stdin().lock());
        let mut output = BufWriter::new(io::stdout().lock());
        let mut window = None;
        let mut decodes = 0;
        loop {
            let Ok(Some(frame)) = read_worker_request_frame(&mut input, window) else {
                std::process::exit(0);
            };
            match frame.kind {
                MessageKind::OpenRequest => {
                    let open: CoreMlOpenRequest = frame.decode_header().unwrap();
                    let pid = std::process::id();
                    record(&format!(
                        "OPEN:{pid}:{}:{}",
                        open.profile_id, open.language_tag
                    ));
                    if mode == "refuses-files" {
                        let error = ErrorResponse::new(
                            None,
                            ErrorCode::VerificationFailed,
                            false,
                            "model file verification failed",
                        );
                        send(
                            &mut output,
                            Frame::encode_json(MessageKind::ErrorResponse, &error, Vec::new()),
                        );
                        std::process::exit(1);
                    }
                    window = Some(open.max_window_samples);
                    send(
                        &mut output,
                        Frame::encode_json(
                            MessageKind::ReadyResponse,
                            &ready_for(&open),
                            Vec::new(),
                        ),
                    );
                }
                MessageKind::DecodeRequest => {
                    let request: DecodeRequest = frame.decode_header().unwrap();
                    record(&format!("DECODE:{}", request.samples_len));
                    if mode == "hangs" {
                        thread::sleep(Duration::from_secs(120));
                    }
                    let payload = match mode {
                        "untimed-second" if decodes == 1 => untimed(request.samples_len),
                        "untimed" => untimed(request.samples_len),
                        "blanks" => blanked(),
                        _ => timed(request.samples_len),
                    };
                    decodes += 1;
                    let header = DecodeResponseHeader {
                        request_id: request.request_id,
                        profile_id: request.profile_id.clone(),
                        audio_sha256: request.audio_sha256.clone(),
                        samples_len: request.samples_len,
                        elapsed_ms: 1,
                    };
                    let body = serde_json::to_vec(&payload).unwrap();
                    send(
                        &mut output,
                        Frame::encode_json(MessageKind::DecodeResponse, &header, body),
                    );
                    if mode == "dies-after-decode" {
                        std::process::exit(3);
                    }
                }
                MessageKind::CloseRequest => {
                    record("CLOSE");
                    send(
                        &mut output,
                        Frame::encode_json(MessageKind::CloseAck, &CloseAck {}, Vec::new()),
                    );
                    std::process::exit(0);
                }
                _ => std::process::exit(2),
            }
        }
    }

    // ========================================================================
    // Fixtures (run in the parent)
    // ========================================================================

    const HELD: u8 = 0;
    const RELEASED_AFTER_EXIT: u8 = 1;
    const RELEASED_EARLY: u8 = 2;

    /// Stands for the pack files a helper has open. Notes whether the newest
    /// helper was gone, and reaped, by the time the last lease dropped.
    struct FilesInUse {
        events: PathBuf,
        released: Arc<AtomicU8>,
    }

    impl Drop for FilesInUse {
        fn drop(&mut self) {
            let running = newest_pid(&self.events).is_some_and(|pid| kill(pid, None).is_ok());
            let how = if running {
                RELEASED_EARLY
            } else {
                RELEASED_AFTER_EXIT
            };
            self.released.store(how, Ordering::SeqCst);
        }
    }

    fn newest_pid(events: &Path) -> Option<Pid> {
        let events = fs::read_to_string(events).ok()?;
        let open = events
            .lines()
            .rev()
            .find(|line| line.starts_with("OPEN:"))?;
        open.split(':').nth(1)?.parse().ok().map(Pid::from_raw)
    }

    struct Pack {
        dir: tempfile::TempDir,
        family: sp::FamilyDescriptor,
    }

    impl Pack {
        /// An installed pack whose files have their real sizes and no content.
        fn installed(mode: &str) -> Self {
            let dir = tempfile::tempdir().unwrap();
            for (path, size, _) in MODEL_FILES {
                let path = dir.path().join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                File::create(path).unwrap().set_len(size).unwrap();
            }
            fs::write(dir.path().join(MODE), mode).unwrap();
            let family = sp::SpeechPackCatalog::compiled()
                .unwrap()
                .family(sp::COHERE_NANO_COREML_FAMILY_ID)
                .unwrap()
                .clone();
            Self { dir, family }
        }

        fn events(&self) -> Vec<String> {
            fs::read_to_string(self.dir.path().join(EVENTS))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect()
        }

        fn decoded_lengths(&self) -> Vec<usize> {
            self.events()
                .iter()
                .filter_map(|line| line.strip_prefix("DECODE:")?.parse().ok())
                .collect()
        }

        fn opens(&self) -> usize {
            self.events()
                .iter()
                .filter(|line| line.starts_with("OPEN:"))
                .count()
        }

        fn lease_of(
            &self,
            profile_id: &str,
            generation_id: String,
        ) -> (GenerationLease, Arc<AtomicU8>) {
            let released = Arc::new(AtomicU8::new(HELD));
            let lease = GenerationLease::new(
                InstalledPackGeneration {
                    generation_id,
                    family_id: self.family.family_id.clone(),
                    profile_id: profile_id.to_owned(),
                    host_bundle_path: Some(self.dir.path().to_path_buf()),
                    revision: Some(self.family.revision.clone()),
                    verified_members: Vec::new(),
                },
                Arc::new(FilesInUse {
                    events: self.dir.path().join(EVENTS),
                    released: Arc::clone(&released),
                }),
            );
            (lease, released)
        }

        fn lease(&self, profile_id: &str) -> (GenerationLease, Arc<AtomicU8>) {
            self.lease_of(profile_id, self.family.descriptor_digest())
        }
    }

    fn recognizer() -> SpeechAdapterRecognizer {
        SpeechAdapterRecognizer::production_dark()
            .unwrap()
            .with_bundled_helper(std::env::current_exe().unwrap())
    }

    /// Steady sound with a 10 ms pause at each of `pauses`, in seconds.
    fn sound(seconds: usize, pauses: &[usize]) -> Vec<f32> {
        let mut samples = vec![0.25_f32; seconds * SECOND];
        for pause in pauses {
            samples[pause * SECOND..pause * SECOND + 160].fill(0.0);
        }
        samples
    }

    const KO: (&str, &str) = ("ko", sp::COHERE_NANO_COREML_KO_PROFILE_ID);
    const VI: (&str, &str) = ("vi", sp::COHERE_NANO_COREML_VI_PROFILE_ID);

    /// One recording from open to drop.
    fn transcribe(
        recognizer: &SpeechAdapterRecognizer,
        (language_tag, profile_id): (&str, &str),
        lease: &GenerationLease,
        samples: &[f32],
    ) -> Result<SpeechRecognitionDto, SpeechAdapterErrorDto> {
        recognizer
            .open_session(language_tag, profile_id, lease)?
            .recognize_window(samples, &|| false)
    }

    fn wait_for_release(released: &AtomicU8) -> u8 {
        let deadline = Instant::now() + Duration::from_secs(20);
        while released.load(Ordering::SeqCst) == HELD && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        released.load(Ordering::SeqCst)
    }

    // ========================================================================
    // Tests
    // ========================================================================

    fn a_batch_shares_one_helper_and_is_cut_at_pauses() {
        let pack = Pack::installed("words");
        let recognizer = recognizer();
        let (lease, first_released) = pack.lease(KO.1);
        {
            let mut session = recognizer.open_session(KO.0, KO.1, &lease).unwrap();
            let rec = session
                .recognize_window(&sound(48, &[14, 31]), &|| false)
                .unwrap();
            assert_eq!(rec.text, "하나 둘 하나 둘 하나 둘");
            assert!(rec.spans.iter().all(|span| span.precision == "word"));
            assert!(rec.spans.iter().all(|span| span.start < span.end));
            assert!(rec.spans.windows(2).all(|w| w[0].end <= w[1].start));
            let starts: Vec<f64> = rec.spans.iter().step_by(2).map(|span| span.start).collect();
            assert_eq!(starts, [0.0, 14.0, 31.0]);
            assert_eq!(rec.spans.last().unwrap().end, 48.0);
            session.recognize_window(&sound(2, &[]), &|| false).unwrap();
            assert_eq!(
                pack.decoded_lengths(),
                [14 * SECOND, 17 * SECOND, 17 * SECOND, 2 * SECOND]
            );

            let info = session.model_info();
            assert_eq!((&*info.model, &*info.device), (KO.1, "coreml"));
            assert_eq!(
                info.compute_type,
                "cohere-coreml-helper-v1/fluidaudio-cohere-v1"
            );
            let provenance = session.provenance();
            assert_eq!(provenance.timing_precision, "word_bounds");
            assert_eq!((&*provenance.spoken_tag, &*provenance.profile_id), KO);
        }
        drop(lease);
        assert_eq!(
            first_released.load(Ordering::SeqCst),
            HELD,
            "the warm helper keeps it"
        );

        // The next Korean recording finds the helper warm. A Vietnamese one needs its own, and
        // the Korean one is gone before it starts.
        transcribe(&recognizer, KO, &pack.lease(KO.1).0, &sound(1, &[])).unwrap();
        assert_eq!(pack.opens(), 1);
        let (lease, released) = pack.lease(VI.1);
        transcribe(&recognizer, VI, &lease, &sound(1, &[])).unwrap();
        drop(lease);
        assert_eq!(first_released.load(Ordering::SeqCst), RELEASED_AFTER_EXIT);
        let events = pack.events();
        let lifecycle: Vec<String> = events
            .iter()
            .filter(|line| !line.starts_with("DECODE:"))
            .map(|line| line.split(':').skip(2).collect::<Vec<_>>().join(":"))
            .collect();
        assert_eq!(
            lifecycle,
            [
                format!("{}:{}", KO.1, KO.0),
                String::new(),
                format!("{}:{}", VI.1, VI.0)
            ],
            "{events:?}"
        );
        assert_eq!(released.load(Ordering::SeqCst), HELD);
        recognizer.flush();
        assert_eq!(released.load(Ordering::SeqCst), RELEASED_AFTER_EXIT);
    }

    fn the_pack_is_released_only_after_the_helper_exits() {
        let second = sound(1, &[]);
        // A single recording closes the helper at once.
        let pack = Pack::installed("words");
        let (lease, released) = pack.lease(KO.1);
        transcribe(&recognizer().with_idle_timeout(None), KO, &lease, &second).unwrap();
        assert_eq!(pack.events().last().unwrap(), "CLOSE");
        drop(lease);
        assert_eq!(released.load(Ordering::SeqCst), RELEASED_AFTER_EXIT);

        // An idle one closes by itself.
        let pack = Pack::installed("words");
        let (lease, released) = pack.lease(KO.1);
        let idle = recognizer().with_idle_timeout(Some(Duration::from_millis(100)));
        transcribe(&idle, KO, &lease, &second).unwrap();
        drop(lease);
        assert_eq!(wait_for_release(&released), RELEASED_AFTER_EXIT);
        assert_eq!(pack.events().last().unwrap(), "CLOSE");

        // One that crashes, and one that refuses its files.
        for (mode, reason) in [
            ("dies-after-decode", None),
            ("refuses-files", Some("speech_pack_failed_integrity")),
        ] {
            let pack = Pack::installed(mode);
            let (lease, released) = pack.lease(KO.1);
            let recognizer = recognizer();
            let outcome = transcribe(&recognizer, KO, &lease, &second);
            match (reason, outcome) {
                (None, Ok(_)) => {}
                (
                    Some(expected),
                    Err(SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, .. }),
                ) => assert_eq!(reason, expected),
                (_, other) => panic!("{mode}: {other:?}"),
            }
            drop(lease);
            recognizer.flush();
            assert_eq!(
                released.load(Ordering::SeqCst),
                RELEASED_AFTER_EXIT,
                "{mode}"
            );
        }

        // One stopped halfway through a window.
        let pack = Pack::installed("hangs");
        let (lease, released) = pack.lease(KO.1);
        let recognizer = recognizer();
        let events = pack.dir.path().join(EVENTS);
        let decoding = || fs::read_to_string(&events).is_ok_and(|log| log.contains("DECODE:"));
        let cancelled = recognizer
            .open_session(KO.0, KO.1, &lease)
            .unwrap()
            .recognize_window(&second, &decoding);
        assert_eq!(cancelled, Err(SpeechAdapterErrorDto::Cancelled));
        drop(lease);
        assert_eq!(released.load(Ordering::SeqCst), RELEASED_AFTER_EXIT);
        assert!(!pack.events().contains(&"CLOSE".to_owned()));
    }

    fn a_helper_that_died_warm_is_replaced_once() {
        let pack = Pack::installed("words");
        let recognizer = recognizer();
        let (lease, _) = pack.lease(KO.1);
        transcribe(&recognizer, KO, &lease, &sound(1, &[])).unwrap();
        let pid = newest_pid(&pack.dir.path().join(EVENTS)).unwrap();
        kill(pid, Signal::SIGKILL).unwrap();
        let rec = transcribe(&recognizer, KO, &lease, &sound(1, &[])).unwrap();
        assert_eq!(rec.text, "하나 둘");
        assert_eq!(pack.opens(), 2);
    }

    fn a_window_blanked_at_the_token_limit_is_not_tried_again() {
        let pack = Pack::installed("blanks");
        let (lease, _) = pack.lease(KO.1);
        let rec = transcribe(&recognizer(), KO, &lease, &sound(10, &[])).unwrap();
        assert!(rec.text.is_empty() && rec.spans.is_empty());
        assert_eq!(pack.decoded_lengths(), [10 * SECOND]);
    }

    fn an_untimed_window_keeps_its_place_among_timed_ones() {
        let pack = Pack::installed("untimed-second");
        let (lease, _) = pack.lease(KO.1);
        let recognizer = recognizer();
        let mut session = recognizer.open_session(KO.0, KO.1, &lease).unwrap();
        let rec = session
            .recognize_window(&sound(48, &[14, 31]), &|| false)
            .unwrap();
        assert_eq!(rec.text, "하나 둘 통째로 하나 둘");
        assert!(rec.spans.windows(2).all(|w| w[0].end <= w[1].start));
        assert_eq!(session.provenance().timing_precision, "word_bounds");
        session.check_publishable(&rec.spans).unwrap();

        let statements = statements_from_span_dtos(&rec.spans);
        let untimed: Vec<_> = statements
            .iter()
            .filter(|statement| statement.contains_key("timing_granularity"))
            .collect();
        assert_eq!(untimed.len(), 1, "{statements:?}");
        assert_eq!(untimed[0]["timing_granularity"], "segment");
        assert_eq!(untimed[0]["text"], "통째로");
        drop(session);

        // Nothing timed at all is a `segment` recording.
        let pack = Pack::installed("untimed");
        let (lease, _) = pack.lease(KO.1);
        let mut session = recognizer.open_session(KO.0, KO.1, &lease).unwrap();
        let rec = session
            .recognize_window(&sound(25, &[12]), &|| false)
            .unwrap();
        assert_eq!(rec.text, "통째로 통째로");
        assert_eq!(session.provenance().timing_precision, "segment");
        session.check_publishable(&rec.spans).unwrap();
    }

    fn nothing_starts_without_the_helper_or_the_exact_pack() {
        let reason =
            |recognizer: &SpeechAdapterRecognizer, lease: &GenerationLease| match recognizer
                .open_session(KO.0, KO.1, lease)
            {
                Err(SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, .. }) => reason,
                Err(other) => panic!("{other:?}"),
                Ok(_) => panic!("opened"),
            };
        let pack = Pack::installed("words");
        let (lease, _) = pack.lease(KO.1);
        let missing = recognizer().with_bundled_helper(pack.dir.path().join("no-such-helper"));
        assert_eq!(reason(&missing, &lease), "speech_pack_failed_runtime");

        let (other, _) = pack.lease_of(KO.1, "0".repeat(64));
        assert_eq!(
            reason(&recognizer(), &other),
            "speech_pack_generation_digest_mismatch"
        );

        fs::remove_file(pack.dir.path().join(MODEL_FILES[3].0)).unwrap();
        assert_eq!(
            reason(&recognizer(), &lease),
            "speech_pack_failed_integrity"
        );
        assert_eq!(pack.opens(), 0);
    }

    /// A journal that had the pack before a language was added has the same files, and the
    /// language is asked for by the name the model has for it.
    fn an_installed_pack_opens_in_a_language_added_later() {
        let pack = Pack::installed("words");
        let mut before = pack.family.clone();
        before
            .profiles
            .retain(|profile| ["ko", "vi"].contains(&profile.language_tag.as_str()));
        assert_eq!(before.profiles.len(), 2);
        let recognizer = recognizer();
        for (language, name) in [
            ("ko", "ko"),
            ("ar", "ar"),
            ("en-US", "en"),
            ("es-419", "es"),
        ] {
            let profile = format!("cohere-nano-coreml-{language}");
            let (lease, _) = pack.lease_of(&profile, before.descriptor_digest());
            transcribe(&recognizer, (language, &profile), &lease, &sound(1, &[])).unwrap();
            recognizer.flush();
            let events = pack.events();
            let open = events.iter().rfind(|line| line.starts_with("OPEN:"));
            assert!(
                open.unwrap().ends_with(&format!(":{profile}:{name}")),
                "{events:?}"
            );
        }
    }

    type TestFn = fn();

    const TESTS: &[(&str, TestFn)] = &[
        (
            "a_batch_shares_one_helper_and_is_cut_at_pauses",
            a_batch_shares_one_helper_and_is_cut_at_pauses,
        ),
        (
            "the_pack_is_released_only_after_the_helper_exits",
            the_pack_is_released_only_after_the_helper_exits,
        ),
        (
            "a_helper_that_died_warm_is_replaced_once",
            a_helper_that_died_warm_is_replaced_once,
        ),
        (
            "a_window_blanked_at_the_token_limit_is_not_tried_again",
            a_window_blanked_at_the_token_limit_is_not_tried_again,
        ),
        (
            "an_untimed_window_keeps_its_place_among_timed_ones",
            an_untimed_window_keeps_its_place_among_timed_ones,
        ),
        (
            "nothing_starts_without_the_helper_or_the_exact_pack",
            nothing_starts_without_the_helper_or_the_exact_pack,
        ),
        (
            "an_installed_pack_opens_in_a_language_added_later",
            an_installed_pack_opens_in_a_language_added_later,
        ),
    ];

    pub fn main() {
        if std::env::args_os().len() == 1
            && let Ok(mode) = fs::read_to_string(MODE)
        {
            run_mock_helper(&mode);
        }
        let mut list_only = false;
        let mut exact = false;
        let mut filters: Vec<String> = Vec::new();
        let mut args = std::env::args().skip(1);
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
}

#[cfg(unix)]
fn main() {
    unix::main();
}
