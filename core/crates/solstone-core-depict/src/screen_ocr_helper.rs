// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure-Rust subprocess client for the pinned `solstone-screen-ocr-helper` binary.
//!
//! Lives outside `solstone-core-describe` so static `musl-static` binaries such as
//! `solstone-core` can run local OCR over stdin/stdout pipes without pulling in
//! FFmpeg, ONNX Runtime, or `libloading`.

use std::any::Any;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const MAX_HEADER_BYTES: usize = 4 * 1024;
pub const MAX_PNG_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 40_000_000;
pub const MAX_REGIONS: usize = 3_000;
pub const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_READY_BYTES: usize = 16 * 1024;
pub const MAX_ERROR_BYTES: usize = 512;
pub const MAX_TEXT_BYTES: usize = 4 * 1024;
pub const MAX_GEOMETRY_POINTS: usize = 16;
const MAX_STDERR_BYTES: usize = 8 * 1024;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
const INFERENCE_TIMEOUT: Duration = Duration::from_secs(120);
pub const PROTOCOL_VERSION: u16 = 1;
pub const PINNED_HELPER_RECIPE: &[u8] = include_bytes!("../../../screen-ocr-helper/recipe.toml");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RawOccurrence {
    pub line_order: u32,
    pub text: String,
    pub confidence: Option<f32>,
    pub geometry: Vec<[f32; 2]>,
    pub recurrence: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrFailure {
    Unavailable,
    Timeout,
    Protocol,
    Runtime,
}

impl OcrFailure {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unavailable => "helper_unavailable",
            Self::Timeout => "helper_timeout",
            Self::Protocol => "helper_protocol",
            Self::Runtime => "helper_runtime",
        }
    }
}

pub trait OcrWorker {
    fn recognize(&mut self, png: &[u8]) -> Result<Vec<RawOccurrence>, OcrFailure>;
}

/// Open the installed local reader scoped to `journal_root` for still-image callers
/// outside a screen segment (uses the journal's verified regional OCR pack when present
/// and falls back cleanly to bundled `PP-OCRv6_tiny`).
pub fn installed_ocr_worker_for_journal(
    journal_root: &Path,
) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure> {
    let resolver = JournalOcrResolver::for_journal(journal_root);
    ResolvedWorkerFactory::new(&resolver).create()
}

/// Native text in the order reported by the local OCR reader.
pub fn read_still_ocr_text(worker: &mut dyn OcrWorker, png: &[u8]) -> Result<String, OcrFailure> {
    let mut words = worker.recognize(png)?;
    words.sort_by_key(|r| r.line_order);
    Ok(words
        .into_iter()
        .map(|line| line.text)
        .collect::<Vec<_>>()
        .join("\n"))
}

pub trait OcrWorkerFactory {
    fn recipe_id(&mut self) -> String;
    fn create(&mut self) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure>;

    /// Sidecar detail for a helper that cannot be loaded. Desktop leaves this unset.
    fn unavailable_detail(&mut self) -> Option<&'static str> {
        None
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HelperReadyIdentity {
    pub protocol_version: u16,
    pub recipe_sha256: String,
    pub helper_sha256: String,
    pub detector_sha256: String,
    pub recognizer_sha256: String,
    pub dictionary_sha256: String,
    pub runtime_sha256: String,
    pub os: String,
    pub arch: String,
    pub settings: Value,
    pub limits: Value,
}

impl HelperReadyIdentity {
    pub fn cache_id(&self) -> String {
        serde_json::to_vec(self)
            .map(|bytes| hex(&Sha256::digest(bytes)))
            .unwrap_or_default()
    }
}

#[derive(Clone)]
pub struct RegionalPackOverride {
    pub pack_id: String,
    pub pack_dir: PathBuf,
    bundled_recognizer_sha256: String,
    bundled_dictionary_sha256: String,
    lease: Option<Arc<dyn Any + Send + Sync>>,
}

impl fmt::Debug for RegionalPackOverride {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RegionalPackOverride")
            .field("pack_id", &self.pack_id)
            .field("pack_dir", &self.pack_dir)
            .field("has_lease", &self.lease.is_some())
            .finish()
    }
}

impl RegionalPackOverride {
    pub fn lease(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.lease.as_ref().map(Arc::clone)
    }
}

#[derive(Clone, Debug)]
pub struct ResolvedHelper {
    pub executable: PathBuf,
    pub asset_dir: PathBuf,
    pub runtime_root: PathBuf,
    pub runtime_library: PathBuf,
    pub expected_ready: HelperReadyIdentity,
    pub regional_pack: Option<RegionalPackOverride>,
}

