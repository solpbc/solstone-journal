// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Single-source-of-truth declarative regional OCR pack catalog loaded from
//! `core/screen-ocr-helper/packs.toml`.

use std::collections::BTreeSet;
use std::io;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_artifact_download::generation::{Generation, Member};
use solstone_core_journal_config::configured_language_from_config;
use thiserror::Error;

/// Canonical declarative OCR pack manifest shared with `solstone-screen-ocr-helper`.
pub const PACKS_TOML: &str = include_str!("../../../screen-ocr-helper/packs.toml");
const HELPER_RECIPE_TOML: &str = include_str!("../../../screen-ocr-helper/recipe.toml");

#[derive(Deserialize)]
struct RecipeScriptClassifier {
    models: RecipeModels,
}

#[derive(Deserialize)]
struct RecipeModels {
    script_classifier: RecipeScriptClassifierModel,
}

#[derive(Deserialize)]
struct RecipeScriptClassifierModel {
    classes: Vec<String>,
}

/// Canonical ordered script-class vocabulary declared in `core/screen-ocr-helper/recipe.toml`.
pub fn known_script_classes() -> Result<Vec<String>, CatalogError> {
    let parsed: RecipeScriptClassifier = toml_edit::de::from_str(HELPER_RECIPE_TOML)
        .map_err(|err| CatalogError::Invalid(format!("parse helper recipe.toml classes: {err}")))?;
    if parsed.models.script_classifier.classes.is_empty() {
        return Err(CatalogError::Invalid(
            "helper recipe.toml declares empty script_classifier.classes".into(),
        ));
    }
    Ok(parsed.models.script_classifier.classes)
}

const APACHE_2_0_BYTES: &[u8] = include_bytes!("../../../distribution/ocr-packs/Apache-2.0.txt");
const DEVANAGARI_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/devanagari-r1/NOTICE.txt");
const TE_R1_NOTICE: &[u8] = include_bytes!("../../../distribution/ocr-packs/te-r1/NOTICE.txt");
const BURMESE_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/burmese-r1/NOTICE.txt");
const VIETNAMESE_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/vietnamese-r1/NOTICE.txt");
const TH_R1_NOTICE: &[u8] = include_bytes!("../../../distribution/ocr-packs/th-r1/NOTICE.txt");
const ARABIC_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/arabic-r1/NOTICE.txt");
const KOREAN_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/korean-r1/NOTICE.txt");
const ESLAV_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/eslav-r1/NOTICE.txt");
const CYRILLIC_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/cyrillic-r1/NOTICE.txt");
const TA_R1_NOTICE: &[u8] = include_bytes!("../../../distribution/ocr-packs/ta-r1/NOTICE.txt");
const EL_R1_NOTICE: &[u8] = include_bytes!("../../../distribution/ocr-packs/el-r1/NOTICE.txt");
const JAPANESE_R1_NOTICE: &[u8] =
    include_bytes!("../../../distribution/ocr-packs/japanese-r1/NOTICE.txt");

/// Compiled-in canonical Apache-2.0 license text for pre-install offline attribution.
#[must_use]
pub fn embedded_apache_license_bytes() -> &'static [u8] {
    APACHE_2_0_BYTES
}

