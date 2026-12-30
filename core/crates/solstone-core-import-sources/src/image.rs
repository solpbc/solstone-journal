// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native single-image import source.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use base64::Engine;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use jiff::civil::DateTime;
use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, ZonedDateTime};
use solstone_core_generate::{
    ClientError, ContentPart, GenerateRequest, GenerateResponse, OneShotClient, RefusalReason,
};
use solstone_core_import::{
    CreatedSegment, ImportPreview, ManifestWriteRequest, PublicationOperations, hash_source,
    write_manifest,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, atomic_replace, contained_path, create_directory_with_mode, install_file,
    path_lexists, write_text,
};
use solstone_core_segment::SegmentDir;
use solstone_core_segment::photo_observation::{
    AttributedText, BelongingClass, PHOTO_OBSERVATION_SCHEMA, PhotoObservation,
    PhotoObservationSource, PhotoObservationState, PhotoObservationTime, PhotoTimePrecision,
    PhotoTimeProvenance, read_or_project_photo_observation, write_photo_observation,
};
use tempfile::NamedTempFile;

/// The formats this source both decodes and can hand to a vision model. HEIC, HEIF and TIFF
/// are deliberately absent: the build carries no decoder for them, so offering them only
/// ends in an undecodable-source failure.
const IMAGE_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "gif"];
const IMPORT_STREAM: &str = "import.image";
use sha2::{Digest, Sha256};
use solstone_core_import::SourceHash;
use solstone_core_import::triage::{self, Kind as ContentKind, Verdict};

const SCREENSHOT_TRANSCRIPT: &str = "screenshot_transcript.md";
const TRANSCRIPT_FILENAME: &str = "image_transcript.md";
const IMAGE_META_FILENAME: &str = "image_meta.json";
const VISION_MAX_LONG_EDGE: u32 = 1920;
const VISION_JPEG_QUALITY: u8 = 85;
const VISION_SCHEMA_JSON: &str = include_str!("image_vision.schema.json");
const VISION_PROMPT: &str = "Describe what is in this image faithfully and concisely. \
Transcribe every legible piece of text verbatim, including small print, labels, signs, receipts, whiteboard writing, and URLs only when visible (never invent URLs). Return JSON:\n\
- description: concise plain visual description of the scene/subjects (no Markdown links or image markup).\n\
- visible_text: complete verbatim transcription of all legible text in the image (do not summarize, omit, or truncate any readable lines; separate lines with newlines), or null only if no legible text is visible.\n\
- belonging_class: \"lived_moment\" (scene, people, selfie, place, meal, life), \"reference_to_remember\" (whiteboard, slides, book, document, sign, menu, receipt, note), \"errand_or_utilitarian\" (parking spot, shelf/price tag, serial/label, screen photo), or \"noise_or_accidental\" (pocket shot, accidental blur, blank/obstructed).";
const VISION_CONTEXT: &str = "import.image.vision";
const VISIBLE_TEXT_MARKER: &str = "> [visible text — model-derived]";
const PRIVATE_IMPORT_FILE_MODE: u32 = 0o600;
const PRIVATE_IMPORT_DIR_MODE: u32 = 0o700;
const MODEL_DERIVED_LINE_PREFIX: char = '>';
const IMAGE_SEGMENT_PROBE_LIMIT: u32 = 60;
const REMOVING_SEGMENT_PREFIX: &str = ".removing_";

/// Return the canonical JSON schema used for single-pass photo vision reads.
#[must_use]
pub fn vision_json_schema() -> serde_json::Value {
    serde_json::from_str(VISION_SCHEMA_JSON).expect("embedded image vision schema is valid JSON")
}

/// Progress reported by one image import.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ProgressUpdate {
    pub current: u64,
    pub total: u64,
    pub earliest_date: String,
    pub latest_date: String,
    pub entities_found: u64,
}

/// How an imported photo was placed in time.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum PhotoTimeSource {
    /// Dated from photo metadata (EXIF or phone share capture timestamp).
    Capture,
    /// No capture date was present, so import time was used as a fallback.
    UploadFallback,
    /// Explicitly chosen by the owner (or inherited from a parent note).
    Owner,
}

impl PhotoTimeSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Capture => "capture",
            Self::UploadFallback => "upload_fallback",
            Self::Owner => "owner",
        }
    }
}

/// Optional provenance passed when preparing a standalone imported image or
/// synced library photo.
#[derive(Debug, Clone, Default)]
pub struct ImageImportOptions {
    pub caption: Option<String>,
    pub client_captured_at: Option<String>,
    pub original_filename: Option<String>,
    pub asset_id: Option<String>,
    pub time_provenance: Option<PhotoTimeProvenance>,
    pub capture_location: Option<solstone_core_import::CaptureLocation>,
    pub tz: Option<String>,
}

/// Structured single-pass vision output for a photo.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PhotoVisionReading {
    pub description: String,
    pub visible_text: Option<String>,
    pub belonging_class: Option<BelongingClass>,
}

/// Rich vision outcome distinguishing ready, thinking-off, retryable transient
/// failure, and non-retryable analysis unavailability.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PhotoVisionOutcome {
    Ready(PhotoVisionReading),
    ThinkingOff {
        reason: String,
    },
    TransientFailure {
        reason: String,
    },
    AnalysisUnavailable {
        reason: String,
    },
    /// No model has been asked yet.
    Pending,
}

impl PhotoVisionOutcome {
    #[must_use]
    pub fn to_description_outcome(&self) -> DescriptionOutcome {
        match self {
            Self::Ready(reading) => DescriptionOutcome::Generated(reading.description.clone()),
            Self::ThinkingOff { reason }
            | Self::TransientFailure { reason }
            | Self::AnalysisUnavailable { reason } => DescriptionOutcome::Unavailable {
                reason: reason.clone(),
            },
            Self::Pending => DescriptionOutcome::Unavailable {
                reason: "not described yet".to_owned(),
            },
        }
    }

    #[must_use]
    pub const fn state(&self) -> PhotoObservationState {
        match self {
            Self::Ready(_) => PhotoObservationState::Ready,
            Self::ThinkingOff { .. } => PhotoObservationState::ThinkingOff,
            Self::TransientFailure { .. } => PhotoObservationState::TransientFailure,
            Self::AnalysisUnavailable { .. } => PhotoObservationState::AnalysisUnavailable,
            Self::Pending => PhotoObservationState::Pending,
        }
    }

    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Ready(_) | Self::Pending => None,
            Self::ThinkingOff { reason }
            | Self::TransientFailure { reason }
            | Self::AnalysisUnavailable { reason } => Some(reason.as_str()),
        }
    }

    #[must_use]
    pub fn reading(&self) -> Option<&PhotoVisionReading> {
        match self {
            Self::Ready(reading) => Some(reading),
            _ => None,
        }
    }
}

/// Description status retained with an imported image.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DescriptionOutcome {
    Generated(String),
    Unavailable { reason: String },
}

/// Result of writing one image source segment and its import manifest.
#[derive(Debug)]
pub struct ImageImportResult {
    pub files_created: Vec<PathBuf>,
    pub created_segment: CreatedSegment,
    pub days_affected: Vec<String>,
    pub description: DescriptionOutcome,
    pub observation: Option<PhotoObservation>,
}

/// Errors raised while importing a source image.
#[derive(Debug)]
pub enum ImageImportError {
    MissingSource {
        path: PathBuf,
    },
    SourceNotFile {
        path: PathBuf,
    },
    UndecodableSource {
        path: PathBuf,
        detail: String,
    },
    Install {
        path: PathBuf,
        detail: String,
    },
    JournalIo {
        path: PathBuf,
        detail: String,
    },
    StreamMarker {
        day: String,
        detail: String,
    },
    Manifest {
        detail: String,
    },
    ImageSegmentDayOverflow {
        day: String,
        stream: String,
        start: String,
    },
    ImageSegmentCollision {
        day: String,
        stream: String,
        start: String,
        attempts: u32,
    },
    CouldNotDetectTimestamp {
        path: PathBuf,
    },
    Stopped,
}

impl fmt::Display for ImageImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CouldNotDetectTimestamp { path } => {
                write!(
                    formatter,
                    "could not detect creation timestamp for image: {}",
                    path.display()
                )
            }
            Self::MissingSource { path } => {
                write!(formatter, "image source is missing: {}", path.display())
            }
            Self::SourceNotFile { path } => {
                write!(formatter, "image source is not a file: {}", path.display())
            }
            Self::UndecodableSource { path, detail } => {
                write!(
                    formatter,
                    "cannot decode image {}: {detail}",
                    path.display()
                )
            }
            Self::Install { path, detail } => {
                write!(
                    formatter,
                    "cannot install image source {}: {detail}",
                    path.display()
                )
            }
            Self::JournalIo { path, detail } => {
                write!(
                    formatter,
                    "cannot write image import {}: {detail}",
                    path.display()
                )
            }
            Self::StreamMarker { day, detail } => write!(
                formatter,
                "original image for {day} remains installed, but could not advance its stream marker: {detail}"
            ),
            Self::Manifest { detail } => {
                write!(formatter, "cannot write image import manifest: {detail}")
            }
            Self::ImageSegmentDayOverflow { day, stream, start } => write!(
                formatter,
                "image segment collision probe crosses day boundary for {day}/{stream} at {start}"
            ),
            Self::ImageSegmentCollision {
                day,
                stream,
                start,
                attempts,
            } => write!(
                formatter,
                "image segment collision for {day}/{stream} at {start} after {attempts} attempts; retrying this file fails until its file time changes"
            ),
            Self::Stopped => formatter.write_str("import stopped"),
        }
    }
}

impl std::error::Error for ImageImportError {}

/// A generate-wire client injected at the image import boundary.
pub trait WireClient {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError>;
}

/// Production generate-wire client.
pub struct SystemWireClient;

impl WireClient for SystemWireClient {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        OneShotClient::sibling()?.execute(request)
    }
}

/// Generate under the journal that owns this source, including service invocations.
pub(crate) struct JournalWireClient<'a>(pub &'a Path);

impl WireClient for JournalWireClient<'_> {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        let journal = self
            .0
            .to_str()
            .ok_or_else(|| ClientError::Resolve("journal path is not UTF-8".to_owned()))?;
        OneShotClient::sibling()?
            .with_env("SOLSTONE_JOURNAL", journal)
            .execute(request)
    }
}

/// Return whether `extension` (no leading dot, any case) names an advertised image format.
pub fn is_image_extension(extension: &str) -> bool {
    IMAGE_EXTENSIONS
        .iter()
        .any(|expected| extension.eq_ignore_ascii_case(expected))
}

/// Return whether `path` is an advertised image-source file.
pub fn detect(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(is_image_extension)
}

fn read_extra_exif(path: &Path) -> Option<Vec<u8>> {
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::WebP | ImageFormat::Tiff)
    ) {
        return None;
    }
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(16 * 1024 * 1024);
    reader.limits(limits);
    reader.into_decoder().ok()?.exif_metadata().ok().flatten()
}

pub fn detected_creation_stamp(
    path: &Path,
    filename: Option<&str>,
    zone: &TimeZone,
) -> Option<solstone_core_import::Timestamp> {
    let extra_exif = read_extra_exif(path);
    solstone_core_import::detect_creation_with_exif(path, filename, zone, extra_exif.as_deref())
}

/// Detect a photo's creation moment in its own capture timezone from embedded EXIF only.
/// Filenames are never consulted.
pub fn detected_photo_capture_moment(
    path: &Path,
    zone: &TimeZone,
) -> Option<solstone_core_import::CaptureMoment> {
    let extra_exif = read_extra_exif(path);
    solstone_core_import::detect_photo_capture_moment(path, zone, extra_exif.as_deref())
}

struct PlacedImageMoment {
    stamp: solstone_core_import::Timestamp,
    utc_offset_seconds: Option<i32>,
    tz: Option<String>,
    time_source: PhotoTimeSource,
    time_provenance: PhotoTimeProvenance,
}

fn place_image_moment(
    path: &Path,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    extra_exif: Option<&[u8]>,
    client_captured_at: Option<&str>,
    prefer_client_captured_at: bool,
) -> Result<PlacedImageMoment, ImageImportError> {
    if let Some(owner) = owner_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(owner)
    {
        return Ok(PlacedImageMoment {
            stamp: ts,
            utc_offset_seconds: None,
            tz: None,
            time_source: PhotoTimeSource::Owner,
            time_provenance: PhotoTimeProvenance::Owner,
        });
    }
    if prefer_client_captured_at
        && let Some(raw) = client_captured_at
        && let Some(moment) = solstone_core_import::parse_client_captured_at(raw, zone)
    {
        return Ok(PlacedImageMoment {
            stamp: moment.stamp,
            utc_offset_seconds: moment.utc_offset_seconds,
            tz: moment.tz,
            time_source: PhotoTimeSource::Capture,
            time_provenance: PhotoTimeProvenance::ClientCapturedAt,
        });
    }
    if let Some(moment) = solstone_core_import::detect_photo_capture_moment(path, zone, extra_exif)
    {
        return Ok(PlacedImageMoment {
            stamp: moment.stamp,
            utc_offset_seconds: moment.utc_offset_seconds,
            tz: moment.tz,
            time_source: PhotoTimeSource::Capture,
            time_provenance: PhotoTimeProvenance::Exif,
        });
    }
    if !prefer_client_captured_at
        && let Some(raw) = client_captured_at
        && let Some(moment) = solstone_core_import::parse_client_captured_at(raw, zone)
    {
        return Ok(PlacedImageMoment {
            stamp: moment.stamp,
            utc_offset_seconds: moment.utc_offset_seconds,
            tz: moment.tz,
            time_source: PhotoTimeSource::Capture,
            time_provenance: PhotoTimeProvenance::ClientCapturedAt,
        });
    }
    if let Some(fallback) = fallback_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(fallback)
    {
        return Ok(PlacedImageMoment {
            stamp: ts,
            utc_offset_seconds: None,
            tz: None,
            time_source: PhotoTimeSource::UploadFallback,
            time_provenance: PhotoTimeProvenance::UploadFallback,
        });
    }
    Err(ImageImportError::CouldNotDetectTimestamp {
        path: path.to_path_buf(),
    })
}

fn format_capture_instant(
    naive: DateTime,
    utc_offset_seconds: Option<i32>,
    time_source: PhotoTimeSource,
) -> Option<String> {
    if time_source == PhotoTimeSource::UploadFallback {
        return None;
    }
    let civil = naive.strftime("%Y-%m-%dT%H:%M:%S").to_string();
    match utc_offset_seconds {
        Some(secs) => {
            let sign = if secs < 0 { '-' } else { '+' };
            let abs = secs.unsigned_abs();
            Some(format!(
                "{civil}{sign}{:02}:{:02}",
                abs / 3600,
                (abs % 3600) / 60
            ))
        }
        None => Some(civil),
    }
}

fn zoned_from_placed(
    naive: DateTime,
    utc_offset_seconds: Option<i32>,
    zone: &TimeZone,
) -> Option<ZonedDateTime> {
    if let Some(seconds) = utc_offset_seconds
        && let Ok(offset) = Offset::from_seconds(seconds)
        && let Ok(instant) = offset.to_timestamp(naive)
    {
        return Some(instant.to_zoned_datetime(TimeZone::fixed(offset)));
    }
    solstone_core_time::from_local(zone, naive).earliest()
}

/// Preview one image source without writing any journal state, dated on the
/// photo's capture day when known or the owner's day in `zone` otherwise.
pub fn preview(
    path: &Path,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
) -> ImportPreview {
    let Ok((image, format, _, _, exif, _)) = read_image(path, false) else {
        return degenerate_preview();
    };
    let Some((format, _)) = format_details(format) else {
        return degenerate_preview();
    };
    let Ok(placed) = place_image_moment(
        path,
        zone,
        owner_timestamp,
        fallback_timestamp,
        exif.as_deref(),
        None,
        false,
    ) else {
        return degenerate_preview();
    };
    let Ok(naive) = DateTime::strptime("%Y%m%d_%H%M%S", placed.stamp.as_str()) else {
        return degenerate_preview();
    };
    let Some(timestamp) = zoned_from_placed(naive, placed.utc_offset_seconds, zone) else {
        return degenerate_preview();
    };
    ImportPreview {
        date_range: (
            timestamp.strftime("%Y%m%d").to_string(),
            timestamp.strftime("%Y%m%d").to_string(),
        ),
        item_count: 1,
        entity_count: 0,
        summary: solstone_core_cli_copy::display(
            "journal.cli.importer.preview.image.one",
            [
                ("format", &format),
                ("width", &image.width()),
                ("height", &image.height()),
            ],
        ),
    }
}

/// Plan the real image destination without generation, locks, or journal writes.
pub fn preview_size(
    path: &Path,
    journal: &Path,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
) -> Result<solstone_core_import::size::ImportSize, ImageImportError> {
    let (_, format, _, _, exif, _) = read_image(path, false)?;
    if format_details(format).is_none() {
        return Err(ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: format!("unsupported image format {format:?}"),
        });
    }
    let client_captured_at = path
        .parent()
        .filter(|parent| parent.parent() == Some(journal.join("imports").as_path()))
        .and_then(|dir| dir.file_name().and_then(|id| id.to_str()))
        .and_then(|id| {
            solstone_core_import::read_provenance(journal, id)
                .ok()
                .flatten()
        })
        .and_then(|meta| {
            meta.get("captured_at")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        });
    let placed = place_image_moment(
        path,
        zone,
        owner_timestamp,
        fallback_timestamp,
        exif.as_deref(),
        client_captured_at.as_deref(),
        false,
    )?;
    let final_stamp =
        solstone_core_import::source_timestamp_for_preview(journal, &placed.stamp, path)
            .unwrap_or(placed.stamp);
    let naive = DateTime::strptime("%Y%m%d_%H%M%S", final_stamp.as_str()).map_err(|error| {
        ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: error.to_string(),
        }
    })?;
    let Some(timestamp) = zoned_from_placed(naive, placed.utc_offset_seconds, zone) else {
        return Err(ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: "invalid local timestamp in timezone".to_owned(),
        });
    };
    let extension = path
        .extension()
        .map(|value| format!(".{}", value.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    let planned = allocate_image_segment(
        journal,
        IMPORT_STREAM,
        timestamp.datetime(),
        path,
        &extension,
        false,
        true,
        None,
    )?;
    Ok(solstone_core_import::size::ImportSize {
        recordings: [solstone_core_import::size::Recording {
            day: planned.day,
            stream: IMPORT_STREAM.to_owned(),
            segment: planned.segment,
        }]
        .into(),
        ..Default::default()
    })
}

/// In-memory prepared image import data before publication phase.
#[derive(Debug, Clone)]
pub struct PreparedImage {
    pub path: PathBuf,
    pub image: DynamicImage,
    pub format: ImageFormat,
    pub modified: SystemTime,
    pub description: DescriptionOutcome,
    pub vision: PhotoVisionOutcome,
    pub timestamp: ZonedDateTime,
    /// Original capture instant prior to any same-second segment collision bump.
    pub captured_at: Option<String>,
    pub day: String,
    pub segment: String,
    pub format_name: &'static str,
    pub mime_type: &'static str,
    pub extension: String,
    pub title: String,
    pub time_source: PhotoTimeSource,
    pub time_provenance: PhotoTimeProvenance,
    pub utc_offset_seconds: Option<i32>,
    pub tz: Option<String>,
    pub caption: Option<String>,
    pub original_filename: Option<String>,
    pub asset_id: Option<String>,
    pub capture_location: Option<solstone_core_import::CaptureLocation>,
    triage: Option<Box<ImageTriage>>,
}

#[derive(Debug, Clone)]
struct ImageTriage {
    verdict: Verdict,
    source_hash: SourceHash,
}

/// Decode and generate AI description for an image in memory without touching chronicle.
pub fn prepare_image(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
) -> Result<PreparedImage, ImageImportError> {
    prepare(
        path,
        wire,
        zone,
        owner_timestamp,
        fallback_timestamp,
        false,
        ImageImportOptions::default(),
    )
}

/// Prepare a standalone image and determine its kind from the decoded source.
pub fn prepare_manual_image(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
) -> Result<PreparedImage, ImageImportError> {
    prepare(
        path,
        wire,
        zone,
        owner_timestamp,
        fallback_timestamp,
        true,
        ImageImportOptions::default(),
    )
}

/// Prepare a standalone image with optional provenance from `import.json`
/// (owner caption, client capture timestamp, and original filename).
pub fn prepare_manual_image_with_options(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    options: ImageImportOptions,
) -> Result<PreparedImage, ImageImportError> {
    prepare(
        path,
        wire,
        zone,
        owner_timestamp,
        fallback_timestamp,
        true,
        options,
    )
}

/// Read a reduced library still with its producer-declared role. A persisted
/// reading lets interrupted publication resume without another model call.
pub fn prepare_library_photo(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    fallback_timestamp: &str,
    options: ImageImportOptions,
    reading: Option<PhotoVisionOutcome>,
) -> Result<PreparedImage, ImageImportError> {
    prepare_with_reading(
        path,
        wire,
        zone,
        None,
        Some(fallback_timestamp),
        false,
        true,
        options,
        reading,
    )
}

fn prepare(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    manual: bool,
    options: ImageImportOptions,
) -> Result<PreparedImage, ImageImportError> {
    prepare_with_reading(
        path,
        wire,
        zone,
        owner_timestamp,
        fallback_timestamp,
        manual,
        false,
        options,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn prepare_with_reading(
    path: &Path,
    wire: &dyn WireClient,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    manual: bool,
    prefer_options_metadata: bool,
    options: ImageImportOptions,
    reading: Option<PhotoVisionOutcome>,
) -> Result<PreparedImage, ImageImportError> {
    let (image, format, modified, orientation, exif, triage) = read_image(path, manual)?;
    let (format_name, mime_type) =
        format_details(format).ok_or_else(|| ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: format!("unsupported image format {format:?}"),
        })?;
    let placed = place_image_moment(
        path,
        zone,
        owner_timestamp,
        fallback_timestamp,
        exif.as_deref(),
        options.client_captured_at.as_deref(),
        prefer_options_metadata,
    )?;
    let naive = DateTime::strptime("%Y%m%d_%H%M%S", placed.stamp.as_str()).map_err(|error| {
        ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: error.to_string(),
        }
    })?;
    let Some(timestamp) = zoned_from_placed(naive, placed.utc_offset_seconds, zone) else {
        return Err(ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: "invalid local timestamp in timezone".to_owned(),
        });
    };
    let day = timestamp.strftime("%Y%m%d").to_string();
    let segment = format!("{}_0", timestamp.strftime("%H%M%S"));
    let extension = path
        .extension()
        .map(|value| format!(".{}", value.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    let title = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let caption = options
        .caption
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let original_filename = options
        .original_filename
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            path.file_name()
                .map(|value| value.to_string_lossy().into_owned())
                .filter(|value| !value.is_empty())
        });

    let time_provenance = if placed.time_source == PhotoTimeSource::UploadFallback {
        PhotoTimeProvenance::UploadFallback
    } else {
        options.time_provenance.unwrap_or(placed.time_provenance)
    };
    let captured_at = format_capture_instant(naive, placed.utc_offset_seconds, placed.time_source);
    let tz = placed.tz.or(options.tz);
    let asset_id = options
        .asset_id
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());

    let vision = reading.unwrap_or_else(|| match vision_jpeg(path, format, &image, orientation) {
        Ok(_) if !solstone_core_import::work_continues() => PhotoVisionOutcome::TransientFailure {
            reason: "generate cancelled".to_owned(),
        },
        Ok(jpeg) => {
            let (described, _) = read_vision_pixels(&jpeg, wire);
            if solstone_core_import::work_continues() {
                described
            } else {
                PhotoVisionOutcome::TransientFailure {
                    reason: "generate cancelled".to_owned(),
                }
            }
        }
        Err(error) => PhotoVisionOutcome::AnalysisUnavailable {
            reason: format!("cannot prepare image for vision: {error}"),
        },
    });
    let description = vision.to_description_outcome();

    let capture_location = (placed.time_source == PhotoTimeSource::Capture
        && !triage
            .as_ref()
            .is_some_and(|t| t.verdict.kind == ContentKind::Screen))
    .then(|| {
        if prefer_options_metadata {
            options.capture_location
        } else {
            solstone_core_import::detect_photo_capture_location(path, exif.as_deref())
                .or(options.capture_location)
        }
    })
    .flatten();

    Ok(PreparedImage {
        path: path.to_path_buf(),
        image,
        format,
        modified,
        description,
        vision,
        timestamp,
        captured_at,
        day,
        segment,
        format_name,
        mime_type,
        extension,
        title,
        time_source: placed.time_source,
        time_provenance,
        utc_offset_seconds: placed.utc_offset_seconds,
        tz,
        caption,
        original_filename,
        asset_id,
        capture_location,
        triage,
    })
}

struct ClaimedImageSegment {
    day: String,
    segment: String,
    directory: PathBuf,
    binding: solstone_core_journal_io::JournalRoot,
    existing_original: Option<PathBuf>,
}

fn claim_image_segment(
    journal_root: &Path,
    stream: &str,
    start: DateTime,
    source: &Path,
    extension: &str,
    snapshot: Option<&ImageTriage>,
) -> Result<ClaimedImageSegment, ImageImportError> {
    let planned = allocate_image_segment(
        journal_root,
        stream,
        start,
        source,
        extension,
        true,
        snapshot.is_some(),
        snapshot.map(|source| &source.source_hash),
    )?;
    Ok(ClaimedImageSegment {
        day: planned.day,
        segment: planned.segment,
        directory: planned.directory,
        binding: planned
            .binding
            .expect("publication acquired a segment binding"),
        existing_original: planned.existing_original,
    })
}

struct ImageAllocation {
    day: String,
    segment: String,
    directory: PathBuf,
    binding: Option<solstone_core_journal_io::JournalRoot>,
    existing_original: Option<PathBuf>,
}

#[allow(clippy::too_many_arguments)]
fn allocate_image_segment(
    journal_root: &Path,
    stream: &str,
    start: DateTime,
    source: &Path,
    extension: &str,
    publish: bool,
    manual: bool,
    snapshot_hash: Option<&SourceHash>,
) -> Result<ImageAllocation, ImageImportError> {
    let source_meta = fs::symlink_metadata(source).map_err(|error| ImageImportError::Install {
        path: source.to_path_buf(),
        detail: error.to_string(),
    })?;
    if !source_meta.is_file() {
        return Err(ImageImportError::Install {
            path: source.to_path_buf(),
            detail: "source is not a regular file".to_owned(),
        });
    }
    let source_len = source_meta.len();

    let day = start.strftime("%Y%m%d").to_string();
    let parent =
        contained_path(journal_root, &format!("chronicle/{day}/{stream}")).map_err(|error| {
            ImageImportError::JournalIo {
                path: journal_root.to_path_buf(),
                detail: error.to_string(),
            }
        })?;
    if publish {
        fs::create_dir_all(&parent).map_err(|error| ImageImportError::JournalIo {
            path: parent.clone(),
            detail: error.to_string(),
        })?;
    }

    let expected_original_name = format!("original{extension}");
    let screenshot_original_name = format!("original.screenshot{extension}");
    let mut cached_source_hash = snapshot_hash.cloned();

    for attempt in 0..IMAGE_SEGMENT_PROBE_LIMIT {
        let candidate_time = start
            .checked_add(SignedDuration::from_secs(i64::from(attempt)))
            .expect("a probed segment time is a representable time");
        if candidate_time.strftime("%Y%m%d").to_string() != day {
            return Err(ImageImportError::ImageSegmentDayOverflow {
                day,
                stream: stream.to_owned(),
                start: start.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
            });
        }
        let segment = format!(
            "{:02}{:02}{:02}_0",
            candidate_time.hour(),
            candidate_time.minute(),
            candidate_time.second()
        );
        let removing_path = parent.join(format!("{REMOVING_SEGMENT_PREFIX}{segment}"));
        match path_lexists(&removing_path) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(error) => {
                return Err(ImageImportError::JournalIo {
                    path: removing_path,
                    detail: error.to_string(),
                });
            }
        }

        let candidate_path = parent.join(&segment);
        let candidate_io =
            |error: solstone_core_segment::SegmentError| ImageImportError::JournalIo {
                path: candidate_path.clone(),
                detail: error.to_string(),
            };
        let removed = match solstone_core_segment::owner_deletion_state(&candidate_path)
            .map_err(candidate_io)?
        {
            solstone_core_segment::OwnerDeletionState::Live => false,
            solstone_core_segment::OwnerDeletionState::Deleted => true,
            solstone_core_segment::OwnerDeletionState::Staged
            | solstone_core_segment::OwnerDeletionState::Occupied => continue,
        };
        // Activity corrections and receipt suppression address a photo by
        // coordinate. Keep a removed import's place reserved, even after its
        // trash item expires. A deliberate new import gets a fresh place.
        if removed && stream == "import.image" {
            use solstone_core_segment::photo_receipt::{
                JournalPhotoReceiptStore, PhotoSegmentCoordinate,
            };
            let io = |detail: String| ImageImportError::JournalIo {
                path: candidate_path.clone(),
                detail,
            };
            let marker =
                fs::read(candidate_path.join("tombstone.json")).map_err(|e| io(e.to_string()))?;
            let marker: serde_json::Value =
                serde_json::from_slice(&marker).map_err(|e| io(e.to_string()))?;
            if marker.get("cid").is_some()
                || !JournalPhotoReceiptStore::new(journal_root)
                    .lookup_segment_receipts(&PhotoSegmentCoordinate {
                        day: day.clone(),
                        stream: stream.to_owned(),
                        segment: segment.clone(),
                    })
                    .map_err(|e| io(e.to_string()))?
                    .is_empty()
            {
                continue;
            }
        }
        let reclaimed = removed && publish && {
            match solstone_core_segment::reclaim_for_arrival(&candidate_path)
                .map_err(candidate_io)?
            {
                solstone_core_segment::Arrival::Reclaimed => true,
                solstone_core_segment::Arrival::Free => false,
                solstone_core_segment::Arrival::Live | solstone_core_segment::Arrival::Removing => {
                    continue;
                }
            }
        };
        let _allocation = if publish {
            Some(
                solstone_core_segment::output_attempt::SegmentMutation::acquire(
                    &candidate_path,
                    solstone_core_journal_io::LockOptions::default(),
                )
                .map_err(|error| ImageImportError::JournalIo {
                    path: candidate_path.clone(),
                    detail: error.to_string(),
                })?,
            )
        } else {
            None
        };
        if stream == "import.image"
            && !candidate_path
                .try_exists()
                .map_err(|e| ImageImportError::JournalIo {
                    path: candidate_path.clone(),
                    detail: e.to_string(),
                })?
        {
            use solstone_core_segment::photo_receipt::{
                JournalPhotoReceiptStore, PhotoSegmentCoordinate,
            };
            let io = |detail: String| ImageImportError::JournalIo {
                path: candidate_path.clone(),
                detail,
            };
            let coord = PhotoSegmentCoordinate {
                day: day.clone(),
                stream: stream.into(),
                segment: segment.clone(),
            };
            if JournalPhotoReceiptStore::new(journal_root)
                .has_segment_index(&coord)
                .map_err(|e| io(e.to_string()))?
                || solstone_core_trash::claimed_paths(journal_root, "")
                    .map_err(|e| io(e.to_string()))?
                    .contains(&format!("chronicle/{day}/{stream}/{segment}"))
            {
                continue;
            }
        }
        let create = if reclaimed {
            // Under the lock, the reclaimed folder is ours only while it is
            // still empty; anything written into it meanwhile steps us on.
            match fs::read_dir(&candidate_path).map(|mut entries| entries.next().is_none()) {
                Ok(true) => Ok(()),
                Ok(false) => continue,
                Err(error) => Err(error),
            }
        } else if removed && !publish {
            Ok(())
        } else if publish {
            fs::create_dir(&candidate_path)
        } else {
            match fs::symlink_metadata(&candidate_path) {
                Ok(_) => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            }
        };
        let mut existing_original = None;
        match create {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let candidate_meta = match fs::symlink_metadata(&candidate_path) {
                    Ok(meta) => meta,
                    Err(error) => {
                        return Err(ImageImportError::JournalIo {
                            path: candidate_path,
                            detail: error.to_string(),
                        });
                    }
                };
                if candidate_meta.file_type().is_symlink() || !candidate_meta.is_dir() {
                    continue;
                }
                let tombstone_path = candidate_path.join("tombstone.json");
                match path_lexists(&tombstone_path) {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(error) => {
                        return Err(ImageImportError::JournalIo {
                            path: tombstone_path,
                            detail: error.to_string(),
                        });
                    }
                }
                let entries = match fs::read_dir(&candidate_path) {
                    Ok(entries) => entries,
                    Err(error) => {
                        return Err(ImageImportError::JournalIo {
                            path: candidate_path,
                            detail: error.to_string(),
                        });
                    }
                };
                let mut original_entries = Vec::new();
                for entry in entries {
                    let entry = entry.map_err(|error| ImageImportError::JournalIo {
                        path: candidate_path.clone(),
                        detail: error.to_string(),
                    })?;
                    let name = entry.file_name();
                    let name_str = name.to_string_lossy();
                    if name_str.starts_with("original.") && !name_str.ends_with(".lock") {
                        original_entries.push(entry);
                    }
                }
                if original_entries.len() != 1 {
                    continue;
                }
                let original_entry = &original_entries[0];
                let original_name = original_entry.file_name();
                if original_name != expected_original_name.as_str()
                    && !(manual && original_name == screenshot_original_name.as_str())
                {
                    continue;
                }
                let occupant_path = original_entry.path();
                let occupant_meta = match fs::symlink_metadata(&occupant_path) {
                    Ok(meta) => meta,
                    Err(_) => continue,
                };
                if occupant_meta.file_type().is_symlink() || !occupant_meta.is_file() {
                    continue;
                }
                if occupant_meta.len() != source_len {
                    continue;
                }
                let occupant_hash = match hash_source(&occupant_path) {
                    Ok(hash) => hash,
                    Err(_) => continue,
                };
                let source_hash = match &cached_source_hash {
                    Some(hash) => hash,
                    None => {
                        let hash =
                            hash_source(source).map_err(|error| ImageImportError::Install {
                                path: source.to_path_buf(),
                                detail: error.to_string(),
                            })?;
                        cached_source_hash.insert(hash)
                    }
                };
                if occupant_hash.as_str() != source_hash.as_str() {
                    continue;
                }
                existing_original = Some(occupant_path);
            }
            Err(error) => {
                return Err(ImageImportError::JournalIo {
                    path: candidate_path,
                    detail: error.to_string(),
                });
            }
        }

        if !publish {
            return Ok(ImageAllocation {
                day,
                segment,
                directory: candidate_path,
                binding: None,
                existing_original,
            });
        }
        let resolved =
            SegmentDir::resolve(journal_root, &day, &segment, stream).map_err(|error| {
                ImageImportError::JournalIo {
                    path: journal_root.to_path_buf(),
                    detail: error.to_string(),
                }
            })?;
        create_directory_with_mode(resolved.path(), PRIVATE_IMPORT_DIR_MODE).map_err(|error| {
            ImageImportError::JournalIo {
                path: resolved.path().to_path_buf(),
                detail: error.to_string(),
            }
        })?;
        return Ok(ImageAllocation {
            day,
            segment,
            directory: resolved.path().to_path_buf(),
            existing_original,
            binding: Some(
                solstone_core_journal_io::JournalRoot::open(resolved.path()).map_err(|error| {
                    ImageImportError::JournalIo {
                        path: resolved.path().to_path_buf(),
                        detail: error.to_string(),
                    }
                })?,
            ),
        });
    }

    Err(ImageImportError::ImageSegmentCollision {
        day,
        stream: stream.to_owned(),
        start: start.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
        attempts: IMAGE_SEGMENT_PROBE_LIMIT,
    })
}

