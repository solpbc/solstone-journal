// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Binary length-prefixed framing (`SPKW` v1) and PCM validation.

use std::fmt;
use std::io;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const PROTOCOL_MAGIC: [u8; 4] = *b"SPKW";
pub const PROTOCOL_VERSION: u16 = 1;
pub const SAMPLE_RATE: u32 = 16_000;
pub const MAX_HEADER_BYTES: usize = 4_096;
pub const DEFAULT_MAX_AUDIO_SECONDS: u32 = 300;
pub const MAX_AUDIO_SAMPLES: usize = DEFAULT_MAX_AUDIO_SECONDS as usize * SAMPLE_RATE as usize;
pub const DEFAULT_MAX_REQUEST_BODY_BYTES: usize = 20_971_520;
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
pub const DEFAULT_DEADLINE_MS: u64 = 300_000;

const PREFIX_LEN: usize = 4 + 2 + 2 + 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum MessageKind {
    HealthRequest = 1,
    HealthResponse = 2,
    TranscribePcmRequest = 3,
    TranscribePcmResponse = 4,
    ShutdownRequest = 5,
    ShutdownAck = 6,
    ErrorResponse = 255,
}

impl MessageKind {
    pub fn from_u16(raw: u16) -> Result<Self, FrameError> {
        match raw {
            1 => Ok(Self::HealthRequest),
            2 => Ok(Self::HealthResponse),
            3 => Ok(Self::TranscribePcmRequest),
            4 => Ok(Self::TranscribePcmResponse),
            5 => Ok(Self::ShutdownRequest),
            6 => Ok(Self::ShutdownAck),
            255 => Ok(Self::ErrorResponse),
            other => Err(FrameError::UnknownKind(other)),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Loading,
    Ready,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub abi_version: i32,
    pub lib_version: String,
    pub backend: String,
    pub device: String,
    pub threads: i32,
    pub pid: u32,
    pub max_audio_seconds: u32,
    pub max_request_bytes: usize,
    pub max_output_bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TranscribePcmRequest {
    pub request_id: u64,
    pub sample_rate: u32,
    pub samples_len: u32,
    pub audio_sha256: String,
    pub decoder: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscribePcmResponse {
    pub request_id: u64,
    pub audio_sha256: String,
    pub duration_sec: f64,
    pub elapsed_ms: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ShutdownRequest {}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ShutdownAck {}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadRequest,
    TooLarge,
    AudioTooLong,
    OutputTooLarge,
    InferenceError,
    Busy,
    NotReady,
    DeadlineExceeded,
}

impl ErrorCode {
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(self, Self::Busy | Self::NotReady | Self::DeadlineExceeded)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub request_id: Option<u64>,
    pub code: ErrorCode,
    pub retryable: bool,
    pub message: String,
}

impl ErrorResponse {
    #[must_use]
    pub fn new(request_id: Option<u64>, code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            request_id,
            code,
            retryable: code.is_retryable(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    pub kind: MessageKind,
    pub header: Vec<u8>,
    pub body: Vec<u8>,
}

impl Frame {
    pub fn encode_json<T: Serialize>(
        kind: MessageKind,
        header: &T,
        body: Vec<u8>,
    ) -> Result<Self, FrameError> {
        let header = serde_json::to_vec(header).map_err(|_| FrameError::InvalidHeaderJson)?;
        if header.len() > MAX_HEADER_BYTES {
            return Err(FrameError::HeaderTooLarge {
                actual: header.len(),
                limit: MAX_HEADER_BYTES,
            });
        }
        Ok(Self { kind, header, body })
    }

    pub fn decode_header<T: for<'de> Deserialize<'de>>(&self) -> Result<T, FrameError> {
        serde_json::from_slice(&self.header).map_err(|_| FrameError::InvalidHeaderJson)
    }
}

#[derive(Debug)]
pub enum FrameError {
    Io(io::Error),
    BadMagic([u8; 4]),
    UnsupportedVersion(u16),
    UnknownKind(u16),
    HeaderTooLarge { actual: usize, limit: usize },
    BodyTooLarge { actual: usize, limit: usize },
    InvalidHeaderJson,
    InvalidSampleRate(u32),
    InvalidDecoder(i32),
    EmptyAudio,
    AudioTooLong { samples: usize, max_samples: usize },
    BodyLengthMismatch { expected: usize, actual: usize },
    DigestMismatch,
    NonFiniteSample { index: usize },
    RequestIdMismatch { expected: u64, actual: u64 },
}

impl FrameError {
    #[must_use]
    pub const fn to_error_code(&self) -> ErrorCode {
        match self {
            Self::HeaderTooLarge { .. } | Self::BodyTooLarge { .. } => ErrorCode::TooLarge,
            Self::AudioTooLong { .. } => ErrorCode::AudioTooLong,
            _ => ErrorCode::BadRequest,
        }
    }
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "frame I/O error: {error}"),
            Self::BadMagic(_) => f.write_str("invalid protocol magic"),
            Self::UnsupportedVersion(ver) => write!(f, "unsupported protocol version {ver}"),
            Self::UnknownKind(kind) => write!(f, "unknown message kind {kind}"),
            Self::HeaderTooLarge { actual, limit } => {
                write!(f, "frame header too large ({actual} > {limit} bytes)")
            }
            Self::BodyTooLarge { actual, limit } => {
                write!(f, "frame body too large ({actual} > {limit} bytes)")
            }
            Self::InvalidHeaderJson => f.write_str("invalid JSON frame header"),
            Self::InvalidSampleRate(rate) => {
                write!(f, "unsupported sample rate {rate} (expected {SAMPLE_RATE})")
            }
            Self::InvalidDecoder(dec) => write!(f, "unsupported decoder {dec} (expected 0)"),
            Self::EmptyAudio => f.write_str("audio payload must contain at least one sample"),
            Self::AudioTooLong {
                samples,
                max_samples,
            } => write!(
                f,
                "audio exceeds duration cap ({samples} > {max_samples} samples)"
            ),
            Self::BodyLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "audio byte length mismatch (expected {expected}, got {actual})"
                )
            }
            Self::DigestMismatch => f.write_str("audio SHA-256 digest mismatch"),
            Self::NonFiniteSample { index } => {
                write!(f, "non-finite PCM float sample at index {index}")
            }
            Self::RequestIdMismatch { expected, actual } => {
                write!(
                    f,
                    "response request_id mismatch (expected {expected}, got {actual})"
                )
            }
        }
    }
}

impl std::error::Error for FrameError {}

impl From<io::Error> for FrameError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Lowercase 64-character hex SHA-256 digest of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Validate finite PCM samples and encode them as little-endian IEEE-754 `f32` bytes + SHA-256.
pub fn encode_pcm_f32le(
    samples: &[f32],
    max_audio_seconds: u32,
) -> Result<(Vec<u8>, String), FrameError> {
    if samples.is_empty() {
        return Err(FrameError::EmptyAudio);
    }
    let max_samples = (max_audio_seconds as usize).saturating_mul(SAMPLE_RATE as usize);
    if samples.len() > max_samples {
        return Err(FrameError::AudioTooLong {
            samples: samples.len(),
            max_samples,
        });
    }
    let mut bytes = Vec::with_capacity(samples.len().saturating_mul(4));
    for (index, &sample) in samples.iter().enumerate() {
        if !sample.is_finite() {
            return Err(FrameError::NonFiniteSample { index });
        }
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    let digest = sha256_hex(&bytes);
    Ok((bytes, digest))
}

/// Validate header bounds, SHA-256 digest, and every float before crossing FFI.
pub fn decode_pcm_f32le(
    request: &TranscribePcmRequest,
    body: &[u8],
    max_audio_seconds: u32,
) -> Result<Vec<f32>, FrameError> {
    if request.sample_rate != SAMPLE_RATE {
        return Err(FrameError::InvalidSampleRate(request.sample_rate));
    }
    if request.decoder != 0 {
        return Err(FrameError::InvalidDecoder(request.decoder));
    }
    let samples_len = request.samples_len as usize;
    if samples_len == 0 {
        return Err(FrameError::EmptyAudio);
    }
    let max_samples = (max_audio_seconds as usize).saturating_mul(SAMPLE_RATE as usize);
    if samples_len > max_samples {
        return Err(FrameError::AudioTooLong {
            samples: samples_len,
            max_samples,
        });
    }
    let expected_bytes = samples_len
        .checked_mul(4)
        .ok_or(FrameError::BodyLengthMismatch {
            expected: usize::MAX,
            actual: body.len(),
        })?;
    if body.len() != expected_bytes {
        return Err(FrameError::BodyLengthMismatch {
            expected: expected_bytes,
            actual: body.len(),
        });
    }
    if !request.audio_sha256.eq_ignore_ascii_case(&sha256_hex(body))
        || request.audio_sha256.len() != 64
        || !request
            .audio_sha256
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(FrameError::DigestMismatch);
    }
    let mut samples = Vec::with_capacity(samples_len);
    for (index, chunk) in body.chunks_exact(4).enumerate() {
        let value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        if !value.is_finite() {
            return Err(FrameError::NonFiniteSample { index });
        }
        samples.push(value);
    }
    Ok(samples)
}

/// Write a single framed message and flush the stream.
pub async fn write_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    frame: &Frame,
    max_body_bytes: usize,
) -> Result<(), FrameError> {
    if frame.header.len() > MAX_HEADER_BYTES {
        return Err(FrameError::HeaderTooLarge {
            actual: frame.header.len(),
            limit: MAX_HEADER_BYTES,
        });
    }
    if frame.body.len() > max_body_bytes {
        return Err(FrameError::BodyTooLarge {
            actual: frame.body.len(),
            limit: max_body_bytes,
        });
    }
    let header_len = u32::try_from(frame.header.len()).map_err(|_| FrameError::HeaderTooLarge {
        actual: frame.header.len(),
        limit: MAX_HEADER_BYTES,
    })?;
    let body_len = u32::try_from(frame.body.len()).map_err(|_| FrameError::BodyTooLarge {
        actual: frame.body.len(),
        limit: max_body_bytes,
    })?;
    let mut prefix = [0_u8; PREFIX_LEN];
    prefix[0..4].copy_from_slice(&PROTOCOL_MAGIC);
    prefix[4..6].copy_from_slice(&PROTOCOL_VERSION.to_be_bytes());
    prefix[6..8].copy_from_slice(&(frame.kind as u16).to_be_bytes());
    prefix[8..12].copy_from_slice(&header_len.to_be_bytes());
    writer.write_all(&prefix).await?;
    writer.write_all(&frame.header).await?;
    writer.write_all(&body_len.to_be_bytes()).await?;
    if !frame.body.is_empty() {
        writer.write_all(&frame.body).await?;
    }
    writer.flush().await?;
    Ok(())
}

