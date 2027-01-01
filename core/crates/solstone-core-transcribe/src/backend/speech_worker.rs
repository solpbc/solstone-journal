// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop-only `SPCH` v1 speech recognizer adapter.
//!
//! Runs an isolated subprocess, either the downloaded `solstone-speech-worker`
//! or, for the Core ML family, the `cohere-coreml-helper` that ships with the
//! app. It reuses the process across every retained interval and bounded
//! acoustic window of a recording, and, while idle reuse is on, keeps it warm
//! for the next recording with an identical worker configuration for at most the
//! idle timeout. The worker holds the model `GenerationLease`, and for a
//! downloaded one the optional `ComponentUseGuard`, until strictly after child
//! reap and I/O thread joins, and all host/worker errors are redacted to fixed
//! content-free ASCII reason codes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_journal_config::speech_language::{ReleaseCatalog, SpeechTimingPrecision};
use solstone_core_speech_packs as sp;
use solstone_core_speech_wire as wire;
use solstone_core_system::speech_routing::{
    ComponentUseGuard, GenerationLease, HostSpeechComponentInstaller,
    SpeechComponentInstallerAdapter, SpeechComponentPin, SpeechComponentPins,
    host_speech_component_target, map_adapter_kind, map_helper_protocol,
    resolve_cohere_coreml_helper, runs_in_bundled_helper, speech_component_data_root,
};

use crate::TranscribeError;
use crate::acoustic_windows::{AcousticWindows, cut_at_quiet_points};
use crate::additional_recognizer::{
    AdditionalProvenance, AdditionalRecognizeError, AdditionalSessionRequest,
    AdditionalSpeechRecognizer, AdditionalSpeechSession,
};
use crate::backend::cohere_coreml;
use crate::speech::{
    ModelInfo, Precision, Recognition, SeamSpacing, SpeechSpan, needs_seam_space,
    recognize_planned_windows_with_spacing,
};

/// Default window overlap (1.5 s at 16 kHz) for word/token-timed adapters.
pub const DEFAULT_OVERLAP_SAMPLES: usize = 24_000;

/// How long an idle worker stays warm for the next recording before it is closed and
/// both of its leases are released.
pub const DEFAULT_WARM_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Trailing audio dropped for the single retry of a window the decoder discarded as a
/// runaway repetition (0.5 s at 16 kHz). The head stays put, so word offsets keep their
/// meaning in the original window.
const RUNAWAY_TAIL_TRIM_SAMPLES: usize = 8_000;

/// Shortest audio the runaway retry still decodes after the trim (1.5 s at 16 kHz).
const RUNAWAY_RETRY_MIN_SAMPLES: usize = 24_000;

fn default_num_threads() -> u16 {
    let cpus = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(2);
    cpus.clamp(1, 4) as u16
}

fn timing_precision_from_native(precision: wire::NativePrecision) -> SpeechTimingPrecision {
    match precision {
        wire::NativePrecision::WordInterval => SpeechTimingPrecision::WordBounds,
        wire::NativePrecision::TokenInterval | wire::NativePrecision::TokenOnset => {
            SpeechTimingPrecision::TokenStarts
        }
        wire::NativePrecision::WindowOnly => SpeechTimingPrecision::Segment,
    }
}

fn span_precision_from_native(precision: wire::NativePrecision) -> Precision {
    match precision {
        wire::NativePrecision::WordInterval => Precision::Word,
        wire::NativePrecision::TokenInterval | wire::NativePrecision::TokenOnset => {
            Precision::Token
        }
        wire::NativePrecision::WindowOnly => Precision::Segment,
    }
}

fn map_open_error(err: &wire::SpeechWorkerError) -> AdditionalRecognizeError {
    match err {
        wire::SpeechWorkerError::Cancelled(_) => AdditionalRecognizeError::Cancelled,
        wire::SpeechWorkerError::WorkerFailed {
            code: wire::ErrorCode::VerificationFailed | wire::ErrorCode::ModelLoadFailed,
            ..
        }
        | wire::SpeechWorkerError::VerificationFailed(cohere_coreml::MODEL_FILES_DAMAGED) => {
            AdditionalRecognizeError::PrerequisiteUnavailable {
                reason: "speech_pack_failed_integrity",
                detail: "speech_pack_failed_integrity".to_owned(),
            }
        }
        wire::SpeechWorkerError::InvalidPath(_)
        | wire::SpeechWorkerError::VerificationFailed(_)
        | wire::SpeechWorkerError::SpawnFailed
        | wire::SpeechWorkerError::Timeout(_)
        | wire::SpeechWorkerError::ProtocolViolation(_)
        | wire::SpeechWorkerError::WorkerFailed { .. }
        | wire::SpeechWorkerError::ProcessExited
        | wire::SpeechWorkerError::SessionClosed
        | wire::SpeechWorkerError::Io(_) => AdditionalRecognizeError::PrerequisiteUnavailable {
            reason: "speech_pack_failed_runtime",
            detail: "speech_pack_failed_runtime".to_owned(),
        },
    }
}

fn map_decode_error(err: &wire::SpeechWorkerError) -> AdditionalRecognizeError {
    match err {
        wire::SpeechWorkerError::Cancelled(_) => AdditionalRecognizeError::Cancelled,
        wire::SpeechWorkerError::Timeout(_) => AdditionalRecognizeError::DecodeFailed {
            reason: "speech_worker_timeout",
            detail: "speech_worker_timeout".to_owned(),
        },
        wire::SpeechWorkerError::ProtocolViolation(_) => AdditionalRecognizeError::DecodeFailed {
            reason: "speech_worker_protocol_violation",
            detail: "speech_worker_protocol_violation".to_owned(),
        },
        wire::SpeechWorkerError::WorkerFailed { .. } => AdditionalRecognizeError::DecodeFailed {
            reason: "speech_worker_decode_failed",
            detail: "speech_worker_decode_failed".to_owned(),
        },
        wire::SpeechWorkerError::ProcessExited | wire::SpeechWorkerError::SessionClosed => {
            AdditionalRecognizeError::DecodeFailed {
                reason: "speech_worker_process_exited",
                detail: "speech_worker_process_exited".to_owned(),
            }
        }
        wire::SpeechWorkerError::Io(_)
        | wire::SpeechWorkerError::InvalidPath(_)
        | wire::SpeechWorkerError::VerificationFailed(_)
        | wire::SpeechWorkerError::SpawnFailed => AdditionalRecognizeError::DecodeFailed {
            reason: "speech_worker_io_failed",
            detail: "speech_worker_io_failed".to_owned(),
        },
    }
}

