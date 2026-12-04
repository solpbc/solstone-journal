// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Local, provider-free face extraction. Hidden segment files are private inputs
//! for faceprints; they are never appended to the screen transcript.

mod inference;
mod labels;
use crate::{OcrWorkerFactory, RawOccurrence, screen_ocr};
use image::{RgbImage, codecs::jpeg::JpegEncoder};
pub use inference::{FaceModels, align};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_segment::output_attempt::{InputObservation, OutputClaims, SegmentCommit};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

pub type PassResult<T> = Result<T, String>;

/// Typed outcome for face backfill passes so callers distinguish deterministic
/// missing-frame recordings from cancellations and retryable errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FacePassError {
    Cancelled,
    MissingFrames { decode_failed: bool },
    Other(String),
}

impl std::fmt::Display for FacePassError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => f.write_str("face pass cancelled"),
            Self::MissingFrames {
                decode_failed: false,
            } => f.write_str("meeting frames missing from raw recording (reached clean EOF)"),
            Self::MissingFrames {
                decode_failed: true,
            } => {
                f.write_str("meeting frames missing from raw recording (bitstream decode failure)")
            }
            Self::Other(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for FacePassError {}

impl From<String> for FacePassError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

impl From<&str> for FacePassError {
    fn from(message: &str) -> Self {
        Self::Other(message.to_owned())
    }
}
pub const SCHEMA_VERSION: u32 = 1;
pub const WIDTH: usize = 128;

/// Preserve useful errors for the standalone caller, but log only the kind in
/// describe: dependency errors can contain private paths or OCR text.
#[derive(Debug)]
pub(crate) struct FaceError {
    cancelled: bool,
    kind: &'static str,
    detail: String,
}
impl FaceError {
    pub(crate) fn at(kind: &'static str, error: impl std::fmt::Display) -> Self {
        Self {
            cancelled: false,
            kind,
            detail: error.to_string(),
        }
    }
}
impl From<crate::pipeline::RunError> for FaceError {
    fn from(error: crate::pipeline::RunError) -> Self {
        let cancelled = matches!(error, crate::pipeline::RunError::Cancelled);
        Self {
            cancelled,
            kind: "frame_decode",
            detail: format!("{error:?}"),
        }
    }
}
impl std::fmt::Display for FaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.detail)
    }
}

/// A face attempt is all-or-nothing enrichment, independent of screen output.
pub(crate) struct Enrichment(Option<FacePass>);
impl Enrichment {
    pub(crate) fn new(journal: &Path, video: &Path) -> Result<Self, crate::pipeline::RunError> {
        let on =
            best_effort(enabled(journal).map_err(|e| FaceError::at("config", e)))?.unwrap_or(false);
        Ok(Self(on.then(|| FacePass::live(journal, video))))
    }

    pub(crate) fn apply(
        &mut self,
        work: impl FnOnce(&mut FacePass) -> Result<(), FaceError>,
    ) -> Result<(), crate::pipeline::RunError> {
        if let Some(pass) = self.0.as_mut()
            && best_effort(work(pass))?.is_none()
        {
            self.0 = None;
        }
        Ok(())
    }

    pub(crate) fn prepare(
        &self,
        video: &Path,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<PreparedFaces>, crate::pipeline::RunError> {
        let Some(pass) = self.0.as_ref() else {
            return Ok(None);
        };
        let cancelled = std::cell::Cell::new(false);
        let checkpoint = || {
            cancelled.set(cancelled.get() || stop());
            cancelled.get()
        };
        let result = pass.prepare(video, &checkpoint);
        if checkpoint() {
            return Err(crate::pipeline::RunError::Cancelled);
        }
        best_effort(result.map_err(|e| FaceError::at("prepare", e)))
    }
}

fn best_effort<T>(result: Result<T, FaceError>) -> Result<Option<T>, crate::pipeline::RunError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.cancelled => Err(crate::pipeline::RunError::Cancelled),
        Err(error) => {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::terminal_locale(),
                    "journal.cli.describe.faces.skipped",
                    [("kind", &error.kind)]
                )
            );
            Ok(None)
        }
    }
}

/// Called only after a new screen reading commits. Retained readings never
/// enter here, so their previously bound face set stays intact.
pub(crate) fn publish_enrichment(
    journal: &Path,
    video: &Path,
    prepared: Option<&PreparedFaces>,
    commit: &SegmentCommit<'_>,
) -> Result<(), crate::pipeline::RunError> {
    let installed = if let Some(prepared) = prepared {
        best_effort((|| {
            if !enabled(journal).map_err(|e| FaceError::at("config", e))? {
                return Err(FaceError::at(
                    "disabled",
                    "faces turned off during describe",
                ));
            }
            prepared
                .install(commit)
                .map_err(|e| FaceError::at("publication", e))
        })())?
    } else {
        None
    };
    if installed.is_none() {
        // Also retires an older set whose screen binding was just replaced,
        // and any payloads installed before a failed manifest publication.
        best_effort(discard(video).map_err(|e| FaceError::at("cleanup", e)))?;
    }
    Ok(())
}

