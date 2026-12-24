// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native document import source (PDF and Microsoft Office documents).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Cursor, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(windows))]
use std::thread;
#[cfg(not(windows))]
use std::time::Instant;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use image::ImageFormat;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_depict::resize_for_vlm;
use solstone_core_doc_extract::{ExtractError, ExtractLimits, ExtractOutcome, ExtractedDocument};
use solstone_core_generate::{
    ClientError, ContentPart, GenerateRequest, GenerateResponse, GenerateSessionAdapter,
    RefusalReason,
};
use solstone_core_import::{
    CreatedSegment, ImportPreview, ImportResult, PublicationInput, PublicationOperations,
    PublicationStatus, hash_source, publish_with_operations,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, contained_path, create_directory_with_mode, install_file, path_lexists,
    write_jsonl, write_text,
};
use solstone_core_segment::{SegmentDir, StreamHints};

const PAGE_TEXT_MIN_CHARS: usize = 50;
const PAGE_IMAGE_DESCRIBE_MIN: f64 = 0.10;
const MODEL_CALLS_MAX_PER_DOCUMENT: u64 = 50;
const RENDER_DPI: i32 = 150;
// The sol-pdf/1 worker protocol emits exactly one JSON response object on stdout.
pub const PDF_WORKER_STDOUT_MAX_BYTES: usize = 8 * 1024 * 1024;
// Worker stderr is diagnostic-only, never protocol-bearing.
pub const PDF_WORKER_STDERR_MAX_BYTES: usize = 64 * 1024;
#[cfg(windows)]
pub const PDF_WORKER_CPU_RATE_PER_10_000: u32 = 2_500;
#[cfg(windows)]
pub const PDF_WORKER_COMMITTED_MEMORY_BYTES: usize = 2 * 1024 * 1024 * 1024;
const STREAM: &str = "import.document";
const TRANSCRIPT: &str = "document_transcript.md";
const ORIGINAL: &str = "original.pdf";
const SOURCE_REFERENCE: &str = "document_source.json";
const FILE_MODE: u32 = 0o600;
const DIRECTORY_MODE: u32 = 0o700;
const DOCUMENT_SEGMENT_PROBE_LIMIT: u32 = 60;
const REMOVING_SEGMENT_PREFIX: &str = ".removing_";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
const DESCRIBE_PROMPT: &str = "Describe this image in detail. Include any visible text, people, objects, setting, and notable context. Return a concise natural-language description.";

/// A parsed successful `sol-pdf/1` response.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PdfPayload {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub page_count: usize,
    #[serde(default)]
    pub encrypted: bool,
    #[serde(default)]
    pub metadata: PdfMetadata,
    #[serde(default)]
    pub pages: Vec<PdfPage>,
    #[serde(default)]
    pub render: Option<PdfRenderPayload>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PdfMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub creation_date: Option<String>,
    pub mod_date: Option<String>,
    pub producer: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PdfPage {
    pub index: usize,
    #[serde(default)]
    pub chars: usize,
    #[serde(default)]
    pub width_pt: f64,
    #[serde(default)]
    pub height_pt: f64,
    #[serde(default)]
    pub image_area_fraction: f64,
    pub rendered: Option<String>,
    pub error: Option<String>,
    pub text: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PdfRenderPayload {
    pub dpi: i32,
    pub dir: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PdfCommand {
    Inspect,
    Extract,
}

#[cfg(not(windows))]
impl PdfCommand {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Inspect => "inspect",
            Self::Extract => "extract",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PdfRenderOptions {
    pub pages: BTreeSet<usize>,
    pub render_dir: PathBuf,
    pub dpi: i32,
}

#[derive(Clone, Debug)]
pub struct PdfWorkerRequest {
    pub command: PdfCommand,
    pub source: PathBuf,
    pub password: Option<String>,
    pub render: Option<PdfRenderOptions>,
    #[cfg(windows)]
    pub resources: PdfWorkerResources,
}

/// Keeps the importer-owned render directory alive through native helper cleanup.
#[cfg(windows)]
#[derive(Clone, Debug, Default)]
pub struct PdfWorkerResources {
    pub(crate) _directory: Option<std::sync::Arc<dyn std::fmt::Debug + Send + Sync>>,
}

#[derive(Clone, Debug)]
pub enum WorkerFailure {
    Process {
        exit_code: Option<i32>,
        error: String,
        detail: Option<String>,
    },
    TimedOut {
        timeout: Duration,
    },
    ProtocolViolation {
        detail: String,
    },
    /// The caller stopped the attempt. Distinct from a crashed process, a
    /// timeout, a corrupt file, and a missing library. Reported only after
    /// the native call that was already inside the worker has returned.
    Cancelled,
}

/// PDF worker boundary. Fakes receive typed input rather than needing to parse argv.
pub trait PdfWorker {
    /// Fail before an attempt is claimed when this worker cannot run.
    fn prepare(&self) -> Result<(), String> {
        Ok(())
    }

    fn execute(&self, request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure>;
}

/// PDF worker stub that defers an unavailability error until a PDF is actually
/// prepared or executed, allowing pure-Rust document formats to run without a
/// PDF runtime installed.
pub struct UnavailablePdfWorker {
    reason: String,
}

impl UnavailablePdfWorker {
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl PdfWorker for UnavailablePdfWorker {
    fn prepare(&self) -> Result<(), String> {
        Err(self.reason.clone())
    }

    fn execute(&self, _request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
        Err(WorkerFailure::Process {
            exit_code: Some(1),
            error: "PDF worker unavailable".to_owned(),
            detail: Some(self.reason.clone()),
        })
    }
}

/// Runtime `solstone-core-pdf` worker. The owning executable resolves its path.
pub struct SystemPdfWorker {
    #[cfg(not(windows))]
    executable: PathBuf,
    #[cfg(not(windows))]
    timeout: Duration,
}

impl SystemPdfWorker {
    #[must_use]
    pub fn new(executable: impl Into<PathBuf>, timeout: Duration) -> Self {
        #[cfg(windows)]
        {
            let _ = (executable.into(), timeout);
            Self {}
        }
        #[cfg(not(windows))]
        {
            Self {
                executable: executable.into(),
                timeout,
            }
        }
    }
}

/// The installed desktop PDF reader shared by sources that have no standalone import.
pub fn installed_pdf_worker(timeout: Duration) -> Result<Box<dyn PdfWorker>, String> {
    #[cfg(windows)]
    let worker = WindowsPdfWorker::from_verified_package(timeout).map_err(|e| e.to_string())?;
    #[cfg(not(windows))]
    let worker = {
        let current = std::env::current_exe().map_err(|e| e.to_string())?;
        let parent = current.parent().ok_or("current executable has no parent")?;
        SystemPdfWorker::new(parent.join("solstone-core-pdf"), timeout)
    };
    worker.prepare()?;
    Ok(Box::new(worker))
}

/// Whether the bounded PDF worker binary/package is installed and ready on this host.
pub fn pdf_worker_available() -> bool {
    installed_pdf_worker(Duration::from_secs(30)).is_ok()
}

/// Default per-document cap on locally OCRed scanned pages.
pub const LOCAL_PDF_OCR_DEFAULT_MAX_PAGES: usize = 32;
/// Default render DPI for local OCR of scanned PDF pages.
pub const LOCAL_PDF_OCR_DEFAULT_DPI: i32 = RENDER_DPI;
/// Maximum rasterized page pixels eligible for local OCR.
pub const LOCAL_PDF_OCR_MAX_PIXELS: f64 = 8_000_000.0;
/// Maximum PNG byte size read from disk for a single rendered PDF page.
pub const LOCAL_PDF_OCR_MAX_RASTER_BYTES: usize = 32 * 1024 * 1024;

/// Why local OCR could not read a rendered PDF page.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PdfPageOcrError {
    /// Local OCR is not bundled or installed on this host.
    NotInstalled,
    /// An installed local OCR worker failed or timed out.
    Failed(String),
}

/// Local OCR boundary for reading scanned or image-only PDF page rasters.
pub trait PdfPageOcr {
    fn recognize_png(&mut self, png: &[u8]) -> Result<String, PdfPageOcrError>;
}

/// Lazily launches the installed desktop local OCR worker scoped to `journal_root`
/// once and reuses it across every scanned page in the document.
pub struct InstalledLocalPdfOcr {
    #[cfg_attr(not(feature = "local-attachment-ocr"), allow(dead_code))]
    journal_root: PathBuf,
    #[cfg(feature = "local-attachment-ocr")]
    worker:
        Option<Result<Option<Box<dyn solstone_core_depict::screen_ocr_helper::OcrWorker>>, String>>,
}

impl InstalledLocalPdfOcr {
    pub fn for_journal(journal_root: impl Into<PathBuf>) -> Self {
        Self {
            journal_root: journal_root.into(),
            #[cfg(feature = "local-attachment-ocr")]
            worker: None,
        }
    }
}

impl PdfPageOcr for InstalledLocalPdfOcr {
    fn recognize_png(&mut self, png: &[u8]) -> Result<String, PdfPageOcrError> {
        #[cfg(feature = "local-attachment-ocr")]
        {
            if self.worker.is_none() {
                self.worker = Some(
                    solstone_core_depict::screen_ocr_helper::installed_ocr_worker_for_journal(
                        &self.journal_root,
                    )
                    .map_err(|err| format!("local OCR worker failed ({})", err.code())),
                );
            }
            let result = match self.worker.as_mut() {
                Some(Ok(Some(worker))) => {
                    solstone_core_depict::screen_ocr_helper::read_still_ocr_text(
                        worker.as_mut(),
                        png,
                    )
                    .map_err(|err| format!("local OCR failed ({})", err.code()))
                }
                Some(Ok(None)) => return Err(PdfPageOcrError::NotInstalled),
                Some(Err(reason)) => return Err(PdfPageOcrError::Failed(reason.clone())),
                None => return Err(PdfPageOcrError::NotInstalled),
            };
            match result {
                Ok(text) => Ok(text),
                Err(reason) => {
                    self.worker = Some(Err(reason.clone()));
                    Err(PdfPageOcrError::Failed(reason))
                }
            }
        }
        #[cfg(not(feature = "local-attachment-ocr"))]
        {
            let _ = png;
            Err(PdfPageOcrError::NotInstalled)
        }
    }
}

/// Bounds applied when rendering and locally OCRing scanned PDF pages.
#[derive(Clone, Copy, Debug)]
pub struct LocalPdfOcrOptions {
    pub max_ocr_pages: usize,
    pub dpi: i32,
    pub max_ocr_pixels: f64,
    pub max_raster_bytes: usize,
}

impl Default for LocalPdfOcrOptions {
    fn default() -> Self {
        Self {
            max_ocr_pages: LOCAL_PDF_OCR_DEFAULT_MAX_PAGES,
            dpi: LOCAL_PDF_OCR_DEFAULT_DPI,
            max_ocr_pixels: LOCAL_PDF_OCR_MAX_PIXELS,
            max_raster_bytes: LOCAL_PDF_OCR_MAX_RASTER_BYTES,
        }
    }
}

/// Extracted PDF payload together with local OCR accounting for scanned pages.
#[derive(Clone, Debug)]
pub struct LocalPdfOcrResult {
    pub payload: PdfPayload,
    pub ocr_pages_read: usize,
    pub ocr_pages_failed: usize,
    pub ocr_not_installed: bool,
}

/// Extract a PDF from in-memory bytes and fill scanned or image-only pages with
/// local OCR using the shared PDF worker and OCR helper.
pub fn extract_pdf_bytes_with_local_ocr(
    staging_parent: &Path,
    bytes: &[u8],
    worker: &dyn PdfWorker,
    ocr: &mut dyn PdfPageOcr,
    options: LocalPdfOcrOptions,
) -> Result<LocalPdfOcrResult, WorkerFailure> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("solstone-pdf-");
    #[cfg(unix)]
    builder.permissions(fs::Permissions::from_mode(DIRECTORY_MODE));
    let dir =
        builder
            .tempdir_in(staging_parent)
            .map_err(|error| WorkerFailure::ProtocolViolation {
                detail: format!("cannot create pdf staging dir: {error}"),
            })?;
    #[cfg(windows)]
    let dir = std::sync::Arc::new(dir);
    let file = dir.path().join("input.pdf");
    let mut staged = tempfile::NamedTempFile::new_in(dir.path()).map_err(|error| {
        WorkerFailure::ProtocolViolation {
            detail: format!("cannot stage pdf: {error}"),
        }
    })?;
    staged
        .write_all(bytes)
        .map_err(|error| WorkerFailure::ProtocolViolation {
            detail: format!("cannot write staged pdf: {error}"),
        })?;
    staged
        .persist(&file)
        .map_err(|error| WorkerFailure::ProtocolViolation {
            detail: format!("cannot persist staged pdf: {error}"),
        })?;

    let execute_staged = |render| {
        let request = worker_request(PdfCommand::Extract, &file, None, render);
        #[cfg(windows)]
        let request = PdfWorkerRequest {
            resources: PdfWorkerResources {
                _directory: Some(dir.clone()),
            },
            ..request
        };
        worker.execute(&request)
    };

    let mut native = execute_staged(None)?;
    if native.encrypted || native.page_count == 0 {
        return Ok(LocalPdfOcrResult {
            payload: native,
            ocr_pages_read: 0,
            ocr_pages_failed: 0,
            ocr_not_installed: false,
        });
    }

    let mut candidate_indices: Vec<usize> = native
        .pages
        .iter()
        .filter(|page| page_needs_local_ocr(page, options.dpi, options.max_ocr_pixels))
        .map(|page| page.index)
        .collect();
    candidate_indices.sort_unstable();
    candidate_indices.dedup();
    candidate_indices.truncate(options.max_ocr_pages);
    let ocr_pages: BTreeSet<usize> = candidate_indices.into_iter().collect();

    if ocr_pages.is_empty() {
        return Ok(LocalPdfOcrResult {
            payload: native,
            ocr_pages_read: 0,
            ocr_pages_failed: 0,
            ocr_not_installed: false,
        });
    }

    let rendered = match execute_staged(Some(PdfRenderOptions {
        pages: ocr_pages.clone(),
        render_dir: dir.path().to_owned(),
        dpi: options.dpi,
    })) {
        Ok(payload) => payload,
        Err(_) => {
            return Ok(LocalPdfOcrResult {
                payload: native,
                ocr_pages_read: 0,
                ocr_pages_failed: ocr_pages.len(),
                ocr_not_installed: false,
            });
        }
    };
    let (rasters, _) = rendered_pages(&rendered, dir.path());

    let mut ocr_pages_read = 0usize;
    let mut ocr_pages_failed = 0usize;
    let mut ocr_not_installed = false;
    for page in &mut native.pages {
        if !ocr_pages.contains(&page.index) {
            continue;
        }
        let raster_path = rasters
            .get(&page.index)
            .cloned()
            .unwrap_or_else(|| dir.path().join(format!("page-{:04}.png", page.index)));
        let Some(png) = read_bounded_raster(&raster_path, options.max_raster_bytes) else {
            ocr_pages_failed += 1;
            continue;
        };
        match ocr.recognize_png(&png) {
            Ok(raw) => {
                let trimmed = raw.trim();
                if !trimmed.is_empty() {
                    let existing = page.text.as_deref().unwrap_or_default().trim();
                    if existing.is_empty() || trimmed.len() > existing.len() {
                        page.text = Some(trimmed.to_owned());
                        page.chars = trimmed.chars().count();
                    }
                    ocr_pages_read += 1;
                }
            }
            Err(PdfPageOcrError::NotInstalled) => {
                ocr_not_installed = true;
                break;
            }
            Err(PdfPageOcrError::Failed(_)) => {
                ocr_pages_failed += 1;
            }
        }
    }

    Ok(LocalPdfOcrResult {
        payload: native,
        ocr_pages_read,
        ocr_pages_failed,
        ocr_not_installed,
    })
}

fn page_needs_local_ocr(page: &PdfPage, dpi: i32, max_ocr_pixels: f64) -> bool {
    if page.error.is_some() {
        return false;
    }
    let text_empty = page.text.as_deref().unwrap_or_default().trim().is_empty();
    let sparse_scan =
        page.chars < PAGE_TEXT_MIN_CHARS && page.image_area_fraction >= PAGE_IMAGE_DESCRIBE_MIN;
    if !(text_empty || sparse_scan) {
        return false;
    }
    page.width_pt > 0.0
        && page.height_pt > 0.0
        && page.width_pt * page.height_pt * (f64::from(dpi) / 72.0).powi(2) <= max_ocr_pixels
}

fn read_bounded_raster(path: &Path, max_bytes: usize) -> Option<Vec<u8>> {
    let file = fs::File::open(path).ok()?;
    let mut png = Vec::new();
    file.take(max_bytes as u64 + 1).read_to_end(&mut png).ok()?;
    (png.len() <= max_bytes).then_some(png)
}

impl PdfWorker for SystemPdfWorker {
    fn prepare(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            Ok(())
        }
        #[cfg(not(windows))]
        {
            if self.executable.is_file() {
                Ok(())
            } else {
                Err(format!(
                    "missing sibling executable {}",
                    self.executable.display()
                ))
            }
        }
    }

    fn execute(&self, request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
        #[cfg(windows)]
        {
            let _ = request;
            Err(WorkerFailure::Process {
                exit_code: Some(1),
                error: "Windows PDF worker requires the bounded package owner".to_owned(),
                detail: None,
            })
        }
        #[cfg(not(windows))]
        {
            let mut command = Command::new(&self.executable);
            command
                .arg(request.command.as_str())
                .arg(&request.source)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(password) = &request.password {
                command.arg("--password").arg(password);
            }
            if let Some(render) = &request.render {
                command
                    .arg("--render-pages")
                    .arg(
                        render
                            .pages
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(","),
                    )
                    .arg("--render-dir")
                    .arg(&render.render_dir)
                    .arg("--dpi")
                    .arg(render.dpi.to_string());
            }
            let mut child = command.spawn().map_err(|error| WorkerFailure::Process {
                exit_code: Some(1),
                error: "worker spawn failed".to_owned(),
                detail: Some(error.to_string()),
            })?;
            let stdout = child.stdout.take().expect("stdout is piped");
            let stderr = child.stderr.take().expect("stderr is piped");
            let mut stdout_reader = Some(thread::spawn(move || {
                read_worker_stream(stdout, PDF_WORKER_STDOUT_MAX_BYTES)
            }));
            let mut stderr_reader = Some(thread::spawn(move || {
                read_worker_stream(stderr, PDF_WORKER_STDERR_MAX_BYTES)
            }));
            let mut stdout_bytes = None;
            let mut stderr_bytes = None;
            let started = Instant::now();
            enum WaitOutcome {
                Exited(std::process::ExitStatus),
                TimedOut,
                Failed(String),
            }
            let outcome = loop {
                if stdout_bytes.is_none()
                    && stdout_reader
                        .as_ref()
                        .is_some_and(thread::JoinHandle::is_finished)
                {
                    let reader = stdout_reader.take().expect("stdout reader is present");
                    match finish_worker_reader(reader, "stdout", PDF_WORKER_STDOUT_MAX_BYTES) {
                        Ok(bytes) => stdout_bytes = Some(bytes),
                        Err(failure) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            if let Some(reader) = stderr_reader.take() {
                                let _ = finish_worker_reader(
                                    reader,
                                    "stderr",
                                    PDF_WORKER_STDERR_MAX_BYTES,
                                );
                            }
                            return Err(failure);
                        }
                    }
                }
                if stderr_bytes.is_none()
                    && stderr_reader
                        .as_ref()
                        .is_some_and(thread::JoinHandle::is_finished)
                {
                    let reader = stderr_reader.take().expect("stderr reader is present");
                    match finish_worker_reader(reader, "stderr", PDF_WORKER_STDERR_MAX_BYTES) {
                        Ok(bytes) => stderr_bytes = Some(bytes),
                        Err(failure) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            if let Some(reader) = stdout_reader.take() {
                                let _ = finish_worker_reader(
                                    reader,
                                    "stdout",
                                    PDF_WORKER_STDOUT_MAX_BYTES,
                                );
                            }
                            return Err(failure);
                        }
                    }
                }
                match child.try_wait() {
                    Ok(Some(status)) => break WaitOutcome::Exited(status),
                    Err(error) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break WaitOutcome::Failed(error.to_string());
                    }
                    Ok(None) if started.elapsed() >= self.timeout => {
                        let _ = child.kill();
                        break match child.wait() {
                            Ok(_) => WaitOutcome::TimedOut,
                            Err(error) => WaitOutcome::Failed(error.to_string()),
                        };
                    }
                    Ok(None) => thread::sleep(Duration::from_millis(10)),
                }
            };
            let stdout = match stdout_bytes {
                Some(bytes) => Ok(bytes),
                None => finish_worker_reader(
                    stdout_reader.take().expect("stdout reader is unresolved"),
                    "stdout",
                    PDF_WORKER_STDOUT_MAX_BYTES,
                ),
            };
            let stderr = match stderr_bytes {
                Some(bytes) => Ok(bytes),
                None => finish_worker_reader(
                    stderr_reader.take().expect("stderr reader is unresolved"),
                    "stderr",
                    PDF_WORKER_STDERR_MAX_BYTES,
                ),
            };
            let stdout = stdout?;
            let stderr = stderr?;
            let status = match outcome {
                WaitOutcome::Exited(status) => status,
                WaitOutcome::TimedOut => {
                    return Err(WorkerFailure::TimedOut {
                        timeout: self.timeout,
                    });
                }
                WaitOutcome::Failed(detail) => {
                    return Err(WorkerFailure::Process {
                        exit_code: Some(1),
                        error: "worker wait failed".to_owned(),
                        detail: Some(detail),
                    });
                }
            };
            if status.code().is_none() {
                return Err(WorkerFailure::Process {
                    exit_code: None,
                    error: "PDF worker terminated by signal".to_owned(),
                    detail: Some(worker_termination_detail(&status, &stderr)),
                });
            }
            parse_worker_response(
                request.command,
                status.code().expect("non-signal status has an exit code"),
                &stdout,
                &stderr,
            )
        }
    }
}

