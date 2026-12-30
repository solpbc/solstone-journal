// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

pub const PACKS_TOML: &str = include_str!("../packs.toml");

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PacksManifest {
    pub schema_version: u32,
    #[serde(rename = "pack")]
    pub packs: Vec<PackEntry>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingMode {
    #[default]
    WholeScreen,
    LineScript,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackEntry {
    pub pack_id: String,
    pub unit: String,
    pub revision: String,
    pub enabled: bool,
    #[serde(default)]
    pub routing_mode: RoutingMode,
    #[serde(default)]
    pub route_scripts: Vec<String>,
    pub language_tags: Vec<String>,
    #[serde(default)]
    pub excluded_language_tags: Vec<String>,
    pub upstream_repo: String,
    pub upstream_revision: String,
    pub recognizer: PackFile,
    pub dictionary: PackDictionary,
    pub notice: PackFile,
    pub license: PackFile,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackFile {
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub origin_key: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackDictionary {
    pub filename: String,
    pub source_filename: String,
    pub source_sha256: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub materialized_entries: usize,
    pub materialized_final_newline: bool,
    pub origin_key: String,
}

impl PacksManifest {
    pub fn load() -> Result<Self, String> {
        Self::parse_and_validate(PACKS_TOML)
    }

    pub fn parse_and_validate(raw: &str) -> Result<Self, String> {
        let manifest: Self =
            toml::from_str(raw).map_err(|error| format!("parse packs.toml: {error}"))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported packs.toml schema_version {}",
                self.schema_version
            ));
        }
        if self.packs.is_empty() {
            return Err("packs.toml must declare at least one pack".into());
        }
        if !self.packs.iter().any(|pack| pack.enabled) {
            return Err("packs.toml must enable at least one pack".into());
        }

        let mut pack_ids = BTreeSet::new();
        let mut units = BTreeSet::new();
        let mut origin_keys = BTreeSet::new();

        for pack in &self.packs {
            if !valid_slug(&pack.pack_id) {
                return Err(format!("invalid pack_id {:?}", pack.pack_id));
            }
            if !pack_ids.insert(pack.pack_id.as_str()) {
                return Err(format!("duplicate pack_id {:?}", pack.pack_id));
            }
            let valid_source = if matches!(pack.pack_id.as_str(), "burmese" | "vietnamese") {
                pack.unit == format!("ocr-solstone-{}", pack.pack_id)
                    && pack.upstream_repo == format!("solpbc/solstone-ocr-{}", pack.pack_id)
                    && pack.dictionary.source_filename == "dictionary.txt"
                    && pack.dictionary.source_sha256 == pack.dictionary.sha256
            } else if pack.pack_id == "japanese" {
                pack.unit == "ocr-ppocrv6-japanese"
                    && pack.upstream_repo == "PaddlePaddle/PP-OCRv6_small_rec_onnx"
                    && pack.dictionary.source_filename == "inference.yml"
            } else {
                pack.unit == format!("ocr-ppocrv5-{}", pack.pack_id)
                    && pack.upstream_repo.starts_with("PaddlePaddle/")
                    && pack.upstream_repo.ends_with("_PP-OCRv5_mobile_rec_onnx")
                    && pack.dictionary.source_filename == "inference.yml"
            };
            if !valid_source {
                return Err(format!(
                    "inconsistent OCR pack source for {:?}",
                    pack.pack_id
                ));
            }
            if !units.insert(pack.unit.as_str()) {
                return Err(format!("duplicate unit {:?}", pack.unit));
            }
            if !valid_revision(&pack.revision) {
                return Err(format!(
                    "pack {:?} has invalid revision {:?}",
                    pack.pack_id, pack.revision
                ));
            }
            if !valid_upstream_repo(&pack.upstream_repo) {
                return Err(format!(
                    "pack {:?} has invalid upstream_repo {:?}",
                    pack.pack_id, pack.upstream_repo
                ));
            }
            if !valid_hex(&pack.upstream_revision, 40) {
                return Err(format!(
                    "pack {:?} has invalid 40-hex upstream_revision {:?}",
                    pack.pack_id, pack.upstream_revision
                ));
            }
            if pack.language_tags.is_empty() {
                return Err(format!(
                    "pack {:?} must declare at least one language_tag",
                    pack.pack_id
                ));
            }
            match pack.routing_mode {
                RoutingMode::WholeScreen => {
                    if !pack.route_scripts.is_empty() {
                        return Err(format!(
                            "whole_screen pack {:?} must not declare route_scripts",
                            pack.pack_id
                        ));
                    }
                }
                RoutingMode::LineScript => {
                    if pack.route_scripts.is_empty() {
                        return Err(format!(
                            "line_script pack {:?} must declare at least one route_script",
                            pack.pack_id
                        ));
                    }
                    if !pack.route_scripts.windows(2).all(|pair| pair[0] < pair[1]) {
                        return Err(format!(
                            "line_script pack {:?} route_scripts must be strictly sorted and unique",
                            pack.pack_id
                        ));
                    }
                    for script in &pack.route_scripts {
                        if !crate::classifier::is_known_script_class(script) {
                            return Err(format!(
                                "line_script pack {:?} declares unknown route_script {:?}",
                                pack.pack_id, script
                            ));
                        }
                    }
                }
            }
            for tag in pack
                .language_tags
                .iter()
                .chain(pack.excluded_language_tags.iter())
            {
                if normalize_bcp47(tag).is_empty() {
                    return Err(format!(
                        "pack {:?} has invalid BCP-47 tag {:?}",
                        pack.pack_id, tag
                    ));
                }
            }

            validate_pack_file(
                &pack.pack_id,
                &pack.unit,
                &pack.revision,
                &pack.recognizer,
                "recognizer.onnx",
                &mut origin_keys,
            )?;
            validate_pack_dictionary(
                &pack.pack_id,
                &pack.unit,
                &pack.revision,
                &pack.dictionary,
                &mut origin_keys,
            )?;
            validate_pack_file(
                &pack.pack_id,
                &pack.unit,
                &pack.revision,
                &pack.notice,
                "NOTICE.txt",
                &mut origin_keys,
            )?;
            validate_pack_file(
                &pack.pack_id,
                &pack.unit,
                &pack.revision,
                &pack.license,
                "Apache-2.0.txt",
                &mut origin_keys,
            )?;
        }

        // Verify disjoint BCP-47 routing across packs.
        for (i, pack_a) in self.packs.iter().enumerate() {
            for (j, pack_b) in self.packs.iter().enumerate() {
                if i == j {
                    continue;
                }
                for tag in &pack_a.language_tags {
                    if pack_b.matches_language_tag(tag) {
                        return Err(format!(
                            "BCP-47 tag {:?} from pack {:?} also matches pack {:?}",
                            tag, pack_a.pack_id, pack_b.pack_id
                        ));
                    }
                }
            }
        }

        Ok(())
    }

    pub fn find_active(&self, pack_id: &str) -> Option<&PackEntry> {
        self.packs
            .iter()
            .find(|pack| pack.pack_id == pack_id && pack.enabled)
    }
}

impl PackEntry {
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

fn validate_pack_file<'a>(
    pack_id: &str,
    unit: &str,
    revision: &str,
    file: &'a PackFile,
    expected_filename: &str,
    origin_keys: &mut BTreeSet<&'a str>,
) -> Result<(), String> {
    if file.filename != expected_filename {
        return Err(format!(
            "pack {pack_id:?} member filename {:?} must be {expected_filename:?}",
            file.filename
        ));
    }
    if file.size_bytes == 0 {
        return Err(format!(
            "pack {pack_id:?} member {expected_filename:?} must have non-zero size_bytes"
        ));
    }
    if !valid_hex(&file.sha256, 64) {
        return Err(format!(
            "pack {pack_id:?} member {expected_filename:?} has invalid sha256 {:?}",
            file.sha256
        ));
    }
    let expected_origin_key = format!("assets/{unit}/{revision}/{expected_filename}");
    if file.origin_key != expected_origin_key {
        return Err(format!(
            "pack {pack_id:?} member {expected_filename:?} origin_key {:?} must match {expected_origin_key:?}",
            file.origin_key
        ));
    }
    if !origin_keys.insert(file.origin_key.as_str()) {
        return Err(format!("duplicate origin_key {:?}", file.origin_key));
    }
    Ok(())
}

fn validate_pack_dictionary<'a>(
    pack_id: &str,
    unit: &str,
    revision: &str,
    dict: &'a PackDictionary,
    origin_keys: &mut BTreeSet<&'a str>,
) -> Result<(), String> {
    if dict.filename != "dictionary.txt" {
        return Err(format!(
            "pack {pack_id:?} dictionary filename {:?} must be \"dictionary.txt\"",
            dict.filename
        ));
    }
    if !valid_hex(&dict.source_sha256, 64) {
        return Err(format!(
            "pack {pack_id:?} dictionary has invalid source_sha256 {:?}",
            dict.source_sha256
        ));
    }
    if dict.size_bytes == 0 {
        return Err(format!(
            "pack {pack_id:?} dictionary must have non-zero size_bytes"
        ));
    }
    if !valid_hex(&dict.sha256, 64) {
        return Err(format!(
            "pack {pack_id:?} dictionary has invalid sha256 {:?}",
            dict.sha256
        ));
    }
    if dict.materialized_entries == 0 || !dict.materialized_final_newline {
        return Err(format!(
            "pack {pack_id:?} dictionary must have non-zero materialized_entries and final newline"
        ));
    }
    let expected_origin_key = format!("assets/{unit}/{revision}/dictionary.txt");
    if dict.origin_key != expected_origin_key {
        return Err(format!(
            "pack {pack_id:?} dictionary origin_key {:?} must match {expected_origin_key:?}",
            dict.origin_key
        ));
    }
    if !origin_keys.insert(dict.origin_key.as_str()) {
        return Err(format!("duplicate origin_key {:?}", dict.origin_key));
    }
    Ok(())
}

