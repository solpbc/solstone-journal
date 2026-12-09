// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Versioned hosted confidential speech transport (`POST /v2/audio/transcriptions`),
//! compiled measured capability admission, and keep-alive window sessions.
//!
//! All capabilities stay dark (`COMPILED_HOSTED_SPEECH_CAPABILITIES` is empty)
//! until a qualified engine image measurement is admitted to both
//! `PRODUCTION_PCR_SHA256_PINS` and this table.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use getrandom::fill as fill_random;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use solstone_core_journal_config::JournalConfigRead;
use solstone_core_local::{ByoEndpoint, LocalEndpointResolution, resolve_local_endpoint};
use solstone_core_observe_audio::audio_to_wav_bytes;
use solstone_core_spp_ratls::ratls::http::{
    BoundedHttpError, BoundedHttpResponse, recv_bounded_http_response, response_status,
    write_all_retry_interrupted,
};
use solstone_core_spp_ratls::{
    AdmissionClock, AttestationFailureKind, AttestationSession, AttestationState,
    AttestationStateStore, AttestedIo, ChannelAdmission, CompositeVerdict, NvattestEnsureStatus,
    PRODUCTION_PCR_SHA256_PINS, RatlsEndpoint, Trailing, append_bearer_header,
    perform_fresh_reattest_with, send_admission_probe,
};
#[cfg(test)]
pub(crate) use solstone_core_system::speech_routing::COMPILED_HOSTED_SPEECH_CAPABILITIES;
pub(crate) use solstone_core_system::speech_routing::{
    HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES, HOSTED_SPEECH_V2_PROTOCOL, HOSTED_SPEECH_V2_SAMPLE_RATE,
    HostedSpeechCapabilities, HostedSpeechCapability, HostedSpeechCapabilityTuple,
    HostedV2Precision, is_lowercase_hex, is_valid_hosted_capability_tuple,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::TranscribeError;
use crate::backend::confidential::{ConfidentialIoPhase, refuse_confidential_egress};
use crate::speech::{ModelInfo, Precision, Recognition, SpeechSpan};

pub(crate) const PROTOCOL_VERSION: u16 = HOSTED_SPEECH_V2_PROTOCOL;
pub(crate) const V2_TRANSCRIPTIONS_PATH: &str = "/v2/audio/transcriptions";
pub(crate) const MAX_V2_REQUEST_BODY_BYTES: usize = 2 * 1024 * 1024;
pub(crate) const MAX_V2_META_BYTES: usize = 2048;
pub(crate) const MAX_V2_RESPONSE_HEADERS: usize = 16 * 1024;
pub(crate) const MAX_V2_RESPONSE_BODY_BYTES: usize = 4 * 1024 * 1024;
pub(crate) const MAX_V2_FRAGMENTS: usize = 4096;
pub(crate) const MAX_V2_WINDOW_SAMPLES: u32 = HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES;
pub(crate) const CANONICAL_V2_SAMPLE_RATE: u32 = HOSTED_SPEECH_V2_SAMPLE_RATE;

const ATTESTED_CHANNEL_TIMEOUT: Duration = Duration::from_secs(120);
const TRANSCRIBE_V2_TIMEOUT: Duration = Duration::from_secs(30);
const MULTIPART_BOUNDARY_PREFIX: &str = "solstone-confidential-v2-";

const fn precision_to_speech_precision(precision: HostedV2Precision) -> Precision {
    match precision {
        HostedV2Precision::WordInterval => Precision::Word,
        HostedV2Precision::TokenInterval | HostedV2Precision::TokenOnset => Precision::Token,
        HostedV2Precision::WindowOnly => Precision::Segment,
    }
}

pub(crate) fn hosted_v2_model_info() -> ModelInfo {
    ModelInfo {
        model: "confidential".to_owned(),
        device: "confidential".to_owned(),
        compute_type: "remote".to_owned(),
    }
}

pub(crate) fn supports_any_image(
    caps: &HostedSpeechCapabilities,
    language_tag: &str,
    profile_id: &str,
) -> bool {
    let enforced = caps.enforcing_production_pins(PRODUCTION_PCR_SHA256_PINS);
    enforced.has_any_admitted_v2_profile(language_tag, profile_id, PROTOCOL_VERSION)
}

pub(crate) fn admit_verdict(
    caps: &HostedSpeechCapabilities,
    verdict: &CompositeVerdict,
    language_tag: &str,
    profile_id: &str,
) -> Result<HostedSpeechCapability, TranscribeError> {
    if !verdict.verified || verdict.legs != ["cpu", "gpu"] {
        return Err(prerequisite_deferred(
            "hosted_profile_not_attested",
            "the attested channel did not verify both hardware legs",
        ));
    }
    let pcr = verdict.cpu.pcr_sha256.as_str();
    if !is_lowercase_hex(pcr, 64) {
        return Err(prerequisite_deferred(
            "hosted_profile_not_attested",
            "the attested image measurement is malformed",
        ));
    }
    if caps.require_production_pin() && !PRODUCTION_PCR_SHA256_PINS.contains(&pcr) {
        return Err(prerequisite_deferred(
            "hosted_profile_not_attested",
            "the attested image measurement is not an admitted production pin",
        ));
    }
    let enforced = caps.enforcing_production_pins(PRODUCTION_PCR_SHA256_PINS);
    enforced
        .lookup_attested_capability(pcr, language_tag, profile_id, PROTOCOL_VERSION)
        .cloned()
        .ok_or_else(|| {
            prerequisite_deferred(
                "hosted_profile_not_attested",
                "the attested image does not admit the requested hosted speech profile",
            )
        })
}

fn capabilities_match_recording_contract(
    expected: &HostedSpeechCapability,
    actual: &HostedSpeechCapability,
) -> bool {
    expected.sample_rate == actual.sample_rate
        && expected.max_window_samples == actual.max_window_samples
        && expected.overlap_samples == actual.overlap_samples
        && expected.precision == actual.precision
}

fn hex_encode_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn deferred(reason: &'static str, detail: &'static str) -> TranscribeError {
    TranscribeError::ConfidentialDeferred {
        reason: reason.to_owned(),
        detail: crate::TranscribeDetail::from(detail),
    }
}

fn prerequisite_deferred(reason: &'static str, detail: &'static str) -> TranscribeError {
    TranscribeError::SpeechPrerequisiteDeferred {
        reason: reason.to_owned(),
        detail: crate::TranscribeDetail::from(detail),
    }
}

/// Control callbacks shared across session establishment and window requests.
pub(crate) struct HostedV2Control<'a> {
    pub(crate) locale: &'a str,
    pub(crate) observation: Option<&'a solstone_core_brain::BrainObservationSink>,
    pub(crate) checkpoint: &'a dyn Fn() -> Result<(), TranscribeError>,
    pub(crate) service_io: &'a dyn Fn(ConfidentialIoPhase),
}

struct ResponseObservation<'a>(&'a dyn Fn(ConfidentialIoPhase));

impl Drop for ResponseObservation<'_> {
    fn drop(&mut self) {
        (self.0)(ConfidentialIoPhase::ResponseFinished);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DecodedV2Fragment {
    pub(crate) join: String,
    pub(crate) start_sample: u32,
    pub(crate) end_sample: u32,
    pub(crate) confidence: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DecodedV2Window {
    pub(crate) precision: HostedV2Precision,
    pub(crate) text: String,
    pub(crate) fragments: Vec<DecodedV2Fragment>,
}

#[derive(Clone, Debug)]
pub(crate) struct PreparedV2Request {
    pub(crate) request_id: String,
    pub(crate) profile_id: String,
    pub(crate) sample_rate: u32,
    pub(crate) samples_len: u32,
    pub(crate) expected_precision: HostedV2Precision,
    pub(crate) audio_sha256: String,
    pub(crate) boundary: String,
    pub(crate) body: Vec<u8>,
}

fn random_hex_16() -> Result<String, TranscribeError> {
    let mut bytes = [0u8; 16];
    fill_random(&mut bytes).map_err(|_| {
        deferred(
            "hosted_transcribe_unreachable",
            "random entropy unavailable",
        )
    })?;
    Ok(hex_encode_lower(&bytes))
}

fn header_safe_nonempty(value: &str) -> bool {
    !value.is_empty() && !value.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0)
}

pub(crate) fn prepare_v2_window_request(
    pcm_16k_mono: &[f32],
    tuple: &HostedSpeechCapability,
) -> Result<PreparedV2Request, TranscribeError> {
    let request_id = random_hex_16()?;
    let boundary = format!("{MULTIPART_BOUNDARY_PREFIX}{}", random_hex_16()?);
    prepare_v2_window_request_with_ids(pcm_16k_mono, tuple, request_id, boundary)
}

pub(crate) fn prepare_v2_window_request_with_ids(
    pcm_16k_mono: &[f32],
    tuple: &HostedSpeechCapability,
    request_id: String,
    boundary: String,
) -> Result<PreparedV2Request, TranscribeError> {
    if pcm_16k_mono.is_empty() {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 window is empty",
        ));
    }
    if pcm_16k_mono.len() > tuple.max_window_samples as usize {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 window exceeds profile sample bound",
        ));
    }
    if pcm_16k_mono.iter().any(|sample| !sample.is_finite()) {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 window contains non-finite PCM samples",
        ));
    }
    if !is_lowercase_hex(&request_id, 32) || !header_safe_nonempty(&boundary) {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 request identifier or boundary is invalid",
        ));
    }

    let wav = audio_to_wav_bytes(pcm_16k_mono, tuple.sample_rate).map_err(|_| {
        deferred(
            "confidential_audio_encode_failed",
            "failed to encode canonical WAV audio",
        )
    })?;
    if wav.len() < 44 {
        return Err(deferred(
            "confidential_audio_encode_failed",
            "encoded WAV header is truncated",
        ));
    }
    let pcm16le = &wav[44..];
    let audio_sha256 = hex_encode_lower(&Sha256::digest(pcm16le));
    let samples_len = u32::try_from(pcm_16k_mono.len()).map_err(|_| {
        deferred(
            "hosted_transcribe_rejected",
            "speech v2 sample length overflow",
        )
    })?;

    let mut meta_map = Map::new();
    meta_map.insert(
        "protocol_version".to_owned(),
        Value::from(tuple.protocol_version),
    );
    meta_map.insert("request_id".to_owned(), Value::from(request_id.as_str()));
    meta_map.insert(
        "profile_id".to_owned(),
        Value::from(tuple.profile_id.as_str()),
    );
    meta_map.insert("sample_rate".to_owned(), Value::from(tuple.sample_rate));
    meta_map.insert("samples_len".to_owned(), Value::from(samples_len));
    meta_map.insert(
        "expected_precision".to_owned(),
        Value::from(tuple.precision.as_wire_str()),
    );
    meta_map.insert(
        "audio_sha256".to_owned(),
        Value::from(audio_sha256.as_str()),
    );

    let meta_bytes = serde_json::to_vec(&Value::Object(meta_map)).map_err(|_| {
        deferred(
            "hosted_transcribe_rejected",
            "failed to serialize speech v2 metadata",
        )
    })?;
    if meta_bytes.len() > MAX_V2_META_BYTES {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 metadata exceeds size bound",
        ));
    }

    let mut body = Vec::with_capacity(meta_bytes.len() + wav.len() + 256);
    body.extend_from_slice(b"--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(
        b"\r\nContent-Disposition: form-data; name=\"meta\"\r\nContent-Type: application/json\r\n\r\n",
    );
    body.extend_from_slice(&meta_bytes);
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(
        b"\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n",
    );
    body.extend_from_slice(&wav);
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"--\r\n");

    if body.len() > MAX_V2_REQUEST_BODY_BYTES {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 multipart request exceeds size bound",
        ));
    }

    Ok(PreparedV2Request {
        request_id,
        profile_id: tuple.profile_id.clone(),
        sample_rate: tuple.sample_rate,
        samples_len,
        expected_precision: tuple.precision,
        audio_sha256,
        boundary,
        body,
    })
}

pub(crate) fn format_v2_http_head(
    host: &str,
    credential: &str,
    prepared: &PreparedV2Request,
    close_connection: bool,
) -> Result<Vec<u8>, TranscribeError> {
    if !header_safe_nonempty(host) || !header_safe_nonempty(credential) {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "confidential endpoint host or credential contains invalid header characters",
        ));
    }
    let conn = if close_connection {
        "close"
    } else {
        "keep-alive"
    };
    let mut head = format!(
        "POST {V2_TRANSCRIPTIONS_PATH} HTTP/1.1\r\n\
         Host: {host}\r\n\
         Content-Type: multipart/form-data; boundary={}\r\n\
         Content-Length: {}\r\n\
         Connection: {conn}\r\n",
        prepared.boundary,
        prepared.body.len(),
    );
    append_bearer_header(&mut head, Some(credential));
    head.push_str("\r\n");
    Ok(head.into_bytes())
}

