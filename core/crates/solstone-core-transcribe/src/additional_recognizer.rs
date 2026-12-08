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
            if span.precision != expected {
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
}

static DARK_CATALOG: std::sync::LazyLock<ReleaseCatalog> =
    std::sync::LazyLock::new(ReleaseCatalog::default);
static DARK_READINESS: DarkHostSpeechReadiness = DarkHostSpeechReadiness;
static PRODUCTION_HOSTED_CAPS: std::sync::LazyLock<HostedSpeechCapabilities> =
    std::sync::LazyLock::new(|| {
        hosted_capabilities_from_table(
            &crate::backend::confidential_v2::HostedCapabilityTable::production(),
        )
    });
static UNAVAILABLE_RECOGNIZER: UnavailableAdditionalRecognizer = UnavailableAdditionalRecognizer;

/// Derive pre-channel and post-attestation [`HostedSpeechCapabilities`] directly from the
/// single compiled `confidential_v2` capability table, admitting only valid tuples whose PCR
/// belongs to `PRODUCTION_PCR_SHA256_PINS` when `require_production_pin` holds.
pub(crate) fn hosted_capabilities_from_table(
    table: &crate::backend::confidential_v2::HostedCapabilityTable<'_>,
) -> HostedSpeechCapabilities {
    let mut caps = HostedSpeechCapabilities::production_default();
    for tuple in table.tuples {
        if !crate::backend::confidential_v2::is_valid_tuple(tuple) {
            continue;
        }
        if table.require_production_pin
            && !solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS
                .contains(&tuple.image_pcr_sha256)
        {
            continue;
        }
        caps.insert_image_profile(
            tuple.image_pcr_sha256,
            tuple.language_tag,
            tuple.profile_id,
            tuple.protocol_version,
        );
    }
    caps
}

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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::confidential_v2::{
        CANONICAL_V2_SAMPLE_RATE, HostedCapabilityTable, HostedSpeechCapabilityTuple,
        HostedV2Precision, PROTOCOL_VERSION,
    };

    #[test]
    fn production_hosted_caps_derives_dark_empty_from_compiled_v2_table() {
        let caps = hosted_capabilities_from_table(&HostedCapabilityTable::production());
        assert!(!caps.is_offered_by_any_admitted_image("te"));
        assert!(caps.is_offered_by_any_admitted_image("en-US"));
    }

    #[test]
    fn hosted_caps_table_derivation_enforces_production_pcr_pins() {
        let unpinned = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let pinned = solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS[0];
        let tuples = [
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: unpinned,
                language_tag: "hi",
                profile_id: "indic-600m-ext2-r1-hi",
                protocol_version: PROTOCOL_VERSION,
                sample_rate: CANONICAL_V2_SAMPLE_RATE,
                max_window_samples: 240_000,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: pinned,
                language_tag: "te",
                profile_id: "indic-600m-ext2-r1-te",
                protocol_version: PROTOCOL_VERSION,
                sample_rate: CANONICAL_V2_SAMPLE_RATE,
                max_window_samples: 240_000,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
            },
        ];
        let table = HostedCapabilityTable {
            tuples: &tuples,
            require_production_pin: true,
        };
        let caps = hosted_capabilities_from_table(&table);
        assert!(caps.is_offered_by_any_admitted_image("te"));
        assert!(caps.is_admitted_by_attested_image(
            pinned,
            "te",
            "indic-600m-ext2-r1-te",
            PROTOCOL_VERSION
        ));
        assert!(!caps.is_offered_by_any_admitted_image("hi"));
        assert!(!caps.is_admitted_by_attested_image(
            unpinned,
            "hi",
            "indic-600m-ext2-r1-hi",
            PROTOCOL_VERSION
        ));
    }
}
