// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Narrow `#[doc(hidden)]` driver for transport integration tests.

use std::path::Path;
use std::time::Duration;

use solstone_core_spp_ratls::AttestedIo;

use crate::TranscribeError;
use crate::backend::confidential::{hosted_transcribe_transport_error, send_multipart_request};
#[cfg(unix)]
use crate::backend::parakeet_coreml::{get_model_info_with_helper, transcribe_with_helper};
use crate::backend::parakeet_cpp::{
    ParakeetConnection, connect_ipc, transcribe_pcm_transport_with_connection,
};
use crate::speakers::{SpeakersAnalyzeBudget, invoke_speakers_analyze_helper};

#[doc(hidden)]
pub fn recorded_convey_is_up(journal_path: &Path) -> bool {
    crate::args::is_solstone_up(journal_path)
}

#[doc(hidden)]
pub enum ConfidentialMultipart {
    Unreachable { reason: String },
    Received { status: u16, body: Vec<u8> },
}

#[doc(hidden)]
pub fn confidential_multipart_exchange(
    stream: &mut dyn AttestedIo,
    host: &str,
    bearer: Option<&str>,
    wav: &[u8],
    timeout: Duration,
) -> ConfidentialMultipart {
    match send_multipart_request(stream, host, bearer, wav, timeout, &|_| {}) {
        Ok(response) => ConfidentialMultipart::Received {
            status: response.status,
            body: response.body,
        },
        Err(error) => {
            let TranscribeError::ConfidentialDeferred { reason, .. } =
                hosted_transcribe_transport_error(error)
            else {
                unreachable!("hosted transport errors are confidential deferrals");
            };
            ConfidentialMultipart::Unreachable { reason }
        }
    }
}

#[doc(hidden)]
pub enum ParakeetConnect {
    Ready,
    Deferred { reason: String },
}

#[doc(hidden)]
pub struct ParakeetWord {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub probability: Option<f64>,
}

#[doc(hidden)]
pub enum ParakeetTranscribe {
    Ok {
        words: Vec<ParakeetWord>,
        text: String,
    },
    Deferred {
        reason: String,
    },
    Failed {
        reason: String,
    },
}

#[doc(hidden)]
pub fn parakeet_connect_ipc(journal_path: &Path) -> ParakeetConnect {
    match connect_ipc(journal_path) {
        Ok(_) => ParakeetConnect::Ready,
        Err(TranscribeError::ParakeetCppDeferred { reason, .. }) => {
            ParakeetConnect::Deferred { reason }
        }
        Err(error) => panic!("unexpected parakeet IPC connect outcome: {error}"),
    }
}

#[doc(hidden)]
pub struct ParakeetIpcSession {
    slot: Option<ParakeetConnection>,
}

impl ParakeetIpcSession {
    #[doc(hidden)]
    pub fn new() -> Self {
        Self { slot: None }
    }

    #[doc(hidden)]
    pub fn transcribe_pcm(
        &mut self,
        journal_path: &Path,
        samples: &[f32],
        timeout: Duration,
    ) -> ParakeetTranscribe {
        match transcribe_pcm_transport_with_connection(
            journal_path,
            &mut self.slot,
            samples,
            timeout,
        ) {
            Ok(response) => ParakeetTranscribe::Ok {
                words: response
                    .spans
                    .into_iter()
                    .map(|word| ParakeetWord {
                        word: word.text,
                        start: word.start,
                        end: word.end,
                        probability: word.probability,
                    })
                    .collect(),
                text: response.text,
            },
            Err(TranscribeError::ParakeetCppDeferred { reason, .. }) => {
                ParakeetTranscribe::Deferred { reason }
            }
            Err(TranscribeError::ParakeetCppFailure { reason, .. }) => {
                ParakeetTranscribe::Failed { reason }
            }
            Err(error) => panic!("unexpected parakeet IPC transcribe outcome: {error}"),
        }
    }
}

impl Default for ParakeetIpcSession {
    fn default() -> Self {
        Self::new()
    }
}