/// Factory opening verified `SPCH` v1 worker sessions, one per recording, reusing a warm
/// worker across consecutive recordings whose worker configuration is identical.
///
/// Clones share one warm slot. Dropping the last clone closes any warm worker.
#[derive(Clone)]
pub struct LiveAdditionalSpeechRecognizer {
    data_root: Option<PathBuf>,
    pins: SpeechComponentPins,
    installer: Option<Arc<dyn HostSpeechComponentInstaller>>,
    /// Where the bundled Core ML helper is, when not where the app ships it.
    bundled_helper: Option<PathBuf>,
    pack_catalog: sp::SpeechPackCatalog,
    release_catalog: ReleaseCatalog,
    limits: wire::SpeechWorkerLimits,
    num_threads: u16,
    overlap_samples: usize,
    keep: Keep,
    warm: Arc<WarmPool>,
}

impl LiveAdditionalSpeechRecognizer {
    /// Production recognizer on dark builds: compiled pin is `None`, succeeds even when
    /// `data_root` is unavailable, and fails closed without spawning or creating directories.
    pub fn production_dark() -> Result<Self, &'static str> {
        let pack_catalog =
            sp::SpeechPackCatalog::compiled().map_err(|_| "speech_pack_catalog_invalid")?;
        let data_root = sp::SpeechPackPaths::for_current_account()
            .ok()
            .and_then(|paths| speech_component_data_root(&paths));
        Ok(Self {
            data_root,
            pins: SpeechComponentPins::production(),
            installer: Some(Arc::new(SpeechComponentInstallerAdapter::new())),
            bundled_helper: None,
            pack_catalog,
            release_catalog: ReleaseCatalog::default(),
            limits: wire::SpeechWorkerLimits::default(),
            num_threads: default_num_threads(),
            overlap_samples: DEFAULT_OVERLAP_SAMPLES,
            keep: Keep::For(DEFAULT_WARM_IDLE_TIMEOUT),
            warm: Arc::new(WarmPool::default()),
        })
    }

    /// Construct a pinned recognizer for controlled qualification or integration tests.
    ///
    /// Wires [`SpeechComponentInstallerAdapter::new`] by default so every live worker
    /// session acquires and retains the OS shared component use lease (`C2`) paired with
    /// the model [`GenerationLease`] strictly until after child exit.
    #[must_use]
    pub fn with_component_pin(
        data_root: PathBuf,
        pin: SpeechComponentPin,
        pack_catalog: sp::SpeechPackCatalog,
        release_catalog: ReleaseCatalog,
    ) -> Self {
        Self {
            data_root: Some(data_root),
            pins: SpeechComponentPins::fixed(pin),
            installer: Some(Arc::new(SpeechComponentInstallerAdapter::new())),
            bundled_helper: None,
            pack_catalog,
            release_catalog,
            limits: wire::SpeechWorkerLimits::default(),
            num_threads: default_num_threads(),
            overlap_samples: DEFAULT_OVERLAP_SAMPLES,
            keep: Keep::For(DEFAULT_WARM_IDLE_TIMEOUT),
            warm: Arc::new(WarmPool::default()),
        }
    }

    /// Attach a host component installer so `open_session` acquires and retains a shared
    /// component use lease strictly until after worker exit.
    #[must_use]
    pub fn with_installer(mut self, installer: Arc<dyn HostSpeechComponentInstaller>) -> Self {
        self.installer = Some(installer);
        self
    }

    /// Run the Core ML family in this helper instead of the one the app ships.
    #[must_use]
    pub fn with_bundled_helper(mut self, helper: PathBuf) -> Self {
        self.bundled_helper = Some(helper);
        self
    }

    /// Limits for the downloaded worker. The bundled helper has its own.
    #[must_use]
    pub fn with_limits(mut self, limits: wire::SpeechWorkerLimits) -> Self {
        self.limits = limits;
        self
    }

    #[must_use]
    pub fn with_num_threads(mut self, num_threads: u16) -> Self {
        self.num_threads =
            num_threads.clamp(wire::protocol::MIN_THREADS, wire::protocol::MAX_THREADS);
        self
    }

    #[must_use]
    pub fn with_overlap_samples(mut self, overlap_samples: usize) -> Self {
        self.overlap_samples = overlap_samples;
        self
    }

    /// How long a finished recording's worker stays warm for the next one. `None` closes
    /// the worker as soon as its session drops.
    #[must_use]
    pub fn with_idle_timeout(mut self, idle_timeout: Option<Duration>) -> Self {
        self.keep = idle_timeout.map_or(Keep::No, Keep::For);
        self
    }

    /// Keep a finished recording's worker with no idle limit until [`Self::close_idle_at`]
    /// sets one. `host_total_bytes` is this computer's memory: with little of it, only the
    /// small bundled helper is kept. Most downloaded workers don't report a memory profile,
    /// so what the worker says isn't enough here.
    #[must_use]
    pub fn kept_between_recordings(mut self, host_total_bytes: Option<u64>) -> Self {
        self.keep = Keep::UntilTold {
            small_host: wire::resolve_memory_profile(None, host_total_bytes).is_low_ram(),
        };
        self
    }

    /// Whether a worker is warm and idle now.
    pub fn is_warm(&self) -> bool {
        let slot = self.warm.shared.lock();
        slot.parked
            .as_ref()
            .is_some_and(|(_, worker)| !worker.is_terminated())
    }

    /// Close the warm worker at `deadline` unless a recording takes it first. Returns
    /// whether one is warm.
    pub fn close_idle_at(&self, deadline: Instant) -> bool {
        self.warm.shared.set_idle_deadline(Some(deadline)) && self.is_warm()
    }

    /// Stop the idle clock: a recording that may need the warm worker is about to run.
    pub fn hold_idle(&self) {
        self.warm.shared.set_idle_deadline(None);
    }

    /// Like [`Self::flush`], and keep no worker from now on. One a session is using now
    /// closes with that session.
    pub fn retire(&self) {
        self.warm.shared.shutdown();
    }

    /// How the last session since this was asked got its worker.
    pub fn take_last_open(&self) -> Option<WorkerOpen> {
        self.warm
            .shared
            .last_open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// Close any warm worker now. When this returns, no worker this recognizer parked is
    /// still running, and the leases those workers held are released. A worker a session
    /// is using right now is not affected.
    pub fn flush(&self) {
        self.warm.shared.flush();
    }
}

/// How long a finished recording's worker stays.
#[derive(Clone, Copy)]
enum Keep {
    No,
    For(Duration),
    /// Until the owner of the recognizer sets a deadline or closes it.
    UntilTold {
        small_host: bool,
    },
}

/// How a session got its worker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkerOpen {
    /// It was already running, rather than started for the session.
    pub warm: bool,
    pub elapsed: Duration,
}

