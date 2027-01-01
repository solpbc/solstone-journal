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
use serde_json::{Map, Value, json};
use solstone_core_window_catalog::{current_language_subtag, language};

/// Configuration key inside `config/journal.json` → `transcribe`.
pub const TRANSCRIBE_LANGUAGE_KEY: &str = "language";

/// What the journal found out about its spoken language, inside `config/journal.json` →
/// `transcribe`. See [`language_check_mark`].
pub const TRANSCRIBE_LANGUAGE_CHECK_KEY: &str = "language_check";

/// Portable optional speech-pack preference section inside `config/journal.json` → `transcribe`.
pub const TRANSCRIBE_SPEECH_PACKS_KEY: &str = "speech_packs";

/// Portable automatic-download preference key inside `transcribe.speech_packs` (defaults to `true`).
pub const SPEECH_PACKS_AUTO_DOWNLOAD_KEY: &str = "auto_download";

/// Portable per-language opt-out list inside `transcribe.speech_packs` (defaults to empty).
pub const SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY: &str = "suppressed_languages";

/// The European languages a spoken-language picker offers: every one Parakeet v3 covers. The six the
/// journal's own text comes in are first, then the rest in the order of their own names.
pub const PICKER_EUROPEAN_TAGS: [&str; 25] = [
    "en-US", "de", "es-419", "fr", "it", "pt", "cs", "da", "et", "hr", "lv", "lt", "hu", "mt",
    "nl", "pl", "ro", "sk", "sl", "fi", "sv", "el", "bg", "ru", "uk",
];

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

/// Thai Pathumma ASR RNNT 0.6B external-weights family identifier.
pub const PATHUMMA_0_6B_EXT2_FAMILY_ID: &str = "pathumma-0.6b-ext2";

/// Measured byte subtotal for the five Pathumma 0.6B model/tokenizer files only
/// (`encoder.int8.weights`, `encoder.int8.onnx`, `decoder.onnx`, `joiner.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const PATHUMMA_0_6B_EXT2_MODEL_BYTES: u64 = 693_581_411;

/// Canonical logical profile identifier for Thai Pathumma 0.6B (`r1`).
pub const PATHUMMA_0_6B_EXT2_TH_PROFILE_ID: &str = "pathumma-0.6b-ext2-r1-th";

/// Mandarin Chinese/English X-ASR-zh-en external-weights family identifier.
pub const X_ASR_ZH_EN_EXT2_FAMILY_ID: &str = "x-asr-zh-en-ext2";

/// Measured byte subtotal for the five X-ASR-zh-en model/tokenizer files only
/// (`encoder.int8.weights`, `encoder.int8.onnx`, `decoder.onnx`, `joiner.int8.onnx`, `tokens.txt`),
/// excluding optional per-target native helper and notice files.
pub const X_ASR_ZH_EN_EXT2_MODEL_BYTES: u64 = 175_024_009;

/// Canonical logical profile identifier for Simplified Mandarin X-ASR-zh-en (`r1`).
pub const X_ASR_ZH_EN_EXT2_ZH_HANS_PROFILE_ID: &str = "x-asr-zh-en-ext2-r1-zh-hans";

/// Burmese Nara SAR INT8 external-weights family identifier.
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
/// One ONNX model for twelve languages on Linux and Windows.
pub const COHERE_NANO_EXT_FAMILY_ID: &str = "cohere-nano-ext";
pub const COHERE_NANO_EXT_AR_PROFILE_ID: &str = "cohere-nano-ext-r1-ar";
pub const COHERE_NANO_EXT_KO_PROFILE_ID: &str = "cohere-nano-ext-r1-ko";
pub const COHERE_NANO_EXT_VI_PROFILE_ID: &str = "cohere-nano-ext-r1-vi";
/// Model and tokenizer bytes, excluding the notice.
pub const COHERE_NANO_EXT_MODEL_BYTES: u64 = 1_009_607_415;
/// One Core ML model for the same twelve languages on Apple silicon.
pub const COHERE_NANO_COREML_FAMILY_ID: &str = "cohere-nano-coreml";
pub const COHERE_NANO_COREML_AR_PROFILE_ID: &str = "cohere-nano-coreml-ar";
pub const COHERE_NANO_COREML_KO_PROFILE_ID: &str = "cohere-nano-coreml-ko";
pub const COHERE_NANO_COREML_VI_PROFILE_ID: &str = "cohere-nano-coreml-vi";
/// Every file of the model. Its notice ships with the app.
pub const COHERE_NANO_COREML_MODEL_BYTES: u64 = 509_944_000;
/// European languages that Cohere Nano transcribes better than Parakeet v3, so a computer that can
/// run it uses it for them by default: `(tag, ONNX profile, Core ML profile)`. Parakeet covers them
/// too, and keeps them on confidential processing, on phones, and while the pack isn't usable.
const COHERE_NANO_EUROPEAN_PROFILES: [(&str, &str, &str); 9] = [
    (
        "en-US",
        "cohere-nano-ext-r1-en-US",
        "cohere-nano-coreml-en-US",
    ),
    ("de", "cohere-nano-ext-r1-de", "cohere-nano-coreml-de"),
    ("el", "cohere-nano-ext-r1-el", "cohere-nano-coreml-el"),
    (
        "es-419",
        "cohere-nano-ext-r1-es-419",
        "cohere-nano-coreml-es-419",
    ),
    ("fr", "cohere-nano-ext-r1-fr", "cohere-nano-coreml-fr"),
    ("it", "cohere-nano-ext-r1-it", "cohere-nano-coreml-it"),
    ("nl", "cohere-nano-ext-r1-nl", "cohere-nano-coreml-nl"),
    ("pl", "cohere-nano-ext-r1-pl", "cohere-nano-coreml-pl"),
    ("pt", "cohere-nano-ext-r1-pt", "cohere-nano-coreml-pt"),
];