#[doc(hidden)]
pub enum SpeakerInvoke {
    Completed {
        returncode: i32,
        stdout: String,
        stderr: String,
    },
    Failed {
        reason: String,
        native_exit_code: Option<i32>,
    },
}

#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn invoke_speakers_program(
    program: &Path,
    request: &[u8],
    raw_path: &Path,
    timeout: Duration,
    stdout_limit_bytes: usize,
    stderr_limit_bytes: usize,
    terminate_grace: Duration,
    kill_grace: Duration,
) -> SpeakerInvoke {
    let budget = SpeakersAnalyzeBudget {
        timeout,
        stdout_limit_bytes,
        stderr_limit_bytes,
        terminate_grace,
        kill_grace,
    };
    match invoke_speakers_analyze_helper(
        program,
        request,
        raw_path,
        budget,
        #[cfg(windows)]
        solstone_core_system::process::BoundedHelperResources::new(),
    ) {
        Ok(completed) => SpeakerInvoke::Completed {
            returncode: completed.returncode,
            stdout: completed.stdout,
            stderr: completed.stderr,
        },
        Err(error) => SpeakerInvoke::Failed {
            reason: error.reason,
            native_exit_code: error.native_exit_code,
        },
    }
}

#[doc(hidden)]
#[cfg(unix)]
pub struct CoremlWord {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub probability: Option<f64>,
}

#[doc(hidden)]
#[cfg(unix)]
pub enum CoremlTranscribe {
    Ok {
        words: Vec<CoremlWord>,
        text: String,
    },
    Deferred {
        reason: String,
    },
    Failed {
        reason: String,
    },
}

#[doc(hidden)]
#[cfg(unix)]
pub fn coreml_transcribe_with_helper(
    audio: &[f32],
    helper: &Path,
    cache_dir: &Path,
    model_version: &str,
    timeout: Duration,
) -> CoremlTranscribe {
    match transcribe_with_helper(audio, helper, cache_dir, model_version, timeout) {
        Ok(response) => CoremlTranscribe::Ok {
            words: response
                .spans
                .into_iter()
                .map(|word| CoremlWord {
                    word: word.text,
                    start: word.start,
                    end: word.end,
                    probability: word.probability,
                })
                .collect(),
            text: response.text,
        },
        Err(TranscribeError::ParakeetCoremlDeferred { reason, .. }) => {
            CoremlTranscribe::Deferred { reason }
        }
        Err(TranscribeError::ParakeetCoremlFailure { reason, .. }) => {
            CoremlTranscribe::Failed { reason }
        }
        Err(error) => panic!("unexpected CoreML transcribe outcome: {error}"),
    }
}

#[doc(hidden)]
#[cfg(unix)]
pub enum CoremlModelInfo {
    Ok {
        model: String,
        device: String,
        compute_type: String,
    },
    Failed {
        reason: String,
    },
}

