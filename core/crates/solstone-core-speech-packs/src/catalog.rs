// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Release-pinned speech model pack catalog and strict descriptor validation.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_artifact_download::generation::{Generation, Member};
use thiserror::Error;

/// Committed single-source-of-truth recipe for the shared Hindi/Telugu
/// IndicConformer 600M INT8 external-data family (`r1`).
pub const INDIC_600M_EXT2_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/indic-600m-ext2-r1/recipe.toml");

/// Committed attribution and licence notice shipped inside the `indic-600m-ext2`
/// `r1` sealed generation.
pub const INDIC_600M_EXT2_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/indic-600m-ext2-r1/NOTICE.txt");

/// Canonical family identifier for the shared IndicConformer Hindi/Telugu pack.
pub const INDIC_600M_EXT2_FAMILY_ID: &str = "indic-600m-ext2";

/// Canonical logical profile identifiers inside `indic-600m-ext2` `r1`.
pub const INDIC_600M_EXT2_R1_HI_PROFILE_ID: &str = "indic-600m-ext2-r1-hi";
pub const INDIC_600M_EXT2_R1_TE_PROFILE_ID: &str = "indic-600m-ext2-r1-te";

/// Committed single-source-of-truth recipe for the Thai Pathumma ASR RNNT 0.6B
/// INT8 external-weights encoder + FP32 decoder/joiner family (`r1`).
pub const PATHUMMA_0_6B_EXT2_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/pathumma-0.6b-ext2-r1/recipe.toml");

/// Committed CC BY 4.0 attribution and modification notice shipped inside the
/// `pathumma-0.6b-ext2` `r1` sealed generation.
pub const PATHUMMA_0_6B_EXT2_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/pathumma-0.6b-ext2-r1/NOTICE.txt");

/// Canonical family and profile identifiers for the Thai Pathumma 0.6B pack.
pub const PATHUMMA_0_6B_EXT2_FAMILY_ID: &str = "pathumma-0.6b-ext2";
pub const PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID: &str = "pathumma-0.6b-ext2-r1-th";

/// Committed single-source-of-truth recipe for the Mandarin Chinese/English
/// X-ASR-zh-en Zipformer-2 transducer INT8 external-weights family (`r1`).
pub const X_ASR_ZH_EN_EXT2_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/x-asr-zh-en-ext2-r1/recipe.toml");

/// Committed Apache-2.0 attribution and modification notice shipped inside the
/// `x-asr-zh-en-ext2` `r1` sealed generation.
pub const X_ASR_ZH_EN_EXT2_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/x-asr-zh-en-ext2-r1/NOTICE.txt");

/// Canonical family and profile identifiers for the Mandarin X-ASR-zh-en pack.
pub const X_ASR_ZH_EN_EXT2_FAMILY_ID: &str = "x-asr-zh-en-ext2";
pub const X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID: &str = "x-asr-zh-en-ext2-r1-zh-hans";

/// Committed single-source-of-truth recipe for the Burmese Nara SAR INT8
/// external-weights omnilingual CTC family (`r1`).
pub const NARA_SAR_EXT2_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/nara-sar-ext2-r1/recipe.toml");

/// Committed Apache-2.0 attribution and modification notice shipped inside the
/// `nara-sar-ext2` `r1` sealed generation.
pub const NARA_SAR_EXT2_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/nara-sar-ext2-r1/NOTICE.txt");

/// Canonical family and profile identifiers for the Burmese Nara SAR pack.
pub const NARA_SAR_EXT2_FAMILY_ID: &str = "nara-sar-ext2";
pub const NARA_SAR_EXT2_R1_MY_PROFILE_ID: &str = "nara-sar-ext2-r1-my";

pub const PERKUTUT_0_6B_EXT2_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/perkutut-0.6b-ext2-r1/recipe.toml");
pub const PERKUTUT_0_6B_EXT2_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/perkutut-0.6b-ext2-r1/NOTICE.txt");
pub const PERKUTUT_0_6B_EXT2_FAMILY_ID: &str = "perkutut-0.6b-ext2";
pub const PERKUTUT_0_6B_EXT2_R1_ID_PROFILE_ID: &str = "perkutut-0.6b-ext2-r1-id";
/// Cohere's languages on Linux and Windows: one model that is told the language, for all of them.
pub const COHERE_NANO_EXT_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/cohere-nano-ext-r1/recipe.toml");
pub const COHERE_NANO_EXT_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/cohere-nano-ext-r1/NOTICE.txt");
pub const COHERE_NANO_EXT_FAMILY_ID: &str = "cohere-nano-ext";
pub const COHERE_NANO_EXT_R1_KO_PROFILE_ID: &str = "cohere-nano-ext-r1-ko";
pub const COHERE_NANO_EXT_R1_VI_PROFILE_ID: &str = "cohere-nano-ext-r1-vi";
/// The two packs it replaced, one for each language. Nothing installs them any more. They stay
/// here so that a journal that has one can be moved off it.
pub const KO_NANO_EXT_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/ko-nano-ext-r1/recipe.toml");
pub const KO_NANO_EXT_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/ko-nano-ext-r1/NOTICE.txt");
pub const KO_NANO_EXT_FAMILY_ID: &str = "ko-nano-ext";
pub const KO_NANO_EXT_R1_KO_PROFILE_ID: &str = "ko-nano-ext-r1-ko";
pub const VI_NANO_EXT_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/vi-nano-ext-r1/recipe.toml");
pub const VI_NANO_EXT_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/vi-nano-ext-r1/NOTICE.txt");
pub const VI_NANO_EXT_FAMILY_ID: &str = "vi-nano-ext";
pub const VI_NANO_EXT_R1_VI_PROFILE_ID: &str = "vi-nano-ext-r1-vi";

/// Cohere's languages on Apple silicon: one Core ML model that serves all of them.
pub const COHERE_NANO_COREML_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/cohere-nano-coreml/recipe.toml");
/// This pack's files are mirrored unchanged from upstream, which has no notice file
/// among them. The notice is compiled in instead, so it is there offline too.
pub const COHERE_NANO_COREML_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/cohere-nano-coreml/NOTICE.txt");
pub const COHERE_NANO_COREML_FAMILY_ID: &str = "cohere-nano-coreml";
pub const COHERE_NANO_COREML_KO_PROFILE_ID: &str = "cohere-nano-coreml-ko";
pub const COHERE_NANO_COREML_VI_PROFILE_ID: &str = "cohere-nano-coreml-vi";
pub const JA_HAAS_R1_RECIPE_TOML: &str =
    include_str!("../../../distribution/speech-packs/ja-haas-r1/recipe.toml");
pub const JA_HAAS_R1_NOTICE_BYTES: &[u8] =
    include_bytes!("../../../distribution/speech-packs/ja-haas-r1/NOTICE.txt");
pub const JA_HAAS_FAMILY_ID: &str = "ja-haas";
pub const JA_HAAS_R1_JA_PROFILE_ID: &str = "ja-haas-r1-ja";

/// What Cohere's model calls a spoken language of the journal's that it serves. `None` is a
/// language it isn't used for, and is refused: with any other name it would write another one.
#[must_use]
pub fn cohere_language_tag(language_tag: &str) -> Option<&'static str> {
    Some(match language_tag {
        "ar" => "ar",
        "de" => "de",
        "el" => "el",
        "en-US" => "en",
        "es-419" => "es",
        "fr" => "fr",
        "it" => "it",
        "ko" => "ko",
        "nl" => "nl",
        "pl" => "pl",
        "pt" => "pt",
        "vi" => "vi",
        _ => return None,
    })
}