#[cfg(windows)]
pub use windows_worker::WindowsPdfWorker;

#[cfg(windows)]
mod windows_worker {
    use std::collections::BTreeMap;
    use std::env;
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;

    use solstone_core_local::install::pdfium_readiness::verified_windows_pdfium_package;
    use solstone_core_system::process::{
        BoundedHelperBudget, BoundedHelperError, BoundedHelperRequest, BoundedHelperResourceLimits,
        BoundedHelperResources, run_bounded_helper,
    };

    use super::{
        PDF_WORKER_COMMITTED_MEMORY_BYTES, PDF_WORKER_CPU_RATE_PER_10_000,
        PDF_WORKER_STDERR_MAX_BYTES, PDF_WORKER_STDOUT_MAX_BYTES, PdfCommand, PdfPayload,
        PdfWorker, PdfWorkerRequest, WorkerFailure, parse_worker_response,
    };

    /// Windows PDF owner: executes only the payload members declared in the
    /// verified signed package, under a one-shot bounded Job.
    pub struct WindowsPdfWorker {
        package_root: PathBuf,
        executable: PathBuf,
        pdfium_library: PathBuf,
        current_directory: PathBuf,
        timeout: Duration,
    }

    impl WindowsPdfWorker {
        /// Resolve the worker and its private PDFium library from the signed
        /// package containing the running journal executable.
        pub fn from_verified_package(timeout: Duration) -> Result<Self, String> {
            let package = verified_windows_pdfium_package()?;
            let current_directory =
                package
                    .worker
                    .parent()
                    .map(Path::to_path_buf)
                    .ok_or_else(|| {
                        format!(
                            "signed PDF worker has no containing directory: {}",
                            package.worker.display()
                        )
                    })?;
            Ok(Self {
                package_root: package.package_root,
                executable: package.worker,
                pdfium_library: package.library,
                current_directory,
                timeout,
            })
        }

        fn arguments(request: &PdfWorkerRequest) -> Result<Vec<String>, WorkerFailure> {
            let command = match request.command {
                PdfCommand::Inspect => "inspect",
                PdfCommand::Extract => "extract",
            };
            let mut arguments = vec![command.to_owned()];
            arguments.push(absolute_argument(&request.source, "source PDF")?);
            if let Some(password) = &request.password {
                arguments.push("--password".to_owned());
                arguments.push(password.clone());
            }
            if let Some(render) = &request.render {
                arguments.push("--render-pages".to_owned());
                arguments.push(
                    render
                        .pages
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                );
                arguments.push("--render-dir".to_owned());
                arguments.push(absolute_argument(&render.render_dir, "render directory")?);
                arguments.push("--dpi".to_owned());
                arguments.push(render.dpi.to_string());
            }
            Ok(arguments)
        }
    }

    impl PdfWorker for WindowsPdfWorker {
        fn execute(&self, request: &PdfWorkerRequest) -> Result<PdfPayload, WorkerFailure> {
            let system_root = env::var_os("SystemRoot")
                .filter(|value| !value.is_empty())
                .ok_or(WorkerFailure::Process {
                    exit_code: Some(1),
                    error: "Windows worker environment is unavailable".to_owned(),
                    detail: Some("SystemRoot is missing".to_owned()),
                })?;
            let mut resources = BoundedHelperResources::new();
            resources.retain(Arc::new(request.resources.clone()));
            let output = run_bounded_helper(BoundedHelperRequest {
                resources,
                package_root: self.package_root.clone(),
                executable: self.executable.clone(),
                current_directory: self.current_directory.clone(),
                arguments: Self::arguments(request)?,
                environment: BTreeMap::from([
                    (OsString::from("SystemRoot"), system_root),
                    (
                        OsString::from("SOLSTONE_CORE_PDF_LIBRARY"),
                        self.pdfium_library.clone().into_os_string(),
                    ),
                ]),
                stdin: Vec::new(),
                budget: BoundedHelperBudget {
                    timeout: self.timeout,
                    stdin_limit_bytes: 1,
                    stdout_limit_bytes: PDF_WORKER_STDOUT_MAX_BYTES,
                    stderr_limit_bytes: PDF_WORKER_STDERR_MAX_BYTES,
                },
                resource_limits: Some(BoundedHelperResourceLimits {
                    cpu_rate_per_10_000: PDF_WORKER_CPU_RATE_PER_10_000,
                    committed_memory_bytes: PDF_WORKER_COMMITTED_MEMORY_BYTES,
                }),
                stdout_sink: None,
                cancellation: None,
            })
            .map_err(|error| match error.cause() {
                BoundedHelperError::DeadlineExceeded { .. } if error.cleanup().is_none() => {
                    WorkerFailure::TimedOut {
                        timeout: self.timeout,
                    }
                }
                BoundedHelperError::OutputLimitExceeded { stream, .. }
                    if error.cleanup().is_none() =>
                {
                    WorkerFailure::ProtocolViolation {
                        detail: format!("PDF worker {stream} exceeds its byte limit"),
                    }
                }
                _ => WorkerFailure::Process {
                    exit_code: Some(1),
                    error: "bounded PDF worker failed".to_owned(),
                    detail: Some(error.to_string()),
                },
            })?;
            parse_worker_response(
                request.command,
                output.exit_code,
                &output.stdout,
                &output.stderr,
            )
        }
    }

    fn absolute_argument(path: &Path, label: &str) -> Result<String, WorkerFailure> {
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            env::current_dir()
                .map_err(|error| WorkerFailure::Process {
                    exit_code: Some(1),
                    error: "PDF worker path preparation failed".to_owned(),
                    detail: Some(error.to_string()),
                })?
                .join(path)
        };
        path.into_os_string()
            .into_string()
            .map_err(|_| WorkerFailure::Process {
                exit_code: Some(1),
                error: "PDF worker path preparation failed".to_owned(),
                detail: Some(format!("{label} cannot cross the helper argument boundary")),
            })
    }

    #[cfg(test)]
    mod tests {
        use std::collections::BTreeSet;
        use std::path::PathBuf;
        use std::time::Duration;

        use super::WindowsPdfWorker;
        use crate::document::{PdfCommand, PdfRenderOptions, PdfWorkerRequest};

        #[test]
        fn arguments_carry_absolute_paths_password_and_render_pages() {
            let source = PathBuf::from(r"C:\owner\scan.pdf");
            let render_dir = PathBuf::from(r"C:\owner\pages");
            let request = PdfWorkerRequest {
                command: PdfCommand::Extract,
                source: source.clone(),
                password: Some("secret".to_owned()),
                render: Some(PdfRenderOptions {
                    pages: BTreeSet::from([3, 1]),
                    render_dir: render_dir.clone(),
                    dpi: 150,
                }),
                resources: Default::default(),
            };
            assert_eq!(
                WindowsPdfWorker::arguments(&request).expect("arguments"),
                vec![
                    "extract".to_owned(),
                    source.display().to_string(),
                    "--password".to_owned(),
                    "secret".to_owned(),
                    "--render-pages".to_owned(),
                    "1,3".to_owned(),
                    "--render-dir".to_owned(),
                    render_dir.display().to_string(),
                    "--dpi".to_owned(),
                    "150".to_owned(),
                ]
            );
        }

        #[test]
        fn relative_source_becomes_absolute() {
            let request = PdfWorkerRequest {
                command: PdfCommand::Inspect,
                source: PathBuf::from("scan.pdf"),
                password: None,
                render: None,
                resources: Default::default(),
            };
            let arguments = WindowsPdfWorker::arguments(&request).expect("arguments");
            assert_eq!(arguments.len(), 2);
            assert_eq!(arguments[0], "inspect");
            let source = PathBuf::from(&arguments[1]);
            assert!(source.is_absolute(), "{}", source.display());
            assert!(source.ends_with("scan.pdf"), "{}", source.display());
        }

        #[test]
        fn a_test_binary_outside_a_signed_package_is_refused_not_launched() {
            // The test harness runs from target\<profile>\deps, never from a
            // package's bin directory, so resolution must refuse with a
            // reason the import lifecycle can record.
            let error = WindowsPdfWorker::from_verified_package(Duration::from_secs(90))
                .err()
                .expect("a test binary is not inside a signed journal package");
            assert!(
                error.contains("package bin directory"),
                "unexpected refusal: {error}"
            );
        }
    }
}

#[cfg(not(windows))]
enum WorkerStreamRead {
    Complete(Vec<u8>),
    LimitExceeded,
}

