// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Core ML open/ready contract and session client for a bundled macOS helper.
//!
//! The helper speaks the same `SPCH` v1 frames as `solstone-speech-worker` and
//! shares its decode, close and error types. Only the open and ready headers
//! differ: a Core ML model is a set of nested compiled `.mlmodelc` files rather
//! than flat ONNX members, it runs on Core ML instead of ONNX Runtime, and the
//! helper ships inside the app bundle rather than as a downloaded component.
//!
//! The helper is launched with zero arguments, `cwd` set to the model
//! directory and a cleared environment that keeps only `HOME`: Core ML keeps
//! the compiled Neural Engine plan for each model under the user's
//! `~/Library/Caches`, and without `HOME` every launch would compile again.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::client::{
    CloseStats, DecodeResult, LiveHandles, SpeechWorkerError, SpeechWorkerLimits, close_live,
    decode_on_live, exchange_open, install_output_cap, spawn_io_threads,
};
use crate::frame::{DEFAULT_MAX_OUTPUT_BYTES, PROTOCOL_VERSION, SAMPLE_RATE};
use crate::protocol::{
    ValidationError, is_safe_plain_filename, is_valid_cohere_language_tag, is_valid_profile_id,
    is_valid_sha256_hex,
};

/// Longest window a Core ML Cohere decode may receive: 20 s keeps dense
/// speech well under the model's 251-token per-window decode budget.
pub const COREML_MAX_WINDOW_SAMPLES: u32 = 20 * SAMPLE_RATE;
/// Most members a Core ML model set may list.
pub const COREML_MAX_MEMBERS: usize = 64;
/// Deepest relative member path, in segments.
pub const COREML_MAX_PATH_DEPTH: usize = 4;
/// Shortest startup budget: the first load on a Mac compiles the Neural
/// Engine plan, which took 14 to 15 s on an M5 Pro and 33 to 37 s on an 8 GB M1.
pub const COREML_MIN_STARTUP_TIMEOUT: Duration = Duration::from_secs(120);
/// Execution provider a Core ML helper reports.
pub const COREML_PROVIDER: &str = "coreml";

/// Closed enumeration of Core ML recognizer adapters.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoreMlAdapter {
    /// Cohere Transcribe 2 Nano through FluidAudio's Core ML pipeline.
    FluidaudioCohereV1,
}

/// Closed enumeration of the decoder exports a helper may load.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreMlDecoderVariant {
    /// INT8 cache-external decoder with precomputed cross-attention K/V.
    V5int8,
}

/// Core ML compute-unit placement reported by the helper.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreMlComputeUnits {
    CpuOnly,
    CpuAndGpu,
    CpuAndNeuralEngine,
    All,
}