/// Closed recognizer adapter enum admitted by compiled code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AdapterKind {
    #[serde(rename = "sherpa-nemo-ctc-v1")]
    SherpaNemoCtcV1,
    #[serde(rename = "sherpa-nemo-transducer-v1")]
    SherpaNemoTransducerV1,
    #[serde(rename = "sherpa-zipformer-transducer-v1")]
    SherpaZipformerTransducerV1,
    #[serde(rename = "sherpa-omnilingual-ctc-v1")]
    SherpaOmnilingualCtcV1,
    #[serde(rename = "sherpa-cohere-v1")]
    SherpaCohereV1,
    #[serde(rename = "fluidaudio-cohere-v1")]
    FluidAudioCohereV1,
}

impl AdapterKind {
    #[must_use]
    pub const fn is_transducer(self) -> bool {
        matches!(
            self,
            Self::SherpaNemoTransducerV1 | Self::SherpaZipformerTransducerV1
        )
    }

    /// Core ML opens a compiled model as a directory, so its members keep their paths.
    #[must_use]
    pub const fn has_nested_members(self) -> bool {
        matches!(self, Self::FluidAudioCohereV1)
    }

    /// Hard maximum audio window length in 16 kHz samples permitted for this adapter.
    #[must_use]
    pub const fn max_window_samples_upper_bound(self) -> u32 {
        match self {
            Self::SherpaOmnilingualCtcV1 => 160_000,
            Self::FluidAudioCohereV1 => 320_000,
            Self::SherpaCohereV1
            | Self::SherpaNemoCtcV1
            | Self::SherpaNemoTransducerV1
            | Self::SherpaZipformerTransducerV1 => 480_000,
        }
    }
}

/// Closed worker protocol enum admitted by compiled code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HelperProtocol {
    /// The downloaded ONNX `speech-worker` component.
    #[serde(rename = "speech-worker-v1")]
    SpeechWorkerV1,
    /// The Core ML helper inside the macOS package. Nothing is downloaded to run it.
    #[serde(rename = "cohere-coreml-helper-v1")]
    CohereCoreMlHelperV1,
}

/// Closed file roles permitted inside a data-only speech pack generation.
///
/// Executable binaries and shared libraries are intentionally absent: writable
/// model storage never carries executable payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Weights,
    ModelGraph,
    EncoderGraph,
    DecoderGraph,
    JoinerGraph,
    Tokenizer,
    Alignment,
    CoreMlModel,
    Notice,
}

impl MemberRole {
    #[must_use]
    pub const fn is_graph(self) -> bool {
        matches!(
            self,
            Self::ModelGraph | Self::EncoderGraph | Self::DecoderGraph | Self::JoinerGraph
        )
    }
}

/// Logical spoken-language profile backed by one shared physical family.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileDescriptor {
    pub profile_id: String,
    pub language_tag: String,
    pub graph_member: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decoder_member: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joiner_member: Option<String>,
}

/// One content-addressed member inside a sealed speech pack generation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackMember {
    pub filename: String,
    pub role: MemberRole,
    pub origin_key: String,
    pub size_bytes: u64,
    pub sha256: String,
}

/// Immutable, release-pinned descriptor for one physical speech pack family revision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyDescriptor {
    pub schema: u32,
    pub unit: String,
    pub family_id: String,
    pub revision: String,
    pub upstream_repo: String,
    pub upstream_revision: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_base_repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_base_revision: Option<String>,
    pub adapter: AdapterKind,
    pub helper_protocol: HelperProtocol,
    pub sample_rate_hz: u32,
    pub max_window_samples: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_vocab_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_subsampling_factor: Option<u32>,
    pub profiles: Vec<ProfileDescriptor>,
    pub members: Vec<PackMember>,
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("failed to parse speech pack recipe TOML: {0}")]
    ParseToml(String),
    #[error("unsupported speech pack descriptor schema version {0}")]
    UnsupportedSchema(u32),
    #[error("invalid speech pack descriptor: {0}")]
    Invalid(String),
}

#[derive(Serialize)]
struct CanonicalDescriptor<'a> {
    schema: u32,
    unit: &'a str,
    family_id: &'a str,
    revision: &'a str,
    upstream_repo: &'a str,
    upstream_revision: &'a str,
    upstream_base_repo: Option<&'a str>,
    upstream_base_revision: Option<&'a str>,
    adapter: AdapterKind,
    helper_protocol: HelperProtocol,
    sample_rate_hz: u32,
    max_window_samples: u32,
    expected_vocab_size: Option<u32>,
    expected_subsampling_factor: Option<u32>,
    profiles: Vec<&'a ProfileDescriptor>,
    members: Vec<&'a PackMember>,
}

impl FamilyDescriptor {
    /// Parse and validate a descriptor from TOML recipe text.
    pub fn from_toml_str(text: &str) -> Result<Self, CatalogError> {
        let descriptor: Self = toml_edit::de::from_str(text)
            .map_err(|err| CatalogError::ParseToml(err.to_string()))?;
        descriptor.validate()?;
        Ok(descriptor)
    }

    /// Strict structural validation refusing unsafe paths, case collisions,
    /// malformed digests, missing notices/tokenizers, and mismatched keys.
    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.schema != 1 {
            return Err(CatalogError::UnsupportedSchema(self.schema));
        }
        for (label, value) in [
            ("unit", self.unit.as_str()),
            ("family_id", self.family_id.as_str()),
            ("revision", self.revision.as_str()),
            ("upstream_repo", self.upstream_repo.as_str()),
            ("upstream_revision", self.upstream_revision.as_str()),
        ] {
            if value.is_empty()
                || value.contains('/') && label != "upstream_repo"
                || value.contains('\\')
                || value.contains("..")
            {
                return Err(CatalogError::Invalid(format!("invalid {label}: {value:?}")));
            }
        }
        if self.sample_rate_hz != 16_000 {
            return Err(CatalogError::Invalid(format!(
                "sample_rate_hz must be 16000, got {}",
                self.sample_rate_hz
            )));
        }
        let max_window_upper = self.adapter.max_window_samples_upper_bound();
        if self.max_window_samples == 0 || self.max_window_samples > max_window_upper {
            return Err(CatalogError::Invalid(format!(
                "max_window_samples must be in 1..={max_window_upper}, got {}",
                self.max_window_samples
            )));
        }
        if self.members.is_empty() {
            return Err(CatalogError::Invalid(
                "family descriptor must declare at least one member".to_owned(),
            ));
        }
        if self.profiles.is_empty() {
            return Err(CatalogError::Invalid(
                "family descriptor must declare at least one profile".to_owned(),
            ));
        }

        let mut seen_exact = BTreeSet::new();
        let mut seen_lower = BTreeSet::new();
        let mut ctc_graphs = BTreeSet::new();
        let mut encoder_graphs = BTreeSet::new();
        let mut decoder_graphs = BTreeSet::new();
        let mut joiner_graphs = BTreeSet::new();
        let mut has_notice = false;
        let mut tokenizer_count = 0usize;
        let mut alignment_count = 0usize;
        let mut weights_count = 0usize;
        let mut core_ml_files = BTreeSet::new();
        let mut fetch_names = BTreeSet::new();
        let core_ml = self.adapter == AdapterKind::FluidAudioCohereV1;

        let expected_key_prefix = format!("assets/{}/{}/", self.unit, self.revision);