#[cfg(not(windows))]
fn read_worker_stream(
    mut stream: impl Read,
    maximum_bytes: usize,
) -> std::io::Result<WorkerStreamRead> {
    let mut bytes = Vec::new();
    stream
        .by_ref()
        .take((maximum_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > maximum_bytes {
        Ok(WorkerStreamRead::LimitExceeded)
    } else {
        Ok(WorkerStreamRead::Complete(bytes))
    }
}

#[cfg(not(windows))]
fn finish_worker_reader(
    reader: thread::JoinHandle<std::io::Result<WorkerStreamRead>>,
    stream: &'static str,
    maximum_bytes: usize,
) -> Result<Vec<u8>, WorkerFailure> {
    match reader.join() {
        Err(_) => Err(WorkerFailure::Process {
            exit_code: Some(1),
            error: "worker output failed".to_owned(),
            detail: Some(format!("{stream} reader panicked")),
        }),
        Ok(Err(io_error)) => Err(WorkerFailure::Process {
            exit_code: Some(1),
            error: "worker output failed".to_owned(),
            detail: Some(io_error.to_string()),
        }),
        Ok(Ok(WorkerStreamRead::LimitExceeded)) => Err(WorkerFailure::ProtocolViolation {
            detail: format!("PDF worker {stream} exceeds {maximum_bytes}-byte limit"),
        }),
        Ok(Ok(WorkerStreamRead::Complete(bytes))) => Ok(bytes),
    }
}

#[cfg(not(windows))]
fn worker_termination_detail(status: &std::process::ExitStatus, stderr: &[u8]) -> String {
    let mut detail = "PDF worker terminated by signal".to_owned();
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(status) {
        detail.push(' ');
        detail.push_str(&signal.to_string());
    }
    let stderr = String::from_utf8_lossy(stderr);
    let stderr = collapse_line(&stderr);
    if !stderr.is_empty() {
        detail.push_str(": ");
        detail.push_str(&stderr);
    }
    detail
}

/// Decode and validate a bounded `sol-pdf/1` response.
///
/// Process owners use this after they have established their own launch,
/// containment, and output-capture guarantees.
pub fn parse_worker_response(
    command: PdfCommand,
    exit_code: i32,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<PdfPayload, WorkerFailure> {
    if exit_code == 0 {
        let payload = serde_json::from_slice(stdout).map_err(|error| WorkerFailure::Process {
            exit_code: Some(exit_code),
            error: "worker response decode failed".to_owned(),
            detail: Some(error.to_string()),
        })?;
        validate_worker_payload(&payload, command)
            .map_err(|detail| WorkerFailure::ProtocolViolation { detail })?;
        return Ok(payload);
    }
    #[derive(Deserialize)]
    struct ErrorBody {
        error: Option<String>,
        detail: Option<String>,
    }
    let body = serde_json::from_slice::<ErrorBody>(stdout).unwrap_or(ErrorBody {
        error: None,
        detail: Some(String::from_utf8_lossy(stderr).into_owned()),
    });
    Err(WorkerFailure::Process {
        exit_code: Some(exit_code),
        error: body.error.unwrap_or_else(|| "PDF worker failed".to_owned()),
        detail: body.detail,
    })
}

fn validate_worker_payload(payload: &PdfPayload, command: PdfCommand) -> Result<(), String> {
    if payload.schema != "sol-pdf/1" {
        return Err("expected sol-pdf/1 response".to_owned());
    }
    if payload.engine.is_empty() {
        return Err("response engine is missing".to_owned());
    }
    if payload.pages.len() != payload.page_count {
        return Err(format!(
            "response page count {} does not match {} page records",
            payload.page_count,
            payload.pages.len()
        ));
    }
    if command == PdfCommand::Extract
        && payload
            .pages
            .iter()
            .any(|page| page.error.is_none() && page.text.is_none())
    {
        return Err("extract response is missing page text".to_owned());
    }
    Ok(())
}

/// Model boundary for document page calls.
pub trait DocumentModelClient {
    /// Fail before an attempt is claimed when this client cannot run.
    fn prepare(&self) -> Result<(), String> {
        Ok(())
    }

    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError>;

    /// Release a sibling session. Injected clients keep the default.
    fn finish(&self) {}
}

/// Runtime model client, constructed by the caller with its explicit executable path or journal.
pub struct SystemDocumentModelClient {
    adapter: GenerateSessionAdapter,
}

impl SystemDocumentModelClient {
    #[must_use]
    pub fn new(client: solstone_core_generate::OneShotClient) -> Self {
        Self {
            adapter: client.into_session_adapter(),
        }
    }

    #[must_use]
    pub fn sibling() -> Self {
        Self {
            adapter: solstone_core_generate::GenerateSessionAdapter::sibling(),
        }
    }

    pub fn finish(&self) {
        self.adapter.finish();
    }
}

impl DocumentModelClient for SystemDocumentModelClient {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        self.adapter.execute(request)
    }

    fn finish(&self) {
        self.adapter.finish();
    }
}

pub struct DocumentPreviewRequest<'a> {
    pub source: &'a Path,
    pub password: Option<&'a str>,
    pub now: SystemTime,
    /// The owner zone the preview's days are read in.
    pub zone: TimeZone,
    pub owner_timestamp: Option<&'a str>,
    pub fallback_timestamp: Option<&'a str>,
}

pub struct DocumentImportRequest<'a> {
    pub source: &'a Path,
    pub journal_root: &'a Path,
    pub import_dir: &'a Path,
    pub import_id: &'a str,
    pub revision: Option<&'a str>,
    pub password: Option<&'a str>,
    pub force: bool,
    pub now: SystemTime,
    pub owner_timestamp: Option<&'a str>,
    pub fallback_timestamp: Option<&'a str>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DocumentFailure {
    Internal {
        detail: String,
    },
    Protocol {
        detail: String,
    },
    CallerBug {
        detail: String,
    },
    PasswordRequired,
    EncryptedDocument,
    EmptyDocument,
    LimitExceeded {
        detail: String,
    },
    UnreadableDocument {
        detail: String,
    },
    Corrupt {
        detail: String,
    },
    RenderIo {
        detail: String,
    },
    TimedOut {
        timeout: Duration,
    },
    /// Stopping won before another page or model call. Not a corrupt file,
    /// a protocol failure, a timeout, or a missing library.
    Cancelled,
}

impl fmt::Display for DocumentFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Internal { detail } => {
                write!(formatter, "PDF worker internal failure ({detail})")
            }
            Self::Protocol { detail } => {
                write!(formatter, "PDF worker protocol failure ({detail})")
            }
            Self::CallerBug { detail } => {
                write!(formatter, "PDF import configuration error ({detail})")
            }
            Self::PasswordRequired => formatter.write_str("encrypted PDF requires a password"),
            Self::EncryptedDocument => {
                formatter.write_str("password-protected document cannot be imported")
            }
            Self::EmptyDocument => formatter.write_str("document contains no extractable text"),
            Self::LimitExceeded { detail } => {
                write!(
                    formatter,
                    "document exceeds size or safety limits ({detail})"
                )
            }
            Self::UnreadableDocument { detail } => {
                write!(formatter, "corrupt or unreadable document ({detail})")
            }
            Self::Corrupt { detail } => write!(formatter, "corrupt or unreadable PDF ({detail})"),
            Self::RenderIo { detail } => write!(formatter, "PDF render output failed ({detail})"),
            Self::TimedOut { timeout } => write!(
                formatter,
                "PDF worker timed out after {}s",
                timeout.as_secs_f64()
            ),
            Self::Cancelled => formatter.write_str("document extraction cancelled"),
        }
    }
}

/// Whether a path is an unambiguous document file or a directory containing
/// one, excluding Strava export directories and ambiguous structured exports
/// (`.csv`, `.tsv`, `.html`, `.htm`) that require explicit source selection.
#[must_use]
pub fn detect(path: &Path) -> bool {
    if crate::strava::looks_like_strava_download(path, None)
        || crate::apple_journal::claims_path(path)
    {
        return false;
    }
    !find_documents_matching(path, is_unambiguous_document).is_empty()
}

/// Whether `path` is a PDF file or a directory containing at least one PDF.
///
/// Callers use this to avoid preparing PDFium or a vision model when importing
/// pure-Rust document formats such as Microsoft Office files.
#[must_use]
pub fn has_pdf(path: &Path) -> bool {
    find_documents(path).iter().any(|entry| is_pdf(entry))
}

pub fn preview(request: DocumentPreviewRequest<'_>, worker: &dyn PdfWorker) -> ImportPreview {
    let locale = solstone_core_cli_copy::cli_locale();
    let docs = find_documents(request.source);
    if docs.is_empty() {
        return ImportPreview {
            date_range: (String::new(), String::new()),
            item_count: 0,
            entity_count: 0,
            summary: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.importer.preview.document.none",
                &[],
            ),
        };
    }
    let single_file = !request.source.is_dir();
    let limits = ExtractLimits::for_current_platform();
    let mut dates = Vec::new();
    let mut page_count = 0usize;
    let mut failures = Vec::new();
    for source in &docs {
        if is_pdf(source) {
            match worker.execute(&worker_request(
                PdfCommand::Inspect,
                source,
                request.password,
                None,
            )) {
                Ok(payload) => {
                    dates.push(
                        claim_timestamp(
                            &payload,
                            source,
                            request.now,
                            &request.zone,
                            request.owner_timestamp,
                            request.fallback_timestamp,
                            single_file,
                        )
                        .timestamp,
                    );
                    page_count += payload.page_count;
                }
                Err(failure) => failures.push(owner_message(source, &failure)),
            }
        } else {
            match extract_document_file(source, &limits) {
                Ok(extracted) => {
                    dates.push(
                        claim_timestamp_extracted(
                            source,
                            extracted.read.modified,
                            request.now,
                            &request.zone,
                            request.owner_timestamp,
                            request.fallback_timestamp,
                            single_file,
                        )
                        .timestamp,
                    );
                }
                Err(failure) => failures.push(format!("{}: {failure}", display_name(source))),
            }
        }
    }
    let mut days = dates
        .into_iter()
        .map(|date| day_for(date, &request.zone))
        .collect::<Vec<_>>();
    days.sort();
    let documents = crate::save::cardinal_count(
        locale,
        "journal.cli.importer.count.pdf.document",
        docs.len() as u64,
    );
    let pages = crate::save::cardinal_count(
        locale,
        "journal.cli.importer.count.total.page",
        page_count as u64,
    );
    let summary = if failures.is_empty() {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.preview.document.counts",
            [("documents", &documents), ("pages", &pages)],
        )
    } else {
        let unreadable = failures.len();
        let joined = failures.join("; ");
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.preview.document.unreadable",
            [
                ("documents", &documents),
                ("pages", &pages),
                ("unreadable", &unreadable),
                ("failures", &joined),
            ],
        )
    };
    ImportPreview {
        date_range: match (days.first(), days.last()) {
            (Some(first), Some(last)) => (first.clone(), last.clone()),
            _ => (String::new(), String::new()),
        },
        item_count: u64::try_from(docs.len()).expect("document count fits u64"),
        entity_count: 0,
        summary,
    }
}

/// Destination-aware document plan. The same extraction and collision rules run at publication.
pub fn preview_size(
    request: DocumentPreviewRequest<'_>,
    journal: &Path,
    force: bool,
    worker: &dyn PdfWorker,
) -> Result<solstone_core_import::size::ImportSize, String> {
    validate_owner_time(request.source, request.owner_timestamp, &request.zone)?;
    let docs = find_documents(request.source);
    if docs.is_empty() {
        return Err("no documents found".to_owned());
    }
    let single_file = !request.source.is_dir();
    let limits = ExtractLimits::for_current_platform();
    let mut result = solstone_core_import::size::ImportSize::default();
    let mut occupied = HashMap::new();
    let mut failures = Vec::new();
    for source in docs {
        let (hash, timestamp) = if is_pdf(&source) {
            let payload = match worker.execute(&worker_request(
                PdfCommand::Extract,
                &source,
                request.password,
                None,
            )) {
                Ok(payload) => payload,
                Err(error) => {
                    failures.push(owner_message(&source, &error));
                    result.skipped += 1;
                    continue;
                }
            };
            let source_hash = hash_source(&source).map_err(|error| error.to_string())?;
            let hash = if payload.sha256.is_empty() {
                source_hash.into_inner()
            } else {
                payload.sha256.clone()
            };
            let timestamp = claim_timestamp(
                &payload,
                &source,
                request.now,
                &request.zone,
                request.owner_timestamp,
                request.fallback_timestamp,
                single_file,
            );
            (hash, timestamp)
        } else {
            let extracted = match extract_document_file(&source, &limits) {
                Ok(extracted) => extracted,
                Err(failure) => {
                    failures.push(format!("{}: {failure}", display_name(&source)));
                    result.skipped += 1;
                    continue;
                }
            };
            let timestamp = claim_timestamp_extracted(
                &source,
                extracted.read.modified,
                request.now,
                &request.zone,
                request.owner_timestamp,
                request.fallback_timestamp,
                single_file,
            );
            (extracted.read.sha256, timestamp)
        };
        let claim = allocate_segment(
            journal,
            &request.zone,
            timestamp.timestamp,
            &hash,
            &mut occupied,
            force,
            false,
        )
        .map_err(|error| error.to_string())?;
        if claim.already_imported {
            result.skipped += 1;
        } else {
            result
                .recordings
                .insert(solstone_core_import::size::Recording {
                    day: claim.day,
                    stream: STREAM.to_owned(),
                    segment: claim.segment,
                });
        }
    }
    if result.recordings.is_empty() && !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    Ok(result)
}

pub struct PreparedDocumentItem {
    pub input_index: usize,
    pub source: PathBuf,
    pub original_name: String,
    pub source_hash: String,
    pub container_reference: Option<(String, String)>,
    pub segment_dir: PathBuf,
    pub prepared: PreparedDocument,
    pub claim: SegmentClaim,
    pub page_count: usize,
    pub engine: String,
    pub timestamp_source: String,
    verified_bytes: Option<Vec<u8>>,
    source_modified: Option<SystemTime>,
    attached_note: Option<crate::attached_note::Note>,
}

pub struct PreparedDocumentImport {
    pub items: Vec<PreparedDocumentItem>,
    pub errors: Vec<String>,
    pub hard_failures: Vec<String>,
    pub timestamps: Vec<SystemTime>,
    // Kept alive until the whole import is done. On Windows the render directory is
    // already an `Arc` by the time it gets here: the worker request holds a clone so the
    // directory survives native helper cleanup (see `PdfWorkerResources`). The element type
    // follows that shadowing rather than fighting it.
    #[cfg(not(windows))]
    pub _render_dirs: Vec<TemporaryRenderDirectory>,
    #[cfg(windows)]
    pub _render_dirs: Vec<std::sync::Arc<TemporaryRenderDirectory>>,
}

pub fn prepare_document_import(
    request: &DocumentImportRequest<'_>,
    worker: &dyn PdfWorker,
    model: &dyn DocumentModelClient,
) -> PreparedDocumentImport {
    let mut ocr = InstalledLocalPdfOcr::for_journal(request.journal_root);
    prepare_document_import_with_ocr(request, worker, model, &mut ocr)
}

