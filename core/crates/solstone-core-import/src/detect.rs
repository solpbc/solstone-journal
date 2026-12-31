// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only import resolution.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::SourceHash;

use crate::stream_name::{StreamNameError, import_stream_name};
use crate::timestamp::{
    AutoTimestamp, DetectedTimestamp, Timestamp, TimestampError, validate_timestamp,
};

pub const ORDERED_FILE_IMPORTER_NAMES: &[&str] = &[
    "google_takeout",
    // Before calendars: an export can hold an .ics file among its attachments.
    "facebook",
    "linkedin",
    "mem",
    "ics",
    "claude",
    "chatgpt",
    "gemini",
    "document",
    "image",
    "journal_archive",
    "apple_health",
    "oura",
    "strava",
    "evernote",
    "apple_notes",
    "apple_journal",
    "day_one",
    "old_blogs",
    "daylio",
];

pub const OURA_SYNC_REMEDY: &str =
    "Oura body data imports through sync; use solstone journal importer --sync oura";

// `cli.py:549` skips the registry sweep for generic audio/text extensions.
const DETECTION_SKIP_EXTENSIONS: &[&str] = &["m4a", "txt", "md"];
const TEXT_STREAM_EXTENSIONS: &[&str] = &["txt", "md", "vtt", "srt", "log"];
const STRUCTURED_EXPORT_EXTENSIONS: &[&str] = &["json", "csv", "tsv", "html"];

pub fn is_generic_text_extension(extension: &str) -> bool {
    TEXT_STREAM_EXTENSIONS
        .iter()
        .any(|supported| extension.eq_ignore_ascii_case(supported))
}

pub fn is_structured_export_extension(extension: &str) -> bool {
    STRUCTURED_EXPORT_EXTENSIONS
        .iter()
        .any(|supported| extension.eq_ignore_ascii_case(supported))
}

/// Content-first check: true only when `path` has a structured export extension and
/// deterministic triage plus bounded turn parsing recognise it as a known conversation export.
pub fn is_admitted_structured_export(path: &Path) -> bool {
    crate::text::is_admitted_structured_export(path)
}

/// A compiled-in file importer selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistrySource {
    GoogleTakeout,
    Facebook,
    Instagram,
    Linkedin,
    // Internal dispatch only. No command name or detection until qualified.
    Telegram,
    Whatsapp,
    Mem,
    Ics,
    Claude,
    Chatgpt,
    Gemini,
    Document,
    Image,
    JournalArchive,
    AppleHealth,
    Oura,
    Strava,
    Evernote,
    AppleNotes,
    AppleJournal,
    DayOne,
    OldBlogs,
    Daylio,
}

impl RegistrySource {
    /// The source with this name, unless it is held.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        if crate::held::is_held(name) {
            return None;
        }
        Some(match name {
            "google_takeout" => Self::GoogleTakeout,
            "facebook" => Self::Facebook,
            "instagram" => Self::Instagram,
            "linkedin" => Self::Linkedin,
            "mem" => Self::Mem,
            "ics" => Self::Ics,
            "claude" => Self::Claude,
            "chatgpt" => Self::Chatgpt,
            "gemini" => Self::Gemini,
            "document" => Self::Document,
            "image" => Self::Image,
            "journal_archive" => Self::JournalArchive,
            "apple_health" => Self::AppleHealth,
            "oura" => Self::Oura,
            "strava" => Self::Strava,
            "evernote" => Self::Evernote,
            "apple_notes" => Self::AppleNotes,
            "apple_journal" => Self::AppleJournal,
            "day_one" => Self::DayOne,
            "old_blogs" => Self::OldBlogs,
            "daylio" => Self::Daylio,
            _ => return None,
        })
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GoogleTakeout => "google_takeout",
            Self::Facebook => "facebook",
            Self::Instagram => "instagram",
            Self::Linkedin => "linkedin",
            Self::Telegram => "telegram",
            Self::Whatsapp => "whatsapp",
            Self::Mem => "mem",
            Self::Ics => "ics",
            Self::Claude => "claude",
            Self::Chatgpt => "chatgpt",
            Self::Gemini => "gemini",
            Self::Document => "document",
            Self::Image => "image",
            Self::JournalArchive => "journal_archive",
            Self::AppleHealth => "apple_health",
            Self::Oura => "oura",
            Self::Strava => "strava",
            Self::Evernote => "evernote",
            Self::AppleNotes => "apple_notes",
            Self::AppleJournal => "apple_journal",
            Self::DayOne => "day_one",
            Self::OldBlogs => "old_blogs",
            Self::Daylio => "daylio",
        }
    }
}