        for member in &self.members {
            let safe = if self.adapter.has_nested_members() {
                member.filename.split('/').all(is_safe_flat_filename)
            } else {
                is_safe_flat_filename(&member.filename)
            };
            if !safe {
                return Err(CatalogError::Invalid(format!(
                    "unsafe member filename: {:?}",
                    member.filename
                )));
            }
            if !seen_exact.insert(member.filename.as_str()) {
                return Err(CatalogError::Invalid(format!(
                    "duplicate member filename: {}",
                    member.filename
                )));
            }
            let lower = member.filename.to_ascii_lowercase();
            if !seen_lower.insert(lower) {
                return Err(CatalogError::Invalid(format!(
                    "case-colliding member filename: {}",
                    member.filename
                )));
            }
            if member.size_bytes == 0 {
                return Err(CatalogError::Invalid(format!(
                    "zero-byte member refused: {}",
                    member.filename
                )));
            }
            if !is_lower_sha256(&member.sha256) {
                return Err(CatalogError::Invalid(format!(
                    "invalid lowercase sha256 for {}: {}",
                    member.filename, member.sha256
                )));
            }
            // Both would download to one place: see `SpeechPackPaths::fetch_member_destination`.
            if !fetch_names.insert((member.sha256.as_str(), member_basename(&member.filename))) {
                return Err(CatalogError::Invalid(format!(
                    "member repeats another's name and digest: {}",
                    member.filename
                )));
            }
            let expected_key = format!("{expected_key_prefix}{}", member.filename);
            if member.origin_key != expected_key {
                return Err(CatalogError::Invalid(format!(
                    "origin_key {} must equal {expected_key}",
                    member.origin_key
                )));
            }
            match member.role {
                MemberRole::Notice => {
                    if member.filename == "NOTICE.txt" {
                        has_notice = true;
                    }
                }
                MemberRole::Alignment => alignment_count += 1,
                MemberRole::Tokenizer => tokenizer_count += 1,
                MemberRole::ModelGraph => {
                    ctc_graphs.insert(member.filename.as_str());
                }
                MemberRole::EncoderGraph => {
                    encoder_graphs.insert(member.filename.as_str());
                }
                MemberRole::DecoderGraph => {
                    decoder_graphs.insert(member.filename.as_str());
                }
                MemberRole::JoinerGraph => {
                    joiner_graphs.insert(member.filename.as_str());
                }
                MemberRole::Weights => weights_count += 1,
                MemberRole::CoreMlModel => {
                    core_ml_files.insert(member.filename.as_str());
                }
            }
        }

        if core_ml != (self.helper_protocol == HelperProtocol::CohereCoreMlHelperV1) {
            return Err(CatalogError::Invalid(
                "adapter and helper_protocol disagree".to_owned(),
            ));
        }
        if core_ml == core_ml_files.is_empty() {
            return Err(CatalogError::Invalid(
                "core_ml_model members belong to a Core ML family, which needs them".to_owned(),
            ));
        }
        if !has_notice && !self.notice_is_compiled_in() {
            return Err(CatalogError::Invalid(
                "family descriptor must include a NOTICE.txt notice member".to_owned(),
            ));
        }
        if tokenizer_count != 1 {
            return Err(CatalogError::Invalid(format!(
                "family descriptor must include exactly one tokenizer member, got {tokenizer_count}"
            )));
        }
        if weights_count > 1 {
            return Err(CatalogError::Invalid(format!(
                "family descriptor may declare at most one weights member, got {weights_count}"
            )));
        }

        if alignment_count != usize::from(core_ml || self.adapter == AdapterKind::SherpaCohereV1) {
            return Err(CatalogError::Invalid(
                "invalid alignment vocabulary count".to_owned(),
            ));
        }
        match self.adapter {
            AdapterKind::FluidAudioCohereV1 => {
                if !ctc_graphs.is_empty()
                    || !encoder_graphs.is_empty()
                    || !decoder_graphs.is_empty()
                    || !joiner_graphs.is_empty()
                    || weights_count != 0
                {
                    return Err(CatalogError::Invalid(
                        "Core ML family must not declare ONNX graph or weights roles".to_owned(),
                    ));
                }
            }
            AdapterKind::SherpaCohereV1 => {
                if !ctc_graphs.is_empty()
                    || encoder_graphs.len() != 1
                    || decoder_graphs.len() != 1
                    || !joiner_graphs.is_empty()
                    || weights_count != 1
                {
                    return Err(CatalogError::Invalid(
                        "invalid Cohere graph or weights count".to_owned(),
                    ));
                }
            }
            AdapterKind::SherpaNemoCtcV1 | AdapterKind::SherpaOmnilingualCtcV1 => {
                if !encoder_graphs.is_empty()
                    || !decoder_graphs.is_empty()
                    || !joiner_graphs.is_empty()
                {
                    return Err(CatalogError::Invalid(
                        "CTC family must not declare transducer graph roles".to_owned(),
                    ));
                }
            }
            AdapterKind::SherpaNemoTransducerV1 | AdapterKind::SherpaZipformerTransducerV1 => {
                if !ctc_graphs.is_empty() {
                    return Err(CatalogError::Invalid(
                        "transducer family must not declare model_graph role".to_owned(),
                    ));
                }
            }
        }

