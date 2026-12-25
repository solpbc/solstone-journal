// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Supervised parakeet.cpp service client over owner-scoped framed IPC.

use std::fs;
#[cfg(any(target_os = "linux", windows))]
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
#[cfg(any(target_os = "linux", windows))]
use solstone_core_parakeet_wire::{
    FrameError, HealthStatus, NormalizedTranscript, NormalizedWord, SAMPLE_RATE,
    transport::{ClientError, ParakeetClient, connect_journal},
};

use crate::TranscribeError;
#[cfg(any(target_os = "linux", windows))]
use crate::acoustic_windows::AcousticWindows;
use crate::speech::{ModelInfo, Recognition, SpeechSpan};
#[cfg(any(target_os = "linux", windows))]
use crate::speech::{SeamSpacing, recognize_planned_windows_with_spacing};

const PLACEMENT_FILE: &str = "parakeet-cpp.placement";
const MODEL_FILENAME: &str = "tdt-0.6b-v3-q8_0.gguf";
const COMPUTE_TYPE: &str = "q8_0";
const DEFAULT_DEVICE: &str = "auto";
#[cfg(any(target_os = "linux", windows))]
const HEALTH_TIMEOUT: Duration = Duration::from_secs(1);
const TRANSCRIBE_TIMEOUT: Duration = Duration::from_secs(300);

/// Reusable single-recording IPC connection to `solstone-core-parakeet-serve`.
#[cfg(any(target_os = "linux", windows))]
pub(crate) struct ParakeetConnection {
    runtime: tokio::runtime::Runtime,
    client: ParakeetClient,
    next_request_id: u64,
    requests_sent: u64,
}

#[cfg(not(any(target_os = "linux", windows)))]
#[derive(Debug)]
pub(crate) struct ParakeetConnection;

/// Connect to the journal's Parakeet helper over owner-scoped framed IPC and
/// require `HealthStatus::Ready`. Retryable failures use `reason = "server_not_ready"`
/// so `solstone_core_processing_record::predicate::is_failure_exhausted` keeps
/// deferrals exhaustion-exempt.
#[cfg(all(feature = "test-hooks", any(target_os = "linux", windows)))]
pub(crate) fn connect_ipc(journal_path: &Path) -> Result<ParakeetConnection, TranscribeError> {
    connect_before(journal_path, std::time::Instant::now() + HEALTH_TIMEOUT)
}

#[cfg(any(target_os = "linux", windows))]
fn remaining(deadline: std::time::Instant) -> Result<Duration, ClientError> {
    deadline
        .checked_duration_since(std::time::Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| ClientError::Io(io::ErrorKind::TimedOut.into()))
}