/// Read one framed message, validating header and body bounds **before** allocating payload storage.
pub async fn read_frame<R: AsyncRead + Unpin>(
    reader: &mut R,
    max_body_bytes: usize,
) -> Result<Frame, FrameError> {
    let mut prefix = [0_u8; PREFIX_LEN];
    reader.read_exact(&mut prefix).await?;
    let magic = [prefix[0], prefix[1], prefix[2], prefix[3]];
    if magic != PROTOCOL_MAGIC {
        return Err(FrameError::BadMagic(magic));
    }
    let version = u16::from_be_bytes([prefix[4], prefix[5]]);
    if version != PROTOCOL_VERSION {
        return Err(FrameError::UnsupportedVersion(version));
    }
    let kind = MessageKind::from_u16(u16::from_be_bytes([prefix[6], prefix[7]]))?;
    let header_len = u32::from_be_bytes([prefix[8], prefix[9], prefix[10], prefix[11]]) as usize;
    if header_len > MAX_HEADER_BYTES {
        return Err(FrameError::HeaderTooLarge {
            actual: header_len,
            limit: MAX_HEADER_BYTES,
        });
    }
    let mut header = vec![0_u8; header_len];
    reader.read_exact(&mut header).await?;
    let mut body_len_buf = [0_u8; 4];
    reader.read_exact(&mut body_len_buf).await?;
    let body_len = u32::from_be_bytes(body_len_buf) as usize;
    if body_len > max_body_bytes {
        return Err(FrameError::BodyTooLarge {
            actual: body_len,
            limit: max_body_bytes,
        });
    }
    let mut body = vec![0_u8; body_len];
    if body_len > 0 {
        reader.read_exact(&mut body).await?;
    }
    Ok(Frame { kind, header, body })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn frame_round_trip_and_pre_allocation_guards() {
        let req = TranscribePcmRequest {
            request_id: 42,
            sample_rate: SAMPLE_RATE,
            samples_len: 2,
            audio_sha256: sha256_hex(&[0_u8; 8]),
            decoder: 0,
        };
        let frame =
            Frame::encode_json(MessageKind::TranscribePcmRequest, &req, vec![0_u8; 8]).unwrap();
        let mut buf = Vec::new();
        write_frame(&mut buf, &frame, 1024).await.unwrap();
        let mut cursor = io::Cursor::new(buf.clone());
        let decoded = read_frame(&mut cursor, 1024).await.unwrap();
        assert_eq!(decoded, frame);
        assert_eq!(
            decoded.decode_header::<TranscribePcmRequest>().unwrap(),
            req
        );

        // Bad magic
        let mut bad = buf.clone();
        bad[0] = b'X';
        assert!(matches!(
            read_frame(&mut io::Cursor::new(bad), 1024).await,
            Err(FrameError::BadMagic(_))
        ));

        // Bad version
        let mut bad = buf.clone();
        bad[5] = 9;
        assert!(matches!(
            read_frame(&mut io::Cursor::new(bad), 1024).await,
            Err(FrameError::UnsupportedVersion(9))
        ));

        // Unknown kind
        let mut bad = buf.clone();
        bad[7] = 99;
        assert!(matches!(
            read_frame(&mut io::Cursor::new(bad), 1024).await,
            Err(FrameError::UnknownKind(99))
        ));

        // Oversized header rejected immediately without allocating u32::MAX
        let mut huge_hdr = Vec::new();
        huge_hdr.extend_from_slice(&PROTOCOL_MAGIC);
        huge_hdr.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        huge_hdr.extend_from_slice(&(MessageKind::HealthRequest as u16).to_be_bytes());
        huge_hdr.extend_from_slice(&u32::MAX.to_be_bytes());
        assert!(matches!(
            read_frame(&mut io::Cursor::new(huge_hdr), 1024).await,
            Err(FrameError::HeaderTooLarge { .. })
        ));

        // Oversized body rejected before allocating u32::MAX
        let mut huge_body = Vec::new();
        huge_body.extend_from_slice(&PROTOCOL_MAGIC);
        huge_body.extend_from_slice(&PROTOCOL_VERSION.to_be_bytes());
        huge_body.extend_from_slice(&(MessageKind::TranscribePcmRequest as u16).to_be_bytes());
        huge_body.extend_from_slice(&2_u32.to_be_bytes());
        huge_body.extend_from_slice(b"{}");
        huge_body.extend_from_slice(&u32::MAX.to_be_bytes());
        assert!(matches!(
            read_frame(
                &mut io::Cursor::new(huge_body),
                DEFAULT_MAX_REQUEST_BODY_BYTES
            )
            .await,
            Err(FrameError::BodyTooLarge { .. })
        ));
    }

    #[test]
    fn pcm_validation_rejects_bad_bounds_digest_and_non_finite() {
        assert!(matches!(
            encode_pcm_f32le(&[], DEFAULT_MAX_AUDIO_SECONDS),
            Err(FrameError::EmptyAudio)
        ));
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(matches!(
                encode_pcm_f32le(&[0.0, bad], DEFAULT_MAX_AUDIO_SECONDS),
                Err(FrameError::NonFiniteSample { index: 1 })
            ));
        }

        // Exact 300.0 s boundary passes; 300.0 s + 1 sample fails AudioTooLong.
        let one_sec_req = TranscribePcmRequest {
            request_id: 1,
            sample_rate: SAMPLE_RATE,
            samples_len: MAX_AUDIO_SAMPLES as u32,
            audio_sha256: "0".repeat(64),
            decoder: 0,
        };
        assert!(matches!(
            decode_pcm_f32le(&one_sec_req, &[], DEFAULT_MAX_AUDIO_SECONDS),
            Err(FrameError::BodyLengthMismatch { .. })
        ));
        let over_req = TranscribePcmRequest {
            samples_len: MAX_AUDIO_SAMPLES as u32 + 1,
            ..one_sec_req
        };
        assert!(matches!(
            decode_pcm_f32le(&over_req, &[], DEFAULT_MAX_AUDIO_SECONDS),
            Err(FrameError::AudioTooLong { .. })
        ));

        // Exact 1-second encode/decode passes; mutations fail cleanly.
        let (bytes, digest) = encode_pcm_f32le(&[0.25, -0.5], 1).unwrap();
        let req = TranscribePcmRequest {
            request_id: 7,
            sample_rate: SAMPLE_RATE,
            samples_len: 2,
            audio_sha256: digest.clone(),
            decoder: 0,
        };
        assert_eq!(decode_pcm_f32le(&req, &bytes, 1).unwrap(), vec![0.25, -0.5]);

        let mut upper = req.clone();
        upper.audio_sha256 = digest.to_ascii_uppercase();
        if upper.audio_sha256 != digest {
            assert!(matches!(
                decode_pcm_f32le(&upper, &bytes, 1),
                Err(FrameError::DigestMismatch)
            ));
        }
        let mut wrong_rate = req.clone();
        wrong_rate.sample_rate = 8_000;
        assert!(matches!(
            decode_pcm_f32le(&wrong_rate, &bytes, 1),
            Err(FrameError::InvalidSampleRate(8_000))
        ));
        let mut wrong_dec = req.clone();
        wrong_dec.decoder = 1;
        assert!(matches!(
            decode_pcm_f32le(&wrong_dec, &bytes, 1),
            Err(FrameError::InvalidDecoder(1))
        ));
        let mut bad_bytes = bytes;
        bad_bytes[0] ^= 0xFF;
        assert!(matches!(
            decode_pcm_f32le(&req, &bad_bytes, 1),
            Err(FrameError::DigestMismatch)
        ));

        // Non-finite bytes with matching SHA-256 still fail before FFI.
        let mut nan_bytes = Vec::new();
        nan_bytes.extend_from_slice(&0.1_f32.to_le_bytes());
        nan_bytes.extend_from_slice(&f32::NAN.to_le_bytes());
        let nan_req = TranscribePcmRequest {
            request_id: 8,
            sample_rate: SAMPLE_RATE,
            samples_len: 2,
            audio_sha256: sha256_hex(&nan_bytes),
            decoder: 0,
        };
        assert!(matches!(
            decode_pcm_f32le(&nan_req, &nan_bytes, 1),
            Err(FrameError::NonFiniteSample { index: 1 })
        ));
    }

    #[test]
    fn exact_300s_encode_boundary() {
        let exact = vec![0.0_f32; MAX_AUDIO_SAMPLES];
        let (bytes, digest) = encode_pcm_f32le(&exact, DEFAULT_MAX_AUDIO_SECONDS).unwrap();
        assert_eq!(bytes.len(), MAX_AUDIO_SAMPLES * 4);
        assert_eq!(digest.len(), 64);
        let over = vec![0.0_f32; MAX_AUDIO_SAMPLES + 1];
        assert!(matches!(
            encode_pcm_f32le(&over, DEFAULT_MAX_AUDIO_SECONDS),
            Err(FrameError::AudioTooLong { .. })
        ));
    }
}