/// The tags of [`COHERE_NANO_EUROPEAN_PROFILES`], in its order.
pub const PARAKEET_LANGUAGES_WITH_A_PACK: [&str; 9] =
    ["en-US", "de", "el", "es-419", "fr", "it", "nl", "pl", "pt"];
pub const JA_HAAS_FAMILY_ID: &str = "ja-haas";
pub const JA_HAAS_JA_PROFILE_ID: &str = "ja-haas-r1-ja";
/// Model and tokenizer bytes, excluding the notice.
pub const JA_HAAS_MODEL_BYTES: u64 = 683_384_046;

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
        /// Parakeet v3 covers it. Whether it goes to Parakeet is the catalog's to say: see
        /// [`PARAKEET_LANGUAGES_WITH_A_PACK`].
        is_baseline: bool,
    },
    Unsupported {
        raw: String,
    },
}

impl CanonicalizeOutcome {
    /// The canonical tag of a language that a speech pack can transcribe on some computer.
    pub fn pack_tag(&self) -> Option<&'static str> {
        match self {
            Self::Known {
                canonical,
                is_baseline,
                ..
            } if !is_baseline || PARAKEET_LANGUAGES_WITH_A_PACK.contains(canonical) => {
                Some(*canonical)
            }
            _ => None,
        }
    }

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

    /// Whether Parakeet v3 covers this language. It may still go to a speech pack by default.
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

/// Release-level offering state of one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseOfferState {
    Baseline,
    Dark,
    Available,
}

/// Effective wire-level offer state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferState {
    Baseline,
    Ga,
    NotOffered,
}

impl OfferState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Ga => "ga",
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
    UnsupportedLane,
    UnsupportedTarget,
    UnsupportedRelease,
}

impl RouteTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Ga => "ga",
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
/// [`ReleaseCatalog::default`] keeps all 25 baseline European languages active. On the qualified
/// desktop targets it offers [`OFFERED_LANGUAGE_TAGS`] to every journal and gives
/// [`PARAKEET_LANGUAGES_WITH_A_PACK`] their speech pack. The other
/// additional languages are known but not offered to any journal. A program built for any other
/// computer or a phone offers none of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseCatalog {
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
    /// Whether this language is selectable on the active lane in this release and host.
    pub fn is_selectable(&self) -> bool {
        matches!(self.route_tier, RouteTier::Baseline | RouteTier::Ga)
    }

    /// Whether this language has an active local optional pack route on this host.
    pub fn is_optional_local_eligible(&self) -> bool {
        self.target_eligible && self.offer_state == OfferState::Ga
    }
}

/// Classification for Home Today Note A derived from [`ReleaseCatalog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageNoteKind {
    Unsupported,
    /// The journal's recordings wait until this language's speech is offered.
    WaitsUntilOffered,
    /// The journal's audio goes to confidential processing, which can't transcribe this language,
    /// and its own computer can. Recordings wait until the owner switches.
    HostedUnavailable,
}

impl LanguageNoteKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported",
            Self::WaitsUntilOffered => "waits_until_offered",
            Self::HostedUnavailable => "hosted_unavailable",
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
    /// Its own name, for a language the journal isn't written in. The others have
    /// theirs in the table of languages.
    autonym: Option<&'static str>,
    script: AllowedScript,
}

impl BaselineLanguageEntry {
    fn autonym(&self) -> &'static str {
        self.autonym.unwrap_or_else(|| native_name(self.canonical))
    }
}