fn discard(video: &Path) -> io::Result<()> {
    let segment = video
        .parent()
        .ok_or_else(|| io::Error::other("segment missing"))?;
    let prefix = prefix(video);
    let mut failure = None;
    for entry in fs::read_dir(segment)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let result = if name == format!("{prefix}.jsonl")
            || (name.starts_with(&format!("{prefix}-")) && name.ends_with(".npy"))
        {
            if entry.file_type()?.is_dir() {
                fs::remove_dir(entry.path())
            } else {
                fs::remove_file(entry.path())
            }
        } else if name == format!("{prefix}-crops") {
            if entry.file_type()?.is_dir() {
                fs::remove_dir_all(entry.path())
            } else {
                fs::remove_file(entry.path())
            }
        } else {
            continue;
        };
        if let Err(error) = result {
            failure.get_or_insert(error);
        }
    }
    failure.map_or(Ok(()), Err)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FaceDetection {
    #[serde(rename = "box")]
    pub bbox: [f32; 4],
    pub landmarks: [f32; 10],
    pub score: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FaceLabel {
    pub text: String,
    #[serde(rename = "box")]
    pub bbox: [f32; 4],
    pub participant_idx: usize,
    pub participant_name: String,
    #[serde(rename = "match")]
    pub match_score: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FaceRow {
    pub frame_id: u64,
    pub timestamp: f64,
    pub face_idx: usize,
    #[serde(rename = "box")]
    pub bbox: [f32; 4],
    pub frame_w: u32,
    pub frame_h: u32,
    pub det_score: f32,
    pub landmarks: [f32; 10],
    pub sharpness: f32,
    pub quality: f32,
    pub category: String,
    pub label: Option<FaceLabel>,
    pub in_box: Option<usize>,
    pub crop: Option<String>,
    pub emb_row: usize,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct PassStats {
    pub frames: usize,
    pub faces: usize,
    pub anchored: usize,
    pub in_box: usize,
    pub crops: usize,
}

/// Photos of people are on unless the owner turned them off: an absent switch
/// is on, `false` is off, and any other stored value is off, so a corrupted
/// value never turns face reading on.
pub fn enabled(journal: &Path) -> PassResult<bool> {
    let config =
        solstone_core_journal_config::read_journal_config(journal).map_err(|e| e.to_string())?;
    Ok(
        match config
            .config
            .as_ref()
            .and_then(|v| v.get("faces"))
            .and_then(|v| v.get("enabled"))
        {
            None => true,
            Some(value) => value == &Value::Bool(true),
        },
    )
}

/// File names are source-specific because one segment can hold several screens.
pub fn sidecar_path(video: &Path) -> PathBuf {
    video.with_file_name(format!("{}.jsonl", prefix(video)))
}
fn embeddings_path(video: &Path, bytes: &[u8]) -> PathBuf {
    video.with_file_name(format!("{}-{:x}.npy", prefix(video), Sha256::digest(bytes)))
}
fn prefix(video: &Path) -> String {
    let hash = format!(
        "{:x}",
        Sha256::digest(video.file_name().unwrap_or_default().as_encoded_bytes())
    );
    format!(".faces-v1-{}", &hash[..16])
}
fn crop_reference(prefix: &str, frame: u64, face: usize, bytes: &[u8]) -> String {
    format!(
        "{prefix}-crops/{frame}-{face}-{:x}.jpg",
        Sha256::digest(bytes)
    )
}
/// Bind face evidence to the frame rows, excluding the processing header.
/// Readers hold the screen output claim and compare this with the face header
/// before consuming the sidecar; a mismatch requires rebuilding that evidence.
pub fn screen_body_digest(screen: &Path) -> io::Result<String> {
    solstone_core_segment::screen_body_digest(screen)
}

trait Inference {
    fn detect(&mut self, image: &RgbImage) -> PassResult<Vec<FaceDetection>>;
    fn embed(&mut self, image: &RgbImage, face: &FaceDetection) -> PassResult<([f32; 128], f32)>;
}
impl Inference for FaceModels {
    fn detect(&mut self, image: &RgbImage) -> PassResult<Vec<FaceDetection>> {
        self.detect(image)
    }
    fn embed(&mut self, image: &RgbImage, face: &FaceDetection) -> PassResult<([f32; 128], f32)> {
        self.embed(image, face)
    }
}
fn open_models() -> PassResult<Box<dyn Inference>> {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(open) = tests::MODEL_FACTORY.with(|factory| *factory.borrow()) {
        return open();
    }
    Ok(Box::new(FaceModels::open()?))
}

/// Permission to load a model pair: held from the start, or claimed as live
/// work at the moment the pass first opens its models.
enum ModelPermission {
    OnOpen(PathBuf),
    Held {
        _lease: Box<solstone_core_segment::face_backfill::ModelLease>,
    },
}

pub struct FacePass {
    models: Option<Box<dyn Inference>>,
    rows: Vec<FaceRow>,
    embeddings: Vec<[f32; 128]>,
    crops: Vec<(String, Vec<u8>)>,
    prefix: String,
    pub stats: PassStats,
    // Fields drop in declaration order: sessions must be gone before a new
    // producer can acquire permission to load its own model pair.
    model_permission: ModelPermission,
}
impl FacePass {
    /// A live pass claims the model only when its first meeting frame opens
    /// it, so a recording without meetings never bars face backfill.
    pub fn live(journal: &Path, video: &Path) -> Self {
        Self::with_permission(video, ModelPermission::OnOpen(journal.to_owned()))
    }
    fn new(video: &Path, lease: solstone_core_segment::face_backfill::ModelLease) -> Self {
        Self::with_permission(
            video,
            ModelPermission::Held {
                _lease: Box::new(lease),
            },
        )
    }
    fn with_permission(video: &Path, model_permission: ModelPermission) -> Self {
        Self {
            model_permission,
            models: None,
            rows: Vec::new(),
            embeddings: Vec::new(),
            crops: Vec::new(),
            prefix: prefix(video),
            stats: PassStats::default(),
        }
    }

    /// Consume the native PNG that describe already holds for meeting extraction.
    pub(crate) fn add_frame(
        &mut self,
        row: &Value,
        png: &[u8],
        cached: Option<&screen_ocr::PrivateSidecar>,
        ocr: &mut dyn OcrWorkerFactory,
    ) -> Result<(), FaceError> {
        let Some(parts) = row
            .pointer("/content/meeting/participants")
            .and_then(Value::as_array)
        else {
            return Ok(());
        };
        if parts.is_empty() {
            return Ok(());
        }
        let frame_id = row
            .get("frame_id")
            .and_then(Value::as_u64)
            .ok_or_else(|| FaceError::at("frame_metadata", "meeting row omitted frame_id"))?;
        let timestamp = row
            .get("timestamp")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(|| FaceError::at("frame_metadata", "meeting row omitted timestamp"))?;
        let image = image::load_from_memory(png)
            .map_err(|e| FaceError::at("image_decode", e))?
            .to_rgb8();
        if self.models.is_none() {
            if let ModelPermission::OnOpen(journal) = &self.model_permission {
                let lease = solstone_core_segment::face_backfill::live_lease(journal)
                    .map_err(|e| FaceError::at("model_lease", e))?;
                self.model_permission = ModelPermission::Held {
                    _lease: Box::new(lease),
                };
            }
            self.models = Some(open_models().map_err(|e| FaceError::at("model_open", e))?);
        }
        let models = self.models.as_mut().expect("initialized");
        let faces = models
            .detect(&image)
            .map_err(|e| FaceError::at("detect", e))?;
        self.stats.frames += 1;
        let texts = if let Some(frame) = cached.and_then(|s| {
            s.frames.iter().find(|f| {
                f.frame_id == frame_id
                    && f.state == screen_ocr::CoverageState::Success
                    && f.png_sha256 == screen_ocr::png_sha256(png)
            })
        }) {
            frame.occurrences.clone()
        } else {
            meeting_ocr(&image, parts, ocr).map_err(|e| FaceError::at("ocr_fallback", e))?
        };
        let labels = labels::assign(&faces, parts, &texts);
        let boxes: Vec<Option<usize>> = faces
            .iter()
            .map(|f| labels::in_box(f, parts, image.width(), image.height()))
            .collect();
        for (face_idx, face) in faces.iter().enumerate() {
            let (emb, sharpness) = models
                .embed(&image, face)
                .map_err(|e| FaceError::at("embed", e))?;
            let label = labels.get(&face_idx).cloned();
            let in_box = boxes[face_idx];
            let sole = in_box.is_some_and(|p| boxes.iter().filter(|v| **v == Some(p)).count() == 1);
            let crop = if label.is_some() || sole {
                let bytes = crop_jpeg(&image, face.bbox).map_err(|e| FaceError::at("crop", e))?;
                let name = crop_reference(&self.prefix, frame_id, face_idx, &bytes);
                self.crops.push((name.clone(), bytes));
                Some(name)
            } else {
                None
            };
            self.stats.faces += 1;
            self.stats.anchored += usize::from(label.is_some());
            self.stats.in_box += usize::from(in_box.is_some());
            self.stats.crops += usize::from(crop.is_some());
            self.rows.push(FaceRow {
                frame_id,
                timestamp,
                face_idx,
                bbox: face.bbox,
                frame_w: image.width(),
                frame_h: image.height(),
                det_score: face.score,
                landmarks: face.landmarks,
                sharpness,
                quality: face.score
                    * (face.bbox[2] / 110.).min(1.)
                    * (sharpness / 400.).min(1.).sqrt(),
                category: row
                    .pointer("/analysis/primary")
                    .and_then(Value::as_str)
                    .unwrap_or("meeting")
                    .to_owned(),
                label,
                in_box,
                crop,
                emb_row: self.embeddings.len(),
            });
            self.embeddings.push(emb);
        }
        Ok(())
    }

    pub(crate) fn prepare(
        &self,
        video: &Path,
        stop: &dyn Fn() -> bool,
    ) -> io::Result<PreparedFaces> {
        let segment = video
            .parent()
            .ok_or_else(|| io::Error::other("segment missing"))?;
        let mut files = Vec::new();
        let mut npy_bytes = Vec::new();
        write_npy(&mut npy_bytes, &self.embeddings)?;
        let npy = embeddings_path(video, &npy_bytes);
        files.push(crate::publication::StagedFile::prepare(&npy, stop, |w| {
            w.write_all(&npy_bytes)
        })?);
        let current = self
            .crops
            .iter()
            .map(|(name, _)| name.rsplit('/').next().unwrap().to_owned())
            .collect::<BTreeSet<_>>();
        let path = sidecar_path(video);
        let header = json!({"schema_version":SCHEMA_VERSION,"detector":{"id":"opencv-yunet-2023mar","sha256":solstone_core_transcribe::YUNET_SHA256},"embedder":{"id":"opencv-sface-2021dec","sha256":solstone_core_transcribe::SFACE_SHA256,"width":WIDTH},"source_name":video.file_name().and_then(|s|s.to_str()),"embeddings":npy.file_name().and_then(|s|s.to_str())});
        // The manifest is staged at install, after describe has published the
        // exact screen bytes that it must bind. Payloads are prepared here.
        let directory = segment.join(format!("{}-crops", self.prefix));
        let mut stale = Vec::new();
        match fs::read_dir(&directory) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.ends_with(".jpg") && !current.contains(&name) {
                        stale.push(name);
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let mut stale_embeddings = Vec::new();
        for entry in fs::read_dir(segment)? {
            let name = entry?.file_name();
            if let Some(name) = name.to_str()
                && name.starts_with(&format!("{}-", self.prefix))
                && name.ends_with(".npy")
                && npy.file_name() != Some(std::ffi::OsStr::new(name))
            {
                stale_embeddings.push(name.to_owned());
            }
        }
        Ok(PreparedFaces {
            files,
            manifest: path,
            screen: video.with_extension("jsonl"),
            header,
            rows: self.rows.clone(),
            segment: segment.to_owned(),
            directory,
            crops: self.crops.clone(),
            stale,
            stale_embeddings,
        })
    }
}

pub(crate) struct PreparedFaces {
    files: Vec<crate::publication::StagedFile>,
    manifest: PathBuf,
    screen: PathBuf,
    header: Value,
    rows: Vec<FaceRow>,
    segment: PathBuf,
    directory: PathBuf,
    crops: Vec<(String, Vec<u8>)>,
    stale: Vec<String>,
    stale_embeddings: Vec<String>,
}
impl PreparedFaces {
    pub(crate) fn install(&self, commit: &SegmentCommit<'_>) -> io::Result<()> {
        commit.revalidate().map_err(io::Error::other)?;
        for file in &self.files {
            file.validate_stage()?;
        }
        let mut header = self.header.clone();
        header["screen_body_sha256"] = Value::String(screen_body_digest(&self.screen)?);
        let manifest = crate::publication::StagedFile::prepare(&self.manifest, &|| false, |w| {
            writeln!(w, "{header}")?;
            for row in &self.rows {
                serde_json::to_writer(&mut *w, row)?;
                writeln!(w)?;
            }
            Ok(())
        })?;
        if !self.crops.is_empty() {
            solstone_core_journal_io::create_directory_with_mode(&self.directory, 0o700)
                .map_err(io::Error::other)?;
            for (name, bytes) in &self.crops {
                let staged = crate::publication::StagedFile::prepare(
                    &self.segment.join(name),
                    &|| false,
                    |w| w.write_all(bytes),
                )?;
                staged.install()?;
            }
        }
        for file in &self.files {
            file.install()?;
        }
        // Immutable payloads land first. The screen digest makes an older
        // manifest detectably stale if a crash followed screen publication.
        manifest.install()?;
        for name in &self.stale {
            #[expect(
                clippy::disallowed_methods,
                reason = "system internal: retire superseded private derived face crops under the segment commit"
            )]
            solstone_core_journal_io::remove_file(&self.directory, name)
                .map_err(io::Error::other)?;
        }
        for name in &self.stale_embeddings {
            #[expect(
                clippy::disallowed_methods,
                reason = "system internal: retire superseded immutable face embeddings after publishing the new header"
            )]
            solstone_core_journal_io::remove_file(&self.segment, name).map_err(io::Error::other)?;
        }
        Ok(())
    }
}

