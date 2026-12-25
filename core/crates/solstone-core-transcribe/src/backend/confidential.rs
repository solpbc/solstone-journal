// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Confidential hosted-STT routing, attestation, and one-request transport.

/// Content-free progress of the application request on an admitted channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfidentialIoPhase {
    /// The complete request was flushed; response reading is about to begin.
    RequestFlushed,
    /// Response reading returned or unwound, including transport failure.
    ResponseFinished,
}

struct TranscribeControl<'a> {
    locale: &'a str,
    observation: Option<&'a solstone_core_brain::BrainObservationSink>,
    checkpoint: &'a dyn Fn() -> Result<(), TranscribeError>,
    service_io: &'a dyn Fn(ConfidentialIoPhase),
}

struct ResponseObservation<'a>(&'a dyn Fn(ConfidentialIoPhase));

impl Drop for ResponseObservation<'_> {
    fn drop(&mut self) {
        (self.0)(ConfidentialIoPhase::ResponseFinished);
    }
}

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use getrandom::fill as fill_random;
use serde_json::{Map, Value};
use solstone_core_journal_config::JournalConfigRead;
use solstone_core_local::{ByoEndpoint, LocalEndpointResolution, resolve_local_endpoint};
use solstone_core_observe_audio::{SAMPLE_RATE, audio_to_wav_bytes};
use solstone_core_spp_ratls::{
    AttestationFailureKind, AttestationState, AttestationStateStore, AttestedIo,
    NvattestEnsureStatus, SystemAdmissionClock, establish_fresh_production_channel,
    establish_fresh_production_channel_with_clock,
};
use solstone_core_system::speech_routing::{HostedSpeechCapabilities, HostedSpeechCapability};

use crate::TranscribeError;
use crate::backend::confidential_v2::{
    HostedV2Control, HostedV2SampleFormat, HostedV2Session, classify_v2_samples,
    open_hosted_v2_session_for_input, recognize_retained_audio_with_reopen,
};
use crate::backend::parakeet_cpp::{WordContractError, parse_verbose_json};
use crate::speech::{ModelInfo, Recognition, needs_seam_space, seam_spacing_for_hosted_language};

/// The confidential ASR shim bounds a request by BYTES, not by duration.
///
/// `asr_shim.py` on the engine: `MAX_REQUEST_BYTES = 11 * 1024 * 1024`, commented
/// "canonical 300s WAV is ~9.6 MB; allow validator tolerance + multipart framing".
/// ⚠ There is **no** server-side duration limit. This client used to mirror that
/// budget as a flat 300-second cap, which is a proxy rather than the contract -- and
/// it refused 301-305 s recordings the server would have accepted, because a 302 s
/// PCM16 WAV is about 9.7 MB with ~1.3 MB to spare.
///
/// Measured on an owner's journal 2026-09-01: 60 `confidential_audio_too_long`
/// refusals, all just over the proxy and all comfortably inside the real budget.
pub(crate) const CONFIDENTIAL_STT_MAX_REQUEST_BYTES: usize = 11 * 1024 * 1024;

/// Headroom for the multipart envelope wrapped around the WAV payload.
const CONFIDENTIAL_STT_ENVELOPE_BYTES: usize = 64 * 1024;

/// The request size a PCM16 WAV of `samples` will occupy, envelope included.
pub(crate) fn confidential_request_bytes(samples: usize) -> usize {
    solstone_core_observe_audio::wav_bytes_for_samples(samples)
        .saturating_add(CONFIDENTIAL_STT_ENVELOPE_BYTES)
}

/// Whether that request fits the shim's budget.
pub(crate) fn confidential_request_fits(samples: usize) -> bool {
    confidential_request_bytes(samples) <= CONFIDENTIAL_STT_MAX_REQUEST_BYTES
}

const ATTESTED_CHANNEL_TIMEOUT: Duration = Duration::from_secs(120);
const TRANSCRIBE_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RESPONSE_HEADERS: usize = 16 * 1024;
const MAX_RESPONSE_BODY: usize = 8 * 1024 * 1024;
const MULTIPART_BOUNDARY_PREFIX: &str = "solstone-confidential-stt-";

/// Return the `services.confidential` object only when both levels are objects.
pub(crate) fn confidential_provenance(config: &JournalConfigRead) -> Option<Map<String, Value>> {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("services"))
        .and_then(Value::as_object)
        .and_then(|services| services.get("confidential"))
        .and_then(Value::as_object)
        .cloned()
}

/// Whether configuration resolves to a credentialed confidential BYO endpoint.
pub(crate) fn confidential_channel_plausible(config: &JournalConfigRead) -> bool {
    matches!(
        config.config.as_ref().map(resolve_local_endpoint),
        Some(LocalEndpointResolution::Byo(ByoEndpoint {
            is_confidential: true,
            credential: Some(_),
            ..
        }))
    )
}

/// Whether a registered STT backend keeps raw audio on this machine.
pub(crate) fn is_local_backend(name: &str) -> bool {
    matches!(name, "parakeet" | "parakeet-cpp")
}

/// Refuse remote STT before raw audio can leave an active confidential lane.
pub(crate) fn refuse_confidential_egress(
    config: &JournalConfigRead,
    backend: &str,
    confidential_audio_enabled: bool,
) -> Result<(), TranscribeError> {
    if confidential_provenance(config).is_none() {
        return if backend == "confidential" {
            Err(deferred(
                "confidential_lane_inactive",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active",
                    [],
                ),
            ))
        } else {
            Ok(())
        };
    }

    if is_local_backend(backend) {
        return Ok(());
    }
    if backend == "confidential" {
        return if confidential_audio_enabled {
            Ok(())
        } else {
            Err(deferred(
                "confidential_audio_disabled",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled",
                    [],
                ),
            ))
        };
    }

    Err(deferred(
        "confidential_egress_blocked",
        crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio",
            [("backend", &(format!("{backend:?}")))],
        ),
    ))
}

#[cfg(test)]
pub(crate) fn transcribe_with<R, E, S>(
    audio: &[f32],
    journal_path: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    readiness: R,
    establish: E,
) -> Result<(Recognition, ModelInfo), TranscribeError>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    S: AttestedIo,
    E: FnOnce(
        &solstone_core_spp_ratls::RatlsEndpoint,
        &Path,
        Duration,
    ) -> Result<(solstone_core_spp_ratls::CompositeVerdict, S), &'static str>,
{
    transcribe_with_checkpoint(
        audio,
        journal_path,
        config,
        state,
        readiness,
        establish,
        TranscribeControl {
            locale: solstone_core_cli_copy::ENGLISH,
            observation: None,
            checkpoint: &|| Ok(()),
            service_io: &|_| {},
        },
    )
}

fn platform_nvattest_dir(config: &JournalConfigRead, journal_path: &Path) -> PathBuf {
    #[cfg(not(windows))]
    {
        let _ = (config, journal_path);
        PathBuf::new()
    }
    #[cfg(windows)]
    {
        solstone_core_spp_ratls::resolve_nvattest_dir(config.config.as_ref(), journal_path)
    }
}

fn platform_nvattest_readiness(dir: &Path) -> NvattestEnsureStatus {
    #[cfg(not(windows))]
    {
        let _ = dir;
        match solstone_core_spp_ratls::resolve_nvattest_from_current_exe() {
            Ok(_) => NvattestEnsureStatus::AlreadyInstalled,
            Err(refusal) => match refusal.failure.reason_code {
                "nvattest_integrity_failed" => NvattestEnsureStatus::IntegrityFailed,
                _ => NvattestEnsureStatus::Unavailable,
            },
        }
    }
    #[cfg(windows)]
    {
        solstone_core_spp_ratls::check_nvattest_readiness(dir)
    }
}

fn transcribe_with_checkpoint<R, E, S>(
    audio: &[f32],
    journal_path: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    readiness: R,
    establish: E,
    control: TranscribeControl<'_>,
) -> Result<(Recognition, ModelInfo), TranscribeError>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    S: AttestedIo,
    E: FnOnce(
        &solstone_core_spp_ratls::RatlsEndpoint,
        &Path,
        Duration,
    ) -> Result<(solstone_core_spp_ratls::CompositeVerdict, S), &'static str>,
{
    (control.checkpoint)()?;
    let endpoint = confidential_endpoint(config)?;
    if endpoint.credential.is_none() {
        return Err(deferred(
            "hosted_transcribe_unreachable",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential",
                [],
            ),
        ));
    }
    let wav = audio_to_wav_bytes(audio, SAMPLE_RATE).map_err(|error| {
        deferred(
            "confidential_audio_encode_failed",
            crate::TranscribeDetail::from(&error),
        )
    })?;
    let now = SystemTime::now();
    let nvattest_dir = platform_nvattest_dir(config, journal_path);
    let mut channel = solstone_core_spp_ratls::perform_fresh_reattest_with(
        state,
        &endpoint.base_url,
        &nvattest_dir,
        ATTESTED_CHANNEL_TIMEOUT,
        readiness,
        establish,
    )
    .map_err(|failure| {
        if let Some(held_config) = config.config.as_ref() {
            solstone_core_brain::record_confidential_attestation_refusal_observed(
                journal_path,
                held_config,
                failure.reason_code,
                control.observation,
                solstone_core_brain::RuntimeRefusalCaller::Transcription,
                solstone_core_brain::ObservationPhase::TranscriptionReattest,
                None,
            );
        }
        if let Err(error) = solstone_core_brain::record_transcription_verification(
            journal_path,
            failure.reason_code,
            &endpoint.base_url,
        ) {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    control.locale,
                    "journal.cli.transcribe.stage.confidential.verification.record",
                    [("path", &(journal_path.display())), ("error", &(error))]
                )
            );
        }
        deferred_from_attestation(state, now)
    })?;
    (control.checkpoint)()?;
    if let Err(error) = solstone_core_brain::clear_transcription_verification(journal_path) {
        log::warn!(
            "{}",
            solstone_core_cli_copy::display_for(
                control.locale,
                "journal.cli.transcribe.stage.confidential.verification.clear",
                [("path", &(journal_path.display())), ("error", &(error))]
            )
        );
    }
    if let Err(code) = solstone_core_spp_ratls::send_admission_probe(
        &mut channel.stream,
        &channel.host,
        endpoint.credential.as_deref(),
        TRANSCRIBE_TIMEOUT,
    ) {
        return Err(deferred(
            code,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed",
                [],
            ),
        ));
    }
    (control.checkpoint)()?;
    let response = send_multipart_request(
        &mut channel.stream,
        &channel.host,
        endpoint.credential.as_deref(),
        &wav,
        TRANSCRIBE_TIMEOUT,
        control.service_io,
    )
    .map_err(hosted_transcribe_transport_error)?;
    hosted_response(response)
}

