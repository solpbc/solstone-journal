// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Injectable recording-scoped recognizer seam for optional non-European speech packs.
//!
//! Keeps core transcription independent of any optional runtime binary or ONNX library while
//! enforcing generation lease pinning, one-session-per-recording reuse across retained speech
//! intervals, and strict timing-precision agreement between provenance and emitted spans.

use serde_json::{Value, json};
use solstone_core_journal_config::speech_language::{ReleaseCatalog, SpeechTimingPrecision};
use solstone_core_system::speech_routing::{
    DarkHostSpeechReadiness, GenerationLease, HostSpeechReadiness, HostedSpeechCapabilities,
};

use crate::TranscribeError;
use crate::speech::{ModelInfo, Precision, Recognition, SpeechSpan};

/// Request passed to open one recording-scoped recognizer session.
#[allow(dead_code)]
pub struct AdditionalSessionRequest<'a> {
    pub language_tag: &'a str,
    pub profile_id: &'a str,
    pub lease: &'a GenerationLease,
}

/// Truthful provenance recorded in transcript headers for additional-language routes only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdditionalProvenance {
    pub spoken_tag: String,
    pub timing_precision: SpeechTimingPrecision,
    pub profile_id: String,
    /// The recognizer reports a window it couldn't time as one `segment` span among timed
    /// words. Not persisted: each statement carries its own granularity.
    pub allows_untimed_windows: bool,
}

impl AdditionalProvenance {
    /// Serialize the persisted `.jsonl` header object (autonym is derived on read from the
    /// canonical tag so headers remain compact and independent of display catalogs).
    pub fn to_header_value(&self) -> Value {
        json!({
            "spoken_tag": self.spoken_tag,
            "timing_precision": self.timing_precision.as_str(),
            "profile_id": self.profile_id,
        })
    }

    /// Fail closed if emitted span precision disagrees with declared provenance precision or
    /// mixes incompatible precisions across spans.
    pub fn validate_spans(&self, spans: &[SpeechSpan]) -> Result<(), String> {
        let expected = match self.timing_precision {
            SpeechTimingPrecision::WordBounds => Precision::Word,
            SpeechTimingPrecision::TokenStarts => Precision::Token,
            SpeechTimingPrecision::Segment => Precision::Segment,
        };
        for span in spans {
            let untimed = self.allows_untimed_windows && span.precision == Precision::Segment;
            if span.precision != expected && !untimed {
                return Err(format!(
                    "speech provenance precision '{}' disagrees with emitted span precision '{:?}'",
                    self.timing_precision.as_str(),
                    span.precision
                ));
            }
        }
        Ok(())
    }
}

/// Typed failure returned by [`AdditionalSpeechRecognizer`] / [`AdditionalSpeechSession`].
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdditionalRecognizeError {
    /// Optional pack or runtime prerequisite became unavailable before decode completed.
    /// Handled as a recoverable wait (exit 69) with zero retry burn and zero failed header.
    PrerequisiteUnavailable {
        reason: &'static str,
        detail: String,
    },
    /// Cooperative cancellation interrupted the recording attempt.
    Cancelled,
    /// Permanent or media-level decode error after the runtime was available.
    DecodeFailed {
        reason: &'static str,
        detail: String,
    },
}

/// One open recognizer session reused across every retained speech interval and acoustic window
/// of a single recording, pinned by a [`GenerationLease`].
pub trait AdditionalSpeechSession {
    fn recognize_window(
        &mut self,
        pcm_16k_mono: &[f32],
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    ) -> Result<Recognition, AdditionalRecognizeError>;

    fn model_info(&self) -> ModelInfo;

    fn provenance(&self) -> AdditionalProvenance;

    /// Whether the engine said it left some window empty on purpose, for silence, a runaway or too
    /// many tokens. Without that, no words for audio that holds speech is a fault worth noticing.
    fn left_windows_empty_on_purpose(&self) -> bool {
        false
    }
}

/// Injectable factory opening one recording-scoped recognizer session per recording.
pub trait AdditionalSpeechRecognizer: Send + Sync {
    fn open_session<'a>(
        &self,
        request: AdditionalSessionRequest<'a>,
    ) -> Result<Box<dyn AdditionalSpeechSession + 'a>, AdditionalRecognizeError>;
}

/// Default production recognizer on dark builds: never spawns a worker and links no runtime.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableAdditionalRecognizer;

impl AdditionalSpeechRecognizer for UnavailableAdditionalRecognizer {
    fn open_session<'a>(
        &self,
        _request: AdditionalSessionRequest<'a>,
    ) -> Result<Box<dyn AdditionalSpeechSession + 'a>, AdditionalRecognizeError> {
        Err(AdditionalRecognizeError::PrerequisiteUnavailable {
            reason: "speech_pack_failed_runtime",
            detail: "optional speech recognizer is not installed".to_owned(),
        })
    }
}