/// Backfill seam: raw recording plus its existing screen JSONL. No providers.
/// The caller must have opted in; the strict check is repeated at publication.
pub fn run_segment(
    journal: &Path,
    video: &Path,
    screen: &Path,
    stop: &dyn Fn() -> bool,
) -> PassResult<PassStats> {
    let resolver = screen_ocr::InstalledHelperResolver;
    let mut ocr = screen_ocr::ResolvedWorkerFactory::new(&resolver);
    run_segment_with_ocr_classified(
        journal,
        video,
        screen,
        &mut ocr,
        stop,
        Default::default(),
        None,
    )
    .map_err(|e| e.to_string())
}

/// Backfill yields immediately to a producer holding this source's claim.
pub fn run_segment_with_lease(
    journal: &Path,
    video: &Path,
    screen: &Path,
    stop: &dyn Fn() -> bool,
    lease: solstone_core_segment::face_backfill::ModelLease,
) -> Result<PassStats, FacePassError> {
    let resolver = screen_ocr::InstalledHelperResolver;
    let mut ocr = screen_ocr::ResolvedWorkerFactory::new(&resolver);
    run_segment_with_ocr_classified(
        journal,
        video,
        screen,
        &mut ocr,
        stop,
        solstone_core_journal_io::LockOptions {
            timeout: std::time::Duration::ZERO,
            ..Default::default()
        },
        Some(lease),
    )
}

/// Ask the exact decoder registry used by describe, without decoding frames.
/// An unreadable container is an error, not an unsupported-codec disposition.
pub fn recording_supported(video: &Path) -> PassResult<bool> {
    crate::decode::recording_supported(video).map_err(|e| e.to_string())
}

