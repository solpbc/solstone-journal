// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed wire types and invariant validators for `speech-worker-v1`.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, is_nfc};

use crate::frame::{DEFAULT_MAX_OUTPUT_BYTES, PROTOCOL_VERSION, SAMPLE_RATE};

pub const MIN_THREADS: u16 = 1;
pub const MAX_THREADS: u16 = 64;
pub const MAX_WINDOW_SAMPLES_UPPER_BOUND: u32 = 300 * SAMPLE_RATE;
/// Hard 10-second decode ceiling enforced across protocol, catalog, host, and native FFI
/// for `SherpaOmnilingualCtcV1` (`YeeNyunn/nara-sar` CTC positional/window envelope).
pub const OMNILINGUAL_CTC_MAX_WINDOW_SAMPLES: u32 = 10 * SAMPLE_RATE;
pub const MAX_PROFILE_ID_BYTES: usize = 128;
pub const MAX_MEMBERS: usize = 16;
/// Hosts at or below 8 GiB physical memory default to the low-RAM ORT profile.
pub const LOW_RAM_HOST_THRESHOLD_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Closed allowlist of lowercase ISO language tags supported by Cohere Transcribe 2 Nano.
pub const COHERE_LANGUAGE_TAGS: [&str; 14] = [
    "ar", "de", "el", "en", "es", "fr", "it", "ja", "ko", "nl", "pl", "pt", "vi", "zh",
];

/// Closed enumeration of ONNX Runtime CPU memory profiles for `solstone-speech-worker`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryProfile {
    /// Disable mem pattern and thread spinning while keeping CPU arena and prepacking enabled.
    Balanced,
    /// Additionally disable CPU memory arena and weight prepacking for <= 8 GiB hosts.
    LowRam,
}

impl MemoryProfile {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::LowRam => "low_ram",
        }
    }

    #[must_use]
    pub const fn is_low_ram(self) -> bool {
        matches!(self, Self::LowRam)
    }
}

/// Resolve the effective CPU memory profile from an optional explicit request
/// and the host's detected total physical memory.
///
/// Unknown (`None`) or zero host memory resolves safely to [`MemoryProfile::Balanced`].
#[must_use]
pub const fn resolve_memory_profile(
    requested: Option<MemoryProfile>,
    host_total_bytes: Option<u64>,
) -> MemoryProfile {
    match requested {
        Some(profile) => profile,
        None => match host_total_bytes {
            Some(total) if total > 0 && total <= LOW_RAM_HOST_THRESHOLD_BYTES => {
                MemoryProfile::LowRam
            }
            _ => MemoryProfile::Balanced,
        },
    }
}

/// Whether `tag` is one of the 14 closed lowercase ISO language tags accepted by
/// `AdapterKind::SherpaCohereV1`.
#[must_use]
pub fn is_valid_cohere_language_tag(tag: &str) -> bool {
    COHERE_LANGUAGE_TAGS.contains(&tag)
}

/// Closed enumeration of controlled recognizer adapters.
/// Unknown variants are rejected during deserialization.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AdapterKind {
    /// NeMo EncDec CTC offline model (e.g. IndicConformer-600M INT8 ext-split-2mb).
    SherpaNemoCtcV1,
    /// NeMo EncDec RNNT transducer offline model (e.g. Pathumma ASR RNNT 0.6B).
    SherpaNemoTransducerV1,
    /// Icefall Zipformer2 transducer offline model (e.g. X-ASR-zh-en).
    SherpaZipformerTransducerV1,
    /// Omnilingual raw-waveform CTC offline model (e.g. Nara SAR Burmese).
    SherpaOmnilingualCtcV1,
    SherpaCohereV1,
}

impl AdapterKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SherpaNemoCtcV1 => "sherpa-nemo-ctc-v1",
            Self::SherpaNemoTransducerV1 => "sherpa-nemo-transducer-v1",
            Self::SherpaZipformerTransducerV1 => "sherpa-zipformer-transducer-v1",
            Self::SherpaCohereV1 => "sherpa-cohere-v1",
            Self::SherpaOmnilingualCtcV1 => "sherpa-omnilingual-ctc-v1",
        }
    }

    #[must_use]
    pub const fn is_transducer(self) -> bool {
        matches!(
            self,
            Self::SherpaNemoTransducerV1 | Self::SherpaZipformerTransducerV1
        )
    }

    /// Whether a single-window `WindowOnly` fallback is permitted for this adapter.
    ///
    /// Only legacy `SherpaNemoCtcV1` allows zero-overlap `WindowOnly` downgrade;
    /// transducers and `SherpaOmnilingualCtcV1` fail closed instead of silently
    /// shipping degraded timing precision.
    #[must_use]
    pub const fn allows_window_only_downgrade(self) -> bool {
        matches!(self, Self::SherpaNemoCtcV1)
    }

    /// Hard maximum audio window length in 16 kHz samples enforced for this adapter.
    #[must_use]
    pub const fn max_window_samples_upper_bound(self) -> u32 {
        match self {
            Self::SherpaOmnilingualCtcV1 => OMNILINGUAL_CTC_MAX_WINDOW_SAMPLES,
            Self::SherpaCohereV1 => 30 * SAMPLE_RATE,
            Self::SherpaNemoCtcV1
            | Self::SherpaNemoTransducerV1
            | Self::SherpaZipformerTransducerV1 => MAX_WINDOW_SAMPLES_UPPER_BOUND,
        }
    }
}