pub fn prepare_document_import_with_ocr(
    request: &DocumentImportRequest<'_>,
    worker: &dyn PdfWorker,
    model: &dyn DocumentModelClient,
    ocr: &mut dyn PdfPageOcr,
) -> PreparedDocumentImport {
    let zone = solstone_core_journal_config::owner_zone(request.journal_root);
    if let Err(error) = validate_owner_time(request.source, request.owner_timestamp, &zone) {
        return PreparedDocumentImport {
            items: Vec::new(),
            errors: vec![error.clone()],
            hard_failures: vec![error],
            timestamps: Vec::new(),
            _render_dirs: Vec::new(),
        };
    }
    let docs = find_documents(request.source);
    if docs.is_empty() {
        return PreparedDocumentImport {
            items: Vec::new(),
            errors: Vec::new(),
            hard_failures: Vec::new(),
            timestamps: Vec::new(),
            _render_dirs: Vec::new(),
        };
    }
    let single_file = !request.source.is_dir();
    let limits = ExtractLimits::for_current_platform();
    let mut items = Vec::new();
    let mut errors = Vec::new();
    let mut hard_failures = Vec::new();
    let mut claim_failures = Vec::new();
    let mut timestamps = Vec::new();
    let mut render_dirs = Vec::new();
    let mut occupied = HashMap::new();

    for (input_index, source) in docs.iter().enumerate() {
        if !solstone_core_import::work_continues() {
            let message = format!("{}: {}", display_name(source), DocumentFailure::Cancelled);
            errors.push(message.clone());
            hard_failures.push(message);
            break;
        }
        let original_name = original_filename_for(source);
        if !is_pdf(source) {
            let extracted = match extract_document_file(source, &limits) {
                Ok(extracted) => extracted,
                Err(failure) => {
                    let message = format!("{}: {failure}", display_name(source));
                    errors.push(message.clone());
                    hard_failures.push(message);
                    continue;
                }
            };
            let source_hash = extracted.read.sha256;
            let timestamp = claim_timestamp_extracted(
                source,
                extracted.read.modified,
                request.now,
                &zone,
                request.owner_timestamp,
                request.fallback_timestamp,
                single_file,
            );
            let mut reserve = |force| {
                claim_segment(
                    request.journal_root,
                    &zone,
                    timestamp.timestamp,
                    &source_hash,
                    &mut occupied,
                    force,
                )
            };
            let claim = reserve(request.force).and_then(|claim| {
                if claim.already_imported {
                    let directory = request
                        .journal_root
                        .join("chronicle")
                        .join(&claim.day)
                        .join(STREAM)
                        .join(&claim.segment);
                    if let Some(reference) = document_source_reference(&directory)
                        && reference["import_id"].as_str() == Some(request.import_id)
                        && (request.source.is_dir()
                            || reference["extraction_complete"].as_bool() == Some(false)
                            || reference["container_import_id"].as_str() == Some(request.import_id))
                    {
                        return reserve(true);
                    }
                }
                Ok(claim)
            });
            let claim = match claim {
                Ok(claim) => claim,
                Err(error) => {
                    let message = error.to_string();
                    errors.push(message.clone());
                    match error {
                        DocumentSegmentError::Io { .. } => hard_failures.push(message),
                        DocumentSegmentError::DayOverflow { .. }
                        | DocumentSegmentError::Collision { .. } => {
                            claim_failures.push(message);
                        }
                    }
                    continue;
                }
            };
            if claim.already_imported {
                errors.push(format!(
                    "{}: skipped (already imported; use --force to regenerate)",
                    display_name(source)
                ));
                continue;
            }
            let segment_dir = request
                .journal_root
                .join("chronicle")
                .join(&claim.day)
                .join(STREAM)
                .join(&claim.segment);
            let (prepared, attached_note) = match extracted.content {
                ExtractedContent::Office(doc) => (
                    render_extracted_document(source, &doc, &timestamp, claim.timestamp, &zone),
                    None,
                ),
                ExtractedContent::Note(note) => {
                    let body = note.render(&claim.day, &claim.segment);
                    let prepared = PreparedDocument {
                        transcript: body.clone(),
                        rasters: Default::default(),
                        warnings: Vec::new(),
                        stats: Default::default(),
                        doc_model: DocumentTranscriptModel {
                            title: note.title().to_owned(),
                            date: claim.day.clone(),
                            timestamp_source: timestamp.source.to_owned(),
                            warnings: Vec::new(),
                            body: DocumentBody::AttachedNote(body),
                        },
                    };
                    (prepared, Some(note))
                }
            };
            errors.extend(
                prepared
                    .warnings
                    .iter()
                    .map(|warning| format!("{}: {warning}", display_name(source))),
            );
            timestamps.push(claim.timestamp);
            items.push(PreparedDocumentItem {
                input_index,
                source: source.clone(),
                original_name,
                source_hash,
                container_reference: None,
                segment_dir,
                prepared,
                claim,
                page_count: 0,
                engine: "doc-extract".to_owned(),
                timestamp_source: timestamp.source.to_string(),
                verified_bytes: Some(extracted.read.bytes),
                source_modified: extracted.read.modified,
                attached_note,
            });
            continue;
        }
        let first = match worker.execute(&worker_request(
            PdfCommand::Extract,
            source,
            request.password,
            None,
        )) {
            Ok(_) if !solstone_core_import::work_continues() => {
                let message = format!("{}: {}", display_name(source), DocumentFailure::Cancelled);
                errors.push(message.clone());
                hard_failures.push(message);
                break;
            }
            Ok(payload) => payload,
            Err(failure) => {
                let message = owner_message(source, &failure);
                errors.push(message.clone());
                hard_failures.push(message);
                continue;
            }
        };
        let source_hash = match hash_source(source) {
            Ok(hash) => hash.into_inner(),
            Err(error) => {
                errors.push(format!(
                    "{}: document import failed ({error})",
                    display_name(source)
                ));
                continue;
            }
        };
        if !first.sha256.is_empty() && first.sha256 != source_hash {
            let error = format!("{}: PDF changed during extraction", display_name(source));
            errors.push(error.clone());
            hard_failures.push(error);
            continue;
        }
        let timestamp = claim_timestamp(
            &first,
            source,
            request.now,
            &zone,
            request.owner_timestamp,
            request.fallback_timestamp,
            single_file,
        );
        let mut reserve = |force| {
            claim_segment(
                request.journal_root,
                &zone,
                timestamp.timestamp,
                &source_hash,
                &mut occupied,
                force,
            )
        };
        let claim = reserve(request.force).and_then(|claim| {
            if claim.already_imported {
                let directory = request
                    .journal_root
                    .join("chronicle")
                    .join(&claim.day)
                    .join(STREAM)
                    .join(&claim.segment);
                if let Some(reference) = document_source_reference(&directory)
                    && reference["import_id"].as_str() == Some(request.import_id)
                    && (request.source.is_dir()
                        || reference["extraction_complete"].as_bool() == Some(false)
                        || reference["container_import_id"].as_str() == Some(request.import_id))
                {
                    return reserve(true);
                }
            }
            Ok(claim)
        });
        let claim = match claim {
            Ok(claim) => claim,
            Err(error) => {
                let message = error.to_string();
                errors.push(message.clone());
                match error {
                    DocumentSegmentError::Io { .. } => hard_failures.push(message),
                    DocumentSegmentError::DayOverflow { .. }
                    | DocumentSegmentError::Collision { .. } => {
                        claim_failures.push(message);
                    }
                }
                continue;
            }
        };
        if claim.already_imported {
            errors.push(format!(
                "{}: skipped (already imported; use --force to regenerate)",
                display_name(source)
            ));
            continue;
        }
        let segment_dir = request
            .journal_root
            .join("chronicle")
            .join(&claim.day)
            .join(STREAM)
            .join(&claim.segment);
        let render_pages = render_set(&first);
        let render = if render_pages.is_empty() {
            None
        } else {
            let render_dir = match create_temporary_render_directory() {
                Ok(render_dir) => render_dir,
                Err(error) => {
                    errors.push(format!(
                        "{}: document import failed ({error})",
                        display_name(source)
                    ));
                    continue;
                }
            };
            #[cfg(windows)]
            let render_dir = std::sync::Arc::new(render_dir);
            let render_request = worker_request(
                PdfCommand::Extract,
                source,
                request.password,
                Some(PdfRenderOptions {
                    pages: render_pages,
                    render_dir: render_dir.path().to_path_buf(),
                    dpi: RENDER_DPI,
                }),
            );
            #[cfg(windows)]
            let render_request = PdfWorkerRequest {
                resources: PdfWorkerResources {
                    _directory: Some(render_dir.clone()),
                },
                ..render_request
            };
            match worker.execute(&render_request) {
                Ok(payload) => Some((render_dir, payload)),
                Err(failure) => {
                    let message = owner_message(source, &failure);
                    errors.push(message.clone());
                    hard_failures.push(message);
                    continue;
                }
            }
        };
        let (rasters, render_errors) = if let Some((render_dir, payload)) = &render {
            rendered_pages(payload, render_dir.path())
        } else {
            Default::default()
        };
        let second = render.as_ref().map(|(_, payload)| payload);
        let warnings = merge_warnings(
            &first.warnings,
            second.map_or(&[], |payload| &payload.warnings),
        );
        let prepared = render_document(
            RenderDocumentInput {
                source,
                payload: &first,
                rasters: &rasters,
                render_errors: &render_errors,
                timestamp: &timestamp,
                claim_timestamp: claim.timestamp,
                zone: &zone,
                warnings: &warnings,
            },
            model,
            ocr,
        );
        errors.extend(
            prepared
                .warnings
                .iter()
                .map(|warning| format!("{}: {warning}", display_name(source))),
        );
        timestamps.push(claim.timestamp);
        if let Some((render_dir, _)) = render {
            render_dirs.push(render_dir);
        }
        items.push(PreparedDocumentItem {
            input_index,
            source: source.clone(),
            original_name,
            source_hash,
            container_reference: None,
            segment_dir,
            prepared,
            claim,
            page_count: first.page_count,
            engine: first.engine,
            timestamp_source: timestamp.source.to_string(),
            verified_bytes: None,
            source_modified: None,
            attached_note: None,
        });
    }
    if items.is_empty() {
        hard_failures.extend(claim_failures);
    }

    PreparedDocumentImport {
        items,
        errors,
        hard_failures,
        timestamps,
        _render_dirs: render_dirs,
    }
}

/// Install prepared documents into their segments without an import record.
///
/// The caller lists the segments on its own import. This writes no content
/// manifest and does not publish.
pub fn install_document_segments(
    prepared_import: &PreparedDocumentImport,
    journal_root: &Path,
    publication: &dyn PublicationOperations,
    extract_only: bool,
) -> Result<Vec<CreatedSegment>, String> {
    let mut created = Vec::new();
    for item in &prepared_import.items {
        if !solstone_core_import::work_continues() {
            break;
        }
        install_artifacts(
            item,
            journal_root,
            &item.claim.day,
            publication,
            !extract_only,
            !extract_only,
            item.container_reference.as_ref().map(|(id, _)| id.as_str()),
        )
        .map_err(|error| error.to_string())?;
        created.push(CreatedSegment {
            day: item.claim.day.clone(),
            segment: item.claim.segment.clone(),
            stream: STREAM.to_owned(),
            hints: StreamHints::default(),
        });
    }
    Ok(created)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocumentStep4Failure {
    PublicationFailed,
    PublicationUnconfirmed,
    Interrupted,
}

pub(crate) struct DocumentInstallOutcome {
    pub(crate) result: ImportResult,
    pub(crate) step4_failure: Option<DocumentStep4Failure>,
}

pub fn install_and_publish_document(
    prepared_import: &PreparedDocumentImport,
    request: &DocumentImportRequest<'_>,
    publication: &dyn PublicationOperations,
    may_write_record: Option<&dyn Fn() -> bool>,
) -> ImportResult {
    install_and_publish_document_outcome(prepared_import, request, publication, may_write_record)
        .result
}

pub(crate) fn install_and_publish_document_outcome(
    prepared_import: &PreparedDocumentImport,
    request: &DocumentImportRequest<'_>,
    publication: &dyn PublicationOperations,
    may_write_record: Option<&dyn Fn() -> bool>,
) -> DocumentInstallOutcome {
    let keep =
        solstone_core_import::originals::captured_choice(request.journal_root, request.import_id);
    if prepared_import.items.is_empty()
        && prepared_import.hard_failures.is_empty()
        && prepared_import.errors.is_empty()
    {
        return DocumentInstallOutcome {
            result: empty_result("No documents found to import"),
            step4_failure: None,
        };
    }
    let mut files_created = Vec::new();
    let mut errors = prepared_import.errors.clone();
    let mut hard_failures = prepared_import.hard_failures.clone();
    let mut created_segments = Vec::new();
    let mut manifest_entries = Vec::new();
    let mut interrupted = false;
    let mut install_any_failed = false;
    let mut install_hard_failed = false;
    let mut manifest_failed = false;
    let mut publish_outcome: Option<DocumentStep4Failure> = None;

    for item in &prepared_import.items {
        if !solstone_core_import::work_continues() {
            interrupted = true;
            break;
        }
        let complete = item.prepared.extraction_complete();
        match install_artifacts(
            item,
            request.journal_root,
            &item.claim.day,
            publication,
            keep.is_none() || (keep == Some(true) && complete),
            keep.is_none(),
            keep.map(|_| request.import_id),
        ) {
            Ok(transcript) => files_created.push(transcript),
            Err(error) => {
                install_any_failed = true;
                let failure = format!(
                    "{}: document import failed ({error})",
                    display_name(&item.source)
                );
                if error.is_marker_failure() {
                    install_hard_failed = true;
                    hard_failures.push(failure.clone());
                }
                errors.push(failure);
                continue;
            }
        }
        created_segments.push(CreatedSegment {
            day: item.claim.day.clone(),
            segment: item.claim.segment.clone(),
            stream: STREAM.to_owned(),
            hints: StreamHints::default(),
        });
        manifest_entries.push(json!({
            "id": format!("document-{}", item.input_index),
            "title": item.attached_note.as_ref().map(|note| note.title().into()).unwrap_or_else(|| item.source.file_stem().unwrap_or_default().to_string_lossy()),
            "date": item.claim.day,
            "type": "document",
            "preview": item.attached_note.as_ref().map(|note| note.preview(200)).unwrap_or_else(|| char_prefix(&item.prepared.transcript, 200)),
            "meta": {
                "page_count": item.page_count,
                "engine": item.engine,
                "timestamp_source": item.timestamp_source,
                "text_layer_pages": item.prepared.stats.text_layer_pages,
                "recognized_pages": item.prepared.stats.recognized_pages,
                "model_extracted_pages": item.prepared.stats.model_extracted_pages,
                "unavailable_pages": item.prepared.stats.unavailable_pages,
                "image_described_pages": item.prepared.stats.image_described_pages,
                "model_calls": item.prepared.stats.model_calls,
                "warnings": item.prepared.warnings,
            },
            "segments": [{"day": created_segments.last().expect("created segment").day, "key": created_segments.last().expect("created segment").segment}],
        }));
    }

    if !interrupted {
        if !manifest_entries.is_empty()
            && let Err(error) =
                write_document_content_manifest(request.import_dir, &manifest_entries)
        {
            manifest_failed = true;
            let failure = format!("document content manifest: {error}");
            errors.push(failure.clone());
            hard_failures.push(failure);
        }
        if !created_segments.is_empty() {
            let paths = files_created.iter().map(PathBuf::from).collect::<Vec<_>>();
            match publish_with_operations(
                PublicationInput {
                    journal: request.journal_root,
                    import_dir: Some(request.import_dir),
                    import_id: request.import_id,
                    importer: "document",
                    revision: request.revision,
                    segments: &created_segments,
                    files_created: &paths,
                    index_only: &[],
                    may_write_record,
                },
                publication,
            ) {
                Ok(record) if record.status == PublicationStatus::Failure => {
                    publish_outcome = Some(DocumentStep4Failure::PublicationFailed);
                    let failure =
                        "document publication failed (one or more publication operations failed)"
                            .to_owned();
                    errors.push(failure.clone());
                    hard_failures.push(failure);
                }
                Ok(_) => {}
                Err(error) => {
                    let failure = if matches!(
                        error,
                        solstone_core_import::publish::PublishError::NotAdmitted
                            | solstone_core_import::publish::PublishError::Superseded
                    ) {
                        publish_outcome = Some(DocumentStep4Failure::Interrupted);
                        "document publication failed (one or more publication operations failed)"
                            .to_owned()
                    } else {
                        publish_outcome = Some(DocumentStep4Failure::PublicationUnconfirmed);
                        format!("document publication failed ({error})")
                    };
                    errors.push(failure.clone());
                    hard_failures.push(failure);
                }
            }
        }
    }
    let step4_failure =
        if matches!(publish_outcome, Some(DocumentStep4Failure::Interrupted)) || interrupted {
            Some(DocumentStep4Failure::Interrupted)
        } else if matches!(
            publish_outcome,
            Some(DocumentStep4Failure::PublicationUnconfirmed)
        ) {
            Some(DocumentStep4Failure::PublicationUnconfirmed)
        } else if matches!(
            publish_outcome,
            Some(DocumentStep4Failure::PublicationFailed)
        ) || manifest_failed
            || install_hard_failed
            || (install_any_failed && created_segments.is_empty())
        {
            Some(DocumentStep4Failure::PublicationFailed)
        } else {
            None
        };
    let days = created_segments
        .iter()
        .map(|segment| segment.day.clone())
        .collect::<BTreeSet<_>>();
    let locale = solstone_core_cli_copy::cli_locale();
    let documents = crate::save::cardinal_count(
        locale,
        "journal.cli.importer.count.pdf.document",
        created_segments.len() as u64,
    );
    let day_label =
        crate::save::cardinal_count(locale, "journal.cli.importer.count.day", days.len() as u64);
    let segments = crate::save::cardinal_count(
        locale,
        "journal.cli.importer.count.segment",
        created_segments.len() as u64,
    );
    DocumentInstallOutcome {
        result: ImportResult {
            entries_written: u64::try_from(created_segments.len()).expect("segment count fits u64"),
            entities_seeded: 0,
            files_created,
            errors,
            summary: solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.importer.summary.document",
                [
                    ("documents", &documents),
                    ("days", &day_label),
                    ("segments", &segments),
                ],
            ),
            hard_failures,
            segments: (!created_segments.is_empty()).then(|| {
                created_segments
                    .iter()
                    .map(|segment| (segment.day.clone(), segment.segment.clone()))
                    .collect()
            }),
            date_range: date_range(
                &prepared_import.timestamps,
                &solstone_core_journal_config::owner_zone(request.journal_root),
            ),
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
        step4_failure,
    }
}

pub fn import(
    request: DocumentImportRequest<'_>,
    worker: &dyn PdfWorker,
    model: &dyn DocumentModelClient,
    publication: &dyn PublicationOperations,
) -> ImportResult {
    let prepared = prepare_document_import(&request, worker, model);
    install_and_publish_document(&prepared, &request, publication, None)
}

fn empty_result(summary: &str) -> ImportResult {
    ImportResult {
        entries_written: 0,
        entities_seeded: 0,
        files_created: Vec::new(),
        errors: Vec::new(),
        summary: summary.to_owned(),
        hard_failures: Vec::new(),
        segments: None,
        date_range: None,
        merge_summary: None,
        principal_collision: None,
        merge_log_path: None,
        merge_staging_path: None,
        raw_retention: None,
    }
}

pub(crate) fn worker_request(
    command: PdfCommand,
    source: &Path,
    password: Option<&str>,
    render: Option<PdfRenderOptions>,
) -> PdfWorkerRequest {
    PdfWorkerRequest {
        command,
        source: source.to_path_buf(),
        password: password.map(str::to_owned),
        render,
        #[cfg(windows)]
        resources: PdfWorkerResources::default(),
    }
}

fn is_regular_non_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|metadata| !metadata.file_type().is_symlink() && metadata.is_file())
}