/// Owner-facing options, after argv parsing has happened elsewhere.
pub struct ResolutionOptions<'a> {
    pub media: &'a Path,
    pub source: Option<&'a str>,
    pub timestamp: Option<&'a str>,
    pub auto: AutoTimestamp,
    pub dry_run: bool,
    pub deterministic_only: bool,
    pub force: bool,
    pub fallback_timestamp: Option<&'a str>,
}

/// Named externally-owned resolution decisions.
pub struct ResolutionSeams<A, C, D, M, L, T> {
    /// Called only by the source-absent Apple directory/ZIP pre-empt; errors stop resolution.
    pub apple_detector: A,
    /// Called in registry order; an error is a swallowed non-answer, matching Python's sweep.
    pub claims: C,
    /// Called for generic timestamps with the path and optional original filename; its implementation is later work.
    pub deterministic_detector: D,
    /// Called once after a deterministic generic no-match, with optional auto guidance.
    pub model_detector: M,
    /// Called only for non-dry generic deduplication; `None` means no previous manifest.
    pub manifest_lookup: L,
    /// Called only for a selected registry source missing an explicit or fallback timestamp.
    pub generated_timestamp: T,
}

/// Model detector errors classified at the seam boundary.
pub enum ModelDetectionError<E> {
    /// Reference no-engine, validation, or parse errors; resolution treats this as no detection.
    Unavailable,
    /// A provider failure that must become the owner-facing named remedy.
    Failed(E),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ManifestSummary {
    pub entry_count: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SkipReason {
    AlreadyImported,
    NoDeterministicMatch,
    TimestampRequired,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedSource {
    Registry(RegistrySource),
    GenericAudio,
    GenericText,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolutionOutcome {
    RouteAppleHealth,
    Skipped {
        reason: SkipReason,
        detected_timestamp: Option<Timestamp>,
    },
    Resolved {
        source: ResolvedSource,
        timestamp: Timestamp,
        stream: String,
    },
}

#[derive(Debug)]
pub enum ResolutionError<AE, ME> {
    MissingPath,
    AppleDetection(AE),
    PdfRequiresDocumentImporter {
        path: PathBuf,
    },
    OuraRequiresSync,
    InvalidTimestampShape,
    InvalidTimestampCalendar {
        message: String,
    },
    ModelDetectionFailed {
        source: ME,
    },
    CouldNotDetectTimestamp,
    Hash(crate::ImportError),
    StreamName(StreamNameError),
    /// Deliberate divergence: Python later dies staging an unclaimed directory.
    UnclaimedDirectory,
    /// Structured file (`.json`, `.csv`, `.tsv`, `.html`) claimed by no registry importer
    /// and not recognised as a known conversation export.
    UnrecognisedStructuredExport,
}

impl<AE, ME> ResolutionError<AE, ME> {
    #[must_use]
    pub fn message(&self) -> Cow<'_, str> {
        match self {
            Self::MissingPath => Cow::Borrowed("source path does not exist"),
            Self::AppleDetection(_) => {
                Cow::Borrowed("could not inspect Apple Health export; retry with a valid export")
            }
            Self::PdfRequiresDocumentImporter { path } => Cow::Owned(format!(
                "PDF import requires the document importer: {}",
                path.display()
            )),
            Self::OuraRequiresSync => Cow::Borrowed(OURA_SYNC_REMEDY),
            Self::InvalidTimestampShape => {
                Cow::Borrowed("timestamp must be YYYYMMDD_HHMMSS format")
            }
            Self::InvalidTimestampCalendar { message } => Cow::Borrowed(message),
            Self::ModelDetectionFailed { .. } => Cow::Borrowed(
                "could not detect timestamp; provide --timestamp or configure a model",
            ),
            Self::CouldNotDetectTimestamp => Cow::Borrowed(
                "Could not detect timestamp. Please provide --timestamp YYYYMMDD_HHMMSS",
            ),
            Self::Hash(_) => Cow::Borrowed("could not hash source"),
            Self::StreamName(_) => Cow::Borrowed("could not derive import stream name"),
            Self::UnclaimedDirectory => Cow::Borrowed(
                "path is a directory and no importer claimed it; select an importer or import a file",
            ),
            Self::UnrecognisedStructuredExport => Cow::Borrowed(
                "could not tell what kind of export this is; name it with --source, for example --source chatgpt",
            ),
        }
    }
}

/// Resolves a source without staging it or writing any journal state.
pub fn resolve_import<A, C, D, M, L, T, AE, CE, ME>(
    options: &ResolutionOptions<'_>,
    seams: &mut ResolutionSeams<A, C, D, M, L, T>,
) -> Result<ResolutionOutcome, ResolutionError<AE, ME>>
where
    A: FnMut(&Path) -> Result<bool, AE>,
    C: FnMut(RegistrySource, &Path) -> Result<bool, CE>,
    D: FnMut(&Path, Option<&str>) -> Option<DetectedTimestamp>,
    M: FnMut(&Path, Option<&str>) -> Result<Option<DetectedTimestamp>, ModelDetectionError<ME>>,
    L: FnMut(&SourceHash) -> Option<ManifestSummary>,
    T: FnMut() -> Timestamp,
{
    resolve_import_checked(
        options,
        seams,
        &mut crate::dedupe::SourceCheck::new(&|| true),
    )
}

pub fn resolve_import_checked<A, C, D, M, L, T, AE, CE, ME>(
    options: &ResolutionOptions<'_>,
    seams: &mut ResolutionSeams<A, C, D, M, L, T>,
    check: &mut crate::dedupe::SourceCheck<'_>,
) -> Result<ResolutionOutcome, ResolutionError<AE, ME>>
where
    A: FnMut(&Path) -> Result<bool, AE>,
    C: FnMut(RegistrySource, &Path) -> Result<bool, CE>,
    D: FnMut(&Path, Option<&str>) -> Option<DetectedTimestamp>,
    M: FnMut(&Path, Option<&str>) -> Result<Option<DetectedTimestamp>, ModelDetectionError<ME>>,
    L: FnMut(&SourceHash) -> Option<ManifestSummary>,
    T: FnMut() -> Timestamp,
{
    if !options.media.exists() {
        return Err(ResolutionError::MissingPath);
    }
    let mut selected = None;
    if options.source.is_none()
        && (options.media.is_dir() || has_extension(options.media, "zip"))
        && (seams.apple_detector)(options.media).map_err(ResolutionError::AppleDetection)?
    {
        return Ok(ResolutionOutcome::RouteAppleHealth);
    }
    if let Some(name) = options.source {
        selected = RegistrySource::from_name(name);
    }
    if selected.is_none() {
        let sweep =
            options.media.is_dir() || !has_extension_in(options.media, DETECTION_SKIP_EXTENSIONS);
        if sweep {
            for name in ORDERED_FILE_IMPORTER_NAMES {
                let Some(source) = RegistrySource::from_name(name) else {
                    continue;
                };
                if (seams.claims)(source, options.media).unwrap_or(false) {
                    selected = Some(source);
                    break;
                }
            }
        }
    }
    if selected.is_none() && has_document_extension(options.media) {
        return Err(ResolutionError::PdfRequiresDocumentImporter {
            path: options.media.to_owned(),
        });
    }
    match selected {
        Some(RegistrySource::AppleHealth) => return Ok(ResolutionOutcome::RouteAppleHealth),
        Some(RegistrySource::Oura) => return Err(ResolutionError::OuraRequiresSync),
        _ => {}
    }
    let admitted_structured = if selected.is_none()
        && !options.media.is_dir()
        && has_extension_in(options.media, STRUCTURED_EXPORT_EXTENSIONS)
    {
        if !is_admitted_structured_export(options.media) {
            return Err(ResolutionError::UnrecognisedStructuredExport);
        }
        true
    } else {
        false
    };
    if selected.is_none() && !options.dry_run {
        let hash = check.hash(options.media).map_err(ResolutionError::Hash)?;
        if !options.force
            && (seams.manifest_lookup)(&hash).is_some_and(|manifest| manifest.entry_count > 0)
        {
            return Ok(ResolutionOutcome::Skipped {
                reason: SkipReason::AlreadyImported,
                detected_timestamp: None,
            });
        }
    }
    let timestamp = if let Some(raw) = options.timestamp {
        validate(raw)?
    } else if selected == Some(RegistrySource::Image) {
        let detected = (seams.deterministic_detector)(
            options.media,
            options.media.file_name().and_then(|value| value.to_str()),
        );
        match detected {
            Some(answer) => answer.timestamp,
            None if options.deterministic_only => {
                return Ok(ResolutionOutcome::Skipped {
                    reason: SkipReason::NoDeterministicMatch,
                    detected_timestamp: None,
                });
            }
            None => match options.fallback_timestamp {
                Some(raw) => validate(raw)?,
                None => return Err(ResolutionError::CouldNotDetectTimestamp),
            },
        }
    } else if selected.is_some() {
        match options.fallback_timestamp {
            Some(raw) => validate(raw)?,
            None => (seams.generated_timestamp)(),
        }
    } else {
        let detected = (seams.deterministic_detector)(
            options.media,
            options.media.file_name().and_then(|value| value.to_str()),
        );
        match detected {
            Some(answer) if options.auto.adopts() => answer.timestamp,
            Some(answer) => {
                return Ok(ResolutionOutcome::Skipped {
                    reason: SkipReason::TimestampRequired,
                    detected_timestamp: Some(answer.timestamp),
                });
            }
            None if options.deterministic_only => {
                return Ok(ResolutionOutcome::Skipped {
                    reason: SkipReason::NoDeterministicMatch,
                    detected_timestamp: None,
                });
            }
            None => {
                let model_detected =
                    match (seams.model_detector)(options.media, options.auto.guidance()) {
                        Ok(answer) => answer,
                        Err(ModelDetectionError::Unavailable) => None,
                        Err(ModelDetectionError::Failed(source)) => {
                            return Err(ResolutionError::ModelDetectionFailed { source });
                        }
                    };
                match model_detected {
                    Some(answer) if options.auto.adopts() => answer.timestamp,
                    Some(answer) => {
                        return Ok(ResolutionOutcome::Skipped {
                            reason: SkipReason::TimestampRequired,
                            detected_timestamp: Some(answer.timestamp),
                        });
                    }
                    None => {
                        if let Some(fallback) = options.fallback_timestamp
                            && let Ok(ts) = validate_timestamp(fallback)
                        {
                            ts
                        } else {
                            return Err(ResolutionError::CouldNotDetectTimestamp);
                        }
                    }
                }
            }
        }
    };
    if selected.is_none() && options.media.is_dir() {
        // Deliberate divergence from cli.py:681-690: its derived label is unreachable because staging raises IsADirectoryError.
        return Err(ResolutionError::UnclaimedDirectory);
    }
    let source = match selected {
        Some(source) => ResolvedSource::Registry(source),
        None if has_extension_in(options.media, TEXT_STREAM_EXTENSIONS) || admitted_structured => {
            ResolvedSource::GenericText
        }
        None => ResolvedSource::GenericAudio,
    };
    let label = match source {
        ResolvedSource::Registry(value) => value.name(),
        ResolvedSource::GenericText => "text",
        ResolvedSource::GenericAudio => "audio",
    };
    Ok(ResolutionOutcome::Resolved {
        source,
        timestamp,
        stream: import_stream_name(label).map_err(ResolutionError::StreamName)?,
    })
}

fn validate<AE, ME>(raw: &str) -> Result<Timestamp, ResolutionError<AE, ME>> {
    validate_timestamp(raw).map_err(|error| match error {
        TimestampError::Shape => ResolutionError::InvalidTimestampShape,
        TimestampError::Calendar { message } => {
            ResolutionError::InvalidTimestampCalendar { message }
        }
    })
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
}
fn has_extension(path: &Path, expected: &str) -> bool {
    extension(path).as_deref() == Some(expected)
}

fn has_document_extension(path: &Path) -> bool {
    extension(path).as_deref().is_some_and(|ext| {
        ext == "pdf" || solstone_core_doc_extract::is_unambiguous_document_extension(ext)
    })
}

fn has_extension_in(path: &Path, expected: &[&str]) -> bool {
    extension(path).is_some_and(|extension| expected.contains(&extension.as_str()))
}
