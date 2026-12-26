// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::WorkerError;
use crate::protocol::ErrorCode;
use crate::recipe::{RepoModelAsset, Settings};
use image::RgbImage;
use image::imageops::{FilterType, resize};
use ort::logging::LogLevel;
use ort::session::{Session, SessionInputs};
use ort::value::TensorRef;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

pub const SCRIPT_CLASSES: [&str; 9] = [
    "latin_num",
    "han",
    "ja_kana",
    "ko_hangul",
    "thai",
    "devanagari",
    "telugu",
    "burmese",
    "other",
];

pub fn is_known_script_class(name: &str) -> bool {
    SCRIPT_CLASSES.contains(&name)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptPrediction {
    pub class_name: &'static str,
    pub confidence: f32,
}

pub(crate) fn validate_classifier_settings(
    settings: &Settings,
    model: &RepoModelAsset,
) -> Result<(), WorkerError> {
    if settings.script_classifier_input_height == 0
        || settings.script_classifier_min_width == 0
        || settings.script_classifier_min_width > settings.script_classifier_max_width
        || !settings.script_classifier_route_threshold.is_finite()
        || settings.script_classifier_route_threshold <= 0.0
        || settings.script_classifier_route_threshold > 1.0
        || model.output_name != "probs"
        || model.classes.len() != SCRIPT_CLASSES.len()
        || !model
            .classes
            .iter()
            .zip(SCRIPT_CLASSES.iter())
            .all(|(actual, expected)| actual == expected)
    {
        return Err(WorkerError::Startup);
    }
    Ok(())
}

/// Resize a cropped text line to `(target_w, input_height)` matching `train.py::preprocess_pil`
/// (`math.ceil(INPUT_HEIGHT * w / h)` clamped to `[min_width, max_width]`) and pack into
/// NCHW planar `f32` normalized to `[-1.0, 1.0]` via `(px / 127.5) - 1.0`.
pub fn preprocess_crop(
    crop: &RgbImage,
    input_height: u32,
    min_width: u32,
    max_width: u32,
) -> Result<(usize, Vec<f32>), ErrorCode> {
    let width = crop.width();
    let height = crop.height();
    if width == 0 || height == 0 || input_height == 0 || min_width == 0 || min_width > max_width {
        return Err(ErrorCode::InferenceFailed);
    }
    let scaled = u64::from(input_height)
        .checked_mul(u64::from(width))
        .ok_or(ErrorCode::InferenceFailed)?
        .div_ceil(u64::from(height));
    let target_w = scaled.clamp(u64::from(min_width), u64::from(max_width)) as u32;
    let resized = resize(crop, target_w, input_height, FilterType::Triangle);

    let h = input_height as usize;
    let w = target_w as usize;
    let plane = h.checked_mul(w).ok_or(ErrorCode::InferenceFailed)?;
    let total = plane.checked_mul(3).ok_or(ErrorCode::InferenceFailed)?;
    let mut tensor = vec![0.0_f32; total];
    let raw = resized.as_raw();
    for idx in 0..plane {
        let base = idx * 3;
        tensor[idx] = f32::from(raw[base]) / 127.5 - 1.0;
        tensor[plane + idx] = f32::from(raw[base + 1]) / 127.5 - 1.0;
        tensor[2 * plane + idx] = f32::from(raw[base + 2]) / 127.5 - 1.0;
    }
    Ok((w, tensor))
}

/// Decode post-softmax probabilities emitted by the `"probs"` output tensor.
/// Rejects wrong length, non-finite values, out-of-range entries, or non-unit sum.
pub fn decode_probabilities(probs: &[f32]) -> Result<ScriptPrediction, ErrorCode> {
    if probs.len() != SCRIPT_CLASSES.len() {
        return Err(ErrorCode::InferenceFailed);
    }
    let mut sum = 0.0_f32;
    let mut best_idx = 0_usize;
    let mut best_p = f32::NEG_INFINITY;
    for (idx, &p) in probs.iter().enumerate() {
        if !p.is_finite() || !(-1e-5..=1.0 + 1e-5).contains(&p) {
            return Err(ErrorCode::InferenceFailed);
        }
        sum += p;
        if p > best_p {
            best_p = p;
            best_idx = idx;
        }
    }
    if !(0.99..=1.01).contains(&sum) {
        return Err(ErrorCode::InferenceFailed);
    }
    Ok(ScriptPrediction {
        class_name: SCRIPT_CLASSES[best_idx],
        confidence: best_p.clamp(0.0, 1.0),
    })
}

pub fn select_route_target(
    prediction: &ScriptPrediction,
    route_threshold: f32,
    script_to_pack: &BTreeMap<String, usize>,
) -> Option<usize> {
    if prediction.confidence.is_finite()
        && route_threshold.is_finite()
        && prediction.confidence >= route_threshold
    {
        script_to_pack.get(prediction.class_name).copied()
    } else {
        None
    }
}

pub(crate) struct ScriptClassifier {
    session: Session,
    input_height: u32,
    min_width: u32,
    max_width: u32,
    output_name: String,
}

impl ScriptClassifier {
    pub(crate) fn load(
        model_path: &Path,
        settings: &Settings,
        model: &RepoModelAsset,
    ) -> Result<Self, WorkerError> {
        validate_classifier_settings(settings, model)?;
        let session = Session::builder()
            .map_err(|_| WorkerError::Startup)?
            .with_execution_providers([ort::ep::CPU::default().build()])
            .map_err(|_| WorkerError::Startup)?
            .with_log_level(LogLevel::Error)
            .map_err(|_| WorkerError::Startup)?
            .with_intra_threads(settings.ort_intra_threads)
            .map_err(|_| WorkerError::Startup)?
            .with_inter_threads(settings.ort_inter_threads)
            .map_err(|_| WorkerError::Startup)?
            .commit_from_file(model_path)
            .map_err(|_| WorkerError::Startup)?;

        let has_input = session.inputs().iter().any(|info| info.name() == "input");
        let has_output = session
            .outputs()
            .iter()
            .any(|info| info.name() == model.output_name);
        if !has_input || !has_output {
            return Err(WorkerError::Startup);
        }

        Ok(Self {
            session,
            input_height: settings.script_classifier_input_height,
            min_width: settings.script_classifier_min_width,
            max_width: settings.script_classifier_max_width,
            output_name: model.output_name.clone(),
        })
    }

    pub(crate) fn classify(&mut self, crop: &RgbImage) -> Result<ScriptPrediction, ErrorCode> {
        let (target_w, data) =
            preprocess_crop(crop, self.input_height, self.min_width, self.max_width)?;
        let dims = [
            1_i64,
            3_i64,
            i64::from(self.input_height),
            i64::try_from(target_w).map_err(|_| ErrorCode::InferenceFailed)?,
        ];
        let tensor_ref = TensorRef::from_array_view((dims, data.as_slice()))
            .map_err(|_| ErrorCode::InferenceFailed)?;
        let inputs: SessionInputs<'_, '_, 0> =
            SessionInputs::ValueMap(vec![(Cow::Borrowed("input"), tensor_ref.into())]);
        let outputs = self
            .session
            .run(inputs)
            .map_err(|_| ErrorCode::InferenceFailed)?;
        let value = outputs
            .get(self.output_name.as_str())
            .ok_or(ErrorCode::InferenceFailed)?;
        let (shape, probs) = value
            .try_extract_tensor::<f32>()
            .map_err(|_| ErrorCode::InferenceFailed)?;
        if shape.len() != 2 || shape[0] != 1 || shape[1] != SCRIPT_CLASSES.len() as i64 {
            return Err(ErrorCode::InferenceFailed);
        }
        decode_probabilities(probs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn preprocess_crop_uses_div_ceil_clamps_width_and_rejects_zero_dims() {
        // Zero dimensions fail closed.
        let zero_w = RgbImage::new(0, 16);
        let zero_h = RgbImage::new(16, 0);
        assert_eq!(
            preprocess_crop(&zero_w, 32, 16, 1024),
            Err(ErrorCode::InferenceFailed)
        );
        assert_eq!(
            preprocess_crop(&zero_h, 32, 16, 1024),
            Err(ErrorCode::InferenceFailed)
        );

        // Fractional aspect ratio: ceil(32 * 25 / 30) = ceil(26.666) = 27 (round would be 27,
        // so test ceil(32 * 10 / 31) = ceil(10.32) = 11 -> clamped to 16, and
        // ceil(32 * 41 / 30) = ceil(43.73) = 44, and ceil(32 * 40 / 31) = ceil(41.29) = 42 where round() gives 41).
        let frac = RgbImage::from_pixel(40, 31, Rgb([255, 0, 128]));
        let (w, tensor) = preprocess_crop(&frac, 32, 16, 1024).unwrap();
        assert_eq!(w, 42, "ceil(32 * 40 / 31) must be 42 (not round()=41)");
        assert_eq!(tensor.len(), 3 * 32 * 42);
        let plane = 32 * 42;
        assert!((tensor[0] - 1.0).abs() < 1e-5);
        assert!((tensor[plane] - (-1.0)).abs() < 1e-5);
        assert!((tensor[2 * plane] - (128.0 / 127.5 - 1.0)).abs() < 1e-5);

        // Narrow crop clamps to min_width = 16; ultra-wide clamps to max_width = 1024.
        let tiny = RgbImage::from_pixel(2, 32, Rgb([0, 0, 0]));
        assert_eq!(preprocess_crop(&tiny, 32, 16, 1024).unwrap().0, 16);

        let wide = RgbImage::from_pixel(2000, 16, Rgb([0, 0, 0]));
        assert_eq!(preprocess_crop(&wide, 32, 16, 1024).unwrap().0, 1024);

        // Spatially varying image catches accidental (x, y) transpose or axis flip in NCHW packing.
        let mut split = RgbImage::from_pixel(64, 32, Rgb([0, 0, 255]));
        for y in 0..16 {
            for x in 0..32 {
                split.put_pixel(x, y, Rgb([255, 0, 0]));
            }
        }
        let (sw, stensor) = preprocess_crop(&split, 32, 16, 1024).unwrap();
        assert_eq!(sw, 64);
        let splane = 32 * 64;
        // Top-left (y=0, x=0): red [255, 0, 0] -> [+1, -1, -1].
        assert!((stensor[0] - 1.0).abs() < 1e-5);
        assert!((stensor[2 * splane] - (-1.0)).abs() < 1e-5);
        // Bottom-right (y=31, x=63): blue [0, 0, 255] -> [-1, -1, +1].
        let br = 31 * 64 + 63;
        assert!((stensor[br] - (-1.0)).abs() < 1e-5);
        assert!((stensor[2 * splane + br] - 1.0).abs() < 1e-5);
        // Top-right (y=0, x=63): blue [0, 0, 255] -> [-1, -1, +1] (rules out transpose!).
        let tr = 63;
        assert!((stensor[tr] - (-1.0)).abs() < 1e-5);
        assert!((stensor[2 * splane + tr] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn decode_probabilities_matches_canonical_indices_and_rejects_malformed_tensors() {
        let mut ko = [0.001_f32; 9];
        ko[3] = 0.992;
        let pred = decode_probabilities(&ko).unwrap();
        assert_eq!(pred.class_name, "ko_hangul");
        assert!((pred.confidence - 0.992).abs() < 1e-6);

        let mut latin = [0.001_f32; 9];
        latin[0] = 0.992;
        assert_eq!(
            decode_probabilities(&latin).unwrap().class_name,
            "latin_num"
        );

        let mut han = [0.001_f32; 9];
        han[1] = 0.992;
        assert_eq!(decode_probabilities(&han).unwrap().class_name, "han");

        let mut ja = [0.001_f32; 9];
        ja[2] = 0.992;
        assert_eq!(decode_probabilities(&ja).unwrap().class_name, "ja_kana");

        // Wrong length, NaN, Inf, out-of-range, and unnormalized logits fail closed.
        assert_eq!(
            decode_probabilities(&[0.5, 0.5]),
            Err(ErrorCode::InferenceFailed)
        );
        let mut with_nan = ko;
        with_nan[0] = f32::NAN;
        assert_eq!(
            decode_probabilities(&with_nan),
            Err(ErrorCode::InferenceFailed)
        );
        let mut with_inf = ko;
        with_inf[1] = f32::INFINITY;
        assert_eq!(
            decode_probabilities(&with_inf),
            Err(ErrorCode::InferenceFailed)
        );
        let raw_logits = [-2.0, -1.0, 0.5, 8.2, -3.0, -4.0, -2.5, -1.5, -0.5];
        assert_eq!(
            decode_probabilities(&raw_logits),
            Err(ErrorCode::InferenceFailed)
        );
        let bad_sum = [0.5_f32; 9];
        assert_eq!(
            decode_probabilities(&bad_sum),
            Err(ErrorCode::InferenceFailed)
        );
    }

    #[test]
    fn select_route_target_respects_threshold_mapping_and_non_finite_guards() {
        let mut map = BTreeMap::new();
        map.insert("ko_hangul".to_owned(), 0);
        map.insert("ja_kana".to_owned(), 1);

        let exact = ScriptPrediction {
            class_name: "ko_hangul",
            confidence: 0.60,
        };
        assert_eq!(select_route_target(&exact, 0.60, &map), Some(0));

        let below = ScriptPrediction {
            class_name: "ko_hangul",
            confidence: 0.599,
        };
        assert_eq!(select_route_target(&below, 0.60, &map), None);

        let unmapped = ScriptPrediction {
            class_name: "han",
            confidence: 0.99,
        };
        assert_eq!(select_route_target(&unmapped, 0.60, &map), None);

        let nan = ScriptPrediction {
            class_name: "ko_hangul",
            confidence: f32::NAN,
        };
        assert_eq!(select_route_target(&nan, 0.60, &map), None);
    }

    #[test]
    fn validate_classifier_settings_rejects_bad_bounds_and_class_drift() {
        let recipe = crate::recipe::Recipe::load().unwrap();
        validate_classifier_settings(&recipe.settings, &recipe.models.script_classifier).unwrap();

        let mut bad_thresh = recipe.settings.clone();
        bad_thresh.script_classifier_route_threshold = 0.0;
        assert_eq!(
            validate_classifier_settings(&bad_thresh, &recipe.models.script_classifier),
            Err(WorkerError::Startup)
        );

        let mut bad_width = recipe.settings.clone();
        bad_width.script_classifier_min_width = bad_width.script_classifier_max_width + 1;
        assert_eq!(
            validate_classifier_settings(&bad_width, &recipe.models.script_classifier),
            Err(WorkerError::Startup)
        );

        let mut bad_classes = recipe.models.script_classifier.clone();
        bad_classes.classes.swap(0, 3);
        assert_eq!(
            validate_classifier_settings(&recipe.settings, &bad_classes),
            Err(WorkerError::Startup)
        );

        let mut bad_output = recipe.models.script_classifier.clone();
        bad_output.output_name = "logits".into();
        assert_eq!(
            validate_classifier_settings(&recipe.settings, &bad_output),
            Err(WorkerError::Startup)
        );
    }
}