/// One file of a Core ML model set, relative to `model_dir`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreMlMember {
    /// `/`-separated relative path; every segment is a safe plain filename.
    pub path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreMlOpenRequest {
    pub protocol_version: u16,
    pub adapter: CoreMlAdapter,
    pub profile_id: String,
    /// Absolute UTF-8 path of the directory holding every member.
    pub model_dir: String,
    /// Upstream model repository revision (40 lowercase hex digits).
    pub model_revision: String,
    pub decoder_variant: CoreMlDecoderVariant,
    pub members: Vec<CoreMlMember>,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    /// Spoken language, one of [`crate::COHERE_LANGUAGE_TAGS`].
    pub language_tag: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreMlReadyResponse {
    pub protocol_version: u16,
    pub adapter: CoreMlAdapter,
    pub profile_id: String,
    pub model_revision: String,
    pub decoder_variant: CoreMlDecoderVariant,
    pub worker_version: String,
    pub fluidaudio_version: String,
    pub provider: String,
    pub encoder_compute_units: CoreMlComputeUnits,
    pub decoder_compute_units: CoreMlComputeUnits,
    pub alignment_compute_units: CoreMlComputeUnits,
    pub cache_length: u32,
    pub language_tag: String,
    pub sample_rate: u32,
    pub max_window_samples: u32,
    pub max_output_bytes: u32,
    pub member_digests: Vec<CoreMlMember>,
    pub pid: u32,
}

/// Whether `path` is a safe relative member path: 1 to
/// [`COREML_MAX_PATH_DEPTH`] `/`-separated safe plain filenames.
#[must_use]
pub fn is_safe_relative_member_path(path: &str) -> bool {
    if path.is_empty() || path.len() > 1024 {
        return false;
    }
    let mut depth = 0usize;
    for segment in path.split('/') {
        depth += 1;
        if depth > COREML_MAX_PATH_DEPTH || !is_safe_plain_filename(segment) {
            return false;
        }
    }
    true
}

fn is_valid_revision(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn validate_members(members: &[CoreMlMember]) -> Result<(), ValidationError> {
    if members.is_empty() || members.len() > COREML_MAX_MEMBERS {
        return Err(ValidationError::new("invalid member count"));
    }
    let mut files = BTreeSet::new();
    for member in members {
        if !is_safe_relative_member_path(&member.path) {
            return Err(ValidationError::new("unsafe member path"));
        }
        if member.size_bytes == 0 {
            return Err(ValidationError::new("zero-byte member"));
        }
        if !is_valid_sha256_hex(&member.sha256) {
            return Err(ValidationError::new("invalid member sha256"));
        }
        if !files.insert(member.path.to_ascii_lowercase()) {
            return Err(ValidationError::new(
                "duplicate or case-colliding member path",
            ));
        }
    }
    // A member file can't also be a directory another member lives under.
    for path in &files {
        let mut prefix = String::new();
        for segment in path.split('/') {
            if !prefix.is_empty() && files.contains(&prefix) {
                return Err(ValidationError::new("member path is also a directory"));
            }
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(segment);
        }
    }
    Ok(())
}

pub fn validate_coreml_open_request(req: &CoreMlOpenRequest) -> Result<(), ValidationError> {
    if req.protocol_version != PROTOCOL_VERSION {
        return Err(ValidationError::new("unsupported protocol_version"));
    }
    if !is_valid_profile_id(&req.profile_id) {
        return Err(ValidationError::new("invalid profile_id"));
    }
    if req.model_dir.is_empty() || req.model_dir.contains('\0') {
        return Err(ValidationError::new("invalid model_dir"));
    }
    if !Path::new(&req.model_dir).is_absolute() {
        return Err(ValidationError::new("model_dir must be absolute"));
    }
    if !is_valid_revision(&req.model_revision) {
        return Err(ValidationError::new("invalid model_revision"));
    }
    if req.sample_rate != SAMPLE_RATE {
        return Err(ValidationError::new("sample_rate must be 16000"));
    }
    if req.max_window_samples == 0 || req.max_window_samples > COREML_MAX_WINDOW_SAMPLES {
        return Err(ValidationError::new("max_window_samples outside 1..=20 s"));
    }
    if !is_valid_cohere_language_tag(&req.language_tag) {
        return Err(ValidationError::new("unsupported Cohere language_tag"));
    }
    validate_members(&req.members)
}

pub fn validate_coreml_ready_response_with_cap(
    req: &CoreMlOpenRequest,
    ready: &CoreMlReadyResponse,
    max_allowed_output_bytes: usize,
) -> Result<(), ValidationError> {
    if ready.protocol_version != PROTOCOL_VERSION
        || ready.adapter != req.adapter
        || ready.profile_id != req.profile_id
        || ready.model_revision != req.model_revision
        || ready.decoder_variant != req.decoder_variant
        || ready.language_tag != req.language_tag
    {
        return Err(ValidationError::new("ready does not echo the open request"));
    }
    if ready.provider != COREML_PROVIDER {
        return Err(ValidationError::new("unexpected execution provider"));
    }
    if ready.alignment_compute_units != CoreMlComputeUnits::CpuOnly {
        return Err(ValidationError::new("alignment must run on cpu_only"));
    }
    if ready.cache_length == 0 {
        return Err(ValidationError::new("invalid cache_length"));
    }
    if ready.sample_rate != req.sample_rate || ready.max_window_samples != req.max_window_samples {
        return Err(ValidationError::new("ready window/sample-rate mismatch"));
    }
    let cap = max_allowed_output_bytes.min(DEFAULT_MAX_OUTPUT_BYTES);
    if ready.max_output_bytes == 0 || (ready.max_output_bytes as usize) > cap {
        return Err(ValidationError::new("ready max_output_bytes out of bounds"));
    }
    if ready.member_digests.len() != req.members.len()
        || !req
            .members
            .iter()
            .all(|expected| ready.member_digests.contains(expected))
    {
        return Err(ValidationError::new(
            "ready member digests differ from the request",
        ));
    }
    Ok(())
}

/// `limits` with the startup timeout raised to [`COREML_MIN_STARTUP_TIMEOUT`]:
/// the first open on a machine compiles the Neural Engine plan.
fn with_startup_floor(limits: SpeechWorkerLimits) -> SpeechWorkerLimits {
    SpeechWorkerLimits {
        startup_timeout: limits.startup_timeout.max(COREML_MIN_STARTUP_TIMEOUT),
        ..limits
    }
}

/// A running Core ML helper on one open model, from `Ready` to `Close`.
///
/// Owns an opaque caller-supplied lease `L` that drops strictly after the
/// helper has exited, as [`crate::SpeechWorkerSession`] does.
pub struct CoreMlWorkerSession<L> {
    live: LiveHandles<L>,
    limits: SpeechWorkerLimits,
    ready: CoreMlReadyResponse,
    next_request_id: u64,
}

impl<L> CoreMlWorkerSession<L> {
    /// Build the isolated launch command for a bundled helper.
    #[must_use]
    pub fn build_command(helper: &Path, model_dir: &Path, home: Option<&Path>) -> Command {
        let mut cmd = Command::new(helper);
        cmd.current_dir(model_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_clear();
        if let Some(home) = home {
            cmd.env("HOME", home);
        }
        cmd
    }

    /// Spawn `helper` with `HOME` preserved and run `Open -> Ready` within
    /// `limits.startup_timeout`, raised to at least
    /// [`COREML_MIN_STARTUP_TIMEOUT`].
    pub fn open(
        helper: &Path,
        open_req: CoreMlOpenRequest,
        lease: L,
        limits: SpeechWorkerLimits,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<Self, SpeechWorkerError> {
        if validate_coreml_open_request(&open_req).is_err() {
            return Err(SpeechWorkerError::ProtocolViolation("invalid_open_request"));
        }
        if !helper.is_absolute() {
            return Err(SpeechWorkerError::InvalidPath("not_absolute"));
        }
        if should_cancel() {
            return Err(SpeechWorkerError::Cancelled("startup"));
        }
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let child = Self::build_command(helper, Path::new(&open_req.model_dir), home.as_deref())
            .spawn()
            .map_err(|_| SpeechWorkerError::SpawnFailed)?;
        Self::from_child(child, open_req, lease, limits, should_cancel)
    }

    /// Attach to an already-spawned helper and run `Open -> Ready`.
    pub fn from_child(
        child: Child,
        open_req: CoreMlOpenRequest,
        lease: L,
        limits: SpeechWorkerLimits,
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<Self, SpeechWorkerError> {
        let limits = with_startup_floor(limits);
        if validate_coreml_open_request(&open_req).is_err() {
            let mut child = child;
            let _ = child.kill();
            let _ = child.wait();
            drop(lease);
            return Err(SpeechWorkerError::ProtocolViolation("invalid_open_request"));
        }
        // Every early return below drops `live`, which stops the helper
        // before its lease goes.
        let live = spawn_io_threads(child, limits, lease)?;
        let resp = exchange_open(&live, &open_req, limits.startup_timeout, should_cancel)?;
        let ready: CoreMlReadyResponse = resp
            .decode_header()
            .map_err(|_| SpeechWorkerError::ProtocolViolation("ready_json_invalid"))?;
        let max_allowed = limits.max_output_bytes.min(DEFAULT_MAX_OUTPUT_BYTES);
        if validate_coreml_ready_response_with_cap(&open_req, &ready, max_allowed).is_err() {
            return Err(SpeechWorkerError::ProtocolViolation("ready_invariant"));
        }
        install_output_cap(&live, &limits, ready.max_output_bytes);
        Ok(Self {
            live,
            limits,
            ready,
            next_request_id: 1,
        })
    }

    #[must_use]
    pub const fn ready(&self) -> &CoreMlReadyResponse {
        &self.ready
    }

    /// The limits in force, with the startup floor applied.
    #[must_use]
    pub const fn limits(&self) -> &SpeechWorkerLimits {
        &self.limits
    }

    #[must_use]
    pub const fn is_terminated(&self) -> bool {
        self.live.is_terminated()
    }

    /// Decode one 16 kHz mono `f32` window of at most `max_window_samples`.
    /// Any failure stops the helper: its state is unknown afterwards.
    pub fn decode_with_cancel(
        &mut self,
        samples: &[f32],
        should_cancel: &dyn Fn() -> bool,
    ) -> Result<DecodeResult, SpeechWorkerError> {
        if self.is_terminated() {
            return Err(SpeechWorkerError::SessionClosed);
        }
        let req_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        let result = decode_on_live(
            &self.live,
            &self.limits,
            &self.ready.profile_id,
            self.ready.max_window_samples,
            req_id,
            samples,
            should_cancel,
        );
        if result.is_err() {
            self.live.terminate();
        }
        result
    }

    /// Close the helper within `shutdown_timeout`, then release the lease.
    pub fn close(mut self) -> Result<CloseStats, SpeechWorkerError> {
        if self.is_terminated() {
            return Err(SpeechWorkerError::SessionClosed);
        }
        close_live(&mut self.live, &self.limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Mutation<T> = Box<dyn Fn(&mut T)>;

    fn sha(fill: char) -> String {
        std::iter::repeat_n(fill, 64).collect()
    }

    fn member(path: &str) -> CoreMlMember {
        CoreMlMember {
            path: path.to_owned(),
            size_bytes: 10,
            sha256: sha('a'),
        }
    }

    fn open_request() -> CoreMlOpenRequest {
        CoreMlOpenRequest {
            protocol_version: PROTOCOL_VERSION,
            adapter: CoreMlAdapter::FluidaudioCohereV1,
            profile_id: "cohere-nano-coreml".to_owned(),
            // Windows does not treat a leading slash as an absolute path.
            model_dir: if cfg!(windows) {
                "C:\\models\\cohere"
            } else {
                "/models/cohere"
            }
            .to_owned(),
            model_revision: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f".to_owned(),
            decoder_variant: CoreMlDecoderVariant::V5int8,
            members: vec![
                member("vocab.json"),
                member("cohere_encoder_v3.mlmodelc/weights/weight.bin"),
            ],
            sample_rate: SAMPLE_RATE,
            max_window_samples: COREML_MAX_WINDOW_SAMPLES,
            language_tag: "ko".to_owned(),
        }
    }

    fn ready_for(req: &CoreMlOpenRequest) -> CoreMlReadyResponse {
        CoreMlReadyResponse {
            protocol_version: PROTOCOL_VERSION,
            adapter: req.adapter,
            profile_id: req.profile_id.clone(),
            model_revision: req.model_revision.clone(),
            decoder_variant: req.decoder_variant,
            worker_version: "1".to_owned(),
            fluidaudio_version: "0.18.8".to_owned(),
            provider: COREML_PROVIDER.to_owned(),
            encoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
            decoder_compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
            alignment_compute_units: CoreMlComputeUnits::CpuOnly,
            cache_length: 256,
            language_tag: req.language_tag.clone(),
            sample_rate: req.sample_rate,
            max_window_samples: req.max_window_samples,
            max_output_bytes: 1024 * 1024,
            member_digests: req.members.iter().rev().cloned().collect(),
            pid: 42,
        }
    }

    #[test]
    fn nested_member_paths_are_bounded_and_safe() {
        assert!(is_safe_relative_member_path("vocab.json"));
        assert!(is_safe_relative_member_path(
            "cohere_alignment_head.mlmodelc/analytics/coremldata.bin"
        ));
        for bad in [
            "",
            "/abs/path",
            "a//b",
            "a/../b",
            "../b",
            "a/./b",
            "a\\b",
            "a/b/",
            "a/b/c/d/e",
            ".hidden/x",
        ] {
            assert!(!is_safe_relative_member_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn open_request_accepts_the_nested_model_set() {
        assert_eq!(validate_coreml_open_request(&open_request()), Ok(()));
    }

    #[test]
    fn open_request_rejects_what_the_helper_must_not_receive() {
        let cases: Vec<(&str, Mutation<CoreMlOpenRequest>)> = vec![
            (
                "window over 20 s",
                Box::new(|r| r.max_window_samples = COREML_MAX_WINDOW_SAMPLES + 1),
            ),
            ("zero window", Box::new(|r| r.max_window_samples = 0)),
            ("language", Box::new(|r| r.language_tag = "xx".to_owned())),
            (
                "relative dir",
                Box::new(|r| r.model_dir = "models".to_owned()),
            ),
            (
                "revision",
                Box::new(|r| r.model_revision = "main".to_owned()),
            ),
            ("rate", Box::new(|r| r.sample_rate = 8_000)),
            ("no members", Box::new(|r| r.members.clear())),
            (
                "too many members",
                Box::new(|r| {
                    r.members = (0..=COREML_MAX_MEMBERS)
                        .map(|i| member(&format!("m{i}")))
                        .collect();
                }),
            ),
            (
                "case collision",
                Box::new(|r| r.members.push(member("VOCAB.json"))),
            ),
            (
                "file is also a directory",
                Box::new(|r| r.members.push(member("vocab.json/inner"))),
            ),
            ("zero bytes", Box::new(|r| r.members[0].size_bytes = 0)),
            ("digest", Box::new(|r| r.members[0].sha256 = "A".repeat(64))),
            (
                "unsafe path",
                Box::new(|r| r.members[0].path = "../x".to_owned()),
            ),
        ];
        for (name, mutate) in cases {
            let mut req = open_request();
            mutate(&mut req);
            assert!(validate_coreml_open_request(&req).is_err(), "{name}");
        }
    }

    #[test]
    fn open_request_rejects_unknown_fields_and_variants() {
        let mut value = serde_json::to_value(open_request()).unwrap();
        value["sliding"] = serde_json::json!(true);
        assert!(serde_json::from_value::<CoreMlOpenRequest>(value).is_err());
        let mut value = serde_json::to_value(open_request()).unwrap();
        value["decoder_variant"] = serde_json::json!("v4");
        assert!(serde_json::from_value::<CoreMlOpenRequest>(value).is_err());
    }

    #[test]
    fn ready_must_echo_and_prove_the_guards() {
        let req = open_request();
        assert_eq!(
            validate_coreml_ready_response_with_cap(
                &req,
                &ready_for(&req),
                DEFAULT_MAX_OUTPUT_BYTES
            ),
            Ok(())
        );
        let cases: Vec<(&str, Mutation<CoreMlReadyResponse>)> = vec![
            (
                "alignment on gpu",
                Box::new(|r| r.alignment_compute_units = CoreMlComputeUnits::CpuAndGpu),
            ),
            ("provider", Box::new(|r| r.provider = "cpu".to_owned())),
            ("language", Box::new(|r| r.language_tag = "en".to_owned())),
            ("revision", Box::new(|r| r.model_revision = "f".repeat(40))),
            ("profile", Box::new(|r| r.profile_id = "other".to_owned())),
            ("window", Box::new(|r| r.max_window_samples -= 1)),
            ("cache", Box::new(|r| r.cache_length = 0)),
            ("output cap", Box::new(|r| r.max_output_bytes = 0)),
            (
                "output over cap",
                Box::new(|r| r.max_output_bytes = u32::MAX),
            ),
            (
                "missing digest",
                Box::new(|r| {
                    r.member_digests.pop();
                }),
            ),
            (
                "wrong digest",
                Box::new(|r| r.member_digests[0].sha256 = sha('b')),
            ),
            (
                "extra digest",
                Box::new(|r| r.member_digests.push(member("extra"))),
            ),
        ];
        for (name, mutate) in cases {
            let mut ready = ready_for(&req);
            mutate(&mut ready);
            assert!(
                validate_coreml_ready_response_with_cap(&req, &ready, DEFAULT_MAX_OUTPUT_BYTES)
                    .is_err(),
                "{name}"
            );
        }
    }

    #[test]
    fn launch_command_keeps_only_home() {
        let cmd = CoreMlWorkerSession::<()>::build_command(
            Path::new("/bin/helper"),
            Path::new("/models"),
            Some(Path::new("/Users/owner")),
        );
        let envs: Vec<_> = cmd.get_envs().collect();
        assert_eq!(
            envs,
            vec![(
                std::ffi::OsStr::new("HOME"),
                Some(std::ffi::OsStr::new("/Users/owner"))
            )]
        );
        assert_eq!(cmd.get_args().count(), 0);
        assert_eq!(cmd.get_current_dir(), Some(Path::new("/models")));
    }

    #[test]
    fn startup_timeout_never_drops_below_the_compile_floor() {
        let short = SpeechWorkerLimits {
            startup_timeout: Duration::from_secs(1),
            ..SpeechWorkerLimits::default()
        };
        assert_eq!(
            with_startup_floor(short).startup_timeout,
            COREML_MIN_STARTUP_TIMEOUT
        );
        let long = SpeechWorkerLimits {
            startup_timeout: Duration::from_secs(600),
            ..short
        };
        assert_eq!(with_startup_floor(long), long);
    }
}
