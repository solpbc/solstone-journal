// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Single compiled hosted confidential speech v2 capability table and fail-closed
//! admission queries shared across routing, wake coordination, and transport admission.
//!
//! Production capabilities remain empty (`COMPILED_HOSTED_SPEECH_CAPABILITIES = &[]`)
//! until a qualified engine image measurement is admitted to both production PCR pins
//! and this table.

use std::borrow::Cow;

use solstone_core_journal_config::speech_language::{
    CanonicalizeOutcome, SpeechTimingPrecision, canonicalize_speech_language,
};

/// Protocol version required for additional-language confidential hosted speech routes.
pub const HOSTED_SPEECH_V2_PROTOCOL: u16 = 2;

/// Canonical 16 kHz mono PCM sample rate required by hosted speech v2 profiles.
pub const HOSTED_SPEECH_V2_SAMPLE_RATE: u32 = 16_000;

/// Maximum bounded audio window length (15 s at 16 kHz) for Indic CTC hosted speech v2 profiles.
pub const HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES: u32 = 240_000;

/// Maximum bounded audio window length (30 s at 16 kHz) admitted by the hosted speech v2
/// wire protocol ceiling. Individual profiles enforce their own lower negotiated bound
/// (for example 240,000 samples / 15 s for Indic CTC profiles).
pub const HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES: u32 = 480_000;

/// Timing precision declared by a hosted speech v2 profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HostedV2Precision {
    WordInterval,
    TokenInterval,
    TokenOnset,
    WindowOnly,
}

impl HostedV2Precision {
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::WordInterval => "word_interval",
            Self::TokenInterval => "token_interval",
            Self::TokenOnset => "token_onset",
            Self::WindowOnly => "window_only",
        }
    }

    pub fn from_wire_str(value: &str) -> Option<Self> {
        match value {
            "word_interval" => Some(Self::WordInterval),
            "token_interval" => Some(Self::TokenInterval),
            "token_onset" => Some(Self::TokenOnset),
            "window_only" => Some(Self::WindowOnly),
            _ => None,
        }
    }

    pub const fn to_timing_precision(self) -> SpeechTimingPrecision {
        match self {
            Self::WordInterval => SpeechTimingPrecision::WordBounds,
            Self::TokenInterval | Self::TokenOnset => SpeechTimingPrecision::TokenStarts,
            Self::WindowOnly => SpeechTimingPrecision::Segment,
        }
    }
}

/// Wire sample input encodings accepted by an attested hosted speech v2 image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HostedV2SampleInput {
    /// Legacy v2 image accepting canonical 16 kHz mono PCM16 WAV only.
    Pcm16WavOnly,
    /// v2 image accepting canonical 16 kHz mono PCM16 WAV and opt-in finite little-endian
    /// float32 (`pcm_f32le`) for lossless resampled inputs.
    Pcm16OrF32Le,
}

impl HostedV2SampleInput {
    pub const fn supports_f32le(self) -> bool {
        matches!(self, Self::Pcm16OrF32Le)
    }
}

/// One compiled, measured hosted speech capability binding an attested engine
/// PCR fingerprint to the exact v2 profile contract it was qualified to serve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostedSpeechCapabilityTuple {
    pub image_pcr_sha256: &'static str,
    pub language_tag: &'static str,
    pub profile_id: &'static str,
    pub protocol_version: u16,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    pub overlap_samples: u32,
    pub precision: HostedV2Precision,
    pub sample_input: HostedV2SampleInput,
}

/// Owned hosted speech capability entry evaluated across routing and connection admission.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HostedSpeechCapability {
    pub image_pcr_sha256: String,
    pub language_tag: String,
    pub profile_id: String,
    pub protocol_version: u16,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    pub overlap_samples: u32,
    pub precision: HostedV2Precision,
    pub sample_input: HostedV2SampleInput,
}

impl From<HostedSpeechCapabilityTuple> for HostedSpeechCapability {
    fn from(tuple: HostedSpeechCapabilityTuple) -> Self {
        Self {
            image_pcr_sha256: tuple.image_pcr_sha256.to_owned(),
            language_tag: tuple.language_tag.to_owned(),
            profile_id: tuple.profile_id.to_owned(),
            protocol_version: tuple.protocol_version,
            sample_rate: tuple.sample_rate,
            max_window_samples: tuple.max_window_samples,
            overlap_samples: tuple.overlap_samples,
            precision: tuple.precision,
            sample_input: tuple.sample_input,
        }
    }
}

