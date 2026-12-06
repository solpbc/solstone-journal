// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Supervised parakeet.cpp service client over owner-scoped framed IPC.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use solstone_core_parakeet_wire::{
    FrameError, HealthStatus, NormalizedTranscript, NormalizedWord, merge_chunk_words,
    plan_pcm_chunks,
    transport::{ClientError, ParakeetClient, connect_journal},
};
use ureq::unversioned::multipart::{Form, Part};

use crate::TranscribeError;

#[allow(dead_code)]
const HOST: &str = "127.0.0.1";
#[allow(dead_code)]
const SERVICE_NAME: &str = "parakeet-cpp";
#[allow(dead_code)]
const PORT_FILE: &str = "parakeet-cpp.port";
const PLACEMENT_FILE: &str = "parakeet-cpp.placement";
const MODEL_FILENAME: &str = "tdt-0.6b-v3-q8_0.gguf";
const COMPUTE_TYPE: &str = "q8_0";
const DEFAULT_DEVICE: &str = "auto";
const HEALTH_TIMEOUT: Duration = Duration::from_secs(1);
const TRANSCRIBE_TIMEOUT: Duration = Duration::from_secs(300);

/// Reusable single-recording IPC connection to `solstone-core-parakeet-serve`.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) struct ParakeetConnection {
    runtime: tokio::runtime::Runtime,
    client: ParakeetClient,
    next_request_id: u64,
    requests_sent: u64,
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub(crate) struct ParakeetConnection;