fn find_documents(path: &Path) -> Vec<PathBuf> {
    if path.is_dir() && crate::strava::looks_like_strava_download(path, None) {
        return Vec::new();
    }
    find_documents_matching(path, is_supported_document)
}

fn find_documents_matching(path: &Path, predicate: fn(&Path) -> bool) -> Vec<PathBuf> {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Vec::new();
    };
    if meta.file_type().is_symlink() {
        return Vec::new();
    }
    if meta.is_file() {
        return if predicate(path) {
            vec![path.to_path_buf()]
        } else {
            Vec::new()
        };
    }
    if !meta.is_dir() {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut docs = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|entry| is_regular_non_symlink(entry) && predicate(entry))
        .collect::<Vec<_>>();
    docs.sort();
    docs
}

fn is_pdf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
}

fn is_unambiguous_extracted_document(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(solstone_core_doc_extract::is_unambiguous_document_extension)
}

fn is_unambiguous_document(path: &Path) -> bool {
    is_pdf(path) || is_attached_note(path) || is_unambiguous_extracted_document(path)
}

fn is_attached_note(path: &Path) -> bool {
    path.extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(crate::attached_note::EXTENSION))
}

fn is_extracted_document(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(solstone_core_doc_extract::is_supported_extension)
}

fn is_supported_document(path: &Path) -> bool {
    is_pdf(path) || is_attached_note(path) || is_extracted_document(path)
}

fn original_filename_for(path: &Path) -> String {
    let ext = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|ext| {
            ext == "pdf"
                || ext == crate::attached_note::EXTENSION
                || solstone_core_doc_extract::is_supported_extension(ext)
        });
    match ext {
        Some(ext) => format!("original.{ext}"),
        None => ORIGINAL.to_owned(),
    }
}

fn is_supported_original_name(name: &str) -> bool {
    let Some(ext) = name.strip_prefix("original.") else {
        return false;
    };
    !ext.is_empty()
        && !ext.contains('.')
        && (ext.eq_ignore_ascii_case("pdf")
            || ext.eq_ignore_ascii_case(crate::attached_note::EXTENSION)
            || solstone_core_doc_extract::is_supported_extension(ext))
}

struct ReadDocumentBytes {
    bytes: Vec<u8>,
    sha256: String,
    modified: Option<SystemTime>,
}

enum ExtractedContent {
    Office(ExtractedDocument),
    Note(crate::attached_note::Note),
}

struct ExtractedFile {
    read: ReadDocumentBytes,
    content: ExtractedContent,
}

fn read_bounded_document_bytes(
    path: &Path,
    max_bytes: u64,
) -> Result<ReadDocumentBytes, DocumentFailure> {
    let link_meta =
        fs::symlink_metadata(path).map_err(|error| DocumentFailure::UnreadableDocument {
            detail: collapse_line(&error.to_string()),
        })?;
    if link_meta.file_type().is_symlink() || !link_meta.is_file() {
        return Err(DocumentFailure::UnreadableDocument {
            detail: "document source must be a regular file".to_owned(),
        });
    }
    let file = fs::File::open(path).map_err(|error| DocumentFailure::UnreadableDocument {
        detail: collapse_line(&error.to_string()),
    })?;
    let fd_meta = file
        .metadata()
        .map_err(|error| DocumentFailure::UnreadableDocument {
            detail: collapse_line(&error.to_string()),
        })?;
    if !fd_meta.is_file() {
        return Err(DocumentFailure::UnreadableDocument {
            detail: "document source is not a regular file".to_owned(),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if link_meta.dev() != fd_meta.dev() || link_meta.ino() != fd_meta.ino() {
            return Err(DocumentFailure::UnreadableDocument {
                detail: "document source changed during open".to_owned(),
            });
        }
    }
    if fd_meta.len() > max_bytes {
        return Err(DocumentFailure::LimitExceeded {
            detail: format!(
                "input size {} bytes exceeds limit of {} bytes",
                fd_meta.len(),
                max_bytes
            ),
        });
    }
    let modified = fd_meta.modified().ok();
    let mut bytes =
        Vec::with_capacity(usize::try_from(fd_meta.len()).unwrap_or(0).min(1024 * 1024));
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| DocumentFailure::UnreadableDocument {
            detail: collapse_line(&error.to_string()),
        })?;
    if (bytes.len() as u64) > max_bytes {
        return Err(DocumentFailure::LimitExceeded {
            detail: format!("input exceeds limit of {max_bytes} bytes"),
        });
    }
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    Ok(ReadDocumentBytes {
        bytes,
        sha256,
        modified,
    })
}

fn extract_document_file(
    path: &Path,
    limits: &ExtractLimits,
) -> Result<ExtractedFile, DocumentFailure> {
    if is_attached_note(path) {
        let read = read_bounded_document_bytes(path, crate::attached_note::MAX_BYTES as u64)?;
        let note = crate::attached_note::Note::parse(&read.bytes).map_err(|detail| {
            DocumentFailure::UnreadableDocument {
                detail: detail.to_owned(),
            }
        })?;
        return Ok(ExtractedFile {
            read,
            content: ExtractedContent::Note(note),
        });
    }
    let read = read_bounded_document_bytes(path, limits.max_input_bytes)?;
    let hint = path.file_name().and_then(|name| name.to_str());
    match solstone_core_doc_extract::extract_bytes(&read.bytes, hint, limits) {
        Ok(ExtractOutcome::Extracted(doc)) => Ok(ExtractedFile {
            read,
            content: ExtractedContent::Office(doc),
        }),
        Ok(ExtractOutcome::Encrypted) => Err(DocumentFailure::EncryptedDocument),
        Ok(ExtractOutcome::Empty { .. }) => Err(DocumentFailure::EmptyDocument),
        Ok(ExtractOutcome::Unsupported) => Err(DocumentFailure::UnreadableDocument {
            detail: "unsupported document format".to_owned(),
        }),
        Err(ExtractError::LimitExceeded(detail)) => Err(DocumentFailure::LimitExceeded {
            detail: collapse_line(&detail),
        }),
        Err(ExtractError::Invalid(detail) | ExtractError::Internal(detail)) => {
            Err(DocumentFailure::UnreadableDocument {
                detail: collapse_line(&detail),
            })
        }
    }
}

#[derive(Clone)]
struct TimestampChoice {
    timestamp: SystemTime,
    source: &'static str,
}

fn validate_owner_time(source: &Path, owner: Option<&str>, zone: &TimeZone) -> Result<(), String> {
    if source.is_file()
        && let Some(owner) = owner
    {
        solstone_core_import::validate_timestamp(owner).map_err(|error| error.to_string())?;
        if owner_wall_to_system_time(owner, zone).is_none() {
            return Err(
                "that date and time does not exist in your time zone; choose another time"
                    .to_owned(),
            );
        }
    }
    Ok(())
}

fn owner_wall_to_system_time(stamp_str: &str, zone: &TimeZone) -> Option<SystemTime> {
    let naive = jiff::civil::DateTime::strptime("%Y%m%d_%H%M%S", stamp_str).ok()?;
    let earliest = solstone_core_time::from_local(zone, naive).earliest()?;
    SystemTime::try_from(earliest.timestamp()).ok()
}

/// A system time as an instant; one past the representable years is a fault,
/// as it is for the system clock.
fn instant_of(time: SystemTime) -> Timestamp {
    Timestamp::try_from(time).expect("a system time within the representable years")
}

/// An instant as a system time.
fn system_time_of(instant: &ZonedDateTime) -> SystemTime {
    SystemTime::try_from(instant.timestamp()).expect("an instant a system time can hold")
}

fn claim_timestamp(
    payload: &PdfPayload,
    source: &Path,
    now: SystemTime,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    single_file: bool,
) -> TimestampChoice {
    if single_file
        && let Some(owner) = owner_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(owner)
        && let Some(timestamp) = owner_wall_to_system_time(ts.as_str(), zone)
    {
        return TimestampChoice {
            timestamp,
            source: "owner",
        };
    }

    let filename = source.file_name().and_then(|name| name.to_str());
    if single_file
        && let Some(filename_stamp) = solstone_core_import::detect_creation(source, filename, zone)
    {
        let credible_creation = payload
            .metadata
            .creation_date
            .as_deref()
            .and_then(parse_metadata_date)
            .filter(|timestamp| timestamp_in_window(*timestamp, now));
        let conflicts = if let Some(creation_time) = credible_creation {
            let creation_wall = instant_of(creation_time)
                .to_zoned_datetime(zone.clone())
                .strftime("%Y%m%d_%H%M%S")
                .to_string();
            filename_stamp.as_str() != creation_wall
        } else {
            false
        };

        if !conflicts
            && let Some(timestamp) = owner_wall_to_system_time(filename_stamp.as_str(), zone)
        {
            return TimestampChoice {
                timestamp,
                source: "filename",
            };
        }
    }

    for date in [&payload.metadata.mod_date, &payload.metadata.creation_date] {
        if let Some(timestamp) = date
            .as_deref()
            .and_then(parse_metadata_date)
            .filter(|timestamp| timestamp_in_window(*timestamp, now))
        {
            return TimestampChoice {
                timestamp,
                source: "pdf-metadata",
            };
        }
    }
    if let Ok(metadata) = fs::metadata(source)
        && let Ok(timestamp) = metadata.modified()
        && timestamp_in_window(timestamp, now)
    {
        return TimestampChoice {
            timestamp,
            source: "file-mtime",
        };
    }
    if single_file
        && let Some(fallback) = fallback_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(fallback)
        && let Some(timestamp) = owner_wall_to_system_time(ts.as_str(), zone)
    {
        return TimestampChoice {
            timestamp,
            source: "fallback",
        };
    }
    TimestampChoice {
        timestamp: now,
        source: "import-time",
    }
}

fn claim_timestamp_extracted(
    source: &Path,
    modified: Option<SystemTime>,
    now: SystemTime,
    zone: &TimeZone,
    owner_timestamp: Option<&str>,
    fallback_timestamp: Option<&str>,
    single_file: bool,
) -> TimestampChoice {
    if single_file
        && let Some(owner) = owner_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(owner)
        && let Some(timestamp) = owner_wall_to_system_time(ts.as_str(), zone)
    {
        return TimestampChoice {
            timestamp,
            source: "owner",
        };
    }
    let filename = source.file_name().and_then(|name| name.to_str());
    if single_file
        && let Some(filename_stamp) = solstone_core_import::detect_creation(source, filename, zone)
        && let Some(timestamp) = owner_wall_to_system_time(filename_stamp.as_str(), zone)
    {
        return TimestampChoice {
            timestamp,
            source: "filename",
        };
    }
    if let Some(timestamp) = modified
        && timestamp_in_window(timestamp, now)
    {
        return TimestampChoice {
            timestamp,
            source: "file-mtime",
        };
    }
    if single_file
        && let Some(fallback) = fallback_timestamp
        && let Ok(ts) = solstone_core_import::validate_timestamp(fallback)
        && let Some(timestamp) = owner_wall_to_system_time(ts.as_str(), zone)
    {
        return TimestampChoice {
            timestamp,
            source: "fallback",
        };
    }
    TimestampChoice {
        timestamp: now,
        source: "import-time",
    }
}

fn parse_metadata_date(value: &str) -> Option<SystemTime> {
    solstone_core_time::parse_rfc3339(value)
        .ok()
        .and_then(|time| SystemTime::try_from(time.timestamp()).ok())
}

fn timestamp_in_window(timestamp: SystemTime, now: SystemTime) -> bool {
    timestamp.duration_since(UNIX_EPOCH).is_ok()
        && timestamp <= now.checked_add(Duration::from_secs(86_400)).unwrap_or(now)
}

#[derive(Clone)]
pub struct SegmentClaim {
    day: String,
    segment: String,
    timestamp: SystemTime,
    already_imported: bool,
    binding: Option<std::sync::Arc<solstone_core_journal_io::JournalRoot>>,
}

/// A chronicle segment could not be claimed. Day overflow and the 60-candidate
/// limit leave every occupant unchanged.
#[derive(Debug)]
pub enum DocumentSegmentError {
    DayOverflow {
        day: String,
        stream: String,
        start: String,
    },
    Collision {
        day: String,
        stream: String,
        start: String,
        attempts: u32,
    },
    Io {
        path: PathBuf,
        detail: String,
    },
}

impl fmt::Display for DocumentSegmentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DayOverflow { day, stream, start } => write!(
                formatter,
                "document-segment-day-overflow day={day} stream={stream} start={start}"
            ),
            Self::Collision {
                day,
                stream,
                start,
                attempts,
            } => write!(
                formatter,
                "document-segment-collision day={day} stream={stream} start={start} attempts={attempts}"
            ),
            Self::Io { path, detail } => {
                write!(formatter, "{}: {detail}", path.display())
            }
        }
    }
}

fn claim_segment(
    journal: &Path,
    zone: &TimeZone,
    start: SystemTime,
    sha256: &str,
    occupied: &mut HashMap<(String, String), String>,
    force: bool,
) -> Result<SegmentClaim, DocumentSegmentError> {
    allocate_segment(journal, zone, start, sha256, occupied, force, true)
}

fn allocate_segment(
    journal: &Path,
    zone: &TimeZone,
    start: SystemTime,
    sha256: &str,
    occupied: &mut HashMap<(String, String), String>,
    force: bool,
    publish: bool,
) -> Result<SegmentClaim, DocumentSegmentError> {
    let start_local = instant_of(start).to_zoned_datetime(zone.clone());
    let day = start_local.strftime("%Y%m%d").to_string();
    let parent_rel = format!("chronicle/{day}/{STREAM}");
    let parent =
        contained_path(journal, &parent_rel).map_err(|error| DocumentSegmentError::Io {
            path: journal.join(&parent_rel),
            detail: error.to_string(),
        })?;
    if publish {
        fs::create_dir_all(&parent).map_err(|error| DocumentSegmentError::Io {
            path: parent.clone(),
            detail: error.to_string(),
        })?;
    }

    for attempt in 0..DOCUMENT_SEGMENT_PROBE_LIMIT {
        let candidate_local = start_local
            .checked_add(SignedDuration::from_secs(i64::from(attempt)))
            .expect("a probed segment time is a representable time");
        if candidate_local.strftime("%Y%m%d").to_string() != day {
            return Err(DocumentSegmentError::DayOverflow {
                day,
                stream: STREAM.to_owned(),
                start: start_local.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
            });
        }
        let segment = format!("{}_0", candidate_local.strftime("%H%M%S"));
        let key = (day.clone(), segment.clone());
        if let Some(claimed_hash) = occupied.get(&key) {
            if claimed_hash == sha256 {
                return Ok(SegmentClaim {
                    day,
                    segment,
                    timestamp: system_time_of(&candidate_local),
                    already_imported: true,
                    binding: None,
                });
            }
            continue;
        }
        let removing_path = parent.join(format!("{REMOVING_SEGMENT_PREFIX}{segment}"));
        match path_lexists(&removing_path) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(error) => {
                return Err(DocumentSegmentError::Io {
                    path: removing_path,
                    detail: error.to_string(),
                });
            }
        }
        let candidate_path = parent.join(&segment);
        let candidate_io = |error: solstone_core_segment::SegmentError| DocumentSegmentError::Io {
            path: candidate_path.clone(),
            detail: error.to_string(),
        };
        // A key the owner removed is free again: what arrives is new data. Only
        // a removal still in progress steps on. A preview does not touch the
        // tombstone; a publish lets it give way before the write lock is taken.
        let removed = match solstone_core_segment::owner_deletion_state(&candidate_path)
            .map_err(candidate_io)?
        {
            solstone_core_segment::OwnerDeletionState::Live => false,
            solstone_core_segment::OwnerDeletionState::Deleted => true,
            solstone_core_segment::OwnerDeletionState::Staged
            | solstone_core_segment::OwnerDeletionState::Occupied => continue,
        };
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
                .map_err(|error| DocumentSegmentError::Io {
                    path: candidate_path.clone(),
                    detail: error.to_string(),
                })?,
            )
        } else {
            None
        };
        let fresh = if reclaimed {
            // Under the lock, the reclaimed folder is ours only while it is
            // still empty; anything written into it meanwhile steps us on.
            if !empty_directory(&candidate_path)? {
                continue;
            }
            true
        } else if removed && !publish {
            true
        } else if publish {
            match fs::create_dir(&candidate_path) {
                Ok(()) => true,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
                // `create_dir` follows a dangling symlink and reports the missing
                // target. The symlink itself is the occupant: leave it and move on.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    match fs::symlink_metadata(&candidate_path) {
                        Ok(metadata) if metadata.file_type().is_symlink() => continue,
                        Ok(_) => false,
                        Err(stat_error) => {
                            return Err(DocumentSegmentError::Io {
                                path: candidate_path,
                                detail: stat_error.to_string(),
                            });
                        }
                    }
                }
                Err(error) => {
                    return Err(DocumentSegmentError::Io {
                        path: candidate_path,
                        detail: error.to_string(),
                    });
                }
            }
        } else {
            !path_lexists(&candidate_path).map_err(|error| DocumentSegmentError::Io {
                path: candidate_path.clone(),
                detail: error.to_string(),
            })?
        };
        if fresh || reusable_original(&candidate_path, sha256)? {
            if !fresh && !force && document_transcript_exists(&candidate_path)? {
                return Ok(SegmentClaim {
                    day,
                    segment,
                    timestamp: system_time_of(&candidate_local),
                    already_imported: true,
                    binding: None,
                });
            }
            occupied.insert(key, sha256.to_owned());
            if !publish {
                return Ok(SegmentClaim {
                    day,
                    segment,
                    timestamp: system_time_of(&candidate_local),
                    already_imported: false,
                    binding: None,
                });
            }
            let resolved =
                SegmentDir::resolve(journal, &day, &segment, STREAM).map_err(|error| {
                    DocumentSegmentError::Io {
                        path: journal.to_path_buf(),
                        detail: error.to_string(),
                    }
                })?;
            create_directory_with_mode(resolved.path(), DIRECTORY_MODE).map_err(|error| {
                DocumentSegmentError::Io {
                    path: resolved.path().to_path_buf(),
                    detail: error.to_string(),
                }
            })?;
            return Ok(SegmentClaim {
                day,
                segment,
                timestamp: system_time_of(&candidate_local),
                already_imported: false,
                binding: Some(std::sync::Arc::new(
                    solstone_core_journal_io::JournalRoot::open(resolved.path()).map_err(
                        |error| DocumentSegmentError::Io {
                            path: resolved.path().to_path_buf(),
                            detail: error.to_string(),
                        },
                    )?,
                )),
            });
        }
    }

    Err(DocumentSegmentError::Collision {
        day,
        stream: STREAM.to_owned(),
        start: start_local.strftime("%Y-%m-%dT%H:%M:%S").to_string(),
        attempts: DOCUMENT_SEGMENT_PROBE_LIMIT,
    })
}

