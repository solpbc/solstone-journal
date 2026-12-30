// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop-only recording-scoped `SPCH` v1 speech recognizer adapter.
//!
//! Spawns one isolated `solstone-speech-worker` subprocess per recording via
//! `solstone-core-speech-wire::SpeechWorkerSession`, reuses it across every
//! retained interval and bounded acoustic window, holds BOTH the model
//! `GenerationLease` and optional `ComponentUseGuard` until strictly after child
//! reap and I/O thread joins, and redacts all host/worker errors to fixed
//! content-free ASCII reason codes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use solstone_core_journal_config::speech_language::{ReleaseCatalog, SpeechTimingPrecision};
use solstone_core_speech_packs as sp;
use solstone_core_speech_wire as wire;
use solstone_core_system::speech_routing::{
    ComponentUseGuard, GenerationLease, HostSpeechComponentInstaller,
    SpeechComponentInstallerAdapter, SpeechComponentPin, SpeechComponentPins,
    host_speech_component_target, map_adapter_kind, map_helper_protocol,
    speech_component_data_root,
};

use crate::TranscribeError;
use crate::acoustic_windows::AcousticWindows;
use crate::additional_recognizer::{
    AdditionalProvenance, AdditionalRecognizeError, AdditionalSessionRequest,
    AdditionalSpeechRecognizer, AdditionalSpeechSession,
};
use crate::speech::{
    ModelInfo, Precision, Recognition, SeamSpacing, SpeechSpan, needs_seam_space,
    recognize_planned_windows_with_spacing,
};

/// Default window overlap (1.5 s at 16 kHz) for word/token-timed adapters.
pub const DEFAULT_OVERLAP_SAMPLES: usize = 24_000;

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
        } => AdditionalRecognizeError::PrerequisiteUnavailable {
            reason: "speech_pack_failed_integrity",
            detail: "speech_pack_failed_integrity".to_owned(),
        },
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

/// Recording-scoped factory opening one verified `SPCH` v1 worker subprocess per recording.
#[derive(Clone)]
pub struct LiveAdditionalSpeechRecognizer {
    data_root: Option<PathBuf>,
    pins: SpeechComponentPins,
    installer: Option<Arc<dyn HostSpeechComponentInstaller>>,
    pack_catalog: sp::SpeechPackCatalog,
    release_catalog: ReleaseCatalog,
    limits: wire::SpeechWorkerLimits,
    num_threads: u16,
    overlap_samples: usize,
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
            pack_catalog,
            release_catalog: ReleaseCatalog::default(),
            limits: wire::SpeechWorkerLimits::default(),
            num_threads: default_num_threads(),
            overlap_samples: DEFAULT_OVERLAP_SAMPLES,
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
            pack_catalog,
            release_catalog,
            limits: wire::SpeechWorkerLimits::default(),
            num_threads: default_num_threads(),
            overlap_samples: DEFAULT_OVERLAP_SAMPLES,
        }
    }

    /// Attach a host component installer so `open_session` acquires and retains a shared
    /// component use lease strictly until after worker exit.
    #[must_use]
    pub fn with_installer(mut self, installer: Arc<dyn HostSpeechComponentInstaller>) -> Self {
        self.installer = Some(installer);
        self
    }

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
        let (Some(pin), Some(data_root)) = (
            self.pins.for_family(&request.lease.generation.family_id),
            self.data_root.as_deref(),
        ) else {
            return Err(prereq_err("speech_pack_failed_runtime"));
        };
        if host_speech_component_target() != Some(pin.manifest().target.as_str()) {
            return Err(prereq_err("speech_pack_failed_runtime"));
        }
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

        let adapter = map_adapter_kind(family.adapter);
        let helper_protocol = map_helper_protocol(family.helper_protocol);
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

        let members = resolve_open_members(family, profile, request.lease)?;

        let expected_precision = self
            .release_catalog
            .offer_for(request.language_tag)
            .map(|entry| entry.timing_precision)
            .unwrap_or(SpeechTimingPrecision::TokenStarts);

        // Acquire optional component use lease BEFORE spawning and hold it alongside
        // `request.lease` inside `SpeechWorkerSession` until strictly after child reap.
        let component_use_guard: Option<ComponentUseGuard> = match &self.installer {
            Some(inst) => inst
                .acquire_use_lease(pin, data_root, Some(Path::new(&generation_dir_utf8)))
                .map_err(|_| prereq_err("speech_pack_failed_runtime"))?,
            None => None,
        };

        // Single-pass component verification: raw-byte manifest SHA-256 check only here,
        // then `open_verified_with_cancel` runs the single full member + disjoint-root check.
        let component_dir = pin
            .verify_manifest_bytes_only(data_root)
            .map_err(|_| prereq_err("speech_pack_failed_runtime"))?;

        let open_req = wire::OpenRequest {
            protocol_version: wire::PROTOCOL_VERSION,
            helper_protocol,
            profile_id: request.profile_id.to_owned(),
            generation_id: Some(request.lease.generation.generation_id.clone()),
            adapter,
            generation_dir: generation_dir_utf8,
            members,
            num_threads: self.num_threads,
            sample_rate: family.sample_rate_hz,
            max_window_samples: family.max_window_samples,
            expected_vocab_size: family.expected_vocab_size,
            expected_subsampling_factor: family.expected_subsampling_factor,
            // Published v1-v3 component binaries enforce deny_unknown_fields on OpenRequest.
            // Keep both optional fields omitted until a newer component manifest is pinned.
            memory_profile: None,
            language_tag: None,
        };

        let paired_lease = (request.lease, component_use_guard);
        let session = wire::SpeechWorkerSession::open_verified_with_cancel(
            &component_dir,
            pin.manifest(),
            open_req,
            paired_lease,
            self.limits,
            &|| false,
        )
        .map_err(|err| map_open_error(&err))?;

        let provider = session.ready().provider.clone();
        let compute_type = format!("{}/{}", helper_protocol.as_str(), adapter.as_str());
        let max_window_samples = session.ready().max_window_samples as usize;

        Ok(Box::new(LiveAdditionalSpeechSession {
            session: Some(session),
            spoken_tag: request.language_tag.to_owned(),
            profile_id: request.profile_id.to_owned(),
            adapter,
            provider,
            compute_type,
            expected_precision,
            observed_native_precision: None,
            max_window_samples,
            overlap_samples: self.overlap_samples,
            last_emitted_char: None,
            faulted_or_cancelled: false,
        }))
    }
}