/// Developer entry using an explicitly selected, verified installed payload's OCR helper.
/// Source builds can use this without rebuilding an unrelated complete payload.
pub fn run_segment_using_payload(
    journal: &Path,
    video: &Path,
    screen: &Path,
    executable: &Path,
    stop: &dyn Fn() -> bool,
) -> PassResult<PassStats> {
    let resolver = screen_ocr::InstalledHelperResolver;
    let mut ocr = screen_ocr::ResolvedWorkerFactory::from_executable(&resolver, executable)?;
    run_segment_with_ocr_classified(
        journal,
        video,
        screen,
        &mut ocr,
        stop,
        Default::default(),
        None,
    )
    .map_err(|e| e.to_string())
}

fn map_io_error(error: io::Error, observed_cancel: &std::cell::Cell<bool>) -> FacePassError {
    if observed_cancel.get() || crate::publication::is_cancelled(&error) {
        FacePassError::Cancelled
    } else {
        FacePassError::Other(error.to_string())
    }
}

fn run_segment_with_ocr_classified(
    journal: &Path,
    video: &Path,
    screen: &Path,
    ocr: &mut dyn OcrWorkerFactory,
    stop: &dyn Fn() -> bool,
    lock_options: solstone_core_journal_io::LockOptions,
    lease: Option<solstone_core_segment::face_backfill::ModelLease>,
) -> Result<PassStats, FacePassError> {
    let observed_cancel = std::cell::Cell::new(false);
    let stop = &|| {
        if stop() {
            observed_cancel.set(true);
        }
        observed_cancel.get()
    };
    if !enabled(journal)? {
        return Ok(PassStats::default());
    }
    if video.with_extension("jsonl") != screen {
        return Err(FacePassError::Other(
            "screen JSONL must be the recording's sibling".into(),
        ));
    }
    let claims = OutputClaims::acquire([screen.to_owned()], lock_options)
        .map_err(|e| FacePassError::Other(e.to_string()))?;
    let input = InputObservation::capture_checked(&claims, video, stop)
        .map_err(|e| map_io_error(e, &observed_cancel))?;
    let screen_input = InputObservation::capture_checked(&claims, screen, stop)
        .map_err(|e| map_io_error(e, &observed_cancel))?;
    let mut wanted = BTreeMap::new();
    for line in
        BufReader::new(fs::File::open(screen).map_err(|e| FacePassError::Other(e.to_string()))?)
            .lines()
    {
        let row: Value =
            serde_json::from_str(&line.map_err(|e| FacePassError::Other(e.to_string()))?)
                .map_err(|e| FacePassError::Other(e.to_string()))?;
        if row
            .pointer("/content/meeting/participants")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
        {
            let id = row
                .get("frame_id")
                .and_then(Value::as_u64)
                .ok_or("meeting row omitted frame_id")?;
            wanted.insert(id, row);
        }
    }
    let segment = video.parent().ok_or("segment missing")?;
    let cached = screen_ocr::load_segment_sidecars(segment)
        .into_iter()
        .find(|s| s.source_name == video.file_name().unwrap_or_default().to_string_lossy());
    let mut pass = match lease {
        Some(lease) => FacePass::new(video, lease),
        None => FacePass::live(journal, video),
    };
    if !wanted.is_empty() {
        let config = crate::WinnowConfig {
            dhash_threshold: 0,
            scene_cut_threshold: 0,
            min_stride_seconds: 0.,
            start_reference: None,
        };
        let mut pull = crate::decode::FramePull::open(video, config, true)
            .map_err(|_| FacePassError::Other("could not decode recording".into()))?;
        pull.select_native_frames(wanted.keys().copied().collect());
        loop {
            match pull.next(stop) {
                crate::decode::PullNext::Frame(frame) => {
                    let row = wanted
                        .remove(&frame.frame_id)
                        .ok_or("unexpected decoded frame")?;
                    // The ordinal identifies the picture in both native and older
                    // screen readings. Keep the note's timestamp: older readings
                    // can use a different timeline from the current decoder.
                    pass.add_frame(&row, &frame.png, cached.as_ref(), ocr)
                        .map_err(|e| FacePassError::Other(e.to_string()))?;
                    if wanted.is_empty() {
                        break;
                    }
                }
                crate::decode::PullNext::Done => break,
                crate::decode::PullNext::Cancelled => return Err(FacePassError::Cancelled),
            }
        }
        if !wanted.is_empty() {
            if observed_cancel.get() {
                return Err(FacePassError::Cancelled);
            }
            return match pull.failure_kind() {
                None => Err(FacePassError::MissingFrames {
                    decode_failed: false,
                }),
                Some(crate::decode::PullFailureKind::Bitstream) => {
                    Err(FacePassError::MissingFrames {
                        decode_failed: true,
                    })
                }
                Some(crate::decode::PullFailureKind::Transient) => Err(FacePassError::Other(
                    "transient decode error while reading raw recording".into(),
                )),
            };
        }
    }
    let prepared = pass
        .prepare(video, stop)
        .map_err(|e| map_io_error(e, &observed_cancel))?;
    drop(
        screen_input
            .commit_checked(&claims, stop)
            .map_err(|e| map_io_error(e, &observed_cancel))?,
    );
    let commit = input
        .commit_checked(&claims, stop)
        .map_err(|e| map_io_error(e, &observed_cancel))?;
    if !enabled(journal)? {
        return Err(FacePassError::Other(
            "faces disabled during face pass".into(),
        ));
    }
    prepared
        .install(&commit)
        .map_err(|e| map_io_error(e, &observed_cancel))?;
    Ok(pass.stats)
}

/// Encoder metadata returned alongside still-photo face embeddings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotoFaceEncoderOut {
    pub id: String,
    pub sha256: String,
    pub width: usize,
}

/// One detected face in a still photo returned by [`query_photo_faces`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhotoFaceDetectionOut {
    pub face_idx: usize,
    #[serde(rename = "box")]
    pub bbox: [f32; 4],
    pub det_score: f32,
    pub sharpness: f32,
    pub quality: f32,
    pub embedding: Vec<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop_jpeg_b64: Option<String>,
}

/// Read-only detection and embedding output for one still photo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhotoFacesQueryOutput {
    pub encoder: PhotoFaceEncoderOut,
    pub width: u32,
    pub height: u32,
    pub faces: Vec<PhotoFaceDetectionOut>,
}

/// One batch entry returned by [`query_photo_faces_batch`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhotoFacesBatchEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<PhotoFacesQueryOutput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn photo_face_encoder() -> PhotoFaceEncoderOut {
    PhotoFaceEncoderOut {
        id: "opencv-sface-2021dec".to_owned(),
        sha256: solstone_core_transcribe::SFACE_SHA256.to_owned(),
        width: WIDTH,
    }
}

fn load_upright_rgb(path: &Path) -> PassResult<RgbImage> {
    use image::{DynamicImage, ImageDecoder, ImageReader, metadata::Orientation};

    let mut decoder = ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_decoder()
        .map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut dynamic = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    dynamic.apply_orientation(orientation);
    Ok(dynamic.to_rgb8())
}