/// Installing the original precedes the transcript. A failure between them
/// leaves retryable bytes, not a completed document import.
fn document_transcript_exists(candidate: &Path) -> Result<bool, DocumentSegmentError> {
    let transcript = candidate.join(TRANSCRIPT);
    match fs::symlink_metadata(&transcript) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
        Ok(_) => Err(DocumentSegmentError::Io {
            path: transcript,
            detail: "document transcript is not a regular file".to_owned(),
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(DocumentSegmentError::Io {
            path: transcript,
            detail: error.to_string(),
        }),
    }
}

fn empty_directory(path: &Path) -> Result<bool, DocumentSegmentError> {
    let io = |error: io::Error| DocumentSegmentError::Io {
        path: path.to_path_buf(),
        detail: error.to_string(),
    };
    if !fs::symlink_metadata(path).map_err(io)?.is_dir() {
        return Ok(false);
    }
    Ok(fs::read_dir(path).map_err(io)?.next().is_none())
}

fn document_source_reference(candidate: &Path) -> Option<serde_json::Value> {
    let reference = candidate.join(SOURCE_REFERENCE);
    if !fs::symlink_metadata(&reference).ok()?.is_file() {
        return None;
    }
    serde_json::from_slice(&fs::read(reference).ok()?).ok()
}

/// Accept the same regular original or an extracted document with the same
/// source hash. Any other occupant is left alone.
fn reusable_original(candidate: &Path, sha256: &str) -> Result<bool, DocumentSegmentError> {
    let metadata = match fs::symlink_metadata(candidate) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(DocumentSegmentError::Io {
                path: candidate.to_path_buf(),
                detail: error.to_string(),
            });
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Ok(false);
    }
    let tombstone = candidate.join("tombstone.json");
    match path_lexists(&tombstone) {
        Ok(true) => return Ok(false),
        Ok(false) => {}
        Err(error) => {
            return Err(DocumentSegmentError::Io {
                path: tombstone,
                detail: error.to_string(),
            });
        }
    }
    let entries = fs::read_dir(candidate).map_err(|error| DocumentSegmentError::Io {
        path: candidate.to_path_buf(),
        detail: error.to_string(),
    })?;
    let mut originals = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| DocumentSegmentError::Io {
            path: candidate.to_path_buf(),
            detail: error.to_string(),
        })?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("original.") && !name.ends_with(".lock") {
            originals.push(entry.path());
        }
    }
    if originals.is_empty() {
        return Ok(document_source_reference(candidate)
            .as_ref()
            .and_then(|row| row["source_sha256"].as_str())
            == Some(sha256));
    }
    if originals.len() != 1
        || !originals[0]
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_supported_original_name)
    {
        return Ok(false);
    }
    let original = &originals[0];
    let original_meta = match fs::symlink_metadata(original) {
        Ok(metadata) => metadata,
        Err(_) => return Ok(false),
    };
    if original_meta.file_type().is_symlink() || !original_meta.is_file() {
        return Ok(false);
    }
    let occupant_hash = match hash_source(original) {
        Ok(hash) => hash,
        Err(_) => return Ok(false),
    };
    Ok(occupant_hash.as_str() == sha256)
}

fn render_set(payload: &PdfPayload) -> BTreeSet<usize> {
    payload
        .pages
        .iter()
        .filter(|page| {
            page.error.is_none()
                && (page.chars < PAGE_TEXT_MIN_CHARS
                    || page.image_area_fraction >= PAGE_IMAGE_DESCRIBE_MIN)
        })
        .map(|page| page.index)
        .collect()
}

fn rendered_pages(
    payload: &PdfPayload,
    render_dir: &Path,
) -> (
    std::collections::BTreeMap<usize, PathBuf>,
    std::collections::BTreeMap<usize, String>,
) {
    let mut rasters = std::collections::BTreeMap::new();
    let mut errors = std::collections::BTreeMap::new();
    for page in &payload.pages {
        if let Some(error) = &page.error {
            errors.insert(page.index, collapse_line(error));
            continue;
        }
        let Some(rendered) = &page.rendered else {
            continue;
        };
        let path = render_dir.join(rendered);
        if path.is_file() {
            rasters.insert(page.index, path);
        } else {
            errors.insert(
                page.index,
                format!("page {}: rendered page image missing", page.index),
            );
        }
    }
    (rasters, errors)
}

fn merge_warnings(first: &[String], second: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    first
        .iter()
        .chain(second)
        .map(|warning| collapse_line(warning))
        .filter(|warning| !warning.is_empty() && seen.insert(warning.clone()))
        .collect()
}

#[derive(Clone, Default)]
pub struct RenderStats {
    pub text_layer_pages: u64,
    pub recognized_pages: u64,
    pub model_extracted_pages: u64,
    pub unavailable_pages: u64,
    pub unavailable_descriptions: u64,
    pub image_described_pages: u64,
    pub model_calls: u64,
}

enum RenderedPageImage {
    Described(String),
    Unavailable { reason: String, has_raster: bool },
}

enum RenderedPageBody {
    TextLayer {
        text: String,
        image: Option<RenderedPageImage>,
    },
    ModelExtracted(String),
    Unavailable {
        reason: String,
        has_raster: bool,
    },
}

struct RenderedPage {
    index: usize,
    body: RenderedPageBody,
}

enum DocumentBody {
    AttachedNote(String),
    Pdf {
        engine: Option<String>,
        page_count: usize,
        stats: RenderStats,
        pages: Vec<RenderedPage>,
    },
    Extracted {
        markdown: String,
    },
}

struct DocumentTranscriptModel {
    title: String,
    date: String,
    timestamp_source: String,
    warnings: Vec<String>,
    body: DocumentBody,
}

impl DocumentTranscriptModel {
    fn build_document(
        &self,
        keep_rasters: bool,
    ) -> solstone_core_format::stored_markdown::Document {
        use solstone_core_format::stored_markdown::{
            Document,
            imported::{Copy, RasterNote},
        };

        if let DocumentBody::AttachedNote(body) = &self.body {
            return Document::plain(body.clone());
        }
        let mut doc = Document::plain(format!("# {}\n\n", self.title));
        doc.push_imported(Copy::DocumentType);
        doc.push_str("\n");
        match &self.body {
            DocumentBody::AttachedNote(_) => unreachable!("handled above"),
            DocumentBody::Pdf {
                engine,
                page_count,
                stats,
                pages,
            } => {
                doc.push_imported(Copy::DocumentPages { count: *page_count });
                doc.push_str("\n");
                doc.push_imported(Copy::DocumentDate {
                    date: self.date.clone(),
                    source: self.timestamp_source.clone(),
                });
                doc.push_str("\n");
                doc.push_imported(Copy::DocumentExtraction {
                    engine: engine.clone(),
                    text_layer: stats.text_layer_pages,
                    recognized: Some(stats.recognized_pages),
                    model_extracted: stats.model_extracted_pages,
                    unavailable: stats.unavailable_pages,
                    pages: *page_count,
                    image_described: stats.image_described_pages,
                    model_calls: stats.model_calls,
                });
                if !self.warnings.is_empty() {
                    doc.push_str("\n\n");
                    doc.push_imported(Copy::DocumentWorkerWarnings);
                    for warning in &self.warnings {
                        doc.push_str(&format!("\n- {warning}"));
                    }
                }
                doc.push_str("\n\n---\n\n");

                for (pos, page) in pages.iter().enumerate() {
                    if pos > 0 {
                        doc.push_str("\n\n");
                    }
                    doc.push_imported(Copy::DocumentPageHeading { page: page.index });
                    doc.push_str("\n\n");
                    match &page.body {
                        RenderedPageBody::TextLayer { text, image } => {
                            doc.push_str(text);
                            if !text.ends_with('\n') {
                                doc.push_str("\n");
                            }
                            if let Some(image) = image {
                                doc.push_str("\n");
                                match image {
                                    RenderedPageImage::Described(description) => {
                                        doc.push_imported(Copy::DocumentImageDescription {
                                            page: page.index,
                                            keep_raster: keep_rasters,
                                        });
                                        push_quoted_lines(&mut doc, description);
                                    }
                                    RenderedPageImage::Unavailable { reason, has_raster } => {
                                        let raster = if *has_raster {
                                            if keep_rasters {
                                                RasterNote::Preserved { page: page.index }
                                            } else {
                                                RasterNote::Stripped
                                            }
                                        } else {
                                            RasterNote::NoneProduced
                                        };
                                        doc.push_imported(
                                            Copy::DocumentImageDescriptionUnavailable {
                                                reason: reason.clone(),
                                                raster,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                        RenderedPageBody::ModelExtracted(text) => {
                            doc.push_imported(Copy::DocumentModelExtracted {
                                page: page.index,
                                keep_raster: keep_rasters,
                            });
                            push_quoted_lines(&mut doc, text);
                        }
                        RenderedPageBody::Unavailable { reason, has_raster } => {
                            let raster = if *has_raster {
                                if keep_rasters {
                                    RasterNote::Preserved { page: page.index }
                                } else {
                                    RasterNote::Stripped
                                }
                            } else {
                                RasterNote::NoneProduced
                            };
                            doc.push_imported(Copy::DocumentPageTextUnavailable {
                                reason: reason.clone(),
                                raster,
                            });
                        }
                    }
                    let trimmed_len = doc.trim_end_matches('\n').len();
                    doc.truncate(trimmed_len);
                }
            }
            DocumentBody::Extracted { markdown } => {
                doc.push_imported(Copy::DocumentDate {
                    date: self.date.clone(),
                    source: self.timestamp_source.clone(),
                });
                if !self.warnings.is_empty() {
                    doc.push_str("\n\n");
                    doc.push_imported(Copy::DocumentWorkerWarnings);
                    for warning in &self.warnings {
                        doc.push_str(&format!("\n- {warning}"));
                    }
                }
                doc.push_str("\n\n---\n\n");
                doc.push_str(markdown.trim_end());
            }
        }
        doc.push_str("\n");
        doc
    }
}

fn push_quoted_lines(doc: &mut solstone_core_format::stored_markdown::Document, text: &str) {
    for line in text.split('\n') {
        if line.is_empty() {
            doc.push_str("\n>");
        } else {
            doc.push_str(&format!("\n> {line}"));
        }
    }
}

pub struct PreparedDocument {
    pub transcript: String,
    pub rasters: std::collections::BTreeMap<usize, PathBuf>,
    pub warnings: Vec<String>,
    pub stats: RenderStats,
    doc_model: DocumentTranscriptModel,
}

impl PreparedDocument {
    /// Title the document by what it belongs to instead of its file name. An
    /// attached note keeps its own title.
    pub fn retitle(&mut self, title: &str) {
        let keep_rasters = match self.doc_model.body {
            DocumentBody::Pdf { .. } => true,
            DocumentBody::Extracted { .. } => false,
            DocumentBody::AttachedNote(_) => return,
        };
        self.doc_model.title = title.to_owned();
        self.transcript = self.doc_model.build_document(keep_rasters).into_text();
    }

    pub fn extraction_complete(&self) -> bool {
        self.stats.unavailable_pages == 0 && self.stats.unavailable_descriptions == 0
    }

    fn build_document(
        &self,
        keep_rasters: bool,
    ) -> solstone_core_format::stored_markdown::Document {
        self.doc_model.build_document(keep_rasters)
    }
}

struct RenderDocumentInput<'a> {
    source: &'a Path,
    payload: &'a PdfPayload,
    rasters: &'a std::collections::BTreeMap<usize, PathBuf>,
    render_errors: &'a std::collections::BTreeMap<usize, String>,
    timestamp: &'a TimestampChoice,
    claim_timestamp: SystemTime,
    zone: &'a TimeZone,
    warnings: &'a [String],
}

fn render_document(
    input: RenderDocumentInput<'_>,
    model: &dyn DocumentModelClient,
    ocr: &mut dyn PdfPageOcr,
) -> PreparedDocument {
    let mut stats = RenderStats::default();
    let mut pages = input.payload.pages.clone();
    pages.sort_by_key(|page| page.index);
    let rendered_pages = pages
        .iter()
        .map(|page| {
            render_page(
                page,
                input.rasters,
                input.render_errors,
                &mut stats,
                model,
                ocr,
            )
        })
        .collect::<Vec<_>>();
    let title = input
        .source
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let doc_model = DocumentTranscriptModel {
        title,
        date: day_for(input.claim_timestamp, input.zone),
        timestamp_source: input.timestamp.source.to_owned(),
        warnings: input.warnings.to_vec(),
        body: DocumentBody::Pdf {
            engine: (!input.payload.engine.is_empty()).then(|| input.payload.engine.clone()),
            page_count: input.payload.page_count,
            stats: stats.clone(),
            pages: rendered_pages,
        },
    };
    let transcript = doc_model.build_document(true).into_text();
    PreparedDocument {
        transcript,
        rasters: input.rasters.clone(),
        warnings: input.warnings.to_vec(),
        stats,
        doc_model,
    }
}

fn sanitize_inline_line(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_extracted_document(
    source: &Path,
    extracted: &ExtractedDocument,
    timestamp: &TimestampChoice,
    claim_timestamp: SystemTime,
    zone: &TimeZone,
) -> PreparedDocument {
    let title = extracted
        .title
        .as_deref()
        .map(sanitize_inline_line)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            sanitize_inline_line(&source.file_stem().unwrap_or_default().to_string_lossy())
        });
    let warnings = extracted
        .warnings
        .iter()
        .map(|warning| sanitize_inline_line(warning))
        .filter(|warning| !warning.is_empty())
        .collect::<Vec<_>>();
    let doc_model = DocumentTranscriptModel {
        title,
        date: day_for(claim_timestamp, zone),
        timestamp_source: timestamp.source.to_owned(),
        warnings: warnings.clone(),
        body: DocumentBody::Extracted {
            markdown: extracted.markdown.clone(),
        },
    };
    let transcript = doc_model.build_document(false).into_text();
    PreparedDocument {
        transcript,
        rasters: std::collections::BTreeMap::new(),
        warnings,
        stats: RenderStats::default(),
        doc_model,
    }
}

fn render_page(
    page: &PdfPage,
    rasters: &std::collections::BTreeMap<usize, PathBuf>,
    render_errors: &std::collections::BTreeMap<usize, String>,
    stats: &mut RenderStats,
    model: &dyn DocumentModelClient,
    ocr: &mut dyn PdfPageOcr,
) -> RenderedPage {
    let raster = rasters.get(&page.index);
    if page.error.is_none()
        && page.chars >= PAGE_TEXT_MIN_CHARS
        && let Some(text) = page.text.as_deref()
    {
        stats.text_layer_pages += 1;
        let image = if page.image_area_fraction >= PAGE_IMAGE_DESCRIBE_MIN {
            if let Some(raster) = raster {
                match generate_for_page(
                    DESCRIBE_PROMPT,
                    raster,
                    "import.document.describe",
                    DESCRIBE_MAX_OUTPUT_TOKENS,
                    stats,
                    model,
                ) {
                    Ok(description) => {
                        stats.image_described_pages += 1;
                        Some(RenderedPageImage::Described(description))
                    }
                    Err(reason) => {
                        stats.unavailable_descriptions += 1;
                        Some(RenderedPageImage::Unavailable {
                            reason: collapse_line(&reason),
                            has_raster: true,
                        })
                    }
                }
            } else {
                stats.unavailable_descriptions += 1;
                Some(RenderedPageImage::Unavailable {
                    reason: page_failure_reason(page, render_errors),
                    has_raster: false,
                })
            }
        } else {
            None
        };
        return RenderedPage {
            index: page.index,
            body: RenderedPageBody::TextLayer {
                text: text.to_owned(),
                image,
            },
        };
    }
    if page.error.is_none() && page.chars >= PAGE_TEXT_MIN_CHARS {
        stats.unavailable_pages += 1;
        return RenderedPage {
            index: page.index,
            body: RenderedPageBody::Unavailable {
                reason: format!("page {}: text layer missing", page.index),
                has_raster: raster.is_some(),
            },
        };
    }
    if page.error.is_none()
        && page.chars < PAGE_TEXT_MIN_CHARS
        && let Some(raster) = raster
    {
        if let Some(png) = read_bounded_raster(raster, LOCAL_PDF_OCR_MAX_RASTER_BYTES)
            && let Ok(text) = ocr.recognize_png(&png)
        {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                stats.recognized_pages += 1;
                return RenderedPage {
                    index: page.index,
                    body: RenderedPageBody::TextLayer {
                        text: trimmed.to_owned(),
                        image: None,
                    },
                };
            }
        }
        return match generate_for_page(
            reading_prompt(),
            raster,
            "import.document.vision",
            VISION_MAX_OUTPUT_TOKENS,
            stats,
            model,
        ) {
            Ok(text) => {
                stats.model_extracted_pages += 1;
                RenderedPage {
                    index: page.index,
                    body: RenderedPageBody::ModelExtracted(text),
                }
            }
            Err(reason) => {
                stats.unavailable_pages += 1;
                RenderedPage {
                    index: page.index,
                    body: RenderedPageBody::Unavailable {
                        reason: collapse_line(&reason),
                        has_raster: true,
                    },
                }
            }
        };
    }
    stats.unavailable_pages += 1;
    RenderedPage {
        index: page.index,
        body: RenderedPageBody::Unavailable {
            reason: page_failure_reason(page, render_errors),
            has_raster: false,
        },
    }
}

/// Measured on the bundled model (1.5 times the largest reply, rounded up to 256):
/// describing a page's picture, and reading a page that is only an image.
const DESCRIBE_MAX_OUTPUT_TOKENS: u64 = 1_280;
const VISION_MAX_OUTPUT_TOKENS: u64 = 2_048;

fn generate_for_page(
    prompt: &str,
    raster: &Path,
    context: &str,
    max_output_tokens: u64,
    stats: &mut RenderStats,
    model: &dyn DocumentModelClient,
) -> Result<String, String> {
    if !solstone_core_import::work_continues() {
        return Err("generate cancelled".to_owned());
    }
    if stats.model_calls >= MODEL_CALLS_MAX_PER_DOCUMENT {
        return Err("model-call limit reached".to_owned());
    }
    stats.model_calls += 1;
    let png = fs::read(raster).map_err(|error| collapse_line(&error.to_string()))?;
    let image = image::load_from_memory(&png).map_err(|error| collapse_line(&error.to_string()))?;
    let mut resized = Cursor::new(Vec::new());
    resize_for_vlm(image)
        .write_to(&mut resized, ImageFormat::Png)
        .map_err(|error| collapse_line(&error.to_string()))?;
    let request = GenerateRequest {
        id: None,
        context: context.to_owned(),
        contents: vec![
            ContentPart::Text {
                text: prompt.to_owned(),
            },
            ContentPart::Image {
                mime_type: "image/png".to_owned(),
                data: base64::engine::general_purpose::STANDARD.encode(resized.into_inner()),
            },
        ],
        system_instruction: None,
        temperature: 0.0,
        max_output_tokens,
        timeout_s: None,
        json_output: false,
        json_schema: None,
        attempt_index: 0,
        exclusive_admission: false,
        overflow_text: None,
        transport_retries: None,
    };
    let outcome = model.execute(&request);
    stats.model_calls += solstone_core_generate::take_document_resubmit_count();
    match outcome {
        Ok(GenerateResponse::Generated(response)) if !response.text.trim().is_empty() => {
            Ok(response.text.trim().to_owned())
        }
        Ok(GenerateResponse::Generated(_)) => Err("empty model response".to_owned()),
        Ok(GenerateResponse::Refused(response))
            if response.reason == RefusalReason::NoEngineConfigured =>
        {
            Err("no brain configured".to_owned())
        }
        Ok(GenerateResponse::Refused(response)) => {
            Err(format!("model refused: {}", response.reason.as_str()))
        }
        Ok(GenerateResponse::Cancelled) => Err("generate cancelled".to_owned()),
        Err(error) => Err(collapse_line(&format!("{error}"))),
    }
}

fn reading_prompt() -> &'static str {
    let source =
        include_str!("../../solstone-core-describe-categories/assets/categories/reading.md");
    source
        .split_once("\n}\n")
        .map_or(source, |(_, prompt)| prompt)
}

fn page_failure_reason(
    page: &PdfPage,
    render_errors: &std::collections::BTreeMap<usize, String>,
) -> String {
    collapse_line(
        page.error
            .as_deref()
            .or_else(|| render_errors.get(&page.index).map(String::as_str))
            .unwrap_or(&format!("page {}: page image missing", page.index)),
    )
}

#[derive(Debug)]
enum ArtifactInstallError {
    Write(String),
    StreamMarker {
        kind: &'static str,
        day: String,
        detail: String,
    },
}

impl ArtifactInstallError {
    fn is_marker_failure(&self) -> bool {
        matches!(self, Self::StreamMarker { .. })
    }
}

impl fmt::Display for ArtifactInstallError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Write(detail) => formatter.write_str(detail),
            Self::StreamMarker { kind, day, detail } => write!(
                formatter,
                "{kind} for {day} remains installed, but could not advance its stream marker: {detail}"
            ),
        }
    }
}