#[cfg(any(target_os = "linux", windows))]
fn connect_before(
    journal_path: &Path,
    deadline: std::time::Instant,
) -> Result<ParakeetConnection, TranscribeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| failure("local_protocol_error", error.to_string()))?;
    let client = runtime
        .block_on(async {
            let mut client =
                connect_journal(journal_path, HEALTH_TIMEOUT.min(remaining(deadline)?)).await?;
            let health = client
                .health(HEALTH_TIMEOUT.min(remaining(deadline)?))
                .await?;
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

#[cfg(not(any(target_os = "linux", windows)))]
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
) -> Result<Recognition, TranscribeError> {
    require_supported_platform()?;
    transcribe_pcm_transport_with_connection(journal_path, slot, samples, TRANSCRIBE_TIMEOUT)
}

#[cfg(any(target_os = "linux", windows))]
pub(crate) fn transcribe_pcm_transport_with_connection(
    journal_path: &Path,
    slot: &mut Option<ParakeetConnection>,
    samples: &[f32],
    timeout: Duration,
) -> Result<Recognition, TranscribeError> {
    let windows = AcousticWindows::PARAKEET.plan(samples.len());
    recognize_planned_windows_with_spacing(
        samples,
        &windows,
        SAMPLE_RATE,
        SeamSpacing::None,
        |_, _, window| {
            let transcript = send_chunk_with_reconnect(journal_path, slot, window, timeout)?;
            convert_normalized_transcript(transcript)
        },
    )
}

#[cfg(not(any(target_os = "linux", windows)))]
pub(crate) fn transcribe_pcm_transport_with_connection(
    _journal_path: &Path,
    _slot: &mut Option<ParakeetConnection>,
    _samples: &[f32],
    _timeout: Duration,
) -> Result<Recognition, TranscribeError> {
    Err(failure(
        "unsupported_platform",
        "parakeet helper IPC is unsupported on this platform",
    ))
}

#[cfg(any(target_os = "linux", windows))]
fn send_chunk_with_reconnect(
    journal_path: &Path,
    slot: &mut Option<ParakeetConnection>,
    samples: &[f32],
    timeout: Duration,
) -> Result<NormalizedTranscript, TranscribeError> {
    use solstone_core_journal_io::{
        LockError,
        locking::{LockOptions, hold_lock},
    };
    use std::time::Instant;

    // One helper per journal, one outstanding inference. Live, batch and
    // separate processes may still decode, detect speech and label speakers
    // concurrently. A supervised child exiting also releases its turn.
    let start = Instant::now();
    let deadline = start + timeout;
    let _turn = hold_lock(
        journal_path.join("health/parakeet-inference"),
        LockOptions {
            timeout,
            ..Default::default()
        },
    )
    .map_err(|err| match err {
        LockError::Timeout(_) => {
            log::warn!(
                "parakeet admission timed out after {} ms",
                start.elapsed().as_millis()
            );
            map_client_error(ClientError::Io(io::ErrorKind::TimedOut.into()))
        }
        LockError::Io { source, .. } => map_client_error(ClientError::Io(source)),
    })?;
    let wait_ms = start.elapsed().as_millis();
    let started = Instant::now();
    let mut reused = slot.as_ref().is_some_and(|conn| conn.requests_sent > 0);
    loop {
        if slot.is_none() {
            *slot = Some(connect_before(journal_path, deadline)?);
        }
        let budget = remaining(deadline).map_err(map_client_error)?;
        let result = send_single_chunk(slot.as_mut().expect("connection opened"), samples, budget);
        log::debug!(
            "parakeet inference wait_ms={wait_ms} request_ms={}",
            started.elapsed().as_millis()
        );
        match result {
            Ok(transcript) => return Ok(transcript),
            Err(error) => {
                let reconnect = reused && is_clean_disconnect(&error);
                if reconnect || should_drop_connection(&error) {
                    *slot = None;
                }
                if !reconnect {
                    return Err(map_client_error(error));
                }
                reused = false;
            }
        }
    }
}

#[cfg(any(target_os = "linux", windows))]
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

#[cfg(any(target_os = "linux", windows))]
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

#[cfg(any(target_os = "linux", windows))]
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
#[cfg(any(target_os = "linux", windows))]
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

/// Validate and convert wire words to `SpeechSpan`, prepending the single
/// leading space expected by `stage.rs` (`w.word` is concatenated without separator).
#[cfg(any(target_os = "linux", windows))]
fn convert_normalized_transcript(
    transcript: NormalizedTranscript,
) -> Result<Recognition, TranscribeError> {
    let validated = validate_normalized_transcript(transcript)?;
    let words = validated
        .words
        .into_iter()
        .map(|w| SpeechSpan {
            precision: crate::speech::Precision::Word,
            text: format!(" {}", w.word),
            start: w.start,
            end: w.end,
            probability: w.conf,
        })
        .collect();
    Ok(Recognition {
        spans: words,
        text: validated.text,
    })
}

/// Map `ClientError` to exhaustion-exempt `ParakeetCppDeferred` (`"server_not_ready"`,
/// exit `69`) or hard `ParakeetCppFailure` (exit `1`), leaking zero transcript text.
#[cfg(any(target_os = "linux", windows))]
fn map_client_error(error: ClientError) -> TranscribeError {
    if error.is_retryable() {
        use solstone_core_parakeet_wire::ErrorCode;
        let cause = match &error {
            ClientError::Remote(e) if e.code == ErrorCode::Busy => "busy",
            ClientError::Remote(e) if e.code == ErrorCode::NotReady => "loading",
            ClientError::Remote(e) if e.code == ErrorCode::DeadlineExceeded => "deadline",
            ClientError::Io(e) | ClientError::Frame(FrameError::Io(e))
                if e.kind() == io::ErrorKind::TimedOut =>
            {
                "timeout"
            }
            ClientError::Remote(_) => "remote",
            _ => "transport",
        };
        log::warn!("parakeet deferred cause={cause}");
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

/// Parse the OpenAI-compatible verbose JSON word-timing response used by hosted STT.
pub(crate) fn parse_verbose_json(text: &str) -> Result<Recognition, WordContractError> {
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
            return Ok(Recognition {
                spans: Vec::new(),
                text,
            });
        }
        return Err(WordContractError::TextWithoutTimings);
    }

    let words = raw_words
        .iter()
        .map(parse_word)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Recognition { spans: words, text })
}