pub(crate) fn seam_spacing_for_adapter(adapter: wire::AdapterKind) -> SeamSpacing {
    match adapter {
        wire::AdapterKind::SherpaCohereV1 | wire::AdapterKind::SherpaNemoCtcV1 => {
            SeamSpacing::AlwaysSpace
        }
        wire::AdapterKind::SherpaNemoTransducerV1
        | wire::AdapterKind::SherpaZipformerTransducerV1
        | wire::AdapterKind::SherpaOmnilingualCtcV1 => SeamSpacing::MixedLatinWordBoundary,
    }
}

enum PassError {
    RetryWindowOnlyZeroOverlap,
    Fatal(AdditionalRecognizeError),
}

struct LiveAdditionalSpeechSession<'a> {
    session: Option<wire::SpeechWorkerSession<(&'a GenerationLease, Option<ComponentUseGuard>)>>,
    spoken_tag: String,
    profile_id: String,
    adapter: wire::AdapterKind,
    provider: String,
    compute_type: String,
    expected_precision: SpeechTimingPrecision,
    observed_native_precision: Option<wire::NativePrecision>,
    max_window_samples: usize,
    overlap_samples: usize,
    last_emitted_char: Option<char>,
    faulted_or_cancelled: bool,
}

impl Drop for LiveAdditionalSpeechSession<'_> {
    fn drop(&mut self) {
        if let Some(session) = self.session.take() {
            if !self.faulted_or_cancelled && !session.is_terminated() {
                let _ = session.close();
            } else {
                drop(session);
            }
        }
    }
}

impl LiveAdditionalSpeechSession<'_> {
    fn decode_pass(
        &mut self,
        pcm_16k_mono: &[f32],
        overlap_samples: usize,
        allow_window_only_retry: bool,
        require_window_only: bool,
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    ) -> Result<(Recognition, Option<wire::NativePrecision>), PassError> {
        let Some(policy) = AcousticWindows::bounded(self.max_window_samples, overlap_samples)
        else {
            self.faulted_or_cancelled = true;
            return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                reason: "speech_worker_protocol_violation",
                detail: "speech_worker_protocol_violation".to_owned(),
            }));
        };
        let windows = policy.plan(pcm_16k_mono.len());
        let multi_window = windows.len() > 1;
        let seam_spacing = seam_spacing_for_adapter(self.adapter);
        let allow_window_only_downgrade = self.adapter.allows_window_only_downgrade();
        let expected_precision = self.expected_precision;
        let mut pass_precision = self.observed_native_precision;
        let rate = f64::from(wire::SAMPLE_RATE);

        let session = self.session.as_mut().ok_or_else(|| {
            self.faulted_or_cancelled = true;
            PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                reason: "speech_worker_process_exited",
                detail: "speech_worker_process_exited".to_owned(),
            })
        })?;
        let faulted = &mut self.faulted_or_cancelled;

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
                let decoded = session
                    .decode_with_cancel(window_pcm, &|| checkpoint().is_err())
                    .map_err(|err| {
                        *faulted = true;
                        PassError::Fatal(map_decode_error(&err))
                    })?;
                let payload = decoded.payload;
                if !payload.fragments.is_empty() {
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
        if pass_precision == Some(wire::NativePrecision::WordInterval) {
            let mut previous_end = 0.0;
            for span in &mut recognition.spans {
                span.start = span.start.max(previous_end);
                if span.start >= span.end {
                    *faulted = true;
                    return Err(PassError::Fatal(AdditionalRecognizeError::DecodeFailed {
                        reason: "speech_worker_invalid_word_interval",
                        detail: "speech_worker_invalid_word_interval".to_owned(),
                    }));
                }
                previous_end = span.end;
            }
        }
        Ok((recognition, pass_precision))
    }
}

impl AdditionalSpeechSession for LiveAdditionalSpeechSession<'_> {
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
        let timing_precision = self
            .observed_native_precision
            .map(timing_precision_from_native)
            .unwrap_or(self.expected_precision);
        AdditionalProvenance {
            spoken_tag: self.spoken_tag.clone(),
            timing_precision,
            profile_id: self.profile_id.clone(),
        }
    }
}