/// Closed enumeration of native helper wire protocols.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HelperProtocol {
    SpeechWorkerV1,
}

impl HelperProtocol {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SpeechWorkerV1 => "speech-worker-v1",
        }
    }
}

/// Closed enumeration of flat model member roles inside a leased generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRole {
    Graph,
    EncoderGraph,
    DecoderGraph,
    JoinerGraph,
    ExternalWeights,
    Tokens,
    Alignment,
}

impl ModelRole {
    #[must_use]
    pub const fn is_graph(self) -> bool {
        matches!(
            self,
            Self::Graph | Self::EncoderGraph | Self::DecoderGraph | Self::JoinerGraph
        )
    }
}

/// Native timing granularity actually produced by the adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NativePrecision {
    WordInterval,
    TokenInterval,
    TokenOnset,
    WindowOnly,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelMember {
    pub role: ModelRole,
    /// Single plain filename inside `generation_dir`. No path separators or `..`.
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    pub protocol_version: u16,
    pub helper_protocol: HelperProtocol,
    pub profile_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_id: Option<String>,
    pub adapter: AdapterKind,
    /// Immutable leased model generation directory (absolute UTF-8 path; never executable root).
    pub generation_dir: String,
    pub members: Vec<ModelMember>,
    pub num_threads: u16,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_vocab_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_subsampling_factor: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_profile: Option<MemoryProfile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_tag: Option<String>,
}