/// Connect to the journal's Parakeet helper over owner-scoped framed IPC and
/// require `HealthStatus::Ready`. Retryable failures use `reason = "server_not_ready"`
/// so `solstone_core_processing_record::predicate::is_failure_exhausted` keeps
/// deferrals exhaustion-exempt.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn connect_ipc(journal_path: &Path) -> Result<ParakeetConnection, TranscribeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| failure("local_protocol_error", error.to_string()))?;
    let client = runtime
        .block_on(async {
            let mut client = connect_journal(journal_path, HEALTH_TIMEOUT).await?;
            let health = client.health(HEALTH_TIMEOUT).await?;
            if health.status != HealthStatus::Ready {
                return Err(ClientError::Remote(
                    solstone_core_parakeet_wire::ErrorResponse::new(
                        None,
                        solstone_core_parakeet_wire::ErrorCode::NotReady,
                        "parakeet helper is still loading",
                    ),
                ));
            }
            Ok(client.with_limits(
                health.max_audio_seconds,
                health.max_request_bytes,
                health.max_output_bytes,
            ))
        })
        .map_err(map_client_error)?;
    Ok(ParakeetConnection {
        runtime,
        client,
        next_request_id: 1,
        requests_sent: 0,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub(crate) fn connect_ipc(_journal_path: &Path) -> Result<ParakeetConnection, TranscribeError> {
    require_supported_platform()?;
    Err(failure(
        "unsupported_platform",
        "parakeet helper IPC is unsupported on this platform",
    ))
}

/// Transcribe raw 16 kHz mono PCM samples using a lazily opened, reused
/// per-recording IPC connection (`slot`).
pub(crate) fn transcribe_pcm_with_connection(
    journal_path: &Path,
    slot: &mut Option<ParakeetConnection>,
    samples: &[f32],
) -> Result<TranscriptionResponse, TranscribeError> {
    require_supported_platform()?;
    transcribe_pcm_transport_with_connection(journal_path, slot, samples, TRANSCRIBE_TIMEOUT)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn transcribe_pcm_transport_with_connection(
    journal_path: &Path,
    slot: &mut Option<ParakeetConnection>,
    samples: &[f32],
    timeout: Duration,
) -> Result<TranscriptionResponse, TranscribeError> {
    if samples.is_empty() {
        return Ok(TranscriptionResponse {
            words: Vec::new(),
            text: String::new(),
        });
    }
    let chunks = plan_pcm_chunks(samples.len());
    if chunks.len() == 1 {
        let chunk = chunks[0];
        let transcript = send_chunk_with_reconnect(
            journal_path,
            slot,
            &samples[chunk.slice_start..chunk.slice_end],
            timeout,
        )?;
        return convert_normalized_transcript(transcript);
    }
    let mut chunk_results = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        let transcript = send_chunk_with_reconnect(
            journal_path,
            slot,
            &samples[chunk.slice_start..chunk.slice_end],
            timeout,
        )?;
        let validated = validate_normalized_transcript(transcript)?;
        chunk_results.push((chunk, validated.words));
    }
    let (text, words) = merge_chunk_words(samples.len(), &chunk_results);
    let duration = samples.len() as f64 / f64::from(solstone_core_parakeet_wire::SAMPLE_RATE);
    convert_normalized_transcript(NormalizedTranscript {
        text,
        frame_sec: 0.08,
        duration,
        words,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub(crate) fn transcribe_pcm_transport_with_connection(
    _journal_path: &Path,
    _slot: &mut Option<ParakeetConnection>,
    _samples: &[f32],
    _timeout: Duration,
) -> Result<TranscriptionResponse, TranscribeError> {
    Err(failure(
        "unsupported_platform",
        "parakeet helper IPC is unsupported on this platform",
    ))
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn send_chunk_with_reconnect(
    journal_path: &Path,
    slot: &mut Option<ParakeetConnection>,
    samples: &[f32],
    timeout: Duration,
) -> Result<NormalizedTranscript, TranscribeError> {
    if slot.is_none() {
        *slot = Some(connect_ipc(journal_path)?);
    }
    let was_used = slot
        .as_ref()
        .is_some_and(|connection| connection.requests_sent > 0);
    match send_single_chunk(slot.as_mut().expect("connection opened"), samples, timeout) {
        Ok(transcript) => Ok(transcript),
        Err(error) => {
            let can_reconnect = was_used && is_clean_disconnect(&error);
            if should_drop_connection(&error) {
                *slot = None;
            }
            if !can_reconnect {
                return Err(map_client_error(error));
            }
            *slot = Some(connect_ipc(journal_path)?);
            match send_single_chunk(slot.as_mut().expect("reconnected"), samples, timeout) {
                Ok(transcript) => Ok(transcript),
                Err(retry_error) => {
                    if should_drop_connection(&retry_error) {
                        *slot = None;
                    }
                    Err(map_client_error(retry_error))
                }
            }
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn send_single_chunk(
    connection: &mut ParakeetConnection,
    samples: &[f32],
    timeout: Duration,
) -> Result<NormalizedTranscript, ClientError> {
    let request_id = connection.next_request_id;
    connection.next_request_id = connection.next_request_id.saturating_add(1);
    let (_meta, transcript) = connection.runtime.block_on(
        connection
            .client
            .transcribe_pcm(request_id, samples, timeout),
    )?;
    connection.requests_sent = connection.requests_sent.saturating_add(1);
    Ok(transcript)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn is_clean_disconnect(error: &ClientError) -> bool {
    let kind = match error {
        ClientError::Io(io_err) | ClientError::Frame(FrameError::Io(io_err)) => io_err.kind(),
        _ => return false,
    };
    matches!(
        kind,
        io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
    )
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn should_drop_connection(error: &ClientError) -> bool {
    matches!(
        error,
        ClientError::Io(_)
            | ClientError::Frame(_)
            | ClientError::UnexpectedResponse(_)
            | ClientError::PeerAuth
    )
}

/// Validate a decoded wire transcript without ever placing transcript text in error details.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn validate_normalized_transcript(
    transcript: NormalizedTranscript,
) -> Result<NormalizedTranscript, TranscribeError> {
    if !transcript.frame_sec.is_finite()
        || transcript.frame_sec < 0.0
        || !transcript.duration.is_finite()
        || transcript.duration < 0.0
    {
        return Err(failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value",
                [],
            ),
        ));
    }
    let text = transcript.text.trim().to_owned();
    if transcript.words.is_empty() {
        if text.is_empty() {
            return Ok(NormalizedTranscript {
                text,
                frame_sec: transcript.frame_sec,
                duration: transcript.duration,
                words: Vec::new(),
            });
        }
        return Err(failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings",
                [],
            ),
        ));
    }
    let mut cleaned = Vec::with_capacity(transcript.words.len());
    for word in transcript.words {
        let token = word.word.trim();
        if token.is_empty() {
            return Err(failure(
                "contract_violation",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.cpp.word.timing.text.was.blank",
                    [],
                ),
            ));
        }
        if !word.start.is_finite()
            || !word.end.is_finite()
            || word.start < 0.0
            || word.end < word.start
            || !word.conf.is_none_or(f64::is_finite)
        {
            return Err(failure(
                "contract_violation",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value",
                    [],
                ),
            ));
        }
        cleaned.push(NormalizedWord {
            word: token.to_owned(),
            start: word.start,
            end: word.end,
            conf: word.conf,
        });
    }
    Ok(NormalizedTranscript {
        text,
        frame_sec: transcript.frame_sec,
        duration: transcript.duration,
        words: cleaned,
    })
}

/// Validate and convert wire words to `TranscriptionWord`, prepending the single
/// leading space expected by `stage.rs` (`w.word` is concatenated without separator).
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn convert_normalized_transcript(
    transcript: NormalizedTranscript,
) -> Result<TranscriptionResponse, TranscribeError> {
    let validated = validate_normalized_transcript(transcript)?;
    let words = validated
        .words
        .into_iter()
        .map(|w| TranscriptionWord {
            word: format!(" {}", w.word),
            start: w.start,
            end: w.end,
            probability: w.conf,
        })
        .collect();
    Ok(TranscriptionResponse {
        words,
        text: validated.text,
    })
}

/// Map `ClientError` to exhaustion-exempt `ParakeetCppDeferred` (`"server_not_ready"`,
/// exit `69`) or hard `ParakeetCppFailure` (exit `1`), leaking zero transcript text.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn map_client_error(error: ClientError) -> TranscribeError {
    if error.is_retryable() {
        return deferred(
            "server_not_ready",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet",
                [],
            ),
        );
    }
    let reason = match &error {
        ClientError::InvalidPayload => "invalid_json",
        ClientError::DigestMismatch => "contract_violation",
        ClientError::PeerAuth => "peer_auth_failed",
        ClientError::UnsupportedPlatform => "unsupported_platform",
        ClientError::Remote(err) => match err.code {
            solstone_core_parakeet_wire::ErrorCode::BadRequest => "bad_request",
            solstone_core_parakeet_wire::ErrorCode::TooLarge => "request_too_large",
            solstone_core_parakeet_wire::ErrorCode::AudioTooLong => "audio_too_long",
            solstone_core_parakeet_wire::ErrorCode::OutputTooLarge => "output_too_large",
            solstone_core_parakeet_wire::ErrorCode::InferenceError => "inference_error",
            solstone_core_parakeet_wire::ErrorCode::Busy
            | solstone_core_parakeet_wire::ErrorCode::NotReady
            | solstone_core_parakeet_wire::ErrorCode::DeadlineExceeded => "server_not_ready",
        },
        ClientError::UnexpectedResponse(_) | ClientError::Frame(_) | ClientError::Io(_) => {
            "local_protocol_error"
        }
    };
    failure(reason, format!("parakeet helper error ({reason})"))
}

/// Legacy HTTP loopback record retained until cleanup wave.
#[allow(dead_code)]
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct ParakeetServer {
    pub(crate) port: u16,
    pub(crate) base_url: String,
    pub(crate) auth_headers: Option<(String, String)>,
}

impl std::fmt::Debug for ParakeetServer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ParakeetServer")
            .field("port", &self.port)
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

/// The health outcome needed by connection setup.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HealthState {
    Ready,
    NotReady,
}

/// One normalized word timing from parakeet.cpp's verbose response.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TranscriptionWord {
    pub(crate) word: String,
    pub(crate) start: f64,
    pub(crate) end: f64,
    /// None when the engine supplied no measured confidence.
    pub(crate) probability: Option<f64>,
}

