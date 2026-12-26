// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::classifier::{self, ScriptClassifier};
use crate::packs::{PacksManifest, RoutingMode};
use crate::protocol::{
    self, ErrorBody, ErrorCode, Header, ReadyIdentity, ReadyPackIdentity, Region, ResponseBody,
};
use crate::recipe::{ModelAsset, Recipe, RepoModelAsset};
use crate::{PackOverrideOptions, WorkerError, WorkerOptions};
use image::{ImageFormat, ImageReader, RgbImage};
use oar_ocr::core::config::{OrtExecutionProvider, OrtSessionConfig};
use oar_ocr::core::traits::{AdapterBuilder, ImageTaskInput, ModelAdapter, OrtConfigurable};
use oar_ocr::domain::adapters::{
    TextDetectionAdapter, TextDetectionAdapterBuilder, TextRecognitionAdapter,
    TextRecognitionAdapterBuilder,
};
use oar_ocr::domain::tasks::{TextDetectionConfig, TextRecognitionConfig};
use oar_ocr::oarocr::{EdgeProcessor, TextCroppingProcessor};
use oar_ocr::processors::{BoundingBox, LimitType, sort_quad_boxes};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) fn run(options: WorkerOptions, recipe: Recipe) -> Result<(), WorkerError> {
    let (mut pipeline, identity) = initialize(options, &recipe)?;
    let mut stdout = io::stdout().lock();
    let ready_body = serde_json::to_vec(&identity).map_err(|_| WorkerError::Startup)?;
    protocol::write_message(
        &mut stdout,
        &Header::Ready {
            version: protocol::PROTOCOL_VERSION,
        },
        &ready_body,
    )
    .map_err(|_| WorkerError::Protocol)?;
    stdout.flush().map_err(|_| WorkerError::Protocol)?;

    let mut stdin = io::stdin().lock();
    while let Some((header, png)) =
        protocol::read_message(&mut stdin).map_err(|_| WorkerError::Protocol)?
    {
        let Header::Request {
            request_id,
            png_sha256,
            ..
        } = &header
        else {
            return Err(WorkerError::Protocol);
        };
        protocol::validate_png_binding(&header, &png).map_err(|_| WorkerError::Protocol)?;

        let image = match decode_png(&png, recipe.limits.max_decoded_pixels) {
            Ok(image) => image,
            Err(()) => {
                write_error(&mut stdout, request_id, png_sha256, ErrorCode::InvalidPng)?;
                continue;
            }
        };

        let (width, height) = image.dimensions();
        let response = match pipeline.recognize(image, width, height) {
            Ok(response) => response,
            Err(code) => {
                write_error(&mut stdout, request_id, png_sha256, code)?;
                return Err(WorkerError::FatalRequest);
            }
        };
        if protocol::validate_response_body(&response, width, height).is_err() {
            write_error(
                &mut stdout,
                request_id,
                png_sha256,
                ErrorCode::ResponseLimit,
            )?;
            return Err(WorkerError::FatalRequest);
        }

        let response_bytes = limited_json(&response).map_err(|_| {
            let _ = write_error(
                &mut stdout,
                request_id,
                png_sha256,
                ErrorCode::ResponseLimit,
            );
            WorkerError::FatalRequest
        })?;
        protocol::write_message(
            &mut stdout,
            &Header::Response {
                version: protocol::PROTOCOL_VERSION,
                request_id: request_id.clone(),
                png_sha256: png_sha256.clone(),
            },
            &response_bytes,
        )
        .map_err(|_| WorkerError::Protocol)?;
        stdout.flush().map_err(|_| WorkerError::Protocol)?;
    }
    Ok(())
}

pub(crate) struct OcrPipeline {
    detector: TextDetectionAdapter,
    base_recognizer: TextRecognitionAdapter,
    classifier: Option<ScriptClassifier>,
    routed_recognizers: Vec<LazyRecognizer>,
    script_to_pack: BTreeMap<String, usize>,
    ort_config: OrtSessionConfig,
    recognition_config: TextRecognitionConfig,
    region_batch_size: usize,
    route_threshold: f32,
    #[cfg(test)]
    last_region_route_packs: Vec<Option<String>>,
}

struct LazyRecognizer {
    #[cfg(test)]
    pack_id: String,
    recognizer_path: PathBuf,
    expected_size_bytes: u64,
    expected_sha256: String,
    dictionary_lines: Vec<String>,
    adapter: Option<TextRecognitionAdapter>,
}

fn read_verified_lazy_model_bytes(
    path: &Path,
    expected_size_bytes: u64,
    expected_sha256: &str,
) -> Result<Vec<u8>, ErrorCode> {
    let meta = reject_leaf_symlink_or_reparse(path).map_err(|_| ErrorCode::InferenceFailed)?;
    if !meta.is_file() || meta.len() != expected_size_bytes {
        return Err(ErrorCode::InferenceFailed);
    }
    let file = File::open(path).map_err(|_| ErrorCode::InferenceFailed)?;
    let mut bytes = Vec::with_capacity(usize::try_from(expected_size_bytes).unwrap_or(0));
    file.take(expected_size_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| ErrorCode::InferenceFailed)?;
    if bytes.len() as u64 != expected_size_bytes || protocol::sha256_hex(&bytes) != expected_sha256
    {
        return Err(ErrorCode::InferenceFailed);
    }
    Ok(bytes)
}