/// Send one baseline hosted v1 transcription over a freshly attested channel.
pub(crate) fn transcribe(
    locale: &str,
    audio: &[f32],
    journal_path: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
) -> Result<(Recognition, ModelInfo), TranscribeError> {
    transcribe_cancellable(
        locale,
        audio,
        journal_path,
        config,
        state,
        &|| Ok(()),
        &|_| {},
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn transcribe_cancellable(
    locale: &str,
    audio: &[f32],
    journal_path: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    service_io: &dyn Fn(ConfidentialIoPhase),
    observation: Option<&solstone_core_brain::BrainObservationSink>,
) -> Result<(Recognition, ModelInfo), TranscribeError> {
    #[cfg(all(test, feature = "full-tests"))]
    if CONFIDENTIAL_SEND_HOOK.with(|cell| cell.get()) {
        CONFIDENTIAL_SENDS.with(|cell| cell.borrow_mut().push(audio.len()));
        if let Some(status) = CONFIDENTIAL_SEND_STATUS.with(|cell| cell.get()) {
            return hosted_response(HttpResponse {
                status,
                body: Vec::new(),
            });
        }
        return Ok((
            Recognition {
                text: "c.".to_owned(),
                spans: vec![crate::speech::SpeechSpan {
                    precision: crate::speech::Precision::Word,
                    text: "c.".to_owned(),
                    start: 0.0,
                    end: 0.2,
                    probability: None,
                }],
            },
            ModelInfo {
                model: "confidential-stub".to_owned(),
                device: "cpu".to_owned(),
                compute_type: "f32".to_owned(),
            },
        ));
    }
    transcribe_with_checkpoint(
        audio,
        journal_path,
        config,
        state,
        platform_nvattest_readiness,
        establish_fresh_production_channel,
        TranscribeControl {
            locale,
            observation,
            checkpoint,
            service_io,
        },
    )
}

#[cfg(not(all(test, feature = "full-tests")))]
type ActiveHostedV2Session =
    HostedV2Session<solstone_core_spp_ratls::AttestedChannel, SystemAdmissionClock>;

#[cfg(all(test, feature = "full-tests"))]
type ActiveHostedV2Session = HostedV2Session<BoxedAttestedIo, BoxedAdmissionClock>;

/// Recording-scoped hosted speech v2 runner that keeps additional-language transcription
/// strictly on `POST /v2/audio/transcriptions` with zero v1 fallback.
pub(crate) struct HostedV2Runner<'a> {
    language_tag: &'a str,
    profile_id: &'a str,
    locale: &'a str,
    journal_path: &'a Path,
    config: &'a JournalConfigRead,
    state: &'a AttestationStateStore,
    hosted_caps: &'a HostedSpeechCapabilities,
    checkpoint: &'a dyn Fn() -> Result<(), TranscribeError>,
    service_io: &'a dyn Fn(ConfidentialIoPhase),
    observation: Option<&'a solstone_core_brain::BrainObservationSink>,
    session: Option<ActiveHostedV2Session>,
    pinned_tuple: Option<HostedSpeechCapability>,
    recording_requires_exact_f32: bool,
    last_emitted_char: Option<char>,
}

impl<'a> HostedV2Runner<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        language_tag: &'a str,
        profile_id: &'a str,
        locale: &'a str,
        journal_path: &'a Path,
        config: &'a JournalConfigRead,
        state: &'a AttestationStateStore,
        hosted_caps: &'a HostedSpeechCapabilities,
        checkpoint: &'a dyn Fn() -> Result<(), TranscribeError>,
        service_io: &'a dyn Fn(ConfidentialIoPhase),
        observation: Option<&'a solstone_core_brain::BrainObservationSink>,
    ) -> Self {
        Self {
            language_tag,
            profile_id,
            locale,
            journal_path,
            config,
            state,
            hosted_caps,
            checkpoint,
            service_io,
            observation,
            session: None,
            pinned_tuple: None,
            recording_requires_exact_f32: false,
            last_emitted_char: None,
        }
    }

    pub(crate) fn set_recording_requires_exact_f32(&mut self, required: bool) {
        self.recording_requires_exact_f32 = required;
    }

    pub(crate) fn admitted_tuple(&self) -> Option<&HostedSpeechCapability> {
        self.pinned_tuple.as_ref()
    }

    pub(crate) fn recognize_interval(
        &mut self,
        pcm_16k_mono: &[f32],
    ) -> Result<(Recognition, ModelInfo), TranscribeError> {
        let interval_requires_exact_f32 = matches!(
            classify_v2_samples(pcm_16k_mono)?,
            HostedV2SampleFormat::PcmF32Le
        );
        let require_exact_f32 = self.recording_requires_exact_f32 || interval_requires_exact_f32;
        let language_tag = self.language_tag;
        let profile_id = self.profile_id;
        let locale = self.locale;
        let journal_path = self.journal_path;
        let config = self.config;
        let state = self.state;
        let hosted_caps = self.hosted_caps;
        let checkpoint = self.checkpoint;
        let service_io = self.service_io;
        let observation = self.observation;
        let nvattest_dir = platform_nvattest_dir(config, journal_path);

        let (mut recognition, info) = recognize_retained_audio_with_reopen(
            &mut self.session,
            &mut self.pinned_tuple,
            pcm_16k_mono,
            |expected_tuple| {
                open_hosted_v2_runner_session(
                    language_tag,
                    profile_id,
                    journal_path,
                    &nvattest_dir,
                    config,
                    state,
                    hosted_caps,
                    expected_tuple,
                    require_exact_f32,
                    HostedV2Control {
                        locale,
                        observation,
                        checkpoint,
                        service_io,
                    },
                )
            },
            checkpoint,
            service_io,
        )?;

        if !recognition.spans.is_empty() {
            if let Some(prev_ch) = self.last_emitted_char {
                let mut left_buf = [0u8; 4];
                let left_str = prev_ch.encode_utf8(&mut left_buf);
                let spacing = seam_spacing_for_hosted_language(self.language_tag);
                if needs_seam_space(spacing, left_str, &recognition.spans[0].text) {
                    recognition.spans[0].text.insert(0, ' ');
                }
            }
            if let Some(ch) = recognition
                .spans
                .iter()
                .rev()
                .find_map(|s| s.text.chars().next_back())
            {
                self.last_emitted_char = Some(ch);
            }
        }

        Ok((recognition, info))
    }
}

#[cfg(not(all(test, feature = "full-tests")))]
#[allow(clippy::too_many_arguments)]
fn open_hosted_v2_runner_session(
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    nvattest_dir: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    expected_tuple: Option<&HostedSpeechCapability>,
    require_exact_f32: bool,
    control: HostedV2Control<'_>,
) -> Result<ActiveHostedV2Session, TranscribeError> {
    open_hosted_v2_session_for_input(
        language_tag,
        profile_id,
        journal_path,
        nvattest_dir,
        config,
        state,
        hosted_caps,
        expected_tuple,
        require_exact_f32,
        SystemAdmissionClock,
        platform_nvattest_readiness,
        establish_fresh_production_channel_with_clock,
        control,
    )
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct BoxedAttestedIo(pub(crate) Box<dyn AttestedIo>);

#[cfg(all(test, feature = "full-tests"))]
impl std::io::Read for BoxedAttestedIo {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

#[cfg(all(test, feature = "full-tests"))]
impl std::io::Write for BoxedAttestedIo {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

#[cfg(all(test, feature = "full-tests"))]
impl AttestedIo for BoxedAttestedIo {
    fn set_io_timeout(&mut self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.0.set_io_timeout(timeout)
    }

    fn set_io_deadline(&mut self, deadline: Option<std::time::Instant>) -> std::io::Result<()> {
        self.0.set_io_deadline(deadline)
    }

    fn trailing_after_body(&mut self) -> std::io::Result<solstone_core_spp_ratls::Trailing> {
        self.0.trailing_after_body()
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct BoxedAdmissionClock(pub(crate) Box<dyn solstone_core_spp_ratls::AdmissionClock>);

#[cfg(all(test, feature = "full-tests"))]
impl solstone_core_spp_ratls::AdmissionClock for BoxedAdmissionClock {
    fn now_system(&self) -> SystemTime {
        self.0.now_system()
    }

    fn now_monotonic(&self) -> std::time::Instant {
        self.0.now_monotonic()
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) type HostedV2TestEstablishResult = Result<
    (
        solstone_core_spp_ratls::CompositeVerdict,
        Box<dyn AttestedIo>,
    ),
    &'static str,
>;

#[cfg(all(test, feature = "full-tests"))]
pub(crate) type HostedV2TestEstablishFn = Box<
    dyn FnMut(
        &solstone_core_spp_ratls::RatlsEndpoint,
        &Path,
        Duration,
    ) -> HostedV2TestEstablishResult,
>;

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct HostedV2TestTransport {
    pub(crate) readiness: Box<dyn FnMut(&Path) -> NvattestEnsureStatus>,
    pub(crate) establish: HostedV2TestEstablishFn,
    pub(crate) make_clock: Box<dyn FnMut() -> Box<dyn solstone_core_spp_ratls::AdmissionClock>>,
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct HostedV2TestTransportGuard {
    previous: Option<HostedV2TestTransport>,
}

#[cfg(all(test, feature = "full-tests"))]
impl Drop for HostedV2TestTransportGuard {
    fn drop(&mut self) {
        let prev = self.previous.take();
        HOSTED_V2_TEST_TRANSPORT.with(|cell| {
            *cell.borrow_mut() = prev;
        });
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn install_hosted_v2_test_transport(
    transport: HostedV2TestTransport,
) -> HostedV2TestTransportGuard {
    let previous = HOSTED_V2_TEST_TRANSPORT.with(|cell| cell.borrow_mut().replace(transport));
    HostedV2TestTransportGuard { previous }
}

#[cfg(all(test, feature = "full-tests"))]
#[allow(clippy::too_many_arguments)]
fn open_hosted_v2_runner_session(
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    nvattest_dir: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    expected_tuple: Option<&HostedSpeechCapability>,
    require_exact_f32: bool,
    control: HostedV2Control<'_>,
) -> Result<ActiveHostedV2Session, TranscribeError> {
    let has_test_transport = HOSTED_V2_TEST_TRANSPORT.with(|cell| cell.borrow().is_some());
    if has_test_transport {
        let clock = HOSTED_V2_TEST_TRANSPORT.with(|cell| {
            let mut slot = cell.borrow_mut();
            let transport = slot.as_mut().expect("checked above");
            BoxedAdmissionClock((transport.make_clock)())
        });
        return open_hosted_v2_session_for_input(
            language_tag,
            profile_id,
            journal_path,
            nvattest_dir,
            config,
            state,
            hosted_caps,
            expected_tuple,
            require_exact_f32,
            clock,
            |dir| {
                HOSTED_V2_TEST_TRANSPORT.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let transport = slot.as_mut().expect("test transport installed");
                    (transport.readiness)(dir)
                })
            },
            |endpoint, dir, timeout, establish_clock| {
                HOSTED_V2_TEST_TRANSPORT.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let transport = slot.as_mut().expect("test transport installed");
                    let (verdict, stream) = (transport.establish)(endpoint, dir, timeout)?;
                    let admission = solstone_core_spp_ratls::ChannelAdmission::admit(
                        verdict.gpu.status,
                        establish_clock.now_system(),
                        establish_clock.now_monotonic(),
                    )
                    .map_err(|error| error.reason_code)?;
                    Ok((verdict, admission, BoxedAttestedIo(stream)))
                })
            },
            control,
        );
    }
    open_hosted_v2_session_for_input(
        language_tag,
        profile_id,
        journal_path,
        nvattest_dir,
        config,
        state,
        hosted_caps,
        expected_tuple,
        require_exact_f32,
        BoxedAdmissionClock(Box::new(SystemAdmissionClock)),
        platform_nvattest_readiness,
        |endpoint, dir, timeout, establish_clock| {
            establish_fresh_production_channel_with_clock(endpoint, dir, timeout, establish_clock)
                .map(|(verdict, admission, ch)| (verdict, admission, BoxedAttestedIo(Box::new(ch))))
        },
        control,
    )
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static CONFIDENTIAL_SEND_HOOK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CONFIDENTIAL_SEND_STATUS: std::cell::Cell<Option<u16>> = const { std::cell::Cell::new(None) };
    static CONFIDENTIAL_SENDS: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
    static HOSTED_V2_TEST_TRANSPORT: std::cell::RefCell<Option<HostedV2TestTransport>> = const { std::cell::RefCell::new(None) };
}

/// Full-tests stand-in: record each confidential send and return a canned transcript.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn set_confidential_send_hook(enabled: bool) {
    CONFIDENTIAL_SEND_HOOK.with(|cell| cell.set(enabled));
    CONFIDENTIAL_SEND_STATUS.with(|cell| cell.set(None));
    if !enabled {
        CONFIDENTIAL_SENDS.with(|cell| cell.borrow_mut().clear());
    }
}

/// Have the stand-in answer with this HTTP status instead of a transcript.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn set_confidential_send_status(status: Option<u16>) {
    CONFIDENTIAL_SEND_STATUS.with(|cell| cell.set(status));
}

/// Lengths of confidential sends captured since the hook was enabled.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn take_confidential_sends() -> Vec<usize> {
    CONFIDENTIAL_SENDS.with(|cell| std::mem::take(&mut *cell.borrow_mut()))
}

fn confidential_endpoint(config: &JournalConfigRead) -> Result<ByoEndpoint, TranscribeError> {
    match config.config.as_ref().map(resolve_local_endpoint) {
        Some(LocalEndpointResolution::Byo(endpoint)) if endpoint.is_confidential => Ok(endpoint),
        _ => Err(deferred(
            "confidential_lane_inactive",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint",
                [],
            ),
        )),
    }
}

fn deferred_from_attestation(state: &AttestationStateStore, now: SystemTime) -> TranscribeError {
    let reason = attestation_reason(&state.get_attestation_state(), now)
        .unwrap_or("attestation_not_yet_verified");
    deferred(
        reason,
        crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready",
            [],
        ),
    )
}