/// Parsed parakeet.cpp transcription response.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TranscriptionResponse {
    pub(crate) words: Vec<TranscriptionWord>,
    pub(crate) text: String,
}

/// Violations of the shared OpenAI-compatible verbose JSON word contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WordContractError {
    InvalidJson(String),
    NotObject,
    MissingWords,
    TextWithoutTimings,
    WordNotObject,
    MissingKey(&'static str),
    BlankWord,
    /// A numeric field was present but not a finite number.
    ///
    /// Carries the key and the JSON type found -- both structural. ⛔ Never the
    /// value, which for a transcript response is the owner's speech.
    InvalidNumber {
        key: &'static str,
        found: &'static str,
    },
}

/// Metadata retained in transcript headers for this backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelInfo {
    pub(crate) model: String,
    pub(crate) device: String,
    pub(crate) compute_type: String,
}

/// Read the supervisor-published parakeet.cpp port (legacy HTTP; kept until cleanup).
#[allow(dead_code)]
pub(crate) fn read_port(journal_path: &Path) -> Option<u16> {
    fs::read_to_string(health_path(journal_path, PORT_FILE))
        .ok()
        .and_then(|value| value.trim().parse().ok())
}

/// Read the validated supervisor-published parakeet.cpp placement.
pub(crate) fn read_placement(journal_path: &Path) -> Option<&'static str> {
    match fs::read_to_string(health_path(journal_path, PLACEMENT_FILE))
        .ok()?
        .trim()
    {
        "cpu" => Some("cpu"),
        "gpu" => Some("gpu"),
        _ => None,
    }
}

/// Probe the legacy HTTP health endpoint. Retained until cleanup wave.
#[allow(dead_code)]
pub(crate) fn probe_health(base_url: &str, timeout: Duration) -> HealthState {
    let agent = agent(timeout);
    let response = agent.get(&format!("{base_url}/health")).call();
    match response {
        Ok(response) if response.status().as_u16() == 200 => HealthState::Ready,
        Ok(_) | Err(_) => HealthState::NotReady,
    }
}

/// Connect to the legacy HTTP service. Retained until cleanup wave.
#[allow(dead_code)]
pub(crate) fn connect(journal_path: &Path) -> Result<ParakeetServer, TranscribeError> {
    let Some(port) = read_port(journal_path) else {
        return Err(deferred(
            "no_port",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet",
                [],
            ),
        ));
    };
    let base_url = base_url(port);
    let auth_headers = solstone_core_system::provider_runtime::parakeet_auth_headers(port);
    if cfg!(windows) && auth_headers.is_none() {
        return Err(deferred(
            "server_not_ready",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.parakeet.server.credentials.are.unavailable.in.this.process",
                [],
            ),
        ));
    }
    if probe_health_with_headers(&base_url, HEALTH_TIMEOUT, auth_headers.as_ref())
        != HealthState::Ready
    {
        return Err(deferred(
            "server_not_ready",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet",
                [],
            ),
        ));
    }
    Ok(ParakeetServer {
        port,
        base_url,
        auth_headers,
    })
}