type WorkerLease = (GenerationLease, Option<ComponentUseGuard>);

/// A running worker process. Either kind drops its leases only after the process exits.
enum Worker {
    Downloaded(wire::SpeechWorkerSession<WorkerLease>),
    Bundled(wire::CoreMlWorkerSession<GenerationLease>),
}

impl Worker {
    fn is_terminated(&self) -> bool {
        match self {
            Self::Downloaded(session) => session.is_terminated(),
            Self::Bundled(session) => session.is_terminated(),
        }
    }

    fn decode_with_cancel(
        &mut self,
        pcm: &[f32],
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<wire::DecodeResult, wire::SpeechWorkerError> {
        match self {
            Self::Downloaded(session) => session.decode_with_cancel(pcm, should_cancel),
            Self::Bundled(session) => session.decode_with_cancel(pcm, should_cancel),
        }
    }

    /// Wait for the process to exit. A terminated one has been reaped already.
    fn close(self) {
        if self.is_terminated() {
            return;
        }
        let _ = match self {
            Self::Downloaded(session) => session.close(),
            Self::Bundled(session) => session.close(),
        };
    }

    fn provider(&self) -> &str {
        match self {
            Self::Downloaded(session) => &session.ready().provider,
            Self::Bundled(session) => &session.ready().provider,
        }
    }

    fn max_window_samples(&self) -> usize {
        let samples = match self {
            Self::Downloaded(session) => session.ready().max_window_samples,
            Self::Bundled(session) => session.ready().max_window_samples,
        };
        samples as usize
    }

    /// A worker that chose its low-memory profile is on a machine where staying resident
    /// next to speaker analysis costs more than the next spawn saves. The bundled helper is
    /// small and slow to open, so it stays.
    fn may_stay_warm(&self, keep: Keep) -> bool {
        if matches!(keep, Keep::No) {
            return false;
        }
        match self {
            Self::Downloaded(_) if matches!(keep, Keep::UntilTold { small_host: true }) => false,
            Self::Downloaded(session) => !session
                .ready()
                .memory_profile
                .is_some_and(wire::MemoryProfile::is_low_ram),
            Self::Bundled(_) => true,
        }
    }
}

/// What to start, and what to have it load.
#[derive(Clone, PartialEq, Eq)]
enum Launch {
    Downloaded {
        pin: Box<SpeechComponentPin>,
        data_root: PathBuf,
        open: wire::OpenRequest,
        limits: wire::SpeechWorkerLimits,
    },
    Bundled {
        helper: PathBuf,
        open: wire::CoreMlOpenRequest,
    },
}

/// Everything that decides what a worker process loaded and how it is driven. A warm worker
/// is reused only for an identical key.
#[derive(Clone, PartialEq, Eq)]
struct WarmKey {
    launch: Launch,
    language_tag: String,
    expected_precision: SpeechTimingPrecision,
}

#[derive(Default)]
struct WarmSlot {
    parked: Option<(WarmKey, Worker)>,
    /// Bumped on every change to `parked`, so an idle timer only reaps the worker it was
    /// started for.
    epoch: u64,
    /// Workers taken out of the slot and still closing, so `flush` can wait for them.
    closing: usize,
    shutdown: bool,
}

#[derive(Default)]
struct WarmShared {
    slot: Mutex<WarmSlot>,
    changed: Condvar,
    last_open: Mutex<Option<WorkerOpen>>,
}

/// Owned by every clone of a recognizer; the last one to drop closes the warm worker.
#[derive(Default)]
struct WarmPool {
    shared: Arc<WarmShared>,
}

impl Drop for WarmPool {
    fn drop(&mut self) {
        self.shared.shutdown();
    }
}

struct ClosingGuard<'a>(&'a WarmShared);

impl Drop for ClosingGuard<'_> {
    fn drop(&mut self) {
        let mut slot = self.0.lock();
        slot.closing -= 1;
        self.0.changed.notify_all();
    }
}

