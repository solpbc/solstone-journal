// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Spoken-language canonicalization, precedence resolution, and release availability.
//!
//! Spoken-language routing is deliberately independent from display locale and
//! generated-text language (`identity.language` / `output_language_from_config_for`).
//! Follow mode reads the raw `identity.language` tag before UI locale negotiation so
//! languages omitted from packaged UI catalogs or generated-text pickers (such as
//! Burmese `"my"`, Telugu `"te"`, Polish `"pl"`, or an explicit unsupported script
//! tag like `"zh-Hant"`) are never silently collapsed into English.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Configuration key inside `config/journal.json` → `transcribe`.
pub const TRANSCRIBE_LANGUAGE_KEY: &str = "language";

/// Portable optional speech-pack preference section inside `config/journal.json` → `transcribe`.
pub const TRANSCRIBE_SPEECH_PACKS_KEY: &str = "speech_packs";

/// Portable automatic-download preference key inside `transcribe.speech_packs` (defaults to `true`).
pub const SPEECH_PACKS_AUTO_DOWNLOAD_KEY: &str = "auto_download";

/// Portable per-language opt-out list inside `transcribe.speech_packs` (defaults to empty).
pub const SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY: &str = "suppressed_languages";

/// Explicit operator-seeded per-journal pilot enrollment list inside `config/journal.json` →
/// `transcribe.pilots` (defaults to empty; never writable through generic Settings config PUT).
pub const TRANSCRIBE_PILOTS_KEY: &str = "pilots";

/// Individual packaged European languages exposed directly in spoken-language pickers (Variant B),
/// each backed by the existing multilingual Parakeet v3 baseline recognizer.
pub const PICKER_B_BASELINE_TAGS: [&str; 6] = ["en-US", "de", "es-419", "fr", "it", "pt"];

/// Baseline European speech profile identifier (Parakeet TDT 0.6B v3).
pub const PARAKEET_V3_PROFILE_ID: &str = "parakeet-tdt-0.6b-v3";

/// Shared IndicConformer-600M external-weights family identifier.
pub const INDIC_600M_EXT2_FAMILY_ID: &str = "indic-600m-ext2";

/// Measured byte subtotal for the four Indic model/tokenizer files only
/// (`indic-conformer-600m.int8.weights`, `hi.int8.onnx`, `te.int8.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const INDIC_600M_EXT2_MODEL_BYTES: u64 = 660_678_093;

/// Canonical profile identifiers aligned across native recognition and pack storage.
pub const INDIC_600M_EXT2_TE_PROFILE_ID: &str = "indic-600m-ext2-r1-te";
pub const INDIC_600M_EXT2_HI_PROFILE_ID: &str = "indic-600m-ext2-r1-hi";

/// Thai Pathumma ASR RNNT 0.6B external-weights family identifier (held dark on `main`).
pub const PATHUMMA_0_6B_EXT2_FAMILY_ID: &str = "pathumma-0.6b-ext2";

/// Measured byte subtotal for the five Pathumma 0.6B model/tokenizer files only
/// (`encoder.int8.weights`, `encoder.int8.onnx`, `decoder.onnx`, `joiner.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const PATHUMMA_0_6B_EXT2_MODEL_BYTES: u64 = 693_581_411;

/// Canonical logical profile identifier for Thai Pathumma 0.6B (`r1`).
pub const PATHUMMA_0_6B_EXT2_TH_PROFILE_ID: &str = "pathumma-0.6b-ext2-r1-th";

/// Mandarin Chinese/English X-ASR-zh-en external-weights family identifier (held dark on `main`).
pub const X_ASR_ZH_EN_EXT2_FAMILY_ID: &str = "x-asr-zh-en-ext2";

/// Measured byte subtotal for the five X-ASR-zh-en model/tokenizer files only
/// (`encoder.int8.weights`, `encoder.int8.onnx`, `decoder.onnx`, `joiner.int8.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const X_ASR_ZH_EN_EXT2_MODEL_BYTES: u64 = 175_024_009;

/// Canonical logical profile identifier for Simplified Mandarin X-ASR-zh-en (`r1`).
pub const X_ASR_ZH_EN_EXT2_ZH_HANS_PROFILE_ID: &str = "x-asr-zh-en-ext2-r1-zh-hans";

/// Burmese Nara SAR INT8 external-weights family identifier (held dark on `main`).
pub const NARA_SAR_EXT2_FAMILY_ID: &str = "nara-sar-ext2";

/// Measured byte subtotal for the three Burmese model/tokenizer files only
/// (`acoustic.int8.weights`, `acoustic.int8.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const NARA_SAR_EXT2_MODEL_BYTES: u64 = 366_021_725;

/// Canonical logical profile identifier for Burmese Nara SAR (`r1`).
pub const NARA_SAR_EXT2_MY_PROFILE_ID: &str = "nara-sar-ext2-r1-my";

pub const PERKUTUT_0_6B_EXT2_FAMILY_ID: &str = "perkutut-0.6b-ext2";
pub const PERKUTUT_0_6B_EXT2_ID_PROFILE_ID: &str = "perkutut-0.6b-ext2-r1-id";
/// Model and tokenizer bytes, excluding the notice.
pub const PERKUTUT_0_6B_EXT2_MODEL_BYTES: u64 = 954_248_964;
pub const KO_NANO_EXT_FAMILY_ID: &str = "ko-nano-ext";
pub const KO_NANO_EXT_KO_PROFILE_ID: &str = "ko-nano-ext-r1-ko";
/// Model and tokenizer bytes, excluding the notice.
pub const KO_NANO_EXT_MODEL_BYTES: u64 = 1_009_607_415;

/// Number of European baseline languages served by Parakeet v3.
pub const BASELINE_EUROPEAN_LANGUAGE_COUNT: usize = 25;

/// Default canonical baseline spoken language when unset.
pub const DEFAULT_SPOKEN_LANGUAGE: &str = "en-US";

/// Result of explicit spoken-language tag canonicalization.
///
/// There is intentionally no blanket primary-language fallback: unrecognized tags
/// and incompatible scripts (such as `zh-Hant`, `zh-TW`, `hi-Latn`, `te-Latn`, or
/// `es-Cyrl-MX`) stay [`CanonicalizeOutcome::Unsupported`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonicalizeOutcome {
    Known {
        canonical: &'static str,
        autonym: &'static str,
        is_baseline: bool,
    },
    Unsupported {
        raw: String,
    },
}

impl CanonicalizeOutcome {
    pub fn canonical_tag(&self) -> Option<&'static str> {
        match self {
            Self::Known { canonical, .. } => Some(*canonical),
            Self::Unsupported { .. } => None,
        }
    }
}

/// Where a recording's or journal's spoken-language selection originated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechLanguageOrigin {
    JournalFollow,
    ExplicitSetting,
    OwnerCorrection,
}

impl SpeechLanguageOrigin {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::JournalFollow => "journal_follow",
            Self::ExplicitSetting => "explicit_setting",
            Self::OwnerCorrection => "owner_correction",
        }
    }
}

/// Pure inputs to spoken-language precedence resolution.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpeechSelectionInput<'a> {
    pub per_source_correction: Option<&'a str>,
    pub existing_bound_intent: Option<(&'a str, SpeechLanguageOrigin)>,
    pub explicit_transcribe_language: Option<&'a str>,
    pub raw_configured_journal_language: Option<&'a str>,
}

/// Resolved spoken language preserving origin and any unsupported explicit tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedSpeechLanguage {
    Known {
        tag: &'static str,
        autonym: &'static str,
        is_baseline: bool,
        origin: SpeechLanguageOrigin,
    },
    Unsupported {
        raw: String,
        origin: SpeechLanguageOrigin,
    },
}

impl ResolvedSpeechLanguage {
    pub fn origin(&self) -> SpeechLanguageOrigin {
        match self {
            Self::Known { origin, .. } | Self::Unsupported { origin, .. } => *origin,
        }
    }

    pub fn tag_str(&self) -> &str {
        match self {
            Self::Known { tag, .. } => tag,
            Self::Unsupported { raw, .. } => raw.as_str(),
        }
    }

    pub fn autonym(&self) -> Option<&'static str> {
        match self {
            Self::Known { autonym, .. } => Some(*autonym),
            Self::Unsupported { .. } => None,
        }
    }

    pub fn is_baseline(&self) -> bool {
        matches!(
            self,
            Self::Known {
                is_baseline: true,
                ..
            }
        )
    }
}

/// Release-level offering state of one language independent of pilot enrollment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseOfferState {
    Baseline,
    Dark,
    LocalPilot,
    Available,
}

/// Pilot enrollment axis, strictly separate from binary/target eligibility.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PilotAdmission {
    #[default]
    NotEnrolled,
    Enrolled,
}

/// Effective wire-level offer state combining release state and pilot admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferState {
    Baseline,
    Ga,
    PilotEnrolled,
    PilotDark,
    NotOffered,
}

impl OfferState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Ga => "ga",
            Self::PilotEnrolled => "pilot_enrolled",
            Self::PilotDark => "pilot_dark",
            Self::NotOffered => "not_offered",
        }
    }
}

/// Active audio processing lane resolved from existing journal policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActiveSpeechLane {
    Local,
    Confidential,
    Disabled,
}

impl ActiveSpeechLane {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Confidential => "confidential",
            Self::Disabled => "disabled",
        }
    }
}

/// High-level route classification shared across settings, health, home, and thinking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteTier {
    Baseline,
    Ga,
    LocalPilot,
    PilotDark,
    UnsupportedLane,
    UnsupportedTarget,
    UnsupportedRelease,
}

impl RouteTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Ga => "ga",
            Self::LocalPilot => "local_pilot",
            Self::PilotDark => "pilot_dark",
            Self::UnsupportedLane => "unsupported_lane",
            Self::UnsupportedTarget => "unsupported_target",
            Self::UnsupportedRelease => "unsupported_release",
        }
    }
}

/// Truthful statement/span timing precision contract for a speech route.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeechTimingPrecision {
    WordBounds,
    TokenStarts,
    Segment,
}

impl SpeechTimingPrecision {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WordBounds => "word_bounds",
            Self::TokenStarts => "token_starts",
            Self::Segment => "segment",
        }
    }
}

/// Per-language compiled descriptor in [`ReleaseCatalog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageOffer {
    pub tag: &'static str,
    pub autonym: &'static str,
    pub release_state: ReleaseOfferState,
    pub family_id: Option<&'static str>,
    pub profile_id: &'static str,
    pub model_bytes: Option<u64>,
    pub timing_precision: SpeechTimingPrecision,
    /// When `true`, qualified on desktop local targets (`macos-arm64`, `linux-x86_64/aarch64`,
    /// `windows-x86_64/aarch64`).
    pub supports_desktop_local: bool,
    /// Optional explicit allowlist of freshly qualified desktop target identifiers
    /// (for example `["linux-x86_64", "windows-x86_64", "windows-aarch64"]`). When `Some`,
    /// other desktop targets evaluate as `target_eligible = false` (`unsupported_target`) until
    /// independently qualified.
    pub qualified_local_targets: Option<&'static [&'static str]>,
}

/// Compiled availability catalog driving all spoken-language routing and projections.
///
/// [`ReleaseCatalog::default`] keeps all 25 baseline European languages active and admits seven
/// additional languages (`"zh-Hans"`, `"hi"`, `"th"`, `"te"`, `"my"`, `"id"`) strictly as per-journal
/// opt-in [`ReleaseOfferState::LocalPilot`] ([`PilotAdmission::NotEnrolled`] by default) on the
/// five qualified desktop targets. Japanese (`"ja"`) and Marathi (`"mr"`) are known but not
/// offered to any journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseCatalog {
    pub pilot_admission: PilotAdmission,
    pilot_enrolled_tags: BTreeSet<String>,
    offers: Vec<LanguageOffer>,
}

/// Evaluated four-axis availability for a canonical language on a specific host and lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageAvailability {
    pub tag: &'static str,
    pub autonym: &'static str,
    pub target_eligible: bool,
    pub offer_state: OfferState,
    pub route_tier: RouteTier,
    pub local_status: &'static str,
    pub confidential_status: &'static str,
    pub timing_precision: SpeechTimingPrecision,
    pub family_id: Option<&'static str>,
    pub profile_id: &'static str,
    pub model_bytes: Option<u64>,
}

impl LanguageAvailability {
    /// Whether this language is selectable on the active lane in this release/pilot/host.
    pub fn is_selectable(&self) -> bool {
        matches!(
            self.route_tier,
            RouteTier::Baseline | RouteTier::Ga | RouteTier::LocalPilot
        )
    }