/// Compiled-in per-pack `NOTICE.txt` bytes for pre-install offline attribution.
#[must_use]
pub fn embedded_notice_bytes(pack_id: &str, revision: &str) -> Option<&'static [u8]> {
    match (pack_id, revision) {
        ("devanagari", "r1") => Some(DEVANAGARI_R1_NOTICE),
        ("te", "r1") => Some(TE_R1_NOTICE),
        ("th", "r1") => Some(TH_R1_NOTICE),
        ("burmese", "r1") => Some(BURMESE_R1_NOTICE),
        ("vietnamese", "r1") => Some(VIETNAMESE_R1_NOTICE),
        ("arabic", "r1") => Some(ARABIC_R1_NOTICE),
        ("korean", "r1") => Some(KOREAN_R1_NOTICE),
        ("eslav", "r1") => Some(ESLAV_R1_NOTICE),
        ("cyrillic", "r1") => Some(CYRILLIC_R1_NOTICE),
        ("ta", "r1") => Some(TA_R1_NOTICE),
        ("el", "r1") => Some(EL_R1_NOTICE),
        ("japanese", "r1") => Some(JAPANESE_R1_NOTICE),
        _ => None,
    }
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("failed to parse packs.toml: {0}")]
    Parse(String),
    #[error("invalid packs.toml: {0}")]
    Invalid(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrPackMemberKind {
    Recognizer,
    Dictionary,
    Notice,
    License,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrPackMember {
    pub kind: OcrPackMemberKind,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub origin_key: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OcrPackRoutingMode {
    #[default]
    WholeScreen,
    LineScript,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrPackDescriptor {
    pub pack_id: String,
    pub unit: String,
    pub revision: String,
    pub enabled: bool,
    pub routing_mode: OcrPackRoutingMode,
    pub route_scripts: Vec<String>,
    pub language_tags: Vec<String>,
    pub excluded_language_tags: Vec<String>,
    pub upstream_repo: String,
    pub upstream_revision: String,
    pub dictionary_source_filename: String,
    pub dictionary_source_sha256: String,
    pub dictionary_entries: usize,
    pub dictionary_final_newline: bool,
    pub recognizer: OcrPackMember,
    pub dictionary: OcrPackMember,
    pub notice: OcrPackMember,
    pub license: OcrPackMember,
}

impl OcrPackDescriptor {
    /// All four flat generation members in deterministic manifest order.
    #[must_use]
    pub fn members(&self) -> [&OcrPackMember; 4] {
        [
            &self.recognizer,
            &self.dictionary,
            &self.notice,
            &self.license,
        ]
    }

    /// Total pinned byte size across all four generation members.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.members()
            .into_iter()
            .fold(0_u64, |acc, m| acc.saturating_add(m.size_bytes))
    }

    /// Primary display BCP-47 tag for this pack (first declared `language_tags` entry).
    #[must_use]
    pub fn primary_language_tag(&self) -> &str {
        self.language_tags
            .first()
            .map(String::as_str)
            .unwrap_or(&self.pack_id)
    }

    /// Construct the content-addressed `Generation` descriptor for this pack.
    pub fn to_artifact_generation(&self) -> io::Result<Generation> {
        let files = self
            .members()
            .into_iter()
            .map(|m| Member {
                file: m.filename.clone(),
                sha256: m.sha256.clone(),
                size_bytes: m.size_bytes,
            })
            .collect();
        Generation::new(&self.unit, files)
    }

    /// Whether a raw BCP-47 language tag matches this pack's script-aware rules.
    #[must_use]
    pub fn matches_language_tag(&self, raw_tag: &str) -> bool {
        let tag = normalize_bcp47(raw_tag);
        if tag.is_empty() {
            return false;
        }
        if self
            .excluded_language_tags
            .iter()
            .any(|pattern| bcp47_prefix_matches(&normalize_bcp47(pattern), &tag))
        {
            return false;
        }
        self.language_tags
            .iter()
            .any(|pattern| bcp47_prefix_matches(&normalize_bcp47(pattern), &tag))
    }
}

/// Resolution of a BCP-47 language tag against the declarative OCR pack catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OcrPackResolution<'a> {
    /// Default bundled `PP-OCRv6_tiny` handles this language (or no pack applies).
    BundledDefault,
    /// An enabled regional pack handles this language on demand.
    ActivePack(&'a OcrPackDescriptor),
    /// A verified next-wave pack is registered in `packs.toml` as dormant (`enabled = false`).
    DormantPack(&'a OcrPackDescriptor),
}

/// Loaded, validated declarative OCR pack catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrPackCatalog {
    packs: Vec<OcrPackDescriptor>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    schema_version: u32,
    #[serde(rename = "pack")]
    packs: Vec<RawPack>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPack {
    pack_id: String,
    unit: String,
    revision: String,
    enabled: bool,
    #[serde(default)]
    routing_mode: OcrPackRoutingMode,
    #[serde(default)]
    route_scripts: Vec<String>,
    language_tags: Vec<String>,
    #[serde(default)]
    excluded_language_tags: Vec<String>,
    upstream_repo: String,
    upstream_revision: String,
    recognizer: RawFile,
    dictionary: RawDictionary,
    notice: RawFile,
    license: RawFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    filename: String,
    size_bytes: u64,
    sha256: String,
    origin_key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDictionary {
    filename: String,
    source_filename: String,
    source_sha256: String,
    size_bytes: u64,
    sha256: String,
    materialized_entries: usize,
    materialized_final_newline: bool,
    origin_key: String,
}

impl OcrPackCatalog {
    /// Load and validate the compiled-in `core/screen-ocr-helper/packs.toml`.
    pub fn load() -> Result<Self, CatalogError> {
        Self::from_toml(PACKS_TOML)
    }

    /// Parse and validate any declarative `packs.toml` source (used by tests to prove
    /// routing and management are fully data-driven).
    pub fn from_toml(raw: &str) -> Result<Self, CatalogError> {
        let parsed: RawManifest =
            toml_edit::de::from_str(raw).map_err(|err| CatalogError::Parse(err.to_string()))?;
        if parsed.schema_version != 1 {
            return Err(CatalogError::Invalid(format!(
                "unsupported packs.toml schema_version {}",
                parsed.schema_version
            )));
        }
        if parsed.packs.is_empty() {
            return Err(CatalogError::Invalid(
                "packs.toml must declare at least one pack".into(),
            ));
        }

        let valid_scripts = known_script_classes()?;
        let valid_script_set: BTreeSet<&str> = valid_scripts.iter().map(String::as_str).collect();

        let mut packs = Vec::with_capacity(parsed.packs.len());
        let mut pack_ids = BTreeSet::new();
        let mut units = BTreeSet::new();
        let mut origin_keys = BTreeSet::new();

        for raw_pack in parsed.packs {
            if !valid_slug(&raw_pack.pack_id) {
                return Err(CatalogError::Invalid(format!(
                    "invalid pack_id {:?}",
                    raw_pack.pack_id
                )));
            }
            if !pack_ids.insert(raw_pack.pack_id.clone()) {
                return Err(CatalogError::Invalid(format!(
                    "duplicate pack_id {:?}",
                    raw_pack.pack_id
                )));
            }
            let valid_source = if matches!(raw_pack.pack_id.as_str(), "burmese" | "vietnamese") {
                raw_pack.unit == format!("ocr-solstone-{}", raw_pack.pack_id)
                    && raw_pack.upstream_repo == format!("solpbc/solstone-ocr-{}", raw_pack.pack_id)
                    && raw_pack.dictionary.source_filename == "dictionary.txt"
                    && raw_pack.dictionary.source_sha256 == raw_pack.dictionary.sha256
            } else if raw_pack.pack_id == "japanese" {
                raw_pack.unit == "ocr-ppocrv6-japanese"
                    && raw_pack.upstream_repo == "PaddlePaddle/PP-OCRv6_small_rec_onnx"
                    && raw_pack.dictionary.source_filename == "inference.yml"
            } else {
                raw_pack.unit == format!("ocr-ppocrv5-{}", raw_pack.pack_id)
                    && raw_pack.upstream_repo.starts_with("PaddlePaddle/")
                    && raw_pack
                        .upstream_repo
                        .ends_with("_PP-OCRv5_mobile_rec_onnx")
                    && raw_pack.dictionary.source_filename == "inference.yml"
            };
            if !valid_source {
                return Err(CatalogError::Invalid(format!(
                    "inconsistent OCR pack source for {:?}",
                    raw_pack.pack_id
                )));
            }
            if !units.insert(raw_pack.unit.clone()) {
                return Err(CatalogError::Invalid(format!(
                    "invalid or duplicate unit {:?}",
                    raw_pack.unit
                )));
            }
            if !valid_revision(&raw_pack.revision) {
                return Err(CatalogError::Invalid(format!(
                    "invalid revision {:?} for pack {:?}",
                    raw_pack.revision, raw_pack.pack_id
                )));
            }
            if !valid_upstream_repo(&raw_pack.upstream_repo) {
                return Err(CatalogError::Invalid(format!(
                    "invalid upstream_repo {:?} for pack {:?}",
                    raw_pack.upstream_repo, raw_pack.pack_id
                )));
            }
            if !valid_hex(&raw_pack.upstream_revision, 40) {
                return Err(CatalogError::Invalid(format!(
                    "invalid upstream_revision {:?} for pack {:?}",
                    raw_pack.upstream_revision, raw_pack.pack_id
                )));
            }
            if raw_pack.language_tags.is_empty() {
                return Err(CatalogError::Invalid(format!(
                    "pack {:?} must declare at least one language tag",
                    raw_pack.pack_id
                )));
            }
            match raw_pack.routing_mode {
                OcrPackRoutingMode::WholeScreen => {
                    if !raw_pack.route_scripts.is_empty() {
                        return Err(CatalogError::Invalid(format!(
                            "whole_screen pack {:?} must not declare route_scripts",
                            raw_pack.pack_id
                        )));
                    }
                }
                OcrPackRoutingMode::LineScript => {
                    if raw_pack.route_scripts.is_empty() {
                        return Err(CatalogError::Invalid(format!(
                            "line_script pack {:?} must declare at least one route_script",
                            raw_pack.pack_id
                        )));
                    }
                    if !raw_pack
                        .route_scripts
                        .windows(2)
                        .all(|pair| pair[0] < pair[1])
                    {
                        return Err(CatalogError::Invalid(format!(
                            "line_script pack {:?} route_scripts must be strictly sorted and unique",
                            raw_pack.pack_id
                        )));
                    }
                    for script in &raw_pack.route_scripts {
                        if !valid_script_set.contains(script.as_str()) {
                            return Err(CatalogError::Invalid(format!(
                                "line_script pack {:?} declares unknown route_script {:?}",
                                raw_pack.pack_id, script
                            )));
                        }
                    }
                }
            }
            for tag in raw_pack
                .language_tags
                .iter()
                .chain(raw_pack.excluded_language_tags.iter())
            {
                if normalize_bcp47(tag).is_empty() {
                    return Err(CatalogError::Invalid(format!(
                        "pack {:?} has invalid BCP-47 tag {:?}",
                        raw_pack.pack_id, tag
                    )));
                }
            }

            let make_member = |kind: OcrPackMemberKind,
                               expected_filename: &str,
                               filename: String,
                               size_bytes: u64,
                               sha256: String,
                               origin_key: String,
                               origin_keys: &mut BTreeSet<String>|
             -> Result<OcrPackMember, CatalogError> {
                if filename != expected_filename {
                    return Err(CatalogError::Invalid(format!(
                        "pack {:?} expected filename {expected_filename:?}, got {filename:?}",
                        raw_pack.pack_id
                    )));
                }
                if size_bytes == 0 || !valid_hex(&sha256, 64) {
                    return Err(CatalogError::Invalid(format!(
                        "pack {:?} member {filename:?} has invalid size or sha256",
                        raw_pack.pack_id
                    )));
                }
                let expected_key = format!(
                    "assets/{}/{}/{}",
                    raw_pack.unit, raw_pack.revision, filename
                );
                if origin_key != expected_key {
                    return Err(CatalogError::Invalid(format!(
                        "pack {:?} origin_key {origin_key:?} must match {expected_key:?}",
                        raw_pack.pack_id
                    )));
                }
                if !origin_keys.insert(origin_key.clone()) {
                    return Err(CatalogError::Invalid(format!(
                        "duplicate origin_key {origin_key:?}"
                    )));
                }
                Ok(OcrPackMember {
                    kind,
                    filename,
                    size_bytes,
                    sha256,
                    origin_key,
                })
            };

            if !valid_hex(&raw_pack.dictionary.source_sha256, 64)
                || raw_pack.dictionary.materialized_entries == 0
                || !raw_pack.dictionary.materialized_final_newline
            {
                return Err(CatalogError::Invalid(format!(
                    "pack {:?} has invalid dictionary metadata",
                    raw_pack.pack_id
                )));
            }

            let recognizer = make_member(
                OcrPackMemberKind::Recognizer,
                "recognizer.onnx",
                raw_pack.recognizer.filename,
                raw_pack.recognizer.size_bytes,
                raw_pack.recognizer.sha256,
                raw_pack.recognizer.origin_key,
                &mut origin_keys,
            )?;
            let dictionary = make_member(
                OcrPackMemberKind::Dictionary,
                "dictionary.txt",
                raw_pack.dictionary.filename,
                raw_pack.dictionary.size_bytes,
                raw_pack.dictionary.sha256,
                raw_pack.dictionary.origin_key,
                &mut origin_keys,
            )?;
            let notice = make_member(
                OcrPackMemberKind::Notice,
                "NOTICE.txt",
                raw_pack.notice.filename,
                raw_pack.notice.size_bytes,
                raw_pack.notice.sha256,
                raw_pack.notice.origin_key,
                &mut origin_keys,
            )?;
            let license = make_member(
                OcrPackMemberKind::License,
                "Apache-2.0.txt",
                raw_pack.license.filename,
                raw_pack.license.size_bytes,
                raw_pack.license.sha256,
                raw_pack.license.origin_key,
                &mut origin_keys,
            )?;

            packs.push(OcrPackDescriptor {
                pack_id: raw_pack.pack_id,
                unit: raw_pack.unit,
                revision: raw_pack.revision,
                enabled: raw_pack.enabled,
                routing_mode: raw_pack.routing_mode,
                route_scripts: raw_pack.route_scripts,
                language_tags: raw_pack.language_tags,
                excluded_language_tags: raw_pack.excluded_language_tags,
                upstream_repo: raw_pack.upstream_repo,
                upstream_revision: raw_pack.upstream_revision,
                dictionary_source_filename: raw_pack.dictionary.source_filename,
                dictionary_source_sha256: raw_pack.dictionary.source_sha256,
                dictionary_entries: raw_pack.dictionary.materialized_entries,
                dictionary_final_newline: raw_pack.dictionary.materialized_final_newline,
                recognizer,
                dictionary,
                notice,
                license,
            });
        }

        // Verify disjoint BCP-47 language routing across packs.
        for (i, a) in packs.iter().enumerate() {
            for (j, b) in packs.iter().enumerate() {
                if i == j {
                    continue;
                }
                for tag in &a.language_tags {
                    if b.matches_language_tag(tag) {
                        return Err(CatalogError::Invalid(format!(
                            "BCP-47 tag {tag:?} in pack {:?} overlaps pack {:?}",
                            a.pack_id, b.pack_id
                        )));
                    }
                }
            }
        }

        Ok(Self { packs })
    }

    /// All declared packs (active and dormant).
    #[must_use]
    pub fn packs(&self) -> &[OcrPackDescriptor] {
        &self.packs
    }

    /// Only currently active (`enabled = true`) packs.
    pub fn active_packs(&self) -> impl Iterator<Item = &OcrPackDescriptor> {
        self.packs.iter().filter(|pack| pack.enabled)
    }

    /// Look up any pack (active or dormant) by exact `pack_id`.
    #[must_use]
    pub fn find_pack(&self, pack_id: &str) -> Option<&OcrPackDescriptor> {
        self.packs.iter().find(|pack| pack.pack_id == pack_id)
    }

    /// Look up an active (`enabled = true`) pack by exact `pack_id`.
    #[must_use]
    pub fn find_active_pack(&self, pack_id: &str) -> Option<&OcrPackDescriptor> {
        self.packs
            .iter()
            .find(|pack| pack.pack_id == pack_id && pack.enabled)
    }

    /// Look up an active pack by either exact `pack_id` or matching BCP-47 language tag.
    #[must_use]
    pub fn find_active_by_pack_or_language(
        &self,
        tag_or_pack_id: &str,
    ) -> Option<&OcrPackDescriptor> {
        let trimmed = tag_or_pack_id.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Some(pack) = self.find_active_pack(trimmed) {
            return Some(pack);
        }
        match self.resolve_language(trimmed) {
            OcrPackResolution::ActivePack(pack) => Some(pack),
            _ => None,
        }
    }

    /// Pure BCP-47 language tag resolution driven strictly by `packs.toml`.
    #[must_use]
    pub fn resolve_language(&self, raw_tag: &str) -> OcrPackResolution<'_> {
        for pack in &self.packs {
            if pack.matches_language_tag(raw_tag) {
                return if pack.enabled {
                    OcrPackResolution::ActivePack(pack)
                } else {
                    OcrPackResolution::DormantPack(pack)
                };
            }
        }
        OcrPackResolution::BundledDefault
    }

    /// Desktop runtime resolution keyed off `configured_language_from_config(config)`
    /// (keeps packaged interface locales including `my`, excludes un-packaged tags and `hi-Latn`).
    #[must_use]
    pub fn resolve_configured_journal_language(
        &self,
        config: &Map<String, Value>,
    ) -> Option<(&'static str, OcrPackResolution<'_>)> {
        let configured = configured_language_from_config(config)?;
        Some((configured, self.resolve_language(configured)))
    }
}

fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}

fn valid_revision(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn valid_upstream_repo(value: &str) -> bool {
    if value.contains("://") {
        return false;
    }
    let Some((owner, repo)) = value.split_once('/') else {
        return false;
    };
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return false;
    }
    let ok = |segment: &str| {
        !matches!(segment, "." | "..")
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    ok(owner) && ok(repo)
}

fn valid_hex(value: &str, expected_len: usize) -> bool {
    value.len() == expected_len
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn normalize_bcp47(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut subtags = Vec::new();
    for part in trimmed.split(['-', '_']) {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Vec::new();
        }
        subtags.push(part.to_ascii_lowercase());
    }
    subtags
}

fn bcp47_prefix_matches(pattern: &[String], candidate: &[String]) -> bool {
    !pattern.is_empty()
        && candidate.len() >= pattern.len()
        && candidate[..pattern.len()] == *pattern
}