impl WarmShared {
    fn lock(&self) -> MutexGuard<'_, WarmSlot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take_locked(&self, slot: &mut WarmSlot) -> Option<(WarmKey, Worker)> {
        let taken = slot.parked.take();
        slot.epoch = slot.epoch.wrapping_add(1);
        self.changed.notify_all();
        taken
    }

    /// Take the warm worker when it was opened for `key` and is still running. A worker
    /// opened for anything else is closed first, so two never hold memory at once.
    fn checkout(&self, key: &WarmKey) -> Option<Worker> {
        let mut slot = self.lock();
        // Taking from an empty slot would bump the epoch for nothing.
        slot.parked.as_ref()?;
        let (parked_key, worker) = self.take_locked(&mut slot)?;
        if parked_key == *key && !worker.is_terminated() {
            return Some(worker);
        }
        self.close_taken(slot, worker);
        None
    }

    /// Close a worker just taken out of the slot. It is counted in `closing`, under the same
    /// lock that took it, until it has exited, so `flush` never misses it.
    fn close_taken(&self, mut slot: MutexGuard<'_, WarmSlot>, worker: Worker) {
        slot.closing += 1;
        drop(slot);
        // Rebalanced on drop, so a panic while closing can't leave `flush` waiting forever.
        let _closing = ClosingGuard(self);
        worker.close();
    }

    /// Keep `worker` warm for `idle`, or with no limit yet, replacing (and closing) any
    /// worker already parked.
    fn park(self: &Arc<Self>, key: WarmKey, worker: Worker, idle: Option<Duration>) {
        let mut slot = self.lock();
        if slot.shutdown {
            self.close_taken(slot, worker);
            return;
        }
        let displaced = self.take_locked(&mut slot);
        slot.parked = Some((key, worker));
        let epoch = slot.epoch;
        match displaced {
            Some((_, old)) => self.close_taken(slot, old),
            None => drop(slot),
        }
        if let Some(idle) = idle {
            self.start_idle_timer(epoch, Instant::now() + idle);
        }
    }

    /// Replace the idle limit of the worker parked now. Returns whether there is one.
    fn set_idle_deadline(self: &Arc<Self>, deadline: Option<Instant>) -> bool {
        let mut slot = self.lock();
        if slot.parked.is_none() {
            return false;
        }
        // A timer only acts on the epoch it was started for, so this ends the old one.
        slot.epoch = slot.epoch.wrapping_add(1);
        self.changed.notify_all();
        let epoch = slot.epoch;
        drop(slot);
        if let Some(deadline) = deadline {
            self.start_idle_timer(epoch, deadline);
        }
        true
    }

    fn start_idle_timer(self: &Arc<Self>, epoch: u64, deadline: Instant) {
        let shared = Arc::clone(self);
        let timer = thread::Builder::new()
            .name("speech-worker-idle".to_owned())
            .spawn(move || shared.reap_when_idle(epoch, deadline));
        if timer.is_err() {
            // Without a timer nothing would bound the idle leases: close now instead.
            let mut slot = self.lock();
            if slot.epoch == epoch
                && let Some((_, parked)) = self.take_locked(&mut slot)
            {
                self.close_taken(slot, parked);
            }
        }
    }

    fn reap_when_idle(&self, epoch: u64, deadline: Instant) {
        let mut slot = self.lock();
        loop {
            if slot.shutdown || slot.epoch != epoch || slot.parked.is_none() {
                return;
            }
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            slot = self
                .changed
                .wait_timeout(slot, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        if let Some((_, worker)) = self.take_locked(&mut slot) {
            self.close_taken(slot, worker);
        }
    }

    /// Close the warm worker, and wait for any other worker taken out of the slot that is
    /// still closing.
    fn flush(&self) {
        let mut slot = self.lock();
        let taken = self.take_locked(&mut slot);
        if let Some((_, worker)) = taken {
            self.close_taken(slot, worker);
            slot = self.lock();
        }
        while slot.closing > 0 {
            slot = self
                .changed
                .wait(slot)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn shutdown(&self) {
        self.lock().shutdown = true;
        self.flush();
    }
}

/// Spawn and verify a fresh worker for `launch`, acquiring the component use lease before the
/// spawn and handing every lease to the worker, which drops them only after child reap.
fn spawn_worker(
    installer: Option<&Arc<dyn HostSpeechComponentInstaller>>,
    launch: &Launch,
    lease: &GenerationLease,
) -> Result<Worker, AdditionalRecognizeError> {
    let (pin, data_root, open, limits) = match launch {
        Launch::Downloaded {
            pin,
            data_root,
            open,
            limits,
        } => (pin, data_root, open, limits),
        Launch::Bundled { helper, open } => {
            return cohere_coreml::open_session(helper, open.clone(), lease.clone(), &|| false)
                .map(Worker::Bundled)
                .map_err(|err| map_open_error(&err));
        }
    };
    let component_use_guard: Option<ComponentUseGuard> = match installer {
        Some(inst) => inst
            .acquire_use_lease(pin, data_root, Some(Path::new(&open.generation_dir)))
            .map_err(|_| prereq_err("speech_pack_failed_runtime"))?,
        None => None,
    };

    // Single-pass component verification: raw-byte manifest SHA-256 check only here,
    // then `open_verified_with_cancel` runs the single full member + disjoint-root check.
    let component_dir = pin
        .verify_manifest_bytes_only(data_root)
        .map_err(|_| prereq_err("speech_pack_failed_runtime"))?;

    wire::SpeechWorkerSession::open_verified_with_cancel(
        &component_dir,
        pin.manifest(),
        open.clone(),
        (lease.clone(), component_use_guard),
        *limits,
        &|| false,
    )
    .map(Worker::Downloaded)
    .map_err(|err| map_open_error(&err))
}

fn prereq_err(reason: &'static str) -> AdditionalRecognizeError {
    AdditionalRecognizeError::PrerequisiteUnavailable {
        reason,
        detail: reason.to_owned(),
    }
}

fn resolve_open_members(
    family: &sp::FamilyDescriptor,
    profile: &sp::ProfileDescriptor,
    lease: &GenerationLease,
) -> Result<Vec<wire::ModelMember>, AdditionalRecognizeError> {
    let mut required_roles: Vec<(wire::ModelRole, &str, u64, &str)> = Vec::new();
    for member in &family.members {
        match (family.adapter, member.role) {
            (
                sp::AdapterKind::SherpaNemoCtcV1 | sp::AdapterKind::SherpaOmnilingualCtcV1,
                sp::MemberRole::ModelGraph,
            ) if member.filename == profile.graph_member => {
                required_roles.push((
                    wire::ModelRole::Graph,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (
                sp::AdapterKind::SherpaNemoTransducerV1
                | sp::AdapterKind::SherpaCohereV1
                | sp::AdapterKind::SherpaZipformerTransducerV1,
                sp::MemberRole::EncoderGraph,
            ) if member.filename == profile.graph_member => {
                required_roles.push((
                    wire::ModelRole::EncoderGraph,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (
                sp::AdapterKind::SherpaNemoTransducerV1
                | sp::AdapterKind::SherpaCohereV1
                | sp::AdapterKind::SherpaZipformerTransducerV1,
                sp::MemberRole::DecoderGraph,
            ) if profile.decoder_member.as_deref() == Some(member.filename.as_str()) => {
                required_roles.push((
                    wire::ModelRole::DecoderGraph,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (
                sp::AdapterKind::SherpaNemoTransducerV1
                | sp::AdapterKind::SherpaZipformerTransducerV1,
                sp::MemberRole::JoinerGraph,
            ) if profile.joiner_member.as_deref() == Some(member.filename.as_str()) => {
                required_roles.push((
                    wire::ModelRole::JoinerGraph,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (sp::AdapterKind::SherpaCohereV1, sp::MemberRole::Alignment) => {
                required_roles.push((
                    wire::ModelRole::Alignment,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (_, sp::MemberRole::Weights) => {
                required_roles.push((
                    wire::ModelRole::ExternalWeights,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            (_, sp::MemberRole::Tokenizer) => {
                required_roles.push((
                    wire::ModelRole::Tokens,
                    member.filename.as_str(),
                    member.size_bytes,
                    member.sha256.as_str(),
                ));
            }
            _ => {}
        }
    }
    let has_role = |role: wire::ModelRole| required_roles.iter().any(|(r, ..)| *r == role);
    let graphs_complete = match family.adapter {
        sp::AdapterKind::SherpaCohereV1 => {
            has_role(wire::ModelRole::EncoderGraph)
                && has_role(wire::ModelRole::DecoderGraph)
                && has_role(wire::ModelRole::ExternalWeights)
                && has_role(wire::ModelRole::Alignment)
        }
        sp::AdapterKind::SherpaNemoCtcV1 | sp::AdapterKind::SherpaOmnilingualCtcV1 => {
            has_role(wire::ModelRole::Graph)
        }
        sp::AdapterKind::SherpaNemoTransducerV1 | sp::AdapterKind::SherpaZipformerTransducerV1 => {
            has_role(wire::ModelRole::EncoderGraph)
                && has_role(wire::ModelRole::DecoderGraph)
                && has_role(wire::ModelRole::JoinerGraph)
        }
        // Runs in the bundled helper, which has its own open request.
        sp::AdapterKind::FluidAudioCohereV1 => false,
    };
    if required_roles.is_empty() || !graphs_complete || !has_role(wire::ModelRole::Tokens) {
        return Err(prereq_err("speech_pack_unknown_profile"));
    }

    let verified_map: BTreeMap<&str, (u64, &str)> = lease
        .generation
        .verified_members
        .iter()
        .map(|m| (m.filename.as_str(), (m.size_bytes, m.sha256.as_str())))
        .collect();

    if lease.generation.generation_id == family.descriptor_digest() {
        let mut out = Vec::with_capacity(required_roles.len());
        for (role, filename, size_bytes, sha256) in required_roles {
            if !verified_map.is_empty() {
                let Some(&(v_size, v_sha)) = verified_map.get(filename) else {
                    return Err(prereq_err("speech_pack_generation_digest_mismatch"));
                };
                if v_size != size_bytes || v_sha != sha256 {
                    return Err(prereq_err("speech_pack_generation_digest_mismatch"));
                }
            }
            out.push(wire::ModelMember {
                role,
                filename: filename.to_owned(),
                size_bytes,
                sha256: sha256.to_owned(),
            });
        }
        return Ok(out);
    }

    // Retained compatible predecessor: resolve exact member inventory from the pinned lease.
    if verified_map.is_empty() {
        return Err(prereq_err("speech_pack_generation_digest_mismatch"));
    }
    let mut out = Vec::with_capacity(required_roles.len());
    for (role, filename, ..) in required_roles {
        let Some(&(size_bytes, sha256)) = verified_map.get(filename) else {
            return Err(prereq_err("speech_pack_generation_digest_mismatch"));
        };
        if size_bytes == 0 || !wire::is_valid_sha256_hex(sha256) {
            return Err(prereq_err("speech_pack_generation_digest_mismatch"));
        }
        out.push(wire::ModelMember {
            role,
            filename: filename.to_owned(),
            size_bytes,
            sha256: sha256.to_owned(),
        });
    }
    Ok(out)
}

impl AdditionalSpeechRecognizer for LiveAdditionalSpeechRecognizer {
    fn open_session<'a>(
        &self,
        request: AdditionalSessionRequest<'a>,
    ) -> Result<Box<dyn AdditionalSpeechSession + 'a>, AdditionalRecognizeError> {
        let bundled = self
            .pack_catalog
            .family(&request.lease.generation.family_id)
            .is_some_and(runs_in_bundled_helper);
        let component = if bundled {
            None
        } else {
            let (Some(pin), Some(data_root)) = (
                self.pins.for_family(&request.lease.generation.family_id),
                self.data_root.as_deref(),
            ) else {
                return Err(prereq_err("speech_pack_failed_runtime"));
            };
            if host_speech_component_target() != Some(pin.manifest().target.as_str()) {
                return Err(prereq_err("speech_pack_failed_runtime"));
            }
            Some((pin, data_root))
        };
        if request.lease.generation.profile_id != request.profile_id {
            return Err(prereq_err("speech_pack_profile_mismatch"));
        }
        let generation_dir_utf8 = request
            .lease
            .generation
            .require_host_bundle_utf8()
            .map_err(prereq_err)?
            .to_owned();

        let Some(family) = self
            .pack_catalog
            .family(&request.lease.generation.family_id)
        else {
            return Err(prereq_err("speech_pack_unknown_profile"));
        };
        let Some(profile) = family.profile_for_demand(request.profile_id, request.language_tag)
        else {
            return Err(prereq_err("speech_pack_unknown_profile"));
        };

        // Verify exact leased-generation withdrawal status (supporting retained predecessors).
        let leased_revision =
            if request.lease.generation.generation_id == family.descriptor_digest() {
                if let Some(rev) = request.lease.generation.revision.as_deref()
                    && (rev.is_empty() || rev != family.revision)
                {
                    return Err(prereq_err("speech_pack_generation_digest_mismatch"));
                }
                family.revision.as_str()
            } else {
                match request
                    .lease
                    .generation
                    .revision
                    .as_deref()
                    .filter(|r| !r.is_empty())
                {
                    Some(rev) => rev,
                    None => return Err(prereq_err("speech_pack_generation_digest_mismatch")),
                }
            };
        if self.pack_catalog.is_withdrawn(
            &family.family_id,
            leased_revision,
            &request.lease.generation.generation_id,
        ) {
            return Err(prereq_err("speech_pack_withdrawn"));
        }

        // Only a pack made for it is told the language, by the name the model has for it.
        let language_tag = if family.takes_language_tag() {
            let Some(tag) = sp::cohere_language_tag(&profile.language_tag) else {
                return Err(prereq_err("speech_pack_unknown_profile"));
            };
            Some(tag)
        } else {
            None
        };

        let launch = match component {
            Some((pin, data_root)) => {
                let (Some(adapter), Some(helper_protocol)) = (
                    map_adapter_kind(family.adapter),
                    map_helper_protocol(family.helper_protocol),
                ) else {
                    return Err(prereq_err("speech_pack_unsupported_adapter"));
                };
                if pin.manifest().helper_protocol != helper_protocol
                    || !pin.manifest().adapters.contains(&adapter)
                {
                    return Err(prereq_err("speech_pack_unsupported_adapter"));
                }
                if family.sample_rate_hz != wire::SAMPLE_RATE
                    || family.max_window_samples == 0
                    || family.max_window_samples > adapter.max_window_samples_upper_bound()
                {
                    return Err(prereq_err("speech_pack_unknown_profile"));
                }
                Launch::Downloaded {
                    pin: Box::new(pin.clone()),
                    data_root: data_root.to_path_buf(),
                    open: wire::OpenRequest {
                        protocol_version: wire::PROTOCOL_VERSION,
                        helper_protocol,
                        profile_id: request.profile_id.to_owned(),
                        generation_id: Some(request.lease.generation.generation_id.clone()),
                        adapter,
                        generation_dir: generation_dir_utf8,
                        members: resolve_open_members(family, profile, request.lease)?,
                        num_threads: self.num_threads,
                        sample_rate: family.sample_rate_hz,
                        max_window_samples: family.max_window_samples,
                        expected_vocab_size: family.expected_vocab_size,
                        expected_subsampling_factor: family.expected_subsampling_factor,
                        // A v2 worker refuses any field it doesn't know, and a v4 worker picks its
                        // own memory profile.
                        memory_profile: None,
                        language_tag: language_tag.map(str::to_owned),
                    },
                    limits: self.limits,
                }
            }
            None => {
                // The helper is opened on the one pinned set, so only that generation will do.
                if request.lease.generation.generation_id != family.descriptor_digest() {
                    return Err(prereq_err("speech_pack_generation_digest_mismatch"));
                }
                let Some(language_tag) = language_tag else {
                    return Err(prereq_err("speech_pack_unknown_profile"));
                };
                let helper = self
                    .bundled_helper
                    .clone()
                    .or_else(resolve_cohere_coreml_helper)
                    .ok_or_else(|| prereq_err("speech_pack_failed_runtime"))?;
                Launch::Bundled {
                    helper,
                    open: cohere_coreml::open_request(
                        Path::new(&generation_dir_utf8),
                        request.profile_id,
                        language_tag,
                    )
                    .map_err(|err| map_open_error(&err))?,
                }
            }
        };

        let expected_precision = self
            .release_catalog
            .offer_for(request.language_tag)
            .map(|entry| entry.timing_precision)
            .unwrap_or(SpeechTimingPrecision::TokenStarts);

        let key = WarmKey {
            launch,
            language_tag: request.language_tag.to_owned(),
            expected_precision,
        };
        let lease = request.lease.clone();

        let opening = Instant::now();
        let (worker, reused) = match self.warm.shared.checkout(&key) {
            Some(warm) => (warm, true),
            None => (
                spawn_worker(self.installer.as_ref(), &key.launch, &lease)?,
                false,
            ),
        };
        *self
            .warm
            .shared
            .last_open
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(WorkerOpen {
            warm: reused,
            elapsed: opening.elapsed(),
        });

        let provider = worker.provider().to_owned();
        let compute_type = match &key.launch {
            Launch::Downloaded { open, .. } => {
                format!(
                    "{}/{}",
                    open.helper_protocol.as_str(),
                    open.adapter.as_str()
                )
            }
            Launch::Bundled { .. } => cohere_coreml::COMPUTE_TYPE.to_owned(),
        };
        let max_window_samples = worker.max_window_samples();

        Ok(Box::new(LiveAdditionalSpeechSession {
            worker: ActiveWorker {
                worker: Some(worker),
                reused_untested: reused,
                key,
                lease,
                installer: self.installer.clone(),
            },
            suppressed: SuppressionCounts::default(),
            warm: Arc::clone(&self.warm.shared),
            keep: self.keep,
            spoken_tag: request.language_tag.to_owned(),
            profile_id: request.profile_id.to_owned(),
            adapter: family.adapter,
            provider,
            compute_type,
            expected_precision,
            observed_native_precision: None,
            untimed_windows: false,
            max_window_samples,
            overlap_samples: self.overlap_samples,
            last_emitted_char: None,
            faulted_or_cancelled: false,
        }))
    }
}

pub(crate) fn seam_spacing_for_adapter(adapter: sp::AdapterKind) -> SeamSpacing {
    match adapter {
        sp::AdapterKind::SherpaCohereV1
        | sp::AdapterKind::SherpaNemoCtcV1
        | sp::AdapterKind::FluidAudioCohereV1 => SeamSpacing::AlwaysSpace,
        sp::AdapterKind::SherpaNemoTransducerV1
        | sp::AdapterKind::SherpaZipformerTransducerV1
        | sp::AdapterKind::SherpaOmnilingualCtcV1 => SeamSpacing::MixedLatinWordBoundary,
    }
}

enum PassError {
    RetryWindowOnlyZeroOverlap,
    Fatal(AdditionalRecognizeError),
}

/// The worker a session decodes on, and what it needs to replace a warm worker that died
/// while it was idle.
struct ActiveWorker {
    worker: Option<Worker>,
    /// The worker came warm from the slot and has not decoded on this session yet.
    reused_untested: bool,
    key: WarmKey,
    lease: GenerationLease,
    installer: Option<Arc<dyn HostSpeechComponentInstaller>>,
}

impl ActiveWorker {
    fn decode(
        &mut self,
        pcm: &[f32],
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<wire::DecodeResult, AdditionalRecognizeError> {
        let reused = std::mem::replace(&mut self.reused_untested, false);
        let Some(worker) = self.worker.as_mut() else {
            return Err(map_decode_error(&wire::SpeechWorkerError::SessionClosed));
        };
        match worker.decode_with_cancel(pcm, should_cancel) {
            Ok(decoded) => Ok(decoded),
            // A warm worker can be killed while idle (for example under memory pressure).
            // Replace it once with a fresh one rather than failing the recording.
            Err(
                wire::SpeechWorkerError::ProcessExited
                | wire::SpeechWorkerError::SessionClosed
                | wire::SpeechWorkerError::Io(_),
            ) if reused => {
                drop(self.worker.take());
                let fresh = spawn_worker(self.installer.as_ref(), &self.key.launch, &self.lease)?;
                self.worker
                    .insert(fresh)
                    .decode_with_cancel(pcm, should_cancel)
                    .map_err(|err| map_decode_error(&err))
            }
            Err(err) => Err(map_decode_error(&err)),
        }
    }
}

/// Content-free counts of windows the worker returned empty on purpose, logged once per
/// session so a blank stretch in a transcript can be traced to its reason.
#[derive(Default)]
struct SuppressionCounts {
    silence: u32,
    runaway: u32,
    runaway_recovered: u32,
    max_tokens: u32,
}

impl SuppressionCounts {
    fn note(&mut self, suppression: Option<wire::Suppression>) {
        match suppression {
            Some(wire::Suppression::Silence) => self.silence += 1,
            Some(wire::Suppression::Runaway) => self.runaway += 1,
            Some(wire::Suppression::MaxTokens) => self.max_tokens += 1,
            None => {}
        }
    }

    fn any(&self) -> bool {
        self.silence + self.runaway + self.max_tokens > 0
    }

    fn log(&self) {
        let lost = self.runaway - self.runaway_recovered + self.max_tokens;
        if !self.any() {
            return;
        }
        let level = if lost > 0 {
            log::Level::Warn
        } else {
            log::Level::Info
        };
        log::log!(
            level,
            "speech worker returned empty windows: runaway={} (recovered={}), max_tokens={}, silence={}",
            self.runaway,
            self.runaway_recovered,
            self.max_tokens,
            self.silence
        );
    }
}

struct LiveAdditionalSpeechSession {
    worker: ActiveWorker,
    suppressed: SuppressionCounts,
    warm: Arc<WarmShared>,
    keep: Keep,
    spoken_tag: String,
    profile_id: String,
    adapter: sp::AdapterKind,
    provider: String,
    compute_type: String,
    expected_precision: SpeechTimingPrecision,
    observed_native_precision: Option<wire::NativePrecision>,
    /// The Core ML helper couldn't time some window and sent it whole.
    untimed_windows: bool,
    max_window_samples: usize,
    overlap_samples: usize,
    last_emitted_char: Option<char>,
    faulted_or_cancelled: bool,
}

impl Drop for LiveAdditionalSpeechSession {
    fn drop(&mut self) {
        self.suppressed.log();
        let Some(worker) = self.worker.worker.take() else {
            return;
        };
        if self.faulted_or_cancelled || worker.is_terminated() {
            drop(worker);
        } else if worker.may_stay_warm(self.keep) {
            let idle = match self.keep {
                Keep::For(idle) => Some(idle),
                Keep::No | Keep::UntilTold { .. } => None,
            };
            self.warm.park(self.worker.key.clone(), worker, idle);
        } else {
            worker.close();
        }
    }
}

/// Make stitched word intervals strictly increasing and non-overlapping, keeping every word.
///
/// Each window's intervals were already checked to be ordered and non-empty. Two overlapping
/// windows can still place a seam boundary differently, leaving a word that starts inside,
/// or lies entirely inside, the word before it. Returns `false` only for bounds no
/// redistribution can repair (non-finite or empty).
fn redistribute_seam_overlaps(spans: &mut [SpeechSpan]) -> bool {
    if spans
        .iter()
        .any(|span| !span.start.is_finite() || !span.end.is_finite())
    {
        return false;
    }
    for i in 1..spans.len() {
        let (left, right) = spans.split_at_mut(i);
        let prev = &mut left[i - 1];
        let cur = &mut right[0];
        if cur.start >= prev.end {
            continue;
        }
        if cur.end > prev.end {
            cur.start = prev.end;
            continue;
        }
        // `cur` ends at or before `prev` does: the two words share `prev`'s interval.
        let prev_end = prev.end;
        let boundary = if cur.start > prev.start {
            cur.start
        } else {
            prev.start + (prev.end - prev.start) / 2.0
        };
        prev.end = boundary;
        cur.start = boundary;
        cur.end = cur.end.max(prev_end);
    }
    spans.iter().all(|span| span.start < span.end)
}

impl LiveAdditionalSpeechSession {
    fn decode_pass(
        &mut self,
        pcm_16k_mono: &[f32],
        overlap_samples: usize,
        allow_window_only_retry: bool,
        require_window_only: bool,
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    ) -> Result<(Recognition, Option<wire::NativePrecision>), PassError> {
        let coreml = self.adapter == sp::AdapterKind::FluidAudioCohereV1;
        let windows = if coreml {
            cut_at_quiet_points(pcm_16k_mono, self.max_window_samples)
        } else {
            AcousticWindows::bounded(self.max_window_samples, overlap_samples)
                .map(|policy| policy.plan(pcm_16k_mono.len()))
                .unwrap_or_default()
        };
        if windows.is_empty() {
            self.faulted_or_cancelled = true;
            return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                reason: "speech_worker_protocol_violation",
                detail: "speech_worker_protocol_violation".to_owned(),
            }));
        }
        let multi_window = windows.len() > 1;
        let seam_spacing = seam_spacing_for_adapter(self.adapter);
        let allow_window_only_downgrade = map_adapter_kind(self.adapter)
            .is_some_and(wire::AdapterKind::allows_window_only_downgrade);
        let expected_precision = self.expected_precision;
        let mut pass_precision = self.observed_native_precision;
        let rate = f64::from(wire::SAMPLE_RATE);

        let active = &mut self.worker;
        let faulted = &mut self.faulted_or_cancelled;
        let suppressed = &mut self.suppressed;
        let untimed_windows = &mut self.untimed_windows;

        let mut recognition = recognize_planned_windows_with_spacing(
            pcm_16k_mono,
            &windows,
            wire::SAMPLE_RATE,
            seam_spacing,
            |_, _, window_pcm| {
                if checkpoint().is_err() {
                    *faulted = true;
                    return Err(PassError::Fatal(AdditionalRecognizeError::Cancelled));
                }
                let mut decoded = active
                    .decode(window_pcm, &|| checkpoint().is_err())
                    .map_err(|err| {
                        *faulted = true;
                        PassError::Fatal(err)
                    })?;
                // The decoder's runaway guard discards a whole window. One retry on the same
                // window minus its last half second usually escapes the repetition, and
                // keeps every word offset valid in the original window.
                if decoded.payload.suppression == Some(wire::Suppression::Runaway)
                    && window_pcm.len() >= RUNAWAY_TAIL_TRIM_SAMPLES + RUNAWAY_RETRY_MIN_SAMPLES
                {
                    if checkpoint().is_err() {
                        *faulted = true;
                        return Err(PassError::Fatal(AdditionalRecognizeError::Cancelled));
                    }
                    let trimmed = &window_pcm[..window_pcm.len() - RUNAWAY_TAIL_TRIM_SAMPLES];
                    decoded = active
                        .decode(trimmed, &|| checkpoint().is_err())
                        .map_err(|err| {
                            *faulted = true;
                            PassError::Fatal(err)
                        })?;
                    suppressed.runaway += 1;
                    if !decoded.payload.fragments.is_empty() {
                        suppressed.runaway_recovered += 1;
                    }
                } else {
                    suppressed.note(decoded.payload.suppression);
                }
                let payload = decoded.payload;
                if coreml && payload.precision == wire::NativePrecision::WindowOnly {
                    // Kept as one `segment` span beside the timed words around it.
                    *untimed_windows |= !payload.fragments.is_empty();
                } else if !payload.fragments.is_empty() {
                    let win_timing = timing_precision_from_native(payload.precision);
                    if require_window_only && payload.precision != wire::NativePrecision::WindowOnly
                    {
                        *faulted = true;
                        return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                            reason: "speech_worker_precision_mismatch",
                            detail: "speech_worker_precision_mismatch".to_owned(),
                        }));
                    }
                    if win_timing != expected_precision
                        && (!allow_window_only_downgrade
                            || payload.precision != wire::NativePrecision::WindowOnly)
                    {
                        *faulted = true;
                        return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                            reason: "speech_worker_precision_mismatch",
                            detail: "speech_worker_precision_mismatch".to_owned(),
                        }));
                    }
                    if let Some(prev) = pass_precision
                        && prev != payload.precision
                    {
                        *faulted = true;
                        return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                            reason: "speech_worker_precision_mismatch",
                            detail: "speech_worker_precision_mismatch".to_owned(),
                        }));
                    }
                    if allow_window_only_downgrade
                        && allow_window_only_retry
                        && multi_window
                        && overlap_samples > 0
                        && pass_precision.is_none()
                        && payload.precision == wire::NativePrecision::WindowOnly
                    {
                        return Err(PassError::RetryWindowOnlyZeroOverlap);
                    }
                    pass_precision = Some(payload.precision);
                }

                let span_precision = span_precision_from_native(payload.precision);
                let spans: Vec<SpeechSpan> = payload
                    .fragments
                    .into_iter()
                    .map(|frag| SpeechSpan {
                        text: frag.join,
                        start: f64::from(frag.start_sample) / rate,
                        end: f64::from(frag.end_sample) / rate,
                        probability: frag.confidence.map(f64::from),
                        precision: span_precision,
                    })
                    .collect();
                Ok(Recognition {
                    spans,
                    text: payload.text,
                })
            },
        )?;

        // Adjacent windows can disagree on a boundary even when each is ordered.
        if (coreml || pass_precision == Some(wire::NativePrecision::WordInterval))
            && !redistribute_seam_overlaps(&mut recognition.spans)
        {
            *faulted = true;
            return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                reason: "speech_worker_invalid_word_interval",
                detail: "speech_worker_invalid_word_interval".to_owned(),
            }));
        }
        Ok((recognition, pass_precision))
    }
}

impl AdditionalSpeechSession for LiveAdditionalSpeechSession {
    fn recognize_window(
        &mut self,
        pcm_16k_mono: &[f32],
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    ) -> Result<Recognition, AdditionalRecognizeError> {
        if checkpoint().is_err() {
            self.faulted_or_cancelled = true;
            return Err(AdditionalRecognizeError::Cancelled);
        }
        if pcm_16k_mono.is_empty() {
            return Ok(Recognition {
                spans: Vec::new(),
                text: String::new(),
            });
        }

        let initial_overlap = if self.expected_precision == SpeechTimingPrecision::Segment
            || self.observed_native_precision == Some(wire::NativePrecision::WindowOnly)
            || self.max_window_samples <= self.overlap_samples
        {
            0
        } else {
            self.overlap_samples
        };

        let (mut recognition, pass_precision) =
            match self.decode_pass(pcm_16k_mono, initial_overlap, true, false, checkpoint) {
                Ok(pair) => pair,
                Err(PassError::RetryWindowOnlyZeroOverlap) => {
                    match self.decode_pass(pcm_16k_mono, 0, false, true, checkpoint) {
                        Ok(pair) => pair,
                        Err(PassError::Fatal(err)) => return Err(err),
                        Err(PassError::RetryWindowOnlyZeroOverlap) => {
                            self.faulted_or_cancelled = true;
                            return Err(AdditionalRecognizeError::DecodeFailed {
                                reason: "speech_worker_precision_mismatch",
                                detail: "speech_worker_precision_mismatch".to_owned(),
                            });
                        }
                    }
                }
                Err(PassError::Fatal(err)) => return Err(err),
            };

        self.observed_native_precision = pass_precision;

        if !recognition.spans.is_empty() {
            if let Some(prev_ch) = self.last_emitted_char {
                let mut left_buf = [0u8; 4];
                let left_str = prev_ch.encode_utf8(&mut left_buf);
                let spacing = seam_spacing_for_adapter(self.adapter);
                if needs_seam_space(spacing, left_str, &recognition.spans[0].text) {
                    recognition.spans[0].text.insert(0, ' ');
                }
            }
            if let Some(ch) = recognition
                .spans
                .iter()
                .rev()
                .find_map(|s| s.text.chars().next_back())
            {
                self.last_emitted_char = Some(ch);
            }
        }

        Ok(recognition)
    }

    fn model_info(&self) -> ModelInfo {
        ModelInfo {
            model: self.profile_id.clone(),
            device: self.provider.clone(),
            compute_type: self.compute_type.clone(),
        }
    }

    fn provenance(&self) -> AdditionalProvenance {
        let timing_precision = match self.observed_native_precision {
            Some(precision) => timing_precision_from_native(precision),
            None if self.untimed_windows => SpeechTimingPrecision::Segment,
            None => self.expected_precision,
        };
        AdditionalProvenance {
            spoken_tag: self.spoken_tag.clone(),
            timing_precision,
            profile_id: self.profile_id.clone(),
            allows_untimed_windows: self.untimed_windows,
        }
    }

    fn left_windows_empty_on_purpose(&self) -> bool {
        self.suppressed.any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f64, end: f64) -> SpeechSpan {
        SpeechSpan {
            text: text.to_owned(),
            start,
            end,
            probability: None,
            precision: Precision::Word,
        }
    }

    fn bounds(spans: &[SpeechSpan]) -> Vec<(f64, f64)> {
        spans.iter().map(|span| (span.start, span.end)).collect()
    }

    fn assert_strictly_ordered(spans: &[SpeechSpan]) {
        for pair in spans.windows(2) {
            assert!(pair[0].start < pair[0].end && pair[0].end <= pair[1].start);
        }
        assert!(spans.iter().all(|span| span.start < span.end));
    }

    #[test]
    fn clean_seams_are_left_alone() {
        let mut spans = vec![
            word("a", 0.0, 0.5),
            word(" b", 0.5, 0.9),
            word(" c", 1.2, 1.4),
        ];
        assert!(redistribute_seam_overlaps(&mut spans));
        assert_eq!(bounds(&spans), vec![(0.0, 0.5), (0.5, 0.9), (1.2, 1.4)]);
    }

    #[test]
    fn a_word_starting_inside_the_previous_one_starts_where_it_ends() {
        let mut spans = vec![word("a", 0.0, 0.5), word(" b", 0.45, 0.9)];
        assert!(redistribute_seam_overlaps(&mut spans));
        assert_eq!(bounds(&spans), vec![(0.0, 0.5), (0.5, 0.9)]);
    }

    #[test]
    fn a_word_inside_the_previous_one_shares_its_interval() {
        // The left window ran "a" past the seam; the right window put the short "b" inside it.
        let mut spans = vec![
            word("a", 10.0, 10.5),
            word(" b", 10.3, 10.4),
            word(" c", 10.45, 10.8),
        ];
        assert!(redistribute_seam_overlaps(&mut spans));
        assert_strictly_ordered(&spans);
        assert_eq!(spans.len(), 3);
        assert_eq!(bounds(&spans)[..2], [(10.0, 10.3), (10.3, 10.5)]);
        assert_eq!(spans[2].start, 10.5);
    }

    #[test]
    fn a_word_starting_before_the_previous_one_splits_it_at_the_midpoint() {
        let mut spans = vec![word("a", 2.0, 2.4), word(" b", 1.9, 2.2)];
        assert!(redistribute_seam_overlaps(&mut spans));
        assert_strictly_ordered(&spans);
        assert_eq!(bounds(&spans), vec![(2.0, 2.2), (2.2, 2.4)]);
    }

    #[test]
    fn non_finite_bounds_stay_fatal() {
        let mut spans = vec![word("a", 0.0, f64::NAN), word(" b", 0.5, 0.9)];
        assert!(!redistribute_seam_overlaps(&mut spans));
    }
}