fn attestation_reason(state: &AttestationState, now: SystemTime) -> Option<&'static str> {
    match state.failure.as_ref().map(|failure| failure.kind) {
        Some(AttestationFailureKind::Unreachable) => Some("attestation_unreachable"),
        Some(AttestationFailureKind::Failed) => Some("attestation_failed"),
        None => match state.session.as_ref() {
            None => Some("attestation_not_yet_verified"),
            Some(session) if session.status(now) == "stale" => Some("attestation_stale"),
            Some(_) => None,
        },
    }
}

#[derive(Debug)]
pub(crate) struct HttpResponse {
    pub(crate) status: u16,
    pub(crate) body: Vec<u8>,
}

#[derive(Debug)]
pub(crate) enum HttpError {
    Entropy(getrandom::Error),
    Transport(std::io::Error),
    Protocol(&'static str),
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Entropy(error) => error.fmt(formatter),
            Self::Transport(error) => error.fmt(formatter),
            Self::Protocol(reason) => formatter.write_str(reason),
        }
    }
}

pub(crate) fn send_multipart_request(
    stream: &mut dyn AttestedIo,
    host: &str,
    bearer: Option<&str>,
    wav: &[u8],
    timeout: Duration,
    service_io: &dyn Fn(ConfidentialIoPhase),
) -> Result<HttpResponse, HttpError> {
    let (boundary, body) = multipart_body(wav)?;
    let mut request = format!(
        "POST /v1/audio/transcriptions HTTP/1.1\r\nHost: {host}\r\nContent-Type: multipart/form-data; boundary={boundary}\r\nContent-Length: {}\r\n",
        body.len()
    );
    solstone_core_spp_ratls::append_bearer_header(&mut request, bearer);
    request.push_str("\r\n");
    retry_interrupted(|| stream.set_io_timeout(Some(timeout))).map_err(HttpError::Transport)?;
    write_all_retry_interrupted(stream, request.as_bytes()).map_err(HttpError::Transport)?;
    write_all_retry_interrupted(stream, &body).map_err(HttpError::Transport)?;
    retry_interrupted(|| stream.flush()).map_err(HttpError::Transport)?;
    service_io(ConfidentialIoPhase::RequestFlushed);
    let _observation = ResponseObservation(service_io);
    recv_bounded_http_response(stream)
}

fn multipart_body(wav: &[u8]) -> Result<(String, Vec<u8>), HttpError> {
    let boundary = multipart_boundary()?;
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        b"Content-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\n",
    );
    body.extend_from_slice(b"Content-Type: audio/wav\r\n\r\n");
    body.extend_from_slice(wav);
    body.extend_from_slice(b"\r\n");
    push_text_part_header(&mut body, &boundary, "response_format");
    body.extend_from_slice(b"verbose_json\r\n");
    push_text_part_header(&mut body, &boundary, "timestamp_granularities[]=word");
    body.extend_from_slice(b"word\r\n");
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Ok((boundary, body))
}

fn multipart_boundary() -> Result<String, HttpError> {
    let mut bytes = [0_u8; 16];
    fill_random(&mut bytes).map_err(HttpError::Entropy)?;
    Ok(format!(
        "{MULTIPART_BOUNDARY_PREFIX}{}",
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    ))
}

fn push_text_part_header(body: &mut Vec<u8>, boundary: &str, name: &str) {
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"");
    body.extend_from_slice(name.as_bytes());
    body.extend_from_slice(b"\"\r\n\r\n");
}

fn recv_bounded_http_response(stream: &mut dyn AttestedIo) -> Result<HttpResponse, HttpError> {
    let response = solstone_core_spp_ratls::ratls::http::recv_bounded_http_response(
        stream,
        MAX_RESPONSE_HEADERS,
        MAX_RESPONSE_BODY,
    )
    .map_err(|err| match err {
        solstone_core_spp_ratls::ratls::http::BoundedHttpError::Transport(e) => {
            HttpError::Transport(e)
        }
        solstone_core_spp_ratls::ratls::http::BoundedHttpError::Protocol(p) => {
            HttpError::Protocol(p)
        }
    })?;
    let status = solstone_core_spp_ratls::ratls::http::response_status(&response.status_line)
        .map_err(HttpError::Protocol)?;
    Ok(HttpResponse {
        status,
        body: response.body,
    })
}

fn write_all_retry_interrupted(stream: &mut dyn AttestedIo, bytes: &[u8]) -> std::io::Result<()> {
    solstone_core_spp_ratls::ratls::http::write_all_retry_interrupted(stream, bytes)
}

fn retry_interrupted<T>(operation: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    solstone_core_spp_ratls::ratls::http::retry_interrupted(operation)
}

/// The structural name of a verbose-JSON contract violation.
///
/// ⛔ Never includes `InvalidJson`'s payload: that is the raw response body, which in
/// real use carries the owner's speech.
fn word_contract_detail(error: &WordContractError) -> crate::TranscribeDetail {
    match error {
        WordContractError::InvalidJson(_) => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.response.was.not.json",
            [],
        ),
        WordContractError::NotObject => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.response.was.not.an.object",
            [],
        ),
        WordContractError::MissingWords => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.response.had.no.words.array",
            [],
        ),
        WordContractError::TextWithoutTimings => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings",
            [],
        ),
        WordContractError::WordNotObject => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object",
            [],
        ),
        WordContractError::MissingKey(key) => match *key {
            "word" => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word",
                [],
            ),
            "start" => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start",
                [],
            ),
            "end" => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end",
                [],
            ),
            _ => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key",
                [],
            ),
        },
        WordContractError::BlankWord => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank",
            [],
        ),
        WordContractError::InvalidNumber { key, found } => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found",
            [("key", &(key)), ("found", &(found))],
        ),
    }
}

fn hosted_response(response: HttpResponse) -> Result<(Recognition, ModelInfo), TranscribeError> {
    match response.status {
        401 => Err(deferred(
            "confidential_access_ended",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized",
                [],
            ),
        )),
        400 | 413 => Err(deferred(
            "hosted_transcribe_rejected",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status",
                [("status", &(response.status))],
            ),
        )),
        429 | 503 | 504 => Err(deferred(
            crate::overload::REASON,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status",
                [("status", &(response.status))],
            ),
        )),
        200 => {
            let body = String::from_utf8_lossy(&response.body);
            let transcription = parse_verbose_json(&body).map_err(|error| {
                // ⚠ Name WHICH clause of the contract failed. This used to discard the
                // error, so 20 refusals on an owner's journal said only "violated
                // the verbose JSON contract" -- true, unactionable, and indistinguishable
                // from a transport problem. The variant is structural; ⛔ the InvalidJson
                // payload is deliberately not included, because it is the response body
                // and in real use that is owner speech.
                deferred(
                    "hosted_transcribe_contract_failed",
                    word_contract_detail(&error)
                        .context("journal.cli.transcribe.error.confidential.word.contract"),
                )
            })?;
            Ok((
                transcription,
                ModelInfo {
                    model: "confidential".to_owned(),
                    device: "confidential".to_owned(),
                    compute_type: "".to_owned(),
                },
            ))
        }
        status => Err(deferred(
            "hosted_transcribe_unexpected_status",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status",
                [("status", &(status))],
            ),
        )),
    }
}

pub(crate) fn hosted_transcribe_transport_error(error: HttpError) -> TranscribeError {
    deferred("hosted_transcribe_unreachable", error.to_string())
}

