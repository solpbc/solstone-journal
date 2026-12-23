// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Prepare a file inside a source-owned segment without installing an original,
//! creating segments, recording places/faces, or inventing a capture time.

use std::collections::BTreeSet;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use image::{AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use solstone_core_format::attachment::{FileType, PrepareFailure as Failure, file_type};
pub use solstone_core_format::attachment::{
    PrepareFailure, PreparedAttachment, SharedAttachmentReader,
};
use solstone_core_generate::{
    ClientError, GenerateResponse, ReasonCodeValue, RefusalReason, RefusedResponse,
};
use solstone_core_import::triage::{self, Kind};

use crate::document::{
    self, InstalledLocalPdfOcr, PdfCommand, PdfPageOcr, PdfPageOcrError, PdfRenderOptions,
    PdfWorker, WorkerFailure,
};
use crate::image::{self as images, WireClient};

pub const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = solstone_core_format::folder::MAX_NOTE_BYTES;
const MAX_SOURCE_PIXELS: u64 = 25_000_000;
const MAX_OCR_PAGES: usize = 8;
const OCR_DPI: i32 = 120;
const MAX_OCR_PIXELS: f64 = 8_000_000.0;
const MAX_RASTER_BYTES: usize = 32 * 1024 * 1024;
const MAX_PREVIEW_EDGE: u32 = 320;
const DESCRIPTION_EDGE: u32 = 512;
const OCR_EDGE: u32 = 1920;

type LocalOcr<'a> = dyn FnMut(&[u8]) -> Result<String, Failure> + 'a;
type SenseLocalOcr<'a> = dyn FnMut(&[u8]) -> Result<String, SenseAttachmentFailure> + 'a;

const PDF_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Sense-facing failure polarity for attachment preparation.
/// Leaves `solstone_core_format::attachment::PrepareFailure` untouched for existing callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SenseAttachmentFailure {
    /// Encrypted PDF or document; deterministic permanent refusal.
    Encrypted,
    /// Unsupported format or animated image; deterministic permanent refusal.
    Unsupported,
    /// File, decoded text, or pixel count exceeded hard limits; deterministic refusal.
    OverBudget,
    /// Definitive local parse/extraction/empty failure (never transient).
    Unreadable,
    /// Vision returned an empty completion string (deterministic in Sense; maps to
    /// `PrepareFailure::DescriptionUnavailable` for legacy `prepare()` callers).
    EmptyVision,
    /// Host/engine/config blocking hold (`blocking: true` refusals excl. schema validation, a
    /// local model that is still starting,
    /// `unknown_member`, and `ClientError::Resolve`/`Decode`). Raw file stays intact.
    Blocked { thinking_off: bool },
    /// Required local tool (`solstone-core-pdf` or local OCR runtime) is not installed on
    /// this host. Raw file stays intact.
    ReaderUnavailable { pdf_worker_missing: bool },
    /// Non-blocking per-image vision refusal (`SchemaValidationFailed`, content/safety block,
    /// HTTP 400, incomplete/budgeted output). Subject to bounded exponential backoff.
    VisionRefused,
    /// Transient local worker/OCR crash or timeout, a local model that is still starting,
    /// network error, or queue/transport timeout.
    /// Raw file stays intact; never settles permanently.
    Unavailable,
}

impl SenseAttachmentFailure {
    /// Lossy projection onto the legacy 6-variant `PrepareFailure`.
    pub fn to_prepare_failure(self) -> Failure {
        match self {
            Self::Encrypted => Failure::Encrypted,
            Self::Unsupported => Failure::Unsupported,
            Self::OverBudget => Failure::OverBudget,
            Self::Unreadable => Failure::Unreadable,
            Self::EmptyVision | Self::VisionRefused => Failure::DescriptionUnavailable,
            Self::Blocked { .. } | Self::ReaderUnavailable { .. } | Self::Unavailable => {
                Failure::Unavailable
            }
        }
    }
}

/// Exhaustively classify a generate-wire refusal per `generate_contract.json`.
pub fn classify_vision_refusal(refusal: &RefusedResponse) -> SenseAttachmentFailure {
    if refusal.reason == RefusalReason::SchemaValidationFailed {
        return SenseAttachmentFailure::VisionRefused;
    }
    let code = refusal.reason_code.as_ref().map(ReasonCodeValue::as_wire);
    let thinking_off = refusal.reason == RefusalReason::NoEngineConfigured
        || code == Some("thinking_engine_not_chosen");
    // Loading takes seconds, so it is worth asking again soon.
    if code.is_some_and(solstone_core_depict::local_model_starting) {
        return SenseAttachmentFailure::Unavailable;
    }
    if refusal.blocking || thinking_off {
        return SenseAttachmentFailure::Blocked { thinking_off };
    }
    match code {
        Some(
            "provider_response_invalid"
            | "provider_request_rejected"
            | "no_output"
            | "incomplete_json_length"
            | "incomplete_text_length"
            | "thinking_consumed_budget"
            | "token_budget_exceeded"
            | "context_budget_exceeded"
            | "context_fitted_overflow"
            | "context_preserved_overflow"
            | "context_window_exceeded"
            | "max_turns_exhausted",
        ) => SenseAttachmentFailure::VisionRefused,
        Some(
            "local_artifact_proof_unavailable"
            | "local_endpoint_contract_failed"
            | "network_unreachable"
            | "local_queue_timeout"
            | "local_request_timeout"
            | "local_capacity_exhausted"
            | "wall_clock_exceeded"
            | "brain_refresh_timeout"
            | "confidential_channel_closed"
            | "pipeline_unavailable"
            | "unknown",
        ) => SenseAttachmentFailure::Unavailable,
        None => match refusal.reason {
            RefusalReason::ProviderResponseInvalid
            | RefusalReason::IncompleteJson
            | RefusalReason::IncompleteText => SenseAttachmentFailure::VisionRefused,
            _ => SenseAttachmentFailure::Unavailable,
        },
        Some(_) => SenseAttachmentFailure::Unavailable,
    }
}

/// Classify a raw vision wire result into a parsed reading or `SenseAttachmentFailure`.
pub fn classify_vision_response(
    response: Result<GenerateResponse, ClientError>,
) -> Result<(String, Option<String>), SenseAttachmentFailure> {
    match response {
        Ok(GenerateResponse::Generated(generated)) => {
            let reading = images::parse_vision_text(&generated.text)
                .ok_or(SenseAttachmentFailure::EmptyVision)?;
            Ok((reading.description, reading.visible_text))
        }
        Ok(GenerateResponse::Refused(refusal)) => Err(classify_vision_refusal(&refusal)),
        Ok(GenerateResponse::Cancelled) => Err(SenseAttachmentFailure::Unavailable),
        Err(ClientError::Resolve(_) | ClientError::Decode(_)) => {
            Err(SenseAttachmentFailure::Blocked {
                thinking_off: false,
            })
        }
        Err(
            ClientError::Protocol(_)
            | ClientError::Io { .. }
            | ClientError::ProcessIo(_)
            | ClientError::InvalidResponse(_)
            | ClientError::UnexpectedChild(_),
        ) => Err(SenseAttachmentFailure::Unavailable),
    }
}