impl LazyRecognizer {
    fn get_or_init(
        &mut self,
        ort_config: &OrtSessionConfig,
        recognition_config: &TextRecognitionConfig,
    ) -> Result<&TextRecognitionAdapter, ErrorCode> {
        if self.adapter.is_none() {
            let model_bytes = read_verified_lazy_model_bytes(
                &self.recognizer_path,
                self.expected_size_bytes,
                &self.expected_sha256,
            )?;
            let dictionary_lines = std::mem::take(&mut self.dictionary_lines);
            let adapter = TextRecognitionAdapterBuilder::new()
                .character_dict(dictionary_lines)
                .return_word_box(false)
                .with_ort_config(ort_config.clone())
                .with_config(recognition_config.clone())
                .build(model_bytes)
                .map_err(|_| ErrorCode::InferenceFailed)?;
            self.adapter = Some(adapter);
        }
        self.adapter.as_ref().ok_or(ErrorCode::InferenceFailed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RouteTarget {
    Base,
    Routed(usize),
}

struct CroppedLine {
    crop_slot: usize,
    bbox: BoundingBox,
    image: Arc<RgbImage>,
    wh_ratio: f32,
}

fn initialize(
    options: WorkerOptions,
    recipe: &Recipe,
) -> Result<(OcrPipeline, ReadyIdentity), WorkerError> {
    // ORT reads these settings during initialization. Set them before Rayon
    // creates its global pool or any native runtime work begins.
    unsafe {
        std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
        std::env::remove_var("ORT_DYLIB_PATH");
    }
    if recipe.settings.rayon_threads != 1 || !recipe.settings.cpu_only || recipe.settings.telemetry
    {
        return Err(WorkerError::Startup);
    }
    classifier::validate_classifier_settings(&recipe.settings, &recipe.models.script_classifier)?;
    rayon::ThreadPoolBuilder::new()
        .num_threads(recipe.settings.rayon_threads)
        .build_global()
        .map_err(|_| WorkerError::Startup)?;

    let asset_dir = options
        .asset_dir
        .canonicalize()
        .map_err(|_| WorkerError::Startup)?;
    let (runtime_root, runtime_library) =
        canonical_private_runtime_paths(&options.runtime_root, &options.runtime_library, |path| {
            path.canonicalize().map_err(|_| ())
        })?;
    if !runtime_root.is_dir() || !runtime_library.is_file() {
        return Err(WorkerError::Startup);
    }

    let manifest = if options.pack.is_some() || !options.routed_packs.is_empty() {
        Some(PacksManifest::load().map_err(|_| WorkerError::Startup)?)
    } else {
        None
    };
    let verified = verify_assets_and_packs(
        &asset_dir,
        options.pack.as_ref(),
        &options.routed_packs,
        recipe,
        manifest.as_ref(),
    )?;

    let runtime_sha256 = hash_file(&runtime_library)?;
    let helper_path = std::env::current_exe()
        .map_err(|_| WorkerError::Startup)?
        .canonicalize()
        .map_err(|_| WorkerError::Startup)?;
    let helper_sha256 = hash_file(&helper_path)?;

    let initialized = ort::init_from(&runtime_library)
        .map_err(|_| WorkerError::Startup)?
        .with_telemetry(false)
        .commit();
    require_runtime_commit(initialized)?;

    let pipeline = OcrPipeline::from_verified(&verified, recipe)?;
    let identity = ReadyIdentity {
        protocol_version: recipe.protocol_version,
        recipe_sha256: recipe.identity(),
        helper_sha256,
        detector_sha256: verified.detector_sha256,
        recognizer_sha256: verified.recognizer_sha256,
        dictionary_sha256: verified.dictionary_sha256,
        script_classifier_sha256: verified.script_classifier_sha256,
        runtime_sha256,
        routed_packs: verified
            .routed_packs
            .into_iter()
            .map(|pack| ReadyPackIdentity {
                pack_id: pack.pack_id,
                recognizer_sha256: pack.recognizer_sha256,
                dictionary_sha256: pack.dictionary_sha256,
                route_scripts: pack.route_scripts,
            })
            .collect(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        settings: recipe.settings.clone(),
        limits: recipe.limits.clone(),
    };
    Ok((pipeline, identity))
}

impl OcrPipeline {
    fn from_verified(verified: &VerifiedAssets, recipe: &Recipe) -> Result<Self, WorkerError> {
        let detector_limit_type = match recipe.settings.detector_limit_type.as_str() {
            "max" => LimitType::Max,
            _ => return Err(WorkerError::Startup),
        };
        let detection_config = TextDetectionConfig {
            score_threshold: recipe.settings.detector_score_threshold,
            box_threshold: recipe.settings.detector_box_threshold,
            unclip_ratio: recipe.settings.detector_unclip_ratio,
            max_candidates: recipe.settings.detector_max_candidates,
            limit_side_len: Some(recipe.settings.detector_limit_side_len),
            limit_type: Some(detector_limit_type),
            max_side_len: Some(recipe.settings.detector_max_side_len),
        };
        let recognition_config = TextRecognitionConfig {
            score_threshold: recipe.settings.recognizer_score_threshold,
        };
        let ort_config = OrtSessionConfig::new()
            .with_execution_providers(vec![OrtExecutionProvider::CPU])
            .with_intra_threads(recipe.settings.ort_intra_threads)
            .with_inter_threads(recipe.settings.ort_inter_threads);

        let detector = TextDetectionAdapterBuilder::new()
            .with_ort_config(ort_config.clone())
            .with_config(detection_config)
            .build(&verified.detector_path)
            .map_err(|_| WorkerError::Startup)?;

        let base_recognizer = TextRecognitionAdapterBuilder::new()
            .character_dict(verified.dictionary_lines.clone())
            .return_word_box(false)
            .with_ort_config(ort_config.clone())
            .with_config(recognition_config.clone())
            .build(&verified.recognizer_path)
            .map_err(|_| WorkerError::Startup)?;

        let classifier = if verified.routed_packs.is_empty() {
            None
        } else {
            Some(ScriptClassifier::load(
                &verified.script_classifier_path,
                &recipe.settings,
                &recipe.models.script_classifier,
            )?)
        };

        let mut routed_recognizers = Vec::with_capacity(verified.routed_packs.len());
        let mut script_to_pack = BTreeMap::new();
        for (slot, pack) in verified.routed_packs.iter().enumerate() {
            for script in &pack.route_scripts {
                if script_to_pack.insert(script.clone(), slot).is_some() {
                    return Err(WorkerError::Startup);
                }
            }
            routed_recognizers.push(LazyRecognizer {
                #[cfg(test)]
                pack_id: pack.pack_id.clone(),
                recognizer_path: pack.recognizer_path.clone(),
                expected_size_bytes: pack.recognizer_size_bytes,
                expected_sha256: pack.recognizer_sha256.clone(),
                dictionary_lines: pack.dictionary_lines.clone(),
                adapter: None,
            });
        }

        Ok(Self {
            detector,
            base_recognizer,
            classifier,
            routed_recognizers,
            script_to_pack,
            ort_config,
            recognition_config,
            region_batch_size: recipe.settings.region_batch_size.max(1),
            route_threshold: recipe.settings.script_classifier_route_threshold,
            #[cfg(test)]
            last_region_route_packs: Vec::new(),
        })
    }

    #[cfg(test)]
    pub(crate) fn routed_session_loaded(&self, pack_id: &str) -> bool {
        self.routed_recognizers
            .iter()
            .any(|rec| rec.pack_id == pack_id && rec.adapter.is_some())
    }

    #[cfg(test)]
    pub(crate) fn last_region_route_packs(&self) -> &[Option<String>] {
        &self.last_region_route_packs
    }

    pub(crate) fn recognize(
        &mut self,
        image: RgbImage,
        width: u32,
        height: u32,
    ) -> Result<ResponseBody, ErrorCode> {
        let image = Arc::new(image);

        // Stage 1: detect + quad sort (identical to OAROCR::detect_sorted_text_boxes).
        let det = self
            .detector
            .execute(
                ImageTaskInput::from_arc_images(vec![Arc::clone(&image)]),
                None,
            )
            .map_err(|_| ErrorCode::InferenceFailed)?;
        if det.detections.len() != 1 {
            return Err(ErrorCode::InferenceFailed);
        }
        let raw_boxes: Vec<BoundingBox> = det
            .detections
            .into_iter()
            .next()
            .ok_or(ErrorCode::InferenceFailed)?
            .into_iter()
            .map(|item| item.bbox)
            .collect();
        if raw_boxes.is_empty() {
            #[cfg(test)]
            self.last_region_route_packs.clear();
            return Ok(ResponseBody {
                regions: Vec::new(),
            });
        }
        let sorted_boxes = sort_quad_boxes(&raw_boxes);

        // Stage 2: crop + vertical 90-deg orientation via TextCroppingProcessor::new(true).
        let cropper = TextCroppingProcessor::new(true);
        let cropped = cropper
            .process((Arc::clone(&image), sorted_boxes.clone()))
            .map_err(|_| ErrorCode::InferenceFailed)?;

        let mut lines = Vec::with_capacity(cropped.len());
        for (bbox, crop_opt) in sorted_boxes.into_iter().zip(cropped) {
            let Some(crop_img) = crop_opt else {
                continue;
            };
            let wh_ratio = crop_img.width() as f32 / crop_img.height().max(1) as f32;
            let crop_slot = lines.len();
            lines.push(CroppedLine {
                crop_slot,
                bbox,
                image: crop_img,
                wh_ratio,
            });
        }
        if lines.len() > protocol::MAX_REGIONS {
            return Err(ErrorCode::ResponseLimit);
        }
        if lines.is_empty() {
            #[cfg(test)]
            self.last_region_route_packs.clear();
            return Ok(ResponseBody {
                regions: Vec::new(),
            });
        }

        // Stage 3: classify each cropped line when routed packs are active.
        let mut targets = Vec::with_capacity(lines.len());
        if let Some(clf) = self.classifier.as_mut() {
            for line in &lines {
                let pred = clf.classify(line.image.as_ref())?;
                match classifier::select_route_target(
                    &pred,
                    self.route_threshold,
                    &self.script_to_pack,
                ) {
                    Some(slot) => targets.push(RouteTarget::Routed(slot)),
                    None => targets.push(RouteTarget::Base),
                }
            }
        } else {
            targets.resize(lines.len(), RouteTarget::Base);
        }

        #[cfg(test)]
        {
            self.last_region_route_packs = targets
                .iter()
                .map(|target| match target {
                    RouteTarget::Base => None,
                    RouteTarget::Routed(slot) => self
                        .routed_recognizers
                        .get(*slot)
                        .map(|rec| rec.pack_id.clone()),
                })
                .collect();
        }

        // Stage 4: dispatch per-target width-sorted chunks and scatter back into reading order.
        let base_recognizer = &self.base_recognizer;
        let routed_recognizers = &mut self.routed_recognizers;
        let ort_config = &self.ort_config;
        let recognition_config = &self.recognition_config;
        let recognized = dispatch_cropped_lines(
            &lines,
            &targets,
            routed_recognizers.len(),
            self.region_batch_size,
            |target, batch| {
                let adapter = match target {
                    RouteTarget::Base => base_recognizer,
                    RouteTarget::Routed(slot) => routed_recognizers
                        .get_mut(slot)
                        .ok_or(ErrorCode::InferenceFailed)?
                        .get_or_init(ort_config, recognition_config)?,
                };
                let rec = adapter
                    .execute(ImageTaskInput::from_arc_images(batch), None)
                    .map_err(|_| ErrorCode::InferenceFailed)?;
                Ok((rec.texts, rec.scores))
            },
        )?;

        let mut regions = Vec::with_capacity(lines.len());
        for (line, (text, score)) in lines.into_iter().zip(recognized) {
            // Validate score range and geometry on every decoded region (matching
            // OAROCR::predict's 1:1 region emission, including empty decoded text).
            if text.len() > protocol::MAX_TEXT_BYTES
                || line.bbox.points.is_empty()
                || line.bbox.points.len() > protocol::MAX_GEOMETRY_POINTS
                || !score.is_finite()
                || !(0.0..=1.0).contains(&score)
                || line.bbox.points.iter().any(|point| {
                    !point.x.is_finite()
                        || !point.y.is_finite()
                        || point.x < 0.0
                        || point.y < 0.0
                        || point.x > width as f32
                        || point.y > height as f32
                })
            {
                return Err(ErrorCode::ResponseLimit);
            }
            regions.push(Region {
                text,
                confidence: Some(score),
                points: line
                    .bbox
                    .points
                    .into_iter()
                    .map(|point| protocol::Point {
                        x: point.x,
                        y: point.y,
                    })
                    .collect(),
            });
        }
        Ok(ResponseBody { regions })
    }
}

fn dispatch_cropped_lines<F>(
    lines: &[CroppedLine],
    targets: &[RouteTarget],
    routed_slot_count: usize,
    region_batch_size: usize,
    mut run_batch: F,
) -> Result<Vec<(String, f32)>, ErrorCode>
where
    F: FnMut(RouteTarget, Vec<Arc<RgbImage>>) -> Result<(Vec<String>, Vec<f32>), ErrorCode>,
{
    if lines.len() != targets.len() {
        return Err(ErrorCode::InferenceFailed);
    }
    let batch_size = region_batch_size.max(1);
    let mut base_bucket: Vec<usize> = Vec::new();
    let mut routed_buckets: Vec<Vec<usize>> = vec![Vec::new(); routed_slot_count];
    for (idx, &target) in targets.iter().enumerate() {
        match target {
            RouteTarget::Base => base_bucket.push(idx),
            RouteTarget::Routed(slot) => {
                routed_buckets
                    .get_mut(slot)
                    .ok_or(ErrorCode::InferenceFailed)?
                    .push(idx);
            }
        }
    }

    let mut outputs: Vec<Option<(String, f32)>> = vec![None; lines.len()];
    let mut process_bucket =
        |target: RouteTarget, mut indices: Vec<usize>| -> Result<(), ErrorCode> {
            if indices.is_empty() {
                return Ok(());
            }
            indices.sort_by(|&a, &b| {
                lines[a]
                    .wh_ratio
                    .partial_cmp(&lines[b].wh_ratio)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for chunk in indices.chunks(batch_size) {
                let images: Vec<Arc<RgbImage>> = chunk
                    .iter()
                    .map(|&idx| Arc::clone(&lines[idx].image))
                    .collect();
                let (texts, scores) = run_batch(target, images)?;
                if texts.len() != chunk.len() || scores.len() != chunk.len() {
                    return Err(ErrorCode::InferenceFailed);
                }
                for ((&idx, text), score) in chunk.iter().zip(texts).zip(scores) {
                    let slot = lines[idx].crop_slot;
                    let dest = outputs.get_mut(slot).ok_or(ErrorCode::InferenceFailed)?;
                    *dest = Some((text, score));
                }
            }
            Ok(())
        };

    process_bucket(RouteTarget::Base, base_bucket)?;
    for (slot, bucket) in routed_buckets.into_iter().enumerate() {
        process_bucket(RouteTarget::Routed(slot), bucket)?;
    }

    outputs
        .into_iter()
        .map(|item| item.ok_or(ErrorCode::InferenceFailed))
        .collect()
}

#[derive(Debug)]
struct VerifiedRoutedPack {
    pack_id: String,
    recognizer_path: PathBuf,
    recognizer_size_bytes: u64,
    recognizer_sha256: String,
    dictionary_sha256: String,
    dictionary_lines: Vec<String>,
    route_scripts: Vec<String>,
}

#[derive(Debug)]
struct VerifiedAssets {
    detector_path: PathBuf,
    recognizer_path: PathBuf,
    dictionary_lines: Vec<String>,
    script_classifier_path: PathBuf,
    detector_sha256: String,
    recognizer_sha256: String,
    dictionary_sha256: String,
    script_classifier_sha256: String,
    routed_packs: Vec<VerifiedRoutedPack>,
}

fn verify_assets_and_packs(
    canonical_asset_dir: &Path,
    pack_override: Option<&PackOverrideOptions>,
    routed_pack_opts: &[PackOverrideOptions],
    recipe: &Recipe,
    manifest: Option<&PacksManifest>,
) -> Result<VerifiedAssets, WorkerError> {
    if pack_override.is_some() && !routed_pack_opts.is_empty() {
        return Err(WorkerError::Startup);
    }
    let detector_path = asset_path(canonical_asset_dir, &recipe.models.detector.filename)?;
    let detector_sha256 = verify_model(&detector_path, &recipe.models.detector)?;

    let script_classifier_path = asset_path(
        canonical_asset_dir,
        &recipe.models.script_classifier.filename,
    )?;
    let script_classifier_sha256 =
        verify_repo_model(&script_classifier_path, &recipe.models.script_classifier)?;

    if let Some(pack_opts) = pack_override {
        let manifest = manifest.ok_or(WorkerError::Startup)?;
        let pack = manifest
            .find_active(&pack_opts.pack_id)
            .ok_or(WorkerError::Startup)?;
        if pack.routing_mode != RoutingMode::WholeScreen {
            return Err(WorkerError::Startup);
        }
        let (recognizer_path, recognizer_sha256, dictionary_sha256, dictionary_lines) =
            verify_pack_files(&pack_opts.pack_dir, pack, recipe)?;
        return Ok(VerifiedAssets {
            detector_path,
            recognizer_path,
            dictionary_lines,
            script_classifier_path,
            detector_sha256,
            recognizer_sha256,
            dictionary_sha256,
            script_classifier_sha256,
            routed_packs: Vec::new(),
        });
    }

    let recognizer_path = asset_path(canonical_asset_dir, &recipe.models.recognizer.filename)?;
    let dictionary_path = asset_path(canonical_asset_dir, &recipe.models.dictionary.filename)?;
    let recognizer_sha256 = verify_model(&recognizer_path, &recipe.models.recognizer)?;
    let (dictionary_sha256, dictionary_lines) = verify_dictionary_file(
        &dictionary_path,
        None,
        recipe.limits.max_dictionary_bytes,
        &recipe.models.dictionary.materialized_sha256,
        recipe.models.dictionary.materialized_entries,
        recipe.models.dictionary.materialized_final_newline,
    )?;

    let mut routed_packs = Vec::with_capacity(routed_pack_opts.len());
    if !routed_pack_opts.is_empty() {
        let manifest = manifest.ok_or(WorkerError::Startup)?;
        if routed_pack_opts.len() > protocol::MAX_ROUTED_PACKS {
            return Err(WorkerError::Startup);
        }
        let mut sorted_opts = routed_pack_opts.to_vec();
        sorted_opts.sort_by(|a, b| a.pack_id.cmp(&b.pack_id));
        let mut seen_pack_ids = BTreeSet::new();
        let mut seen_scripts = BTreeSet::new();
        for pack_opts in &sorted_opts {
            if !seen_pack_ids.insert(pack_opts.pack_id.as_str()) {
                return Err(WorkerError::Startup);
            }
            let pack = manifest
                .find_active(&pack_opts.pack_id)
                .ok_or(WorkerError::Startup)?;
            if pack.routing_mode != RoutingMode::LineScript || pack.route_scripts.is_empty() {
                return Err(WorkerError::Startup);
            }
            let mut route_scripts = pack.route_scripts.clone();
            route_scripts.sort();
            if !route_scripts.windows(2).all(|pair| pair[0] < pair[1]) {
                return Err(WorkerError::Startup);
            }
            for script in &route_scripts {
                if !classifier::is_known_script_class(script)
                    || !seen_scripts.insert(script.clone())
                {
                    return Err(WorkerError::Startup);
                }
            }
            let (rec_path, rec_sha, dict_sha, dict_lines) =
                verify_pack_files(&pack_opts.pack_dir, pack, recipe)?;
            routed_packs.push(VerifiedRoutedPack {
                pack_id: pack.pack_id.clone(),
                recognizer_path: rec_path,
                recognizer_size_bytes: pack.recognizer.size_bytes,
                recognizer_sha256: rec_sha,
                dictionary_sha256: dict_sha,
                dictionary_lines: dict_lines,
                route_scripts,
            });
        }
    }

    Ok(VerifiedAssets {
        detector_path,
        recognizer_path,
        dictionary_lines,
        script_classifier_path,
        detector_sha256,
        recognizer_sha256,
        dictionary_sha256,
        script_classifier_sha256,
        routed_packs,
    })
}

fn verify_pack_files(
    pack_dir: &Path,
    pack: &crate::packs::PackEntry,
    recipe: &Recipe,
) -> Result<(PathBuf, String, String, Vec<String>), WorkerError> {
    let canonical_pack_dir = validate_pack_dir(pack_dir)?;
    let recognizer_path = validate_pack_member(
        pack_dir,
        &canonical_pack_dir,
        &pack.recognizer.filename,
        pack.recognizer.size_bytes,
    )?;
    let recognizer_sha256 = hash_file(&recognizer_path)?;
    if recognizer_sha256 != pack.recognizer.sha256 {
        return Err(WorkerError::Startup);
    }

    let dictionary_path = validate_pack_member(
        pack_dir,
        &canonical_pack_dir,
        &pack.dictionary.filename,
        pack.dictionary.size_bytes,
    )?;
    if pack.dictionary.size_bytes > recipe.limits.max_dictionary_bytes as u64 {
        return Err(WorkerError::Startup);
    }
    let (dictionary_sha256, dictionary_lines) = verify_dictionary_file(
        &dictionary_path,
        Some(pack.dictionary.size_bytes),
        recipe.limits.max_dictionary_bytes,
        &pack.dictionary.sha256,
        pack.dictionary.materialized_entries,
        pack.dictionary.materialized_final_newline,
    )?;
    Ok((
        recognizer_path,
        recognizer_sha256,
        dictionary_sha256,
        dictionary_lines,
    ))
}

fn validate_pack_dir(pack_dir: &Path) -> Result<PathBuf, WorkerError> {
    if pack_dir.as_os_str().is_empty() || !pack_dir.is_absolute() || pack_dir.parent().is_none() {
        return Err(WorkerError::Startup);
    }
    let meta = reject_leaf_symlink_or_reparse(pack_dir)?;
    if !meta.is_dir() {
        return Err(WorkerError::Startup);
    }
    let canonical = pack_dir.canonicalize().map_err(|_| WorkerError::Startup)?;
    if !canonical.is_absolute() || canonical.parent().is_none() || !canonical.is_dir() {
        return Err(WorkerError::Startup);
    }
    Ok(canonical)
}

fn validate_pack_member(
    pack_dir: &Path,
    canonical_pack_dir: &Path,
    filename: &str,
    expected_size_bytes: u64,
) -> Result<PathBuf, WorkerError> {
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || matches!(filename, "." | "..")
    {
        return Err(WorkerError::Startup);
    }
    let raw_member = pack_dir.join(filename);
    let meta = reject_leaf_symlink_or_reparse(&raw_member)?;
    if !meta.is_file() || meta.len() != expected_size_bytes {
        return Err(WorkerError::Startup);
    }
    let canonical = raw_member
        .canonicalize()
        .map_err(|_| WorkerError::Startup)?;
    if !canonical.is_file() || !canonical.starts_with(canonical_pack_dir) {
        return Err(WorkerError::Startup);
    }
    let canonical_len = canonical
        .metadata()
        .map_err(|_| WorkerError::Startup)?
        .len();
    if canonical_len != expected_size_bytes {
        return Err(WorkerError::Startup);
    }
    Ok(canonical)
}

fn reject_leaf_symlink_or_reparse(path: &Path) -> Result<std::fs::Metadata, WorkerError> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| WorkerError::Startup)?;
    if meta.file_type().is_symlink() {
        return Err(WorkerError::Startup);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return Err(WorkerError::Startup);
        }
    }
    Ok(meta)
}

fn verify_dictionary_file(
    path: &Path,
    expected_size_bytes: Option<u64>,
    max_dictionary_bytes: usize,
    expected_sha256: &str,
    expected_entries: usize,
    require_final_newline: bool,
) -> Result<(String, Vec<String>), WorkerError> {
    let dictionary_len = path.metadata().map_err(|_| WorkerError::Startup)?.len();
    if dictionary_len > max_dictionary_bytes as u64 {
        return Err(WorkerError::Startup);
    }
    if let Some(expected_len) = expected_size_bytes
        && dictionary_len != expected_len
    {
        return Err(WorkerError::Startup);
    }
    let dictionary_bytes = std::fs::read(path).map_err(|_| WorkerError::Startup)?;
    if let Some(expected_len) = expected_size_bytes
        && dictionary_bytes.len() as u64 != expected_len
    {
        return Err(WorkerError::Startup);
    }
    let dictionary_sha256 = protocol::sha256_hex(&dictionary_bytes);
    let dictionary = std::str::from_utf8(&dictionary_bytes).map_err(|_| WorkerError::Startup)?;
    let lines: Vec<String> = dictionary.lines().map(str::to_owned).collect();
    if dictionary_sha256 != expected_sha256
        || (require_final_newline && !dictionary_bytes.ends_with(b"\n"))
        || lines.len() != expected_entries
    {
        return Err(WorkerError::Startup);
    }
    Ok((dictionary_sha256, lines))
}

fn require_runtime_commit(committed: bool) -> Result<(), WorkerError> {
    committed.then_some(()).ok_or(WorkerError::Startup)
}

fn canonical_private_runtime_paths(
    runtime_root: &Path,
    runtime_library: &Path,
    canonicalize: impl Fn(&Path) -> Result<PathBuf, ()>,
) -> Result<(PathBuf, PathBuf), WorkerError> {
    if runtime_root.as_os_str().is_empty() || runtime_library.as_os_str().is_empty() {
        return Err(WorkerError::Startup);
    }

    let runtime_root = canonicalize(runtime_root).map_err(|_| WorkerError::Startup)?;
    let runtime_library = canonicalize(runtime_library).map_err(|_| WorkerError::Startup)?;
    if !runtime_root.is_absolute()
        || runtime_root.parent().is_none()
        || !runtime_library.is_absolute()
        || runtime_library == runtime_root
        || !runtime_library.starts_with(&runtime_root)
    {
        return Err(WorkerError::Startup);
    }
    Ok((runtime_root, runtime_library))
}

fn asset_path(asset_dir: &Path, filename: &str) -> Result<PathBuf, WorkerError> {
    let path = asset_dir
        .join(filename)
        .canonicalize()
        .map_err(|_| WorkerError::Startup)?;
    if !path.is_file() || !path.starts_with(asset_dir) {
        return Err(WorkerError::Startup);
    }
    Ok(path)
}

fn verify_model(path: &Path, model: &ModelAsset) -> Result<String, WorkerError> {
    let digest = hash_file(path)?;
    if digest != model.sha256 {
        return Err(WorkerError::Startup);
    }
    Ok(digest)
}

fn verify_repo_model(path: &Path, model: &RepoModelAsset) -> Result<String, WorkerError> {
    let digest = hash_file(path)?;
    if digest != model.sha256 {
        return Err(WorkerError::Startup);
    }
    Ok(digest)
}

fn hash_file(path: &Path) -> Result<String, WorkerError> {
    let mut file = File::open(path).map_err(|_| WorkerError::Startup)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|_| WorkerError::Startup)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

fn decode_png(bytes: &[u8], max_pixels: u64) -> Result<RgbImage, ()> {
    if bytes.is_empty() || bytes.len() > protocol::MAX_PNG_BYTES {
        return Err(());
    }
    let dimensions = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png)
        .into_dimensions()
        .map_err(|_| ())?;
    if !protocol::dimensions_within_pixel_limit(dimensions.0, dimensions.1, max_pixels) {
        return Err(());
    }
    let image = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png)
        .decode()
        .map_err(|_| ())?
        .into_rgb8();
    Ok(image)
}

fn limited_json(value: &impl serde::Serialize) -> Result<Vec<u8>, ()> {
    let mut output = LimitedBuffer::new(protocol::MAX_RESPONSE_BYTES);
    serde_json::to_writer(&mut output, value).map_err(|_| ())?;
    Ok(output.into_inner())
}

fn write_error<W: Write>(
    writer: &mut W,
    request_id: &str,
    png_sha256: &str,
    code: ErrorCode,
) -> Result<(), WorkerError> {
    let body = serde_json::to_vec(&ErrorBody { code }).map_err(|_| WorkerError::Protocol)?;
    protocol::write_message(
        writer,
        &Header::Error {
            version: protocol::PROTOCOL_VERSION,
            request_id: request_id.to_string(),
            png_sha256: png_sha256.to_string(),
        },
        &body,
    )
    .map_err(|_| WorkerError::Protocol)?;
    writer.flush().map_err(|_| WorkerError::Protocol)
}

struct LimitedBuffer {
    bytes: Vec<u8>,
    limit: usize,
}

impl LimitedBuffer {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(limit.min(64 * 1024)),
            limit,
        }
    }

    fn into_inner(self) -> Vec<u8> {
        self.bytes
    }
}