/// The own name of a language the journal is written in.
fn native_name(tag: &'static str) -> &'static str {
    language(tag).map_or(tag, |language| language.native_name)
}

const BASELINE_LANGUAGES: [BaselineLanguageEntry; BASELINE_EUROPEAN_LANGUAGE_COUNT] = [
    BaselineLanguageEntry {
        primary: "bg",
        canonical: "bg",
        autonym: Some("Български"),
        script: AllowedScript::Cyrillic,
    },
    BaselineLanguageEntry {
        primary: "cs",
        canonical: "cs",
        autonym: Some("Čeština"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "da",
        canonical: "da",
        autonym: Some("Dansk"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "de",
        canonical: "de",
        autonym: None,
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "el",
        canonical: "el",
        autonym: Some("Ελληνικά"),
        script: AllowedScript::Greek,
    },
    BaselineLanguageEntry {
        primary: "en",
        canonical: "en-US",
        autonym: None,
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "es",
        canonical: "es-419",
        autonym: None,
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "et",
        canonical: "et",
        autonym: Some("Eesti"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "fi",
        canonical: "fi",
        autonym: Some("Suomi"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "fr",
        canonical: "fr",
        autonym: None,
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "hr",
        canonical: "hr",
        autonym: Some("Hrvatski"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "hu",
        canonical: "hu",
        autonym: Some("Magyar"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "it",
        canonical: "it",
        autonym: None,
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "lt",
        canonical: "lt",
        autonym: Some("Lietuvių"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "lv",
        canonical: "lv",
        autonym: Some("Latviešu"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "mt",
        canonical: "mt",
        autonym: Some("Malti"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "nl",
        canonical: "nl",
        autonym: Some("Nederlands"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "pl",
        canonical: "pl",
        autonym: Some("Polski"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "pt",
        canonical: "pt",
        autonym: Some("Português"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "ro",
        canonical: "ro",
        autonym: Some("Română"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "ru",
        canonical: "ru",
        autonym: Some("Русский"),
        script: AllowedScript::Cyrillic,
    },
    BaselineLanguageEntry {
        primary: "sk",
        canonical: "sk",
        autonym: Some("Slovenčina"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "sl",
        canonical: "sl",
        autonym: Some("Slovenščina"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "sv",
        canonical: "sv",
        autonym: Some("Svenska"),
        script: AllowedScript::Latin,
    },
    BaselineLanguageEntry {
        primary: "uk",
        canonical: "uk",
        autonym: Some("Українська"),
        script: AllowedScript::Cyrillic,
    },
];

/// Additional cataloged non-European languages, in canonical display order.
pub const ADDITIONAL_LANGUAGE_TAGS: [&str; 11] = [
    "zh-Hans", "hi", "th", "te", "my", "id", "ko", "ja", "mr", "vi", "ar",
];

/// Arabic's name for itself. The journal can't be shown in Arabic yet, so the list
/// [`native_name`] reads doesn't have it.
const ARABIC_AUTONYM: &str = "العربية";

/// Languages whose recordings wait until their own speech is offered to the journal. The other
/// additional languages go to the baseline recognizer until then.
pub const WAITS_UNTIL_OFFERED_TAGS: &[&str] = &["ko", "ja", "mr", "vi", "ar"];

/// Additional languages whose speech is on for every journal. A language joins this list once its
/// model has met its accuracy bar, its licence is cleared and its first use has passed.
pub const OFFERED_LANGUAGE_TAGS: [&str; 10] = [
    "zh-Hans", "hi", "th", "te", "my", "id", "ko", "ja", "vi", "ar",
];

/// Desktop targets on which every offered language's speech pack is qualified.
pub const SPEECH_PACK_QUALIFIED_TARGETS: &[&str] = &[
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
            CanonicalizeOutcome::Unsupported { raw } => self.suppressed_languages.contains(&raw),
            known => known
                .pack_tag()
                .is_some_and(|tag| self.suppressed_languages.contains(tag)),
        }
    }

    /// Record an explicit per-language opt-out for a language that can have a speech pack.
    ///
    /// Returns `true` when the language was newly added, or `false` if already present or
    /// ineligible (empty, or a language only Parakeet transcribes).
    pub fn suppress(&mut self, tag: &str) -> bool {
        canonicalize_speech_language(tag)
            .pack_tag()
            .is_some_and(|tag| self.suppressed_languages.insert(tag.to_owned()))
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
        if let Some(tag) = canonicalize_speech_language(trimmed).pack_tag() {
            removed |= self.suppressed_languages.remove(tag);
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
                CanonicalizeOutcome::Unsupported { raw } => {
                    suppressed_languages.insert(raw);
                }
                known => suppressed_languages.extend(known.pack_tag().map(str::to_owned)),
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
    base.waits_until_offered(spoken.tag_str())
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
    let primary = current_language_subtag(&primary);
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

    // Traditional Chinese scripts and regions and Latin-script forms stay strictly unsupported.
    let canonical = match (primary, script.as_deref()) {
        ("zh", Some("hans")) if !matches!(region.as_deref(), Some("TW" | "HK" | "MO")) => "zh-Hans",
        ("zh", None) if matches!(region.as_deref(), None | Some("CN" | "SG" | "MY")) => "zh-Hans",
        ("te", None | Some("telu")) => "te",
        ("hi", None | Some("deva")) => "hi",
        ("mr", None | Some("deva")) => "mr",
        ("th", None | Some("thai")) => "th",
        ("my", None | Some("mymr")) => "my",
        ("id", None | Some("latn")) => "id",
        ("vi", None | Some("latn")) => "vi",
        ("ko", None | Some("kore" | "hang")) => "ko",
        ("ja", None | Some("jpan")) => "ja",
        ("ar", None | Some("arab")) => "ar",
        (other, script) => {
            let baseline = BASELINE_LANGUAGES.iter().find(|entry| {
                entry.primary == other
                    && matches!(
                        (entry.script, script),
                        (_, None)
                            | (AllowedScript::Latin, Some("latn"))
                            | (AllowedScript::Cyrillic, Some("cyrl"))
                            | (AllowedScript::Greek, Some("grek"))
                    )
            });
            return match baseline {
                Some(entry) => CanonicalizeOutcome::Known {
                    canonical: entry.canonical,
                    autonym: entry.autonym(),
                    is_baseline: true,
                },
                None => CanonicalizeOutcome::Unsupported {
                    raw: trimmed.to_owned(),
                },
            };
        }
    };
    CanonicalizeOutcome::Known {
        canonical,
        autonym: match canonical {
            "ar" => ARABIC_AUTONYM,
            _ => native_name(canonical),
        },
        is_baseline: false,
    }
}

/// Whether Parakeet v3 covers this canonical tag.
pub fn is_parakeet_language(canonical_tag: &str) -> bool {
    BASELINE_LANGUAGES
        .iter()
        .any(|entry| entry.canonical == canonical_tag)
}

/// Whether Parakeet v3 covers this canonical tag and no speech pack does. A pack told it is hearing
/// English writes nonsense for these, while Parakeet hears all 25 without being told which.
pub fn only_parakeet_hears(canonical_tag: &str) -> bool {
    is_parakeet_language(canonical_tag) && !PARAKEET_LANGUAGES_WITH_A_PACK.contains(&canonical_tag)
}

/// The first of `languages`, in any spelling, that [`only_parakeet_hears`].
pub fn first_only_parakeet_hears<'a>(
    languages: impl IntoIterator<Item = &'a str>,
) -> Option<&'static str> {
    languages
        .into_iter()
        .filter_map(|raw| canonicalize_speech_language(raw).canonical_tag())
        .find(|tag| only_parakeet_hears(tag))
}

/// Where the journal found a language that only Parakeet hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanguageFoundIn {
    /// Among the languages the computer was set to when the journal was set up.
    Computer,
    /// In the journal's own recent transcripts.
    Recordings,
}

impl LanguageFoundIn {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Computer => "computer",
            Self::Recordings => "recordings",
        }
    }
}

/// `transcribe.language_check`: that this journal's spoken language has been looked into, or chosen
/// by its owner since a choice of every language was on offer, and isn't to be looked into again.
pub fn language_check_mark(found: Option<(&str, LanguageFoundIn)>) -> Value {
    match found {
        Some((tag, place)) => json!({"version": 1, "found": tag, "from": place.as_str()}),
        None => json!({"version": 1, "found": null}),
    }
}

fn language_check(config: &Map<String, Value>) -> Option<&Map<String, Value>> {
    config
        .get("transcribe")?
        .get(TRANSCRIBE_LANGUAGE_CHECK_KEY)?
        .as_object()
}

/// Whether the journal carries a [`language_check_mark`].
pub fn language_is_checked(config: &Map<String, Value>) -> bool {
    language_check(config).is_some()
}

/// Where the journal's spoken language was found, while that is still the language it uses.
pub fn spoken_language_found_in(config: &Map<String, Value>) -> Option<LanguageFoundIn> {
    let mark = language_check(config)?;
    let found = mark.get("found")?.as_str()?;
    if explicit_transcribe_language(config) != Some(found) {
        return None;
    }
    [LanguageFoundIn::Computer, LanguageFoundIn::Recordings]
        .into_iter()
        .find(|place| mark.get("from").and_then(Value::as_str) == Some(place.as_str()))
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
            autonym: native_name(DEFAULT_SPOKEN_LANGUAGE),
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
    /// Compiled production release catalog for the computer this program was built for.
    fn default() -> Self {
        Self::for_target(std::env::consts::OS, std::env::consts::ARCH)
    }
}

impl ReleaseCatalog {
    /// Baseline European active, and [`OFFERED_LANGUAGE_TAGS`] on for every journal on a desktop
    /// target their packs are qualified for, where [`PARAKEET_LANGUAGES_WITH_A_PACK`] use a pack
    /// too. Anywhere else, a phone included, the first stay dark and the second stay Parakeet's.
    pub fn for_target(os: &str, arch: &str) -> Self {
        if !desktop_local_target_id(os, arch)
            .is_some_and(|target| SPEECH_PACK_QUALIFIED_TARGETS.contains(&target))
        {
            return Self::dark();
        }
        let coreml = desktop_local_target_id(os, arch) == Some("macos-arm64");
        let mut catalog = Self::with_offered(&OFFERED_LANGUAGE_TAGS);
        for (tag, onnx, _) in COHERE_NANO_EUROPEAN_PROFILES {
            catalog = catalog
                .with_language_release_state(tag, ReleaseOfferState::Available)
                .with_language_pack(tag, COHERE_NANO_EXT_FAMILY_ID, onnx);
        }
        for offer in &mut catalog.offers {
            if offer.release_state == ReleaseOfferState::Available {
                offer.qualified_local_targets = Some(SPEECH_PACK_QUALIFIED_TARGETS);
            }
            if offer.family_id == Some(COHERE_NANO_EXT_FAMILY_ID) {
                offer.model_bytes = Some(COHERE_NANO_EXT_MODEL_BYTES);
            }
        }
        if coreml {
            for (tag, profile_id) in COHERE_NANO_EUROPEAN_PROFILES
                .map(|(tag, _, coreml)| (tag, coreml))
                .into_iter()
                .chain([
                    ("ko", COHERE_NANO_COREML_KO_PROFILE_ID),
                    ("vi", COHERE_NANO_COREML_VI_PROFILE_ID),
                    ("ar", COHERE_NANO_COREML_AR_PROFILE_ID),
                ])
            {
                catalog = catalog.with_language_pack(tag, COHERE_NANO_COREML_FAMILY_ID, profile_id);
                for offer in catalog.offers.iter_mut().filter(|offer| offer.tag == tag) {
                    offer.model_bytes = Some(COHERE_NANO_COREML_MODEL_BYTES);
                }
            }
        }
        catalog
    }

    /// Dark release catalog with all 25 baseline European languages active and all additional
    /// languages held dark.
    pub fn dark() -> Self {
        let mut offers =
            Vec::with_capacity(BASELINE_LANGUAGES.len() + ADDITIONAL_LANGUAGE_TAGS.len());
        for entry in BASELINE_LANGUAGES {
            offers.push(LanguageOffer {
                tag: entry.canonical,
                autonym: entry.autonym(),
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
                autonym: native_name("zh-Hans"),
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
                autonym: native_name("hi"),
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
                autonym: native_name("th"),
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
                autonym: native_name("te"),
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
                autonym: native_name("my"),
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
                autonym: native_name("id"),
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
                autonym: native_name("ko"),
                release_state: ReleaseOfferState::Dark,
                family_id: Some(COHERE_NANO_EXT_FAMILY_ID),
                profile_id: COHERE_NANO_EXT_KO_PROFILE_ID,
                model_bytes: Some(COHERE_NANO_EXT_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::WordBounds,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "ja",
                autonym: native_name("ja"),
                release_state: ReleaseOfferState::Dark,
                family_id: Some(JA_HAAS_FAMILY_ID),
                profile_id: JA_HAAS_JA_PROFILE_ID,
                model_bytes: Some(JA_HAAS_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::TokenStarts,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "mr",
                autonym: native_name("mr"),
                release_state: ReleaseOfferState::Dark,
                family_id: None,
                profile_id: "",
                model_bytes: None,
                timing_precision: SpeechTimingPrecision::Segment,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "vi",
                autonym: native_name("vi"),
                release_state: ReleaseOfferState::Dark,
                family_id: Some(COHERE_NANO_EXT_FAMILY_ID),
                profile_id: COHERE_NANO_EXT_VI_PROFILE_ID,
                model_bytes: Some(COHERE_NANO_EXT_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::WordBounds,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
            LanguageOffer {
                tag: "ar",
                autonym: ARABIC_AUTONYM,
                release_state: ReleaseOfferState::Dark,
                family_id: Some(COHERE_NANO_EXT_FAMILY_ID),
                profile_id: COHERE_NANO_EXT_AR_PROFILE_ID,
                model_bytes: Some(COHERE_NANO_EXT_MODEL_BYTES),
                timing_precision: SpeechTimingPrecision::WordBounds,
                supports_desktop_local: true,
                qualified_local_targets: None,
            },
        ]);
        Self { offers }
    }

    /// The dark catalog with only `tags` offered to every journal, on every desktop target.
    pub fn with_offered(tags: &[&str]) -> Self {
        tags.iter().fold(Self::dark(), |catalog, tag| {
            catalog.with_language_release_state(tag, ReleaseOfferState::Available)
        })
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

    /// All offers in deterministic catalog order.
    pub fn offers(&self) -> &[LanguageOffer] {
        &self.offers
    }

    /// Look up one compiled language offer by canonical tag.
    pub fn offer_for(&self, canonical_tag: &str) -> Option<&LanguageOffer> {
        self.offers.iter().find(|offer| offer.tag == canonical_tag)
    }

    /// Whether any additional language is offered in this catalog.
    pub fn has_any_additional_offer(&self) -> bool {
        self.offers
            .iter()
            .any(|offer| offer.release_state == ReleaseOfferState::Available)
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

    /// Offered catalog tags sharing `family_id`, excluding `exclude_tag` when `Some`.
    /// Never advertises dark sibling languages.
    pub fn family_shared_offered_tags(
        &self,
        family_id: &str,
        exclude_tag: Option<&str>,
    ) -> Vec<&'static str> {
        self.offers
            .iter()
            .filter(|offer| offer.family_id == Some(family_id))
            .filter(|offer| exclude_tag != Some(offer.tag))
            .filter(|offer| offer.release_state == ReleaseOfferState::Available)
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

        // Confidential processing runs Parakeet for every language Parakeet covers, whatever this
        // computer uses for it.
        let parakeet_covers = is_parakeet_language(offer.tag);
        if offer.release_state == ReleaseOfferState::Baseline
            || (parakeet_covers && active_lane == ActiveSpeechLane::Confidential)
        {
            let target_eligible = desktop_local_target_supported(os, arch);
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
                timing_precision: SpeechTimingPrecision::WordBounds,
                family_id: None,
                profile_id: PARAKEET_V3_PROFILE_ID,
                model_bytes: Some(0),
            });
        }

        let offer_state = match offer.release_state {
            ReleaseOfferState::Baseline => OfferState::Baseline,
            ReleaseOfferState::Dark => OfferState::NotOffered,
            ReleaseOfferState::Available => OfferState::Ga,
        };

        let local_status = match offer_state {
            OfferState::NotOffered => "unsupported_release",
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
            _ if parakeet_covers => "baseline",
            OfferState::NotOffered => "unsupported_release",
            OfferState::Ga => {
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
        let kind = if avail.offer_state == OfferState::NotOffered {
            LanguageNoteKind::Unsupported
        } else if avail.route_tier == RouteTier::UnsupportedLane
            && active_lane == ActiveSpeechLane::Confidential
            && avail.target_eligible
        {
            LanguageNoteKind::HostedUnavailable
        } else {
            return None;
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
    /// yet.
    pub fn waits_until_offered(&self, canonical_tag: &str) -> bool {
        WAITS_UNTIL_OFFERED_TAGS.contains(&canonical_tag)
            && self
                .offer_for(canonical_tag)
                .is_some_and(|offer| offer.release_state == ReleaseOfferState::Dark)
    }

    /// Whether a follow-mode resolution (`origin == JournalFollow`) should keep legacy pre-release
    /// baseline behavior because the additional language is still dark, or because the catalog
    /// doesn't list the language.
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
            } => self
                .offer_for(tag)
                .is_some_and(|offer| offer.release_state == ReleaseOfferState::Dark),
            // A language this catalog doesn't list, such as Traditional Chinese. Offering other
            // languages says nothing about it.
            ResolvedSpeechLanguage::Unsupported { .. } => true,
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
                    // Named only to the journals whose recordings are waiting for it.
                    _ if self.waits_until_offered(tag) => {}
                    _ => {
                        still_working_on_tags.push(tag);
                    }
                }
                if avail.offer_state == OfferState::Ga && hosted_admits(tag) {
                    confidential_enabled_tags.push(tag);
                }
            }
        }
        AvailabilitySummary {
            baseline_count: BASELINE_EUROPEAN_LANGUAGE_COUNT,
            local_enabled_tags,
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

    /// `(os, arch, has a qualified speech pack target)`.
    const HOSTS: [(&str, &str, bool); 8] = [
        ("linux", "x86_64", true),
        ("linux", "aarch64", true),
        ("macos", "aarch64", true),
        ("windows", "x86_64", true),
        ("windows", "aarch64", true),
        ("macos", "x86_64", false),
        ("android", "aarch64", false),
        ("ios", "aarch64", false),
    ];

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
            ("ar", "ar", false),
            ("ar-EG", "ar", false),
            ("ar_SA", "ar", false),
            ("ar-Arab-MA", "ar", false),
            ("ar-001", "ar", false),
            ("id", "id", false),
            ("id-ID", "id", false),
            ("ID-Latn-ID", "id", false),
            // Indonesian's older code, as Java and Android still send it.
            ("in", "id", false),
            ("in_ID", "id", false),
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
    fn every_spoken_language_is_shown_by_its_own_name() {
        let catalog = ReleaseCatalog::default();
        assert_eq!(
            catalog.offers.len(),
            BASELINE_EUROPEAN_LANGUAGE_COUNT + ADDITIONAL_LANGUAGE_TAGS.len()
        );
        for offer in &catalog.offers {
            assert_ne!(offer.autonym, offer.tag);
            assert_eq!(speech_language_autonym(offer.tag), Some(offer.autonym));
        }
        // Speech reads every Portuguese, so it names none.
        assert_eq!(speech_language_autonym("pt-BR"), Some("Português"));
        assert_eq!(speech_language_autonym("de"), Some("Deutsch"));
        assert_eq!(speech_language_autonym("vi"), Some("tiếng Việt"));
        assert_eq!(speech_language_autonym("ar-EG"), Some("العربية"));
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
            "ar-Latn",
            "ar-Hebr-IL",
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
    fn offer_target_and_lane_gate_separately() {
        let dark = ReleaseCatalog::dark();
        assert!(!dark.has_any_additional_offer());
        let te_dark = dark
            .evaluate("te", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .expect("te cataloged");
        assert!(te_dark.target_eligible);
        assert_eq!(te_dark.offer_state, OfferState::NotOffered);
        assert_eq!(te_dark.route_tier, RouteTier::UnsupportedRelease);
        assert!(!te_dark.is_selectable());

        let default = ReleaseCatalog::default();
        assert!(default.has_any_additional_offer());
        for tag in OFFERED_LANGUAGE_TAGS {
            for (os, arch, eligible) in HOSTS {
                let local = default
                    .evaluate(tag, os, arch, ActiveSpeechLane::Local, false)
                    .unwrap();
                assert_eq!(local.offer_state, OfferState::Ga, "{tag} {os}/{arch}");
                assert_eq!(local.target_eligible, eligible, "{tag} {os}/{arch}");
                assert_eq!(local.is_selectable(), eligible, "{tag} {os}/{arch}");
                assert_eq!(
                    local.is_optional_local_eligible(),
                    eligible,
                    "{tag} {os}/{arch}"
                );
                assert_eq!(
                    local.route_tier,
                    if eligible {
                        RouteTier::Ga
                    } else {
                        RouteTier::UnsupportedTarget
                    },
                    "{tag} {os}/{arch}"
                );
                // Confidential processing carries none of them yet.
                let hosted = default
                    .evaluate(tag, os, arch, ActiveSpeechLane::Confidential, false)
                    .unwrap();
                assert_eq!(hosted.route_tier, RouteTier::UnsupportedLane);
                assert_eq!(hosted.confidential_status, "unsupported_image");
                assert!(!hosted.is_selectable());
            }
        }
        for tag in ADDITIONAL_LANGUAGE_TAGS {
            if OFFERED_LANGUAGE_TAGS.contains(&tag) {
                continue;
            }
            let eval = default
                .evaluate(tag, "linux", "x86_64", ActiveSpeechLane::Local, false)
                .unwrap();
            assert_eq!(eval.offer_state, OfferState::NotOffered, "{tag}");
            assert!(!eval.is_selectable(), "{tag}");
        }
        for (os, arch, eligible) in HOSTS {
            let summary = default.availability_summary(os, arch, |_| false);
            if eligible {
                assert_eq!(summary.local_enabled_tags, OFFERED_LANGUAGE_TAGS);
                assert!(summary.still_working_on_tags.is_empty(), "{os}/{arch}");
            } else {
                assert!(summary.local_enabled_tags.is_empty(), "{os}/{arch}");
            }
            assert!(summary.confidential_enabled_tags.is_empty(), "{os}/{arch}");
        }
        // The languages both engines cover go to the pack on the computers it runs on, and stay
        // on Parakeet everywhere else. The other sixteen have only Parakeet.
        for (os, arch, eligible) in HOSTS {
            let host = ReleaseCatalog::for_target(os, arch);
            let family = if os == "macos" {
                COHERE_NANO_COREML_FAMILY_ID
            } else {
                COHERE_NANO_EXT_FAMILY_ID
            };
            for tag in PICKER_EUROPEAN_TAGS {
                let pack = eligible && !only_parakeet_hears(tag);
                let eval = host
                    .evaluate(tag, os, arch, ActiveSpeechLane::Local, false)
                    .unwrap();
                assert!(eval.target_eligible || !eligible, "{os}/{arch} {tag}");
                assert_eq!(
                    eval.route_tier,
                    if pack {
                        RouteTier::Ga
                    } else if eval.target_eligible {
                        RouteTier::Baseline
                    } else {
                        RouteTier::UnsupportedTarget
                    },
                    "{os}/{arch} {tag}"
                );
                assert_eq!(
                    host.offer_for(tag).unwrap().family_id,
                    pack.then_some(family),
                    "{os}/{arch} {tag}"
                );
            }
        }

        // Family sharing includes self for family view, excludes self for option view.
        let te_only = ReleaseCatalog::with_offered(&["te"]);
        assert_eq!(
            te_only.family_shared_tags(INDIC_600M_EXT2_FAMILY_ID, None),
            vec!["hi", "te"]
        );
        assert_eq!(
            te_only.family_shared_tags(INDIC_600M_EXT2_FAMILY_ID, Some("te")),
            vec!["hi"]
        );
    }

    #[test]
    fn a_program_built_for_an_unqualified_target_offers_nothing_new() {
        for (os, arch, eligible) in HOSTS {
            let catalog = ReleaseCatalog::for_target(os, arch);
            assert_eq!(catalog.has_any_additional_offer(), eligible, "{os}/{arch}");
            if !eligible {
                assert_eq!(catalog, ReleaseCatalog::dark(), "{os}/{arch}");
            }
        }
    }

    #[test]
    fn dark_follow_mode_preserves_legacy_behavior_while_explicit_or_bound_stays_honored() {
        let dark = ReleaseCatalog::dark();
        let default = ReleaseCatalog::default();
        let follow = |raw| {
            resolve_speech_language(SpeechSelectionInput {
                raw_configured_journal_language: Some(raw),
                ..Default::default()
            })
        };
        let explicit = |raw| {
            resolve_speech_language(SpeechSelectionInput {
                explicit_transcribe_language: Some(raw),
                ..Default::default()
            })
        };
        assert!(dark.keeps_legacy_dark_follow_mode(&follow("te")));
        assert!(!dark.keeps_legacy_dark_follow_mode(&explicit("te")));
        for tag in OFFERED_LANGUAGE_TAGS {
            assert!(
                !default.keeps_legacy_dark_follow_mode(&follow(tag)),
                "{tag}"
            );
        }

        // A language the catalog doesn't list is transcribed as before, whatever else is offered.
        for catalog in [&dark, &default] {
            for raw in ["zh-Hant", "zh-TW", "tr", "fa-IR"] {
                assert!(catalog.keeps_legacy_dark_follow_mode(&follow(raw)), "{raw}");
                assert!(
                    !catalog.keeps_legacy_dark_follow_mode(&explicit(raw)),
                    "{raw}"
                );
            }
        }
    }

    #[test]
    fn only_the_listed_languages_wait_and_only_until_they_are_offered() {
        for (tag, forms) in [
            ("ko", ["ko", "ko-KR", "ko-Kore-KR", "ko-Hang"]),
            ("ja", ["ja", "ja-JP", "ja-Jpan-JP", "ja-Jpan"]),
            ("mr", ["mr", "mr-IN", "mr-Deva-IN", "mr-Deva"]),
            ("vi", ["vi", "vi-VN", "vi-Latn-VN", "vi-Latn"]),
            ("ar", ["ar", "ar-EG", "ar-Arab-SA", "ar-Arab"]),
        ] {
            let registered = ReleaseCatalog::dark().with_language_pack(tag, "family", "profile");
            for (name, catalog, waits) in [
                ("not registered", ReleaseCatalog::dark(), true),
                ("pack switched off", registered.clone(), true),
                (
                    "another language on",
                    registered
                        .clone()
                        .with_language_release_state("th", ReleaseOfferState::Available),
                    true,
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
        let default = ReleaseCatalog::default();
        assert!(default.waits_until_offered("mr"));
        for tag in OFFERED_LANGUAGE_TAGS
            .into_iter()
            .chain(["en-US", "de", "zh-Hant"])
        {
            assert!(!default.waits_until_offered(tag), "{tag}");
        }
    }

    #[test]
    fn home_note_names_dark_languages_and_offered_ones_only_on_confidential_processing() {
        let kind = |catalog: &ReleaseCatalog, tag, os, arch, lane, hosted| {
            catalog
                .language_note_for(tag, os, arch, lane, hosted)
                .map(|note| {
                    assert_eq!(note.tag, tag);
                    note.kind
                })
        };
        let dark = ReleaseCatalog::dark();
        let default = ReleaseCatalog::default();
        for lane in [
            ActiveSpeechLane::Local,
            ActiveSpeechLane::Confidential,
            ActiveSpeechLane::Disabled,
        ] {
            for tag in ADDITIONAL_LANGUAGE_TAGS {
                assert_eq!(
                    kind(&dark, tag, "linux", "x86_64", lane, false),
                    Some(LanguageNoteKind::Unsupported),
                    "{tag} {lane:?}"
                );
            }
            assert_eq!(
                kind(&default, "en-US", "linux", "x86_64", lane, false),
                None
            );
            for tag in OFFERED_LANGUAGE_TAGS {
                for (os, arch, eligible) in HOSTS {
                    let waits_on_hosted = lane == ActiveSpeechLane::Confidential && eligible;
                    assert_eq!(
                        kind(&default, tag, os, arch, lane, false),
                        waits_on_hosted.then_some(LanguageNoteKind::HostedUnavailable),
                        "{tag} {os}/{arch} {lane:?}"
                    );
                }
                assert_eq!(
                    kind(&default, tag, "linux", "x86_64", lane, true),
                    None,
                    "{tag} {lane:?} carried by confidential processing"
                );
            }
        }
    }

    #[test]
    fn portable_speech_pack_policy_absence_canonicalization_and_sibling_preservation() {
        // Absent section reads as legacy default (auto_download: true, empty suppressions).
        let empty = Map::new();
        let policy = read_journal_speech_pack_policy(&empty);
        assert!(policy.is_default());
        assert!(policy.auto_download);
        assert!(policy.suppressed_languages.is_empty());

        // Canonicalizes aliases, ignores languages without a pack, preserves unrecognized tags.
        let cfg = map(json!({
            "transcribe": {
                "backend": "parakeet",
                "language": "te",
                "speech_packs": {
                    "auto_download": false,
                    "suppressed_languages": [" te_IN ", "en", "sv", "hi-IN", "fa-IR", "te"],
                    "future_field": 7
                }
            }
        }));
        let mut loaded = read_journal_speech_pack_policy(&cfg);
        assert!(!loaded.auto_download);
        assert!(loaded.is_suppressed("te"));
        assert!(loaded.is_suppressed("te-IN"));
        assert!(loaded.is_suppressed("hi"));
        assert!(loaded.is_suppressed("fa-IR"));
        assert!(!loaded.is_suppressed("sv"));
        assert_eq!(loaded.suppressed_list(), ["en-US", "fa-IR", "hi", "te"]);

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
            json!(["en-US", "fa-IR", "hi"])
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
    fn every_parakeet_language_can_be_picked_by_its_own_name() {
        assert_eq!(
            PICKER_EUROPEAN_TAGS
                .iter()
                .copied()
                .collect::<BTreeSet<_>>(),
            BASELINE_LANGUAGES
                .iter()
                .map(|entry| entry.canonical)
                .collect(),
        );
        for (tag, autonym) in [
            ("en-US", "English"),
            ("es-419", "español (Latinoamérica)"),
            ("sv", "Svenska"),
            ("el", "Ελληνικά"),
        ] {
            assert_eq!(speech_language_autonym(tag), Some(autonym));
        }
    }

    #[test]
    fn the_first_language_only_parakeet_hears_is_found_in_any_spelling() {
        for (languages, found) in [
            (&["en-US", "sv-SE"][..], Some("sv")),
            (&["cs_CZ.UTF-8", "cs-CZ", "ru"], Some("cs")),
            (&["en-GB", "de-AT", "ko-KR", "nb-NO", "", "x"], None),
            (&[], None),
        ] {
            assert_eq!(
                first_only_parakeet_hears(languages.iter().copied()),
                found,
                "{languages:?}"
            );
        }
        let only_parakeet = BASELINE_LANGUAGES
            .iter()
            .filter(|entry| only_parakeet_hears(entry.canonical));
        assert_eq!(only_parakeet.count(), 16);
        assert!(!only_parakeet_hears("ko"));
    }

    #[test]
    fn the_journal_says_where_its_language_came_from_until_the_owner_changes_it() {
        let found = |config: Value| spoken_language_found_in(&map(config));
        let mark = language_check_mark(Some(("sv", LanguageFoundIn::Recordings)));
        let set = json!({"transcribe": {"language": "sv", "language_check": mark}});
        assert_eq!(found(set.clone()), Some(LanguageFoundIn::Recordings));
        assert!(language_is_checked(&map(set)));
        assert_eq!(
            found(json!({"transcribe": {"language": "de", "language_check": mark}})),
            None
        );
        let none = json!({"transcribe": {"language_check": language_check_mark(None)}});
        assert_eq!(found(none.clone()), None);
        assert!(language_is_checked(&map(none)));
        assert!(!language_is_checked(&map(json!({"transcribe": {}}))));
    }

    #[test]
    fn offered_family_sharing_stays_exact() {
        assert_eq!(speech_language_autonym("zh-Hans"), Some("中文（简体）"));

        // Offering only Telugu must not advertise dark Hindi in shared_with_offered_tags.
        let te_only = ReleaseCatalog::with_offered(&["te"]);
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
    fn opt_out_saved_before_a_language_was_offered_still_applies() {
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
    fn withdrawing_an_offered_language_returns_it_to_the_baseline_transcriber() {
        let follow_id = resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: Some("id-ID"),
            ..Default::default()
        });
        assert_eq!(follow_id.tag_str(), "id");
        assert!(!ReleaseCatalog::default().keeps_legacy_dark_follow_mode(&follow_id));

        let withdrawn =
            ReleaseCatalog::default().with_language_release_state("id", ReleaseOfferState::Dark);
        let availability = withdrawn
            .evaluate("id", "linux", "x86_64", ActiveSpeechLane::Local, false)
            .unwrap();
        assert_eq!(availability.offer_state, OfferState::NotOffered);
        assert!(!availability.is_selectable());
        assert!(withdrawn.keeps_legacy_dark_follow_mode(&follow_id));
    }

    #[test]
    fn thai_and_mandarin_carry_their_pinned_packs() {
        let catalog = ReleaseCatalog::default();
        for (tag, family, profile, bytes) in [
            (
                "th",
                PATHUMMA_0_6B_EXT2_FAMILY_ID,
                PATHUMMA_0_6B_EXT2_TH_PROFILE_ID,
                PATHUMMA_0_6B_EXT2_MODEL_BYTES,
            ),
            (
                "zh-Hans",
                X_ASR_ZH_EN_EXT2_FAMILY_ID,
                X_ASR_ZH_EN_EXT2_ZH_HANS_PROFILE_ID,
                X_ASR_ZH_EN_EXT2_MODEL_BYTES,
            ),
        ] {
            let offer = catalog.offer_for(tag).expect(tag);
            assert_eq!(offer.family_id, Some(family));
            assert_eq!(offer.profile_id, profile);
            assert_eq!(offer.model_bytes, Some(bytes));
            assert_eq!(offer.timing_precision, SpeechTimingPrecision::TokenStarts);
            assert!(offer.supports_desktop_local);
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
    fn burmese_speech_is_offered_while_generated_text_stays_english() {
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

        let default = ReleaseCatalog::default();
        let offer = default.offer_for("my").expect("my cataloged");
        assert_eq!(offer.family_id, Some(NARA_SAR_EXT2_FAMILY_ID));
        assert_eq!(offer.profile_id, NARA_SAR_EXT2_MY_PROFILE_ID);
        assert_eq!(offer.model_bytes, Some(NARA_SAR_EXT2_MODEL_BYTES));
        assert_eq!(offer.timing_precision, SpeechTimingPrecision::TokenStarts);

        let follows = map(json!({"identity": {"language": "my"}}));
        let chosen =
            map(json!({"identity": {"language": "en-US"}, "transcribe": {"language": "my"}}));
        for (config, origin) in [
            (&follows, SpeechLanguageOrigin::JournalFollow),
            (&chosen, SpeechLanguageOrigin::ExplicitSetting),
        ] {
            let spoken = resolve_speech_language(SpeechSelectionInput {
                explicit_transcribe_language: explicit_transcribe_language(config),
                raw_configured_journal_language: raw_identity_language(config),
                ..Default::default()
            });
            assert_eq!(spoken.tag_str(), "my");
            assert_eq!(spoken.origin(), origin);
            assert!(!default.keeps_legacy_dark_follow_mode(&spoken));
            assert_eq!(
                crate::output_language_from_config_for(config, &["en-US", "my", "de"]),
                None,
                "generated text stays English"
            );
        }
        assert_eq!(
            crate::configured_language_from_config_for(&follows, &["en-US", "my", "de"]),
            Some("my"),
            "the interface keeps my"
        );
    }
}