fn install_artifacts(
    item: &PreparedDocumentItem,
    journal_root: &Path,
    day: &str,
    publication: &dyn PublicationOperations,
    keep_original: bool,
    keep_rasters: bool,
    import_id: Option<&str>,
) -> Result<String, ArtifactInstallError> {
    let source = &item.source;
    let segment_dir = &item.segment_dir;
    let prepared = &item.prepared;
    let original_path = segment_dir.join(&item.original_name);
    let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
        [
            original_path.with_extension("jsonl"),
            segment_dir.join(TRANSCRIPT).with_extension("jsonl"),
        ],
        solstone_core_journal_io::LockOptions::default(),
    )
    .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    let pages_dir = segment_dir.join("pages");
    let commit = claims
        .commit(segment_dir)
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    item.claim
        .binding
        .as_deref()
        .ok_or_else(|| ArtifactInstallError::Write("document segment was not admitted".into()))?
        .revalidate_canonical_binding()
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    drop(commit);
    if keep_original {
        if let Some(bytes) = item.verified_bytes.as_deref() {
            install_original_bytes(
                &claims,
                segment_dir,
                bytes,
                item.source_modified,
                &original_path,
                journal_root,
                day,
                publication,
            )?;
        } else {
            install_original_pdf(
                &claims,
                segment_dir,
                source,
                &original_path,
                journal_root,
                day,
                publication,
            )?;
        }
        // Clean up any stale sibling `original.<old_ext>` left by an earlier import
        // of identical bytes under a different extension (e.g. `--force` .docx -> .docm).
        if let Ok(entries) = fs::read_dir(segment_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if let Some(name_str) = name.to_str()
                    && name_str != item.original_name
                    && is_supported_original_name(name_str)
                    && fs::symlink_metadata(entry.path())
                        .is_ok_and(|m| !m.file_type().is_symlink() && m.is_file())
                {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }
    if keep_rasters && !prepared.rasters.is_empty() {
        create_document_artifact_directories(segment_dir, &pages_dir)
            .map_err(ArtifactInstallError::Write)?;
        for (index, raster) in &prepared.rasters {
            install_page_raster(
                &claims,
                segment_dir,
                raster,
                &pages_dir.join(page_name(*index)),
            )
            .map_err(ArtifactInstallError::Write)?;
        }
    }
    let transcript = segment_dir.join(TRANSCRIPT);
    let _commit = claims
        .commit(segment_dir)
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    if let Some(import_id) = import_id {
        solstone_core_journal_io::atomic_replace(
            segment_dir.join(SOURCE_REFERENCE),
            serde_json::json!({
                "source_name": item.container_reference.as_ref()
                    .map_or_else(|| display_name(source), |(_, name)| name.clone()),
                "container_import_id": item.container_reference.as_ref().map(|(id, _)| id),
                "import_id": import_id,
                "extraction_complete": item.prepared.extraction_complete(),
                "source_sha256": item.source_hash,
                "source_timestamp": item.claim.timestamp.duration_since(UNIX_EPOCH).ok()
                    .map(|duration| duration.as_secs()),
            })
            .to_string()
            .as_bytes(),
            AtomicWriteOptions {
                mode: Some(FILE_MODE),
            },
        )
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    }
    if let Some(note) = &item.attached_note {
        note.install(
            segment_dir,
            item.verified_bytes
                .as_ref()
                .expect("note was parsed from verified bytes"),
        )
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    }
    let doc = prepared.build_document(keep_rasters);
    let _ = solstone_core_format::stored_markdown::remove_display_receipt(&transcript);
    write_document_transcript(&transcript, &doc).map_err(ArtifactInstallError::Write)?;
    let _ = doc.save_display_receipt_private(&transcript);
    Ok(transcript.display().to_string())
}

fn create_document_artifact_directories(
    segment_dir: &Path,
    pages_dir: &Path,
) -> Result<(), String> {
    create_directory_with_mode(segment_dir, DIRECTORY_MODE).map_err(|error| error.to_string())?;
    create_directory_with_mode(pages_dir, DIRECTORY_MODE).map_err(|error| error.to_string())
}

fn install_original_pdf(
    claims: &solstone_core_segment::output_attempt::OutputClaims,
    segment: &Path,
    source: &Path,
    destination: &Path,
    journal_root: &Path,
    day: &str,
    publication: &dyn PublicationOperations,
) -> Result<(), ArtifactInstallError> {
    let modified = fs::metadata(source)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    install_source_file_before_metadata(claims, segment, source, destination)
        .map_err(ArtifactInstallError::Write)?;
    publication
        .touch_stream_health_marker(journal_root, day)
        .map_err(|detail| ArtifactInstallError::StreamMarker {
            kind: "original PDF",
            day: day.to_owned(),
            detail,
        })?;
    set_installed_modified_time(destination, modified).map_err(ArtifactInstallError::Write)
}

#[allow(clippy::too_many_arguments)]
fn install_original_bytes(
    claims: &solstone_core_segment::output_attempt::OutputClaims,
    segment: &Path,
    bytes: &[u8],
    modified: Option<SystemTime>,
    destination: &Path,
    journal_root: &Path,
    day: &str,
    publication: &dyn PublicationOperations,
) -> Result<(), ArtifactInstallError> {
    let parent = destination
        .parent()
        .ok_or_else(|| ArtifactInstallError::Write("destination has no parent".to_owned()))?;
    let admitted_parent = solstone_core_journal_io::JournalRoot::open(parent)
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    let temporary = create_temporary_file(parent, destination.file_name().unwrap_or_default())
        .map_err(|error| ArtifactInstallError::Write(error.to_string()))?;
    if let Err(error) = fs::write(&temporary, bytes) {
        let _ = fs::remove_file(&temporary);
        return Err(ArtifactInstallError::Write(error.to_string()));
    }
    let _commit = match claims.commit(segment) {
        Ok(commit) => commit,
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(ArtifactInstallError::Write(error.to_string()));
        }
    };
    if let Err(error) = admitted_parent.revalidate_canonical_binding() {
        let _ = fs::remove_file(&temporary);
        return Err(ArtifactInstallError::Write(error.to_string()));
    }
    if let Err(error) = install_file(
        &temporary,
        destination,
        AtomicWriteOptions {
            mode: Some(FILE_MODE),
        },
    ) {
        let _ = fs::remove_file(&temporary);
        return Err(ArtifactInstallError::Write(error.to_string()));
    }
    publication
        .touch_stream_health_marker(journal_root, day)
        .map_err(|detail| ArtifactInstallError::StreamMarker {
            kind: "original document",
            day: day.to_owned(),
            detail,
        })?;
    if let Some(modified) = modified {
        set_installed_modified_time(destination, modified).map_err(ArtifactInstallError::Write)?;
    }
    Ok(())
}

fn install_page_raster(
    claims: &solstone_core_segment::output_attempt::OutputClaims,
    segment: &Path,
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    let modified = fs::metadata(source)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| error.to_string())?;
    install_source_file_before_metadata(claims, segment, source, destination)?;
    set_installed_modified_time(destination, modified)
}

fn install_source_file_before_metadata(
    claims: &solstone_core_segment::output_attempt::OutputClaims,
    segment: &Path,
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    let parent = destination
        .parent()
        .ok_or_else(|| "destination has no parent".to_owned())?;
    let admitted_parent =
        solstone_core_journal_io::JournalRoot::open(parent).map_err(|error| error.to_string())?;
    let temporary = create_temporary_file(parent, destination.file_name().unwrap_or_default())
        .map_err(|error| error.to_string())?;
    let installed = (|| {
        fs::copy(source, &temporary).map_err(|error| error.to_string())?;
        let _commit = claims.commit(segment).map_err(|error| error.to_string())?;
        admitted_parent
            .revalidate_canonical_binding()
            .map_err(|error| error.to_string())?;
        install_file(
            &temporary,
            destination,
            AtomicWriteOptions {
                mode: Some(FILE_MODE),
            },
        )
        .map_err(|error| error.to_string())
    })();
    if installed.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    installed
}

fn set_installed_modified_time(destination: &Path, modified: SystemTime) -> Result<(), String> {
    crate::shared::open_to_set_times(destination)
        .and_then(|file| file.set_times(fs::FileTimes::new().set_modified(modified)))
        .map_err(|error| error.to_string())
}

