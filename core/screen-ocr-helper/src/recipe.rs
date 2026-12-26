// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};

pub const RECIPE_TOML: &str = include_str!("../recipe.toml");

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub schema_version: u32,
    pub protocol_version: u16,
    pub source: SourceRecipe,
    pub settings: Settings,
    pub limits: Limits,
    pub models: Models,
    pub runtime: RuntimeRecipe,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRecipe {
    pub oar_git: String,
    pub oar_revision: String,
    pub oar_default_features: bool,
    pub oar_features: Vec<String>,
    pub ort_version: String,
    pub ort_features: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub cpu_only: bool,
    pub telemetry: bool,
    pub ort_intra_threads: usize,
    pub ort_inter_threads: usize,
    pub rayon_threads: usize,
    pub image_batch_size: usize,
    pub region_batch_size: usize,
    pub detector_score_threshold: f32,
    pub detector_box_threshold: f32,
    pub detector_unclip_ratio: f32,
    pub detector_max_candidates: usize,
    pub detector_limit_side_len: u32,
    pub detector_limit_type: String,
    pub detector_max_side_len: u32,
    pub recognizer_score_threshold: f32,
    pub script_classifier_input_height: u32,
    pub script_classifier_min_width: u32,
    pub script_classifier_max_width: u32,
    pub script_classifier_route_threshold: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub max_header_bytes: usize,
    pub max_png_bytes: usize,
    pub max_decoded_pixels: u64,
    pub max_dictionary_bytes: usize,
    pub max_regions: usize,
    pub max_response_bytes: usize,
    pub max_text_bytes: usize,
    pub max_geometry_points: usize,
    pub max_request_id_bytes: usize,
    pub max_diagnostic_bytes: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Models {
    pub detector: ModelAsset,
    pub recognizer: ModelAsset,
    pub dictionary: DictionaryAsset,
    pub script_classifier: RepoModelAsset,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelAsset {
    pub filename: String,
    pub url: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RepoModelAsset {
    pub filename: String,
    pub repo_path: String,
    pub sha256: String,
    pub output_name: String,
    pub classes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DictionaryAsset {
    pub filename: String,
    pub source_url: String,
    pub source_sha256: String,
    pub materialized_entries: usize,
    pub materialized_final_newline: bool,
    pub materialized_sha256: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RuntimeRecipe {
    pub version: String,
    pub linux_max_glibc: String,
    pub linux_build_lane: String,
    pub linux_x86_64: RuntimeArchive,
    pub macos_arm64: RuntimeArchive,
    pub linux_aarch64: RuntimeArchive,
    pub windows_x86_64: RuntimeArchive,
    pub windows_aarch64: RuntimeArchive,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RuntimeArchive {
    pub filename: String,
    pub url: Option<String>,
    pub sha256: String,
}

impl Recipe {
    pub fn load() -> Result<Self, toml::de::Error> {
        toml::from_str(RECIPE_TOML)
    }

    pub fn identity(&self) -> String {
        crate::protocol::sha256_hex(RECIPE_TOML.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_recipe_has_the_required_pins_and_bounds() {
        let recipe = Recipe::load().expect("recipe should parse");
        assert_eq!(recipe.schema_version, 1);
        assert_eq!(recipe.protocol_version, 1);
        assert_eq!(recipe.source.oar_git, "https://github.com/GreatV/oar-ocr");
        assert_eq!(
            recipe.source.oar_revision,
            "84817f58d7a0932d5368a9fa18105ba5d842af29"
        );
        assert!(!recipe.source.oar_default_features);
        assert_eq!(recipe.source.oar_features, ["simd".to_string()]);
        assert_eq!(recipe.source.ort_version, "2.0.0-rc.13");
        assert_eq!(
            recipe.source.ort_features,
            ["std".to_string(), "load-dynamic".to_string()]
        );

        assert!(recipe.settings.cpu_only);
        assert!(!recipe.settings.telemetry);
        assert_eq!(recipe.settings.ort_intra_threads, 1);
        assert_eq!(recipe.settings.ort_inter_threads, 1);
        assert_eq!(recipe.settings.rayon_threads, 1);
        assert_eq!(recipe.settings.image_batch_size, 1);
        assert_eq!(recipe.settings.region_batch_size, 1);
        assert_eq!(recipe.settings.detector_score_threshold, 0.2);
        assert_eq!(recipe.settings.detector_box_threshold, 0.4);
        assert_eq!(recipe.settings.detector_unclip_ratio, 1.4);
        assert_eq!(recipe.settings.detector_max_candidates, 3000);
        assert_eq!(recipe.settings.detector_limit_side_len, 1920);
        assert_eq!(recipe.settings.detector_limit_type, "max");
        assert_eq!(recipe.settings.detector_max_side_len, 4096);
        assert_eq!(recipe.settings.recognizer_score_threshold, 0.0);
        assert!(recipe.settings.script_classifier_input_height > 0);
        assert!(recipe.settings.script_classifier_min_width > 0);
        assert!(
            recipe.settings.script_classifier_min_width
                <= recipe.settings.script_classifier_max_width
        );
        assert!(
            recipe
                .settings
                .script_classifier_route_threshold
                .is_finite()
                && recipe.settings.script_classifier_route_threshold > 0.0
                && recipe.settings.script_classifier_route_threshold <= 1.0
        );

        assert_eq!(recipe.limits.max_header_bytes, 4096);
        assert_eq!(recipe.limits.max_png_bytes, 32 * 1024 * 1024);
        assert_eq!(recipe.limits.max_decoded_pixels, 40_000_000);
        assert_eq!(recipe.limits.max_dictionary_bytes, 1024 * 1024);
        assert_eq!(recipe.limits.max_regions, 3000);
        assert_eq!(recipe.limits.max_response_bytes, 32 * 1024 * 1024);
        assert_eq!(recipe.limits.max_text_bytes, 4096);
        assert_eq!(recipe.limits.max_geometry_points, 16);
        assert_eq!(recipe.limits.max_request_id_bytes, 128);
        assert_eq!(recipe.limits.max_diagnostic_bytes, 512);

        assert_eq!(recipe.models.detector.filename, "detector.onnx");
        assert_eq!(
            recipe.models.detector.url,
            "https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx/resolve/2ba1506c0380b8f0b03dd142459aac66d4421f6c/inference.onnx"
        );
        assert_eq!(
            recipe.models.detector.sha256,
            "193bab7a04fca699a6c82e6abb5b81bdb28177f0abd4062552b04908dafb19f8"
        );
        assert_eq!(recipe.models.recognizer.filename, "recognizer.onnx");
        assert_eq!(
            recipe.models.recognizer.url,
            "https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx/resolve/2612ab37152ae0a677521bae4e1e3d4fb4cf7c30/inference.onnx"
        );
        assert_eq!(
            recipe.models.recognizer.sha256,
            "9ef676d6ed3c88256a2d92c640c44f25b0c40947e111b14b8be8f594091563e6"
        );
        assert_eq!(recipe.models.dictionary.filename, "dictionary.txt");
        assert_eq!(
            recipe.models.dictionary.source_url,
            "https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx/resolve/2612ab37152ae0a677521bae4e1e3d4fb4cf7c30/inference.yml"
        );
        assert_eq!(
            recipe.models.dictionary.source_sha256,
            "66170210bad538e83fff3c4a3867e547d6bf20b50d64b20347c4b913f3034ea1"
        );
        assert_eq!(recipe.models.dictionary.materialized_entries, 6904);
        assert!(recipe.models.dictionary.materialized_final_newline);
        assert_eq!(
            recipe.models.dictionary.materialized_sha256,
            "c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd"
        );

        let sc = &recipe.models.script_classifier;
        assert_eq!(sc.filename, "script_classifier.onnx");
        assert!(sc.repo_path.starts_with("core/screen-ocr-helper/"));
        assert!(!sc.repo_path.contains("..") && !sc.repo_path.contains('\\'));
        assert_eq!(sc.sha256.len(), 64);
        assert!(
            sc.sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        assert_eq!(sc.output_name, "probs");
        assert_eq!(
            sc.classes,
            [
                "latin_num",
                "han",
                "ja_kana",
                "ko_hangul",
                "thai",
                "devanagari",
                "telugu",
                "burmese",
                "other",
            ]
        );

        assert_eq!(recipe.runtime.version, "1.31.0");
        assert_eq!(recipe.runtime.linux_max_glibc, "2.34");
        assert_eq!(recipe.runtime.linux_build_lane, "GNU Zig");
        assert_eq!(
            recipe.runtime.linux_x86_64,
            RuntimeArchive {
                filename: "onnxruntime-1.31.0-cp313-cp313-manylinux_2_28_x86_64.whl".into(),
                url: Some("https://files.pythonhosted.org/packages/0d/ac/67ebbaab4b3083f2a6b27ee6c4aa400c7f8d6c72b5499aac7e4cd6ba74f5/onnxruntime-1.31.0-cp313-cp313-manylinux_2_28_x86_64.whl".into()),
                sha256: "37fd78cee5160c7a43a1730ccb3682ffd880af9c9e80385d625c0c2f8b125809".into(),
            }
        );
        assert_eq!(
            recipe.runtime.macos_arm64,
            RuntimeArchive {
                filename: "onnxruntime-1.31.0-cp313-cp313-macosx_14_0_arm64.whl".into(),
                url: Some("https://files.pythonhosted.org/packages/e0/2b/117f94d73a3bac4276c285c47e384e1b3ea67b191aa4c7592df9d3f4a136/onnxruntime-1.31.0-cp313-cp313-macosx_14_0_arm64.whl".into()),
                sha256: "0ba02a44acb6203040354d9a1f160e3f37a43feac7bb05caa3e0ea545efed505".into(),
            }
        );
        assert_eq!(
            recipe.runtime.linux_aarch64,
            RuntimeArchive {
                filename: "onnxruntime-1.31.0-cp313-cp313-manylinux_2_28_aarch64.whl".into(),
                url: Some("https://files.pythonhosted.org/packages/8a/d0/3677fe93ec0fa3c637744aa4c3ae6ef89a93ee229cd3c5157820f267c7bd/onnxruntime-1.31.0-cp313-cp313-manylinux_2_28_aarch64.whl".into()),
                sha256: "ad663106f6eeff3d454f24a786450459d07f30e74863851104fc1b8b3f368127".into(),
            }
        );
        for archive in [
            &recipe.runtime.windows_x86_64,
            &recipe.runtime.windows_aarch64,
        ] {
            assert!(archive.url.is_none());
            assert!(archive.filename.ends_with(".zip"));
            assert_eq!(archive.sha256.len(), 64);
        }
    }

    #[test]
    fn recipe_settings_json_serialization_matches_raw_toml_numbers() {
        let recipe = Recipe::load().expect("recipe should parse");
        let raw: toml::Value = toml::from_str(RECIPE_TOML).expect("parse raw recipe toml");
        let raw_settings_json =
            serde_json::to_value(raw.get("settings").expect("settings table")).unwrap();
        // Match the actual wire path: helper emits JSON bytes with serde_json::to_vec
        // (ryu shortest f32 representation) and depict parses them into serde_json::Value.
        let wire_bytes = serde_json::to_vec(&recipe.settings).unwrap();
        let wire_settings_json: serde_json::Value = serde_json::from_slice(&wire_bytes).unwrap();
        assert_eq!(
            wire_settings_json, raw_settings_json,
            "Settings JSON wire serialization must match raw TOML Value for ReadyIdentity handshake parity"
        );
    }

    fn read_varint(bytes: &[u8], pos: &mut usize) -> Option<u64> {
        let mut out = 0_u64;
        let mut shift = 0_u32;
        while *pos < bytes.len() && shift < 64 {
            let b = bytes[*pos];
            *pos += 1;
            out |= u64::from(b & 0x7f) << shift;
            if (b & 0x80) == 0 {
                return Some(out);
            }
            shift += 7;
        }
        None
    }

    fn iter_proto_fields(bytes: &[u8]) -> Vec<(u64, u64, &[u8])> {
        let mut pos = 0;
        let mut out = Vec::new();
        while pos < bytes.len() {
            let Some(tag) = read_varint(bytes, &mut pos) else {
                break;
            };
            let field_num = tag >> 3;
            let wire_type = tag & 7;
            match wire_type {
                0 => {
                    let start = pos;
                    if read_varint(bytes, &mut pos).is_none() {
                        break;
                    }
                    out.push((field_num, wire_type, &bytes[start..pos]));
                }
                1 => {
                    if pos + 8 > bytes.len() {
                        break;
                    }
                    out.push((field_num, wire_type, &bytes[pos..pos + 8]));
                    pos += 8;
                }
                2 => {
                    let Some(len) = read_varint(bytes, &mut pos) else {
                        break;
                    };
                    let len = len as usize;
                    if pos + len > bytes.len() {
                        break;
                    }
                    out.push((field_num, wire_type, &bytes[pos..pos + len]));
                    pos += len;
                }
                5 => {
                    if pos + 4 > bytes.len() {
                        break;
                    }
                    out.push((field_num, wire_type, &bytes[pos..pos + 4]));
                    pos += 4;
                }
                _ => break,
            }
        }
        out
    }

    fn value_info_name(bytes: &[u8]) -> Option<String> {
        for (field, wire, payload) in iter_proto_fields(bytes) {
            if field == 1 && wire == 2 {
                return std::str::from_utf8(payload).ok().map(str::to_owned);
            }
        }
        None
    }

    #[test]
    fn committed_script_classifier_matches_recipe_digest_and_onnx_io_contract() {
        let recipe = Recipe::load().expect("recipe should parse");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("helper sits under core/screen-ocr-helper");
        let model_path = recipe
            .models
            .script_classifier
            .repo_path
            .split('/')
            .fold(repo_root.to_path_buf(), |p, seg| p.join(seg));
        let bytes = std::fs::read(&model_path).unwrap_or_else(|err| {
            panic!(
                "missing committed script classifier at {}: {err}",
                model_path.display()
            )
        });
        assert_eq!(
            crate::protocol::sha256_hex(&bytes),
            recipe.models.script_classifier.sha256,
            "committed script_classifier.onnx sha256 disagrees with recipe.toml"
        );

        let mut opset_versions = Vec::new();
        let mut graph_inputs = Vec::new();
        let mut graph_outputs = Vec::new();
        for (field, wire, payload) in iter_proto_fields(&bytes) {
            if field == 8 && wire == 2 {
                // ModelProto.opset_import (OperatorSetIdProto): field 2 is version varint.
                for (of, ow, opayload) in iter_proto_fields(payload) {
                    if of == 2 && ow == 0 {
                        let mut p = 0;
                        if let Some(v) = read_varint(opayload, &mut p) {
                            opset_versions.push(v);
                        }
                    }
                }
            } else if field == 7 && wire == 2 {
                // ModelProto.graph (GraphProto): field 11 = input, field 12 = output.
                for (gf, gw, gpayload) in iter_proto_fields(payload) {
                    if gf == 11
                        && gw == 2
                        && let Some(name) = value_info_name(gpayload)
                    {
                        graph_inputs.push(name);
                    } else if gf == 12
                        && gw == 2
                        && let Some(name) = value_info_name(gpayload)
                    {
                        graph_outputs.push(name);
                    }
                }
            }
        }
        assert!(
            opset_versions.contains(&17),
            "expected ONNX opset 17 in script_classifier.onnx, found {opset_versions:?}"
        );
        assert!(
            graph_inputs.iter().any(|name| name == "input"),
            "expected input tensor \"input\", found {graph_inputs:?}"
        );
        assert!(
            graph_outputs
                .iter()
                .any(|name| name == &recipe.models.script_classifier.output_name),
            "expected output tensor {:?}, found {graph_outputs:?}",
            recipe.models.script_classifier.output_name
        );
    }
}
