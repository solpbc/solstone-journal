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

use crate::TranscribeError;
use crate::backend::confidential::{ConfidentialIoPhase, refuse_confidential_egress};
use crate::speech::{
    BoundedWindow, ModelInfo, Precision, Recognition, SpeechSpan, normalize_recognition_nfc,
    plan_bounded_windows, recognize_planned_windows_with_spacing, seam_spacing_for_hosted_language,
};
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
    AttestationStateStore, AttestedIo, ChannelAdmission, CompositeVerdict,
    FreshAdmittedChannelWith, NvattestEnsureStatus, PRODUCTION_PCR_SHA256_PINS, RatlsEndpoint,
    Trailing, append_bearer_header, perform_fresh_reattest_admitted_with_clock,
    send_admission_probe,
};
#[cfg(test)]
pub(crate) use solstone_core_system::speech_routing::{
    COMPILED_HOSTED_SPEECH_CAPABILITIES, HostedV2SampleInput,
};
pub(crate) use solstone_core_system::speech_routing::{
    HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES, HOSTED_SPEECH_V2_PROTOCOL, HOSTED_SPEECH_V2_SAMPLE_RATE,
    HostedSpeechCapabilities, HostedSpeechCapability, HostedSpeechCapabilityTuple,
    HostedV2Precision, is_lowercase_hex, is_valid_hosted_capability_tuple,
};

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

pub(crate) fn supports_any_exact_f32_image(
    caps: &HostedSpeechCapabilities,
    language_tag: &str,
    profile_id: &str,
) -> bool {
    let enforced = caps.enforcing_production_pins(PRODUCTION_PCR_SHA256_PINS);
    enforced.has_any_admitted_v2_exact_f32_profile(language_tag, profile_id, PROTOCOL_VERSION)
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

/// Sample payload wire format selected for one hosted speech v2 window request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HostedV2SampleFormat {
    Pcm16Wav,
    PcmF32Le,
}

impl HostedV2SampleFormat {
    pub(crate) const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Pcm16Wav => "pcm16_wav",
            Self::PcmF32Le => "pcm_f32le",
        }
    }
}

/// Whether `sample` round-trips bit-for-bit through canonical PCM16 WAV encoding
/// (`audio_to_wav_bytes` -> `i16` -> `f32 / 32768.0`).
///
/// `-0.0_f32` is preserved bit-for-bit (returns `false`) and `+1.0_f32` returns `false`
/// because `i16::MAX / 32768.0 == 32767.0 / 32768.0`.
pub(crate) fn is_exact_pcm16_sample(sample: f32) -> bool {
    if !(-1.0_f32..1.0_f32).contains(&sample) {
        return false;
    }
    let quantized = (sample * 32_768.0_f32)
        .floor()
        .clamp(-32_768.0_f32, 32_767.0_f32) as i16;
    let reconstructed = f32::from(quantized) * (1.0_f32 / 32_768.0_f32);
    reconstructed.to_bits() == sample.to_bits()
}

/// Classify `pcm_16k_mono` into the smallest lossless hosted speech v2 sample format.
///
/// Non-finite samples are rejected first (`hosted_transcribe_rejected`) so invalid audio
/// is never misclassified as missing exact-sample peer support.
pub(crate) fn classify_v2_samples(
    pcm_16k_mono: &[f32],
) -> Result<HostedV2SampleFormat, TranscribeError> {
    let mut needs_f32le = false;
    for &sample in pcm_16k_mono {
        if !sample.is_finite() {
            return Err(deferred(
                "hosted_transcribe_rejected",
                "speech v2 window contains non-finite PCM samples",
            ));
        }
        if !needs_f32le && !is_exact_pcm16_sample(sample) {
            needs_f32le = true;
        }
    }
    Ok(if needs_f32le {
        HostedV2SampleFormat::PcmF32Le
    } else {
        HostedV2SampleFormat::Pcm16Wav
    })
}