fn response_requests_close(headers: &[(Vec<u8>, Vec<u8>)]) -> bool {
    for (name, value) in headers {
        if name.eq_ignore_ascii_case(b"connection") {
            let trimmed = trim_ows(value);
            for token in trimmed.split(|&b| b == b',') {
                if trim_ows(token).eq_ignore_ascii_case(b"close") {
                    return true;
                }
            }
        }
    }
    false
}

fn trim_ows(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t'))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !matches!(b, b' ' | b'\t'))
        .map_or(start, |idx| idx + 1);
    &bytes[start..end]
}

pub(crate) fn parse_v2_response(
    status: u16,
    body: &[u8],
    expected: &PreparedV2Request,
) -> Result<DecodedV2Window, TranscribeError> {
    match status {
        200 => parse_v2_ok_body(body, expected),
        404 => Err(deferred(
            "hosted_v2_route_unavailable",
            "hosted speech v2 route is not enabled on this engine",
        )),
        401 => Err(deferred(
            "confidential_access_ended",
            "confidential processing authorization has ended",
        )),
        400 => Err(classify_v2_400(body)),
        411 | 413 => Err(deferred(
            "hosted_transcribe_rejected",
            "hosted speech v2 request size or framing was rejected",
        )),
        429 | 503 | 504 => Err(deferred(
            "hosted_transcribe_backpressure",
            "hosted speech v2 service is temporarily busy or timed out",
        )),
        _ => Err(deferred(
            "hosted_transcribe_unexpected_status",
            "hosted speech v2 returned an unexpected status",
        )),
    }
}

fn classify_v2_400(body: &[u8]) -> TranscribeError {
    if let Ok(text) = std::str::from_utf8(body)
        && let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(text)
        && let Some(Value::String(reason)) = obj.get("reason")
    {
        return match reason.as_str() {
            "profile_not_supported" => deferred(
                "hosted_profile_unsupported",
                "requested speech profile is not supported by this engine",
            ),
            "protocol_version_unsupported" | "precision_mismatch" | "sample_rate_mismatch" => {
                deferred(
                    "hosted_v2_contract_failed",
                    "hosted speech v2 rejected protocol or profile parameters",
                )
            }
            _ => deferred(
                "hosted_transcribe_rejected",
                "hosted speech v2 rejected the audio request",
            ),
        };
    }
    deferred(
        "hosted_transcribe_rejected",
        "hosted speech v2 rejected the audio request",
    )
}

fn parse_v2_ok_body(
    body: &[u8],
    expected: &PreparedV2Request,
) -> Result<DecodedV2Window, TranscribeError> {
    let contract_err = || {
        deferred(
            "hosted_v2_contract_failed",
            "hosted speech v2 response failed contract verification",
        )
    };
    let text = std::str::from_utf8(body).map_err(|_| contract_err())?;
    let Value::Object(root) = serde_json::from_str::<Value>(text).map_err(|_| contract_err())?
    else {
        return Err(contract_err());
    };
    if root.len() != 9 {
        return Err(contract_err());
    }
    let proto = root
        .get("protocol_version")
        .and_then(Value::as_u64)
        .ok_or_else(contract_err)?;
    if proto != u64::from(PROTOCOL_VERSION) {
        return Err(contract_err());
    }
    let req_id = root
        .get("request_id")
        .and_then(Value::as_str)
        .ok_or_else(contract_err)?;
    if req_id != expected.request_id {
        return Err(contract_err());
    }
    let profile_id = root
        .get("profile_id")
        .and_then(Value::as_str)
        .ok_or_else(contract_err)?;
    if profile_id != expected.profile_id {
        return Err(contract_err());
    }
    let sample_rate = root
        .get("sample_rate")
        .and_then(Value::as_u64)
        .ok_or_else(contract_err)?;
    if sample_rate != u64::from(expected.sample_rate) {
        return Err(contract_err());
    }
    let samples_len = root
        .get("samples_len")
        .and_then(Value::as_u64)
        .ok_or_else(contract_err)?;
    if samples_len != u64::from(expected.samples_len) {
        return Err(contract_err());
    }
    let audio_sha = root
        .get("audio_sha256")
        .and_then(Value::as_str)
        .ok_or_else(contract_err)?;
    if audio_sha != expected.audio_sha256 {
        return Err(contract_err());
    }
    let precision_str = root
        .get("precision")
        .and_then(Value::as_str)
        .ok_or_else(contract_err)?;
    let precision = HostedV2Precision::from_wire_str(precision_str).ok_or_else(contract_err)?;
    if precision != expected.expected_precision {
        return Err(contract_err());
    }
    let transcript_text = root
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(contract_err)?;
    let raw_fragments = root
        .get("fragments")
        .and_then(Value::as_array)
        .ok_or_else(contract_err)?;
    if raw_fragments.len() > MAX_V2_FRAGMENTS {
        return Err(contract_err());
    }

    let mut fragments = Vec::with_capacity(raw_fragments.len());
    let mut joined = String::new();
    let mut previous_start = 0u32;
    for entry in raw_fragments {
        let Value::Object(obj) = entry else {
            return Err(contract_err());
        };
        if obj.len() != 4 {
            return Err(contract_err());
        }
        let join = obj
            .get("join")
            .and_then(Value::as_str)
            .ok_or_else(contract_err)?;
        if join.is_empty() {
            return Err(contract_err());
        }
        let start_u64 = obj
            .get("start_sample")
            .and_then(Value::as_u64)
            .ok_or_else(contract_err)?;
        let end_u64 = obj
            .get("end_sample")
            .and_then(Value::as_u64)
            .ok_or_else(contract_err)?;
        let start_sample = u32::try_from(start_u64).map_err(|_| contract_err())?;
        let end_sample = u32::try_from(end_u64).map_err(|_| contract_err())?;
        if start_sample > end_sample || end_sample > expected.samples_len {
            return Err(contract_err());
        }
        if start_sample < previous_start {
            return Err(contract_err());
        }
        if precision == HostedV2Precision::TokenOnset && start_sample != end_sample {
            return Err(contract_err());
        }
        let confidence = match obj.get("confidence") {
            Some(Value::Null) => None,
            Some(Value::Number(num)) => {
                let value = num.as_f64().ok_or_else(contract_err)?;
                if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                    return Err(contract_err());
                }
                Some(value)
            }
            _ => return Err(contract_err()),
        };
        previous_start = start_sample;
        joined.push_str(join);
        fragments.push(DecodedV2Fragment {
            join: join.to_owned(),
            start_sample,
            end_sample,
            confidence,
        });
    }

    if fragments.is_empty() {
        if !transcript_text.is_empty() {
            return Err(contract_err());
        }
    } else {
        if transcript_text.trim().is_empty() {
            return Err(contract_err());
        }
        if joined.trim() != transcript_text.trim() {
            return Err(contract_err());
        }
    }

    Ok(DecodedV2Window {
        precision,
        text: transcript_text.trim().to_owned(),
        fragments,
    })
}

fn confidential_endpoint(config: &JournalConfigRead) -> Result<ByoEndpoint, TranscribeError> {
    match config.config.as_ref().map(resolve_local_endpoint) {
        Some(LocalEndpointResolution::Byo(endpoint)) if endpoint.is_confidential => Ok(endpoint),
        _ => Err(deferred(
            "confidential_lane_inactive",
            "the confidential lane has no confidential endpoint",
        )),
    }
}

fn deferred_from_attestation(state: &AttestationStateStore, now: SystemTime) -> TranscribeError {
    let reason = attestation_reason(&state.get_attestation_state(), now)
        .unwrap_or("attestation_not_yet_verified");
    deferred(reason, "the confidential attestation channel is not ready")
}

fn attestation_reason(state: &AttestationState, now: SystemTime) -> Option<&'static str> {
    match state.failure.as_ref().map(|failure| failure.kind) {
        Some(AttestationFailureKind::Unreachable) => Some("attestation_unreachable"),
        Some(AttestationFailureKind::Failed) => Some("attestation_failed"),
        None => match state.session.as_ref() {
            None => Some("attestation_not_yet_verified"),
            Some(session) if session.status(now) == "stale" => Some("attestation_stale"),
            Some(_) => None,
        },
    }
}

/// Recording-scoped keep-alive session bound to one attested channel, one
/// verified capability tuple, and live reuse-window checks.
pub(crate) struct HostedV2Session<S, C> {
    host: String,
    credential: String,
    stream: S,
    session: AttestationSession,
    admission: ChannelAdmission,
    tuple: HostedSpeechCapability,
    clock: C,
    timeout: Duration,
    poisoned: bool,
    closed: bool,
}

impl<S: AttestedIo, C: AdmissionClock> HostedV2Session<S, C> {
    pub(crate) fn tuple(&self) -> &HostedSpeechCapability {
        &self.tuple
    }

    pub(crate) fn model_info(&self) -> ModelInfo {
        hosted_v2_model_info()
    }

    pub(crate) fn is_reusable(&self) -> bool {
        !self.poisoned && !self.closed
    }

    pub(crate) fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    pub(crate) fn can_accept_next_window(&self) -> bool {
        if self.poisoned || self.closed {
            return false;
        }
        let now_sys = self.clock.now_system();
        let now_mono = self.clock.now_monotonic();
        self.admission.permits_new_request(now_sys, now_mono)
            && self.session.status(now_sys) == "verified"
    }

    /// Decode one bounded audio window over the attested keep-alive channel.
    pub(crate) fn recognize_window(
        &mut self,
        pcm_16k_mono: &[f32],
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
        service_io: &dyn Fn(ConfidentialIoPhase),
    ) -> Result<Recognition, TranscribeError> {
        let decoded = self.recognize_window_raw(pcm_16k_mono, checkpoint, service_io)?;
        Ok(window_to_recognition(decoded, self.tuple.sample_rate))
    }

    fn recognize_window_raw(
        &mut self,
        pcm_16k_mono: &[f32],
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
        service_io: &dyn Fn(ConfidentialIoPhase),
    ) -> Result<DecodedV2Window, TranscribeError> {
        checkpoint()?;
        if self.poisoned || self.closed {
            return Err(deferred(
                "hosted_transcribe_unreachable",
                "attested speech v2 channel is closed; fresh attestation required",
            ));
        }
        let now_sys = self.clock.now_system();
        let now_mono = self.clock.now_monotonic();
        if !self.admission.permits_new_request(now_sys, now_mono)
            || self.session.status(now_sys) != "verified"
        {
            self.closed = true;
            return Err(deferred(
                "attestation_stale",
                "attested speech v2 channel window expired; fresh attestation required",
            ));
        }

        let prepared = prepare_v2_window_request(pcm_16k_mono, &self.tuple)?;
        let head = format_v2_http_head(&self.host, &self.credential, &prepared, false)?;

        // Mark poisoned before touching the wire; clear only after a clean 200 + Trailing::None.
        self.poisoned = true;

        let (response, trailing) = self.send_and_recv(&head, &prepared.body, service_io)?;

        let status = response_status(&response.status_line).map_err(|_| {
            deferred(
                "hosted_v2_contract_failed",
                "hosted speech v2 returned an invalid HTTP status line",
            )
        })?;
        let peer_wants_close = response_requests_close(&response.headers);

        let decoded = parse_v2_response(status, &response.body, &prepared)?;

        match trailing {
            Ok(Trailing::Surplus) => {
                return Err(deferred(
                    "hosted_v2_contract_failed",
                    "hosted speech v2 returned surplus bytes after response body",
                ));
            }
            Ok(Trailing::None) => {
                self.poisoned = false;
                if peer_wants_close {
                    self.closed = true;
                }
            }
            Ok(Trailing::Eof) => {
                // Complete 200 OK followed by clean EOF: keep this window result,
                // never reuse this stream (caller may establish a fresh attested session).
                self.poisoned = false;
                self.closed = true;
            }
            Err(_) => {
                // Transport or TLS alert/record failure during post-body peek: fail closed
                // and keep the stream poisoned so no transcript is published and no reopen runs.
                self.closed = true;
                return Err(deferred(
                    "hosted_transcribe_unreachable",
                    "hosted speech v2 channel reported a transport or TLS error after response body",
                ));
            }
        }
        Ok(decoded)
    }