/// Submit a WAV payload to legacy HTTP endpoint. Retained until cleanup wave.
#[allow(dead_code)]
pub(crate) fn transcribe(
    server: &ParakeetServer,
    wav_bytes: &[u8],
) -> Result<TranscriptionResponse, TranscribeError> {
    transcribe_with_timeout(server, wav_bytes, TRANSCRIBE_TIMEOUT)
}

/// Build transcript-header metadata, with supervisor placement overriding config.
pub(crate) fn get_model_info(
    journal_path: &Path,
    configured_device: Option<&str>,
) -> Result<ModelInfo, TranscribeError> {
    require_supported_platform()?;
    let configured_device = validated_device(configured_device)?;
    Ok(ModelInfo {
        model: MODEL_FILENAME.to_owned(),
        device: read_placement(journal_path)
            .unwrap_or(configured_device)
            .to_owned(),
        compute_type: COMPUTE_TYPE.to_owned(),
    })
}

#[allow(dead_code)]
pub(crate) fn transcribe_with_timeout(
    server: &ParakeetServer,
    wav_bytes: &[u8],
    timeout: Duration,
) -> Result<TranscriptionResponse, TranscribeError> {
    require_supported_platform()?;
    transcribe_transport_with_timeout(server, wav_bytes, timeout)
}

#[allow(dead_code)]
pub(crate) fn transcribe_transport_with_timeout(
    server: &ParakeetServer,
    wav_bytes: &[u8],
    timeout: Duration,
) -> Result<TranscriptionResponse, TranscribeError> {
    let form = Form::new()
        .text("response_format", "verbose_json")
        .text("timestamp_granularities[]", "word")
        .part(
            "file",
            Part::bytes(wav_bytes)
                .file_name("audio.wav")
                .mime_str("audio/wav")
                .map_err(|error| failure("local_protocol_error", error.to_string()))?,
        );
    let request = agent(timeout).post(&format!("{}/v1/audio/transcriptions", server.base_url));
    let request = with_auth_post_headers(request, server.auth_headers.as_ref());
    let response = request.send(form).map_err(map_ureq_error)?;
    if response.status().as_u16() != 200 {
        return Err(failure(
            "transcription_http_error",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.http.status",
                [("status", &(response.status().as_u16()))],
            ),
        ));
    }
    let mut body = response.into_body();
    let mut text = String::new();
    body.as_reader()
        .read_to_string(&mut text)
        .map_err(map_response_read_error)?;
    parse_transcription_response(&text)
}

#[allow(dead_code)]
fn parse_transcription_response(text: &str) -> Result<TranscriptionResponse, TranscribeError> {
    parse_verbose_json(text).map_err(|error| match error {
        WordContractError::InvalidJson(error) => failure(
            "invalid_json",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.response.json.was.invalid.error",
                [("error", &(error))],
            ),
        ),
        WordContractError::NotObject => failure(
            "invalid_json",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.response.json.was.not.an.object",
                [],
            ),
        ),
        WordContractError::MissingWords => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.response.missing.top.level.words",
                [],
            ),
        ),
        WordContractError::TextWithoutTimings => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings",
                [],
            ),
        ),
        WordContractError::WordNotObject => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.word.timing.item.must.be.an.object",
                [],
            ),
        ),
        WordContractError::MissingKey(key) => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.word.timing.missing.key.key",
                [("key", &(key))],
            ),
        ),
        WordContractError::BlankWord => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.word.timing.text.was.blank",
                [],
            ),
        ),
        WordContractError::InvalidNumber { .. } => failure(
            "contract_violation",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value",
                [],
            ),
        ),
    })
}

/// Parse the OpenAI-compatible verbose JSON word-timing response used by hosted STT.
pub(crate) fn parse_verbose_json(text: &str) -> Result<TranscriptionResponse, WordContractError> {
    let payload: Value = serde_json::from_str(text)
        .map_err(|error| WordContractError::InvalidJson(error.to_string()))?;
    let object = payload.as_object().ok_or(WordContractError::NotObject)?;
    let raw_words = object
        .get("words")
        .and_then(Value::as_array)
        .ok_or(WordContractError::MissingWords)?;
    let text = match object.get("text") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(value)) => value.trim().to_owned(),
        Some(value) => value.to_string().trim_matches('"').trim().to_owned(),
    };
    if raw_words.is_empty() {
        if text.is_empty() {
            return Ok(TranscriptionResponse {
                words: Vec::new(),
                text,
            });
        }
        return Err(WordContractError::TextWithoutTimings);
    }

    let words = raw_words
        .iter()
        .map(parse_word)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(TranscriptionResponse { words, text })
}