/// Capture the owning journal and the bounded PDF worker's actual availability.
pub fn installed_reader(journal: std::path::PathBuf) -> SharedAttachmentReader {
    SharedAttachmentReader {
        read: std::sync::Arc::new(move |name, mime, bytes| {
            prepare_installed(&journal, name, mime, bytes)
        }),
        pdf_unavailable: document::installed_pdf_worker(PDF_TIMEOUT).is_err(),
    }
}

/// Sense entry point using the host's installed PDF worker, local OCR, and vision wire client.
pub fn prepare_sense_installed(
    journal: &Path,
    name: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<PreparedAttachment, SenseAttachmentFailure> {
    let mut local = InstalledLocalPdfOcr::for_journal(journal);
    let mut ocr = |png: &[u8]| {
        local.recognize_png(png).map_err(|err| match err {
            PdfPageOcrError::NotInstalled => SenseAttachmentFailure::ReaderUnavailable {
                pdf_worker_missing: false,
            },
            _ => SenseAttachmentFailure::Unavailable,
        })
    };
    prepare_sense(
        name,
        mime,
        bytes,
        &|| {
            document::installed_pdf_worker(PDF_TIMEOUT).map_err(|_| {
                SenseAttachmentFailure::ReaderUnavailable {
                    pdf_worker_missing: true,
                }
            })
        },
        &images::JournalWireClient(journal),
        &mut ocr,
    )
}

/// Use the same installed readers from the user-initiated and scheduled syncs.
/// A journal built without the local OCR runtime retains native PDF text.
pub fn prepare_installed(
    journal: &Path,
    name: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<PreparedAttachment, Failure> {
    prepare_sense_installed(journal, name, mime, bytes)
        .map_err(SenseAttachmentFailure::to_prepare_failure)
}

/// Read one source occurrence with Sense failure polarity.
pub fn prepare_sense(
    name: &str,
    mime: &str,
    bytes: &[u8],
    pdf: &dyn Fn() -> Result<Box<dyn PdfWorker>, SenseAttachmentFailure>,
    wire: &dyn WireClient,
    ocr: &mut SenseLocalOcr<'_>,
) -> Result<PreparedAttachment, SenseAttachmentFailure> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SenseAttachmentFailure::OverBudget);
    }
    if bytes.is_empty() {
        return Err(SenseAttachmentFailure::Unreadable);
    }
    if !solstone_core_import::work_continues() {
        return Err(SenseAttachmentFailure::Unavailable);
    }
    match file_type(name, mime).ok_or(SenseAttachmentFailure::Unsupported)? {
        FileType::Pdf => {
            if !bytes.starts_with(b"%PDF-") {
                return Err(SenseAttachmentFailure::Unreadable);
            }
            prepare_pdf(bytes, pdf()?.as_ref(), ocr)
        }
        FileType::Document => prepare_document(name, mime, bytes),
        FileType::Text => {
            if bytes.len() > MAX_TEXT_BYTES {
                return Err(SenseAttachmentFailure::OverBudget);
            }
            let text = triage::decode_text(bytes).ok_or(SenseAttachmentFailure::Unreadable)?;
            if text.trim().is_empty() || text.chars().any(|c| c.is_control() && !c.is_whitespace())
            {
                return Err(SenseAttachmentFailure::Unreadable);
            }
            let verdict = triage::classify(bytes, name, Path::new(""), None, None);
            if verdict.reasons.contains(&"email_headers")
                || verdict.reasons.contains(&"document_format")
            {
                return Err(SenseAttachmentFailure::Unsupported);
            }
            let kind = match verdict.kind {
                Kind::Notes => "notes",
                Kind::Documents => "documents",
                _ => return Err(SenseAttachmentFailure::Unsupported),
            };
            Ok(PreparedAttachment {
                kind,
                text: text.into_owned(),
                preview_jpeg: None,
                partial: false,
                thoughts: 0,
            })
        }
        kind => {
            let format = match kind {
                FileType::Jpeg => ImageFormat::Jpeg,
                FileType::Png => ImageFormat::Png,
                FileType::Gif => ImageFormat::Gif,
                FileType::WebP => ImageFormat::WebP,
                _ => unreachable!("PDF and text handled above"),
            };
            prepare_image(name, bytes, format, wire, ocr)
        }
    }
}

/// Read one source occurrence. The supplied OCR callback is local. Only an
/// admitted photograph reaches the configured journal image description client.
pub fn prepare(
    name: &str,
    mime: &str,
    bytes: &[u8],
    pdf: &dyn Fn() -> Result<Box<dyn PdfWorker>, Failure>,
    wire: &dyn WireClient,
    ocr: &mut LocalOcr<'_>,
) -> Result<PreparedAttachment, Failure> {
    let from_legacy = |err: Failure| match err {
        Failure::Encrypted => SenseAttachmentFailure::Encrypted,
        Failure::DescriptionUnavailable => SenseAttachmentFailure::VisionRefused,
        Failure::Unsupported => SenseAttachmentFailure::Unsupported,
        Failure::Unreadable => SenseAttachmentFailure::Unreadable,
        Failure::OverBudget => SenseAttachmentFailure::OverBudget,
        Failure::Unavailable => SenseAttachmentFailure::Unavailable,
    };
    let mut sense_ocr = |png: &[u8]| ocr(png).map_err(from_legacy);
    prepare_sense(
        name,
        mime,
        bytes,
        &|| pdf().map_err(from_legacy),
        wire,
        &mut sense_ocr,
    )
    .map_err(SenseAttachmentFailure::to_prepare_failure)
}