impl Write for LimitedBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.bytes.len().saturating_add(bytes.len()) > self.limit {
            return Err(io::Error::new(io::ErrorKind::WriteZero, "response limit"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn private_path(parts: &[&str]) -> PathBuf {
        #[cfg(windows)]
        let mut path = PathBuf::from("C:\\");
        #[cfg(not(windows))]
        let mut path = PathBuf::from("/");
        for part in parts {
            path.push(part);
        }
        path
    }

    fn filesystem_root() -> PathBuf {
        #[cfg(windows)]
        {
            PathBuf::from("C:\\")
        }
        #[cfg(not(windows))]
        {
            PathBuf::from("/")
        }
    }

    #[test]
    fn runtime_root_validation_uses_canonical_paths_and_rejects_symlink_escape() {
        let root_link = private_path(&["install", "member", "runtime-link"]);
        let library_link = root_link.join("onnxruntime.so");
        let canonical_root = private_path(&["install", "member", "runtime"]);
        let canonical_library = canonical_root.join("onnxruntime.so");
        let resolved = canonical_private_runtime_paths(&root_link, &library_link, |path| {
            if path == root_link {
                Ok(canonical_root.clone())
            } else if path == library_link {
                Ok(canonical_library.clone())
            } else {
                Err(())
            }
        })
        .unwrap();
        assert_eq!(
            resolved,
            (canonical_root.clone(), canonical_library.clone())
        );

        let outside_library = private_path(&["outside", "onnxruntime.so"]);
        let escaped = canonical_private_runtime_paths(&root_link, &library_link, |path| {
            if path == root_link {
                Ok(canonical_root.clone())
            } else if path == library_link {
                Ok(outside_library.clone())
            } else {
                Err(())
            }
        });
        assert_eq!(escaped, Err(WorkerError::Startup));

        let sibling_root = private_path(&["install", "member", "runtime"]);
        let sibling_library =
            private_path(&["install", "member", "runtime-other", "onnxruntime.so"]);
        let sibling = canonical_private_runtime_paths(&sibling_root, &sibling_library, |path| {
            Ok(path.to_path_buf())
        });
        assert_eq!(sibling, Err(WorkerError::Startup));

        let root_as_library =
            canonical_private_runtime_paths(&canonical_root, &canonical_root, |path| {
                Ok(path.to_path_buf())
            });
        assert_eq!(root_as_library, Err(WorkerError::Startup));
    }

    #[test]
    fn runtime_root_validation_rejects_empty_and_filesystem_root_inputs() {
        assert_eq!(
            canonical_private_runtime_paths(Path::new(""), Path::new("/runtime/lib.so"), |_| {
                panic!("empty paths are rejected before canonicalization")
            }),
            Err(WorkerError::Startup)
        );
        assert_eq!(
            canonical_private_runtime_paths(Path::new("runtime"), Path::new(""), |_| {
                panic!("empty paths are rejected before canonicalization")
            }),
            Err(WorkerError::Startup)
        );
        assert_eq!(
            canonical_private_runtime_paths(
                &filesystem_root(),
                &private_path(&["runtime", "lib.so"]),
                |path| Ok(path.to_path_buf())
            ),
            Err(WorkerError::Startup)
        );
    }

    #[test]
    fn runtime_commit_fails_closed_without_ort_initialization() {
        assert_eq!(require_runtime_commit(true), Ok(()));
        assert_eq!(require_runtime_commit(false), Err(WorkerError::Startup));
        assert!(!Recipe::load().unwrap().settings.telemetry);
    }

    struct ScratchDir(PathBuf);

    impl ScratchDir {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "solstone-screen-ocr-helper-test-{}-{label}-{id}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn test_recipe_and_manifest(
        asset_dir: &Path,
        pack_dir: &Path,
    ) -> (Recipe, PacksManifest, Vec<u8>, Vec<u8>) {
        let mut recipe = Recipe::load().unwrap();
        let det_bytes = b"synthetic-detector-onnx-v1".to_vec();
        let bundled_rec_bytes = b"synthetic-bundled-tiny-rec".to_vec();
        let bundled_dict_bytes = b"a\nb\n".to_vec();
        let classifier_bytes = b"synthetic-script-classifier-onnx".to_vec();
        std::fs::write(asset_dir.join(&recipe.models.detector.filename), &det_bytes).unwrap();
        std::fs::write(
            asset_dir.join(&recipe.models.recognizer.filename),
            &bundled_rec_bytes,
        )
        .unwrap();
        std::fs::write(
            asset_dir.join(&recipe.models.dictionary.filename),
            &bundled_dict_bytes,
        )
        .unwrap();
        std::fs::write(
            asset_dir.join(&recipe.models.script_classifier.filename),
            &classifier_bytes,
        )
        .unwrap();
        recipe.models.detector.sha256 = protocol::sha256_hex(&det_bytes);
        recipe.models.recognizer.sha256 = protocol::sha256_hex(&bundled_rec_bytes);
        recipe.models.dictionary.materialized_sha256 = protocol::sha256_hex(&bundled_dict_bytes);
        recipe.models.dictionary.materialized_entries = 2;
        recipe.models.script_classifier.sha256 = protocol::sha256_hex(&classifier_bytes);

        let pack_rec_bytes = b"synthetic-regional-te-rec".to_vec();
        let pack_dict_bytes = "తె\nలు\nగు\n".as_bytes().to_vec();
        std::fs::write(pack_dir.join("recognizer.onnx"), &pack_rec_bytes).unwrap();
        std::fs::write(pack_dir.join("dictionary.txt"), &pack_dict_bytes).unwrap();

        let mut manifest = PacksManifest::load().unwrap();
        let te = manifest
            .packs
            .iter_mut()
            .find(|pack| pack.pack_id == "te")
            .unwrap();
        te.recognizer.size_bytes = pack_rec_bytes.len() as u64;
        te.recognizer.sha256 = protocol::sha256_hex(&pack_rec_bytes);
        te.dictionary.size_bytes = pack_dict_bytes.len() as u64;
        te.dictionary.sha256 = protocol::sha256_hex(&pack_dict_bytes);
        te.dictionary.materialized_entries = 3;
        (recipe, manifest, pack_rec_bytes, pack_dict_bytes)
    }

    #[test]
    fn verify_assets_distinguishes_bundled_whole_screen_and_routed_packs() {
        let scratch = ScratchDir::new("pack-verify");
        let asset_dir = scratch.path().join("assets");
        let pack_dir = scratch.path().join("pack-te");
        let ko_dir = scratch.path().join("pack-ko");
        let ja_dir = scratch.path().join("pack-ja");
        for dir in [&asset_dir, &pack_dir, &ko_dir, &ja_dir] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let (recipe, mut manifest, pack_rec_bytes, pack_dict_bytes) =
            test_recipe_and_manifest(&asset_dir, &pack_dir);
        let canonical_asset_dir = asset_dir.canonicalize().unwrap();

        // Populate synthetic korean + japanese line_script packs in manifest.
        let ko_rec = b"synthetic-korean-rec".to_vec();
        let ko_dict = "한\n글\n".as_bytes().to_vec();
        std::fs::write(ko_dir.join("recognizer.onnx"), &ko_rec).unwrap();
        std::fs::write(ko_dir.join("dictionary.txt"), &ko_dict).unwrap();
        let ko = manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap();
        ko.enabled = true;
        ko.routing_mode = RoutingMode::LineScript;
        ko.route_scripts = vec!["ko_hangul".into()];
        ko.recognizer.size_bytes = ko_rec.len() as u64;
        ko.recognizer.sha256 = protocol::sha256_hex(&ko_rec);
        ko.dictionary.size_bytes = ko_dict.len() as u64;
        ko.dictionary.sha256 = protocol::sha256_hex(&ko_dict);
        ko.dictionary.materialized_entries = 2;

        let ja_rec = b"synthetic-japanese-rec".to_vec();
        let ja_dict = "あ\nい\n".as_bytes().to_vec();
        std::fs::write(ja_dir.join("recognizer.onnx"), &ja_rec).unwrap();
        std::fs::write(ja_dir.join("dictionary.txt"), &ja_dict).unwrap();
        let ja = manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "japanese")
            .unwrap();
        ja.enabled = true;
        ja.routing_mode = RoutingMode::LineScript;
        ja.route_scripts = vec!["ja_kana".into()];
        ja.recognizer.size_bytes = ja_rec.len() as u64;
        ja.recognizer.sha256 = protocol::sha256_hex(&ja_rec);
        ja.dictionary.size_bytes = ja_dict.len() as u64;
        ja.dictionary.sha256 = protocol::sha256_hex(&ja_dict);
        ja.dictionary.materialized_entries = 2;

        let bundled =
            verify_assets_and_packs(&canonical_asset_dir, None, &[], &recipe, None).unwrap();
        assert_eq!(
            bundled.script_classifier_sha256,
            recipe.models.script_classifier.sha256
        );
        assert!(bundled.routed_packs.is_empty());

        let pack_opts = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: pack_dir.clone(),
        };
        let regional = verify_assets_and_packs(
            &canonical_asset_dir,
            Some(&pack_opts),
            &[],
            &recipe,
            Some(&manifest),
        )
        .unwrap();
        assert_eq!(regional.detector_sha256, bundled.detector_sha256);
        assert_eq!(
            regional.recognizer_sha256,
            protocol::sha256_hex(&pack_rec_bytes)
        );
        assert_eq!(
            regional.dictionary_sha256,
            protocol::sha256_hex(&pack_dict_bytes)
        );

        // Passing a LineScript pack as whole-screen --pack-id must fail closed.
        let ko_opts = PackOverrideOptions {
            pack_id: "korean".into(),
            pack_dir: ko_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&ko_opts),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Passing a WholeScreen pack as --routed-pack-id must fail closed.
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&pack_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Valid multi-routed pack verification preserves bundled base and sorts by pack_id.
        let ja_opts = PackOverrideOptions {
            pack_id: "japanese".into(),
            pack_dir: ja_dir.clone(),
        };
        let routed = verify_assets_and_packs(
            &canonical_asset_dir,
            None,
            &[ko_opts.clone(), ja_opts.clone()],
            &recipe,
            Some(&manifest),
        )
        .unwrap();
        assert_eq!(routed.recognizer_sha256, bundled.recognizer_sha256);
        assert_eq!(routed.dictionary_sha256, bundled.dictionary_sha256);
        assert_eq!(routed.routed_packs.len(), 2);
        assert_eq!(routed.routed_packs[0].pack_id, "japanese");
        assert_eq!(routed.routed_packs[1].pack_id, "korean");

        // Overlapping route_scripts across two routed packs must fail closed.
        let mut overlap_manifest = manifest.clone();
        overlap_manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "japanese")
            .unwrap()
            .route_scripts = vec!["ko_hangul".into()];
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                &[ko_opts.clone(), ja_opts],
                &recipe,
                Some(&overlap_manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Dormant routed pack must fail closed.
        let mut dormant_manifest = manifest.clone();
        dormant_manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap()
            .enabled = false;
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&ko_opts),
                &recipe,
                Some(&dormant_manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Unknown, dormant, relative-dir, and filesystem-root whole-screen & routed packs must fail closed.
        let unknown_whole = PackOverrideOptions {
            pack_id: "unknown".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&unknown_whole),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        let unknown_routed = PackOverrideOptions {
            pack_id: "unknown".into(),
            pack_dir: ko_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&unknown_routed),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        let dormant_whole = PackOverrideOptions {
            pack_id: "arabic".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&dormant_whole),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        for bad_dir in [PathBuf::from("relative/pack"), filesystem_root()] {
            let bad_whole = PackOverrideOptions {
                pack_id: "te".into(),
                pack_dir: bad_dir.clone(),
            };
            assert_eq!(
                verify_assets_and_packs(
                    &canonical_asset_dir,
                    Some(&bad_whole),
                    &[],
                    &recipe,
                    Some(&manifest),
                )
                .unwrap_err(),
                WorkerError::Startup
            );
            let bad_routed = PackOverrideOptions {
                pack_id: "korean".into(),
                pack_dir: bad_dir,
            };
            assert_eq!(
                verify_assets_and_packs(
                    &canonical_asset_dir,
                    None,
                    std::slice::from_ref(&bad_routed),
                    &recipe,
                    Some(&manifest),
                )
                .unwrap_err(),
                WorkerError::Startup
            );
        }

        // Same-size tampered whole-screen recognizer & dictionary must fail closed.
        let mut tampered_rec = pack_rec_bytes.clone();
        tampered_rec[0] ^= 0xff;
        std::fs::write(pack_dir.join("recognizer.onnx"), &tampered_rec).unwrap();
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&pack_opts),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(pack_dir.join("recognizer.onnx"), &pack_rec_bytes).unwrap();