/// Install the original and transcript at `start`, without an image import record.
///
/// The note's time is `start`. The image import record is a separate import, and
/// this path does not write one.
pub fn install_image_at(
    prepared: &PreparedImage,
    journal_root: &Path,
    start: DateTime,
    publication: &dyn PublicationOperations,
    attachment: Option<(&str, &str)>,
) -> Result<ImageImportResult, ImageImportError> {
    install_photo_in_stream_with_faces(
        prepared,
        journal_root,
        IMPORT_STREAM,
        start,
        publication,
        attachment,
        None,
        &crate::photo_faces::SystemPhotoFaceDetector,
    )
}

/// Decode an image in memory, leaving its description for the segment's own
/// first pass, so a bulk import never waits on a model.
pub fn prepare_undescribed_image(
    path: &Path,
    zone: &TimeZone,
    owner_timestamp: &str,
) -> Result<PreparedImage, ImageImportError> {
    prepare_with_reading(
        path,
        &crate::NullWireClient,
        zone,
        Some(owner_timestamp),
        None,
        false,
        false,
        ImageImportOptions::default(),
        Some(PhotoVisionOutcome::Pending),
    )
}

/// Whether these bytes are a whole picture the journal can keep.
#[must_use]
pub fn is_readable_image(bytes: &[u8]) -> bool {
    image::guess_format(bytes).is_ok_and(|format| {
        format_details(format).is_some()
            && ImageReader::with_format(Cursor::new(bytes), format)
                .into_decoder()
                .and_then(DynamicImage::from_decoder)
                .is_ok()
    })
}

/// Install one prepared photo with its original in a private staged journal.
/// Who is in it can only be checked against the live journal, so that waits.
pub fn stage_image_at(
    prepared: &PreparedImage,
    stage: &Path,
    start: DateTime,
    publication: &dyn PublicationOperations,
    import_id: &str,
) -> Result<ImageImportResult, ImageImportError> {
    if !solstone_core_import::work_continues() {
        return Err(ImageImportError::Stopped);
    }
    let claimed = claim_image_segment(
        stage,
        IMPORT_STREAM,
        start,
        &prepared.path,
        &prepared.extension,
        prepared.triage.as_deref(),
    )?;
    finish_claimed_photo(
        prepared,
        stage,
        IMPORT_STREAM,
        claimed,
        publication,
        None,
        Some(import_id),
        &crate::photo_faces::SystemPhotoFaceDetector,
        &|| true,
        false,
    )
}

/// Install one prepared photo into `stream` (such as `import.image` or a syncing
/// `photos` stream), writing its original, `image_meta.json`, `image_transcript.md`,
/// optional GPS sighting, optional desktop photo face pass, and canonical
/// `photo_observation.json`.
#[allow(clippy::too_many_arguments)]
pub fn install_photo_in_stream_with_faces(
    prepared: &PreparedImage,
    journal_root: &Path,
    stream: &str,
    start: DateTime,
    publication: &dyn PublicationOperations,
    attachment: Option<(&str, &str)>,
    import_id: Option<&str>,
    face_detector: &dyn crate::photo_faces::PhotoFaceDetector,
) -> Result<ImageImportResult, ImageImportError> {
    if !solstone_core_import::work_continues() {
        return Err(ImageImportError::Stopped);
    }
    let snapshot = prepared.triage.as_deref();
    let claimed = claim_image_segment(
        journal_root,
        stream,
        start,
        &prepared.path,
        &prepared.extension,
        snapshot,
    )?;
    finish_claimed_photo(
        prepared,
        journal_root,
        stream,
        claimed,
        publication,
        attachment,
        import_id,
        face_detector,
        &|| true,
        true,
    )
}

/// Publish the result of an admitted library still in its existing raw segment.
/// Its coordinate was allocated by asset identity at receipt time.
pub fn finish_library_photo(
    prepared: &PreparedImage,
    journal_root: &Path,
    day: &str,
    segment: &str,
    publication: &dyn PublicationOperations,
    face_detector: &dyn crate::photo_faces::PhotoFaceDetector,
    may_publish: &dyn Fn() -> bool,
) -> Result<ImageImportResult, ImageImportError> {
    let stream = solstone_core_segment::PHOTOS_SOURCE;
    let dir = SegmentDir::resolve(journal_root, day, segment, stream).map_err(|e| {
        ImageImportError::JournalIo {
            path: journal_root.to_owned(),
            detail: e.to_string(),
        }
    })?;
    let directory = dir.path().to_owned();
    let claimed = ClaimedImageSegment {
        day: day.to_owned(),
        segment: segment.to_owned(),
        binding: solstone_core_journal_io::JournalRoot::open(&directory).map_err(|e| {
            ImageImportError::JournalIo {
                path: directory.clone(),
                detail: e.to_string(),
            }
        })?,
        existing_original: None,
        directory,
    };
    finish_claimed_photo(
        prepared,
        journal_root,
        stream,
        claimed,
        publication,
        None,
        None,
        face_detector,
        may_publish,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_claimed_photo(
    prepared: &PreparedImage,
    journal_root: &Path,
    stream: &str,
    claimed: ClaimedImageSegment,
    publication: &dyn PublicationOperations,
    attachment: Option<(&str, &str)>,
    import_id: Option<&str>,
    face_detector: &dyn crate::photo_faces::PhotoFaceDetector,
    may_publish: &dyn Fn() -> bool,
    initial_face_pass: bool,
) -> Result<ImageImportResult, ImageImportError> {
    let snapshot = prepared.triage.as_deref();
    let original_prefix =
        if snapshot.is_some_and(|snapshot| snapshot.verdict.kind == ContentKind::Screen) {
            "original.screenshot"
        } else {
            "original"
        };
    // Reusing a segment with the same original keeps its existing kind, even
    // if the source has since been renamed or the classifier has changed.
    let original_path = claimed.existing_original.clone().unwrap_or_else(|| {
        claimed
            .directory
            .join(format!("{original_prefix}{}", prepared.extension))
    });
    let screenshot = original_path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with("original.screenshot."));
    let transcript_path = claimed.directory.join(if screenshot {
        SCREENSHOT_TRANSCRIPT
    } else {
        TRANSCRIPT_FILENAME
    });
    if attachment.is_none() {
        install_source(
            &prepared.path,
            &original_path,
            prepared.modified,
            &claimed.binding,
            journal_root,
            &claimed.day,
            publication,
            snapshot,
            claimed.existing_original.is_none(),
            may_publish,
        )?;
    }
    let transcript_date = format!(
        "{}-{}-{}",
        &claimed.day[0..4],
        &claimed.day[4..6],
        &claimed.day[6..8]
    );
    let transcript = render_image_document(
        &prepared.title,
        prepared.format_name,
        prepared.image.width(),
        prepared.image.height(),
        &transcript_date,
        prepared.caption.as_deref(),
        &prepared.description,
        prepared
            .vision
            .reading()
            .and_then(|r| r.visible_text.as_deref()),
    );
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [transcript_path.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: transcript_path.clone(),
        detail: error.to_string(),
    })?;
    let commit =
        claims
            .commit(&claimed.directory)
            .map_err(|error| ImageImportError::JournalIo {
                path: transcript_path.clone(),
                detail: error.to_string(),
            })?;
    claimed
        .binding
        .revalidate_canonical_binding()
        .map_err(|error| ImageImportError::JournalIo {
            path: transcript_path.clone(),
            detail: error.to_string(),
        })?;
    if !may_publish() {
        return Err(ImageImportError::Stopped);
    }
    let source_selector_and_hash = if let Some((attach_import_id, filename)) = attachment {
        let hash = hash_source(&prepared.path).map_err(|error| ImageImportError::Manifest {
            detail: error.to_string(),
        })?;
        let reference = serde_json::json!({
            "import_id": attach_import_id,
            "source_name": filename,
            "source_sha256": hash.as_str(),
            "source_timestamp": prepared.timestamp.timestamp().as_second(),
        });
        let path = claimed.directory.join("image_source.json");
        let encoded = reference.to_string();
        atomic_replace(
            &path,
            encoded.as_bytes(),
            AtomicWriteOptions {
                mode: Some(PRIVATE_IMPORT_FILE_MODE),
            },
        )
        .map_err(|error| ImageImportError::JournalIo {
            path: path.clone(),
            detail: error.to_string(),
        })?;
        let selector_sha = format!("{:x}", Sha256::digest(encoded.as_bytes()));
        ("image_source.json".to_owned(), Some(selector_sha))
    } else {
        write_image_meta(&claimed.directory, prepared)?;
        let selector_name = original_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("{original_prefix}{}", prepared.extension));
        let selector_sha = snapshot
            .map(|t| t.source_hash.as_str().to_owned())
            .or_else(|| {
                hash_source(&original_path)
                    .ok()
                    .map(|h| h.as_str().to_owned())
            });
        (selector_name, selector_sha)
    };
    let mut extra_created = Vec::new();
    if !screenshot
        && attachment.is_none()
        && prepared.time_source == PhotoTimeSource::Capture
        && let Some(loc) = &prepared.capture_location
    {
        let location_path =
            write_photo_sighting_location(&claimed.directory, prepared.timestamp.timestamp(), loc)?;
        extra_created.push(location_path);
    }
    let _ = solstone_core_format::stored_markdown::remove_display_receipt(&transcript_path);
    write_text(
        &transcript_path,
        &transcript,
        AtomicWriteOptions {
            mode: Some(PRIVATE_IMPORT_FILE_MODE),
        },
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: transcript_path.clone(),
        detail: error.to_string(),
    })?;
    let _ = transcript.save_display_receipt_private(&transcript_path);

    let observation = if !screenshot {
        let face_outcome = if attachment.is_none() && initial_face_pass {
            crate::photo_faces::apply_photo_face_pass(
                journal_root,
                &claimed.directory,
                &claimed.day,
                stream,
                &claimed.segment,
                &source_selector_and_hash.0,
                face_detector,
            )
            .unwrap_or_else(|error| {
                log_face_failure(&claimed.directory, &error);
                Default::default()
            })
        } else {
            crate::photo_faces::PhotoFacePassOutcome::default()
        };
        let existing_obs =
            match solstone_core_journal_io::durability::observe_json_durable::<PhotoObservation>(
                solstone_core_journal_io::durability::ArtifactId::SegmentPhotoObservation,
                &claimed
                    .directory
                    .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            ) {
                solstone_core_journal_io::durability::DurableObservation::Present(existing)
                    if existing.schema == PHOTO_OBSERVATION_SCHEMA =>
                {
                    Some(existing)
                }
                _ => None,
            };
        let mut obs = build_photo_observation(
            prepared,
            &claimed.day,
            stream,
            &claimed.segment,
            source_selector_and_hash.0,
            source_selector_and_hash.1,
            import_id,
            face_outcome.links,
            face_outcome.checked,
        );
        if let Some(existing) = existing_obs {
            let same_source = existing.source.artifact_selector == obs.source.artifact_selector
                && existing.source.source_sha256.is_some()
                && existing.source.source_sha256 == obs.source.source_sha256;
            if same_source {
                obs.retry_count = existing.retry_count;
                if !obs.faces_checked && existing.faces_checked {
                    obs.faces = existing.faces.clone();
                    obs.faces_checked = true;
                }
            }
            obs.observation_revision = if same_source && !observation_changed(&existing, &obs) {
                existing.observation_revision
            } else {
                existing.observation_revision.saturating_add(1)
            };
        }
        write_photo_observation(&claimed.directory, &obs).map_err(|error| {
            ImageImportError::JournalIo {
                path: claimed
                    .directory
                    .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
                detail: error.to_string(),
            }
        })?;
        Some(obs)
    } else {
        None
    };

    drop(commit);
    let now_ms = jiff::Timestamp::now().as_millisecond();
    for target_day in solstone_core_segment::visual_still::affected_days_for_segment(
        &claimed.day,
        &claimed.segment,
    ) {
        let _ = solstone_core_segment::visual_still::mark_day_media_pending(
            journal_root,
            &target_day,
            now_ms,
            true,
            "image_imported",
        );
    }
    let days_affected = vec![claimed.day.clone()];
    let mut files_created = vec![transcript_path.clone()];
    files_created.extend(extra_created);
    Ok(ImageImportResult {
        files_created,
        created_segment: CreatedSegment {
            day: claimed.day.clone(),
            segment: claimed.segment.clone(),
            stream: stream.to_owned(),
            hints: Default::default(),
        },
        days_affected,
        description: prepared.description.clone(),
        observation,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_photo_observation(
    prepared: &PreparedImage,
    day: &str,
    stream: &str,
    segment: &str,
    artifact_selector: String,
    source_sha256: Option<String>,
    import_id: Option<&str>,
    faces: Vec<solstone_core_segment::photo_observation::PhotoFaceLink>,
    faces_checked: bool,
) -> PhotoObservation {
    let clock = segment.split('_').next().unwrap_or("000000");
    let placed_at = if day.len() == 8 && clock.len() >= 6 {
        format!(
            "{}-{}-{}T{}:{}:{}",
            &day[0..4],
            &day[4..6],
            &day[6..8],
            &clock[0..2],
            &clock[2..4],
            &clock[4..6]
        )
    } else {
        prepared
            .timestamp
            .datetime()
            .strftime("%Y-%m-%dT%H:%M:%S")
            .to_string()
    };
    let precision = if prepared.time_source == PhotoTimeSource::UploadFallback {
        PhotoTimePrecision::Unknown
    } else {
        PhotoTimePrecision::Second
    };
    let reading = prepared.vision.reading();
    PhotoObservation {
        schema: PHOTO_OBSERVATION_SCHEMA,
        observation_revision: 1,
        source: PhotoObservationSource {
            day: day.to_owned(),
            stream: stream.to_owned(),
            segment: segment.to_owned(),
            artifact_selector,
            source_sha256,
            asset_id: prepared.asset_id.clone(),
            import_id: import_id.map(ToOwned::to_owned),
            original_filename: prepared.original_filename.clone(),
            retained_original_selector: None,
            retained_original_sha256: None,
        },
        width: Some(prepared.image.width()),
        height: Some(prepared.image.height()),
        format: Some(prepared.format_name.to_owned()),
        time: PhotoObservationTime {
            captured_at: prepared.captured_at.clone(),
            placed_at,
            utc_offset_seconds: prepared.utc_offset_seconds,
            tz: prepared.tz.clone(),
            precision,
            provenance: prepared.time_provenance,
            time_source: prepared.time_source.as_str().to_owned(),
        },
        state: prepared.vision.state(),
        state_reason: prepared.vision.reason().map(ToOwned::to_owned),
        retry_count: 0,
        owner_caption: prepared.caption.as_deref().map(AttributedText::owner),
        description: reading.map(|r| AttributedText::model(r.description.clone())),
        visible_text: reading
            .and_then(|r| r.visible_text.as_deref())
            .map(AttributedText::model),
        belonging_class: reading.and_then(|r| r.belonging_class),
        faces,
        faces_checked,
        updated_at: solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
    }
}

fn write_image_meta(directory: &Path, prepared: &PreparedImage) -> Result<(), ImageImportError> {
    let mut meta = serde_json::Map::new();
    meta.insert("schema".to_owned(), serde_json::json!(1));
    meta.insert(
        "time_source".to_owned(),
        serde_json::json!(prepared.time_source.as_str()),
    );
    if let Some(offset) = prepared.utc_offset_seconds {
        meta.insert("utc_offset_seconds".to_owned(), serde_json::json!(offset));
    }
    if let Some(tz) = prepared.tz.as_deref() {
        meta.insert("tz".to_owned(), serde_json::json!(tz));
    }
    if let Some(caption) = prepared.caption.as_deref() {
        meta.insert("caption".to_owned(), serde_json::json!(caption));
    }
    if let Some(filename) = prepared.original_filename.as_deref() {
        meta.insert("original_filename".to_owned(), serde_json::json!(filename));
    }
    if prepared.time_source == PhotoTimeSource::Capture
        && let Some(loc) = &prepared.capture_location
    {
        let mut loc_obj = serde_json::Map::new();
        loc_obj.insert("lat".to_owned(), serde_json::json!(loc.latitude));
        loc_obj.insert("lon".to_owned(), serde_json::json!(loc.longitude));
        if let Some(acc) = loc.accuracy_m {
            loc_obj.insert("h_acc_m".to_owned(), serde_json::json!(acc));
        }
        if let Some(make) = loc.camera_make.as_deref() {
            loc_obj.insert("camera_make".to_owned(), serde_json::json!(make));
        }
        if let Some(model) = loc.camera_model.as_deref() {
            loc_obj.insert("camera_model".to_owned(), serde_json::json!(model));
        }
        meta.insert(
            "capture_location".to_owned(),
            serde_json::Value::Object(loc_obj),
        );
    }
    let path = directory.join(IMAGE_META_FILENAME);
    let encoded = serde_json::to_vec(&serde_json::Value::Object(meta)).map_err(|error| {
        ImageImportError::JournalIo {
            path: path.clone(),
            detail: error.to_string(),
        }
    })?;
    atomic_replace(
        &path,
        &encoded,
        AtomicWriteOptions {
            mode: Some(PRIVATE_IMPORT_FILE_MODE),
        },
    )
    .map_err(|error| ImageImportError::JournalIo {
        path,
        detail: error.to_string(),
    })
}

/// Nominal horizontal GPS margin (metres) used when camera EXIF carries valid
/// GPS coordinates without an explicit `GPSHPositioningError` tag (`0x001f`).
const DEFAULT_PHOTO_GPS_ACCURACY_M: f64 = 25.0;

fn write_photo_sighting_location(
    directory: &Path,
    captured_utc: jiff::Timestamp,
    loc: &solstone_core_import::CaptureLocation,
) -> Result<PathBuf, ImageImportError> {
    let path = directory.join("location.jsonl");
    let header = serde_json::json!({
        "schema": "solstone.location.segment/1",
        "kind": "location",
        "source": "photo_exif",
        "platform": "photo",
        "accuracy": "full",
        "fix_count": 0,
        "gap": false,
    });
    let h_acc = loc.accuracy_m.unwrap_or(DEFAULT_PHOTO_GPS_ACCURACY_M);
    let mut sighting = serde_json::Map::new();
    sighting.insert(
        "schema".to_owned(),
        serde_json::json!("solstone.location.sighting/1"),
    );
    sighting.insert(
        "t".to_owned(),
        serde_json::json!(solstone_core_time::utc_rfc3339(captured_utc)),
    );
    sighting.insert("lat".to_owned(), serde_json::json!(loc.latitude));
    sighting.insert("lon".to_owned(), serde_json::json!(loc.longitude));
    sighting.insert("h_acc".to_owned(), serde_json::json!(h_acc));
    let camera = match (loc.camera_make.as_deref(), loc.camera_model.as_deref()) {
        (Some(make), Some(model)) if !model.starts_with(make) => Some(format!("{make} {model}")),
        (_, Some(model)) => Some(model.to_owned()),
        (Some(make), None) => Some(make.to_owned()),
        (None, None) => None,
    };
    if let Some(cam) = camera {
        sighting.insert("camera".to_owned(), serde_json::json!(cam));
    }
    let content = format!("{}\n{}\n", header, serde_json::Value::Object(sighting));
    atomic_replace(
        &path,
        content.as_bytes(),
        AtomicWriteOptions {
            mode: Some(PRIVATE_IMPORT_FILE_MODE),
        },
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: path.clone(),
        detail: error.to_string(),
    })?;
    Ok(path)
}

/// Maximum mean absolute RGB channel difference (0..255) permitted when
/// verifying that a full-resolution original matches a stored 512 px preview.
const PREVIEW_MATCH_MAX_MEAN_ABS_DIFF: f32 = 12.0;

/// Read-only candidate match allowing a direct image import to retain its
/// untouched original on an existing live `photos` observation without running
/// a second vision or face processing job.
#[derive(Debug, Clone)]
pub struct PreparedPhotoAttachment {
    pub path: PathBuf,
    pub extension: String,
    pub source_sha256: String,
    pub source_bytes: u64,
    pub target: solstone_core_segment::photo_receipt::PhotoSegmentCoordinate,
    pub requires_pixel_verify: bool,
    pub target_is_pending: bool,
    pub caption: Option<String>,
    pub original_filename: Option<String>,
}

fn format_extension(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Gif => ".gif",
        ImageFormat::Jpeg => ".jpg",
        ImageFormat::Png => ".png",
        ImageFormat::WebP => ".webp",
        _ => ".jpg",
    }
}

fn mean_abs_rgb_diff(a: &image::RgbImage, b: &image::RgbImage) -> f32 {
    if a.dimensions() != b.dimensions() {
        return f32::MAX;
    }
    let a_raw = a.as_raw();
    let b_raw = b.as_raw();
    if a_raw.is_empty() {
        return f32::MAX;
    }
    let sum: u64 = a_raw
        .iter()
        .zip(b_raw.iter())
        .map(|(&x, &y)| u64::from(x.abs_diff(y)))
        .sum();
    sum as f32 / a_raw.len() as f32
}

fn composite_rgba_on(rgba: &image::RgbaImage, bg: u8) -> image::RgbImage {
    let mut out = image::RgbImage::new(rgba.width(), rgba.height());
    for (x, y, px) in rgba.enumerate_pixels() {
        let alpha = u16::from(px[3]);
        let inv = 255u16 - alpha;
        let blend =
            |c: u8| -> u8 { ((u16::from(c) * alpha + u16::from(bg) * inv + 127) / 255) as u8 };
        out.put_pixel(x, y, image::Rgb([blend(px[0]), blend(px[1]), blend(px[2])]));
    }
    out
}

/// Deterministically verify that an imported original matches a stored reduced
/// preview (`original.jpg`) in aspect/dimensions and pixel content.
pub fn verify_original_matches_preview(
    original_img: &DynamicImage,
    orientation: Orientation,
    preview_path: &Path,
) -> Result<bool, ImageImportError> {
    let (preview_img, _, _, preview_orientation, _, _) = read_image(preview_path, false)?;
    let mut preview_upright = preview_img;
    preview_upright.apply_orientation(preview_orientation);
    let mut upright = original_img.clone();
    upright.apply_orientation(orientation);
    Ok(upright_matches_preview(&upright, &preview_upright))
}

/// Compare two already upright copies at the smaller copy's resolution.
pub fn previews_match(a: &DynamicImage, b: &DynamicImage) -> bool {
    if a.width().max(a.height()) >= b.width().max(b.height()) {
        upright_matches_preview(a, b)
    } else {
        upright_matches_preview(b, a)
    }
}

fn upright_matches_preview(upright: &DynamicImage, preview_upright: &DynamicImage) -> bool {
    let (pw, ph) = (preview_upright.width(), preview_upright.height());
    let (ow, oh) = (upright.width(), upright.height());
    if ow == 0 || oh == 0 || pw == 0 || ph == 0 {
        return false;
    }
    if ow.max(oh) <= 512 && (pw > ow || ph > oh) {
        return false;
    }
    let max_edge = pw.max(ph);
    let expected = upright.resize(max_edge, max_edge, image::imageops::FilterType::Triangle);
    if pw.abs_diff(expected.width()) > 2 || ph.abs_diff(expected.height()) > 2 {
        return false;
    }
    let resized = upright.resize_exact(pw, ph, image::imageops::FilterType::Triangle);
    let preview_rgb = preview_upright.to_rgb8();
    if mean_abs_rgb_diff(&resized.to_rgb8(), &preview_rgb) <= PREVIEW_MATCH_MAX_MEAN_ABS_DIFF {
        return true;
    }
    if upright.color().has_alpha() {
        let rgba = resized.to_rgba8();
        if mean_abs_rgb_diff(&composite_rgba_on(&rgba, 255), &preview_rgb)
            <= PREVIEW_MATCH_MAX_MEAN_ABS_DIFF
            || mean_abs_rgb_diff(&composite_rgba_on(&rgba, 0), &preview_rgb)
                <= PREVIEW_MATCH_MAX_MEAN_ABS_DIFF
        {
            return true;
        }
    }
    false
}

fn photo_receipt_segment_live_or_pending(
    journal_root: &Path,
    rec: &solstone_core_segment::photo_receipt::PhotoReceiptRecord,
    allow_pending: bool,
) -> bool {
    let Ok(dir) = contained_path(
        journal_root,
        &format!("chronicle/{}/{}/{}", rec.day, rec.stream, rec.segment),
    ) else {
        return false;
    };
    if !dir.is_dir() {
        return false;
    }
    if !matches!(
        solstone_core_segment::owner_deletion_state(&dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) {
        return false;
    }
    if rec.stream == solstone_core_segment::PHOTOS_SOURCE {
        if solstone_core_segment::photo_observation::library_photo_is_raw_pending(&dir) {
            // An installed fallback already owns its pixels. Only the
            // earlier locked attachment path may claim a pending copy.
            return allow_pending;
        }
        return !solstone_core_segment::photo_observation::library_photo_is_private(&dir)
            && solstone_core_segment::photo_observation::read_photo_observation(&dir).is_some();
    }
    solstone_core_segment::photo_observation::read_photo_observation(&dir).is_some()
        || solstone_core_segment::photo_observation::find_photo_original_name(&dir).is_some()
}

fn map_receipt_error(
    journal_root: &Path,
    error: solstone_core_segment::photo_receipt::PhotoReceiptError,
) -> ImageImportError {
    ImageImportError::JournalIo {
        path: journal_root.join("config/photos/received"),
        detail: error.to_string(),
    }
}

pub mod pending;

// The receipt identifies the candidate, but staging can be discarded only
// while both the processing copy and its original still match the manifest.
fn pending_pixels_match(
    dir: &Path,
    digest: &str,
    rec: &solstone_core_segment::photo_receipt::PhotoReceiptRecord,
) -> Result<bool, ImageImportError> {
    use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
    use solstone_core_segment::photo_observation::is_library_photo_original_filename;
    let path = dir.join(LIBRARY_PHOTO_INPUT);
    let bytes = fs::read(&path).map_err(|e| ImageImportError::JournalIo {
        path: path.clone(),
        detail: e.to_string(),
    })?;
    use solstone_core_segment::photo_receipt::{PhotoReceiptRecord, collection_ref_hash};
    let Ok(input) = serde_json::from_slice::<pending::Input<PhotoReceiptRecord>>(&bytes) else {
        return Ok(false);
    };
    let result = dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT);
    match fs::read(&result) {
        Ok(bytes)
            if !matches!(
                serde_json::from_slice(&bytes),
                Ok(pending::Disposition::Pending)
            ) =>
        {
            return Ok(false);
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(ImageImportError::JournalIo {
                path: result,
                detail: e.to_string(),
            });
        }
        _ => {}
    }
    let receipt = &input.receipt;
    if receipt.receipt_id.is_none()
        || receipt.receipt_id != rec.receipt_id
        || receipt.owner_suppressed
        || receipt.coordinate() != rec.coordinate()
    {
        return Ok(false);
    }
    if let Some(source) = &input.collection_source {
        if source.collection.validate().is_err()
            || source.collection_hash != collection_ref_hash(&source.collection)
            || !rec
                .source_refs
                .iter()
                .any(|r| r.alias_hash == source.primary_alias.alias_key_hash())
        {
            return Ok(false);
        }
    } else if rec.collection_hash.is_some() {
        return Ok(false);
    }
    let matches =
        |name: &str, expected: &str, size: Option<u64>| -> Result<bool, ImageImportError> {
            let path = dir.join(name);
            if !path.try_exists().map_err(|e| ImageImportError::JournalIo {
                path: path.clone(),
                detail: e.to_string(),
            })? {
                return Ok(false);
            }
            let actual = fs::metadata(&path).map_err(|e| ImageImportError::JournalIo {
                path: path.clone(),
                detail: e.to_string(),
            })?;
            if size != Some(actual.len()) {
                return Ok(false);
            }
            Ok(hash_source(&path)
                .map_err(|e| ImageImportError::JournalIo {
                    path,
                    detail: e.to_string(),
                })?
                .as_str()
                == expected)
        };
    if !matches(LIBRARY_PHOTO_RAW, &input.sha256, Some(input.bytes))? {
        return Ok(false);
    }
    if let Some(name) = input.retained_source_file.as_deref() {
        if !is_library_photo_original_filename(name)
            || input.retained_source_sha256.as_deref() != Some(digest)
        {
            return Ok(false);
        }
        return matches(name, digest, input.retained_source_bytes);
    }
    Ok(input.sha256 == digest)
}

