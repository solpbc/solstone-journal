// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Synchronous big-endian length-prefixed framing (`SPCH` v1) and PCM validation.
//!
//! Wire layout (aligned with `SPKW` framing conventions):
//! - `magic`: 4 bytes (`b"SPCH"`)
//! - `version`: `u16` BE (`1`)
//! - `kind`: `u16` BE (`MessageKind`)
//! - `header_len`: `u32` BE (`1..=MAX_HEADER_BYTES`)
//! - `header`: `header_len` UTF-8 JSON bytes
//! - `body_len`: `u32` BE (validated against per-kind / per-phase limit BEFORE allocation)
//! - `body`: `body_len` opaque payload bytes

use std::fmt;
use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::protocol::{DecodeRequest, ErrorCode};

pub const PROTOCOL_MAGIC: [u8; 4] = *b"SPCH";
pub const PROTOCOL_VERSION: u16 = 1;
pub const SAMPLE_RATE: u32 = 16_000;
pub const MAX_HEADER_BYTES: usize = 16 * 1024;
/// Upper bound across all supported profiles (`> 300 s * 16 kHz * 4 bytes = 19.2 MiB`).
/// Individual profiles enforce a tighter `max_window_samples * 4` cap (e.g. 15 s = 960 KiB).
pub const MAX_REQUEST_BODY_BYTES: usize = 20 * 1024 * 1024;
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

const PREFIX_LEN: usize = 4 + 2 + 2 + 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum MessageKind {
    OpenRequest = 1,
    ReadyResponse = 2,
    DecodeRequest = 3,
    DecodeResponse = 4,
    CloseRequest = 5,
    CloseAck = 6,
    ErrorResponse = 255,
}

