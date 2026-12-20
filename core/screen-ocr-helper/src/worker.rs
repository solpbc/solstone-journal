// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::packs::PacksManifest;
use crate::protocol::{self, ErrorBody, ErrorCode, Header, ReadyIdentity, Region, ResponseBody};
use crate::recipe::{ModelAsset, Recipe};
use crate::{PackOverrideOptions, WorkerError, WorkerOptions};
use image::{ImageFormat, ImageReader, RgbImage};
use oar_ocr::core::config::{OrtExecutionProvider, OrtSessionConfig};
use oar_ocr::domain::tasks::{TextDetectionConfig, TextRecognitionConfig};
use oar_ocr::oarocr::{OAROCR, OAROCRBuilder};
use oar_ocr::processors::LimitType;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};

pub(crate) fn run(options: WorkerOptions, recipe: Recipe) -> Result<(), WorkerError> {
    let (ocr, identity) = initialize(options, &recipe)?;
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
        let response = match recognize(&ocr, image, width, height) {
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

fn initialize(
    options: WorkerOptions,
    recipe: &Recipe,
) -> Result<(OAROCR, ReadyIdentity), WorkerError> {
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

    let verified = if let Some(pack_opts) = options.pack.as_ref() {
        let manifest = PacksManifest::load().map_err(|_| WorkerError::Startup)?;
        verify_assets_and_optional_pack(&asset_dir, Some(pack_opts), recipe, Some(&manifest))?
    } else {
        verify_assets_and_optional_pack(&asset_dir, None, recipe, None)?
    };
    let VerifiedAssets {
        detector_path,
        recognizer_path,
        dictionary_path,
        detector_sha256,
        recognizer_sha256,
        dictionary_sha256,
    } = verified;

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
    let ocr = OAROCRBuilder::new(&detector_path, &recognizer_path, &dictionary_path)
        .text_detection_config(detection_config)
        .text_recognition_config(recognition_config)
        .ort_session(ort_config)
        .image_batch_size(recipe.settings.image_batch_size)
        .region_batch_size(recipe.settings.region_batch_size)
        .build()
        .map_err(|_| WorkerError::Startup)?;

    let identity = ReadyIdentity {
        protocol_version: recipe.protocol_version,
        recipe_sha256: recipe.identity(),
        helper_sha256,
        detector_sha256,
        recognizer_sha256,
        dictionary_sha256,
        runtime_sha256,
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        settings: recipe.settings.clone(),
        limits: recipe.limits.clone(),
    };
    Ok((ocr, identity))
}

#[derive(Debug)]
struct VerifiedAssets {
    detector_path: PathBuf,
    recognizer_path: PathBuf,
    dictionary_path: PathBuf,
    detector_sha256: String,
    recognizer_sha256: String,
    dictionary_sha256: String,
}

fn verify_assets_and_optional_pack(
    canonical_asset_dir: &Path,
    pack_override: Option<&PackOverrideOptions>,
    recipe: &Recipe,
    manifest: Option<&PacksManifest>,
) -> Result<VerifiedAssets, WorkerError> {
    let detector_path = asset_path(canonical_asset_dir, &recipe.models.detector.filename)?;
    let detector_sha256 = verify_model(&detector_path, &recipe.models.detector)?;

    if let Some(pack_opts) = pack_override {
        let manifest = manifest.ok_or(WorkerError::Startup)?;
        let pack = manifest
            .find_active(&pack_opts.pack_id)
            .ok_or(WorkerError::Startup)?;
        let canonical_pack_dir = validate_pack_dir(&pack_opts.pack_dir)?;
        let recognizer_path = validate_pack_member(
            &pack_opts.pack_dir,
            &canonical_pack_dir,
            &pack.recognizer.filename,
            pack.recognizer.size_bytes,
        )?;
        let recognizer_sha256 = hash_file(&recognizer_path)?;
        if recognizer_sha256 != pack.recognizer.sha256 {
            return Err(WorkerError::Startup);
        }

        let dictionary_path = validate_pack_member(
            &pack_opts.pack_dir,
            &canonical_pack_dir,
            &pack.dictionary.filename,
            pack.dictionary.size_bytes,
        )?;
        if pack.dictionary.size_bytes > recipe.limits.max_dictionary_bytes as u64 {
            return Err(WorkerError::Startup);
        }
        let dictionary_sha256 = verify_dictionary_file(
            &dictionary_path,
            Some(pack.dictionary.size_bytes),
            recipe.limits.max_dictionary_bytes,
            &pack.dictionary.sha256,
            pack.dictionary.materialized_entries,
            pack.dictionary.materialized_final_newline,
        )?;
        return Ok(VerifiedAssets {
            detector_path,
            recognizer_path,
            dictionary_path,
            detector_sha256,
            recognizer_sha256,
            dictionary_sha256,
        });
    }

    let recognizer_path = asset_path(canonical_asset_dir, &recipe.models.recognizer.filename)?;
    let dictionary_path = asset_path(canonical_asset_dir, &recipe.models.dictionary.filename)?;
    let recognizer_sha256 = verify_model(&recognizer_path, &recipe.models.recognizer)?;
    let dictionary_sha256 = verify_dictionary_file(
        &dictionary_path,
        None,
        recipe.limits.max_dictionary_bytes,
        &recipe.models.dictionary.materialized_sha256,
        recipe.models.dictionary.materialized_entries,
        recipe.models.dictionary.materialized_final_newline,
    )?;

    Ok(VerifiedAssets {
        detector_path,
        recognizer_path,
        dictionary_path,
        detector_sha256,
        recognizer_sha256,
        dictionary_sha256,
    })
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
) -> Result<String, WorkerError> {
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
    if dictionary_sha256 != expected_sha256
        || (require_final_newline && !dictionary_bytes.ends_with(b"\n"))
        || dictionary.lines().count() != expected_entries
    {
        return Err(WorkerError::Startup);
    }
    Ok(dictionary_sha256)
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

fn recognize(
    ocr: &OAROCR,
    image: RgbImage,
    width: u32,
    height: u32,
) -> Result<ResponseBody, ErrorCode> {
    let result = ocr
        .predict(vec![image])
        .map_err(|_| ErrorCode::InferenceFailed)?;
    let result = result.first().ok_or(ErrorCode::InferenceFailed)?;
    if result.text_regions.len() > protocol::MAX_REGIONS {
        return Err(ErrorCode::ResponseLimit);
    }
    let mut regions = Vec::with_capacity(result.text_regions.len());
    for region in &result.text_regions {
        let Some(text) = &region.text else {
            continue;
        };
        if text.len() > protocol::MAX_TEXT_BYTES
            || region.bounding_box.points.is_empty()
            || region.bounding_box.points.len() > protocol::MAX_GEOMETRY_POINTS
            || region
                .confidence
                .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
            || region.bounding_box.points.iter().any(|point| {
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
            text: text.to_string(),
            confidence: region.confidence,
            points: region
                .bounding_box
                .points
                .iter()
                .map(|point| protocol::Point {
                    x: point.x,
                    y: point.y,
                })
                .collect(),
        });
    }
    Ok(ResponseBody { regions })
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
        recipe.models.detector.sha256 = protocol::sha256_hex(&det_bytes);
        recipe.models.recognizer.sha256 = protocol::sha256_hex(&bundled_rec_bytes);
        recipe.models.dictionary.materialized_sha256 = protocol::sha256_hex(&bundled_dict_bytes);
        recipe.models.dictionary.materialized_entries = 2;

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
    fn verify_assets_distinguishes_bundled_and_pack_digests_and_enforces_detector() {
        let scratch = ScratchDir::new("pack-verify");
        let asset_dir = scratch.path().join("assets");
        let pack_dir = scratch.path().join("pack-te");
        std::fs::create_dir_all(&asset_dir).unwrap();
        std::fs::create_dir_all(&pack_dir).unwrap();
        let (recipe, manifest, pack_rec_bytes, pack_dict_bytes) =
            test_recipe_and_manifest(&asset_dir, &pack_dir);
        let canonical_asset_dir = asset_dir.canonicalize().unwrap();

        let bundled =
            verify_assets_and_optional_pack(&canonical_asset_dir, None, &recipe, None).unwrap();
        let pack_opts = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: pack_dir.clone(),
        };
        let regional = verify_assets_and_optional_pack(
            &canonical_asset_dir,
            Some(&pack_opts),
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
        assert_ne!(regional.recognizer_sha256, bundled.recognizer_sha256);
        assert_ne!(regional.dictionary_sha256, bundled.dictionary_sha256);

        // Unknown and dormant packs must fail closed.
        let unknown = PackOverrideOptions {
            pack_id: "nonexistent".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&unknown),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        let dormant = PackOverrideOptions {
            pack_id: "arabic".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&dormant),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Relative or filesystem-root --pack-dir must fail closed.
        let relative = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: PathBuf::from("relative/pack"),
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&relative),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        let root_dir = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: filesystem_root(),
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&root_dir),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Same-size tampered recognizer.onnx fails closed.
        let mut bad_rec = pack_rec_bytes.clone();
        bad_rec[0] ^= 0xff;
        std::fs::write(pack_dir.join("recognizer.onnx"), &bad_rec).unwrap();
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&pack_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(pack_dir.join("recognizer.onnx"), &pack_rec_bytes).unwrap();

        // Tampered dictionary.txt (same size or missing newline) fails closed.
        let mut bad_dict = pack_dict_bytes.clone();
        bad_dict[0] ^= 0x01;
        std::fs::write(pack_dir.join("dictionary.txt"), &bad_dict).unwrap();
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&pack_opts),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
        std::fs::write(pack_dir.join("dictionary.txt"), &pack_dict_bytes).unwrap();

        // Tampered bundled detector.onnx MUST still fail closed in pack mode.
        std::fs::write(
            asset_dir.join(&recipe.models.detector.filename),
            b"tampered-detector",
        )
        .unwrap();
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&pack_opts),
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

        // Ancestor symlink (simulating macOS /var -> /private/var) succeeds.
        let linked_parent = scratch.path().join("linked-parent");
        symlink(&real_parent, &linked_parent).unwrap();
        let via_ancestor = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: linked_parent.join("pack-te"),
        };
        assert!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&via_ancestor),
                &recipe,
                Some(&manifest),
            )
            .is_ok()
        );

        // Leaf symlink at --pack-dir fails closed.
        let leaf_pack_link = scratch.path().join("leaf-pack-link");
        symlink(&pack_dir, &leaf_pack_link).unwrap();
        let via_leaf_dir = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: leaf_pack_link,
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&via_leaf_dir),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );

        // Leaf symlink at recognizer.onnx pointing outside --pack-dir fails closed.
        let outside_rec = outside.join("recognizer.onnx");
        std::fs::write(&outside_rec, &pack_rec_bytes).unwrap();
        std::fs::remove_file(pack_dir.join("recognizer.onnx")).unwrap();
        symlink(&outside_rec, pack_dir.join("recognizer.onnx")).unwrap();
        let via_leaf_member = PackOverrideOptions {
            pack_id: "te".into(),
            pack_dir: pack_dir.clone(),
        };
        assert_eq!(
            verify_assets_and_optional_pack(
                &canonical_asset_dir,
                Some(&via_leaf_member),
                &recipe,
                Some(&manifest),
            )
            .unwrap_err(),
            WorkerError::Startup
        );
    }
}