/// Read-only lookup for an existing live or pending `photos` observation that
/// matches a direct image import so callers can skip a second vision call.
///
/// Fails closed with [`ImageImportError::JournalIo`] when the photo receipt
/// ledger is unavailable or corrupt.
pub fn find_matching_live_photo_for_direct_import(
    journal_root: &Path,
    path: &Path,
    options: &ImageImportOptions,
) -> Result<Option<PreparedPhotoAttachment>, ImageImportError> {
    use solstone_core_segment::photo_receipt::{
        JournalPhotoReceiptStore, OriginalDigest, OriginalDigestTrust, PhotoReceiptLookup,
        PhotoReceiptMatch, PhotoReceiptStore, ReceiptMatchKind,
    };

    let (image, format, _, orientation, _, triage) = read_image(path, true)?;
    if format_details(format).is_none() {
        return Err(ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: format!("unsupported image format {format:?}"),
        });
    }
    if triage
        .as_ref()
        .is_some_and(|t| t.verdict.kind == ContentKind::Screen)
    {
        return Ok(None);
    }
    let source_bytes = fs::metadata(path)
        .map_err(|error| ImageImportError::JournalIo {
            path: path.to_path_buf(),
            detail: error.to_string(),
        })?
        .len();
    let source_sha256 = match triage.as_ref() {
        Some(t) => t.source_hash.as_str().to_owned(),
        None => hash_source(path)
            .map_err(|error| ImageImportError::JournalIo {
                path: path.to_path_buf(),
                detail: error.to_string(),
            })?
            .as_str()
            .to_owned(),
    };
    if source_sha256.len() != 64 {
        return Ok(None);
    }

    let extension = path
        .extension()
        .map(|v| format!(".{}", v.to_string_lossy().to_ascii_lowercase()))
        .filter(|ext| matches!(ext.as_str(), ".jpg" | ".jpeg" | ".png" | ".webp" | ".gif"))
        .unwrap_or_else(|| format_extension(format).to_owned());
    let caption = options
        .caption
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let original_filename = options
        .original_filename
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| {
            path.file_name()
                .map(|v| v.to_string_lossy().into_owned())
                .filter(|s| !s.is_empty())
        });

    let store = JournalPhotoReceiptStore::new(journal_root);
    let lookup = PhotoReceiptLookup {
        aliases: Vec::new(),
        original_digest: Some(OriginalDigest {
            sha256: source_sha256.clone(),
            bytes: Some(source_bytes),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        }),
        preview_sha256: None,
    };
    let found = store
        .lookup_photo_receipt(&lookup, &|rec| {
            photo_receipt_segment_live_or_pending(journal_root, rec, true)
        })
        .map_err(|e| map_receipt_error(journal_root, e))?;

    match found {
        PhotoReceiptMatch::Live {
            match_kind: ReceiptMatchKind::JournalVerifiedOriginal,
            record,
        } if record.stream == solstone_core_segment::PHOTOS_SOURCE => {
            let Ok(seg_dir) = contained_path(
                journal_root,
                &format!(
                    "chronicle/{}/{}/{}",
                    record.day, record.stream, record.segment
                ),
            ) else {
                return Ok(None);
            };
            if !seg_dir.is_dir()
                || !matches!(
                    solstone_core_segment::owner_deletion_state(&seg_dir),
                    Ok(solstone_core_segment::OwnerDeletionState::Live)
                )
            {
                return Ok(None);
            }
            if solstone_core_segment::photo_observation::library_photo_is_raw_pending(&seg_dir) {
                return Ok(Some(PreparedPhotoAttachment {
                    path: path.to_path_buf(),
                    extension,
                    source_sha256,
                    source_bytes,
                    target: record.coordinate(),
                    requires_pixel_verify: false,
                    target_is_pending: true,
                    caption,
                    original_filename,
                }));
            }
            if !solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir)
                && solstone_core_segment::photo_observation::read_photo_observation(&seg_dir)
                    .is_some()
            {
                return Ok(Some(PreparedPhotoAttachment {
                    path: path.to_path_buf(),
                    extension,
                    source_sha256,
                    source_bytes,
                    target: record.coordinate(),
                    requires_pixel_verify: false,
                    target_is_pending: false,
                    caption,
                    original_filename,
                }));
            }
            Ok(None)
        }
        PhotoReceiptMatch::AdvisoryOriginalOverlap { record }
            if record.stream == solstone_core_segment::PHOTOS_SOURCE
                && !record.owner_suppressed =>
        {
            let Ok(seg_dir) = contained_path(
                journal_root,
                &format!(
                    "chronicle/{}/{}/{}",
                    record.day, record.stream, record.segment
                ),
            ) else {
                return Ok(None);
            };
            if !seg_dir.is_dir()
                || !matches!(
                    solstone_core_segment::owner_deletion_state(&seg_dir),
                    Ok(solstone_core_segment::OwnerDeletionState::Live)
                )
                || solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir)
            {
                return Ok(None);
            }
            let Some(obs) =
                solstone_core_segment::photo_observation::read_photo_observation(&seg_dir)
            else {
                return Ok(None);
            };
            if !solstone_core_segment::photo_observation::is_safe_photo_selector(
                &obs.source.artifact_selector,
            ) {
                return Ok(None);
            }
            let preview_path = seg_dir.join(&obs.source.artifact_selector);
            if !preview_path.is_file() {
                return Ok(None);
            }
            if verify_original_matches_preview(&image, orientation, &preview_path)? {
                return Ok(Some(PreparedPhotoAttachment {
                    path: path.to_path_buf(),
                    extension,
                    source_sha256,
                    source_bytes,
                    target: record.coordinate(),
                    requires_pixel_verify: true,
                    target_is_pending: false,
                    caption,
                    original_filename,
                }));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

fn description_from_observation(obs: &PhotoObservation) -> DescriptionOutcome {
    if let Some(desc) = obs
        .description
        .as_ref()
        .map(|d| d.text.trim())
        .filter(|s| !s.is_empty())
    {
        DescriptionOutcome::Generated(desc.to_owned())
    } else {
        DescriptionOutcome::Unavailable {
            reason: obs
                .state_reason
                .clone()
                .unwrap_or_else(|| format!("{:?}", obs.state)),
        }
    }
}

/// Attach a direct image import's untouched original file and `ImportRecord`
/// linkage onto an existing live or pending `photos` segment under
/// `SegmentMutation`, preserving `original.jpg` and existing references without
/// running a second vision or face job.
///
/// Returns `Ok(None)` if the matched segment vanished or ceased to match so the
/// caller can fall back cleanly (after releasing any import lock before model
/// inference).
pub fn attach_direct_import_to_existing_photo<'p>(
    attachment: &PreparedPhotoAttachment,
    journal_root: &Path,
    import_id: &str,
    mut progress: Option<&mut (dyn FnMut(&ProgressUpdate) + 'p)>,
) -> Result<Option<ImageImportResult>, ImageImportError> {
    use solstone_core_segment::photo_receipt::{
        JournalPhotoReceiptStore, OriginalDigest, OriginalDigestTrust, PhotoSourceRef,
        ReceiptAliasKey,
    };

    if !solstone_core_import::work_continues() {
        return Err(ImageImportError::Stopped);
    }
    let provenance = solstone_core_import::read_provenance(journal_root, import_id)
        .ok()
        .flatten();
    let effective_caption = attachment.caption.clone().or_else(|| {
        provenance
            .as_ref()
            .and_then(|m| m.get("caption"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
    });
    let effective_filename = attachment.original_filename.clone().or_else(|| {
        provenance
            .as_ref()
            .and_then(|m| m.get("original_filename"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
    });

    let live_hash = hash_source(&attachment.path).map_err(|error| ImageImportError::Install {
        path: attachment.path.clone(),
        detail: error.to_string(),
    })?;
    if live_hash.as_str() != attachment.source_sha256 {
        return Ok(None);
    }

    let resolved = SegmentDir::resolve(
        journal_root,
        &attachment.target.day,
        &attachment.target.segment,
        &attachment.target.stream,
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: journal_root.to_path_buf(),
        detail: error.to_string(),
    })?;
    let seg_dir = resolved.path().to_path_buf();
    if !seg_dir.is_dir()
        || !matches!(
            solstone_core_segment::owner_deletion_state(&seg_dir),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        )
    {
        return Ok(None);
    }

    let seg_guard = match solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &seg_dir,
        solstone_core_journal_io::LockOptions::default(),
    ) {
        Ok(guard) => guard,
        Err(error) => {
            if !seg_dir.is_dir()
                || !matches!(
                    solstone_core_segment::owner_deletion_state(&seg_dir),
                    Ok(solstone_core_segment::OwnerDeletionState::Live)
                )
            {
                return Ok(None);
            }
            return Err(ImageImportError::JournalIo {
                path: seg_dir.clone(),
                detail: error.to_string(),
            });
        }
    };
    if !matches!(
        solstone_core_segment::owner_deletion_state(&seg_dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) {
        return Ok(None);
    }

    let member_path = effective_filename
        .clone()
        .unwrap_or_else(|| format!("original{}", attachment.extension));
    let import_ref = PhotoSourceRef {
        alias: ReceiptAliasKey::ImportRecord {
            import_id: import_id.to_owned(),
            member_path,
        },
        collection: None,
        coordinate: attachment.target.clone(),
        facet: None,
        folder_event: None,
    };
    let original_digest = OriginalDigest {
        sha256: attachment.source_sha256.clone(),
        bytes: Some(attachment.source_bytes),
        trust: OriginalDigestTrust::JournalVerifiedOriginal,
    };
    let now_iso = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());
    let store = JournalPhotoReceiptStore::new(journal_root);

    // Case A: Matched `photos` segment is still pending Sense (already holds verified original).
    if solstone_core_segment::photo_observation::library_photo_is_raw_pending(&seg_dir) {
        let receipts = store
            .lookup_segment_receipts(&attachment.target)
            .map_err(|e| map_receipt_error(journal_root, e))?;
        let Some(rec) = receipts.iter().find(|r| {
            !r.owner_suppressed
                && r.verified_original_sha256() == Some(attachment.source_sha256.as_str())
        }) else {
            return Ok(None);
        };
        if !pending_pixels_match(&seg_dir, &attachment.source_sha256, rec)? {
            return Ok(None);
        }
        let upgraded = store
            .upgrade_receipt_with_verified_original(
                &attachment.target,
                &original_digest,
                &import_ref,
                &now_iso,
            )
            .map_err(|e| map_receipt_error(journal_root, e))?;
        if upgraded.is_none() {
            return Ok(None);
        }
        if let Some(cap) = effective_caption.as_deref() {
            let input_path = seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_INPUT);
            if let Ok(raw) = fs::read(&input_path)
                && let Ok(mut val) = serde_json::from_slice::<serde_json::Value>(&raw)
                && let Some(obj) = val.as_object_mut()
            {
                let has_meta_caption = obj
                    .get("metadata")
                    .and_then(|m| m.get("caption"))
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty());
                let has_override_caption = obj
                    .get("overrides")
                    .and_then(|o| o.get("caption"))
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|s| !s.trim().is_empty());
                if !has_meta_caption && !has_override_caption {
                    let overrides = obj
                        .entry("overrides")
                        .or_insert_with(|| serde_json::Value::Object(Default::default()));
                    if !overrides.is_object() {
                        *overrides = serde_json::Value::Object(Default::default());
                    }
                    if let Some(ov_obj) = overrides.as_object_mut() {
                        ov_obj.insert(
                            "caption".to_owned(),
                            serde_json::Value::String(cap.to_owned()),
                        );
                    }
                    if let Ok(bytes) = serde_json::to_vec(&val) {
                        atomic_replace(
                            &input_path,
                            &bytes,
                            AtomicWriteOptions {
                                mode: Some(PRIVATE_IMPORT_FILE_MODE),
                            },
                        )
                        .map_err(|error| ImageImportError::JournalIo {
                            path: input_path.clone(),
                            detail: error.to_string(),
                        })?;
                    }
                }
            }
        }
        drop(seg_guard);
        let days_affected = vec![attachment.target.day.clone()];
        let files_created = Vec::new();
        let source_hash = SourceHash::new(attachment.source_sha256.clone());
        write_import_manifest(
            &attachment.path,
            journal_root,
            import_id,
            &days_affected,
            &files_created,
            Some(&source_hash),
        )?;
        if let Some(callback) = progress.as_mut() {
            callback(&ProgressUpdate {
                current: 1,
                total: 1,
                earliest_date: attachment.target.day.clone(),
                latest_date: attachment.target.day.clone(),
                entities_found: 0,
            });
        }
        return Ok(Some(ImageImportResult {
            files_created,
            created_segment: CreatedSegment {
                day: attachment.target.day.clone(),
                segment: attachment.target.segment.clone(),
                stream: attachment.target.stream.clone(),
                hints: Default::default(),
            },
            days_affected,
            description: DescriptionOutcome::Unavailable {
                reason: "pending".to_owned(),
            },
            observation: None,
        }));
    }

    // Case B: Matched live settled `photos` observation.
    if solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir) {
        return Ok(None);
    }
    let Some(mut obs) = solstone_core_segment::photo_observation::read_photo_observation(&seg_dir)
    else {
        return Ok(None);
    };
    if !solstone_core_segment::photo_observation::is_safe_photo_selector(
        &obs.source.artifact_selector,
    ) {
        return Ok(None);
    }
    let primary_path = seg_dir.join(&obs.source.artifact_selector);
    if !primary_path.is_file() {
        return Ok(None);
    }
    if attachment.requires_pixel_verify {
        let (orig_img, _, _, orientation, _, _) = read_image(&attachment.path, false)?;
        if !verify_original_matches_preview(&orig_img, orientation, &primary_path)? {
            return Ok(None);
        }
    }

    // Pre-check receipt eligibility under SegmentMutation before mutating any
    // segment files so suppressed/edited/missing/corrupt ledgers fail cleanly
    // without leaving orphaned retained_original.* or image_meta.json edits.
    let seg_receipts = store
        .lookup_segment_receipts(&attachment.target)
        .map_err(|e| map_receipt_error(journal_root, e))?;
    let receipt_allows_upgrade = !seg_receipts.is_empty()
        && !seg_receipts.iter().any(|r| r.owner_suppressed)
        && !seg_receipts.iter().any(|r| {
            matches!(
                r.rendition.as_ref().map(|rend| rend.rendition_kind),
                Some(
                    solstone_core_segment::photo_receipt::RenditionKind::Edited
                        | solstone_core_segment::photo_receipt::RenditionKind::ProviderTransformed
                )
            )
        });
    if !receipt_allows_upgrade {
        return Ok(None);
    }

    let mut files_created = Vec::new();
    let mut obs_changed = false;
    let mut transcript_updated = false;
    let mut newly_retained_name: Option<String> = None;

    let primary_matches_original = obs.source.source_sha256.as_deref()
        == Some(attachment.source_sha256.as_str())
        && hash_source(&primary_path)
            .ok()
            .is_some_and(|h| h.as_str() == attachment.source_sha256);

    if !primary_matches_original {
        let existing_retained_matches = obs
            .source
            .retained_original_selector
            .as_deref()
            .filter(|sel| {
                solstone_core_segment::photo_observation::is_safe_photo_selector(sel)
                    && solstone_core_segment::photo_observation::is_retained_original_filename(sel)
            })
            .is_some_and(|sel| {
                let p = seg_dir.join(sel);
                p.is_file()
                    && hash_source(&p)
                        .ok()
                        .is_some_and(|h| h.as_str() == attachment.source_sha256)
            });
        if !existing_retained_matches {
            let retained_name = format!("retained_original{}", attachment.extension);
            let retained_path = seg_dir.join(&retained_name);
            let raw_bytes =
                fs::read(&attachment.path).map_err(|error| ImageImportError::Install {
                    path: attachment.path.clone(),
                    detail: error.to_string(),
                })?;
            atomic_replace(
                &retained_path,
                &raw_bytes,
                AtomicWriteOptions {
                    mode: Some(PRIVATE_IMPORT_FILE_MODE),
                },
            )
            .map_err(|error| ImageImportError::JournalIo {
                path: retained_path.clone(),
                detail: error.to_string(),
            })?;
            obs.source.retained_original_selector = Some(retained_name.clone());
            obs.source.retained_original_sha256 = Some(attachment.source_sha256.clone());
            obs_changed = true;
            newly_retained_name = Some(retained_name);
            files_created.push(retained_path);
        }
    }

    if obs.owner_caption.is_none()
        && let Some(cap) = effective_caption.as_deref()
    {
        obs.owner_caption = Some(AttributedText::owner(cap));
        obs_changed = true;
        let transcript_path = seg_dir.join(TRANSCRIPT_FILENAME);
        let existing_title = fs::read_to_string(&transcript_path).ok().and_then(|raw| {
            raw.lines()
                .next()
                .and_then(|line| line.strip_prefix("# "))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
        });
        let title = existing_title.as_deref().unwrap_or_else(|| {
            obs.source
                .original_filename
                .as_deref()
                .and_then(|name| Path::new(name).file_stem().and_then(|s| s.to_str()))
                .unwrap_or("photo")
        });
        let transcript_date = if attachment.target.day.len() == 8 {
            format!(
                "{}-{}-{}",
                &attachment.target.day[0..4],
                &attachment.target.day[4..6],
                &attachment.target.day[6..8]
            )
        } else {
            attachment.target.day.clone()
        };
        let desc_outcome = description_from_observation(&obs);
        let transcript = render_image_document(
            title,
            obs.format.as_deref().unwrap_or("JPEG"),
            obs.width.unwrap_or(0),
            obs.height.unwrap_or(0),
            &transcript_date,
            Some(cap),
            &desc_outcome,
            obs.visible_text.as_ref().map(|v| v.text.as_str()),
        );
        let _ = solstone_core_format::stored_markdown::remove_display_receipt(&transcript_path);
        write_text(
            &transcript_path,
            &transcript,
            AtomicWriteOptions {
                mode: Some(PRIVATE_IMPORT_FILE_MODE),
            },
        )
        .map_err(|error| ImageImportError::JournalIo {
            path: transcript_path.clone(),
            detail: error.to_string(),
        })?;
        let _ = transcript.save_display_receipt_private(&transcript_path);
        transcript_updated = true;
        files_created.push(transcript_path);
    }

    if obs_changed {
        obs.observation_revision = obs.observation_revision.saturating_add(1);
        obs.updated_at = now_iso.clone();
        write_photo_observation(&seg_dir, &obs).map_err(|error| ImageImportError::JournalIo {
            path: seg_dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
            detail: error.to_string(),
        })?;
    }

    // Update image_meta.json additively with import_ids and retained_original info.
    let meta_path = seg_dir.join(IMAGE_META_FILENAME);
    let mut meta_map = fs::read(&meta_path)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    if let Some(ref ret_name) = newly_retained_name {
        meta_map.insert(
            "retained_original".to_owned(),
            serde_json::Value::String(ret_name.clone()),
        );
        meta_map.insert(
            "retained_original_sha256".to_owned(),
            serde_json::Value::String(attachment.source_sha256.clone()),
        );
    }
    let mut import_ids: Vec<String> = meta_map
        .get("import_ids")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(serde_json::Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if !import_ids.iter().any(|id| id == import_id) {
        import_ids.push(import_id.to_owned());
    }
    meta_map.insert(
        "import_ids".to_owned(),
        serde_json::Value::Array(
            import_ids
                .into_iter()
                .map(serde_json::Value::String)
                .collect(),
        ),
    );
    let mut meta_bytes = serde_json::to_vec(&serde_json::Value::Object(meta_map)).map_err(|e| {
        ImageImportError::JournalIo {
            path: meta_path.clone(),
            detail: e.to_string(),
        }
    })?;
    meta_bytes.push(b'\n');
    atomic_replace(
        &meta_path,
        &meta_bytes,
        AtomicWriteOptions {
            mode: Some(PRIVATE_IMPORT_FILE_MODE),
        },
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: meta_path,
        detail: error.to_string(),
    })?;

    let upgraded = store
        .upgrade_receipt_with_verified_original(
            &attachment.target,
            &original_digest,
            &import_ref,
            &now_iso,
        )
        .map_err(|e| map_receipt_error(journal_root, e))?;
    if upgraded.is_none() {
        return Ok(None);
    }

    drop(seg_guard);

    if transcript_updated {
        solstone_core_journal_io::bump_stream_marker(journal_root, &attachment.target.day)
            .map_err(|error| ImageImportError::StreamMarker {
                day: attachment.target.day.clone(),
                detail: error.to_string(),
            })?;
    }

    let days_affected = vec![attachment.target.day.clone()];
    let source_hash = SourceHash::new(attachment.source_sha256.clone());
    write_import_manifest(
        &attachment.path,
        journal_root,
        import_id,
        &days_affected,
        &files_created,
        Some(&source_hash),
    )?;
    if let Some(callback) = progress.as_mut() {
        callback(&ProgressUpdate {
            current: 1,
            total: 1,
            earliest_date: attachment.target.day.clone(),
            latest_date: attachment.target.day.clone(),
            entities_found: 0,
        });
    }
    let description = description_from_observation(&obs);
    Ok(Some(ImageImportResult {
        files_created,
        created_segment: CreatedSegment {
            day: attachment.target.day.clone(),
            segment: attachment.target.segment.clone(),
            stream: attachment.target.stream.clone(),
            hints: Default::default(),
        },
        days_affected,
        description,
        observation: Some(obs),
    }))
}

fn record_direct_import_photo_receipt(
    journal_root: &Path,
    import_id: &str,
    prepared: &PreparedImage,
    result: &ImageImportResult,
) -> Result<(), ImageImportError> {
    use solstone_core_segment::photo_receipt::{
        DigestEvidence, IdentityResolutionState, JournalPhotoReceiptStore, OriginalDigest,
        OriginalDigestTrust, PhotoReceiptOutcome, PhotoReceiptRequest, PhotoReceiptStore,
        PhotoSegmentCoordinate, PhotoSourceRef, ReceiptAliasKey, RenditionIdentity, RenditionKind,
    };

    if result.observation.is_none() {
        return Ok(());
    }
    let source_bytes = fs::metadata(&prepared.path)
        .map_err(|error| ImageImportError::JournalIo {
            path: prepared.path.clone(),
            detail: error.to_string(),
        })?
        .len();
    let source_sha256 = match prepared
        .triage
        .as_ref()
        .map(|t| t.source_hash.as_str().to_owned())
        .or_else(|| {
            result
                .observation
                .as_ref()
                .and_then(|o| o.source.source_sha256.clone())
        }) {
        Some(hash) => hash,
        None => hash_source(&prepared.path)
            .map_err(|error| ImageImportError::JournalIo {
                path: prepared.path.clone(),
                detail: error.to_string(),
            })?
            .as_str()
            .to_owned(),
    };
    if source_sha256.len() != 64 {
        return Ok(());
    }
    let member_path = prepared
        .original_filename
        .clone()
        .or_else(|| {
            prepared
                .path
                .file_name()
                .map(|v| v.to_string_lossy().into_owned())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| format!("original{}", prepared.extension));
    let coord = PhotoSegmentCoordinate {
        day: result.created_segment.day.clone(),
        stream: result.created_segment.stream.clone(),
        segment: result.created_segment.segment.clone(),
    };
    let req = PhotoReceiptRequest {
        source_ref: PhotoSourceRef {
            alias: ReceiptAliasKey::ImportRecord {
                import_id: import_id.to_owned(),
                member_path,
            },
            collection: None,
            coordinate: coord,
            facet: None,
            folder_event: None,
        },
        additional_aliases: Vec::new(),
        received_at: solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
        receipt_id: None,
        rendition: RenditionIdentity {
            rendition_kind: RenditionKind::Original,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        },
        digests: DigestEvidence {
            original: Some(OriginalDigest {
                sha256: source_sha256,
                bytes: Some(source_bytes),
                trust: OriginalDigestTrust::JournalVerifiedOriginal,
            }),
            rendition: None,
            preview: None,
            resolution_state: IdentityResolutionState::ResolvedByOriginal,
        },
    };
    let store = JournalPhotoReceiptStore::new(journal_root);
    match store
        .record_photo_receipt(&req, &|rec| {
            photo_receipt_segment_live_or_pending(journal_root, rec, false)
        })
        .map_err(|e| map_receipt_error(journal_root, e))?
    {
        PhotoReceiptOutcome::Recorded(_) | PhotoReceiptOutcome::LinkedExisting { .. } => Ok(()),
        PhotoReceiptOutcome::SuppressedByOwner { .. } => {
            store
                .explicit_reimport_record(&req)
                .map_err(|e| map_receipt_error(journal_root, e))?;
            Ok(())
        }
        PhotoReceiptOutcome::AlreadySettledLeftOut(_) => Ok(()),
    }
}

/// Install original, transcript, and manifest for a prepared image.
pub fn install_and_publish_image(
    prepared: &PreparedImage,
    journal_root: &Path,
    import_id: &str,
    publication: &dyn PublicationOperations,
    mut progress: Option<&mut dyn FnMut(&ProgressUpdate)>,
) -> Result<ImageImportResult, ImageImportError> {
    if !solstone_core_import::work_continues() {
        return Err(ImageImportError::Stopped);
    }
    let provenance = solstone_core_import::read_provenance(journal_root, import_id)
        .ok()
        .flatten();
    let effective_start = provenance
        .as_ref()
        .and_then(|m| solstone_core_import::stored_source_timestamp(m, import_id).ok())
        .and_then(|ts| DateTime::strptime("%Y%m%d_%H%M%S", ts.as_str()).ok())
        .unwrap_or_else(|| prepared.timestamp.datetime());
    let mut effective_prepared = prepared.clone();
    if let Some(meta) = provenance.as_ref() {
        if meta
            .get("owner_timestamp")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|v| !v.trim().is_empty())
        {
            effective_prepared.time_source = PhotoTimeSource::Owner;
            effective_prepared.time_provenance = PhotoTimeProvenance::Owner;
            effective_prepared.utc_offset_seconds = None;
            effective_prepared.tz = None;
            effective_prepared.captured_at =
                Some(effective_start.strftime("%Y-%m-%dT%H:%M:%S").to_string());
            effective_prepared.capture_location = None;
        }
        if effective_prepared.caption.is_none() {
            effective_prepared.caption = meta
                .get("caption")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
        }
        if effective_prepared.original_filename.is_none() {
            effective_prepared.original_filename = meta
                .get("original_filename")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
        }
    }
    // Fail-closed check for a concurrent `photos` segment that landed while
    // this image was being prepared, avoiding a duplicate `import.image` copy.
    let is_screenshot = effective_prepared
        .triage
        .as_ref()
        .is_some_and(|t| t.verdict.kind == ContentKind::Screen);
    if !is_screenshot {
        let opts = ImageImportOptions {
            caption: effective_prepared.caption.clone(),
            original_filename: effective_prepared.original_filename.clone(),
            ..Default::default()
        };
        if let Some(attachment) =
            find_matching_live_photo_for_direct_import(journal_root, &prepared.path, &opts)?
            && let Some(attached) = attach_direct_import_to_existing_photo(
                &attachment,
                journal_root,
                import_id,
                progress.as_deref_mut(),
            )?
        {
            return Ok(attached);
        }
    }
    let result = install_photo_in_stream_with_faces(
        &effective_prepared,
        journal_root,
        IMPORT_STREAM,
        effective_start,
        publication,
        None,
        Some(import_id),
        &crate::photo_faces::SystemPhotoFaceDetector,
    )?;
    if !is_screenshot {
        record_direct_import_photo_receipt(journal_root, import_id, &effective_prepared, &result)?;
    }
    write_import_manifest(
        &prepared.path,
        journal_root,
        import_id,
        &result.days_affected,
        &result.files_created,
        prepared.triage.as_ref().map(|data| &data.source_hash),
    )?;
    if let Some(callback) = progress.as_mut() {
        let day = result.days_affected.first().cloned().unwrap_or_default();
        callback(&ProgressUpdate {
            current: 1,
            total: 1,
            earliest_date: day.clone(),
            latest_date: day,
            entities_found: 0,
        });
    }
    Ok(result)
}

/// Install, describe, and record one image import segment.
pub fn import_image(
    path: &Path,
    journal_root: &Path,
    import_id: &str,
    mut progress: Option<&mut dyn FnMut(&ProgressUpdate)>,
    publication: &dyn PublicationOperations,
    wire: &dyn WireClient,
) -> Result<ImageImportResult, ImageImportError> {
    if let Some(attachment) = find_matching_live_photo_for_direct_import(
        journal_root,
        path,
        &ImageImportOptions::default(),
    )? && let Some(attached) = attach_direct_import_to_existing_photo(
        &attachment,
        journal_root,
        import_id,
        progress.as_deref_mut(),
    )? {
        return Ok(attached);
    }
    let zone = solstone_core_journal_config::owner_zone(journal_root);
    let prepared = prepare_manual_image(path, wire, &zone, None, None)?;
    install_and_publish_image(&prepared, journal_root, import_id, publication, progress)
}

type DecodedImage = (
    DynamicImage,
    ImageFormat,
    SystemTime,
    Orientation,
    Option<Vec<u8>>,
    Option<Box<ImageTriage>>,
);

fn read_image(path: &Path, manual: bool) -> Result<DecodedImage, ImageImportError> {
    let metadata = fs::metadata(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ImageImportError::MissingSource {
            path: path.to_path_buf(),
        },
        _ => ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: error.to_string(),
        },
    })?;
    if !metadata.is_file() {
        return Err(ImageImportError::SourceNotFile {
            path: path.to_path_buf(),
        });
    }
    let modified = metadata
        .modified()
        .map_err(|error| ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: error.to_string(),
        })?;
    let bytes = fs::read(path).map_err(|error| ImageImportError::UndecodableSource {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })?;
    let format =
        image::guess_format(&bytes).map_err(|error| ImageImportError::UndecodableSource {
            path: path.to_path_buf(),
            detail: error.to_string(),
        })?;
    let undecodable = |error: image::ImageError| ImageImportError::UndecodableSource {
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    let mut decoder = ImageReader::with_format(Cursor::new(bytes.as_slice()), format)
        .into_decoder()
        .map_err(undecodable)?;
    let exif = decoder.exif_metadata().ok().flatten();
    // An unreadable orientation tag leaves the pixels as stored rather than failing the import.
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let image = DynamicImage::from_decoder(decoder).map_err(undecodable)?;
    let triage = manual.then(|| {
        Box::new(ImageTriage {
            verdict: triage::classify(
                &bytes,
                &path.file_name().unwrap_or_default().to_string_lossy(),
                path.parent().unwrap_or(Path::new("")),
                None,
                None,
            ),
            source_hash: SourceHash::new(format!("{:x}", Sha256::digest(&bytes))),
        })
    });
    Ok((image, format, modified, orientation, exif, triage))
}