impl HostedSpeechCapability {
    /// Whether this capability entry satisfies all hosted speech v2 structural bounds.
    pub fn is_valid(&self) -> bool {
        is_valid_hosted_capability_fields(
            &self.image_pcr_sha256,
            &self.language_tag,
            &self.profile_id,
            self.protocol_version,
            self.sample_rate,
            self.max_window_samples,
            self.overlap_samples,
        )
    }
}

/// Dark on `main`: no production engine measurement is admitted for hosted speech v2
/// until hardware qualification and explicit cutover add it alongside production PCR pins.
pub const COMPILED_HOSTED_SPEECH_CAPABILITIES: &[HostedSpeechCapabilityTuple] = &[];

/// Whether a compiled hosted speech capability tuple satisfies all structural bounds.
pub fn is_valid_hosted_capability_tuple(tuple: &HostedSpeechCapabilityTuple) -> bool {
    is_valid_hosted_capability_fields(
        tuple.image_pcr_sha256,
        tuple.language_tag,
        tuple.profile_id,
        tuple.protocol_version,
        tuple.sample_rate,
        tuple.max_window_samples,
        tuple.overlap_samples,
    )
}

/// Whether `value` is an exact lowercase ASCII hexadecimal string of `expected_len` bytes.
pub fn is_lowercase_hex(value: &str, expected_len: usize) -> bool {
    value.len() == expected_len
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_valid_hosted_capability_fields(
    image_pcr_sha256: &str,
    language_tag: &str,
    profile_id: &str,
    protocol_version: u16,
    sample_rate: u32,
    max_window_samples: u32,
    overlap_samples: u32,
) -> bool {
    is_lowercase_hex(image_pcr_sha256, 64)
        && !language_tag.is_empty()
        && !profile_id.is_empty()
        && protocol_version == HOSTED_SPEECH_V2_PROTOCOL
        && sample_rate == HOSTED_SPEECH_V2_SAMPLE_RATE
        && (1..=HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES).contains(&max_window_samples)
        && overlap_samples < max_window_samples
}

fn is_baseline_tag(canonical_tag: &str) -> bool {
    matches!(
        canonicalize_speech_language(canonical_tag),
        CanonicalizeOutcome::Known {
            is_baseline: true,
            ..
        }
    )
}

/// Admitted hosted-language capability table layered strictly inside existing confidential
/// attestation and entitlement checks.
///
/// This structure only restricts additional-language hosted egress; it never grants egress
/// authority or bypasses attestation on baseline or additional languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostedSpeechCapabilities {
    entries: Vec<HostedSpeechCapability>,
    require_production_pin: bool,
    pins_enforced: bool,
}

impl Default for HostedSpeechCapabilities {
    fn default() -> Self {
        Self::production_default()
    }
}

impl HostedSpeechCapabilities {
    /// Compiled production default built directly from [`COMPILED_HOSTED_SPEECH_CAPABILITIES`].
    ///
    /// Current admitted sealed images serve baseline European speech only (empty compiled table).
    /// Because the compiled table is verified in CI against production PCR pins, read-only
    /// projection callers remain connected without depending on attestation crates, while
    /// `require_production_pin` remains `true` so transport admission always re-verifies pins.
    pub fn production_default() -> Self {
        Self {
            entries: COMPILED_HOSTED_SPEECH_CAPABILITIES
                .iter()
                .copied()
                .map(HostedSpeechCapability::from)
                .collect(),
            require_production_pin: true,
            pins_enforced: true,
        }
    }

    /// Build a capability table from compiled tuples.
    ///
    /// When `require_production_pin` is `true`, all additional-language queries fail closed
    /// until [`Self::enforcing_production_pins`] filters entries against an authoritative pin set.
    pub fn from_compiled_tuples(
        tuples: &[HostedSpeechCapabilityTuple],
        require_production_pin: bool,
    ) -> Self {
        Self::from_capabilities(
            tuples
                .iter()
                .copied()
                .map(HostedSpeechCapability::from)
                .collect(),
            require_production_pin,
        )
    }

    /// Build a capability table from owned entries.
    ///
    /// When `require_production_pin` is `true`, all additional-language queries fail closed
    /// until [`Self::enforcing_production_pins`] filters entries against an authoritative pin set.
    pub fn from_capabilities(
        entries: Vec<HostedSpeechCapability>,
        require_production_pin: bool,
    ) -> Self {
        Self {
            entries,
            require_production_pin,
            pins_enforced: !require_production_pin,
        }
    }

    /// Convenience constructor admitting one non-production-pinned capability entry (for injected
    /// test capabilities).
    pub fn with_capability(capability: HostedSpeechCapability) -> Self {
        Self::from_capabilities(vec![capability], false)
    }