    fn send_and_recv(
        &mut self,
        head: &[u8],
        body: &[u8],
        service_io: &dyn Fn(ConfidentialIoPhase),
    ) -> Result<(BoundedHttpResponse, std::io::Result<Trailing>), TranscribeError> {
        let deadline = Instant::now() + self.timeout;
        self.stream
            .set_io_timeout(Some(self.timeout))
            .map_err(|_| {
                deferred(
                    "hosted_transcribe_unreachable",
                    "failed to configure speech v2 socket timeout",
                )
            })?;
        self.stream.set_io_deadline(Some(deadline)).map_err(|_| {
            deferred(
                "hosted_transcribe_unreachable",
                "failed to configure speech v2 socket deadline",
            )
        })?;

        let result = (|| {
            write_all_retry_interrupted(&mut self.stream, head).map_err(|_| {
                deferred(
                    "hosted_transcribe_unreachable",
                    "failed to write speech v2 request headers",
                )
            })?;
            write_all_retry_interrupted(&mut self.stream, body).map_err(|_| {
                deferred(
                    "hosted_transcribe_unreachable",
                    "failed to write speech v2 request body",
                )
            })?;
            let _finish_guard = ResponseObservation(service_io);
            service_io(ConfidentialIoPhase::RequestFlushed);
            let response = recv_bounded_http_response(
                &mut self.stream,
                MAX_V2_RESPONSE_HEADERS,
                MAX_V2_RESPONSE_BODY_BYTES,
            )
            .map_err(map_bounded_http_error)?;
            let trailing = self.stream.trailing_after_body();
            Ok((response, trailing))
        })();

        let _ = self.stream.set_io_deadline(None);
        let _ = self.stream.set_io_timeout(None);
        result
    }

    /// Decode an arbitrarily long retained interval across overlapping windows
    /// in exact integer sample coordinates with grapheme-safe seam splicing.
    pub(crate) fn recognize_retained_audio(
        &mut self,
        pcm_16k_mono: &[f32],
        checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
        service_io: &dyn Fn(ConfidentialIoPhase),
    ) -> Result<Recognition, TranscribeError> {
        checkpoint()?;
        if pcm_16k_mono.is_empty() {
            return Ok(Recognition {
                text: String::new(),
                spans: Vec::new(),
            });
        }
        let plan = plan_integer_windows(
            pcm_16k_mono.len(),
            self.tuple.max_window_samples as usize,
            self.tuple.overlap_samples as usize,
        );
        if plan.len() == 1 {
            return self.recognize_window(pcm_16k_mono, checkpoint, service_io);
        }

        let mut merged_fragments: Vec<(String, usize, usize, Option<f64>)> = Vec::new();
        for window in plan {
            let decoded = self.recognize_window_raw(
                &pcm_16k_mono[window.slice_start..window.slice_end],
                checkpoint,
                service_io,
            )?;
            let clusters = group_atomic_grapheme_clusters(&decoded.fragments, window.slice_start);
            for cluster in clusters {
                let owns = if window.is_last {
                    cluster.base_start >= window.keep_start && cluster.base_start <= window.keep_end
                } else {
                    cluster.base_start >= window.keep_start && cluster.base_start < window.keep_end
                };
                if owns {
                    for frag in cluster.fragments {
                        merged_fragments.push(frag);
                    }
                }
            }
        }

        let sample_rate = f64::from(self.tuple.sample_rate);
        let precision = precision_to_speech_precision(self.tuple.precision);
        let mut text = String::new();
        let mut spans = Vec::with_capacity(merged_fragments.len());
        for (join, start_abs, end_abs, confidence) in merged_fragments {
            text.push_str(&join);
            spans.push(SpeechSpan {
                text: join,
                start: start_abs as f64 / sample_rate,
                end: end_abs as f64 / sample_rate,
                probability: confidence,
                precision,
            });
        }
        Ok(Recognition {
            text: text.trim().to_owned(),
            spans,
        })
    }
}

fn map_bounded_http_error(error: BoundedHttpError) -> TranscribeError {
    match error {
        BoundedHttpError::Transport(_) => deferred(
            "hosted_transcribe_unreachable",
            "speech v2 transport read failed",
        ),
        BoundedHttpError::Protocol(_) => deferred(
            "hosted_v2_contract_failed",
            "speech v2 HTTP response framing violated bounds",
        ),
    }
}