fn deferred(
    reason: impl Into<String>,
    detail: impl Into<crate::TranscribeDetail>,
) -> TranscribeError {
    TranscribeError::ConfidentialDeferred {
        reason: reason.into(),
        detail: detail.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, UNIX_EPOCH};

    use serde_json::{Value, json};
    use solstone_core_journal_config::JournalConfigRead;
    use solstone_core_spp_attest::{
        nvgpu::claims::GpuAppraisal,
        snp::{CpuAppraisal, CpuTcb, TcbVersion},
    };
    use solstone_core_spp_ratls::{
        AttestationFailureKind, AttestationSession, AttestationState, AttestationStateStore,
        AttestedIo, CompositeVerdict, GPU_REATTEST_INTERVAL, NvattestEnsureStatus, SESSION_CAP,
        TPM_HEARTBEAT_INTERVAL,
    };

    use super::{
        CONFIDENTIAL_STT_MAX_REQUEST_BYTES, HttpResponse, attestation_reason,
        confidential_channel_plausible, confidential_provenance, hosted_response,
        multipart_boundary, refuse_confidential_egress,
    };
    use crate::TranscribeError;

    const VALID: &str =
        r#"{"words":[{"word":"hello","start":0.0,"end":1.0,"conf":0.9}],"text":"hello"}"#;

    #[test]
    fn plausible_channel_requires_a_confidential_byo_endpoint_and_credential() {
        assert!(confidential_channel_plausible(&active_config()));
        assert!(!confidential_channel_plausible(&config(json!({
            "services":{"confidential":{}},
            "providers":{"local":{"credential":"secret"}}
        }))));
        assert!(!confidential_channel_plausible(&config(json!({
            "services":{"confidential":{}},
            "providers":{"local":{"endpoint_url":"https://endpoint","served_model_id":"served","credential":""}}
        }))));
    }

    #[test]
    fn active_lane_retains_local_and_enabled_confidential_egress() {
        assert!(refuse_confidential_egress(&active_config(), "parakeet", false).is_ok());
        assert!(refuse_confidential_egress(&active_config(), "parakeet-cpp", false).is_ok());
        assert!(refuse_confidential_egress(&active_config(), "confidential", true).is_ok());
    }

    #[test]
    fn provenance_requires_object_levels() {
        assert_eq!(
            confidential_provenance(&config(
                json!({"services":{"confidential":{"device":"abc"}}})
            )),
            Some(serde_json::from_value(json!({"device":"abc"})).unwrap())
        );
        assert_eq!(confidential_provenance(&config(json!({}))), None);
        assert_eq!(
            confidential_provenance(&config(json!({"services":{"confidential":true}}))),
            None
        );
    }

    #[test]
    fn egress_gate_refuses_inactive_and_disabled_lanes_before_dispatch() {
        assert_deferred_reason(
            refuse_confidential_egress(&config(json!({})), "confidential", true).unwrap_err(),
            "confidential_lane_inactive",
        );
        assert_deferred_reason(
            refuse_confidential_egress(&active_config(), "confidential", false).unwrap_err(),
            "confidential_audio_disabled",
        );
        assert_deferred_reason(
            refuse_confidential_egress(&active_config(), "remote", true).unwrap_err(),
            "confidential_egress_blocked",
        );
    }

    #[test]
    fn hosted_status_and_contract_failures_are_all_deferred() {
        for (status, body, expected) in [
            (401, "", "confidential_access_ended"),
            (400, "", "hosted_transcribe_rejected"),
            (413, "", "hosted_transcribe_rejected"),
            (429, "", "hosted_transcribe_backpressure"),
            (503, "", "hosted_transcribe_backpressure"),
            (504, "", "hosted_transcribe_backpressure"),
            (500, "", "hosted_transcribe_unexpected_status"),
            (302, "", "hosted_transcribe_unexpected_status"),
            (200, "not-json", "hosted_transcribe_contract_failed"),
            (
                200,
                r#"{"words":[],"text":"hello"}"#,
                "hosted_transcribe_contract_failed",
            ),
        ] {
            assert_deferred_reason(
                hosted_response(HttpResponse {
                    status,
                    body: body.as_bytes().to_vec(),
                })
                .unwrap_err(),
                expected,
            );
        }
        let (_, metadata) = hosted_response(HttpResponse {
            status: 200,
            body: VALID.as_bytes().to_vec(),
        })
        .unwrap();
        assert_eq!(metadata.model, "confidential");
        assert_eq!(metadata.device, "confidential");
    }

    #[test]
    fn multipart_boundaries_are_fresh_per_request() {
        let first = multipart_boundary().unwrap();
        let second = multipart_boundary().unwrap();

        assert!(first.starts_with(super::MULTIPART_BOUNDARY_PREFIX));
        assert!(second.starts_with(super::MULTIPART_BOUNDARY_PREFIX));
        assert_ne!(first, second);
    }

    #[test]
    fn readiness_failure_refuses_before_an_endpoint_request() {
        let store = AttestationStateStore::new();
        let readiness_attempts = AtomicUsize::new(0);
        let channel_attempts = AtomicUsize::new(0);
        let active = active_config();
        let audio = [0.0_f32; 160];
        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| {
                readiness_attempts.fetch_add(1, Ordering::SeqCst);
                NvattestEnsureStatus::Unavailable
            },
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                channel_attempts.fetch_add(1, Ordering::SeqCst);
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");
        assert_eq!(readiness_attempts.load(Ordering::SeqCst), 1);
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 0);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn observed_transcription_refusal_uses_its_own_caller_and_exact_publication() {
        let temp = tempfile::tempdir().unwrap();
        let config = active_config();
        std::fs::create_dir_all(temp.path().join("config")).unwrap();
        std::fs::write(
            temp.path().join("config/journal.json"),
            serde_json::to_vec(config.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(temp.path()).unwrap();
        let (emitter, mut rows) = solstone_core_callosum::test_support::diagnostic_fixture(128);
        let sink = solstone_core_brain::BrainObservationSink::new(emitter);
        let error = super::transcribe_with_checkpoint(
            &[0.0; 160],
            temp.path(),
            &config,
            &AttestationStateStore::new(),
            |_| NvattestEnsureStatus::Unavailable,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                panic!("readiness refusal must not establish")
            },
            super::TranscribeControl {
                locale: solstone_core_cli_copy::ENGLISH,
                observation: Some(&sink),
                checkpoint: &|| Ok(()),
                service_io: &|_| panic!("refusal must not send audio"),
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");
        let record = solstone_core_brain::inspect_brain_state(
            temp.path(),
            config.config.as_ref().unwrap(),
            jiff::Timestamp::now(),
        )
        .record
        .unwrap();
        let row = serde_json::to_value(rows.try_recv().unwrap()).unwrap();
        assert_eq!(row["caller"], "transcription");
        assert_eq!(row["phase"], "transcription_reattest");
        assert_eq!(row["outcome"], "published");
        assert_eq!(row["revision"], record["revision"]);
        assert_eq!(
            row["runtime_failure_marker"],
            record["runtime_failure_marker"]["marker_id"]
        );
        assert!(rows.try_recv().is_err());
    }

    #[test]
    fn cancellation_after_attestation_prevents_audio_egress() {
        use std::sync::{Arc, Mutex, atomic::AtomicBool};
        let cancelled = Arc::new(AtomicBool::new(false));
        let written = Arc::new(Mutex::new(Vec::new()));
        let stopped = cancelled.clone();
        let output = written.clone();
        let error = super::transcribe_with_checkpoint(
            &[0.0; 160],
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                stopped.store(true, Ordering::SeqCst);
                Ok((
                    verdict(),
                    MockAttestedStream::new(
                        Vec::new(),
                        output,
                        Arc::new(AtomicBool::new(true)),
                        Arc::new(AtomicBool::new(false)),
                    ),
                ))
            },
            super::TranscribeControl {
                locale: solstone_core_cli_copy::ENGLISH,
                observation: None,
                checkpoint: &|| {
                    if cancelled.load(Ordering::SeqCst) {
                        Err(TranscribeError::Cancelled)
                    } else {
                        Ok(())
                    }
                },
                service_io: &|_| panic!("cancelled request must have no service I/O"),
            },
        )
        .unwrap_err();
        assert!(matches!(error, TranscribeError::Cancelled));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn integrity_failed_nvattest_records_its_cause_before_an_endpoint_request() {
        let store = AttestationStateStore::new();
        let channel_attempts = AtomicUsize::new(0);
        let active = active_config();
        let audio = [0.0_f32; 160];
        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::IntegrityFailed,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                channel_attempts.fetch_add(1, Ordering::SeqCst);
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_failed");
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 0);
        assert_eq!(
            store
                .get_attestation_state()
                .failure
                .as_ref()
                .map(|failure| failure.reason_code),
            Some("nvattest_integrity_failed")
        );
    }

    #[test]
    fn invalid_target_failure_refuses_before_a_channel_attempt() {
        let store = AttestationStateStore::new();
        let channel_attempts = AtomicUsize::new(0);
        let invalid_config = config(json!({
            "services":{"confidential":{"device":"abc"}},
            "providers":{"local":{"endpoint_url":"not-a-url","served_model_id":"served","credential":"secret"}}
        }));
        let audio = [0.0_f32; 160];
        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &invalid_config,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                channel_attempts.fetch_add(1, Ordering::SeqCst);
                panic!("invalid target must not establish a channel")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_failed");
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 0);
        assert_eq!(
            store
                .get_attestation_state()
                .failure
                .as_ref()
                .map(|failure| failure.reason_code),
            Some("tls_handshake_failed")
        );
    }

    #[test]
    fn establishment_failure_records_cause_and_defers() {
        let store = AttestationStateStore::new();
        let channel_attempts = AtomicUsize::new(0);
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                channel_attempts.fetch_add(1, Ordering::SeqCst);
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 1);
        assert_eq!(
            store
                .get_attestation_state()
                .failure
                .as_ref()
                .map(|failure| failure.reason_code),
            Some("gateway_unreachable")
        );

        let now = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1);
        let config_map = active.config.as_ref().unwrap();
        let inspection = solstone_core_brain::inspect_brain_state(journal_path, config_map, now);
        assert_eq!(inspection.projection.aggregate_state, "blocked");
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("attestation_not_verified")
        );
        let record = inspection.record.expect("record exists");
        assert_eq!(
            record["evidence"]["lane_prerequisites"]["reason_code"],
            "attestation_not_verified"
        );
    }

    #[test]
    fn attestation_refusal_certificate_invalid_records_rejected_and_unhealthy() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("certificate_invalid")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_failed");

        let now = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1);
        let config_map = active.config.as_ref().unwrap();
        let inspection = solstone_core_brain::inspect_brain_state(journal_path, config_map, now);
        assert_eq!(inspection.projection.aggregate_state, "unhealthy");
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("attestation_rejected")
        );
        let record = inspection.record.expect("record exists");
        assert_eq!(
            record["evidence"]["lane_prerequisites"]["reason_code"],
            "attestation_rejected"
        );
    }

    /// A full check the service stopped, so the answer check was skipped.
    fn stop_a_full_check(path: &Path) -> Value {
        let now = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1);
        let reason = "attestation_not_verified";
        let permit = solstone_core_brain::begin_refresh(path, now, None, None, false, None)
            .unwrap()
            .unwrap();
        let evidence = json!({
            "configuration": {
                "status": "ok",
                "observed_at": now.to_string(),
                "expires_at": (now + jiff::SignedDuration::from_hours(26)).to_string(),
            },
            "lane_prerequisites": solstone_core_brain::evidence_component_for_reason(
                "lane_prerequisites",
                reason,
                serde_json::Map::new(),
                now,
            )
            .unwrap(),
            "generate": {
                "status": "not_attempted",
                "observed_at": now.to_string(),
                "reason_code": reason,
            },
        });
        solstone_core_brain::finish_refresh(path, permit, evidence, now, None).unwrap()
    }

    #[test]
    fn a_changed_refusal_of_speech_replaces_the_one_that_stopped_the_check() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();
        let stopped = stop_a_full_check(journal_path);

        let mut first_saved = None;
        for _ in 0..2 {
            let error = super::transcribe_with(
                &audio,
                journal_path,
                &active,
                &store,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                    Err("certificate_invalid")
                },
            )
            .unwrap_err();
            assert_deferred_reason(error, "attestation_failed");
            let bytes = std::fs::read(solstone_core_brain::brain_state_path(journal_path)).unwrap();
            assert_eq!(first_saved.get_or_insert(bytes.clone()), &bytes);
            let saved: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                saved["revision"].as_u64().unwrap(),
                stopped["revision"].as_u64().unwrap() + 1,
                "a changed refusal is saved once"
            );
            assert_eq!(saved["reason_code"], "attestation_rejected");
            for check in ["lane_prerequisites", "generate"] {
                assert_eq!(
                    saved["evidence"][check]["reason_code"], "attestation_rejected",
                    "{check}"
                );
            }
        }
    }

    #[test]
    fn attestation_refusal_readiness_unavailable_records_unavailable() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::Unavailable,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Ok((
                    verdict(),
                    MockAttestedStream::new(
                        Vec::new(),
                        std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
                        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    ),
                ))
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        let now = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1);
        let config_map = active.config.as_ref().unwrap();
        let inspection = solstone_core_brain::inspect_brain_state(journal_path, config_map, now);
        assert_eq!(inspection.projection.aggregate_state, "blocked");
        assert_eq!(
            inspection.projection.reason_code.as_deref(),
            Some("nvattest_unavailable")
        );
        let record = inspection.record.expect("record exists");
        assert_eq!(
            record["evidence"]["lane_prerequisites"]["reason_code"],
            "nvattest_unavailable"
        );
    }

    #[test]
    fn attestation_refusal_non_spp_provider_skips_recording() {
        let store = AttestationStateStore::new();
        let openai_cfg = config(json!({
            "services":{
                "confidential":{
                    "device":"abc",
                    "endpoint_url":"https://endpoint",
                    "served_model_id":"served",
                    "credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers":{
                "active":{"provider":"openai","model":"gpt-4o"},
                "local":{"endpoint_url":"https://endpoint","served_model_id":"served","credential":"endpoint-credential"}
            }
        }));
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(openai_cfg.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &openai_cfg,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        assert!(!journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn attestation_refusal_missing_fingerprint_key_skips_recording() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        assert!(!journal_path.join("secrets/fingerprint.key").exists());
        assert!(!journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn attestation_refusal_config_changed_to_none_skips_recording() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(&json!({"providers": {"active": {"provider": "none"}}})).unwrap(),
        )
        .unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        assert!(!journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn attestation_refusal_missing_credential_hosted_unreachable() {
        let store = AttestationStateStore::new();
        let no_cred_cfg = config(json!({
            "services":{
                "confidential":{
                    "device":"abc",
                    "endpoint_url":"https://endpoint",
                    "served_model_id":"served",
                    "credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers":{
                "active":{"provider":"local","model":"served"},
                "local":{"endpoint_url":"https://endpoint","served_model_id":"served","credential":""}
            }
        }));
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(no_cred_cfg.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &no_cred_cfg,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, FailingWriteStream), &'static str> {
                Ok((verdict(), FailingWriteStream))
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "hosted_transcribe_unreachable");
        assert!(!journal_path.join("health/brain.json").exists());
    }

    struct FailingWriteStream;

    impl std::io::Read for FailingWriteStream {
        fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
            Ok(0)
        }
    }

    impl std::io::Write for FailingWriteStream {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "write pipe broken",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl AttestedIo for FailingWriteStream {
        fn set_io_deadline(
            &mut self,
            _deadline: Option<std::time::Instant>,
        ) -> std::io::Result<()> {
            Ok(())
        }

        fn set_io_timeout(&mut self, _timeout: Option<Duration>) -> std::io::Result<()> {
            Ok(())
        }

        fn trailing_after_body(&mut self) -> std::io::Result<solstone_core_spp_ratls::Trailing> {
            Ok(solstone_core_spp_ratls::Trailing::None)
        }
    }

    #[test]
    fn attestation_refusal_established_stream_write_failure_does_not_write_brain_record() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, FailingWriteStream), &'static str> {
                Ok((verdict(), FailingWriteStream))
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "local_endpoint_unreachable");
        assert!(!journal_path.join("health/brain.json").exists());
    }

    struct MockAttestedStream {
        responses: Vec<Vec<u8>>,
        current_idx: usize,
        read_offset: usize,
        written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
        established_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
        saw_established: std::sync::Arc<std::sync::atomic::AtomicBool>,
        initial_read_error: Option<std::io::ErrorKind>,
    }

    impl MockAttestedStream {
        fn new(
            response: Vec<u8>,
            written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
            established_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
            saw_established: std::sync::Arc<std::sync::atomic::AtomicBool>,
        ) -> Self {
            let probe = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec();
            Self::with_responses(
                vec![probe, response],
                written,
                established_flag,
                saw_established,
            )
        }

        fn with_responses(
            responses: Vec<Vec<u8>>,
            written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
            established_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
            saw_established: std::sync::Arc<std::sync::atomic::AtomicBool>,
        ) -> Self {
            Self {
                responses,
                current_idx: 0,
                read_offset: 0,
                written,
                established_flag,
                saw_established,
                initial_read_error: None,
            }
        }

        fn with_initial_read_error(
            kind: std::io::ErrorKind,
            written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
        ) -> Self {
            Self {
                responses: Vec::new(),
                current_idx: 0,
                read_offset: 0,
                written,
                established_flag: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                saw_established: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                initial_read_error: Some(kind),
            }
        }
    }

    impl std::io::Read for MockAttestedStream {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if let Some(kind) = self.initial_read_error.take() {
                return Err(std::io::Error::from(kind));
            }
            if self.current_idx >= self.responses.len() {
                return Ok(0);
            }
            let current = &self.responses[self.current_idx];
            let remaining = &current[self.read_offset..];
            let len = remaining.len().min(buf.len());
            buf[..len].copy_from_slice(&remaining[..len]);
            self.read_offset += len;
            Ok(len)
        }
    }

    impl std::io::Write for MockAttestedStream {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if self.established_flag.load(Ordering::SeqCst) {
                self.saw_established.store(true, Ordering::SeqCst);
            }
            self.written.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl AttestedIo for MockAttestedStream {
        fn set_io_deadline(
            &mut self,
            _deadline: Option<std::time::Instant>,
        ) -> std::io::Result<()> {
            Ok(())
        }

        fn set_io_timeout(&mut self, _timeout: Option<Duration>) -> std::io::Result<()> {
            Ok(())
        }

        fn trailing_after_body(&mut self) -> std::io::Result<solstone_core_spp_ratls::Trailing> {
            if self.current_idx < self.responses.len() {
                let current = &self.responses[self.current_idx];
                if self.read_offset < current.len() {
                    return Ok(solstone_core_spp_ratls::Trailing::Surplus);
                }
                if self.current_idx + 1 < self.responses.len() {
                    self.current_idx += 1;
                    self.read_offset = 0;
                    return Ok(solstone_core_spp_ratls::Trailing::None);
                }
            }
            Ok(solstone_core_spp_ratls::Trailing::None)
        }
    }

    #[test]
    fn stale_session_does_not_reuse_and_reattests() {
        let store = AttestationStateStore::new();
        store.record_attestation_verified(AttestationSession {
            verdict: verdict(),
            started_at: UNIX_EPOCH,
            tpm_heartbeat_at: UNIX_EPOCH,
            gpu_reattest_at: UNIX_EPOCH,
        });
        let channel_attempts = std::sync::Arc::new(AtomicUsize::new(0));
        let active = active_config();
        let audio = [0.0_f32; 160];
        let established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let saw_established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

        let channel_attempts_clone = channel_attempts.clone();
        let established_clone = established.clone();
        let saw_established_clone = saw_established.clone();
        let written_clone = written.clone();

        let response_bytes = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{VALID}",
            VALID.len()
        )
        .into_bytes();

        let result = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                channel_attempts_clone.fetch_add(1, Ordering::SeqCst);
                let stream = MockAttestedStream::new(
                    response_bytes,
                    written_clone,
                    established_clone.clone(),
                    saw_established_clone,
                );
                established_clone.store(true, Ordering::SeqCst);
                Ok((verdict(), stream))
            },
        );
        assert!(result.is_ok());
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 1);
        assert!(saw_established.load(Ordering::SeqCst));
    }

    #[test]
    fn service_io_observation_brackets_actual_response_read_after_request_flush() {
        use super::ConfidentialIoPhase;
        use std::{
            cell::RefCell,
            rc::Rc,
            sync::{Arc, Mutex, atomic::AtomicBool},
        };

        struct ObservedStream {
            inner: MockAttestedStream,
            steps: Rc<RefCell<Vec<&'static str>>>,
            flush_fails: bool,
        }
        impl std::io::Read for ObservedStream {
            fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
                assert!(matches!(
                    self.steps.borrow().last(),
                    Some(&"request_flushed" | &"read")
                ));
                self.steps.borrow_mut().push("read");
                self.inner.read(bytes)
            }
        }
        impl std::io::Write for ObservedStream {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.steps.borrow_mut().push("write");
                self.inner.write(bytes)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                self.steps.borrow_mut().push("flush");
                if self.flush_fails {
                    Err(std::io::ErrorKind::BrokenPipe.into())
                } else {
                    self.inner.flush()
                }
            }
        }
        impl AttestedIo for ObservedStream {
            fn set_io_deadline(
                &mut self,
                deadline: Option<std::time::Instant>,
            ) -> std::io::Result<()> {
                self.inner.set_io_deadline(deadline)
            }
            fn set_io_timeout(&mut self, timeout: Option<Duration>) -> std::io::Result<()> {
                self.inner.set_io_timeout(timeout)
            }
            fn trailing_after_body(
                &mut self,
            ) -> std::io::Result<solstone_core_spp_ratls::Trailing> {
                self.inner.trailing_after_body()
            }
        }

        for (flush_fails, read_fails) in [(false, false), (false, true), (true, false)] {
            let written = Arc::new(Mutex::new(Vec::new()));
            let mut inner = MockAttestedStream::with_responses(
                vec![b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec()],
                written.clone(),
                Arc::new(AtomicBool::new(true)),
                Arc::new(AtomicBool::new(false)),
            );
            if read_fails {
                inner.initial_read_error = Some(std::io::ErrorKind::TimedOut);
            }
            let steps = Rc::new(RefCell::new(Vec::new()));
            let mut stream = ObservedStream {
                inner,
                steps: steps.clone(),
                flush_fails,
            };
            let phases = RefCell::new(Vec::new());
            let result = super::send_multipart_request(
                &mut stream,
                "synthetic.invalid",
                Some("private-token"),
                b"synthetic-wav",
                Duration::from_secs(1),
                &|phase| {
                    if phase == ConfidentialIoPhase::RequestFlushed {
                        assert_eq!(steps.borrow().last(), Some(&"flush"));
                        let request = written.lock().unwrap();
                        assert!(
                            request
                                .windows(b"synthetic-wav".len())
                                .any(|w| w == b"synthetic-wav")
                        );
                        assert!(request.ends_with(b"--\r\n"));
                        steps.borrow_mut().push("request_flushed");
                    } else {
                        assert_eq!(steps.borrow().last(), Some(&"read"));
                        steps.borrow_mut().push("response_finished");
                    }
                    phases.borrow_mut().push(phase);
                },
            );
            assert_eq!(result.is_ok(), !flush_fails && !read_fails);
            if flush_fails {
                assert!(phases.borrow().is_empty());
                assert!(!steps.borrow().contains(&"read"));
            } else {
                assert_eq!(
                    *phases.borrow(),
                    [
                        ConfidentialIoPhase::RequestFlushed,
                        ConfidentialIoPhase::ResponseFinished
                    ]
                );
                assert_eq!(steps.borrow().last(), Some(&"response_finished"));
            }
        }
    }

    #[test]
    fn fresh_session_in_store_does_not_skip_reattest() {
        let store = AttestationStateStore::new();
        store.record_attestation_verified(verified_session(std::time::SystemTime::now()));
        let channel_attempts = std::sync::Arc::new(AtomicUsize::new(0));
        let active = active_config();
        let audio = [0.0_f32; 160];
        let established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let saw_established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

        let channel_attempts_clone = channel_attempts.clone();
        let established_clone = established.clone();
        let saw_established_clone = saw_established.clone();
        let written_clone = written.clone();

        let response_bytes = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{VALID}",
            VALID.len()
        )
        .into_bytes();

        let result = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                channel_attempts_clone.fetch_add(1, Ordering::SeqCst);
                let stream = MockAttestedStream::new(
                    response_bytes,
                    written_clone,
                    established_clone.clone(),
                    saw_established_clone,
                );
                established_clone.store(true, Ordering::SeqCst);
                Ok((verdict(), stream))
            },
        );
        assert!(result.is_ok());
        assert_eq!(channel_attempts.load(Ordering::SeqCst), 1);
        assert!(saw_established.load(Ordering::SeqCst));
    }

    #[test]
    fn success_path_establishes_channel_and_transcribes() {
        let store = AttestationStateStore::new();
        let channel_attempts = std::sync::Arc::new(AtomicUsize::new(0));
        let active = active_config();
        let audio = [0.0_f32; 160];
        let established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let saw_established = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

        let channel_attempts_clone = channel_attempts.clone();
        let established_clone = established.clone();
        let saw_established_clone = saw_established.clone();
        let written_clone = written.clone();

        let response_bytes = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{VALID}",
            VALID.len()
        )
        .into_bytes();

        let (response, metadata) = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                channel_attempts_clone.fetch_add(1, Ordering::SeqCst);
                let stream = MockAttestedStream::new(
                    response_bytes,
                    written_clone,
                    established_clone.clone(),
                    saw_established_clone,
                );
                established_clone.store(true, Ordering::SeqCst);
                Ok((verdict(), stream))
            },
        )
        .unwrap();

        assert_eq!(channel_attempts.load(Ordering::SeqCst), 1);
        assert!(saw_established.load(Ordering::SeqCst));
        assert_eq!(metadata.model, "confidential");
        assert_eq!(metadata.device, "confidential");
        assert_eq!(response.text, "hello");

        let written_bytes = written.lock().unwrap().clone();
        let request_line = b"POST /v1/audio/transcriptions HTTP/1.1\r\n";
        assert_eq!(
            written_bytes
                .windows(request_line.len())
                .filter(|window| *window == request_line)
                .count(),
            1
        );
        let written_str = String::from_utf8_lossy(&written_bytes);
        let (probe_head, _) = written_str
            .split_once("\r\n\r\n")
            .expect("probe head split");
        assert!(!probe_head.contains("Content-Length"));
        assert!(!probe_head.contains("Transfer-Encoding"));
        assert!(!probe_head.contains("Expect:"));
        assert!(!probe_head.contains("Connection:"));
        let auth_lines: Vec<&str> = written_str
            .lines()
            .filter(|line| line.starts_with("Authorization:"))
            .collect();
        assert_eq!(auth_lines.len(), 2);
        assert_eq!(auth_lines[0], auth_lines[1]);
    }

    #[test]
    fn attestation_reason_mapper_covers_the_initial_and_failure_states() {
        let now = UNIX_EPOCH + Duration::from_secs(10_000);
        assert_eq!(
            attestation_reason(&AttestationState::default(), now),
            Some("attestation_not_yet_verified")
        );
        let missing = AttestationState {
            session: None,
            failure: None,
            last_verified: Some(verified_session(now)),
        };
        assert_eq!(
            attestation_reason(&missing, now),
            Some("attestation_not_yet_verified")
        );
        assert_eq!(
            attestation_reason(
                &AttestationState {
                    session: Some(verified_session(now)),
                    ..Default::default()
                },
                now
            ),
            None
        );
        let unreachable = AttestationState {
            failure: Some(solstone_core_spp_ratls::AttestationFailure {
                kind: AttestationFailureKind::Unreachable,
                reason_code: "gateway_unreachable",
            }),
            ..Default::default()
        };
        assert_eq!(
            attestation_reason(&unreachable, now),
            Some("attestation_unreachable")
        );
        let failed = AttestationState {
            failure: Some(solstone_core_spp_ratls::AttestationFailure {
                kind: AttestationFailureKind::Failed,
                reason_code: "tls_handshake_failed",
            }),
            ..Default::default()
        };
        assert_eq!(attestation_reason(&failed, now), Some("attestation_failed"));

        let second = Duration::from_secs(1);
        let expired = [
            AttestationSession {
                tpm_heartbeat_at: now - TPM_HEARTBEAT_INTERVAL,
                ..verified_session(now)
            },
            AttestationSession {
                gpu_reattest_at: now - GPU_REATTEST_INTERVAL,
                ..verified_session(now)
            },
            AttestationSession {
                started_at: now - SESSION_CAP,
                ..verified_session(now)
            },
        ];
        for session in expired {
            let state = AttestationState {
                session: Some(session),
                ..Default::default()
            };
            assert_eq!(attestation_reason(&state, now - second), None);
            assert_eq!(attestation_reason(&state, now), Some("attestation_stale"));
            assert_eq!(
                attestation_reason(&state, now + second),
                Some("attestation_stale")
            );
        }
        assert_eq!(CONFIDENTIAL_STT_MAX_REQUEST_BYTES, 11 * 1024 * 1024);
    }

    #[test]
    fn successful_hosted_response_uses_fixed_model_metadata() {
        let (_, metadata) = hosted_response(HttpResponse {
            status: 200,
            body: VALID.as_bytes().to_vec(),
        })
        .unwrap();

        assert_eq!(metadata.model, "confidential");
        assert_eq!(metadata.device, "confidential");
    }

    fn active_config() -> JournalConfigRead {
        config(json!({
            "services":{
                "confidential":{
                    "device":"abc",
                    "endpoint_url":"https://endpoint",
                    "served_model_id":"served",
                    "credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers":{
                "active":{"provider":"local","model":"served"},
                "local":{"endpoint_url":"https://endpoint","served_model_id":"served","credential":"endpoint-credential"}
            }
        }))
    }

    fn verified_session(now: std::time::SystemTime) -> AttestationSession {
        AttestationSession {
            verdict: verdict(),
            started_at: now,
            tpm_heartbeat_at: now,
            gpu_reattest_at: now,
        }
    }

    fn verdict() -> CompositeVerdict {
        let tcb = TcbVersion {
            boot_loader: None,
            tee: None,
            snp: None,
            microcode: None,
            fmc: None,
        };
        CompositeVerdict {
            verified: true,
            legs: ["cpu", "gpu"],
            substrate: "test".into(),
            checked_at: UNIX_EPOCH,
            cpu: CpuAppraisal {
                steps: Vec::new(),
                hcla_version: 0,
                report_version: 0,
                cpuid_family: None,
                cpuid_model: None,
                cpuid_step: None,
                tcb: CpuTcb {
                    current: tcb.clone(),
                    reported: tcb.clone(),
                    committed: tcb.clone(),
                    launch: tcb,
                },
                pcr_sha256: String::new(),
                host_data_hex: String::new(),
                measurement_hex: String::new(),
                chip_id_hex: String::new(),
            },
            gpu: GpuAppraisal {
                steps: Vec::new(),
                driver_version: String::new(),
                vbios_version: String::new(),
                hwmodel: "H100".into(),
                ueid: String::new(),
                oemid: String::new(),
                eat_nonce: String::new(),
                claims_version: String::new(),
                arch: String::new(),
                envelope_gpu_uuid: String::new(),
                status: solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OnlineNonce,
            },
        }
    }

    fn config(value: Value) -> JournalConfigRead {
        JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(value.as_object().unwrap().clone()),
        }
    }

    fn assert_deferred_reason(error: TranscribeError, expected_reason: &str) {
        assert_eq!(error.exit_code(), 69);
        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("expected confidential deferral");
        };
        assert_eq!(reason, expected_reason);
    }

    use log::{Level, LevelFilter, Log, Metadata, Record};
    use std::sync::{Mutex, Once, OnceLock};

    struct TestLogger;
    static LOGGER: TestLogger = TestLogger;
    static LOGGER_INIT: Once = Once::new();
    static LOGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

    impl Log for TestLogger {
        fn enabled(&self, metadata: &Metadata<'_>) -> bool {
            metadata.level() <= Level::Warn
        }
        fn log(&self, record: &Record<'_>) {
            if self.enabled(record.metadata()) {
                LOGS.get_or_init(|| Mutex::new(Vec::new()))
                    .lock()
                    .unwrap()
                    .push(record.args().to_string());
            }
        }
        fn flush(&self) {}
    }

    fn init_test_logger() {
        LOGGER_INIT.call_once(|| {
            log::set_logger(&LOGGER).unwrap();
            log::set_max_level(LevelFilter::Warn);
        });
    }

    fn captured_logs() -> Vec<String> {
        LOGS.get_or_init(|| Mutex::new(Vec::new()))
            .lock()
            .unwrap()
            .clone()
    }

    fn mock_stream(response: Vec<u8>) -> MockAttestedStream {
        MockAttestedStream::new(
            response,
            std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        )
    }

    #[test]
    fn transcription_verification_nvattest_readiness_unavailable() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let mut establish_called = false;
        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::Unavailable,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                establish_called = true;
                Ok((verdict(), mock_stream(vec![])))
            },
        )
        .unwrap_err();
        assert!(!establish_called);
        assert_deferred_reason(error, "attestation_unreachable");

        let status = solstone_core_brain::read_transcription_verification(journal_path)
            .expect("status written");
        assert_eq!(status.reason, "nvattest_unavailable");
        assert_eq!(status.endpoint, "https://endpoint");
        assert!(solstone_core_time::parse_rfc3339(status.observed_at.as_ref().unwrap()).is_ok());
    }

    #[test]
    fn transcription_verification_invalid_target_refuses() {
        let store = AttestationStateStore::new();
        let active = config(json!({
            "services":{
                "confidential":{
                    "device":"dev-1",
                    "endpoint_url":"not-a-url",
                    "served_model_id":"served",
                    "credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers":{
                "active":{"provider":"local","model":"served"},
                "local":{"endpoint_url":"not-a-url","served_model_id":"served","credential":"endpoint-credential"}
            }
        }));
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                panic!("establish should not be called for invalid target");
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_failed");

        let status = solstone_core_brain::read_transcription_verification(journal_path)
            .expect("status written");
        assert_eq!(status.reason, "attestation_rejected");
        assert_eq!(status.endpoint, "not-a-url");
        assert!(solstone_core_time::parse_rfc3339(status.observed_at.as_ref().unwrap()).is_ok());
    }

    #[test]
    fn transcription_verification_establishment_refusal_and_active_lane() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        let status = solstone_core_brain::read_transcription_verification(journal_path)
            .expect("status written");
        assert_eq!(status.reason, "attestation_not_verified");
        assert_eq!(status.endpoint, "https://endpoint");
        assert!(solstone_core_time::parse_rfc3339(status.observed_at.as_ref().unwrap()).is_ok());

        // Active lane (spp): health/brain.json also exists
        assert!(journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn transcription_verification_cleared_on_established_channel() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        // 1. Refusal creates status
        let _ = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        );
        assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
        assert!(journal_path.join("health/brain.json").exists());

        // 2. Established channel with FailingWriteStream clears status but write fails later
        let error2 = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, FailingWriteStream), &'static str> {
                Ok((verdict(), FailingWriteStream))
            },
        )
        .unwrap_err();
        assert_deferred_reason(error2, "local_endpoint_unreachable");

        // Status is cleared, but brain.json from first call remains
        assert_eq!(
            solstone_core_brain::read_transcription_verification(journal_path),
            None
        );
        assert!(journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn transcription_verification_other_lane_records_status_skips_brain_record() {
        let store = AttestationStateStore::new();
        let openai_cfg = config(json!({
            "services":{
                "confidential":{
                    "device":"dev-1",
                    "endpoint_url":"https://endpoint",
                    "served_model_id":"served",
                    "credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers":{
                "active":{"provider":"openai","model":"gpt-4o"},
                "local":{"endpoint_url":"https://endpoint","served_model_id":"served","credential":"endpoint-credential"}
            }
        }));
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(openai_cfg.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &openai_cfg,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");

        let status = solstone_core_brain::read_transcription_verification(journal_path)
            .expect("status written");
        assert_eq!(status.reason, "attestation_not_verified");
        assert_eq!(status.endpoint, "https://endpoint");
        assert!(!journal_path.join("health/brain.json").exists());
    }

    #[test]
    fn early_returns_do_not_create_status_file() {
        let store = AttestationStateStore::new();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();

        // The egress gate's own refusals never reach the send path, so only a
        // refusal on the send path itself can write the status.
        // A missing credential is refused before any attestation attempt.
        let no_cred_cfg = config(json!({
            "services": {
                "confidential": {
                    "device": "dev-1",
                    "endpoint_url": "https://endpoint",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": {"provider": "local", "model": "served"},
                "local": {"endpoint_url": "https://endpoint", "served_model_id": "served"}
            }
        }));
        let mut establish_called = false;
        let error3 = super::transcribe_with(
            &audio,
            journal_path,
            &no_cred_cfg,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                establish_called = true;
                Ok((verdict(), mock_stream(vec![])))
            },
        )
        .unwrap_err();
        assert!(!establish_called);
        assert_deferred_reason(error3, "hosted_transcribe_unreachable");
        assert!(!solstone_core_brain::transcription_verification_path(journal_path).exists());
    }

    #[test]
    fn failed_status_write_logs_warning_and_defers() {
        init_test_logger();
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let journal_dir = tempfile::tempdir().unwrap();
        let journal_path = journal_dir.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        // Create confidential-transcription.json as a directory so atomic_replace fails
        std::fs::create_dir_all(journal_path.join("health/confidential-transcription.json"))
            .unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockAttestedStream), &'static str> {
                Err("gateway_unreachable")
            },
        )
        .unwrap_err();
        assert_deferred_reason(error, "attestation_unreachable");
        assert!(solstone_core_brain::read_transcription_verification(journal_path).is_none());

        let logs = captured_logs();
        let journal_str = journal_path.display().to_string();
        assert!(
            logs.iter().any(|msg| msg.contains(&journal_str)),
            "expected warning in logs: {logs:?}"
        );
    }

    #[test]
    fn transcription_admission_probe_200_admits_and_sends_audio() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();
        let probe_resp = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec();
        let content_resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{VALID}",
            VALID.len()
        )
        .into_bytes();

        let (response, _meta) = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_responses(
                    vec![probe_resp.clone(), content_resp.clone()],
                    written_clone.clone(),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap();

        assert_eq!(response.text, "hello");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(written_str.contains("GET /solstone-admission HTTP/1.1\r\n"));
        assert!(written_str.contains("POST /v1/audio/transcriptions HTTP/1.1\r\n"));
        let (probe_head, _) = written_str
            .split_once("\r\n\r\n")
            .expect("probe head split");
        assert!(!probe_head.contains("Content-Length"));
        assert!(!probe_head.contains("Transfer-Encoding"));
        assert!(!probe_head.contains("Expect:"));
        assert!(!probe_head.contains("Connection:"));
        let auth_lines: Vec<&str> = written_str
            .lines()
            .filter(|line| line.starts_with("Authorization:"))
            .collect();
        assert_eq!(auth_lines.len(), 2);
        assert_eq!(auth_lines[0], auth_lines[1]);
    }

    #[test]
    fn transcription_admission_probe_404_and_405_admit() {
        for probe_status in [404, 405] {
            let store = AttestationStateStore::new();
            let active = active_config();
            let audio = [0.0_f32; 160];
            let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let written_clone = written.clone();
            let probe_resp =
                format!("HTTP/1.1 {probe_status} Not Allowed\r\nContent-Length: 0\r\n\r\n")
                    .into_bytes();
            let content_resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{VALID}",
                VALID.len()
            )
            .into_bytes();

            let (response, _meta) = super::transcribe_with(
                &audio,
                Path::new("/journal"),
                &active,
                &store,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _| {
                    let stream = MockAttestedStream::with_responses(
                        vec![probe_resp.clone(), content_resp.clone()],
                        written_clone.clone(),
                        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    );
                    Ok((verdict(), stream))
                },
            )
            .unwrap();

            assert_eq!(response.text, "hello");
        }
    }

    #[test]
    fn transcription_admission_probe_401_access_ended_writes_zero_audio() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();
        let probe_resp = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n".to_vec();

        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_responses(
                    vec![probe_resp.clone()],
                    written_clone.clone(),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "confidential_access_ended");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(written_str.contains("GET /solstone-admission HTTP/1.1\r\n"));
        assert!(!written_str.contains("POST /v1/audio/transcriptions"));
        assert!(!written_str.contains("multipart/form-data"));
    }

    #[test]
    fn transcription_admission_probe_503_unreachable_writes_zero_audio() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();
        let probe_resp = b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n".to_vec();

        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_responses(
                    vec![probe_resp.clone()],
                    written_clone.clone(),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "local_endpoint_unreachable");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(written_str.contains("GET /solstone-admission HTTP/1.1\r\n"));
        assert!(!written_str.contains("POST /v1/audio/transcriptions"));
    }

    #[test]
    fn transcription_hosted_response_401_access_ended() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let probe_resp = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n".to_vec();
        let content_resp = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n".to_vec();

        let error = super::transcribe_with(
            &audio,
            Path::new("/journal"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_responses(
                    vec![probe_resp.clone(), content_resp.clone()],
                    std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "confidential_access_ended");
    }

    #[test]
    fn transcription_admission_probe_first_read_close_defers_unreachable() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();

        let temp = tempfile::TempDir::new().unwrap();
        let journal_path = temp.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let journal_bytes_before = std::fs::read(journal_path.join("config/journal.json")).unwrap();
        let fp_path = solstone_core_brain::brain_fingerprint_key_path(journal_path);
        let fp_bytes_before = std::fs::read(&fp_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_initial_read_error(
                    std::io::ErrorKind::UnexpectedEof,
                    written_clone.clone(),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "local_endpoint_unreachable");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(written_str.contains("GET /solstone-admission HTTP/1.1\r\n"));
        assert!(!written_str.contains("POST /v1/audio/transcriptions"));

        let journal_bytes_after = std::fs::read(journal_path.join("config/journal.json")).unwrap();
        let fp_bytes_after = std::fs::read(&fp_path).unwrap();
        assert_eq!(journal_bytes_before, journal_bytes_after);
        assert_eq!(fp_bytes_before, fp_bytes_after);
    }

    #[test]
    fn transcription_admission_probe_first_read_timeout_defers_unreachable() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();

        let temp = tempfile::TempDir::new().unwrap();
        let journal_path = temp.path();
        std::fs::create_dir_all(journal_path.join("config")).unwrap();
        std::fs::write(
            journal_path.join("config/journal.json"),
            serde_json::to_vec(active.config.as_ref().unwrap()).unwrap(),
        )
        .unwrap();
        solstone_core_brain::generate_fingerprint_key(journal_path).unwrap();

        let journal_bytes_before = std::fs::read(journal_path.join("config/journal.json")).unwrap();
        let fp_path = solstone_core_brain::brain_fingerprint_key_path(journal_path);
        let fp_bytes_before = std::fs::read(&fp_path).unwrap();

        let error = super::transcribe_with(
            &audio,
            journal_path,
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_initial_read_error(
                    std::io::ErrorKind::TimedOut,
                    written_clone.clone(),
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "local_endpoint_unreachable");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(written_str.contains("GET /solstone-admission HTTP/1.1\r\n"));
        assert!(!written_str.contains("POST /v1/audio/transcriptions"));

        let journal_bytes_after = std::fs::read(journal_path.join("config/journal.json")).unwrap();
        let fp_bytes_after = std::fs::read(&fp_path).unwrap();
        assert_eq!(journal_bytes_before, journal_bytes_after);
        assert_eq!(fp_bytes_before, fp_bytes_after);
    }

    #[test]
    fn probe_timeout_prevents_audio_multipart_transmission() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();

        let error = super::transcribe_with(
            &audio,
            Path::new("/unused"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_initial_read_error(
                    std::io::ErrorKind::TimedOut,
                    written_clone,
                );
                Ok((verdict(), stream))
            },
        )
        .unwrap_err();

        assert_deferred_reason(error, "local_endpoint_unreachable");
        let written_bytes = written.lock().unwrap().clone();
        let written_str = String::from_utf8_lossy(&written_bytes);
        assert!(!written_str.contains("POST /v1/audio/transcriptions"));
        assert!(!written_str.contains("audio/wav"));
        assert!(
            !written_bytes
                .windows(4)
                .any(|w| w == b"RIFF" || w == b"WAVE")
        );
    }

    #[test]
    fn baseline_v1_transcribe_with_targets_v1_transcriptions_path() {
        let store = AttestationStateStore::new();
        let active = active_config();
        let audio = [0.0_f32; 160];
        let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let written_clone = written.clone();
        let admission_ok = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}".to_vec();
        let body = r#"{"text":"hello","words":[{"word":"hello","start":0.0,"end":0.5}]}"#;
        let transcribe_ok = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        )
        .into_bytes();

        let (recognition, _) = super::transcribe_with(
            &audio,
            Path::new("/unused"),
            &active,
            &store,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                let stream = MockAttestedStream::with_responses(
                    vec![admission_ok, transcribe_ok],
                    written_clone,
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
                    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                Ok((verdict(), stream))
            },
        )
        .expect("baseline v1 transcription succeeds");

        assert_eq!(recognition.text, "hello");
        let wire = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
        let probe_pos = wire
            .find("GET /solstone-admission HTTP/1.1")
            .expect("baseline v1 admission probe");
        let v1_pos = wire
            .find("POST /v1/audio/transcriptions HTTP/1.1")
            .expect("baseline v1 transcription route");
        assert!(probe_pos < v1_pos);
        assert!(!wire.contains("/v2/audio/transcriptions"));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn hosted_v2_runner_inter_interval_spacing_and_partial_failure_semantics() {
        use std::collections::VecDeque;
        use std::io::{self, Read, Write};
        use std::sync::Arc;
        use std::sync::atomic::AtomicBool;

        use solstone_core_observe_audio::{SpeechInterval, VadResult};
        use solstone_core_spp_ratls::{SystemAdmissionClock, Trailing};
        use solstone_core_system::speech_routing::{
            HOSTED_SPEECH_V2_PROTOCOL, HOSTED_SPEECH_V2_SAMPLE_RATE, HostedSpeechCapabilities,
            HostedSpeechCapability, HostedV2Precision, HostedV2SampleInput,
        };

        use super::{
            ConfidentialIoPhase, HostedV2Runner, HostedV2TestTransport,
            install_hosted_v2_test_transport,
        };

        type V2Handler = Arc<dyn Fn(usize, &Value) -> (u16, Vec<u8>) + Send + Sync>;

        struct ScriptedV2HttpStream {
            handler: V2Handler,
            req_idx: usize,
            write_buf: Vec<u8>,
            read_buf: VecDeque<u8>,
        }

        impl ScriptedV2HttpStream {
            fn new(handler: V2Handler) -> Self {
                Self {
                    handler,
                    req_idx: 0,
                    write_buf: Vec::new(),
                    read_buf: VecDeque::new(),
                }
            }

            fn maybe_enqueue_response(&mut self) {
                if !self.read_buf.is_empty() {
                    return;
                }
                let Some(hdr_end) = self.write_buf.windows(4).position(|w| w == b"\r\n\r\n") else {
                    return;
                };
                let hdr = std::str::from_utf8(&self.write_buf[..hdr_end]).unwrap();
                let body_start = hdr_end + 4;
                if hdr.starts_with("GET /solstone-admission ") {
                    self.write_buf.drain(..body_start);
                    self.read_buf
                        .extend(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
                    return;
                }
                let cl: usize = hdr
                    .lines()
                    .find_map(|ln| {
                        let (k, v) = ln.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                if self.write_buf.len() < body_start + cl {
                    return;
                }
                let body = self.write_buf[body_start..body_start + cl].to_vec();
                self.write_buf.drain(..body_start + cl);
                let marker = b"name=\"meta\"\r\nContent-Type: application/json\r\n\r\n";
                let m_start = body
                    .windows(marker.len())
                    .position(|w| w == marker)
                    .expect("meta part")
                    + marker.len();
                let m_end = body[m_start..]
                    .windows(2)
                    .position(|w| w == b"\r\n")
                    .expect("meta end")
                    + m_start;
                let meta: Value = serde_json::from_slice(&body[m_start..m_end]).unwrap();
                let idx = self.req_idx;
                self.req_idx += 1;
                let (status, resp_body) = (self.handler)(idx, &meta);
                let reason = if status == 200 { "OK" } else { "Error" };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
                    resp_body.len()
                );
                self.read_buf.extend(resp.as_bytes());
                self.read_buf.extend(resp_body);
            }
        }

        impl Read for ScriptedV2HttpStream {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.maybe_enqueue_response();
                let mut n = 0;
                while n < buf.len() {
                    let Some(b) = self.read_buf.pop_front() else {
                        break;
                    };
                    buf[n] = b;
                    n += 1;
                }
                Ok(n)
            }
        }

        impl Write for ScriptedV2HttpStream {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.write_buf.extend_from_slice(buf);
                Ok(buf.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        impl AttestedIo for ScriptedV2HttpStream {
            fn set_io_timeout(&mut self, _timeout: Option<Duration>) -> io::Result<()> {
                Ok(())
            }

            fn set_io_deadline(&mut self, _deadline: Option<std::time::Instant>) -> io::Result<()> {
                Ok(())
            }

            fn trailing_after_body(&mut self) -> io::Result<Trailing> {
                Ok(Trailing::None)
            }
        }

        let make_v2_json = |meta: &Value, frags: Value| -> (u16, Vec<u8>) {
            let text: String = frags
                .as_array()
                .unwrap()
                .iter()
                .map(|f| f["join"].as_str().unwrap())
                .collect::<String>()
                .trim()
                .to_owned();
            (
                200,
                serde_json::to_vec(&json!({
                    "protocol_version": 2,
                    "request_id": meta["request_id"],
                    "profile_id": meta["profile_id"],
                    "sample_rate": meta["sample_rate"],
                    "samples_len": meta["samples_len"],
                    "audio_sha256": meta["audio_sha256"],
                    "precision": "token_onset",
                    "text": text,
                    "fragments": frags,
                }))
                .unwrap(),
            )
        };

        fn test_pcr() -> String {
            "a".repeat(64)
        }
        fn test_verdict() -> CompositeVerdict {
            let mut v = verdict();
            v.cpu.pcr_sha256 = test_pcr();
            v
        }

        let make_vad = |speech_segments: Vec<SpeechInterval>, audio_len: usize| VadResult {
            duration_s: audio_len as f64 / 16_000.0,
            speech_duration_s: speech_segments.iter().map(|(s, e)| e - s).sum(),
            has_speech: true,
            speech_segments,
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };

        let run_intervals = |lang: &str,
                             profile_id: &str,
                             vad_segments: Vec<SpeechInterval>,
                             audio_len: usize,
                             interval_frags: Vec<Value>| {
            let caps = HostedSpeechCapabilities::with_capability(HostedSpeechCapability {
                image_pcr_sha256: test_pcr(),
                language_tag: lang.to_owned(),
                profile_id: profile_id.to_owned(),
                protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
                sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
                max_window_samples: 240_000,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
                sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            });
            let frags_arc = Arc::new(interval_frags);
            let _guard = install_hosted_v2_test_transport(HostedV2TestTransport {
                readiness: Box::new(|_| NvattestEnsureStatus::AlreadyInstalled),
                establish: Box::new(move |_, _, _| {
                    let frags_cb = frags_arc.clone();
                    let stream = ScriptedV2HttpStream::new(Arc::new(move |idx, meta| {
                        make_v2_json(meta, frags_cb[idx].clone())
                    }));
                    Ok((test_verdict(), Box::new(stream)))
                }),
                make_clock: Box::new(|| Box::new(SystemAdmissionClock)),
            });
            let active = active_config();
            let store = AttestationStateStore::new();
            let mut runner = HostedV2Runner::new(
                lang,
                profile_id,
                "en-US",
                Path::new("/unused"),
                &active,
                &store,
                &caps,
                &|| Ok(()),
                &|_| {},
                None,
            );
            let vad = make_vad(vad_segments, audio_len);
            let audio = vec![0.0625_f32; audio_len];
            let (rec, _) =
                crate::stage::transcribe_retained_intervals(&audio, None, &vad, |samples| {
                    runner.recognize_interval(samples)
                })
                .expect("transcribe_retained_intervals must succeed");
            let stmts = crate::stage::statements_from_spans(&rec.spans, None);
            (rec, stmts)
        };

        // 1. Telugu (AlwaysSpace):
        //    - Interval 0 [0.0..1.25s]: "ఇది" @ 0.90 s
        //    - Interval 1 [1.25..2.75s]: "మంచి" @ local 0.15 s -> global 1.40 s (gap 0.50 s < 0.8 s -> stays in stmt 0!)
        //    - Interval 2 [2.75..4.00s]: empty (0 spans) -> preserves last_emitted_char='ి'
        //    - Interval 3 [4.00..6.25s]: "వచ్చింది" @ local 0.50 s -> global 4.50 s (gap 3.10 s >= 0.8 s -> new stmt 1!)
        //    - Interval 4 [6.25..8.00s]: " ఇక్కడ" (already leading space) -> must NOT double-space
        let (te_rec, te_stmts) = run_intervals(
            "te",
            "indic-600m-ext2-r1-te",
            vec![(0.0, 1.0), (1.5, 2.5), (3.0, 3.5), (4.5, 5.5), (7.0, 8.0)],
            128_000,
            vec![
                json!([{"join": "ఇది", "start_sample": 14_400, "end_sample": 14_400, "confidence": null}]),
                json!([{"join": "మంచి", "start_sample": 2_400, "end_sample": 2_400, "confidence": null}]),
                json!([]),
                json!([{"join": "వచ్చింది", "start_sample": 8_000, "end_sample": 8_000, "confidence": null}]),
                json!([{"join": " ఇక్కడ", "start_sample": 12_000, "end_sample": 12_000, "confidence": null}]),
            ],
        );
        assert_eq!(te_rec.text, "ఇది మంచి వచ్చింది ఇక్కడ");
        assert_eq!(te_rec.spans[1].text, " మంచి");
        assert_eq!(te_rec.spans[2].text, " వచ్చింది");
        assert_eq!(te_rec.spans[3].text, " ఇక్కడ");
        assert_eq!(te_stmts.len(), 3);
        assert_eq!(te_stmts[0]["text"], "ఇది మంచి");
        assert_eq!(te_stmts[1]["text"], "వచ్చింది");
        assert_eq!(te_stmts[1]["tokens"][0]["token"], " వచ్చింది");
        assert_eq!(te_stmts[2]["tokens"][0]["token"], " ఇక్కడ");

        // 2. Thai (MixedLatinWordBoundary):
        //    "gbp" -> "จานนึง" inserts single space (" จานนึง"); "จานนึง" -> "ครับ" stays unspaced!
        let (th_rec, _) = run_intervals(
            "th",
            "pathumma-0.6b-ext2-r1-th",
            vec![(0.0, 1.0), (1.4, 2.4), (2.8, 3.8)],
            64_000,
            vec![
                json!([{"join": "gbp", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                json!([{"join": "จานนึง", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                json!([{"join": "ครับ", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
            ],
        );
        assert_eq!(th_rec.spans[1].text, " จานนึง");
        assert_eq!(th_rec.spans[2].text, "ครับ");
        assert_eq!(th_rec.text, "gbp จานนึงครับ");

        // 3. Mandarin (MixedLatinWordBoundary):
        //    "中文" -> "测试" stays unspaced; "测试" -> "Bay" inserts single space!
        let (zh_rec, _) = run_intervals(
            "zh-Hans",
            "x-asr-zh-en-ext2-r1-zh-hans",
            vec![(0.0, 1.0), (1.4, 2.4), (2.8, 3.8)],
            64_000,
            vec![
                json!([{"join": "中文", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                json!([{"join": "测试", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                json!([{"join": "Bay", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
            ],
        );
        assert_eq!(zh_rec.spans[1].text, "测试");
        assert_eq!(zh_rec.spans[2].text, " Bay");
        assert_eq!(zh_rec.text, "中文测试 Bay");

        // 4. Partial failure on interval 1 (HTTP 504): leaves last_emitted_char unchanged,
        //    poisons session (0 reopens on follow-up call), and aborts transcribe_retained_intervals.
        let opens = Arc::new(AtomicUsize::new(0));
        let opens_cb = opens.clone();
        let caps = HostedSpeechCapabilities::with_capability(HostedSpeechCapability {
            image_pcr_sha256: test_pcr(),
            language_tag: "te".to_owned(),
            profile_id: "indic-600m-ext2-r1-te".to_owned(),
            protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
            sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
            max_window_samples: 240_000,
            overlap_samples: 24_000,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        });
        let _guard = install_hosted_v2_test_transport(HostedV2TestTransport {
            readiness: Box::new(|_| NvattestEnsureStatus::AlreadyInstalled),
            establish: Box::new(move |_, _, _| {
                opens_cb.fetch_add(1, Ordering::SeqCst);
                let stream = ScriptedV2HttpStream::new(Arc::new(move |idx, meta| {
                    if idx == 0 {
                        make_v2_json(
                            meta,
                            json!([{"join": "ఇది", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                        )
                    } else {
                        (
                            504,
                            b"{\"protocol_version\":2,\"reason\":\"request_timeout\",\"error\":\"timeout\"}"
                                .to_vec(),
                        )
                    }
                }));
                Ok((test_verdict(), Box::new(stream)))
            }),
            make_clock: Box::new(|| Box::new(SystemAdmissionClock)),
        });
        let active = active_config();
        let store = AttestationStateStore::new();
        let mut runner = HostedV2Runner::new(
            "te",
            "indic-600m-ext2-r1-te",
            "en-US",
            Path::new("/unused"),
            &active,
            &store,
            &caps,
            &|| Ok(()),
            &|_| {},
            None,
        );
        let vad_two = make_vad(vec![(0.0, 1.0), (1.5, 2.5)], 40_000);
        let err = crate::stage::transcribe_retained_intervals(
            &vec![0.0625_f32; 40_000],
            None,
            &vad_two,
            |samples| runner.recognize_interval(samples),
        )
        .unwrap_err();
        assert_deferred_reason(err, "hosted_transcribe_backpressure");
        assert_eq!(runner.last_emitted_char, Some('ి'));
        assert!(runner.session.as_ref().unwrap().is_poisoned());
        let follow_up_err = runner
            .recognize_interval(&[0.0625_f32; 16_000])
            .unwrap_err();
        assert_deferred_reason(follow_up_err, "hosted_transcribe_unreachable");
        assert_eq!(
            opens.load(Ordering::SeqCst),
            1,
            "poisoned runner must never reopen"
        );

        // 5. Cancellation on interval 1: returns Cancelled, leaves last_emitted_char unchanged,
        //    and aborts transcribe_retained_intervals with zero partial output.
        let cancel_after_first = AtomicBool::new(false);
        let reqs_cancel = Arc::new(AtomicUsize::new(0));
        let reqs_cancel_cb = reqs_cancel.clone();
        let _guard_cancel = install_hosted_v2_test_transport(HostedV2TestTransport {
            readiness: Box::new(|_| NvattestEnsureStatus::AlreadyInstalled),
            establish: Box::new(move |_, _, _| {
                let rc = reqs_cancel_cb.clone();
                let stream = ScriptedV2HttpStream::new(Arc::new(move |_, meta| {
                    rc.fetch_add(1, Ordering::SeqCst);
                    make_v2_json(
                        meta,
                        json!([{"join": "ఇది", "start_sample": 1_600, "end_sample": 1_600, "confidence": null}]),
                    )
                }));
                Ok((test_verdict(), Box::new(stream)))
            }),
            make_clock: Box::new(|| Box::new(SystemAdmissionClock)),
        });
        let cancel_checkpoint = || {
            if cancel_after_first.load(Ordering::SeqCst) {
                Err(TranscribeError::Cancelled)
            } else {
                Ok(())
            }
        };
        let cancel_service_io = |phase| {
            if phase == ConfidentialIoPhase::ResponseFinished {
                cancel_after_first.store(true, Ordering::SeqCst);
            }
        };
        let mut cancel_runner = HostedV2Runner::new(
            "te",
            "indic-600m-ext2-r1-te",
            "en-US",
            Path::new("/unused"),
            &active,
            &store,
            &caps,
            &cancel_checkpoint,
            &cancel_service_io,
            None,
        );
        let cancel_err = crate::stage::transcribe_retained_intervals(
            &vec![0.0625_f32; 40_000],
            None,
            &vad_two,
            |samples| cancel_runner.recognize_interval(samples),
        )
        .unwrap_err();
        assert!(matches!(cancel_err, TranscribeError::Cancelled));
        assert_eq!(cancel_runner.last_emitted_char, Some('ి'));
        assert_eq!(reqs_cancel.load(Ordering::SeqCst), 1);
    }
}