    /// Whether entries in this table require membership in the production PCR pin set.
    pub fn require_production_pin(&self) -> bool {
        self.require_production_pin
    }

    /// Whether production pin filtering has been satisfied for this table.
    pub fn pins_enforced(&self) -> bool {
        self.pins_enforced
    }

    /// Raw capability entries stored in this table.
    pub fn entries(&self) -> &[HostedSpeechCapability] {
        &self.entries
    }

    /// Return a pin-enforced view of this table against `allowed_pins`.
    ///
    /// When `require_production_pin` is `false`, returns a borrowed view unchanged.
    /// When `require_production_pin` is `true`, always filters entries to valid tuples whose
    /// `image_pcr_sha256` appears in `allowed_pins` and marks `pins_enforced = true`.
    pub fn enforcing_production_pins<'a>(&'a self, allowed_pins: &[&str]) -> Cow<'a, Self> {
        if !self.require_production_pin {
            return Cow::Borrowed(self);
        }
        let filtered = self
            .entries
            .iter()
            .filter(|entry| {
                entry.is_valid() && allowed_pins.contains(&entry.image_pcr_sha256.as_str())
            })
            .cloned()
            .collect();
        Cow::Owned(Self {
            entries: filtered,
            require_production_pin: true,
            pins_enforced: true,
        })
    }

    fn additional_queries_permitted(&self) -> bool {
        !self.require_production_pin || self.pins_enforced
    }

    /// Whether ANY admitted hosted image in this capability table offers `canonical_tag` on v2.
    pub fn is_offered_by_any_admitted_image(&self, canonical_tag: &str) -> bool {
        if is_baseline_tag(canonical_tag) {
            return true;
        }
        if !self.additional_queries_permitted() {
            return false;
        }
        self.entries
            .iter()
            .any(|entry| entry.is_valid() && entry.language_tag == canonical_tag)
    }

    /// Whether ANY admitted hosted image offers exact `(canonical_tag, profile_id, protocol_version)`
    /// across routing (where baseline languages remain served on v1).
    pub fn is_offered_by_any_admitted_profile(
        &self,
        canonical_tag: &str,
        profile_id: &str,
        protocol_version: u16,
    ) -> bool {
        if is_baseline_tag(canonical_tag) {
            return true;
        }
        self.has_any_admitted_v2_profile(canonical_tag, profile_id, protocol_version)
    }

    /// Whether ANY admitted v2 capability entry matches exact `(canonical_tag, profile_id, protocol_version)`
    /// strictly in the v2 table (no v1 baseline shortcut; used by v2 transport pre-channel admission).
    pub fn has_any_admitted_v2_profile(
        &self,
        canonical_tag: &str,
        profile_id: &str,
        protocol_version: u16,
    ) -> bool {
        if !self.additional_queries_permitted() {
            return false;
        }
        self.entries.iter().any(|entry| {
            entry.is_valid()
                && entry.language_tag == canonical_tag
                && entry.profile_id == profile_id
                && entry.protocol_version == protocol_version
        })
    }

    /// Whether ANY admitted v2 capability entry matches exact `(canonical_tag, profile_id, protocol_version)`
    /// and accepts lossless finite float32 (`pcm_f32le`) input.
    pub fn has_any_admitted_v2_exact_f32_profile(
        &self,
        canonical_tag: &str,
        profile_id: &str,
        protocol_version: u16,
    ) -> bool {
        if !self.additional_queries_permitted() {
            return false;
        }
        self.entries.iter().any(|entry| {
            entry.is_valid()
                && entry.language_tag == canonical_tag
                && entry.profile_id == profile_id
                && entry.protocol_version == protocol_version
                && entry.sample_input.supports_f32le()
        })
    }

    /// Look up the exact admitted v2 capability entry for a verified attested image PCR.
    ///
    /// Caller must have already verified `pcr_sha256` through composite RA-TLS attestation
    /// (`verdict.verified == true`).
    pub fn lookup_attested_capability(
        &self,
        pcr_sha256: &str,
        canonical_tag: &str,
        profile_id: &str,
        protocol_version: u16,
    ) -> Option<&HostedSpeechCapability> {
        if !self.additional_queries_permitted() || !is_lowercase_hex(pcr_sha256, 64) {
            return None;
        }
        self.entries.iter().find(|entry| {
            entry.is_valid()
                && entry.image_pcr_sha256 == pcr_sha256
                && entry.language_tag == canonical_tag
                && entry.profile_id == profile_id
                && entry.protocol_version == protocol_version
        })
    }

    /// Whether a specific actually attested image (`pcr_sha256`) admits exact
    /// `(canonical_tag, profile_id, protocol_version)`.
    pub fn is_admitted_by_attested_image(
        &self,
        pcr_sha256: &str,
        canonical_tag: &str,
        profile_id: &str,
        protocol_version: u16,
    ) -> bool {
        if is_baseline_tag(canonical_tag) {
            return true;
        }
        self.lookup_attested_capability(pcr_sha256, canonical_tag, profile_id, protocol_version)
            .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIN_A: &str = "1111111111111111111111111111111111111111111111111111111111111111";
    const PIN_B: &str = "2222222222222222222222222222222222222222222222222222222222222222";
    const TE_PROFILE: &str = "indic-600m-ext2-r1-te";

    fn valid_tuple(
        pcr: &'static str,
        lang: &'static str,
        profile: &'static str,
    ) -> HostedSpeechCapabilityTuple {
        HostedSpeechCapabilityTuple {
            image_pcr_sha256: pcr,
            language_tag: lang,
            profile_id: profile,
            protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
            sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
            max_window_samples: HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES,
            overlap_samples: 24_000,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        }
    }

    #[test]
    fn production_default_is_empty_and_preserves_baseline() {
        assert!(COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty());
        let caps = HostedSpeechCapabilities::production_default();
        assert!(caps.require_production_pin());
        assert!(caps.pins_enforced());
        assert!(caps.entries().is_empty());
        assert!(caps.is_offered_by_any_admitted_image("en-US"));
        assert!(!caps.has_any_admitted_v2_profile("en-US", TE_PROFILE, 2));
        assert!(!caps.is_offered_by_any_admitted_image("te"));
        assert!(!caps.is_offered_by_any_admitted_profile("te", TE_PROFILE, 2));
        assert!(!caps.has_any_admitted_v2_profile("te", TE_PROFILE, 2));
        assert!(
            caps.lookup_attested_capability(PIN_A, "te", TE_PROFILE, 2)
                .is_none()
        );
    }

    #[test]
    fn unverified_production_pinned_table_fails_closed_until_pin_enforced() {
        let tuples = [
            valid_tuple(PIN_A, "te", TE_PROFILE),
            valid_tuple(PIN_B, "hi", "indic-600m-ext2-r1-hi"),
        ];
        let unverified = HostedSpeechCapabilities::from_compiled_tuples(&tuples, true);
        assert!(unverified.require_production_pin());
        assert!(!unverified.pins_enforced());
        // Fails closed for ALL additional languages prior to enforcing_production_pins.
        assert!(!unverified.is_offered_by_any_admitted_image("te"));
        assert!(!unverified.is_offered_by_any_admitted_profile("te", TE_PROFILE, 2));
        assert!(!unverified.is_admitted_by_attested_image(PIN_A, "te", TE_PROFILE, 2));
        assert!(
            unverified
                .lookup_attested_capability(PIN_A, "te", TE_PROFILE, 2)
                .is_none()
        );
        // Baseline remains unaffected.
        assert!(unverified.is_offered_by_any_admitted_image("en-US"));

        // Enforcing against [PIN_A] admits PIN_A and drops PIN_B.
        let enforced = unverified.enforcing_production_pins(&[PIN_A]);
        assert!(enforced.pins_enforced());
        assert!(enforced.is_offered_by_any_admitted_profile("te", TE_PROFILE, 2));
        assert!(enforced.is_admitted_by_attested_image(PIN_A, "te", TE_PROFILE, 2));
        assert!(!enforced.is_offered_by_any_admitted_image("hi"));
        assert!(!enforced.is_admitted_by_attested_image(PIN_B, "hi", "indic-600m-ext2-r1-hi", 2));

        // Re-enforcing with a narrower/empty pin list drops PIN_A as well.
        let narrowed = enforced.enforcing_production_pins(&[]);
        assert!(!narrowed.is_offered_by_any_admitted_image("te"));
        assert!(
            narrowed
                .lookup_attested_capability(PIN_A, "te", TE_PROFILE, 2)
                .is_none()
        );
    }

    #[test]
    fn strict_lowercase_hex_and_tuple_bounds_are_enforced_uniformly() {
        let upper = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        let bad_cases = [
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: upper,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: "abcd",
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                protocol_version: 1,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                protocol_version: 3,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                sample_rate: 8_000,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                max_window_samples: 0,
                overlap_samples: 0,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                max_window_samples: HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES + 1,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
            HostedSpeechCapabilityTuple {
                max_window_samples: 16_000,
                overlap_samples: 16_000,
                ..valid_tuple(PIN_A, "te", TE_PROFILE)
            },
        ];
        for bad in bad_cases {
            assert!(!is_valid_hosted_capability_tuple(&bad));
            let caps = HostedSpeechCapabilities::from_compiled_tuples(&[bad], false);
            assert!(!caps.is_offered_by_any_admitted_image("te"));
            assert!(!caps.is_offered_by_any_admitted_profile(
                "te",
                TE_PROFILE,
                bad.protocol_version
            ));
            assert!(
                caps.lookup_attested_capability(
                    bad.image_pcr_sha256,
                    "te",
                    TE_PROFILE,
                    bad.protocol_version
                )
                .is_none()
            );
        }

        // Uppercase lookup against a valid lowercase entry is strictly rejected.
        let lower_caps =
            HostedSpeechCapabilities::with_capability(HostedSpeechCapability::from(valid_tuple(
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "te",
                TE_PROFILE,
            )));
        assert!(
            lower_caps
                .lookup_attested_capability(upper, "te", TE_PROFILE, 2)
                .is_none()
        );
        assert!(
            lower_caps
                .lookup_attested_capability(
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "te",
                    TE_PROFILE,
                    2
                )
                .is_some()
        );
    }

    #[test]
    fn hosted_v2_30s_ceiling_admits_thai_30s_and_keeps_indic_15s_and_empty_prod_table() {
        assert_eq!(HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES, 240_000);
        assert_eq!(HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES, 480_000);
        assert!(COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty());

        let te_15s = HostedSpeechCapabilityTuple {
            image_pcr_sha256: PIN_A,
            language_tag: "te",
            profile_id: TE_PROFILE,
            protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
            sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
            max_window_samples: HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
            overlap_samples: 24_000,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        };
        let th_30s = HostedSpeechCapabilityTuple {
            image_pcr_sha256: PIN_A,
            language_tag: "th",
            profile_id: "pathumma-0.6b-ext2-r1-th",
            protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
            sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
            max_window_samples: 480_000,
            overlap_samples: 24_000,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        };
        let th_over = HostedSpeechCapabilityTuple {
            max_window_samples: 480_001,
            ..th_30s
        };
        assert!(is_valid_hosted_capability_tuple(&te_15s));
        assert!(is_valid_hosted_capability_tuple(&th_30s));
        assert!(!is_valid_hosted_capability_tuple(&th_over));
    }

    #[test]
    fn exact_f32_capability_queries_distinguish_legacy_and_lossless_images() {
        let legacy = HostedSpeechCapabilityTuple {
            sample_input: HostedV2SampleInput::Pcm16WavOnly,
            ..valid_tuple(PIN_A, "te", TE_PROFILE)
        };
        let lossless = HostedSpeechCapabilityTuple {
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            ..valid_tuple(PIN_B, "te", TE_PROFILE)
        };
        assert!(!HostedV2SampleInput::Pcm16WavOnly.supports_f32le());
        assert!(HostedV2SampleInput::Pcm16OrF32Le.supports_f32le());

        let prod = HostedSpeechCapabilities::production_default();
        assert!(!prod.has_any_admitted_v2_exact_f32_profile("te", TE_PROFILE, 2));

        let legacy_caps = HostedSpeechCapabilities::from_compiled_tuples(&[legacy], false);
        assert!(legacy_caps.has_any_admitted_v2_profile("te", TE_PROFILE, 2));
        assert!(!legacy_caps.has_any_admitted_v2_exact_f32_profile("te", TE_PROFILE, 2));

        let unverified = HostedSpeechCapabilities::from_compiled_tuples(&[legacy, lossless], true);
        assert!(!unverified.has_any_admitted_v2_exact_f32_profile("te", TE_PROFILE, 2));

        let legacy_only_pinned = unverified.enforcing_production_pins(&[PIN_A]);
        assert!(legacy_only_pinned.has_any_admitted_v2_profile("te", TE_PROFILE, 2));
        assert!(!legacy_only_pinned.has_any_admitted_v2_exact_f32_profile("te", TE_PROFILE, 2));

        let both_pinned = unverified.enforcing_production_pins(&[PIN_A, PIN_B]);
        assert!(both_pinned.has_any_admitted_v2_exact_f32_profile("te", TE_PROFILE, 2));
        assert_eq!(
            both_pinned
                .lookup_attested_capability(PIN_A, "te", TE_PROFILE, 2)
                .unwrap()
                .sample_input,
            HostedV2SampleInput::Pcm16WavOnly
        );
        assert_eq!(
            both_pinned
                .lookup_attested_capability(PIN_B, "te", TE_PROFILE, 2)
                .unwrap()
                .sample_input,
            HostedV2SampleInput::Pcm16OrF32Le
        );
    }
}
