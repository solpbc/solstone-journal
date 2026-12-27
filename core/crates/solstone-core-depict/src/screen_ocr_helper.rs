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
pub const MAX_ROUTED_PACKS: usize = 16;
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

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HelperPackIdentity {
    pub pack_id: String,
    pub recognizer_sha256: String,
    pub dictionary_sha256: String,
    pub route_scripts: Vec<String>,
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
    pub script_classifier_sha256: String,
    pub runtime_sha256: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routed_packs: Vec<HelperPackIdentity>,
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

#[derive(Clone)]
pub struct RoutedPackAttachment {
    pub pack_id: String,
    pub pack_dir: PathBuf,
    lease: Option<Arc<dyn Any + Send + Sync>>,
}

impl fmt::Debug for RoutedPackAttachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RoutedPackAttachment")
            .field("pack_id", &self.pack_id)
            .field("pack_dir", &self.pack_dir)
            .field("has_lease", &self.lease.is_some())
            .finish()
    }
}

impl RoutedPackAttachment {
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
    pub routed_packs: Vec<RoutedPackAttachment>,
}

impl ResolvedHelper {
    /// Attach an integrity-verified whole-screen regional recognizer pack and bind its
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

    /// Attach an integrity-verified line-routed secondary recognizer pack alongside the
    /// bundled base recognizer, binding its digests and `route_scripts` canonically onto
    /// `expected_ready.routed_packs` sorted by `pack_id`.
    pub fn with_routed_pack(
        mut self,
        pack_id: String,
        pack_dir: PathBuf,
        recognizer_sha256: String,
        dictionary_sha256: String,
        mut route_scripts: Vec<String>,
        lease: Arc<dyn Any + Send + Sync>,
    ) -> Self {
        self.routed_packs.retain(|item| item.pack_id != pack_id);
        self.expected_ready
            .routed_packs
            .retain(|item| item.pack_id != pack_id);
        // Sort without deduplicating so duplicate script inputs fail closed in valid_ready_identity.
        route_scripts.sort();
        self.routed_packs.push(RoutedPackAttachment {
            pack_id: pack_id.clone(),
            pack_dir,
            lease: Some(lease),
        });
        self.expected_ready.routed_packs.push(HelperPackIdentity {
            pack_id,
            recognizer_sha256,
            dictionary_sha256,
            route_scripts,
        });
        self.routed_packs
            .sort_by(|left, right| left.pack_id.cmp(&right.pack_id));
        self.expected_ready
            .routed_packs
            .sort_by(|left, right| left.pack_id.cmp(&right.pack_id));
        self
    }