fn parse_word(value: &Value) -> Result<TranscriptionWord, WordContractError> {
    let object = value.as_object().ok_or(WordContractError::WordNotObject)?;
    let token = object
        .get("word")
        .ok_or(WordContractError::MissingKey("word"))?
        .to_string()
        .trim_matches('"')
        .trim()
        .to_owned();
    if token.is_empty() {
        return Err(WordContractError::BlankWord);
    }
    let start = finite_word_number(object, "start")?;
    let end = finite_word_number(object, "end")?;
    // 🔴 An ABSENT `conf` and an explicit `conf: null` carry the same information --
    // no confidence available for this word -- so they must not have opposite
    // outcomes. Neither is a measured probability of 1.0.
    //
    // Measured on an owner's journal 2026-09-01: the confidential ASR shim returns
    // `conf: null` for some words, and one such word threw away the entire transcript
    // of a five-minute recording. That was the last layer of the transcript-loss bug.
    //
    // 🔒 A `conf` that is present and non-null but not a finite number -- a string, a
    // boolean -- is still a contract violation, and `start`/`end` stay strict, because
    // word timings are load-bearing for the timeline.
    let probability = match object.get("conf") {
        None | Some(Value::Null) => None,
        Some(value) => Some(value.as_f64().filter(|value| value.is_finite()).ok_or(
            WordContractError::InvalidNumber {
                key: "conf",
                found: json_type_name(value),
            },
        )?),
    };
    Ok(TranscriptionWord {
        word: format!(" {token}"),
        start,
        end,
        probability,
    })
}

fn finite_word_number(
    object: &serde_json::Map<String, Value>,
    key: &'static str,
) -> Result<f64, WordContractError> {
    let Some(value) = object.get(key) else {
        return Err(WordContractError::InvalidNumber {
            key,
            found: "absent",
        });
    };
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or(WordContractError::InvalidNumber {
            key,
            found: json_type_name(value),
        })
}

/// The JSON type of a value, for diagnostics. ⛔ Structural only, never the value.
fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(number) => {
            if number.is_f64() {
                "non-finite number"
            } else {
                "number"
            }
        }
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn require_supported_platform() -> Result<(), TranscribeError> {
    matches!(std::env::consts::OS, "linux" | "windows")
        .then_some(())
        .ok_or_else(|| {
            failure(
                "unsupported_platform",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and",
                    [],
                ),
            )
        })
}

#[allow(dead_code)]
fn probe_health_with_headers(
    base_url: &str,
    timeout: Duration,
    auth_headers: Option<&(String, String)>,
) -> HealthState {
    let request = agent(timeout).get(&format!("{base_url}/health"));
    let response = with_auth_get_headers(request, auth_headers).call();
    match response {
        Ok(response) if response.status().as_u16() == 200 => HealthState::Ready,
        Ok(_) | Err(_) => HealthState::NotReady,
    }
}

#[allow(dead_code)]
fn with_auth_get_headers(
    request: ureq::RequestBuilder<ureq::typestate::WithoutBody>,
    auth_headers: Option<&(String, String)>,
) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
    let Some((authorization, nonce)) = auth_headers else {
        return request;
    };
    request
        .header("Authorization", authorization)
        .header("X-Solstone-Nonce", nonce)
}

#[allow(dead_code)]
fn with_auth_post_headers(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    auth_headers: Option<&(String, String)>,
) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
    let Some((authorization, nonce)) = auth_headers else {
        return request;
    };
    request
        .header("Authorization", authorization)
        .header("X-Solstone-Nonce", nonce)
}

fn validated_device(configured_device: Option<&str>) -> Result<&str, TranscribeError> {
    let device = configured_device.unwrap_or(DEFAULT_DEVICE);
    matches!(device, "auto" | "cpu")
        .then_some(device)
        .ok_or_else(|| {
            failure(
                "invalid_config",
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu",
                    [],
                ),
            )
        })
}

fn health_path(journal_path: &Path, name: &str) -> PathBuf {
    journal_path.join("health").join(name)
}

#[allow(dead_code)]
fn base_url(port: u16) -> String {
    format!("http://{HOST}:{port}")
}

#[allow(dead_code)]
fn agent(timeout: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(timeout))
        .timeout_recv_response(Some(timeout))
        .timeout_recv_body(Some(timeout))
        .timeout_global(Some(timeout))
        .build();
    ureq::Agent::new_with_config(config)
}

#[allow(dead_code)]
fn map_ureq_error(error: ureq::Error) -> TranscribeError {
    match error {
        ureq::Error::Timeout(_) => deferred(
            "read_timeout",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.transcription.request.timed.out",
                [],
            ),
        ),
        ureq::Error::Protocol(error) => deferred("server_disconnected", error.to_string()),
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => {
            deferred("connect_error", error.to_string())
        }
        ureq::Error::Io(error) => map_io_error(error),
        ureq::Error::Http(error) => failure("local_protocol_error", error.to_string()),
        ureq::Error::BadUri(error) => failure("local_protocol_error", error),
        ureq::Error::RequireHttpsOnly(error) => failure("unsupported_protocol", error.to_string()),
        ureq::Error::TlsRequired => failure(
            "unsupported_protocol",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.tls.is.required",
                [],
            ),
        ),
        ureq::Error::StatusCode(status) => failure(
            "transcription_http_error",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.cpp.http.status",
                [("status", &(status))],
            ),
        ),
        error => deferred("transport_error", error.to_string()),
    }
}