fn prepare_document(
    name: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<PreparedAttachment, SenseAttachmentFailure> {
    use solstone_core_doc_extract::{DocumentFormat, ExtractError, ExtractLimits, ExtractOutcome};

    let mut limits = ExtractLimits::for_current_platform();
    limits.max_input_bytes = limits.max_input_bytes.min(MAX_FILE_BYTES as u64);

    let hint = if DocumentFormat::from_filename(name).is_some() {
        Some(name)
    } else {
        synthetic_hint_for_mime(mime)
    };

    let outcome = solstone_core_doc_extract::extract_bytes(bytes, hint, &limits).map_err(
        |err| match err {
            ExtractError::LimitExceeded(_) => SenseAttachmentFailure::OverBudget,
            ExtractError::Invalid(_) => SenseAttachmentFailure::Unreadable,
            ExtractError::Internal(_) => SenseAttachmentFailure::Unavailable,
        },
    )?;

    if !solstone_core_import::work_continues() {
        return Err(SenseAttachmentFailure::Unavailable);
    }

    match outcome {
        ExtractOutcome::Extracted(doc) => {
            let raw = if doc.markdown.trim().is_empty() {
                doc.plain_text
            } else {
                doc.markdown
            };
            let (text, byte_truncated) = truncate_utf8_bytes(&raw, MAX_TEXT_BYTES);
            if text.trim().is_empty() {
                return Err(SenseAttachmentFailure::Unreadable);
            }
            Ok(PreparedAttachment {
                kind: "documents",
                text,
                preview_jpeg: None,
                partial: doc.truncated || byte_truncated,
                thoughts: 0,
            })
        }
        ExtractOutcome::Encrypted => Err(SenseAttachmentFailure::Encrypted),
        ExtractOutcome::Empty { .. } => Err(SenseAttachmentFailure::Unreadable),
        ExtractOutcome::Unsupported => Err(SenseAttachmentFailure::Unsupported),
    }
}

fn synthetic_hint_for_mime(mime: &str) -> Option<&'static str> {
    let base = mime
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "application/msword" => Some("attachment.doc"),
        "application/vnd.ms-excel" => Some("attachment.xls"),
        "application/vnd.ms-powerpoint" => Some("attachment.ppt"),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
            Some("attachment.docx")
        }
        "application/vnd.ms-word.document.macroenabled.12" => Some("attachment.docm"),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
            Some("attachment.xlsx")
        }
        "application/vnd.ms-excel.sheet.macroenabled.12" => Some("attachment.xlsm"),
        "application/vnd.ms-excel.sheet.binary.macroenabled.12" => Some("attachment.xlsb"),
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
            Some("attachment.pptx")
        }
        "application/vnd.ms-powerpoint.presentation.macroenabled.12" => Some("attachment.pptm"),
        "application/vnd.openxmlformats-officedocument.presentationml.slideshow" => {
            Some("attachment.ppsx")
        }
        "application/epub+zip" => Some("attachment.epub"),
        "application/vnd.oasis.opendocument.text" => Some("attachment.odt"),
        "application/vnd.oasis.opendocument.spreadsheet" => Some("attachment.ods"),
        "application/vnd.oasis.opendocument.presentation" => Some("attachment.odp"),
        "application/rtf" | "text/rtf" | "application/x-rtf" => Some("attachment.rtf"),
        "message/rfc822" => Some("attachment.eml"),
        "text/csv" | "application/csv" => Some("attachment.csv"),
        "text/tab-separated-values" => Some("attachment.tsv"),
        "text/html" => Some("attachment.html"),
        _ => None,
    }
}

fn truncate_utf8_bytes(text: &str, max_bytes: usize) -> (String, bool) {
    if text.len() <= max_bytes {
        return (text.trim_end().to_owned(), false);
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    (text[..end].trim_end().to_owned(), true)
}

fn gif_moves(bytes: &[u8]) -> Result<bool, SenseAttachmentFailure> {
    let rejection = |_| SenseAttachmentFailure::Unreadable;
    let gif = image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(rejection)?;
    let mut frames = gif.into_frames();
    frames
        .next()
        .ok_or(SenseAttachmentFailure::Unreadable)?
        .map_err(rejection)?;
    Ok(frames.next().transpose().map_err(rejection)?.is_some())
}

/// Whether these bytes are a GIF that [`prepare_sense_installed`] would read.
pub(crate) fn is_still_gif(bytes: &[u8]) -> bool {
    let dimensions = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Gif)
        .into_dimensions()
        .is_ok_and(|(w, h)| u64::from(w) * u64::from(h) <= MAX_SOURCE_PIXELS);
    dimensions && gif_moves(bytes) == Ok(false)
}

fn prepare_image(
    name: &str,
    bytes: &[u8],
    expected: ImageFormat,
    wire: &dyn WireClient,
    ocr: &mut SenseLocalOcr<'_>,
) -> Result<PreparedAttachment, SenseAttachmentFailure> {
    let format = image::guess_format(bytes).map_err(|_| SenseAttachmentFailure::Unreadable)?;
    if format != expected {
        return Err(SenseAttachmentFailure::Unreadable);
    }
    let rejection = |_| SenseAttachmentFailure::Unreadable;
    let reader = || ImageReader::with_format(Cursor::new(bytes), format);
    let (w, h) = reader().into_dimensions().map_err(rejection)?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_SOURCE_PIXELS {
        return Err(SenseAttachmentFailure::OverBudget);
    }
    let animated = match format {
        ImageFormat::Png => image::codecs::png::PngDecoder::new(Cursor::new(bytes))
            .and_then(|d| d.is_apng())
            .map_err(rejection)?,
        ImageFormat::WebP => image::codecs::webp::WebPDecoder::new(Cursor::new(bytes))
            .map_err(rejection)?
            .has_animation(),
        ImageFormat::Gif => gif_moves(bytes)?,
        _ => false,
    };
    if animated {
        return Err(SenseAttachmentFailure::Unsupported);
    }
    let mut decoder = reader().into_decoder().map_err(rejection)?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut pixels = DynamicImage::from_decoder(decoder).map_err(rejection)?;
    pixels.apply_orientation(orientation);
    let screen = solstone_core_format::screenshots::is_screen_still_file_name(name)
        || matches!(
            triage::classify(bytes, name, Path::new(""), None, None).kind,
            Kind::Screen | Kind::Screenshots
        );
    let preview_jpeg = Some(pixel_copy(&pixels, MAX_PREVIEW_EDGE, ImageFormat::Jpeg)?);
    let (text, thoughts) = if screen {
        (ocr(&pixel_copy(&pixels, OCR_EDGE, ImageFormat::Png)?)?, 0)
    } else {
        let jpeg = pixel_copy(&pixels, DESCRIPTION_EDGE, ImageFormat::Jpeg)?;
        let (mut text, visible_text) =
            classify_vision_response(images::execute_vision_pixels(&jpeg, wire))?;
        if let Some(visible) = visible_text {
            text.push_str("\n\n");
            text.push_str(&visible);
        }
        (text, 1)
    };
    Ok(PreparedAttachment {
        kind: if screen { "screenshots" } else { "photos" },
        text,
        preview_jpeg,
        partial: false,
        thoughts,
    })
}

fn pixel_copy(
    image: &DynamicImage,
    max: u32,
    format: ImageFormat,
) -> Result<Vec<u8>, SenseAttachmentFailure> {
    let smaller = image
        .thumbnail(image.width().min(max), image.height().min(max))
        .into_rgb8();
    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(smaller)
        .write_to(&mut buffer, format)
        .map_err(|_| SenseAttachmentFailure::Unreadable)?;
    Ok(buffer.into_inner())
}