        let mut seen_profiles = BTreeSet::new();
        let mut seen_languages = BTreeSet::new();
        for profile in &self.profiles {
            if profile.profile_id.is_empty() || profile.language_tag.is_empty() {
                return Err(CatalogError::Invalid(
                    "profile_id and language_tag must be non-empty".to_owned(),
                ));
            }
            if !seen_profiles.insert(profile.profile_id.as_str()) {
                return Err(CatalogError::Invalid(format!(
                    "duplicate profile_id: {}",
                    profile.profile_id
                )));
            }
            if !seen_languages.insert(profile.language_tag.as_str()) {
                return Err(CatalogError::Invalid(format!(
                    "duplicate language_tag: {}",
                    profile.language_tag
                )));
            }
            match self.adapter {
                AdapterKind::FluidAudioCohereV1 => {
                    if cohere_language_tag(&profile.language_tag).is_none()
                        || !core_ml_files.contains(profile.graph_member.as_str())
                        || profile.decoder_member.is_some()
                        || profile.joiner_member.is_some()
                    {
                        return Err(CatalogError::Invalid("invalid Core ML profile".to_owned()));
                    }
                }
                AdapterKind::SherpaCohereV1 => {
                    // A one-language pack isn't told its language. Its helper always asks for
                    // `<|ko|>`, and the Vietnamese pack's token file puts `<|vi|>` there. Those
                    // two are the only ones there are.
                    let served = if self.takes_language_tag() {
                        cohere_language_tag(&profile.language_tag).is_some()
                    } else {
                        ["ko", "vi"].contains(&profile.language_tag.as_str())
                    };
                    if !served
                        || !encoder_graphs.contains(profile.graph_member.as_str())
                        || !profile
                            .decoder_member
                            .as_deref()
                            .is_some_and(|dec| decoder_graphs.contains(dec))
                        || profile.joiner_member.is_some()
                    {
                        return Err(CatalogError::Invalid("invalid Cohere profile".to_owned()));
                    }
                }
                AdapterKind::SherpaNemoCtcV1 | AdapterKind::SherpaOmnilingualCtcV1 => {
                    if !ctc_graphs.contains(profile.graph_member.as_str()) {
                        return Err(CatalogError::Invalid(format!(
                            "profile {} references undeclared model_graph member {}",
                            profile.profile_id, profile.graph_member
                        )));
                    }
                    if profile.decoder_member.is_some() || profile.joiner_member.is_some() {
                        return Err(CatalogError::Invalid(format!(
                            "CTC profile {} must not declare decoder_member or joiner_member",
                            profile.profile_id
                        )));
                    }
                }
                AdapterKind::SherpaNemoTransducerV1 | AdapterKind::SherpaZipformerTransducerV1 => {
                    if !encoder_graphs.contains(profile.graph_member.as_str()) {
                        return Err(CatalogError::Invalid(format!(
                            "transducer profile {} references undeclared encoder_graph member {}",
                            profile.profile_id, profile.graph_member
                        )));
                    }
                    let Some(dec) = profile.decoder_member.as_deref() else {
                        return Err(CatalogError::Invalid(format!(
                            "transducer profile {} missing decoder_member",
                            profile.profile_id
                        )));
                    };
                    if !decoder_graphs.contains(dec) {
                        return Err(CatalogError::Invalid(format!(
                            "transducer profile {} references undeclared decoder_graph member {dec}",
                            profile.profile_id
                        )));
                    }
                    let Some(joi) = profile.joiner_member.as_deref() else {
                        return Err(CatalogError::Invalid(format!(
                            "transducer profile {} missing joiner_member",
                            profile.profile_id
                        )));
                    };
                    if !joiner_graphs.contains(joi) {
                        return Err(CatalogError::Invalid(format!(
                            "transducer profile {} references undeclared joiner_graph member {joi}",
                            profile.profile_id
                        )));
                    }
                }
            }
        }
        self.to_artifact_generation()
            .map(|_| ())
            .map_err(|err| CatalogError::Invalid(err.to_string()))
    }

    /// Deterministic lowercase 64-hex SHA-256 of the canonical sorted descriptor.
    ///
    /// It names the installed files. A model that is told the language is the same files whichever
    /// languages it lists, so its list is left out. Otherwise adding a language would have every
    /// journal with the pack replace it.
    #[must_use]
    pub fn descriptor_digest(&self) -> String {
        let mut profiles: Vec<&ProfileDescriptor> = if self.takes_language_tag() {
            Vec::new()
        } else {
            self.profiles.iter().collect()
        };
        profiles.sort_by(|a, b| a.language_tag.cmp(&b.language_tag));
        let mut members: Vec<&PackMember> = self.members.iter().collect();
        members.sort_by(|a, b| a.filename.cmp(&b.filename));
        let canonical = CanonicalDescriptor {
            schema: self.schema,
            unit: &self.unit,
            family_id: &self.family_id,
            revision: &self.revision,
            upstream_repo: &self.upstream_repo,
            upstream_revision: &self.upstream_revision,
            upstream_base_repo: self.upstream_base_repo.as_deref(),
            upstream_base_revision: self.upstream_base_revision.as_deref(),
            adapter: self.adapter,
            helper_protocol: self.helper_protocol,
            sample_rate_hz: self.sample_rate_hz,
            max_window_samples: self.max_window_samples,
            expected_vocab_size: self.expected_vocab_size,
            expected_subsampling_factor: self.expected_subsampling_factor,
            profiles,
            members,
        };
        let bytes = serde_json::to_vec(&canonical).expect("canonical descriptor is serializable");
        format!("{:x}", Sha256::digest(&bytes))
    }

    /// Sum of non-notice model and tokenizer member bytes.
    #[must_use]
    pub fn model_bytes(&self) -> u64 {
        self.members
            .iter()
            .filter(|m| m.role != MemberRole::Notice)
            .map(|m| m.size_bytes)
            .sum()
    }

    /// Sum of notice member bytes.
    #[must_use]
    pub fn notices_bytes(&self) -> u64 {
        self.members
            .iter()
            .filter(|m| m.role == MemberRole::Notice)
            .map(|m| m.size_bytes)
            .sum()
    }

    /// The pack has no notice file of its own, so [`SpeechPackCatalog::embedded_notice_bytes`]
    /// is its notice, installed or not.
    #[must_use]
    pub const fn notice_is_compiled_in(&self) -> bool {
        matches!(self.adapter, AdapterKind::FluidAudioCohereV1)
    }

    /// One model for all of its languages, told which one to write each time it is opened. The
    /// one-language packs this model came in before must not be told: the Vietnamese one has its
    /// two labels exchanged, so "vi" would ask it for Korean.
    #[must_use]
    pub fn takes_language_tag(&self) -> bool {
        self.family_id == COHERE_NANO_EXT_FAMILY_ID
            || self.adapter == AdapterKind::FluidAudioCohereV1
    }

    /// Total bytes across all members (model + tokenizer + notices).
    #[must_use]
    pub fn total_member_bytes(&self) -> u64 {
        self.model_bytes().saturating_add(self.notices_bytes())
    }

    /// Find the profile matching a canonical `profile_id` or `language_tag`.
    #[must_use]
    pub fn profile_for_demand(
        &self,
        profile_id: &str,
        language_tag: &str,
    ) -> Option<&ProfileDescriptor> {
        self.profiles
            .iter()
            .find(|p| p.profile_id == profile_id && p.language_tag == language_tag)
    }

    /// Build the exact `solstone_core_artifact_download::generation::Generation`
    /// pinning both the member inventory and the canonical descriptor identity.
    pub fn to_artifact_generation(&self) -> io::Result<Generation> {
        let files = self
            .members
            .iter()
            .map(|m| Member {
                file: m.filename.clone(),
                sha256: m.sha256.clone(),
                size_bytes: m.size_bytes,
            })
            .collect();
        let mut generation = if self.adapter.has_nested_members() {
            Generation::nested(&self.unit, files)?
        } else {
            Generation::new(&self.unit, files)?
        };
        generation.identity = serde_json::json!({
            "family_id": self.family_id,
            "revision": self.revision,
            "descriptor_digest": self.descriptor_digest(),
        });
        Ok(generation)
    }
}

/// Release-compiled catalog of admitted speech pack families and explicitly
/// withdrawn/revoked descriptor digests or family revisions.
#[derive(Clone, Debug)]
pub struct SpeechPackCatalog {
    families: BTreeMap<String, FamilyDescriptor>,
    withdrawn_digests: BTreeSet<String>,
    withdrawn_revisions: BTreeSet<(String, String)>,
}

impl SpeechPackCatalog {
    /// Load the compiled release catalog from committed in-repo recipes and
    /// verify each family's embedded `NOTICE.txt` byte/digest agreement.
    pub fn compiled() -> Result<Self, CatalogError> {
        let verify_notice = |descriptor: &FamilyDescriptor,
                             embedded: &[u8]|
         -> Result<(), CatalogError> {
            let notice_member = descriptor
                .members
                .iter()
                .find(|m| m.filename == "NOTICE.txt")
                .ok_or_else(|| CatalogError::Invalid("missing NOTICE.txt member".to_owned()))?;
            let embedded_len = embedded.len() as u64;
            let embedded_sha = format!("{:x}", Sha256::digest(embedded));
            if notice_member.size_bytes != embedded_len || notice_member.sha256 != embedded_sha {
                return Err(CatalogError::Invalid(format!(
                    "committed NOTICE.txt for {} ({embedded_len} B, {embedded_sha}) disagrees with recipe.toml ({} B, {})",
                    descriptor.family_id, notice_member.size_bytes, notice_member.sha256
                )));
            }
            Ok(())
        };

        let indic = FamilyDescriptor::from_toml_str(INDIC_600M_EXT2_R1_RECIPE_TOML)?;
        verify_notice(&indic, INDIC_600M_EXT2_R1_NOTICE_BYTES)?;

        let pathumma = FamilyDescriptor::from_toml_str(PATHUMMA_0_6B_EXT2_R1_RECIPE_TOML)?;
        verify_notice(&pathumma, PATHUMMA_0_6B_EXT2_R1_NOTICE_BYTES)?;

        let x_asr_zh = FamilyDescriptor::from_toml_str(X_ASR_ZH_EN_EXT2_R1_RECIPE_TOML)?;
        verify_notice(&x_asr_zh, X_ASR_ZH_EN_EXT2_R1_NOTICE_BYTES)?;

        let nara = FamilyDescriptor::from_toml_str(NARA_SAR_EXT2_R1_RECIPE_TOML)?;
        verify_notice(&nara, NARA_SAR_EXT2_R1_NOTICE_BYTES)?;

        let perkutut = FamilyDescriptor::from_toml_str(PERKUTUT_0_6B_EXT2_R1_RECIPE_TOML)?;
        verify_notice(&perkutut, PERKUTUT_0_6B_EXT2_R1_NOTICE_BYTES)?;

        let cohere = FamilyDescriptor::from_toml_str(COHERE_NANO_EXT_R1_RECIPE_TOML)?;
        verify_notice(&cohere, COHERE_NANO_EXT_R1_NOTICE_BYTES)?;

        let korean = FamilyDescriptor::from_toml_str(KO_NANO_EXT_R1_RECIPE_TOML)?;
        verify_notice(&korean, KO_NANO_EXT_R1_NOTICE_BYTES)?;

        let japanese = FamilyDescriptor::from_toml_str(JA_HAAS_R1_RECIPE_TOML)?;
        verify_notice(&japanese, JA_HAAS_R1_NOTICE_BYTES)?;

        let vietnamese = FamilyDescriptor::from_toml_str(VI_NANO_EXT_R1_RECIPE_TOML)?;
        verify_notice(&vietnamese, VI_NANO_EXT_R1_NOTICE_BYTES)?;

        let cohere_coreml = FamilyDescriptor::from_toml_str(COHERE_NANO_COREML_RECIPE_TOML)?;

        Self::from_families(vec![
            indic,
            pathumma,
            x_asr_zh,
            nara,
            perkutut,
            cohere,
            korean,
            japanese,
            vietnamese,
            cohere_coreml,
        ])
    }