    /// Whether this language has an active local optional pack route on this host.
    pub fn is_optional_local_eligible(&self) -> bool {
        self.target_eligible
            && matches!(self.offer_state, OfferState::Ga | OfferState::PilotEnrolled)
    }
}

/// Classification for Home Today Note A derived from [`ReleaseCatalog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageNoteKind {
    Unsupported,
    /// The journal's recordings wait until this language's speech is offered.
    WaitsUntilOffered,
    LocalPilot,
    HostedUnavailableLocalPilot,
}

impl LanguageNoteKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::WaitsUntilOffered => "waits_until_offered",
            Self::LocalPilot => "local_pilot",
            Self::HostedUnavailableLocalPilot => "hosted_unavailable_local_pilot",
        }
    }
}

/// Evaluated Today Note A decision for a language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageNoteDecision {
    pub tag: &'static str,
    pub name: &'static str,
    pub kind: LanguageNoteKind,
    pub offer_state: OfferState,
    pub active_lane: ActiveSpeechLane,
    pub model_bytes: Option<u64>,
}

#[derive(Clone, Copy)]
enum AllowedScript {
    Latin,
    Cyrillic,
    Greek,
}

#[derive(Clone, Copy)]
struct BaselineLanguageEntry {
    primary: &'static str,
    canonical: &'static str,
    autonym: &'static str,
    script: AllowedScript,
}

const BASELINE_LANGUAGES: [BaselineLanguageEntry; BASELINE_EUROPEAN_LANGUAGE_COUNT] = [
    BaselineLanguageEntry {
        primary: "bg",
        canonical: "bg",
        autonym: "Български",
        script: AllowedScript::Cyrillic,
    },
    BaselineLanguageEntry {
        primary: "cs",
        canonical: "cs",
        autonym: "Čeština",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "da",
        canonical: "da",
        autonym: "Dansk",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "de",
        canonical: "de",
        autonym: "Deutsch",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "el",
        canonical: "el",
        autonym: "Ελληνικά",
        script: AllowedScript::Greek,
    },
    BaselineLanguageEntry {
        primary: "en",
        canonical: "en-US",
        autonym: "English",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "es",
        canonical: "es-419",
        autonym: "español (Latinoamérica)",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "et",
        canonical: "et",
        autonym: "Eesti",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "fi",
        canonical: "fi",
        autonym: "Suomi",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "fr",
        canonical: "fr",
        autonym: "français",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "hr",
        canonical: "hr",
        autonym: "Hrvatski",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "hu",
        canonical: "hu",
        autonym: "Magyar",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "it",
        canonical: "it",
        autonym: "italiano",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "lt",
        canonical: "lt",
        autonym: "Lietuvių",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "lv",
        canonical: "lv",
        autonym: "Latviešu",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "mt",
        canonical: "mt",
        autonym: "Malti",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "nl",
        canonical: "nl",
        autonym: "Nederlands",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "pl",
        canonical: "pl",
        autonym: "Polski",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "pt",
        canonical: "pt",
        autonym: "Português",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "ro",
        canonical: "ro",
        autonym: "Română",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "ru",
        canonical: "ru",
        autonym: "Русский",
        script: AllowedScript::Cyrillic,
    },
    BaselineLanguageEntry {
        primary: "sk",
        canonical: "sk",
        autonym: "Slovenčina",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "sl",
        canonical: "sl",
        autonym: "Slovenščina",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "sv",
        canonical: "sv",
        autonym: "Svenska",
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "uk",
        canonical: "uk",
        autonym: "Українська",
        script: AllowedScript::Cyrillic,
    },
];

/// Additional cataloged non-European languages, in canonical display order.
pub const ADDITIONAL_LANGUAGE_TAGS: [&str; 9] =
    ["zh-Hans", "hi", "th", "te", "my", "id", "ko", "ja", "mr"];

/// Languages whose recordings wait until their own speech is offered to the journal. The other
/// additional languages go to the baseline recognizer until then.
pub const WAITS_UNTIL_OFFERED_TAGS: &[&str] = &["ko", "ja", "mr"];

/// Freshly qualified desktop targets admitted for the scoped local Telugu pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const TELUGU_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Qualified desktop targets admitted for the scoped local Hindi pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const HINDI_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Qualified desktop targets admitted for the scoped local Mandarin (`zh-Hans`) pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const MANDARIN_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Qualified desktop targets admitted for the scoped local Thai (`th`) pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const THAI_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Qualified desktop targets admitted for the scoped local Burmese (`my`) pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const BURMESE_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Qualified desktop targets admitted for the scoped local Indonesian (`id`) pilot.
/// Mobile and other non-qualified hosts remain excluded.
pub const INDONESIAN_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

pub const KOREAN_LOCAL_PILOT_QUALIFIED_TARGETS: &[&str] = &[
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
];

/// Normalize a desktop `(os, arch)` pair to its canonical target identifier.
pub fn desktop_local_target_id(os: &str, arch: &str) -> Option<&'static str> {
    let os = os.to_ascii_lowercase();
    let arch = arch.to_ascii_lowercase();
    match (os.as_str(), arch.as_str()) {
        ("macos" | "darwin", "aarch64" | "arm64") => Some("macos-arm64"),
        ("linux", "x86_64" | "amd64" | "x64") => Some("linux-x86_64"),
        ("linux", "aarch64" | "arm64") => Some("linux-aarch64"),
        ("windows", "x86_64" | "amd64" | "x64") => Some("windows-x86_64"),
        ("windows", "aarch64" | "arm64") => Some("windows-aarch64"),
        _ => None,
    }
}

/// Desktop targets that support optional native local speech components.
pub fn desktop_local_target_supported(os: &str, arch: &str) -> bool {
    desktop_local_target_id(os, arch).is_some()
}

/// Portable per-journal optional speech-pack preferences stored under
/// `config/journal.json` → `transcribe.speech_packs`.
///
/// Travels with the journal across backups, restores, and host moves while live machine state
/// (disk checks, network metering, verified cache blobs, generations, partials) stays host-local.
/// Absence of `transcribe.speech_packs` reads identically to [`JournalSpeechPackPolicy::default`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalSpeechPackPolicy {
    pub auto_download: bool,
    pub suppressed_languages: BTreeSet<String>,
}

impl Default for JournalSpeechPackPolicy {
    fn default() -> Self {
        Self {
            auto_download: true,
            suppressed_languages: BTreeSet::new(),
        }
    }
}

impl JournalSpeechPackPolicy {
    /// True when policy equals the legacy absence default (`auto_download: true`, zero opt-outs).
    pub fn is_default(&self) -> bool {
        self.auto_download && self.suppressed_languages.is_empty()
    }

    /// Whether this journal has explicitly opted out of automatic downloads/use for `tag`.
    pub fn is_suppressed(&self, tag: &str) -> bool {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return false;
        }
        match canonicalize_speech_language(trimmed) {
            CanonicalizeOutcome::Known {
                canonical,
                is_baseline: false,
                ..
            } => self.suppressed_languages.contains(canonical),
            CanonicalizeOutcome::Known {
                is_baseline: true, ..
            } => false,
            CanonicalizeOutcome::Unsupported { raw } => self.suppressed_languages.contains(&raw),
        }
    }

    /// Record an explicit per-language opt-out for a canonical additional language tag.
    ///
    /// Returns `true` when the language was newly added, or `false` if already present or
    /// ineligible (empty or baseline European).
    pub fn suppress(&mut self, tag: &str) -> bool {
        match canonicalize_speech_language(tag) {
            CanonicalizeOutcome::Known {
                canonical,
                is_baseline: false,
                ..
            } => self.suppressed_languages.insert(canonical.to_owned()),
            _ => false,
        }
    }

    /// Clear an explicit per-language opt-out (invoked ONLY by an explicit owner install action,
    /// never by switching `transcribe.language`).
    ///
    /// Returns `true` when an existing opt-out was removed.
    pub fn clear_suppression(&mut self, tag: &str) -> bool {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return false;
        }
        let mut removed = self.suppressed_languages.remove(trimmed);
        if let CanonicalizeOutcome::Known {
            canonical,
            is_baseline: false,
            ..
        } = canonicalize_speech_language(trimmed)
        {
            removed |= self.suppressed_languages.remove(canonical);
        }
        removed
    }

    /// Deterministic sorted list of suppressed language tags for JSON projection.
    pub fn suppressed_list(&self) -> Vec<String> {
        self.suppressed_languages.iter().cloned().collect()
    }
}

/// Read portable [`JournalSpeechPackPolicy`] from `config/journal.json`, defaulting cleanly on
/// absent keys while preserving any unrecognized future-release opt-out tags verbatim.
pub fn read_journal_speech_pack_policy(config: &Map<String, Value>) -> JournalSpeechPackPolicy {
    let Some(speech_packs) = config
        .get("transcribe")
        .and_then(Value::as_object)
        .and_then(|transcribe| transcribe.get(TRANSCRIBE_SPEECH_PACKS_KEY))
        .and_then(Value::as_object)
    else {
        return JournalSpeechPackPolicy::default();
    };
    let auto_download = speech_packs
        .get(SPEECH_PACKS_AUTO_DOWNLOAD_KEY)
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let mut suppressed_languages = BTreeSet::new();
    if let Some(items) = speech_packs
        .get(SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY)
        .and_then(Value::as_array)
    {
        for item in items {
            let Some(raw) = item.as_str().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            match canonicalize_speech_language(raw) {
                CanonicalizeOutcome::Known {
                    canonical,
                    is_baseline: false,
                    ..
                } => {
                    suppressed_languages.insert(canonical.to_owned());
                }
                CanonicalizeOutcome::Known {
                    is_baseline: true, ..
                } => {}
                CanonicalizeOutcome::Unsupported { raw } => {
                    suppressed_languages.insert(raw);
                }
            }
        }
    }
    JournalSpeechPackPolicy {
        auto_download,
        suppressed_languages,
    }
}

/// Apply [`JournalSpeechPackPolicy`] into a `transcribe` JSON object while preserving all sibling
/// keys (including `language`, `backend`, `parakeet`, `parakeet-cpp`, `owner_voice_only`,
/// `confidential_audio`, and any unknown future sibling keys inside `speech_packs`).
///
/// Removes `transcribe.speech_packs` completely when the policy returns to defaults and no
/// unknown future sibling keys remain inside `speech_packs`, maintaining exact legacy absence
/// compatibility. Returns `true` if `transcribe` changed.
pub fn apply_journal_speech_pack_policy(
    transcribe: &mut Map<String, Value>,
    policy: &JournalSpeechPackPolicy,
) -> bool {
    let existing_before = transcribe.get(TRANSCRIBE_SPEECH_PACKS_KEY).cloned();
    let mut unknown_siblings = Map::new();
    if let Some(existing_obj) = transcribe
        .get(TRANSCRIBE_SPEECH_PACKS_KEY)
        .and_then(Value::as_object)
    {
        for (key, value) in existing_obj {
            if key != SPEECH_PACKS_AUTO_DOWNLOAD_KEY && key != SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY
            {
                unknown_siblings.insert(key.clone(), value.clone());
            }
        }
    }

    if policy.is_default() && unknown_siblings.is_empty() {
        return transcribe.remove(TRANSCRIBE_SPEECH_PACKS_KEY).is_some();
    }

    let mut next_obj = unknown_siblings;
    next_obj.insert(
        SPEECH_PACKS_AUTO_DOWNLOAD_KEY.to_owned(),
        Value::Bool(policy.auto_download),
    );
    next_obj.insert(
        SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY.to_owned(),
        Value::Array(
            policy
                .suppressed_languages
                .iter()
                .cloned()
                .map(Value::String)
                .collect(),
        ),
    );
    let next_value = Value::Object(next_obj);
    let changed = existing_before.as_ref() != Some(&next_value);
    transcribe.insert(TRANSCRIBE_SPEECH_PACKS_KEY.to_owned(), next_value);
    changed
}

