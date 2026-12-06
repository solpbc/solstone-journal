// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Framed binary IPC protocol, C-API JSON normalizer, long-interval PCM chunking,
//! and owner-scoped transport helpers for the bundled Parakeet speech helper.
//!
//! Deliberately carries no dynamic-library loader dependency so static musl
//! binaries can depend on it directly.

pub mod chunk;
pub mod frame;
pub mod normalize;
pub mod transport;

pub use chunk::{
    CLIENT_CHUNK_OVERLAP_SAMPLES, CLIENT_CHUNK_OVERLAP_SECONDS, CLIENT_CHUNK_WINDOW_SAMPLES,
    CLIENT_CHUNK_WINDOW_SECONDS, CLIENT_DIRECT_MAX_SAMPLES, CLIENT_DIRECT_MAX_SECONDS, PcmChunk,
    merge_chunk_words, plan_pcm_chunks,
};
pub use frame::{
    DEFAULT_DEADLINE_MS, DEFAULT_MAX_AUDIO_SECONDS, DEFAULT_MAX_OUTPUT_BYTES,
    DEFAULT_MAX_REQUEST_BODY_BYTES, ErrorCode, ErrorResponse, Frame, FrameError, HealthResponse,
    HealthStatus, MAX_AUDIO_SAMPLES, MAX_HEADER_BYTES, MessageKind, PROTOCOL_MAGIC,
    PROTOCOL_VERSION, SAMPLE_RATE, ShutdownAck, ShutdownRequest, TranscribePcmRequest,
    TranscribePcmResponse, decode_pcm_f32le, encode_pcm_f32le, read_frame, sha256_hex, write_frame,
};
pub use normalize::{
    NormalizeError, NormalizedTranscript, NormalizedWord, normalize_capi_batch_json,
};