#[doc(hidden)]
#[cfg(unix)]
pub fn coreml_get_model_info(
    helper: &Path,
    model_version: &str,
    timeout: Duration,
) -> CoremlModelInfo {
    match get_model_info_with_helper(helper, model_version, timeout) {
        Ok(info) => CoremlModelInfo::Ok {
            model: info.model,
            device: info.device,
            compute_type: info.compute_type,
        },
        Err(TranscribeError::ParakeetCoremlFailure { reason, .. }) => {
            CoremlModelInfo::Failed { reason }
        }
        Err(error) => panic!("unexpected CoreML version-probe outcome: {error}"),
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod speech_worker_hooks {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use serde_json::{Map, Value};
    use solstone_core_journal_config::speech_language::ReleaseCatalog;
    use solstone_core_observe_audio::VadResult;
    use solstone_core_speech_packs::SpeechPackCatalog;
    use solstone_core_speech_wire::SpeechWorkerLimits;
    use solstone_core_system::speech_routing::{
        GenerationLease, HostSpeechComponentInstaller, SpeechComponentPin,
    };

    use crate::TranscribeError;
    use crate::additional_recognizer::{
        AdditionalRecognizeError, AdditionalSessionRequest, AdditionalSpeechRecognizer,
        AdditionalSpeechSession,
    };
    use crate::backend::speech_worker::LiveAdditionalSpeechRecognizer;
    use crate::speech::{ModelInfo, Precision, Recognition, SpeechSpan};
    use crate::stage::{statements_from_spans, transcribe_retained_intervals};

    #[doc(hidden)]
    #[derive(Clone, Debug, PartialEq)]
    pub struct SpeechSpanDto {
        pub text: String,
        pub start: f64,
        pub end: f64,
        pub probability: Option<f64>,
        pub precision: String,
    }

    #[doc(hidden)]
    #[derive(Clone, Debug, PartialEq)]
    pub struct SpeechRecognitionDto {
        pub spans: Vec<SpeechSpanDto>,
        pub text: String,
    }

    #[doc(hidden)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct SpeechModelInfoDto {
        pub model: String,
        pub device: String,
        pub compute_type: String,
    }

    #[doc(hidden)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct SpeechProvenanceDto {
        pub spoken_tag: String,
        pub timing_precision: String,
        pub profile_id: String,
    }

    #[doc(hidden)]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum SpeechAdapterErrorDto {
        PrerequisiteUnavailable {
            reason: &'static str,
            detail: String,
        },
        Cancelled,
        DecodeFailed {
            reason: &'static str,
            detail: String,
        },
    }

    fn precision_to_str(precision: Precision) -> &'static str {
        match precision {
            Precision::Word => "word",
            Precision::Token => "token",
            Precision::Segment => "segment",
        }
    }

    fn precision_from_str(s: &str) -> Precision {
        match s {
            "word" => Precision::Word,
            "token" => Precision::Token,
            _ => Precision::Segment,
        }
    }

    fn to_recognition_dto(rec: Recognition) -> SpeechRecognitionDto {
        SpeechRecognitionDto {
            spans: rec
                .spans
                .into_iter()
                .map(|s| SpeechSpanDto {
                    text: s.text,
                    start: s.start,
                    end: s.end,
                    probability: s.probability,
                    precision: precision_to_str(s.precision).to_owned(),
                })
                .collect(),
            text: rec.text,
        }
    }

    fn from_recognition_dto(dto: SpeechRecognitionDto) -> Recognition {
        Recognition {
            spans: dto
                .spans
                .into_iter()
                .map(|s| SpeechSpan {
                    text: s.text,
                    start: s.start,
                    end: s.end,
                    probability: s.probability,
                    precision: precision_from_str(&s.precision),
                })
                .collect(),
            text: dto.text,
        }
    }

    fn to_error_dto(err: AdditionalRecognizeError) -> SpeechAdapterErrorDto {
        match err {
            AdditionalRecognizeError::PrerequisiteUnavailable { reason, detail } => {
                SpeechAdapterErrorDto::PrerequisiteUnavailable { reason, detail }
            }
            AdditionalRecognizeError::Cancelled => SpeechAdapterErrorDto::Cancelled,
            AdditionalRecognizeError::DecodeFailed { reason, detail } => {
                SpeechAdapterErrorDto::DecodeFailed { reason, detail }
            }
        }
    }

    #[doc(hidden)]
    #[derive(Clone)]
    pub struct SpeechAdapterRecognizer {
        inner: LiveAdditionalSpeechRecognizer,
    }

    impl SpeechAdapterRecognizer {
        #[doc(hidden)]
        pub fn production_dark() -> Result<Self, &'static str> {
            Ok(Self {
                inner: LiveAdditionalSpeechRecognizer::production_dark()?,
            })
        }

        #[doc(hidden)]
        pub fn with_component_pin(
            data_root: PathBuf,
            pin: SpeechComponentPin,
            pack_catalog: SpeechPackCatalog,
            release_catalog: ReleaseCatalog,
        ) -> Self {
            Self {
                inner: LiveAdditionalSpeechRecognizer::with_component_pin(
                    data_root,
                    pin,
                    pack_catalog,
                    release_catalog,
                ),
            }
        }

        #[doc(hidden)]
        pub fn with_installer(self, installer: Arc<dyn HostSpeechComponentInstaller>) -> Self {
            Self {
                inner: self.inner.with_installer(installer),
            }
        }

        #[doc(hidden)]
        pub fn with_bundled_helper(self, helper: PathBuf) -> Self {
            Self {
                inner: self.inner.with_bundled_helper(helper),
            }
        }

        #[doc(hidden)]
        pub fn with_limits(self, limits: SpeechWorkerLimits) -> Self {
            Self {
                inner: self.inner.with_limits(limits),
            }
        }

        #[doc(hidden)]
        pub fn with_overlap_samples(self, overlap_samples: usize) -> Self {
            Self {
                inner: self.inner.with_overlap_samples(overlap_samples),
            }
        }

        #[doc(hidden)]
        pub fn with_idle_timeout(self, idle_timeout: Option<Duration>) -> Self {
            Self {
                inner: self.inner.with_idle_timeout(idle_timeout),
            }
        }

        #[doc(hidden)]
        pub fn flush(&self) {
            self.inner.flush();
        }

        #[doc(hidden)]
        pub fn is_warm(&self) -> bool {
            self.inner.is_warm()
        }

        #[doc(hidden)]
        pub fn open_session<'a>(
            &self,
            language_tag: &'a str,
            profile_id: &'a str,
            lease: &'a GenerationLease,
        ) -> Result<SpeechAdapterSession<'a>, SpeechAdapterErrorDto> {
            let session = self
                .inner
                .open_session(AdditionalSessionRequest {
                    language_tag,
                    profile_id,
                    lease,
                })
                .map_err(to_error_dto)?;
            Ok(SpeechAdapterSession { inner: session })
        }
    }

    /// Drives the loop that runs later recordings on one kept worker.
    #[doc(hidden)]
    pub struct RecordingJobsDriver(crate::recording_jobs::RecordingJobs);

    /// What one recording sees of itself.
    #[doc(hidden)]
    pub struct RecordingSeen {
        pub arguments: Vec<String>,
        pub segment_meta: Option<serde_json::Map<String, serde_json::Value>>,
        pub queue_wait_ms: Option<u64>,
    }

    impl RecordingJobsDriver {
        #[doc(hidden)]
        pub fn new(
            pipe: std::fs::File,
            recognizer: SpeechAdapterRecognizer,
            host_total_bytes: Option<u64>,
            watched: Vec<PathBuf>,
            idle: Duration,
        ) -> Self {
            Self(
                crate::recording_jobs::RecordingJobs::new(
                    solstone_core_system::process::JobPipe::new(pipe),
                    recognizer.inner.kept_between_recordings(host_total_bytes),
                    watched,
                    idle,
                )
                .expect("job reader"),
            )
        }

        #[doc(hidden)]
        pub fn run(
            self,
            output: &mut dyn std::io::Write,
            record: &mut dyn FnMut(&SpeechAdapterRecognizer, RecordingSeen) -> u8,
        ) -> u8 {
            self.0.run(
                vec!["first".to_owned()],
                output,
                &mut |worker, arguments| {
                    let recognizer = SpeechAdapterRecognizer {
                        inner: worker.0.clone(),
                    };
                    record(
                        &recognizer,
                        RecordingSeen {
                            arguments,
                            segment_meta: crate::stage::segment_meta(),
                            queue_wait_ms: crate::stage::queue_wait_ms(),
                        },
                    )
                },
            )
        }
    }

    /// The free memory a recording is judged by, given what each reading would return.
    #[doc(hidden)]
    pub fn memory_for_next_recording(
        recognizer: &SpeechAdapterRecognizer,
        floor_bytes: Option<u64>,
        available_bytes: &dyn Fn() -> Option<u64>,
    ) -> Option<u64> {
        crate::recording_jobs::KeptWorker(recognizer.inner.clone())
            .make_room(floor_bytes, available_bytes)
    }

    #[doc(hidden)]
    pub struct SpeechAdapterSession<'a> {
        inner: Box<dyn AdditionalSpeechSession + 'a>,
    }

    impl SpeechAdapterSession<'_> {
        #[doc(hidden)]
        pub fn recognize_window(
            &mut self,
            pcm_16k_mono: &[f32],
            should_cancel: &dyn Fn() -> bool,
        ) -> Result<SpeechRecognitionDto, SpeechAdapterErrorDto> {
            self.inner
                .recognize_window(pcm_16k_mono, &|| {
                    if should_cancel() {
                        Err(TranscribeError::Cancelled)
                    } else {
                        Ok(())
                    }
                })
                .map(to_recognition_dto)
                .map_err(to_error_dto)
        }

        #[doc(hidden)]
        pub fn model_info(&self) -> SpeechModelInfoDto {
            let info = self.inner.model_info();
            SpeechModelInfoDto {
                model: info.model,
                device: info.device,
                compute_type: info.compute_type,
            }
        }

        #[doc(hidden)]
        pub fn provenance(&self) -> SpeechProvenanceDto {
            let prov = self.inner.provenance();
            SpeechProvenanceDto {
                spoken_tag: prov.spoken_tag,
                timing_precision: prov.timing_precision.as_str().to_owned(),
                profile_id: prov.profile_id,
            }
        }

        /// The check a finished recording passes before its transcript is written.
        #[doc(hidden)]
        pub fn check_publishable(&self, spans: &[SpeechSpanDto]) -> Result<(), String> {
            self.inner
                .provenance()
                .validate_spans(&from_span_dtos(spans))
        }
    }

    fn from_span_dtos(spans: &[SpeechSpanDto]) -> Vec<SpeechSpan> {
        spans
            .iter()
            .map(|s| SpeechSpan {
                text: s.text.clone(),
                start: s.start,
                end: s.end,
                probability: s.probability,
                precision: precision_from_str(&s.precision),
            })
            .collect()
    }

    #[doc(hidden)]
    pub fn statements_from_span_dtos(spans: &[SpeechSpanDto]) -> Vec<Map<String, Value>> {
        statements_from_spans(&from_span_dtos(spans), None)
    }

    #[doc(hidden)]
    pub fn transcribe_retained_interval_dtos<F>(
        audio: &[f32],
        speech_segments_s: Vec<(f64, f64)>,
        mut dispatch: F,
    ) -> Result<SpeechRecognitionDto, SpeechAdapterErrorDto>
    where
        F: FnMut(&[f32]) -> Result<SpeechRecognitionDto, SpeechAdapterErrorDto>,
    {
        let total_speech_s: f64 = speech_segments_s
            .iter()
            .map(|(s, e)| (e - s).max(0.0))
            .sum();
        let vad = VadResult {
            duration_s: audio.len() as f64 / 16_000.0,
            speech_duration_s: total_speech_s,
            has_speech: !speech_segments_s.is_empty(),
            speech_segments: speech_segments_s,
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };
        let mut captured_err: Option<SpeechAdapterErrorDto> = None;
        let result =
            transcribe_retained_intervals(audio, None, &vad, |slice| match dispatch(slice) {
                Ok(dto) => Ok((
                    from_recognition_dto(dto),
                    ModelInfo {
                        model: "test".to_owned(),
                        device: "cpu".to_owned(),
                        compute_type: "speech-worker-v1/sherpa-nemo-ctc-v1".to_owned(),
                    },
                )),
                Err(err) => {
                    captured_err = Some(err);
                    Err(TranscribeError::Cancelled)
                }
            });
        match result {
            Ok((rec, _)) => Ok(to_recognition_dto(rec)),
            Err(_) => Err(captured_err.unwrap_or(SpeechAdapterErrorDto::Cancelled)),
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[doc(hidden)]
pub use speech_worker_hooks::{
    RecordingJobsDriver, RecordingSeen, SpeechAdapterErrorDto, SpeechAdapterRecognizer,
    SpeechAdapterSession, SpeechModelInfoDto, SpeechProvenanceDto, SpeechRecognitionDto,
    SpeechSpanDto, memory_for_next_recording, statements_from_span_dtos,
    transcribe_retained_interval_dtos,
};