fn run_photo_detection(
    models: &mut dyn Inference,
    path: &Path,
    with_crops: bool,
) -> PassResult<PhotoFacesQueryOutput> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    let image = load_upright_rgb(path)?;
    let detected = models.detect(&image)?;
    let mut faces = Vec::with_capacity(detected.len());
    for (face_idx, face) in detected.iter().enumerate() {
        let (emb, sharpness) = models.embed(&image, face)?;
        let quality =
            face.score * (face.bbox[2] / 110.).min(1.) * (sharpness / 400.).min(1.).sqrt();
        let crop_jpeg_b64 = if with_crops {
            Some(STANDARD.encode(crop_jpeg(&image, face.bbox)?))
        } else {
            None
        };
        faces.push(PhotoFaceDetectionOut {
            face_idx,
            bbox: face.bbox,
            det_score: face.score,
            sharpness,
            quality,
            embedding: emb.to_vec(),
            crop_jpeg_b64,
        });
    }
    Ok(PhotoFacesQueryOutput {
        encoder: photo_face_encoder(),
        width: image.width(),
        height: image.height(),
        faces,
    })
}

/// Why a still-photo face query returned nothing.
#[derive(Debug)]
pub enum PhotoQueryError {
    /// The live model lease timed out: backfill did not yield in time.
    /// Nothing was checked; the query can simply run again later.
    Busy(String),
    Failed(String),
}

impl std::fmt::Display for PhotoQueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Busy(detail) | Self::Failed(detail) => f.write_str(detail),
        }
    }
}

impl std::error::Error for PhotoQueryError {}

fn photo_query_lease(
    journal: Option<&Path>,
) -> Result<Option<solstone_core_segment::face_backfill::ModelLease>, PhotoQueryError> {
    let Some(dir) = journal else {
        return Ok(None);
    };
    match solstone_core_segment::face_backfill::live_lease(dir) {
        Ok(lease) => Ok(Some(lease)),
        Err(error @ solstone_core_journal_io::LockError::Timeout(_)) => {
            Err(PhotoQueryError::Busy(error.to_string()))
        }
        Err(error) => Err(PhotoQueryError::Failed(error.to_string())),
    }
}

/// Side-effect-free YuNet + SFace query on one still photo.
///
/// Writes nothing to the journal or disk. When `journal` is supplied, acquires
/// the shared live model lease so concurrent backfill yields cleanly.
pub fn query_photo_faces(
    image_path: &Path,
    journal: Option<&Path>,
    with_crops: bool,
) -> Result<PhotoFacesQueryOutput, PhotoQueryError> {
    let _lease = photo_query_lease(journal)?;
    let mut models = open_models().map_err(PhotoQueryError::Failed)?;
    run_photo_detection(&mut *models, image_path, with_crops).map_err(PhotoQueryError::Failed)
}

/// Side-effect-free YuNet + SFace query over a batch of still photos, opening
/// the ONNX sessions once for the whole batch.
pub fn query_photo_faces_batch(
    image_paths: &[PathBuf],
    journal: Option<&Path>,
    with_crops: bool,
) -> Result<Vec<PhotoFacesBatchEntry>, PhotoQueryError> {
    let _lease = photo_query_lease(journal)?;
    let mut models = open_models().map_err(PhotoQueryError::Failed)?;
    let mut results = Vec::with_capacity(image_paths.len());
    for path in image_paths {
        let key = path.to_string_lossy().into_owned();
        match run_photo_detection(&mut *models, path, with_crops) {
            Ok(output) => results.push(PhotoFacesBatchEntry {
                path: key,
                output: Some(output),
                error: None,
            }),
            Err(error) => results.push(PhotoFacesBatchEntry {
                path: key,
                output: None,
                error: Some(error),
            }),
        }
    }
    Ok(results)
}

fn meeting_ocr(
    image: &RgbImage,
    parts: &[Value],
    factory: &mut dyn OcrWorkerFactory,
) -> PassResult<Vec<RawOccurrence>> {
    let [x, y, w, h] = labels::meeting_region(parts, image.width(), image.height());
    let region = image::imageops::crop_imm(image, x, y, w, h).to_image();
    let scale = if w < 1400 {
        (1400. / w as f32).min(2.)
    } else {
        1.
    };
    let region = if scale > 1. {
        inference::resize_cubic(&region, scale)
    } else {
        region
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    region
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let mut worker = factory
        .create()
        .map_err(|e| format!("meeting OCR: {}", e.code()))?
        .ok_or("meeting OCR helper unavailable")?;
    let mut texts = worker
        .recognize(bytes.get_ref())
        .map_err(|e| format!("meeting OCR: {}", e.code()))?;
    for text in &mut texts {
        for point in &mut text.geometry {
            point[0] = point[0] / scale + x as f32;
            point[1] = point[1] / scale + y as f32;
        }
    }
    Ok(texts)
}
fn crop_jpeg(image: &RgbImage, b: [f32; 4]) -> PassResult<Vec<u8>> {
    let x = (b[0] - b[2] * 0.45).max(0.) as u32;
    let y = (b[1] - b[3] * 0.45).max(0.) as u32;
    let x1 = (b[0] + b[2] * 1.45).clamp(0., image.width() as f32) as u32;
    let y1 = (b[1] + b[3] * 1.45).clamp(0., image.height() as f32) as u32;
    if x >= x1 || y >= y1 {
        return Err("face crop is outside frame".into());
    }
    let crop = image::imageops::crop_imm(image, x, y, x1 - x, y1 - y).to_image();
    let crop = image::imageops::resize(
        &crop,
        256,
        (256 * (y1 - y) / (x1 - x)).max(1),
        image::imageops::FilterType::CatmullRom,
    );
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 92)
        .encode_image(&crop)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}