/// Read the raw `identity.language` string from `config/journal.json` before UI locale negotiation.
pub fn raw_identity_language(config: &Map<String, Value>) -> Option<&str> {
    config
        .get("identity")
        .and_then(Value::as_object)
        .and_then(|identity| identity.get(crate::IDENTITY_LANGUAGE_KEY))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Read the explicit `transcribe.language` string from `config/journal.json`, if present.
pub fn explicit_transcribe_language(config: &Map<String, Value>) -> Option<&str> {
    config
        .get("transcribe")
        .and_then(Value::as_object)
        .and_then(|transcribe| transcribe.get(TRANSCRIBE_LANGUAGE_KEY))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Read explicit per-journal operator pilot language tags from `config/journal.json` →
/// `transcribe.pilots`.
///
/// Canonicalizes valid non-baseline tags and degrades cleanly (ignoring non-array, non-string,
/// baseline, or invalid entries without panicking) so malformed values never break ordinary
/// config loading.
pub fn read_journal_speech_pilots(config: &Map<String, Value>) -> BTreeSet<String> {
    let mut enrolled = BTreeSet::new();
    let Some(items) = config
        .get("transcribe")
        .and_then(Value::as_object)
        .and_then(|transcribe| transcribe.get(TRANSCRIBE_PILOTS_KEY))
        .and_then(Value::as_array)
    else {
        return enrolled;
    };
    for item in items {
        let Some(raw) = item.as_str().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        if let CanonicalizeOutcome::Known {
            canonical,
            is_baseline: false,
            ..
        } = canonicalize_speech_language(raw)
        {
            enrolled.insert(canonical.to_owned());
        }
    }
    enrolled
}

/// Overlay per-journal `transcribe.pilots` onto `base` without changing any offer's compiled
/// [`ReleaseOfferState`] (a [`ReleaseOfferState::Dark`] language remains dark even if named in
/// `transcribe.pilots`).
pub fn catalog_with_journal_pilots(
    base: &ReleaseCatalog,
    config: &Map<String, Value>,
) -> ReleaseCatalog {
    let pilots = read_journal_speech_pilots(config);
    if pilots.is_empty() {
        return base.clone();
    }
    base.clone().with_pilot_enrolled_tags(pilots)
}

/// Convenience variant of [`catalog_with_journal_pilots`] accepting `Option<&Map<String, Value>>`.
pub fn catalog_with_optional_journal_pilots(
    base: &ReleaseCatalog,
    config: Option<&Map<String, Value>>,
) -> ReleaseCatalog {
    match config {
        Some(map) => catalog_with_journal_pilots(base, map),
        None => base.clone(),
    }
}

/// Whether this journal's new recordings wait because speech in its language isn't offered to it
/// yet. See [`ReleaseCatalog::waits_until_offered`].
pub fn journal_speech_waits_until_offered(
    base: &ReleaseCatalog,
    config: Option<&Map<String, Value>>,
) -> bool {
    let spoken = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: config.and_then(explicit_transcribe_language),
        raw_configured_journal_language: config.and_then(raw_identity_language),
        ..Default::default()
    });
    catalog_with_optional_journal_pilots(base, config).waits_until_offered(spoken.tag_str())
}

/// Canonicalize a spoken-language tag using explicit tag and alias rules only.
///
/// Rejects incompatible scripts and unrecognized tags as [`CanonicalizeOutcome::Unsupported`]
/// rather than falling back by primary language or silently coercing to English.
pub fn canonicalize_speech_language(raw: &str) -> CanonicalizeOutcome {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return CanonicalizeOutcome::Unsupported {
            raw: trimmed.to_owned(),
        };
    }
    let normalized = trimmed.replace('_', "-");
    let parts: Vec<&str> = normalized.split('-').collect();
    if parts.is_empty()
        || parts.iter().any(|part| {
            part.is_empty() || part.len() > 8 || !part.bytes().all(|b| b.is_ascii_alphanumeric())
        })
    {
        return CanonicalizeOutcome::Unsupported {
            raw: trimmed.to_owned(),
        };
    }
    let primary = parts[0].to_ascii_lowercase();
    if !(2..=3).contains(&primary.len()) || !primary.bytes().all(|b| b.is_ascii_alphabetic()) {
        return CanonicalizeOutcome::Unsupported {
            raw: trimmed.to_owned(),
        };
    }
    let mut index = 1;
    let script = if let Some(part) = parts.get(index)
        && part.len() == 4
        && part.bytes().all(|b| b.is_ascii_alphabetic())
    {
        index += 1;
        Some(part.to_ascii_lowercase())
    } else {
        None
    };
    let region = if let Some(part) = parts.get(index)
        && ((part.len() == 2 && part.bytes().all(|b| b.is_ascii_alphabetic()))
            || (part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit())))
    {
        index += 1;
        Some(part.to_ascii_uppercase())
    } else {
        None
    };
    // Reject trailing unknown private/extension subtags that look like invalid variants unless
    // standard 5..=8 char alphanumeric variants.
    if parts[index..].iter().any(|part| part.len() < 4) {
        return CanonicalizeOutcome::Unsupported {
            raw: trimmed.to_owned(),
        };
    }

    match primary.as_str() {
        "zh" => {
            // Traditional Chinese scripts/regions and Latinized Chinese stay strictly unsupported.
            if let Some(script_subtag) = script.as_deref() {
                if script_subtag != "hans" {
                    return CanonicalizeOutcome::Unsupported {
                        raw: trimmed.to_owned(),
                    };
                }
                if matches!(region.as_deref(), Some("TW" | "HK" | "MO")) {
                    return CanonicalizeOutcome::Unsupported {
                        raw: trimmed.to_owned(),
                    };
                }
                return CanonicalizeOutcome::Known {
                    canonical: "zh-Hans",
                    autonym: "中文（简体）",
                    is_baseline: false,
                };
            }
            match region.as_deref() {
                None | Some("CN" | "SG" | "MY") => CanonicalizeOutcome::Known {
                    canonical: "zh-Hans",
                    autonym: "中文（简体）",
                    is_baseline: false,
                },
                _ => CanonicalizeOutcome::Unsupported {
                    raw: trimmed.to_owned(),
                },
            }
        }
        "te" => match script.as_deref() {
            None | Some("telu") => CanonicalizeOutcome::Known {
                canonical: "te",
                autonym: "తెలుగు",
                is_baseline: false,
            },
            _ => CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            },
        },
        "hi" => match script.as_deref() {
            None | Some("deva") => CanonicalizeOutcome::Known {
                canonical: "hi",
                autonym: "हिन्दी",
                is_baseline: false,
            },
            _ => CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            },
        },
        "th" => match script.as_deref() {
            None | Some("thai") => CanonicalizeOutcome::Known {
                canonical: "th",
                autonym: "ไทย",
                is_baseline: false,
            },
            _ => CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            },
        },
        "id" if matches!(script.as_deref(), None | Some("latn")) => CanonicalizeOutcome::Known {
            canonical: "id",
            autonym: "Bahasa Indonesia",
            is_baseline: false,
        },
        "ko" if matches!(script.as_deref(), None | Some("kore" | "hang")) => {
            CanonicalizeOutcome::Known {
                canonical: "ko",
                autonym: "한국어",
                is_baseline: false,
            }
        }
        "ja" if matches!(script.as_deref(), None | Some("jpan")) => CanonicalizeOutcome::Known {
            canonical: "ja",
            autonym: "日本語",
            is_baseline: false,
        },
        "mr" => match script.as_deref() {
            None | Some("deva") => CanonicalizeOutcome::Known {
                canonical: "mr",
                autonym: "मराठी",
                is_baseline: false,
            },
            _ => CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            },
        },
        "my" => match script.as_deref() {
            None | Some("mymr") => CanonicalizeOutcome::Known {
                canonical: "my",
                autonym: "မြန်မာ",
                is_baseline: false,
            },
            _ => CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            },
        },
        other => {
            if let Some(entry) = BASELINE_LANGUAGES
                .iter()
                .find(|entry| entry.primary == other)
            {
                let script_ok = matches!(
                    (entry.script, script.as_deref()),
                    (_, None)
                        | (AllowedScript::Latin, Some("latn"))
                        | (AllowedScript::Cyrillic, Some("cyrl"))
                        | (AllowedScript::Greek, Some("grek"))
                );
                if script_ok {
                    return CanonicalizeOutcome::Known {
                        canonical: entry.canonical,
                        autonym: entry.autonym,
                        is_baseline: true,
                    };
                }
            }
            CanonicalizeOutcome::Unsupported {
                raw: trimmed.to_owned(),
            }
        }
    }
}

/// Resolve the effective spoken language in strict precedence order:
/// 1. Explicit per-source owner correction
/// 2. Existing bound per-source intent
/// 3. Explicit `transcribe.language` setting
/// 4. Raw `identity.language` setting (before UI locale negotiation)
/// 5. Unset default (`en-US`, [`SpeechLanguageOrigin::JournalFollow`])
pub fn resolve_speech_language(input: SpeechSelectionInput<'_>) -> ResolvedSpeechLanguage {
    let selected = if let Some(correction) = input
        .per_source_correction
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        (correction, SpeechLanguageOrigin::OwnerCorrection)
    } else if let Some((bound, origin)) = input
        .existing_bound_intent
        .map(|(tag, origin)| (tag.trim(), origin))
        .filter(|(tag, _)| !tag.is_empty())
    {
        (bound, origin)
    } else if let Some(explicit) = input
        .explicit_transcribe_language
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        (explicit, SpeechLanguageOrigin::ExplicitSetting)
    } else if let Some(journal_raw) = input
        .raw_configured_journal_language
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        (journal_raw, SpeechLanguageOrigin::JournalFollow)
    } else {
        return ResolvedSpeechLanguage::Known {
            tag: DEFAULT_SPOKEN_LANGUAGE,
            autonym: "English",
            is_baseline: true,
            origin: SpeechLanguageOrigin::JournalFollow,
        };
    };

    match canonicalize_speech_language(selected.0) {
        CanonicalizeOutcome::Known {
            canonical,
            autonym,
            is_baseline,
        } => ResolvedSpeechLanguage::Known {
            tag: canonical,
            autonym,
            is_baseline,
            origin: selected.1,
        },
        CanonicalizeOutcome::Unsupported { raw } => ResolvedSpeechLanguage::Unsupported {
            raw,
            origin: selected.1,
        },
    }
}

/// Native autonym for a canonical spoken-language tag.
pub fn speech_language_autonym(canonical_tag: &str) -> Option<&'static str> {
    match canonicalize_speech_language(canonical_tag) {
        CanonicalizeOutcome::Known { autonym, .. } => Some(autonym),
        CanonicalizeOutcome::Unsupported { .. } => None,
    }
}

impl Default for ReleaseCatalog {
    /// Compiled production release catalog: baseline European active, seven additional
    /// languages (`"zh-Hans"`, `"hi"`, `"th"`, `"te"`, `"my"`, `"id"`) admitted strictly as per-journal
    /// opt-in [`ReleaseOfferState::LocalPilot`] (`NotEnrolled` by default, empty
    /// `pilot_enrolled_tags`) on the five qualified desktop targets. Japanese (`"ja"`) and
    /// Marathi (`"mr"`) are [`ReleaseOfferState::Dark`].
    fn default() -> Self {
        let mut catalog = Self::with_telugu_local_pilot_for_targets(
            PilotAdmission::NotEnrolled,
            TELUGU_LOCAL_PILOT_QUALIFIED_TARGETS,
        );
        for (tag, targets) in [
            ("hi", HINDI_LOCAL_PILOT_QUALIFIED_TARGETS),
            ("zh-Hans", MANDARIN_LOCAL_PILOT_QUALIFIED_TARGETS),
            ("th", THAI_LOCAL_PILOT_QUALIFIED_TARGETS),
            ("my", BURMESE_LOCAL_PILOT_QUALIFIED_TARGETS),
            ("id", INDONESIAN_LOCAL_PILOT_QUALIFIED_TARGETS),
            ("ko", KOREAN_LOCAL_PILOT_QUALIFIED_TARGETS),
        ] {
            if let Some(offer) = catalog.offers.iter_mut().find(|offer| offer.tag == tag) {
                offer.release_state = ReleaseOfferState::LocalPilot;
                offer.qualified_local_targets = Some(targets);
            }
        }
        catalog
    }
}