    /// Embedded compile-time `NOTICE.txt` bytes for a compiled speech pack family,
    /// enabling offline pre-install notice display without network access.
    #[must_use]
    pub fn embedded_notice_bytes(family_id: &str) -> Option<&'static [u8]> {
        match family_id {
            INDIC_600M_EXT2_FAMILY_ID => Some(INDIC_600M_EXT2_R1_NOTICE_BYTES),
            PATHUMMA_0_6B_EXT2_FAMILY_ID => Some(PATHUMMA_0_6B_EXT2_R1_NOTICE_BYTES),
            X_ASR_ZH_EN_EXT2_FAMILY_ID => Some(X_ASR_ZH_EN_EXT2_R1_NOTICE_BYTES),
            NARA_SAR_EXT2_FAMILY_ID => Some(NARA_SAR_EXT2_R1_NOTICE_BYTES),
            PERKUTUT_0_6B_EXT2_FAMILY_ID => Some(PERKUTUT_0_6B_EXT2_R1_NOTICE_BYTES),
            COHERE_NANO_EXT_FAMILY_ID => Some(COHERE_NANO_EXT_R1_NOTICE_BYTES),
            KO_NANO_EXT_FAMILY_ID => Some(KO_NANO_EXT_R1_NOTICE_BYTES),
            VI_NANO_EXT_FAMILY_ID => Some(VI_NANO_EXT_R1_NOTICE_BYTES),
            JA_HAAS_FAMILY_ID => Some(JA_HAAS_R1_NOTICE_BYTES),
            COHERE_NANO_COREML_FAMILY_ID => Some(COHERE_NANO_COREML_NOTICE_BYTES),
            _ => None,
        }
    }

    /// Construct a validated catalog from explicit family descriptors.
    pub fn from_families(descriptors: Vec<FamilyDescriptor>) -> Result<Self, CatalogError> {
        let mut families = BTreeMap::new();
        for descriptor in descriptors {
            descriptor.validate()?;
            if families
                .insert(descriptor.family_id.clone(), descriptor)
                .is_some()
            {
                return Err(CatalogError::Invalid(
                    "duplicate family_id in speech pack catalog".to_owned(),
                ));
            }
        }
        Ok(Self {
            families,
            withdrawn_digests: BTreeSet::new(),
            withdrawn_revisions: BTreeSet::new(),
        })
    }

    /// Mark an exact descriptor digest as withdrawn (disables fresh install,
    /// rollback, and lease acquisition even if bytes remain on disk).
    pub fn withdraw_descriptor_digest(&mut self, digest: impl Into<String>) {
        self.withdrawn_digests.insert(digest.into());
    }

    /// Mark a `(family_id, revision)` pair as withdrawn.
    pub fn withdraw_family_revision(
        &mut self,
        family_id: impl Into<String>,
        revision: impl Into<String>,
    ) {
        self.withdrawn_revisions
            .insert((family_id.into(), revision.into()));
    }

    #[must_use]
    pub fn family(&self, family_id: &str) -> Option<&FamilyDescriptor> {
        self.families.get(family_id)
    }

    pub fn families(&self) -> impl Iterator<Item = &FamilyDescriptor> {
        self.families.values()
    }

    /// Whether `(family_id, revision, descriptor_digest)` has been explicitly
    /// withdrawn by this release.
    #[must_use]
    pub fn is_withdrawn(&self, family_id: &str, revision: &str, descriptor_digest: &str) -> bool {
        self.withdrawn_digests.contains(descriptor_digest)
            || self
                .withdrawn_revisions
                .contains(&(family_id.to_owned(), revision.to_owned()))
    }

    /// Whether a family descriptor currently compiled into this catalog is
    /// admitted (not withdrawn).
    #[must_use]
    pub fn is_descriptor_admitted(&self, descriptor: &FamilyDescriptor) -> bool {
        !self.is_withdrawn(
            &descriptor.family_id,
            &descriptor.revision,
            &descriptor.descriptor_digest(),
        )
    }
}

pub(crate) fn is_safe_flat_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with('.')
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.bytes().any(|b| b < 0x20 || b == 0x7f)
        && name != ".."
        && !name.contains("..")
}

/// A member's own name without the directories above it.
pub(crate) fn member_basename(filename: &str) -> &str {
    filename.rsplit('/').next().unwrap_or(filename)
}