impl MessageKind {
    pub fn from_u16(raw: u16) -> Result<Self, FrameError> {
        match raw {
            1 => Ok(Self::OpenRequest),
            2 => Ok(Self::ReadyResponse),
            3 => Ok(Self::DecodeRequest),
            4 => Ok(Self::DecodeResponse),
            5 => Ok(Self::CloseRequest),
            6 => Ok(Self::CloseAck),
            255 => Ok(Self::ErrorResponse),
            other => Err(FrameError::UnknownKind(other)),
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
        if header.is_empty() {
            return Err(FrameError::InvalidHeaderJson);
        }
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
    Eof,
    BadMagic([u8; 4]),
    UnsupportedVersion(u16),
    UnknownKind(u16),
    HeaderTooLarge { actual: usize, limit: usize },
    BodyTooLarge { actual: usize, limit: usize },
    InvalidHeaderJson,
    InvalidSampleRate(u32),
    EmptyAudio,
    AudioTooLong { samples: usize, max_samples: usize },
    BodyLengthMismatch { expected: usize, actual: usize },
    DigestMismatch,
    NonFiniteSample { index: usize },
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
            Self::Eof => f.write_str("unexpected end of stream"),
            Self::BadMagic(_) => f.write_str("invalid speech protocol magic"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported speech protocol version {v}"),
            Self::UnknownKind(k) => write!(f, "unknown speech message kind {k}"),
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
            Self::EmptyAudio => f.write_str("audio payload must contain at least one sample"),
            Self::AudioTooLong {
                samples,
                max_samples,
            } => write!(
                f,
                "audio exceeds window cap ({samples} > {max_samples} samples)"
            ),
            Self::BodyLengthMismatch { expected, actual } => write!(
                f,
                "audio byte length mismatch (expected {expected}, got {actual})"
            ),
            Self::DigestMismatch => f.write_str("audio SHA-256 digest mismatch"),
            Self::NonFiniteSample { index } => {
                write!(f, "non-finite PCM float sample at index {index}")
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

/// Typed server-side frame read error distinguishing protocol-state refusal
/// (`NotReady`, `AlreadyOpen`, `BadRequest`) from frame/cap failures (`TooLarge`).
#[derive(Debug)]
pub struct WorkerFrameError {
    pub code: ErrorCode,
    pub message: String,
}

impl WorkerFrameError {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for WorkerFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WorkerFrameError {}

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
    max_window_samples: usize,
) -> Result<(Vec<u8>, String), FrameError> {
    if samples.is_empty() {
        return Err(FrameError::EmptyAudio);
    }
    if samples.len() > max_window_samples {
        return Err(FrameError::AudioTooLong {
            samples: samples.len(),
            max_samples: max_window_samples,
        });
    }
    let total_bytes = samples
        .len()
        .checked_mul(4)
        .ok_or(FrameError::AudioTooLong {
            samples: samples.len(),
            max_samples: max_window_samples,
        })?;
    let mut bytes = Vec::with_capacity(total_bytes);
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
    request: &DecodeRequest,
    body: &[u8],
    max_window_samples: usize,
) -> Result<Vec<f32>, FrameError> {
    if request.sample_rate != SAMPLE_RATE {
        return Err(FrameError::InvalidSampleRate(request.sample_rate));
    }
    let samples_len = request.samples_len as usize;
    if samples_len == 0 {
        return Err(FrameError::EmptyAudio);
    }
    if samples_len > max_window_samples {
        return Err(FrameError::AudioTooLong {
            samples: samples_len,
            max_samples: max_window_samples,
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
    if request.audio_sha256.len() != 64
        || !request
            .audio_sha256
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        || request.audio_sha256 != sha256_hex(body)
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
pub fn write_frame<W: Write + ?Sized>(
    writer: &mut W,
    frame: &Frame,
    max_body_bytes: usize,
) -> Result<(), FrameError> {
    if frame.header.is_empty() {
        return Err(FrameError::InvalidHeaderJson);
    }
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
    writer.write_all(&prefix)?;
    writer.write_all(&frame.header)?;
    writer.write_all(&body_len.to_be_bytes())?;
    if !frame.body.is_empty() {
        writer.write_all(&frame.body)?;
    }
    writer.flush()?;
    Ok(())
}

/// Read one framed message, consulting `validate_kind_and_limit` on the parsed
/// `MessageKind` and `body_len` BEFORE allocating the body buffer.
/// Returns `Ok(None)` on a clean EOF at frame boundary.
pub fn read_frame_checked<R: Read + ?Sized, F>(
    reader: &mut R,
    validate_kind_and_limit: F,
) -> Result<Option<Frame>, FrameError>
where
    F: FnOnce(MessageKind, usize) -> Result<(), FrameError>,
{
    let mut first = [0_u8; 1];
    match reader.read(&mut first)? {
        0 => return Ok(None),
        1 => {}
        _ => unreachable!(),
    }
    let mut prefix = [0_u8; PREFIX_LEN];
    prefix[0] = first[0];
    reader.read_exact(&mut prefix[1..]).map_err(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            FrameError::Eof
        } else {
            FrameError::Io(e)
        }
    })?;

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
    if header_len == 0 {
        return Err(FrameError::InvalidHeaderJson);
    }
    if header_len > MAX_HEADER_BYTES {
        return Err(FrameError::HeaderTooLarge {
            actual: header_len,
            limit: MAX_HEADER_BYTES,
        });
    }
    let mut header = vec![0_u8; header_len];
    reader.read_exact(&mut header).map_err(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            FrameError::Eof
        } else {
            FrameError::Io(e)
        }
    })?;

    let mut body_len_buf = [0_u8; 4];
    reader.read_exact(&mut body_len_buf).map_err(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            FrameError::Eof
        } else {
            FrameError::Io(e)
        }
    })?;
    let body_len = u32::from_be_bytes(body_len_buf) as usize;
    validate_kind_and_limit(kind, body_len)?;
    let mut body = vec![0_u8; body_len];
    if body_len > 0 {
        reader.read_exact(&mut body).map_err(|e| {
            if e.kind() == io::ErrorKind::UnexpectedEof {
                FrameError::Eof
            } else {
                FrameError::Io(e)
            }
        })?;
    }
    Ok(Some(Frame { kind, header, body }))
}

/// Read one framed message, validating `body_len <= max_body_bytes` BEFORE allocation.
/// Returns `Ok(None)` on a clean EOF at frame boundary.
pub fn read_frame<R: Read + ?Sized>(
    reader: &mut R,
    max_body_bytes: usize,
) -> Result<Option<Frame>, FrameError> {
    read_frame_checked(reader, |kind, body_len| {
        let limit = match kind {
            MessageKind::OpenRequest
            | MessageKind::ReadyResponse
            | MessageKind::CloseRequest
            | MessageKind::CloseAck
            | MessageKind::ErrorResponse => 0,
            MessageKind::DecodeRequest | MessageKind::DecodeResponse => max_body_bytes,
        };
        if body_len > limit {
            return Err(FrameError::BodyTooLarge {
                actual: body_len,
                limit,
            });
        }
        Ok(())
    })
}

/// Shared worker-side request reader enforcing pre-allocation caps AND protocol
/// session-state guards (`NotReady`, `AlreadyOpen`, `TooLarge`, `BadRequest`).
///
/// `active_max_window_samples` is `None` before `OpenRequest`/`ReadyResponse`
/// completes, and `Some(max_window_samples)` once a session is open.
pub fn read_worker_request_frame<R: Read + ?Sized>(
    reader: &mut R,
    active_max_window_samples: Option<u32>,
) -> Result<Option<Frame>, WorkerFrameError> {
    let mut state_err: Option<WorkerFrameError> = None;
    let res = read_frame_checked(reader, |kind, body_len| {
        // Reject absolute request body ceiling pre-allocation so oversize frames
        // are always diagnosed as TooLarge regardless of session state.
        if body_len > MAX_REQUEST_BODY_BYTES {
            return Err(FrameError::BodyTooLarge {
                actual: body_len,
                limit: MAX_REQUEST_BODY_BYTES,
            });
        }
        match kind {
            MessageKind::OpenRequest => {
                if active_max_window_samples.is_some() {
                    state_err = Some(WorkerFrameError::new(
                        ErrorCode::AlreadyOpen,
                        "session already open",
                    ));
                    return Err(FrameError::InvalidHeaderJson);
                }
                if body_len > 0 {
                    return Err(FrameError::BodyTooLarge {
                        actual: body_len,
                        limit: 0,
                    });
                }
            }
            MessageKind::DecodeRequest => {
                let Some(max_window) = active_max_window_samples else {
                    state_err = Some(WorkerFrameError::new(
                        ErrorCode::NotReady,
                        "decode received before Open/Ready",
                    ));
                    return Err(FrameError::InvalidHeaderJson);
                };
                let max_body = (max_window as usize)
                    .saturating_mul(4)
                    .min(MAX_REQUEST_BODY_BYTES);
                if body_len > max_body {
                    return Err(FrameError::BodyTooLarge {
                        actual: body_len,
                        limit: max_body,
                    });
                }
            }
            MessageKind::CloseRequest => {
                if body_len > 0 {
                    return Err(FrameError::BodyTooLarge {
                        actual: body_len,
                        limit: 0,
                    });
                }
            }
            _ => {
                state_err = Some(WorkerFrameError::new(
                    ErrorCode::BadRequest,
                    "unexpected request frame kind",
                ));
                return Err(FrameError::InvalidHeaderJson);
            }
        }
        Ok(())
    });
    match res {
        Ok(frame) => Ok(frame),
        Err(err) => Err(state_err
            .unwrap_or_else(|| WorkerFrameError::new(err.to_error_code(), err.to_string()))),
    }
}