    /// Strip any whole-screen or line-routed pack overrides and restore the bundled
    /// recognizer/dictionary expectations on this exact resolved helper (preserving
    /// explicit executable/resolver paths).
    #[must_use]
    pub fn without_pack_overrides(mut self) -> Self {
        if let Some(regional) = self.regional_pack.take() {
            self.expected_ready.recognizer_sha256 = regional.bundled_recognizer_sha256;
            self.expected_ready.dictionary_sha256 = regional.bundled_dictionary_sha256;
        }
        self.routed_packs.clear();
        self.expected_ready.routed_packs.clear();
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

pub(crate) fn apply_resolved_pack(
    helper: ResolvedHelper,
    pack: solstone_core_system::ocr_packs::ResolvedRegionalOcrPack,
) -> ResolvedHelper {
    match pack.routing_mode {
        solstone_core_system::ocr_packs::RegionalOcrRoutingMode::WholeScreen => helper
            .with_regional_pack(
                pack.pack_id,
                pack.generation_dir,
                pack.recognizer_sha256,
                pack.dictionary_sha256,
                pack.lease,
            ),
        solstone_core_system::ocr_packs::RegionalOcrRoutingMode::LineScript => helper
            .with_routed_pack(
                pack.pack_id,
                pack.generation_dir,
                pack.recognizer_sha256,
                pack.dictionary_sha256,
                pack.route_scripts,
                pack.lease,
            ),
    }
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
        apply_resolved_pack(helper, pack)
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
            script_classifier_sha256: bundle.script_classifier.sha256().to_owned(),
            runtime_sha256: bundle.runtime_library.sha256().to_owned(),
            routed_packs: Vec::new(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            settings: recipe.settings,
            limits: recipe.limits,
        },
        regional_pack: None,
        routed_packs: Vec::new(),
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
        let bundled_fallback = (helper.regional_pack.is_some() || !helper.routed_packs.is_empty())
            .then(|| helper.clone().without_pack_overrides());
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
    pack_leases: Vec<Arc<dyn Any + Send + Sync>>,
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
        || (helper.regional_pack.is_some() && !helper.routed_packs.is_empty())
        || helper.routed_packs.len() != helper.expected_ready.routed_packs.len()
        || !helper
            .routed_packs
            .iter()
            .zip(&helper.expected_ready.routed_packs)
            .all(|(attachment, identity)| attachment.pack_id == identity.pack_id)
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
    for pack in &helper.routed_packs {
        if pack.pack_id.is_empty() || !pack.pack_dir.is_absolute() {
            return Err(OcrFailure::Unavailable);
        }
        args.push(OsString::from("--routed-pack-id"));
        args.push(OsString::from(&pack.pack_id));
        args.push(OsString::from("--routed-pack-dir"));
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
        let mut pack_leases = Vec::new();
        if let Some(lease) = helper
            .regional_pack
            .as_ref()
            .and_then(RegionalPackOverride::lease)
        {
            pack_leases.push(lease);
        }
        for pack in &helper.routed_packs {
            if let Some(lease) = pack.lease() {
                pack_leases.push(lease);
            }
        }
        let child = Self::spawn_child(&helper)?;
        Self::from_child_with_leases(
            child,
            helper.expected_ready,
            pack_leases,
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
        Self::from_child_with_leases(
            child,
            expected_ready,
            Vec::new(),
            startup_timeout,
            inference_timeout,
        )
    }

    pub fn from_child_with_leases(
        mut child: Child,
        expected_ready: HelperReadyIdentity,
        pack_leases: Vec<Arc<dyn Any + Send + Sync>>,
        startup_timeout: Duration,
        inference_timeout: Duration,
    ) -> Result<Self, OcrFailure> {
        let stdin = match child.stdin.take() {
            Some(stdin) => stdin,
            None => {
                terminate_child(&mut child);
                drop(pack_leases);
                return Err(OcrFailure::Unavailable);
            }
        };
        let stdout = match child.stdout.take() {
            Some(stdout) => stdout,
            None => {
                terminate_child(&mut child);
                drop(pack_leases);
                return Err(OcrFailure::Unavailable);
            }
        };
        let stderr = match child.stderr.take() {
            Some(stderr) => stderr,
            None => {
                terminate_child(&mut child);
                drop(pack_leases);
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
            pack_leases,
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
        self.pack_leases.clear();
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
    if identity.protocol_version != PROTOCOL_VERSION
        || ![
            identity.recipe_sha256.as_str(),
            identity.helper_sha256.as_str(),
            identity.detector_sha256.as_str(),
            identity.recognizer_sha256.as_str(),
            identity.dictionary_sha256.as_str(),
            identity.script_classifier_sha256.as_str(),
            identity.runtime_sha256.as_str(),
        ]
        .into_iter()
        .all(valid_digest)
        || identity.os.is_empty()
        || identity.arch.is_empty()
        || !identity.settings.is_object()
        || !identity.limits.is_object()
        || identity.routed_packs.len() > MAX_ROUTED_PACKS
    {
        return false;
    }
    let mut seen_scripts = std::collections::BTreeSet::new();
    let mut prev_pack_id: Option<&str> = None;
    for pack in &identity.routed_packs {
        if pack.pack_id.is_empty()
            || pack.route_scripts.is_empty()
            || !valid_digest(&pack.recognizer_sha256)
            || !valid_digest(&pack.dictionary_sha256)
            || !pack.route_scripts.windows(2).all(|pair| pair[0] < pair[1])
        {
            return false;
        }
        if let Some(prev) = prev_pack_id
            && pack.pack_id.as_str() <= prev
        {
            return false;
        }
        prev_pack_id = Some(pack.pack_id.as_str());
        for script in &pack.route_scripts {
            if script.is_empty() || !seen_scripts.insert(script.as_str()) {
                return false;
            }
        }
    }
    true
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
            script_classifier_sha256: "7".repeat(64),
            runtime_sha256: "6".repeat(64),
            routed_packs: Vec::new(),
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
            routed_packs: Vec::new(),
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

        // Stripping pack overrides restores bundled hashes and recipe_id while
        // preserving the exact resolved executable and asset paths (zero current_exe fallback).
        let stripped = regional.clone().without_pack_overrides();
        assert!(stripped.regional_pack.is_none());
        assert!(stripped.routed_packs.is_empty());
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

    #[test]
    fn with_routed_pack_binds_cache_id_emits_sorted_args_and_fails_closed_on_invalid_state() {
        let bundled = sample_helper();
        let ko_ja = sample_helper()
            .with_routed_pack(
                "korean".into(),
                abs("cache/g-ko"),
                "a".repeat(64),
                "b".repeat(64),
                vec!["ko_hangul".into()],
                Arc::new(()),
            )
            .with_routed_pack(
                "japanese".into(),
                abs("cache/g-ja"),
                "c".repeat(64),
                "d".repeat(64),
                vec!["ja_kana".into()],
                Arc::new(()),
            );
        let ja_ko = sample_helper()
            .with_routed_pack(
                "japanese".into(),
                abs("cache/g-ja"),
                "c".repeat(64),
                "d".repeat(64),
                vec!["ja_kana".into()],
                Arc::new(()),
            )
            .with_routed_pack(
                "korean".into(),
                abs("cache/g-ko"),
                "a".repeat(64),
                "b".repeat(64),
                vec!["ko_hangul".into()],
                Arc::new(()),
            );

        // Attachment order invariance on cache_id and CLI args.
        assert_eq!(
            ko_ja.expected_ready.cache_id(),
            ja_ko.expected_ready.cache_id()
        );
        assert_ne!(
            ko_ja.expected_ready.cache_id(),
            bundled.expected_ready.cache_id()
        );
        assert_eq!(
            helper_command_args(&ko_ja).unwrap(),
            helper_command_args(&ja_ko).unwrap()
        );
        let args = helper_command_args(&ko_ja).unwrap();
        assert_eq!(args.len(), 14);
        assert_eq!(args[6], "--routed-pack-id");
        assert_eq!(args[7], "japanese");
        assert_eq!(args[8], "--routed-pack-dir");
        assert_eq!(args[10], "--routed-pack-id");
        assert_eq!(args[11], "korean");
        assert_eq!(args[12], "--routed-pack-dir");

        // Changing script_classifier_sha256, threshold setting, or route_scripts invalidates cache_id.
        let mut diff_clf = ko_ja.clone();
        diff_clf.expected_ready.script_classifier_sha256 = "9".repeat(64);
        assert_ne!(
            diff_clf.expected_ready.cache_id(),
            ko_ja.expected_ready.cache_id()
        );

        let mut diff_thresh = ko_ja.clone();
        diff_thresh.expected_ready.settings =
            serde_json::json!({ "cpu_only": true, "script_classifier_route_threshold": 0.65 });
        assert_ne!(
            diff_thresh.expected_ready.cache_id(),
            ko_ja.expected_ready.cache_id()
        );

        let mut diff_pack_rec = ko_ja.clone();
        diff_pack_rec.expected_ready.routed_packs[0].recognizer_sha256 = "8".repeat(64);
        assert_ne!(
            diff_pack_rec.expected_ready.cache_id(),
            ko_ja.expected_ready.cache_id()
        );

        let mut diff_pack_dict = ko_ja.clone();
        diff_pack_dict.expected_ready.routed_packs[0].dictionary_sha256 = "7".repeat(64);
        assert_ne!(
            diff_pack_dict.expected_ready.cache_id(),
            ko_ja.expected_ready.cache_id()
        );

        let mut diff_scripts = ko_ja.clone();
        diff_scripts.expected_ready.routed_packs[0]
            .route_scripts
            .push("thai".into());
        assert_ne!(
            diff_scripts.expected_ready.cache_id(),
            ko_ja.expected_ready.cache_id()
        );

        // without_pack_overrides restores exact bundled identity.
        let restored = ko_ja.clone().without_pack_overrides();
        assert_eq!(restored.expected_ready, bundled.expected_ready);
        assert!(restored.routed_packs.is_empty());

        // Mixing whole-screen and routed fails closed.
        let mixed = ko_ja.clone().with_regional_pack(
            "te".into(),
            abs("cache/g-te"),
            "e".repeat(64),
            "f".repeat(64),
            Arc::new(()),
        );
        assert_eq!(helper_command_args(&mixed), Err(OcrFailure::Unavailable));

        // Duplicate route_scripts within a pack, empty script string, or desynced pub vectors fail closed.
        let dup_script = sample_helper().with_routed_pack(
            "korean".into(),
            abs("cache/g-ko"),
            "a".repeat(64),
            "b".repeat(64),
            vec!["ko_hangul".into(), "ko_hangul".into()],
            Arc::new(()),
        );
        assert_eq!(
            helper_command_args(&dup_script),
            Err(OcrFailure::Unavailable)
        );

        let empty_script = sample_helper().with_routed_pack(
            "korean".into(),
            abs("cache/g-ko"),
            "a".repeat(64),
            "b".repeat(64),
            vec![String::new()],
            Arc::new(()),
        );
        assert_eq!(
            helper_command_args(&empty_script),
            Err(OcrFailure::Unavailable)
        );

        let mut empty_routed_id = ko_ja.clone();
        empty_routed_id.routed_packs[0].pack_id.clear();
        empty_routed_id.expected_ready.routed_packs[0]
            .pack_id
            .clear();
        assert_eq!(
            helper_command_args(&empty_routed_id),
            Err(OcrFailure::Unavailable)
        );

        let mut relative_routed_dir = ko_ja.clone();
        relative_routed_dir.routed_packs[0].pack_dir = PathBuf::from("relative/ko");
        assert_eq!(
            helper_command_args(&relative_routed_dir),
            Err(OcrFailure::Unavailable)
        );

        // Negative controls for valid_ready_identity on routed_packs and script_classifier_sha256.
        let base_routed = ko_ja.expected_ready.clone();
        assert!(valid_ready_identity(&base_routed));

        let mut bad_classifier_sha = base_routed.clone();
        bad_classifier_sha.script_classifier_sha256 = "not-a-digest".into();
        assert!(!valid_ready_identity(&bad_classifier_sha));

        let mut unsorted_packs = base_routed.clone();
        unsorted_packs.routed_packs.swap(0, 1);
        assert!(!valid_ready_identity(&unsorted_packs));

        let mut dup_packs = base_routed.clone();
        dup_packs.routed_packs[1].pack_id = dup_packs.routed_packs[0].pack_id.clone();
        assert!(!valid_ready_identity(&dup_packs));

        let mut bad_pack_digest = base_routed.clone();
        bad_pack_digest.routed_packs[0].recognizer_sha256 = "Z".repeat(64);
        assert!(!valid_ready_identity(&bad_pack_digest));

        let mut empty_scripts = base_routed.clone();
        empty_scripts.routed_packs[0].route_scripts.clear();
        assert!(!valid_ready_identity(&empty_scripts));

        let mut empty_script_token = base_routed.clone();
        empty_script_token.routed_packs[0].route_scripts = vec![String::new()];
        assert!(!valid_ready_identity(&empty_script_token));

        let mut unsorted_scripts = base_routed.clone();
        unsorted_scripts.routed_packs[0].route_scripts = vec!["ko_hangul".into(), "ja_kana".into()];
        assert!(!valid_ready_identity(&unsorted_scripts));

        let mut overlapping_scripts = base_routed.clone();
        overlapping_scripts.routed_packs[1].route_scripts =
            overlapping_scripts.routed_packs[0].route_scripts.clone();
        assert!(!valid_ready_identity(&overlapping_scripts));

        let mut too_many_packs = base_routed.clone();
        too_many_packs.routed_packs = (0..=MAX_ROUTED_PACKS)
            .map(|idx| HelperPackIdentity {
                pack_id: format!("pack-{idx:02}"),
                recognizer_sha256: "a".repeat(64),
                dictionary_sha256: "b".repeat(64),
                route_scripts: vec![format!("script_{idx:02}")],
            })
            .collect();
        assert!(!valid_ready_identity(&too_many_packs));

        let mut desync = ko_ja;
        desync.routed_packs.pop();
        assert_eq!(helper_command_args(&desync), Err(OcrFailure::Unavailable));
    }

    #[test]
    fn helper_ready_identity_matches_canonical_cross_workspace_wire_json() {
        let bundled_json = concat!(
            r#"{"protocol_version":1,"#,
            r#""recipe_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
            r#""helper_sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
            r#""detector_sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","#,
            r#""recognizer_sha256":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd","#,
            r#""dictionary_sha256":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee","#,
            r#""script_classifier_sha256":"1111111111111111111111111111111111111111111111111111111111111111","#,
            r#""runtime_sha256":"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff","#,
            r#""os":"linux","arch":"x86_64","#,
            r#""settings":{"cpu_only":true,"telemetry":false,"ort_intra_threads":1,"ort_inter_threads":1,"rayon_threads":1,"image_batch_size":1,"region_batch_size":1,"detector_score_threshold":0.2,"detector_box_threshold":0.4,"detector_unclip_ratio":1.4,"detector_max_candidates":3000,"detector_limit_side_len":1920,"detector_limit_type":"max","detector_max_side_len":4096,"recognizer_score_threshold":0.0,"script_classifier_input_height":32,"script_classifier_min_width":16,"script_classifier_max_width":1024,"script_classifier_route_threshold":0.6},"#,
            r#""limits":{"max_header_bytes":4096,"max_png_bytes":33554432,"max_decoded_pixels":40000000,"max_dictionary_bytes":1048576,"max_regions":3000,"max_response_bytes":33554432,"max_text_bytes":4096,"max_geometry_points":16,"max_request_id_bytes":128,"max_diagnostic_bytes":512}}"#
        );
        let parsed: HelperReadyIdentity = serde_json::from_str(bundled_json).unwrap();
        assert!(valid_ready_identity(&parsed));
        assert!(parsed.routed_packs.is_empty());
        assert_eq!(
            serde_json::to_value(&parsed).unwrap(),
            serde_json::from_str::<Value>(bundled_json).unwrap()
        );

        let routed_json = concat!(
            r#"{"protocol_version":1,"#,
            r#""recipe_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
            r#""helper_sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
            r#""detector_sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","#,
            r#""recognizer_sha256":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd","#,
            r#""dictionary_sha256":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee","#,
            r#""script_classifier_sha256":"1111111111111111111111111111111111111111111111111111111111111111","#,
            r#""runtime_sha256":"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff","#,
            r#""routed_packs":[{"pack_id":"korean","recognizer_sha256":"2222222222222222222222222222222222222222222222222222222222222222","dictionary_sha256":"3333333333333333333333333333333333333333333333333333333333333333","route_scripts":["ko_hangul"]}],"#,
            r#""os":"linux","arch":"x86_64","#,
            r#""settings":{"cpu_only":true,"telemetry":false,"ort_intra_threads":1,"ort_inter_threads":1,"rayon_threads":1,"image_batch_size":1,"region_batch_size":1,"detector_score_threshold":0.2,"detector_box_threshold":0.4,"detector_unclip_ratio":1.4,"detector_max_candidates":3000,"detector_limit_side_len":1920,"detector_limit_type":"max","detector_max_side_len":4096,"recognizer_score_threshold":0.0,"script_classifier_input_height":32,"script_classifier_min_width":16,"script_classifier_max_width":1024,"script_classifier_route_threshold":0.6},"#,
            r#""limits":{"max_header_bytes":4096,"max_png_bytes":33554432,"max_decoded_pixels":40000000,"max_dictionary_bytes":1048576,"max_regions":3000,"max_response_bytes":33554432,"max_text_bytes":4096,"max_geometry_points":16,"max_request_id_bytes":128,"max_diagnostic_bytes":512}}"#
        );
        let parsed_routed: HelperReadyIdentity = serde_json::from_str(routed_json).unwrap();
        assert!(valid_ready_identity(&parsed_routed));
        assert_eq!(parsed_routed.routed_packs.len(), 1);
        assert_eq!(
            serde_json::to_value(&parsed_routed).unwrap(),
            serde_json::from_str::<Value>(routed_json).unwrap()
        );
    }

    #[test]
    fn apply_resolved_pack_dispatches_whole_screen_and_line_script_distinctly() {
        use solstone_core_system::ocr_packs::{RegionalOcrRoutingMode, ResolvedRegionalOcrPack};

        let bundled = sample_helper();
        let whole = apply_resolved_pack(
            bundled.clone(),
            ResolvedRegionalOcrPack {
                pack_id: "te".into(),
                generation_dir: abs("cache/g-te"),
                recognizer_sha256: "a".repeat(64),
                dictionary_sha256: "b".repeat(64),
                routing_mode: RegionalOcrRoutingMode::WholeScreen,
                route_scripts: Vec::new(),
                lease: Arc::new(()),
            },
        );
        assert!(whole.regional_pack.is_some());
        assert!(whole.routed_packs.is_empty());
        assert_eq!(whole.expected_ready.recognizer_sha256, "a".repeat(64));
        let whole_args = helper_command_args(&whole).unwrap();
        assert!(whole_args.iter().any(|arg| arg == "--pack-id"));
        assert!(!whole_args.iter().any(|arg| arg == "--routed-pack-id"));

        let routed = apply_resolved_pack(
            bundled.clone(),
            ResolvedRegionalOcrPack {
                pack_id: "korean".into(),
                generation_dir: abs("cache/g-ko"),
                recognizer_sha256: "c".repeat(64),
                dictionary_sha256: "d".repeat(64),
                routing_mode: RegionalOcrRoutingMode::LineScript,
                route_scripts: vec!["ko_hangul".into()],
                lease: Arc::new(()),
            },
        );
        assert!(routed.regional_pack.is_none());
        assert_eq!(routed.routed_packs.len(), 1);
        assert_eq!(routed.routed_packs[0].pack_id, "korean");
        assert_eq!(
            routed.expected_ready.recognizer_sha256,
            bundled.expected_ready.recognizer_sha256
        );
        assert_eq!(
            routed.expected_ready.dictionary_sha256,
            bundled.expected_ready.dictionary_sha256
        );
        assert_ne!(
            routed.expected_ready.cache_id(),
            bundled.expected_ready.cache_id()
        );
        assert_ne!(
            routed.expected_ready.cache_id(),
            whole.expected_ready.cache_id()
        );
        let routed_args = helper_command_args(&routed).unwrap();
        assert!(routed_args.iter().any(|arg| arg == "--routed-pack-id"));
        assert!(!routed_args.iter().any(|arg| arg == "--pack-id"));

        let restored = routed.without_pack_overrides();
        assert_eq!(restored.expected_ready, bundled.expected_ready);
        assert!(restored.routed_packs.is_empty());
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
                routed_packs: Vec::new(),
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

    #[test]
    fn multi_routed_packs_hold_all_leases_and_fallback_cleanly_to_bundled() {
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

        let encode_ready = |identity: &HelperReadyIdentity| -> String {
            let mut frame = Vec::new();
            let body = serde_json::to_vec(identity).unwrap();
            write_worker_message(
                &mut frame,
                &WorkerHeader::Ready {
                    version: PROTOCOL_VERSION,
                },
                &body,
            )
            .unwrap();
            frame.iter().map(|b| format!("\\{b:03o}")).collect()
        };

        let run_case = |fail_routed: bool| {
            let dir = tempfile::tempdir().unwrap();
            let pid_file = dir.path().join("routed.pid");
            let helper_path = dir.path().join("routed-fixture-helper");
            let bundled_id = sample_identity('4', '5');

            let make_lease = || {
                let dropped = Arc::new(AtomicBool::new(false));
                let dead = Arc::new(Mutex::new(None));
                let lease: Arc<dyn Any + Send + Sync> = Arc::new(DropOrderLease {
                    pid_file: pid_file.clone(),
                    dropped: Arc::clone(&dropped),
                    child_dead_on_drop: Arc::clone(&dead),
                });
                (lease, dropped, dead)
            };
            let (lease_ko, drop_ko, dead_ko) = make_lease();
            let (lease_ja, drop_ja, dead_ja) = make_lease();

            let helper = ResolvedHelper {
                executable: helper_path.clone(),
                asset_dir: dir.path().to_path_buf(),
                runtime_root: dir.path().to_path_buf(),
                runtime_library: dir.path().join("unused-ort"),
                expected_ready: bundled_id.clone(),
                regional_pack: None,
                routed_packs: Vec::new(),
            }
            .with_routed_pack(
                "korean".into(),
                dir.path().to_path_buf(),
                "a".repeat(64),
                "b".repeat(64),
                vec!["ko_hangul".into()],
                lease_ko,
            )
            .with_routed_pack(
                "japanese".into(),
                dir.path().to_path_buf(),
                "c".repeat(64),
                "d".repeat(64),
                vec!["ja_kana".into()],
                lease_ja,
            );

            let routed_ready = encode_ready(&helper.expected_ready);
            let bundled_ready = encode_ready(&bundled_id);
            let routed_action = if fail_routed {
                // Emit mismatched bundled ready when --routed-pack-id is passed so routed startup fails.
                format!(
                    "echo $$ > '{}'\nprintf '{bundled_ready}'\nexec /bin/sleep 30",
                    pid_file.display()
                )
            } else {
                format!(
                    "echo $$ > '{}'\nprintf '{routed_ready}'\nexec /bin/sleep 30",
                    pid_file.display()
                )
            };
            fs::write(
                &helper_path,
                format!(
                    "#!/bin/sh\ncase \"$*\" in\n  *--routed-pack-id*)\n    {routed_action}\n    ;;\n  *)\n    printf '{bundled_ready}'\n    exec /bin/sleep 30\n    ;;\nesac\n"
                ),
            )
            .unwrap();
            fs::set_permissions(&helper_path, fs::Permissions::from_mode(0o700)).unwrap();

            let routed_cache_id = helper.expected_ready.cache_id();
            let bundled_cache_id = bundled_id.cache_id();
            assert_ne!(routed_cache_id, bundled_cache_id);

            let resolver = StaticResolver(None);
            let mut factory = ResolvedWorkerFactory::from_resolved(&resolver, helper);
            assert_eq!(factory.recipe_id(), routed_cache_id);
            let worker = factory
                .create()
                .unwrap()
                .expect("worker or fallback created");

            if fail_routed {
                // Factory must have transitioned recipe_id to bundled and dropped both routed leases
                // strictly after reaping the failed routed child, even while `factory` itself is still live.
                assert_eq!(factory.recipe_id(), bundled_cache_id);
                assert!(drop_ko.load(Ordering::SeqCst));
                assert!(drop_ja.load(Ordering::SeqCst));
                assert_eq!(*dead_ko.lock().unwrap(), Some(true));
                assert_eq!(*dead_ja.lock().unwrap(), Some(true));
                drop(factory);
                drop(worker);
            } else {
                assert_eq!(factory.recipe_id(), routed_cache_id);
                drop(factory);
                // Both leases must stay live while ProcessWorker runs.
                assert!(!drop_ko.load(Ordering::SeqCst));
                assert!(!drop_ja.load(Ordering::SeqCst));
                drop(worker);
                assert!(drop_ko.load(Ordering::SeqCst));
                assert!(drop_ja.load(Ordering::SeqCst));
                assert_eq!(*dead_ko.lock().unwrap(), Some(true));
                assert_eq!(*dead_ja.lock().unwrap(), Some(true));
            }
        };

        run_case(false);
        run_case(true);
    }
}