fn prepare_pdf(
    bytes: &[u8],
    worker: &dyn PdfWorker,
    ocr: &mut SenseLocalOcr<'_>,
) -> Result<PreparedAttachment, SenseAttachmentFailure> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("solstone-attachment-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let dir = builder
        .tempdir()
        .map_err(|_| SenseAttachmentFailure::Unavailable)?;
    #[cfg(windows)]
    let dir = std::sync::Arc::new(dir);
    let file = dir.path().join("input.pdf");
    // Only the private staging directory supplies paths to the worker.
    let mut staged = tempfile::NamedTempFile::new_in(dir.path())
        .map_err(|_| SenseAttachmentFailure::Unavailable)?;
    staged
        .write_all(bytes)
        .map_err(|_| SenseAttachmentFailure::Unavailable)?;
    staged
        .persist(&file)
        .map_err(|_| SenseAttachmentFailure::Unavailable)?;
    let extract = |render| {
        let request = document::worker_request(PdfCommand::Extract, &file, None, render);
        // A killed Windows Job can still be retiring after its timeout.
        #[cfg(windows)]
        let request = document::PdfWorkerRequest {
            resources: document::PdfWorkerResources {
                _directory: Some(dir.clone()),
            },
            ..request
        };
        worker.execute(&request)
    };
    let native = extract(None).map_err(|err| match err {
        WorkerFailure::Process {
            exit_code: Some(3), ..
        } => SenseAttachmentFailure::Encrypted,
        WorkerFailure::Process {
            exit_code: Some(4), ..
        } => SenseAttachmentFailure::Unreadable,
        _ => SenseAttachmentFailure::Unavailable,
    })?;
    if native.encrypted {
        return Err(SenseAttachmentFailure::Encrypted);
    }
    if native.page_count == 0 {
        return Err(SenseAttachmentFailure::Unreadable);
    }
    let sparse: BTreeSet<_> = native
        .pages
        .iter()
        .filter(|p| {
            p.error.is_none()
                && p.text.as_deref().unwrap_or_default().trim().is_empty()
                && p.width_pt > 0.0
                && p.height_pt > 0.0
                && p.width_pt * p.height_pt * (f64::from(OCR_DPI) / 72.0).powi(2) <= MAX_OCR_PIXELS
        })
        .take(MAX_OCR_PAGES)
        .map(|p| p.index)
        .collect();
    let mut saw_transient_err = false;
    let mut saw_ocr_not_installed = false;
    let rendered = if sparse.is_empty() {
        false
    } else {
        match extract(Some(PdfRenderOptions {
            pages: sparse.clone(),
            render_dir: dir.path().to_owned(),
            dpi: OCR_DPI,
        })) {
            Ok(_) => true,
            // Exit 4 on rasterization is deterministic: keep native text from other
            // pages with `partial = true`, and settle `Unreadable` if no text exists.
            Err(WorkerFailure::Process {
                exit_code: Some(4), ..
            }) => false,
            Err(_) => {
                saw_transient_err = true;
                false
            }
        }
    };
    let mut partial = native.pages.len() != native.page_count;
    let mut contents = String::new();
    for page in &native.pages {
        if !solstone_core_import::work_continues() {
            return Err(SenseAttachmentFailure::Unavailable);
        }
        let text = if let Some(text) = page.text.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(text.trim_end().to_string())
        } else if rendered && sparse.contains(&page.index) {
            let png_path = dir.path().join(format!("page-{:04}.png", page.index));
            let mut png = Vec::new();
            let read_ok = std::fs::File::open(&png_path)
                .and_then(|file| file.take(MAX_RASTER_BYTES as u64 + 1).read_to_end(&mut png))
                .is_ok();
            if !read_ok || png.len() > MAX_RASTER_BYTES {
                // Missing or > MAX_RASTER_BYTES raster is deterministic for this page.
                None
            } else {
                match ocr(&png) {
                    Ok(text) => Some(text),
                    Err(SenseAttachmentFailure::ReaderUnavailable { .. }) => {
                        saw_ocr_not_installed = true;
                        None
                    }
                    Err(SenseAttachmentFailure::Unavailable) => {
                        saw_transient_err = true;
                        None
                    }
                    Err(_) => None,
                }
            }
        } else {
            None
        };
        if page.error.is_some() || text.is_none() {
            partial = true;
        }
        if let Some(text) = text.filter(|s| !s.trim().is_empty()) {
            let page_text = format!("Page {}\n{}\n\n", page.index, text);
            if contents.len() + page_text.len() > MAX_TEXT_BYTES {
                partial = true;
                break;
            }
            contents.push_str(&page_text);
        }
    }
    if contents.is_empty() {
        return Err(if saw_transient_err {
            SenseAttachmentFailure::Unavailable
        } else if saw_ocr_not_installed {
            SenseAttachmentFailure::ReaderUnavailable {
                pdf_worker_missing: false,
            }
        } else {
            SenseAttachmentFailure::Unreadable
        });
    }
    Ok(PreparedAttachment {
        kind: "documents",
        text: contents.trim_end().to_string(),
        preview_jpeg: None,
        partial,
        thoughts: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NullWireClient;
    use crate::document::{PdfPage, PdfPayload, PdfWorkerRequest};

    fn unused_pdf() -> Result<Box<dyn PdfWorker>, Failure> {
        panic!("unexpected PDF worker")
    }
    fn unused_ocr(_: &[u8]) -> Result<String, Failure> {
        panic!("unexpected OCR")
    }

    #[test]
    fn only_recognized_notes_and_documents_are_admitted() {
        let read = |name: &str, mime: &str, bytes: &[u8]| {
            prepare(
                name,
                mime,
                bytes,
                &unused_pdf,
                &NullWireClient,
                &mut unused_ocr,
            )
        };
        let file = read(
            "weekly.md",
            "application/octet-stream",
            b"Remember to bring the drawings.",
        )
        .unwrap();
        assert_eq!(file.kind, "notes");
        assert_eq!(file.thoughts, 0);
        assert_eq!(file.text, "Remember to bring the drawings.");
        assert_eq!(
            read(
                "record.txt",
                "text/plain",
                b"WEBVTT\n\n00:00:00.000 --> 00:00:10.000\n<v Kay>Signed.\n"
            )
            .unwrap_err(),
            Failure::Unsupported
        );
        assert_eq!(
            read("orders.csv", "text/plain", b"total,10").unwrap_err(),
            Failure::Unsupported
        );
        assert_eq!(
            read("x.pdf", "image/png", b"%PDF-1.3").unwrap_err(),
            Failure::Unsupported
        );
        assert_eq!(
            read("x.txt", "text/plain", b"\x7f\x01").unwrap_err(),
            Failure::Unreadable
        );
        assert_eq!(
            read("note.txt", "text/plain", b"\xff\xfeN\0o\0t\0e\0")
                .unwrap()
                .text,
            "Note"
        );
    }

    struct MixedPdf;
    impl PdfWorker for MixedPdf {
        fn execute(&self, request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
            assert_eq!(std::fs::read(&request.source).unwrap(), b"%PDF-fixture");
            if let Some(render) = &request.render {
                assert_eq!(render.pages, BTreeSet::from([2]));
                std::fs::write(render.render_dir.join("page-0002.png"), b"read the raster")
                    .unwrap();
            }
            let pages = vec![
                PdfPage {
                    index: 1,
                    chars: 7,
                    text: Some("Paid $35".to_owned()),
                    ..Default::default()
                },
                PdfPage {
                    index: 2,
                    width_pt: 600.,
                    height_pt: 800.,
                    ..Default::default()
                },
            ];
            Ok(PdfPayload {
                page_count: 2,
                pages,
                ..Default::default()
            })
        }
    }
    #[test]
    fn short_pdf_text_survives_a_missing_reader_and_only_sparse_pages_get_ocr() {
        for ready in [true, false] {
            let file = prepare(
                "invoice.pdf",
                "application/pdf",
                b"%PDF-fixture",
                &|| Ok(Box::new(MixedPdf)),
                &NullWireClient,
                &mut |png| {
                    assert_eq!(png, b"read the raster");
                    if ready {
                        Ok("Second page".to_owned())
                    } else {
                        Err(Failure::Unavailable)
                    }
                },
            )
            .unwrap();
            assert!(file.text.contains("Paid $35"));
            assert_eq!(file.text.contains("Second page"), ready);
            assert_eq!(file.partial, !ready);
            assert_eq!(file.thoughts, 0);
        }
    }

    struct TestVision(&'static str);
    impl WireClient for TestVision {
        fn execute(
            &self,
            req: &solstone_core_generate::GenerateRequest,
        ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
        {
            use base64::Engine;
            use solstone_core_generate::{ContentPart, GenerateResponse, GeneratedResponse};
            let image = req
                .contents
                .iter()
                .find_map(|c| match c {
                    ContentPart::Image { data, .. } => Some(data),
                    _ => None,
                })
                .unwrap();
            let jpeg = base64::engine::general_purpose::STANDARD
                .decode(image)
                .unwrap();
            let pixels = image::load_from_memory(&jpeg).unwrap();
            assert_eq!((pixels.width(), pixels.height()), (512, 384));
            assert!(!jpeg.windows(8).any(|b| b == b"GPS_TEST"));
            Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: self.0.to_owned(),
                model: "fixture".into(),
                usage: serde_json::json!({}),
                finish_reason: "stop".into(),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            })))
        }
    }

    #[test]
    fn photograph_keeps_a_new_thumbnail_and_one_attributed_reading() {
        let img = DynamicImage::new_rgb8(800, 600);
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Jpeg).unwrap();
        let mut bytes = buf.into_inner();
        bytes.splice(2..2, [0xff, 0xfe, 0, 10].into_iter().chain(*b"GPS_TEST"));
        let response =
            r#"{"description":"The blue sheet","visible_text":"AGENDA","belonging_class":null}"#;
        let output = prepare(
            "site.jpg",
            "image/jpeg",
            &bytes,
            &unused_pdf,
            &TestVision(response),
            &mut unused_ocr,
        )
        .unwrap();
        assert_eq!(output.kind, "photos");
        assert_eq!(output.thoughts, 1);
        assert!(output.text.contains("The blue sheet") && output.text.contains("AGENDA"));
        let thumb = output.preview_jpeg.unwrap();
        assert!(!thumb.windows(8).any(|b| b == b"GPS_TEST"));
        assert_eq!(
            prepare(
                "site.jpg",
                "image/jpeg",
                &bytes,
                &unused_pdf,
                &TestVision(""),
                &mut unused_ocr
            )
            .unwrap_err(),
            Failure::DescriptionUnavailable
        );
        assert_eq!(
            prepare(
                "site.jpg",
                "image/jpeg",
                &bytes,
                &unused_pdf,
                &NullWireClient,
                &mut unused_ocr
            )
            .unwrap_err(),
            Failure::Unavailable
        );
    }

    #[test]
    fn screenshot_uses_only_ocr_and_keeps_small_preview() {
        let img = DynamicImage::new_rgb8(800, 600);
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png).unwrap();
        for name in [
            "Screenshot_20250407-123123.png",
            "screenshot_screen.png",
            "screenshot_cafed00d_screen.png",
        ] {
            let file = prepare(
                name,
                "image/png",
                buf.get_ref(),
                &unused_pdf,
                &NullWireClient,
                &mut |pixels| {
                    assert_eq!(image::guess_format(pixels).unwrap(), ImageFormat::Png);
                    Ok("A legible receipt".into())
                },
            )
            .unwrap();
            assert_eq!(file.kind, "screenshots");
            assert_eq!(file.text, "A legible receipt");
            assert_eq!(file.thoughts, 0);
            let thumb = image::load_from_memory(&file.preview_jpeg.unwrap()).unwrap();
            assert_eq!((thumb.width(), thumb.height()), (320, 240));
        }
    }

    fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write as _;
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, data) in entries {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn minimal_docx(body_text: &str) -> Vec<u8> {
        let doc_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body><w:p><w:r><w:t>{body_text}</w:t></w:r></w:p></w:body>
</w:document>"#
        );
        stored_zip(&[
            (
                "[Content_Types].xml",
                br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
            ),
            (
                "_rels/.rels",
                br#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
            ),
            ("word/document.xml", doc_xml.as_bytes()),
        ])
    }

    fn minimal_encrypted_ooxml() -> Vec<u8> {
        // Minimal MS-CFB header with Root Entry -> EncryptionInfo + EncryptedPackage.
        const SECTOR: usize = 512;
        const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
        const FATSECT: u32 = 0xFFFF_FFFD;
        const FREESECT: u32 = 0xFFFF_FFFF;
        const NOSTREAM: u32 = 0xFFFF_FFFF;
        let mut buf = vec![0u8; SECTOR * 3];
        buf[0..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
        buf[24..26].copy_from_slice(&0x003Eu16.to_le_bytes());
        buf[26..28].copy_from_slice(&0x0003u16.to_le_bytes());
        buf[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes());
        buf[30..32].copy_from_slice(&9u16.to_le_bytes());
        buf[32..34].copy_from_slice(&6u16.to_le_bytes());
        buf[44..48].copy_from_slice(&1u32.to_le_bytes()); // FAT count
        buf[48..52].copy_from_slice(&1u32.to_le_bytes()); // dir first sector = 1
        buf[56..60].copy_from_slice(&4096u32.to_le_bytes());
        buf[60..64].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
        buf[68..72].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
        buf[76..80].copy_from_slice(&0u32.to_le_bytes()); // DIFAT[0] = sector 0
        for slot in 1..109 {
            let off = 76 + slot * 4;
            buf[off..off + 4].copy_from_slice(&FREESECT.to_le_bytes());
        }
        // FAT at sector 0 (offset 512)
        buf[SECTOR..SECTOR + 4].copy_from_slice(&FATSECT.to_le_bytes());
        buf[SECTOR + 4..SECTOR + 8].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
        for i in 2..128 {
            let off = SECTOR + i * 4;
            buf[off..off + 4].copy_from_slice(&FREESECT.to_le_bytes());
        }
        // Directory at sector 1 (offset 1024)
        let write_entry =
            |slot: &mut [u8], name: &str, kind: u8, left: u32, right: u32, child: u32| {
                let utf16: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
                for (idx, u) in utf16.iter().enumerate() {
                    slot[idx * 2..idx * 2 + 2].copy_from_slice(&u.to_le_bytes());
                }
                slot[64..66].copy_from_slice(&((utf16.len() * 2) as u16).to_le_bytes());
                slot[66] = kind;
                slot[67] = 1;
                slot[68..72].copy_from_slice(&left.to_le_bytes());
                slot[72..76].copy_from_slice(&right.to_le_bytes());
                slot[76..80].copy_from_slice(&child.to_le_bytes());
                slot[116..120].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
            };
        let dir = 2 * SECTOR;
        write_entry(
            &mut buf[dir..dir + 128],
            "Root Entry",
            5,
            NOSTREAM,
            NOSTREAM,
            1,
        );
        write_entry(
            &mut buf[dir + 128..dir + 256],
            "EncryptionInfo",
            2,
            NOSTREAM,
            2,
            NOSTREAM,
        );
        write_entry(
            &mut buf[dir + 256..dir + 384],
            "EncryptedPackage",
            2,
            NOSTREAM,
            NOSTREAM,
            NOSTREAM,
        );
        buf
    }

    #[test]
    fn document_attachment_type_table_stays_in_sync_with_doc_extract_and_guards_spoofs() {
        // Every extension supported by solstone-core-doc-extract maps to FileType::Document.
        for ext in solstone_core_doc_extract::SUPPORTED_EXTENSIONS {
            let name = format!("file.{ext}");
            assert_eq!(
                file_type(&name, "application/octet-stream"),
                Some(FileType::Document),
                "missing attachment FileType::Document for .{ext}"
            );
            assert_eq!(
                file_type(&name, ""),
                Some(FileType::Document),
                "missing attachment FileType::Document (empty mime) for .{ext}"
            );
        }

        // Every canonical document MIME maps to FileType::Document (including unnamed
        // MIME-derived names and parameterized Content-Type headers) and has a synthetic hint.
        let mimes = [
            "application/msword",
            "application/vnd.ms-excel",
            "application/vnd.ms-powerpoint",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "application/vnd.ms-word.document.macroenabled.12",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "application/vnd.ms-excel.sheet.macroenabled.12",
            "application/vnd.ms-excel.sheet.binary.macroenabled.12",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "application/vnd.ms-powerpoint.presentation.macroenabled.12",
            "application/vnd.openxmlformats-officedocument.presentationml.slideshow",
            "application/epub+zip",
            "application/vnd.oasis.opendocument.text",
            "application/vnd.oasis.opendocument.spreadsheet",
            "application/vnd.oasis.opendocument.presentation",
            "application/rtf",
            "text/rtf",
            "application/x-rtf",
            "message/rfc822",
            "text/csv",
            "application/csv",
            "text/tab-separated-values",
            "text/html",
        ];
        for mime in mimes {
            assert_eq!(
                file_type("", mime),
                Some(FileType::Document),
                "empty name {mime}"
            );
            assert_eq!(
                file_type(mime, mime),
                Some(FileType::Document),
                "unnamed {mime}"
            );
            let with_param = format!("{mime}; charset=utf-8");
            assert_eq!(
                file_type(mime, &with_param),
                Some(FileType::Document),
                "parameterized {mime}"
            );
            let hint = synthetic_hint_for_mime(&with_param).expect(mime);
            assert!(
                solstone_core_doc_extract::DocumentFormat::from_filename(hint).is_some(),
                "hint {hint} for {mime} must resolve in solstone-core-doc-extract"
            );
        }

        // Outlook CSV MIME quirk is accepted, while spoofs and mismatches are rejected.
        assert_eq!(
            file_type("data.csv", "application/vnd.ms-excel"),
            Some(FileType::Document)
        );
        for (name, mime) in [
            ("meeting.ics", "text/html"),
            ("script.js", "text/csv"),
            ("orders.csv", "text/plain"),
            ("archive.pdf", "application/zip"),
        ] {
            assert_eq!(file_type(name, mime), None, "{name} ({mime}) must reject");
        }
    }

    #[test]
    fn pure_rust_document_attachments_prepare_without_pdf_or_model_including_unnamed_mimes_and_errors()
     {
        let read = |name: &str, mime: &str, bytes: &[u8]| {
            prepare(
                name,
                mime,
                bytes,
                &unused_pdf,
                &NullWireClient,
                &mut unused_ocr,
            )
        };

        // Named DOCX, RTF, and Outlook CSV.
        let docx = minimal_docx("Quarterly roadmap proposal.");
        let docx_out = read(
            "proposal.docx",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            &docx,
        )
        .unwrap();
        assert_eq!(docx_out.kind, "documents");
        assert_eq!(docx_out.thoughts, 0);
        assert!(!docx_out.partial);
        assert!(docx_out.text.contains("Quarterly roadmap proposal."));

        let rtf_out = read(
            "memo.rtf",
            "application/rtf",
            br"{\rtf1\ansi\ansicpg1252 Memo \'e4\par}",
        )
        .unwrap();
        assert_eq!(rtf_out.kind, "documents");
        assert_eq!(rtf_out.thoughts, 0);
        assert!(rtf_out.text.contains("Memo ä"));

        let outlook_csv = read(
            "data.csv",
            "application/vnd.ms-excel",
            b"Item,Qty\nBolt,4\n",
        )
        .unwrap();
        assert_eq!(outlook_csv.kind, "documents");
        assert_eq!(outlook_csv.thoughts, 0);
        assert!(outlook_csv.text.contains("| Bolt | 4 |"));

        // Extensionless / MIME-derived attachment names (as produced by attachment_parts.rs).
        let eml_bytes =
            b"From: Alice <a@example.org>\r\nSubject: Forwarded\r\n\r\nAttached message body.\r\n";
        let eml_out = read("message/rfc822", "message/rfc822", eml_bytes).unwrap();
        assert_eq!(eml_out.kind, "documents");
        assert_eq!(eml_out.thoughts, 0);
        assert!(eml_out.text.contains("Attached message body."));

        let unnamed_csv = read("text/csv", "text/csv; charset=utf-8", b"A,B\n1,2\n").unwrap();
        assert_eq!(unnamed_csv.kind, "documents");
        assert!(unnamed_csv.text.contains("| 1 | 2 |"));

        let unnamed_tsv = read(
            "text/tab-separated-values",
            "text/tab-separated-values",
            b"K\tV\nx\t9\n",
        )
        .unwrap();
        assert_eq!(unnamed_tsv.kind, "documents");
        assert!(unnamed_tsv.text.contains("| x | 9 |"));

        let unnamed_html = read(
            "text/html",
            "text/html; charset=utf-8",
            b"<p>Fragment paragraph.</p>",
        )
        .unwrap();
        assert_eq!(unnamed_html.kind, "documents");
        assert!(unnamed_html.text.contains("Fragment paragraph."));

        let docx_mime = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
        let unnamed_docx = read(docx_mime, docx_mime, &docx).unwrap();
        assert_eq!(unnamed_docx.kind, "documents");
        assert!(unnamed_docx.text.contains("Quarterly roadmap proposal."));
        assert_eq!(
            read(docx_mime, docx_mime, b"corrupt not a zip").unwrap_err(),
            Failure::Unreadable
        );

        // Encrypted, empty, and over-budget failure mapping.
        let encrypted = minimal_encrypted_ooxml();
        assert_eq!(
            read("locked.docx", docx_mime, &encrypted).unwrap_err(),
            Failure::Encrypted
        );
        let empty_docx = minimal_docx("");
        assert_eq!(
            read("blank.docx", docx_mime, &empty_docx).unwrap_err(),
            Failure::Unreadable
        );
        let deep_rtf = format!("{{\\rtf1{}x{}}}", "{".repeat(2000), "}".repeat(2000));
        assert_eq!(
            read("bomb.rtf", "application/rtf", deep_rtf.as_bytes()).unwrap_err(),
            Failure::OverBudget
        );

        // Document exceeding max_output_chars propagates doc.truncated -> partial == true.
        let huge_rtf = format!("{{\\rtf1\\ansi {}}}", "0123456789abcdef ".repeat(40_000));
        let truncated_out = read("huge.rtf", "application/rtf", huge_rtf.as_bytes()).unwrap();
        assert_eq!(truncated_out.kind, "documents");
        assert!(truncated_out.partial);
        assert_eq!(truncated_out.thoughts, 0);

        // Direct unit test of truncate_utf8_bytes on multi-byte UTF-8 boundaries.
        let (cut, was_cut) = truncate_utf8_bytes("héllo 😀 world", 8);
        assert!(was_cut);
        assert!(cut.len() <= 8);
        assert_eq!(cut, "héllo");
        let (full, not_cut) = truncate_utf8_bytes("héllo  ", 64);
        assert!(!not_cut);
        assert_eq!(full, "héllo");
    }

    #[test]
    fn exhaustive_generate_contract_reason_codes_and_client_errors_classify_cleanly() {
        let contract: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/generate_contract.json"))
                .expect("parse generate_contract.json");

        let vision_refused_codes: std::collections::BTreeSet<&str> = [
            "provider_response_invalid",
            "provider_request_rejected",
            "no_output",
            "incomplete_json_length",
            "incomplete_text_length",
            "thinking_consumed_budget",
            "token_budget_exceeded",
            "context_budget_exceeded",
            "context_fitted_overflow",
            "context_preserved_overflow",
            "context_window_exceeded",
            "max_turns_exhausted",
        ]
        .into_iter()
        .collect();

        let codes = contract["reason_codes"].as_array().unwrap();
        assert!(!codes.is_empty());
        let mut seen = std::collections::BTreeSet::new();
        for entry in codes {
            let code = entry["code"].as_str().unwrap();
            let blocking = entry["blocking"].as_bool().unwrap();
            let retryable = entry["retryable"].as_bool().unwrap();
            seen.insert(code.to_owned());
            let payload = serde_json::json!({
                "schema": "solstone-generate-response-v2",
                "id": "contract-check",
                "outcome": "refused",
                "reason": "provider_error",
                "reason_code": code,
                "retryable": retryable,
                "blocking": blocking,
                "reset_at_ms": null,
                "provider": "fixture",
                "detail": "fixture detail"
            });
            let resp =
                solstone_core_generate::decode_one_shot_response(&payload.to_string()).unwrap();
            let got = classify_vision_response(Ok(resp)).unwrap_err();
            if ["local_model_loading", "local_model_not_ready"].contains(&code) {
                assert_eq!(
                    got,
                    SenseAttachmentFailure::Unavailable,
                    "starting code {code}"
                );
            } else if blocking || code == "thinking_engine_not_chosen" {
                assert_eq!(
                    got,
                    SenseAttachmentFailure::Blocked {
                        thinking_off: code == "thinking_engine_not_chosen",
                    },
                    "blocking code {code}"
                );
            } else if vision_refused_codes.contains(code) {
                assert_eq!(
                    got,
                    SenseAttachmentFailure::VisionRefused,
                    "vision-refused code {code}"
                );
            } else {
                assert_eq!(
                    got,
                    SenseAttachmentFailure::Unavailable,
                    "transient non-blocking code {code}"
                );
            }
        }
        for required in &vision_refused_codes {
            assert!(seen.contains(*required), "missing contract code {required}");
        }

        // Conformance vector: refused-schema-validation-failed (blocking: true, reason_code: null) -> VisionRefused.
        let vectors = contract["conformance_vectors"].as_array().unwrap();
        let schema_vec = vectors
            .iter()
            .find(|v| v["id"] == "refused-schema-validation-failed")
            .expect("schema validation vector");
        let schema_resp =
            solstone_core_generate::decode_one_shot_response(&schema_vec["response"].to_string())
                .unwrap();
        assert_eq!(
            classify_vision_response(Ok(schema_resp)).unwrap_err(),
            SenseAttachmentFailure::VisionRefused
        );

        // Unknown future reason_code with unknown_member blocking: true -> Blocked.
        let unknown_member = &contract["unknown_member"];
        let unk_payload = serde_json::json!({
            "schema": "solstone-generate-response-v2",
            "id": "unk",
            "outcome": "refused",
            "reason": unknown_member["refusal_reason"],
            "reason_code": "future_unseen_code_xyz",
            "retryable": unknown_member["retryable"],
            "blocking": unknown_member["blocking"],
            "reset_at_ms": null,
            "provider": null,
            "detail": "fixture detail"
        });
        let unk_resp =
            solstone_core_generate::decode_one_shot_response(&unk_payload.to_string()).unwrap();
        assert_eq!(
            classify_vision_response(Ok(unk_resp)).unwrap_err(),
            SenseAttachmentFailure::Blocked {
                thinking_off: false
            }
        );

        // None reason_code default arm -> Unavailable unless reason is ProviderResponseInvalid/Incomplete*.
        let none_payload = serde_json::json!({
            "schema": "solstone-generate-response-v2",
            "id": "none",
            "outcome": "refused",
            "reason": "timeout",
            "reason_code": null,
            "retryable": true,
            "blocking": false,
            "reset_at_ms": null,
            "provider": null,
            "detail": "fixture detail"
        });
        let none_resp =
            solstone_core_generate::decode_one_shot_response(&none_payload.to_string()).unwrap();
        assert_eq!(
            classify_vision_response(Ok(none_resp)).unwrap_err(),
            SenseAttachmentFailure::Unavailable
        );

        // Cancelled & ClientError polarity.
        assert_eq!(
            classify_vision_response(Ok(GenerateResponse::Cancelled)).unwrap_err(),
            SenseAttachmentFailure::Unavailable
        );
        assert_eq!(
            classify_vision_response(Err(ClientError::Resolve("missing binary".into())))
                .unwrap_err(),
            SenseAttachmentFailure::Blocked {
                thinking_off: false
            }
        );
        assert_eq!(
            classify_vision_response(Err(ClientError::Decode("bad json".into()))).unwrap_err(),
            SenseAttachmentFailure::Blocked {
                thinking_off: false
            }
        );
        assert_eq!(
            classify_vision_response(Err(ClientError::Io {
                primary: "eof".into(),
                cleanup: None,
            }))
            .unwrap_err(),
            SenseAttachmentFailure::Unavailable
        );

        // Empty generated vision text -> EmptyVision.
        let img = DynamicImage::new_rgb8(800, 600);
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Jpeg).unwrap();
        let mut noop_ocr = |_: &[u8]| Ok(String::new());
        assert_eq!(
            prepare_sense(
                "photo.jpg",
                "image/jpeg",
                buf.get_ref(),
                &|| Err(SenseAttachmentFailure::Unavailable),
                &TestVision(""),
                &mut noop_ocr,
            )
            .unwrap_err(),
            SenseAttachmentFailure::EmptyVision
        );
    }

    #[test]
    fn sense_pdf_deterministic_refusals_mixed_render_exit4_and_transient_polarity() {
        struct FnPdf<F>(F);
        impl<F> PdfWorker for FnPdf<F>
        where
            F: Fn(&PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> + Send + Sync,
        {
            fn execute(&self, request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
                (self.0)(request)
            }
        }
        let run = |f: fn(&PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure>,
                   ocr: &mut SenseLocalOcr<'_>| {
            prepare_sense(
                "doc.pdf",
                "application/pdf",
                b"%PDF-1.7",
                &move || Ok(Box::new(FnPdf(f))),
                &NullWireClient,
                ocr,
            )
        };
        let mut empty_ocr = |_: &[u8]| Ok(String::new());

        // Bad %PDF- header -> Unreadable without calling worker.
        assert_eq!(
            prepare_sense(
                "doc.pdf",
                "application/pdf",
                b"not a pdf",
                &|| panic!("worker must not run on bad header"),
                &NullWireClient,
                &mut empty_ocr,
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );

        // Encrypted (exit 3) and corrupt native (exit 4) and 0 pages.
        assert_eq!(
            run(
                |_| Err(WorkerFailure::Process {
                    exit_code: Some(3),
                    error: "encrypted".into(),
                    detail: None,
                }),
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Encrypted
        );
        assert_eq!(
            run(
                |_| Err(WorkerFailure::Process {
                    exit_code: Some(4),
                    error: "corrupt".into(),
                    detail: None,
                }),
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );
        assert_eq!(
            run(
                |_| Ok(PdfPayload {
                    page_count: 0,
                    pages: vec![],
                    ..Default::default()
                }),
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );

        // 9 image-only scanned pages empty on 1..=8 -> deterministic Unreadable.
        assert_eq!(
            run(
                |req| {
                    if let Some(render) = &req.render {
                        for p in &render.pages {
                            std::fs::write(
                                render.render_dir.join(format!("page-{p:04}.png")),
                                b"png",
                            )
                            .unwrap();
                        }
                    }
                    let pages = (1..=9)
                        .map(|index| PdfPage {
                            index,
                            width_pt: 600.,
                            height_pt: 800.,
                            ..Default::default()
                        })
                        .collect();
                    Ok(PdfPayload {
                        page_count: 9,
                        pages,
                        ..Default::default()
                    })
                },
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );

        // Scanned page exceeding MAX_OCR_PIXELS -> deterministic Unreadable.
        assert_eq!(
            run(
                |_| Ok(PdfPayload {
                    page_count: 1,
                    pages: vec![PdfPage {
                        index: 1,
                        width_pt: 5000.,
                        height_pt: 5000.,
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );

        // Image-only render-pass exit 4 -> deterministic Unreadable.
        assert_eq!(
            run(
                |req| {
                    if req.render.is_some() {
                        return Err(WorkerFailure::Process {
                            exit_code: Some(4),
                            error: "bad stream".into(),
                            detail: None,
                        });
                    }
                    Ok(PdfPayload {
                        page_count: 1,
                        pages: vec![PdfPage {
                            index: 1,
                            width_pt: 600.,
                            height_pt: 800.,
                            ..Default::default()
                        }],
                        ..Default::default()
                    })
                },
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );

        // Mixed PDF: native text on page 1 + render exit 4 on page 2 -> Ok keeping text, partial: true.
        let mixed = run(
            |req| {
                if req.render.is_some() {
                    return Err(WorkerFailure::Process {
                        exit_code: Some(4),
                        error: "bad raster page".into(),
                        detail: None,
                    });
                }
                Ok(PdfPayload {
                    page_count: 2,
                    pages: vec![
                        PdfPage {
                            index: 1,
                            chars: 18,
                            text: Some("Native invoice text".into()),
                            ..Default::default()
                        },
                        PdfPage {
                            index: 2,
                            width_pt: 600.,
                            height_pt: 800.,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                })
            },
            &mut empty_ocr,
        )
        .unwrap();
        assert!(mixed.text.contains("Native invoice text"));
        assert!(mixed.partial);

        // Empty image-only PDF with OCR NotInstalled -> ReaderUnavailable; transient OCR -> Unavailable.
        let scan_worker = |req: &PdfWorkerRequest| {
            if let Some(render) = &req.render {
                std::fs::write(render.render_dir.join("page-0001.png"), b"png").unwrap();
            }
            Ok(PdfPayload {
                page_count: 1,
                pages: vec![PdfPage {
                    index: 1,
                    width_pt: 600.,
                    height_pt: 800.,
                    ..Default::default()
                }],
                ..Default::default()
            })
        };
        let mut missing_ocr = |_: &[u8]| {
            Err(SenseAttachmentFailure::ReaderUnavailable {
                pdf_worker_missing: false,
            })
        };
        assert_eq!(
            run(scan_worker, &mut missing_ocr).unwrap_err(),
            SenseAttachmentFailure::ReaderUnavailable {
                pdf_worker_missing: false
            }
        );
        let mut busy_ocr = |_: &[u8]| Err(SenseAttachmentFailure::Unavailable);
        assert_eq!(
            run(scan_worker, &mut busy_ocr).unwrap_err(),
            SenseAttachmentFailure::Unavailable
        );

        // Image-only raster > MAX_RASTER_BYTES -> deterministic Unreadable.
        assert_eq!(
            run(
                |req| {
                    if let Some(render) = &req.render {
                        let p = render.render_dir.join("page-0001.png");
                        let f = std::fs::File::create(&p).unwrap();
                        f.set_len((MAX_RASTER_BYTES + 1) as u64).unwrap();
                    }
                    Ok(PdfPayload {
                        page_count: 1,
                        pages: vec![PdfPage {
                            index: 1,
                            width_pt: 600.,
                            height_pt: 800.,
                            ..Default::default()
                        }],
                        ..Default::default()
                    })
                },
                &mut empty_ocr
            )
            .unwrap_err(),
            SenseAttachmentFailure::Unreadable
        );
    }
}