impl OpenRequest {
    /// Convert a host filesystem generation path into a validated UTF-8 path string
    /// without lossy replacement.
    pub fn validate_generation_path(path: &Path) -> Result<String, ValidationError> {
        let Some(utf8) = path.to_str() else {
            return Err(ValidationError::new("generation_dir is not valid UTF-8"));
        };
        if utf8.is_empty() || utf8.contains('\0') {
            return Err(ValidationError::new("invalid generation_dir"));
        }
        if !path.is_absolute() {
            return Err(ValidationError::new("generation_dir must be absolute"));
        }
        Ok(utf8.to_owned())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedMemberDigest {
    pub role: ModelRole,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadyResponse {
    pub protocol_version: u16,
    pub helper_protocol: HelperProtocol,
    pub profile_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_id: Option<String>,
    pub adapter: AdapterKind,
    pub worker_version: String,
    pub worker_sha256: String,
    pub sherpa_version: String,
    pub ort_version: String,
    pub ort_sha256: String,
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_profile: Option<MemoryProfile>,
    pub telemetry_disabled: bool,
    pub threads: u16,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    pub max_output_bytes: u32,
    pub member_digests: Vec<VerifiedMemberDigest>,
    pub pid: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodeRequest {
    pub request_id: u64,
    pub profile_id: String,
    pub sample_rate: u32,
    pub samples_len: u32,
    pub audio_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodeResponseHeader {
    pub request_id: u64,
    pub profile_id: String,
    pub audio_sha256: String,
    pub samples_len: u32,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodedFragment {
    /// Verbatim join fragment (adapter owns leading spaces; control tokens stripped).
    pub join: String,
    /// Start offset in integer 16 kHz samples within `[0, samples_len]`.
    pub start_sample: u32,
    /// End offset in integer 16 kHz samples within `[start_sample, samples_len]`.
    /// For `NativePrecision::TokenOnset`, `end_sample == start_sample`.
    pub end_sample: u32,
    /// Optional confidence in `[0.0, 1.0]`. `None` when not emitted by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

/// Why a worker returned an empty window on purpose instead of a transcript.
///
/// Omitted on the wire when `None`, so payloads from published v1–v3 workers, which never
/// send it, read as `None`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Suppression {
    /// The window carried no signal worth decoding.
    Silence,
    /// The decoder started repeating itself and its runaway guard discarded the window.
    Runaway,
    /// The decoder hit its token limit without an end of sequence.
    MaxTokens,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodePayload {
    pub precision: NativePrecision,
    pub text: String,
    pub fragments: Vec<DecodedFragment>,
    /// Set only on an intentionally empty window; always paired with empty text and fragments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppression: Option<Suppression>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseRequest {}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseAck {}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadRequest,
    NotReady,
    AlreadyOpen,
    TooLarge,
    AudioTooLong,
    OutputTooLarge,
    VerificationFailed,
    RuntimeLoadFailed,
    ModelLoadFailed,
    InferenceFailed,
    InvalidOutput,
    InternalError,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<u64>,
    pub code: ErrorCode,
    pub retryable: bool,
    pub message: String,
}

impl ErrorResponse {
    #[must_use]
    pub fn new(
        request_id: Option<u64>,
        code: ErrorCode,
        retryable: bool,
        message: impl Into<String>,
    ) -> Self {
        let mut message = message.into();
        if message.len() > 512 {
            let mut cut = 512;
            while cut > 0 && !message.is_char_boundary(cut) {
                cut -= 1;
            }
            message.truncate(cut);
        }
        Self {
            request_id,
            code,
            retryable,
            message,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationError {
    pub message: String,
}

impl ValidationError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ValidationError {}

#[must_use]
pub fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[must_use]
pub fn is_safe_plain_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && name != "."
        && name != ".."
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.ends_with(' ')
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && !name.contains(':')
        && name.bytes().all(|b| b >= 0x20 && b != 0x7f)
}

#[must_use]
pub fn is_valid_profile_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_PROFILE_ID_BYTES
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub fn validate_open_request(req: &OpenRequest) -> Result<(), ValidationError> {
    if req.protocol_version != PROTOCOL_VERSION {
        return Err(ValidationError::new(format!(
            "unsupported protocol_version {}",
            req.protocol_version
        )));
    }
    if req.helper_protocol != HelperProtocol::SpeechWorkerV1 {
        return Err(ValidationError::new("unsupported helper_protocol"));
    }
    if !is_valid_profile_id(&req.profile_id) {
        return Err(ValidationError::new("invalid profile_id"));
    }
    if let Some(gen_id) = &req.generation_id
        && !is_valid_sha256_hex(gen_id)
    {
        return Err(ValidationError::new("invalid generation_id digest"));
    }
    if req.generation_dir.is_empty() || req.generation_dir.contains('\0') {
        return Err(ValidationError::new("invalid generation_dir"));
    }
    if !Path::new(&req.generation_dir).is_absolute() {
        return Err(ValidationError::new("generation_dir must be absolute"));
    }
    if !(MIN_THREADS..=MAX_THREADS).contains(&req.num_threads) {
        return Err(ValidationError::new(format!(
            "num_threads {} outside {}..={}",
            req.num_threads, MIN_THREADS, MAX_THREADS
        )));
    }
    if req.sample_rate != SAMPLE_RATE {
        return Err(ValidationError::new(format!(
            "sample_rate {} must be {}",
            req.sample_rate, SAMPLE_RATE
        )));
    }
    let max_window_upper = req.adapter.max_window_samples_upper_bound();
    if req.max_window_samples == 0 || req.max_window_samples > max_window_upper {
        return Err(ValidationError::new(format!(
            "max_window_samples {} outside 1..={}",
            req.max_window_samples, max_window_upper
        )));
    }
    if let Some(tag) = req.language_tag.as_deref() {
        if req.adapter != AdapterKind::SherpaCohereV1 {
            return Err(ValidationError::new(
                "language_tag is only supported for sherpa-cohere-v1",
            ));
        }
        if !is_valid_cohere_language_tag(tag) {
            return Err(ValidationError::new("unsupported Cohere language_tag"));
        }
    }
    if req.members.is_empty() || req.members.len() > MAX_MEMBERS {
        return Err(ValidationError::new("invalid member count"));
    }
    let mut seen_lower = BTreeSet::new();
    let mut graph_count = 0usize;
    let mut encoder_count = 0usize;
    let mut decoder_count = 0usize;
    let mut joiner_count = 0usize;
    let mut tokens_count = 0usize;
    let mut alignment_count = 0usize;
    let mut weights_count = 0usize;
    for member in &req.members {
        if !is_safe_plain_filename(&member.filename) {
            return Err(ValidationError::new("unsafe member filename"));
        }
        if member.size_bytes == 0 {
            return Err(ValidationError::new("zero-byte member"));
        }
        if !is_valid_sha256_hex(&member.sha256) {
            return Err(ValidationError::new("invalid member sha256"));
        }
        let lower = member.filename.to_ascii_lowercase();
        if !seen_lower.insert(lower) {
            return Err(ValidationError::new(
                "duplicate or case-colliding member filename",
            ));
        }
        match member.role {
            ModelRole::Graph => graph_count += 1,
            ModelRole::EncoderGraph => encoder_count += 1,
            ModelRole::DecoderGraph => decoder_count += 1,
            ModelRole::JoinerGraph => joiner_count += 1,
            ModelRole::Alignment => alignment_count += 1,
            ModelRole::Tokens => tokens_count += 1,
            ModelRole::ExternalWeights => weights_count += 1,
        }
    }
    if alignment_count != usize::from(req.adapter == AdapterKind::SherpaCohereV1) {
        return Err(ValidationError::new(
            "unexpected alignment vocabulary count",
        ));
    }
    match req.adapter {
        AdapterKind::SherpaCohereV1 => {
            if graph_count != 0
                || encoder_count != 1
                || decoder_count != 1
                || joiner_count != 0
                || tokens_count != 1
                || weights_count != 1
            {
                return Err(ValidationError::new("invalid Cohere member set"));
            }
        }
        AdapterKind::SherpaNemoCtcV1 | AdapterKind::SherpaOmnilingualCtcV1 => {
            if graph_count != 1
                || encoder_count != 0
                || decoder_count != 0
                || joiner_count != 0
                || tokens_count != 1
                || weights_count > 1
            {
                return Err(ValidationError::new(
                    "single-graph CTC adapter requires 1 graph, 1 tokens, and at most 1 external_weights member",
                ));
            }
        }
        AdapterKind::SherpaNemoTransducerV1 | AdapterKind::SherpaZipformerTransducerV1 => {
            if graph_count != 0
                || encoder_count != 1
                || decoder_count != 1
                || joiner_count != 1
                || tokens_count != 1
                || weights_count > 1
            {
                return Err(ValidationError::new(
                    "transducer adapter requires 1 encoder_graph, 1 decoder_graph, 1 joiner_graph, 1 tokens, and at most 1 external_weights member",
                ));
            }
        }
    }
    Ok(())
}

pub fn validate_ready_response(
    req: &OpenRequest,
    ready: &ReadyResponse,
) -> Result<(), ValidationError> {
    validate_ready_response_with_cap(req, ready, DEFAULT_MAX_OUTPUT_BYTES)
}

pub fn validate_ready_response_with_cap(
    req: &OpenRequest,
    ready: &ReadyResponse,
    max_allowed_output_bytes: usize,
) -> Result<(), ValidationError> {
    if ready.protocol_version != PROTOCOL_VERSION {
        return Err(ValidationError::new("ready protocol_version mismatch"));
    }
    if ready.helper_protocol != req.helper_protocol {
        return Err(ValidationError::new("ready helper_protocol mismatch"));
    }
    if ready.profile_id != req.profile_id {
        return Err(ValidationError::new("ready profile_id mismatch"));
    }
    if ready.generation_id != req.generation_id {
        return Err(ValidationError::new("ready generation_id mismatch"));
    }
    if ready.adapter != req.adapter {
        return Err(ValidationError::new("ready adapter mismatch"));
    }
    if ready.provider != "cpu" {
        return Err(ValidationError::new(
            "unexpected execution provider; expected cpu",
        ));
    }
    if let Some(requested) = req.memory_profile
        && ready.memory_profile != Some(requested)
    {
        return Err(ValidationError::new("ready memory_profile mismatch"));
    }
    if !ready.telemetry_disabled {
        return Err(ValidationError::new(
            "worker did not confirm telemetry_disabled",
        ));
    }
    if ready.threads != req.num_threads {
        return Err(ValidationError::new("ready thread count mismatch"));
    }
    if ready.sample_rate != req.sample_rate || ready.max_window_samples != req.max_window_samples {
        return Err(ValidationError::new("ready window/sample-rate mismatch"));
    }
    let cap = max_allowed_output_bytes.min(DEFAULT_MAX_OUTPUT_BYTES);
    if ready.max_output_bytes == 0 || (ready.max_output_bytes as usize) > cap {
        return Err(ValidationError::new("ready max_output_bytes out of bounds"));
    }
    if !is_valid_sha256_hex(&ready.worker_sha256) || !is_valid_sha256_hex(&ready.ort_sha256) {
        return Err(ValidationError::new("invalid worker or runtime sha256"));
    }
    if ready.member_digests.len() != req.members.len() {
        return Err(ValidationError::new("ready member_digests count mismatch"));
    }
    for expected in &req.members {
        let matched = ready.member_digests.iter().any(|actual| {
            actual.role == expected.role
                && actual.filename == expected.filename
                && actual.size_bytes == expected.size_bytes
                && actual.sha256 == expected.sha256
        });
        if !matched {
            return Err(ValidationError::new(
                "ready response missing or mismatched member digest",
            ));
        }
    }
    Ok(())
}

/// Maximum plausible fragments for a decoded audio window.
/// Even at 10 ms frame shift, 100 tokens/sec + small margin is well above any CTC/transducer output.
#[must_use]
pub fn max_fragments_for_window(samples_len: u32) -> usize {
    (samples_len as usize / 64).saturating_add(64)
}

pub fn validate_decode_payload(
    payload: &DecodePayload,
    samples_len: u32,
) -> Result<(), ValidationError> {
    let max_frags = max_fragments_for_window(samples_len);
    if payload.fragments.len() > max_frags {
        return Err(ValidationError::new(format!(
            "fragment count {} exceeds bound {max_frags}",
            payload.fragments.len()
        )));
    }
    if payload.suppression.is_some() && (!payload.text.is_empty() || !payload.fragments.is_empty())
    {
        return Err(ValidationError::new(
            "a suppressed decode must carry empty text and no fragments",
        ));
    }
    if payload.text.trim().is_empty() {
        if !payload.text.is_empty() {
            return Err(ValidationError::new(
                "empty decode text must not contain untrimmed whitespace",
            ));
        }
        if !payload.fragments.is_empty() {
            return Err(ValidationError::new(
                "empty text must not carry non-empty fragments",
            ));
        }
        return Ok(());
    }
    if payload.text != payload.text.trim() {
        return Err(ValidationError::new("decode payload text must be trimmed"));
    }
    if !is_nfc(&payload.text) {
        return Err(ValidationError::new(
            "decode payload text must be Unicode NFC",
        ));
    }
    if payload.fragments.is_empty() {
        return Err(ValidationError::new(
            "non-empty text must carry at least one fragment",
        ));
    }
    if payload.precision == NativePrecision::WindowOnly {
        if payload.fragments.len() != 1 {
            return Err(ValidationError::new(
                "window_only non-empty decode must carry exactly one fragment",
            ));
        }
        let frag = &payload.fragments[0];
        if frag.start_sample != 0 || frag.end_sample != samples_len {
            return Err(ValidationError::new(
                "window_only fragment must cover [0, samples_len]",
            ));
        }
    }
    let mut prev_end = 0u32;
    let mut prev_start = 0u32;
    let mut joined = String::new();
    for (idx, frag) in payload.fragments.iter().enumerate() {
        if frag.join.trim().is_empty() {
            return Err(ValidationError::new(format!(
                "blank or whitespace-only fragment join at index {idx}"
            )));
        }
        if payload.precision == NativePrecision::WordInterval
            && (frag.start_sample < prev_end || frag.start_sample == frag.end_sample)
        {
            return Err(ValidationError::new("empty or overlapping word interval"));
        }
        prev_end = frag.end_sample;
        if frag.start_sample > frag.end_sample {
            return Err(ValidationError::new(format!(
                "inverted fragment interval at index {idx}: {}..{}",
                frag.start_sample, frag.end_sample
            )));
        }
        if frag.end_sample > samples_len {
            return Err(ValidationError::new(format!(
                "fragment end {} exceeds samples_len {samples_len} at index {idx}",
                frag.end_sample
            )));
        }
        if idx > 0 && frag.start_sample < prev_start {
            return Err(ValidationError::new(format!(
                "non-monotonic fragment start at index {idx}: {} < {prev_start}",
                frag.start_sample
            )));
        }
        if payload.precision == NativePrecision::TokenOnset && frag.end_sample != frag.start_sample
        {
            return Err(ValidationError::new(format!(
                "token_onset fragment at index {idx} must have equal start and end"
            )));
        }
        if let Some(conf) = frag.confidence
            && (!conf.is_finite() || !(0.0..=1.0).contains(&conf))
        {
            return Err(ValidationError::new(format!(
                "out-of-range confidence at index {idx}"
            )));
        }
        joined.push_str(&frag.join);
        prev_start = frag.start_sample;
    }
    if !is_nfc(&joined) {
        return Err(ValidationError::new(
            "concatenated decode fragments must be Unicode NFC",
        ));
    }
    let reconstructed: String = joined.trim().nfc().collect();
    if reconstructed != payload.text {
        return Err(ValidationError::new(
            "decode payload text does not reconstruct from fragments",
        ));
    }
    Ok(())
}