pub(crate) fn is_lower_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod thai_catalog_tests {
    use super::*;

    /// Literal `indic-600m-ext2` `r1` canonical `descriptor_digest()` pinned before
    /// adding optional transducer fields to `ProfileDescriptor`.
    const PINNED_INDIC_R1_DESCRIPTOR_DIGEST: &str =
        "df52182a2c3429dbd69a445c36233221bf2ae1508216779c2d600b497026edb2";

    #[test]
    fn compiled_catalog_preserves_indic_descriptor_digest_and_loads_pathumma_thai() {
        let catalog = SpeechPackCatalog::compiled().expect("compiled catalog valid");
        let indic = catalog
            .family(INDIC_600M_EXT2_FAMILY_ID)
            .expect("indic family present");
        assert_eq!(
            indic.descriptor_digest(),
            PINNED_INDIC_R1_DESCRIPTOR_DIGEST,
            "adding optional transducer fields must not shift indic-600m-ext2-r1 descriptor_digest"
        );
        // Verify Indic ProfileDescriptor serialization omits decoder_member / joiner_member keys.
        let profile_json = serde_json::to_string(&indic.profiles[0]).unwrap();
        assert!(!profile_json.contains("decoder_member"));
        assert!(!profile_json.contains("joiner_member"));

        let thai = catalog
            .family(PATHUMMA_0_6B_EXT2_FAMILY_ID)
            .expect("pathumma thai family present");
        assert_eq!(thai.adapter, AdapterKind::SherpaNemoTransducerV1);
        assert_eq!(thai.helper_protocol, HelperProtocol::SpeechWorkerV1);
        assert_eq!(thai.sample_rate_hz, 16_000);
        assert_eq!(thai.max_window_samples, 480_000);
        assert_eq!(thai.expected_vocab_size, Some(2048));
        assert_eq!(thai.expected_subsampling_factor, Some(8));
        assert_eq!(thai.model_bytes(), 693_581_411);
        assert_eq!(thai.notices_bytes(), 2193);
        assert_eq!(thai.members.len(), 6);
        let profile = thai
            .profile_for_demand(PATHUMMA_0_6B_EXT2_R1_TH_PROFILE_ID, "th")
            .expect("thai profile present");
        assert_eq!(profile.graph_member, "encoder.int8.onnx");
        assert_eq!(profile.decoder_member.as_deref(), Some("decoder.onnx"));
        assert_eq!(profile.joiner_member.as_deref(), Some("joiner.onnx"));
        assert!(SpeechPackCatalog::embedded_notice_bytes(PATHUMMA_0_6B_EXT2_FAMILY_ID).is_some());
        assert!(SpeechPackCatalog::embedded_notice_bytes(INDIC_600M_EXT2_FAMILY_ID).is_some());
        assert!(SpeechPackCatalog::embedded_notice_bytes("unknown-family").is_none());
    }

    #[test]
    fn transducer_and_ctc_catalog_role_invariants_fail_closed() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        let indic = catalog.family(INDIC_600M_EXT2_FAMILY_ID).unwrap().clone();
        let thai = catalog
            .family(PATHUMMA_0_6B_EXT2_FAMILY_ID)
            .unwrap()
            .clone();

        // CTC profile with decoder_member fails closed.
        let mut ctc_with_dec = indic.clone();
        ctc_with_dec.profiles[0].decoder_member = Some("te.int8.onnx".to_owned());
        assert!(ctc_with_dec.validate().is_err());

        // CTC family declaring encoder_graph member fails closed.
        let mut ctc_with_enc_role = indic;
        ctc_with_enc_role.members[1].role = MemberRole::EncoderGraph;
        assert!(ctc_with_enc_role.validate().is_err());

        // Transducer missing decoder_member fails closed.
        let mut th_no_dec = thai.clone();
        th_no_dec.profiles[0].decoder_member = None;
        assert!(th_no_dec.validate().is_err());

        // Transducer missing joiner_member fails closed.
        let mut th_no_joi = thai.clone();
        th_no_joi.profiles[0].joiner_member = None;
        assert!(th_no_joi.validate().is_err());

        // Transducer pointing decoder_member at joiner_graph member fails closed.
        let mut th_swapped = thai.clone();
        th_swapped.profiles[0].decoder_member = Some("joiner.onnx".to_owned());
        assert!(th_swapped.validate().is_err());

        // Transducer declaring CTC model_graph role fails closed.
        let mut th_ctc_role = thai.clone();
        th_ctc_role.members[1].role = MemberRole::ModelGraph;
        assert!(th_ctc_role.validate().is_err());

        // Duplicate tokenizer, duplicate weights, bad sample_rate_hz, oversize window, and
        // control characters in filenames all fail closed at catalog validation time.
        let mut th_dup_tok = thai.clone();
        let mut extra_tok = th_dup_tok
            .members
            .iter()
            .find(|m| m.role == MemberRole::Tokenizer)
            .unwrap()
            .clone();
        extra_tok.filename = "tokens2.txt".to_owned();
        extra_tok.origin_key = "assets/speech-pathumma-0.6b-ext2/r1/tokens2.txt".to_owned();
        th_dup_tok.members.push(extra_tok);
        assert!(th_dup_tok.validate().is_err());

        let mut th_dup_weights = thai.clone();
        let mut extra_w = th_dup_weights
            .members
            .iter()
            .find(|m| m.role == MemberRole::Weights)
            .unwrap()
            .clone();
        extra_w.filename = "weights2.bin".to_owned();
        extra_w.origin_key = "assets/speech-pathumma-0.6b-ext2/r1/weights2.bin".to_owned();
        th_dup_weights.members.push(extra_w);
        assert!(th_dup_weights.validate().is_err());

        let mut th_bad_rate = thai.clone();
        th_bad_rate.sample_rate_hz = 8_000;
        assert!(th_bad_rate.validate().is_err());

        let mut th_bad_win = thai.clone();
        th_bad_win.max_window_samples = 480_001;
        assert!(th_bad_win.validate().is_err());

        assert!(!is_safe_flat_filename("bad\x07name.onnx"));
        assert!(!is_safe_flat_filename(&"a".repeat(256)));
    }
}

#[cfg(test)]
mod core_ml_catalog_tests {
    use super::*;

    fn family() -> FamilyDescriptor {
        SpeechPackCatalog::compiled()
            .unwrap()
            .family(COHERE_NANO_COREML_FAMILY_ID)
            .unwrap()
            .clone()
    }