fn valid_slug(value: &str) -> bool {
    !value.is_empty()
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
    let segment_ok = |segment: &str| {
        !matches!(segment, "." | "..")
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    segment_ok(owner) && segment_ok(repo)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_packs_manifest_satisfies_structural_invariants() {
        let manifest = PacksManifest::load().expect("packs.toml should parse and validate");
        assert_eq!(manifest.schema_version, 1);
        assert!(
            manifest.packs.iter().any(|pack| pack.enabled),
            "at least one pack must be enabled"
        );
        for pack in &manifest.packs {
            assert_eq!(
                pack.recognizer.origin_key,
                format!("assets/{}/{}/recognizer.onnx", pack.unit, pack.revision)
            );
            assert_eq!(
                pack.dictionary.origin_key,
                format!("assets/{}/{}/dictionary.txt", pack.unit, pack.revision)
            );
            assert_eq!(
                pack.notice.origin_key,
                format!("assets/{}/{}/NOTICE.txt", pack.unit, pack.revision)
            );
            assert_eq!(
                pack.license.origin_key,
                format!("assets/{}/{}/Apache-2.0.txt", pack.unit, pack.revision)
            );
            assert!(
                !pack.upstream_repo.contains("://") && pack.upstream_repo.contains('/'),
                "upstream_repo must use canonical owner/repo form"
            );
        }
    }

    #[test]
    fn rejects_cross_family_and_dictionary_substitution() {
        let manifest = PACKS_TOML;
        for (old, new) in [
            ("ocr-solstone-burmese", "ocr-ppocrv5-burmese"),
            ("ocr-solstone-vietnamese", "ocr-solstone-unused"),
            (
                "solpbc/solstone-ocr-vietnamese",
                "solpbc/solstone-ocr-burmese",
            ),
            ("ocr-ppocrv6-japanese", "ocr-ppocrv5-japanese"),
            ("ocr-ppocrv5-th", "ocr-ppocrv6-th"),
            ("solpbc/solstone-ocr-burmese", "PaddlePaddle/other"),
            (
                "PaddlePaddle/PP-OCRv6_small_rec_onnx",
                "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
            ),
            (
                "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
                "PaddlePaddle/PP-OCRv6_small_rec_onnx",
            ),
            (
                "PaddlePaddle/th_PP-OCRv5_mobile_rec_onnx",
                "solpbc/solstone-ocr-burmese",
            ),
            (
                "source_filename = \"dictionary.txt\"",
                "source_filename = \"inference.yml\"",
            ),
            (
                "source_filename = \"inference.yml\"",
                "source_filename = \"dictionary.txt\"",
            ),
        ] {
            let changed = manifest.replace(old, new);
            assert_ne!(manifest, changed);
            assert!(
                PacksManifest::parse_and_validate(&changed).is_err(),
                "{old} -> {new}"
            );
        }
        let mut bad_digest = PacksManifest::load().unwrap();
        let pack = bad_digest
            .packs
            .iter_mut()
            .find(|pack| pack.pack_id == "burmese")
            .unwrap();
        pack.dictionary
            .source_sha256
            .clone_from(&pack.recognizer.sha256);
        assert!(bad_digest.validate().is_err());

        // Isolate dictionary.source_filename mutation on japanese alone so earlier
        // packs do not short-circuit validation before reaching the japanese arm.
        let mut bad_ja_dict = PacksManifest::load().unwrap();
        assert!(bad_ja_dict.find_active("japanese").is_some());
        assert!(bad_ja_dict.find_active("arabic").is_none());
        let ja = bad_ja_dict
            .packs
            .iter_mut()
            .find(|pack| pack.pack_id == "japanese")
            .expect("japanese pack declared");
        ja.dictionary.source_filename = "dictionary.txt".into();
        assert!(bad_ja_dict.validate().is_err());
    }

    #[test]
    fn packs_manifest_rejects_malformed_and_drifted_fixtures() {
        let base = PacksManifest::load().unwrap();

        let mut bad_schema = base.clone();
        bad_schema.schema_version = 2;
        assert!(bad_schema.validate().is_err());

        let mut none_enabled = base.clone();
        for pack in &mut none_enabled.packs {
            pack.enabled = false;
        }
        assert!(none_enabled.validate().is_err());

        let mut bad_unit = base.clone();
        bad_unit.packs[0].unit = "ocr-hi".into();
        assert!(bad_unit.validate().is_err());

        let mut bad_origin_key = base.clone();
        bad_origin_key.packs[0].recognizer.origin_key = "ocr/hi/recognizer.onnx".into();
        assert!(bad_origin_key.validate().is_err());

        let mut bad_repo = base.clone();
        bad_repo.packs[0].upstream_repo =
            format!("https://huggingface.co/{}", bad_repo.packs[0].upstream_repo);
        assert!(bad_repo.validate().is_err());

        let mut bad_digest = base.clone();
        bad_digest.packs[0].recognizer.sha256 = "not-hex".into();
        assert!(bad_digest.validate().is_err());

        let mut zero_size = base.clone();
        zero_size.packs[0].notice.size_bytes = 0;
        assert!(zero_size.validate().is_err());

        let mut no_newline = base.clone();
        no_newline.packs[0].dictionary.materialized_final_newline = false;
        assert!(no_newline.validate().is_err());

        let mut duplicate_id = base.clone();
        let copy = duplicate_id.packs[0].clone();
        duplicate_id.packs.push(copy);
        assert!(duplicate_id.validate().is_err());

        let mut overlapping_tags = base.clone();
        overlapping_tags.packs[1].language_tags.push("hi-IN".into());
        assert!(overlapping_tags.validate().is_err());
    }

    #[test]
    fn pack_bcp47_matching_respects_script_exclusions() {
        let manifest = PacksManifest::load().unwrap();
        let cyrillic = manifest
            .packs
            .iter()
            .find(|pack| pack.pack_id == "cyrillic")
            .expect("cyrillic pack present");
        assert!(cyrillic.matches_language_tag("sr"));
        assert!(cyrillic.matches_language_tag("sr-RS"));
        assert!(cyrillic.matches_language_tag("sr_Cyrl_RS"));
        assert!(cyrillic.matches_language_tag("uz-Cyrl"));
        assert!(!cyrillic.matches_language_tag("sr-Latn"));
        assert!(!cyrillic.matches_language_tag("sr-Latn-RS"));
        assert!(!cyrillic.matches_language_tag("uz-Latn"));
        assert!(!cyrillic.matches_language_tag("uz"));
    }

    #[test]
    fn routing_mode_and_route_scripts_enforce_strict_invariants() {
        let mut valid = PacksManifest::load().unwrap();
        let ko = valid
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap();
        ko.routing_mode = RoutingMode::LineScript;
        ko.route_scripts = vec!["ko_hangul".into()];
        assert!(valid.validate().is_ok());

        let mut whole_with_scripts = PacksManifest::load().unwrap();
        whole_with_scripts.packs[0].route_scripts = vec!["devanagari".into()];
        assert!(whole_with_scripts.validate().is_err());

        let mut line_empty = valid.clone();
        line_empty
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap()
            .route_scripts
            .clear();
        assert!(line_empty.validate().is_err());

        let mut line_unsorted = valid.clone();
        line_unsorted
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap()
            .route_scripts = vec!["ko_hangul".into(), "ja_kana".into()];
        assert!(line_unsorted.validate().is_err());

        let mut line_dup = valid.clone();
        line_dup
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap()
            .route_scripts = vec!["ko_hangul".into(), "ko_hangul".into()];
        assert!(line_dup.validate().is_err());

        let mut line_unknown = valid;
        line_unknown
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap()
            .route_scripts = vec!["klingon".into()];
        assert!(line_unknown.validate().is_err());
    }
}