        let mut tampered_dict = pack_dict_bytes.clone();
        tampered_dict[0] ^= 0x01;
        std::fs::write(pack_dir.join("dictionary.txt"), &tampered_dict).unwrap();
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&pack_opts),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(pack_dir.join("dictionary.txt"), &pack_dict_bytes).unwrap();

        // Same-size tampered routed recognizer & dictionary must fail closed.
        let mut tampered_ko_rec = ko_rec.clone();
        tampered_ko_rec[0] ^= 0xff;
        std::fs::write(ko_dir.join("recognizer.onnx"), &tampered_ko_rec).unwrap();
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&ko_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(ko_dir.join("recognizer.onnx"), &ko_rec).unwrap();

        let mut tampered_ko_dict = ko_dict.clone();
        tampered_ko_dict[0] ^= 0x01;
        std::fs::write(ko_dir.join("dictionary.txt"), &tampered_ko_dict).unwrap();
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&ko_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(ko_dir.join("dictionary.txt"), &ko_dict).unwrap();

        // Tampered bundled detector.onnx MUST fail closed even in whole-screen and routed pack modes.
        let orig_det = std::fs::read(asset_dir.join(&recipe.models.detector.filename)).unwrap();
        std::fs::write(
            asset_dir.join(&recipe.models.detector.filename),
            b"tampered-detector-onnx-v1!",
        )
        .unwrap();
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&pack_opts),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&ko_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(asset_dir.join(&recipe.models.detector.filename), &orig_det).unwrap();

        // Tampered script_classifier.onnx MUST fail closed in bundled, whole-screen, and routed modes.
        std::fs::write(
            asset_dir.join(&recipe.models.script_classifier.filename),
            b"tampered-classifier",
        )
        .unwrap();
        assert_eq!(
            verify_assets_and_packs(&canonical_asset_dir, None, &[], &recipe, None).unwrap_err(),
            WorkerError::Startup
        );
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&pack_opts),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&ko_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
    }

    #[cfg(unix)]
    #[test]
    fn verify_pack_rejects_leaf_symlinks_but_allows_ancestor_symlink() {
        use std::os::unix::fs::symlink;

        let scratch = ScratchDir::new("pack-symlinks");
        let asset_dir = scratch.path().join("assets");
        let real_parent = scratch.path().join("real-parent");
        let pack_dir = real_parent.join("pack-te");
        let outside = scratch.path().join("outside");
        std::fs::create_dir_all(&asset_dir).unwrap();
        std::fs::create_dir_all(&pack_dir).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        let (recipe, manifest, pack_rec_bytes, _) = test_recipe_and_manifest(&asset_dir, &pack_dir);
        let canonical_asset_dir = asset_dir.canonicalize().unwrap();

        let linked_parent = scratch.path().join("linked-parent");
        symlink(&real_parent, &linked_parent).unwrap();
        let via_ancestor = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: linked_parent.join("pack-te"),
        };
        assert!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&via_ancestor),
                &[],
                &recipe,
                Some(&manifest),
            )
            .is_ok()
        );

        let leaf_pack_link = scratch.path().join("leaf-pack-link");
        symlink(&pack_dir, &leaf_pack_link).unwrap();
        let via_leaf_dir = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: leaf_pack_link,
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&via_leaf_dir),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        let outside_rec = outside.join("recognizer.onnx");
        std::fs::write(&outside_rec, &pack_rec_bytes).unwrap();
        std::fs::remove_file(pack_dir.join("recognizer.onnx")).unwrap();
        symlink(&outside_rec, pack_dir.join("recognizer.onnx")).unwrap();
        let via_leaf_member = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                Some(&via_leaf_member),
                &[],
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Identical leaf-symlink rejections for --routed-pack-dir and routed pack members.
        let ko_dir = real_parent.join("pack-ko");
        std::fs::create_dir_all(&ko_dir).unwrap();
        let ko_rec = b"synthetic-routed-ko-rec".to_vec();
        let ko_dict = "한\n글\n".as_bytes().to_vec();
        std::fs::write(ko_dir.join("recognizer.onnx"), &ko_rec).unwrap();
        std::fs::write(ko_dir.join("dictionary.txt"), &ko_dict).unwrap();
        let mut routed_manifest = manifest.clone();
        let ko_entry = routed_manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .unwrap();
        ko_entry.enabled = true;
        ko_entry.routing_mode = RoutingMode::LineScript;
        ko_entry.route_scripts = vec!["ko_hangul".into()];
        ko_entry.recognizer.size_bytes = ko_rec.len() as u64;
        ko_entry.recognizer.sha256 = protocol::sha256_hex(&ko_rec);
        ko_entry.dictionary.size_bytes = ko_dict.len() as u64;
        ko_entry.dictionary.sha256 = protocol::sha256_hex(&ko_dict);
        ko_entry.dictionary.materialized_entries = 2;

        let routed_via_ancestor = PackOverrideOptions {
            pack_id: "korean".into(),
            pack_dir: linked_parent.join("pack-ko"),
        };
        assert!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&routed_via_ancestor),
                &recipe,
                Some(&routed_manifest),
            )
            .is_ok()
        );

        let leaf_ko_link = scratch.path().join("leaf-ko-link");
        symlink(&ko_dir, &leaf_ko_link).unwrap();
        let routed_via_leaf_dir = PackOverrideOptions {
            pack_id: "korean".into(),
            pack_dir: leaf_ko_link,
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&routed_via_leaf_dir),
                &recipe,
                Some(&routed_manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        let outside_ko_rec = outside.join("ko-recognizer.onnx");
        std::fs::write(&outside_ko_rec, &ko_rec).unwrap();
        std::fs::remove_file(ko_dir.join("recognizer.onnx")).unwrap();
        symlink(&outside_ko_rec, ko_dir.join("recognizer.onnx")).unwrap();
        let routed_via_leaf_member = PackOverrideOptions {
            pack_id: "korean".into(),
            pack_dir: ko_dir,
        };
        assert_eq!(
            verify_assets_and_packs(
                &canonical_asset_dir,
                None,
                std::slice::from_ref(&routed_via_leaf_member),
                &recipe,
                Some(&routed_manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
    }

    #[test]
    fn dispatch_cropped_lines_preserves_reading_order_keeps_unused_lazy_and_fails_on_mismatch() {
        // Construct 5 cropped lines with non-monotonic wh_ratio (simulating a dropped crop
        // between box 1 and box 2 so crop_slot stays dense 0..5 while bboxes are sparse).
        let make_line = |slot: usize, w: u32, h: u32, tag: u8| CroppedLine {
            crop_slot: slot,
            bbox: BoundingBox::from_coords(
                0.0,
                (slot * 20) as f32,
                w as f32,
                (slot * 20 + 16) as f32,
            ),
            image: Arc::new(RgbImage::from_pixel(w, h, Rgb([tag, 0, 0]))),
            wh_ratio: w as f32 / h as f32,
        };
        let lines = vec![
            make_line(0, 120, 20, 10), // Base, ratio 6.0
            make_line(1, 40, 20, 20),  // Routed(0), ratio 2.0
            make_line(2, 60, 20, 30),  // Base, ratio 3.0 (smaller ratio than slot 0!)
            make_line(3, 160, 20, 40), // Routed(0), ratio 8.0
            make_line(4, 20, 20, 50),  // Base, ratio 1.0
        ];
        let targets = vec![
            RouteTarget::Base,
            RouteTarget::Routed(0),
            RouteTarget::Base,
            RouteTarget::Routed(0),
            RouteTarget::Base,
        ];
        let mut slot1_called = false;
        let out = dispatch_cropped_lines(&lines, &targets, 2, 2, |target, batch| {
            if target == RouteTarget::Routed(1) {
                slot1_called = true;
            }
            let prefix = match target {
                RouteTarget::Base => "base",
                RouteTarget::Routed(s) => {
                    if s == 0 {
                        "ko"
                    } else {
                        "unused"
                    }
                }
            };
            let texts = batch
                .iter()
                .map(|img| format!("{prefix}:{}", img.get_pixel(0, 0)[0]))
                .collect();
            let scores = vec![0.95; batch.len()];
            Ok((texts, scores))
        })
        .unwrap();

        assert!(
            !slot1_called,
            "unused routed slot must never be initialized or called"
        );
        let texts: Vec<&str> = out.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(
            texts,
            vec!["base:10", "ko:20", "base:30", "ko:40", "base:50"]
        );

        // Recognizer length mismatch must fail closed.
        let mismatch = dispatch_cropped_lines(&lines, &targets, 2, 2, |_, _| {
            Ok((vec!["only-one".into()], vec![0.9]))
        });
        assert_eq!(mismatch, Err(ErrorCode::InferenceFailed));

        // Recognizer error must fail closed.
        let err = dispatch_cropped_lines(&lines, &targets, 2, 2, |_, _| {
            Err(ErrorCode::InferenceFailed)
        });
        assert_eq!(err, Err(ErrorCode::InferenceFailed));
    }

    #[test]
    fn lazy_recognizer_read_rejects_toctou_tamper_size_change_and_symlink() {
        let scratch = ScratchDir::new("lazy-toctou");
        let model_path = scratch.path().join("recognizer.onnx");
        let original = b"verified-lazy-korean-model-bytes";
        let expected_sha = protocol::sha256_hex(original);
        std::fs::write(&model_path, original).unwrap();

        let loaded =
            read_verified_lazy_model_bytes(&model_path, original.len() as u64, &expected_sha)
                .unwrap();
        assert_eq!(loaded, original);

        // Same-size mutation after startup must fail closed.
        let mut tampered = original.to_vec();
        tampered[0] ^= 0x01;
        std::fs::write(&model_path, &tampered).unwrap();
        assert_eq!(
            read_verified_lazy_model_bytes(&model_path, original.len() as u64, &expected_sha),
            Err(ErrorCode::InferenceFailed)
        );

        // Size change must fail closed.
        std::fs::write(&model_path, b"short").unwrap();
        assert_eq!(
            read_verified_lazy_model_bytes(&model_path, original.len() as u64, &expected_sha),
            Err(ErrorCode::InferenceFailed)
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = scratch.path().join("outside.onnx");
            std::fs::write(&outside, original).unwrap();
            std::fs::remove_file(&model_path).unwrap();
            symlink(&outside, &model_path).unwrap();
            assert_eq!(
                read_verified_lazy_model_bytes(&model_path, original.len() as u64, &expected_sha),
                Err(ErrorCode::InferenceFailed)
            );
        }
    }

    fn strip_ws(text: &str) -> String {
        text.chars().filter(|ch| !ch.is_whitespace()).collect()
    }

    fn levenshtein(a: &[char], b: &[char]) -> usize {
        let mut prev: Vec<usize> = (0..=b.len()).collect();
        let mut curr = vec![0; b.len() + 1];
        for (i, ca) in a.iter().enumerate() {
            curr[0] = i + 1;
            for (j, cb) in b.iter().enumerate() {
                let cost = usize::from(ca != cb);
                curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
            }
            std::mem::swap(&mut prev, &mut curr);
        }
        prev[b.len()]
    }

    fn is_hangul(ch: char) -> bool {
        ('\u{AC00}'..='\u{D7AF}').contains(&ch)
            || ('\u{1100}'..='\u{11FF}').contains(&ch)
            || ('\u{3130}'..='\u{318F}').contains(&ch)
    }

    fn is_cjk_ideograph(ch: char) -> bool {
        ('\u{4E00}'..='\u{9FFF}').contains(&ch)
    }

    fn filtered_multiset_hits(
        truth: &str,
        pred: &str,
        pred_fn: fn(char) -> bool,
    ) -> (usize, usize) {
        let mut truth_counts: BTreeMap<char, usize> = BTreeMap::new();
        let mut pred_counts: BTreeMap<char, usize> = BTreeMap::new();
        let mut total = 0_usize;
        for ch in truth.chars().filter(|&c| pred_fn(c)) {
            *truth_counts.entry(ch).or_default() += 1;
            total += 1;
        }
        for ch in pred.chars().filter(|&c| pred_fn(c)) {
            *pred_counts.entry(ch).or_default() += 1;
        }
        let hits: usize = truth_counts
            .iter()
            .map(|(ch, &count)| count.min(pred_counts.get(ch).copied().unwrap_or(0)))
            .sum();
        (hits, total)
    }

    fn hangul_multiset_hits(truth: &str, pred: &str) -> (usize, usize) {
        filtered_multiset_hits(truth, pred, is_hangul)
    }

    fn assert_non_vacuous_match(context: &str, tag: &str, truth: &str, got: &str, cer: f64) {
        if tag == "ja_line" {
            // Bundled PP-OCRv6_tiny carries Kanji + English (not Kana), and korean
            // only routes ko_hangul; verify genuine Kanji detection on the paired crop.
            let (kanji_hits, kanji_total) = filtered_multiset_hits(truth, got, is_cjk_ideograph);
            assert!(
                kanji_total >= 4 && kanji_hits * 2 >= kanji_total,
                "{context} row ({tag}) failed Kanji detection bound ({kanji_hits}/{kanji_total}): truth={truth:?} got={got:?}"
            );
        } else {
            assert!(
                cer <= 0.15,
                "{context} row ({tag}) failed CER bound ({cer:.3}): truth={truth:?} got={got:?}"
            );
        }
    }

    fn match_distinct_region<'a>(
        truth: &str,
        candidates: &'a [Region],
        used: &mut std::collections::BTreeSet<usize>,
    ) -> (usize, &'a str, f64) {
        let t_chars: Vec<char> = strip_ws(truth).chars().collect();
        let (idx, region, edits) = candidates
            .iter()
            .enumerate()
            .filter(|(idx, _)| !used.contains(idx))
            .map(|(idx, region)| {
                let c_chars: Vec<char> = strip_ws(&region.text).chars().collect();
                (idx, region, levenshtein(&t_chars, &c_chars))
            })
            .min_by_key(|(_, _, edits)| *edits)
            .expect("candidate regions must contain an unmatched region for every manifest row");
        used.insert(idx);
        let cer = edits as f64 / t_chars.len().max(1) as f64;
        (idx, region.text.as_str(), cer)
    }

    #[test]
    #[ignore = "requires staged ORT 1.31.0 runtime, bundled models, and local korean pack"]
    fn mixed_script_real_onnx_routes_korean_and_preserves_chinese_japanese_lines() {
        let asset_dir = PathBuf::from(
            std::env::var_os("SOLSTONE_OCR_TEST_ASSET_DIR")
                .expect("SOLSTONE_OCR_TEST_ASSET_DIR must point to staged helper models dir"),
        )
        .canonicalize()
        .expect("canonicalize SOLSTONE_OCR_TEST_ASSET_DIR");
        let runtime_lib = PathBuf::from(
            std::env::var_os("SOLSTONE_OCR_TEST_RUNTIME_LIB")
                .expect("SOLSTONE_OCR_TEST_RUNTIME_LIB must point to libonnxruntime 1.31.0"),
        )
        .canonicalize()
        .expect("canonicalize SOLSTONE_OCR_TEST_RUNTIME_LIB");
        let ko_pack_dir = PathBuf::from(
            std::env::var_os("SOLSTONE_OCR_TEST_KOREAN_PACK_DIR")
                .expect("SOLSTONE_OCR_TEST_KOREAN_PACK_DIR must point to staged korean pack dir"),
        )
        .canonicalize()
        .expect("canonicalize SOLSTONE_OCR_TEST_KOREAN_PACK_DIR");

        unsafe {
            std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
            std::env::remove_var("ORT_DYLIB_PATH");
        }
        let _ = ort::init_from(&runtime_lib)
            .expect("init ORT")
            .with_telemetry(false)
            .commit();

        let recipe = Recipe::load().expect("load recipe");
        let mut manifest = PacksManifest::load().expect("load packs manifest");
        manifest
            .packs
            .iter_mut()
            .find(|p| p.pack_id == "korean")
            .expect("korean pack declared")
            .enabled = true;

        let bundled_verified =
            verify_assets_and_packs(&asset_dir, None, &[], &recipe, None).expect("verify bundled");
        let ko_opts = PackOverrideOptions {
            pack_id: "korean".into(),
            pack_dir: ko_pack_dir,
        };
        let routed_verified = verify_assets_and_packs(
            &asset_dir,
            None,
            std::slice::from_ref(&ko_opts),
            &recipe,
            Some(&manifest),
        )
        .expect("verify routed korean");

        let mut bundled = OcrPipeline::from_verified(&bundled_verified, &recipe).expect("bundled");
        let mut routed = OcrPipeline::from_verified(&routed_verified, &recipe).expect("routed");
        assert!(
            !routed.routed_session_loaded("korean"),
            "korean ORT session must start unloaded (lazy)"
        );

        let fixtures_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("test-fixtures");
        let manifest_json: serde_json::Value = serde_json::from_slice(
            &std::fs::read(fixtures_dir.join("manifest.json")).expect("read manifest.json"),
        )
        .expect("parse manifest.json");

        // 1. Control screen (Chinese + Japanese + English only): verify every manifest
        //    category is actually detected with bounded CER, zero crops route to korean,
        //    and the lazy korean ORT session stays unloaded.
        let ctrl_png =
            std::fs::read(fixtures_dir.join("ctrl_zh_ja_en_only.png")).expect("read ctrl png");
        let ctrl_img =
            decode_png(&ctrl_png, recipe.limits.max_decoded_pixels).expect("decode ctrl");
        let (cw, ch) = ctrl_img.dimensions();
        let ctrl_bundled = bundled
            .recognize(ctrl_img.clone(), cw, ch)
            .expect("bundled ctrl");
        let ctrl_routed = routed.recognize(ctrl_img, cw, ch).expect("routed ctrl");
        assert_eq!(
            ctrl_routed.regions.len(),
            ctrl_bundled.regions.len(),
            "control screen must preserve exact 1:1 region count with bundled tiny"
        );
        let ctrl_rows = manifest_json["ctrl_zh_ja_en_only.png"]
            .as_array()
            .expect("ctrl rows");
        let mut ctrl_used = std::collections::BTreeSet::new();
        let mut ctrl_categories: BTreeMap<&str, usize> = BTreeMap::new();
        for row in ctrl_rows {
            let tag = row["tag"].as_str().unwrap();
            let truth = row["text"].as_str().unwrap();
            let (idx, line, cer) =
                match_distinct_region(truth, &ctrl_routed.regions, &mut ctrl_used);
            assert_non_vacuous_match("control screen", tag, truth, line, cer);
            assert_eq!(
                ctrl_routed.regions[idx].points, ctrl_bundled.regions[idx].points,
                "control screen row ({tag}) geometry diverged from bundled tiny"
            );
            *ctrl_categories.entry(tag).or_default() += 1;
        }
        for required_tag in ["zh_line", "ja_line", "en_code"] {
            assert!(
                ctrl_categories.get(required_tag).copied().unwrap_or(0) > 0,
                "control screen missing detected fixture category {required_tag}"
            );
        }
        assert!(
            !routed.routed_session_loaded("korean"),
            "pure Chinese/Japanese/English screen must NOT load lazy korean recognizer"
        );
        assert!(
            routed.last_region_route_packs().iter().all(Option::is_none),
            "control screen must route zero crops to korean: {:?}",
            routed.last_region_route_packs()
        );
        assert_eq!(
            ctrl_routed.regions, ctrl_bundled.regions,
            "control screen output must be byte-identical to bundled tiny"
        );

        // 2. Mixed screen (Korean + Chinese + Japanese + English):
        let mixed_png =
            std::fs::read(fixtures_dir.join("mixed_ko_zh_ja_en.png")).expect("read mixed png");
        let mixed_img =
            decode_png(&mixed_png, recipe.limits.max_decoded_pixels).expect("decode mixed");
        let (mw, mh) = mixed_img.dimensions();
        let mixed_bundled = bundled
            .recognize(mixed_img.clone(), mw, mh)
            .expect("bundled mixed");
        let mixed_routed = routed.recognize(mixed_img, mw, mh).expect("routed mixed");
        assert!(
            routed.routed_session_loaded("korean"),
            "mixed Korean screen must lazily load korean recognizer"
        );
        assert_eq!(
            routed.last_region_route_packs().len(),
            mixed_routed.regions.len()
        );
        assert_eq!(
            mixed_routed.regions.len(),
            mixed_bundled.regions.len(),
            "routing must preserve exact 1:1 region count with bundled tiny"
        );

        let rows = manifest_json["mixed_ko_zh_ja_en.png"]
            .as_array()
            .expect("mixed rows");
        let mut mixed_used = std::collections::BTreeSet::new();
        let mut ko_region_indices = std::collections::BTreeSet::new();
        let mut ko_truth_chars = 0_usize;
        let mut ko_edits = 0_usize;
        let mut ko_hangul_total = 0_usize;
        let mut ko_hangul_routed_hits = 0_usize;
        let mut ko_hangul_bundled_hits = 0_usize;
        let mut non_ko_checked = 0_usize;
        let mut category_counts: BTreeMap<&str, usize> = BTreeMap::new();

        for row in rows {
            let tag = row["tag"].as_str().unwrap();
            let truth = row["text"].as_str().unwrap();
            let (routed_idx, routed_line, cer) =
                match_distinct_region(truth, &mixed_routed.regions, &mut mixed_used);
            let bundled_region = &mixed_bundled.regions[routed_idx];
            assert_eq!(
                mixed_routed.regions[routed_idx].points, bundled_region.points,
                "row ({tag}) paired region geometry diverged between routed and bundled pipelines"
            );
            assert_non_vacuous_match("mixed screen", tag, truth, routed_line, cer);
            let routed_pack = routed.last_region_route_packs()[routed_idx].as_deref();
            *category_counts.entry(tag).or_default() += 1;
            if tag.starts_with("ko_") {
                ko_region_indices.insert(routed_idx);
                assert_eq!(
                    routed_pack,
                    Some("korean"),
                    "Korean line ({tag}) was not routed to korean: truth={truth:?} routed={routed_line:?}"
                );
                let t_ns: Vec<char> = strip_ws(truth).chars().collect();
                let r_ns: Vec<char> = strip_ws(routed_line).chars().collect();
                ko_truth_chars += t_ns.len();
                ko_edits += levenshtein(&t_ns, &r_ns);
                let (r_hits, total) = hangul_multiset_hits(truth, routed_line);
                let (b_hits, _) = hangul_multiset_hits(truth, &bundled_region.text);
                ko_hangul_total += total;
                ko_hangul_routed_hits += r_hits;
                ko_hangul_bundled_hits += b_hits;
            } else {
                non_ko_checked += 1;
                assert_eq!(
                    routed_pack, None,
                    "non-Korean line ({tag}) falsely routed to {routed_pack:?}: truth={truth:?} routed={routed_line:?}"
                );
                assert_eq!(
                    mixed_routed.regions[routed_idx], *bundled_region,
                    "non-Korean line ({tag}) regressed vs bundled tiny: truth={truth:?} routed={routed_line:?} bundled={:?}",
                    bundled_region.text
                );
            }
        }

        // Every region not matched to a Korean manifest row (including any extra/split
        // detections) must route zero crops to korean and remain identical to bundled tiny.
        for idx in 0..mixed_routed.regions.len() {
            if !ko_region_indices.contains(&idx) {
                assert_eq!(
                    routed.last_region_route_packs()[idx],
                    None,
                    "extra/non-Korean region {idx} falsely routed to {:?}: {:?}",
                    routed.last_region_route_packs()[idx],
                    mixed_routed.regions[idx].text
                );
                assert_eq!(
                    mixed_routed.regions[idx], mixed_bundled.regions[idx],
                    "extra/non-Korean region {idx} diverged from bundled tiny"
                );
            }
        }

        for required_tag in [
            "ko_pure",
            "ko_mixed_ascii",
            "ko_short_ui",
            "zh_line",
            "ja_line",
            "en_code",
        ] {
            assert!(
                category_counts.get(required_tag).copied().unwrap_or(0) > 0,
                "missing required fixture category {required_tag}"
            );
        }
        assert!(
            non_ko_checked >= 6,
            "expected >=6 non-Korean lines verified"
        );
        assert!(ko_hangul_total >= 25, "expected >=25 Hangul chars verified");
        let hangul_recall = ko_hangul_routed_hits as f64 / ko_hangul_total as f64;
        let ko_cer = ko_edits as f64 / ko_truth_chars as f64;
        let bundled_hangul_recall = ko_hangul_bundled_hits as f64 / ko_hangul_total as f64;
        eprintln!(
            "mixed_script_real_onnx: ctrl_categories={ctrl_categories:?} mixed_categories={category_counts:?} ko_hangul_recall={hangul_recall:.4} ({ko_hangul_routed_hits}/{ko_hangul_total}) ko_cer_ns={ko_cer:.4} ({ko_edits}/{ko_truth_chars}) bundled_hangul_recall={bundled_hangul_recall:.4} ({ko_hangul_bundled_hits}/{ko_hangul_total}) non_ko_checked={non_ko_checked} total_regions={}",
            mixed_routed.regions.len()
        );
        assert_eq!(
            ko_hangul_bundled_hits, 0,
            "negative twin failed: bundled tiny unexpectedly read Hangul ({bundled_hangul_recall:.4})"
        );
        assert!(
            hangul_recall >= 0.98,
            "routed korean Hangul recall {hangul_recall:.4} < 0.98"
        );
        assert!(ko_cer <= 0.02, "routed korean CER(ns) {ko_cer:.4} > 0.02");
    }
}