/// The copy of an imported image that goes to the vision model: upright pixels
/// capped at 1920 px on the longest side (never upscaling smaller copies such
/// as 512 px library photos), with zero source metadata containers (EXIF, GPS,
/// IPTC, XMP, ICC, comments, or trailing bytes).
///
/// When the source is already an upright RGB/grayscale JPEG within the 1920 px
/// cap, its compressed DCT scan passes through without a second lossy JPEG
/// generation while stripping every `APP*` and `COM` segment; any rotated,
/// oversized, non-JPEG, or non-standard JPEG falls back to fresh JPEG encoding.
fn vision_jpeg(
    source_path: &Path,
    format: ImageFormat,
    image: &DynamicImage,
    orientation: Orientation,
) -> Result<Vec<u8>, image::ImageError> {
    if format == ImageFormat::Jpeg
        && orientation == Orientation::NoTransforms
        && image.width().max(image.height()) <= VISION_MAX_LONG_EDGE
        && matches!(image.color(), image::ColorType::Rgb8 | image::ColorType::L8)
        && let Ok(raw) = fs::read(source_path)
        && let Some(stripped) = strip_jpeg_metadata_segments(&raw)
    {
        return Ok(stripped);
    }
    let mut upright = image.clone();
    upright.apply_orientation(orientation);
    if upright.width().max(upright.height()) > VISION_MAX_LONG_EDGE {
        upright = upright.resize(
            VISION_MAX_LONG_EDGE,
            VISION_MAX_LONG_EDGE,
            image::imageops::FilterType::Triangle,
        );
    }
    let rgb = upright.to_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, VISION_JPEG_QUALITY)
        .encode_image(&rgb)?;
    Ok(jpeg)
}

/// Strip every `APP0..APP15` and `COM` marker (EXIF, GPS, XMP, IPTC, ICC,
/// comments, thumbnails) and any trailing bytes after `EOI` from a standard
/// baseline/progressive JPEG without re-encoding DCT blocks. Returns `None`
/// on `APP14` (Adobe color transform) or any unrecognized/malformed framing
/// so the caller cleanly falls back to fresh pixel re-encoding.
fn strip_jpeg_metadata_segments(bytes: &[u8]) -> Option<Vec<u8>> {
    scan_jpeg_segments(bytes, false)
}

/// Validate a reduced photo upload without retaining capture metadata embedded
/// in the JPEG. Ancillary owner fields belong to the revocable scan revision.
pub fn reduced_library_jpeg_is_raster_only(bytes: &[u8]) -> bool {
    scan_jpeg_segments(bytes, true).is_some()
}

// UIGraphicsImageRenderer emits an empty IPTC-NAA resource (0x0404) and the
// MD5 of its zero bytes (0x0425). No other Photoshop resources are accepted.
const EMPTY_PHOTOSHOP_IPTC: &[u8] = b"Photoshop 3.0\0\
    8BIM\x04\x04\0\0\0\0\0\0\
    8BIM\x04\x25\0\0\0\0\0\x10\
    \xd4\x1d\x8c\xd9\x8f\0\xb2\x04\xe9\x80\x09\x98\xec\xf8\x42\x7e";

fn scan_jpeg_segments(bytes: &[u8], library_copy: bool) -> Option<Vec<u8>> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&[0xFF, 0xD8]);
    let mut i = 2usize;
    let mut saw_sos = false;
    while i < bytes.len() {
        if bytes[i] != 0xFF {
            return None;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        let marker = bytes[i];
        i += 1;
        match marker {
            // EOI terminates the JPEG cleanly; drop any trailing bytes.
            0xD9 => {
                if !saw_sos || (library_copy && i != bytes.len()) {
                    return None;
                }
                out.extend_from_slice(&[0xFF, 0xD9]);
                return Some(out);
            }
            // APP14 can declare non-standard Adobe color transforms (e.g., CMYK/YCCK).
            0xEE if !library_copy => return None,
            // Drop all APP0..APP15 metadata/ICC/EXIF/XMP/IPTC and COM comment segments.
            0xE0..=0xEF | 0xFE => {
                if i + 2 > bytes.len() {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
                if seg_len < 2 || i + seg_len > bytes.len() {
                    return None;
                }
                if library_copy {
                    let payload = &bytes[i + 2..i + seg_len];
                    let raster = match marker {
                        0xe0 => {
                            payload.len() == 14
                                && payload.starts_with(b"JFIF\0")
                                && payload[12..] == [0, 0]
                        }
                        0xe1 => solstone_core_import::reduced_photo_exif_is_raster_only(payload),
                        0xe2 => payload.starts_with(b"ICC_PROFILE\0"),
                        0xed => payload == EMPTY_PHOTOSHOP_IPTC,
                        0xee => payload.len() == 12 && payload.starts_with(b"Adobe"),
                        _ => false,
                    };
                    if !raster {
                        return None;
                    }
                }
                i += seg_len;
            }
            // Keep essential frame/table/restart-interval segments verbatim.
            0xC0..=0xC3 | 0xC4 | 0xDB | 0xDD => {
                if i + 2 > bytes.len() {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
                if seg_len < 2 || i + seg_len > bytes.len() {
                    return None;
                }
                out.push(0xFF);
                out.push(marker);
                out.extend_from_slice(&bytes[i..i + seg_len]);
                i += seg_len;
            }
            // Start of Scan: copy header + entropy-coded scan until the next marker.
            0xDA => {
                if i + 2 > bytes.len() {
                    return None;
                }
                let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
                if seg_len < 2 || i + seg_len > bytes.len() {
                    return None;
                }
                saw_sos = true;
                out.push(0xFF);
                out.push(marker);
                out.extend_from_slice(&bytes[i..i + seg_len]);
                i += seg_len;
                let scan_start = i;
                while i < bytes.len() {
                    if bytes[i] == 0xFF {
                        if i + 1 >= bytes.len() {
                            return None;
                        }
                        let next = bytes[i + 1];
                        if next == 0x00 || (0xD0..=0xD7).contains(&next) {
                            i += 2;
                            continue;
                        }
                        if next == 0xFF {
                            i += 1;
                            continue;
                        }
                        break;
                    }
                    i += 1;
                }
                out.extend_from_slice(&bytes[scan_start..i]);
            }
            _ => return None,
        }
    }
    None
}

fn degenerate_preview() -> ImportPreview {
    ImportPreview {
        date_range: (String::new(), String::new()),
        item_count: 0,
        entity_count: 0,
        summary: solstone_core_cli_copy::text("journal.cli.importer.summary.image.none"),
    }
}

fn format_details(format: ImageFormat) -> Option<(&'static str, &'static str)> {
    match format {
        ImageFormat::Gif => Some(("GIF", "image/gif")),
        ImageFormat::Jpeg => Some(("JPEG", "image/jpeg")),
        ImageFormat::Png => Some(("PNG", "image/png")),
        ImageFormat::WebP => Some(("WEBP", "image/webp")),
        _ => None,
    }
}

/// Execute the single-pass vision wire request for a bounded JPEG.
pub(crate) fn execute_vision_pixels(
    jpeg: &[u8],
    wire: &dyn WireClient,
) -> Result<GenerateResponse, ClientError> {
    wire.execute(&build_generate_request(jpeg))
}

/// Parse trimmed vision text (JSON or plain-text fallback) into a reading.
pub(crate) fn parse_vision_text(raw: &str) -> Option<PhotoVisionReading> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(
        parse_vision_json(trimmed).unwrap_or_else(|| PhotoVisionReading {
            description: trimmed.to_owned(),
            visible_text: None,
            belonging_class: None,
        }),
    )
}

/// Describe a bounded JPEG with the same single pass used by manual image import.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn read_vision_pixels(jpeg: &[u8], wire: &dyn WireClient) -> (PhotoVisionOutcome, bool) {
    let response = execute_vision_pixels(jpeg, wire);
    // Count only a confirmed provider result. A launch/transport failure may never
    // have reached an engine, and a missing engine is common when thinking is off.
    let completion = match &response {
        Ok(GenerateResponse::Generated(_)) => true,
        Ok(GenerateResponse::Refused(refusal)) => matches!(
            refusal.reason,
            RefusalReason::IncompleteJson
                | RefusalReason::IncompleteText
                | RefusalReason::ProviderResponseInvalid
                | RefusalReason::SchemaValidationFailed
        ),
        _ => false,
    };
    (interpret_generate_vision(response), completion)
}

fn build_generate_request(jpeg: &[u8]) -> GenerateRequest {
    GenerateRequest {
        id: None,
        context: VISION_CONTEXT.to_owned(),
        contents: vec![
            ContentPart::Text {
                text: VISION_PROMPT.to_owned(),
            },
            ContentPart::Image {
                mime_type: "image/jpeg".to_owned(),
                data: base64::engine::general_purpose::STANDARD.encode(jpeg),
            },
        ],
        system_instruction: None,
        temperature: 0.3,
        max_output_tokens: 2_304,
        timeout_s: None,
        json_output: true,
        json_schema: Some(vision_json_schema()),
        attempt_index: 0,
        exclusive_admission: false,
        overflow_text: None,
        transport_retries: None,
    }
}

fn parse_vision_json(raw: &str) -> Option<PhotoVisionReading> {
    let trimmed = raw.trim();
    let candidate = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .and_then(|rest| rest.strip_suffix("```"))
        .map(str::trim)
        .unwrap_or(trimmed);
    let value: serde_json::Value = serde_json::from_str(candidate).ok()?;
    let obj = value.as_object()?;
    let description = obj
        .get("description")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_owned();
    let visible_text = obj
        .get("visible_text")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let belonging_class = obj
        .get("belonging_class")
        .and_then(serde_json::Value::as_str)
        .and_then(BelongingClass::parse);
    Some(PhotoVisionReading {
        description,
        visible_text,
        belonging_class,
    })
}

fn interpret_generate_vision(
    response: Result<GenerateResponse, ClientError>,
) -> PhotoVisionOutcome {
    match response {
        Ok(GenerateResponse::Generated(generated)) => {
            let trimmed = generated.text.trim();
            if trimmed.is_empty() {
                return PhotoVisionOutcome::AnalysisUnavailable {
                    reason: "Vision produced no description for image".to_owned(),
                };
            }
            if let Some(reading) = parse_vision_json(trimmed) {
                PhotoVisionOutcome::Ready(reading)
            } else {
                // Shape-tolerant fallback if a provider/stub emits plain text.
                PhotoVisionOutcome::Ready(PhotoVisionReading {
                    description: trimmed.to_owned(),
                    visible_text: None,
                    belonging_class: None,
                })
            }
        }
        Ok(GenerateResponse::Refused(refusal)) => {
            let reason = format!("{}: {}", refusal.reason.as_str(), refusal.detail);
            if refusal.reason == RefusalReason::NoEngineConfigured {
                PhotoVisionOutcome::ThinkingOff { reason }
            } else if refusal.retryable
                || matches!(
                    refusal.reason,
                    RefusalReason::AttestationStale | RefusalReason::ConfidentialChannelClosed
                )
            {
                PhotoVisionOutcome::TransientFailure { reason }
            } else {
                PhotoVisionOutcome::AnalysisUnavailable { reason }
            }
        }
        Ok(GenerateResponse::Cancelled) => PhotoVisionOutcome::TransientFailure {
            reason: "generate cancelled".to_owned(),
        },
        Err(
            error @ (ClientError::Protocol(_)
            | ClientError::Io { .. }
            | ClientError::ProcessIo(_)
            | ClientError::InvalidResponse(_)
            | ClientError::UnexpectedChild(_)),
        ) => PhotoVisionOutcome::TransientFailure {
            reason: error.to_string(),
        },
        Err(ClientError::Decode(detail) | ClientError::Resolve(detail)) => {
            PhotoVisionOutcome::AnalysisUnavailable { reason: detail }
        }
    }
}

#[cfg(test)]
fn interpret_generate(response: Result<GenerateResponse, ClientError>) -> DescriptionOutcome {
    interpret_generate_vision(response).to_description_outcome()
}

#[cfg(test)]
fn render_image_markdown(
    title: &str,
    format: &str,
    width: u32,
    height: u32,
    date: &str,
    caption: Option<&str>,
    description: &DescriptionOutcome,
) -> String {
    render_image_document(
        title,
        format,
        width,
        height,
        date,
        caption,
        description,
        None,
    )
    .into_text()
}

#[allow(clippy::too_many_arguments)]
fn render_image_document(
    title: &str,
    format: &str,
    width: u32,
    height: u32,
    date: &str,
    caption: Option<&str>,
    description: &DescriptionOutcome,
    visible_text: Option<&str>,
) -> solstone_core_format::stored_markdown::Document {
    use solstone_core_format::stored_markdown::{Document, imported::Copy};

    let mut doc = Document::plain(format!("# {title}\n\n"));
    doc.push_imported(Copy::ImageType);
    doc.push_str("\n");
    doc.push_imported(Copy::ImageFormat {
        format: format.to_owned(),
    });
    doc.push_str("\n");
    doc.push_imported(Copy::ImageDimensions { width, height });
    doc.push_str("\n");
    doc.push_imported(Copy::ImageDate {
        date: date.to_owned(),
    });
    doc.push_str("\n\n---\n\n");
    if let Some(caption) = caption.map(str::trim).filter(|value| !value.is_empty()) {
        doc.push_imported(Copy::ImageCaption);
        doc.push_str("\n");
        doc.push_str(caption);
        doc.push_str("\n\n---\n\n");
    }
    push_model_block(&mut doc, description, visible_text);
    let trimmed_len = doc.trim_end().len();
    doc.truncate(trimmed_len);
    doc.push_str("\n");
    doc
}

fn push_model_block(
    doc: &mut solstone_core_format::stored_markdown::Document,
    description: &DescriptionOutcome,
    visible_text: Option<&str>,
) {
    use solstone_core_format::stored_markdown::imported::Copy;

    doc.push_imported(Copy::ImageDescriptionHeader);
    match description {
        DescriptionOutcome::Generated(text) => {
            for line in text.split('\n') {
                if line.is_empty() {
                    doc.push_str(&format!("\n{MODEL_DERIVED_LINE_PREFIX}"));
                } else {
                    doc.push_str(&format!(
                        "\n{MODEL_DERIVED_LINE_PREFIX} {}",
                        solstone_core_format::markdown::literal_text(line)
                    ));
                }
            }
            if let Some(vtext) = visible_text.map(str::trim).filter(|s| !s.is_empty()) {
                doc.push_str(&format!("\n\n{VISIBLE_TEXT_MARKER}"));
                for line in vtext.split('\n') {
                    if line.is_empty() {
                        doc.push_str(&format!("\n{MODEL_DERIVED_LINE_PREFIX}"));
                    } else {
                        doc.push_str(&format!(
                            "\n{MODEL_DERIVED_LINE_PREFIX} {}",
                            solstone_core_format::markdown::literal_text(line)
                        ));
                    }
                }
            }
        }
        DescriptionOutcome::Unavailable { reason } => {
            let mut lines = reason.split('\n');
            let first = lines.next().unwrap_or("");
            doc.push_str("\n");
            doc.push_imported(Copy::ImageDescriptionUnavailable {
                reason: solstone_core_format::markdown::literal_text(first),
            });
            for line in lines {
                if line.is_empty() {
                    doc.push_str(&format!("\n{MODEL_DERIVED_LINE_PREFIX}"));
                } else {
                    doc.push_str(&format!(
                        "\n{MODEL_DERIVED_LINE_PREFIX} {}",
                        solstone_core_format::markdown::literal_text(line)
                    ));
                }
            }
        }
    }
}

/// Result of attempting to retry a pending or transiently failed photo observation.
#[derive(Debug, Clone)]
pub struct PhotoRetryOutcome {
    pub observation: PhotoObservation,
    pub retried: bool,
}

/// Retry vision description (and optional photo face pass) for a live photo
/// observation in a retryable state (`Pending`, `TransientFailure`, or
/// `ThinkingOff`) while the journal still holds the original pixels.
///
/// Bumps `observation_revision` and `retry_count` (not for an attempt whose only
/// shortfall was a busy face model), atomically updates
/// `photo_observation.json` and `image_transcript.md` (with its `.display`
/// receipt), and touches the day's stream health marker so `sense_static` and
/// search re-index the updated observation.
pub fn retry_photo_observation(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    wire: &dyn WireClient,
    face_detector: &dyn crate::photo_faces::PhotoFaceDetector,
) -> Result<Option<PhotoRetryOutcome>, ImageImportError> {
    retry_photo_observation_checked(
        journal_root,
        day,
        stream,
        segment,
        wire,
        face_detector,
        false,
        &|| false,
    )
}

fn observation_changed(before: &PhotoObservation, after: &PhotoObservation) -> bool {
    let mut normalized = after.clone();
    normalized.observation_revision = before.observation_revision;
    normalized.updated_at = before.updated_at.clone();
    normalized != *before
}

#[allow(clippy::too_many_arguments)]
fn settle_photo_observation_unavailable(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    expected_revision: u64,
    expected_source: &solstone_core_segment::photo_observation::PhotoObservationSource,
    reason_override: Option<&str>,
    require_exhausted: bool,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<Option<PhotoObservation>, ImageImportError> {
    if cancelled() {
        return Ok(None);
    }
    let seg_dir = contained_path(journal_root, &format!("chronicle/{day}/{stream}/{segment}"))
        .map_err(|error| ImageImportError::JournalIo {
            path: journal_root.to_path_buf(),
            detail: error.to_string(),
        })?;
    let transcript_path = seg_dir.join(TRANSCRIPT_FILENAME);
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [transcript_path.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: transcript_path.clone(),
        detail: error.to_string(),
    })?;
    let commit = claims
        .commit(&seg_dir)
        .map_err(|error| ImageImportError::JournalIo {
            path: transcript_path,
            detail: error.to_string(),
        })?;
    if !matches!(
        solstone_core_segment::owner_deletion_state(&seg_dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) || cancelled()
        || solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir)
    {
        return Ok(None);
    }
    let Some(mut obs) = solstone_core_segment::photo_observation::read_photo_observation(&seg_dir)
    else {
        return Ok(None);
    };
    if obs.observation_revision != expected_revision || obs.source != *expected_source {
        return Ok(None);
    }
    let eligible = if require_exhausted {
        matches!(
            obs.state,
            PhotoObservationState::Pending | PhotoObservationState::TransientFailure
        ) && obs.retry_count
            >= solstone_core_segment::photo_observation::MAX_PHOTO_OBSERVATION_RETRIES
    } else {
        obs.state.is_retryable()
    };
    if !eligible {
        return Ok(None);
    }
    obs.state = PhotoObservationState::AnalysisUnavailable;
    if let Some(reason) = reason_override {
        obs.state_reason = Some(reason.to_owned());
    }
    obs.observation_revision = obs.observation_revision.saturating_add(1);
    obs.updated_at = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());
    write_photo_observation(&seg_dir, &obs).map_err(|error| ImageImportError::JournalIo {
        path: seg_dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
        detail: error.to_string(),
    })?;
    drop(commit);
    Ok(Some(obs))
}

/// Settle an exhausted `Pending` or `TransientFailure` photo observation
/// (`retry_count >= MAX_PHOTO_OBSERVATION_RETRIES`) to `AnalysisUnavailable`
/// with zero wire calls and zero face-detector calls, preserving `state_reason`,
/// `retry_count`, and existing `image_transcript.md` bytes.
#[allow(clippy::too_many_arguments)]
pub fn settle_exhausted_photo_observation(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    expected_revision: u64,
    expected_source: &solstone_core_segment::photo_observation::PhotoObservationSource,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<Option<PhotoObservation>, ImageImportError> {
    settle_photo_observation_unavailable(
        journal_root,
        day,
        stream,
        segment,
        expected_revision,
        expected_source,
        None,
        true,
        cancelled,
    )
}

/// Settle any retryable photo observation (including `ThinkingOff` and
/// observations below the retry cap) to `AnalysisUnavailable` when its source
/// pixels are undecodable/replaced or permanent custody provenance failed.
#[allow(clippy::too_many_arguments)]
pub fn settle_damaged_photo_observation(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    expected_revision: u64,
    expected_source: &solstone_core_segment::photo_observation::PhotoObservationSource,
    reason: &str,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<Option<PhotoObservation>, ImageImportError> {
    settle_photo_observation_unavailable(
        journal_root,
        day,
        stream,
        segment,
        expected_revision,
        expected_source,
        Some(reason),
        false,
        cancelled,
    )
}

/// Busy face work is due again later. Any other failure leaves the photo with
/// nobody recognized, and only the log says why.
fn log_face_failure(segment_dir: &Path, error: &crate::photo_faces::PhotoFaceError) {
    if !error.is_busy() {
        log::warn!(
            "photo faces not checked in {}: {error}",
            segment_dir.display()
        );
    }
}

/// Retry a managed observation, fencing a late result against replacement,
/// deletion, and cancellation. A face-only retry never repeats vision.
#[allow(clippy::too_many_arguments)]
pub fn retry_photo_observation_checked(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    wire: &dyn WireClient,
    face_detector: &dyn crate::photo_faces::PhotoFaceDetector,
    retry_faces: bool,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<Option<PhotoRetryOutcome>, ImageImportError> {
    if cancelled() {
        return Ok(None);
    }
    let Some(mut obs) = read_or_project_photo_observation(journal_root, day, stream, segment)
    else {
        return Ok(None);
    };
    if matches!(
        obs.state,
        PhotoObservationState::Pending | PhotoObservationState::TransientFailure
    ) && obs.retry_count
        >= solstone_core_segment::photo_observation::MAX_PHOTO_OBSERVATION_RETRIES
    {
        return settle_exhausted_photo_observation(
            journal_root,
            day,
            stream,
            segment,
            obs.observation_revision,
            &obs.source,
            cancelled,
        )
        .map(|settled| {
            settled.map(|observation| PhotoRetryOutcome {
                observation,
                retried: false,
            })
        });
    }
    if !obs.state.is_retryable() && !(retry_faces && !obs.faces_checked) {
        return Ok(Some(PhotoRetryOutcome {
            observation: obs,
            retried: false,
        }));
    }
    let seg_dir = contained_path(journal_root, &format!("chronicle/{day}/{stream}/{segment}"))
        .map_err(|error| ImageImportError::JournalIo {
            path: journal_root.to_path_buf(),
            detail: error.to_string(),
        })?;
    if !solstone_core_segment::photo_observation::has_retryable_pixel_file(&seg_dir, &obs) {
        return Ok(Some(PhotoRetryOutcome {
            observation: obs,
            retried: false,
        }));
    }
    let pixel_path = seg_dir.join(&obs.source.artifact_selector);
    let (image, format, _, orientation, _, _) = read_image(&pixel_path, false)?;
    let (format_name, _) =
        format_details(format).ok_or_else(|| ImageImportError::UndecodableSource {
            path: pixel_path.clone(),
            detail: format!("unsupported image format {format:?}"),
        })?;
    let live_sha = hash_source(&pixel_path)
        .map_err(|error| ImageImportError::JournalIo {
            path: pixel_path.clone(),
            detail: error.to_string(),
        })?
        .as_str()
        .to_owned();
    if obs
        .source
        .source_sha256
        .as_ref()
        .is_some_and(|sha| sha != &live_sha)
    {
        return Ok(None);
    }
    if cancelled() {
        return Ok(None);
    }
    let vision = if obs.state.is_retryable() {
        Some(
            match vision_jpeg(&pixel_path, format, &image, orientation) {
                Ok(jpeg) => read_vision_pixels(&jpeg, wire).0,
                Err(error) => PhotoVisionOutcome::AnalysisUnavailable {
                    reason: format!("cannot prepare image for vision: {error}"),
                },
            },
        )
    } else {
        None
    };
    let transcript_path = seg_dir.join(TRANSCRIPT_FILENAME);
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [transcript_path.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| ImageImportError::JournalIo {
        path: transcript_path.clone(),
        detail: error.to_string(),
    })?;
    let commit = claims
        .commit(&seg_dir)
        .map_err(|error| ImageImportError::JournalIo {
            path: transcript_path.clone(),
            detail: error.to_string(),
        })?;
    if !matches!(
        solstone_core_segment::owner_deletion_state(&seg_dir),
        Ok(solstone_core_segment::OwnerDeletionState::Live)
    ) {
        return Ok(None);
    }
    if cancelled()
        || solstone_core_segment::photo_observation::library_photo_is_private(&seg_dir)
        || hash_source(&pixel_path)
            .ok()
            .as_ref()
            .map(|sha| sha.as_str())
            != Some(live_sha.as_str())
        || read_photo_observation_revision_changed(&seg_dir, &obs)
    {
        return Ok(None);
    }
    let before = obs.clone();
    let previous_state = obs.state;
    let still_thinking_off = previous_state == PhotoObservationState::ThinkingOff
        && vision
            .as_ref()
            .is_some_and(|outcome| outcome.state() == PhotoObservationState::ThinkingOff);
    obs.source.source_sha256 = Some(live_sha);
    obs.width = Some(image.width());
    obs.height = Some(image.height());
    obs.format = Some(format_name.to_owned());
    if let Some(vision) = &vision {
        obs.state = vision.state();
        obs.state_reason = vision.reason().map(ToOwned::to_owned);
        if let Some(reading) = vision.reading() {
            obs.description = Some(AttributedText::model(reading.description.clone()));
            obs.visible_text = reading.visible_text.as_deref().map(AttributedText::model);
            obs.belonging_class = reading.belonging_class;
        }
    }
    let mut faces_updated = false;
    let mut faces_busy = false;
    if !obs.faces_checked && (retry_faces || !still_thinking_off) {
        match crate::photo_faces::apply_photo_face_pass(
            journal_root,
            &seg_dir,
            day,
            stream,
            segment,
            &obs.source.artifact_selector,
            face_detector,
        ) {
            Ok(face_outcome) if face_outcome.checked => {
                obs.faces = face_outcome.links;
                obs.faces_checked = true;
                faces_updated = true;
            }
            Ok(_) => {}
            Err(error) => {
                log_face_failure(&seg_dir, &error);
                faces_busy = error.is_busy();
            }
        }
    }
    // Busy face work is no failure: an attempt whose only shortfall was a busy
    // face model keeps its budget and is simply due again after today's backoff.
    let busy_only = faces_busy && obs.state != PhotoObservationState::TransientFailure;
    if (!still_thinking_off || retry_faces) && !busy_only {
        obs.retry_count = obs.retry_count.saturating_add(1);
    }
    if obs.state == PhotoObservationState::TransientFailure
        && obs.retry_count
            >= solstone_core_segment::photo_observation::MAX_PHOTO_OBSERVATION_RETRIES
    {
        obs.state = PhotoObservationState::AnalysisUnavailable;
    }
    if observation_changed(&before, &obs) {
        obs.observation_revision = obs.observation_revision.saturating_add(1);
    }
    obs.updated_at = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());

    let mut wrote_transcript = false;
    if let Some(vision) = vision {
        let should_write_transcript = !transcript_path.is_file()
            || previous_state == PhotoObservationState::Pending
            || matches!(
                obs.state,
                PhotoObservationState::Ready | PhotoObservationState::AnalysisUnavailable
            );
        if should_write_transcript {
            let existing_raw = fs::read(&transcript_path).ok();
            let existing_title = existing_raw
                .as_deref()
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .and_then(|raw| {
                    raw.lines()
                        .next()
                        .and_then(|line| line.strip_prefix("# "))
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned)
                });
            let title = existing_title.as_deref().unwrap_or_else(|| {
                obs.source
                    .original_filename
                    .as_deref()
                    .and_then(|name| Path::new(name).file_stem().and_then(|s| s.to_str()))
                    .unwrap_or("photo")
            });
            let transcript_date = if day.len() == 8 {
                format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8])
            } else {
                day.to_owned()
            };
            let desc_outcome = vision.to_description_outcome();
            let transcript = render_image_document(
                title,
                format_name,
                image.width(),
                image.height(),
                &transcript_date,
                obs.owner_caption.as_ref().map(|c| c.text.as_str()),
                &desc_outcome,
                obs.visible_text.as_ref().map(|v| v.text.as_str()),
            );
            if existing_raw.as_deref() != Some(transcript.as_bytes()) {
                let _ =
                    solstone_core_format::stored_markdown::remove_display_receipt(&transcript_path);
                write_text(
                    &transcript_path,
                    &transcript,
                    AtomicWriteOptions {
                        mode: Some(PRIVATE_IMPORT_FILE_MODE),
                    },
                )
                .map_err(|error| ImageImportError::JournalIo {
                    path: transcript_path.clone(),
                    detail: error.to_string(),
                })?;
                let _ = transcript.save_display_receipt_private(&transcript_path);
                wrote_transcript = true;
            }
        }
    }
    write_photo_observation(&seg_dir, &obs).map_err(|error| ImageImportError::JournalIo {
        path: seg_dir.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME),
        detail: error.to_string(),
    })?;
    drop(commit);
    if wrote_transcript || faces_updated {
        let now_ms = jiff::Timestamp::now().as_millisecond();
        for target_day in
            solstone_core_segment::visual_still::affected_days_for_segment(day, segment)
        {
            let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                journal_root,
                &target_day,
                now_ms,
                true,
                "photo_observation_updated",
            );
        }
        solstone_core_journal_io::bump_stream_marker(journal_root, day).map_err(|error| {
            ImageImportError::StreamMarker {
                day: day.to_owned(),
                detail: error.to_string(),
            }
        })?;
    }
    Ok(Some(PhotoRetryOutcome {
        observation: obs,
        retried: true,
    }))
}

fn read_photo_observation_revision_changed(dir: &Path, expected: &PhotoObservation) -> bool {
    solstone_core_segment::photo_observation::read_photo_observation(dir).is_some_and(|obs| {
        obs.observation_revision != expected.observation_revision || obs.source != expected.source
    })
}

#[allow(clippy::too_many_arguments)]
fn install_source(
    source: &Path,
    destination: &Path,
    modified: SystemTime,
    binding: &solstone_core_journal_io::JournalRoot,
    journal_root: &Path,
    day: &str,
    publication: &dyn PublicationOperations,
    snapshot: Option<&ImageTriage>,
    write_kind: bool,
    may_publish: &dyn Fn() -> bool,
) -> Result<(), ImageImportError> {
    let parent = destination
        .parent()
        .expect("image destination has a parent");
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [destination.with_extension("jsonl")],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| ImageImportError::Install {
        path: destination.to_path_buf(),
        detail: error.to_string(),
    })?;
    let mut source_file = File::open(source).map_err(|error| ImageImportError::Install {
        path: destination.to_path_buf(),
        detail: error.to_string(),
    })?;
    let mut temporary =
        NamedTempFile::new_in(parent).map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })?;
    io::copy(&mut source_file, temporary.as_file_mut()).map_err(|error| {
        ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        }
    })?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })?;
    if let Some(snapshot) = snapshot {
        let copied = hash_source(temporary.path()).map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })?;
        if copied != snapshot.source_hash {
            return Err(ImageImportError::Install {
                path: source.to_path_buf(),
                detail: "the file no longer matches the copy your journal prepared, so choose the file again".to_owned(),
            });
        }
    }
    let _commit = claims
        .commit(parent)
        .map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })?;
    binding
        .revalidate_canonical_binding()
        .map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })?;
    if !may_publish() {
        return Err(ImageImportError::Stopped);
    }
    if write_kind && let Some(snapshot) = snapshot {
        let path = parent.join(triage::METADATA_FILENAME);
        triage::write_metadata(&path, &snapshot.verdict).map_err(|error| {
            ImageImportError::Install {
                path,
                detail: error.to_string(),
            }
        })?;
    }
    let temporary_path =
        temporary
            .into_temp_path()
            .keep()
            .map_err(|error| ImageImportError::Install {
                path: destination.to_path_buf(),
                detail: error.error.to_string(),
            })?;
    install_file(
        &temporary_path,
        destination,
        AtomicWriteOptions {
            mode: Some(PRIVATE_IMPORT_FILE_MODE),
        },
    )
    .map_err(|error| ImageImportError::Install {
        path: destination.to_path_buf(),
        detail: error.to_string(),
    })?;
    // The original is installed: mark the day dirty before anything that can still fail,
    // so an interrupted or failed import is repaired rather than silently skipped.
    publication
        .touch_stream_health_marker(journal_root, day)
        .map_err(|detail| ImageImportError::StreamMarker {
            day: day.to_owned(),
            detail,
        })?;
    crate::shared::open_to_set_times(destination)
        .and_then(|file| file.set_times(fs::FileTimes::new().set_modified(modified)))
        .map_err(|error| ImageImportError::Install {
            path: destination.to_path_buf(),
            detail: error.to_string(),
        })
}