fn window_to_recognition(decoded: DecodedV2Window, sample_rate: u32) -> Recognition {
    let rate = f64::from(sample_rate);
    let precision = precision_to_speech_precision(decoded.precision);
    let spans = decoded
        .fragments
        .into_iter()
        .map(|frag| SpeechSpan {
            text: frag.join,
            start: f64::from(frag.start_sample) / rate,
            end: f64::from(frag.end_sample) / rate,
            probability: frag.confidence,
            precision,
        })
        .collect();
    Recognition {
        text: decoded.text,
        spans,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IntegerWindow {
    slice_start: usize,
    slice_end: usize,
    keep_start: usize,
    keep_end: usize,
    is_last: bool,
}

fn plan_integer_windows(
    total_samples: usize,
    max_window: usize,
    overlap: usize,
) -> Vec<IntegerWindow> {
    if total_samples <= max_window {
        return vec![IntegerWindow {
            slice_start: 0,
            slice_end: total_samples,
            keep_start: 0,
            keep_end: total_samples,
            is_last: true,
        }];
    }
    let stride = max_window - overlap;
    let mut slices = Vec::new();
    let mut start = 0;
    while start < total_samples {
        let end = (start + max_window).min(total_samples);
        slices.push((start, end));
        if end == total_samples {
            break;
        }
        start += stride;
    }

    let mut windows = Vec::with_capacity(slices.len());
    for (idx, &(slice_start, slice_end)) in slices.iter().enumerate() {
        let keep_start = if idx == 0 {
            0
        } else {
            let prev_end = slices[idx - 1].1;
            slice_start + (prev_end - slice_start) / 2
        };
        let is_last = idx + 1 == slices.len();
        let keep_end = if is_last {
            total_samples
        } else {
            let next_start = slices[idx + 1].0;
            next_start + (slice_end - next_start) / 2
        };
        windows.push(IntegerWindow {
            slice_start,
            slice_end,
            keep_start,
            keep_end,
            is_last,
        });
    }
    windows
}

struct AtomicGraphemeCluster {
    base_start: usize,
    fragments: Vec<(String, usize, usize, Option<f64>)>,
}

/// Group consecutive fragments whose concatenation forms an extended grapheme
/// cluster (for example Telugu consonant + vowel/virama combining marks) so
/// seam ownership never splits a cluster across adjacent windows.
fn group_atomic_grapheme_clusters(
    fragments: &[DecodedV2Fragment],
    slice_start: usize,
) -> Vec<AtomicGraphemeCluster> {
    if fragments.is_empty() {
        return Vec::new();
    }
    let mut full = String::new();
    let mut byte_ranges: Vec<(usize, usize)> = Vec::with_capacity(fragments.len());
    for frag in fragments {
        let start = full.len();
        full.push_str(&frag.join);
        byte_ranges.push((start, full.len()));
    }
    let boundaries: BTreeSet<usize> = full.grapheme_indices(true).map(|(idx, _)| idx).collect();

    let mut groups: Vec<AtomicGraphemeCluster> = Vec::new();
    for (idx, frag) in fragments.iter().enumerate() {
        let (byte_start, _) = byte_ranges[idx];
        let abs_start = slice_start + frag.start_sample as usize;
        let abs_end = slice_start + frag.end_sample as usize;
        let starts_new_cluster = idx == 0 || boundaries.contains(&byte_start);
        if starts_new_cluster {
            groups.push(AtomicGraphemeCluster {
                base_start: abs_start,
                fragments: vec![(frag.join.clone(), abs_start, abs_end, frag.confidence)],
            });
        } else if let Some(last) = groups.last_mut() {
            last.fragments
                .push((frag.join.clone(), abs_start, abs_end, frag.confidence));
        }
    }
    groups
}

/// Decode an arbitrarily long retained interval across overlapping integer-sample windows,
/// reusing an open keep-alive session when valid and establishing ONE fresh attested session
/// (repeating pre-channel check, RA-TLS attestation, `admit_verdict`, pre-probe expected-tuple
/// verification, `ChannelAdmission`, and `send_admission_probe`) when no session is open or the
/// prior session closed cleanly / reached cadence expiry.
///
/// Never reopens after a poisoned error and never retries a failed window.
pub(crate) fn recognize_retained_audio_with_reopen<S, C, F>(
    session: &mut Option<HostedV2Session<S, C>>,
    pinned_tuple: &mut Option<HostedSpeechCapability>,
    pcm_16k_mono: &[f32],
    mut open_fresh: F,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    service_io: &dyn Fn(ConfidentialIoPhase),
) -> Result<(Recognition, ModelInfo), TranscribeError>
where
    S: AttestedIo,
    C: AdmissionClock,
    F: FnMut(Option<&HostedSpeechCapability>) -> Result<HostedV2Session<S, C>, TranscribeError>,
{
    checkpoint()?;
    if pcm_16k_mono.is_empty() {
        return Ok((
            Recognition {
                text: String::new(),
                spans: Vec::new(),
            },
            hosted_v2_model_info(),
        ));
    }

    let tuple = ensure_ready_session(session, pinned_tuple, &mut open_fresh)?;
    let plan = plan_integer_windows(
        pcm_16k_mono.len(),
        tuple.max_window_samples as usize,
        tuple.overlap_samples as usize,
    );
    if plan.len() == 1 {
        let active = session.as_mut().expect("session ensured");
        let rec = active.recognize_window(pcm_16k_mono, checkpoint, service_io)?;
        return Ok((rec, active.model_info()));
    }

    let mut merged_fragments: Vec<(String, usize, usize, Option<f64>)> = Vec::new();
    for (idx, window) in plan.into_iter().enumerate() {
        if idx > 0 {
            ensure_ready_session(session, pinned_tuple, &mut open_fresh)?;
        }
        let active = session.as_mut().expect("session ensured");
        let decoded = active.recognize_window_raw(
            &pcm_16k_mono[window.slice_start..window.slice_end],
            checkpoint,
            service_io,
        )?;
        let clusters = group_atomic_grapheme_clusters(&decoded.fragments, window.slice_start);
        for cluster in clusters {
            let owns = if window.is_last {
                cluster.base_start >= window.keep_start && cluster.base_start <= window.keep_end
            } else {
                cluster.base_start >= window.keep_start && cluster.base_start < window.keep_end
            };
            if owns {
                for frag in cluster.fragments {
                    merged_fragments.push(frag);
                }
            }
        }
    }

    let sample_rate = f64::from(tuple.sample_rate);
    let precision = precision_to_speech_precision(tuple.precision);
    let mut text = String::new();
    let mut spans = Vec::with_capacity(merged_fragments.len());
    for (join, start_abs, end_abs, confidence) in merged_fragments {
        text.push_str(&join);
        spans.push(SpeechSpan {
            text: join,
            start: start_abs as f64 / sample_rate,
            end: end_abs as f64 / sample_rate,
            probability: confidence,
            precision,
        });
    }
    Ok((
        Recognition {
            text: text.trim().to_owned(),
            spans,
        },
        hosted_v2_model_info(),
    ))
}

fn ensure_ready_session<S, C, F>(
    session: &mut Option<HostedV2Session<S, C>>,
    pinned_tuple: &mut Option<HostedSpeechCapability>,
    open_fresh: &mut F,
) -> Result<HostedSpeechCapability, TranscribeError>
where
    S: AttestedIo,
    C: AdmissionClock,
    F: FnMut(Option<&HostedSpeechCapability>) -> Result<HostedV2Session<S, C>, TranscribeError>,
{
    if let Some(active) = session.as_ref() {
        if active.is_poisoned() {
            return Err(deferred(
                "hosted_transcribe_unreachable",
                "attested speech v2 channel is poisoned; cannot reopen",
            ));
        }
        if active.can_accept_next_window() {
            return Ok(active.tuple().clone());
        }
        *session = None;
    }

    let fresh = open_fresh(pinned_tuple.as_ref())?;
    let fresh_tuple = fresh.tuple().clone();
    if let Some(expected) = pinned_tuple.as_ref() {
        if !capabilities_match_recording_contract(expected, &fresh_tuple) {
            return Err(prerequisite_deferred(
                "hosted_profile_not_attested",
                "re-attested image speech v2 parameters diverged mid-recording",
            ));
        }
    } else {
        *pinned_tuple = Some(fresh_tuple.clone());
    }
    if !fresh.can_accept_next_window() {
        return Err(deferred(
            "attestation_stale",
            "freshly attested speech v2 channel window is already expired",
        ));
    }
    *session = Some(fresh);
    Ok(fresh_tuple)
}

/// Establish one freshly attested hosted speech v2 session, enforcing:
/// 1. pre-channel compiled capability check (zero egress on dark default),
/// 2. confidential lane + `confidential_audio` opt-in policy + credential,
/// 3. fresh RA-TLS attestation,
/// 4. post-attestation measured PCR capability admission + optional recording-contract
///    match + `ChannelAdmission` strictly BEFORE `clear_transcription_verification`,
///    `send_admission_probe`, and any request body,
/// 5. single entitlement admission probe for the recording session.
#[allow(clippy::too_many_arguments)]
pub(crate) fn open_hosted_v2_session_with<R, E, S, C>(
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    nvattest_dir: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    clock: C,
    readiness: R,
    establish: E,
    control: HostedV2Control<'_>,
) -> Result<HostedV2Session<S, C>, TranscribeError>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    S: AttestedIo,
    C: AdmissionClock,
    E: FnOnce(&RatlsEndpoint, &Path, Duration) -> Result<(CompositeVerdict, S), &'static str>,
{
    open_hosted_v2_session_matching(
        language_tag,
        profile_id,
        journal_path,
        nvattest_dir,
        config,
        state,
        hosted_caps,
        None,
        clock,
        readiness,
        establish,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn open_hosted_v2_session_matching<R, E, S, C>(
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    nvattest_dir: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    expected_tuple: Option<&HostedSpeechCapability>,
    clock: C,
    readiness: R,
    establish: E,
    control: HostedV2Control<'_>,
) -> Result<HostedV2Session<S, C>, TranscribeError>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    S: AttestedIo,
    C: AdmissionClock,
    E: FnOnce(&RatlsEndpoint, &Path, Duration) -> Result<(CompositeVerdict, S), &'static str>,
{
    (control.checkpoint)()?;
    if !supports_any_image(hosted_caps, language_tag, profile_id) {
        return Err(prerequisite_deferred(
            "hosted_language_unavailable",
            "no admitted confidential engine image supports this speech profile",
        ));
    }
    refuse_confidential_egress(
        config,
        "confidential",
        crate::config::confidential_audio_enabled(config),
    )?;
    let endpoint = confidential_endpoint(config)?;
    let Some(credential) = endpoint.credential.filter(|c| header_safe_nonempty(c)) else {
        return Err(deferred(
            "hosted_transcribe_unreachable",
            "the confidential endpoint has no usable credential",
        ));
    };

    let now_before = clock.now_system();
    let mut channel = perform_fresh_reattest_with(
        state,
        &endpoint.base_url,
        nvattest_dir,
        ATTESTED_CHANNEL_TIMEOUT,
        readiness,
        establish,
    )
    .map_err(|failure| {
        if let Some(held_config) = config.config.as_ref() {
            solstone_core_brain::record_confidential_attestation_refusal_observed(
                journal_path,
                held_config,
                failure.reason_code,
                control.observation,
                solstone_core_brain::RuntimeRefusalCaller::Transcription,
                solstone_core_brain::ObservationPhase::TranscriptionReattest,
                None,
            );
        }
        let _ = solstone_core_brain::record_transcription_verification(
            journal_path,
            failure.reason_code,
            &endpoint.base_url,
        );
        deferred_from_attestation(state, now_before)
    })?;

    // Anchor the returned session's cadence timestamps to the caller's AdmissionClock
    // (a no-op under production SystemAdmissionClock, deterministic under FakeClock).
    let session_now = clock.now_system();
    channel.session.started_at = session_now;
    channel.session.tpm_heartbeat_at = session_now;
    channel.session.gpu_reattest_at = session_now;

    (control.checkpoint)()?;
    let tuple = admit_verdict(
        hosted_caps,
        &channel.session.verdict,
        language_tag,
        profile_id,
    )?;
    if let Some(expected) = expected_tuple
        && !capabilities_match_recording_contract(expected, &tuple)
    {
        return Err(prerequisite_deferred(
            "hosted_profile_not_attested",
            "re-attested image speech v2 parameters diverged mid-recording",
        ));
    }
    let admission = ChannelAdmission::admit(
        channel.session.verdict.gpu.status,
        session_now,
        clock.now_monotonic(),
    )
    .map_err(|_| {
        deferred(
            "attestation_failed",
            "attested GPU status window is insufficient for hosted speech",
        )
    })?;

    let _ = solstone_core_brain::clear_transcription_verification(journal_path);

    if let Err(code) = send_admission_probe(
        &mut channel.stream,
        &channel.host,
        Some(credential.as_str()),
        TRANSCRIBE_V2_TIMEOUT,
    ) {
        return Err(deferred(code, "the confidential admission probe failed"));
    }
    (control.checkpoint)()?;

    let _ = control.locale;
    Ok(HostedV2Session {
        host: channel.host,
        credential,
        stream: channel.stream,
        session: channel.session,
        admission,
        tuple,
        clock,
        timeout: TRANSCRIBE_V2_TIMEOUT,
        poisoned: false,
        closed: false,
    })
}

/// Verify compiled capability table invariants (subset of production PCR pins
/// and unique `(image_pcr_sha256, language_tag, profile_id)` keys).
pub(crate) fn verify_compiled_table_invariants(table: &[HostedSpeechCapabilityTuple]) -> bool {
    let mut keys = BTreeSet::new();
    for tuple in table {
        if !is_valid_hosted_capability_tuple(tuple) {
            return false;
        }
        if !PRODUCTION_PCR_SHA256_PINS.contains(&tuple.image_pcr_sha256) {
            return false;
        }
        if !keys.insert((tuple.image_pcr_sha256, tuple.language_tag, tuple.profile_id)) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::io::{self, Read, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use serde_json::{Value, json};
    use solstone_core_journal_config::JournalConfigRead;
    use solstone_core_spp_attest::{
        nvgpu::{GpuStatusAuthorization, claims::GpuAppraisal},
        snp::{CpuAppraisal, CpuTcb, TcbVersion},
    };
    use solstone_core_spp_ratls::{
        AdmissionClock, AttestationStateStore, AttestedIo, CompositeVerdict, NvattestEnsureStatus,
        OFFLINE_STATUS_MIN_REMAINING, OFFLINE_STATUS_REQUEST_WINDOW, PRODUCTION_PCR_SHA256_PINS,
        SESSION_CAP, TPM_HEARTBEAT_INTERVAL, Trailing,
    };

    use super::*;

    const TEST_IMAGE_8_PCR: &str =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const IMAGE_6_PCR: &str = "8391a8217575b2c33f063565a2c60fae9c7b5a7d54c852e4bc4223eac3a6dfb9";
    const TE_PROFILE: &str = "indic-600m-ext2-r1-te";
    const HI_PROFILE: &str = "indic-600m-ext2-r1-hi";
    const GOLDEN_TONE_SHA256: &str =
        "8f3d0f04b99e518c7923f4ffea9f10d1276c162ee70727ebb8a0a6a0bdb653e2";
    const GOLDEN_SILENCE_SHA256: &str =
        "0c92bddb4e96f3ea9ec9f0f64a668255a6c15527ac09f6f119cafde60c7c4a39";

    const TEST_TUPLES: &[HostedSpeechCapabilityTuple] = &[HostedSpeechCapabilityTuple {
        image_pcr_sha256: TEST_IMAGE_8_PCR,
        language_tag: "te",
        profile_id: TE_PROFILE,
        protocol_version: 2,
        sample_rate: 16_000,
        max_window_samples: 240_000,
        overlap_samples: 24_000,
        precision: HostedV2Precision::TokenOnset,
    }];

    #[derive(Clone)]
    struct FakeClock {
        sys: Arc<Mutex<SystemTime>>,
        mono: Arc<Mutex<Instant>>,
    }

    impl FakeClock {
        fn new() -> Self {
            Self {
                sys: Arc::new(Mutex::new(SystemTime::now())),
                mono: Arc::new(Mutex::new(Instant::now())),
            }
        }

        fn advance(&self, delta: Duration) {
            *self.sys.lock().unwrap() += delta;
            *self.mono.lock().unwrap() += delta;
        }
    }

    impl AdmissionClock for FakeClock {
        fn now_system(&self) -> SystemTime {
            *self.sys.lock().unwrap()
        }

        fn now_monotonic(&self) -> Instant {
            *self.mono.lock().unwrap()
        }
    }

    #[derive(Clone)]
    struct ScriptedResponse {
        raw_bytes: Vec<u8>,
        trailing: Trailing,
    }

    struct MockV2Stream {
        responses: VecDeque<ScriptedResponse>,
        current_read: Vec<u8>,
        read_offset: usize,
        last_trailing: Trailing,
        written: Arc<Mutex<Vec<u8>>>,
        written_requests: Arc<Mutex<Vec<Vec<u8>>>>,
        current_write_buf: Vec<u8>,
        fail_write: bool,
    }

    impl MockV2Stream {
        fn new(
            responses: Vec<ScriptedResponse>,
            written: Arc<Mutex<Vec<u8>>>,
            written_requests: Arc<Mutex<Vec<Vec<u8>>>>,
        ) -> Self {
            Self {
                responses: VecDeque::from(responses),
                current_read: Vec::new(),
                read_offset: 0,
                last_trailing: Trailing::None,
                written,
                written_requests,
                current_write_buf: Vec::new(),
                fail_write: false,
            }
        }
    }

    impl Read for MockV2Stream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.read_offset >= self.current_read.len() {
                if let Some(next) = self.responses.pop_front() {
                    if !self.current_write_buf.is_empty() {
                        let req = std::mem::take(&mut self.current_write_buf);
                        self.written_requests.lock().unwrap().push(req);
                    }
                    self.current_read = next.raw_bytes;
                    self.read_offset = 0;
                    self.last_trailing = next.trailing;
                } else {
                    return Ok(0);
                }
            }
            let avail = &self.current_read[self.read_offset..];
            let n = avail.len().min(buf.len());
            buf[..n].copy_from_slice(&avail[..n]);
            self.read_offset += n;
            Ok(n)
        }
    }

    impl Write for MockV2Stream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.fail_write {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "broken pipe"));
            }
            self.written.lock().unwrap().extend_from_slice(buf);
            self.current_write_buf.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.fail_write {
                return Err(io::Error::new(io::ErrorKind::BrokenPipe, "broken pipe"));
            }
            Ok(())
        }
    }

    impl AttestedIo for MockV2Stream {
        fn set_io_timeout(&mut self, _timeout: Option<Duration>) -> io::Result<()> {
            Ok(())
        }

        fn set_io_deadline(&mut self, _deadline: Option<Instant>) -> io::Result<()> {
            Ok(())
        }

        fn trailing_after_body(&mut self) -> io::Result<Trailing> {
            Ok(self.last_trailing)
        }
    }

    type V2Responder = Box<dyn FnMut(usize, &Value) -> ScriptedResponse + Send>;

    /// Dynamic mock stream that parses incoming v2 multipart `meta` JSON and
    /// replies with matching `request_id`/`audio_sha256`/`samples_len`.
    struct EchoingV2Stream {
        probe_done: bool,
        pending_read: Vec<u8>,
        read_offset: usize,
        write_buf: Vec<u8>,
        written: Arc<Mutex<Vec<u8>>>,
        captured_metas: Arc<Mutex<Vec<Value>>>,
        responder: V2Responder,
        call_index: usize,
        last_trailing: Trailing,
        fail_trailing_with: Option<io::ErrorKind>,
    }

    impl EchoingV2Stream {
        fn new(
            written: Arc<Mutex<Vec<u8>>>,
            captured_metas: Arc<Mutex<Vec<Value>>>,
            responder: impl FnMut(usize, &Value) -> ScriptedResponse + Send + 'static,
        ) -> Self {
            Self {
                probe_done: false,
                pending_read: Vec::new(),
                read_offset: 0,
                write_buf: Vec::new(),
                written,
                captured_metas,
                responder: Box::new(responder),
                call_index: 0,
                last_trailing: Trailing::None,
                fail_trailing_with: None,
            }
        }

        fn with_trailing_error(mut self, kind: io::ErrorKind) -> Self {
            self.fail_trailing_with = Some(kind);
            self
        }

        fn maybe_prepare_response(&mut self) {
            if self.read_offset < self.pending_read.len() {
                return;
            }
            if !self.probe_done {
                if self.write_buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    self.write_buf.clear();
                    self.probe_done = true;
                    self.pending_read = http_resp(404, b"{\"error\":\"not found\"}", &[]);
                    self.read_offset = 0;
                    self.last_trailing = Trailing::None;
                }
                return;
            }
            if let Some(split) = self.write_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let head = &self.write_buf[..split];
                let content_len = std::str::from_utf8(head)
                    .unwrap()
                    .lines()
                    .find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        k.eq_ignore_ascii_case("content-length")
                            .then(|| v.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                let body_start = split + 4;
                if self.write_buf.len() >= body_start + content_len {
                    let body = self.write_buf[body_start..body_start + content_len].to_vec();
                    self.write_buf.clear();
                    let meta = extract_meta_json(&body);
                    self.captured_metas.lock().unwrap().push(meta.clone());
                    let idx = self.call_index;
                    self.call_index += 1;
                    let scripted = (self.responder)(idx, &meta);
                    self.pending_read = scripted.raw_bytes;
                    self.read_offset = 0;
                    self.last_trailing = scripted.trailing;
                }
            }
        }
    }

    impl Read for EchoingV2Stream {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.maybe_prepare_response();
            if self.read_offset >= self.pending_read.len() {
                return Ok(0);
            }
            let avail = &self.pending_read[self.read_offset..];
            let n = avail.len().min(buf.len());
            buf[..n].copy_from_slice(&avail[..n]);
            self.read_offset += n;
            Ok(n)
        }
    }

    impl Write for EchoingV2Stream {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.written.lock().unwrap().extend_from_slice(buf);
            self.write_buf.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl AttestedIo for EchoingV2Stream {
        fn set_io_timeout(&mut self, _timeout: Option<Duration>) -> io::Result<()> {
            Ok(())
        }

        fn set_io_deadline(&mut self, _deadline: Option<Instant>) -> io::Result<()> {
            Ok(())
        }

        fn trailing_after_body(&mut self) -> io::Result<Trailing> {
            if let Some(kind) = self.fail_trailing_with
                && self.call_index > 0
            {
                return Err(io::Error::new(kind, "tls_rejected"));
            }
            Ok(self.last_trailing)
        }
    }

    fn extract_meta_json(multipart_body: &[u8]) -> Value {
        let needle = b"Content-Type: application/json\r\n\r\n";
        let start = multipart_body
            .windows(needle.len())
            .position(|w| w == needle)
            .expect("meta part present")
            + needle.len();
        let rest = &multipart_body[start..];
        let end = rest
            .windows(4)
            .position(|w| w == b"\r\n--")
            .expect("meta part terminated");
        serde_json::from_slice(&rest[..end]).expect("valid meta json")
    }

    fn http_resp(status: u16, body: &[u8], extra_headers: &[(&str, &str)]) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 {status} TEST\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (k, v) in extra_headers {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
        out.push_str("\r\n");
        let mut bytes = out.into_bytes();
        bytes.extend_from_slice(body);
        bytes
    }

    fn make_config(value: Value) -> JournalConfigRead {
        JournalConfigRead {
            present: true,
            sha256: None,
            config: value.as_object().cloned(),
        }
    }

    fn active_config() -> JournalConfigRead {
        make_config(json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "https://endpoint",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": {"provider": "local", "model": "served"},
                "local": {
                    "endpoint_url": "https://endpoint",
                    "served_model_id": "served",
                    "credential": "endpoint-credential"
                }
            },
            "transcribe": {"confidential_audio": true}
        }))
    }

    fn make_verdict(pcr: &str, verified: bool, status: GpuStatusAuthorization) -> CompositeVerdict {
        let tcb = TcbVersion {
            boot_loader: None,
            tee: None,
            snp: None,
            microcode: None,
            fmc: None,
        };
        CompositeVerdict {
            verified,
            legs: ["cpu", "gpu"],
            substrate: "test".into(),
            checked_at: UNIX_EPOCH,
            cpu: CpuAppraisal {
                steps: Vec::new(),
                hcla_version: 0,
                report_version: 0,
                cpuid_family: None,
                cpuid_model: None,
                cpuid_step: None,
                tcb: CpuTcb {
                    current: tcb.clone(),
                    reported: tcb.clone(),
                    committed: tcb.clone(),
                    launch: tcb,
                },
                pcr_sha256: pcr.to_owned(),
                host_data_hex: String::new(),
                measurement_hex: String::new(),
                chip_id_hex: String::new(),
            },
            gpu: GpuAppraisal {
                steps: Vec::new(),
                driver_version: String::new(),
                vbios_version: String::new(),
                hwmodel: "H100".into(),
                ueid: String::new(),
                oemid: String::new(),
                eat_nonce: String::new(),
                claims_version: String::new(),
                arch: String::new(),
                envelope_gpu_uuid: String::new(),
                status,
            },
        }
    }

    fn assert_deferred_and_sanitized(
        err: &TranscribeError,
        expected_reason: &str,
        forbidden_substrings: &[&str],
    ) {
        match err {
            TranscribeError::ConfidentialDeferred { reason, .. } => {
                assert_eq!(reason, expected_reason, "unexpected reason: {err}");
            }
            other => panic!("expected ConfidentialDeferred({expected_reason}), got {other:?}"),
        }
        assert_eq!(err.exit_code(), 69);
        let rendered = err.render("en-US");
        let displayed = err.to_string();
        let debugged = format!("{err:?}");
        for text in [&rendered, &displayed, &debugged] {
            for needle in forbidden_substrings {
                assert!(
                    !text.contains(needle),
                    "forbidden substring {needle:?} leaked in {text:?}"
                );
            }
        }
    }

    fn assert_prerequisite_deferred_and_sanitized(
        err: &TranscribeError,
        expected_reason: &str,
        forbidden_substrings: &[&str],
    ) {
        match err {
            TranscribeError::SpeechPrerequisiteDeferred { reason, .. } => {
                assert_eq!(reason, expected_reason, "unexpected reason: {err}");
            }
            other => {
                panic!("expected SpeechPrerequisiteDeferred({expected_reason}), got {other:?}")
            }
        }
        assert_eq!(err.exit_code(), 69);
        let rendered = err.render("en-US");
        let displayed = err.to_string();
        let debugged = format!("{err:?}");
        for text in [&rendered, &displayed, &debugged] {
            for needle in forbidden_substrings {
                assert!(
                    !text.contains(needle),
                    "forbidden substring {needle:?} leaked in {text:?}"
                );
            }
        }
    }

    fn test_caps() -> HostedSpeechCapabilities {
        HostedSpeechCapabilities::from_compiled_tuples(TEST_TUPLES, false)
    }

    fn golden_tone_f32() -> Vec<f32> {
        (0_i32..16_000)
            .map(|i| (((i * 97) % 2000) - 1000) as f32 / 32_768.0)
            .collect()
    }

    #[test]
    fn compiled_production_table_is_dark_and_subset_of_production_pins() {
        assert!(COMPILED_HOSTED_SPEECH_CAPABILITIES.is_empty());
        assert!(verify_compiled_table_invariants(
            COMPILED_HOSTED_SPEECH_CAPABILITIES
        ));
        assert!(!supports_any_image(
            &HostedSpeechCapabilities::production_default(),
            "te",
            TE_PROFILE
        ));

        // Unpinned PCR fails verify_compiled_table_invariants even if tuple is structurally valid
        assert!(!verify_compiled_table_invariants(TEST_TUPLES));

        // A tuple keyed by a real production pin passes; duplicate keys fail
        let real_pin = PRODUCTION_PCR_SHA256_PINS[0];
        let one = [HostedSpeechCapabilityTuple {
            image_pcr_sha256: real_pin,
            ..TEST_TUPLES[0]
        }];
        assert!(verify_compiled_table_invariants(&one));
        let dup = [one[0], one[0]];
        assert!(!verify_compiled_table_invariants(&dup));
    }

    #[test]
    fn malformed_capability_tuples_rejected_both_pre_channel_and_post_attestation() {
        let base = TEST_TUPLES[0];
        let bad_cases = [
            HostedSpeechCapabilityTuple {
                protocol_version: 1,
                ..base
            },
            HostedSpeechCapabilityTuple {
                sample_rate: 24_000,
                ..base
            },
            HostedSpeechCapabilityTuple {
                max_window_samples: 0,
                ..base
            },
            HostedSpeechCapabilityTuple {
                max_window_samples: 240_001,
                ..base
            },
            HostedSpeechCapabilityTuple {
                overlap_samples: 240_000,
                ..base
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: "AAAA",
                ..base
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
                ..base
            },
        ];
        for bad in bad_cases {
            let slice = [bad];
            let caps = HostedSpeechCapabilities::from_compiled_tuples(&slice, false);
            assert!(!supports_any_image(&caps, "te", TE_PROFILE));
            let verdict = make_verdict(
                bad.image_pcr_sha256,
                true,
                GpuStatusAuthorization::OnlineNonce,
            );
            assert!(admit_verdict(&caps, &verdict, "te", TE_PROFILE).is_err());
        }
    }

    #[test]
    fn dark_default_and_disabled_confidential_audio_refuse_before_channel() {
        let store = AttestationStateStore::new();
        let attempts = AtomicUsize::new(0);
        let clock = FakeClock::new();

        // 1. Dark production table -> SpeechPrerequisiteDeferred("hosted_language_unavailable"), 0 channel attempts
        //    (applies to both unknown/additional tags and baseline tags passed directly to v2 transport)
        let dark_caps = HostedSpeechCapabilities::production_default();
        assert!(!supports_any_image(&dark_caps, "en-US", TE_PROFILE));
        for tag in ["xx-canary", "en-US"] {
            let err = open_hosted_v2_session_with(
                tag,
                TE_PROFILE,
                Path::new("/unused"),
                Path::new("/unused"),
                &active_config(),
                &store,
                &dark_caps,
                clock.clone(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                |_, _, _| -> Result<(CompositeVerdict, MockV2Stream), &'static str> {
                    attempts.fetch_add(1, Ordering::SeqCst);
                    panic!("dark table must never establish a channel")
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .err()
            .unwrap();
            assert_prerequisite_deferred_and_sanitized(
                &err,
                "hosted_language_unavailable",
                &[tag, TE_PROFILE, HI_PROFILE],
            );
            assert_eq!(attempts.load(Ordering::SeqCst), 0);
        }

        // 2. transcribe.confidential_audio = false -> confidential_audio_disabled, 0 attempts
        let disabled_cfg = make_config(json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "https://endpoint",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": {"provider": "local", "model": "served"},
                "local": {
                    "endpoint_url": "https://endpoint",
                    "served_model_id": "served",
                    "credential": "endpoint-credential"
                }
            },
            "transcribe": {"confidential_audio": false}
        }));
        let caps = test_caps();
        let err = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &disabled_cfg,
            &store,
            &caps,
            clock,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _| -> Result<(CompositeVerdict, MockV2Stream), &'static str> {
                attempts.fetch_add(1, Ordering::SeqCst);
                panic!("disabled confidential_audio must never establish a channel")
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .err()
        .unwrap();
        assert_deferred_and_sanitized(&err, "confidential_audio_disabled", &[TE_PROFILE]);
        assert_eq!(attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn golden_telugu_and_silence_fixture_parity() {
        let tuple = HostedSpeechCapability::from(TEST_TUPLES[0]);
        let tone = golden_tone_f32();
        let req = prepare_v2_window_request_with_ids(
            &tone,
            &tuple,
            "0123456789abcdef0123456789abcdef".to_owned(),
            "solstone-v2-golden-boundary".to_owned(),
        )
        .unwrap();
        assert_eq!(req.audio_sha256, GOLDEN_TONE_SHA256);
        assert_eq!(req.samples_len, 16_000);

        let golden_resp = json!({
            "protocol_version": 2,
            "request_id": "0123456789abcdef0123456789abcdef",
            "profile_id": TE_PROFILE,
            "sample_rate": 16000,
            "samples_len": 16000,
            "audio_sha256": GOLDEN_TONE_SHA256,
            "precision": "token_onset",
            "text": "ఈ దృశ్యాలు",
            "fragments": [
                {"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null},
                {"join": " ద", "start_sample": 2560, "end_sample": 2560, "confidence": null},
                {"join": "ృ", "start_sample": 3840, "end_sample": 3840, "confidence": null},
                {"join": "శ", "start_sample": 6400, "end_sample": 6400, "confidence": null},
                {"join": "్యా", "start_sample": 8960, "end_sample": 8960, "confidence": null},
                {"join": "లు", "start_sample": 10240, "end_sample": 10240, "confidence": null}
            ]
        });
        let decoded =
            parse_v2_response(200, &serde_json::to_vec(&golden_resp).unwrap(), &req).unwrap();
        assert_eq!(decoded.text, "ఈ దృశ్యాలు");
        assert_eq!(decoded.fragments.len(), 6);
        let rec = window_to_recognition(decoded, 16_000);
        assert_eq!(rec.text, "ఈ దృశ్యాలు");
        assert_eq!(rec.spans[0].precision, Precision::Token);
        assert_eq!(rec.spans[5].start, 10240.0 / 16_000.0);
        assert_eq!(rec.spans[5].end, 10240.0 / 16_000.0);

        // Golden silence fixture
        let silence = vec![0.0f32; 16_000];
        let sil_req = prepare_v2_window_request_with_ids(
            &silence,
            &tuple,
            "fedcba9876543210fedcba9876543210".to_owned(),
            "solstone-v2-golden-boundary".to_owned(),
        )
        .unwrap();
        assert_eq!(sil_req.audio_sha256, GOLDEN_SILENCE_SHA256);
        let sil_resp = json!({
            "protocol_version": 2,
            "request_id": "fedcba9876543210fedcba9876543210",
            "profile_id": TE_PROFILE,
            "sample_rate": 16000,
            "samples_len": 16000,
            "audio_sha256": GOLDEN_SILENCE_SHA256,
            "precision": "token_onset",
            "text": "",
            "fragments": []
        });
        let sil_dec =
            parse_v2_response(200, &serde_json::to_vec(&sil_resp).unwrap(), &sil_req).unwrap();
        assert_eq!(sil_dec.text, "");
        assert!(sil_dec.fragments.is_empty());
    }

    #[test]
    fn test_a_incompatible_attested_channel_writes_zero_bytes_even_with_spoofed_headers() {
        let caps = test_caps();
        for (pcr, verified, bad_legs) in [
            (IMAGE_6_PCR, true, false),
            (TEST_IMAGE_8_PCR, false, false),
            (TEST_IMAGE_8_PCR, true, true),
        ] {
            let written = Arc::new(Mutex::new(Vec::new()));
            let reqs = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let err = open_hosted_v2_session_with(
                "te",
                TE_PROFILE,
                Path::new("/unused"),
                Path::new("/unused"),
                &active_config(),
                &AttestationStateStore::new(),
                &caps,
                FakeClock::new(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _| {
                    let mut v = make_verdict(pcr, verified, GpuStatusAuthorization::OnlineNonce);
                    if bad_legs {
                        v.legs = ["cpu", "none"];
                    }
                    // Even if the mock server would send 200 OK with spoofed X-Sol-Profile headers,
                    // admission MUST abort before writing a single byte!
                    Ok((
                        v,
                        MockV2Stream::new(
                            vec![ScriptedResponse {
                                raw_bytes: http_resp(
                                    200,
                                    b"{}",
                                    &[("X-Sol-Profile", TE_PROFILE), ("X-Sol-Capabilities", "v2")],
                                ),
                                trailing: Trailing::None,
                            }],
                            written_ref,
                            reqs,
                        ),
                    ))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| panic!("incompatible channel must have zero service I/O"),
                },
            )
            .err()
            .unwrap();
            assert_prerequisite_deferred_and_sanitized(
                &err,
                "hosted_profile_not_attested",
                &[TE_PROFILE],
            );
            assert!(
                written.lock().unwrap().is_empty(),
                "zero bytes may be written to an incompatible attested channel"
            );
        }

        // Withdrawn production pin: tuple present, require_production_pin=true -> rejected pre-channel
        let withdrawn_caps = HostedSpeechCapabilities::from_compiled_tuples(TEST_TUPLES, true);
        assert!(!supports_any_image(&withdrawn_caps, "te", TE_PROFILE));
        let withdrawn_err = admit_verdict(
            &withdrawn_caps,
            &make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
            "te",
            TE_PROFILE,
        )
        .unwrap_err();
        assert_prerequisite_deferred_and_sanitized(
            &withdrawn_err,
            "hosted_profile_not_attested",
            &[TE_PROFILE],
        );
    }

    #[test]
    fn test_b_old_gateway_404_and_all_status_mappings_and_parser_negatives() {
        let written = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::new(Mutex::new(Vec::new()));
        let caps = test_caps();
        let mut session = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &caps,
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(written, captured, |_, _| ScriptedResponse {
                        raw_bytes: http_resp(404, b"{\"error\":\"not found\"}", &[]),
                        trailing: Trailing::None,
                    }),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();

        let err = session
            .recognize_window(&[0.0f32; 160], &|| Ok(()), &|_| {})
            .unwrap_err();
        assert_deferred_and_sanitized(&err, "hosted_v2_route_unavailable", &[TE_PROFILE]);
        assert!(!session.is_reusable());

        // Full status mapping + error-string leak assertions
        let tuple = HostedSpeechCapability::from(TEST_TUPLES[0]);
        let req = prepare_v2_window_request(&[0.0f32; 160], &tuple).unwrap();
        let forbidden = [TE_PROFILE, HI_PROFILE, "ఈ", "LEAKED_SERVER_MSG"];
        for (status, body, expected) in [
            (
                404,
                r#"{"error":"LEAKED_SERVER_MSG"}"#,
                "hosted_v2_route_unavailable",
            ),
            (
                401,
                r#"{"error":"LEAKED_SERVER_MSG"}"#,
                "confidential_access_ended",
            ),
            (
                400,
                r#"{"protocol_version":2,"reason":"profile_not_supported","error":"LEAKED_SERVER_MSG indic-600m-ext2-r1-hi"}"#,
                "hosted_profile_unsupported",
            ),
            (
                400,
                r#"{"protocol_version":2,"reason":"protocol_version_unsupported","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_v2_contract_failed",
            ),
            (
                400,
                r#"{"protocol_version":2,"reason":"precision_mismatch","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_v2_contract_failed",
            ),
            (
                400,
                r#"{"protocol_version":2,"reason":"sample_rate_mismatch","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_v2_contract_failed",
            ),
            (
                400,
                r#"{"protocol_version":2,"reason":"audio_digest_mismatch","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_rejected",
            ),
            (
                400,
                "not-json LEAKED_SERVER_MSG",
                "hosted_transcribe_rejected",
            ),
            (
                411,
                r#"{"error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_rejected",
            ),
            (
                413,
                r#"{"error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_rejected",
            ),
            (
                429,
                r#"{"protocol_version":2,"reason":"queue_full","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_backpressure",
            ),
            (
                503,
                r#"{"protocol_version":2,"reason":"not_ready","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_backpressure",
            ),
            (
                504,
                r#"{"protocol_version":2,"reason":"request_timeout","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_backpressure",
            ),
            (
                500,
                r#"{"protocol_version":2,"reason":"inference_failed","error":"LEAKED_SERVER_MSG"}"#,
                "hosted_transcribe_unexpected_status",
            ),
        ] {
            let err = parse_v2_response(status, body.as_bytes(), &req).unwrap_err();
            assert_deferred_and_sanitized(&err, expected, &forbidden);
        }

        // Strict UTF-8 rejection on 200 OK
        let invalid_utf8 = b"{\"text\":\"\xff\xfe\"}";
        assert_deferred_and_sanitized(
            &parse_v2_response(200, invalid_utf8, &req).unwrap_err(),
            "hosted_v2_contract_failed",
            &forbidden,
        );

        // Parser edge negatives
        let base_ok = json!({
            "protocol_version": 2,
            "request_id": req.request_id,
            "profile_id": TE_PROFILE,
            "sample_rate": 16000,
            "samples_len": 160,
            "audio_sha256": req.audio_sha256,
            "precision": "token_onset",
            "text": "ఈ",
            "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
        });
        let mutations: Vec<Value> = vec![
            {
                let mut v = base_ok.clone();
                v["protocol_version"] = json!(1);
                v
            },
            {
                let mut v = base_ok.clone();
                v["request_id"] = json!("0".repeat(32));
                v
            },
            {
                let mut v = base_ok.clone();
                v["profile_id"] = json!(HI_PROFILE);
                v
            },
            {
                let mut v = base_ok.clone();
                v["sample_rate"] = json!(8000);
                v
            },
            {
                let mut v = base_ok.clone();
                v["samples_len"] = json!(161);
                v
            },
            {
                let mut v = base_ok.clone();
                v["audio_sha256"] = json!("0".repeat(64));
                v
            },
            {
                let mut v = base_ok.clone();
                v["precision"] = json!("word_interval");
                v
            },
            {
                let mut v = base_ok.clone();
                v.as_object_mut().unwrap().insert("extra".into(), json!(1));
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] = json!([{"join": " ఈ", "start_sample": 10, "end_sample": 5, "confidence": null}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] = json!([{"join": " ఈ", "start_sample": 0, "end_sample": 10, "confidence": null}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] = json!([{"join": " ఈ", "start_sample": 161, "end_sample": 161, "confidence": null}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] = json!([{"join": " ఈ", "start_sample": 20, "end_sample": 20, "confidence": null}, {"join": " ద", "start_sample": 10, "end_sample": 10, "confidence": null}]);
                v["text"] = json!("ఈ ద");
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] = json!([{"join": " ఈ", "start_sample": 0.0, "end_sample": 0, "confidence": null}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] =
                    json!([{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": -0.1}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["fragments"] =
                    json!([{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": 1.5}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["text"] = json!("");
                v["fragments"] = json!([{"join": "   ", "start_sample": 0, "end_sample": 0, "confidence": null}]);
                v
            },
            {
                let mut v = base_ok.clone();
                v["text"] = json!("wrong");
                v
            },
            {
                let mut v = base_ok.clone();
                let many: Vec<Value> = (0..4097)
                    .map(|_| json!({"join": "a", "start_sample": 0, "end_sample": 0, "confidence": null}))
                    .collect();
                v["text"] = json!("a".repeat(4097));
                v["fragments"] = Value::Array(many);
                v
            },
        ];
        for bad in mutations {
            let err = parse_v2_response(200, &serde_json::to_vec(&bad).unwrap(), &req).unwrap_err();
            assert_deferred_and_sanitized(&err, "hosted_v2_contract_failed", &forbidden);
        }
    }

    #[test]
    fn pre_egress_rejections_and_header_validation() {
        let tuple = HostedSpeechCapability::from(TEST_TUPLES[0]);
        assert!(prepare_v2_window_request(&[], &tuple).is_err());
        assert!(prepare_v2_window_request(&vec![0.0; 240_001], &tuple).is_err());
        assert!(prepare_v2_window_request(&[0.0, f32::NAN, 0.0], &tuple).is_err());
        assert!(prepare_v2_window_request(&[f32::INFINITY], &tuple).is_err());
        assert!(prepare_v2_window_request(&[f32::NEG_INFINITY], &tuple).is_err());

        // Oversize meta (> 2048 B) rejected pre-egress
        let huge_tuple = HostedSpeechCapability {
            profile_id: "p".repeat(2050),
            ..tuple.clone()
        };
        assert!(prepare_v2_window_request(&[0.0; 16], &huge_tuple).is_err());

        let valid_req = prepare_v2_window_request(&[0.0; 16], &tuple).unwrap();
        assert!(format_v2_http_head("bad\r\nhost", "cred", &valid_req, false).is_err());
        assert!(format_v2_http_head("host", "bad\ncred", &valid_req, false).is_err());
        assert!(format_v2_http_head("", "cred", &valid_req, false).is_err());
    }

    #[test]
    fn keep_alive_reuse_enforces_offline_status_cadence_surplus_eof_and_ows_close() {
        // 1. OfflineSignedAge expiry before window 2 writes 0 bytes for window 2
        let clock = FakeClock::new();
        let deadline = clock.now_system() + OFFLINE_STATUS_MIN_REMAINING + Duration::from_secs(60);
        let written = Arc::new(Mutex::new(Vec::new()));
        let written_ref = written.clone();
        let captured = Arc::new(Mutex::new(Vec::new()));
        let mut session = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            clock.clone(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(
                        TEST_IMAGE_8_PCR,
                        true,
                        GpuStatusAuthorization::OfflineSignedAge {
                            deadline,
                            verified_at: UNIX_EPOCH,
                        },
                    ),
                    EchoingV2Stream::new(written_ref, captured, |_, meta| ScriptedResponse {
                        raw_bytes: http_resp(
                            200,
                            &serde_json::to_vec(&json!({
                                "protocol_version": 2,
                                "request_id": meta["request_id"],
                                "profile_id": TE_PROFILE,
                                "sample_rate": 16000,
                                "samples_len": meta["samples_len"],
                                "audio_sha256": meta["audio_sha256"],
                                "precision": "token_onset",
                                "text": "",
                                "fragments": []
                            }))
                            .unwrap(),
                            &[],
                        ),
                        trailing: Trailing::None,
                    }),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();

        assert!(
            session
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .is_ok()
        );
        let bytes_after_w1 = written.lock().unwrap().len();
        clock.advance(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1));
        let err = session
            .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
            .unwrap_err();
        assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
        assert_eq!(written.lock().unwrap().len(), bytes_after_w1);

        // 2. AttestationSession cadence expiry (TPM heartbeat / session cap) before window 2
        let clock2 = FakeClock::new();
        let written2 = Arc::new(Mutex::new(Vec::new()));
        let written2_ref = written2.clone();
        let captured2 = Arc::new(Mutex::new(Vec::new()));
        let mut session2 = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            clock2.clone(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(written2_ref, captured2, |_, meta| ScriptedResponse {
                        raw_bytes: http_resp(
                            200,
                            &serde_json::to_vec(&json!({
                                "protocol_version": 2,
                                "request_id": meta["request_id"],
                                "profile_id": TE_PROFILE,
                                "sample_rate": 16000,
                                "samples_len": meta["samples_len"],
                                "audio_sha256": meta["audio_sha256"],
                                "precision": "token_onset",
                                "text": "",
                                "fragments": []
                            }))
                            .unwrap(),
                            &[],
                        ),
                        trailing: Trailing::None,
                    }),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();
        assert!(
            session2
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .is_ok()
        );
        let len_before = written2.lock().unwrap().len();
        clock2.advance(TPM_HEARTBEAT_INTERVAL.max(SESSION_CAP) + Duration::from_secs(1));
        let err2 = session2
            .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
            .unwrap_err();
        assert_deferred_and_sanitized(&err2, "attestation_stale", &[TE_PROFILE]);
        assert_eq!(written2.lock().unwrap().len(), len_before);

        // 3. Trailing::Surplus -> hosted_v2_contract_failed + poisoned
        let written3 = Arc::new(Mutex::new(Vec::new()));
        let captured3 = Arc::new(Mutex::new(Vec::new()));
        let mut session3 = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(written3, captured3, |_, meta| ScriptedResponse {
                        raw_bytes: http_resp(
                            200,
                            &serde_json::to_vec(&json!({
                                "protocol_version": 2,
                                "request_id": meta["request_id"],
                                "profile_id": TE_PROFILE,
                                "sample_rate": 16000,
                                "samples_len": meta["samples_len"],
                                "audio_sha256": meta["audio_sha256"],
                                "precision": "token_onset",
                                "text": "",
                                "fragments": []
                            }))
                            .unwrap(),
                            &[],
                        ),
                        trailing: Trailing::Surplus,
                    }),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();
        let err3 = session3
            .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
            .unwrap_err();
        assert_deferred_and_sanitized(&err3, "hosted_v2_contract_failed", &[TE_PROFILE]);
        assert!(!session3.is_reusable());

        // 4. OWS-prefixed `Connection:  close` (and Trailing::Eof) succeed on window 1
        //    and block window 2 with 0 bytes written.
        for (trailing, extra_hdrs) in [
            (Trailing::None, vec![("Connection", "  close")]),
            (Trailing::Eof, vec![]),
        ] {
            let written4 = Arc::new(Mutex::new(Vec::new()));
            let written4_ref = written4.clone();
            let captured4 = Arc::new(Mutex::new(Vec::new()));
            let mut session4 = open_hosted_v2_session_with(
                "te",
                TE_PROFILE,
                Path::new("/unused"),
                Path::new("/unused"),
                &active_config(),
                &AttestationStateStore::new(),
                &test_caps(),
                FakeClock::new(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _| {
                    let hdrs = extra_hdrs.clone();
                    Ok((
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                        EchoingV2Stream::new(written4_ref, captured4, move |_, meta| {
                            ScriptedResponse {
                                raw_bytes: http_resp(
                                    200,
                                    &serde_json::to_vec(&json!({
                                        "protocol_version": 2,
                                        "request_id": meta["request_id"],
                                        "profile_id": TE_PROFILE,
                                        "sample_rate": 16000,
                                        "samples_len": meta["samples_len"],
                                        "audio_sha256": meta["audio_sha256"],
                                        "precision": "token_onset",
                                        "text": "",
                                        "fragments": []
                                    }))
                                    .unwrap(),
                                    &hdrs,
                                ),
                                trailing,
                            }
                        }),
                    ))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .unwrap();
            assert!(
                session4
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .is_ok()
            );
            assert!(!session4.is_reusable());
            let after_w1 = written4.lock().unwrap().len();
            let err4 = session4
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .unwrap_err();
            assert_deferred_and_sanitized(&err4, "hosted_transcribe_unreachable", &[TE_PROFILE]);
            assert_eq!(written4.lock().unwrap().len(), after_w1);
        }
    }

    #[test]
    fn multi_window_telugu_grapheme_seam_silence_service_io_and_cancellation() {
        // 1. 25 s (400,000 samples) -> 2 windows on 1 keep-alive channel:
        //    window 0: [0, 240_000), keep [0, 228_000)
        //    window 1: [216_000, 400_000), keep [228_000, 400_000]
        //    Telugu cluster `" ద"` @ 227_840 + `"ృ"` @ 229_120 straddles 228_000!
        //    Atomic grapheme grouping must keep `" దృ"` intact in window 0 without
        //    splitting or duplicating `"ృ"` from window 1!
        let written = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::new(Mutex::new(Vec::new()));
        let captured_ref = captured.clone();
        let phases = Arc::new(Mutex::new(Vec::new()));
        let phases_ref = phases.clone();

        let mut session = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(written, captured_ref, |idx, meta| {
                        let (text, fragments) = if idx == 0 {
                            (
                                "ఈ దృశ్యాలు",
                                json!([
                                    {"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null},
                                    {"join": " ద", "start_sample": 227_840, "end_sample": 227_840, "confidence": null},
                                    {"join": "ృ", "start_sample": 229_120, "end_sample": 229_120, "confidence": null},
                                    {"join": "శ", "start_sample": 230_400, "end_sample": 230_400, "confidence": null},
                                    {"join": "్యా", "start_sample": 231_680, "end_sample": 231_680, "confidence": null},
                                    {"join": "లు", "start_sample": 232_960, "end_sample": 232_960, "confidence": null}
                                ]),
                            )
                        } else {
                            // Relative to slice_start = 216_000:
                            // 227_840 -> 11_840, 229_120 -> 13_120, 230_400 -> 14_400,
                            // 231_680 -> 15_680, 232_960 -> 16_960
                            (
                                "దృశ్యాలు",
                                json!([
                                    {"join": " ద", "start_sample": 11_840, "end_sample": 11_840, "confidence": null},
                                    {"join": "ృ", "start_sample": 13_120, "end_sample": 13_120, "confidence": null},
                                    {"join": "శ", "start_sample": 14_400, "end_sample": 14_400, "confidence": null},
                                    {"join": "్యా", "start_sample": 15_680, "end_sample": 15_680, "confidence": null},
                                    {"join": "లు", "start_sample": 16_960, "end_sample": 16_960, "confidence": null}
                                ]),
                            )
                        };
                        ScriptedResponse {
                            raw_bytes: http_resp(
                                200,
                                &serde_json::to_vec(&json!({
                                    "protocol_version": 2,
                                    "request_id": meta["request_id"],
                                    "profile_id": TE_PROFILE,
                                    "sample_rate": 16000,
                                    "samples_len": meta["samples_len"],
                                    "audio_sha256": meta["audio_sha256"],
                                    "precision": "token_onset",
                                    "text": text,
                                    "fragments": fragments
                                }))
                                .unwrap(),
                                &[],
                            ),
                            trailing: Trailing::None,
                        }
                    }),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();

        // Empty retained audio -> 0 requests!
        let empty = session
            .recognize_retained_audio(&[], &|| Ok(()), &|phase| {
                phases_ref.lock().unwrap().push(phase);
            })
            .unwrap();
        assert!(empty.text.is_empty() && empty.spans.is_empty());
        assert!(captured.lock().unwrap().is_empty());

        // 25 s audio (different values in w1 vs w2 so audio_sha256 differs)
        let mut audio_25s = vec![0.05f32; 400_000];
        audio_25s[300_000] = 0.25;
        let rec = session
            .recognize_retained_audio(&audio_25s, &|| Ok(()), &|phase| {
                phases_ref.lock().unwrap().push(phase);
            })
            .unwrap();

        assert_eq!(rec.text, "ఈ దృశ్యాలు");
        {
            let metas = captured.lock().unwrap();
            assert_eq!(metas.len(), 2);
            assert_ne!(metas[0]["request_id"], metas[1]["request_id"]);
            assert_ne!(metas[0]["audio_sha256"], metas[1]["audio_sha256"]);
            assert_eq!(metas[0]["samples_len"], 240_000);
            assert_eq!(metas[1]["samples_len"], 184_000);
        }
        assert_eq!(
            *phases.lock().unwrap(),
            vec![
                ConfidentialIoPhase::RequestFlushed,
                ConfidentialIoPhase::ResponseFinished,
                ConfidentialIoPhase::RequestFlushed,
                ConfidentialIoPhase::ResponseFinished,
            ]
        );

        // 2. Cancellation between window 1 and window 2 discards window 1 and sends 0 bytes for window 2
        let cancel_after_w1 = AtomicBool::new(false);
        let calls_before = captured.lock().unwrap().len();
        let err = session
            .recognize_retained_audio(
                &audio_25s,
                &|| {
                    if cancel_after_w1.load(Ordering::SeqCst) {
                        Err(TranscribeError::Cancelled)
                    } else {
                        Ok(())
                    }
                },
                &|phase| {
                    if phase == ConfidentialIoPhase::ResponseFinished {
                        cancel_after_w1.store(true, Ordering::SeqCst);
                    }
                },
            )
            .unwrap_err();
        assert!(matches!(err, TranscribeError::Cancelled));
        assert_eq!(captured.lock().unwrap().len(), calls_before + 1);

        // 3. Cancellation after attestation before admission probe writes 0 bytes
        let written_cancel = Arc::new(Mutex::new(Vec::new()));
        let written_cancel_ref = written_cancel.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_ref = cancelled.clone();
        let err_cancel = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                cancelled_ref.store(true, Ordering::SeqCst);
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    MockV2Stream::new(
                        Vec::new(),
                        written_cancel_ref,
                        Arc::new(Mutex::new(Vec::new())),
                    ),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| {
                    if cancelled.load(Ordering::SeqCst) {
                        Err(TranscribeError::Cancelled)
                    } else {
                        Ok(())
                    }
                },
                service_io: &|_| panic!("cancelled open must have zero service I/O"),
            },
        )
        .err()
        .unwrap();
        assert!(matches!(err_cancel, TranscribeError::Cancelled));
        assert!(written_cancel.lock().unwrap().is_empty());

        // 4. Window-2 server error discards window 1, fires ResponseFinished, and poisons session
        let w2_phases = Arc::new(Mutex::new(Vec::new()));
        let w2_phases_ref = w2_phases.clone();
        let mut session_err = open_hosted_v2_session_with(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &test_caps(),
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _| {
                Ok((
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(
                        Arc::new(Mutex::new(Vec::new())),
                        Arc::new(Mutex::new(Vec::new())),
                        |idx, meta| {
                            if idx == 0 {
                                ScriptedResponse {
                                    raw_bytes: http_resp(
                                        200,
                                        &serde_json::to_vec(&json!({
                                            "protocol_version": 2,
                                            "request_id": meta["request_id"],
                                            "profile_id": TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": meta["samples_len"],
                                            "audio_sha256": meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": "",
                                            "fragments": []
                                        }))
                                        .unwrap(),
                                        &[],
                                    ),
                                    trailing: Trailing::None,
                                }
                            } else {
                                ScriptedResponse {
                                    raw_bytes: http_resp(
                                        504,
                                        b"{\"protocol_version\":2,\"reason\":\"request_timeout\",\"error\":\"timeout\"}",
                                        &[],
                                    ),
                                    trailing: Trailing::None,
                                }
                            }
                        },
                    ),
                ))
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();
        let err_w2 = session_err
            .recognize_retained_audio(&audio_25s, &|| Ok(()), &|phase| {
                w2_phases_ref.lock().unwrap().push(phase);
            })
            .unwrap_err();
        assert_deferred_and_sanitized(&err_w2, "hosted_transcribe_backpressure", &[TE_PROFILE]);
        assert!(!session_err.is_reusable());
        assert_eq!(
            *w2_phases.lock().unwrap(),
            vec![
                ConfidentialIoPhase::RequestFlushed,
                ConfidentialIoPhase::ResponseFinished,
                ConfidentialIoPhase::RequestFlushed,
                ConfidentialIoPhase::ResponseFinished,
            ]
        );
    }

    #[test]
    fn trailing_tls_error_fails_closed_on_single_and_multi_window_with_zero_reopen() {
        let caps = test_caps();
        let make_ok_body = |meta: &Value| {
            http_resp(
                200,
                &serde_json::to_vec(&json!({
                    "protocol_version": 2,
                    "request_id": meta["request_id"],
                    "profile_id": TE_PROFILE,
                    "sample_rate": 16000,
                    "samples_len": meta["samples_len"],
                    "audio_sha256": meta["audio_sha256"],
                    "precision": "token_onset",
                    "text": "ఈ",
                    "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                }))
                .unwrap(),
                &[],
            )
        };

        // 1. Single-window recording: trailing_after_body() == Err(InvalidData) fails closed
        //    immediately rather than returning Ok(decoded).
        let opens_1 = AtomicUsize::new(0);
        let mut session_1: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
        let mut pinned_1 = None;
        let err_1 = recognize_retained_audio_with_reopen(
            &mut session_1,
            &mut pinned_1,
            &[0.05f32; 16_000],
            |expected| {
                opens_1.fetch_add(1, Ordering::SeqCst);
                open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    Path::new("/unused"),
                    Path::new("/unused"),
                    &active_config(),
                    &AttestationStateStore::new(),
                    &caps,
                    expected,
                    FakeClock::new(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _| {
                        Ok((
                            make_verdict(
                                TEST_IMAGE_8_PCR,
                                true,
                                GpuStatusAuthorization::OnlineNonce,
                            ),
                            EchoingV2Stream::new(
                                Arc::new(Mutex::new(Vec::new())),
                                Arc::new(Mutex::new(Vec::new())),
                                move |_, meta| ScriptedResponse {
                                    raw_bytes: make_ok_body(meta),
                                    trailing: Trailing::None,
                                },
                            )
                            .with_trailing_error(io::ErrorKind::InvalidData),
                        ))
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
            },
            &|| Ok(()),
            &|_| {},
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_1, "hosted_transcribe_unreachable", &[TE_PROFILE]);
        assert_eq!(opens_1.load(Ordering::SeqCst), 1);
        assert!(session_1.as_ref().unwrap().is_poisoned());

        // 2. Two-window recording: window 0 TLS error poisons session with 0 reopen attempts,
        //    and a subsequent call against that poisoned session also fails closed with 0 reopens.
        let opens_2 = AtomicUsize::new(0);
        let mut session_2: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
        let mut pinned_2 = None;
        let audio_25s = vec![0.05f32; 400_000];
        let err_2 = recognize_retained_audio_with_reopen(
            &mut session_2,
            &mut pinned_2,
            &audio_25s,
            |expected| {
                opens_2.fetch_add(1, Ordering::SeqCst);
                open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    Path::new("/unused"),
                    Path::new("/unused"),
                    &active_config(),
                    &AttestationStateStore::new(),
                    &caps,
                    expected,
                    FakeClock::new(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _| {
                        Ok((
                            make_verdict(
                                TEST_IMAGE_8_PCR,
                                true,
                                GpuStatusAuthorization::OnlineNonce,
                            ),
                            EchoingV2Stream::new(
                                Arc::new(Mutex::new(Vec::new())),
                                Arc::new(Mutex::new(Vec::new())),
                                move |_, meta| ScriptedResponse {
                                    raw_bytes: make_ok_body(meta),
                                    trailing: Trailing::None,
                                },
                            )
                            .with_trailing_error(io::ErrorKind::InvalidData),
                        ))
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
            },
            &|| Ok(()),
            &|_| {},
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_2, "hosted_transcribe_unreachable", &[TE_PROFILE]);
        assert_eq!(opens_2.load(Ordering::SeqCst), 1);
        assert!(session_2.as_ref().unwrap().is_poisoned());

        let err_3 = recognize_retained_audio_with_reopen(
            &mut session_2,
            &mut pinned_2,
            &[0.05f32; 16_000],
            |_| {
                opens_2.fetch_add(1, Ordering::SeqCst);
                panic!("poisoned session must never reopen")
            },
            &|| Ok(()),
            &|_| {},
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_3, "hosted_transcribe_unreachable", &[TE_PROFILE]);
        assert_eq!(opens_2.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn reopen_on_clean_close_and_cadence_expiry_repeats_checks_and_rejects_divergent_tuple_pre_probe()
     {
        let caps = test_caps();
        let audio_25s = vec![0.05f32; 400_000];
        let ok_for_window = |idx: usize, meta: &Value| {
            let (text, fragments) = if idx == 0 {
                (
                    "ఈ",
                    json!([{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]),
                )
            } else {
                (
                    "లు",
                    json!([{"join": " లు", "start_sample": 20_000, "end_sample": 20_000, "confidence": null}]),
                )
            };
            serde_json::to_vec(&json!({
                "protocol_version": 2,
                "request_id": meta["request_id"],
                "profile_id": TE_PROFILE,
                "sample_rate": 16000,
                "samples_len": meta["samples_len"],
                "audio_sha256": meta["audio_sha256"],
                "precision": "token_onset",
                "text": text,
                "fragments": fragments
            }))
            .unwrap()
        };

        #[derive(Clone, Copy)]
        enum ReopenCause {
            ConnectionClose,
            TrailingEof,
            OfflineStatusWindow,
            TpmHeartbeatCadence,
        }
        for cause in [
            ReopenCause::ConnectionClose,
            ReopenCause::TrailingEof,
            ReopenCause::OfflineStatusWindow,
            ReopenCause::TpmHeartbeatCadence,
        ] {
            let clock = FakeClock::new();
            let establishes = Arc::new(AtomicUsize::new(0));
            let captured = Arc::new(Mutex::new(Vec::new()));
            let written_conns = Arc::new(Mutex::new(Vec::<Arc<Mutex<Vec<u8>>>>::new()));
            let mut session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
            let mut pinned = None;
            let clock_cb = clock.clone();
            let establishes_cb = establishes.clone();
            let captured_cb = captured.clone();
            let written_conns_cb = written_conns.clone();
            let (rec, _) = recognize_retained_audio_with_reopen(
                &mut session,
                &mut pinned,
                &audio_25s,
                |expected| {
                    let conn_idx = establishes_cb.fetch_add(1, Ordering::SeqCst);
                    let wbuf = Arc::new(Mutex::new(Vec::new()));
                    written_conns_cb.lock().unwrap().push(wbuf.clone());
                    let cap = captured_cb.clone();
                    let clk = clock_cb.clone();
                    let status = match cause {
                        ReopenCause::OfflineStatusWindow => {
                            let deadline = clk.now_system()
                                + OFFLINE_STATUS_MIN_REMAINING
                                + Duration::from_secs(60);
                            GpuStatusAuthorization::OfflineSignedAge {
                                deadline,
                                verified_at: UNIX_EPOCH,
                            }
                        }
                        _ => GpuStatusAuthorization::OnlineNonce,
                    };
                    open_hosted_v2_session_matching(
                        "te",
                        TE_PROFILE,
                        Path::new("/unused"),
                        Path::new("/unused"),
                        &active_config(),
                        &AttestationStateStore::new(),
                        &caps,
                        expected,
                        clk,
                        |_| NvattestEnsureStatus::AlreadyInstalled,
                        move |_, _, _| {
                            let hdrs: Vec<(&str, &str)> = match (cause, conn_idx) {
                                (ReopenCause::ConnectionClose, 0) => {
                                    vec![("Connection", "close")]
                                }
                                _ => Vec::new(),
                            };
                            let trailing = match (cause, conn_idx) {
                                (ReopenCause::TrailingEof, 0) => Trailing::Eof,
                                _ => Trailing::None,
                            };
                            Ok((
                                make_verdict(TEST_IMAGE_8_PCR, true, status),
                                EchoingV2Stream::new(wbuf, cap, move |_, meta| ScriptedResponse {
                                    raw_bytes: http_resp(
                                        200,
                                        &ok_for_window(conn_idx, meta),
                                        &hdrs,
                                    ),
                                    trailing,
                                }),
                            ))
                        },
                        HostedV2Control {
                            locale: "en-US",
                            observation: None,
                            checkpoint: &|| Ok(()),
                            service_io: &|_| {},
                        },
                    )
                },
                &|| Ok(()),
                &|phase| {
                    if phase == ConfidentialIoPhase::ResponseFinished
                        && establishes.load(Ordering::SeqCst) == 1
                    {
                        match cause {
                            ReopenCause::OfflineStatusWindow => {
                                clock.advance(
                                    OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1),
                                );
                            }
                            ReopenCause::TpmHeartbeatCadence => {
                                clock.advance(TPM_HEARTBEAT_INTERVAL + Duration::from_secs(1));
                            }
                            _ => {}
                        }
                    }
                },
            )
            .expect("clean close or cadence expiry must reopen cleanly");

            assert_eq!(establishes.load(Ordering::SeqCst), 2);
            assert_eq!(captured.lock().unwrap().len(), 2);
            assert_eq!(rec.text, "ఈ లు");
            let conns = written_conns.lock().unwrap();
            assert_eq!(conns.len(), 2);
            for buf in conns.iter() {
                let wire = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
                let probe_pos = wire
                    .find("GET /solstone-admission")
                    .expect("admission probe");
                let v2_pos = wire
                    .find("POST /v2/audio/transcriptions")
                    .expect("v2 transcription POST");
                assert!(probe_pos < v2_pos);
                assert!(!wire.contains("/v1/audio/transcriptions"));
            }
        }

        // Mid-recording reopen onto a different admitted PCR whose max_window_samples /
        // overlap_samples / precision diverges from Connection 1's pinned tuple MUST abort
        // strictly pre-probe with SpeechPrerequisiteDeferred("hosted_profile_not_attested"),
        // 0 bytes written on Connection 2, and pre-existing verification refusal marker intact.
        let pcr_divergent = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        for divergent in [
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: pcr_divergent,
                max_window_samples: 160_000,
                ..TEST_TUPLES[0]
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: pcr_divergent,
                overlap_samples: 16_000,
                ..TEST_TUPLES[0]
            },
            HostedSpeechCapabilityTuple {
                image_pcr_sha256: pcr_divergent,
                precision: HostedV2Precision::WordInterval,
                ..TEST_TUPLES[0]
            },
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            let dual_tuples = [TEST_TUPLES[0], divergent];
            let dual_caps = HostedSpeechCapabilities::from_compiled_tuples(&dual_tuples, false);
            let conn_idx = Arc::new(AtomicUsize::new(0));
            let conn2_written = Arc::new(Mutex::new(Vec::new()));
            let mut session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
            let mut pinned = None;
            let conn_idx_cb = conn_idx.clone();
            let conn2_written_cb = conn2_written.clone();

            let err = recognize_retained_audio_with_reopen(
                &mut session,
                &mut pinned,
                &audio_25s,
                |expected| {
                    let idx = conn_idx_cb.fetch_add(1, Ordering::SeqCst);
                    if idx == 1 {
                        solstone_core_brain::record_transcription_verification(
                            journal_path,
                            "attestation_failed",
                            "https://endpoint",
                        )
                        .unwrap();
                    }
                    let wbuf = if idx == 0 {
                        Arc::new(Mutex::new(Vec::new()))
                    } else {
                        conn2_written_cb.clone()
                    };
                    open_hosted_v2_session_matching(
                        "te",
                        TE_PROFILE,
                        journal_path,
                        Path::new("/unused"),
                        &active_config(),
                        &AttestationStateStore::new(),
                        &dual_caps,
                        expected,
                        FakeClock::new(),
                        |_| NvattestEnsureStatus::AlreadyInstalled,
                        move |_, _, _| {
                            let pcr = if idx == 0 {
                                TEST_IMAGE_8_PCR
                            } else {
                                pcr_divergent
                            };
                            Ok((
                                make_verdict(pcr, true, GpuStatusAuthorization::OnlineNonce),
                                EchoingV2Stream::new(
                                    wbuf,
                                    Arc::new(Mutex::new(Vec::new())),
                                    move |_, meta| ScriptedResponse {
                                        raw_bytes: http_resp(
                                            200,
                                            &ok_for_window(0, meta),
                                            &[("Connection", "close")],
                                        ),
                                        trailing: Trailing::None,
                                    },
                                ),
                            ))
                        },
                        HostedV2Control {
                            locale: "en-US",
                            observation: None,
                            checkpoint: &|| Ok(()),
                            service_io: &|_| {},
                        },
                    )
                },
                &|| Ok(()),
                &|_| {},
            )
            .unwrap_err();
            assert_prerequisite_deferred_and_sanitized(
                &err,
                "hosted_profile_not_attested",
                &[TE_PROFILE],
            );
            assert_eq!(conn_idx.load(Ordering::SeqCst), 2);
            assert!(
                conn2_written.lock().unwrap().is_empty(),
                "divergent tuple on Connection 2 must write 0 bytes (pre-probe abort)"
            );
            assert!(
                solstone_core_brain::read_transcription_verification(journal_path).is_some(),
                "pre-existing verification marker must NOT be cleared when Connection 2 diverges"
            );
        }
    }
}