    #[test]
    fn each_shared_pack_serves_all_of_coheres_languages() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        for (family_id, prefix) in [
            (COHERE_NANO_COREML_FAMILY_ID, "cohere-nano-coreml"),
            (COHERE_NANO_EXT_FAMILY_ID, "cohere-nano-ext-r1"),
        ] {
            let family = catalog.family(family_id).unwrap();
            let served: Vec<&str> = family
                .profiles
                .iter()
                .map(|profile| profile.language_tag.as_str())
                .collect();
            assert_eq!(
                served,
                [
                    "ar", "de", "el", "en-US", "es-419", "fr", "it", "ko", "nl", "pl", "pt", "vi"
                ],
                "{family_id}"
            );
            for tag in served {
                assert!(
                    family
                        .profile_for_demand(&format!("{prefix}-{tag}"), tag)
                        .is_some(),
                    "{family_id} {tag}"
                );
            }
        }
        let family = family();
        assert_eq!(family.total_member_bytes(), 509_944_000);
        assert_eq!(family.max_window_samples, 320_000);
        let generation = family.to_artifact_generation().unwrap();
        assert_eq!(generation.files.len(), 22);
    }

    #[test]
    fn a_language_without_a_name_for_the_model_is_refused() {
        for (tag, name) in [
            ("en-US", "en"),
            ("es-419", "es"),
            ("ar", "ar"),
            ("pt", "pt"),
        ] {
            assert_eq!(cohere_language_tag(tag), Some(name));
        }
        // Cohere has Japanese and Chinese too, but other packs serve those.
        for other in [
            "ja", "zh-Hans", "en", "es", "en-GB", "AR", "ar-EG", "th", "",
        ] {
            assert_eq!(cohere_language_tag(other), None, "{other:?}");
        }
        let catalog = SpeechPackCatalog::compiled().unwrap();
        for (family_id, refused) in [
            (COHERE_NANO_COREML_FAMILY_ID, "ja"),
            (COHERE_NANO_EXT_FAMILY_ID, "ja"),
            // Its token file would have the helper write Korean.
            (KO_NANO_EXT_FAMILY_ID, "ar"),
            (VI_NANO_EXT_FAMILY_ID, "ar"),
        ] {
            let mut family = catalog.family(family_id).unwrap().clone();
            family.profiles.truncate(1);
            family.profiles[0].language_tag = refused.to_owned();
            assert!(family.validate().is_err(), "{family_id} {refused}");
        }
    }

    /// Journals are on these packs. A different digest would have each of them replace its pack.
    #[test]
    fn released_packs_keep_their_digests() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        for (family_id, digest) in [
            (
                INDIC_600M_EXT2_FAMILY_ID,
                "df52182a2c3429dbd69a445c36233221bf2ae1508216779c2d600b497026edb2",
            ),
            (
                JA_HAAS_FAMILY_ID,
                "575d026adf5b8f8738f3e696b3cd1fa290d76b325bb4fc80bfff33aaabe2a65a",
            ),
            (
                KO_NANO_EXT_FAMILY_ID,
                "1c974c31c835b2a62ac577a489febc5fdd846cebe550feecc618c87b93c177f8",
            ),
            (
                NARA_SAR_EXT2_FAMILY_ID,
                "5766b6426830d4f3a1bd4f44fb5b0b1e24e605249247e3fdb48e349d22d34fea",
            ),
            (
                PATHUMMA_0_6B_EXT2_FAMILY_ID,
                "ccdb435cc1744f6f8ddfa2d7c539d331a70666c84580614857d14ee96e2d7827",
            ),
            (
                PERKUTUT_0_6B_EXT2_FAMILY_ID,
                "9ef46bcdeb4ae9d0dc01c381fcf24793da00acfe7cd6875632c13cba923bde25",
            ),
            (
                VI_NANO_EXT_FAMILY_ID,
                "f8d4d578dab7a5cf3f250772ed8ce6c6a7e67b021b905f68aef066a8a94ac1af",
            ),
            (
                X_ASR_ZH_EN_EXT2_FAMILY_ID,
                "c876190086f701fe12352c71278acf82edbd3233797b97f959ed8985fdf38724",
            ),
        ] {
            assert_eq!(
                catalog.family(family_id).unwrap().descriptor_digest(),
                digest,
                "{family_id}"
            );
        }
    }

    /// A language added to a shared model must leave everyone who has it on the same files.
    #[test]
    fn the_languages_of_a_shared_model_are_not_part_of_its_digest() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        for (family_id, digest) in [
            (
                COHERE_NANO_COREML_FAMILY_ID,
                "304c37d0e0f79d55e689aec76c85cbd5dcf410214762a2cd277bd24254f07347",
            ),
            (
                COHERE_NANO_EXT_FAMILY_ID,
                "db47bf43b5505772a9ea7fd2d9cf947c9cb948638a0cf75d2b11595ba08c2b72",
            ),
        ] {
            let family = catalog.family(family_id).unwrap();
            assert_eq!(family.descriptor_digest(), digest, "{family_id}");

            let mut one_language = family.clone();
            one_language.profiles.truncate(1);
            one_language.validate().unwrap();
            assert_eq!(one_language.descriptor_digest(), digest, "{family_id}");

            let mut other_file = family.clone();
            other_file.members[0].sha256 = "0".repeat(64);
            assert_ne!(other_file.descriptor_digest(), digest, "{family_id}");
        }

        // The packs this model came in before each have files of their own.
        let mut korean = catalog.family(KO_NANO_EXT_FAMILY_ID).unwrap().clone();
        let digest = korean.descriptor_digest();
        korean.profiles[0].profile_id.push('x');
        assert_ne!(korean.descriptor_digest(), digest);
    }

    /// A journal on either pack this one replaced already has its model on disk, so the shared
    /// files have to stay the same files, by name as well as content. The Core ML pack shares
    /// none of them: a Mac has nothing to build it from.
    #[test]
    fn the_shared_pack_is_the_korean_packs_files_and_none_of_the_core_ml_ones() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        let files = |family_id: &str| -> BTreeSet<(String, String, u64)> {
            let family = catalog.family(family_id).unwrap();
            let files = family
                .members
                .iter()
                .filter(|m| m.role != MemberRole::Notice);
            files
                .map(|m| (m.filename.clone(), m.sha256.clone(), m.size_bytes))
                .collect()
        };
        let shared = files(COHERE_NANO_EXT_FAMILY_ID);
        assert_eq!(shared.len(), 5);
        assert_eq!(shared, files(KO_NANO_EXT_FAMILY_ID));
        let differs: Vec<_> = shared
            .difference(&files(VI_NANO_EXT_FAMILY_ID))
            .map(|(name, ..)| name.clone())
            .collect();
        assert_eq!(differs, ["tokens.txt"]);
        assert!(shared.is_disjoint(&files(COHERE_NANO_COREML_FAMILY_ID)));
    }

    /// The pack carries no notice file, so the compiled one has to be the text the
    /// package's own notices give.
    #[test]
    fn the_compiled_notice_is_the_packages_notice() {
        let notice = std::str::from_utf8(
            SpeechPackCatalog::embedded_notice_bytes(COHERE_NANO_COREML_FAMILY_ID).unwrap(),
        )
        .unwrap();
        assert!(notice.contains(&family().revision));
        assert!(include_str!("../../../../THIRD_PARTY_NOTICES.md").contains(notice));
    }

    #[test]
    fn core_ml_and_onnx_shapes_do_not_mix() {
        type Damage = fn(&mut FamilyDescriptor);
        let cases: [(&str, Damage); 8] = [
            ("path out of the pack", |f| {
                f.members[1].filename = "../x".to_owned()
            }),
            ("onnx helper", |f| {
                f.helper_protocol = HelperProtocol::SpeechWorkerV1
            }),
            ("onnx role", |f| {
                f.members[1].role = MemberRole::EncoderGraph
            }),
            ("no alignment vocabulary", |f| {
                f.members.retain(|m| m.role != MemberRole::Alignment)
            }),
            ("undeclared graph", |f| {
                f.profiles[0].graph_member = "missing".to_owned()
            }),
            ("another language", |f| {
                f.profiles[0].language_tag = "th".to_owned()
            }),
            ("decoder member", |f| {
                f.profiles[0].decoder_member = Some(f.profiles[0].graph_member.clone())
            }),
            ("long window", |f| f.max_window_samples = 320_001),
        ];
        for (name, damage) in cases {
            let mut family = family();
            damage(&mut family);
            assert!(family.validate().is_err(), "{name}");
        }

        let mut onnx = SpeechPackCatalog::compiled()
            .unwrap()
            .family(KO_NANO_EXT_FAMILY_ID)
            .unwrap()
            .clone();
        onnx.members[0].filename = "nested/encoder.onnx".to_owned();
        onnx.members[0].origin_key =
            format!("assets/{}/{}/nested/encoder.onnx", onnx.unit, onnx.revision);
        assert!(onnx.validate().is_err());
    }
}

#[cfg(test)]
mod mandarin_catalog_tests {
    use super::*;
    use crate::installer::{HostSpeechPackConfig, HostSpeechPackManager};
    use crate::paths::SpeechPackPaths;
    use crate::types::{JournalScope, NoticeSource, PackDemand};

    const PINNED_INDIC_R1_DESCRIPTOR_DIGEST: &str =
        "df52182a2c3429dbd69a445c36233221bf2ae1508216779c2d600b497026edb2";
    const PINNED_PATHUMMA_R1_DESCRIPTOR_DIGEST: &str =
        "ccdb435cc1744f6f8ddfa2d7c539d331a70666c84580614857d14ee96e2d7827";
    const PINNED_X_ASR_ZH_R1_DESCRIPTOR_DIGEST: &str =
        "c876190086f701fe12352c71278acf82edbd3233797b97f959ed8985fdf38724";
    const PINNED_X_ASR_NOTICE_SHA256: &str =
        "5a8ca6a0f1e541d7aa5a74d0a5f1fba4956044d8e7371f5729ea6eeba792c640";

    #[test]
    fn compiled_catalog_preserves_indic_and_thai_digests_and_loads_mandarin_x_asr() {
        let catalog = SpeechPackCatalog::compiled().expect("compiled catalog valid");
        assert_eq!(
            catalog
                .family(INDIC_600M_EXT2_FAMILY_ID)
                .expect("indic")
                .descriptor_digest(),
            PINNED_INDIC_R1_DESCRIPTOR_DIGEST
        );
        assert_eq!(
            catalog
                .family(PATHUMMA_0_6B_EXT2_FAMILY_ID)
                .expect("pathumma")
                .descriptor_digest(),
            PINNED_PATHUMMA_R1_DESCRIPTOR_DIGEST
        );

        let zh = catalog
            .family(X_ASR_ZH_EN_EXT2_FAMILY_ID)
            .expect("x-asr-zh-en family present");
        assert_eq!(zh.descriptor_digest(), PINNED_X_ASR_ZH_R1_DESCRIPTOR_DIGEST);
        assert_eq!(zh.adapter, AdapterKind::SherpaZipformerTransducerV1);
        assert_eq!(zh.helper_protocol, HelperProtocol::SpeechWorkerV1);
        assert_eq!(zh.sample_rate_hz, 16_000);
        assert_eq!(zh.max_window_samples, 480_000);
        assert_eq!(zh.expected_vocab_size, Some(5000));
        assert_eq!(zh.expected_subsampling_factor, None);
        assert_eq!(zh.model_bytes(), 175_024_009);
        assert_eq!(zh.notices_bytes(), 12_849);
        assert_eq!(zh.total_member_bytes(), 175_036_858);
        assert_eq!(zh.members.len(), 6);
        let profile = zh
            .profile_for_demand(X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID, "zh-Hans")
            .expect("zh-Hans profile present");
        assert_eq!(profile.graph_member, "encoder.int8.onnx");
        assert_eq!(profile.decoder_member.as_deref(), Some("decoder.onnx"));
        assert_eq!(profile.joiner_member.as_deref(), Some("joiner.int8.onnx"));

        let embedded = SpeechPackCatalog::embedded_notice_bytes(X_ASR_ZH_EN_EXT2_FAMILY_ID)
            .expect("embedded Mandarin NOTICE.txt present");
        assert_eq!(embedded.len(), 12_849);
        assert_eq!(
            format!("{:x}", Sha256::digest(embedded)),
            PINNED_X_ASR_NOTICE_SHA256
        );

        // Fail-closed validation on Mandarin transducer mutations.
        let mut no_joiner = zh.clone();
        no_joiner.profiles[0].joiner_member = None;
        assert!(no_joiner.validate().is_err());

        let mut ctc_member = zh.clone();
        ctc_member.members[1].role = MemberRole::ModelGraph;
        assert!(ctc_member.validate().is_err());
    }