fn write_import_manifest(
    source: &Path,
    journal_root: &Path,
    import_id: &str,
    days_affected: &[String],
    files_created: &[PathBuf],
    snapshot_hash: Option<&SourceHash>,
) -> Result<(), ImageImportError> {
    let source_hash = match snapshot_hash {
        Some(hash) => hash.clone(),
        None => hash_source(source).map_err(|error| ImageImportError::Manifest {
            detail: error.to_string(),
        })?,
    };
    let files_created = files_created
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    write_manifest(&ManifestWriteRequest {
        journal_root,
        import_id,
        source_type: "image",
        source_hash: &source_hash,
        entry_count: 1,
        days_affected,
        files_created: &files_created,
        imported_via: "native",
        link_id: None,
        observer_handle: None,
        raw_retention: None,
        span: None,
    })
    .map_err(|error| ImageImportError::Manifest {
        detail: error.to_string(),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io::Cursor;

    use image::codecs::jpeg::JpegEncoder;
    use image::{GenericImageView, ImageBuffer, ImageFormat, Rgb};
    use serde_json::Value;
    use solstone_core_generate::{
        CapturedStream, ChildStatus, GeneratedResponse, ProtocolError, ProtocolFailure, ReasonCode,
        ReasonCodeValue, RefusalReason, RefusedResponse, UnexpectedChildFailure,
    };

    use super::*;

    const GRAMMAR: &str = include_str!("../../../fixtures/import_reference_grammar.json");
    const RESOLVER: &str = include_str!("../../../fixtures/import_resolver_corpus.json");
    const CAPTURE_REV: &str = "86fd678a6b3aec2eb4f33a4c934f0cf34a099542";

    struct RecordingWire {
        request: RefCell<Option<GenerateRequest>>,
    }

    impl WireClient for RecordingWire {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.request.replace(Some(request.clone()));
            Ok(generated("description"))
        }
    }

    fn import_image(
        path: &Path,
        journal_root: &Path,
        import_id: &str,
        progress: Option<&mut dyn FnMut(&ProgressUpdate)>,
        publication: &dyn PublicationOperations,
        wire: &dyn WireClient,
    ) -> Result<ImageImportResult, ImageImportError> {
        let zone = solstone_core_journal_config::owner_zone(journal_root);
        let selected = jiff::Timestamp::try_from(fs::metadata(path).unwrap().modified().unwrap())
            .unwrap()
            .to_zoned_datetime(zone.clone())
            .strftime("%Y%m%d_%H%M%S")
            .to_string();
        let prepared = super::prepare_manual_image(path, wire, &zone, Some(&selected), None)?;
        super::install_and_publish_image(&prepared, journal_root, import_id, publication, progress)
    }

    fn generated(text: &str) -> GenerateResponse {
        GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: text.to_owned(),
            model: "test".to_owned(),
            usage: serde_json::json!({}),
            finish_reason: "stop".to_owned(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        }))
    }

    fn refused(reason: RefusalReason) -> GenerateResponse {
        GenerateResponse::Refused(RefusedResponse {
            id: None,
            reason,
            reason_code: Some(ReasonCodeValue::Known(ReasonCode::new("unknown").unwrap())),
            retryable: false,
            blocking: true,
            reset_at_ms: None,
            provider: None,
            detail: "wire detail".to_owned(),
        })
    }

    fn png_bytes() -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(ImageBuffer::<Rgb<u8>, _>::from_pixel(4, 4, Rgb([1, 2, 3])))
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn upload_temp_names_do_not_hide_png_creation_metadata() {
        let root = tempfile::tempdir().unwrap();
        for name in ["photo.png", "upload.tmp"] {
            let path = root.path().join(name);
            fs::write(
                &path,
                include_bytes!("../../solstone-core-import/tests/fixtures/creation-photo.png"),
            )
            .unwrap();
            let stamp = detected_creation_stamp(&path, Some("photo.png"), &TimeZone::UTC)
                .expect("PNG creation time");
            assert_eq!(stamp.as_str(), "20260624_003000");
        }
    }

    #[test]
    fn a_metadata_free_image_requires_a_date_or_a_named_fallback() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("photo.png");
        fs::write(&source, png_bytes()).unwrap();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        assert!(matches!(
            super::prepare_image(&source, &wire, &TimeZone::UTC, None, None),
            Err(ImageImportError::CouldNotDetectTimestamp { .. })
        ));
        let fallback = super::prepare_image(
            &source,
            &wire,
            &TimeZone::UTC,
            None,
            Some("20260623_183000"),
        )
        .unwrap();
        assert_eq!(fallback.day, "20260623");
        assert!(fallback.segment.starts_with("183000"));
    }

    #[test]
    fn request_carries_the_given_jpeg_and_generate_defaults_without_a_process() {
        let source = png_bytes();
        let request = build_generate_request(&source);
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        wire.execute(&request).unwrap();
        let request = wire.request.borrow_mut().take().unwrap();
        assert_eq!(request.context, VISION_CONTEXT);
        assert_eq!(request.contents.len(), 2);
        assert!(matches!(
            &request.contents[0],
            ContentPart::Text { text } if text == VISION_PROMPT
        ));
        let ContentPart::Image { mime_type, data } = &request.contents[1] else {
            panic!("second content part must be an image");
        };
        assert_eq!(mime_type, "image/jpeg");
        assert_eq!(
            base64::engine::general_purpose::STANDARD
                .decode(data)
                .unwrap(),
            source
        );
        assert_eq!(request.temperature, 0.3);
        assert_eq!(request.max_output_tokens, 2_304);
        assert!(request.json_output);
        assert_eq!(request.json_schema, Some(vision_json_schema()));
        assert_eq!(request.attempt_index, 0);
        assert!(!request.exclusive_admission);
    }

    /// A little-endian TIFF block for an APP1 Exif segment: IFD0 carries the orientation, a
    /// camera make and a pointer to a GPS IFD holding a latitude.
    fn exif_tiff(orientation: u16) -> Vec<u8> {
        let mut tiff = Vec::new();
        let entry = |tiff: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: [u8; 4]| {
            tiff.extend_from_slice(&tag.to_le_bytes());
            tiff.extend_from_slice(&kind.to_le_bytes());
            tiff.extend_from_slice(&count.to_le_bytes());
            tiff.extend_from_slice(&value);
        };
        // Layout: header 8, IFD0 at 8 (3 entries, 42 bytes), make at 50, GPS IFD at 58
        // (2 entries, 30 bytes), latitude rationals at 88.
        tiff.extend_from_slice(b"II*\0");
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&3u16.to_le_bytes());
        let [low, high] = orientation.to_le_bytes();
        entry(&mut tiff, 0x010f, 2, 8, 50u32.to_le_bytes());
        entry(&mut tiff, 0x0112, 3, 1, [low, high, 0, 0]);
        entry(&mut tiff, 0x8825, 4, 1, 58u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(tiff.len(), 50);
        tiff.extend_from_slice(b"TESTCAM\0");
        assert_eq!(tiff.len(), 58);
        tiff.extend_from_slice(&2u16.to_le_bytes());
        entry(&mut tiff, 0x0001, 2, 2, *b"N\0\0\0");
        entry(&mut tiff, 0x0002, 5, 3, 88u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(tiff.len(), 88);
        for degrees in [40u32, 26, 46] {
            tiff.extend_from_slice(&degrees.to_le_bytes());
            tiff.extend_from_slice(&1u32.to_le_bytes());
        }
        tiff
    }

    /// A JPEG with an APP1 Exif segment (orientation, camera make, GPS latitude) placed
    /// directly after the start-of-image marker, the way cameras and phones write it.
    fn jpeg_with_exif(width: u32, height: u32, orientation: u16) -> Vec<u8> {
        let pixels = ImageBuffer::from_fn(width, height, |x, y| {
            Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
        });
        let mut encoded = Vec::new();
        JpegEncoder::new_with_quality(&mut encoded, 80)
            .encode_image(&DynamicImage::ImageRgb8(pixels))
            .unwrap();
        assert_eq!(&encoded[..2], [0xff, 0xd8]);
        let mut payload = b"Exif\0\0".to_vec();
        payload.extend_from_slice(&exif_tiff(orientation));
        let length = u16::try_from(payload.len() + 2).unwrap();
        let mut jpeg = encoded[..2].to_vec();
        jpeg.extend_from_slice(&[0xff, 0xe1]);
        jpeg.extend_from_slice(&length.to_be_bytes());
        jpeg.extend_from_slice(&payload);
        jpeg.extend_from_slice(&encoded[2..]);
        jpeg
    }

    fn jpeg_marker_types(jpeg: &[u8]) -> Vec<u8> {
        assert_eq!(&jpeg[..2], [0xff, 0xd8]);
        let mut markers = Vec::new();
        let mut offset = 2;
        while offset + 1 < jpeg.len() {
            assert_eq!(jpeg[offset], 0xff);
            while offset < jpeg.len() && jpeg[offset] == 0xff {
                offset += 1;
            }
            let marker = jpeg[offset];
            offset += 1;
            markers.push(marker);
            if marker == 0xd9 || marker == 0xda {
                break;
            }
            let length = u16::from_be_bytes([jpeg[offset], jpeg[offset + 1]]) as usize;
            assert!(length >= 2);
            offset += length;
        }
        markers
    }

    fn vision_request_bytes(source: &[u8]) -> Vec<u8> {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("IMG_0001.jpg");
        fs::write(&path, source).unwrap();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let prepared = prepare_image(
            &path,
            &wire,
            &solstone_core_journal_config::host_zone(),
            Some("20260510_120000"),
            None,
        )
        .unwrap();
        assert_eq!(prepared.format, ImageFormat::Jpeg);
        assert_eq!(fs::read(&path).unwrap(), source);
        let request = wire.request.borrow_mut().take().unwrap();
        let serialized = format!("{request:?}");
        assert!(!serialized.contains("IMG_0001"));
        assert!(!serialized.contains(&directory.path().display().to_string()));
        let ContentPart::Image { mime_type, data } = &request.contents[1] else {
            panic!("second content part must be an image");
        };
        assert_eq!(mime_type, "image/jpeg");
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .unwrap()
    }

    #[test]
    fn imported_photo_reaches_the_model_as_pixels_without_its_exif() {
        for (width, height, orientation, expected) in [
            // Stored sideways with orientation 6: sent upright, same pixel count (never upscaled).
            (40, 24, 6, (24, 40)),
            // 512 px library copy: stays 512 px (never upscaled).
            (512, 384, 1, (512, 384)),
            // No rotation, larger than the 1920 px vision bound: sent resized.
            (3000, 16, 1, (1920, 10)),
        ] {
            let source = jpeg_with_exif(width, height, orientation);
            let mut decoder = ImageReader::with_format(Cursor::new(&source), ImageFormat::Jpeg)
                .into_decoder()
                .unwrap();
            let exif = decoder
                .exif_metadata()
                .unwrap()
                .expect("the source must carry a readable Exif block");
            assert!(
                exif.windows(2)
                    .any(|window| window == 0x8825u16.to_le_bytes()),
                "the source Exif block must point at a GPS IFD"
            );
            assert_eq!(
                decoder.orientation().unwrap(),
                Orientation::from_exif(orientation as u8).unwrap()
            );
            assert!(source.windows(6).any(|window| window == b"Exif\0\0"));
            assert!(source.windows(7).any(|window| window == b"TESTCAM"));

            let sent = vision_request_bytes(&source);
            // Structural proof: freshly encoded JPEG carries zero APP1 (EXIF),
            // APP2 (ICC), APP13 (IPTC) or COM comment metadata segments.
            let markers = jpeg_marker_types(&sent);
            assert!(!markers.contains(&0xe1), "no APP1/EXIF segment");
            assert!(!markers.contains(&0xe2), "no APP2/ICC segment");
            assert!(!markers.contains(&0xed), "no APP13/IPTC segment");
            assert!(!markers.contains(&0xfe), "no COM segment");
            assert!(!sent.windows(6).any(|window| window == b"Exif\0\0"));
            assert!(!sent.windows(7).any(|window| window == b"TESTCAM"));
            let decoded = image::load_from_memory_with_format(&sent, ImageFormat::Jpeg).unwrap();
            assert_eq!(decoded.dimensions(), expected);
        }
    }

    #[test]
    fn interpretation_covers_every_wire_door() {
        assert_eq!(
            interpret_generate(Ok(generated("  detail  "))),
            DescriptionOutcome::Generated("detail".to_owned())
        );
        assert!(matches!(
            interpret_generate(Ok(generated(" \n "))),
            DescriptionOutcome::Unavailable { .. }
        ));
        let DescriptionOutcome::Unavailable { reason } =
            interpret_generate(Ok(refused(RefusalReason::NoEngineConfigured)))
        else {
            panic!("no-engine refusal must be unavailable");
        };
        assert!(reason.contains(RefusalReason::NoEngineConfigured.as_str()));
        assert!(reason.contains("wire detail"));
        assert!(matches!(
            interpret_generate(Ok(refused(RefusalReason::AttestationStale))),
            DescriptionOutcome::Unavailable { .. }
        ));
        for error in [
            ClientError::Protocol(Box::new(ProtocolFailure {
                error: ProtocolError {
                    id: None,
                    reason: "protocol".to_owned(),
                    detail: "detail".to_owned(),
                },
                status: ChildStatus {
                    exit_code: Some(70),
                    signal: None,
                },
                stdout: CapturedStream::empty(),
                stderr: CapturedStream::empty(),
                stdin_closed_early: false,
            })),
            ClientError::Decode("decode".to_owned()),
            ClientError::Io {
                primary: "io".to_owned(),
                cleanup: None,
            },
            ClientError::Resolve("resolve".to_owned()),
            ClientError::UnexpectedChild(Box::new(UnexpectedChildFailure {
                status: ChildStatus {
                    exit_code: Some(64),
                    signal: None,
                },
                stdout: CapturedStream::empty(),
                stderr: CapturedStream::empty(),
                stdin_closed_early: false,
            })),
        ] {
            assert!(matches!(
                interpret_generate(Err(error)),
                DescriptionOutcome::Unavailable { .. }
            ));
        }
    }

    #[test]
    fn model_descriptions_remain_literal_even_without_their_own_fences() {
        use pulldown_cmark::{Event, Options, Parser, Tag};

        let text = "![cover](https://example.test/cover.png)\n<img src=x> &amp; 日本語\n```markdown\n[open](https://example.test/)\n```";
        for description in [
            DescriptionOutcome::Generated(text.to_owned()),
            DescriptionOutcome::Unavailable {
                reason: text.to_owned(),
            },
        ] {
            let rendered =
                render_image_markdown("photo", "PNG", 4, 5, "2026-01-02", None, &description);
            assert_model_partition(&rendered, &description);
            let (_, model) = rendered.split_once("\n---\n\n").unwrap();
            let mut visible = String::new();
            for event in Parser::new_ext(model, Options::all()) {
                match event {
                    Event::Start(Tag::Image { .. } | Tag::Link { .. })
                    | Event::Html(_)
                    | Event::InlineHtml(_) => panic!("active model markup in {model:?}"),
                    Event::Text(value) => visible.push_str(&value),
                    Event::SoftBreak | Event::HardBreak => visible.push('\n'),
                    _ => {}
                }
            }
            assert!(visible.contains(text), "{visible:?}");
        }
    }

    #[test]
    fn transcript_has_a_structural_model_partition() {
        let description =
            DescriptionOutcome::Generated("A description.\n\nSecond line.".to_owned());
        let rendered =
            render_image_markdown("photo", "PNG", 4, 5, "2026-01-02", None, &description);
        assert_model_partition(&rendered, &description);
        let unavailable = DescriptionOutcome::Unavailable {
            reason: "no engine".to_owned(),
        };
        let rendered =
            render_image_markdown("photo", "PNG", 4, 5, "2026-01-02", None, &unavailable);
        assert_model_partition(&rendered, &unavailable);
    }

    fn assert_model_partition(rendered: &str, description: &DescriptionOutcome) {
        let (header, model) = rendered
            .split_once("\n---\n\n")
            .expect("transcript must contain a deterministic header divider");
        assert!(
            header
                .lines()
                .all(|line| !line.starts_with(MODEL_DERIVED_LINE_PREFIX))
        );
        assert!(
            model
                .lines()
                .all(|line| line.starts_with(MODEL_DERIVED_LINE_PREFIX))
        );
        match description {
            DescriptionOutcome::Generated(text) => {
                assert!(
                    text.lines()
                        .all(|line| line.is_empty() || !header.contains(line))
                );
            }
            DescriptionOutcome::Unavailable { reason } => {
                assert!(!header.contains(reason));
                for line in reason.lines() {
                    assert!(model.contains(&solstone_core_format::markdown::literal_text(line)));
                }
            }
        }
    }

    #[test]
    fn extension_set_and_degenerate_preview_match_frozen_import_oracles() {
        let grammar: Value = serde_json::from_str(GRAMMAR).unwrap();
        assert_eq!(grammar["provenance"]["captured_from_rev"], CAPTURE_REV);
        let patterns = grammar["importers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == "image")
            .unwrap()["file_patterns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap().trim_start_matches("*."))
            .collect::<Vec<_>>();
        assert_eq!(patterns.len(), IMAGE_EXTENSIONS.len());
        assert!(patterns.iter().all(|pattern| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|extension| pattern.eq_ignore_ascii_case(extension))
        }));

        let resolver: Value = serde_json::from_str(RESOLVER).unwrap();
        let expected = resolver["passes"]["native_detector_answers_no"]["bare::pic.png"]["stdout"]
            .as_str()
            .unwrap();
        assert!(expected.contains("No readable image found"));
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("pic.png");
        fs::write(&path, b"not an image").unwrap();
        let preview = preview(
            &path,
            &solstone_core_journal_config::host_zone(),
            None,
            None,
        );
        assert_eq!(preview.date_range, (String::new(), String::new()));
        assert_eq!(preview.item_count, 0);
        assert_eq!(preview.entity_count, 0);
        assert_eq!(preview.summary, "No readable image found");
    }

    use solstone_core_segment::StreamHints;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    struct TestPublication {
        touched_days: RefCell<Vec<String>>,
    }

    impl TestPublication {
        fn new() -> Self {
            Self {
                touched_days: RefCell::new(Vec::new()),
            }
        }
    }

    #[test]
    fn raw_install_admits_the_claimed_directory_and_refuses_deletion_or_path_reuse() {
        for mutation in ["unchanged", "deleted", "replaced"] {
            let root = tempfile::tempdir().unwrap();
            let source = root.path().join("source.png");
            fs::write(&source, b"synthetic image bytes").unwrap();
            let claimed = claim_image_segment(
                root.path(),
                IMPORT_STREAM,
                jiff::civil::date(2026, 1, 2).at(12, 0, 0, 0),
                &source,
                ".png",
                None,
            )
            .unwrap();
            match mutation {
                "deleted" => fs::write(claimed.directory.join("tombstone.json"), b"{}").unwrap(),
                "replaced" => {
                    fs::rename(&claimed.directory, root.path().join("previous")).unwrap();
                    fs::create_dir(&claimed.directory).unwrap();
                }
                _ => (),
            }
            let destination = claimed.directory.join("original.png");
            let result = install_source(
                &source,
                &destination,
                SystemTime::now(),
                &claimed.binding,
                root.path(),
                &claimed.day,
                &TestPublication::new(),
                None,
                false,
                &|| true,
            );
            if mutation == "unchanged" {
                result.unwrap();
                assert_eq!(fs::read(destination).unwrap(), b"synthetic image bytes");
            } else {
                assert!(result.is_err(), "{mutation}");
                assert!(!destination.exists(), "{mutation}");
            }
        }
    }

    impl PublicationOperations for TestPublication {
        fn advance_stream(
            &self,
            _journal: &Path,
            _segment: &CreatedSegment,
        ) -> Result<
            solstone_core_segment::StreamAdvance,
            solstone_core_segment::UnboundStreamAdvanceError,
        > {
            panic!(
                "test PublicationOperations::advance_stream must not be called; chain tests call advance_unbound_stream directly"
            );
        }

        fn enqueue_path(
            &self,
            _journal: &Path,
            _path: &Path,
        ) -> Result<solstone_core_import::publish::QueueFileOutcome, String> {
            Ok(solstone_core_import::publish::QueueFileOutcome::Declined)
        }

        fn touch_stream_health_marker(&self, _journal: &Path, day: &str) -> Result<(), String> {
            self.touched_days.borrow_mut().push(day.to_owned());
            Ok(())
        }

        fn emit_observed(
            &self,
            _journal: &Path,
            _revision: Option<&str>,
            _day: &str,
            _segment: &str,
            _stream: &str,
        ) {
        }

        fn emit_enrichment_ready(
            &self,
            _journal: &Path,
            _revision: Option<&str>,
            _import_id: &str,
            _importer: &str,
            _days: &[String],
            _entries_written: u64,
        ) {
        }

        fn emit_drain(&self, _journal: &Path, _revision: Option<&str>, _day: &str) {}
    }

    /// A wall-clock time on this computer's own zone.
    fn local_time(wall: jiff::civil::DateTime) -> ZonedDateTime {
        solstone_core_time::from_local(&jiff::tz::TimeZone::system(), wall)
            .single()
            .unwrap()
    }

    fn write_test_png(path: &Path, pixel: [u8; 3], time: &ZonedDateTime) {
        let img = DynamicImage::ImageRgb8(ImageBuffer::<Rgb<u8>, _>::from_pixel(4, 4, Rgb(pixel)));
        img.save_with_format(path, ImageFormat::Png).unwrap();
        let file_time = fs::FileTimes::new()
            .set_modified(std::time::SystemTime::try_from(time.timestamp()).unwrap());
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(file_time)
            .unwrap();
    }

    fn write_test_jpeg(path: &Path, pixel: [u8; 3], time: &ZonedDateTime) {
        let img = DynamicImage::ImageRgb8(ImageBuffer::<Rgb<u8>, _>::from_pixel(4, 4, Rgb(pixel)));
        img.save_with_format(path, ImageFormat::Jpeg).unwrap();
        let file_time = fs::FileTimes::new()
            .set_modified(std::time::SystemTime::try_from(time.timestamp()).unwrap());
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(file_time)
            .unwrap();
    }

    #[test]
    fn a_changed_image_during_vision_does_not_store_mismatched_bytes_or_kind() {
        struct ChangingWire<'a>(&'a Path);
        impl WireClient for ChangingWire<'_> {
            fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                fs::write(self.0, b"source changed while the model was running").unwrap();
                Ok(generated("red dialog"))
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let sources = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let path = sources.path().join("Screenshot_20260615-120000.png");
        write_test_png(&path, [20, 30, 40], &time);
        let publication = TestPublication::new();
        let error = import_image(
            &path,
            journal.path(),
            "changed",
            None,
            &publication,
            &ChangingWire(&path),
        )
        .unwrap_err();
        assert!(matches!(error, ImageImportError::Install { .. }));
        let segment = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        assert!(!segment.join("original.screenshot.png").exists());
        assert!(!segment.join(SCREENSHOT_TRANSCRIPT).exists());
        assert!(!segment.join(triage::METADATA_FILENAME).exists());
        assert!(
            !journal
                .path()
                .join("imports/changed/manifest.json")
                .exists()
        );
        assert!(publication.touched_days.borrow().is_empty());
    }

    #[test]
    fn screenshot_reimport_under_another_name_keeps_one_screen_description() {
        use solstone_core_format::content::{
            AdmittedCategory, OfferedTo, file_spec,
            kinds::{indexed_permission, segment_file_permission},
        };
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let source = source_dir.path().join("Screenshot_20260615-120000.png");
        write_test_png(&source, [10, 80, 90], &time);
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let publication = TestPublication::new();
        let first =
            import_image(&source, journal.path(), "first", None, &publication, &wire).unwrap();
        let description = &first.files_created[0];
        let original = description.with_file_name("original.screenshot.png");
        let metadata = description.with_file_name(triage::METADATA_FILENAME);
        assert_eq!(fs::read(&original).unwrap(), fs::read(&source).unwrap());
        let decision = fs::read(&metadata).unwrap();
        let decision_json: Value = serde_json::from_slice(&decision).unwrap();
        assert_eq!(decision_json["kind"], "screen_text");
        assert_eq!(
            decision_json["reasons"],
            serde_json::json!(["aosp_screenshot_name"])
        );
        assert_eq!(
            decision_json["ruleset_version"],
            solstone_core_import::triage::RULESET_VERSION
        );
        assert!(description.ends_with("screenshot_transcript.md"));
        let description_rel = format!(
            "{}/import.image/{}/screenshot_transcript.md",
            first.created_segment.day, first.created_segment.segment
        );
        assert_eq!(
            indexed_permission(
                Some(journal.path()),
                &description_rel,
                AdmittedCategory::Transcripts
            ),
            AdmittedCategory::ScreenText
        );
        assert_eq!(
            segment_file_permission(&description_rel),
            AdmittedCategory::ScreenText
        );
        let original_rel =
            description_rel.replace("screenshot_transcript.md", "original.screenshot.png");
        assert_eq!(
            file_spec(&original_rel).unwrap().offered_to,
            OfferedTo::NONE
        );
        let metadata_rel = description_rel.replace("screenshot_transcript.md", "import_kind.json");
        assert_eq!(
            file_spec(&metadata_rel).unwrap().offered_to,
            OfferedTo::NONE
        );

        let renamed = source_dir.path().join("unmarked.png");
        fs::rename(&source, &renamed).unwrap();
        let second = import_image(
            &renamed,
            journal.path(),
            "second",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(second.files_created, first.files_created);
        assert_eq!(fs::read(&metadata).unwrap(), decision);
        assert!(!description.with_file_name("image_transcript.md").exists());
        assert!(!description.with_file_name("original.png").exists());
    }

    #[test]
    fn an_imported_image_keeps_its_bytes_and_source_time() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let source = source_dir.path().join("photo.png");
        write_test_png(&source, [10, 20, 30], &time);

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let result = import_image(
            &source,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();

        let segment = journal
            .path()
            .join("chronicle")
            .join(&result.created_segment.day)
            .join("import.image")
            .join(&result.created_segment.segment);
        let original = segment.join("original.png");
        assert_eq!(fs::read(&original).unwrap(), fs::read(&source).unwrap());
        assert_eq!(
            fs::metadata(&original).unwrap().modified().unwrap(),
            SystemTime::try_from(time.timestamp()).unwrap()
        );
        assert!(segment.join("image_transcript.md").is_file());
        assert!(
            journal
                .path()
                .join("imports/import-1/manifest.json")
                .is_file()
        );
    }

    #[test]
    fn two_different_images_with_same_mtime_second_take_consecutive_keys_and_preserve_content() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img_a = source_dir.path().join("a.png");
        let img_b = source_dir.path().join("b.png");
        write_test_png(&img_a, [10, 20, 30], &time);
        write_test_png(&img_b, [40, 50, 60], &time);

        let pub_a = TestPublication::new();
        let wire_a = RecordingWire {
            request: RefCell::new(None),
        };
        let res_a =
            import_image(&img_a, journal.path(), "import-1", None, &pub_a, &wire_a).unwrap();
        assert_eq!(res_a.created_segment.segment, "120000_0");
        assert_eq!(res_a.created_segment.day, "20260615");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_a.created_segment.day,
            &res_a.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let seg_a_dir = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        let seg_a_orig = fs::read(seg_a_dir.join("original.png")).unwrap();
        let seg_a_transcript = fs::read(seg_a_dir.join("image_transcript.md")).unwrap();

        let pub_b = TestPublication::new();
        let wire_b = RecordingWire {
            request: RefCell::new(None),
        };
        let res_b =
            import_image(&img_b, journal.path(), "import-2", None, &pub_b, &wire_b).unwrap();
        assert_eq!(res_b.created_segment.segment, "120001_0");
        assert_eq!(res_b.created_segment.day, "20260615");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_b.created_segment.day,
            &res_b.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        assert_eq!(
            fs::read(seg_a_dir.join("original.png")).unwrap(),
            seg_a_orig
        );
        assert_eq!(
            fs::read(seg_a_dir.join("image_transcript.md")).unwrap(),
            seg_a_transcript
        );

        assert_ne!(res_a.files_created, res_b.files_created);

        let manifest_a: Value = serde_json::from_slice(
            &fs::read(journal.path().join("imports/import-1/manifest.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            manifest_a["files_created"],
            serde_json::json!([seg_a_dir
                .join("image_transcript.md")
                .canonicalize()
                .unwrap()
                .display()
                .to_string()])
        );

        let seg_b_dir = journal
            .path()
            .join("chronicle/20260615/import.image/120001_0");
        let manifest_b: Value = serde_json::from_slice(
            &fs::read(journal.path().join("imports/import-2/manifest.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            manifest_b["files_created"],
            serde_json::json!([seg_b_dir
                .join("image_transcript.md")
                .canonicalize()
                .unwrap()
                .display()
                .to_string()])
        );

        assert_eq!(*pub_a.touched_days.borrow(), vec!["20260615"]);
        assert_eq!(*pub_b.touched_days.borrow(), vec!["20260615"]);
    }

    #[test]
    fn three_different_images_take_three_consecutive_keys_and_build_valid_stream_chain() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img_a = source_dir.path().join("a.png");
        let img_b = source_dir.path().join("b.png");
        let img_c = source_dir.path().join("c.png");
        write_test_png(&img_a, [1, 1, 1], &time);
        write_test_png(&img_b, [2, 2, 2], &time);
        write_test_png(&img_c, [3, 3, 3], &time);

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };

        let res_a = import_image(
            &img_a,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_a.created_segment.segment, "120000_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_a.created_segment.day,
            &res_a.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let res_b = import_image(
            &img_b,
            journal.path(),
            "import-2",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_b.created_segment.segment, "120001_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_b.created_segment.day,
            &res_b.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let res_c = import_image(
            &img_c,
            journal.path(),
            "import-3",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_c.created_segment.segment, "120002_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_c.created_segment.day,
            &res_c.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let stream_rec: Value = serde_json::from_slice(
            &fs::read(journal.path().join("streams/import.image.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(stream_rec["seq"], 3);

        let marker_c: Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("chronicle/20260615/import.image/120002_0/stream.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(marker_c["seq"], 3);
        assert_eq!(marker_c["prev_segment"], "120001_0");

        let marker_b: Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("chronicle/20260615/import.image/120001_0/stream.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(marker_b["seq"], 2);
        assert_eq!(marker_b["prev_segment"], "120000_0");

        let marker_a: Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("chronicle/20260615/import.image/120000_0/stream.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(marker_a["seq"], 1);
        assert!(marker_a["prev_segment"].is_null());
    }

    #[test]
    fn same_second_png_then_jpg_creates_two_separate_segments() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img_png = source_dir.path().join("pic.png");
        let img_jpg = source_dir.path().join("pic.jpg");
        write_test_png(&img_png, [100, 100, 100], &time);
        write_test_jpeg(&img_jpg, [100, 100, 100], &time);

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };

        let res_png = import_image(
            &img_png,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_png.created_segment.segment, "120000_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_png.created_segment.day,
            &res_png.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let res_jpg = import_image(
            &img_jpg,
            journal.path(),
            "import-2",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_jpg.created_segment.segment, "120001_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_jpg.created_segment.day,
            &res_jpg.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let seg_1 = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        let seg_2 = journal
            .path()
            .join("chronicle/20260615/import.image/120001_0");

        assert!(seg_1.join("original.png").is_file());
        assert!(!seg_1.join("original.jpg").exists());

        assert!(seg_2.join("original.jpg").is_file());
        assert!(!seg_2.join("original.png").exists());
    }

    #[test]
    fn an_image_lands_at_a_removed_key_and_steps_past_a_removal_in_progress() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img = source_dir.path().join("photo.png");
        write_test_png(&img, [7, 8, 9], &time);
        let img_bytes = fs::read(&img).unwrap();

        // 120000_0 has tombstone.json AND matching original.png: a removal
        // part-way through, so the image steps past it.
        let seg_0 = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        fs::create_dir_all(&seg_0).unwrap();
        fs::write(seg_0.join("tombstone.json"), b"{\"tombstone\":true}").unwrap();
        fs::write(seg_0.join("original.png"), &img_bytes).unwrap();

        // 120001_0 has only tombstone.json: the owner removed it, and what
        // arrives again lands there.
        let seg_1 = journal
            .path()
            .join("chronicle/20260615/import.image/120001_0");
        fs::create_dir_all(&seg_1).unwrap();
        fs::write(seg_1.join("tombstone.json"), b"{\"tombstone\":true}").unwrap();

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };

        let res =
            import_image(&img, journal.path(), "import-1", None, &publication, &wire).unwrap();
        assert_eq!(res.created_segment.segment, "120001_0");
        assert!(!seg_1.join("tombstone.json").exists());
        assert_eq!(fs::read(seg_1.join("original.png")).unwrap(), img_bytes);
        assert!(
            !journal
                .path()
                .join("chronicle/20260615/import.image/120002_0")
                .exists()
        );

        // The removal in progress is untouched.
        assert_eq!(
            fs::read(seg_0.join("tombstone.json")).unwrap(),
            b"{\"tombstone\":true}"
        );
        assert_eq!(fs::read(seg_0.join("original.png")).unwrap(), img_bytes);
    }

    #[test]
    fn same_content_reimport_claims_existing_head_segment_without_creating_new_directory() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img = source_dir.path().join("sample.png");
        write_test_png(&img, [11, 22, 33], &time);

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };

        let res_1 =
            import_image(&img, journal.path(), "import-1", None, &publication, &wire).unwrap();
        assert_eq!(res_1.created_segment.segment, "120000_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_1.created_segment.day,
            &res_1.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let seg_dir = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        let orig_bytes = fs::read(seg_dir.join("original.png")).unwrap();
        let transcript_bytes = fs::read(seg_dir.join("image_transcript.md")).unwrap();

        let res_2 =
            import_image(&img, journal.path(), "import-2", None, &publication, &wire).unwrap();
        assert_eq!(res_2.created_segment.segment, "120000_0");
        assert!(
            !journal
                .path()
                .join("chronicle/20260615/import.image/120001_0")
                .exists()
        );

        assert_eq!(fs::read(seg_dir.join("original.png")).unwrap(), orig_bytes);
        assert_eq!(
            fs::read(seg_dir.join("image_transcript.md")).unwrap(),
            transcript_bytes
        );
    }

    #[test]
    fn retry_after_a_later_import_reuses_its_segment_and_keeps_its_chain_position() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let first_time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let later_time = local_time(jiff::civil::date(2026, 6, 15).at(13, 0, 0, 0));
        let first = source_dir.path().join("first.png");
        let later = source_dir.path().join("later.png");
        write_test_png(&first, [11, 22, 33], &first_time);
        write_test_png(&later, [44, 55, 66], &later_time);

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let bind = |result: &ImageImportResult| {
            solstone_core_segment::advance_unbound_stream(
                journal.path(),
                "import.image",
                &result.created_segment.day,
                &result.created_segment.segment,
                StreamHints::default(),
            )
            .unwrap()
        };

        let first_result = import_image(
            &first,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        let first_advance = bind(&first_result);
        let later_result = import_image(
            &later,
            journal.path(),
            "import-2",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        let later_advance = bind(&later_result);
        assert_eq!((first_advance.seq, later_advance.seq), (1, 2));

        let stream_dir = journal.path().join("chronicle/20260615/import.image");
        let first_marker = fs::read(stream_dir.join("120000_0/stream.json")).unwrap();
        let later_marker = fs::read(stream_dir.join("130000_0/stream.json")).unwrap();

        let retry = import_image(
            &first,
            journal.path(),
            "import-3",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(retry.created_segment.segment, "120000_0");
        assert_eq!(bind(&retry), first_advance);

        let mut segments = fs::read_dir(&stream_dir)
            .unwrap()
            .filter_map(|entry| {
                let entry = entry.unwrap();
                entry
                    .file_type()
                    .unwrap()
                    .is_dir()
                    .then(|| entry.file_name().into_string().unwrap())
            })
            .filter(|name| !name.starts_with('.'))
            .collect::<Vec<_>>();
        segments.sort();
        assert_eq!(segments, ["120000_0", "130000_0"]);
        assert_eq!(
            fs::read(stream_dir.join("120000_0/stream.json")).unwrap(),
            first_marker
        );
        assert_eq!(
            fs::read(stream_dir.join("130000_0/stream.json")).unwrap(),
            later_marker
        );
        let record: Value = serde_json::from_slice(
            &fs::read(journal.path().join("streams/import.image.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(record["seq"], 2);
        assert_eq!(record["last_segment"], "130000_0");
    }

    #[test]
    fn same_bytes_with_different_extensions_do_not_share_segment() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img_jpg = source_dir.path().join("photo.jpg");
        let img_jpeg = source_dir.path().join("photo.jpeg");
        write_test_jpeg(&img_jpg, [55, 66, 77], &time);
        fs::copy(&img_jpg, &img_jpeg).unwrap();
        crate::shared::open_to_set_times(&img_jpeg)
            .unwrap()
            .set_times(
                fs::FileTimes::new()
                    .set_modified(std::time::SystemTime::try_from(time.timestamp()).unwrap()),
            )
            .unwrap();

        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };

        let res_1 = import_image(
            &img_jpg,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_1.created_segment.segment, "120000_0");
        solstone_core_segment::advance_unbound_stream(
            journal.path(),
            "import.image",
            &res_1.created_segment.day,
            &res_1.created_segment.segment,
            StreamHints::default(),
        )
        .unwrap();

        let res_2 = import_image(
            &img_jpeg,
            journal.path(),
            "import-2",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        assert_eq!(res_2.created_segment.segment, "120001_0");

        let seg_0 = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        let seg_1 = journal
            .path()
            .join("chronicle/20260615/import.image/120001_0");

        let seg_0_entries = fs::read_dir(&seg_0)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        assert!(seg_0_entries.contains(&"original.jpg".to_owned()));
        assert!(!seg_0_entries.contains(&"original.jpeg".to_owned()));

        assert!(seg_1.join("original.jpeg").is_file());
    }

    #[test]
    fn corrupt_or_staged_occupants_are_skipped_without_touching_or_creating_candidate() {
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        // Case a: no original.*
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("pic.png");
            write_test_png(&img, [1, 2, 3], &time);

            let seg_0 = journal
                .path()
                .join("chronicle/20260615/import.image/120000_0");
            fs::create_dir_all(&seg_0).unwrap();
            fs::write(seg_0.join("other.txt"), b"hello").unwrap();

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let res = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
            assert_eq!(res.created_segment.segment, "120001_0");
            assert!(seg_0.join("other.txt").is_file());
            assert!(!seg_0.join("original.png").exists());
        }

        // Case b: two original.*
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("pic.png");
            write_test_png(&img, [1, 2, 3], &time);

            let seg_0 = journal
                .path()
                .join("chronicle/20260615/import.image/120000_0");
            fs::create_dir_all(&seg_0).unwrap();
            fs::write(seg_0.join("original.png"), b"one").unwrap();
            fs::write(seg_0.join("original.jpg"), b"two").unwrap();

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let res = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
            assert_eq!(res.created_segment.segment, "120001_0");
            assert_eq!(fs::read(seg_0.join("original.png")).unwrap(), b"one");
            assert_eq!(fs::read(seg_0.join("original.jpg")).unwrap(), b"two");
        }

        // Case c: original.png is a directory
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("pic.png");
            write_test_png(&img, [1, 2, 3], &time);

            let seg_0 = journal
                .path()
                .join("chronicle/20260615/import.image/120000_0");
            fs::create_dir_all(seg_0.join("original.png")).unwrap();

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let res = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
            assert_eq!(res.created_segment.segment, "120001_0");
            assert!(seg_0.join("original.png").is_dir());
        }

        // Case d: sibling .removing_120000_0 with candidate 120000_0 absent
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("pic.png");
            write_test_png(&img, [1, 2, 3], &time);

            let parent = journal.path().join("chronicle/20260615/import.image");
            fs::create_dir_all(&parent).unwrap();
            let staged = parent.join(".removing_120000_0");
            fs::create_dir_all(&staged).unwrap();

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let res = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
            assert_eq!(res.created_segment.segment, "120001_0");
            assert!(!parent.join("120000_0").exists());
            assert!(staged.is_dir());
        }
    }

    #[test]
    fn start_at_day_boundary_overflows_into_error_without_creating_directories() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(23, 59, 59, 0));

        let img = source_dir.path().join("photo.png");
        write_test_png(&img, [99, 99, 99], &time);

        // Occupy 23:59:59 with other content
        let seg = journal
            .path()
            .join("chronicle/20260615/import.image/235959_0");
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join("other.bin"), b"block").unwrap();

        let publ = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let err = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap_err();

        match err {
            ImageImportError::ImageSegmentDayOverflow { day, stream, start } => {
                assert_eq!(day, "20260615");
                assert_eq!(stream, "import.image");
                assert_eq!(start, "2026-06-15T23:59:59");
            }
            other => panic!("expected ImageSegmentDayOverflow, got {other:?}"),
        }

        assert!(!journal.path().join("chronicle/20260616").exists());
    }

    #[test]
    fn probe_limit_exhaustion_returns_collision_error_and_does_not_create_probe_limit_plus_one_key()
    {
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        // Subcase 1: Occupy 0..58 -> claims 59
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("photo.png");
            write_test_png(&img, [5, 5, 5], &time);

            for sec in 0..59 {
                let seg = journal
                    .path()
                    .join(format!("chronicle/20260615/import.image/1200{:02}_0", sec));
                fs::create_dir_all(&seg).unwrap();
                fs::write(seg.join("blocker.dat"), b"block").unwrap();
            }

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let res = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
            assert_eq!(res.created_segment.segment, "120059_0");
        }

        // Subcase 2: Occupy 0..59 -> returns ImageSegmentCollision with attempts 60, no 120100_0
        {
            let journal = tempfile::tempdir().unwrap();
            let source_dir = tempfile::tempdir().unwrap();
            let img = source_dir.path().join("photo.png");
            write_test_png(&img, [5, 5, 5], &time);

            for sec in 0..60 {
                let seg = journal
                    .path()
                    .join(format!("chronicle/20260615/import.image/1200{:02}_0", sec));
                fs::create_dir_all(&seg).unwrap();
                fs::write(seg.join("blocker.dat"), b"block").unwrap();
            }

            let publ = TestPublication::new();
            let wire = RecordingWire {
                request: RefCell::new(None),
            };
            let err =
                import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap_err();

            match err {
                ImageImportError::ImageSegmentCollision {
                    day,
                    stream,
                    start,
                    attempts,
                } => {
                    assert_eq!(day, "20260615");
                    assert_eq!(stream, "import.image");
                    assert_eq!(start, "2026-06-15T12:00:00");
                    assert_eq!(attempts, 60);
                }
                other => panic!("expected ImageSegmentCollision, got {other:?}"),
            }

            assert!(
                !journal
                    .path()
                    .join("chronicle/20260615/import.image/120100_0")
                    .exists()
            );
        }
    }

    #[test]
    fn start_approaching_day_boundary_takes_last_second_of_day_without_overflow() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();

        // 1. Free 23:59:59 taken as 235959_0
        let time_end = local_time(jiff::civil::date(2026, 6, 15).at(23, 59, 59, 0));
        let img_1 = source_dir.path().join("end.png");
        write_test_png(&img_1, [1, 2, 3], &time_end);

        let publ = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let res_1 = import_image(&img_1, journal.path(), "import-1", None, &publ, &wire).unwrap();
        assert_eq!(res_1.created_segment.segment, "235959_0");

        // 2. In clean journal, start at 23:59:30 with 23:59:30..23:59:58 occupied -> takes 235959_0
        let journal_2 = tempfile::tempdir().unwrap();
        let time_30 = local_time(jiff::civil::date(2026, 6, 15).at(23, 59, 30, 0));
        let img_2 = source_dir.path().join("start30.png");
        write_test_png(&img_2, [4, 5, 6], &time_30);

        for sec in 30..59 {
            let seg = journal_2
                .path()
                .join(format!("chronicle/20260615/import.image/2359{:02}_0", sec));
            fs::create_dir_all(&seg).unwrap();
            fs::write(seg.join("block.dat"), b"block").unwrap();
        }

        let res_2 = import_image(&img_2, journal_2.path(), "import-2", None, &publ, &wire).unwrap();
        assert_eq!(res_2.created_segment.segment, "235959_0");
    }

    #[cfg(unix)]
    #[test]
    fn fresh_claim_and_same_content_take_normalize_directory_permissions_and_reject_symlinks() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));

        let img = source_dir.path().join("photo.png");
        write_test_png(&img, [12, 34, 56], &time);
        let img_bytes = fs::read(&img).unwrap();

        // 1. Fresh claim mode 0o700
        let publ = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let res_1 = import_image(&img, journal.path(), "import-1", None, &publ, &wire).unwrap();
        assert_eq!(res_1.created_segment.segment, "120000_0");
        let seg_0 = journal
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        let mode_0 = fs::metadata(&seg_0).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode_0, 0o700);

        // 2. Same-content take with pre-set 0o755 directory ends at 0o700
        let journal_2 = tempfile::tempdir().unwrap();
        let seg_2_0 = journal_2
            .path()
            .join("chronicle/20260615/import.image/120000_0");
        fs::create_dir_all(&seg_2_0).unwrap();
        fs::write(seg_2_0.join("original.png"), &img_bytes).unwrap();
        fs::set_permissions(&seg_2_0, fs::Permissions::from_mode(0o755)).unwrap();

        let res_2 = import_image(&img, journal_2.path(), "import-2", None, &publ, &wire).unwrap();
        assert_eq!(res_2.created_segment.segment, "120000_0");
        let mode_2_0 = fs::metadata(&seg_2_0).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode_2_0, 0o700);

        // 3. Symlink candidate to directory with matching original.png is not written through, import takes next second
        let journal_3 = tempfile::tempdir().unwrap();
        let target_dir = tempfile::tempdir().unwrap();
        fs::write(target_dir.path().join("original.png"), &img_bytes).unwrap();
        let target_entries_before = fs::read_dir(target_dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<Vec<_>>();

        let parent_3 = journal_3.path().join("chronicle/20260615/import.image");
        fs::create_dir_all(&parent_3).unwrap();
        std::os::unix::fs::symlink(target_dir.path(), parent_3.join("120000_0")).unwrap();

        let res_3 = import_image(&img, journal_3.path(), "import-3", None, &publ, &wire).unwrap();
        assert_eq!(res_3.created_segment.segment, "120001_0");

        let target_entries_after = fs::read_dir(target_dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(target_entries_before, target_entries_after);
        assert_eq!(
            fs::read(target_dir.path().join("original.png")).unwrap(),
            img_bytes
        );
    }

    /// A JPEG with an APP1 Exif segment holding:
    /// - Header: 0xFF 0xD8 (SOI), 0xFF 0xE1 (APP1 marker), length (be u16), b"Exif\0\0"
    /// - TIFF header: "II" (little-endian), 0x002A (u16), 0x00000008 (u32 offset to IFD0)
    /// - IFD0 at offset 8:
    ///   - Entry count: 1 (u16)
    ///   - Tag 0x8769 (Exif IFD pointer, LONG, count 1, value offset 26)
    ///   - Next IFD: 0 (u32)
    /// - Exif IFD at offset 26:
    ///   - Entry count: 2 (u16)
    ///   - Tag 0x0132 (ModifyDate, ASCII, count 20, value offset 56): "1999:01:01 00:00:00\0"
    ///   - Tag 0x9003 (DateTimeOriginal, ASCII, count 20, value offset 76): "2026:05:10 14:30:00\0"
    ///   - Next IFD: 0 (u32)
    /// - String values:
    ///   - offset 56: b"1999:01:01 00:00:00\0"
    ///   - offset 76: b"2026:05:10 14:30:00\0"
    /// - Image data: encoded JPEG stream following SOI
    fn jpeg_with_exif_dates(dt_original: &str, mod_date: &str) -> Vec<u8> {
        let pixels = ImageBuffer::from_fn(4, 4, |x, y| {
            Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
        });
        let mut encoded = Vec::new();
        JpegEncoder::new_with_quality(&mut encoded, 80)
            .encode_image(&DynamicImage::ImageRgb8(pixels))
            .unwrap();
        assert_eq!(&encoded[..2], [0xff, 0xd8]);

        let mut tiff = Vec::new();
        tiff.extend_from_slice(&[b'I', b'I', 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00]);

        let exif_ifd_offset = 26u32;
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x8769u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&exif_ifd_offset.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());

        let dt_bytes = format!("{dt_original}\0").into_bytes();
        let mod_bytes = format!("{mod_date}\0").into_bytes();
        let num_entries = 2u16;
        let ifd_len = 2 + (num_entries as usize * 12) + 4;
        let mut string_data_offset = (26 + ifd_len) as u32;

        tiff.extend_from_slice(&num_entries.to_le_bytes());

        // Entry 1: Tag 0x0132 (ModifyDate)
        tiff.extend_from_slice(&0x0132u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&(mod_bytes.len() as u32).to_le_bytes());
        tiff.extend_from_slice(&string_data_offset.to_le_bytes());
        string_data_offset += mod_bytes.len() as u32;

        // Entry 2: Tag 0x9003 (DateTimeOriginal)
        tiff.extend_from_slice(&0x9003u16.to_le_bytes());
        tiff.extend_from_slice(&2u16.to_le_bytes());
        tiff.extend_from_slice(&(dt_bytes.len() as u32).to_le_bytes());
        tiff.extend_from_slice(&string_data_offset.to_le_bytes());

        tiff.extend_from_slice(&0u32.to_le_bytes());

        tiff.extend_from_slice(&mod_bytes);
        tiff.extend_from_slice(&dt_bytes);

        let mut payload = b"Exif\0\0".to_vec();
        payload.extend_from_slice(&tiff);
        let length = u16::try_from(payload.len() + 2).unwrap();
        let mut jpeg = encoded[..2].to_vec();
        jpeg.extend_from_slice(&[0xff, 0xe1]);
        jpeg.extend_from_slice(&length.to_be_bytes());
        jpeg.extend_from_slice(&payload);
        jpeg.extend_from_slice(&encoded[2..]);
        jpeg
    }

    #[test]
    fn exif_photo_preview_size_and_prepare_share_creation_day() {
        let temp = tempfile::tempdir().unwrap();
        let photo_path = temp.path().join("photo.jpg");
        fs::write(
            &photo_path,
            jpeg_with_exif_dates("2026:05:10 14:30:00", "1999:01:01 00:00:00"),
        )
        .unwrap();

        let old_time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_704_067_200);
        let file = std::fs::File::options()
            .write(true)
            .open(&photo_path)
            .unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(old_time))
            .unwrap();

        let preview_res = preview(&photo_path, &TimeZone::UTC, None, None);
        assert_eq!(preview_res.date_range.0, "20260510");
        assert_eq!(preview_res.date_range.1, "20260510");

        let journal_dir = tempfile::tempdir().unwrap();
        let size_res =
            preview_size(&photo_path, journal_dir.path(), &TimeZone::UTC, None, None).unwrap();
        let size_day = &size_res.recordings.iter().next().unwrap().day;
        assert_eq!(size_day, "20260510");

        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let prepared = prepare_image(&photo_path, &wire, &TimeZone::UTC, None, None).unwrap();
        assert_eq!(prepared.day, "20260510");
        assert!(prepared.segment.starts_with("143000"));
    }

    #[cfg(all(test, feature = "full-tests"))]
    struct StoppingWire {
        request: RefCell<Option<GenerateRequest>>,
        stop: solstone_core_import::WorkStop,
    }

    #[cfg(all(test, feature = "full-tests"))]
    impl WireClient for StoppingWire {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.request.replace(Some(request.clone()));
            self.stop.request();
            Ok(generated("secret description"))
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn files_named(root: &Path, name: &str) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(directory) = pending.pop() {
            let Ok(entries) = fs::read_dir(&directory) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.file_name().is_some_and(|item| item == name) {
                    found.push(path);
                }
            }
        }
        found.sort();
        found
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_stopped_vision_call_discards_the_description_and_installs_nothing() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let source = source_dir.path().join("photo.png");
        write_test_png(&source, [10, 20, 30], &time);
        let source_bytes = fs::read(&source).unwrap();
        let stop = solstone_core_import::WorkStop::new();
        let _guard = solstone_core_import::WorkStopGuard::install(&stop);
        let wire = StoppingWire {
            request: RefCell::new(None),
            stop: stop.clone(),
        };
        let zone = solstone_core_journal_config::owner_zone(journal.path());
        let selected =
            jiff::Timestamp::try_from(fs::metadata(&source).unwrap().modified().unwrap())
                .unwrap()
                .to_zoned_datetime(zone.clone())
                .strftime("%Y%m%d_%H%M%S")
                .to_string();
        let prepared = prepare_image(&source, &wire, &zone, Some(&selected), None).unwrap();
        assert!(matches!(
            prepared.description,
            DescriptionOutcome::Unavailable { ref reason } if reason == "generate cancelled"
        ));
        assert!(wire.request.borrow().is_some());
        let publication = TestPublication::new();
        let error =
            install_and_publish_image(&prepared, journal.path(), "import-1", &publication, None)
                .unwrap_err();
        assert!(matches!(error, ImageImportError::Stopped));
        assert_eq!(error.to_string(), "import stopped");
        assert!(publication.touched_days.borrow().is_empty());
        assert_eq!(fs::read(&source).unwrap(), source_bytes);
        assert!(files_named(journal.path(), "original.png").is_empty());
        assert!(files_named(journal.path(), "image_transcript.md").is_empty());
        assert!(
            !journal
                .path()
                .join("imports/import-1/manifest.json")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn an_already_stopped_image_does_not_call_the_model() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let source = source_dir.path().join("photo.png");
        write_test_png(&source, [10, 20, 30], &time);
        let stop = solstone_core_import::WorkStop::new();
        stop.request();
        let _guard = solstone_core_import::WorkStopGuard::install(&stop);
        let wire = StoppingWire {
            request: RefCell::new(None),
            stop: stop.clone(),
        };
        let publication = TestPublication::new();
        let error = import_image(
            &source,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap_err();
        assert!(matches!(error, ImageImportError::Stopped));
        assert_eq!(error.to_string(), "import stopped");
        assert!(wire.request.borrow().is_none());
        assert!(publication.touched_days.borrow().is_empty());
        assert!(files_named(journal.path(), "original.png").is_empty());
        assert!(
            !journal
                .path()
                .join("imports/import-1/manifest.json")
                .exists()
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_stopped_second_image_keeps_the_admitted_original() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        let time = local_time(jiff::civil::date(2026, 6, 15).at(12, 0, 0, 0));
        let first = source_dir.path().join("first.png");
        let second = source_dir.path().join("second.png");
        write_test_png(&first, [10, 20, 30], &time);
        write_test_png(&second, [40, 50, 60], &time);
        let first_bytes = fs::read(&first).unwrap();
        let publication = TestPublication::new();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let admitted = import_image(
            &first,
            journal.path(),
            "import-1",
            None,
            &publication,
            &wire,
        )
        .unwrap();
        let original = journal
            .path()
            .join("chronicle")
            .join(&admitted.created_segment.day)
            .join("import.image")
            .join(&admitted.created_segment.segment)
            .join("original.png");
        let transcript = original.with_file_name("image_transcript.md");
        let manifest = journal.path().join("imports/import-1/manifest.json");
        let kept_original = fs::read(&original).unwrap();
        let kept_transcript = fs::read(&transcript).unwrap();
        let kept_manifest = fs::read(&manifest).unwrap();
        assert_eq!(kept_original, first_bytes);

        let stop = solstone_core_import::WorkStop::new();
        let _guard = solstone_core_import::WorkStopGuard::install(&stop);
        let stopping = StoppingWire {
            request: RefCell::new(None),
            stop: stop.clone(),
        };
        let stopped_publication = TestPublication::new();
        let error = import_image(
            &second,
            journal.path(),
            "import-2",
            None,
            &stopped_publication,
            &stopping,
        )
        .unwrap_err();
        assert!(matches!(error, ImageImportError::Stopped));
        assert_eq!(error.to_string(), "import stopped");
        assert!(stopping.request.borrow().is_some());
        assert!(stopped_publication.touched_days.borrow().is_empty());
        assert_eq!(fs::read(&original).unwrap(), kept_original);
        assert_eq!(fs::read(&transcript).unwrap(), kept_transcript);
        assert_eq!(fs::read(&manifest).unwrap(), kept_manifest);
        assert_eq!(files_named(journal.path(), "original.png"), vec![original]);
        assert!(
            !journal
                .path()
                .join("imports/import-2/manifest.json")
                .exists()
        );
        assert!(!transcript.to_string_lossy().contains("secret description"));
        assert!(!String::from_utf8_lossy(&kept_transcript).contains("secret description"));
    }

    #[test]
    fn photo_keeps_capture_zone_ignores_filename_and_writes_caption_and_meta() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        // Conflicting filename date (2019-03-04) + Tokyo capture time during US DST spring-forward gap
        // (2026-03-08 02:30:00 +09:00, which does not exist in America/Denver).
        let source = source_dir.path().join("20190304_120000.jpg");
        let mut base = Vec::new();
        JpegEncoder::new_with_quality(&mut base, 80)
            .encode_image(&DynamicImage::ImageRgb8(ImageBuffer::from_pixel(
                8,
                8,
                Rgb([40, 80, 120]),
            )))
            .unwrap();
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II*\0");
        tiff.extend_from_slice(&8u32.to_le_bytes());
        tiff.extend_from_slice(&1u16.to_le_bytes());
        tiff.extend_from_slice(&0x8769u16.to_le_bytes());
        tiff.extend_from_slice(&4u16.to_le_bytes());
        tiff.extend_from_slice(&1u32.to_le_bytes());
        tiff.extend_from_slice(&26u32.to_le_bytes());
        tiff.extend_from_slice(&0u32.to_le_bytes());
        let dt = b"2026:03:08 02:30:00\0";
        let off = b"+09:00\0";
        let val_start = 26 + 2 + 2 * 12 + 4;
        tiff.extend_from_slice(&2u16.to_le_bytes());
        for (tag, len, ptr) in [
            (0x9003u16, dt.len() as u32, val_start as u32),
            (0x9011u16, off.len() as u32, (val_start + dt.len()) as u32),
        ] {
            tiff.extend_from_slice(&tag.to_le_bytes());
            tiff.extend_from_slice(&2u16.to_le_bytes());
            tiff.extend_from_slice(&len.to_le_bytes());
            tiff.extend_from_slice(&ptr.to_le_bytes());
        }
        tiff.extend_from_slice(&0u32.to_le_bytes());
        tiff.extend_from_slice(dt);
        tiff.extend_from_slice(off);
        let mut payload = b"Exif\0\0".to_vec();
        payload.extend_from_slice(&tiff);
        let len = u16::try_from(payload.len() + 2).unwrap();
        let mut jpeg = base[..2].to_vec();
        jpeg.extend_from_slice(&[0xFF, 0xE1]);
        jpeg.extend_from_slice(&len.to_be_bytes());
        jpeg.extend_from_slice(&payload);
        jpeg.extend_from_slice(&base[2..]);
        fs::write(&source, &jpeg).unwrap();

        let denver = solstone_core_time::zone("America/Denver").unwrap();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let prepared = prepare_manual_image_with_options(
            &source,
            &wire,
            &denver,
            None,
            Some("20261119_100000"),
            ImageImportOptions {
                caption: Some("late night shinjuku".to_owned()),
                client_captured_at: None,
                original_filename: Some("20190304_120000.jpg".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(prepared.day, "20260308");
        assert_eq!(prepared.segment, "023000_0");
        assert_eq!(prepared.time_source, PhotoTimeSource::Capture);
        assert_eq!(prepared.utc_offset_seconds, Some(32400));

        let publication = TestPublication::new();
        let result = install_and_publish_image(
            &prepared,
            journal.path(),
            "import-tokyo",
            &publication,
            None,
        )
        .unwrap();
        assert_eq!(result.created_segment.day, "20260308");
        assert_eq!(result.created_segment.segment, "023000_0");
        let seg_dir = journal
            .path()
            .join("chronicle/20260308/import.image/023000_0");
        let meta: serde_json::Value =
            serde_json::from_slice(&fs::read(seg_dir.join("image_meta.json")).unwrap()).unwrap();
        assert_eq!(meta["time_source"], "capture");
        assert_eq!(meta["utc_offset_seconds"], 32400);
        assert_eq!(meta["caption"], "late night shinjuku");
        let transcript = fs::read_to_string(&result.files_created[0]).unwrap();
        let cap_pos = transcript
            .find("**Caption:**\nlate night shinjuku")
            .unwrap();
        let model_pos = transcript.find("> [image description").unwrap();
        assert!(cap_pos < model_pos);
    }

    #[test]
    fn metadata_free_photo_records_upload_fallback_in_image_meta() {
        let journal = tempfile::tempdir().unwrap();
        let source_dir = tempfile::tempdir().unwrap();
        // Filename date must NOT date a photo.
        let source = source_dir.path().join("20190304_120000.png");
        fs::write(&source, png_bytes()).unwrap();
        let wire = RecordingWire {
            request: RefCell::new(None),
        };
        let prepared = prepare_manual_image(
            &source,
            &wire,
            &TimeZone::UTC,
            None,
            Some("20261119_101500"),
        )
        .unwrap();
        assert_eq!(prepared.day, "20261119");
        assert_eq!(prepared.segment, "101500_0");
        assert_eq!(prepared.time_source, PhotoTimeSource::UploadFallback);
        assert_eq!(prepared.utc_offset_seconds, None);

        let publication = TestPublication::new();
        install_and_publish_image(&prepared, journal.path(), "import-fb", &publication, None)
            .unwrap();
        let meta: serde_json::Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("chronicle/20261119/import.image/101500_0/image_meta.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(meta["time_source"], "upload_fallback");
        assert!(meta.get("utc_offset_seconds").is_none());
    }

    struct SequenceWire {
        responses: RefCell<std::collections::VecDeque<Result<GenerateResponse, ClientError>>>,
    }

    impl SequenceWire {
        fn new(responses: Vec<Result<GenerateResponse, ClientError>>) -> Self {
            Self {
                responses: RefCell::new(responses.into()),
            }
        }
    }

    impl WireClient for SequenceWire {
        fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.responses
                .borrow_mut()
                .pop_front()
                .expect("expected mock vision response")
        }
    }

    struct MockPhotoFaceDetector {
        encoder: solstone_core_entity::faceprints::Encoder,
        faces: Vec<solstone_core_entity::faceprints::photo_match::PhotoFaceCandidate>,
    }

    impl crate::photo_faces::PhotoFaceDetector for MockPhotoFaceDetector {
        fn detect_photo(
            &self,
            _image_path: &Path,
            _journal: Option<&Path>,
            with_crops: bool,
        ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
        {
            let faces = self
                .faces
                .iter()
                .map(|f| {
                    let mut c = f.clone();
                    if !with_crops {
                        c.crop_jpeg = None;
                    }
                    c
                })
                .collect();
            Ok(crate::photo_faces::DetectedPhotoFaces {
                encoder: self.encoder.clone(),
                width: 640,
                height: 480,
                faces,
            })
        }
    }

    fn distinct_jpeg(seed: u8) -> Vec<u8> {
        let pixels = ImageBuffer::from_fn(64, 48, |x, y| {
            Rgb([
                ((x as u8).wrapping_add(seed)),
                ((y as u8).wrapping_mul(3).wrapping_add(seed)),
                seed.wrapping_mul(17),
            ])
        });
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, 85)
            .encode_image(&DynamicImage::ImageRgb8(pixels))
            .unwrap();
        out
    }

    fn unit_face_vec(dim: usize) -> Vec<f32> {
        let mut v = vec![0.0_f32; solstone_core_entity::faceprints::WIDTH];
        v[dim] = 1.0;
        v
    }

    fn seed_meeting_person_with_looks(
        journal: &Path,
        entity_id: &str,
        name: &str,
        dim: usize,
        looks: usize,
    ) -> solstone_core_entity::faceprints::Encoder {
        use solstone_core_entity::faceprints::{self, Encoder, Face, FaceKey, Metadata, Source};
        use std::collections::{BTreeMap, BTreeSet};

        let folder = entity_id.to_owned();
        let ent_dir = journal.join("entities").join(&folder);
        fs::create_dir_all(&ent_dir).unwrap();
        let entity_json = serde_json::json!({
            "id": entity_id,
            "name": name,
            "type": "Person",
        });
        fs::write(
            ent_dir.join("entity.json"),
            serde_json::to_vec(&entity_json).unwrap(),
        )
        .unwrap();

        let encoder = Encoder {
            id: "opencv-sface-2021dec".to_owned(),
            sha256: "test-sface-sha256".to_owned(),
            width: faceprints::WIDTH,
        };
        let mut desired: BTreeMap<String, Vec<Face>> = BTreeMap::new();
        let mut meeting_faces = Vec::new();
        for i in 0..looks {
            let mut emb = unit_face_vec(dim);
            emb[20 + i] = 0.42; // distinct looks across segments (cos < 0.93) while staying in consensus
            let norm = emb.iter().map(|x| x * x).sum::<f32>().sqrt();
            for x in &mut emb {
                *x /= norm;
            }
            let day = format!("202611{:02}", 10 + i);
            let seg_dir = journal
                .join("chronicle")
                .join(&day)
                .join("screen")
                .join("100000_300");
            fs::create_dir_all(&seg_dir).unwrap();
            let prefix = faceprints::accumulation::source_prefix("screen.webm");
            let crops_dir = seg_dir.join(format!("{prefix}-crops"));
            fs::create_dir_all(&crops_dir).unwrap();
            let crop_name = format!("0-{i}-meeting.jpg");
            fs::write(crops_dir.join(&crop_name), distinct_jpeg(i as u8)).unwrap();
            let key = FaceKey {
                day: day.clone(),
                stream: "screen".to_owned(),
                stream_layout: "named".to_owned(),
                segment_key: "100000_300".to_owned(),
                source_name: "screen.webm".to_owned(),
                frame_id: i as u64,
                face_idx: 0,
            };
            meeting_faces.push(Face {
                embedding: emb,
                metadata: Metadata {
                    schema_version: 1,
                    key,
                    activities: BTreeSet::from([format!("[\"work\",\"{day}\",\"act-{i}\"]")]),
                    source: Source::Anchored,
                    label_text: Some(name.to_owned()),
                    quality: 0.70,
                    det_score: 0.95,
                    face_w: 80.0,
                    category: "meeting".to_owned(),
                    crop: Some(format!("{prefix}-crops/{crop_name}")),
                    added_at: "2026-11-10T10:00:00Z".to_owned(),
                    rejected: false,
                },
            });
        }
        desired.insert(entity_id.to_owned(), meeting_faces);
        faceprints::reconcile(
            journal,
            "[\"work\",\"20261110\",\"act-0\"]",
            &encoder,
            &desired,
        )
        .unwrap();
        encoder
    }

    #[test]
    fn photo_observations_pass_all_four_closure_tests_and_preserve_same_second_capture() {
        use solstone_core_segment::photo_observation::{
            PhotoObservationResolution, TextAttribution, resolve_photo_observation,
        };

        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let p1 = src_dir.path().join("burst_1.jpg");
        let p2 = src_dir.path().join("burst_2.jpg");
        let p3 = src_dir.path().join("undated_noise.jpg");
        fs::write(&p1, distinct_jpeg(1)).unwrap();
        fs::write(&p2, distinct_jpeg(2)).unwrap();
        fs::write(&p3, distinct_jpeg(3)).unwrap();

        let wire = SequenceWire::new(vec![
            Ok(generated(
                r#"{"description":"Two people standing by a trailhead sign.","visible_text":"SOUTH MESA TRAIL 7,200 FT","belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"Close-up of a handwritten coffee menu on a chalkboard.","visible_text":"ESPRESSO $4 / CORTADO $5","belonging_class":"reference_to_remember"}"#,
            )),
            Ok(generated(
                r#"{"description":"Dark blurry inside of a coat pocket.","visible_text":null,"belonging_class":"noise_or_accidental"}"#,
            )),
            Ok(generated(
                r#"{"description":"Dark blurry inside of a coat pocket.","visible_text":null,"belonging_class":"noise_or_accidental"}"#,
            )),
        ]);
        let publication = TestPublication::new();

        // Closure 1 & 2: Two distinct photos captured in the EXACT SAME SECOND with offset,
        // plus one metadata-free hand-shared noise photo (must STILL be kept!).
        let prep1 = prepare_manual_image_with_options(
            &p1,
            &wire,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                caption: Some("Early hike".to_owned()),
                client_captured_at: Some("2026-11-19T12:00:00-07:00".to_owned()),
                original_filename: Some("IMG_1001.JPG".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let prep2 = prepare_manual_image_with_options(
            &p2,
            &wire,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                caption: Some("Coffee stop".to_owned()),
                client_captured_at: Some("2026-11-19T12:00:00-07:00".to_owned()),
                original_filename: Some("IMG_1002.JPG".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let prep3 = prepare_manual_image(&p3, &wire, &TimeZone::UTC, None, Some("20261119_153000"))
            .unwrap();

        let res1 =
            install_and_publish_image(&prep1, journal.path(), "imp-burst-1", &publication, None)
                .unwrap();
        let res2 =
            install_and_publish_image(&prep2, journal.path(), "imp-burst-2", &publication, None)
                .unwrap();
        let res3 =
            install_and_publish_image(&prep3, journal.path(), "imp-noise-3", &publication, None)
                .unwrap();

        let obs1 = res1.observation.expect("photo 1 observation");
        let obs2 = res2.observation.expect("photo 2 observation");
        let obs3 = res3.observation.expect("hand-shared noise photo kept");

        // Same-second collision yields distinct segment coordinates while BOTH preserve true capture instant!
        assert_eq!(obs1.source.segment, "120000_0");
        assert_eq!(obs2.source.segment, "120001_0");
        assert_ne!(obs1.source.source_sha256, obs2.source.source_sha256);
        assert_eq!(
            obs1.time.captured_at.as_deref(),
            Some("2026-11-19T12:00:00-07:00")
        );
        assert_eq!(
            obs2.time.captured_at.as_deref(),
            Some("2026-11-19T12:00:00-07:00")
        );
        assert_eq!(obs1.time.utc_offset_seconds, Some(-25200));
        assert_eq!(obs2.time.utc_offset_seconds, Some(-25200));
        assert_eq!(obs1.time.precision, PhotoTimePrecision::Second);
        assert_eq!(obs1.time.provenance, PhotoTimeProvenance::ClientCapturedAt);
        assert_eq!(obs1.time.time_source, "capture");

        // Attribution separation: owner caption, model visual description, model visible text.
        assert_eq!(
            obs1.owner_caption,
            Some(AttributedText {
                text: "Early hike".to_owned(),
                attribution: TextAttribution::Owner
            })
        );
        assert_eq!(
            obs1.description,
            Some(AttributedText {
                text: "Two people standing by a trailhead sign.".to_owned(),
                attribution: TextAttribution::Model
            })
        );
        assert_eq!(
            obs1.visible_text,
            Some(AttributedText {
                text: "SOUTH MESA TRAIL 7,200 FT".to_owned(),
                attribution: TextAttribution::Model
            })
        );
        assert_eq!(obs1.belonging_class, Some(BelongingClass::LivedMoment));
        assert_eq!(
            obs2.belonging_class,
            Some(BelongingClass::ReferenceToRemember)
        );
        // Transcript contains all three separated for single-pass sense_static consumption.
        let md1 = fs::read_to_string(&res1.files_created[0]).unwrap();
        assert!(md1.contains("**Caption:**\nEarly hike"));
        assert!(md1.contains("> [image description — model-derived]"));
        assert!(md1.contains("> [visible text — model-derived]"));
        assert!(md1.contains("SOUTH MESA TRAIL"));

        // Hand-shared noise photo is kept with upload_fallback provenance and NoiseOrAccidental class.
        assert_eq!(
            obs3.belonging_class,
            Some(BelongingClass::NoiseOrAccidental)
        );
        assert_eq!(obs3.time.time_source, "upload_fallback");
        assert_eq!(obs3.time.captured_at, None);
        assert_eq!(obs3.time.precision, PhotoTimePrecision::Unknown);
        assert_eq!(obs3.time.provenance, PhotoTimeProvenance::UploadFallback);

        // LibraryMetadata provenance option must NOT override UploadFallback when no capture timestamp exists.
        let prep_lib_fallback = prepare_manual_image_with_options(
            &p3,
            &wire,
            &TimeZone::UTC,
            None,
            Some("20261119_153500"),
            ImageImportOptions {
                time_provenance: Some(PhotoTimeProvenance::LibraryMetadata),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            prep_lib_fallback.time_source,
            PhotoTimeSource::UploadFallback
        );
        assert_eq!(
            prep_lib_fallback.time_provenance,
            PhotoTimeProvenance::UploadFallback
        );

        // Closure 4: Downstream resolution lifecycle (live -> trash -> restore -> replace).
        let ref1 = obs1.reference();
        assert_eq!(
            resolve_photo_observation(journal.path(), &ref1),
            PhotoObservationResolution::Resolved(Box::new(obs1.clone()))
        );
        let seg1_dir = journal
            .path()
            .join("chronicle/20261119/import.image/120000_0");
        fs::write(
            seg1_dir.join("tombstone.json"),
            r#"{"trashed_at":"2026-11-20T00:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(
            resolve_photo_observation(journal.path(), &ref1),
            PhotoObservationResolution::NotFound
        );
        fs::remove_file(seg1_dir.join("tombstone.json")).unwrap();
        assert_eq!(
            resolve_photo_observation(journal.path(), &ref1),
            PhotoObservationResolution::Resolved(Box::new(obs1))
        );
        fs::write(seg1_dir.join("original.jpg"), distinct_jpeg(99)).unwrap();
        assert_eq!(
            resolve_photo_observation(journal.path(), &ref1),
            PhotoObservationResolution::Replaced
        );
    }

    #[test]
    fn failure_states_are_distinct_and_transient_failure_retries_while_pixels_exist() {
        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let p = src_dir.path().join("sunset.jpg");
        fs::write(&p, distinct_jpeg(42)).unwrap();

        // 1. Thinking off (`NoEngineConfigured`) vs transient failure (`retryable: true`) vs non-retryable.
        let thinking_off =
            interpret_generate_vision(Ok(refused(RefusalReason::NoEngineConfigured)));
        assert_eq!(thinking_off.state(), PhotoObservationState::ThinkingOff);

        let transient = interpret_generate_vision(Ok(GenerateResponse::Refused(RefusedResponse {
            id: None,
            reason: RefusalReason::Unknown,
            reason_code: None,
            retryable: true,
            blocking: false,
            reset_at_ms: None,
            provider: None,
            detail: "rate limited".to_owned(),
        })));
        assert_eq!(transient.state(), PhotoObservationState::TransientFailure);

        let unavailable =
            interpret_generate_vision(Ok(refused(RefusalReason::SchemaValidationFailed)));
        assert_eq!(
            unavailable.state(),
            PhotoObservationState::AnalysisUnavailable
        );

        // 2. Import with transient failure -> retry succeeds and bumps observation_revision.
        let wire = SequenceWire::new(vec![
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::AttestationStale,
                reason_code: None,
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "temporary hiccup".to_owned(),
            })),
            Ok(generated(
                r#"{"description":"Orange sky over the Flatirons at dusk.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
        ]);
        let prep = prepare_manual_image_with_options(
            &p,
            &wire,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                caption: Some("Evening view".to_owned()),
                client_captured_at: Some("2026-11-19T17:45:00-07:00".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let publication = TestPublication::new();
        let installed =
            install_and_publish_image(&prep, journal.path(), "imp-retry", &publication, None)
                .unwrap();
        let obs_v1 = installed.observation.unwrap();
        assert_eq!(obs_v1.state, PhotoObservationState::TransientFailure);
        assert_eq!(obs_v1.observation_revision, 1);
        assert_eq!(obs_v1.retry_count, 0);

        let retried = retry_photo_observation(
            journal.path(),
            "20261119",
            "import.image",
            &obs_v1.source.segment,
            &wire,
            &crate::photo_faces::SystemPhotoFaceDetector,
        )
        .unwrap()
        .unwrap();
        assert!(retried.retried);
        assert_eq!(retried.observation.state, PhotoObservationState::Ready);
        assert_eq!(retried.observation.observation_revision, 2);
        assert_eq!(retried.observation.retry_count, 1);
        assert_eq!(
            retried
                .observation
                .owner_caption
                .as_ref()
                .map(|c| c.text.as_str()),
            Some("Evening view")
        );
        assert_eq!(
            retried
                .observation
                .description
                .as_ref()
                .map(|d| d.text.as_str()),
            Some("Orange sky over the Flatirons at dusk.")
        );
        assert_eq!(
            retried.observation.belonging_class,
            Some(BelongingClass::LivedMoment)
        );
    }

    #[test]
    fn a_photo_face_pass_reads_the_people_once_before_detecting_and_once_to_match_and_record() {
        use solstone_core_entity::faceprints::{self, photo_match};
        use solstone_core_entity::test_instrumentation as counters;

        let journal = tempfile::tempdir().unwrap();
        let encoder = seed_meeting_person_with_looks(journal.path(), "ent-alice", "Alice", 1, 3);
        let (day, segment) = ("20261119", "140000_300");
        let segment_dir = journal
            .path()
            .join("chronicle")
            .join(day)
            .join(IMPORT_STREAM)
            .join(segment);
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(segment_dir.join("portrait.jpg"), distinct_jpeg(7)).unwrap();
        let detector = MockPhotoFaceDetector {
            encoder,
            faces: vec![photo_match::PhotoFaceCandidate {
                face_idx: 0,
                bbox: [100.0, 80.0, 96.0, 96.0],
                det_score: 0.96,
                sharpness: 380.0,
                quality: 0.92,
                embedding: unit_face_vec(1),
                crop_jpeg: Some(distinct_jpeg(55)),
            }],
        };

        counters::reset_test_counters();
        let outcome = crate::photo_faces::apply_photo_face_pass(
            journal.path(),
            &segment_dir,
            day,
            IMPORT_STREAM,
            segment,
            "portrait.jpg",
            &detector,
        )
        .unwrap();

        assert!(outcome.checked);
        assert_eq!(outcome.links.len(), 1);
        assert_eq!(outcome.links[0].entity_id, "ent-alice");
        assert_eq!(counters::entities_dir_listing_count(), 2);
        // The match is recorded on Alice, beside her three meeting looks.
        let archive = faceprints::load(journal.path(), "ent-alice")
            .unwrap()
            .0
            .unwrap();
        assert_eq!(archive.faces.len(), 4);
    }

    #[test]
    fn photo_face_pass_honors_flags_links_profile_pics_without_altering_meeting_thresholds_and_query_is_side_effect_free()
     {
        use solstone_core_entity::faceprints::{self, Source, panel, photo_match};

        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let photo_path = src_dir.path().join("portrait.jpg");
        fs::write(&photo_path, distinct_jpeg(7)).unwrap();

        // Seed Alice with 3 meeting looks -> State::Possible (below SUGGESTED_LOOKS=5).
        let encoder = seed_meeting_person_with_looks(journal.path(), "ent-alice", "Alice", 1, 3);
        let detector = MockPhotoFaceDetector {
            encoder,
            faces: vec![photo_match::PhotoFaceCandidate {
                face_idx: 0,
                bbox: [100.0, 80.0, 96.0, 96.0],
                det_score: 0.96,
                sharpness: 380.0,
                quality: 0.92,
                embedding: unit_face_vec(1),
                crop_jpeg: Some(distinct_jpeg(55)),
            }],
        };

        // 1. Side-effect-free query matches Alice without touching entities or disk.
        let before_archive = faceprints::load(journal.path(), "ent-alice")
            .unwrap()
            .0
            .unwrap();
        let query_matches = crate::photo_faces::query_photo_faces_against_journal(
            journal.path(),
            &photo_path,
            &detector,
        )
        .unwrap();
        assert_eq!(query_matches.len(), 1);
        assert_eq!(query_matches[0].entity_id, "ent-alice");
        assert!(query_matches[0].similarity >= photo_match::PHOTO_MATCH_COSINE_MIN);
        let after_query_archive = faceprints::load(journal.path(), "ent-alice")
            .unwrap()
            .0
            .unwrap();
        assert_eq!(before_archive, after_query_archive);

        // 2. Explicit faces.photo_match_enabled: false (while faces.enabled is true)
        // disables BOTH side-effect-free selection queries and the photo face pass.
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"faces":{"enabled":true,"photo_match_enabled":false}}"#,
        )
        .unwrap();
        assert!(
            crate::photo_faces::query_photo_faces_against_journal(
                journal.path(),
                &photo_path,
                &detector,
            )
            .unwrap()
            .is_empty()
        );
        let batch_off = crate::photo_faces::query_photo_faces_batch_against_journal(
            journal.path(),
            std::slice::from_ref(&photo_path),
            &detector,
        )
        .unwrap();
        assert_eq!(batch_off.len(), 1);
        assert!(batch_off[0].1.is_empty());

        let wire = SequenceWire::new(vec![
            Ok(generated(
                r#"{"description":"Alice smiling outdoors.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
            Ok(generated(
                r#"{"description":"Alice smiling outdoors.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
        ]);
        let publication = TestPublication::new();
        let prep_off = prepare_manual_image_with_options(
            &photo_path,
            &wire,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-19T14:00:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let res_off = install_photo_in_stream_with_faces(
            &prep_off,
            journal.path(),
            IMPORT_STREAM,
            prep_off.timestamp.datetime(),
            &publication,
            None,
            None,
            &detector,
        )
        .unwrap();
        let obs_off = res_off.observation.unwrap();
        assert!(!obs_off.faces_checked);
        assert!(obs_off.faces.is_empty());
        assert_eq!(
            faceprints::load(journal.path(), "ent-alice")
                .unwrap()
                .0
                .unwrap()
                .faces
                .len(),
            3
        );

        // 3. Default config (photo_match_enabled absent -> ON by default on desktop) links Alice & adds photo tile!
        fs::write(journal.path().join("config/journal.json"), r#"{}"#).unwrap();
        let photo_path_2 = src_dir.path().join("portrait2.jpg");
        fs::write(&photo_path_2, distinct_jpeg(8)).unwrap();
        let prep_on = prepare_manual_image_with_options(
            &photo_path_2,
            &wire,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-19T14:05:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let res_on = install_photo_in_stream_with_faces(
            &prep_on,
            journal.path(),
            IMPORT_STREAM,
            prep_on.timestamp.datetime(),
            &publication,
            None,
            None,
            &detector,
        )
        .unwrap();
        let obs_on = res_on.observation.unwrap();
        assert!(obs_on.faces_checked);
        assert_eq!(obs_on.faces.len(), 1);
        assert_eq!(obs_on.faces[0].entity_id, "ent-alice");
        assert!(obs_on.faces[0].crop.is_some());

        // Check Alice's panel: stays Possible (3 meeting looks, NOT promoted to Suggested),
        // includes the new Source::Photo face as a candidate profile pic, and auto-default stays None!
        let (archive, state) = faceprints::load(journal.path(), "ent-alice").unwrap();
        let archive = archive.unwrap();
        assert_eq!(archive.faces.len(), 4);
        assert!(
            archive
                .faces
                .iter()
                .any(|f| f.metadata.source == Source::Photo)
        );
        let p = panel::panel(
            &archive.faces,
            &state,
            false,
            None,
            None,
            panel::OwnerBootstrap::MeetingsOnly,
        );
        assert_eq!(p.state, panel::State::Possible);
        assert_eq!(p.looks, 3);
        assert_eq!(p.default, None);
        let photo_key = archive
            .faces
            .iter()
            .find(|f| f.metadata.source == Source::Photo)
            .unwrap()
            .metadata
            .key
            .clone();
        assert!(p.faces.contains(&photo_key));

        // Choosing the photo face confirms it as Alice's profile pic!
        faceprints::choose(journal.path(), "ent-alice", &photo_key).unwrap();
        let confirmed = faceprints::confirmed_photo(journal.path(), "ent-alice").unwrap();
        assert_eq!(confirmed, Some(distinct_jpeg(55)));
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_seeded_photo_pass_unlocks_owner_possible_panel_and_hides_on_glow_removal() {
        use solstone_core_entity::faceprints::{self, Encoder, Source, panel, photo_match};

        let journal = tempfile::tempdir().unwrap();
        let owner_dir = journal.path().join("entities/ent-owner");
        fs::create_dir_all(&owner_dir).unwrap();
        fs::write(
            owner_dir.join("entity.json"),
            r#"{"id":"ent-owner","name":"Owner","type":"Person","is_principal":true}"#,
        )
        .unwrap();

        let encoder = Encoder {
            id: "sface-test".to_owned(),
            sha256: "b".repeat(64),
            width: faceprints::WIDTH,
        };
        let glow_frame =
            solstone_core_segment::glow::fixture_camera(journal.path(), "front", b"selfie-bytes");
        faceprints::glow::record(
            journal.path(),
            &glow_frame,
            true,
            encoder.clone(),
            &[photo_match::PhotoFaceCandidate {
                face_idx: 0,
                bbox: [20.0, 20.0, 80.0, 80.0],
                det_score: 0.96,
                sharpness: 300.0,
                quality: 0.9,
                embedding: unit_face_vec(0),
                crop_jpeg: None,
            }],
        )
        .unwrap();

        let day = "20261120";
        let segment = "150000_0";
        let seg_dir = journal
            .path()
            .join("chronicle")
            .join(day)
            .join(IMPORT_STREAM)
            .join(segment);
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(seg_dir.join("portrait.jpg"), distinct_jpeg(9)).unwrap();

        let detector = MockPhotoFaceDetector {
            encoder: encoder.clone(),
            faces: vec![photo_match::PhotoFaceCandidate {
                face_idx: 0,
                bbox: [80.0, 60.0, 96.0, 96.0],
                det_score: 0.95,
                sharpness: 350.0,
                quality: 0.88,
                embedding: unit_face_vec(0),
                crop_jpeg: Some(distinct_jpeg(77)),
            }],
        };

        let outcome = crate::photo_faces::apply_photo_face_pass(
            journal.path(),
            &seg_dir,
            day,
            IMPORT_STREAM,
            segment,
            "portrait.jpg",
            &detector,
        )
        .unwrap();
        assert!(outcome.checked);
        assert_eq!(outcome.links.len(), 1);
        assert_eq!(outcome.links[0].entity_id, "ent-owner");

        let (archive, state) = faceprints::load(journal.path(), "ent-owner").unwrap();
        let archive = archive.unwrap();
        assert_eq!(archive.faces.len(), 1);
        assert_eq!(archive.faces[0].metadata.source, Source::Photo);
        assert!(faceprints::glow::owner_faceprint_active(
            journal.path(),
            &archive.envelope.encoder
        ));

        let unlocked = panel::panel(
            &archive.faces,
            &state,
            true,
            None,
            None,
            panel::OwnerBootstrap::GlowVerified,
        );
        assert_eq!(unlocked.state, panel::State::Possible);
        assert_eq!(unlocked.default, None);
        assert_eq!(unlocked.faces, vec![archive.faces[0].metadata.key.clone()]);

        // Removing the Glow segment deactivates Glow bootstrap and hides the unconfirmed panel.
        let glow_dir = glow_frame.parent().unwrap();
        fs::rename(glow_dir, journal.path().join("removed-glow")).unwrap();
        assert!(!faceprints::glow::owner_faceprint_active(
            journal.path(),
            &archive.envelope.encoder
        ));
        let hidden = panel::panel(
            &archive.faces,
            &state,
            true,
            None,
            None,
            panel::OwnerBootstrap::MeetingsOnly,
        );
        assert_eq!(hidden.state, panel::State::Hidden);
    }

    #[test]
    fn vision_jpeg_passthrough_strips_exif_and_preserves_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let rgb = image::RgbImage::from_fn(320, 240, |x, y| {
            image::Rgb([(x % 251) as u8, (y % 239) as u8, ((x + y) % 223) as u8])
        });
        let mut base = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut base, 75)
            .encode_image(&rgb)
            .unwrap();
        assert_eq!(&base[..2], &[0xFF, 0xD8]);

        // Inject synthetic APP1 (EXIF/GPS secret), COM comment secret, and trailing bytes after EOI.
        let exif_payload = b"Exif\0\0SECRET_GPS_40.015_-105.270";
        let com_payload = b"SECRET_CAMERA_COMMENT";
        let mut with_meta = Vec::new();
        with_meta.extend_from_slice(&[0xFF, 0xD8]);
        with_meta.push(0xFF);
        with_meta.push(0xE1);
        with_meta.extend_from_slice(&((exif_payload.len() + 2) as u16).to_be_bytes());
        with_meta.extend_from_slice(exif_payload);
        with_meta.push(0xFF);
        with_meta.push(0xFE);
        with_meta.extend_from_slice(&((com_payload.len() + 2) as u16).to_be_bytes());
        with_meta.extend_from_slice(com_payload);
        with_meta.extend_from_slice(&base[2..]);
        with_meta.extend_from_slice(b"SECRET_TRAILING_BYTES");

        let path = dir.path().join("photo.jpg");
        fs::write(&path, &with_meta).unwrap();
        let decoded = image::load_from_memory_with_format(&with_meta, ImageFormat::Jpeg).unwrap();

        let out = vision_jpeg(
            &path,
            ImageFormat::Jpeg,
            &decoded,
            Orientation::NoTransforms,
        )
        .unwrap();
        assert!(!out.windows(10).any(|w| w == b"SECRET_GPS"));
        assert!(!out.windows(13).any(|w| w == b"SECRET_CAMERA"));
        assert!(!out.windows(15).any(|w| w == b"SECRET_TRAILING"));
        // Stripped passthrough matches the original stripped scan (no re-encode at q=85),
        // and decodes to byte-identical RGB pixels!
        let out_decoded = image::load_from_memory_with_format(&out, ImageFormat::Jpeg).unwrap();
        assert_eq!(out_decoded.to_rgb8(), decoded.to_rgb8());
    }

    /// The warnings `work` logs on this thread. Other tests log at the same time.
    fn warnings(work: impl FnOnce()) -> Vec<String> {
        thread_local! {
            static LINES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        struct Logger;
        impl log::Log for Logger {
            fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
                metadata.level() <= log::Level::Warn
            }
            fn log(&self, record: &log::Record<'_>) {
                if self.enabled(record.metadata()) {
                    LINES.with(|lines| lines.borrow_mut().push(record.args().to_string()));
                }
            }
            fn flush(&self) {}
        }
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            log::set_logger(&Logger).unwrap();
            log::set_max_level(log::LevelFilter::Warn);
        });
        LINES.with(|lines| lines.borrow_mut().clear());
        work();
        LINES.with(|lines| lines.take())
    }

    #[test]
    fn a_failed_face_check_is_logged_on_import_and_on_retry_and_a_busy_one_is_not() {
        struct Refuses(crate::photo_faces::PhotoFaceError);
        impl crate::photo_faces::PhotoFaceDetector for Refuses {
            fn detect_photo(
                &self,
                _: &Path,
                _: Option<&Path>,
                _: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                Err(self.0.clone())
            }
        }
        use crate::photo_faces::PhotoFaceError::{Busy, Failed};

        for (refusal, logged) in [(Failed("exited 78".to_owned()), true), (Busy, false)] {
            let journal = tempfile::tempdir().unwrap();
            let photos = tempfile::tempdir().unwrap();
            seed_meeting_person_with_looks(journal.path(), "ent-alice", "Alice", 1, 3);
            let photo = photos.path().join("photo.jpg");
            fs::write(&photo, distinct_jpeg(1)).unwrap();
            let prepared = prepare_manual_image_with_options(
                &photo,
                &SequenceWire::new(vec![Ok(refused(RefusalReason::SchemaValidationFailed))]),
                &TimeZone::UTC,
                None,
                None,
                ImageImportOptions {
                    client_captured_at: Some("2026-11-10T10:00:00Z".to_owned()),
                    ..Default::default()
                },
            )
            .unwrap();
            let detector = Refuses(refusal);
            let mut saved = None;
            let on_import = warnings(|| {
                saved = install_photo_in_stream_with_faces(
                    &prepared,
                    journal.path(),
                    IMPORT_STREAM,
                    prepared.timestamp.datetime(),
                    &TestPublication::new(),
                    None,
                    None,
                    &detector,
                )
                .unwrap()
                .observation;
            });
            let source = saved.unwrap().source;
            let on_retry = warnings(|| {
                retry_photo_observation_checked(
                    journal.path(),
                    &source.day,
                    &source.stream,
                    &source.segment,
                    &SequenceWire::new(vec![]),
                    &detector,
                    true,
                    &|| false,
                )
                .unwrap()
                .unwrap();
            });
            for lines in [on_import, on_retry] {
                let told = lines.iter().filter(|line| line.contains("exited 78"));
                assert_eq!(told.count(), usize::from(logged), "{lines:?}");
                assert!(logged || lines.is_empty(), "{lines:?}");
            }
        }
    }

    #[test]
    fn retry_photo_observation_gates_transcript_rewrites_stream_marker_faces_and_retirement() {
        use solstone_core_entity::faceprints::photo_match;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct CountingFailDetector(AtomicUsize);
        impl crate::photo_faces::PhotoFaceDetector for CountingFailDetector {
            fn detect_photo(
                &self,
                _image_path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err("face model unavailable".into())
            }
        }
        struct CountingOkDetector {
            calls: AtomicUsize,
            encoder: solstone_core_entity::faceprints::Encoder,
        }
        impl crate::photo_faces::PhotoFaceDetector for CountingOkDetector {
            fn detect_photo(
                &self,
                _image_path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(crate::photo_faces::DetectedPhotoFaces {
                    encoder: self.encoder.clone(),
                    width: 64,
                    height: 64,
                    faces: vec![photo_match::PhotoFaceCandidate {
                        face_idx: 0,
                        bbox: [10.0, 10.0, 32.0, 32.0],
                        det_score: 0.95,
                        sharpness: 300.0,
                        quality: 0.9,
                        embedding: unit_face_vec(1),
                        crop_jpeg: Some(distinct_jpeg(42)),
                    }],
                })
            }
        }
        struct CallbackWire<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync>(F);
        impl<F: Fn() -> Result<GenerateResponse, ClientError> + Send + Sync> WireClient
            for CallbackWire<F>
        {
            fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                (self.0)()
            }
        }

        let transient = |detail: &str| {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::AttestationStale,
                reason_code: None,
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: detail.to_owned(),
            }))
        };
        let thinking_off = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::NoEngineConfigured,
                reason_code: None,
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "no-engine-configured".to_owned(),
            }))
        };
        let unavailable = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::SchemaValidationFailed,
                reason_code: None,
                retryable: false,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "schema-rejected".to_owned(),
            }))
        };
        let backdate = |path: &Path, secs: u64| {
            fs::File::options()
                .write(true)
                .open(path)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
                .unwrap();
        };

        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let encoder = seed_meeting_person_with_looks(journal.path(), "ent-alice", "Alice", 1, 3);
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"faces":{"enabled":true,"photo_match_enabled":true}}"#,
        )
        .unwrap();

        let install_photo =
            |seed: u8, captured_at: &str, initial_resp: Result<GenerateResponse, ClientError>| {
                let p = src_dir.path().join(format!("photo_{seed}.jpg"));
                fs::write(&p, distinct_jpeg(seed)).unwrap();
                let wire = SequenceWire::new(vec![initial_resp]);
                let prep = prepare_manual_image_with_options(
                    &p,
                    &wire,
                    &TimeZone::UTC,
                    None,
                    None,
                    ImageImportOptions {
                        client_captured_at: Some(captured_at.to_owned()),
                        ..Default::default()
                    },
                )
                .unwrap();
                let publication = TestPublication::new();
                let installed = install_and_publish_image(
                    &prep,
                    journal.path(),
                    &format!("imp-{seed}"),
                    &publication,
                    None,
                )
                .unwrap();
                let obs = installed.observation.unwrap();
                let dir = journal
                    .path()
                    .join("chronicle")
                    .join(&obs.source.day)
                    .join(&obs.source.stream)
                    .join(&obs.source.segment);
                (obs, dir)
            };

        let marker_for = |day: &str| {
            journal
                .path()
                .join("chronicle")
                .join(day)
                .join("health/stream.updated")
        };
        let clear_marker = |day: &str| {
            let m = marker_for(day);
            if m.is_file() {
                fs::remove_file(&m).unwrap();
            } else if m.is_dir() {
                fs::remove_dir_all(&m).unwrap();
            }
        };

        // 1. TransientFailure -> TransientFailure (faces_checked: true): observation updates,
        //    transcript + display receipt bytes/mtime untouched, stream.updated NOT created.
        let (mut obs1, dir1) = install_photo(1, "2026-11-10T10:00:00Z", transient("first hiccup"));
        obs1.faces_checked = true;
        write_photo_observation(&dir1, &obs1).unwrap();
        let tx1 = dir1.join(TRANSCRIPT_FILENAME);
        let receipt1 = solstone_core_format::stored_markdown::display_receipt_path(&tx1);
        backdate(&tx1, 100);
        if receipt1.is_file() {
            backdate(&receipt1, 100);
        }
        let tx1_bytes = fs::read(&tx1).unwrap();
        let receipt1_bytes = receipt1.is_file().then(|| fs::read(&receipt1).unwrap());
        clear_marker(&obs1.source.day);

        let r1 = retry_photo_observation_checked(
            journal.path(),
            &obs1.source.day,
            &obs1.source.stream,
            &obs1.source.segment,
            &SequenceWire::new(vec![transient("second hiccup")]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(r1.retried);
        assert_eq!(
            r1.observation.state,
            PhotoObservationState::TransientFailure
        );
        assert_eq!(r1.observation.retry_count, 1);
        assert_eq!(r1.observation.observation_revision, 2);
        assert_eq!(
            r1.observation.state_reason.as_deref(),
            Some("attestation-stale: second hiccup")
        );
        assert_eq!(fs::read(&tx1).unwrap(), tx1_bytes);
        assert_eq!(
            fs::metadata(&tx1).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(100)
        );
        if let Some(expected_receipt) = receipt1_bytes {
            assert_eq!(fs::read(&receipt1).unwrap(), expected_receipt);
            assert_eq!(
                fs::metadata(&receipt1).unwrap().modified().unwrap(),
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(100)
            );
        }
        assert!(!marker_for(&obs1.source.day).exists());

        // 8a. Same unchanged retry succeeds even when stream.updated is unwritable (never called).
        fs::create_dir_all(marker_for(&obs1.source.day)).unwrap();
        let r8a = retry_photo_observation_checked(
            journal.path(),
            &obs1.source.day,
            &obs1.source.stream,
            &obs1.source.segment,
            &SequenceWire::new(vec![transient("third hiccup")]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(r8a.observation.retry_count, 2);

        // 8b. When vision recovers to Ready while stream.updated is unwritable, StreamMarker error propagates.
        let r8b = retry_photo_observation_checked(
            journal.path(),
            &obs1.source.day,
            &obs1.source.stream,
            &obs1.source.segment,
            &SequenceWire::new(vec![Ok(generated(
                r#"{"description":"Clear mountain valley.","visible_text":null,"belonging_class":"lived_moment"}"#,
            ))]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        );
        assert!(matches!(r8b, Err(ImageImportError::StreamMarker { .. })));
        clear_marker(&obs1.source.day);

        // 2 & 3. Face-only retry on Ready photo: failing detector does NOT bump stream.updated;
        //        succeeding detector flips faces_checked and DOES bump stream.updated without rewriting transcript.
        let (mut obs2, dir2) = install_photo(
            2,
            "2026-11-11T10:00:00Z",
            Ok(generated(
                r#"{"description":"Portrait outdoors.","visible_text":null,"belonging_class":"lived_moment"}"#,
            )),
        );
        obs2.faces_checked = false;
        write_photo_observation(&dir2, &obs2).unwrap();
        let tx2 = dir2.join(TRANSCRIPT_FILENAME);
        let receipt2 = solstone_core_format::stored_markdown::display_receipt_path(&tx2);
        backdate(&tx2, 200);
        if receipt2.is_file() {
            backdate(&receipt2, 200);
        }
        let tx2_bytes = fs::read(&tx2).unwrap();
        clear_marker(&obs2.source.day);

        // 3. Negative twin: failing face-only retry.
        let fail_det = CountingFailDetector(AtomicUsize::new(0));
        let r3 = retry_photo_observation_checked(
            journal.path(),
            &obs2.source.day,
            &obs2.source.stream,
            &obs2.source.segment,
            &SequenceWire::new(vec![]),
            &fail_det,
            true,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(r3.retried);
        assert_eq!(fail_det.0.load(Ordering::SeqCst), 1);
        assert!(!r3.observation.faces_checked);
        assert_eq!(r3.observation.retry_count, 1);
        assert_eq!(r3.observation.observation_revision, 2);
        assert_eq!(fs::read(&tx2).unwrap(), tx2_bytes);
        assert_eq!(
            fs::metadata(&tx2).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(200)
        );
        assert!(!marker_for(&obs2.source.day).exists());

        // 2. Positive twin: succeeding face-only retry.
        let ok_det = CountingOkDetector {
            calls: AtomicUsize::new(0),
            encoder: encoder.clone(),
        };
        let r2 = retry_photo_observation_checked(
            journal.path(),
            &obs2.source.day,
            &obs2.source.stream,
            &obs2.source.segment,
            &SequenceWire::new(vec![]),
            &ok_det,
            true,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(r2.retried);
        assert_eq!(ok_det.calls.load(Ordering::SeqCst), 1);
        assert!(r2.observation.faces_checked);
        assert_eq!(fs::read(&tx2).unwrap(), tx2_bytes);
        assert_eq!(
            fs::metadata(&tx2).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(200)
        );
        assert!(marker_for(&obs2.source.day).is_file());

        // 4. TransientFailure -> Ready recovery rewrites transcript (mtime advances) and bumps stream.updated.
        let (mut obs4, dir4) = install_photo(4, "2026-11-12T10:00:00Z", transient("rate limited"));
        obs4.faces_checked = true;
        write_photo_observation(&dir4, &obs4).unwrap();
        let tx4 = dir4.join(TRANSCRIPT_FILENAME);
        backdate(&tx4, 300);
        clear_marker(&obs4.source.day);
        let r4 = retry_photo_observation_checked(
            journal.path(),
            &obs4.source.day,
            &obs4.source.stream,
            &obs4.source.segment,
            &SequenceWire::new(vec![Ok(generated(
                r#"{"description":"Golden aspen grove.","visible_text":null,"belonging_class":"lived_moment"}"#,
            ))]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(r4.observation.state, PhotoObservationState::Ready);
        assert!(
            fs::read_to_string(&tx4)
                .unwrap()
                .contains("Golden aspen grove")
        );
        assert!(
            fs::metadata(&tx4).unwrap().modified().unwrap()
                > std::time::UNIX_EPOCH + std::time::Duration::from_secs(300)
        );
        assert!(marker_for(&obs4.source.day).is_file());

        // 5a. TransientFailure -> TransientFailure with missing image_transcript.md writes it and bumps marker.
        let (mut obs5a, dir5a) = install_photo(5, "2026-11-13T10:00:00Z", transient("initial"));
        obs5a.faces_checked = true;
        write_photo_observation(&dir5a, &obs5a).unwrap();
        let tx5a = dir5a.join(TRANSCRIPT_FILENAME);
        fs::remove_file(&tx5a).unwrap();
        clear_marker(&obs5a.source.day);
        let _ = retry_photo_observation_checked(
            journal.path(),
            &obs5a.source.day,
            &obs5a.source.stream,
            &obs5a.source.segment,
            &SequenceWire::new(vec![transient("still failing")]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(tx5a.is_file());
        assert!(marker_for(&obs5a.source.day).is_file());

        // 5b. Pending -> TransientFailure with existing transcript rewrites it and bumps marker.
        let (mut obs5b, dir5b) = install_photo(6, "2026-11-14T10:00:00Z", transient("initial"));
        obs5b.state = PhotoObservationState::Pending;
        obs5b.faces_checked = true;
        write_photo_observation(&dir5b, &obs5b).unwrap();
        let tx5b = dir5b.join(TRANSCRIPT_FILENAME);
        backdate(&tx5b, 400);
        clear_marker(&obs5b.source.day);
        let _ = retry_photo_observation_checked(
            journal.path(),
            &obs5b.source.day,
            &obs5b.source.stream,
            &obs5b.source.segment,
            &SequenceWire::new(vec![transient("now transient")]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(fs::read_to_string(&tx5b).unwrap().contains("now transient"));
        assert!(
            fs::metadata(&tx5b).unwrap().modified().unwrap()
                > std::time::UNIX_EPOCH + std::time::Duration::from_secs(400)
        );
        assert!(marker_for(&obs5b.source.day).is_file());

        // 5c. ThinkingOff -> AnalysisUnavailable rewrites transcript once with terminal reason and bumps marker.
        let (mut obs5c, dir5c) = install_photo(7, "2026-11-15T10:00:00Z", thinking_off());
        obs5c.faces_checked = true;
        write_photo_observation(&dir5c, &obs5c).unwrap();
        let tx5c = dir5c.join(TRANSCRIPT_FILENAME);
        backdate(&tx5c, 500);
        clear_marker(&obs5c.source.day);
        let r5c = retry_photo_observation_checked(
            journal.path(),
            &obs5c.source.day,
            &obs5c.source.stream,
            &obs5c.source.segment,
            &SequenceWire::new(vec![unavailable()]),
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            r5c.observation.state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert!(fs::read_to_string(&tx5c).unwrap().contains("rejected"));
        assert!(marker_for(&obs5c.source.day).is_file());

        // 6a & 6b. ThinkingOff -> ThinkingOff with seeded face index & photo_faces_active == true:
        //    retry_faces == false skips detector, keeps retry_count == 0, leaves transcript & marker untouched;
        //    retry_faces == true invokes detector and increments retry_count.
        let (mut obs6, dir6) = install_photo(8, "2026-11-16T10:00:00Z", thinking_off());
        obs6.faces_checked = false;
        write_photo_observation(&dir6, &obs6).unwrap();
        let tx6 = dir6.join(TRANSCRIPT_FILENAME);
        backdate(&tx6, 600);
        clear_marker(&obs6.source.day);

        let det6a = CountingFailDetector(AtomicUsize::new(0));
        let r6a = retry_photo_observation_checked(
            journal.path(),
            &obs6.source.day,
            &obs6.source.stream,
            &obs6.source.segment,
            &SequenceWire::new(vec![thinking_off()]),
            &det6a,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(det6a.0.load(Ordering::SeqCst), 0);
        assert!(!r6a.observation.faces_checked);
        assert_eq!(r6a.observation.retry_count, 0);
        assert_eq!(
            fs::metadata(&tx6).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(600)
        );
        assert!(!marker_for(&obs6.source.day).exists());

        let det6b = CountingFailDetector(AtomicUsize::new(0));
        let r6b = retry_photo_observation_checked(
            journal.path(),
            &obs6.source.day,
            &obs6.source.stream,
            &obs6.source.segment,
            &SequenceWire::new(vec![thinking_off()]),
            &det6b,
            true,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(det6b.0.load(Ordering::SeqCst), 1);
        assert_eq!(r6b.observation.retry_count, 1);

        // 7. Mid-flight copy_unavailable retirement fences all writes in retry_photo_observation_checked.
        let (mut obs7, dir7) = install_photo(9, "2026-11-17T10:00:00Z", transient("initial"));
        obs7.faces_checked = true;
        write_photo_observation(&dir7, &obs7).unwrap();
        fs::write(
            dir7.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"kept","retry_after":1}"#,
        )
        .unwrap();
        let tx7 = dir7.join(TRANSCRIPT_FILENAME);
        let obs7_path = dir7.join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME);
        backdate(&tx7, 700);
        let tx7_before = fs::read(&tx7).unwrap();
        let obs7_before = fs::read(&obs7_path).unwrap();
        clear_marker(&obs7.source.day);

        let retire_dir = dir7.clone();
        let wire7 = CallbackWire(move || {
            fs::write(
                retire_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                br#"{"status":"copy_unavailable"}"#,
            )
            .unwrap();
            Ok(generated(
                r#"{"description":"Must not write after retirement.","visible_text":null,"belonging_class":"lived_moment"}"#,
            ))
        });
        let r7 = retry_photo_observation_checked(
            journal.path(),
            &obs7.source.day,
            &obs7.source.stream,
            &obs7.source.segment,
            &wire7,
            &CountingFailDetector(AtomicUsize::new(0)),
            false,
            &|| false,
        )
        .unwrap();
        assert!(r7.is_none());
        assert_eq!(fs::read(&tx7).unwrap(), tx7_before);
        assert_eq!(fs::read(&obs7_path).unwrap(), obs7_before);
        assert!(!marker_for(&obs7.source.day).exists());
    }

    #[test]
    fn retry_photo_observation_preserves_existing_heading_and_falls_back_when_absent() {
        struct NoopFaceDetector;
        impl crate::photo_faces::PhotoFaceDetector for NoopFaceDetector {
            fn detect_photo(
                &self,
                _image_path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                Err("face model unavailable".into())
            }
        }
        let transient_refusal = || {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::AttestationStale,
                reason_code: None,
                retryable: true,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "temporary refusal".to_owned(),
            }))
        };
        let ready_response = |desc: &str| {
            Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: serde_json::json!({
                    "description": desc,
                    "visible_text": serde_json::Value::Null,
                    "belonging_class": "lived_moment"
                })
                .to_string(),
                model: "test-vision".to_owned(),
                usage: serde_json::json!({}),
                finish_reason: "stop".to_owned(),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            })))
        };

        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let publication = TestPublication::new();

        // 1. Existing entry-based heading survives a retry even when original_filename is a UUID.
        let src1 = src_dir
            .path()
            .join("E4A2F01B-1234-5678-90AB-CDEF12345678.jpg");
        fs::write(&src1, distinct_jpeg(11)).unwrap();
        let off_wire1 = SequenceWire::new(vec![transient_refusal()]);
        let mut prep1 = prepare_manual_image_with_options(
            &src1,
            &off_wire1,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-18T14:00:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        prep1.title = "Morning Walk".to_owned();
        let installed1 =
            install_and_publish_image(&prep1, journal.path(), "imp-1", &publication, None).unwrap();
        let obs1 = installed1.observation.unwrap();
        let dir1 = journal
            .path()
            .join("chronicle")
            .join(&obs1.source.day)
            .join(&obs1.source.stream)
            .join(&obs1.source.segment);
        let tx1 = dir1.join(TRANSCRIPT_FILENAME);
        assert_eq!(
            fs::read_to_string(&tx1).unwrap().lines().next(),
            Some("# Morning Walk")
        );

        let ready_wire1 =
            SequenceWire::new(vec![ready_response("Morning light on a gravel path.")]);
        let retried1 = retry_photo_observation_checked(
            journal.path(),
            &obs1.source.day,
            &obs1.source.stream,
            &obs1.source.segment,
            &ready_wire1,
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(retried1.retried);
        let after1 = fs::read_to_string(&tx1).unwrap();
        assert_eq!(after1.lines().next(), Some("# Morning Walk"), "{after1}");
        assert!(
            after1.contains("Morning light on a gravel path"),
            "{after1}"
        );
        assert!(!after1.contains("E4A2F01B"), "{after1}");

        // 2a. Negative twin: when image_transcript.md is absent, retry falls back to original_filename stem.
        let src2 = src_dir.path().join("IMG_4821.jpg");
        fs::write(&src2, distinct_jpeg(12)).unwrap();
        let off_wire2 = SequenceWire::new(vec![transient_refusal()]);
        let prep2 = prepare_manual_image_with_options(
            &src2,
            &off_wire2,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-18T14:05:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let installed2 =
            install_and_publish_image(&prep2, journal.path(), "imp-2", &publication, None).unwrap();
        let obs2 = installed2.observation.unwrap();
        let dir2 = journal
            .path()
            .join("chronicle")
            .join(&obs2.source.day)
            .join(&obs2.source.stream)
            .join(&obs2.source.segment);
        let tx2 = dir2.join(TRANSCRIPT_FILENAME);
        fs::remove_file(&tx2).unwrap();

        let ready_wire2 = SequenceWire::new(vec![ready_response("A cup of coffee on oak wood.")]);
        let retried2 = retry_photo_observation_checked(
            journal.path(),
            &obs2.source.day,
            &obs2.source.stream,
            &obs2.source.segment,
            &ready_wire2,
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(retried2.retried);
        let after2 = fs::read_to_string(&tx2).unwrap();
        assert_eq!(after2.lines().next(), Some("# IMG_4821"), "{after2}");

        // 2b. Negative twin: when line 1 has no `# ` heading and original_filename is absent, retry falls back to "photo".
        let src3 = src_dir.path().join("IMG_9999.jpg");
        fs::write(&src3, distinct_jpeg(13)).unwrap();
        let off_wire3 = SequenceWire::new(vec![transient_refusal()]);
        let prep3 = prepare_manual_image_with_options(
            &src3,
            &off_wire3,
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-18T14:10:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let installed3 =
            install_and_publish_image(&prep3, journal.path(), "imp-3", &publication, None).unwrap();
        let mut obs3 = installed3.observation.unwrap();
        let dir3 = journal
            .path()
            .join("chronicle")
            .join(&obs3.source.day)
            .join(&obs3.source.stream)
            .join(&obs3.source.segment);
        let tx3 = dir3.join(TRANSCRIPT_FILENAME);
        fs::write(&tx3, "not a heading line\n").unwrap();
        obs3.source.original_filename = None;
        write_photo_observation(&dir3, &obs3).unwrap();

        let ready_wire3 = SequenceWire::new(vec![ready_response("Evening clouds over the ridge.")]);
        let retried3 = retry_photo_observation_checked(
            journal.path(),
            &obs3.source.day,
            &obs3.source.stream,
            &obs3.source.segment,
            &ready_wire3,
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(retried3.retried);
        let after3 = fs::read_to_string(&tx3).unwrap();
        assert_eq!(after3.lines().next(), Some("# photo"), "{after3}");
    }

    #[test]
    fn interpret_generate_vision_honors_retryable_on_incomplete_refusals() {
        let make_refusal = |reason: RefusalReason, code: Option<&str>, retryable: bool| {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason,
                reason_code: code.map(|c| {
                    solstone_core_generate::ReasonCodeValue::Known(
                        solstone_core_generate::ReasonCode::new(c).unwrap(),
                    )
                }),
                retryable,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: "ceiling".to_owned(),
            }))
        };
        assert_eq!(
            interpret_generate_vision(make_refusal(
                RefusalReason::IncompleteJson,
                Some("incomplete_json_length"),
                true,
            ))
            .state(),
            PhotoObservationState::TransientFailure
        );
        assert_eq!(
            interpret_generate_vision(make_refusal(
                RefusalReason::IncompleteJson,
                Some("thinking_consumed_budget"),
                false,
            ))
            .state(),
            PhotoObservationState::AnalysisUnavailable
        );
        assert_eq!(
            interpret_generate_vision(make_refusal(RefusalReason::IncompleteJson, None, false))
                .state(),
            PhotoObservationState::AnalysisUnavailable
        );
        assert_eq!(
            interpret_generate_vision(make_refusal(RefusalReason::IncompleteText, None, false))
                .state(),
            PhotoObservationState::AnalysisUnavailable
        );
    }

    #[test]
    fn reimport_and_noop_retries_preserve_revision_and_exhaustion_avoids_transcript_churn() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        struct CountingSeqWire {
            calls: AtomicUsize,
            inner: SequenceWire,
        }
        impl WireClient for CountingSeqWire {
            fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                self.inner.execute(request)
            }
        }
        struct NoopFaceDetector;
        impl crate::photo_faces::PhotoFaceDetector for NoopFaceDetector {
            fn detect_photo(
                &self,
                _path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                Err(crate::photo_faces::PhotoFaceError::Failed(
                    "disabled".to_owned(),
                ))
            }
        }
        struct BusyFaceDetector(AtomicUsize);
        impl crate::photo_faces::PhotoFaceDetector for BusyFaceDetector {
            fn detect_photo(
                &self,
                _path: &Path,
                _journal: Option<&Path>,
                _with_crops: bool,
            ) -> Result<crate::photo_faces::DetectedPhotoFaces, crate::photo_faces::PhotoFaceError>
            {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err(crate::photo_faces::PhotoFaceError::Busy)
            }
        }
        let make_refusal = |reason: RefusalReason, retryable: bool, detail: &str| {
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason,
                reason_code: None,
                retryable,
                blocking: false,
                reset_at_ms: None,
                provider: None,
                detail: detail.to_owned(),
            }))
        };
        let backdate = |path: &Path, secs: u64| {
            fs::File::options()
                .write(true)
                .open(path)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
                .unwrap();
        };

        let journal = tempfile::tempdir().unwrap();
        let src_dir = tempfile::tempdir().unwrap();
        let publication = TestPublication::new();
        // Disable faces initially so apply_photo_face_pass returns checked: false
        // (desktop defaults faces.enabled to true and an empty index returns checked: true).
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"faces":{"enabled":false}}"#,
        )
        .unwrap();
        let src = src_dir.path().join("reimport.jpg");
        fs::write(&src, distinct_jpeg(31)).unwrap();

        let ready_json = r#"{"description":"Red barn in fog.","visible_text":null,"belonging_class":"lived_moment"}"#;
        let prep = prepare_manual_image_with_options(
            &src,
            &SequenceWire::new(vec![Ok(generated(ready_json))]),
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-20T09:00:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let first =
            install_and_publish_image(&prep, journal.path(), "imp-same", &publication, None)
                .unwrap();
        let mut obs = first.observation.unwrap();
        let seg_dir = journal
            .path()
            .join("chronicle")
            .join(&obs.source.day)
            .join(&obs.source.stream)
            .join(&obs.source.segment);
        obs.observation_revision = 4;
        obs.retry_count = 3;
        obs.faces_checked = true;
        obs.faces = vec![solstone_core_segment::photo_observation::PhotoFaceLink {
            entity_id: "ent-1".to_owned(),
            face_idx: 0,
            bbox: [1.0, 2.0, 20.0, 20.0],
            det_score: 0.95,
            similarity: 0.85,
            margin: 0.12,
            crop: None,
            face_key: None,
        }];
        obs.updated_at = "2020-01-01T00:00:00Z".to_owned();
        write_photo_observation(&seg_dir, &obs).unwrap();

        // Identical re-import (even with failing/noop face detector) preserves rev, retry_count, and faces.
        let second =
            install_and_publish_image(&prep, journal.path(), "imp-same", &publication, None)
                .unwrap()
                .observation
                .unwrap();
        assert_eq!(second.observation_revision, 4);
        assert_eq!(second.retry_count, 3);
        assert!(second.faces_checked);
        assert_eq!(second.faces.len(), 1);

        // Changed semantic field (new import_id) increments rev 4 -> 5 without resetting to 1.
        let third = install_and_publish_image(&prep, journal.path(), "imp-new", &publication, None)
            .unwrap()
            .observation
            .unwrap();
        assert_eq!(third.observation_revision, 5);
        assert_eq!(third.retry_count, 3);
        assert!(third.faces_checked);

        // Negative twin: existing source_sha256: None does NOT match as identical bytes.
        let mut no_sha = third.clone();
        no_sha.source.source_sha256 = None;
        write_photo_observation(&seg_dir, &no_sha).unwrap();
        let fourth =
            install_and_publish_image(&prep, journal.path(), "imp-new", &publication, None)
                .unwrap()
                .observation
                .unwrap();
        assert_eq!(fourth.observation_revision, 6);
        assert_eq!(fourth.retry_count, 0);
        assert!(!fourth.faces_checked);
        assert!(fourth.faces.is_empty());

        // No-op busy_only face retry on Ready keeps revision flat while advancing updated_at.
        let _encoder = seed_meeting_person_with_looks(journal.path(), "ent-busy", "Busy", 2, 3);
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"faces":{"enabled":true,"photo_match_enabled":true}}"#,
        )
        .unwrap();
        let mut busy_obs = fourth.clone();
        busy_obs.updated_at = "2020-01-01T00:00:00Z".to_owned();
        write_photo_observation(&seg_dir, &busy_obs).unwrap();
        let busy_det = BusyFaceDetector(AtomicUsize::new(0));
        let busy_out = retry_photo_observation_checked(
            journal.path(),
            &busy_obs.source.day,
            &busy_obs.source.stream,
            &busy_obs.source.segment,
            &SequenceWire::new(vec![]),
            &busy_det,
            true,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(busy_det.0.load(Ordering::SeqCst), 1);
        assert_eq!(busy_out.observation.observation_revision, 6);
        assert_eq!(busy_out.observation.retry_count, 0);
        assert!(busy_out.observation.updated_at.as_str() > "2020-01-01T00:00:00Z");

        // No-op ThinkingOff -> ThinkingOff same reason keeps revision flat while advancing updated_at;
        // changed state_reason increments revision.
        let mut off_obs = busy_out.observation;
        off_obs.state = PhotoObservationState::ThinkingOff;
        off_obs.state_reason = Some("no-engine-configured: off".to_owned());
        off_obs.updated_at = "2020-01-01T00:00:00Z".to_owned();
        write_photo_observation(&seg_dir, &off_obs).unwrap();
        let off_same = retry_photo_observation_checked(
            journal.path(),
            &off_obs.source.day,
            &off_obs.source.stream,
            &off_obs.source.segment,
            &SequenceWire::new(vec![make_refusal(
                RefusalReason::NoEngineConfigured,
                false,
                "off",
            )]),
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(off_same.observation.observation_revision, 6);
        assert!(off_same.observation.updated_at.as_str() > "2020-01-01T00:00:00Z");

        let off_changed = retry_photo_observation_checked(
            journal.path(),
            &off_obs.source.day,
            &off_obs.source.stream,
            &off_obs.source.segment,
            &SequenceWire::new(vec![make_refusal(
                RefusalReason::NoEngineConfigured,
                false,
                "paused",
            )]),
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(off_changed.observation.observation_revision, 7);

        // Pre-cancelled retry makes 0 wire calls.
        let pre_wire = CountingSeqWire {
            calls: AtomicUsize::new(0),
            inner: SequenceWire::new(vec![]),
        };
        let cancelled_flag = AtomicBool::new(true);
        assert!(
            retry_photo_observation_checked(
                journal.path(),
                &off_obs.source.day,
                &off_obs.source.stream,
                &off_obs.source.segment,
                &pre_wire,
                &NoopFaceDetector,
                false,
                &|| cancelled_flag.load(Ordering::SeqCst),
            )
            .unwrap()
            .is_none()
        );
        assert_eq!(pre_wire.calls.load(Ordering::SeqCst), 0);

        // Unsafe selector is rejected with 0 wire calls.
        let mut unsafe_obs = off_changed.observation.clone();
        unsafe_obs.source.artifact_selector = "../outside.jpg".to_owned();
        write_photo_observation(&seg_dir, &unsafe_obs).unwrap();
        let unsafe_wire = CountingSeqWire {
            calls: AtomicUsize::new(0),
            inner: SequenceWire::new(vec![]),
        };
        let unsafe_out = retry_photo_observation_checked(
            journal.path(),
            &unsafe_obs.source.day,
            &unsafe_obs.source.stream,
            &unsafe_obs.source.segment,
            &unsafe_wire,
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert!(!unsafe_out.retried);
        assert_eq!(unsafe_wire.calls.load(Ordering::SeqCst), 0);

        // Attempt 6 exhaustion: identical refusal preserves transcript mtime & skips stream.updated;
        // different refusal updates transcript & bumps stream.updated.
        let src_ex = src_dir.path().join("exhaust_same.jpg");
        fs::write(&src_ex, distinct_jpeg(32)).unwrap();
        let inc_same = || {
            make_refusal(
                RefusalReason::IncompleteJson,
                true,
                "the model reached its output ceiling before its JSON answer was complete",
            )
        };
        let prep_ex = prepare_manual_image_with_options(
            &src_ex,
            &SequenceWire::new(vec![inc_same()]),
            &TimeZone::UTC,
            None,
            None,
            ImageImportOptions {
                client_captured_at: Some("2026-11-21T09:00:00Z".to_owned()),
                ..Default::default()
            },
        )
        .unwrap();
        let mut ex_obs =
            install_and_publish_image(&prep_ex, journal.path(), "imp-ex1", &publication, None)
                .unwrap()
                .observation
                .unwrap();
        let ex_dir = journal
            .path()
            .join("chronicle")
            .join(&ex_obs.source.day)
            .join(&ex_obs.source.stream)
            .join(&ex_obs.source.segment);
        ex_obs.retry_count = 5;
        ex_obs.faces_checked = true;
        write_photo_observation(&ex_dir, &ex_obs).unwrap();
        let tx_ex = ex_dir.join(TRANSCRIPT_FILENAME);
        let tx_ex_bytes = fs::read(&tx_ex).unwrap();
        backdate(&tx_ex, 400);
        let marker_ex = journal
            .path()
            .join("chronicle")
            .join(&ex_obs.source.day)
            .join("health/stream.updated");
        let _ = fs::remove_file(&marker_ex);

        let ex_out = retry_photo_observation_checked(
            journal.path(),
            &ex_obs.source.day,
            &ex_obs.source.stream,
            &ex_obs.source.segment,
            &SequenceWire::new(vec![inc_same()]),
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            ex_out.observation.state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert_eq!(ex_out.observation.retry_count, 6);
        assert_eq!(fs::read(&tx_ex).unwrap(), tx_ex_bytes);
        assert_eq!(
            fs::metadata(&tx_ex).unwrap().modified().unwrap(),
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(400)
        );
        assert!(!marker_ex.exists());

        // Different refusal reason on attempt 6 updates transcript and bumps stream.updated.
        let mut ex2 = ex_obs;
        ex2.observation_revision = ex_out.observation.observation_revision;
        ex2.state = PhotoObservationState::TransientFailure;
        ex2.retry_count = 5;
        write_photo_observation(&ex_dir, &ex2).unwrap();
        let ex2_out = retry_photo_observation_checked(
            journal.path(),
            &ex2.source.day,
            &ex2.source.stream,
            &ex2.source.segment,
            &SequenceWire::new(vec![make_refusal(
                RefusalReason::IncompleteJson,
                true,
                "different final failure detail",
            )]),
            &NoopFaceDetector,
            false,
            &|| false,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            ex2_out.observation.state,
            PhotoObservationState::AnalysisUnavailable
        );
        assert_eq!(ex2_out.observation.retry_count, 6);
        let updated_tx = fs::read_to_string(&tx_ex).unwrap();
        assert!(updated_tx.contains("different final failure detail"));
        assert!(marker_ex.is_file());
    }
}