impl ResolvedHelper {
    /// Attach an integrity-verified regional recognizer pack and bind its
    /// expected recognizer/dictionary digests directly onto `expected_ready`
    /// so `ResolvedWorkerFactory::recipe_id()`, `spawn_child()`, and
    /// `ProcessWorker::launch()` all observe one identity.
    pub fn with_regional_pack(
        mut self,
        pack_id: String,
        pack_dir: PathBuf,
        recognizer_sha256: String,
        dictionary_sha256: String,
        lease: Arc<dyn Any + Send + Sync>,
    ) -> Self {
        let bundled_recognizer_sha256 = self.expected_ready.recognizer_sha256.clone();
        let bundled_dictionary_sha256 = self.expected_ready.dictionary_sha256.clone();
        self.expected_ready.recognizer_sha256 = recognizer_sha256;
        self.expected_ready.dictionary_sha256 = dictionary_sha256;
        self.regional_pack = Some(RegionalPackOverride {
            pack_id,
            pack_dir,
            bundled_recognizer_sha256,
            bundled_dictionary_sha256,
            lease: Some(lease),
        });
        self
    }

    /// Strip any regional pack override and restore the bundled recognizer/dictionary
    /// expectations on this exact resolved helper (preserving explicit executable/resolver paths).
    #[must_use]
    pub fn without_regional_pack(mut self) -> Self {
        if let Some(regional) = self.regional_pack.take() {
            self.expected_ready.recognizer_sha256 = regional.bundled_recognizer_sha256;
            self.expected_ready.dictionary_sha256 = regional.bundled_dictionary_sha256;
        }
        self
    }
}

/// The distribution crate supplies this boundary when it can resolve an
/// installed member. Until then, callers record an unavailable OCR gap.
pub trait HelperResolver {
    fn resolve(&self) -> Option<ResolvedHelper>;
}

pub struct InstalledHelperResolver;

/// Journal-scoped OCR helper resolver that attaches the journal's verified,
/// lease-pinned regional OCR pack when installed and falls back cleanly to
/// bundled `PP-OCRv6_tiny` on default locales, opt-out, or missing/corrupt packs.
#[derive(Clone, Debug)]
pub struct JournalOcrResolver {
    journal_root: PathBuf,
}

impl JournalOcrResolver {
    pub fn for_journal(journal_root: impl Into<PathBuf>) -> Self {
        Self {
            journal_root: journal_root.into(),
        }
    }

    fn apply_regional_pack(&self, helper: ResolvedHelper) -> ResolvedHelper {
        let Some(pack) = solstone_core_system::ocr_packs::resolve_regional_ocr_pack_for_journal(
            &self.journal_root,
        ) else {
            return helper;
        };
        helper.with_regional_pack(
            pack.pack_id,
            pack.generation_dir,
            pack.recognizer_sha256,
            pack.dictionary_sha256,
            pack.lease,
        )
    }
}

impl HelperResolver for JournalOcrResolver {
    fn resolve(&self) -> Option<ResolvedHelper> {
        let bundled = InstalledHelperResolver.resolve()?;
        Some(self.apply_regional_pack(bundled))
    }
}

#[derive(Deserialize)]
struct ReadyRecipe {
    schema_version: u32,
    protocol_version: u16,
    settings: Value,
    limits: Value,
}

impl HelperResolver for InstalledHelperResolver {
    fn resolve(&self) -> Option<ResolvedHelper> {
        let bundle = solstone_core_installed_payload::resolve_current_screen_ocr_bundle().ok()?;
        resolve_helper_bundle(bundle)
    }
}

fn resolve_helper_bundle(
    bundle: solstone_core_installed_payload::CurrentScreenOcrBundle,
) -> Option<ResolvedHelper> {
    let recipe_bytes = fs::read(bundle.recipe.path()).ok()?;
    if hex(&Sha256::digest(&recipe_bytes)) != bundle.recipe.sha256() {
        return None;
    }
    let text = std::str::from_utf8(&recipe_bytes).ok()?;
    let recipe: ReadyRecipe = toml_edit::de::from_str(text).ok()?;
    if recipe.schema_version != 1 || recipe.protocol_version != PROTOCOL_VERSION {
        return None;
    }
    let asset_dir = bundle.detector.path().parent()?.to_path_buf();
    let runtime_root = bundle.runtime_library.path().parent()?.to_path_buf();
    Some(ResolvedHelper {
        executable: bundle.helper.path().to_path_buf(),
        asset_dir,
        runtime_root,
        runtime_library: bundle.runtime_library.path().to_path_buf(),
        expected_ready: HelperReadyIdentity {
            protocol_version: recipe.protocol_version,
            recipe_sha256: bundle.recipe.sha256().to_owned(),
            helper_sha256: bundle.helper.sha256().to_owned(),
            detector_sha256: bundle.detector.sha256().to_owned(),
            recognizer_sha256: bundle.recognizer.sha256().to_owned(),
            dictionary_sha256: bundle.dictionary.sha256().to_owned(),
            runtime_sha256: bundle.runtime_library.sha256().to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            settings: recipe.settings,
            limits: recipe.limits,
        },
        regional_pack: None,
    })
}