fn write_npy(w: &mut dyn Write, rows: &[[f32; 128]]) -> io::Result<()> {
    let mut header = format!(
        "{{'descr': '<f4', 'fortran_order': False, 'shape': ({}, 128), }}",
        rows.len()
    );
    let pad = (64 - (10 + header.len() + 1) % 64) % 64;
    header.push_str(&" ".repeat(pad));
    header.push('\n');
    w.write_all(b"\x93NUMPY\x01\x00")?;
    w.write_all(&(header.len() as u16).to_le_bytes())?;
    w.write_all(header.as_bytes())?;
    for row in rows {
        for value in row {
            w.write_all(&value.to_le_bytes())?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[cfg(feature = "full-tests")]
    type ModelFactory = fn() -> PassResult<Box<dyn Inference>>;
    #[cfg(feature = "full-tests")]
    thread_local! {
        pub(super) static MODEL_FACTORY: std::cell::RefCell<Option<ModelFactory>> = const { std::cell::RefCell::new(None) };
        static WARNINGS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    #[cfg(feature = "full-tests")]
    pub(crate) fn with_models<T>(fail_open: bool, work: impl FnOnce() -> T) -> T {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                MODEL_FACTORY.with(|f| f.replace(None));
            }
        }
        fn failing() -> PassResult<Box<dyn Inference>> {
            Err("private/model/path".into())
        }
        fn working() -> PassResult<Box<dyn Inference>> {
            Ok(Box::new(SyntheticModels))
        }
        MODEL_FACTORY.with(|f| f.replace(Some(if fail_open { failing } else { working })));
        let _reset = Reset;
        work()
    }
    /// Lock state observed by [`with_probing_models`] while a pass runs.
    #[cfg(feature = "full-tests")]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct ModelProbe {
        /// `face-inference` had a holder when the pass opened its models.
        pub(crate) model_held_at_open: bool,
        /// `face-live` had a holder when the pass opened its models.
        pub(crate) live_held_at_open: bool,
        /// Backfill was refused while a frame was being read.
        pub(crate) backfill_refused_in_frame: bool,
        /// `face-live` still had a holder when the model sessions closed.
        pub(crate) live_held_at_close: bool,
        pub(crate) opened: usize,
        pub(crate) closed: usize,
    }
    #[cfg(feature = "full-tests")]
    thread_local! {
        static PROBE_JOURNAL: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
        static PROBE: std::cell::Cell<ModelProbe> = std::cell::Cell::new(ModelProbe::default());
    }
    #[cfg(feature = "full-tests")]
    fn health_lock_held(journal: &Path, name: &str) -> bool {
        solstone_core_journal_io::lock_is_held_by_any(journal.join("health").join(name)).unwrap()
    }
    #[cfg(feature = "full-tests")]
    fn probe(update: impl FnOnce(&mut ModelProbe)) {
        PROBE.with(|cell| {
            let mut value = cell.get();
            update(&mut value);
            cell.set(value);
        });
    }
    /// Runs `work` with synthetic models that record the model locks seen at
    /// open, during each frame, and when the sessions close.
    #[cfg(feature = "full-tests")]
    pub(crate) fn with_probing_models<T>(
        journal: &Path,
        work: impl FnOnce() -> T,
    ) -> (T, ModelProbe) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                MODEL_FACTORY.with(|f| f.replace(None));
                PROBE_JOURNAL.with(|j| j.replace(None));
            }
        }
        struct ProbingModels(PathBuf);
        impl Inference for ProbingModels {
            fn detect(&mut self, image: &RgbImage) -> PassResult<Vec<FaceDetection>> {
                let refused =
                    solstone_core_segment::face_backfill::backfill_lease(&self.0).is_err();
                probe(|p| p.backfill_refused_in_frame |= refused);
                SyntheticModels.detect(image)
            }
            fn embed(
                &mut self,
                image: &RgbImage,
                face: &FaceDetection,
            ) -> PassResult<([f32; 128], f32)> {
                SyntheticModels.embed(image, face)
            }
        }
        impl Drop for ProbingModels {
            fn drop(&mut self) {
                let live = health_lock_held(&self.0, "face-live");
                probe(|p| {
                    p.live_held_at_close = live;
                    p.closed += 1;
                });
            }
        }
        fn probing() -> PassResult<Box<dyn Inference>> {
            let journal = PROBE_JOURNAL
                .with(|j| j.borrow().clone())
                .expect("probe journal");
            let model = health_lock_held(&journal, "face-inference");
            let live = health_lock_held(&journal, "face-live");
            probe(|p| {
                p.model_held_at_open = model;
                p.live_held_at_open = live;
                p.opened += 1;
            });
            Ok(Box::new(ProbingModels(journal)))
        }
        PROBE.with(|cell| cell.set(ModelProbe::default()));
        PROBE_JOURNAL.with(|j| j.replace(Some(journal.to_owned())));
        MODEL_FACTORY.with(|f| f.replace(Some(probing)));
        let reset = Reset;
        let result = work();
        drop(reset);
        (result, PROBE.with(|cell| cell.get()))
    }
    #[cfg(feature = "full-tests")]
    struct SyntheticModels;
    #[cfg(feature = "full-tests")]
    impl Inference for SyntheticModels {
        fn detect(&mut self, _: &RgbImage) -> PassResult<Vec<FaceDetection>> {
            Ok(vec![FaceDetection {
                bbox: [0., 0., 2., 2.],
                landmarks: [0.; 10],
                score: 0.9,
            }])
        }
        fn embed(&mut self, _: &RgbImage, _: &FaceDetection) -> PassResult<([f32; 128], f32)> {
            Ok(([0.25; 128], 100.))
        }
    }
    #[cfg(feature = "full-tests")]
    pub(crate) fn warnings<T>(work: impl FnOnce() -> T) -> (T, Vec<String>) {
        struct Logger;
        impl log::Log for Logger {
            fn enabled(&self, _: &log::Metadata<'_>) -> bool {
                true
            }
            fn log(&self, record: &log::Record<'_>) {
                if record.level() == log::Level::Warn && record.target().ends_with("::faces") {
                    WARNINGS.with(|lines| lines.borrow_mut().push(record.args().to_string()));
                }
            }
            fn flush(&self) {}
        }
        static LOGGER: Logger = Logger;
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            log::set_logger(&LOGGER).unwrap();
            log::set_max_level(log::LevelFilter::Warn);
        });
        WARNINGS.with(|lines| lines.borrow_mut().clear());
        let result = work();
        (result, WARNINGS.with(|lines| lines.take()))
    }

    #[test]
    fn embeddings_are_row_aligned_little_endian_numpy() {
        let rows = [[0.25; 128], [-0.5; 128]];
        let mut bytes = Vec::new();
        write_npy(&mut bytes, &rows).unwrap();
        assert_eq!(&bytes[..8], b"\x93NUMPY\x01\x00");
        let length = u16::from_le_bytes(bytes[8..10].try_into().unwrap()) as usize;
        let header = std::str::from_utf8(&bytes[10..10 + length]).unwrap();
        assert!(header.contains("'shape': (2, 128)"));
        let values = bytes[10 + length..]
            .chunks_exact(4)
            .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(values, rows.into_iter().flatten().collect::<Vec<_>>());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn optional_face_cancellation_still_cancels_and_staging_is_removed() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let raw = segment.join("screen.webm");
        let mut pass = Enrichment(Some(FacePass::live(root.path(), &raw)));
        assert!(matches!(
            pass.apply(|_| Err(crate::pipeline::RunError::Cancelled.into())),
            Err(crate::pipeline::RunError::Cancelled)
        ));
        let checks = std::cell::Cell::new(0);
        let result = pass.prepare(&raw, &|| {
            checks.set(checks.get() + 1);
            // A one-shot cancellation during staging must not be swallowed.
            checks.get() == 3
        });
        assert!(matches!(result, Err(crate::pipeline::RunError::Cancelled)));
        assert_eq!(fs::read_dir(&segment).unwrap().count(), 0);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn interrupted_republication_keeps_previous_payloads_readable() {
        let root = tempfile::tempdir().unwrap();
        let raw = root.path().join("screen.webm");
        let screen = raw.with_extension("jsonl");
        fs::write(&raw, b"synthetic raw observation").unwrap();
        fs::write(&screen, b"header\noriginal screen body\n").unwrap();
        let claims = OutputClaims::acquire([screen], Default::default()).unwrap();
        let input = InputObservation::capture_checked(&claims, &raw, &|| false).unwrap();
        let commit = input.commit_checked(&claims, &|| false).unwrap();
        let make_pass = |value, bytes: Vec<u8>| {
            let mut pass = FacePass::live(root.path(), &raw);
            pass.embeddings.push([value; 128]);
            let name = crop_reference(&pass.prefix, 1, 0, &bytes);
            pass.crops.push((name, bytes));
            pass
        };
        let old = make_pass(0.25, vec![1, 2, 3]);
        old.prepare(&raw, &|| false)
            .unwrap()
            .install(&commit)
            .unwrap();
        let header_bytes = fs::read(sidecar_path(&raw)).unwrap();
        let header: Value = serde_json::from_slice(&header_bytes).unwrap();
        let old_npy = root.path().join(header["embeddings"].as_str().unwrap());
        let old_embeddings = fs::read(&old_npy).unwrap();
        let old_crop = root.path().join(&old.crops[0].0);
        let old_crop_bytes = old.crops[0].1.clone();
        drop(old);

        fs::write(
            raw.with_extension("jsonl"),
            b"retry header\noriginal screen body\n",
        )
        .unwrap();
        assert_eq!(
            header["screen_body_sha256"],
            screen_body_digest(&raw.with_extension("jsonl")).unwrap()
        );

        // A crash after describe publishes a replacement screen must also be
        // detectable before any replacement face manifest becomes visible.
        let replacement_screen = b"replacement header\nreplacement screen body\n";
        fs::write(raw.with_extension("jsonl"), replacement_screen).unwrap();
        let replacement_digest = screen_body_digest(&raw.with_extension("jsonl")).unwrap();
        assert_ne!(
            header["screen_body_sha256"].as_str(),
            Some(replacement_digest.as_str())
        );

        let new = make_pass(0.5, vec![4, 5, 6]);
        let staged = new.prepare(&raw, &|| false).unwrap();
        // Simulate a crash after the new payloads land but before the header.
        let crop = &new.crops[0];
        crate::publication::StagedFile::prepare(&root.path().join(&crop.0), &|| false, |w| {
            w.write_all(&crop.1)
        })
        .unwrap()
        .install()
        .unwrap();
        staged.files[0].install().unwrap();
        assert_eq!(fs::read(sidecar_path(&raw)).unwrap(), header_bytes);
        assert_eq!(fs::read(&old_npy).unwrap(), old_embeddings);
        assert_eq!(fs::read(&old_crop).unwrap(), old_crop_bytes);
        drop(staged);

        new.prepare(&raw, &|| false)
            .unwrap()
            .install(&commit)
            .unwrap();
        let header: Value = serde_json::from_slice(&fs::read(sidecar_path(&raw)).unwrap()).unwrap();
        assert_eq!(header["screen_body_sha256"], replacement_digest);
        assert!(!old_npy.exists());
        assert!(!old_crop.exists());
        assert_eq!(
            fs::read(root.path().join(&new.crops[0].0)).unwrap(),
            new.crops[0].1
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn historical_meeting_replay_preserves_picture_and_note_coordinates() {
        struct NoText;
        impl crate::OcrWorker for NoText {
            fn recognize(&mut self, _: &[u8]) -> Result<Vec<RawOccurrence>, crate::OcrFailure> {
                Ok(Vec::new())
            }
        }
        impl OcrWorkerFactory for NoText {
            fn recipe_id(&mut self) -> String {
                "empty-test-ocr".into()
            }
            fn create(&mut self) -> Result<Option<Box<dyn crate::OcrWorker>>, crate::OcrFailure> {
                Ok(Some(Box::new(NoText)))
            }
        }
        let video = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/describe_corpus/scene_cuts_vp8_screen.webm");
        let config = crate::WinnowConfig {
            dhash_threshold: 0,
            scene_cut_threshold: 0,
            min_stride_seconds: 0.,
            start_reference: None,
        };
        let mut pull = crate::decode::FramePull::open(&video, config, true).unwrap();
        // Bypass winnowing, just as face replay does. Locate a transition so
        // choosing the adjacent picture is observable in the resulting crop.
        pull.select_native_frames((1..=100).collect());
        let mut previous = None;
        let (requested, expected_crop) = loop {
            let crate::decode::PullNext::Frame(frame) = pull.next(&|| false) else {
                panic!("fixture needs distinguishable adjacent frames");
            };
            let image = image::load_from_memory(&frame.png).unwrap().to_rgb8();
            let crop = crop_jpeg(&image, [0., 0., 2., 2.]).unwrap();
            if let Some((prior, prior_crop)) = previous.take()
                && prior_crop != crop
            {
                break (prior, prior_crop);
            }
            previous = Some((frame, crop));
        };
        let journal = tempfile::tempdir().unwrap();
        let raw = journal.path().join("screen.webm");
        fs::copy(&video, &raw).unwrap();
        let screen = raw.with_extension("jsonl");
        let row = |id: u64, timestamp: Value| {
            format!(
                "{}\n{}\n",
                json!({"raw": "screen.webm"}),
                json!({
                    "frame_id": id,
                    "timestamp": timestamp,
                    "content": {"meeting": {"participants": [{
                        "name": "synthetic", "box_2d": [0, 0, 1000, 1000]
                    }]}},
                })
            )
        };
        let replay = || {
            with_models(false, || {
                run_segment_with_ocr_classified(
                    journal.path(),
                    &raw,
                    &screen,
                    &mut NoText,
                    &|| false,
                    Default::default(),
                    None,
                )
            })
        };
        // Offsets beyond half a frame would favor the neighboring picture if
        // replay matched by time. The original note coordinates must survive.
        for offset in [0., 0.47, 0.7, 0.85] {
            let timestamp = requested.timestamp + offset;
            let notes = row(requested.frame_id, json!(timestamp));
            fs::write(&screen, &notes).unwrap();
            let stats = replay().unwrap();
            assert_eq!((stats.frames, stats.faces, stats.crops), (1, 1, 1));
            let output = fs::read_to_string(sidecar_path(&raw)).unwrap();
            let face: FaceRow = serde_json::from_str(output.lines().nth(1).unwrap()).unwrap();
            assert_eq!(face.frame_id, requested.frame_id);
            assert_eq!(face.timestamp.to_bits(), timestamp.to_bits());
            assert_eq!(
                fs::read(journal.path().join(face.crop.unwrap())).unwrap(),
                expected_crop
            );
            assert_eq!(fs::read_to_string(&screen).unwrap(), notes);
        }
        // A malformed note or absent ordinal must never replace good evidence.
        let accepted = fs::read(sidecar_path(&raw)).unwrap();
        fs::write(&screen, row(requested.frame_id, Value::Null)).unwrap();
        assert!(matches!(replay(), Err(FacePassError::Other(_))));
        assert_eq!(fs::read(sidecar_path(&raw)).unwrap(), accepted);
        assert_eq!(
            fs::read_to_string(&screen).unwrap(),
            row(requested.frame_id, Value::Null)
        );

        // An ordinal beyond clean EOF is a deterministic MissingFrames(decode_failed: false).
        let beyond_eof = row(u64::MAX, json!(0.));
        fs::write(&screen, &beyond_eof).unwrap();
        assert_eq!(
            replay().unwrap_err(),
            FacePassError::MissingFrames {
                decode_failed: false
            }
        );
        assert_eq!(fs::read(sidecar_path(&raw)).unwrap(), accepted);
        assert_eq!(fs::read_to_string(&screen).unwrap(), beyond_eof);

        // One-shot cancellation returns FacePassError::Cancelled both during input
        // observation and during FramePull decoding, even after stop() clears.
        for fire_on_call in [1_usize, 3_usize] {
            let calls = std::cell::Cell::new(0_usize);
            let cancelled_err = with_models(false, || {
                run_segment_with_ocr_classified(
                    journal.path(),
                    &raw,
                    &screen,
                    &mut NoText,
                    &|| {
                        let next = calls.get() + 1;
                        calls.set(next);
                        next == fire_on_call
                    },
                    Default::default(),
                    None,
                )
            })
            .unwrap_err();
            assert_eq!(
                cancelled_err,
                FacePassError::Cancelled,
                "fire_on_call={fire_on_call}"
            );
        }

        // An unreadable container fails FramePull::open and remains retryable Other(_).
        let broken_raw = journal.path().join("broken.webm");
        let broken_screen = broken_raw.with_extension("jsonl");
        fs::write(&broken_raw, b"not-a-valid-container").unwrap();
        fs::write(&broken_screen, &beyond_eof).unwrap();
        let open_err = with_models(false, || {
            run_segment_with_ocr_classified(
                journal.path(),
                &broken_raw,
                &broken_screen,
                &mut NoText,
                &|| false,
                Default::default(),
                None,
            )
        })
        .unwrap_err();
        assert!(matches!(open_err, FacePassError::Other(_)), "{open_err:?}");

        // Mid-stream packet read error classification: InvalidData -> Bitstream, OS I/O -> Transient.
        assert_eq!(
            crate::decode::classify_packet_read_error(&ffmpeg_next::Error::InvalidData),
            crate::decode::PullFailureKind::Bitstream
        );
        assert_eq!(
            crate::decode::classify_packet_read_error(&ffmpeg_next::Error::Other {
                errno: ffmpeg_next::error::EAGAIN
            }),
            crate::decode::PullFailureKind::Transient
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn backfill_pass_holds_the_model_from_before_its_first_frame() {
        struct NoText;
        impl crate::OcrWorker for NoText {
            fn recognize(&mut self, _: &[u8]) -> Result<Vec<RawOccurrence>, crate::OcrFailure> {
                Ok(Vec::new())
            }
        }
        impl OcrWorkerFactory for NoText {
            fn recipe_id(&mut self) -> String {
                "empty-test-ocr".into()
            }
            fn create(&mut self) -> Result<Option<Box<dyn crate::OcrWorker>>, crate::OcrFailure> {
                Ok(Some(Box::new(NoText)))
            }
        }
        let video = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/describe_corpus/scene_cuts_vp8_screen.webm");
        let config = crate::WinnowConfig {
            dhash_threshold: 0,
            scene_cut_threshold: 0,
            min_stride_seconds: 0.,
            start_reference: None,
        };
        let mut pull = crate::decode::FramePull::open(&video, config, true).unwrap();
        pull.select_native_frames((1..=100).collect());
        let crate::decode::PullNext::Frame(frame) = pull.next(&|| false) else {
            panic!("fixture has a first native frame");
        };
        drop(pull);
        let journal = tempfile::tempdir().unwrap();
        let raw = journal.path().join("screen.webm");
        fs::copy(&video, &raw).unwrap();
        let screen = raw.with_extension("jsonl");
        fs::write(
            &screen,
            format!(
                "{}\n{}\n",
                json!({"raw": "screen.webm"}),
                json!({
                    "frame_id": frame.frame_id,
                    "timestamp": frame.timestamp,
                    "content": {"meeting": {"participants": [{
                        "name": "synthetic", "box_2d": [0, 0, 1000, 1000]
                    }]}},
                })
            ),
        )
        .unwrap();
        let lease = solstone_core_segment::face_backfill::backfill_lease(journal.path()).unwrap();
        let held_before_frames = std::cell::Cell::new(None);
        let (result, probe) = with_probing_models(journal.path(), || {
            run_segment_with_ocr_classified(
                journal.path(),
                &raw,
                &screen,
                &mut NoText,
                &|| {
                    if held_before_frames.get().is_none() {
                        held_before_frames
                            .set(Some(health_lock_held(journal.path(), "face-inference")));
                    }
                    false
                },
                solstone_core_journal_io::LockOptions {
                    timeout: std::time::Duration::ZERO,
                    ..Default::default()
                },
                Some(lease),
            )
        });
        assert_eq!(result.unwrap().frames, 1);
        assert_eq!(held_before_frames.get(), Some(true));
        assert_eq!((probe.opened, probe.closed), (1, 1));
        assert!(probe.model_held_at_open);
        // History never announces live intent; it only holds the model.
        assert!(!probe.live_held_at_open);
        assert!(probe.backfill_refused_in_frame);
        assert!(!health_lock_held(journal.path(), "face-inference"));
        assert!(solstone_core_segment::face_backfill::backfill_lease(journal.path()).is_ok());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn photo_face_queries_report_busy_while_backfill_keeps_the_model() {
        let journal = tempfile::tempdir().unwrap();
        let held = solstone_core_journal_io::hold_lock(
            journal.path().join("health").join("face-inference"),
            solstone_core_journal_io::LockOptions {
                timeout: std::time::Duration::ZERO,
                ..Default::default()
            },
        )
        .unwrap();
        // Never read: the live lease is taken before the photo is opened.
        let image = journal.path().join("photo.jpg");
        let images = [image.clone()];
        std::thread::scope(|scope| {
            let single = scope.spawn(|| query_photo_faces(&image, Some(journal.path()), false));
            let batch =
                scope.spawn(|| query_photo_faces_batch(&images, Some(journal.path()), false));
            assert!(matches!(
                single.join().unwrap(),
                Err(PhotoQueryError::Busy(_))
            ));
            assert!(matches!(
                batch.join().unwrap(),
                Err(PhotoQueryError::Busy(_))
            ));
        });
        drop(held);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn only_explicit_true_enables_faces_and_disabled_pass_preserves_screen_bytes() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir(journal.path().join("config")).unwrap();
        let config = journal.path().join("config/journal.json");
        let raw = journal.path().join("missing_screen.webm");
        let screen = raw.with_extension("jsonl");
        let original = b"independent existing transcript bytes\n";
        fs::write(&screen, original).unwrap();
        // On unless the owner turned it off; a corrupted value reads as off.
        for value in [
            json!({"faces":{"enabled":false}}),
            json!({"faces":{"enabled":"true"}}),
            json!({"faces":{"enabled":1}}),
            json!({"faces":{"enabled":null}}),
        ] {
            fs::write(&config, value.to_string()).unwrap();
            assert!(!enabled(journal.path()).unwrap());
            assert_eq!(
                run_segment(journal.path(), &raw, &screen, &|| false)
                    .unwrap()
                    .frames,
                0
            );
            assert_eq!(fs::read(&screen).unwrap(), original);
            assert!(!sidecar_path(&raw).exists());
        }
        for value in [
            json!({}),
            json!({"faces":{}}),
            json!({"faces":{"enabled":true}}),
        ] {
            fs::write(&config, value.to_string()).unwrap();
            assert!(enabled(journal.path()).unwrap(), "{value}");
        }
    }
}