fn parse_word(value: &Value) -> Result<SpeechSpan, WordContractError> {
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
    Ok(SpeechSpan {
        precision: crate::speech::Precision::Word,
        text: format!(" {token}"),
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

#[cfg(any(target_os = "linux", windows))]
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
    use super::{WordContractError, parse_verbose_json, read_placement};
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
        assert_eq!(with_null.spans[0].probability, None);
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
        let response = parse_verbose_json(r#"{"words":[],"text":""}"#).unwrap();

        assert!(response.spans.is_empty());
        assert_eq!(response.text, "");
    }

    #[test]
    fn shared_verbose_parser_marks_each_contract_failure() {
        let cases = [
            "{",
            "[]",
            "{}",
            r#"{"words":[],"text":"hello"}"#,
            r#"{"words":[1]}"#,
            r#"{"words":[{}]}"#,
            r#"{"words":[{"word":"hello","start":"bad","end":1.0}]}"#,
            r#"{"words":[{"word":"","start":1.0,"end":2.0}]}"#,
            r#"{"words":[{"word":"  ","start":1.0,"end":2.0}]}"#,
        ];

        for (index, payload) in cases.into_iter().enumerate() {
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

    #[cfg(target_os = "linux")]
    fn write_placement(journal_path: &std::path::Path, device: &str) {
        let health = journal_path.join("health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("parakeet-cpp.placement"), device).unwrap();
    }

    #[cfg(any(target_os = "linux", windows))]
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
    fn invalid_placement_is_rejected() {
        let temporary = tempfile::tempdir().unwrap();
        let health = temporary.path().join("health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("parakeet-cpp.placement"), "invalid\n").unwrap();

        assert_eq!(read_placement(temporary.path()), None);
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    #[test]
    fn parakeet_cpp_ipc_refuses_unsupported_platforms_without_socket_io() {
        use std::time::Duration;

        let temporary = tempfile::tempdir().unwrap();
        assert_failure_reason(
            super::connect_ipc(temporary.path()).unwrap_err(),
            "unsupported_platform",
        );
        let mut slot = None;
        let samples = [0.0_f32; 160];
        assert_failure_reason(
            super::transcribe_pcm_transport_with_connection(
                temporary.path(),
                &mut slot,
                &samples,
                Duration::from_secs(1),
            )
            .unwrap_err(),
            "unsupported_platform",
        );
    }

    #[cfg(any(target_os = "linux", windows))]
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
        assert_eq!(ok.spans[0].text, " Hello");
        assert_eq!(ok.spans[0].probability, Some(0.9));
        assert_eq!(ok.spans[1].text, " world");
        assert_eq!(ok.spans[1].probability, None);

        let empty = super::convert_normalized_transcript(NormalizedTranscript {
            text: "   ".to_owned(),
            frame_sec: 0.08,
            duration: 0.0,
            words: Vec::new(),
        })
        .expect("empty transcript");
        assert!(empty.spans.is_empty());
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

    #[cfg(any(target_os = "linux", windows))]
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