pub struct ResolvedWorkerFactory<'a> {
    resolver: &'a dyn HelperResolver,
    resolved: Option<Option<ResolvedHelper>>,
}

impl<'a> ResolvedWorkerFactory<'a> {
    pub fn new(resolver: &'a dyn HelperResolver) -> Self {
        Self {
            resolver,
            resolved: None,
        }
    }

    pub fn from_resolved(resolver: &'a dyn HelperResolver, helper: ResolvedHelper) -> Self {
        Self {
            resolver,
            resolved: Some(Some(helper)),
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn from_executable(
        resolver: &'a dyn HelperResolver,
        executable: &Path,
    ) -> Result<Self, String> {
        let bundle = solstone_core_installed_payload::resolve_screen_ocr_bundle_from_executable(
            executable,
            solstone_core_installed_payload::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .map_err(|error| error.to_string())?;
        let helper = resolve_helper_bundle(bundle).ok_or("invalid screen OCR bundle")?;
        Ok(Self {
            resolver,
            resolved: Some(Some(helper)),
        })
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn from_executable_for_journal(
        resolver: &'a JournalOcrResolver,
        executable: &Path,
    ) -> Result<Self, String> {
        let bundle = solstone_core_installed_payload::resolve_screen_ocr_bundle_from_executable(
            executable,
            solstone_core_installed_payload::compiled_target(),
            cfg!(target_env = "gnu"),
        )
        .map_err(|error| error.to_string())?;
        let bundled = resolve_helper_bundle(bundle).ok_or("invalid screen OCR bundle")?;
        let helper = resolver.apply_regional_pack(bundled);
        Ok(Self {
            resolver,
            resolved: Some(Some(helper)),
        })
    }

    fn helper(&mut self) -> Option<ResolvedHelper> {
        self.resolved
            .get_or_insert_with(|| self.resolver.resolve())
            .clone()
    }
}

impl OcrWorkerFactory for ResolvedWorkerFactory<'_> {
    fn recipe_id(&mut self) -> String {
        self.helper()
            .map(|helper| helper.expected_ready.cache_id())
            .unwrap_or_else(|| hex(&Sha256::digest(PINNED_HELPER_RECIPE)))
    }

    fn create(&mut self) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure> {
        let Some(helper) = self.helper() else {
            return Ok(None);
        };
        let bundled_fallback = helper
            .regional_pack
            .is_some()
            .then(|| helper.clone().without_regional_pack());
        match ProcessWorker::launch(helper) {
            Ok(worker) => Ok(Some(Box::new(worker) as Box<dyn OcrWorker>)),
            Err(err) => {
                if let Some(bundled) = bundled_fallback {
                    // If a regional pack fails helper startup verification (e.g. post-acquire
                    // file corruption), fall back cleanly to the bundled helper on this exact
                    // resolved executable rather than re-resolving via current_exe().
                    log::warn!(
                        "regional OCR helper launch failed ({}); falling back to bundled OCR",
                        err.code()
                    );
                    self.resolved = Some(Some(bundled.clone()));
                    return ProcessWorker::launch(bundled)
                        .map(|worker| Some(Box::new(worker) as Box<dyn OcrWorker>));
                }
                Err(err)
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkerHeader {
    Ready {
        version: u16,
    },
    Request {
        version: u16,
        request_id: String,
        png_sha256: String,
    },
    Response {
        version: u16,
        request_id: String,
        png_sha256: String,
    },
    Error {
        version: u16,
        request_id: String,
        png_sha256: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerResponse {
    regions: Vec<WorkerRegion>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerRegion {
    text: String,
    confidence: Option<f32>,
    points: Vec<WorkerPoint>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkerPoint {
    x: f32,
    y: f32,
}

type WorkerFrame = Result<(WorkerHeader, Vec<u8>), OcrFailure>;

pub struct ProcessWorker {
    child: Option<Child>,
    requests: Option<SyncSender<(WorkerHeader, Vec<u8>)>>,
    messages: Option<Receiver<WorkerFrame>>,
    stderr_overflow: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
    pack_lease: Option<Arc<dyn Any + Send + Sync>>,
    request_number: u64,
    failed: bool,
    inference_timeout: Duration,
}

pub(crate) fn helper_command_args(helper: &ResolvedHelper) -> Result<Vec<OsString>, OcrFailure> {
    if !helper.executable.is_absolute()
        || !helper.asset_dir.is_absolute()
        || !helper.runtime_root.is_absolute()
        || !helper.runtime_library.is_absolute()
        || !valid_ready_identity(&helper.expected_ready)
    {
        return Err(OcrFailure::Unavailable);
    }
    let mut args = vec![
        OsString::from("--asset-dir"),
        helper.asset_dir.as_os_str().to_os_string(),
        OsString::from("--runtime-root"),
        helper.runtime_root.as_os_str().to_os_string(),
        OsString::from("--runtime-library"),
        helper.runtime_library.as_os_str().to_os_string(),
    ];
    if let Some(pack) = &helper.regional_pack {
        if pack.pack_id.is_empty() || !pack.pack_dir.is_absolute() {
            return Err(OcrFailure::Unavailable);
        }
        args.push(OsString::from("--pack-id"));
        args.push(OsString::from(&pack.pack_id));
        args.push(OsString::from("--pack-dir"));
        args.push(pack.pack_dir.as_os_str().to_os_string());
    }
    Ok(args)
}

impl ProcessWorker {
    pub fn launch(helper: ResolvedHelper) -> Result<Self, OcrFailure> {
        Self::launch_with_timeouts(helper, STARTUP_TIMEOUT, INFERENCE_TIMEOUT)
    }

    pub fn launch_with_timeouts(
        helper: ResolvedHelper,
        startup_timeout: Duration,
        inference_timeout: Duration,
    ) -> Result<Self, OcrFailure> {
        let pack_lease = helper
            .regional_pack
            .as_ref()
            .and_then(RegionalPackOverride::lease);
        let child = Self::spawn_child(&helper)?;
        Self::from_child_with_lease(
            child,
            helper.expected_ready,
            pack_lease,
            startup_timeout,
            inference_timeout,
        )
    }

    pub fn spawn_child(helper: &ResolvedHelper) -> Result<Child, OcrFailure> {
        let args = helper_command_args(helper)?;
        Command::new(&helper.executable)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_clear()
            .spawn()
            .map_err(|_| OcrFailure::Unavailable)
    }

    pub fn from_child(
        child: Child,
        expected_ready: HelperReadyIdentity,
        startup_timeout: Duration,
        inference_timeout: Duration,
    ) -> Result<Self, OcrFailure> {
        Self::from_child_with_lease(
            child,
            expected_ready,
            None,
            startup_timeout,
            inference_timeout,
        )
    }

    pub fn from_child_with_lease(
        mut child: Child,
        expected_ready: HelperReadyIdentity,
        pack_lease: Option<Arc<dyn Any + Send + Sync>>,
        startup_timeout: Duration,
        inference_timeout: Duration,
    ) -> Result<Self, OcrFailure> {
        let stdin = match child.stdin.take() {
            Some(stdin) => stdin,
            None => {
                terminate_child(&mut child);
                drop(pack_lease);
                return Err(OcrFailure::Unavailable);
            }
        };
        let stdout = match child.stdout.take() {
            Some(stdout) => stdout,
            None => {
                terminate_child(&mut child);
                drop(pack_lease);
                return Err(OcrFailure::Unavailable);
            }
        };
        let stderr = match child.stderr.take() {
            Some(stderr) => stderr,
            None => {
                terminate_child(&mut child);
                drop(pack_lease);
                return Err(OcrFailure::Unavailable);
            }
        };

        let (request_tx, request_rx) = mpsc::sync_channel::<(WorkerHeader, Vec<u8>)>(1);
        let (message_tx, message_rx) = mpsc::sync_channel::<WorkerFrame>(1);
        let stderr_overflow = Arc::new(AtomicBool::new(false));
        let stdout_thread = thread::spawn(move || {
            let mut stdout = stdout;
            loop {
                let message = match read_worker_message(&mut stdout) {
                    Ok(Some(message)) => Ok(message),
                    Ok(None) => Err(OcrFailure::Protocol),
                    Err(error) => Err(error),
                };
                let finished = message.is_err();
                if message_tx.send(message).is_err() || finished {
                    break;
                }
            }
        });
        let writer_thread = thread::spawn(move || {
            let mut stdin = stdin;
            while let Ok((header, body)) = request_rx.recv() {
                if write_worker_message(&mut stdin, &header, &body).is_err() {
                    break;
                }
            }
        });
        let overflow = Arc::clone(&stderr_overflow);
        let stderr_thread = thread::spawn(move || drain_stderr(stderr, overflow));
        let mut worker = Self {
            child: Some(child),
            requests: Some(request_tx),
            messages: Some(message_rx),
            stderr_overflow,
            threads: vec![stdout_thread, writer_thread, stderr_thread],
            pack_lease,
            request_number: 0,
            failed: false,
            inference_timeout,
        };
        let ready = worker.receive(startup_timeout)?;
        if !matches!(
            ready.0,
            WorkerHeader::Ready {
                version: PROTOCOL_VERSION
            }
        ) || ready.1.len() > MAX_READY_BYTES
        {
            return worker.fail(OcrFailure::Protocol);
        }
        let Ok(identity) = serde_json::from_slice::<HelperReadyIdentity>(&ready.1) else {
            return worker.fail(OcrFailure::Protocol);
        };
        if !valid_ready_identity(&identity) || identity != expected_ready {
            return worker.fail(OcrFailure::Protocol);
        }
        Ok(worker)
    }

    fn receive(&self, timeout: Duration) -> Result<(WorkerHeader, Vec<u8>), OcrFailure> {
        if self.stderr_overflow.load(Ordering::Relaxed) {
            return Err(OcrFailure::Protocol);
        }
        let receiver = self.messages.as_ref().ok_or(OcrFailure::Protocol)?;
        let message = receiver
            .recv_timeout(timeout)
            .map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => OcrFailure::Timeout,
                mpsc::RecvTimeoutError::Disconnected => OcrFailure::Protocol,
            })??;
        if self.stderr_overflow.load(Ordering::Relaxed) {
            return Err(OcrFailure::Protocol);
        }
        Ok(message)
    }

    fn fail<T>(&mut self, error: OcrFailure) -> Result<T, OcrFailure> {
        self.failed = true;
        self.terminate();
        Err(error)
    }

    fn terminate(&mut self) {
        self.requests.take();
        self.messages.take();
        if let Some(mut child) = self.child.take() {
            terminate_child(&mut child);
        }
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
        drop(self.pack_lease.take());
    }

    pub fn is_terminated_after_failure(&self) -> bool {
        self.failed && self.child.is_none() && self.threads.is_empty()
    }
}

impl OcrWorker for ProcessWorker {
    fn recognize(&mut self, png: &[u8]) -> Result<Vec<RawOccurrence>, OcrFailure> {
        if self.failed {
            return Err(OcrFailure::Protocol);
        }
        let result = self.recognize_inner(png);
        if let Err(error) = result {
            return self.fail(error);
        }
        result
    }
}

impl ProcessWorker {
    fn recognize_inner(&mut self, png: &[u8]) -> Result<Vec<RawOccurrence>, OcrFailure> {
        let (width, height) = validate_png(png).map_err(|_| OcrFailure::Protocol)?;
        let request_id = format!("frame_{}", self.request_number);
        self.request_number = self.request_number.saturating_add(1);
        let png_sha256 = png_sha256(png);
        let header = WorkerHeader::Request {
            version: PROTOCOL_VERSION,
            request_id: request_id.clone(),
            png_sha256: png_sha256.clone(),
        };
        self.requests
            .as_ref()
            .ok_or(OcrFailure::Protocol)?
            .send((header, png.to_vec()))
            .map_err(|_| OcrFailure::Protocol)?;
        let (header, body) = self.receive(self.inference_timeout)?;
        match &header {
            WorkerHeader::Response { .. }
                if response_binding_matches(&header, &request_id, &png_sha256) =>
            {
                decode_worker_response(&body, width, height)
            }
            WorkerHeader::Error { .. }
                if response_binding_matches(&header, &request_id, &png_sha256) =>
            {
                Err(OcrFailure::Runtime)
            }
            _ => Err(OcrFailure::Protocol),
        }
    }
}

pub fn response_binding_matches(header: &WorkerHeader, request_id: &str, png_sha256: &str) -> bool {
    match header {
        WorkerHeader::Response {
            version,
            request_id: response_id,
            png_sha256: response_hash,
        }
        | WorkerHeader::Error {
            version,
            request_id: response_id,
            png_sha256: response_hash,
        } => {
            *version == PROTOCOL_VERSION && response_id == request_id && response_hash == png_sha256
        }
        _ => false,
    }
}

impl Drop for ProcessWorker {
    fn drop(&mut self) {
        self.terminate();
    }
}

pub fn terminate_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn drain_stderr(mut stderr: impl Read, overflow: Arc<AtomicBool>) {
    let mut observed = 0_usize;
    let mut buffer = [0_u8; 1024];
    loop {
        match stderr.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                observed = observed.saturating_add(count);
                if observed > MAX_STDERR_BYTES {
                    overflow.store(true, Ordering::Relaxed);
                }
            }
        }
    }
}

fn valid_ready_identity(identity: &HelperReadyIdentity) -> bool {
    identity.protocol_version == PROTOCOL_VERSION
        && [
            identity.recipe_sha256.as_str(),
            identity.helper_sha256.as_str(),
            identity.detector_sha256.as_str(),
            identity.recognizer_sha256.as_str(),
            identity.dictionary_sha256.as_str(),
            identity.runtime_sha256.as_str(),
        ]
        .into_iter()
        .all(valid_digest)
        && !identity.os.is_empty()
        && !identity.arch.is_empty()
        && identity.settings.is_object()
        && identity.limits.is_object()
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub fn read_worker_message(
    reader: &mut impl Read,
) -> Result<Option<(WorkerHeader, Vec<u8>)>, OcrFailure> {
    let mut header_len = [0_u8; 4];
    match reader.read(&mut header_len[..1]) {
        Ok(0) => return Ok(None),
        Ok(_) => {}
        Err(_) => return Err(OcrFailure::Protocol),
    }
    reader
        .read_exact(&mut header_len[1..])
        .map_err(|_| OcrFailure::Protocol)?;
    let header_len = u32::from_be_bytes(header_len) as usize;
    if header_len == 0 || header_len > MAX_HEADER_BYTES {
        return Err(OcrFailure::Protocol);
    }
    let mut header_bytes = vec![0_u8; header_len];
    reader
        .read_exact(&mut header_bytes)
        .map_err(|_| OcrFailure::Protocol)?;
    let header =
        serde_json::from_slice::<WorkerHeader>(&header_bytes).map_err(|_| OcrFailure::Protocol)?;
    let mut body_len = [0_u8; 4];
    reader
        .read_exact(&mut body_len)
        .map_err(|_| OcrFailure::Protocol)?;
    let body_len = u32::from_be_bytes(body_len) as usize;
    let limit = match &header {
        WorkerHeader::Ready { .. } => MAX_READY_BYTES,
        WorkerHeader::Response { .. } => MAX_RESPONSE_BYTES,
        WorkerHeader::Error { .. } => MAX_ERROR_BYTES,
        WorkerHeader::Request { .. } => return Err(OcrFailure::Protocol),
    };
    if body_len > limit {
        return Err(OcrFailure::Protocol);
    }
    let mut body = vec![0_u8; body_len];
    reader
        .read_exact(&mut body)
        .map_err(|_| OcrFailure::Protocol)?;
    Ok(Some((header, body)))
}

pub fn write_worker_message(
    writer: &mut impl Write,
    header: &WorkerHeader,
    body: &[u8],
) -> io::Result<()> {
    let header_bytes = serde_json::to_vec(header).map_err(io::Error::other)?;
    if header_bytes.is_empty()
        || header_bytes.len() > MAX_HEADER_BYTES
        || body.len() > MAX_PNG_BYTES
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "frame limit"));
    }
    writer.write_all(&(header_bytes.len() as u32).to_be_bytes())?;
    writer.write_all(&header_bytes)?;
    writer.write_all(&(body.len() as u32).to_be_bytes())?;
    writer.write_all(body)?;
    writer.flush()
}

pub fn decode_worker_response(
    bytes: &[u8],
    width: u32,
    height: u32,
) -> Result<Vec<RawOccurrence>, OcrFailure> {
    let response =
        serde_json::from_slice::<WorkerResponse>(bytes).map_err(|_| OcrFailure::Protocol)?;
    if response.regions.len() > MAX_REGIONS || width == 0 || height == 0 {
        return Err(OcrFailure::Protocol);
    }
    response
        .regions
        .into_iter()
        .enumerate()
        .map(|(line_order, region)| {
            if region.text.len() > MAX_TEXT_BYTES
                || region.points.is_empty()
                || region.points.len() > MAX_GEOMETRY_POINTS
                || region
                    .confidence
                    .is_some_and(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
                || region.points.iter().any(|point| {
                    !point.x.is_finite()
                        || !point.y.is_finite()
                        || point.x < 0.0
                        || point.y < 0.0
                        || point.x > width as f32
                        || point.y > height as f32
                })
            {
                return Err(OcrFailure::Protocol);
            }
            Ok(RawOccurrence {
                line_order: u32::try_from(line_order).map_err(|_| OcrFailure::Protocol)?,
                text: region.text,
                confidence: region.confidence,
                geometry: region
                    .points
                    .into_iter()
                    .map(|point| [point.x, point.y])
                    .collect(),
                recurrence: 0,
            })
        })
        .collect()
}

pub fn validate_png(png: &[u8]) -> Result<(u32, u32), &'static str> {
    if png.len() > MAX_PNG_BYTES {
        return Err("png_size_limit");
    }
    let reader = image::ImageReader::new(Cursor::new(png))
        .with_guessed_format()
        .map_err(|_| "invalid_png")?;
    if reader.format() != Some(image::ImageFormat::Png) {
        return Err("invalid_png");
    }
    let (width, height) = reader.into_dimensions().map_err(|_| "invalid_png")?;
    if width == 0
        || height == 0
        || u64::from(width).saturating_mul(u64::from(height)) > MAX_IMAGE_PIXELS
    {
        return Err("pixel_limit");
    }
    Ok((width, height))
}

pub fn png_sha256(png: &[u8]) -> String {
    hex(&Sha256::digest(png))
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[usize::from(byte >> 4)] as char);
        output.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample_identity(rec: char, dict: char) -> HelperReadyIdentity {
        HelperReadyIdentity {
            protocol_version: PROTOCOL_VERSION,
            recipe_sha256: "1".repeat(64),
            helper_sha256: "2".repeat(64),
            detector_sha256: "3".repeat(64),
            recognizer_sha256: rec.to_string().repeat(64),
            dictionary_sha256: dict.to_string().repeat(64),
            runtime_sha256: "6".repeat(64),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            settings: serde_json::json!({ "cpu_only": true }),
            limits: serde_json::json!({ "max_png_bytes": MAX_PNG_BYTES }),
        }
    }

    fn abs(name: &str) -> PathBuf {
        #[cfg(windows)]
        {
            PathBuf::from(format!("C:\\{name}"))
        }
        #[cfg(not(windows))]
        {
            PathBuf::from(format!("/{name}"))
        }
    }

    fn sample_helper() -> ResolvedHelper {
        ResolvedHelper {
            executable: abs("bin/solstone-screen-ocr-helper"),
            asset_dir: abs("lib/assets"),
            runtime_root: abs("lib/runtime"),
            runtime_library: abs("lib/runtime/libort.so"),
            expected_ready: sample_identity('4', '5'),
            regional_pack: None,
        }
    }

    pub(super) struct StaticResolver(pub(super) Option<ResolvedHelper>);

    impl HelperResolver for StaticResolver {
        fn resolve(&self) -> Option<ResolvedHelper> {
            self.0.clone()
        }
    }

    #[test]
    fn with_regional_pack_updates_factory_recipe_id_and_cli_args() {
        let bundled = sample_helper();
        let regional = sample_helper().with_regional_pack(
            "te".into(),
            abs("cache/g-abcd"),
            "a".repeat(64),
            "b".repeat(64),
            Arc::new(()),
        );

        let bundled_resolver = StaticResolver(Some(bundled.clone()));
        let regional_resolver = StaticResolver(Some(regional.clone()));
        let mut bundled_factory = ResolvedWorkerFactory::new(&bundled_resolver);
        let mut regional_factory = ResolvedWorkerFactory::new(&regional_resolver);

        assert_ne!(bundled_factory.recipe_id(), regional_factory.recipe_id());
        assert_eq!(regional.expected_ready.recognizer_sha256, "a".repeat(64));
        assert_eq!(regional.expected_ready.dictionary_sha256, "b".repeat(64));
        assert_eq!(
            regional.expected_ready.recipe_sha256,
            bundled.expected_ready.recipe_sha256
        );

        let bundled_args = helper_command_args(&bundled).unwrap();
        assert_eq!(bundled_args.len(), 6);
        assert_eq!(bundled_args[0], "--asset-dir");
        assert_eq!(bundled_args[2], "--runtime-root");
        assert_eq!(bundled_args[4], "--runtime-library");

        let regional_args = helper_command_args(&regional).unwrap();
        assert_eq!(regional_args.len(), 10);
        assert_eq!(regional_args[6], "--pack-id");
        assert_eq!(regional_args[7], "te");
        assert_eq!(regional_args[8], "--pack-dir");

        // Stripping the regional override restores bundled hashes and recipe_id while
        // preserving the exact resolved executable and asset paths (zero current_exe fallback).
        let stripped = regional.clone().without_regional_pack();
        assert!(stripped.regional_pack.is_none());
        assert_eq!(stripped.executable, bundled.executable);
        assert_eq!(stripped.asset_dir, bundled.asset_dir);
        assert_eq!(stripped.runtime_root, bundled.runtime_root);
        assert_eq!(stripped.runtime_library, bundled.runtime_library);
        assert_eq!(stripped.expected_ready, bundled.expected_ready);
        let stripped_resolver = StaticResolver(Some(stripped));
        let mut stripped_factory = ResolvedWorkerFactory::new(&stripped_resolver);
        assert_eq!(stripped_factory.recipe_id(), bundled_factory.recipe_id());
        assert_eq!(regional_args[9], abs("cache/g-abcd").as_os_str());

        let mut empty_id = regional.clone();
        empty_id.regional_pack.as_mut().unwrap().pack_id.clear();
        assert_eq!(helper_command_args(&empty_id), Err(OcrFailure::Unavailable));

        let mut relative_dir = regional;
        relative_dir.regional_pack.as_mut().unwrap().pack_dir = PathBuf::from("relative/pack");
        assert_eq!(
            helper_command_args(&relative_dir),
            Err(OcrFailure::Unavailable)
        );
    }

    #[test]
    fn ready_recipe_toml_edit_parses_checked_in_script_classifier_settings() {
        let recipe_text = include_str!("../../../screen-ocr-helper/recipe.toml");
        let recipe: ReadyRecipe =
            toml_edit::de::from_str(recipe_text).expect("toml_edit must parse checked-in recipe");
        assert_eq!(recipe.schema_version, 1);
        assert_eq!(recipe.protocol_version, PROTOCOL_VERSION);
        let settings = recipe
            .settings
            .as_object()
            .expect("settings must serialize as JSON object");
        assert_eq!(
            settings.get("script_classifier_input_height"),
            Some(&serde_json::json!(32))
        );
        assert_eq!(
            settings.get("script_classifier_min_width"),
            Some(&serde_json::json!(16))
        );
        assert_eq!(
            settings.get("script_classifier_max_width"),
            Some(&serde_json::json!(1024))
        );
        let threshold = settings
            .get("script_classifier_route_threshold")
            .and_then(Value::as_f64)
            .expect("route threshold must be a finite JSON number");
        assert!(threshold.is_finite() && threshold > 0.0 && threshold <= 1.0);
        // Verify JSON wire parity against the f32 representation emitted by solstone-screen-ocr-helper.
        let wire_f32_json: Value =
            serde_json::from_slice(&serde_json::to_vec(&(threshold as f32)).unwrap()).unwrap();
        assert_eq!(
            Some(&wire_f32_json),
            settings.get("script_classifier_route_threshold"),
            "toml_edit ReadyRecipe threshold must match helper f32 wire JSON"
        );
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
mod full_suite {
    use super::tests::{StaticResolver, sample_identity};
    use super::*;

    #[test]
    fn process_worker_holds_pack_lease_until_strictly_after_child_reaped() {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::Mutex;

        struct DropOrderLease {
            pid_file: PathBuf,
            dropped: Arc<AtomicBool>,
            child_dead_on_drop: Arc<Mutex<Option<bool>>>,
        }

        impl Drop for DropOrderLease {
            fn drop(&mut self) {
                let pid = fs::read_to_string(&self.pid_file)
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let dead = pid.map(|pid| {
                    !Command::new("/bin/kill")
                        .args(["-0", &pid.to_string()])
                        .output()
                        .unwrap()
                        .status
                        .success()
                });
                *self.child_dead_on_drop.lock().unwrap() = dead;
                self.dropped.store(true, Ordering::SeqCst);
            }
        }

        let run_case = |mismatch: bool| {
            let dir = tempfile::tempdir().unwrap();
            let pid_file = dir.path().join("child.pid");
            let helper_path = dir.path().join("fixture-helper");
            let expected = sample_identity('a', 'b');
            let emitted = if mismatch {
                sample_identity('c', 'd')
            } else {
                expected.clone()
            };
            let mut ready_frame = Vec::new();
            let ready_body = serde_json::to_vec(&emitted).unwrap();
            write_worker_message(
                &mut ready_frame,
                &WorkerHeader::Ready {
                    version: PROTOCOL_VERSION,
                },
                &ready_body,
            )
            .unwrap();
            let escaped: String = ready_frame
                .iter()
                .map(|byte| format!("\\{byte:03o}"))
                .collect();
            fs::write(
                &helper_path,
                format!(
                    "#!/bin/sh\necho $$ > '{}'\nprintf '{escaped}'\nexec /bin/sleep 30\n",
                    pid_file.display()
                ),
            )
            .unwrap();
            fs::set_permissions(&helper_path, fs::Permissions::from_mode(0o700)).unwrap();

            let dropped = Arc::new(AtomicBool::new(false));
            let child_dead_on_drop = Arc::new(Mutex::new(None));
            let lease: Arc<dyn Any + Send + Sync> = Arc::new(DropOrderLease {
                pid_file: pid_file.clone(),
                dropped: Arc::clone(&dropped),
                child_dead_on_drop: Arc::clone(&child_dead_on_drop),
            });
            let helper = ResolvedHelper {
                executable: helper_path,
                asset_dir: dir.path().to_path_buf(),
                runtime_root: dir.path().to_path_buf(),
                runtime_library: dir.path().join("unused-ort"),
                expected_ready: sample_identity('4', '5'),
                regional_pack: None,
            }
            .with_regional_pack(
                "te".into(),
                dir.path().to_path_buf(),
                expected.recognizer_sha256.clone(),
                expected.dictionary_sha256.clone(),
                lease,
            );

            let resolver = StaticResolver(None);
            let mut factory = ResolvedWorkerFactory::from_resolved(&resolver, helper);
            let created = factory.create();
            drop(factory);

            if mismatch {
                assert!(matches!(created, Err(OcrFailure::Protocol)));
                assert!(dropped.load(Ordering::SeqCst));
                assert_eq!(*child_dead_on_drop.lock().unwrap(), Some(true));
            } else {
                let worker = created.unwrap().expect("worker created");
                // Factory dropped, but ProcessWorker still holds the lease alive.
                assert!(!dropped.load(Ordering::SeqCst));
                drop(worker);
                assert!(dropped.load(Ordering::SeqCst));
                assert_eq!(*child_dead_on_drop.lock().unwrap(), Some(true));
            }
        };

        run_case(false);
        run_case(true);
    }
}