    #[test]
    fn mandarin_offline_catalog_embedded_notice_reads_without_network() {
        let host = tempfile::tempdir().expect("tempdir");
        let journal_dir = host.path().join("journal");
        std::fs::create_dir_all(&journal_dir).expect("journal dir");
        let paths = SpeechPackPaths::new(host.path().join("cache"), host.path().join("state"));
        let scope =
            JournalScope::from_journal_path("test-install", &journal_dir).expect("journal scope");
        let mgr = HostSpeechPackManager::new(HostSpeechPackConfig::new(
            paths,
            scope,
            SpeechPackCatalog::compiled().expect("compiled"),
        ));
        let demand = PackDemand::new(
            "zh-Hans",
            X_ASR_ZH_EN_EXT2_FAMILY_ID,
            X_ASR_ZH_EN_EXT2_R1_ZH_HANS_PROFILE_ID,
        );
        let doc = mgr
            .read_notices(&demand)
            .expect("offline embedded notice available");
        assert_eq!(doc.source, NoticeSource::CatalogEmbedded);
        assert_eq!(doc.text.len(), 12_849);
        assert_eq!(
            format!("{:x}", Sha256::digest(doc.text.as_bytes())),
            PINNED_X_ASR_NOTICE_SHA256
        );
        assert!(doc.text.contains("Apache License"));
        assert!(doc.text.contains("encoder.int8.weights"));
    }
}

#[cfg(test)]
mod burmese_catalog_tests {
    use super::*;

    const PINNED_INDIC_R1_DESCRIPTOR_DIGEST: &str =
        "df52182a2c3429dbd69a445c36233221bf2ae1508216779c2d600b497026edb2";
    const PINNED_PATHUMMA_R1_DESCRIPTOR_DIGEST: &str =
        "ccdb435cc1744f6f8ddfa2d7c539d331a70666c84580614857d14ee96e2d7827";
    const PINNED_X_ASR_ZH_R1_DESCRIPTOR_DIGEST: &str =
        "c876190086f701fe12352c71278acf82edbd3233797b97f959ed8985fdf38724";

    #[test]
    fn compiled_catalog_preserves_existing_digests_and_loads_nara_sar_burmese() {
        let catalog = SpeechPackCatalog::compiled().expect("compiled catalog valid");
        assert_eq!(
            catalog
                .family(INDIC_600M_EXT2_FAMILY_ID)
                .expect("indic family")
                .descriptor_digest(),
            PINNED_INDIC_R1_DESCRIPTOR_DIGEST,
            "adding Burmese must not shift indic-600m-ext2-r1 descriptor_digest"
        );
        assert_eq!(
            catalog
                .family(PATHUMMA_0_6B_EXT2_FAMILY_ID)
                .expect("pathumma family")
                .descriptor_digest(),
            PINNED_PATHUMMA_R1_DESCRIPTOR_DIGEST,
            "adding Burmese must not shift pathumma-0.6b-ext2-r1 descriptor_digest"
        );
        assert_eq!(
            catalog
                .family(X_ASR_ZH_EN_EXT2_FAMILY_ID)
                .expect("x-asr-zh-en family")
                .descriptor_digest(),
            PINNED_X_ASR_ZH_R1_DESCRIPTOR_DIGEST,
            "adding Burmese must not shift x-asr-zh-en-ext2-r1 descriptor_digest"
        );

        let burmese = catalog
            .family(NARA_SAR_EXT2_FAMILY_ID)
            .expect("nara-sar burmese family present");
        assert_eq!(burmese.adapter, AdapterKind::SherpaOmnilingualCtcV1);
        assert_eq!(burmese.helper_protocol, HelperProtocol::SpeechWorkerV1);
        assert_eq!(burmese.sample_rate_hz, 16_000);
        assert_eq!(burmese.max_window_samples, 160_000);
        assert_eq!(burmese.expected_vocab_size, Some(9865));
        assert_eq!(burmese.expected_subsampling_factor, None);
        assert_eq!(burmese.model_bytes(), 366_021_725);
        assert_eq!(burmese.notices_bytes(), 16_999);
        assert_eq!(burmese.total_member_bytes(), 366_038_724);
        assert_eq!(burmese.members.len(), 4);

        let profile = burmese
            .profile_for_demand(NARA_SAR_EXT2_R1_MY_PROFILE_ID, "my")
            .expect("burmese profile present");
        assert_eq!(profile.graph_member, "acoustic.int8.onnx");
        assert_eq!(profile.decoder_member, None);
        assert_eq!(profile.joiner_member, None);

        let embedded = SpeechPackCatalog::embedded_notice_bytes(NARA_SAR_EXT2_FAMILY_ID)
            .expect("embedded Burmese notice bytes");
        assert_eq!(embedded.len(), 16_999);
        assert_eq!(
            format!("{:x}", Sha256::digest(embedded)),
            "3124cacd0de7722b905f056cf40cfa00aabff92f8b342bc616dc3213e42eec6c"
        );
    }

    #[test]
    fn omnilingual_ctc_catalog_role_cardinality_negative_twins_fail_closed() {
        let catalog = SpeechPackCatalog::compiled().unwrap();
        let burmese = catalog.family(NARA_SAR_EXT2_FAMILY_ID).unwrap().clone();

        // Profile with decoder_member fails closed.
        let mut with_dec = burmese.clone();
        with_dec.profiles[0].decoder_member = Some("acoustic.int8.onnx".to_owned());
        assert!(with_dec.validate().is_err());

        // Profile with joiner_member fails closed.
        let mut with_joi = burmese.clone();
        with_joi.profiles[0].joiner_member = Some("acoustic.int8.onnx".to_owned());
        assert!(with_joi.validate().is_err());

        // Transducer graph member roles fail closed.
        for bad_role in [
            MemberRole::EncoderGraph,
            MemberRole::DecoderGraph,
            MemberRole::JoinerGraph,
        ] {
            let mut bad = burmese.clone();
            bad.members
                .iter_mut()
                .find(|m| m.role == MemberRole::ModelGraph)
                .unwrap()
                .role = bad_role;
            assert!(bad.validate().is_err(), "role {bad_role:?} must fail");
        }

        // Duplicate weights fails closed.
        let mut dup_weights = burmese.clone();
        let mut extra_w = dup_weights
            .members
            .iter()
            .find(|m| m.role == MemberRole::Weights)
            .unwrap()
            .clone();
        extra_w.filename = "extra.weights".to_owned();
        extra_w.origin_key = "assets/speech-nara-sar-ext2/r1/extra.weights".to_owned();
        dup_weights.members.push(extra_w);
        assert!(dup_weights.validate().is_err());

        // Over-10-second max_window_samples fails closed for omnilingual CTC.
        let mut over_10s = burmese.clone();
        over_10s.max_window_samples = 160_001;
        assert!(over_10s.validate().is_err());

        // Zero ModelGraph members fails closed.
        let mut no_graph = burmese;
        no_graph
            .members
            .retain(|m| m.role != MemberRole::ModelGraph);
        assert!(no_graph.validate().is_err());
    }
}