#[allow(dead_code)]
fn map_response_read_error(error: io::Error) -> TranscribeError {
    map_io_error(error)
}

#[allow(dead_code)]
fn map_io_error(error: io::Error) -> TranscribeError {
    use io::ErrorKind;

    match error.kind() {
        ErrorKind::TimedOut => deferred("read_timeout", error.to_string()),
        ErrorKind::ConnectionRefused => deferred("connect_error", error.to_string()),
        ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::BrokenPipe => {
            deferred("server_disconnected", error.to_string())
        }
        _ => deferred("network_error", error.to_string()),
    }
}

fn deferred(
    reason: impl Into<String>,
    detail: impl Into<crate::TranscribeDetail>,
) -> TranscribeError {
    TranscribeError::ParakeetCppDeferred {
        reason: reason.into(),
        detail: detail.into(),
    }
}

fn failure(
    reason: impl Into<String>,
    detail: impl Into<crate::TranscribeDetail>,
) -> TranscribeError {
    TranscribeError::ParakeetCppFailure {
        reason: reason.into(),
        detail: detail.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    #[cfg(target_os = "linux")]
    use super::{COMPUTE_TYPE, MODEL_FILENAME, get_model_info};
    use super::{
        WordContractError, connect, map_ureq_error, parse_transcription_response,
        parse_verbose_json, read_placement, read_port,
    };
    use crate::TranscribeError;
    use crate::config::{parakeet_cpp_device, read_transcribe_config};

    #[test]
    fn cpp_words_and_unavailable_confidence_survive_native_publication() {
        let response = parse_verbose_json(r#"{"text":"A test is ready.","words":[{"word":"A","start":0.125,"end":0.25},{"word":"test","start":0.3,"end":0.5,"conf":null},{"word":"is","start":0.75,"end":1.0,"conf":1.0},{"word":"ready.","start":1.125,"end":1.5,"conf":0.625}]}"#).unwrap();
        crate::transcript::tests::assert_word_persistence(
            &response,
            json!([
                {"word":" A","start":0.125,"end":0.25,"probability":null},
                {"word":" test","start":0.3,"end":0.5,"probability":null},
                {"word":" is","start":0.75,"end":1.0,"probability":1.0},
                {"word":" ready.","start":1.125,"end":1.5,"probability":0.625}
            ]),
            json!({"start":0.125,"end":1.5}),
            None,
            "23:59:59",
        );
        let reduction = solstone_core_observe_audio::AudioReduction {
            segments: vec![solstone_core_observe_audio::SpeechSegment {
                original_start_s: 10.0,
                original_end_s: 14.0,
                reduced_start_s: 0.0,
                reduced_end_s: 4.0,
            }],
            original_duration_s: 20.0,
            reduced_duration_s: 4.0,
        };
        crate::transcript::tests::assert_word_persistence(
            &response,
            json!([
                {"word":" A","start":10.125,"end":10.25,"probability":null},
                {"word":" test","start":10.3,"end":10.5,"probability":null},
                {"word":" is","start":10.75,"end":11.0,"probability":1.0},
                {"word":" ready.","start":11.125,"end":11.5,"probability":0.625}
            ]),
            json!({"start":10.125,"end":11.5}),
            Some(&reduction),
            "00:00:09",
        );
    }

    /// `conf: null` must behave exactly like an absent `conf`.
    ///
    /// Measured on an owner's journal: the confidential ASR shim emits
    /// `conf: null` for some words, and one such word discarded the whole transcript
    /// of a five-minute recording -- while an ABSENT `conf` on the same word would
    /// have defaulted cleanly. Same information, opposite outcome.
    #[test]
    fn a_null_confidence_is_treated_as_absent() {
        let with_null =
            parse_verbose_json(r#"{"words":[{"word":"hi","start":0.0,"end":0.5,"conf":null}]}"#)
                .expect("a null confidence must not discard the transcript");
        let absent = parse_verbose_json(r#"{"words":[{"word":"hi","start":0.0,"end":0.5}]}"#)
            .expect("an absent confidence is valid");
        assert_eq!(with_null, absent);
        assert_eq!(with_null.words[0].probability, None);
    }

    /// 🔒 Negative twins: only `null` is forgiven, and only for `conf`.
    #[test]
    fn other_non_numeric_word_fields_are_still_contract_violations() {
        for payload in [
            // conf present, non-null, not a number
            r#"{"words":[{"word":"hi","start":0.0,"end":0.5,"conf":"high"}]}"#,
            r#"{"words":[{"word":"hi","start":0.0,"end":0.5,"conf":true}]}"#,
            // timings are load-bearing and stay strict
            r#"{"words":[{"word":"hi","start":null,"end":0.5}]}"#,
            r#"{"words":[{"word":"hi","start":0.0,"end":null}]}"#,
            r#"{"words":[{"word":"hi","end":0.5}]}"#,
        ] {
            let error = parse_verbose_json(payload).unwrap_err();
            assert!(
                matches!(error, WordContractError::InvalidNumber { .. }),
                "must refuse: {payload} (got {error:?})"
            );
        }
    }

    #[test]
    fn missing_port_defers_with_no_port() {
        let temporary = tempfile::tempdir().unwrap();

        let error = connect(temporary.path()).unwrap_err();

        assert_deferred_reason(error, "no_port");
    }

    #[test]
    fn catch_all_ureq_error_defers_with_transport_error() {
        let error = map_ureq_error(ureq::Error::RedirectFailed);

        assert_deferred_reason(error, "transport_error");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn placement_overrides_configured_device() {
        let temporary = tempfile::tempdir().unwrap();
        write_placement(temporary.path(), "gpu");

        let info = get_model_info(temporary.path(), Some("cpu")).unwrap();

        assert_eq!(info.model, MODEL_FILENAME);
        assert_eq!(info.device, "gpu");
        assert_eq!(info.compute_type, COMPUTE_TYPE);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn configured_device_is_used_without_placement() {
        let temporary = tempfile::tempdir().unwrap();

        let info = get_model_info(temporary.path(), Some("cpu")).unwrap();

        assert_eq!(info.device, "cpu");
        assert_eq!(read_placement(temporary.path()), None);
    }

    #[test]
    fn empty_words_and_empty_text_are_a_valid_empty_result() {
        let response = parse_transcription_response(r#"{"words":[],"text":""}"#).unwrap();

        assert!(response.words.is_empty());
        assert_eq!(response.text, "");
    }

    #[test]
    fn shared_verbose_parser_marks_each_contract_failure_and_cpp_maps_it_hard() {
        let cases = [
            ("{", "invalid_json"),
            ("[]", "invalid_json"),
            ("{}", "contract_violation"),
            (r#"{"words":[],"text":"hello"}"#, "contract_violation"),
            (r#"{"words":[1]}"#, "contract_violation"),
            (r#"{"words":[{}]}"#, "contract_violation"),
            (
                r#"{"words":[{"word":"hello","start":"bad","end":1.0}]}"#,
                "contract_violation",
            ),
            (
                r#"{"words":[{"word":"","start":1.0,"end":2.0}]}"#,
                "contract_violation",
            ),
            (
                r#"{"words":[{"word":"  ","start":1.0,"end":2.0}]}"#,
                "contract_violation",
            ),
        ];

        for (index, (payload, expected_reason)) in cases.into_iter().enumerate() {
            let marker = parse_verbose_json(payload).unwrap_err();
            match (index, marker) {
                (0, WordContractError::InvalidJson(_))
                | (1, WordContractError::NotObject)
                | (2, WordContractError::MissingWords)
                | (3, WordContractError::TextWithoutTimings)
                | (4, WordContractError::WordNotObject)
                | (5, WordContractError::MissingKey("word"))
                | (6, WordContractError::InvalidNumber { .. })
                | (7, WordContractError::BlankWord)
                | (8, WordContractError::BlankWord) => {}
                (_, marker) => panic!("unexpected contract marker: {marker:?}"),
            }
            assert_failure_reason(
                parse_transcription_response(payload).unwrap_err(),
                expected_reason,
            );
        }
    }

    #[test]
    fn parakeet_coreml_timeout_config_does_not_set_cpp_device() {
        let temporary = tempfile::tempdir().unwrap();
        let config_directory = temporary.path().join("config");
        fs::create_dir_all(&config_directory).unwrap();
        fs::write(
            config_directory.join("journal.json"),
            json!({"transcribe":{"parakeet":{"timeout_sec":10}}}).to_string(),
        )
        .unwrap();
        let config = read_transcribe_config(temporary.path()).unwrap();

        assert_eq!(parakeet_cpp_device(&config), None);
    }

    fn write_port(journal_path: &std::path::Path, port: u16) {
        let health = journal_path.join("health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("parakeet-cpp.port"), port.to_string()).unwrap();
    }

    #[cfg(target_os = "linux")]
    fn write_placement(journal_path: &std::path::Path, device: &str) {
        let health = journal_path.join("health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("parakeet-cpp.placement"), device).unwrap();
    }

    fn assert_deferred_reason(error: TranscribeError, expected_reason: &str) {
        assert_eq!(error.exit_code(), 69);
        let TranscribeError::ParakeetCppDeferred { reason, .. } = error else {
            panic!("expected deferred parakeet.cpp error");
        };
        assert_eq!(reason, expected_reason);
    }

    fn assert_failure_reason(error: TranscribeError, expected_reason: &str) {
        assert_eq!(error.exit_code(), 1);
        let TranscribeError::ParakeetCppFailure { reason, .. } = error else {
            panic!("expected hard parakeet.cpp error");
        };
        assert_eq!(reason, expected_reason);
    }

    #[test]
    fn port_file_is_trimmed_and_invalid_placement_is_rejected() {
        let temporary = tempfile::tempdir().unwrap();
        write_port(temporary.path(), 4321);
        fs::write(
            temporary.path().join("health/parakeet-cpp.placement"),
            "invalid\n",
        )
        .unwrap();

        assert_eq!(read_port(temporary.path()), Some(4321));
        assert_eq!(read_placement(temporary.path()), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn wire_validation_prepends_leading_space_and_rejects_bad_contracts_without_leaking_text() {
        use solstone_core_parakeet_wire::{NormalizedTranscript, NormalizedWord};

        let ok = super::convert_normalized_transcript(NormalizedTranscript {
            text: "Hello world".to_owned(),
            frame_sec: 0.08,
            duration: 1.0,
            words: vec![
                NormalizedWord {
                    word: "Hello".to_owned(),
                    start: 0.0,
                    end: 0.4,
                    conf: Some(0.9),
                },
                NormalizedWord {
                    word: "world".to_owned(),
                    start: 0.5,
                    end: 0.9,
                    conf: None,
                },
            ],
        })
        .expect("valid transcript");
        assert_eq!(ok.words[0].word, " Hello");
        assert_eq!(ok.words[0].probability, Some(0.9));
        assert_eq!(ok.words[1].word, " world");
        assert_eq!(ok.words[1].probability, None);

        let empty = super::convert_normalized_transcript(NormalizedTranscript {
            text: "   ".to_owned(),
            frame_sec: 0.08,
            duration: 0.0,
            words: Vec::new(),
        })
        .expect("empty transcript");
        assert!(empty.words.is_empty());
        assert_eq!(empty.text, "");

        let secret = "PRIVATE_OWNER_SECRET_PHRASE";
        for bad in [
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: Vec::new(),
            },
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: vec![NormalizedWord {
                    word: "   ".to_owned(),
                    start: 0.0,
                    end: 0.1,
                    conf: None,
                }],
            },
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: vec![NormalizedWord {
                    word: secret.to_owned(),
                    start: -0.1,
                    end: 0.5,
                    conf: None,
                }],
            },
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: vec![NormalizedWord {
                    word: secret.to_owned(),
                    start: 0.6,
                    end: 0.5,
                    conf: None,
                }],
            },
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: vec![NormalizedWord {
                    word: secret.to_owned(),
                    start: f64::NAN,
                    end: 0.5,
                    conf: None,
                }],
            },
            NormalizedTranscript {
                text: secret.to_owned(),
                frame_sec: 0.08,
                duration: 1.0,
                words: vec![NormalizedWord {
                    word: secret.to_owned(),
                    start: 0.0,
                    end: 0.5,
                    conf: Some(f64::INFINITY),
                }],
            },
        ] {
            let err = super::convert_normalized_transcript(bad).unwrap_err();
            assert!(!err.to_string().contains(secret), "leaked speech text");
            assert_failure_reason(err, "contract_violation");
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn retryable_wire_errors_map_to_exhaustion_exempt_server_not_ready() {
        use solstone_core_parakeet_wire::{ErrorCode, ErrorResponse, transport::ClientError};
        use solstone_core_processing_record::predicate::is_failure_exhausted;

        for err in [
            ClientError::Io(std::io::Error::from(std::io::ErrorKind::NotFound)),
            ClientError::Io(std::io::Error::from(std::io::ErrorKind::ConnectionRefused)),
            ClientError::Io(std::io::Error::from(std::io::ErrorKind::TimedOut)),
            ClientError::Remote(ErrorResponse::new(Some(1), ErrorCode::Busy, "busy")),
            ClientError::Remote(ErrorResponse::new(Some(1), ErrorCode::NotReady, "loading")),
            ClientError::Remote(ErrorResponse::new(
                Some(1),
                ErrorCode::DeadlineExceeded,
                "deadline",
            )),
        ] {
            let mapped = super::map_client_error(err);
            assert_eq!(mapped.exit_code(), 69);
            let TranscribeError::ParakeetCppDeferred { reason, .. } = mapped else {
                panic!("expected ParakeetCppDeferred");
            };
            assert_eq!(reason, "server_not_ready");
            assert!(
                !is_failure_exhausted(&json!({
                    "state": "failed",
                    "handler": "transcribe",
                    "attempts": 1000,
                    "reason_code": reason,
                })),
                "transcribe deferral must stay exhaustion-exempt at attempts=1000"
            );
            assert!(
                is_failure_exhausted(&json!({
                    "state": "failed",
                    "handler": "transcribe",
                    "attempts": 1000,
                    "reason_code": "inference_error",
                })),
                "positive control: hard inference_error exhausts retry bound"
            );
        }

        let fatal = super::map_client_error(ClientError::Remote(ErrorResponse::new(
            Some(1),
            ErrorCode::InferenceError,
            "PRIVATE_SECRET",
        )));
        assert!(!fatal.to_string().contains("PRIVATE_SECRET"));
        assert_failure_reason(fatal, "inference_error");
    }
}