#[derive(Clone, Debug)]
pub(crate) struct PreparedV2Request {
    pub(crate) request_id: String,
    pub(crate) profile_id: String,
    pub(crate) sample_rate: u32,
    pub(crate) samples_len: u32,
    pub(crate) expected_precision: HostedV2Precision,
    pub(crate) sample_format: HostedV2SampleFormat,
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
    let sample_format = classify_v2_samples(pcm_16k_mono)?;
    if !is_lowercase_hex(&request_id, 32) || !header_safe_nonempty(&boundary) {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 request identifier or boundary is invalid",
        ));
    }
    if sample_format == HostedV2SampleFormat::PcmF32Le && !tuple.sample_input.supports_f32le() {
        return Err(prerequisite_deferred(
            "hosted_exact_samples_unsupported",
            "the attested engine image does not support exact float32 audio input for this speech profile",
        ));
    }

    let samples_len = u32::try_from(pcm_16k_mono.len()).map_err(|_| {
        deferred(
            "hosted_transcribe_rejected",
            "speech v2 sample length overflow",
        )
    })?;

    let (audio_sha256, encoded_wav) = match sample_format {
        HostedV2SampleFormat::Pcm16Wav => {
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
            let sha = hex_encode_lower(&Sha256::digest(&wav[44..]));
            (sha, Some(wav))
        }
        HostedV2SampleFormat::PcmF32Le => {
            let mut hasher = Sha256::new();
            for &sample in pcm_16k_mono {
                hasher.update(sample.to_le_bytes());
            }
            (hex_encode_lower(&hasher.finalize()), None)
        }
    };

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
    if sample_format == HostedV2SampleFormat::PcmF32Le {
        meta_map.insert(
            "sample_format".to_owned(),
            Value::from(sample_format.as_wire_str()),
        );
    }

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

    let file_part_header: &[u8] = match sample_format {
        HostedV2SampleFormat::Pcm16Wav => {
            b"\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n"
        }
        HostedV2SampleFormat::PcmF32Le => {
            b"\r\nContent-Disposition: form-data; name=\"file\"; filename=\"audio.f32le\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        }
    };
    const META_PART_HEADER: &[u8] =
        b"\r\nContent-Disposition: form-data; name=\"meta\"\r\nContent-Type: application/json\r\n\r\n";

    let payload_len = match encoded_wav.as_ref() {
        Some(wav) => wav.len(),
        None => pcm_16k_mono.len().saturating_mul(4),
    };
    let exact_body_len = 2usize
        .saturating_add(boundary.len())
        .saturating_add(META_PART_HEADER.len())
        .saturating_add(meta_bytes.len())
        .saturating_add(4)
        .saturating_add(boundary.len())
        .saturating_add(file_part_header.len())
        .saturating_add(payload_len)
        .saturating_add(4)
        .saturating_add(boundary.len())
        .saturating_add(4);
    if exact_body_len > MAX_V2_REQUEST_BODY_BYTES {
        return Err(deferred(
            "hosted_transcribe_rejected",
            "speech v2 multipart request exceeds size bound",
        ));
    }

    let mut body = Vec::with_capacity(exact_body_len);
    body.extend_from_slice(b"--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(META_PART_HEADER);
    body.extend_from_slice(&meta_bytes);
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(file_part_header);
    match encoded_wav {
        Some(wav) => body.extend_from_slice(&wav),
        None => {
            for &sample in pcm_16k_mono {
                body.extend_from_slice(&sample.to_le_bytes());
            }
        }
    }
    body.extend_from_slice(b"\r\n--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"--\r\n");

    debug_assert_eq!(body.len(), exact_body_len);

    Ok(PreparedV2Request {
        request_id,
        profile_id: tuple.profile_id.clone(),
        sample_rate: tuple.sample_rate,
        samples_len,
        expected_precision: tuple.precision,
        sample_format,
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
            "protocol_version_unsupported"
            | "precision_mismatch"
            | "sample_rate_mismatch"
            | "sample_format_unsupported" => deferred(
                "hosted_v2_contract_failed",
                "hosted speech v2 rejected protocol or profile parameters",
            ),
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
    let expected_key_count = match expected.sample_format {
        HostedV2SampleFormat::Pcm16Wav => 9,
        HostedV2SampleFormat::PcmF32Le => 10,
    };
    if root.len() != expected_key_count {
        return Err(contract_err());
    }
    if expected.sample_format == HostedV2SampleFormat::PcmF32Le {
        let resp_format = root
            .get("sample_format")
            .and_then(Value::as_str)
            .ok_or_else(contract_err)?;
        if resp_format != expected.sample_format.as_wire_str() {
            return Err(contract_err());
        }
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
        Ok(normalize_recognition_nfc(window_to_recognition(
            decoded,
            self.tuple.sample_rate,
        )))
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

    /// Decode an arbitrarily long retained interval across bounded windows using
    /// the shared grapheme-aware overlap reconciler and seam-spacing policy.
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
        if matches!(
            classify_v2_samples(pcm_16k_mono)?,
            HostedV2SampleFormat::PcmF32Le
        ) && !self.tuple.sample_input.supports_f32le()
        {
            return Err(prerequisite_deferred(
                "hosted_exact_samples_unsupported",
                "the active attested engine image does not support exact float32 audio input for this speech profile",
            ));
        }
        let tuple = self.tuple.clone();
        let plan = plan_hosted_v2_windows(pcm_16k_mono.len(), &tuple)?;
        let seam_spacing = seam_spacing_for_hosted_language(&tuple.language_tag);
        recognize_planned_windows_with_spacing(
            pcm_16k_mono,
            &plan,
            tuple.sample_rate,
            seam_spacing,
            |_idx, _window, slice| self.recognize_window(slice, checkpoint, service_io),
        )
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

fn plan_hosted_v2_windows(
    total_samples: usize,
    tuple: &HostedSpeechCapability,
) -> Result<Vec<BoundedWindow>, TranscribeError> {
    if tuple.sample_rate == 0 {
        return Err(deferred(
            "hosted_v2_contract_failed",
            "speech v2 capability sample rate must be positive",
        ));
    }
    let max_window = tuple.max_window_samples as usize;
    let raw_overlap = tuple.overlap_samples as usize;
    if max_window == 0 || raw_overlap >= max_window {
        return Err(deferred(
            "hosted_v2_contract_failed",
            "speech v2 capability window bounds are invalid",
        ));
    }
    let effective_overlap = if tuple.precision == HostedV2Precision::WindowOnly {
        0
    } else {
        raw_overlap
    };
    plan_bounded_windows(total_samples, max_window, effective_overlap).ok_or_else(|| {
        deferred(
            "hosted_v2_contract_failed",
            "speech v2 capability window bounds are invalid",
        )
    })
}

/// Decode an arbitrarily long retained interval across bounded windows using
/// the shared grapheme-aware overlap reconciler, reusing an open keep-alive
/// session when valid and establishing ONE fresh attested session (repeating
/// pre-channel check, RA-TLS attestation, `admit_verdict`, pre-probe
/// expected-tuple verification, `ChannelAdmission`, and `send_admission_probe`)
/// when no session is open or the prior session closed cleanly / reached
/// cadence expiry.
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

    let require_exact_f32 = matches!(
        classify_v2_samples(pcm_16k_mono)?,
        HostedV2SampleFormat::PcmF32Le
    );
    let tuple = ensure_ready_session(session, pinned_tuple, require_exact_f32, &mut open_fresh)?;
    let plan = plan_hosted_v2_windows(pcm_16k_mono.len(), &tuple)?;
    let seam_spacing = seam_spacing_for_hosted_language(&tuple.language_tag);
    let recognition = recognize_planned_windows_with_spacing(
        pcm_16k_mono,
        &plan,
        tuple.sample_rate,
        seam_spacing,
        |idx, _window, slice| {
            if idx > 0 {
                checkpoint()?;
                ensure_ready_session(session, pinned_tuple, require_exact_f32, &mut open_fresh)?;
            }
            let active = session.as_mut().expect("session ensured");
            active.recognize_window(slice, checkpoint, service_io)
        },
    )?;
    Ok((recognition, hosted_v2_model_info()))
}

fn ensure_ready_session<S, C, F>(
    session: &mut Option<HostedV2Session<S, C>>,
    pinned_tuple: &mut Option<HostedSpeechCapability>,
    require_exact_f32: bool,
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
            if require_exact_f32 && !active.tuple().sample_input.supports_f32le() {
                return Err(prerequisite_deferred(
                    "hosted_exact_samples_unsupported",
                    "the active attested engine image does not support exact float32 audio input for this speech profile",
                ));
            }
            return Ok(active.tuple().clone());
        }
        *session = None;
    }

    let fresh = open_fresh(pinned_tuple.as_ref())?;
    let fresh_tuple = fresh.tuple().clone();
    if require_exact_f32 && !fresh_tuple.sample_input.supports_f32le() {
        return Err(prerequisite_deferred(
            "hosted_exact_samples_unsupported",
            "the attested engine image does not support exact float32 audio input for this speech profile",
        ));
    }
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
/// 3. fresh RA-TLS attestation carrying the verifier's authoritative session
///    timestamps and original `ChannelAdmission`,
/// 4. pre-probe freshness verification, measured PCR capability admission, and
///    optional recording-contract match strictly BEFORE
///    `clear_transcription_verification`, `send_admission_probe`, and any
///    request body,
/// 5. single entitlement admission probe for the recording session followed by
///    a post-probe freshness check before returning the live session.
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
    E: FnOnce(
        &RatlsEndpoint,
        &Path,
        Duration,
        &dyn AdmissionClock,
    ) -> Result<(CompositeVerdict, ChannelAdmission, S), &'static str>,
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
    E: FnOnce(
        &RatlsEndpoint,
        &Path,
        Duration,
        &dyn AdmissionClock,
    ) -> Result<(CompositeVerdict, ChannelAdmission, S), &'static str>,
{
    open_hosted_v2_session_for_input(
        language_tag,
        profile_id,
        journal_path,
        nvattest_dir,
        config,
        state,
        hosted_caps,
        expected_tuple,
        false,
        clock,
        readiness,
        establish,
        control,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn open_hosted_v2_session_for_input<R, E, S, C>(
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    nvattest_dir: &Path,
    config: &JournalConfigRead,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    expected_tuple: Option<&HostedSpeechCapability>,
    require_exact_f32: bool,
    clock: C,
    readiness: R,
    establish: E,
    control: HostedV2Control<'_>,
) -> Result<HostedV2Session<S, C>, TranscribeError>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    S: AttestedIo,
    C: AdmissionClock,
    E: FnOnce(
        &RatlsEndpoint,
        &Path,
        Duration,
        &dyn AdmissionClock,
    ) -> Result<(CompositeVerdict, ChannelAdmission, S), &'static str>,
{
    (control.checkpoint)()?;
    if !supports_any_image(hosted_caps, language_tag, profile_id) {
        return Err(prerequisite_deferred(
            "hosted_language_unavailable",
            "no admitted confidential engine image supports this speech profile",
        ));
    }
    if require_exact_f32 && !supports_any_exact_f32_image(hosted_caps, language_tag, profile_id) {
        return Err(prerequisite_deferred(
            "hosted_exact_samples_unsupported",
            "no admitted confidential engine image supports exact float32 audio input for this speech profile",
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
    let channel = perform_fresh_reattest_admitted_with_clock(
        state,
        &endpoint.base_url,
        nvattest_dir,
        ATTESTED_CHANNEL_TIMEOUT,
        &clock,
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

    finalize_hosted_v2_session(
        channel,
        credential,
        language_tag,
        profile_id,
        journal_path,
        state,
        hosted_caps,
        expected_tuple,
        require_exact_f32,
        clock,
        control,
    )
}

fn check_channel_freshness(
    session: &AttestationSession,
    admission: &ChannelAdmission,
    clock: &dyn AdmissionClock,
    state: &AttestationStateStore,
) -> Result<(), TranscribeError> {
    let now_sys = clock.now_system();
    let now_mono = clock.now_monotonic();
    if session.status(now_sys) != "verified" || !admission.permits_new_request(now_sys, now_mono) {
        state.clear_active_session();
        return Err(deferred(
            "attestation_stale",
            "attested speech v2 channel window expired; fresh attestation required",
        ));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn finalize_hosted_v2_session<S, C>(
    mut channel: FreshAdmittedChannelWith<S>,
    credential: String,
    language_tag: &str,
    profile_id: &str,
    journal_path: &Path,
    state: &AttestationStateStore,
    hosted_caps: &HostedSpeechCapabilities,
    expected_tuple: Option<&HostedSpeechCapability>,
    require_exact_f32: bool,
    clock: C,
    control: HostedV2Control<'_>,
) -> Result<HostedV2Session<S, C>, TranscribeError>
where
    S: AttestedIo,
    C: AdmissionClock,
{
    (control.checkpoint)()?;
    check_channel_freshness(&channel.session, &channel.admission, &clock, state)?;

    let tuple = admit_verdict(
        hosted_caps,
        &channel.session.verdict,
        language_tag,
        profile_id,
    )?;
    if require_exact_f32 && !tuple.sample_input.supports_f32le() {
        return Err(prerequisite_deferred(
            "hosted_exact_samples_unsupported",
            "the attested engine image does not support exact float32 audio input for this speech profile",
        ));
    }
    if let Some(expected) = expected_tuple
        && !capabilities_match_recording_contract(expected, &tuple)
    {
        return Err(prerequisite_deferred(
            "hosted_profile_not_attested",
            "re-attested image speech v2 parameters diverged mid-recording",
        ));
    }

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
    check_channel_freshness(&channel.session, &channel.admission, &clock, state)?;

    let _ = control.locale;
    Ok(HostedV2Session {
        host: channel.host,
        credential,
        stream: channel.stream,
        session: channel.session,
        admission: channel.admission,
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
        AdmissionClock, AttestationFailure, AttestationFailureKind, AttestationSession,
        AttestationStateStore, AttestedIo, ChannelAdmission, ChannelStatus, CompositeVerdict,
        FreshAdmittedChannelWith, GPU_REATTEST_INTERVAL, NvattestEnsureStatus,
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
        sample_input: HostedV2SampleInput::Pcm16OrF32Le,
    }];

    const FIXED_BASE_UNIX_SECS: u64 = 1_700_000_000;

    #[derive(Clone)]
    struct FakeClock {
        sys: Arc<Mutex<SystemTime>>,
        mono: Arc<Mutex<Instant>>,
    }

    impl FakeClock {
        fn new() -> Self {
            Self {
                sys: Arc::new(Mutex::new(
                    UNIX_EPOCH + Duration::from_secs(FIXED_BASE_UNIX_SECS),
                )),
                mono: Arc::new(Mutex::new(Instant::now())),
            }
        }

        fn advance(&self, delta: Duration) {
            *self.sys.lock().unwrap() += delta;
            *self.mono.lock().unwrap() += delta;
        }

        fn advance_system(&self, delta: Duration) {
            *self.sys.lock().unwrap() += delta;
        }

        fn rewind_system(&self, delta: Duration) {
            *self.sys.lock().unwrap() -= delta;
        }

        fn advance_monotonic(&self, delta: Duration) {
            *self.mono.lock().unwrap() += delta;
        }
    }

    fn admit_mock<S>(
        verdict: CompositeVerdict,
        stream: S,
        clock: &dyn AdmissionClock,
    ) -> Result<(CompositeVerdict, ChannelAdmission, S), &'static str> {
        let admission = ChannelAdmission::admit(
            verdict.gpu.status,
            clock.now_system(),
            clock.now_monotonic(),
        )
        .map_err(|error| error.reason_code)?;
        Ok((verdict, admission, stream))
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
        on_probe: Option<Box<dyn FnMut() + Send>>,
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
                on_probe: None,
            }
        }

        fn with_trailing_error(mut self, kind: io::ErrorKind) -> Self {
            self.fail_trailing_with = Some(kind);
            self
        }

        fn with_on_probe(mut self, hook: impl FnMut() + Send + 'static) -> Self {
            self.on_probe = Some(Box::new(hook));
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
                    if let Some(on_probe) = self.on_probe.as_mut() {
                        on_probe();
                    }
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
                max_window_samples: MAX_V2_WINDOW_SAMPLES + 1,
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
            let err =
                open_hosted_v2_session_with(
                    tag,
                    TE_PROFILE,
                    Path::new("/unused"),
                    Path::new("/unused"),
                    &active_config(),
                    &store,
                    &dark_caps,
                    clock.clone(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    |_,
                     _,
                     _,
                     _|
                     -> Result<
                        (CompositeVerdict, ChannelAdmission, MockV2Stream),
                        &'static str,
                    > {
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
            |_, _, _, _| -> Result<(CompositeVerdict, ChannelAdmission, MockV2Stream), &'static str> {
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
                move |_, _, _, establish_clock| {
                    let mut v = make_verdict(pcr, verified, GpuStatusAuthorization::OnlineNonce);
                    if bad_legs {
                        v.legs = ["cpu", "none"];
                    }
                    // Even if the mock server would send 200 OK with spoofed X-Sol-Profile headers,
                    // admission MUST abort before writing a single byte!
                    admit_mock(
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
                        establish_clock,
                    )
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
            move |_, _, _, establish_clock| {
                admit_mock(
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(written, captured, |_, _| ScriptedResponse {
                        raw_bytes: http_resp(404, b"{\"error\":\"not found\"}", &[]),
                        trailing: Trailing::None,
                    }),
                    establish_clock,
                )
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
        // 30 s Thai transducer capability accepts 480_000 samples (960 KB WAV < 2 MiB body cap)
        // and rejects 480_001, while 15 s Indic capability above remains strictly capped at 240_000.
        let thai_tuple = HostedSpeechCapability {
            language_tag: "th".to_owned(),
            profile_id: "pathumma-0.6b-ext2-r1-th".to_owned(),
            max_window_samples: 480_000,
            overlap_samples: 24_000,
            ..tuple.clone()
        };
        assert!(thai_tuple.is_valid());
        let th_req = prepare_v2_window_request(&vec![0.0; 480_000], &thai_tuple).unwrap();
        assert_eq!(th_req.samples_len, 480_000);
        assert!(th_req.body.len() <= MAX_V2_REQUEST_BODY_BYTES);
        assert!(prepare_v2_window_request(&vec![0.0; 480_001], &thai_tuple).is_err());

        // 30 s Mandarin Zipformer transducer capability accepts 480_000 samples
        // and rejects 480_001, while 15 s Indic capability stays capped at 240_000.
        let zh_tuple = HostedSpeechCapability {
            language_tag: "zh-Hans".to_owned(),
            profile_id: "x-asr-zh-en-ext2-r1-zh-hans".to_owned(),
            max_window_samples: 480_000,
            overlap_samples: 24_000,
            ..tuple.clone()
        };
        assert!(zh_tuple.is_valid());
        let zh_req = prepare_v2_window_request(&vec![0.0; 480_000], &zh_tuple).unwrap();
        assert_eq!(zh_req.samples_len, 480_000);
        assert!(zh_req.body.len() <= MAX_V2_REQUEST_BODY_BYTES);
        assert!(prepare_v2_window_request(&vec![0.0; 480_001], &zh_tuple).is_err());
        assert!(prepare_v2_window_request(&vec![0.0; 240_001], &tuple).is_err());

        // Multi-window token-0 seam guard prevents word gluing without inserting spaces
        // between Han characters or after CJK punctuation (using the shared reconciler).
        let plan_non_overlapping = plan_bounded_windows(640_000, 480_000, 0).unwrap();
        let pcm_40s = vec![0.0_f32; 640_000];
        for (left, right, expected) in [
            ("East", "Bay", "East Bay"),
            ("中文", "测试", "中文测试"),
            ("中文", "Bay", "中文 Bay"),
            ("Bay", "测试", "Bay 测试"),
            ("ok.", "中文", "ok. 中文"),
            ("3.", "5", "3.5"),
            ("好的，", "Bay", "好的，Bay"),
        ] {
            let rec = recognize_planned_windows_with_spacing(
                &pcm_40s,
                &plan_non_overlapping,
                16_000,
                seam_spacing_for_hosted_language(&zh_tuple.language_tag),
                |idx, _, _| {
                    if idx == 0 {
                        Ok::<_, TranscribeError>(Recognition {
                            text: left.to_owned(),
                            spans: vec![SpeechSpan {
                                text: left.to_owned(),
                                start: 25.0,
                                end: 25.0,
                                probability: None,
                                precision: Precision::Token,
                            }],
                        })
                    } else {
                        Ok(Recognition {
                            text: right.to_owned(),
                            spans: vec![SpeechSpan {
                                text: right.to_owned(),
                                start: 1.0,
                                end: 1.0,
                                probability: None,
                                precision: Precision::Token,
                            }],
                        })
                    }
                },
            )
            .unwrap();
            let joined: String = rec.spans.into_iter().map(|s| s.text).collect();
            assert_eq!(joined, expected, "seam ({left:?}, {right:?})");
        }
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
            move |_, _, _, establish_clock| {
                admit_mock(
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
                    establish_clock,
                )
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
            move |_, _, _, establish_clock| {
                admit_mock(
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
                    establish_clock,
                )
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
            move |_, _, _, establish_clock| {
                admit_mock(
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
                    establish_clock,
                )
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
                move |_, _, _, establish_clock| {
                    let hdrs = extra_hdrs.clone();
                    admit_mock(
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
                        establish_clock,
                    )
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
            move |_, _, _, establish_clock| {
                admit_mock(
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
                    establish_clock,
                )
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

        // 25 s audio (different values in w1 vs w2 so audio_sha256 differs; exact PCM16)
        let mut audio_25s = vec![0.0625f32; 400_000];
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
            move |_, _, _, establish_clock| {
                cancelled_ref.store(true, Ordering::SeqCst);
                admit_mock(
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    MockV2Stream::new(
                        Vec::new(),
                        written_cancel_ref,
                        Arc::new(Mutex::new(Vec::new())),
                    ),
                    establish_clock,
                )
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
            move |_, _, _, establish_clock| {
                admit_mock(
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
                    establish_clock,
                )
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
            &[0.0625f32; 16_000],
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
                    move |_, _, _, establish_clock| {
                        admit_mock(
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
                            establish_clock,
                        )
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
        let audio_25s = vec![0.0625f32; 400_000];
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
                    move |_, _, _, establish_clock| {
                        admit_mock(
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
                            establish_clock,
                        )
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
            &[0.0625f32; 16_000],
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
        let audio_25s = vec![0.0625f32; 400_000];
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
                        move |_, _, _, establish_clock| {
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
                            admit_mock(
                                make_verdict(TEST_IMAGE_8_PCR, true, status),
                                EchoingV2Stream::new(wbuf, cap, move |_, meta| ScriptedResponse {
                                    raw_bytes: http_resp(
                                        200,
                                        &ok_for_window(conn_idx, meta),
                                        &hdrs,
                                    ),
                                    trailing,
                                }),
                                establish_clock,
                            )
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
                        move |_, _, _, establish_clock| {
                            let pcr = if idx == 0 {
                                TEST_IMAGE_8_PCR
                            } else {
                                pcr_divergent
                            };
                            admit_mock(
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
                                establish_clock,
                            )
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

    fn ok_empty_v2_stream(written: Arc<Mutex<Vec<u8>>>) -> EchoingV2Stream {
        EchoingV2Stream::new(written, Arc::new(Mutex::new(Vec::new())), |_, meta| {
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
        })
    }

    fn seed_verification_marker(journal_path: &Path) {
        solstone_core_brain::record_transcription_verification(
            journal_path,
            "prior_refusal",
            "https://endpoint",
        )
        .unwrap();
        assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
    }

    fn seed_store(
        verified_at: SystemTime,
        seed_failure: bool,
    ) -> (
        AttestationStateStore,
        AttestationSession,
        Option<AttestationFailure>,
    ) {
        let state = AttestationStateStore::new();
        let prior_verified = AttestationSession {
            verdict: make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
            started_at: verified_at,
            tpm_heartbeat_at: verified_at,
            gpu_reattest_at: verified_at,
        };
        state.record_attestation_verified(prior_verified.clone());
        let prior_failure = if seed_failure {
            state.record_attestation_failed(AttestationFailureKind::Failed, "certificate_invalid");
            Some(AttestationFailure {
                kind: AttestationFailureKind::Failed,
                reason_code: "certificate_invalid",
            })
        } else {
            None
        };
        (state, prior_verified, prior_failure)
    }

    #[test]
    fn preserves_authoritative_timestamps_and_enforces_pre_probe_freshness_ordering() {
        let caps = test_caps();

        // 1. Aged-but-still-current verification at fixed T_verify = T0 - 5 min through
        //    open_hosted_v2_session_with preserves exact T_verify in both HostedV2Session
        //    and AttestationStateStore, clears a pre-existing verification marker, allows
        //    Window 1 at T0 + 5 min - 1s, and rejects Window 2 at T0 + 5 min with 0 bytes.
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let m0 = clock.now_monotonic();
            let t_verify = t0 - Duration::from_secs(5 * 60);
            let state = AttestationStateStore::new();
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();

            let mut session = open_hosted_v2_session_with(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                clock.clone(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, _| {
                    let verdict =
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce);
                    let admission =
                        ChannelAdmission::admit(verdict.gpu.status, t_verify, m0).unwrap();
                    Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .expect("aged-but-current verification must succeed");

            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_none());
            assert_eq!(session.session.started_at, t_verify);
            assert_eq!(session.session.tpm_heartbeat_at, t_verify);
            assert_eq!(session.session.gpu_reattest_at, t_verify);
            assert_eq!(
                state.get_attestation_state().session,
                Some(session.session.clone())
            );

            clock.advance(Duration::from_secs(5 * 60 - 1));
            assert!(
                session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .is_ok()
            );
            let bytes_after_w1 = written.lock().unwrap().len();

            clock.advance(Duration::from_secs(1));
            let err = session
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .unwrap_err();
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert_eq!(written.lock().unwrap().len(), bytes_after_w1);
        }

        // 2a. Pre-probe expiry when establish returns T0 - TPM_HEARTBEAT_INTERVAL under
        //     both a prior-live-session store and a prior-failure store.
        for seed_failure in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let m0 = clock.now_monotonic();
            let (state, prior_verified, _) = seed_store(t0, seed_failure);
            let state_before = state.get_attestation_state();
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, _| {
                    let verdict =
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce);
                    let admission = ChannelAdmission::admit(
                        verdict.gpu.status,
                        t0 - TPM_HEARTBEAT_INTERVAL,
                        m0,
                    )
                    .unwrap();
                    Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| panic!("pre-probe expiry must have zero service I/O"),
                },
            )
            .err()
            .expect("expired verification must fail pre-probe");

            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert!(written.lock().unwrap().is_empty());
            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
            let snapshot = state.get_attestation_state();
            assert!(snapshot.session.is_none());
            if seed_failure {
                assert_eq!(snapshot, state_before);
            } else {
                assert_eq!(snapshot.failure, None);
                assert_eq!(snapshot.last_verified, Some(prior_verified));
            }
        }

        // 2b. Post-establish checkpoint advances clock by +TPM_HEARTBEAT_INTERVAL.
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let calls = AtomicUsize::new(0);
            let clock_cp = clock.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                        ok_empty_v2_stream(written_ref),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| {
                        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
                            clock_cp.advance(TPM_HEARTBEAT_INTERVAL);
                        }
                        Ok(())
                    },
                    service_io: &|_| panic!("pre-probe expiry must have zero service I/O"),
                },
            )
            .err()
            .expect("post-establish TPM expiry must fail pre-probe");

            assert_eq!(calls.load(Ordering::SeqCst), 2);
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert!(written.lock().unwrap().is_empty());
            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
            assert!(state.get_attestation_state().session.is_none());
        }

        // 2c. Post-establish checkpoint advances clock by +121s on a live OfflineUntil
        //     admission (deadline = T0 + 240s, still well inside TPM_HEARTBEAT_INTERVAL).
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let calls = AtomicUsize::new(0);
            let clock_cp = clock.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(
                            TEST_IMAGE_8_PCR,
                            true,
                            GpuStatusAuthorization::OfflineSignedAge {
                                verified_at: t0,
                                deadline: t0 + Duration::from_secs(240),
                            },
                        ),
                        ok_empty_v2_stream(written_ref),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| {
                        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
                            clock_cp
                                .advance(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1));
                        }
                        Ok(())
                    },
                    service_io: &|_| panic!("pre-probe expiry must have zero service I/O"),
                },
            )
            .err()
            .expect("post-establish offline window expiry must fail pre-probe");

            assert_eq!(calls.load(Ordering::SeqCst), 2);
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert!(written.lock().unwrap().is_empty());
            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
            assert!(state.get_attestation_state().session.is_none());
        }

        // 2d. Expired verification paired with incompatible PCR (IMAGE_6_PCR), both
        //     directly from establish and via post-establish checkpoint, MUST return
        //     ConfidentialDeferred("attestation_stale") rather than
        //     SpeechPrerequisiteDeferred("hosted_profile_not_attested").
        for via_checkpoint in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let m0 = clock.now_monotonic();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let calls = AtomicUsize::new(0);
            let clock_cp = clock.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    let verdict =
                        make_verdict(IMAGE_6_PCR, true, GpuStatusAuthorization::OnlineNonce);
                    if via_checkpoint {
                        admit_mock(verdict, ok_empty_v2_stream(written_ref), establish_clock)
                    } else {
                        let admission = ChannelAdmission::admit(
                            verdict.gpu.status,
                            t0 - TPM_HEARTBEAT_INTERVAL,
                            m0,
                        )
                        .unwrap();
                        Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                    }
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| {
                        if calls.fetch_add(1, Ordering::SeqCst) == 1 && via_checkpoint {
                            clock_cp.advance(TPM_HEARTBEAT_INTERVAL);
                        }
                        Ok(())
                    },
                    service_io: &|_| panic!("pre-probe expiry must have zero service I/O"),
                },
            )
            .err()
            .expect("expired incompatible verdict must fail with attestation_stale");

            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert!(written.lock().unwrap().is_empty());
            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_some());
            assert!(state.get_attestation_state().session.is_none());
        }
    }

    #[test]
    fn independent_attestation_session_clocks_enforce_freshness_at_exact_boundaries() {
        #[derive(Clone, Copy)]
        enum SessionClock {
            TpmHeartbeat,
            GpuReattest,
            SessionCap,
        }

        let caps = test_caps();
        for (kind, limit) in [
            (SessionClock::TpmHeartbeat, TPM_HEARTBEAT_INTERVAL),
            (SessionClock::GpuReattest, GPU_REATTEST_INTERVAL),
            (SessionClock::SessionCap, SESSION_CAP),
        ] {
            let make_session = |t0: SystemTime, target_age: Duration| {
                let target_ts = t0 - target_age;
                let fresh_a = t0;
                let fresh_b = t0 - Duration::from_secs(1);
                let (started_at, tpm_heartbeat_at, gpu_reattest_at) = match kind {
                    SessionClock::TpmHeartbeat => (fresh_a, target_ts, fresh_b),
                    SessionClock::GpuReattest => (fresh_a, fresh_b, target_ts),
                    SessionClock::SessionCap => (target_ts, fresh_a, fresh_b),
                };
                assert_ne!(started_at, tpm_heartbeat_at);
                assert_ne!(tpm_heartbeat_at, gpu_reattest_at);
                assert_ne!(started_at, gpu_reattest_at);
                AttestationSession {
                    verdict: make_verdict(
                        TEST_IMAGE_8_PCR,
                        true,
                        GpuStatusAuthorization::OnlineNonce,
                    ),
                    started_at,
                    tpm_heartbeat_at,
                    gpu_reattest_at,
                }
            };

            // -1s boundary: finalization succeeds, clears marker, preserves all 3 distinct
            // timestamps verbatim, completes Window 1, and fails Window 2 after +1s with 0 bytes.
            {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let m0 = clock.now_monotonic();
                let expected_session = make_session(t0, limit - Duration::from_secs(1));
                let admission =
                    ChannelAdmission::admit(GpuStatusAuthorization::OnlineNonce, t0, m0).unwrap();
                let written = Arc::new(Mutex::new(Vec::new()));
                let state = AttestationStateStore::new();
                state.record_attestation_verified(expected_session.clone());

                let mut session = finalize_hosted_v2_session(
                    FreshAdmittedChannelWith {
                        host: "endpoint".to_owned(),
                        stream: ok_empty_v2_stream(written.clone()),
                        session: expected_session.clone(),
                        admission,
                    },
                    "endpoint-credential".to_owned(),
                    "te",
                    TE_PROFILE,
                    journal_path,
                    &state,
                    &caps,
                    None,
                    false,
                    clock.clone(),
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
                .expect("session 1s below cadence limit must finalize");

                assert!(
                    solstone_core_brain::read_transcription_verification(journal_path).is_none()
                );
                assert_eq!(session.session.started_at, expected_session.started_at);
                assert_eq!(
                    session.session.tpm_heartbeat_at,
                    expected_session.tpm_heartbeat_at
                );
                assert_eq!(
                    session.session.gpu_reattest_at,
                    expected_session.gpu_reattest_at
                );

                assert!(
                    session
                        .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                        .is_ok()
                );
                let bytes_after_w1 = written.lock().unwrap().len();

                clock.advance(Duration::from_secs(1));
                let err = session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .unwrap_err();
                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert_eq!(written.lock().unwrap().len(), bytes_after_w1);
            }

            // +0s boundary: finalization fails pre-probe with 0 wire bytes, marker intact,
            // state.session cleared, and prior failure / last_verified preserved bit-for-bit.
            for seed_failure in [false, true] {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let m0 = clock.now_monotonic();
                let (state, prior_verified, _) = seed_store(t0, seed_failure);
                let state_before = state.get_attestation_state();
                let expired_session = make_session(t0, limit);
                let admission =
                    ChannelAdmission::admit(GpuStatusAuthorization::OnlineNonce, t0, m0).unwrap();
                let written = Arc::new(Mutex::new(Vec::new()));

                let err = finalize_hosted_v2_session(
                    FreshAdmittedChannelWith {
                        host: "endpoint".to_owned(),
                        stream: ok_empty_v2_stream(written.clone()),
                        session: expired_session,
                        admission,
                    },
                    "endpoint-credential".to_owned(),
                    "te",
                    TE_PROFILE,
                    journal_path,
                    &state,
                    &caps,
                    None,
                    false,
                    clock,
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| panic!("expired session must have zero service I/O"),
                    },
                )
                .err()
                .expect("session at exact cadence limit must fail pre-probe");

                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert!(written.lock().unwrap().is_empty());
                assert!(
                    solstone_core_brain::read_transcription_verification(journal_path).is_some()
                );
                let snapshot = state.get_attestation_state();
                assert!(snapshot.session.is_none());
                if seed_failure {
                    assert_eq!(snapshot, state_before);
                } else {
                    assert_eq!(snapshot.failure, None);
                    assert_eq!(snapshot.last_verified, Some(prior_verified));
                }
            }
        }
    }

    #[test]
    fn channel_admission_preserved_and_all_offline_clocks_and_headroom_enforced() {
        let caps = test_caps();

        // 1. Aged OfflineSignedAge: establish admits at (T0, M0) and advances clock to
        //    (T0 + 60s, M0 + 60s) before returning. Admission and session timestamps stay
        //    anchored at (T0, M0), windows succeed at +60s and +120s, and fail at +121s.
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let m0 = clock.now_monotonic();
            let deadline = t0 + Duration::from_secs(240);
            let state = AttestationStateStore::new();
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let clock_est = clock.clone();

            let mut session = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock.clone(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    let verdict = make_verdict(
                        TEST_IMAGE_8_PCR,
                        true,
                        GpuStatusAuthorization::OfflineSignedAge {
                            verified_at: t0,
                            deadline,
                        },
                    );
                    let admission = ChannelAdmission::admit(
                        verdict.gpu.status,
                        establish_clock.now_system(),
                        establish_clock.now_monotonic(),
                    )
                    .unwrap();
                    clock_est.advance(Duration::from_secs(60));
                    Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .expect("aged offline admission within 120s window must succeed");

            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_none());
            assert_eq!(session.admission.at_system, t0);
            assert_eq!(session.admission.at_monotonic, m0);
            assert_eq!(session.session.started_at, t0);
            assert_eq!(session.session.tpm_heartbeat_at, t0);
            assert_eq!(session.session.gpu_reattest_at, t0);
            assert_eq!(
                state.get_attestation_state().session,
                Some(session.session.clone())
            );

            assert!(
                session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .is_ok()
            );
            clock.advance(Duration::from_secs(60)); // +120s total
            assert!(
                session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .is_ok()
            );
            let bytes_after_w2 = written.lock().unwrap().len();

            clock.advance(Duration::from_secs(1)); // +121s total
            let err = session
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .unwrap_err();
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert_eq!(written.lock().unwrap().len(), bytes_after_w2);
        }

        // 2. Independent offline clocks (deadline = T0 + 240s, strictly past +121s):
        //    positive +120s wall-only & mono-only twins, plus negative wall-only (+121s),
        //    mono-only (+121s), and backward-wall (-1s) pre-probe and between-window twins.
        #[derive(Clone, Copy)]
        enum OfflineAxis {
            WallOnly,
            MonoOnly,
            BackwardWall,
        }

        for axis in [OfflineAxis::WallOnly, OfflineAxis::MonoOnly] {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            seed_verification_marker(journal_path);

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let clock_est = clock.clone();

            let mut session = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock.clone(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    let verdict = make_verdict(
                        TEST_IMAGE_8_PCR,
                        true,
                        GpuStatusAuthorization::OfflineSignedAge {
                            verified_at: t0,
                            deadline: t0 + Duration::from_secs(240),
                        },
                    );
                    let admission = ChannelAdmission::admit(
                        verdict.gpu.status,
                        establish_clock.now_system(),
                        establish_clock.now_monotonic(),
                    )
                    .unwrap();
                    match axis {
                        OfflineAxis::WallOnly => {
                            clock_est.advance_system(OFFLINE_STATUS_REQUEST_WINDOW)
                        }
                        OfflineAxis::MonoOnly => {
                            clock_est.advance_monotonic(OFFLINE_STATUS_REQUEST_WINDOW)
                        }
                        OfflineAxis::BackwardWall => unreachable!(),
                    }
                    Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .expect("+120s single-axis offline admission must succeed");

            assert!(solstone_core_brain::read_transcription_verification(journal_path).is_none());
            assert!(
                session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .is_ok()
            );
            let bytes_after_w1 = written.lock().unwrap().len();

            match axis {
                OfflineAxis::WallOnly => clock.advance_system(Duration::from_secs(1)),
                OfflineAxis::MonoOnly => clock.advance_monotonic(Duration::from_secs(1)),
                OfflineAxis::BackwardWall => unreachable!(),
            }
            let err = session
                .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                .unwrap_err();
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            assert_eq!(written.lock().unwrap().len(), bytes_after_w1);
        }

        for axis in [
            OfflineAxis::WallOnly,
            OfflineAxis::MonoOnly,
            OfflineAxis::BackwardWall,
        ] {
            // 2a. Pre-probe expiry on single axis
            {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let (state, prior_verified, _) = seed_store(t0, false);
                let written = Arc::new(Mutex::new(Vec::new()));
                let written_ref = written.clone();
                let clock_est = clock.clone();

                let err = open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    journal_path,
                    Path::new("/unused"),
                    &active_config(),
                    &state,
                    &caps,
                    None,
                    clock,
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, establish_clock| {
                        let verdict = make_verdict(
                            TEST_IMAGE_8_PCR,
                            true,
                            GpuStatusAuthorization::OfflineSignedAge {
                                verified_at: t0,
                                deadline: t0 + Duration::from_secs(240),
                            },
                        );
                        let admission = ChannelAdmission::admit(
                            verdict.gpu.status,
                            establish_clock.now_system(),
                            establish_clock.now_monotonic(),
                        )
                        .unwrap();
                        match axis {
                            OfflineAxis::WallOnly => clock_est.advance_system(
                                OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1),
                            ),
                            OfflineAxis::MonoOnly => clock_est.advance_monotonic(
                                OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1),
                            ),
                            OfflineAxis::BackwardWall => {
                                clock_est.rewind_system(Duration::from_secs(1))
                            }
                        }
                        Ok((verdict, admission, ok_empty_v2_stream(written_ref)))
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| panic!("expired offline admission must have zero I/O"),
                    },
                )
                .err()
                .expect("single-axis offline expiry must fail pre-probe");

                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert!(written.lock().unwrap().is_empty());
                assert!(
                    solstone_core_brain::read_transcription_verification(journal_path).is_some()
                );
                let snapshot = state.get_attestation_state();
                assert!(snapshot.session.is_none());
                assert_eq!(snapshot.last_verified, Some(prior_verified));
            }

            // 2b. Between-window expiry on single axis
            {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let state = AttestationStateStore::new();
                let written = Arc::new(Mutex::new(Vec::new()));
                let written_ref = written.clone();

                let mut session = open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    journal_path,
                    Path::new("/unused"),
                    &active_config(),
                    &state,
                    &caps,
                    None,
                    clock.clone(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, establish_clock| {
                        admit_mock(
                            make_verdict(
                                TEST_IMAGE_8_PCR,
                                true,
                                GpuStatusAuthorization::OfflineSignedAge {
                                    verified_at: t0,
                                    deadline: t0 + Duration::from_secs(240),
                                },
                            ),
                            ok_empty_v2_stream(written_ref),
                            establish_clock,
                        )
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
                .expect("fresh offline session must open");

                assert!(
                    session
                        .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                        .is_ok()
                );
                let bytes_after_w1 = written.lock().unwrap().len();

                match axis {
                    OfflineAxis::WallOnly => {
                        clock.advance_system(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1))
                    }
                    OfflineAxis::MonoOnly => clock
                        .advance_monotonic(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1)),
                    OfflineAxis::BackwardWall => clock.rewind_system(Duration::from_secs(1)),
                }
                let err = session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .unwrap_err();
                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert_eq!(written.lock().unwrap().len(), bytes_after_w1);
            }
        }

        // 3. Tight synthetic OfflineUntil(T0 + 5s) paired with non-tight verdict status
        //    proves ChannelAdmission is preserved verbatim (never dropped or re-minted).
        for verdict_is_online in [true, false] {
            let make_non_tight_status = |t0: SystemTime| {
                if verdict_is_online {
                    GpuStatusAuthorization::OnlineNonce
                } else {
                    GpuStatusAuthorization::OfflineSignedAge {
                        verified_at: t0,
                        deadline: t0 + Duration::from_secs(240),
                    }
                }
            };

            // Positive at T0 + 4s -> succeeds, clears marker, Window 1 ok; +1s -> Window 2 fails.
            {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let m0 = clock.now_monotonic();
                let tight_admission = ChannelAdmission {
                    at_system: t0,
                    at_monotonic: m0,
                    status: ChannelStatus::OfflineUntil(t0 + Duration::from_secs(5)),
                };
                let state = AttestationStateStore::new();
                let written = Arc::new(Mutex::new(Vec::new()));
                let written_ref = written.clone();
                let clock_est = clock.clone();

                let mut session = open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    journal_path,
                    Path::new("/unused"),
                    &active_config(),
                    &state,
                    &caps,
                    None,
                    clock.clone(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, _| {
                        clock_est.advance(Duration::from_secs(4));
                        Ok((
                            make_verdict(TEST_IMAGE_8_PCR, true, make_non_tight_status(t0)),
                            tight_admission,
                            ok_empty_v2_stream(written_ref),
                        ))
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
                .expect("tight OfflineUntil at T0+4s must succeed");

                assert!(
                    solstone_core_brain::read_transcription_verification(journal_path).is_none()
                );
                assert_eq!(session.admission, tight_admission);
                assert!(
                    session
                        .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                        .is_ok()
                );
                let bytes_after_w1 = written.lock().unwrap().len();

                clock.advance(Duration::from_secs(1)); // T0 + 5s
                let err = session
                    .recognize_window(&[0.0; 160], &|| Ok(()), &|_| {})
                    .unwrap_err();
                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert_eq!(written.lock().unwrap().len(), bytes_after_w1);
            }

            // Negative pre-probe at T0 + 5s -> fails pre-probe, 0 bytes, marker intact, session cleared.
            {
                let tmp = tempfile::tempdir().unwrap();
                let journal_path = tmp.path();
                seed_verification_marker(journal_path);

                let clock = FakeClock::new();
                let t0 = clock.now_system();
                let m0 = clock.now_monotonic();
                let tight_admission = ChannelAdmission {
                    at_system: t0,
                    at_monotonic: m0,
                    status: ChannelStatus::OfflineUntil(t0 + Duration::from_secs(5)),
                };
                let (state, prior_verified, _) = seed_store(t0, false);
                let written = Arc::new(Mutex::new(Vec::new()));
                let written_ref = written.clone();
                let clock_est = clock.clone();

                let err = open_hosted_v2_session_matching(
                    "te",
                    TE_PROFILE,
                    journal_path,
                    Path::new("/unused"),
                    &active_config(),
                    &state,
                    &caps,
                    None,
                    clock,
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, _| {
                        clock_est.advance(Duration::from_secs(5));
                        Ok((
                            make_verdict(TEST_IMAGE_8_PCR, true, make_non_tight_status(t0)),
                            tight_admission,
                            ok_empty_v2_stream(written_ref),
                        ))
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| panic!("expired tight deadline must have zero I/O"),
                    },
                )
                .err()
                .expect("tight OfflineUntil at T0+5s must fail pre-probe");

                assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
                assert!(written.lock().unwrap().is_empty());
                assert!(
                    solstone_core_brain::read_transcription_verification(journal_path).is_some()
                );
                let snapshot = state.get_attestation_state();
                assert!(snapshot.session.is_none());
                assert_eq!(snapshot.last_verified, Some(prior_verified));
            }
        }

        // 4. Insufficient offline headroom (< 130s: deadline = T0 + 129s) through
        //    open_hosted_v2_session_matching records exact reason_code in state.failure
        //    and transcription_verification, clearing prior live session.
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();

            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, prior_verified, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(
                            TEST_IMAGE_8_PCR,
                            true,
                            GpuStatusAuthorization::OfflineSignedAge {
                                verified_at: t0,
                                deadline: t0 + Duration::from_secs(129),
                            },
                        ),
                        ok_empty_v2_stream(written_ref),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| panic!("insufficient headroom must have zero service I/O"),
                },
            )
            .err()
            .expect("deadline < 130s must fail admission");

            assert_deferred_and_sanitized(&err, "attestation_failed", &[TE_PROFILE]);
            assert!(written.lock().unwrap().is_empty());
            let snapshot = state.get_attestation_state();
            assert!(snapshot.session.is_none());
            assert_eq!(snapshot.last_verified, Some(prior_verified));
            assert_eq!(
                snapshot.failure,
                Some(AttestationFailure {
                    kind: AttestationFailureKind::Failed,
                    reason_code: "status_deadline_insufficient",
                })
            );
            let marker = solstone_core_brain::read_transcription_verification(journal_path)
                .expect("verification marker must record refusal reason");
            assert_eq!(marker.reason, "attestation_rejected");
        }
    }

    #[test]
    fn post_probe_expiry_and_multi_window_reopen_keep_shared_store_honest() {
        let caps = test_caps();

        // 1a. Direct open_hosted_v2_session_matching expires during send_admission_probe
        //     (OfflineUntil +121s, deadline = T0 + 240s).
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let clock_probe = clock.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(
                            TEST_IMAGE_8_PCR,
                            true,
                            GpuStatusAuthorization::OfflineSignedAge {
                                verified_at: t0,
                                deadline: t0 + Duration::from_secs(240),
                            },
                        ),
                        ok_empty_v2_stream(written_ref).with_on_probe(move || {
                            clock_probe
                                .advance(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1));
                        }),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .err()
            .expect("expiry during send_admission_probe must fail post-probe");

            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            let wire = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
            assert!(wire.contains("GET /solstone-admission"));
            assert!(!wire.contains("POST /v2/audio/transcriptions"));
            assert!(state.get_attestation_state().session.is_none());
        }

        // 1b. Direct open_hosted_v2_session_matching expires during post-probe checkpoint
        //     (+TPM_HEARTBEAT_INTERVAL).
        {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            let clock = FakeClock::new();
            let t0 = clock.now_system();
            let (state, _, _) = seed_store(t0, false);
            let written = Arc::new(Mutex::new(Vec::new()));
            let written_ref = written.clone();
            let calls = AtomicUsize::new(0);
            let clock_cp = clock.clone();

            let err = open_hosted_v2_session_matching(
                "te",
                TE_PROFILE,
                journal_path,
                Path::new("/unused"),
                &active_config(),
                &state,
                &caps,
                None,
                clock,
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                        ok_empty_v2_stream(written_ref),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| {
                        if calls.fetch_add(1, Ordering::SeqCst) == 2 {
                            clock_cp.advance(TPM_HEARTBEAT_INTERVAL);
                        }
                        Ok(())
                    },
                    service_io: &|_| {},
                },
            )
            .err()
            .expect("expiry during post-probe checkpoint must fail post-probe");

            assert_eq!(calls.load(Ordering::SeqCst), 3);
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);
            let wire = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
            assert!(wire.contains("GET /solstone-admission"));
            assert!(!wire.contains("POST /v2/audio/transcriptions"));
            assert!(state.get_attestation_state().session.is_none());
        }

        // 2. recognize_retained_audio_with_reopen sharing ONE &AttestationStateStore across
        //    Connection 1 (Connection: close, leaving Conn 1 verified in store) and
        //    Connection 2 under pre-probe expiry, probe-time expiry, and post-probe
        //    checkpoint expiry.
        #[derive(Clone, Copy)]
        enum Conn2Expiry {
            PreProbeExpired,
            DuringAdmissionProbeOffline,
            DuringPostProbeCheckpointTpm,
        }

        let audio_25s = vec![0.0625f32; 400_000];
        for mode in [
            Conn2Expiry::PreProbeExpired,
            Conn2Expiry::DuringAdmissionProbeOffline,
            Conn2Expiry::DuringPostProbeCheckpointTpm,
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let journal_path = tmp.path();
            let shared_state = AttestationStateStore::new();
            let conn_idx = Arc::new(AtomicUsize::new(0));
            let conn1_session: Arc<Mutex<Option<AttestationSession>>> = Arc::new(Mutex::new(None));
            let conn2_written = Arc::new(Mutex::new(Vec::new()));
            let conn2_open_returned_stale = Arc::new(AtomicBool::new(false));
            let mut session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
            let mut pinned = None;

            let conn_idx_cb = conn_idx.clone();
            let conn1_session_cb = conn1_session.clone();
            let conn2_written_cb = conn2_written.clone();
            let conn2_stale_cb = conn2_open_returned_stale.clone();

            let err = recognize_retained_audio_with_reopen(
                &mut session,
                &mut pinned,
                &audio_25s,
                |expected| {
                    let idx = conn_idx_cb.fetch_add(1, Ordering::SeqCst);
                    if idx == 0 {
                        let clock = FakeClock::new();
                        let res = open_hosted_v2_session_matching(
                            "te",
                            TE_PROFILE,
                            journal_path,
                            Path::new("/unused"),
                            &active_config(),
                            &shared_state,
                            &caps,
                            expected,
                            clock,
                            |_| NvattestEnsureStatus::AlreadyInstalled,
                            move |_, _, _, establish_clock| {
                                admit_mock(
                                    make_verdict(
                                        TEST_IMAGE_8_PCR,
                                        true,
                                        GpuStatusAuthorization::OnlineNonce,
                                    ),
                                    EchoingV2Stream::new(
                                        Arc::new(Mutex::new(Vec::new())),
                                        Arc::new(Mutex::new(Vec::new())),
                                        |_, meta| ScriptedResponse {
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
                                                    "text": "ఈ",
                                                    "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                                }))
                                                .unwrap(),
                                                &[("Connection", "close")],
                                            ),
                                            trailing: Trailing::None,
                                        },
                                    ),
                                    establish_clock,
                                )
                            },
                            HostedV2Control {
                                locale: "en-US",
                                observation: None,
                                checkpoint: &|| Ok(()),
                                service_io: &|_| {},
                            },
                        );
                        let opened = res.expect("Connection 1 must succeed");
                        *conn1_session_cb.lock().unwrap() = Some(opened.session.clone());
                        Ok(opened)
                    } else {
                        let expected_conn1 = conn1_session_cb
                            .lock()
                            .unwrap()
                            .clone()
                            .expect("Connection 1 session recorded");
                        assert_eq!(
                            shared_state.get_attestation_state().session,
                            Some(expected_conn1)
                        );
                        if matches!(mode, Conn2Expiry::PreProbeExpired) {
                            seed_verification_marker(journal_path);
                        }

                        let clock = FakeClock::new();
                        let t0 = clock.now_system();
                        let m0 = clock.now_monotonic();
                        let clock_probe = clock.clone();
                        let clock_cp = clock.clone();
                        let cp_calls = AtomicUsize::new(0);
                        let wbuf = conn2_written_cb.clone();

                        let res = open_hosted_v2_session_matching(
                            "te",
                            TE_PROFILE,
                            journal_path,
                            Path::new("/unused"),
                            &active_config(),
                            &shared_state,
                            &caps,
                            expected,
                            clock,
                            |_| NvattestEnsureStatus::AlreadyInstalled,
                            move |_, _, _, establish_clock| match mode {
                                Conn2Expiry::PreProbeExpired => {
                                    let verdict = make_verdict(
                                        TEST_IMAGE_8_PCR,
                                        true,
                                        GpuStatusAuthorization::OnlineNonce,
                                    );
                                    let admission = ChannelAdmission::admit(
                                        verdict.gpu.status,
                                        t0 - TPM_HEARTBEAT_INTERVAL,
                                        m0,
                                    )
                                    .unwrap();
                                    Ok((verdict, admission, ok_empty_v2_stream(wbuf)))
                                }
                                Conn2Expiry::DuringAdmissionProbeOffline => admit_mock(
                                    make_verdict(
                                        TEST_IMAGE_8_PCR,
                                        true,
                                        GpuStatusAuthorization::OfflineSignedAge {
                                            verified_at: t0,
                                            deadline: t0 + Duration::from_secs(240),
                                        },
                                    ),
                                    ok_empty_v2_stream(wbuf).with_on_probe(move || {
                                        clock_probe.advance(
                                            OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1),
                                        );
                                    }),
                                    establish_clock,
                                ),
                                Conn2Expiry::DuringPostProbeCheckpointTpm => admit_mock(
                                    make_verdict(
                                        TEST_IMAGE_8_PCR,
                                        true,
                                        GpuStatusAuthorization::OnlineNonce,
                                    ),
                                    ok_empty_v2_stream(wbuf),
                                    establish_clock,
                                ),
                            },
                            HostedV2Control {
                                locale: "en-US",
                                observation: None,
                                checkpoint: &|| {
                                    if cp_calls.fetch_add(1, Ordering::SeqCst) == 2
                                        && matches!(mode, Conn2Expiry::DuringPostProbeCheckpointTpm)
                                    {
                                        clock_cp.advance(TPM_HEARTBEAT_INTERVAL);
                                    }
                                    Ok(())
                                },
                                service_io: &|_| {},
                            },
                        );
                        if matches!(
                            res,
                            Err(TranscribeError::ConfidentialDeferred { ref reason, .. })
                                if reason == "attestation_stale"
                        ) {
                            conn2_stale_cb.store(true, Ordering::SeqCst);
                        }
                        if matches!(mode, Conn2Expiry::DuringPostProbeCheckpointTpm) {
                            assert_eq!(cp_calls.load(Ordering::SeqCst), 3);
                        }
                        res
                    }
                },
                &|| Ok(()),
                &|_| {},
            )
            .unwrap_err();

            assert_eq!(conn_idx.load(Ordering::SeqCst), 2);
            assert!(
                conn2_open_returned_stale.load(Ordering::SeqCst),
                "open_hosted_v2_session_matching itself must return attestation_stale"
            );
            assert_deferred_and_sanitized(&err, "attestation_stale", &[TE_PROFILE]);

            let snapshot = shared_state.get_attestation_state();
            assert!(snapshot.session.is_none());

            let conn2_bytes = conn2_written.lock().unwrap().clone();
            match mode {
                Conn2Expiry::PreProbeExpired => {
                    assert!(conn2_bytes.is_empty());
                    assert!(
                        solstone_core_brain::read_transcription_verification(journal_path)
                            .is_some()
                    );
                    assert_eq!(snapshot.last_verified, *conn1_session.lock().unwrap());
                }
                Conn2Expiry::DuringAdmissionProbeOffline
                | Conn2Expiry::DuringPostProbeCheckpointTpm => {
                    let wire = String::from_utf8_lossy(&conn2_bytes);
                    assert!(wire.contains("GET /solstone-admission"));
                    assert!(!wire.contains("POST /v2/audio/transcriptions"));
                }
            }
        }
    }

    #[test]
    fn exact_pcm16_predicate_matches_every_i16_and_flags_non_roundtrip_and_non_finite_priority() {
        // Every single i16 grid value round-trips bit-exact through the real
        // audio_to_wav_bytes encoder and back via i16 / 32768.0.
        let all_grid: Vec<f32> = (i16::MIN..=i16::MAX)
            .map(|q| f32::from(q) * (1.0_f32 / 32_768.0_f32))
            .collect();
        let wav = audio_to_wav_bytes(&all_grid, 16_000).expect("encode all 65,536 i16 values");
        let pcm_bytes = &wav[44..];
        assert_eq!(pcm_bytes.len(), all_grid.len() * 2);
        for ((&sample, chunk), q) in all_grid
            .iter()
            .zip(pcm_bytes.chunks_exact(2))
            .zip(i16::MIN..=i16::MAX)
        {
            let encoded_i16 = i16::from_le_bytes([chunk[0], chunk[1]]);
            let reconstructed = f32::from(encoded_i16) * (1.0_f32 / 32_768.0_f32);
            assert_eq!(
                reconstructed.to_bits(),
                sample.to_bits(),
                "real audio_to_wav_bytes must round-trip i16={q} bit-identically"
            );
            assert!(
                is_exact_pcm16_sample(sample),
                "i16={q} sample={sample:?} must be exact PCM16"
            );
        }
        assert_eq!(
            classify_v2_samples(&golden_tone_f32()).unwrap(),
            HostedV2SampleFormat::Pcm16Wav
        );
        assert_eq!(
            classify_v2_samples(&[]).unwrap(),
            HostedV2SampleFormat::Pcm16Wav
        );

        // Non-round-trip finite samples and 1-ULP off-grid neighbors require pcm_f32le.
        let mut non_pcm16_cases = vec![
            -0.0_f32,
            1.0_f32,
            1.001_04_f32,
            -1.001_04_f32,
            0.05_f32,
            0.123_456_79_f32,
            f32::from_bits(0x0000_0001),
            f32::from_bits(0x8000_0001),
            f32::MAX,
            f32::MIN,
        ];
        for anchor in [
            0.0_f32,
            1.0_f32 / 32_768.0_f32,
            -1.0_f32 / 32_768.0_f32,
            -1.0_f32,
            32_767.0_f32 / 32_768.0_f32,
        ] {
            let bits = anchor.to_bits();
            if anchor != 0.0_f32 {
                non_pcm16_cases.push(f32::from_bits(bits - 1));
            }
            non_pcm16_cases.push(f32::from_bits(bits + 1));
        }
        for non_pcm16 in non_pcm16_cases {
            assert!(
                !is_exact_pcm16_sample(non_pcm16),
                "sample {non_pcm16:?} (bits={:#010x}) must require pcm_f32le",
                non_pcm16.to_bits()
            );
            assert_eq!(
                classify_v2_samples(&[0.0_f32, non_pcm16, 0.25_f32]).unwrap(),
                HostedV2SampleFormat::PcmF32Le
            );
        }

        // Non-finite samples ALWAYS fail with hosted_transcribe_rejected, even after a non-PCM16 sample.
        for bad in [
            vec![f32::NAN],
            vec![0.123_456_79_f32, f32::NAN],
            vec![0.123_456_79_f32, f32::INFINITY],
            vec![0.123_456_79_f32, f32::NEG_INFINITY],
        ] {
            let err = classify_v2_samples(&bad).unwrap_err();
            assert_deferred_and_sanitized(&err, "hosted_transcribe_rejected", &[]);
        }
    }

    #[test]
    fn adaptive_request_encoding_response_contract_and_30s_f32le_budget() {
        let legacy_tuple = HostedSpeechCapability {
            sample_input: HostedV2SampleInput::Pcm16WavOnly,
            ..HostedSpeechCapability::from(TEST_TUPLES[0])
        };
        let lossless_tuple = HostedSpeechCapability::from(TEST_TUPLES[0]);

        // 1. Exact PCM16 input emits compact legacy 7-key request even on Pcm16OrF32Le peer.
        let tone = golden_tone_f32();
        let req_legacy = prepare_v2_window_request(&tone, &legacy_tuple).unwrap();
        let req_lossless_pcm = prepare_v2_window_request(&tone, &lossless_tuple).unwrap();
        assert_eq!(req_legacy.sample_format, HostedV2SampleFormat::Pcm16Wav);
        assert_eq!(
            req_lossless_pcm.sample_format,
            HostedV2SampleFormat::Pcm16Wav
        );
        assert_eq!(req_legacy.audio_sha256, GOLDEN_TONE_SHA256);
        assert_eq!(req_lossless_pcm.audio_sha256, GOLDEN_TONE_SHA256);
        let pcm_meta = extract_meta_json(&req_lossless_pcm.body);
        assert_eq!(pcm_meta.as_object().unwrap().len(), 7);
        assert!(pcm_meta.get("sample_format").is_none());

        // Legacy 9-key 200 OK passes; unexpected sample_format on legacy response is rejected.
        let legacy_ok = json!({
            "protocol_version": 2,
            "request_id": req_lossless_pcm.request_id,
            "profile_id": TE_PROFILE,
            "sample_rate": 16_000,
            "samples_len": 16_000,
            "audio_sha256": GOLDEN_TONE_SHA256,
            "precision": "token_onset",
            "text": "",
            "fragments": []
        });
        assert!(
            parse_v2_response(
                200,
                &serde_json::to_vec(&legacy_ok).unwrap(),
                &req_lossless_pcm
            )
            .is_ok()
        );
        let mut legacy_extra_fmt = legacy_ok.clone();
        legacy_extra_fmt["sample_format"] = json!("pcm16_wav");
        let err_extra = parse_v2_response(
            200,
            &serde_json::to_vec(&legacy_extra_fmt).unwrap(),
            &req_lossless_pcm,
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_extra, "hosted_v2_contract_failed", &[]);

        // 2. Resampled / overshoot input fails closed on Pcm16WavOnly and uses pcm_f32le on Pcm16OrF32Le.
        let resampled = vec![0.123_456_79_f32, -1.001_04_f32, 1.001_04_f32, -0.0_f32];
        let err_legacy = prepare_v2_window_request(&resampled, &legacy_tuple).unwrap_err();
        assert_prerequisite_deferred_and_sanitized(
            &err_legacy,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );

        let req_f32 = prepare_v2_window_request(&resampled, &lossless_tuple).unwrap();
        assert_eq!(req_f32.sample_format, HostedV2SampleFormat::PcmF32Le);
        let expected_f32_bytes: Vec<u8> = resampled.iter().flat_map(|s| s.to_le_bytes()).collect();
        let expected_sha = hex_encode_lower(&Sha256::digest(&expected_f32_bytes));
        assert_eq!(req_f32.audio_sha256, expected_sha);
        let f32_meta = extract_meta_json(&req_f32.body);
        assert_eq!(f32_meta.as_object().unwrap().len(), 8);
        assert_eq!(f32_meta["sample_format"], "pcm_f32le");
        assert_eq!(f32_meta["audio_sha256"], expected_sha);
        let body_text = String::from_utf8_lossy(&req_f32.body);
        assert!(body_text.contains("filename=\"audio.f32le\""));
        assert!(body_text.contains("Content-Type: application/octet-stream"));
        assert!(
            req_f32
                .body
                .windows(expected_f32_bytes.len())
                .any(|w| w == expected_f32_bytes.as_slice()),
            "exact f32le bytes must appear verbatim in multipart body"
        );

        // 10-key response with matching sample_format succeeds; missing or wrong sample_format fails closed.
        let f32_ok = json!({
            "protocol_version": 2,
            "request_id": req_f32.request_id,
            "profile_id": TE_PROFILE,
            "sample_rate": 16_000,
            "samples_len": resampled.len(),
            "audio_sha256": expected_sha,
            "sample_format": "pcm_f32le",
            "precision": "token_onset",
            "text": "",
            "fragments": []
        });
        assert!(parse_v2_response(200, &serde_json::to_vec(&f32_ok).unwrap(), &req_f32).is_ok());

        let mut f32_missing_fmt = f32_ok.clone();
        f32_missing_fmt
            .as_object_mut()
            .unwrap()
            .remove("sample_format");
        let err_missing = parse_v2_response(
            200,
            &serde_json::to_vec(&f32_missing_fmt).unwrap(),
            &req_f32,
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_missing, "hosted_v2_contract_failed", &[]);

        let mut f32_wrong_fmt = f32_ok;
        f32_wrong_fmt["sample_format"] = json!("pcm16_wav");
        let err_wrong =
            parse_v2_response(200, &serde_json::to_vec(&f32_wrong_fmt).unwrap(), &req_f32)
                .unwrap_err();
        assert_deferred_and_sanitized(&err_wrong, "hosted_v2_contract_failed", &[]);

        // 400 sample_format_unsupported maps to hosted_v2_contract_failed.
        let err_400 = parse_v2_response(
            400,
            br#"{"error":"bad","reason":"sample_format_unsupported"}"#,
            &req_f32,
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_400, "hosted_v2_contract_failed", &[]);

        // 3. Full 15 s Indic and 30 s Transducer requests fit within existing 2 MiB wire limit
        //    and allocate exact Vec capacity (zero Vec growth / doubling on either format).
        let req_15s_pcm = prepare_v2_window_request(&vec![0.0_f32; 240_000], &lossless_tuple)
            .expect("15s pcm16_wav must succeed");
        assert_eq!(req_15s_pcm.sample_format, HostedV2SampleFormat::Pcm16Wav);
        assert_eq!(req_15s_pcm.body.capacity(), req_15s_pcm.body.len());

        let req_15s_f32 =
            prepare_v2_window_request(&vec![0.123_456_79_f32; 240_000], &lossless_tuple)
                .expect("15s pcm_f32le must succeed");
        assert_eq!(req_15s_f32.sample_format, HostedV2SampleFormat::PcmF32Le);
        assert_eq!(req_15s_f32.body.capacity(), req_15s_f32.body.len());

        let tuple_30s = HostedSpeechCapability {
            language_tag: "th".to_owned(),
            profile_id: "pathumma-0.6b-ext2-r1-th".to_owned(),
            max_window_samples: 480_000,
            overlap_samples: 24_000,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            ..lossless_tuple
        };
        let req_30s_pcm = prepare_v2_window_request(&vec![0.0_f32; 480_000], &tuple_30s)
            .expect("30s pcm16_wav must fit existing 2 MiB wire bound");
        assert_eq!(req_30s_pcm.sample_format, HostedV2SampleFormat::Pcm16Wav);
        assert!(req_30s_pcm.body.len() <= MAX_V2_REQUEST_BODY_BYTES);
        assert_eq!(req_30s_pcm.body.capacity(), req_30s_pcm.body.len());

        let req_30s = prepare_v2_window_request(&vec![0.123_456_79_f32; 480_000], &tuple_30s)
            .expect("30s pcm_f32le must fit existing 2 MiB wire bound");
        assert_eq!(req_30s.sample_format, HostedV2SampleFormat::PcmF32Le);
        assert!(req_30s.body.len() <= MAX_V2_REQUEST_BODY_BYTES);
        assert_eq!(req_30s.body.capacity(), req_30s.body.len());

        // 4. Pre-allocation 2 MiB cap rejects oversized pcm_f32le bodies before body allocation.
        let oversized_tuple = HostedSpeechCapability {
            max_window_samples: 600_000,
            ..tuple_30s
        };
        let err_oversized =
            prepare_v2_window_request(&vec![0.123_456_79_f32; 525_000], &oversized_tuple)
                .unwrap_err();
        assert_deferred_and_sanitized(&err_oversized, "hosted_transcribe_rejected", &[]);
    }

    #[test]
    fn exact_sample_peer_gating_pre_channel_post_attestation_and_reconnect_anti_downgrade() {
        let pcr_legacy = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let legacy_tuple = HostedSpeechCapabilityTuple {
            image_pcr_sha256: pcr_legacy,
            sample_input: HostedV2SampleInput::Pcm16WavOnly,
            ..TEST_TUPLES[0]
        };
        let lossless_tuple = TEST_TUPLES[0];

        // 1. Pre-channel deferral when only a Pcm16WavOnly image is admitted: 0 establish attempts.
        let legacy_only_caps =
            HostedSpeechCapabilities::from_compiled_tuples(&[legacy_tuple], false);
        let establishes = AtomicUsize::new(0);
        let err_pre = open_hosted_v2_session_for_input(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &legacy_only_caps,
            None,
            true,
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _, _| -> Result<(CompositeVerdict, ChannelAdmission, MockV2Stream), &'static str> {
                establishes.fetch_add(1, Ordering::SeqCst);
                unreachable!("must defer before channel open");
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .err()
        .expect("legacy-only capability table must defer pre-channel for exact f32");
        assert_prerequisite_deferred_and_sanitized(
            &err_pre,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );
        assert_eq!(establishes.load(Ordering::SeqCst), 0);

        // 2. Post-attestation pre-probe deferral during mixed fleet: table admits both legacy
        //    and lossless PCRs, peer attests legacy PCR -> 0 probe/audio bytes written.
        let mixed_caps =
            HostedSpeechCapabilities::from_compiled_tuples(&[legacy_tuple, lossless_tuple], false);
        let written = Arc::new(Mutex::new(Vec::new()));
        let written_cb = written.clone();
        let err_post = open_hosted_v2_session_for_input(
            "te",
            TE_PROFILE,
            Path::new("/unused"),
            Path::new("/unused"),
            &active_config(),
            &AttestationStateStore::new(),
            &mixed_caps,
            None,
            true,
            FakeClock::new(),
            |_| NvattestEnsureStatus::AlreadyInstalled,
            move |_, _, _, establish_clock| {
                admit_mock(
                    make_verdict(pcr_legacy, true, GpuStatusAuthorization::OnlineNonce),
                    MockV2Stream::new(Vec::new(), written_cb, Arc::new(Mutex::new(Vec::new()))),
                    establish_clock,
                )
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .err()
        .expect("mixed table attesting legacy peer must defer pre-probe for exact f32");
        assert_prerequisite_deferred_and_sanitized(
            &err_post,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );
        assert!(
            written.lock().unwrap().is_empty(),
            "zero probe or audio bytes may be written on legacy peer"
        );

        // 3. Reconnect mid-recording for resampled 25s audio: Connection 1 attests lossless peer
        //    and returns Connection: close; Connection 2 attests legacy peer -> aborts pre-probe
        //    with hosted_exact_samples_unsupported and 0 bytes written on Connection 2.
        let resampled_25s = vec![0.123_456_79_f32; 400_000];
        let conn_idx = Arc::new(AtomicUsize::new(0));
        let conn2_written = Arc::new(Mutex::new(Vec::new()));
        let mut session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
        let mut pinned = None;
        let conn_idx_cb = conn_idx.clone();
        let conn2_written_cb = conn2_written.clone();

        let err_reconnect = recognize_retained_audio_with_reopen(
            &mut session,
            &mut pinned,
            &resampled_25s,
            |expected| {
                let idx = conn_idx_cb.fetch_add(1, Ordering::SeqCst);
                let wbuf = if idx == 0 {
                    Arc::new(Mutex::new(Vec::new()))
                } else {
                    conn2_written_cb.clone()
                };
                open_hosted_v2_session_for_input(
                    "te",
                    TE_PROFILE,
                    Path::new("/unused"),
                    Path::new("/unused"),
                    &active_config(),
                    &AttestationStateStore::new(),
                    &mixed_caps,
                    expected,
                    true,
                    FakeClock::new(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, establish_clock| {
                        let pcr = if idx == 0 {
                            TEST_IMAGE_8_PCR
                        } else {
                            pcr_legacy
                        };
                        admit_mock(
                            make_verdict(pcr, true, GpuStatusAuthorization::OnlineNonce),
                            EchoingV2Stream::new(wbuf, Arc::new(Mutex::new(Vec::new())), |_, meta| {
                                ScriptedResponse {
                                    raw_bytes: http_resp(
                                        200,
                                        &serde_json::to_vec(&json!({
                                            "protocol_version": 2,
                                            "request_id": meta["request_id"],
                                            "profile_id": TE_PROFILE,
                                            "sample_rate": 16_000,
                                            "samples_len": meta["samples_len"],
                                            "audio_sha256": meta["audio_sha256"],
                                            "sample_format": meta["sample_format"],
                                            "precision": "token_onset",
                                            "text": "ఈ",
                                            "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                        }))
                                        .unwrap(),
                                        &[("Connection", "close")],
                                    ),
                                    trailing: Trailing::None,
                                }
                            }),
                            establish_clock,
                        )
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
        assert_eq!(conn_idx.load(Ordering::SeqCst), 2);
        assert_prerequisite_deferred_and_sanitized(
            &err_reconnect,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );
        assert!(
            conn2_written.lock().unwrap().is_empty(),
            "zero bytes may be written on downgraded reconnect peer"
        );

        // 4. Reusing an already-open Pcm16WavOnly session for a later resampled interval fails
        //    closed with hosted_exact_samples_unsupported and 0 wire bytes written.
        let legacy_written = Arc::new(Mutex::new(Vec::new()));
        let legacy_written_cb = legacy_written.clone();
        let mut legacy_session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = Some(
            open_hosted_v2_session_for_input(
                "te",
                TE_PROFILE,
                Path::new("/unused"),
                Path::new("/unused"),
                &active_config(),
                &AttestationStateStore::new(),
                &legacy_only_caps,
                None,
                false,
                FakeClock::new(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    admit_mock(
                        make_verdict(pcr_legacy, true, GpuStatusAuthorization::OnlineNonce),
                        EchoingV2Stream::new(
                            legacy_written_cb,
                            Arc::new(Mutex::new(Vec::new())),
                            |_, _| panic!("legacy session must never receive resampled window"),
                        ),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .unwrap(),
        );
        let bytes_after_probe = legacy_written.lock().unwrap().len();
        let mut legacy_pinned = Some(HostedSpeechCapability::from(legacy_tuple));
        let err_reuse = recognize_retained_audio_with_reopen(
            &mut legacy_session,
            &mut legacy_pinned,
            &[0.123_456_79_f32; 160],
            |_| panic!("must not reopen when active legacy session fails exact-sample check"),
            &|| Ok(()),
            &|_| {},
        )
        .unwrap_err();
        assert_prerequisite_deferred_and_sanitized(
            &err_reuse,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );
        assert_eq!(legacy_written.lock().unwrap().len(), bytes_after_probe);

        // 5. Direct HostedV2Session::recognize_retained_audio on an open Pcm16WavOnly session
        //    rejects a multi-window slice [exact PCM16 w0 | resampled f32 w1] BEFORE transmitting w0.
        let mut mixed_windows = vec![0.0_f32; 240_000];
        mixed_windows.extend(std::iter::repeat_n(0.123_456_79_f32, 16_000));
        let err_direct = legacy_session
            .as_mut()
            .unwrap()
            .recognize_retained_audio(&mixed_windows, &|| Ok(()), &|_| {})
            .unwrap_err();
        assert_prerequisite_deferred_and_sanitized(
            &err_direct,
            "hosted_exact_samples_unsupported",
            &[TE_PROFILE],
        );
        assert_eq!(legacy_written.lock().unwrap().len(), bytes_after_probe);

        // 6. Native 16 kHz exact-PCM16 multi-window audio reconnects seamlessly across a mixed
        //    rolling-upgrade fleet in BOTH directions (Pcm16OrF32Le -> Pcm16WavOnly and
        //    Pcm16WavOnly -> Pcm16OrF32Le) using the legacy 7-key/9-key PCM16 wire contract.
        let native_25s = vec![0.0_f32; 400_000];
        for (first_pcr, second_pcr) in [
            (TEST_IMAGE_8_PCR, pcr_legacy),
            (pcr_legacy, TEST_IMAGE_8_PCR),
        ] {
            let dir_idx = Arc::new(AtomicUsize::new(0));
            let dir_metas = Arc::new(Mutex::new(Vec::new()));
            let mut dir_session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
            let mut dir_pinned = None;
            let dir_idx_cb = dir_idx.clone();
            let dir_metas_cb = dir_metas.clone();

            let (rec, _) = recognize_retained_audio_with_reopen(
                &mut dir_session,
                &mut dir_pinned,
                &native_25s,
                |expected| {
                    let idx = dir_idx_cb.fetch_add(1, Ordering::SeqCst);
                    let pcr = if idx == 0 { first_pcr } else { second_pcr };
                    let metas_inner = dir_metas_cb.clone();
                    open_hosted_v2_session_for_input(
                        "te",
                        TE_PROFILE,
                        Path::new("/unused"),
                        Path::new("/unused"),
                        &active_config(),
                        &AttestationStateStore::new(),
                        &mixed_caps,
                        expected,
                        false,
                        FakeClock::new(),
                        |_| NvattestEnsureStatus::AlreadyInstalled,
                        move |_, _, _, establish_clock| {
                            admit_mock(
                                make_verdict(pcr, true, GpuStatusAuthorization::OnlineNonce),
                                EchoingV2Stream::new(
                                    Arc::new(Mutex::new(Vec::new())),
                                    metas_inner,
                                    |_, meta| {
                                        assert!(meta.get("sample_format").is_none());
                                        ScriptedResponse {
                                            raw_bytes: http_resp(
                                                200,
                                                &serde_json::to_vec(&json!({
                                                    "protocol_version": 2,
                                                    "request_id": meta["request_id"],
                                                    "profile_id": TE_PROFILE,
                                                    "sample_rate": 16_000,
                                                    "samples_len": meta["samples_len"],
                                                    "audio_sha256": meta["audio_sha256"],
                                                    "precision": "token_onset",
                                                    "text": "ఈ",
                                                    "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                                }))
                                                .unwrap(),
                                                &[("Connection", "close")],
                                            ),
                                            trailing: Trailing::None,
                                        }
                                    },
                                ),
                                establish_clock,
                            )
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
            .expect("native 16 kHz exact-PCM16 must reconnect cleanly across mixed fleet");
            assert_eq!(dir_idx.load(Ordering::SeqCst), 2);
            assert_eq!(dir_metas.lock().unwrap().len(), 2);
            assert_eq!(rec.text, "ఈ");
        }

        // 7. Live HTTP 400 sample_format_unsupported poisons the active HostedV2Session inside
        //    recognize_retained_audio_with_reopen with zero reconnects and zero PCM16 fallback.
        let poison_idx = Arc::new(AtomicUsize::new(0));
        let poison_metas = Arc::new(Mutex::new(Vec::new()));
        let mut poison_session: Option<HostedV2Session<EchoingV2Stream, FakeClock>> = None;
        let mut poison_pinned = None;
        let poison_idx_cb = poison_idx.clone();
        let poison_metas_cb = poison_metas.clone();
        let err_400 = recognize_retained_audio_with_reopen(
            &mut poison_session,
            &mut poison_pinned,
            &[0.123_456_79_f32; 160],
            |expected| {
                poison_idx_cb.fetch_add(1, Ordering::SeqCst);
                let metas_inner = poison_metas_cb.clone();
                open_hosted_v2_session_for_input(
                    "te",
                    TE_PROFILE,
                    Path::new("/unused"),
                    Path::new("/unused"),
                    &active_config(),
                    &AttestationStateStore::new(),
                    &mixed_caps,
                    expected,
                    true,
                    FakeClock::new(),
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    move |_, _, _, establish_clock| {
                        admit_mock(
                            make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                            EchoingV2Stream::new(
                                Arc::new(Mutex::new(Vec::new())),
                                metas_inner,
                                |_, meta| {
                                    assert_eq!(meta["sample_format"], "pcm_f32le");
                                    ScriptedResponse {
                                        raw_bytes: http_resp(
                                            400,
                                            br#"{"protocol_version":2,"reason":"sample_format_unsupported","error":"unsupported sample_format"}"#,
                                            &[],
                                        ),
                                        trailing: Trailing::None,
                                    }
                                },
                            ),
                            establish_clock,
                        )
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
        assert_deferred_and_sanitized(&err_400, "hosted_v2_contract_failed", &[]);
        assert_eq!(poison_idx.load(Ordering::SeqCst), 1);
        assert_eq!(poison_metas.lock().unwrap().len(), 1);
        assert!(
            poison_session
                .as_ref()
                .expect("poisoned session retained")
                .is_poisoned()
        );
        // Subsequent call on the poisoned session refuses reopen without any fallback send.
        let err_after_poison = recognize_retained_audio_with_reopen(
            &mut poison_session,
            &mut poison_pinned,
            &[0.0_f32; 160],
            |_| panic!("must never reopen after 400 sample_format_unsupported poisoned session"),
            &|| Ok(()),
            &|_| {},
        )
        .unwrap_err();
        assert_deferred_and_sanitized(&err_after_poison, "hosted_transcribe_unreachable", &[]);
    }

    #[test]
    fn shared_overlap_reconciliation_fixes_shifted_seams_and_preserves_repeated_phrases() {
        // Exercise both HostedV2Session::recognize_retained_audio and
        // recognize_retained_audio_with_reopen across 15 s Indic CTC (te/hi) and
        // 30 s transducer (zh-Hans/th) windows with onset drift across the midpoint cut,
        // plus a genuine repeated-phrase negative twin.
        let cases: &[(
            &'static str,
            &'static str,
            u32,
            usize,
            Value,
            Value,
            &'static str,
        )] = &[
            // 1. Telugu 15 s window (cut @ 14.25 s = 228_000; win1 starts @ 216_000):
            //    "నం" shifts from 14.24 s (win0) to 14.32 s (win1) -> must NOT duplicate into "మనంనం".
            (
                "te",
                TE_PROFILE,
                240_000,
                320_000,
                json!([
                    {"join": " మ", "start_sample": 224_000, "end_sample": 224_000, "confidence": null},
                    {"join": "నం", "start_sample": 227_840, "end_sample": 227_840, "confidence": null},
                    {"join": " ఇ", "start_sample": 230_400, "end_sample": 230_400, "confidence": null},
                    {"join": "క్కడ", "start_sample": 232_960, "end_sample": 232_960, "confidence": null}
                ]),
                json!([
                    {"join": "మ", "start_sample": 8_320, "end_sample": 8_320, "confidence": null},
                    {"join": "నం", "start_sample": 13_120, "end_sample": 13_120, "confidence": null},
                    {"join": " ఇ", "start_sample": 14_720, "end_sample": 14_720, "confidence": null},
                    {"join": "క్కడ", "start_sample": 17_280, "end_sample": 17_280, "confidence": null},
                    {"join": " ఉన్నాం", "start_sample": 32_000, "end_sample": 32_000, "confidence": null}
                ]),
                "మనం ఇక్కడ ఉన్నాం",
            ),
            // 2. Hindi 15 s window (cut @ 14.25 s): loanword "इनबॉक्स" straddles cut with shift.
            (
                "hi",
                HI_PROFILE,
                240_000,
                320_000,
                json!([
                    {"join": " इन", "start_sample": 225_280, "end_sample": 225_280, "confidence": null},
                    {"join": "बॉक्स", "start_sample": 227_840, "end_sample": 227_840, "confidence": null},
                    {"join": " में", "start_sample": 232_960, "end_sample": 232_960, "confidence": null}
                ]),
                json!([
                    {"join": "इन", "start_sample": 9_600, "end_sample": 9_600, "confidence": null},
                    {"join": "बॉक्स", "start_sample": 12_800, "end_sample": 12_800, "confidence": null},
                    {"join": " में", "start_sample": 17_280, "end_sample": 17_280, "confidence": null},
                    {"join": " है", "start_sample": 28_800, "end_sample": 28_800, "confidence": null}
                ]),
                "इनबॉक्स में है",
            ),
            // 3. Mandarin 30 s window (cut @ 29.25 s = 468_000; win1 starts @ 456_000):
            //    Han char "语" shifts past 29.25 s in win1 -> must NOT duplicate into "也是英语语方向为主".
            (
                "zh-Hans",
                "x-asr-zh-en-ext2-r1-zh-hans",
                480_000,
                512_000,
                json!([
                    {"join": "也", "start_sample": 462_400, "end_sample": 462_400, "confidence": null},
                    {"join": "是", "start_sample": 464_000, "end_sample": 464_000, "confidence": null},
                    {"join": "英", "start_sample": 465_600, "end_sample": 465_600, "confidence": null},
                    {"join": "语", "start_sample": 467_520, "end_sample": 467_520, "confidence": null},
                    {"join": "方", "start_sample": 470_400, "end_sample": 470_400, "confidence": null}
                ]),
                json!([
                    {"join": "英", "start_sample": 10_240, "end_sample": 10_240, "confidence": null},
                    {"join": "语", "start_sample": 13_440, "end_sample": 13_440, "confidence": null},
                    {"join": "方", "start_sample": 15_360, "end_sample": 15_360, "confidence": null},
                    {"join": "向", "start_sample": 19_200, "end_sample": 19_200, "confidence": null},
                    {"join": "为", "start_sample": 22_400, "end_sample": 22_400, "confidence": null},
                    {"join": "主", "start_sample": 25_600, "end_sample": 25_600, "confidence": null}
                ]),
                "也是英语方向为主",
            ),
            // 4. Negative twin: genuine repeated phrase "చాలా చాలా" at distinct timestamps around
            //    the 14.25 s cut must be preserved twice rather than collapsed.
            (
                "te",
                TE_PROFILE,
                240_000,
                320_000,
                json!([
                    {"join": " చాలా", "start_sample": 220_800, "end_sample": 220_800, "confidence": null},
                    {"join": " చాలా", "start_sample": 227_200, "end_sample": 227_200, "confidence": null},
                    {"join": " బాగుంది", "start_sample": 233_600, "end_sample": 233_600, "confidence": null}
                ]),
                json!([
                    {"join": "చాలా", "start_sample": 4_800, "end_sample": 4_800, "confidence": null},
                    {"join": " చాలా", "start_sample": 11_200, "end_sample": 11_200, "confidence": null},
                    {"join": " బాగుంది", "start_sample": 17_600, "end_sample": 17_600, "confidence": null},
                    {"join": " ఇక్కడ", "start_sample": 32_000, "end_sample": 32_000, "confidence": null}
                ]),
                "చాలా చాలా బాగుంది ఇక్కడ",
            ),
        ];

        for &(lang, profile_id, max_win, total_samples, ref f0, ref f1, expected_text) in cases {
            let cap = HostedSpeechCapability {
                image_pcr_sha256: TEST_IMAGE_8_PCR.to_owned(),
                language_tag: lang.to_owned(),
                profile_id: profile_id.to_owned(),
                protocol_version: 2,
                sample_rate: 16_000,
                max_window_samples: max_win,
                overlap_samples: 24_000,
                precision: HostedV2Precision::TokenOnset,
                sample_input: HostedV2SampleInput::Pcm16OrF32Le,
            };
            let caps = HostedSpeechCapabilities::with_capability(cap.clone());
            let pcm = vec![0.0625_f32; total_samples];

            let build_body = |profile_id: &str, frags: &Value, meta: &Value| {
                let text: String = frags
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f["join"].as_str().unwrap())
                    .collect::<String>()
                    .trim()
                    .to_owned();
                http_resp(
                    200,
                    &serde_json::to_vec(&json!({
                        "protocol_version": 2,
                        "request_id": meta["request_id"],
                        "profile_id": profile_id,
                        "sample_rate": 16_000,
                        "samples_len": meta["samples_len"],
                        "audio_sha256": meta["audio_sha256"],
                        "precision": "token_onset",
                        "text": text,
                        "fragments": frags,
                    }))
                    .unwrap(),
                    &[],
                )
            };

            // Path A: HostedV2Session::recognize_retained_audio
            let f0_a = f0.clone();
            let f1_a = f1.clone();
            let mut session = open_hosted_v2_session_with(
                lang,
                profile_id,
                Path::new("/unused"),
                Path::new("/unused"),
                &active_config(),
                &AttestationStateStore::new(),
                &caps,
                FakeClock::new(),
                |_| NvattestEnsureStatus::AlreadyInstalled,
                move |_, _, _, establish_clock| {
                    let f0_s = f0_a.clone();
                    let f1_s = f1_a.clone();
                    admit_mock(
                        make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                        EchoingV2Stream::new(
                            Arc::new(Mutex::new(Vec::new())),
                            Arc::new(Mutex::new(Vec::new())),
                            move |idx, meta| ScriptedResponse {
                                raw_bytes: build_body(
                                    profile_id,
                                    if idx == 0 { &f0_s } else { &f1_s },
                                    meta,
                                ),
                                trailing: Trailing::None,
                            },
                        ),
                        establish_clock,
                    )
                },
                HostedV2Control {
                    locale: "en-US",
                    observation: None,
                    checkpoint: &|| Ok(()),
                    service_io: &|_| {},
                },
            )
            .unwrap();
            let rec_direct = session
                .recognize_retained_audio(&pcm, &|| Ok(()), &|_| {})
                .unwrap();

            // Path B: recognize_retained_audio_with_reopen (production HostedV2Runner path)
            let mut slot = None;
            let mut pinned = None;
            let f0_b = f0.clone();
            let f1_b = f1.clone();
            let (rec_reopen, _) = recognize_retained_audio_with_reopen(
                &mut slot,
                &mut pinned,
                &pcm,
                |expected| {
                    let f0_s = f0_b.clone();
                    let f1_s = f1_b.clone();
                    open_hosted_v2_session_matching(
                        lang,
                        profile_id,
                        Path::new("/unused"),
                        Path::new("/unused"),
                        &active_config(),
                        &AttestationStateStore::new(),
                        &caps,
                        expected,
                        FakeClock::new(),
                        |_| NvattestEnsureStatus::AlreadyInstalled,
                        move |_, _, _, establish_clock| {
                            admit_mock(
                                make_verdict(
                                    TEST_IMAGE_8_PCR,
                                    true,
                                    GpuStatusAuthorization::OnlineNonce,
                                ),
                                EchoingV2Stream::new(
                                    Arc::new(Mutex::new(Vec::new())),
                                    Arc::new(Mutex::new(Vec::new())),
                                    move |idx, meta| ScriptedResponse {
                                        raw_bytes: build_body(
                                            profile_id,
                                            if idx == 0 { &f0_s } else { &f1_s },
                                            meta,
                                        ),
                                        trailing: Trailing::None,
                                    },
                                ),
                                establish_clock,
                            )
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
            .unwrap();

            assert_eq!(
                rec_direct, rec_reopen,
                "both hosted paths must match for {lang}"
            );
            assert_eq!(rec_direct.text, expected_text, "reconciled text for {lang}");
            let duration = total_samples as f64 / 16_000.0;
            let mut prev_start = 0.0_f64;
            for span in &rec_direct.spans {
                assert!(
                    span.start >= prev_start && span.start <= span.end && span.end <= duration,
                    "non-monotonic or out-of-bounds span for {lang}: {span:?}"
                );
                prev_start = span.start;
            }

            // Desktop parity check: compare directly against recognize_windows_with_spacing.
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            {
                let policy = solstone_core_parakeet_wire::chunk::AcousticWindows::bounded(
                    max_win as usize,
                    24_000,
                )
                .unwrap();
                let mut widx = 0usize;
                let local_rec = crate::speech::recognize_windows_with_spacing(
                    &pcm,
                    policy,
                    seam_spacing_for_hosted_language(lang),
                    |_| {
                        let frags = if widx == 0 { f0 } else { f1 };
                        widx += 1;
                        let spans: Vec<SpeechSpan> = frags
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|f| SpeechSpan {
                                text: f["join"].as_str().unwrap().to_owned(),
                                start: f["start_sample"].as_u64().unwrap() as f64 / 16_000.0,
                                end: f["end_sample"].as_u64().unwrap() as f64 / 16_000.0,
                                probability: None,
                                precision: Precision::Token,
                            })
                            .collect();
                        let text: String = spans
                            .iter()
                            .map(|s| s.text.as_str())
                            .collect::<String>()
                            .trim()
                            .to_owned();
                        Ok::<_, ()>(Recognition { spans, text })
                    },
                )
                .unwrap();
                assert_eq!(
                    rec_direct, local_rec,
                    "hosted v2 must match local desktop reconciler identically for {lang}"
                );
            }
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn hosted_seam_spacing_matches_local_adapter_for_all_compiled_speech_packs() {
        let catalog = solstone_core_speech_packs::SpeechPackCatalog::compiled()
            .expect("compiled speech pack catalog");
        let mut checked_profiles = 0usize;
        for family in catalog.families() {
            let local_spacing = crate::backend::speech_worker::seam_spacing_for_adapter(
                solstone_core_system::speech_routing::map_adapter_kind(family.adapter),
            );
            for profile in &family.profiles {
                assert_eq!(
                    seam_spacing_for_hosted_language(&profile.language_tag),
                    local_spacing,
                    "hosted vs local SeamSpacing mismatch for profile {}",
                    profile.profile_id
                );
                checked_profiles += 1;
            }
        }
        assert!(checked_profiles >= 4);
    }

    #[test]
    fn window_only_forces_zero_overlap_and_invalid_bounds_fail_closed() {
        // WindowOnly capability with non-zero overlap_samples (24_000) MUST send strictly
        // disjoint windows (240_000 + 160_000 == 400_000) and preserve identical segment text
        // emitted in consecutive windows without deduplicating it.
        let win_only_cap = HostedSpeechCapability {
            image_pcr_sha256: TEST_IMAGE_8_PCR.to_owned(),
            language_tag: "te".to_owned(),
            profile_id: TE_PROFILE.to_owned(),
            protocol_version: 2,
            sample_rate: 16_000,
            max_window_samples: 240_000,
            overlap_samples: 24_000,
            precision: HostedV2Precision::WindowOnly,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        };
        let caps = HostedSpeechCapabilities::with_capability(win_only_cap.clone());
        let captured = Arc::new(Mutex::new(Vec::new()));
        let captured_ref = captured.clone();
        let mut slot = None;
        let mut pinned = None;
        let audio_25s = vec![0.0625_f32; 400_000];
        let (rec, _) = recognize_retained_audio_with_reopen(
            &mut slot,
            &mut pinned,
            &audio_25s,
            |expected| {
                let cap_cb = captured_ref.clone();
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
                    move |_, _, _, establish_clock| {
                        admit_mock(
                            make_verdict(
                                TEST_IMAGE_8_PCR,
                                true,
                                GpuStatusAuthorization::OnlineNonce,
                            ),
                            EchoingV2Stream::new(
                                Arc::new(Mutex::new(Vec::new())),
                                cap_cb,
                                |_, meta| {
                                    let samples_len = meta["samples_len"].as_u64().unwrap();
                                    ScriptedResponse {
                                        raw_bytes: http_resp(
                                            200,
                                            &serde_json::to_vec(&json!({
                                                "protocol_version": 2,
                                                "request_id": meta["request_id"],
                                                "profile_id": TE_PROFILE,
                                                "sample_rate": 16_000,
                                                "samples_len": samples_len,
                                                "audio_sha256": meta["audio_sha256"],
                                                "precision": "window_only",
                                                "text": "హోమాలు",
                                                "fragments": [{
                                                    "join": "హోమాలు",
                                                    "start_sample": 0,
                                                    "end_sample": samples_len,
                                                    "confidence": null
                                                }]
                                            }))
                                            .unwrap(),
                                            &[],
                                        ),
                                        trailing: Trailing::None,
                                    }
                                },
                            ),
                            establish_clock,
                        )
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
        .unwrap();

        let metas = captured.lock().unwrap();
        assert_eq!(metas.len(), 2);
        let s0 = metas[0]["samples_len"].as_u64().unwrap();
        let s1 = metas[1]["samples_len"].as_u64().unwrap();
        assert_eq!(s0, 240_000);
        assert_eq!(s1, 160_000);
        assert_eq!(s0 + s1, 400_000);
        assert_eq!(rec.text, "హోమాలు హోమాలు");
        assert_eq!(rec.spans.len(), 2);

        // Direct invalid-bounds guard checks on plan_hosted_v2_windows (not masked by admit_verdict).
        for bad in [
            HostedSpeechCapability {
                sample_rate: 0,
                ..win_only_cap.clone()
            },
            HostedSpeechCapability {
                max_window_samples: 0,
                overlap_samples: 0,
                ..win_only_cap.clone()
            },
            HostedSpeechCapability {
                max_window_samples: 24_000,
                overlap_samples: 24_000,
                ..win_only_cap.clone()
            },
            HostedSpeechCapability {
                max_window_samples: 24_000,
                overlap_samples: 32_000,
                precision: HostedV2Precision::TokenOnset,
                ..win_only_cap
            },
        ] {
            let err = plan_hosted_v2_windows(400_000, &bad).unwrap_err();
            assert_deferred_and_sanitized(&err, "hosted_v2_contract_failed", &[TE_PROFILE]);
        }
    }

    #[test]
    fn direct_recognize_window_normalizes_cross_span_nfc_and_cancel_skips_reopen() {
        // 1. Direct HostedV2Session::recognize_window normalizes cross-span non-NFC combining
        //    sequences (merging them into NFC spans and NFC text).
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
            move |_, _, _, establish_clock| {
                admit_mock(
                    make_verdict(TEST_IMAGE_8_PCR, true, GpuStatusAuthorization::OnlineNonce),
                    EchoingV2Stream::new(
                        Arc::new(Mutex::new(Vec::new())),
                        Arc::new(Mutex::new(Vec::new())),
                        |_, meta| ScriptedResponse {
                            raw_bytes: http_resp(
                                200,
                                &serde_json::to_vec(&json!({
                                    "protocol_version": 2,
                                    "request_id": meta["request_id"],
                                    "profile_id": TE_PROFILE,
                                    "sample_rate": 16_000,
                                    "samples_len": meta["samples_len"],
                                    "audio_sha256": meta["audio_sha256"],
                                    "precision": "token_onset",
                                    "text": "cafe\u{0301} သ\u{100a}\u{103a}\u{1037}",
                                    "fragments": [
                                        {"join": "cafe", "start_sample": 0, "end_sample": 0, "confidence": null},
                                        {"join": "\u{0301}", "start_sample": 1_600, "end_sample": 1_600, "confidence": null},
                                        {"join": " သ\u{100a}\u{103a}", "start_sample": 3_200, "end_sample": 3_200, "confidence": null},
                                        {"join": "\u{1037}", "start_sample": 4_800, "end_sample": 4_800, "confidence": null}
                                    ]
                                }))
                                .unwrap(),
                                &[],
                            ),
                            trailing: Trailing::None,
                        },
                    ),
                    establish_clock,
                )
            },
            HostedV2Control {
                locale: "en-US",
                observation: None,
                checkpoint: &|| Ok(()),
                service_io: &|_| {},
            },
        )
        .unwrap();

        let rec = session
            .recognize_window(&[0.0625_f32; 16_000], &|| Ok(()), &|_| {})
            .unwrap();
        assert!(unicode_normalization::is_nfc(&rec.text));
        assert_eq!(rec.text, "caf\u{00e9} သ\u{100a}\u{1037}\u{103a}");
        let joined: String = rec.spans.iter().map(|s| s.text.as_str()).collect();
        assert!(unicode_normalization::is_nfc(&joined));
        assert_eq!(rec.spans.len(), 2);
        assert_eq!(rec.spans[0].text, "caf\u{00e9}");
        assert_eq!(rec.spans[1].text, " သ\u{100a}\u{1037}\u{103a}");

        // 2. Cancellation between window 0 and window 1 after window 0 triggers a clean close
        //    must return Err(Cancelled) with open_fresh invoked strictly ONCE (zero reopen).
        let open_count = Arc::new(AtomicUsize::new(0));
        let open_count_cb = open_count.clone();
        let captured = Arc::new(Mutex::new(Vec::new()));
        let captured_cb = captured.clone();
        let cancel_now = AtomicBool::new(false);
        let mut slot = None;
        let mut pinned = None;
        let audio_25s = vec![0.0625_f32; 400_000];

        let err = recognize_retained_audio_with_reopen(
            &mut slot,
            &mut pinned,
            &audio_25s,
            |expected| {
                open_count_cb.fetch_add(1, Ordering::SeqCst);
                let cap_inner = captured_cb.clone();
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
                    move |_, _, _, establish_clock| {
                        admit_mock(
                            make_verdict(
                                TEST_IMAGE_8_PCR,
                                true,
                                GpuStatusAuthorization::OnlineNonce,
                            ),
                            EchoingV2Stream::new(
                                Arc::new(Mutex::new(Vec::new())),
                                cap_inner,
                                |_, meta| ScriptedResponse {
                                    raw_bytes: http_resp(
                                        200,
                                        &serde_json::to_vec(&json!({
                                            "protocol_version": 2,
                                            "request_id": meta["request_id"],
                                            "profile_id": TE_PROFILE,
                                            "sample_rate": 16_000,
                                            "samples_len": meta["samples_len"],
                                            "audio_sha256": meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": "ఈ",
                                            "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                        }))
                                        .unwrap(),
                                        &[("Connection", "close")],
                                    ),
                                    trailing: Trailing::None,
                                },
                            ),
                            establish_clock,
                        )
                    },
                    HostedV2Control {
                        locale: "en-US",
                        observation: None,
                        checkpoint: &|| Ok(()),
                        service_io: &|_| {},
                    },
                )
            },
            &|| {
                if cancel_now.load(Ordering::SeqCst) {
                    Err(TranscribeError::Cancelled)
                } else {
                    Ok(())
                }
            },
            &|phase| {
                if phase == ConfidentialIoPhase::ResponseFinished {
                    cancel_now.store(true, Ordering::SeqCst);
                }
            },
        )
        .unwrap_err();

        assert!(matches!(err, TranscribeError::Cancelled));
        assert_eq!(
            open_count.load(Ordering::SeqCst),
            1,
            "cancelled recording must not invoke open_fresh for window 1"
        );
        assert_eq!(captured.lock().unwrap().len(), 1);
    }
}