/// Injectable speech routing dependencies for transcription stage execution.
pub struct SpeechRuntime<'a> {
    pub catalog: &'a ReleaseCatalog,
    pub readiness: &'a dyn HostSpeechReadiness,
    pub hosted_caps: &'a HostedSpeechCapabilities,
    pub recognizer: &'a dyn AdditionalSpeechRecognizer,
    pub os: &'a str,
    pub arch: &'a str,
    /// The engine the owner named on the command line for this run, if any.
    pub named_backend: Option<&'a str>,
}

static DARK_CATALOG: std::sync::LazyLock<ReleaseCatalog> =
    std::sync::LazyLock::new(ReleaseCatalog::default);
static DARK_READINESS: DarkHostSpeechReadiness = DarkHostSpeechReadiness;
static PRODUCTION_HOSTED_CAPS: std::sync::LazyLock<HostedSpeechCapabilities> =
    std::sync::LazyLock::new(|| {
        HostedSpeechCapabilities::production_default()
            .enforcing_production_pins(solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS)
            .into_owned()
    });
static UNAVAILABLE_RECOGNIZER: UnavailableAdditionalRecognizer = UnavailableAdditionalRecognizer;

impl SpeechRuntime<'static> {
    /// Strictly dark production runtime: zero optional offers, zero pack I/O, zero worker link.
    pub fn dark_default() -> Self {
        Self {
            catalog: &DARK_CATALOG,
            readiness: &DARK_READINESS,
            hosted_caps: &PRODUCTION_HOSTED_CAPS,
            recognizer: &UNAVAILABLE_RECOGNIZER,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            named_backend: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use solstone_core_system::speech_routing::{
        COMPILED_HOSTED_SPEECH_CAPABILITIES, HOSTED_SPEECH_V2_PROTOCOL,
        HOSTED_SPEECH_V2_SAMPLE_RATE, HostedSpeechCapabilityTuple, HostedV2Precision,
        HostedV2SampleInput,
    };

    use super::*;

    #[test]
    fn production_hosted_caps_derives_dark_empty_from_single_compiled_table() {
        assert!(COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty());
        assert!(!PRODUCTION_HOSTED_CAPS.is_offered_by_any_admitted_image("te"));
        assert!(PRODUCTION_HOSTED_CAPS.is_offered_by_any_admitted_image("en-US"));
        assert!(PRODUCTION_HOSTED_CAPS.require_production_pin());
        assert!(PRODUCTION_HOSTED_CAPS.pins_enforced());
    }

    #[test]
    fn only_a_recognizer_that_says_so_may_mix_in_an_untimed_window() {
        let span = |precision| SpeechSpan {
            text: "word".to_owned(),
            start: 0.0,
            end: 1.0,
            probability: None,
            precision,
        };
        let mixed = [span(Precision::Word), span(Precision::Segment)];
        let mut provenance = AdditionalProvenance {
            spoken_tag: "ko".to_owned(),
            timing_precision: SpeechTimingPrecision::WordBounds,
            profile_id: "profile".to_owned(),
            allows_untimed_windows: false,
        };
        assert!(provenance.validate_spans(&mixed).is_err());
        provenance.allows_untimed_windows = true;
        assert!(provenance.validate_spans(&mixed).is_ok());
        assert!(
            provenance
                .validate_spans(&[span(Precision::Token)])
                .is_err()
        );
    }

    #[test]
    fn hosted_caps_enforces_production_pcr_pins() {
        let unpinned = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let pinned = solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS[0];
        let tuples = [
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: unpinned,
                language_tag: "hi",
                profile_id: "indic-600m-ext2-r1-hi",
                protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
                sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
                max_window_samples: 240_000,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
                sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: pinned,
                language_tag: "te",
                profile_id: "indic-600m-ext2-r1-te",
                protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
                sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
                max_window_samples: 240_000,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
                sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            },
        ];
        let unverified = HostedSpeechCapabilities::from_compiled_tuples(&tuples, true);
        assert!(!unverified.is_offered_by_any_admitted_image("te"));
        assert!(!unverified.is_offered_by_any_admitted_image("hi"));

        let caps = unverified
            .enforcing_production_pins(solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS);
        assert!(caps.is_offered_by_any_admitted_image("te"));
        assert!(caps.is_admitted_by_attested_image(
            pinned,
            "te",
            "indic-600m-ext2-r1-te",
            HOSTED_SPEECH_V2_PROTOCOL
        ));
        assert!(!caps.is_offered_by_any_admitted_image("hi"));
        assert!(!caps.is_admitted_by_attested_image(
            unpinned,
            "hi",
            "indic-600m-ext2-r1-hi",
            HOSTED_SPEECH_V2_PROTOCOL
        ));
    }
}