fn create_temporary_file(parent: &Path, name: &std::ffi::OsStr) -> std::io::Result<PathBuf> {
    loop {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{}.{}.tmp", name.to_string_lossy(), sequence));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(_) => return Ok(candidate),
            // Another name is worth a try only when this one is taken.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

#[derive(Debug)]
pub struct TemporaryRenderDirectory {
    path: PathBuf,
}

impl TemporaryRenderDirectory {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TemporaryRenderDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn create_temporary_render_directory() -> Result<TemporaryRenderDirectory, String> {
    let parent = std::env::temp_dir();
    loop {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(
            "solstone-document-render-{}-{sequence}",
            std::process::id()
        ));
        match fs::create_dir(&path) {
            Ok(()) => {
                #[cfg(unix)]
                fs::set_permissions(&path, fs::Permissions::from_mode(DIRECTORY_MODE))
                    .map_err(|error| error.to_string())?;
                return Ok(TemporaryRenderDirectory { path });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
}

fn write_document_transcript(path: &Path, text: &str) -> Result<(), String> {
    write_text(
        path,
        text,
        AtomicWriteOptions {
            mode: Some(FILE_MODE),
        },
    )
    .map_err(|error| error.to_string())
}

fn write_document_content_manifest(
    import_dir: &Path,
    entries: &[serde_json::Value],
) -> Result<(), String> {
    #[cfg(test)]
    if import_dir.join(".fail_manifest_write").exists() {
        return Err("simulated manifest write failure".to_string());
    }
    create_directory_with_mode(import_dir, DIRECTORY_MODE).map_err(|error| error.to_string())?;
    write_jsonl(
        import_dir.join("content_manifest.jsonl"),
        entries.iter().cloned(),
        AtomicWriteOptions {
            mode: Some(FILE_MODE),
        },
    )
    .map_err(|error| error.to_string())
}

fn owner_message(source: &Path, failure: &WorkerFailure) -> String {
    format!("{}: {}", display_name(source), owner_failure(failure))
}

fn owner_failure(failure: &WorkerFailure) -> DocumentFailure {
    match failure {
        WorkerFailure::Cancelled => DocumentFailure::Cancelled,
        WorkerFailure::TimedOut { timeout } => DocumentFailure::TimedOut { timeout: *timeout },
        WorkerFailure::ProtocolViolation { detail } => DocumentFailure::Protocol {
            detail: collapse_line(detail),
        },
        WorkerFailure::Process {
            exit_code,
            error,
            detail,
        } => {
            let detail = collapse_line(detail.as_deref().unwrap_or(error));
            match exit_code {
                Some(1) => DocumentFailure::Internal { detail },
                Some(2) => DocumentFailure::CallerBug { detail },
                Some(3) => DocumentFailure::PasswordRequired,
                Some(4) => DocumentFailure::Corrupt { detail },
                Some(5) => DocumentFailure::RenderIo { detail },
                Some(_) | None => DocumentFailure::Internal { detail },
            }
        }
    }
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn collapse_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn page_name(index: usize) -> String {
    format!("page-{index:04}.png")
}
fn char_prefix(value: &str, length: usize) -> String {
    value.chars().take(length).collect()
}
fn day_for(timestamp: SystemTime, zone: &TimeZone) -> String {
    instant_of(timestamp)
        .to_zoned_datetime(zone.clone())
        .strftime("%Y%m%d")
        .to_string()
}
fn date_range(timestamps: &[SystemTime], zone: &TimeZone) -> Option<(String, String)> {
    let mut days = timestamps
        .iter()
        .map(|timestamp| day_for(*timestamp, zone))
        .collect::<Vec<_>>();
    days.sort();
    days.first()
        .zip(days.last())
        .map(|(first, last)| (first.clone(), last.clone()))
}

#[cfg(test)]
mod claim_tests {
    use std::fs;
    #[cfg(feature = "full-tests")]
    use std::sync::{Arc, Barrier};
    #[cfg(feature = "full-tests")]
    use std::thread;
    use std::time::SystemTime;

    use jiff::tz::TimeZone;

    use super::{
        DOCUMENT_SEGMENT_PROBE_LIMIT, DocumentSegmentError, ORIGINAL, STREAM, claim_segment,
        hash_source,
    };

    fn utc(hour: i8, minute: i8, second: i8) -> SystemTime {
        let wall = jiff::civil::date(2026, 6, 16).at(hour, minute, second, 0);
        SystemTime::try_from(jiff::tz::Offset::UTC.to_timestamp(wall).unwrap()).unwrap()
    }

    fn parent(journal: &std::path::Path) -> std::path::PathBuf {
        journal.join("chronicle").join("20260616").join(STREAM)
    }

    fn segment_name(offset: u32) -> String {
        let total = 12 * 3600 + offset;
        let hour = total / 3600;
        let minute = (total % 3600) / 60;
        let second = total % 60;
        format!("{hour:02}{minute:02}{second:02}_0")
    }

    #[test]
    fn fresh_claim_creates_the_segment_before_returning() {
        let journal = tempfile::tempdir().unwrap();
        let mut occupied = std::collections::HashMap::new();
        let claim = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            "hash-a",
            &mut occupied,
            false,
        )
        .unwrap();
        assert_eq!(claim.day, "20260616");
        assert_eq!(claim.segment, "120000_0");
        assert!(!claim.already_imported);
        assert!(parent(journal.path()).join(&claim.segment).is_dir());
    }

    #[test]
    fn raw_document_install_revalidates_deletion_and_the_claimed_parent() {
        for mutation in ["unchanged", "deleted", "replaced"] {
            let journal = tempfile::tempdir().unwrap();
            let directory = parent(journal.path()).join("120000_0");
            solstone_core_segment::output_attempt::prepare_segment(&directory).unwrap();
            let source = journal.path().join("source.pdf");
            fs::write(&source, b"synthetic PDF bytes").unwrap();
            let destination = directory.join(ORIGINAL);
            let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
                [destination.with_extension("jsonl")],
                Default::default(),
            )
            .unwrap();
            match mutation {
                "deleted" => fs::write(directory.join("tombstone.json"), b"{}").unwrap(),
                "replaced" => {
                    let renamed = fs::rename(&directory, journal.path().join("previous"));
                    #[cfg(windows)]
                    if let Err(error) = &renamed {
                        // Windows holds the admitted directory against replacement.
                        assert!(matches!(error.raw_os_error(), Some(5 | 32)), "{error}");
                        assert!(directory.is_dir());
                        claims.commit(&directory).unwrap().revalidate().unwrap();
                        assert!(!destination.exists());
                        continue;
                    }
                    renamed.unwrap();
                    fs::create_dir(&directory).unwrap();
                }
                _ => (),
            }
            let result = super::install_source_file_before_metadata(
                &claims,
                &directory,
                &source,
                &destination,
            );
            if mutation == "unchanged" {
                result.unwrap();
                assert_eq!(fs::read(destination).unwrap(), b"synthetic PDF bytes");
            } else {
                assert!(result.is_err(), "{mutation}");
                assert!(!destination.exists(), "{mutation}");
                let left = fs::read_dir(&directory).unwrap();
                let left: Vec<_> = left.map(|entry| entry.unwrap().file_name()).collect();
                assert!(
                    !left
                        .iter()
                        .any(|name| name.to_string_lossy().ends_with(".tmp")),
                    "{mutation}: {left:?}"
                );
            }
        }
    }

    #[test]
    fn a_temporary_file_that_cannot_be_made_is_an_error_not_another_try() {
        let root = tempfile::tempdir().unwrap();
        let missing = root.path().join("missing");
        let name = std::ffi::OsStr::new(ORIGINAL);
        assert!(super::create_temporary_file(&missing, name).is_err());
        assert!(super::create_temporary_file(root.path(), name).is_ok());
    }

    #[test]
    fn same_batch_reuses_a_matching_hash_and_advances_a_different_one() {
        let journal = tempfile::tempdir().unwrap();
        let mut occupied = std::collections::HashMap::new();
        let first = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            "hash-a",
            &mut occupied,
            false,
        )
        .unwrap();
        let again = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            "hash-a",
            &mut occupied,
            true,
        )
        .unwrap();
        assert!(again.already_imported);
        assert_eq!(again.segment, first.segment);
        let other = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            "hash-b",
            &mut occupied,
            false,
        )
        .unwrap();
        assert_eq!(other.segment, "120001_0");
        assert!(parent(journal.path()).join("120001_0").is_dir());
    }

    #[test]
    fn matching_original_retries_and_force_keeps_those_bytes() {
        let journal = tempfile::tempdir().unwrap();
        let segment = parent(journal.path()).join("120000_0");
        fs::create_dir_all(&segment).unwrap();
        let bytes = b"%PDF-same-source";
        fs::write(segment.join(ORIGINAL), bytes).unwrap();
        let hash = hash_source(&segment.join(ORIGINAL)).unwrap().into_inner();
        let mut occupied = std::collections::HashMap::new();
        let retry = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            &hash,
            &mut occupied,
            false,
        )
        .unwrap();
        assert!(!retry.already_imported);
        assert_eq!(retry.segment, "120000_0");
        assert_eq!(fs::read(segment.join(ORIGINAL)).unwrap(), bytes);
        occupied.clear();
        let forced = claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            &hash,
            &mut occupied,
            true,
        )
        .unwrap();
        assert!(!forced.already_imported);
        assert_eq!(forced.segment, "120000_0");
        assert_eq!(fs::read(segment.join(ORIGINAL)).unwrap(), bytes);
    }

    #[test]
    fn matching_completed_document_skips_unless_forced() {
        let journal = tempfile::tempdir().unwrap();
        let segment = parent(journal.path()).join("120000_0");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join(ORIGINAL), b"%PDF-same-source").unwrap();
        fs::write(segment.join(super::TRANSCRIPT), b"completed transcript").unwrap();
        let hash = hash_source(&segment.join(ORIGINAL)).unwrap().into_inner();
        for (force, already_imported) in [(false, true), (true, false)] {
            let claim = claim_segment(
                journal.path(),
                &TimeZone::UTC,
                utc(12, 0, 0),
                &hash,
                &mut std::collections::HashMap::new(),
                force,
            )
            .unwrap();
            assert_eq!(claim.already_imported, already_imported);
            assert_eq!(claim.segment, "120000_0");
            assert_eq!(
                fs::read(segment.join(ORIGINAL)).unwrap(),
                b"%PDF-same-source"
            );
            assert_eq!(
                fs::read(segment.join(super::TRANSCRIPT)).unwrap(),
                b"completed transcript"
            );
        }
    }

    #[test]
    fn a_document_arriving_again_at_a_key_the_owner_removed_lands_at_that_key() {
        for force in [false, true] {
            let journal = tempfile::tempdir().unwrap();
            let root = parent(journal.path());
            fs::create_dir_all(&root).unwrap();
            let removed = root.join("120000_0");
            fs::create_dir(&removed).unwrap();
            fs::write(removed.join("tombstone.json"), b"tomb").unwrap();
            let claim = claim_segment(
                journal.path(),
                &TimeZone::UTC,
                utc(12, 0, 0),
                "same-hash",
                &mut std::collections::HashMap::new(),
                force,
            )
            .unwrap();
            assert_eq!(claim.segment, "120000_0");
            assert!(!claim.already_imported);
            assert!(claim.binding.is_some());
            assert!(removed.is_dir());
            assert!(!removed.join("tombstone.json").exists());
            assert!(!root.join("120001_0").exists());
        }
    }

    #[test]
    fn skips_a_removal_in_progress_and_conflicting_original_for_ordinary_and_force() {
        let journal = tempfile::tempdir().unwrap();
        let root = parent(journal.path());
        fs::create_dir_all(&root).unwrap();
        // A tombstone beside other files: the removal is part-way through.
        let tombstone = root.join("120000_0");
        fs::create_dir(&tombstone).unwrap();
        fs::write(tombstone.join("tombstone.json"), b"tomb").unwrap();
        fs::write(tombstone.join(ORIGINAL), b"kept-tomb").unwrap();
        fs::write(root.join(".removing_120001_0"), b"mark").unwrap();
        let conflict = root.join("120002_0");
        fs::create_dir(&conflict).unwrap();
        fs::write(conflict.join(ORIGINAL), b"other-pdf").unwrap();
        fs::write(conflict.join("note"), b"note").unwrap();
        let mut occupied = std::collections::HashMap::new();
        for force in [false, true] {
            let claim = claim_segment(
                journal.path(),
                &TimeZone::UTC,
                utc(12, 0, 0),
                "requested-hash",
                &mut occupied,
                force,
            )
            .unwrap();
            assert_eq!(claim.segment, "120003_0");
            occupied.clear();
            let _ = fs::remove_dir_all(root.join("120003_0"));
        }
        assert_eq!(fs::read(tombstone.join(ORIGINAL)).unwrap(), b"kept-tomb");
        assert_eq!(fs::read(tombstone.join("tombstone.json")).unwrap(), b"tomb");
        assert!(!root.join("120001_0").exists());
        assert_eq!(fs::read(root.join(".removing_120001_0")).unwrap(), b"mark");
        assert_eq!(fs::read(conflict.join(ORIGINAL)).unwrap(), b"other-pdf");
        assert_eq!(fs::read(conflict.join("note")).unwrap(), b"note");
    }

    #[cfg(unix)]
    #[test]
    fn skips_a_symlink_segment_without_following_it() {
        let journal = tempfile::tempdir().unwrap();
        let root = parent(journal.path());
        fs::create_dir_all(&root).unwrap();
        std::os::unix::fs::symlink("missing-target", root.join("120000_0")).unwrap();
        let mut occupied = std::collections::HashMap::new();
        for force in [false, true] {
            let claim = claim_segment(
                journal.path(),
                &TimeZone::UTC,
                utc(12, 0, 0),
                "requested-hash",
                &mut occupied,
                force,
            )
            .unwrap();
            assert_eq!(claim.segment, "120001_0");
            occupied.clear();
            let _ = fs::remove_dir_all(root.join("120001_0"));
        }
        assert!(
            root.join("120000_0")
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn probe_limit_and_owner_day_boundary_leave_occupants_unchanged() {
        let journal = tempfile::tempdir().unwrap();
        let root = parent(journal.path());
        fs::create_dir_all(&root).unwrap();
        for second in 0..DOCUMENT_SEGMENT_PROBE_LIMIT {
            let segment = root.join(segment_name(second));
            fs::create_dir(&segment).unwrap();
            fs::write(segment.join("keep"), b"keep").unwrap();
        }
        let collision = match claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(12, 0, 0),
            "requested-hash",
            &mut std::collections::HashMap::new(),
            false,
        ) {
            Err(error) => error,
            Ok(claim) => panic!("expected collision, claimed {}", claim.segment),
        };
        match collision {
            DocumentSegmentError::Collision { attempts, day, .. } => {
                assert_eq!(attempts, DOCUMENT_SEGMENT_PROBE_LIMIT);
                assert_eq!(day, "20260616");
            }
            other => panic!("expected collision, got {other}"),
        }
        assert!(!root.join("120100_0").exists());
        assert_eq!(
            fs::read(root.join("120000_0").join("keep")).unwrap(),
            b"keep"
        );
        assert_eq!(
            fs::read(root.join("120059_0").join("keep")).unwrap(),
            b"keep"
        );

        let overflow_root = journal
            .path()
            .join("chronicle")
            .join("20260616")
            .join(STREAM);
        let occupied = overflow_root.join("235959_0");
        fs::create_dir_all(&occupied).unwrap();
        fs::write(occupied.join("keep"), b"edge").unwrap();
        let overflow = match claim_segment(
            journal.path(),
            &TimeZone::UTC,
            utc(23, 59, 59),
            "requested-hash",
            &mut std::collections::HashMap::new(),
            true,
        ) {
            Err(error) => error,
            Ok(claim) => panic!("expected day overflow, claimed {}", claim.segment),
        };
        assert!(matches!(overflow, DocumentSegmentError::DayOverflow { .. }));
        assert!(!journal.path().join("chronicle/20260617").exists());
        assert_eq!(fs::read(occupied.join("keep")).unwrap(), b"edge");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn concurrent_claims_receive_distinct_fresh_segments() {
        let journal = tempfile::tempdir().unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let mut handles = Vec::new();
        for hash in ["hash-a", "hash-b"] {
            let journal_path = journal.path().to_path_buf();
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier.wait();
                let mut occupied = std::collections::HashMap::new();
                claim_segment(
                    &journal_path,
                    &TimeZone::UTC,
                    utc(12, 0, 0),
                    hash,
                    &mut occupied,
                    false,
                )
                .expect("fresh claim")
            }));
        }
        let claims: Vec<_> = handles
            .into_iter()
            .map(|handle| handle.join().expect("claim thread"))
            .collect();
        assert_ne!(claims[0].segment, claims[1].segment);
        for claim in &claims {
            assert!(parent(journal.path()).join(&claim.segment).is_dir());
        }
    }
}