impl ReleaseCatalog {
    /// Dark release catalog with all 25 baseline European languages active and all additional
    /// languages held dark with [`PilotAdmission::NotEnrolled`].
    pub fn dark() -> Self {
        let mut offers =
            Vec::with_capacity(BASELINE_LANGUAGES.len() + ADDITIONAL_LANGUAGE_TAGS.len());
        for entry in BASELINE_LANGUAGES {
            offers.push(LanguageOffer {
                tag: entry.canonical,
                autonym: entry.autonym,
                release_state: ReleaseOfferState::Baseline,
                family_id: None,
                profile_id: PARAKEET_V3_PROFILE_ID,
                model_bytes: Some(0),
                timing_precision: SpeechTimingPrecision::WordBounds,
                supports_desktop_local: true,
                qualified_local_targets: None,
            });
        }
        offers.extend([
            LanguageOffer {
                tag: "zh-Hans",
                autonym: "中文（简体）",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(X_ASR_ZH_EN_EXT2_FAMILY_ID),
                profile_id: X_ASR_ZH_EN_EXT2_ZH_HANS_PROFILE_ID,
                model_bytes: Some(X_ASR_ZH_EN_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "hi",
                autonym: "हिन्दी",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(INDIC_600M_EXT2_FAMILY_ID),
                profile_id: INDIC_600M_EXT2_HI_PROFILE_ID,
                model_bytes: Some(INDIC_600M_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "th",
                autonym: "ไทย",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(PATHUMMA_0_6B_EXT2_FAMILY_ID),
                profile_id: PATHUMMA_0_6B_EXT2_TH_PROFILE_ID,
                model_bytes: Some(PATHUMMA_0_6B_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "te",
                autonym: "తెలుగు",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(INDIC_600M_EXT2_FAMILY_ID),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID,
                model_bytes: Some(INDIC_600M_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "my",
                autonym: "မြန်မာ",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(NARA_SAR_EXT2_FAMILY_ID),
                profile_id: NARA_SAR_EXT2_MY_PROFILE_ID,
                model_bytes: Some(NARA_SAR_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "id",
                autonym: "Bahasa Indonesia",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(PERKUTUT_0_6B_EXT2_FAMILY_ID),
                profile_id: PERKUTUT_0_6B_EXT2_ID_PROFILE_ID,
                model_bytes: Some(PERKUTUT_0_6B_EXT2_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "ko",
                autonym: "한국어",
                release_state: ReleaseOfferState::Dark,
                family_id: Some(KO_NANO_EXT_FAMILY_ID),
                profile_id: KO_NANO_EXT_KO_PROFILE_ID,
                model_bytes: Some(KO_NANO_EXT_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::WordBounds,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "ja",
                autonym: "日本語",
                release_state: ReleaseOfferState::Dark,
                family_id: None,
                profile_id: "",
                model_bytes: None,
                timing_precision: SpeechTimingPrecision::Segment,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "mr",
                autonym: "मराठी",
                release_state: ReleaseOfferState::Dark,
                family_id: None,
                profile_id: "",
                model_bytes: None,
                timing_precision: SpeechTimingPrecision::Segment,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
        ]);
        Self {
            pilot_admission: PilotAdmission::NotEnrolled,
            pilot_enrolled_tags: BTreeSet::new(),
            offers,
        }
    }

    /// Construct a catalog with Telugu configured as [`ReleaseOfferState::LocalPilot`] under an
    /// explicit [`PilotAdmission`] gate across all desktop local targets (for deterministic tests).
    pub fn with_telugu_local_pilot(pilot_admission: PilotAdmission) -> Self {
        let mut catalog = Self::dark();
        catalog.pilot_admission = pilot_admission;
        if let Some(offer) = catalog.offers.iter_mut().find(|offer| offer.tag == "te") {
            offer.release_state = ReleaseOfferState::LocalPilot;
        }
        catalog
    }

    /// Construct a catalog with Telugu configured as [`ReleaseOfferState::LocalPilot`] restricted
    /// strictly to `qualified_targets`.
    pub fn with_telugu_local_pilot_for_targets(
        pilot_admission: PilotAdmission,
        qualified_targets: &'static [&'static str],
    ) -> Self {
        let mut catalog = Self::with_telugu_local_pilot(pilot_admission);
        if let Some(offer) = catalog.offers.iter_mut().find(|offer| offer.tag == "te") {
            offer.qualified_local_targets = Some(qualified_targets);
        }
        catalog
    }

    /// Override one language's release state (preserving all other entries).
    pub fn with_language_release_state(
        mut self,
        canonical_tag: &str,
        release_state: ReleaseOfferState,
    ) -> Self {
        if let Some(offer) = self
            .offers
            .iter_mut()
            .find(|offer| offer.tag == canonical_tag)
        {
            offer.release_state = release_state;
        }
        self
    }

    /// Give one cataloged language a speech pack, as registering one does (for deterministic
    /// tests of a language that has none yet).
    pub fn with_language_pack(
        mut self,
        canonical_tag: &str,
        family_id: &'static str,
        profile_id: &'static str,
    ) -> Self {
        if let Some(offer) = self
            .offers
            .iter_mut()
            .find(|offer| offer.tag == canonical_tag)
        {
            offer.family_id = Some(family_id);
            offer.profile_id = profile_id;
            if offer.timing_precision == SpeechTimingPrecision::Segment {
                offer.timing_precision = SpeechTimingPrecision::TokenStarts;
            }
        }
        self
    }

    /// Set pilot admission explicitly.
    pub fn with_pilot_admission(mut self, pilot_admission: PilotAdmission) -> Self {
        self.pilot_admission = pilot_admission;
        self
    }

    /// Enroll one canonical additional language tag in its compiled [`ReleaseOfferState::LocalPilot`]
    /// offer without enrolling unrelated pilot languages or changing any [`ReleaseOfferState::Dark`]
    /// language.
    pub fn with_pilot_enrolled_tag(mut self, tag: &str) -> Self {
        if let CanonicalizeOutcome::Known {
            canonical,
            is_baseline: false,
            ..
        } = canonicalize_speech_language(tag)
        {
            self.pilot_enrolled_tags.insert(canonical.to_owned());
        }
        self
    }

    /// Enroll an iterator of additional language tags in their compiled
    /// [`ReleaseOfferState::LocalPilot`] offers.
    pub fn with_pilot_enrolled_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for tag in tags {
            if let CanonicalizeOutcome::Known {
                canonical,
                is_baseline: false,
                ..
            } = canonicalize_speech_language(tag.as_ref())
            {
                self.pilot_enrolled_tags.insert(canonical.to_owned());
            }
        }
        self
    }

    /// Whether `canonical_tag` is pilot-enrolled (either globally or explicitly per-tag).
    pub fn is_pilot_enrolled_for(&self, canonical_tag: &str) -> bool {
        self.pilot_admission == PilotAdmission::Enrolled
            || self.pilot_enrolled_tags.contains(canonical_tag)
    }

    /// True if any additional language in this compiled catalog is `LocalPilot` or `Available`
    /// (regardless of whether a specific journal has enrolled yet). Used to skip config-pilot
    /// checks in O(1) on strictly dark builds.
    pub fn has_any_pilot_or_available_offer(&self) -> bool {
        self.offers.iter().any(|offer| {
            matches!(
                offer.release_state,
                ReleaseOfferState::LocalPilot | ReleaseOfferState::Available
            )
        })
    }

    /// All offers in deterministic catalog order.
    pub fn offers(&self) -> &[LanguageOffer] {
        &self.offers
    }

    /// Look up one compiled language offer by canonical tag.
    pub fn offer_for(&self, canonical_tag: &str) -> Option<&LanguageOffer> {
        self.offers.iter().find(|offer| offer.tag == canonical_tag)
    }

    /// Whether any additional language is offered and admitted in this catalog.
    pub fn has_any_additional_offer(&self) -> bool {
        self.offers.iter().any(|offer| match offer.release_state {
            ReleaseOfferState::Available => true,
            ReleaseOfferState::LocalPilot => self.is_pilot_enrolled_for(offer.tag),
            ReleaseOfferState::Baseline | ReleaseOfferState::Dark => false,
        })
    }

    /// All cataloged tags sharing `family_id`. When `exclude_tag` is `Some`, omits that tag;
    /// when `None`, includes all family members.
    pub fn family_shared_tags(
        &self,
        family_id: &str,
        exclude_tag: Option<&str>,
    ) -> Vec<&'static str> {
        self.offers
            .iter()
            .filter(|offer| offer.family_id == Some(family_id))
            .filter(|offer| exclude_tag != Some(offer.tag))
            .map(|offer| offer.tag)
            .collect()
    }

    /// Offered/admitted catalog tags sharing `family_id`, excluding `exclude_tag` when `Some`.
    /// Never advertises dark or unenrolled sibling languages (for example Hindi stays hidden
    /// during a Telugu-only pilot wave).
    pub fn family_shared_offered_tags(
        &self,
        family_id: &str,
        exclude_tag: Option<&str>,
    ) -> Vec<&'static str> {
        self.offers
            .iter()
            .filter(|offer| offer.family_id == Some(family_id))
            .filter(|offer| exclude_tag != Some(offer.tag))
            .filter(|offer| match offer.release_state {
                ReleaseOfferState::Available => true,
                ReleaseOfferState::LocalPilot => self.is_pilot_enrolled_for(offer.tag),
                ReleaseOfferState::Baseline | ReleaseOfferState::Dark => false,
            })
            .map(|offer| offer.tag)
            .collect()
    }

    /// Evaluate the four independent axes for one canonical tag.
    pub fn evaluate(
        &self,
        canonical_tag: &str,
        os: &str,
        arch: &str,
        active_lane: ActiveSpeechLane,
        hosted_admits_language: bool,
    ) -> Option<LanguageAvailability> {
        let offer = self.offer_for(canonical_tag)?;
        let target_eligible = if offer.supports_desktop_local {
            match offer.qualified_local_targets {
                Some(targets) => {
                    desktop_local_target_id(os, arch).is_some_and(|id| targets.contains(&id))
                }
                None => desktop_local_target_supported(os, arch),
            }
        } else {
            false
        };

        if offer.release_state == ReleaseOfferState::Baseline {
            let route_tier = match active_lane {
                ActiveSpeechLane::Local => {
                    if target_eligible {
                        RouteTier::Baseline
                    } else {
                        RouteTier::UnsupportedTarget
                    }
                }
                ActiveSpeechLane::Confidential => RouteTier::Baseline,
                ActiveSpeechLane::Disabled => RouteTier::UnsupportedLane,
            };
            return Some(LanguageAvailability {
                tag: offer.tag,
                autonym: offer.autonym,
                target_eligible,
                offer_state: OfferState::Baseline,
                route_tier,
                local_status: if target_eligible {
                    "baseline"
                } else {
                    "unsupported_target"
                },
                confidential_status: "baseline",
                timing_precision: offer.timing_precision,
                family_id: offer.family_id,
                profile_id: offer.profile_id,
                model_bytes: offer.model_bytes,
            });
        }

        let offer_state = match offer.release_state {
            ReleaseOfferState::Baseline => OfferState::Baseline,
            ReleaseOfferState::Dark => OfferState::NotOffered,
            ReleaseOfferState::LocalPilot => {
                if self.is_pilot_enrolled_for(offer.tag) {
                    OfferState::PilotEnrolled
                } else {
                    OfferState::PilotDark
                }
            }
            ReleaseOfferState::Available => OfferState::Ga,
        };

        let local_status = match offer_state {
            OfferState::NotOffered => "unsupported_release",
            OfferState::PilotDark => "pilot_dark",
            OfferState::PilotEnrolled => {
                if target_eligible {
                    "pilot_enrolled"
                } else {
                    "unsupported_target"
                }
            }
            OfferState::Ga => {
                if target_eligible {
                    "ga"
                } else {
                    "unsupported_target"
                }
            }
            OfferState::Baseline => "baseline",
        };

        let confidential_status = match offer_state {
            OfferState::NotOffered => "unsupported_release",
            OfferState::PilotDark => "pilot_dark",
            OfferState::PilotEnrolled | OfferState::Ga => {
                if hosted_admits_language {
                    "ga"
                } else {
                    "unsupported_image"
                }
            }
            OfferState::Baseline => "baseline",
        };

        let route_tier = match offer_state {
            OfferState::NotOffered => RouteTier::UnsupportedRelease,
            OfferState::PilotDark => RouteTier::PilotDark,
            OfferState::PilotEnrolled => match active_lane {
                ActiveSpeechLane::Local => {
                    if target_eligible {
                        RouteTier::LocalPilot
                    } else {
                        RouteTier::UnsupportedTarget
                    }
                }
                ActiveSpeechLane::Confidential => {
                    if hosted_admits_language {
                        RouteTier::Ga
                    } else {
                        RouteTier::UnsupportedLane
                    }
                }
                ActiveSpeechLane::Disabled => RouteTier::UnsupportedLane,
            },
            OfferState::Ga => match active_lane {
                ActiveSpeechLane::Local => {
                    if target_eligible {
                        RouteTier::Ga
                    } else {
                        RouteTier::UnsupportedTarget
                    }
                }
                ActiveSpeechLane::Confidential => {
                    if hosted_admits_language {
                        RouteTier::Ga
                    } else {
                        RouteTier::UnsupportedLane
                    }
                }
                ActiveSpeechLane::Disabled => RouteTier::UnsupportedLane,
            },
            OfferState::Baseline => RouteTier::Baseline,
        };

        Some(LanguageAvailability {
            tag: offer.tag,
            autonym: offer.autonym,
            target_eligible,
            offer_state,
            route_tier,
            local_status,
            confidential_status,
            timing_precision: offer.timing_precision,
            family_id: offer.family_id,
            profile_id: offer.profile_id,
            model_bytes: offer.model_bytes,
        })
    }

    /// Evaluate Home Today Note A from this single catalog (replacing static language lists).
    pub fn language_note_for(
        &self,
        tag: &str,
        os: &str,
        arch: &str,
        active_lane: ActiveSpeechLane,
        hosted_admits_language: bool,
    ) -> Option<LanguageNoteDecision> {
        let CanonicalizeOutcome::Known {
            canonical,
            is_baseline,
            ..
        } = canonicalize_speech_language(tag)
        else {
            return None;
        };
        if is_baseline {
            return None;
        }
        let avail = self.evaluate(canonical, os, arch, active_lane, hosted_admits_language)?;
        let kind = match avail.route_tier {
            RouteTier::Baseline | RouteTier::Ga => return None,
            RouteTier::LocalPilot => LanguageNoteKind::LocalPilot,
            RouteTier::UnsupportedLane
                if avail.offer_state == OfferState::PilotEnrolled
                    && avail.target_eligible
                    && active_lane == ActiveSpeechLane::Confidential =>
            {
                LanguageNoteKind::HostedUnavailableLocalPilot
            }
            RouteTier::PilotDark
            | RouteTier::UnsupportedLane
            | RouteTier::UnsupportedTarget
            | RouteTier::UnsupportedRelease => LanguageNoteKind::Unsupported,
        };
        Some(LanguageNoteDecision {
            tag: avail.tag,
            name: avail.autonym,
            kind,
            offer_state: avail.offer_state,
            active_lane,
            model_bytes: avail.model_bytes,
        })
    }

    /// Whether recordings in `canonical_tag` wait because its speech isn't offered to this journal
    /// yet: switched off, or a pilot the journal hasn't joined.
    pub fn waits_until_offered(&self, canonical_tag: &str) -> bool {
        WAITS_UNTIL_OFFERED_TAGS.contains(&canonical_tag)
            && self
                .offer_for(canonical_tag)
                .is_some_and(|offer| match offer.release_state {
                    ReleaseOfferState::Dark => true,
                    ReleaseOfferState::LocalPilot => !self.is_pilot_enrolled_for(offer.tag),
                    ReleaseOfferState::Baseline | ReleaseOfferState::Available => false,
                })
    }

    /// Whether a follow-mode resolution (`origin == JournalFollow`) should keep legacy pre-release
    /// baseline behavior because the additional language is still dark or unenrolled, or because
    /// the catalog doesn't list the language and offers no additional one.
    pub fn keeps_legacy_dark_follow_mode(&self, resolved: &ResolvedSpeechLanguage) -> bool {
        if resolved.origin() != SpeechLanguageOrigin::JournalFollow
            || self.waits_until_offered(resolved.tag_str())
        {
            return false;
        }
        match resolved {
            ResolvedSpeechLanguage::Known {
                tag,
                is_baseline: false,
                ..
            } => self.offer_for(tag).is_some_and(|offer| {
                matches!(
                    offer.release_state,
                    ReleaseOfferState::Dark | ReleaseOfferState::LocalPilot
                ) && !(offer.release_state == ReleaseOfferState::LocalPilot
                    && self.is_pilot_enrolled_for(offer.tag))
            }),
            // A language this catalog doesn't list, such as Traditional Chinese. Recordings that
            // still wait for another language say nothing about it.
            ResolvedSpeechLanguage::Unsupported { .. } => !self.has_any_additional_offer(),
            _ => false,
        }
    }

    /// Summary tags for Settings `availability_summary`.
    pub fn availability_summary(
        &self,
        os: &str,
        arch: &str,
        hosted_admits: impl Fn(&str) -> bool,
    ) -> AvailabilitySummary {
        let mut local_enabled_tags = Vec::new();
        let mut local_pilot_tags = Vec::new();
        let mut confidential_enabled_tags = Vec::new();
        let mut still_working_on_tags = Vec::new();
        for tag in ADDITIONAL_LANGUAGE_TAGS {
            if let Some(avail) =
                self.evaluate(tag, os, arch, ActiveSpeechLane::Local, hosted_admits(tag))
            {
                match avail.offer_state {
                    OfferState::Ga if avail.target_eligible => {
                        local_enabled_tags.push(tag);
                    }
                    OfferState::PilotEnrolled if avail.target_eligible => {
                        local_enabled_tags.push(tag);
                        local_pilot_tags.push(tag);
                    }
                    // Named only to the journals whose recordings are waiting for it.
                    _ if self.waits_until_offered(tag) => {}
                    _ => {
                        still_working_on_tags.push(tag);
                    }
                }
                if matches!(
                    avail.offer_state,
                    OfferState::Ga | OfferState::PilotEnrolled
                ) && hosted_admits(tag)
                {
                    confidential_enabled_tags.push(tag);
                }
            }
        }
        AvailabilitySummary {
            baseline_count: BASELINE_EUROPEAN_LANGUAGE_COUNT,
            local_enabled_tags,
            local_pilot_tags,
            confidential_enabled_tags,
            still_working_on_tags,
        }
    }
}

/// Summary lists derived from [`ReleaseCatalog`] for Settings projections.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AvailabilitySummary {
    pub baseline_count: usize,
    pub local_enabled_tags: Vec<&'static str>,
    pub local_pilot_tags: Vec<&'static str>,
    pub confidential_enabled_tags: Vec<&'static str>,
    pub still_working_on_tags: Vec<&'static str>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn map(value: Value) -> Map<String, Value> {
        value.as_object().expect("object").clone()
    }

    /// The additional languages the default catalog holds as pilots.
    const PILOT_TAGS: [&str; 7] = ["zh-Hans", "hi", "th", "te", "my", "id", "ko"];

    #[test]
    fn canonicalize_handles_aliases_case_whitespace_and_all_25_baseline_tags() {
        for (input, expected, baseline) in [
            ("en", "en-US", true),
            ("en-GB", "en-US", true),
            ("  en_us ", "en-US", true),
            ("es", "es-419", true),
            ("es-ES", "es-419", true),
            ("de-AT", "de", true),
            ("fr-CA", "fr", true),
            ("it-CH", "it", true),
            ("pl", "pl", true),
            ("nl-BE", "nl", true),
            ("pt-BR", "pt", true),
            ("ru-RU", "ru", true),
            ("uk-UA", "uk", true),
            ("el-GR", "el", true),
            ("bg", "bg", true),
            ("cs", "cs", true),
            ("da", "da", true),
            ("et", "et", true),
            ("fi", "fi", true),
            ("hr", "hr", true),
            ("hu", "hu", true),
            ("lt", "lt", true),
            ("lv", "lv", true),
            ("mt", "mt", true),
            ("ro", "ro", true),
            ("sk", "sk", true),
            ("sl", "sl", true),
            ("sv", "sv", true),
            ("te", "te", false),
            (" te_IN ", "te", false),
            ("te-Telu-IN", "te", false),
            ("hi", "hi", false),
            ("hi-IN", "hi", false),
            ("hi-Deva-IN", "hi", false),
            ("zh", "zh-Hans", false),
            ("zh-CN", "zh-Hans", false),
            ("zh-SG", "zh-Hans", false),
            ("zh-MY", "zh-Hans", false),
            ("ZH-hans-cn", "zh-Hans", false),
            ("th", "th", false),
            ("th-TH", "th", false),
            ("my", "my", false),
            ("my-MM", "my", false),
            ("id", "id", false),
            ("id-ID", "id", false),
            ("ID-Latn-ID", "id", false),
        ] {
            let outcome = canonicalize_speech_language(input);
            match outcome {
                CanonicalizeOutcome::Known {
                    canonical,
                    autonym,
                    is_baseline,
                } => {
                    assert_eq!(canonical, expected, "input={input}");
                    assert_eq!(is_baseline, baseline, "input={input}");
                    assert!(!autonym.is_empty(), "input={input}");
                }
                other => panic!("expected Known for {input:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn canonicalize_never_falls_back_for_unsupported_scripts_or_tags() {
        for unsupported in [
            "",
            "   ",
            "zh-Hant",
            "zh-Hant-TW",
            "zh-TW",
            "zh-HK",
            "zh-MO",
            "zh-Latn",
            "zh-Hans-TW",
            "hi-Latn",
            "te-Latn",
            "th-Latn",
            "my-Latn",
            "id-Cyrl",
            "es-Cyrl-MX",
            "ru-Latn",
            "ja-Latn",
            "ko-Latn",
            "xx-unknown",
            "follow",
        ] {
            let outcome = canonicalize_speech_language(unsupported);
            assert!(
                matches!(outcome, CanonicalizeOutcome::Unsupported { .. }),
                "input {unsupported:?} must stay Unsupported, got {outcome:?}"
            );
        }
    }

    #[test]
    fn raw_identity_language_preserves_tags_even_when_ui_catalog_packages_only_english() {
        for raw in ["my", "te", "pl", "zh-Hant"] {
            let cfg = map(json!({ "identity": { "language": raw } }));
            // UI locale negotiation against an English-only packaged set returns None.
            assert_eq!(
                crate::configured_language_from_config_for(&cfg, &["en-US"]),
                None,
                "control check: UI negotiator discards {raw} on English-only builds"
            );
            // Spoken-language reader inspects raw identity.language directly.
            assert_eq!(raw_identity_language(&cfg), Some(raw));
            let resolved = resolve_speech_language(SpeechSelectionInput {
                raw_configured_journal_language: raw_identity_language(&cfg),
                ..Default::default()
            });
            assert_eq!(resolved.origin(), SpeechLanguageOrigin::JournalFollow);
            if raw == "zh-Hant" {
                assert_eq!(
                    resolved,
                    ResolvedSpeechLanguage::Unsupported {
                        raw: "zh-Hant".to_owned(),
                        origin: SpeechLanguageOrigin::JournalFollow,
                    }
                );
            } else {
                assert_eq!(resolved.tag_str(), raw);
            }
        }
    }

    #[test]
    fn precedence_order_and_unsupported_tag_preservation() {
        // 1. Per-source correction wins over everything else.
        let r = resolve_speech_language(SpeechSelectionInput {
            per_source_correction: Some("hi-IN"),
            existing_bound_intent: Some(("te", SpeechLanguageOrigin::ExplicitSetting)),
            explicit_transcribe_language: Some("de"),
            raw_configured_journal_language: Some("fr"),
        });
        assert_eq!(r.tag_str(), "hi");
        assert_eq!(r.origin(), SpeechLanguageOrigin::OwnerCorrection);

        // 2. Existing bound intent wins over later journal default changes.
        let r = resolve_speech_language(SpeechSelectionInput {
            existing_bound_intent: Some(("te", SpeechLanguageOrigin::JournalFollow)),
            explicit_transcribe_language: Some("en-US"),
            raw_configured_journal_language: Some("de"),
            ..Default::default()
        });
        assert_eq!(r.tag_str(), "te");
        assert_eq!(r.origin(), SpeechLanguageOrigin::JournalFollow);

        // 3. Explicit transcribe.language wins over raw identity.language and preserves unsupported tags.
        let r = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: Some("zh-Hant"),
            raw_configured_journal_language: Some("en-US"),
            ..Default::default()
        });
        assert_eq!(
            r,
            ResolvedSpeechLanguage::Unsupported {
                raw: "zh-Hant".to_owned(),
                origin: SpeechLanguageOrigin::ExplicitSetting,
            }
        );

        // 4. Raw identity.language beats default fallback.
        let r = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: Some("my"),
            ..Default::default()
        });
        assert_eq!(r.tag_str(), "my");
        assert_eq!(r.origin(), SpeechLanguageOrigin::JournalFollow);

        // 5. Unset defaults to en-US JournalFollow.
        let r = resolve_speech_language(SpeechSelectionInput::default());
        assert_eq!(r.tag_str(), "en-US");
        assert!(r.is_baseline());
        assert_eq!(r.origin(), SpeechLanguageOrigin::JournalFollow);
    }

    #[test]
    fn dark_catalog_and_pilot_admission_gate_separately_from_target_and_lane() {
        let dark = ReleaseCatalog::dark();
        assert!(!dark.has_any_additional_offer());
        let te_dark = dark
            .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("te cataloged");
        assert!(te_dark.target_eligible);
        assert_eq!(te_dark.offer_state, OfferState::NotOffered);
        assert_eq!(te_dark.route_tier, RouteTier::UnsupportedRelease);
        assert!(!te_dark.is_selectable());

        // Production default keeps unenrolled journals dark while admitting all seven local pilots
        // (zh-Hans, hi, th, te, my, id, ko) strictly per-journal across all five qualified desktop targets
        // and denying mobile / non-qualified hosts and hosted Confidential Processing.
        let prod_default = ReleaseCatalog::default();
        assert!(!prod_default.has_any_additional_offer());
        for pilot_tag in PILOT_TAGS {
            for (os, arch, expect_eligible) in [
                ("linux", "x86_64", true),
                ("linux", "aarch64", true),
                ("macos", "aarch64", true),
                ("windows", "x86_64", true),
                ("windows", "aarch64", true),
                ("macos", "x86_64", false),
                ("android", "aarch64", false),
                ("ios", "aarch64", false),
            ] {
                let unenrolled = prod_default
                    .evaluate(pilot_tag, os, arch, ActiveSpeechLane::Local, false)
                    .unwrap();
                assert_eq!(unenrolled.offer_state, OfferState::PilotDark);
                assert_eq!(unenrolled.route_tier, RouteTier::PilotDark);
                assert_eq!(
                    unenrolled.target_eligible, expect_eligible,
                    "{pilot_tag} {os}/{arch}"
                );
                assert!(!unenrolled.is_selectable());

                let enrolled = prod_default.clone().with_pilot_enrolled_tag(pilot_tag);
                let eval = enrolled
                    .evaluate(pilot_tag, os, arch, ActiveSpeechLane::Local, false)
                    .unwrap();
                assert_eq!(eval.offer_state, OfferState::PilotEnrolled);
                assert_eq!(
                    eval.target_eligible, expect_eligible,
                    "{pilot_tag} {os}/{arch}"
                );
                if expect_eligible {
                    assert_eq!(
                        eval.route_tier,
                        RouteTier::LocalPilot,
                        "{pilot_tag} {os}/{arch}"
                    );
                    assert!(eval.is_selectable(), "{pilot_tag} {os}/{arch}");
                } else {
                    assert_eq!(
                        eval.route_tier,
                        RouteTier::UnsupportedTarget,
                        "{pilot_tag} {os}/{arch}"
                    );
                    assert!(!eval.is_selectable(), "{pilot_tag} {os}/{arch}");
                }
                // Single-language enrollment keeps every other pilot strictly PilotDark.
                for other_tag in PILOT_TAGS.into_iter().filter(|&t| t != pilot_tag) {
                    let other = enrolled
                        .evaluate(other_tag, os, arch, ActiveSpeechLane::Local, false)
                        .unwrap();
                    assert_eq!(
                        other.offer_state,
                        OfferState::PilotDark,
                        "enrolling {pilot_tag} must not expose {other_tag}"
                    );
                    assert!(!other.is_selectable());
                }
                if matches!(pilot_tag, "te" | "hi") {
                    assert!(
                        enrolled
                            .family_shared_offered_tags(INDIC_600M_EXT2_FAMILY_ID, Some(pilot_tag))
                            .is_empty()
                    );
                }
                // Hosted confidential lane stays off for all local pilots.
                let conf = enrolled
                    .evaluate(pilot_tag, os, arch, ActiveSpeechLane::Confidential, false)
                    .unwrap();
                assert_eq!(conf.route_tier, RouteTier::UnsupportedLane);
                assert_eq!(conf.confidential_status, "unsupported_image");
                assert!(!conf.is_selectable());
            }
        }
        // Dual enrollment advertises both Indic siblings on all qualified targets.
        let dual_enrolled = prod_default.clone().with_pilot_enrolled_tags(["te", "hi"]);
        assert_eq!(
            dual_enrolled.family_shared_offered_tags(INDIC_600M_EXT2_FAMILY_ID, Some("te")),
            vec!["hi"]
        );
        assert_eq!(
            dual_enrolled.family_shared_offered_tags(INDIC_600M_EXT2_FAMILY_ID, Some("hi")),
            vec!["te"]
        );
        // Enrolling all seven pilots clears still_working_on_tags on qualified desktop targets
        // while keeping confidential_enabled_tags empty.
        let all_pilots = prod_default
            .clone()
            .with_pilot_enrolled_tags(ADDITIONAL_LANGUAGE_TAGS);
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let summary = all_pilots.availability_summary(os, arch, |_| false);
            assert!(
                summary.still_working_on_tags.is_empty(),
                "{os}/{arch} all pilots must clear still_working_on_tags"
            );
            assert_eq!(
                summary.local_pilot_tags,
                vec!["zh-Hans", "hi", "th", "te", "my", "id", "ko"],
                "{os}/{arch}"
            );
            assert!(summary.confidential_enabled_tags.is_empty(), "{os}/{arch}");
        }
        // Baseline European stays eligible on all desktop hosts regardless of pilot enrollment.
        for (os, arch) in [("macos", "aarch64"), ("linux", "aarch64")] {
            let en = prod_default
                .evaluate("en-US", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert!(en.target_eligible, "{os}/{arch}");
            assert_eq!(en.route_tier, RouteTier::Baseline, "{os}/{arch}");
        }
        // Dark catalog keeps all additional languages strictly NotOffered even if named in pilots.
        for dark_tag in ADDITIONAL_LANGUAGE_TAGS {
            let attempted = ReleaseCatalog::dark().with_pilot_enrolled_tag(dark_tag);
            assert!(!attempted.has_any_additional_offer(), "{dark_tag}");
            let eval = attempted
                .evaluate(dark_tag, "linux", "x86_64", ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(eval.offer_state, OfferState::NotOffered, "{dark_tag}");
            assert_eq!(eval.route_tier, RouteTier::UnsupportedRelease, "{dark_tag}");
        }

        // Qualifying binary with LocalPilot but NotEnrolled must stay PilotDark.
        let pilot_unenrolled = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::NotEnrolled);
        assert!(!pilot_unenrolled.has_any_additional_offer());
        let te_unenrolled = pilot_unenrolled
            .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert!(te_unenrolled.target_eligible);
        assert_eq!(te_unenrolled.offer_state, OfferState::PilotDark);
        assert_eq!(te_unenrolled.route_tier, RouteTier::PilotDark);
        assert!(!te_unenrolled.is_selectable());

        // Enrolled pilot enables local on qualified target, holds confidential lane, holds unsupported arch.
        let pilot_enrolled = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled);
        assert!(pilot_enrolled.has_any_additional_offer());
        let te_local = pilot_enrolled
            .evaluate("te", "macos", "aarch64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(te_local.offer_state, OfferState::PilotEnrolled);
        assert_eq!(te_local.route_tier, RouteTier::LocalPilot);
        assert!(te_local.is_selectable());

        let te_conf = pilot_enrolled
            .evaluate(
                "te",
                "macos",
                "aarch64",
                ActiveSpeechLane::Confidential,
                false,
            )
            .unwrap();
        assert_eq!(te_conf.route_tier, RouteTier::UnsupportedLane);
        assert_eq!(te_conf.confidential_status, "unsupported_image");
        assert!(!te_conf.is_selectable());

        let te_bad_arch = pilot_enrolled
            .evaluate("te", "macos", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert!(!te_bad_arch.target_eligible);
        assert_eq!(te_bad_arch.route_tier, RouteTier::UnsupportedTarget);
        assert!(!te_bad_arch.is_selectable());

        // Family sharing includes self for family view, excludes self for option view.
        assert_eq!(
            pilot_enrolled.family_shared_tags(INDIC_600M_EXT2_FAMILY_ID, None),
            vec!["hi", "te"]
        );
        assert_eq!(
            pilot_enrolled.family_shared_tags(INDIC_600M_EXT2_FAMILY_ID, Some("te")),
            vec!["hi"]
        );
    }

    #[test]
    fn dark_follow_mode_preserves_legacy_behavior_while_explicit_or_bound_stays_honored() {
        let dark = ReleaseCatalog::default();
        let follow_te = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: Some("te"),
            ..Default::default()
        });
        assert!(dark.keeps_legacy_dark_follow_mode(&follow_te));

        let explicit_te = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: Some("te"),
            ..Default::default()
        });
        assert!(!dark.keeps_legacy_dark_follow_mode(&explicit_te));

        let enrolled = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled);
        assert!(!enrolled.keeps_legacy_dark_follow_mode(&follow_te));

        // A language the catalog doesn't list is the same until an additional one is offered.
        for (input, keeps) in [
            (
                SpeechSelectionInput {
                    raw_configured_journal_language: Some("zh-Hant"),
                    ..Default::default()
                },
                true,
            ),
            (
                SpeechSelectionInput {
                    explicit_transcribe_language: Some("zh-Hant"),
                    ..Default::default()
                },
                false,
            ),
        ] {
            let resolved = resolve_speech_language(input);
            assert_eq!(dark.keeps_legacy_dark_follow_mode(&resolved), keeps);
            assert!(!enrolled.keeps_legacy_dark_follow_mode(&resolved));
        }
    }

    #[test]
    fn only_korean_japanese_and_marathi_wait_and_only_until_they_are_offered() {
        for (tag, forms) in [
            ("ko", ["ko", "ko-KR", "ko-Kore-KR", "ko-Hang"]),
            ("ja", ["ja", "ja-JP", "ja-Jpan-JP", "ja-Jpan"]),
            ("mr", ["mr", "mr-IN", "mr-Deva-IN", "mr-Deva"]),
        ] {
            let registered = ReleaseCatalog::dark().with_language_pack(tag, "family", "profile");
            let pilot = registered
                .clone()
                .with_language_release_state(tag, ReleaseOfferState::LocalPilot);
            let other = |state| {
                pilot
                    .clone()
                    .with_language_pack("th", "other", "other-profile")
                    .with_language_release_state("th", state)
            };
            for (name, catalog, waits) in [
                ("default", ReleaseCatalog::default(), true),
                ("pack switched off", registered.clone(), true),
                ("pilot not joined", pilot.clone(), true),
                (
                    "another pilot joined",
                    other(ReleaseOfferState::LocalPilot).with_pilot_enrolled_tag("th"),
                    true,
                ),
                (
                    "another language on for everyone",
                    other(ReleaseOfferState::Available),
                    true,
                ),
                (
                    "pilot joined",
                    pilot.clone().with_pilot_enrolled_tag(tag),
                    false,
                ),
                (
                    "on for everyone",
                    registered
                        .clone()
                        .with_language_release_state(tag, ReleaseOfferState::Available),
                    false,
                ),
            ] {
                assert_eq!(catalog.waits_until_offered(tag), waits, "{tag}: {name}");
                if name.starts_with("another") {
                    assert!(catalog.has_any_additional_offer(), "{tag}: {name}");
                }
                for raw in forms {
                    let follow = resolve_speech_language(SpeechSelectionInput {
                        raw_configured_journal_language: Some(raw),
                        ..Default::default()
                    });
                    assert_eq!(follow.tag_str(), tag, "{name}: {raw}");
                    assert!(
                        !catalog.keeps_legacy_dark_follow_mode(&follow),
                        "{tag}: {name}"
                    );
                }
                // Only a journal whose own recordings wait is told about the language.
                let summary = catalog.availability_summary("linux", "x86_64", |_| false);
                assert!(
                    !summary.still_working_on_tags.contains(&tag),
                    "{tag}: {name}"
                );
                assert_eq!(
                    summary.local_enabled_tags.contains(&tag),
                    !waits,
                    "{tag}: {name}"
                );
            }
        }
        let pilot = ReleaseCatalog::default();
        for tag in PILOT_TAGS
            .into_iter()
            .filter(|&tag| tag != "ko")
            .chain(["en-US", "de", "zh-Hant"])
        {
            assert!(!pilot.waits_until_offered(tag), "{tag}");
        }
        let follow_id = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: Some("id"),
            ..Default::default()
        });
        assert!(pilot.keeps_legacy_dark_follow_mode(&follow_id));
    }

    #[test]
    fn language_note_uses_compiled_catalog_for_dark_local_pilot_and_hosted_unavailable() {
        let dark = ReleaseCatalog::default();
        for tag in ADDITIONAL_LANGUAGE_TAGS {
            let note = dark
                .language_note_for(tag, "linux", "x86_64", ActiveSpeechLane::Local, false)
                .expect("untranscribed while dark");
            assert_eq!(note.tag, tag);
            assert_eq!(note.kind, LanguageNoteKind::Unsupported);
        }
        assert!(
            dark.language_note_for("en-US", "linux", "x86_64", ActiveSpeechLane::Local, false)
                .is_none()
        );

        let enrolled = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled);
        let local_note = enrolled
            .language_note_for("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("local pilot note");
        assert_eq!(local_note.kind, LanguageNoteKind::LocalPilot);

        let conf_note = enrolled
            .language_note_for(
                "te",
                "linux",
                "x86_64",
                ActiveSpeechLane::Confidential,
                false,
            )
            .expect("hosted unavailable local pilot note");
        assert_eq!(
            conf_note.kind,
            LanguageNoteKind::HostedUnavailableLocalPilot
        );
    }

    #[test]
    fn portable_speech_pack_policy_absence_canonicalization_and_sibling_preservation() {
        // Absent section reads as legacy default (auto_download: true, empty suppressions).
        let empty = Map::new();
        let policy = read_journal_speech_pack_policy(&empty);
        assert!(policy.is_default());
        assert!(policy.auto_download);
        assert!(policy.suppressed_languages.is_empty());

        // Canonicalizes aliases, ignores baseline tags, preserves unrecognized future tags.
        let cfg = map(json!({
            "transcribe": {
                "backend": "parakeet",
                "language": "te",
                "speech_packs": {
                    "auto_download": false,
                    "suppressed_languages": [" te_IN ", "en-US", "hi-IN", "ar-EG", "te"],
                    "future_field": 7
                }
            }
        }));
        let mut loaded = read_journal_speech_pack_policy(&cfg);
        assert!(!loaded.auto_download);
        assert!(loaded.is_suppressed("te"));
        assert!(loaded.is_suppressed("te-IN"));
        assert!(loaded.is_suppressed("hi"));
        assert!(loaded.is_suppressed("ar-EG"));
        assert!(!loaded.is_suppressed("en-US"));
        assert_eq!(
            loaded.suppressed_list(),
            vec!["ar-EG".to_owned(), "hi".to_owned(), "te".to_owned()]
        );

        // Applying keeps sibling transcribe keys and unknown future speech_packs keys.
        let mut transcribe = cfg["transcribe"].as_object().unwrap().clone();
        assert!(loaded.clear_suppression("te"));
        assert!(!loaded.is_suppressed("te"));
        assert!(loaded.is_suppressed("hi"));
        assert!(apply_journal_speech_pack_policy(&mut transcribe, &loaded));
        assert_eq!(transcribe["backend"], "parakeet");
        assert_eq!(transcribe["language"], "te");
        assert_eq!(transcribe["speech_packs"]["future_field"], 7);
        assert_eq!(transcribe["speech_packs"]["auto_download"], false);
        assert_eq!(
            transcribe["speech_packs"]["suppressed_languages"],
            json!(["ar-EG", "hi"])
        );

        // Resetting back to default without unknown siblings removes speech_packs cleanly.
        let mut plain_transcribe = map(json!({
            "backend": "parakeet",
            "owner_voice_only": true,
            "speech_packs": {
                "auto_download": false,
                "suppressed_languages": ["te"]
            }
        }));
        assert!(apply_journal_speech_pack_policy(
            &mut plain_transcribe,
            &JournalSpeechPackPolicy::default()
        ));
        assert!(!plain_transcribe.contains_key(TRANSCRIBE_SPEECH_PACKS_KEY));
        assert_eq!(plain_transcribe["backend"], "parakeet");
        assert_eq!(plain_transcribe["owner_voice_only"], true);
    }

    #[test]
    fn picker_b_baseline_autonyms_and_offered_family_sharing_stay_exact() {
        let expected = [
            ("en-US", "English"),
            ("de", "Deutsch"),
            ("es-419", "español (Latinoamérica)"),
            ("fr", "français"),
            ("it", "italiano"),
            ("pt", "Português"),
        ];
        assert_eq!(PICKER_B_BASELINE_TAGS.len(), expected.len());
        for (tag, autonym) in expected {
            assert!(PICKER_B_BASELINE_TAGS.contains(&tag));
            assert_eq!(speech_language_autonym(tag), Some(autonym));
        }
        assert_eq!(speech_language_autonym("zh-Hans"), Some("中文（简体）"));

        // Telugu-only enrolled pilot must not advertise dark Hindi in shared_with_offered_tags.
        let te_only = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled);
        assert!(
            te_only
                .family_shared_offered_tags(INDIC_600M_EXT2_FAMILY_ID, Some("te"))
                .is_empty()
        );
        // Once Hindi is also offered, both appear as offered siblings.
        let hi_and_te = te_only.with_language_release_state("hi", ReleaseOfferState::Available);
        assert_eq!(
            hi_and_te.family_shared_offered_tags(INDIC_600M_EXT2_FAMILY_ID, Some("te")),
            vec!["hi"]
        );
    }

    #[test]
    fn per_tag_journal_pilots_enroll_only_listed_pilot_tags_and_never_override_dark() {
        // Catalog with two compiled LocalPilot languages ("te" and "my") and dark "hi", default NotEnrolled.
        let base = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::NotEnrolled)
            .with_language_release_state("my", ReleaseOfferState::LocalPilot);

        // Absent transcribe.pilots leaves both "te" and "my" strictly pilot_dark, even when identity.language == "te".
        let empty_cfg = map(json!({"identity": {"language": "te"}}));
        let unchanged = catalog_with_journal_pilots(&base, &empty_cfg);
        assert!(!unchanged.has_any_additional_offer());
        assert_eq!(
            unchanged
                .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
                .unwrap()
                .offer_state,
            OfferState::PilotDark
        );

        // Journal with English interface and transcribe.pilots: ["te", "hi", "en-US", "bogus"]
        // enrolls ONLY "te" (LocalPilot), keeps "my" strictly pilot_dark, and keeps dark "hi" not_offered.
        let cfg = map(json!({
            "identity": {"language": "en-US"},
            "transcribe": {"pilots": ["te-IN", "hi", "en-US", "bogus", 42, null]}
        }));
        let enrolled = catalog_with_journal_pilots(&base, &cfg);
        assert!(enrolled.has_any_additional_offer());
        let te_local = enrolled
            .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(te_local.offer_state, OfferState::PilotEnrolled);
        assert!(te_local.is_selectable());

        let te_unsupported_target = enrolled
            .evaluate("te", "ios", "aarch64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(
            te_unsupported_target.route_tier,
            RouteTier::UnsupportedTarget
        );
        assert!(!te_unsupported_target.is_selectable());

        let te_confidential = enrolled
            .evaluate(
                "te",
                "linux",
                "x86_64",
                ActiveSpeechLane::Confidential,
                false,
            )
            .unwrap();
        assert_eq!(te_confidential.route_tier, RouteTier::UnsupportedLane);
        assert!(!te_confidential.is_selectable());

        let my_local = enrolled
            .evaluate("my", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(my_local.offer_state, OfferState::PilotDark);
        assert!(!my_local.is_selectable());

        let hi_local = enrolled
            .evaluate("hi", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(hi_local.offer_state, OfferState::NotOffered);
        assert!(!hi_local.is_selectable());

        // Strictly dark base catalog never enrolls anything regardless of transcribe.pilots.
        let still_dark = catalog_with_journal_pilots(&ReleaseCatalog::dark(), &cfg);
        assert!(!still_dark.has_any_additional_offer());

        // Production default enrolls any promoted local pilot independently or together from
        // transcribe.pilots on all five qualified desktop hosts while keeping unenrolled tags
        // PilotDark and mobile unsupported.
        let prod_with_cfg = catalog_with_journal_pilots(&ReleaseCatalog::default(), &cfg);
        assert!(prod_with_cfg.has_any_additional_offer());
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            for tag in ["te", "hi"] {
                assert_eq!(
                    prod_with_cfg
                        .evaluate(tag, os, arch, ActiveSpeechLane::Local, false)
                        .unwrap()
                        .route_tier,
                    RouteTier::LocalPilot,
                    "{tag} {os}/{arch}"
                );
            }
            for unenrolled_tag in ["zh-Hans", "th", "my", "id"] {
                assert_eq!(
                    prod_with_cfg
                        .evaluate(unenrolled_tag, os, arch, ActiveSpeechLane::Local, false)
                        .unwrap()
                        .offer_state,
                    OfferState::PilotDark,
                    "{unenrolled_tag} {os}/{arch}"
                );
            }
        }
        for tag in ["te", "hi"] {
            assert_eq!(
                prod_with_cfg
                    .evaluate(tag, "ios", "aarch64", ActiveSpeechLane::Local, false)
                    .unwrap()
                    .route_tier,
                RouteTier::UnsupportedTarget,
                "{tag} ios"
            );
        }
        let prod_multi_cfg = map(json!({
            "identity": {"language": "en-US"},
            "transcribe": {"pilots": ["hi-IN", "th", "zh-Hans", "my", "id-ID"]}
        }));
        let prod_multi = catalog_with_journal_pilots(&ReleaseCatalog::default(), &prod_multi_cfg);
        for enrolled_tag in ["hi", "th", "zh-Hans", "my", "id"] {
            assert_eq!(
                prod_multi
                    .evaluate(
                        enrolled_tag,
                        "linux",
                        "x86_64",
                        ActiveSpeechLane::Local,
                        false
                    )
                    .unwrap()
                    .route_tier,
                RouteTier::LocalPilot,
                "{enrolled_tag}"
            );
        }
        assert_eq!(
            prod_multi
                .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
                .unwrap()
                .offer_state,
            OfferState::PilotDark
        );

        // Malformed non-array transcribe.pilots degrades cleanly without panicking.
        let malformed = map(json!({"transcribe": {"pilots": "te"}}));
        assert!(read_journal_speech_pilots(&malformed).is_empty());
    }

    #[test]
    fn indonesian_opt_out_saved_before_the_pilot_still_applies() {
        let mut cfg =
            map(json!({"transcribe": {"speech_packs": {"suppressed_languages": ["id-ID"]}}}));
        let mut policy = read_journal_speech_pack_policy(&cfg);
        assert!(policy.is_suppressed("id-ID"));
        assert!(policy.is_suppressed("id"));
        policy.auto_download = false;
        apply_journal_speech_pack_policy(cfg["transcribe"].as_object_mut().unwrap(), &policy);
        assert_eq!(
            cfg["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["id"])
        );
    }

    #[test]
    fn indonesian_pilot_needs_this_journal_enrolled_and_withdraws_like_its_siblings() {
        let cfg =
            map(json!({"identity": {"language": "id-ID"}, "transcribe": {"pilots": ["id", "th"]}}));
        let resolution = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: Some("id-ID"),
            ..Default::default()
        });
        assert_eq!(resolution.tag_str(), "id");

        let unenrolled = ReleaseCatalog::default();
        assert!(!unenrolled.is_pilot_enrolled_for("id"));
        assert!(unenrolled.keeps_legacy_dark_follow_mode(&resolution));

        let enrolled = catalog_with_journal_pilots(&unenrolled, &cfg);
        assert!(!enrolled.keeps_legacy_dark_follow_mode(&resolution));
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            assert!(
                enrolled
                    .evaluate("id", os, arch, ActiveSpeechLane::Local, false)
                    .unwrap()
                    .is_selectable(),
                "{os}/{arch}"
            );
        }

        let withdrawn = catalog_with_journal_pilots(
            &ReleaseCatalog::default().with_language_release_state("id", ReleaseOfferState::Dark),
            &cfg,
        );
        let availability = withdrawn
            .evaluate("id", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(availability.offer_state, OfferState::NotOffered);
        assert!(!availability.is_selectable());
        assert!(withdrawn.keeps_legacy_dark_follow_mode(&resolution));
    }

    #[test]
    fn thai_local_pilot_promotion_stays_dark_by_default_and_isolates_enrollment() {
        let dark = ReleaseCatalog::dark();
        let offer = dark.offer_for("th").expect("th cataloged");
        assert_eq!(offer.release_state, ReleaseOfferState::Dark);
        assert_eq!(offer.family_id, Some(PATHUMMA_0_6B_EXT2_FAMILY_ID));
        assert_eq!(offer.profile_id, PATHUMMA_0_6B_EXT2_TH_PROFILE_ID);
        assert_eq!(offer.model_bytes, Some(PATHUMMA_0_6B_EXT2_MODEL_BYTES));
        assert_eq!(offer.timing_precision, SpeechTimingPrecision::TokenStarts);
        assert!(offer.supports_desktop_local);

        // Dark catalog refuses Thai even when listed in transcribe.pilots.
        let cfg = map(json!({"transcribe": {"pilots": ["th"]}}));
        let dark_with_th_pilot = catalog_with_journal_pilots(&dark, &cfg);
        assert!(!dark_with_th_pilot.has_any_additional_offer());
        let dark_eval = dark_with_th_pilot
            .evaluate("th", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(dark_eval.offer_state, OfferState::NotOffered);
        assert_eq!(dark_eval.route_tier, RouteTier::UnsupportedRelease);

        // Unenrolled production default keeps Thai strictly PilotDark.
        let prod_unenrolled = ReleaseCatalog::default();
        assert!(!prod_unenrolled.has_any_additional_offer());
        let unenrolled_eval = prod_unenrolled
            .evaluate("th", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(unenrolled_eval.offer_state, OfferState::PilotDark);
        assert_eq!(unenrolled_eval.route_tier, RouteTier::PilotDark);
        assert!(!unenrolled_eval.is_selectable());

        // Enrolled production catalog admits Thai across all 5 desktop targets, denies mobile/x64 macOS/hosted.
        let prod_with_th_pilot = catalog_with_journal_pilots(&prod_unenrolled, &cfg);
        assert!(prod_with_th_pilot.has_any_additional_offer());
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let eval = prod_with_th_pilot
                .evaluate("th", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert!(eval.target_eligible, "{os}/{arch}");
            assert_eq!(eval.offer_state, OfferState::PilotEnrolled, "{os}/{arch}");
            assert_eq!(eval.route_tier, RouteTier::LocalPilot, "{os}/{arch}");
            assert!(eval.is_selectable(), "{os}/{arch}");
            assert!(eval.is_optional_local_eligible(), "{os}/{arch}");

            let conf = prod_with_th_pilot
                .evaluate("th", os, arch, ActiveSpeechLane::Confidential, false)
                .unwrap();
            assert_eq!(conf.route_tier, RouteTier::UnsupportedLane, "{os}/{arch}");
            assert_eq!(conf.confidential_status, "unsupported_image");
        }
        for (os, arch) in [
            ("macos", "x86_64"),
            ("ios", "aarch64"),
            ("android", "aarch64"),
        ] {
            let denied = prod_with_th_pilot
                .evaluate("th", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(denied.route_tier, RouteTier::UnsupportedTarget);
            assert!(!denied.is_selectable());
        }
    }

    #[test]
    fn mandarin_local_pilot_promotion_stays_dark_by_default_and_isolates_enrollment() {
        let dark = ReleaseCatalog::dark();
        let offer = dark.offer_for("zh-Hans").expect("zh-Hans cataloged");
        assert_eq!(offer.release_state, ReleaseOfferState::Dark);
        assert_eq!(offer.family_id, Some(X_ASR_ZH_EN_EXT2_FAMILY_ID));
        assert_eq!(offer.profile_id, X_ASR_ZH_EN_EXT2_ZH_HANS_PROFILE_ID);
        assert_eq!(offer.model_bytes, Some(X_ASR_ZH_EN_EXT2_MODEL_BYTES));
        assert_eq!(offer.timing_precision, SpeechTimingPrecision::TokenStarts);
        assert!(offer.supports_desktop_local);

        let cfg = map(json!({"transcribe": {"pilots": ["zh-Hans"]}}));
        let dark_with_zh_pilot = catalog_with_journal_pilots(&dark, &cfg);
        assert!(!dark_with_zh_pilot.has_any_additional_offer());
        let dark_eval = dark_with_zh_pilot
            .evaluate("zh-Hans", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(dark_eval.offer_state, OfferState::NotOffered);
        assert_eq!(dark_eval.route_tier, RouteTier::UnsupportedRelease);

        let prod_unenrolled = ReleaseCatalog::default();
        assert!(!prod_unenrolled.has_any_additional_offer());
        let unenrolled_eval = prod_unenrolled
            .evaluate("zh-Hans", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(unenrolled_eval.offer_state, OfferState::PilotDark);
        assert_eq!(unenrolled_eval.route_tier, RouteTier::PilotDark);
        assert!(!unenrolled_eval.is_selectable());

        let prod_with_zh_pilot = catalog_with_journal_pilots(&prod_unenrolled, &cfg);
        assert!(prod_with_zh_pilot.has_any_additional_offer());
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let eval = prod_with_zh_pilot
                .evaluate("zh-Hans", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert!(eval.target_eligible, "{os}/{arch}");
            assert_eq!(eval.offer_state, OfferState::PilotEnrolled, "{os}/{arch}");
            assert_eq!(eval.route_tier, RouteTier::LocalPilot, "{os}/{arch}");
            assert!(eval.is_selectable(), "{os}/{arch}");
            assert!(eval.is_optional_local_eligible(), "{os}/{arch}");

            let conf = prod_with_zh_pilot
                .evaluate("zh-Hans", os, arch, ActiveSpeechLane::Confidential, false)
                .unwrap();
            assert_eq!(conf.route_tier, RouteTier::UnsupportedLane, "{os}/{arch}");
            assert_eq!(conf.confidential_status, "unsupported_image");
        }
        for (os, arch) in [
            ("macos", "x86_64"),
            ("ios", "aarch64"),
            ("android", "aarch64"),
        ] {
            let denied = prod_with_zh_pilot
                .evaluate("zh-Hans", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(denied.route_tier, RouteTier::UnsupportedTarget);
            assert!(!denied.is_selectable());
        }

        for unsupported in ["zh-Hant", "zh-TW", "zh-HK", "zh-MO", "zh-Hans-TW"] {
            assert!(
                matches!(
                    canonicalize_speech_language(unsupported),
                    CanonicalizeOutcome::Unsupported { .. }
                ),
                "{unsupported} must stay Unsupported"
            );
        }
    }

    #[test]
    fn burmese_local_pilot_promotion_keeps_unenrolled_dark_and_output_english() {
        // 1. Canonicalization accepts my / my-MM / my-Mymr and rejects my-Latn.
        for valid in ["my", "my-MM", "my-Mymr", "my-Mymr-MM", " MY_mm "] {
            assert_eq!(
                canonicalize_speech_language(valid),
                CanonicalizeOutcome::Known {
                    canonical: "my",
                    autonym: "မြန်မာ",
                    is_baseline: false,
                },
                "valid={valid:?}"
            );
        }
        assert!(matches!(
            canonicalize_speech_language("my-Latn"),
            CanonicalizeOutcome::Unsupported { .. }
        ));

        // 2. Dark catalog carries pinned Nara SAR metadata while keeping Burmese strictly dark.
        let dark = ReleaseCatalog::dark();
        let offer = dark.offer_for("my").expect("my cataloged");
        assert_eq!(offer.release_state, ReleaseOfferState::Dark);
        assert_eq!(offer.family_id, Some(NARA_SAR_EXT2_FAMILY_ID));
        assert_eq!(offer.profile_id, NARA_SAR_EXT2_MY_PROFILE_ID);
        assert_eq!(offer.model_bytes, Some(NARA_SAR_EXT2_MODEL_BYTES));
        assert_eq!(offer.timing_precision, SpeechTimingPrecision::TokenStarts);
        assert!(offer.supports_desktop_local);
        assert_eq!(offer.qualified_local_targets, None);

        // 3. Unenrolled production default stays 100% dark even with identity.language="my"
        //    (never auto-enrolls transcribe.pilots), preserving Note D English output, Note A
        //    Unsupported, and Note C still_working_on.
        let cfg_my_unenrolled = map(json!({
            "identity": {"language": "my"}
        }));
        let prod_unenrolled =
            catalog_with_journal_pilots(&ReleaseCatalog::default(), &cfg_my_unenrolled);
        assert!(!prod_unenrolled.has_any_additional_offer());
        let follow_my = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: raw_identity_language(&cfg_my_unenrolled),
            ..Default::default()
        });
        assert_eq!(follow_my.tag_str(), "my");
        assert!(prod_unenrolled.keeps_legacy_dark_follow_mode(&follow_my));
        assert_eq!(
            crate::configured_language_from_config_for(&cfg_my_unenrolled, &["en-US", "my", "de"]),
            Some("my"),
            "packaged UI locale retains my"
        );
        assert_eq!(
            crate::output_language_from_config_for(&cfg_my_unenrolled, &["en-US", "my", "de"]),
            None,
            "Note D generated text for identity.language=my must stay English"
        );
        for (os, arch, expect_eligible) in [
            ("linux", "x86_64", true),
            ("linux", "aarch64", true),
            ("macos", "aarch64", true),
            ("windows", "x86_64", true),
            ("windows", "aarch64", true),
            ("macos", "x86_64", false),
            ("ios", "aarch64", false),
            ("android", "aarch64", false),
        ] {
            let eval = prod_unenrolled
                .evaluate("my", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(eval.target_eligible, expect_eligible, "{os}/{arch}");
            assert_eq!(eval.offer_state, OfferState::PilotDark, "{os}/{arch}");
            assert_eq!(eval.route_tier, RouteTier::PilotDark, "{os}/{arch}");
            assert!(!eval.is_selectable(), "{os}/{arch}");
            assert!(!eval.is_optional_local_eligible(), "{os}/{arch}");
            let note = prod_unenrolled
                .language_note_for("my", os, arch, ActiveSpeechLane::Local, false)
                .expect("Note A present while unenrolled");
            assert_eq!(note.kind, LanguageNoteKind::Unsupported, "{os}/{arch}");
            let summary = prod_unenrolled.availability_summary(os, arch, |_| false);
            assert!(
                summary.still_working_on_tags.contains(&"my"),
                "Note C must keep my in still_working_on_tags on {os}/{arch}"
            );
            assert!(!summary.local_enabled_tags.contains(&"my"));
            assert!(!summary.local_pilot_tags.contains(&"my"));
            assert!(!summary.confidential_enabled_tags.contains(&"my"));
        }

        // 4. Under explicit production pilot enrollment, Burmese works across all 5 desktop
        //    targets while keeping generated text English (Note D hidden) and denying mobile,
        //    macos-x86_64, and confidential hosted lane.
        let cfg_enrolled_my_id = map(json!({
            "identity": {"language": "my"},
            "transcribe": {"pilots": ["my", "my-MM"]}
        }));
        assert_eq!(
            crate::output_language_from_config_for(&cfg_enrolled_my_id, &["en-US", "my", "de"]),
            None,
            "Note D generated text must remain English even when my is pilot-enrolled"
        );
        let cfg_enrolled = map(json!({
            "identity": {"language": "en-US"},
            "transcribe": {"language": "my", "pilots": ["my"]}
        }));
        assert_eq!(
            crate::output_language_from_config_for(&cfg_enrolled, &["en-US", "my", "de"]),
            None,
            "English writing language stays English (None) while transcribe.language=my"
        );
        let resolved_enrolled = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: explicit_transcribe_language(&cfg_enrolled),
            raw_configured_journal_language: raw_identity_language(&cfg_enrolled),
            ..Default::default()
        });
        assert_eq!(resolved_enrolled.tag_str(), "my");
        assert_eq!(
            resolved_enrolled.origin(),
            SpeechLanguageOrigin::ExplicitSetting
        );

        let prod_enrolled = catalog_with_journal_pilots(&ReleaseCatalog::default(), &cfg_enrolled);
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("macos", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
        ] {
            let local = prod_enrolled
                .evaluate("my", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(local.offer_state, OfferState::PilotEnrolled, "{os}/{arch}");
            assert_eq!(local.route_tier, RouteTier::LocalPilot, "{os}/{arch}");
            assert!(local.is_selectable(), "{os}/{arch}");
            assert!(local.is_optional_local_eligible(), "{os}/{arch}");

            let conf = prod_enrolled
                .evaluate("my", os, arch, ActiveSpeechLane::Confidential, false)
                .unwrap();
            assert_eq!(conf.route_tier, RouteTier::UnsupportedLane, "{os}/{arch}");
            assert!(!conf.is_selectable(), "{os}/{arch}");
        }
        for (os, arch) in [
            ("macos", "x86_64"),
            ("ios", "aarch64"),
            ("android", "aarch64"),
        ] {
            let denied = prod_enrolled
                .evaluate("my", os, arch, ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(denied.route_tier, RouteTier::UnsupportedTarget);
            assert!(!denied.is_selectable());
        }
    }
}
