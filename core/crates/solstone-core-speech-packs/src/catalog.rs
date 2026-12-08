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

/// Closed recognizer adapter enum admitted by compiled code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AdapterKind {
    #[serde(rename = "sherpa-nemo-ctc-v1")]
    SherpaNemoCtcV1,
}

/// Closed worker protocol enum admitted by compiled code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HelperProtocol {
    #[serde(rename = "speech-worker-v1")]
    SpeechWorkerV1,
}

/// Closed flat-file roles permitted inside a data-only speech pack generation.
///
/// Executable binaries and shared libraries are intentionally absent: writable
/// model storage never carries executable payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Weights,
    ModelGraph,
    Tokenizer,
    Notice,
}

/// Logical spoken-language profile backed by one shared physical family.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileDescriptor {
    pub profile_id: String,
    pub language_tag: String,
    pub graph_member: String,
}

/// One flat, content-addressed member inside a sealed speech pack generation.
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
        if self.sample_rate_hz == 0 || self.max_window_samples == 0 {
            return Err(CatalogError::Invalid(
                "sample_rate_hz and max_window_samples must be nonzero".to_owned(),
            ));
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
        let mut graph_members = BTreeSet::new();
        let mut has_notice = false;
        let mut has_tokenizer = false;

        let expected_key_prefix = format!("assets/{}/{}/", self.unit, self.revision);

        for member in &self.members {
            if !is_safe_flat_filename(&member.filename) {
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
                MemberRole::Tokenizer => has_tokenizer = true,
                MemberRole::ModelGraph => {
                    graph_members.insert(member.filename.as_str());
                }
                MemberRole::Weights => {}
            }
        }

        if !has_notice {
            return Err(CatalogError::Invalid(
                "family descriptor must include a NOTICE.txt notice member".to_owned(),
            ));
        }
        if !has_tokenizer {
            return Err(CatalogError::Invalid(
                "family descriptor must include a tokenizer member".to_owned(),
            ));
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
            if !graph_members.contains(profile.graph_member.as_str()) {
                return Err(CatalogError::Invalid(format!(
                    "profile {} references undeclared model_graph member {}",
                    profile.profile_id, profile.graph_member
                )));
            }
        }
        Ok(())
    }

    /// Deterministic lowercase 64-hex SHA-256 of the canonical sorted descriptor.
    #[must_use]
    pub fn descriptor_digest(&self) -> String {
        let mut profiles: Vec<&ProfileDescriptor> = self.profiles.iter().collect();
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

    /// Total bytes across all flat members (model + tokenizer + notices).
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
    /// pinning both the flat member inventory and the canonical descriptor identity.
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
        let mut generation = Generation::new(&self.unit, files)?;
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
    /// Load the compiled release catalog from the committed in-repo recipe and
    /// verify embedded `NOTICE.txt` byte/digest agreement.
    pub fn compiled() -> Result<Self, CatalogError> {
        let indic = FamilyDescriptor::from_toml_str(INDIC_600M_EXT2_R1_RECIPE_TOML)?;
        let notice_member = indic
            .members
            .iter()
            .find(|m| m.filename == "NOTICE.txt")
            .ok_or_else(|| CatalogError::Invalid("missing NOTICE.txt member".to_owned()))?;
        let embedded_len = INDIC_600M_EXT2_R1_NOTICE_BYTES.len() as u64;
        let embedded_sha = format!("{:x}", Sha256::digest(INDIC_600M_EXT2_R1_NOTICE_BYTES));
        if notice_member.size_bytes != embedded_len || notice_member.sha256 != embedded_sha {
            return Err(CatalogError::Invalid(format!(
                "committed NOTICE.txt ({embedded_len} B, {embedded_sha}) disagrees with recipe.toml ({} B, {})",
                notice_member.size_bytes, notice_member.sha256
            )));
        }
        Self::from_families(vec![indic])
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
        && !name.starts_with('.')
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':', '\0'])
        && name != ".."
        && !name.contains("..")
}

pub(crate) fn is_lower_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
