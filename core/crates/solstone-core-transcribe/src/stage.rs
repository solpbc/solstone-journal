// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Terminal stage outcomes. Empty terminals retain the raw input.

use solstone_core_segment::output_attempt::{claim_detail, input_verification_cancelled};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use solstone_core_format::segment::without_segment_prefix;
use solstone_core_journal_config::JournalConfigRead;
use solstone_core_journal_io::LockOptions;
use solstone_core_observe_audio::{AudioError, SAMPLE_RATE, decode_f32_mono};
use solstone_core_processing_record::{read_processing_record_header, record_attempts};
use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
use solstone_core_speaker_id::writer::WriteResponse;
use solstone_core_spp_ratls::AttestationStateStore;

use crate::TranscribeError;
use crate::args::should_skip_process_one_processed;
use crate::audio::{run_vad, tag_audio};
#[cfg(target_os = "macos")]
use crate::backend::parakeet_coreml;
use crate::backend::parakeet_cpp;
use crate::backend::{
    confidential, local_stt_backend, platform_floor_bytes, read_available_bytes,
    resolve_default_backend,
};
use crate::config::{confidential_audio_enabled, min_speech_seconds, parakeet_cpp_device};
use crate::event::{
    Timings, TranscribedEvent, TranscribedOutcome, build_transcribed_event, emit_transcribed_event,
};
use crate::processing::analyzed_record;
use crate::processing::{
    EmptyReason, corrupt_input_record, decode_transient_record, empty_record,
    no_audio_stream_record,
};
use crate::speakers::analyze_speakers;
use crate::terminal::{TerminalWrite, TerminalWriteFailure, write_terminal, write_terminal_with};
use crate::transcript::{
    FullTranscriptWrite, remove_orphan_npz, restore_statement_timestamps, write_full_transcript,
};
use solstone_core_observe_audio::reduce_audio;

pub(crate) const SPEAKER_EVIDENCE_VERSION: &str = "windowed-slots-v1";
pub(crate) const SPEAKER_ANALYSIS_PRODUCER: &str = "solstone-core-speakers-analyze";
pub(crate) const OVERLAP_DETECTOR: &str = "pyannote-segmentation-3.0";

/// Immutable facts captured from the owner-media file before processing starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InputFacts {
    pub(crate) path: PathBuf,
    pub(crate) input_size: u64,
    /// Members every processing record this attempt writes carries (voice-only fields).
    pub(crate) record_extra: Map<String, Value>,
}

/// Capture the input's byte count so the processing record names these bytes.
pub(crate) fn capture_input_facts(path: &Path) -> Result<InputFacts, TranscribeError> {
    let input_size = fs::metadata(path)
        .map_err(|error| TranscribeError::InputMetadata {
            path: path.to_path_buf(),
            detail: error.to_string().into(),
        })?
        .len();
    Ok(InputFacts {
        path: path.to_path_buf(),
        input_size,
        record_extra: Map::new(),
    })
}

/// Terminal result that controls the transcribed event's outcome field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TerminalOutcome {
    /// Terminal proof was written and the raw input was retained.
    Preserved,
    /// Decode failed, terminal failure proof was written, and input was retained.
    Failed,
}

/// A single-file driver disposition; failed output must yield a nonzero CLI status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessOutcome {
    Skipped,
    Transcribed,
    Preserved,
    Failed,
}

pub(crate) fn commit_input<'a>(
    input: &InputObservation,
    claims: &'a OutputClaims,
    raw: &Path,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
) -> Result<solstone_core_segment::output_attempt::SegmentCommit<'a>, TranscribeError> {
    #[cfg(all(test, feature = "full-tests"))]
    BEFORE_PROCESSING_COMMIT.with(|hook| {
        if let Some(hook) = hook.borrow_mut().take() {
            hook();
        }
    });
    let commit = input
        .commit_checked(claims, &|| checkpoint().is_err())
        .map_err(|error| {
            if input_verification_cancelled(&error) {
                TranscribeError::Cancelled
            } else {
                TranscribeError::ProcessingClaim {
                    path: raw.to_path_buf(),
                    detail: claim_detail(&error),
                }
            }
        })?;
    // Segment exclusion can wait after the caller's previous checkpoint.
    // A cancelled hash already returned, so this poll is not spent on that path.
    checkpoint()?;
    Ok(commit)
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static BEFORE_PROCESSING_COMMIT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static PROCESSING_TEST_VAD: std::cell::RefCell<Option<solstone_core_observe_audio::VadResult>> = const { std::cell::RefCell::new(None) };
    static INPUT_CAPTURE_REACHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BEFORE_INPUT_CAPTURE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Take the one-shot full-tests VAD stand-in, leaving the cell empty.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn take_processing_test_vad() -> Option<solstone_core_observe_audio::VadResult> {
    PROCESSING_TEST_VAD.with(|result| result.borrow_mut().take())
}

/// Arm the one-shot hook that runs inside [`commit_input`] before its checkpoint.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn set_before_processing_commit(hook: Option<Box<dyn FnOnce()>>) {
    BEFORE_PROCESSING_COMMIT.with(|cell| *cell.borrow_mut() = hook);
}

/// Clear the witness that input capture was entered after held classification.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn reset_input_capture_reached() {
    INPUT_CAPTURE_REACHED.with(|reached| reached.set(false));
}

/// Whether this attempt entered input capture after held classification.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn input_capture_reached() -> bool {
    INPUT_CAPTURE_REACHED.with(|reached| reached.get())
}

/// Arm a one-shot hook that runs after held classification and before input capture.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn set_before_input_capture(hook: Option<Box<dyn FnOnce()>>) {
    BEFORE_INPUT_CAPTURE.with(|cell| *cell.borrow_mut() = hook);
}

/// Run the currently implemented native transcription path for one segment audio file.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn process_one(
    audio_path: &Path,
    journal_path: &Path,
    redo: bool,
    explicit_backend: Option<&str>,
    config: &JournalConfigRead,
    attestation_state: &AttestationStateStore,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<ProcessOutcome, TranscribeError> {
    process_one_in(
        None,
        audio_path,
        journal_path,
        redo,
        explicit_backend,
        config,
        attestation_state,
        #[cfg(windows)]
        generation,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn process_one_in(
    terminal_locale: Option<&str>,
    audio_path: &Path,
    journal_path: &Path,
    redo: bool,
    explicit_backend: Option<&str>,
    config: &JournalConfigRead,
    attestation_state: &AttestationStateStore,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<ProcessOutcome, TranscribeError> {
    process_one_with_in(
        terminal_locale.unwrap_or(solstone_core_cli_copy::ENGLISH),
        audio_path,
        journal_path,
        redo,
        explicit_backend,
        config,
        attestation_state,
        #[cfg(windows)]
        generation,
        #[cfg(all(feature = "embedded", unix))]
        None,
        None,
    )
}

pub(crate) fn finish_context_output(
    journal_path: &Path,
    output: &Path,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
    audio_path: &Path,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
) -> Result<(), TranscribeError> {
    checkpoint()?;
    if let Some(attempt) = attempt {
        let unit = solstone_core_system::work_retry::raw::unit_for_output(
            journal_path,
            output,
            solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
        )
        .map_err(|detail| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: detail.into(),
        })?;
        solstone_core_system::work_retry::raw::finish_output_checked(
            journal_path,
            &unit,
            attempt,
            &|| checkpoint().map_err(|error| error.to_string()),
        )
        .map_err(|detail| {
            checkpoint()
                .err()
                .unwrap_or_else(|| TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: detail.into(),
                })
        })?;
    }
    Ok(())
}

/// Finish admitted index work after publication. A late cancel does not abort it.
pub(crate) fn finish_context_output_admitted(
    journal_path: &Path,
    output: &Path,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
    audio_path: &Path,
) -> Result<(), TranscribeError> {
    if let Some(attempt) = attempt {
        let unit = solstone_core_system::work_retry::raw::unit_for_output(
            journal_path,
            output,
            solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
        )
        .map_err(|detail| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: detail.into(),
        })?;
        solstone_core_system::work_retry::raw::finish_output_checked(
            journal_path,
            &unit,
            attempt,
            &|| Ok(()),
        )
        .map_err(|detail| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: detail.into(),
        })?;
    }
    Ok(())
}

// Read only while holding this transcript's output claim. Ordinary retries
// have no explicit retry context, but own replacement of their failed output,
// and of a sidecar with no processing record that holds no transcript.
/// Where a transcript that replaced another program's speechless note keeps
/// that note's header, whatever the outcome: it is the only record of where
/// the file came from.
pub(crate) const REPLACED_SIDECAR_KEY: &str = "replaced_sidecar";

/// A kept header is bounded well under the 64 KB a record reader takes in, so
/// keeping it can never make the new record unreadable.
const REPLACED_SIDECAR_LIMIT: usize = 8 * 1024;

/// The header the next write keeps. Replacing another program's note (no
/// record) takes its one row as it is. Rewriting our own record, as on a
/// retry after a failure, carries forward the header that record already
/// kept, so it is kept once, never nested.
fn replaced_sidecar(output: &Path, replaces_note: bool) -> Option<Value> {
    match read_processing_record_header(output) {
        Some(record) => (record["handler"]
            == solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE)
            .then(|| record.get(REPLACED_SIDECAR_KEY).cloned())
            .flatten(),
        None if replaces_note => {
            let bytes = fs::read(output).ok()?;
            if bytes.len() > REPLACED_SIDECAR_LIMIT {
                return None;
            }
            serde_json::from_slice::<Value>(&bytes)
                .ok()
                .filter(Value::is_object)
        }
        None => None,
    }
}

fn keep_replaced_sidecar(facts: &mut InputFacts, output: &Path, replaces_note: bool) {
    if let Some(header) = replaced_sidecar(output, replaces_note) {
        facts
            .record_extra
            .insert(REPLACED_SIDECAR_KEY.to_owned(), header);
    }
}

fn automatic_retry_replaces_output(output: &Path) -> bool {
    use solstone_core_processing_record::{should_reenter_analysis_output, vocab};
    match read_processing_record_header(output) {
        Some(record) => {
            record["schema"] == vocab::SCHEMA
                && record["handler"] == vocab::HANDLER_TRANSCRIBE
                && should_reenter_analysis_output(Some(&record), output, vocab::HANDLER_TRANSCRIBE)
        }
        None => {
            output.is_file()
                && should_reenter_analysis_output(None, output, vocab::HANDLER_TRANSCRIBE)
        }
    }
}

/// True when this context is already the held attempt for the output.
///
/// Consumption happens once. An interrupted publication keeps the attempt so
/// the same input can finish without asking for a new permission.
fn resume_held_attempt(
    journal_path: &Path,
    output: &Path,
    context: &solstone_core_system::work_retry::RetryContext,
) -> Result<bool, String> {
    let unit = solstone_core_system::work_retry::raw::unit_for_output(
        journal_path,
        output,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    )?;
    if unit.id()? != context.unit_id {
        return Ok(false);
    }
    let Some(record) = solstone_core_system::work_retry::read(journal_path, &context.unit_id)?
    else {
        return Ok(false);
    };
    Ok(record.held && record.attempt.as_ref() == Some(&context.attempt))
}

fn sha256_hex(digest: [u8; 32]) -> String {
    let mut encoded = String::with_capacity(digest.len() * 2);
    for byte in digest {
        encoded.push(char::from(b"0123456789abcdef"[usize::from(byte >> 4)]));
        encoded.push(char::from(b"0123456789abcdef"[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn same_held_attempt(
    journal_path: &Path,
    audio_path: &Path,
    retry: Option<&solstone_core_system::work_retry::RetryContext>,
) -> Result<bool, TranscribeError> {
    let Some(context) = retry else {
        return Ok(false);
    };
    resume_held_attempt(journal_path, &audio_path.with_extension("jsonl"), context).map_err(
        |detail| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: detail.into(),
        },
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(any(all(feature = "embedded", unix), all(test, feature = "full-tests")))]
pub(crate) fn process_one_with(
    audio_path: &Path,
    journal_path: &Path,
    redo: bool,
    explicit_backend: Option<&str>,
    config: &JournalConfigRead,
    attestation_state: &AttestationStateStore,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
    retry: Option<&solstone_core_system::work_retry::RetryContext>,
) -> Result<ProcessOutcome, TranscribeError> {
    process_one_with_in(
        solstone_core_cli_copy::ENGLISH,
        audio_path,
        journal_path,
        redo,
        explicit_backend,
        config,
        attestation_state,
        #[cfg(windows)]
        generation,
        #[cfg(all(feature = "embedded", unix))]
        embedded,
        retry,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn process_one_with_in(
    locale: &str,
    audio_path: &Path,
    journal_path: &Path,
    redo: bool,
    explicit_backend: Option<&str>,
    config: &JournalConfigRead,
    attestation_state: &AttestationStateStore,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
    retry: Option<&solstone_core_system::work_retry::RetryContext>,
) -> Result<ProcessOutcome, TranscribeError> {
    let checkpoint = || {
        #[cfg(all(feature = "embedded", unix))]
        if let Some(runtime) = embedded {
            runtime.checkpoint()?;
        }
        Ok(())
    };

    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        runtime.checkpoint()?;
    }
    // An exhausted failure is otherwise skipped once its permission is consumed.
    // The same held attempt is still the in-flight publication, so it continues.
    if !redo
        && !same_held_attempt(journal_path, audio_path, retry)?
        && should_skip_process_one_processed(audio_path, redo, Some(journal_path), retry)
    {
        return Ok(ProcessOutcome::Skipped);
    }
    // Live and catch-up dispatchers have separate queues. The output owner must
    // serialize the entire attempt, including the completed-output check, so a
    // duplicate cannot run inference before losing an exclusive publication race.
    // This kernel lock is released on process death; the sidecar is never removed.
    // Allow an ordinary Sense transcription's 45-minute execution budget to finish.
    let output = audio_path.with_extension("jsonl");
    let claim = OutputClaims::acquire(
        [output.clone()],
        LockOptions {
            timeout: {
                #[cfg(all(feature = "embedded", unix))]
                if embedded.is_some() {
                    Duration::ZERO
                } else {
                    Duration::from_secs(45 * 60)
                }
                #[cfg(not(all(feature = "embedded", unix)))]
                {
                    Duration::from_secs(45 * 60)
                }
            },
            ..LockOptions::default()
        },
    )
    .map_err(|error| TranscribeError::ProcessingClaim {
        path: audio_path.to_path_buf(),
        detail: claim_detail(&error),
    })?;
    if !redo
        && !same_held_attempt(journal_path, audio_path, retry)?
        && should_skip_process_one_processed(audio_path, redo, Some(journal_path), retry)
    {
        return Ok(ProcessOutcome::Skipped);
    }
    // The held attempt is adjudicated again under the claim, before observation.
    // An already accepted receipt is finished without another inference pass.
    let mut resumed_attempt = None;
    if !redo && let Some(context) = retry {
        let claim_error = |detail: String| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: detail.into(),
        };
        match solstone_core_system::work_retry::raw::classify_held_attempt_checked(
            journal_path,
            &output,
            audio_path,
            solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
            context,
            &|| checkpoint().map_err(|error: TranscribeError| error.to_string()),
        )
        .map_err(|detail| checkpoint().err().unwrap_or_else(|| claim_error(detail)))?
        {
            solstone_core_system::work_retry::raw::HeldAttempt::Accepted => {
                let unit = solstone_core_system::work_retry::raw::unit_for_output(
                    journal_path,
                    &output,
                    solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
                )
                .map_err(&claim_error)?;
                solstone_core_system::work_retry::raw::finish_output_checked(
                    journal_path,
                    &unit,
                    &context.attempt,
                    &|| Ok(()),
                )
                .map_err(&claim_error)?;
                return Ok(ProcessOutcome::Skipped);
            }
            solstone_core_system::work_retry::raw::HeldAttempt::Continue => {
                resumed_attempt = Some(context.attempt.clone());
            }
            solstone_core_system::work_retry::raw::HeldAttempt::Decline => {}
        }
    }
    // Voice-only eligibility is decided here, under the output claim and before any retry
    // permission is consumed, from the output and the setting as they are on disk now.
    let owner_voice_setting = crate::config::read_transcribe_config(journal_path)
        .map(|config| crate::config::owner_voice_only(&config))
        .map_err(|error| TranscribeError::ProcessingClaim {
            path: audio_path.to_path_buf(),
            detail: error.to_string().into(),
        })?;
    let owner_voice_eligibility =
        crate::owner_voice::eligibility(audio_path, &output, owner_voice_setting);
    if owner_voice_eligibility == crate::owner_voice::Eligibility::Final {
        return Ok(ProcessOutcome::Skipped);
    }
    let owner_voice_print = if owner_voice_eligibility == crate::owner_voice::Eligibility::Filtered
    {
        match solstone_core_speaker_resolve::owner_centroid::owner_voice_print(journal_path) {
            Some(print) => Some(print),
            None => {
                let first_time = !read_processing_record_header(&output)
                    .as_ref()
                    .is_some_and(solstone_core_processing_record::owner_voice_filtered);
                let error = TranscribeError::OwnerVoiceUnavailable {
                    detail: if first_time {
                        crate::TranscribeDetail::message(
                            "journal.cli.transcribe.stage.owner.save.or.disable",
                            [],
                        )
                    } else {
                        crate::TranscribeDetail::message(
                            "journal.cli.transcribe.stage.owner.save.to.finish",
                            [],
                        )
                    },
                };
                emit_event(
                    audio_path,
                    journal_path,
                    TranscribedOutcome::Deferred,
                    Some("owner_voice_unavailable"),
                    Some("OwnerVoiceUnavailable"),
                    Some(&error),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    &Timings::default(),
                    None,
                );
                return Err(error);
            }
        }
    } else {
        None
    };
    let automatic_retry = automatic_retry_replaces_output(&output);
    #[cfg(all(test, feature = "full-tests"))]
    {
        INPUT_CAPTURE_REACHED.with(|reached| reached.set(true));
        BEFORE_INPUT_CAPTURE.with(|hook| {
            if let Some(hook) = hook.borrow_mut().take() {
                hook();
            }
        });
    }
    let observation =
        InputObservation::capture_checked(&claim, audio_path, &|| checkpoint().is_err()).map_err(
            |error| {
                if input_verification_cancelled(&error) {
                    TranscribeError::Cancelled
                } else {
                    TranscribeError::ProcessingClaim {
                        path: audio_path.to_path_buf(),
                        detail: claim_detail(&error),
                    }
                }
            },
        )?;
    let started = Instant::now();
    let (admitted_retry, context_attempt) = if !redo {
        if let Some(context) = retry {
            // A stop after the attempt was consumed leaves that same attempt
            // held. Continuing it is not a second permission. A stale input or
            // a changed reason falls through and the retry owner refuses it.
            if let Some(attempt) = resumed_attempt.as_ref() {
                // Classification hashed the input before this admission. The
                // admitted digest must still be that attempt, or the resume stops.
                if sha256_hex(observation.input_sha256()) != attempt.input {
                    return Err(TranscribeError::ProcessingClaim {
                        path: audio_path.to_path_buf(),
                        detail: crate::TranscribeDetail::message(
                            "journal.cli.think.retry.permission.changed",
                            [],
                        ),
                    });
                }
                (true, resumed_attempt.clone())
            } else {
                let attempt = solstone_core_system::work_retry::raw::consume_context_checked(
                    journal_path,
                    &output,
                    solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
                    context,
                    &|| checkpoint().map_err(|error: TranscribeError| error.to_string()),
                )
                .map_err(|detail| TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: detail.into(),
                })?;
                (attempt.is_some(), attempt)
            }
        } else {
            let admitted = solstone_core_system::work_retry::raw::consume_from_environment(
                journal_path,
                &audio_path.with_extension("jsonl"),
                solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
            )
            .map_err(|detail| TranscribeError::ProcessingClaim {
                path: audio_path.to_path_buf(),
                detail: detail.into(),
            })?;
            (admitted, None)
        }
    } else {
        (false, None)
    };
    // Keep both ordinary and explicitly admitted retry authority through
    // successful, empty and failed publication under this output claim.
    let redo = redo || admitted_retry || automatic_retry;
    let mut facts = InputFacts {
        path: audio_path.to_path_buf(),
        input_size: observation.input_size(),
        record_extra: Map::new(),
    };
    if owner_voice_print.is_some() {
        facts.record_extra = crate::owner_voice::flag_extra();
    }
    keep_replaced_sidecar(&mut facts, &output, automatic_retry);
    let mut timings = Timings::default();
    if let Some(queue_wait_ms) = queue_wait_ms() {
        timings.add_ms("queue_wait", queue_wait_ms);
    }
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        let resolve_backend = || {
            resolve_default_backend(
                explicit_backend,
                local_stt_backend(),
                read_available_bytes(),
                platform_floor_bytes(),
                confidential::confidential_channel_plausible(config),
                confidential_audio_enabled(config),
            )
            .map(|resolution| resolution.backend)
        };
        let backend = crate::embedded::select_backend(
            resolve_backend(),
            Some(runtime),
            explicit_backend,
            config,
        );
        let backend = backend.inspect_err(|error| {
            emit_backend_error(
                BackendErrorContext {
                    audio_path,
                    journal_path,
                    audio_seconds: 0.0,
                    reduced_seconds: None,
                    timings: &timings,
                    vad: &crate::embedded_units::empty_vad(),
                },
                error,
                None,
            );
        })?;
        return crate::embedded_units::process_embedded_units(crate::embedded_units::EmbeddedJob {
            audio_path,
            journal_path,
            redo,
            backend,
            config,
            attestation_state,
            embedded: runtime,
            context_attempt,
            observation,
            claim,
            facts,
            timings,
            started,
            owner_voice_print,
            sound_tags: crate::embedded_units::SoundTagRun::new(),
        });
    }
    let decoded_at = Instant::now();
    let decoded = decode_f32_mono(audio_path);
    let full_audio = match decoded {
        Ok(audio) => audio,
        Err(error) => {
            timings.add_ms("decode", elapsed_ms(decoded_at));
            let write_at = Instant::now();
            #[cfg(all(feature = "embedded", unix))]
            if let Some(runtime) = embedded {
                runtime.checkpoint()?;
            }
            let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
            let terminal = decode_failure(&facts, redo, &error, context_attempt.as_ref())?;
            if terminal == TerminalOutcome::Preserved {
                drop(observation);
                finish_voice_only_deletion(
                    locale,
                    journal_path,
                    &facts,
                    &claim,
                    &commit,
                    #[cfg(all(feature = "embedded", unix))]
                    embedded,
                );
            }
            drop(commit);
            finish_context_output(
                journal_path,
                &facts.path.with_extension("jsonl"),
                context_attempt.as_ref(),
                audio_path,
                &checkpoint,
            )?;
            timings.add_ms("write", elapsed_ms(write_at));
            return match terminal {
                TerminalOutcome::Preserved => {
                    emit_event(
                        audio_path,
                        journal_path,
                        TranscribedOutcome::Preserved,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        &timings,
                        None,
                    );
                    Ok(ProcessOutcome::Preserved)
                }
                TerminalOutcome::Failed => {
                    let decode_error = TranscribeError::Decode {
                        detail: (&error).into(),
                    };
                    emit_event(
                        audio_path,
                        journal_path,
                        TranscribedOutcome::Failed,
                        None,
                        Some("AudioError"),
                        Some(&decode_error),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        &timings,
                        None,
                    );
                    Ok(ProcessOutcome::Failed)
                }
            };
        }
    };
    timings.add_ms("decode", elapsed_ms(decoded_at));
    let audio_seconds = full_audio.len() as f64 / f64::from(SAMPLE_RATE);
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        runtime.checkpoint()?;
    }
    let vad_at = Instant::now();
    let compute_vad = || {
        #[cfg(all(feature = "embedded", unix))]
        if let Some(runtime) = embedded {
            return crate::audio::run_vad_embedded(
                &full_audio,
                min_speech_seconds(config),
                runtime.models,
                runtime.scratch,
            );
        }
        run_vad(
            &full_audio,
            min_speech_seconds(config),
            #[cfg(windows)]
            generation,
        )
    };
    #[cfg(all(test, feature = "full-tests"))]
    let vad = PROCESSING_TEST_VAD
        .with(|result| result.borrow_mut().take())
        .map_or_else(compute_vad, Ok)?;
    #[cfg(not(all(test, feature = "full-tests")))]
    let vad = compute_vad()?;
    timings.add_ms("vad", elapsed_ms(vad_at));
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        runtime.checkpoint()?;
    }
    // Voice-only: zero what is left out before anything below sees the audio.
    let (full_audio, vad) = match owner_voice_print.as_ref() {
        None => (full_audio, vad),
        Some(print) => {
            let filter_at = Instant::now();
            let step = crate::owner_voice::filter_audio(
                audio_path,
                full_audio,
                &vad,
                &print.values,
                |audio, statements| {
                    first_pass_analysis(
                        audio_path,
                        audio,
                        statements,
                        #[cfg(all(feature = "embedded", unix))]
                        embedded,
                        #[cfg(windows)]
                        generation,
                    )
                },
            );
            timings.add_ms("owner_voice_filter", elapsed_ms(filter_at));
            #[cfg(all(feature = "embedded", unix))]
            if let Some(runtime) = embedded {
                runtime.checkpoint()?;
            }
            let step = match step {
                Ok(step) => step,
                Err(crate::owner_voice::FirstPassProblem::HelperOutdated) => {
                    let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
                    let processing = crate::processing::outdated_helper_record(facts.input_size);
                    write_failed_record(&facts, redo, processing, context_attempt.as_ref())?;
                    drop(commit);
                    finish_context_output(
                        journal_path,
                        &facts.path.with_extension("jsonl"),
                        context_attempt.as_ref(),
                        audio_path,
                        &checkpoint,
                    )?;
                    emit_event(
                        audio_path,
                        journal_path,
                        TranscribedOutcome::Failed,
                        Some("owner_voice_helper_outdated"),
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(audio_seconds),
                        None,
                        None,
                        &timings,
                        Some(&vad),
                    );
                    return Ok(ProcessOutcome::Failed);
                }
                Err(crate::owner_voice::FirstPassProblem::Unusable(error)) => {
                    let error = TranscribeError::SpeakerAnalysis(error);
                    emit_event(
                        audio_path,
                        journal_path,
                        TranscribedOutcome::Failed,
                        Some("owner-voice-first-pass-failure"),
                        Some("SpeakerAnalyzeError"),
                        Some(&error),
                        None,
                        None,
                        None,
                        Some(audio_seconds),
                        None,
                        None,
                        &timings,
                        Some(&vad),
                    );
                    return Err(error);
                }
            };
            let raw_name = audio_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let filter = crate::owner_voice::filter_record(
                &step.speech,
                &step.decision,
                raw_name,
                facts.input_size,
                &observation.input_sha256(),
                &print.values,
            );
            facts
                .record_extra
                .extend(crate::owner_voice::success_extra(&filter));
            let masked_vad = masked_audio_vad(
                &step.audio,
                config,
                #[cfg(all(feature = "embedded", unix))]
                embedded,
                #[cfg(windows)]
                generation,
            )?;
            (step.audio, masked_vad)
        }
    };
    let (sound_tags, sound_tag_status) = tag_audio(&full_audio, journal_path, locale);

    if !vad.has_speech {
        let write_at = Instant::now();
        #[cfg(all(feature = "embedded", unix))]
        if let Some(runtime) = embedded {
            runtime.checkpoint()?;
        }
        let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
        let terminal = vad_no_speech(
            &facts,
            redo,
            sound_tags.as_ref(),
            sound_tag_status.as_ref(),
            context_attempt.as_ref(),
        )?;
        drop(observation);
        finish_voice_only_deletion(
            locale,
            journal_path,
            &facts,
            &claim,
            &commit,
            #[cfg(all(feature = "embedded", unix))]
            embedded,
        );
        drop(commit);
        finish_context_output(
            journal_path,
            &facts.path.with_extension("jsonl"),
            context_attempt.as_ref(),
            audio_path,
            &checkpoint,
        )?;
        timings.add_ms("write", elapsed_ms(write_at));
        let outcome = match terminal {
            TerminalOutcome::Preserved => {
                (ProcessOutcome::Preserved, TranscribedOutcome::Preserved)
            }
            TerminalOutcome::Failed => (ProcessOutcome::Failed, TranscribedOutcome::Failed),
        };
        emit_event(
            audio_path,
            journal_path,
            outcome.1,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(audio_seconds),
            None,
            None,
            &timings,
            Some(&vad),
        );
        return Ok(outcome.0);
    }

    let resolve_backend = || {
        resolve_default_backend(
            explicit_backend,
            local_stt_backend(),
            read_available_bytes(),
            platform_floor_bytes(),
            confidential::confidential_channel_plausible(config),
            confidential_audio_enabled(config),
        )
        .map(|resolution| resolution.backend)
    };
    #[cfg(all(feature = "embedded", unix))]
    let backend =
        crate::embedded::select_backend(resolve_backend(), embedded, explicit_backend, config);
    #[cfg(not(all(feature = "embedded", unix)))]
    let backend = resolve_backend();
    let backend = backend.inspect_err(|error| {
        emit_backend_error(
            BackendErrorContext {
                audio_path,
                journal_path,
                audio_seconds,
                reduced_seconds: None,
                timings: &timings,
                vad: &vad,
            },
            error,
            None,
        );
    })?;
    // Trim long non-speech gaps after owner masking, preserving boundary context.
    // Keep the original masked timeline for diarization and transcript publication.
    let reduce_at = Instant::now();
    let reduction = reduce_audio(&full_audio, &vad);
    let (reduced_audio, reduction) = reduction
        .map(|(audio, mapping)| (Some(audio), Some(mapping)))
        .unwrap_or((None, None));
    if reduction.is_some() {
        timings.add_ms("reduce", elapsed_ms(reduce_at));
    }
    let statement_audio = reduced_audio.as_deref().unwrap_or(&full_audio);
    let reduced_seconds = reduction.as_ref().map(|mapping| mapping.reduced_duration_s);

    let mut asr_at = None;
    let mut parakeet_connection: Option<parakeet_cpp::ParakeetConnection> = None;
    let dispatch = |samples: &[f32]| {
        asr_at.get_or_insert_with(Instant::now);
        #[cfg(all(feature = "embedded", unix))]
        if let Some(runtime) = embedded.filter(|_| backend != "confidential") {
            return runtime.transcribe(samples);
        }
        if uses_parakeet_cpp(&backend) {
            return dispatch_parakeet_cpp_with_connection(
                config,
                journal_path,
                &backend,
                samples,
                &mut parakeet_connection,
            );
        }
        dispatch_backend(
            locale,
            config,
            journal_path,
            &backend,
            samples,
            attestation_state,
            #[cfg(all(feature = "embedded", unix))]
            embedded,
        )
    };
    let dispatch = || {
        if backend == "confidential" {
            // Keep the combined byte admission before any request. Splitting retained
            // spans must not bypass the existing over-budget retained-raw deferral.
            dispatch_confidential_with_cap(
                statement_audio.len(),
                reduced_seconds.unwrap_or(audio_seconds),
                || {
                    transcribe_retained_intervals(
                        statement_audio,
                        reduction.as_ref(),
                        &vad,
                        dispatch,
                    )
                },
            )
        } else {
            transcribe_retained_intervals(statement_audio, reduction.as_ref(), &vad, dispatch)
        }
    };
    let dispatched = dispatch();
    if let Some(asr_at) = asr_at {
        timings.add_ms("asr", elapsed_ms(asr_at));
    }
    let (transcription, model_info) = match dispatched {
        Ok(result) => result,
        Err(error) => {
            #[cfg(all(feature = "embedded", unix))]
            if let Some(runtime) = embedded {
                runtime.checkpoint()?;
            }
            if matches!(error, TranscribeError::Cancelled) {
                return Err(error);
            }
            let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
            backend_failure(&facts, redo, &error, context_attempt.as_ref())?;
            drop(commit);
            finish_context_output(
                journal_path,
                &facts.path.with_extension("jsonl"),
                context_attempt.as_ref(),
                audio_path,
                &checkpoint,
            )?;
            emit_backend_error(
                BackendErrorContext {
                    audio_path,
                    journal_path,
                    audio_seconds,
                    reduced_seconds,
                    timings: &timings,
                    vad: &vad,
                },
                &error,
                Some(&backend),
            );
            return Err(error);
        }
    };

    if transcription.spans.is_empty() {
        let write_at = Instant::now();
        #[cfg(all(feature = "embedded", unix))]
        if let Some(runtime) = embedded {
            runtime.checkpoint()?;
        }
        let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
        let terminal = stt_zero_statements(
            &facts,
            redo,
            sound_tags.as_ref(),
            sound_tag_status.as_ref(),
            context_attempt.as_ref(),
        )?;
        drop(observation);
        finish_voice_only_deletion(
            locale,
            journal_path,
            &facts,
            &claim,
            &commit,
            #[cfg(all(feature = "embedded", unix))]
            embedded,
        );
        drop(commit);
        finish_context_output(
            journal_path,
            &facts.path.with_extension("jsonl"),
            context_attempt.as_ref(),
            audio_path,
            &checkpoint,
        )?;
        timings.add_ms("write", elapsed_ms(write_at));
        let outcome = match terminal {
            TerminalOutcome::Preserved => {
                (ProcessOutcome::Preserved, TranscribedOutcome::Preserved)
            }
            TerminalOutcome::Failed => (ProcessOutcome::Failed, TranscribedOutcome::Failed),
        };
        emit_event(
            audio_path,
            journal_path,
            outcome.1,
            None,
            None,
            None,
            Some(&backend),
            Some(&model_info.device),
            Some(&model_info.model),
            Some(audio_seconds),
            reduced_seconds,
            None,
            &timings,
            Some(&vad),
        );
        return Ok(outcome.0);
    }

    let statements = statements_from_spans(&transcription.spans, reduction.as_ref());
    let restored = reduction.as_ref().map_or_else(
        || statements.clone(),
        |mapping| restore_statement_timestamps(&statements, mapping),
    );
    let speakers_at = Instant::now();
    #[cfg(all(feature = "embedded", unix))]
    let speaker_analysis = if let Some(runtime) = embedded {
        runtime.checkpoint()?;
        crate::speakers::analyze_speakers_embedded(
            audio_path,
            &full_audio,
            statement_audio,
            reduced_audio.as_deref(),
            &statements,
            &restored,
            runtime.models,
            runtime.scratch,
        )
    } else {
        analyze_speakers(
            audio_path,
            &full_audio,
            statement_audio,
            reduced_audio.as_deref(),
            &statements,
            &restored,
            SAMPLE_RATE,
            crate::speakers::MIN_STATEMENT_DURATION_S,
        )
    };
    #[cfg(not(all(feature = "embedded", unix)))]
    let speaker_analysis = analyze_speakers(
        audio_path,
        &full_audio,
        statement_audio,
        reduced_audio.as_deref(),
        &statements,
        &restored,
        SAMPLE_RATE,
        crate::speakers::MIN_STATEMENT_DURATION_S,
        #[cfg(windows)]
        generation,
    );
    let speaker_result = match speaker_analysis {
        Ok(result) => result,
        Err(error) => {
            timings.add_ms("speakers_analyze", elapsed_ms(speakers_at));
            let error = TranscribeError::SpeakerAnalysis(error);
            emit_event(
                audio_path,
                journal_path,
                TranscribedOutcome::Failed,
                Some("speaker-analysis-native-failure"),
                Some("SpeakerAnalyzeError"),
                Some(&error),
                Some(&backend),
                Some(&model_info.device),
                Some(&model_info.model),
                Some(audio_seconds),
                reduced_seconds,
                None,
                &timings,
                Some(&vad),
            );
            return Err(error);
        }
    };
    timings.add_ms("speakers_analyze", elapsed_ms(speakers_at));
    let (jsonl_path, npz_path) = transcript_paths(audio_path);
    let mut processing = analyzed_record(facts.input_size);
    merge_record_extra(&mut processing, &facts.record_extra);
    if let Some(attempt) = context_attempt.as_ref() {
        solstone_core_system::work_retry::raw::stamp_attempt_from(&mut processing, attempt)
            .map_err(|detail| TranscribeError::ProcessingClaim {
                path: audio_path.to_path_buf(),
                detail: detail.into(),
            })?;
    } else {
        solstone_core_system::work_retry::raw::stamp_attempt(&mut processing).map_err(
            |detail| TranscribeError::ProcessingClaim {
                path: audio_path.to_path_buf(),
                detail: detail.into(),
            },
        )?;
    }
    let write_at = Instant::now();
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        runtime.checkpoint()?;
    }
    let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
    write_full_transcript(FullTranscriptWrite {
        raw_path: audio_path,
        jsonl_path: &jsonl_path,
        npz_path: &npz_path,
        base_time_us_of_day: base_time_us_of_day(audio_path),
        source: source_from_path(audio_path).as_deref(),
        speaker_result: &speaker_result,
        backend: Some(&backend),
        model: Some(&model_info.model),
        device: Some(&model_info.device),
        compute_type: (!model_info.compute_type.is_empty())
            .then_some(model_info.compute_type.as_str()),
        observer: std::env::var("OBSERVER_NAME").ok().as_deref(),
        vad_result: Some(&vad),
        segment_meta: segment_meta().as_ref(),
        overlap_detector: Some(OVERLAP_DETECTOR),
        speaker_evidence_version: SPEAKER_EVIDENCE_VERSION,
        processing: &processing,
        sound_tags: sound_tags.as_ref(),
        sound_tag_status: sound_tag_status.as_ref(),
        speaker_analysis_producer: Some(SPEAKER_ANALYSIS_PRODUCER),
        redo,
    })?;
    drop(observation);
    if let Err(error) = solstone_core_indexer_todo::enqueue_path(journal_path, &jsonl_path) {
        log::warn!(
            target: "solstone::transcribe",
            "search index update not queued for {}: {error}",
            jsonl_path.display()
        );
    }
    finish_voice_only_deletion(
        locale,
        journal_path,
        &facts,
        &claim,
        &commit,
        #[cfg(all(feature = "embedded", unix))]
        embedded,
    );
    drop(commit);
    finish_context_output(
        journal_path,
        &jsonl_path,
        context_attempt.as_ref(),
        audio_path,
        &checkpoint,
    )?;
    timings.add_ms("write", elapsed_ms(write_at));
    emit_event(
        audio_path,
        journal_path,
        TranscribedOutcome::Transcribed,
        None,
        None,
        None,
        Some(&backend),
        Some(&model_info.device),
        Some(&model_info.model),
        Some(audio_seconds),
        reduced_seconds,
        Some(elapsed_ms(started)),
        &timings,
        Some(&vad),
    );
    Ok(ProcessOutcome::Transcribed)
}

/// The voice-only first pass: the ordinary speaker analysis over the unmasked audio, with
/// one synthetic statement per scored window, through the same transport as today.
pub(crate) fn first_pass_analysis(
    audio_path: &Path,
    audio: &[f32],
    statements: &[Map<String, Value>],
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<crate::speakers::SpeakerAnalyzeResult, crate::speakers::SpeakerAnalyzeError> {
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        return crate::speakers::analyze_speakers_embedded(
            audio_path,
            audio,
            audio,
            None,
            statements,
            statements,
            runtime.models,
            runtime.scratch,
        );
    }
    analyze_speakers(
        audio_path,
        audio,
        audio,
        None,
        statements,
        statements,
        SAMPLE_RATE,
        crate::speakers::MIN_STATEMENT_DURATION_S,
        #[cfg(windows)]
        generation,
    )
}

/// VAD over the voice-only masked audio, through the same transport as the first VAD.
pub(crate) fn masked_audio_vad(
    audio: &[f32],
    config: &JournalConfigRead,
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<solstone_core_observe_audio::VadResult, TranscribeError> {
    #[cfg(all(feature = "embedded", unix))]
    if let Some(runtime) = embedded {
        return crate::audio::run_vad_embedded(
            audio,
            min_speech_seconds(config),
            runtime.models,
            runtime.scratch,
        );
    }
    run_vad(
        audio,
        min_speech_seconds(config),
        #[cfg(windows)]
        generation,
    )
}

fn dispatch_after_egress_gate<T, F>(
    config: &JournalConfigRead,
    backend: &str,
    dispatch: F,
) -> Result<T, TranscribeError>
where
    F: FnOnce() -> Result<T, TranscribeError>,
{
    confidential::refuse_confidential_egress(config, backend, confidential_audio_enabled(config))?;
    dispatch()
}

pub(crate) fn dispatch_confidential_with_cap<T, F>(
    samples: usize,
    audio_seconds: f64,
    dispatch: F,
) -> Result<T, TranscribeError>
where
    F: FnOnce() -> Result<T, TranscribeError>,
{
    if !confidential::confidential_request_fits(samples) {
        return Err(TranscribeError::ConfidentialDeferred {
            reason: "confidential_audio_too_long".to_owned(),
            detail: crate::TranscribeDetail::message(
                "journal.cli.transcribe.stage.confidential.cap",
                [
                    ("seconds", &(format!("{audio_seconds:.1}"))),
                    (
                        "bytes",
                        &(confidential::confidential_request_bytes(samples)),
                    ),
                    ("limit", &(confidential::CONFIDENTIAL_STT_MAX_REQUEST_BYTES)),
                ],
            ),
        });
    }
    dispatch()
}

/// Partition retained PCM at the midpoint of each detected pause. Silence
/// reduction is an independent optimization: even an unreduced recording can
/// contain distinct utterances whose combined context suppresses later speech.
fn recognition_intervals(
    samples: usize,
    reduction: Option<&solstone_core_observe_audio::AudioReduction>,
    vad: &solstone_core_observe_audio::VadResult,
) -> Vec<std::ops::Range<usize>> {
    let rate = f64::from(SAMPLE_RATE);
    let pauses = vad
        .speech_segments
        .windows(2)
        .filter(|pair| pair[0].1 < pair[1].0)
        .map(|pair| (((pair[0].1 + pair[1].0) / 2.0) * rate).round() as usize)
        .collect::<Vec<_>>();
    let retained = reduction.map_or_else(
        || vec![(0, samples, 0)],
        |mapping| {
            mapping
                .segments
                .iter()
                .map(|segment| {
                    (
                        (segment.reduced_start_s * rate).round() as usize,
                        (segment.reduced_end_s * rate).round() as usize,
                        (segment.original_start_s * rate).round() as usize,
                    )
                })
                .collect()
        },
    );
    let mut intervals = Vec::new();
    for (start, end, original_start) in retained {
        let mut cursor = start;
        for &pause in &pauses {
            if pause > original_start && pause - original_start < end - start {
                let cut = start + pause - original_start;
                if cut > cursor {
                    intervals.push(cursor..cut);
                    cursor = cut;
                }
            }
        }
        if cursor < end {
            intervals.push(cursor..end);
        }
    }
    intervals
}

pub(crate) fn transcribe_retained_intervals<F>(
    audio: &[f32],
    reduction: Option<&solstone_core_observe_audio::AudioReduction>,
    vad: &solstone_core_observe_audio::VadResult,
    mut dispatch: F,
) -> Result<(crate::speech::Recognition, crate::speech::ModelInfo), TranscribeError>
where
    F: FnMut(
        &[f32],
    )
        -> Result<(crate::speech::Recognition, crate::speech::ModelInfo), TranscribeError>,
{
    let intervals = recognition_intervals(audio.len(), reduction, vad);
    if reduction.is_none() && intervals.len() == 1 {
        let (transcript, info) = dispatch(audio)?;
        return Ok((crate::speech::normalize_recognition_nfc(transcript), info));
    }
    let mut combined = crate::speech::Recognition {
        spans: Vec::new(),
        text: String::new(),
    };
    let mut model_info = None;
    // Every retained sample belongs to exactly one call, including the silence
    // surrounding each pause. No speech-span crop, overlap or speculative retry.
    for interval in intervals {
        let start_s = interval.start as f64 / f64::from(SAMPLE_RATE);
        let end_s = interval.end as f64 / f64::from(SAMPLE_RATE);
        let (mut transcript, info) = dispatch(&audio[interval])?;
        for word in &mut transcript.spans {
            // Bound each local result to its own interval. Offset addition can round
            // an exclusive end past a cut into the next original interval.
            word.start = (word.start + start_s).clamp(start_s, end_s);
            word.end = (word.end + start_s).clamp(start_s, end_s);
        }
        if transcript
            .spans
            .first()
            .is_none_or(|span| span.precision == crate::speech::Precision::Word)
            && !combined.text.is_empty()
            && !transcript.text.is_empty()
        {
            combined.text.push(' ');
        }
        combined.text.push_str(&transcript.text);
        combined.spans.extend(transcript.spans);
        model_info = Some(info);
    }
    Ok((
        crate::speech::normalize_recognition_nfc(combined),
        model_info.expect("speech contains retained samples"),
    ))
}

fn dispatch_parakeet_cpp_with_connection(
    config: &JournalConfigRead,
    journal_path: &Path,
    backend: &str,
    statement_audio: &[f32],
    connection: &mut Option<parakeet_cpp::ParakeetConnection>,
) -> Result<(crate::speech::Recognition, crate::speech::ModelInfo), TranscribeError> {
    dispatch_after_egress_gate(config, backend, || {
        let transcription = parakeet_cpp::transcribe_pcm_with_connection(
            journal_path,
            connection,
            statement_audio,
        )?;
        let model_info =
            parakeet_cpp::get_model_info(journal_path, parakeet_cpp_device(config).as_deref())?;
        Ok((transcription, model_info))
    })
}

pub(crate) fn dispatch_backend(
    locale: &str,
    config: &JournalConfigRead,
    journal_path: &Path,
    backend: &str,
    statement_audio: &[f32],
    attestation_state: &AttestationStateStore,
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
) -> Result<(crate::speech::Recognition, crate::speech::ModelInfo), TranscribeError> {
    if uses_parakeet_cpp(backend) {
        let mut connection = None;
        return dispatch_parakeet_cpp_with_connection(
            config,
            journal_path,
            backend,
            statement_audio,
            &mut connection,
        );
    }
    {
        #[cfg(target_os = "macos")]
        if backend == "parakeet" && std::env::consts::ARCH == "aarch64" {
            return dispatch_after_egress_gate(config, backend, || {
                let transcription = parakeet_coreml::transcribe(statement_audio, config)?;
                let model_info = parakeet_coreml::get_model_info(config)?;
                Ok((transcription, model_info))
            });
        }
    }
    if backend == "confidential" {
        return dispatch_after_egress_gate(config, backend, || {
            #[cfg(all(feature = "embedded", unix))]
            if let Some(runtime) = embedded {
                return confidential::transcribe_cancellable(
                    locale,
                    statement_audio,
                    journal_path,
                    config,
                    attestation_state,
                    &|| runtime.checkpoint(),
                    runtime.service_io,
                    runtime.observation,
                );
            }
            confidential::transcribe(
                locale,
                statement_audio,
                journal_path,
                config,
                attestation_state,
            )
        });
    }
    Err(TranscribeError::BackendNotImplemented {
        backend: backend.to_owned(),
    })
}

fn uses_parakeet_cpp(backend: &str) -> bool {
    uses_parakeet_cpp_for(std::env::consts::OS, backend)
}

fn uses_parakeet_cpp_for(os: &str, backend: &str) -> bool {
    backend == "parakeet-cpp" || (backend == "parakeet" && matches!(os, "linux" | "windows"))
}

pub(crate) struct BackendErrorContext<'a> {
    pub(crate) audio_path: &'a Path,
    pub(crate) journal_path: &'a Path,
    pub(crate) audio_seconds: f64,
    pub(crate) reduced_seconds: Option<f64>,
    pub(crate) timings: &'a Timings,
    pub(crate) vad: &'a solstone_core_observe_audio::VadResult,
}

pub(crate) fn record_stt_memory_hold_if_needed(journal_path: &Path, error: &TranscribeError) {
    if let TranscribeError::SttSurface {
        available_bytes: Some(available_bytes),
        floor_bytes: Some(floor_bytes),
    } = error
        && available_bytes < floor_bytes
    {
        write_stt_memory_hold(journal_path, *available_bytes, *floor_bytes);
    }
}

pub(crate) fn emit_backend_error(
    context: BackendErrorContext<'_>,
    error: &TranscribeError,
    backend: Option<&str>,
) {
    record_stt_memory_hold_if_needed(context.journal_path, error);
    let outcome = if error.exit_code() == 69 {
        TranscribedOutcome::Deferred
    } else {
        TranscribedOutcome::Failed
    };
    let reason = backend_error_reason(error);
    emit_event(
        context.audio_path,
        context.journal_path,
        outcome,
        Some(reason),
        None,
        Some(error),
        backend,
        None,
        None,
        Some(context.audio_seconds),
        context.reduced_seconds,
        None,
        context.timings,
        Some(context.vad),
    );
}

fn backend_error_reason(error: &TranscribeError) -> &str {
    match error {
        TranscribeError::ParakeetCppDeferred { reason, .. }
        | TranscribeError::ParakeetCppFailure { reason, .. }
        | TranscribeError::ParakeetCoremlDeferred { reason, .. }
        | TranscribeError::ParakeetCoremlFailure { reason, .. }
        | TranscribeError::ConfidentialDeferred { reason, .. } => reason,
        TranscribeError::SttSurface { .. } => "stt_surface",
        TranscribeError::BackendNotImplemented { .. } => "backend_not_implemented",
        TranscribeError::OwnerVoiceUnavailable { .. } => "owner_voice_unavailable",
        _ => "backend_error",
    }
}

pub(crate) fn statements_from_words(
    words: &[crate::speech::SpeechSpan],
) -> Vec<Map<String, Value>> {
    statements_from_spans(words, None)
}

pub(crate) fn statements_from_spans(
    words: &[crate::speech::SpeechSpan],
    mapping: Option<&solstone_core_observe_audio::AudioReduction>,
) -> Vec<Map<String, Value>> {
    let mut statements = Vec::new();
    let mut current = Vec::new();
    let mut boundary = crate::speech::StatementBoundary::default();
    for word in words {
        if boundary.observe(word, mapping) {
            statements.push(statement_from_words(statements.len() as i64 + 1, &current));
            current.clear();
        }
        current.push(word);
    }
    if !current.is_empty() {
        statements.push(statement_from_words(statements.len() as i64 + 1, &current));
    }
    statements
}

pub(crate) fn statement_from_words(
    id: i64,
    words: &[&crate::speech::SpeechSpan],
) -> Map<String, Value> {
    let first = words.first().expect("statement words are nonempty");
    let last = words.last().expect("statement words are nonempty");
    let mut statement = Map::from_iter([
        ("id".to_owned(), Value::from(id)),
        ("start".to_owned(), Value::from(first.start)),
        ("end".to_owned(), Value::from(last.end)),
        (
            "text".to_owned(),
            Value::String({
                use unicode_normalization::UnicodeNormalization;
                words
                    .iter()
                    .map(|word| word.text.as_str())
                    .collect::<String>()
                    .trim()
                    .nfc()
                    .collect()
            }),
        ),
        ("speaker".to_owned(), Value::Null),
    ]);
    if first.precision != crate::speech::Precision::Word {
        statement.insert(
            "timing_granularity".into(),
            Value::from(first.precision.label()),
        );
    }
    if let Some(key) = first.precision.detail_key() {
        statement.insert(key.into(), Value::Array(words.iter().map(|span| serde_json::json!({
            (span.precision.label()): span.text, "start": span.start, "end": span.end, "probability": span.probability
        })).collect()));
    }
    statement
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_event(
    audio_path: &Path,
    journal_path: &Path,
    outcome: TranscribedOutcome,
    reason: Option<&str>,
    error_label: Option<&str>,
    error: Option<&TranscribeError>,
    backend: Option<&str>,
    device: Option<&str>,
    model: Option<&str>,
    audio_seconds: Option<f64>,
    reduced_seconds: Option<f64>,
    duration_ms: Option<u64>,
    timings: &Timings,
    vad: Option<&solstone_core_observe_audio::VadResult>,
) {
    let observer = std::env::var("OBSERVER_NAME").ok();
    let input = journal_relative(journal_path, audio_path);
    let output = (outcome == TranscribedOutcome::Transcribed)
        .then(|| journal_relative(journal_path, &audio_path.with_extension("jsonl")));
    let event = build_transcribed_event(TranscribedEvent {
        outcome,
        input: &input,
        output: output.as_deref(),
        reason,
        error,
        backend,
        device,
        model,
        audio_seconds,
        reduced_seconds,
        vad_result: vad,
        duration_ms,
        day: day_from_path(audio_path).as_deref(),
        segment: segment_from_path(audio_path).as_deref(),
        observer: observer.as_deref(),
        timings,
        peak_rss_mib: peak_rss_mib(),
    });
    let _ = error_label;
    if outcome == TranscribedOutcome::Transcribed {
        clear_stt_memory_hold(journal_path);
    }
    let _ = emit_transcribed_event(audio_path.parent().unwrap_or(journal_path), event);
}

const STT_MEMORY_HOLD_REL: &str = "health/stt-memory-hold.json";

/// Atomically record an active local speech-to-text free-memory hold so the
/// thinking page can surface it in O(1) without walking `chronicle/`.
fn write_stt_memory_hold(journal_path: &Path, available_bytes: u64, floor_bytes: u64) {
    let path = journal_path.join(STT_MEMORY_HOLD_REL);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = solstone_core_journal_io::write_json(
        &path,
        &serde_json::json!({
            "updated_at": solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
            "available_bytes": available_bytes,
            "floor_bytes": floor_bytes,
        }),
        solstone_core_journal_io::JsonWriteOptions {
            mode: Some(0o600),
            indent: Some(2),
            sort_keys: true,
        },
    );
}

/// Remove any prior speech memory-hold marker once local transcription succeeds.
fn clear_stt_memory_hold(journal_path: &Path) {
    let _ = fs::remove_file(journal_path.join(STT_MEMORY_HOLD_REL));
}

fn elapsed_ms(start: Instant) -> u64 {
    u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX)
}
fn queue_wait_ms() -> Option<u64> {
    std::env::var("SOL_QUEUE_WAIT_MS").ok()?.parse().ok()
}
pub(crate) fn segment_meta() -> Option<Map<String, Value>> {
    std::env::var("SEGMENT_META")
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|value| value.as_object().cloned())
}
fn audio_capture_meta() -> Option<Map<String, Value>> {
    let capture = segment_meta()?.remove("audio_capture")?;
    Some(Map::from_iter([("audio_capture".to_owned(), capture)]))
}
pub(crate) fn source_from_path(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    without_segment_prefix(stem)
        .strip_suffix("_audio")
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
pub(crate) fn base_time_us_of_day(path: &Path) -> u64 {
    let base = segment_from_path(path)
        .and_then(|segment| segment.get(..6).filter(|s| s.is_ascii()).map(str::to_owned))
        .and_then(|time| {
            let h = time[0..2].parse::<u64>().ok()?;
            let m = time[2..4].parse::<u64>().ok()?;
            let s = time[4..6].parse::<u64>().ok()?;
            Some((h * 3600 + m * 60 + s) * 1_000_000)
        })
        .unwrap_or(0);

    let offset_us = (|| -> Option<u64> {
        let parent = path.parent()?;
        let file_name = path.file_name()?.to_str()?;
        let placement_file =
            parent.join(solstone_core_format::audio_archive::AUDIO_ARCHIVE_PLACEMENT_FILENAME);
        let content = std::fs::read_to_string(placement_file).ok()?;
        let placement = serde_json::from_str::<
            solstone_core_format::audio_archive::AudioArchivePlacement,
        >(&content)
        .ok()?;
        let part = placement
            .parts
            .iter()
            .find(|part| part.stored_name == file_name)?;
        (part.offset_ms >= 0).then(|| (part.offset_ms as u64) * 1_000)
    })()
    .unwrap_or(0);

    base + offset_us
}
fn segment_from_path(path: &Path) -> Option<String> {
    path.parent()?
        .file_name()?
        .to_str()
        .filter(|name| is_segment_name(name))
        .map(str::to_owned)
}
fn day_from_path(path: &Path) -> Option<String> {
    path.components()
        .filter_map(|component| component.as_os_str().to_str())
        .find(|part| part.len() == 8 && part.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::to_owned)
}
fn is_segment_name(value: &str) -> bool {
    let Some((time, length)) = value.split_once('_') else {
        return false;
    };
    time.len() == 6
        && !length.is_empty()
        && time.bytes().all(|byte| byte.is_ascii_digit())
        && length.bytes().all(|byte| byte.is_ascii_digit())
}
fn journal_relative(journal: &Path, path: &Path) -> String {
    path.strip_prefix(journal)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
pub(crate) fn peak_rss_mib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("VmHWM:"))
                .and_then(|value| value.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })
        .map(|kib| kib / 1024)
        .unwrap_or(0)
}

/// Handle VAD's no-speech terminal branch.
pub(crate) fn vad_no_speech(
    facts: &InputFacts,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    vad_no_speech_with(
        facts,
        redo,
        sound_tags,
        sound_tag_status,
        attempt,
        |bytes| {
            solstone_core_speaker_id::writer::write_request(bytes)
                .map_err(TerminalWriteFailure::Typed)
        },
        remove_orphan_npz,
    )
}

/// Handle STT's zero-statement terminal branch.
pub(crate) fn stt_zero_statements(
    facts: &InputFacts,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    stt_zero_statements_with(
        facts,
        redo,
        sound_tags,
        sound_tag_status,
        attempt,
        |bytes| {
            solstone_core_speaker_id::writer::write_request(bytes)
                .map_err(TerminalWriteFailure::Typed)
        },
        remove_orphan_npz,
    )
}

/// Audio decode errors that prove the input holds no decodable audio rather
/// than damaged media: a zero-byte file, a header-only container stub, or a
/// valid container whose audio streams decode to zero samples.
pub(crate) fn is_empty_audio_decode_error(error: &AudioError) -> bool {
    matches!(
        error,
        AudioError::EmptyInput { .. } | AudioError::NoDecodedAudio { .. }
    )
}

/// Write decode terminal proof without removing the original input.
///
/// Empty and header-only inputs that hold no decodable audio publish an honest
/// `empty` / `no_decodable_audio` terminal (`TerminalOutcome::Preserved`)
/// rather than a `failed` / `corrupt_input` hold.
pub(crate) fn decode_failure(
    facts: &InputFacts,
    redo: bool,
    error: &AudioError,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    if is_empty_audio_decode_error(error) {
        let (jsonl_path, _) = transcript_paths(&facts.path);
        return terminal_empty(
            facts,
            EmptyReason::NoDecodableAudio,
            redo || jsonl_path.exists(),
            None,
            None,
            attempt,
            |bytes| {
                solstone_core_speaker_id::writer::write_request(bytes)
                    .map_err(TerminalWriteFailure::Typed)
            },
            remove_orphan_npz,
        );
    }
    let mut processing = match error {
        AudioError::NoAudioStream { .. } => no_audio_stream_record(facts.input_size),
        _ if error.is_transient_decode() => decode_transient_record(facts.input_size),
        _ => corrupt_input_record(facts.input_size),
    };
    if let Some(errno) = error.ffmpeg_errno() {
        processing["errno"] = json!(errno);
    }
    write_failed_record(facts, redo, processing, attempt)
}

pub(crate) fn backend_failure(
    facts: &InputFacts,
    redo: bool,
    error: &TranscribeError,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    let mut processing =
        crate::processing::backend_failure_record(facts.input_size, backend_error_reason(error));
    processing["error"] = json!(error.to_string());
    write_failed_record(facts, redo, processing, attempt)
}

pub(crate) fn write_failed_record(
    facts: &InputFacts,
    redo: bool,
    mut processing: Value,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    let (jsonl_path, npz_path) = transcript_paths(&facts.path);
    let prior_header = read_processing_record_header(&jsonl_path);
    let prior_attempts = prior_header.as_ref().map(record_attempts).unwrap_or(0);
    let base = std::cmp::max(0, prior_attempts);
    processing["attempts"] = json!(base + 1);
    merge_record_extra(&mut processing, &facts.record_extra);

    write_terminal(TerminalWrite {
        raw_path: &facts.path,
        jsonl_path: &jsonl_path,
        npz_path: &npz_path,
        processing: &processing,
        sound_tags: None,
        sound_tag_status: None,
        segment_meta: audio_capture_meta().as_ref(),
        redo: redo || jsonl_path.exists(),
        attempt,
    })?;
    Ok(TerminalOutcome::Failed)
}

/// After a voice-only success is published, delete its original through retention while this
/// attempt still holds the transcript's claim and segment commit. Whatever happens, the
/// published words stand; an unfinished deletion stays owed for the daily cleanup.
pub(crate) fn finish_voice_only_deletion(
    locale: &str,
    journal_path: &Path,
    facts: &InputFacts,
    claim: &OutputClaims,
    commit: &solstone_core_segment::output_attempt::SegmentCommit<'_>,
    #[cfg(all(feature = "embedded", unix))] embedded: Option<&crate::embedded::EmbeddedContext<'_>>,
) {
    use solstone_core_retention::owner_voice::{OwnerVoiceDeletion, finish_owner_voice_deletion};
    if !facts
        .record_extra
        .contains_key(solstone_core_processing_record::OWNER_VOICE_KEY)
    {
        return;
    }
    let jsonl = facts.path.with_extension("jsonl");
    match finish_owner_voice_deletion(journal_path, &jsonl, claim, commit, jiff::Timestamp::now()) {
        outcome @ (OwnerVoiceDeletion::Deleted | OwnerVoiceDeletion::DeletedUnrecorded) => {
            if outcome == OwnerVoiceDeletion::DeletedUnrecorded {
                log::warn!(
                    "{}",
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.transcribe.stage.owner.deleted.unrecorded",
                        &[]
                    )
                );
            }
            #[cfg(all(feature = "embedded", unix))]
            if let Some(runtime) = embedded {
                (runtime.owner_original_deleted)();
            }
        }
        OwnerVoiceDeletion::Gone => {}
        outcome => log::warn!(
            "{}",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.stage.owner.not.deleted",
                [("outcome", &(format!("{outcome:?}")))]
            )
        ),
    }
}

pub(crate) fn merge_record_extra(processing: &mut Value, extra: &Map<String, Value>) {
    if let Some(record) = processing.as_object_mut() {
        for (key, value) in extra {
            record.insert(key.clone(), value.clone());
        }
    }
}

pub(crate) fn transcript_paths(audio_path: &Path) -> (PathBuf, PathBuf) {
    (
        audio_path.with_extension("jsonl"),
        audio_path.with_extension("npz"),
    )
}

fn vad_no_speech_with<W, O>(
    facts: &InputFacts,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
    writer: W,
    orphan_remover: O,
) -> Result<TerminalOutcome, TranscribeError>
where
    W: FnOnce(&[u8]) -> Result<WriteResponse, TerminalWriteFailure>,
    O: FnOnce(&Path, &Path) -> Result<(), TranscribeError>,
{
    terminal_empty(
        facts,
        EmptyReason::NoSpeech,
        redo,
        sound_tags,
        sound_tag_status,
        attempt,
        writer,
        orphan_remover,
    )
}

fn stt_zero_statements_with<W, O>(
    facts: &InputFacts,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
    writer: W,
    orphan_remover: O,
) -> Result<TerminalOutcome, TranscribeError>
where
    W: FnOnce(&[u8]) -> Result<WriteResponse, TerminalWriteFailure>,
    O: FnOnce(&Path, &Path) -> Result<(), TranscribeError>,
{
    terminal_empty(
        facts,
        EmptyReason::NoTranscript,
        redo,
        sound_tags,
        sound_tag_status,
        attempt,
        writer,
        orphan_remover,
    )
}

#[allow(clippy::too_many_arguments)]
fn terminal_empty<W, O>(
    facts: &InputFacts,
    reason: EmptyReason,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
    writer: W,
    orphan_remover: O,
) -> Result<TerminalOutcome, TranscribeError>
where
    W: FnOnce(&[u8]) -> Result<WriteResponse, TerminalWriteFailure>,
    O: FnOnce(&Path, &Path) -> Result<(), TranscribeError>,
{
    let (jsonl_path, npz_path) = transcript_paths(&facts.path);
    let mut processing = empty_record(facts.input_size, reason);
    merge_record_extra(&mut processing, &facts.record_extra);
    write_terminal_with(
        TerminalWrite {
            raw_path: &facts.path,
            jsonl_path: &jsonl_path,
            npz_path: &npz_path,
            processing: &processing,
            sound_tags,
            sound_tag_status,
            segment_meta: audio_capture_meta().as_ref(),
            redo,
            attempt,
        },
        writer,
        orphan_remover,
    )?;
    Ok(TerminalOutcome::Preserved)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_segment_key_in_the_file_name_is_not_an_audio_source() {
        for (name, source) in [
            ("audio.m4a", None),
            ("143022_300_audio.m4a", None),
            ("mic_audio.flac", Some("mic")),
            ("143022_300_mic_audio.m4a", Some("mic")),
            ("sys_audio.flac", Some("sys")),
        ] {
            assert_eq!(
                super::source_from_path(Path::new(name)).as_deref(),
                source,
                "{name}"
            );
        }
    }

    #[test]
    fn base_time_us_of_day_reads_placement_offset() {
        let temp = tempfile::tempdir().unwrap();
        let segment_dir = temp
            .path()
            .join("chronicle/20260811/import.archive/120000_300");
        std::fs::create_dir_all(&segment_dir).unwrap();
        let raw_file = segment_dir.join("p0000_0123456789abcdef.opus");
        std::fs::write(&raw_file, b"audio").unwrap();

        let segment_clock = 12 * 3600 * 1_000_000;
        // Without placement: segment clock only
        assert_eq!(super::base_time_us_of_day(&raw_file), segment_clock);

        // With placement: segment clock plus 90 seconds in microseconds
        let placement = serde_json::json!({
            "version": 1,
            "parts": [
                {
                    "stored_name": "p0000_0123456789abcdef.opus",
                    "original_occurrence": "rec1",
                    "origin_ms": 0,
                    "offset_ms": 90_000,
                    "length_ms": 1000
                }
            ]
        });
        std::fs::write(segment_dir.join("placement.json"), placement.to_string()).unwrap();

        assert_eq!(
            super::base_time_us_of_day(&raw_file),
            segment_clock + 90 * 1_000_000
        );
    }

    use serde_json::{Value, json};
    use solstone_core_observe_audio::{AudioError, VadResult};
    use solstone_core_processing_record::vocab;
    use solstone_core_processing_record::{
        TerminalProofOutcome, evaluate_terminal_proof, is_failure_exhausted,
    };
    use solstone_core_speaker_id::writer::SpeakerTranscriptWriteError;

    use super::{
        BackendErrorContext, InputFacts, TerminalOutcome, capture_input_facts, decode_failure,
        emit_backend_error, merge_record_extra, remove_orphan_npz, stt_zero_statements,
        stt_zero_statements_with, transcript_paths, vad_no_speech, vad_no_speech_with,
        write_failed_record,
    };
    use crate::TranscribeError;
    use crate::event::Timings;
    use crate::terminal::TerminalWriteFailure;

    #[cfg(all(feature = "embedded", unix))]
    #[test]
    fn only_committed_owner_deletion_completes_embedded_custody() {
        use std::cell::Cell;
        use std::os::unix::fs::PermissionsExt;

        use sha2::{Digest, Sha256};
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};

        // This exercises publication/retention/checkpoint lifetime only. The
        // recognizer must not run; physical owner tests execute the real models.
        struct UnusedAsr;
        impl crate::embedded::EmbeddedAsr for UnusedAsr {
            fn transcribe(&self, _: &[f32]) -> Result<Value, String> {
                panic!("no inference belongs to a publication lifetime test")
            }
            fn model_info(&self) -> crate::embedded::EmbeddedModelInfo {
                panic!("no model belongs to a publication lifetime test")
            }
        }

        for state in ["empty", "analyzed"] {
            for change in [
                "none",
                "unrecorded",
                "missing",
                "changed",
                "interrupted",
                "reappeared",
                "reappeared_identical",
            ] {
                let root = tempfile::tempdir().unwrap();
                let segment = root.path().join("chronicle/20261023/device_audio/120000_1");
                fs::create_dir_all(&segment).unwrap();
                let raw = segment.join("audio.wav");
                let audio = b"synthetic owner audio";
                fs::write(&raw, audio).unwrap();
                let mut facts = capture_input_facts(&raw).unwrap();
                let owner = json!({
                    "version": 1, "speech_s": 1.0, "kept_s": 1.0, "left_out_s": 0.0,
                    "windows_scored": 1, "windows_kept": 1,
                    "original": {"name": "audio.wav", "size": audio.len(),
                        "sha256": format!("{:x}", Sha256::digest(audio))},
                    "print": {"sha256": "0".repeat(64)}
                });
                facts
                    .record_extra
                    .insert("owner_voice".into(), owner.clone());
                let jsonl = raw.with_extension("jsonl");
                let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
                let observation = InputObservation::capture(&claims, &raw).unwrap();
                let commit = observation.commit(&claims).unwrap();
                let header = json!({"raw": "audio.wav", "_solstone_processing": {
                    "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": state, "reason_code": if state == "empty" { "no_speech" } else { "ok" },
                    "input_size": audio.len(), "owner_voice_filter": true, "owner_voice": owner
                }});
                let mut published = format!("{header}\n");
                if state == "analyzed" {
                    published
                        .push_str("{\"start\":\"12:00:00\",\"text\":\"public fixture owner\"}\n");
                }
                fs::write(&jsonl, &published).unwrap();
                drop(observation);

                let authorized = Cell::new(false);
                let interrupted = Cell::new(false);
                let cancel = || {
                    interrupted.get()
                        || if authorized.get() {
                            !matches!(fs::symlink_metadata(&raw), Err(error)
                                if error.kind() == std::io::ErrorKind::NotFound)
                        } else {
                            match fs::read(&raw) {
                                Ok(current) => current != audio,
                                Err(_) => true,
                            }
                        }
                };
                let notify = || authorized.set(true);
                let runtime = crate::embedded::EmbeddedContext {
                    observation: None,
                    models: root.path(),
                    scratch: root.path(),
                    asr: &UnusedAsr,
                    cancel: &cancel,
                    service_io: &|_| {},
                    owner_original_deleted: &notify,
                };
                let events = segment.join("events.jsonl");
                match change {
                    "missing" => fs::remove_file(&raw).unwrap(),
                    "changed" => fs::write(&raw, b"different owner bytes").unwrap(),
                    "unrecorded" => {
                        fs::write(&events, b"").unwrap();
                        fs::set_permissions(&events, fs::Permissions::from_mode(0o444)).unwrap();
                        // A privileged test user can bypass mode bits. That
                        // environment cannot exercise this append-failure control.
                        if fs::OpenOptions::new().append(true).open(&events).is_ok() {
                            eprintln!(
                                "skip unrecorded-event control: test user can append to a read-only file"
                            );
                            continue;
                        }
                    }
                    _ => (),
                }
                super::finish_voice_only_deletion(
                    solstone_core_cli_copy::ENGLISH,
                    root.path(),
                    &facts,
                    &claims,
                    &commit,
                    Some(&runtime),
                );
                assert_eq!(
                    authorized.get(),
                    !matches!(change, "missing" | "changed"),
                    "{state}/{change}"
                );
                if change == "unrecorded" {
                    assert!(fs::read(&events).unwrap().is_empty());
                }
                if change == "interrupted" {
                    interrupted.set(true);
                } else if change == "reappeared" {
                    fs::write(&raw, b"different owner bytes").unwrap();
                } else if change == "reappeared_identical" {
                    fs::write(&raw, audio).unwrap();
                }
                drop(commit);
                let finished =
                    super::finish_context_output(root.path(), &jsonl, None, &raw, &|| {
                        runtime.checkpoint()
                    });
                assert_eq!(
                    finished.is_ok(),
                    matches!(change, "none" | "unrecorded"),
                    "{state}/{change}"
                );
                assert_eq!(
                    fs::read_to_string(&jsonl).unwrap(),
                    published,
                    "{state}/{change}"
                );
                assert_eq!(
                    raw.exists(),
                    matches!(change, "changed" | "reappeared" | "reappeared_identical"),
                    "{state}/{change}"
                );
            }
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn admitted_transcript_retry_can_publish_through_the_real_writer() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        use solstone_core_system::work_retry::{self, raw};
        if std::env::var_os("TRANSCRIBE_RETRY_TEST_CHILD").is_none() {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "stage::tests::admitted_transcript_retry_can_publish_through_the_real_writer",
                    "--nocapture",
                ])
                .env("TRANSCRIBE_RETRY_TEST_CHILD", "1")
                .output()
                .unwrap();
            assert!(
                child.status.success(),
                "{}",
                String::from_utf8_lossy(&child.stderr)
            );
            assert!(
                String::from_utf8_lossy(&child.stdout).contains("1 passed"),
                "{}",
                String::from_utf8_lossy(&child.stdout)
            );
            return;
        }
        for empty in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let segment = root
                .path()
                .join("chronicle")
                .join("20260101")
                .join("desktop")
                .join("120000_300");
            fs::create_dir_all(&segment).unwrap();
            let facts = input(&segment);
            let (jsonl, npz) = transcript_paths(&facts.path);
            let raw_name = facts.path.file_name().unwrap().to_str().unwrap();
            let header = json!({"raw":raw_name,"_solstone_processing":{"schema":vocab::SCHEMA,"state":"failed","handler":"transcribe","reason_code":"analysis_failed","attempts":3}});
            fs::write(&jsonl, format!("{header}\n")).unwrap();
            let evidence = raw::inspect_output(root.path(), &jsonl).unwrap().unwrap();
            raw::observe(root.path(), &evidence).unwrap();
            work_retry::request(root.path(), &evidence.unit).unwrap();
            let id = evidence.unit.id().unwrap();
            let attempt = work_retry::read(root.path(), &id)
                .unwrap()
                .unwrap()
                .permission(&evidence.input, &[])
                .unwrap();
            temp_env::with_vars(
                [
                    (raw::JOURNAL_ENV, Some(root.path().to_str().unwrap())),
                    (raw::UNIT_ENV, Some(id.as_str())),
                    (raw::CAUSE_ENV, Some(attempt.cause.as_str())),
                    (
                        raw::ATTEMPT_ENV,
                        Some(serde_json::to_string(&attempt).unwrap().as_str()),
                    ),
                ],
                || {
                    let claims =
                        OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
                    let input = InputObservation::capture(&claims, &facts.path).unwrap();
                    let admitted =
                        raw::consume_from_environment(root.path(), &jsonl, "transcribe").unwrap();
                    assert!(admitted);
                    // A consumed attempt without a new native publication is interrupted.
                    assert!(raw::finish_output(root.path(), &evidence.unit, &attempt).is_err());
                    let _commit = input.commit(&claims).unwrap();
                    if empty {
                        vad_no_speech(&facts, admitted, None, None, None).unwrap();
                    } else {
                        let result = crate::speakers::SpeakerAnalyzeResult {
                            statements: vec![
                                json!({"id":1,"start":0.0,"end":1.0,"text":"recovered words"})
                                    .as_object()
                                    .unwrap()
                                    .clone(),
                            ],
                            embedding_payload: None,
                            speaker_evidence: "none".into(),
                            speaker_evidence_multi_fraction: 0.0,
                            overlap_fraction: 0.0,
                            statement_labels: None,
                            turn_ranges: None,
                            overlap_ranges: None,
                        };
                        let mut processing = crate::processing::analyzed_record(facts.input_size);
                        raw::stamp_attempt(&mut processing).unwrap();
                        super::write_full_transcript(super::FullTranscriptWrite {
                            raw_path: &facts.path,
                            jsonl_path: &jsonl,
                            npz_path: &npz,
                            base_time_us_of_day: 0,
                            source: None,
                            speaker_result: &result,
                            backend: Some("parakeet-cpp"),
                            model: Some("parakeet"),
                            device: Some("cpu"),
                            compute_type: None,
                            observer: None,
                            vad_result: None,
                            segment_meta: None,
                            overlap_detector: None,
                            speaker_evidence_version: "windowed-slots-v1",
                            processing: &processing,
                            sound_tags: None,
                            sound_tag_status: None,
                            speaker_analysis_producer: None,
                            redo: admitted,
                        })
                        .unwrap();
                    }
                },
            );
            raw::finish_output(root.path(), &evidence.unit, &attempt).unwrap();
            assert!(!work_retry::read(root.path(), &id).unwrap().unwrap().held);
            let header =
                solstone_core_processing_record::read_processing_record_header(&jsonl).unwrap();
            assert_eq!(header["state"], if empty { "empty" } else { "analyzed" });
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn overlapping_transcription_waits_then_rechecks_the_published_result() {
        use solstone_core_journal_io::{LockOptions, hold_lock};
        use std::sync::mpsc;
        use std::time::Duration;
        let dir = tempfile::tempdir().unwrap();
        let audio = dir.path().join("audio.wav");
        fs::write(&audio, b"not decoded by the waiting attempt").unwrap();
        let output = audio.with_extension("jsonl");
        let claim = hold_lock(
            &output,
            LockOptions {
                timeout: Duration::from_secs(1),
                poll_interval: Duration::from_millis(10),
                mode: Some(0o600),
            },
        )
        .unwrap();
        let root = dir.path().to_path_buf();
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            let config = solstone_core_journal_config::read_journal_config(&root).unwrap();
            started_tx.send(()).unwrap();
            done_tx
                .send(super::process_one(
                    &audio,
                    &root,
                    false,
                    None,
                    &config,
                    &solstone_core_spp_ratls::AttestationStateStore::new(),
                    #[cfg(windows)]
                    &solstone_core_system::process::ChildLaunchContext::default(),
                ))
                .unwrap();
        });
        started_rx.recv().unwrap();
        assert!(
            matches!(
                done_rx.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "a second attempt must wait before decoding or publishing"
        );
        // A finished result carries its processing record; a bare note is re-entered.
        let header = json!({"raw": "audio.wav", "_solstone_processing": {
            "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
            "state": "empty", "reason_code": "no_speech"
        }});
        let published = format!("{header}\n");
        fs::write(&output, &published).unwrap();
        drop(claim);
        assert_eq!(
            done_rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            super::ProcessOutcome::Skipped
        );
        worker.join().unwrap();
        assert_eq!(fs::read(output).unwrap(), published.as_bytes());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_transcription_after_segment_commit_lock_wait_and_positive_twins() {
        use solstone_core_journal_io::{LockOptions, hold_lock};
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::time::Duration;
        for kind in ["vad", "stt", "decode", "backend", "analyzed"] {
            for cancel in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let segment = root.path().join("segment");
                fs::create_dir(&segment).unwrap();
                let facts = input(&segment);
                let original = fs::read(&facts.path).unwrap();
                let (jsonl, npz) = transcript_paths(&facts.path);
                let held = hold_lock(&segment, LockOptions::default()).unwrap();
                let cancelled = Arc::new(AtomicBool::new(false));
                let flag = cancelled.clone();
                let (started, ready) = mpsc::channel();
                let (checkpoint, reached) = mpsc::channel();
                let worker = std::thread::spawn(move || {
                    let claims =
                        OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
                    let observed = InputObservation::capture(&claims, &facts.path).unwrap();
                    started.send(()).unwrap();
                    let _commit = super::commit_input(&observed, &claims, &facts.path, &|| {
                        checkpoint.send(()).unwrap();
                        if flag.load(Ordering::SeqCst) {
                            Err(TranscribeError::Cancelled)
                        } else {
                            Ok(())
                        }
                    })?;
                    match kind {
                        "vad" => {
                            vad_no_speech(&facts, false, None, None, None)?;
                        }
                        "stt" => {
                            stt_zero_statements(&facts, false, None, None, None)?;
                        }
                        "decode" => {
                            decode_failure(
                                &facts,
                                false,
                                &AudioError::CorruptInput {
                                    path: facts.path.clone(),
                                    detail: "synthetic corrupt input".into(),
                                    errno: None,
                                },
                                None,
                            )?;
                        }
                        "backend" => {
                            super::backend_failure(
                                &facts,
                                false,
                                &TranscribeError::ConfidentialDeferred {
                                    reason: "local_endpoint_unreachable".into(),
                                    detail: "synthetic transport".into(),
                                },
                                None,
                            )?;
                        }
                        _ => {
                            let result = crate::speakers::SpeakerAnalyzeResult {
                                statements: vec![
                                    json!({"id":1,"start":0.0,"end":1.0,"text":"synthetic words"})
                                        .as_object()
                                        .unwrap()
                                        .clone(),
                                ],
                                embedding_payload: None,
                                speaker_evidence: "none".into(),
                                speaker_evidence_multi_fraction: 0.0,
                                overlap_fraction: 0.0,
                                statement_labels: None,
                                turn_ranges: None,
                                overlap_ranges: None,
                            };
                            let processing = crate::processing::analyzed_record(facts.input_size);
                            super::write_full_transcript(super::FullTranscriptWrite {
                                raw_path: &facts.path,
                                jsonl_path: &jsonl,
                                npz_path: &npz,
                                base_time_us_of_day: 0,
                                source: None,
                                speaker_result: &result,
                                backend: Some("parakeet-cpp"),
                                model: Some("parakeet"),
                                device: Some("cpu"),
                                compute_type: None,
                                observer: None,
                                vad_result: None,
                                segment_meta: None,
                                overlap_detector: None,
                                speaker_evidence_version: "windowed-slots-v1",
                                processing: &processing,
                                sound_tags: None,
                                sound_tag_status: None,
                                speaker_analysis_producer: None,
                                redo: false,
                            })?;
                        }
                    }
                    Ok::<(), TranscribeError>(())
                });
                ready.recv_timeout(Duration::from_secs(2)).unwrap();
                assert!(
                    reached.recv_timeout(Duration::from_millis(100)).is_err(),
                    "checkpoint must follow actual segment exclusion"
                );
                cancelled.store(cancel, Ordering::SeqCst);
                drop(held);
                let result = worker.join().unwrap();
                let output = segment.join("clip.jsonl");
                if cancel {
                    assert!(matches!(result, Err(TranscribeError::Cancelled)));
                    assert!(!output.exists());
                } else {
                    result.unwrap();
                    let record =
                        solstone_core_processing_record::read_processing_record_header(&output)
                            .unwrap();
                    let state = match kind {
                        "vad" | "stt" => "empty",
                        "analyzed" => "analyzed",
                        _ => "failed",
                    };
                    assert_eq!(record["state"], state);
                }
                assert_eq!(fs::read(segment.join("clip.wav")).unwrap(), original);
            }
        }
    }
    #[cfg(feature = "full-tests")]
    #[test]
    fn writer_commit_guards_success_empty_and_failure_publications() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        for state in ["analyzed", "empty", "failed"] {
            for mutation in ["unchanged", "bytes", "deleted", "missing", "replaced"] {
                let dir = tempfile::tempdir().unwrap();
                let facts = input(dir.path());
                let (jsonl, npz) = transcript_paths(&facts.path);
                let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
                let observed = InputObservation::capture(&claims, &facts.path).unwrap();
                match mutation {
                    "bytes" => fs::write(&facts.path, b"OWNER-MEDIA").unwrap(),
                    "deleted" => fs::write(dir.path().join("tombstone.json"), b"{}").unwrap(),
                    "missing" => fs::remove_file(&facts.path).unwrap(),
                    "replaced" => {
                        fs::remove_file(&facts.path).unwrap();
                        fs::write(&facts.path, b"owner-media").unwrap();
                    }
                    _ => (),
                }
                let commit = super::commit_input(&observed, &claims, &facts.path, &|| Ok(()));
                if mutation != "unchanged" {
                    assert!(commit.is_err(), "{state}/{mutation}");
                    assert!(!jsonl.exists());
                    continue;
                }
                let _commit = commit.unwrap();
                match state {
                    "empty" => {
                        vad_no_speech(&facts, false, None, None, None).unwrap();
                    }
                    "failed" => {
                        decode_failure(
                            &facts,
                            false,
                            &AudioError::CorruptInput {
                                path: facts.path.clone(),
                                detail: "synthetic corrupt input".into(),
                                errno: None,
                            },
                            None,
                        )
                        .unwrap();
                    }
                    _ => {
                        let result = crate::speakers::SpeakerAnalyzeResult {
                            statements: vec![
                                json!({"id": 1, "start": 0.0, "end": 1.0, "text": "synthetic words"})
                                    .as_object()
                                    .unwrap()
                                    .clone(),
                            ],
                            embedding_payload: None,
                            speaker_evidence: "none".into(),
                            speaker_evidence_multi_fraction: 0.0,
                            overlap_fraction: 0.0,
                            statement_labels: None,
                            turn_ranges: None,
                            overlap_ranges: None,
                        };
                        let processing = crate::processing::analyzed_record(facts.input_size);
                        super::write_full_transcript(super::FullTranscriptWrite {
                            raw_path: &facts.path,
                            jsonl_path: &jsonl,
                            npz_path: &npz,
                            base_time_us_of_day: 0,
                            source: None,
                            speaker_result: &result,
                            backend: Some("parakeet-cpp"),
                            model: Some("parakeet"),
                            device: Some("cpu"),
                            compute_type: None,
                            observer: None,
                            vad_result: None,
                            segment_meta: None,
                            overlap_detector: None,
                            speaker_evidence_version: "windowed-slots-v1",
                            processing: &processing,
                            sound_tags: None,
                            sound_tag_status: None,
                            speaker_analysis_producer: None,
                            redo: false,
                        })
                        .unwrap();
                    }
                }
                let header =
                    solstone_core_processing_record::read_processing_record_header(&jsonl).unwrap();
                assert_eq!(header["handler"], "transcribe");
                assert_eq!(header["state"], state);
                assert_eq!(header["input_size"], facts.input_size);
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn actual_decode_failure_refuses_input_changed_after_admission() {
        for mutation in ["unchanged", "bytes", "deleted"] {
            let dir = tempfile::tempdir().unwrap();
            let raw = dir.path().join("audio.wav");
            fs::write(&raw, b"corrupt audio").unwrap();
            let hook_path = raw.clone();
            super::BEFORE_PROCESSING_COMMIT.with(|hook| {
                *hook.borrow_mut() = Some(Box::new(move || match mutation {
                    "bytes" => fs::write(&hook_path, b"changed audio").unwrap(),
                    "deleted" => {
                        fs::write(hook_path.parent().unwrap().join("tombstone.json"), b"{}")
                            .unwrap()
                    }
                    _ => (),
                }))
            });
            let config = solstone_core_journal_config::read_journal_config(dir.path()).unwrap();
            let result = super::process_one(
                &raw,
                dir.path(),
                false,
                None,
                &config,
                &solstone_core_spp_ratls::AttestationStateStore::new(),
                #[cfg(windows)]
                &solstone_core_system::process::ChildLaunchContext::default(),
            );
            if mutation == "unchanged" {
                assert_eq!(result.unwrap(), super::ProcessOutcome::Failed);
                assert!(raw.with_extension("jsonl").exists());
            } else {
                assert!(result.is_err());
                assert!(!raw.with_extension("jsonl").exists());
            }
        }
    }

    fn input(directory: &Path) -> InputFacts {
        let path = directory.join("clip.wav");
        fs::write(&path, b"owner-media").expect("input must be writable");
        capture_input_facts(&path).expect("input facts must be captured")
    }

    fn typed_payload_failure(
        _: &[u8],
    ) -> Result<solstone_core_speaker_id::writer::WriteResponse, TerminalWriteFailure> {
        Err(TerminalWriteFailure::Typed(
            SpeakerTranscriptWriteError::PayloadInvalid {
                path: "injected".to_owned(),
                detail: "injected failure".into(),
            },
        ))
    }

    fn untyped_failure(
        _: &[u8],
    ) -> Result<solstone_core_speaker_id::writer::WriteResponse, TerminalWriteFailure> {
        Err(TerminalWriteFailure::Untyped {
            detail: "injected generic failure".to_owned(),
        })
    }

    #[test]
    fn vad_no_speech_typed_write_failure_preserves_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);

        let error = vad_no_speech_with(
            &facts,
            false,
            None,
            None,
            None,
            typed_payload_failure,
            remove_orphan_npz,
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 69);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(!npz_path.exists());
    }

    #[test]
    fn vad_no_speech_untyped_write_failure_preserves_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);

        let error = vad_no_speech_with(
            &facts,
            false,
            None,
            None,
            None,
            untyped_failure,
            remove_orphan_npz,
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 1);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(!npz_path.exists());
    }

    #[test]
    fn stt_zero_statements_typed_write_failure_preserves_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);

        let error = stt_zero_statements_with(
            &facts,
            false,
            None,
            None,
            None,
            typed_payload_failure,
            remove_orphan_npz,
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 69);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(!npz_path.exists());
    }

    #[test]
    fn stt_zero_statements_untyped_write_failure_preserves_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);

        let error = stt_zero_statements_with(
            &facts,
            false,
            None,
            None,
            None,
            untyped_failure,
            remove_orphan_npz,
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 1);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(!npz_path.exists());
    }

    #[test]
    fn vad_no_speech_leaves_raw() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());

        assert_eq!(
            vad_no_speech(&facts, false, None, None, None).unwrap(),
            TerminalOutcome::Preserved
        );
        assert!(facts.path.exists());
        let header: Value =
            serde_json::from_str(&fs::read_to_string(facts.path.with_extension("jsonl")).unwrap())
                .unwrap();
        assert_eq!(
            header["_solstone_processing"]["reason_code"],
            vocab::REASON_NO_SPEECH
        );
    }

    #[test]
    fn stt_zero_statements_leaves_raw() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());

        assert_eq!(
            stt_zero_statements(&facts, false, None, None, None).unwrap(),
            TerminalOutcome::Preserved
        );
        assert!(facts.path.exists());
        let header: Value =
            serde_json::from_str(&fs::read_to_string(facts.path.with_extension("jsonl")).unwrap())
                .unwrap();
        assert_eq!(
            header["_solstone_processing"]["reason_code"],
            vocab::REASON_NO_TRANSCRIPT
        );
    }

    #[test]
    fn payload_failure_leaves_no_terminal_artifacts_and_cleans_temporary_payload() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);
        let payload_path = std::cell::RefCell::new(None);

        let error = vad_no_speech_with(
            &facts,
            false,
            None,
            None,
            None,
            |bytes| {
                let request: Value = serde_json::from_slice(bytes).unwrap();
                *payload_path.borrow_mut() = Some(PathBuf::from(
                    request["embeddings"]["payload_path"]
                        .as_str()
                        .expect("terminal request must include payload path"),
                ));
                typed_payload_failure(bytes)
            },
            remove_orphan_npz,
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 69);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(!npz_path.exists());
        assert!(
            !payload_path
                .into_inner()
                .expect("terminal writer must receive a payload path")
                .exists()
        );
        let entries = fs::read_dir(temporary.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect::<Vec<_>>();
        assert_eq!(entries, vec![facts.path]);
    }

    #[test]
    fn terminal_record_holds_only_for_captured_input_size() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);

        assert_eq!(
            vad_no_speech(&facts, false, None, None, None).unwrap(),
            TerminalOutcome::Preserved
        );
        let header = read_header(&jsonl_path);
        let record = header
            .get("_solstone_processing")
            .expect("terminal header must include processing record");

        assert_eq!(
            evaluate_terminal_proof(Some(record), vocab::HANDLER_TRANSCRIBE, facts.input_size),
            TerminalProofOutcome::Held
        );
        assert_eq!(
            evaluate_terminal_proof(
                Some(record),
                vocab::HANDLER_TRANSCRIBE,
                facts.input_size + 1
            ),
            TerminalProofOutcome::Refused
        );
    }

    #[test]
    fn vad_no_speech_preserves_sound_tags_in_terminal_header() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);
        let sound_tags = json!({"tags": {"Music": 0.9}});

        assert_eq!(
            vad_no_speech(&facts, false, Some(&sound_tags), None, None).unwrap(),
            TerminalOutcome::Preserved
        );

        assert_eq!(read_header(&jsonl_path)["sound_tags"], sound_tags);
        assert!(read_header(&jsonl_path).get("sound_tag_status").is_none());
    }

    #[test]
    fn terminal_header_records_sound_tag_status_on_degraded_status() {
        use solstone_core_installed_payload::code;
        use solstone_core_local::install::capability_status::CapabilityStatus;

        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);

        // 1. Missing member -> Absent
        let status_missing = CapabilityStatus::Absent {
            capability: "ced".to_owned(),
            detail: format!("{}: member missing", code::MEMBER_MISSING).into(),
        };
        assert_eq!(
            vad_no_speech(&facts, false, None, Some(&status_missing), None).unwrap(),
            TerminalOutcome::Preserved
        );
        let header = read_header(&jsonl_path);
        assert!(header.get("sound_tags").is_none());
        assert_eq!(header["sound_tag_status"]["status"], "absent");
        assert!(
            header["sound_tag_status"]["detail"]
                .as_str()
                .unwrap()
                .contains(code::MEMBER_MISSING)
        );

        // 2. Model changed -> IntegrityInvalid
        let status_changed = CapabilityStatus::IntegrityInvalid {
            capability: "ced".to_owned(),
            detail: format!("{}: member changed", code::MEMBER_CHANGED).into(),
        };
        assert_eq!(
            vad_no_speech(&facts, true, None, Some(&status_changed), None).unwrap(),
            TerminalOutcome::Preserved
        );
        let header2 = read_header(&jsonl_path);
        assert!(header2.get("sound_tags").is_none());
        assert_eq!(header2["sound_tag_status"]["status"], "integrity_invalid");
        assert!(
            header2["sound_tag_status"]["detail"]
                .as_str()
                .unwrap()
                .contains(code::MEMBER_CHANGED)
        );
    }

    #[test]
    fn decode_failure_writes_terminal_failed_record_without_removing_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);
        let error = AudioError::CorruptInput {
            path: facts.path.clone(),
            detail: "invalid data".to_owned(),
            errno: None,
        };

        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        assert!(facts.path.exists());
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["state"], vocab::STATE_FAILED);
        assert_eq!(record["reason_code"], vocab::REASON_CORRUPT_INPUT);
        assert!(is_failure_exhausted(&record));
    }

    #[test]
    fn decode_empty_audio_writes_empty_no_decodable_audio_terminal() {
        for kind in ["empty_input", "no_decoded_audio"] {
            let temporary = tempfile::tempdir().unwrap();
            let facts = input(temporary.path());
            let (jsonl_path, _) = transcript_paths(&facts.path);
            let error = match kind {
                "empty_input" => AudioError::EmptyInput {
                    path: facts.path.clone(),
                },
                _ => AudioError::NoDecodedAudio {
                    path: facts.path.clone(),
                },
            };

            assert_eq!(
                decode_failure(&facts, false, &error, None).unwrap(),
                TerminalOutcome::Preserved,
                "{kind}"
            );
            assert!(facts.path.exists());
            let record = read_header(&jsonl_path)["_solstone_processing"].clone();
            assert_eq!(record["state"], vocab::STATE_EMPTY, "{kind}");
            assert_eq!(
                record["reason_code"],
                vocab::REASON_NO_DECODABLE_AUDIO,
                "{kind}"
            );
            assert!(record.get("attempts").is_none(), "{kind}");
        }
    }

    #[cfg(all(feature = "full-tests", not(windows)))]
    #[test]
    fn held_corrupt_watch_stub_reenters_through_declared_fix_and_releases_hold() {
        use solstone_core_system::work_retry;

        const WATCH_STUB: &[u8] = &[
            0x00, 0x00, 0x00, 0x1c, b'f', b't', b'y', b'p', b'M', b'4', b'A', b' ', 0x00, 0x00,
            0x00, 0x00, b'M', b'4', b'A', b' ', b'm', b'p', b'4', b'2', b'i', b's', b'o', b'm',
        ];
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20261122/watch/180302_1");
        fs::create_dir_all(&segment).unwrap();
        let raw = segment.join("audio.m4a");
        let output = segment.join("audio.jsonl");
        fs::write(&raw, WATCH_STUB).unwrap();
        fs::write(
            &output,
            format!(
                "{}\n",
                json!({
                    "raw": "audio.m4a",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "state": vocab::STATE_FAILED,
                        "reason_code": vocab::REASON_CORRUPT_INPUT,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "input_size": WATCH_STUB.len(),
                        "attempts": 1,
                        "attempted_at": "2026-11-22T18:03:05Z",
                    }
                })
            ),
        )
        .unwrap();

        let evidence = work_retry::raw::inspect_output(journal.path(), &output)
            .unwrap()
            .expect("held corrupt_input output");
        work_retry::raw::observe(journal.path(), &evidence).unwrap();
        let context =
            work_retry::raw::context_for_output(journal.path(), &output, vocab::HANDLER_TRANSCRIBE)
                .unwrap()
                .expect("declared fix grants one re-entry attempt");
        assert_eq!(context.attempt.cause, "fix:transcribe-empty-audio-stubs");

        let config = solstone_core_journal_config::read_journal_config(journal.path()).unwrap();
        let attestation = solstone_core_spp_ratls::AttestationStateStore::new();
        let outcome = super::process_one_with(
            &raw,
            journal.path(),
            false,
            None,
            &config,
            &attestation,
            #[cfg(all(feature = "embedded", unix))]
            None,
            Some(&context),
        )
        .unwrap();
        assert_eq!(outcome, super::ProcessOutcome::Preserved);

        let record = read_header(&output)["_solstone_processing"].clone();
        assert_eq!(record["state"], vocab::STATE_EMPTY);
        assert_eq!(record["reason_code"], vocab::REASON_NO_DECODABLE_AUDIO);
        let retry_record = work_retry::read(journal.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(!retry_record.held);

        // Negative twin: genuinely damaged M4A carrying media bytes inside mdat
        // consumes the declared fix once and stays held as corrupt_input.
        let mut damaged_bytes = WATCH_STUB.to_vec();
        damaged_bytes.extend_from_slice(&[0, 0, 0, 0, b'm', b'd', b'a', b't', 1, 2, 3, 4]);
        let damaged_segment = journal.path().join("chronicle/20261122/phone/180400_180");
        fs::create_dir_all(&damaged_segment).unwrap();
        let damaged_raw = damaged_segment.join("audio.m4a");
        let damaged_output = damaged_segment.join("audio.jsonl");
        fs::write(&damaged_raw, &damaged_bytes).unwrap();
        fs::write(
            &damaged_output,
            format!(
                "{}\n",
                json!({
                    "raw": "audio.m4a",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "state": vocab::STATE_FAILED,
                        "reason_code": vocab::REASON_CORRUPT_INPUT,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "input_size": damaged_bytes.len(),
                        "attempts": 1,
                        "attempted_at": "2026-11-22T18:04:05Z",
                    }
                })
            ),
        )
        .unwrap();

        let damaged_evidence = work_retry::raw::inspect_output(journal.path(), &damaged_output)
            .unwrap()
            .expect("held corrupt_input damaged output");
        work_retry::raw::observe(journal.path(), &damaged_evidence).unwrap();
        let damaged_context = work_retry::raw::context_for_output(
            journal.path(),
            &damaged_output,
            vocab::HANDLER_TRANSCRIBE,
        )
        .unwrap()
        .expect("declared fix grants one check of damaged input");

        let damaged_outcome = super::process_one_with(
            &damaged_raw,
            journal.path(),
            false,
            None,
            &config,
            &attestation,
            #[cfg(all(feature = "embedded", unix))]
            None,
            Some(&damaged_context),
        )
        .unwrap();
        assert_eq!(damaged_outcome, super::ProcessOutcome::Failed);

        let damaged_header = read_header(&damaged_output)["_solstone_processing"].clone();
        assert_eq!(damaged_header["state"], vocab::STATE_FAILED);
        assert_eq!(damaged_header["reason_code"], vocab::REASON_CORRUPT_INPUT);
        let damaged_retry = work_retry::read(journal.path(), &damaged_context.unit_id)
            .unwrap()
            .unwrap();
        assert!(damaged_retry.held);
        assert!(
            work_retry::raw::context_for_output(
                journal.path(),
                &damaged_output,
                vocab::HANDLER_TRANSCRIBE,
            )
            .unwrap()
            .is_none()
        );
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn automatic_transient_retry_publishes_empty_without_replacing_terminal_outputs() {
        for (state, attempts, retry) in [
            ("failed", 1, true),
            ("failed", 3, false),
            ("analyzed", 1, false),
        ] {
            let temporary = tempfile::tempdir().unwrap();
            let facts = input(temporary.path());
            let audio = vec![0.0; 16_000];
            fs::write(
                &facts.path,
                solstone_core_observe_audio::audio_to_wav_bytes(&audio, 16_000).unwrap(),
            )
            .unwrap();
            let original = fs::read(&facts.path).unwrap();
            let output = facts.path.with_extension("jsonl");
            let header = json!({
                "raw": facts.path.file_name().unwrap().to_str().unwrap(),
                "_solstone_processing": {
                    "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": state, "reason_code": "hosted_transcribe_unreachable",
                    "attempts": attempts, "input_size": original.len()
                }
            });
            let before = format!("{header}\n");
            fs::write(&output, &before).unwrap();
            if retry {
                super::PROCESSING_TEST_VAD.with(|result| {
                    *result.borrow_mut() = Some(VadResult {
                        duration_s: 1.0,
                        speech_duration_s: 0.0,
                        speech_segments: Vec::new(),
                        has_speech: false,
                        noisy_rms: None,
                        noisy_s: 0.0,
                        loud_windows: 0,
                        speech_loud_windows: 0,
                    });
                });
            }
            let outcome = super::process_one_with(
                &facts.path,
                temporary.path(),
                false,
                None,
                &solstone_core_journal_config::JournalConfigRead {
                    present: false,
                    sha256: None,
                    config: None,
                },
                &solstone_core_spp_ratls::AttestationStateStore::new(),
                #[cfg(all(feature = "embedded", unix))]
                None,
                None,
            )
            .unwrap();
            if retry {
                assert_eq!(outcome, super::ProcessOutcome::Preserved);
                let record = read_header(&output)["_solstone_processing"].clone();
                assert_eq!(record["state"], vocab::STATE_EMPTY);
            } else {
                assert_eq!(outcome, super::ProcessOutcome::Skipped);
                assert_eq!(fs::read_to_string(&output).unwrap(), before);
            }
            assert!(super::PROCESSING_TEST_VAD.with(|result| result.borrow().is_none()));
            assert_eq!(fs::read(&facts.path).unwrap(), original);
        }
    }

    #[cfg(all(unix, feature = "embedded", feature = "full-tests"))]
    #[test]
    fn embedded_recognizer_receives_context_padded_speech_without_long_quiet_gaps() {
        use std::cell::RefCell;

        struct Recorder(RefCell<Vec<Vec<f32>>>);
        impl crate::embedded::EmbeddedAsr for Recorder {
            fn transcribe(&self, samples: &[f32]) -> Result<Value, String> {
                self.0.borrow_mut().push(samples.to_vec());
                Ok(json!({"text": "", "words": []}))
            }

            fn model_info(&self) -> crate::embedded::EmbeddedModelInfo {
                crate::embedded::EmbeddedModelInfo {
                    backend: "parakeet-cpp".into(),
                    model: "fixture".into(),
                    device: "cpu".into(),
                    compute_type: "float32".into(),
                }
            }
        }

        for (speech, expected) in [
            (vec![(5.0, 6.0), (15.0, 16.0)], vec![(4, 7), (14, 17)]),
            (vec![(0.0, 20.0)], vec![(0, 20)]),
            (Vec::new(), Vec::new()),
        ] {
            let root = tempfile::tempdir().unwrap();
            let facts = input(root.path());
            let rate = super::SAMPLE_RATE as usize;
            let audio: Vec<f32> = (0..20 * rate)
                .map(|index| (index / rate) as f32 / 32.0)
                .collect();
            fs::write(
                &facts.path,
                solstone_core_observe_audio::audio_to_wav_bytes(&audio, super::SAMPLE_RATE)
                    .unwrap(),
            )
            .unwrap();
            let original = fs::read(&facts.path).unwrap();
            let decoded = solstone_core_observe_audio::decode_f32_mono(&facts.path).unwrap();
            super::PROCESSING_TEST_VAD.with(|result| {
                *result.borrow_mut() = Some(VadResult {
                    duration_s: 20.0,
                    speech_duration_s: speech.iter().map(|(start, end)| end - start).sum(),
                    has_speech: !speech.is_empty(),
                    speech_segments: speech,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
            });
            let recorder = Recorder(RefCell::new(Vec::new()));
            let runtime = crate::embedded::EmbeddedContext {
                observation: None,
                models: root.path(),
                scratch: root.path(),
                asr: &recorder,
                cancel: &|| false,
                service_io: &|_| {},
                owner_original_deleted: &|| {},
            };
            let config = solstone_core_journal_config::JournalConfigRead {
                present: false,
                sha256: None,
                config: None,
            };
            super::process_one_with(
                &facts.path,
                root.path(),
                false,
                None,
                &config,
                &solstone_core_spp_ratls::AttestationStateStore::new(),
                Some(&runtime),
                None,
            )
            .unwrap();

            let calls = recorder.0.borrow();
            if expected.is_empty() {
                assert!(calls.is_empty(), "no-speech must never reach recognition");
            } else {
                assert_eq!(calls.len(), expected.len());
                for (actual, (start, end)) in calls.iter().zip(expected) {
                    assert_eq!(actual.len(), (end - start) * rate);
                    assert_eq!(
                        actual.as_slice(),
                        &decoded[start * rate..end * rate],
                        "each continuous original interval reaches ASR exactly once"
                    );
                }
            }
            assert_eq!(
                fs::read(&facts.path).unwrap(),
                original,
                "raw input is unchanged"
            );
            assert!(super::PROCESSING_TEST_VAD.with(|result| result.borrow().is_none()));
        }
    }

    #[test]
    fn pauses_split_unreduced_pcm_once_and_place_the_later_words() {
        let rate = super::SAMPLE_RATE as usize;
        let audio = (0..6 * rate)
            .map(|sample| sample as f32)
            .collect::<Vec<_>>();
        let vad = utterance_vad(6.0, vec![(0.25, 1.0), (2.0, 3.0), (3.0, 4.0), (5.0, 5.75)]);
        assert!(solstone_core_observe_audio::reduce_audio(&audio, &vad).is_none());
        let mut calls = Vec::new();
        let (transcript, _) = super::transcribe_retained_intervals(&audio, None, &vad, |pcm| {
            calls.push(pcm.to_vec());
            let text = format!("utterance {}.", calls.len());
            Ok((
                crate::speech::Recognition {
                    spans: vec![crate::speech::SpeechSpan {
                        precision: crate::speech::Precision::Word,
                        text: text.clone(),
                        start: 0.25,
                        end: 0.5,
                        probability: Some(0.9),
                    }],
                    text,
                },
                utterance_model(),
            ))
        })
        .unwrap();
        assert_eq!(
            calls.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![24_000, 48_000, 24_000]
        );
        assert_eq!(
            calls.concat(),
            audio,
            "no sample is lost, repeated or changed"
        );
        assert_eq!(transcript.text, "utterance 1. utterance 2. utterance 3.");
        for (word, start) in transcript.spans.iter().zip([0.25, 1.75, 4.75]) {
            assert_eq!(word.start, start);
            assert_eq!(word.end, start + 0.25);
            assert_eq!(word.probability, Some(0.9));
        }
    }

    #[test]
    fn short_and_long_continuous_speech_keep_the_whole_native_call() {
        for seconds in [1, 120] {
            let audio = vec![0.25; seconds * super::SAMPLE_RATE as usize];
            let vad = utterance_vad(seconds as f64, vec![(0.0, seconds as f64)]);
            let mut calls = 0;
            let (response, _) = super::transcribe_retained_intervals(&audio, None, &vad, |pcm| {
                assert_eq!(pcm, audio);
                calls += 1;
                Ok((
                    crate::speech::Recognition {
                        spans: Vec::new(),
                        text: "unchanged".into(),
                    },
                    utterance_model(),
                ))
            })
            .unwrap();
            assert_eq!(calls, 1);
            assert_eq!(response.text, "unchanged");
        }
    }

    #[test]
    fn later_utterance_failure_returns_no_partial_result_or_further_call() {
        for cancelled in [true, false] {
            let audio = vec![0.0; 6 * super::SAMPLE_RATE as usize];
            let vad = utterance_vad(6.0, vec![(0.0, 1.0), (2.0, 3.0), (4.0, 6.0)]);
            let mut calls = 0;
            let result = super::transcribe_retained_intervals(&audio, None, &vad, |_| {
                calls += 1;
                if calls == 2 {
                    return Err(if cancelled {
                        TranscribeError::Cancelled
                    } else {
                        TranscribeError::ParakeetCppFailure {
                            reason: "inference_failed".into(),
                            detail: "recognizer failed".into(),
                        }
                    });
                }
                Ok((
                    crate::speech::Recognition {
                        spans: Vec::new(),
                        text: "first utterance".into(),
                    },
                    utterance_model(),
                ))
            });
            assert_eq!(calls, 2);
            if cancelled {
                assert!(matches!(result, Err(TranscribeError::Cancelled)));
            } else {
                assert!(matches!(
                    result,
                    Err(TranscribeError::ParakeetCppFailure { .. })
                ));
            }
        }
    }

    #[test]
    fn pauses_inside_retained_spans_keep_exact_samples_and_original_times() {
        let rate = super::SAMPLE_RATE as usize;
        let audio = (0..20 * rate)
            .map(|sample| sample as f32)
            .collect::<Vec<_>>();
        let vad = utterance_vad(20.0, vec![(5.0, 6.0), (6.5, 7.0), (15.0, 16.0)]);
        let (reduced, mapping) = solstone_core_observe_audio::reduce_audio(&audio, &vad).unwrap();
        let intervals = super::recognition_intervals(reduced.len(), Some(&mapping), &vad);
        assert_eq!(intervals, vec![0..36_000, 36_000..64_000, 64_000..112_000]);
        let mut seen = Vec::new();
        let (response, _) =
            super::transcribe_retained_intervals(&reduced, Some(&mapping), &vad, |pcm| {
                seen.extend_from_slice(pcm);
                Ok((
                    crate::speech::Recognition {
                        spans: vec![crate::speech::SpeechSpan {
                            precision: crate::speech::Precision::Word,
                            text: "word.".into(),
                            start: 0.125,
                            end: 0.25,
                            probability: None,
                        }],
                        text: "word.".into(),
                    },
                    utterance_model(),
                ))
            })
            .unwrap();
        assert_eq!(seen, reduced);
        let restored = crate::transcript::restore_statement_timestamps(
            &super::statements_from_words(&response.spans),
            &mapping,
        );
        for (statement, start) in restored.iter().zip([4.125, 6.375, 14.125]) {
            assert_eq!(statement["start"], json!(start));
            assert_eq!(statement["words"][0]["start"], json!(start));
        }
        assert_eq!(restored.len(), 3);
    }

    fn utterance_vad(duration_s: f64, speech_segments: Vec<(f64, f64)>) -> VadResult {
        VadResult {
            duration_s,
            speech_duration_s: speech_segments.iter().map(|(start, end)| end - start).sum(),
            has_speech: !speech_segments.is_empty(),
            speech_segments,
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        }
    }

    fn utterance_model() -> crate::speech::ModelInfo {
        crate::speech::ModelInfo {
            model: "fixture".into(),
            device: "cpu".into(),
            compute_type: "float32".into(),
        }
    }

    #[test]
    fn retained_intervals_are_recognized_once_and_restore_word_and_statement_times() {
        let rate = super::SAMPLE_RATE as usize;
        let audio = (0..20 * rate).map(|index| index as f32).collect::<Vec<_>>();
        let vad = VadResult {
            duration_s: 20.0,
            speech_duration_s: 2.0,
            has_speech: true,
            speech_segments: vec![(5.0, 6.0), (15.0, 16.0)],
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };
        let (reduced, mapping) = solstone_core_observe_audio::reduce_audio(&audio, &vad).unwrap();
        let mut calls = 0;
        let (transcript, _) =
            super::transcribe_retained_intervals(&reduced, Some(&mapping), &vad, |samples| {
                let start = if calls == 0 { 4 } else { 14 };
                assert_eq!(samples, &audio[start * rate..(start + 3) * rate]);
                calls += 1;
                Ok((
                    crate::speech::Recognition {
                        spans: vec![crate::speech::SpeechSpan {
                            precision: crate::speech::Precision::Word,
                            text: "hello.".into(),
                            start: 1.0,
                            end: 1.5,
                            probability: None,
                        }],
                        text: "hello.".into(),
                    },
                    crate::speech::ModelInfo {
                        model: "fixture".into(),
                        device: "cpu".into(),
                        compute_type: "float32".into(),
                    },
                ))
            })
            .unwrap();
        assert_eq!(
            calls, 2,
            "each retained interval gets one pass without retry"
        );
        assert_eq!(transcript.text, "hello. hello.");
        assert_eq!(transcript.spans[0].start, 1.0);
        assert_eq!(transcript.spans[1].start, 4.0);
        let statements = super::statements_from_words(&transcript.spans);
        let restored = crate::transcript::restore_statement_timestamps(&statements, &mapping);
        assert_eq!(restored.len(), 2);
        for (statement, start) in restored.iter().zip([5.0, 15.0]) {
            assert_eq!(statement["start"], json!(start));
            assert_eq!(statement["end"], json!(start + 0.5));
            assert_eq!(statement["words"][0]["start"], json!(start));
            assert_eq!(statement["words"][0]["end"], json!(start + 0.5));
        }
        let mut calls = 0;
        let failed = super::transcribe_retained_intervals(&reduced, Some(&mapping), &vad, |_| {
            calls += 1;
            Err(TranscribeError::Cancelled)
        });
        assert!(matches!(failed, Err(TranscribeError::Cancelled)));
        assert_eq!(
            calls, 1,
            "cancellation stops before another interval is sent"
        );
    }

    #[test]
    fn nonintegral_utterance_end_stays_at_its_own_original_cut_boundary() {
        let vad = VadResult {
            duration_s: 12.0,
            speech_duration_s: 3.06,
            has_speech: true,
            speech_segments: vec![(0.0, 1.0), (5.0, 6.06), (10.0, 11.0)],
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };
        let (audio, mapping) =
            solstone_core_observe_audio::reduce_audio(&vec![0.0; 12 * 16_000], &vad).unwrap();
        let (transcript, _) =
            super::transcribe_retained_intervals(&audio, Some(&mapping), &vad, |samples| {
                Ok((
                    crate::speech::Recognition {
                        spans: vec![crate::speech::SpeechSpan {
                            precision: crate::speech::Precision::Word,
                            text: "hello.".into(),
                            start: 0.1,
                            end: samples.len() as f64 / f64::from(super::SAMPLE_RATE),
                            probability: None,
                        }],
                        text: "hello.".into(),
                    },
                    crate::speech::ModelInfo {
                        model: "fixture".into(),
                        device: "cpu".into(),
                        compute_type: "float32".into(),
                    },
                ))
            })
            .unwrap();
        let restored = crate::transcript::restore_statement_timestamps(
            &super::statements_from_words(&transcript.spans),
            &mapping,
        );
        assert_eq!(restored[1]["end"], json!(7.06));
        assert_eq!(restored[1]["words"][0]["end"], json!(7.06));
    }

    #[test]
    fn automatic_retry_authority_reaches_full_and_empty_transcript_writers() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        for (reason, attempts, empty) in [
            ("hosted_transcribe_unreachable", 1, false),
            ("hosted_transcribe_unreachable", 1, true),
            ("server_not_ready", 3, false),
            ("no_port", 1000, false),
        ] {
            let temporary = tempfile::tempdir().unwrap();
            let facts = input(temporary.path());
            let original = fs::read(&facts.path).unwrap();
            let (jsonl, npz) = transcript_paths(&facts.path);
            let header = json!({
                "raw": "clip.wav", "_solstone_processing": {
                    "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": "failed", "reason_code": reason,
                    "attempts": attempts, "input_size": original.len()
                }
            });
            fs::write(&jsonl, format!("{header}\n")).unwrap();
            let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
            let observed = InputObservation::capture(&claims, &facts.path).unwrap();
            let replaces = super::automatic_retry_replaces_output(&jsonl);
            assert!(replaces);
            let _commit = observed.commit(&claims).unwrap();
            if empty {
                stt_zero_statements(&facts, replaces, None, None, None).unwrap();
            } else {
                write_recovered_speech(&facts, &jsonl, &npz, replaces);
            }
            assert_eq!(
                read_header(&jsonl)["_solstone_processing"]["state"],
                if empty { "empty" } else { "analyzed" }
            );
            if !empty {
                assert!(
                    fs::read_to_string(&jsonl)
                        .unwrap()
                        .contains("retained recovered speech")
                );
            }
            assert!(!super::automatic_retry_replaces_output(&jsonl));
            assert_eq!(fs::read(&facts.path).unwrap(), original);
        }
    }

    fn write_recovered_speech(facts: &InputFacts, jsonl: &Path, npz: &Path, redo: bool) {
        let speaker = crate::speakers::SpeakerAnalyzeResult {
            statements: vec![
                json!({"id":1,"start":0.0,"end":1.0,"text":"retained recovered speech"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ],
            embedding_payload: None,
            speaker_evidence: "none".into(),
            speaker_evidence_multi_fraction: 0.0,
            overlap_fraction: 0.0,
            statement_labels: None,
            turn_ranges: None,
            overlap_ranges: None,
        };
        super::write_full_transcript(super::FullTranscriptWrite {
            raw_path: &facts.path,
            jsonl_path: jsonl,
            npz_path: npz,
            base_time_us_of_day: 0,
            source: None,
            speaker_result: &speaker,
            backend: Some("confidential"),
            model: Some("fixture"),
            device: Some("remote"),
            compute_type: None,
            observer: None,
            vad_result: None,
            segment_meta: None,
            overlap_detector: None,
            speaker_evidence_version: "windowed-slots-v1",
            processing: &{
                let mut processing = crate::processing::analyzed_record(facts.input_size);
                merge_record_extra(&mut processing, &facts.record_extra);
                processing
            },
            sound_tags: None,
            sound_tag_status: None,
            speaker_analysis_producer: None,
            redo,
        })
        .unwrap();
    }

    /// Retrying our own failed record used to take that record's header as if
    /// it were another program's note, nesting one level per retry until the
    /// record was too long to read. A retry now only carries forward what the
    /// record already kept.
    #[test]
    fn a_retry_keeps_a_replaced_note_once_and_adds_none_of_its_own() {
        use solstone_core_processing_record::vocab;
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        let bridge =
            json!({"raw": "clip.wav", "model": "bridge", "transcript_status": "not_emitted"});
        let failed = |kept: Option<&Value>| {
            let mut record = json!({
                "schema": vocab::SCHEMA,
                "state": vocab::STATE_FAILED,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "reason_code": "server_not_ready",
                "attempts": 1,
            });
            if let Some(kept) = kept {
                record[super::REPLACED_SIDECAR_KEY] = kept.clone();
            }
            format!(
                "{}\n",
                json!({"raw": "clip.wav", "_solstone_processing": record})
            )
        };
        // Retry `cycles` times after a failure that never exhausts, ending in
        // speech, and return each failed header's length and the last record.
        let retry = |start: String, cycles: usize| {
            let temporary = tempfile::tempdir().unwrap();
            let (jsonl, npz) = transcript_paths(&temporary.path().join("clip.wav"));
            fs::write(&jsonl, start).unwrap();
            let mut lengths = Vec::new();
            for cycle in 0..=cycles {
                let mut facts = input(temporary.path());
                let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
                let observed = InputObservation::capture(&claims, &facts.path).unwrap();
                let replaces = super::automatic_retry_replaces_output(&jsonl);
                assert!(replaces, "cycle {cycle}");
                super::keep_replaced_sidecar(&mut facts, &jsonl, replaces);
                let _commit = observed.commit(&claims).unwrap();
                if cycle < cycles {
                    let processing = json!({
                        "schema": vocab::SCHEMA,
                        "state": vocab::STATE_FAILED,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "reason_code": "server_not_ready",
                    });
                    write_failed_record(&facts, replaces, processing, None).unwrap();
                    let header = fs::read_to_string(&jsonl).unwrap();
                    lengths.push(header.lines().next().unwrap().len());
                } else {
                    write_recovered_speech(&facts, &jsonl, &npz, replaces);
                }
            }
            (lengths, read_header(&jsonl)["_solstone_processing"].clone())
        };

        // Our own failure, retried: no key appears, and the record stays one size
        // apart from its attempt count.
        let (lengths, record) = retry(failed(None), 5);
        assert!(
            record.get(super::REPLACED_SIDECAR_KEY).is_none(),
            "{record}"
        );
        assert!(
            lengths.windows(2).all(|pair| pair[1] <= pair[0] + 1),
            "{lengths:?}"
        );

        // A note replaced by a failure, then retried to speech: the note's header
        // is kept as it was, once.
        let (lengths, record) = retry(failed(Some(&bridge)), 3);
        assert_eq!(record["state"], "analyzed");
        assert_eq!(record[super::REPLACED_SIDECAR_KEY], bridge);
        assert!(
            lengths.windows(2).all(|pair| pair[1] <= pair[0] + 1),
            "{lengths:?}"
        );

        // A note too long to keep inside a readable record is replaced, not kept.
        let temporary = tempfile::tempdir().unwrap();
        let mut facts = input(temporary.path());
        let (jsonl, _) = transcript_paths(&facts.path);
        let long = json!({"raw": "clip.wav", "detail": "x".repeat(9 * 1024)});
        fs::write(&jsonl, format!("{long}\n")).unwrap();
        assert!(super::automatic_retry_replaces_output(&jsonl));
        super::keep_replaced_sidecar(&mut facts, &jsonl, true);
        assert!(!facts.record_extra.contains_key(super::REPLACED_SIDECAR_KEY));
    }

    /// A recording that arrives beside a sidecar another program wrote, with
    /// no speech in it, is transcribed and the transcript takes the sidecar's
    /// place. A sidecar that holds speech is kept as it is.
    #[test]
    fn a_recordless_sidecar_with_no_speech_is_replaced_by_the_transcript() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        let bridge = concat!(
            r#"{"raw":"clip.wav","backend":"bridge","model":"bridge-raw-audio","transcript_status":"not_emitted"}"#,
            "\n"
        );
        let bridge_header: Value = serde_json::from_str(bridge.trim()).unwrap();
        for outcome in ["analyzed", "empty", "failed"] {
            let temporary = tempfile::tempdir().unwrap();
            let mut facts = input(temporary.path());
            let original = fs::read(&facts.path).unwrap();
            let (jsonl, npz) = transcript_paths(&facts.path);
            assert!(!super::automatic_retry_replaces_output(&jsonl));
            fs::write(&jsonl, bridge).unwrap();
            assert!(!crate::args::should_skip_process_one_processed(
                &facts.path,
                false,
                None,
                None
            ));
            let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
            let observed = InputObservation::capture(&claims, &facts.path).unwrap();
            let replaces = super::automatic_retry_replaces_output(&jsonl);
            assert!(replaces);
            super::keep_replaced_sidecar(&mut facts, &jsonl, replaces);
            let _commit = observed.commit(&claims).unwrap();
            match outcome {
                "analyzed" => write_recovered_speech(&facts, &jsonl, &npz, replaces),
                "empty" => {
                    stt_zero_statements(&facts, replaces, None, None, None).unwrap();
                }
                _ => {
                    let error = AudioError::CorruptInput {
                        path: facts.path.clone(),
                        detail: "invalid data".to_owned(),
                        errno: None,
                    };
                    decode_failure(&facts, replaces, &error, None).unwrap();
                }
            }
            let record = &read_header(&jsonl)["_solstone_processing"];
            assert_eq!(record["state"], outcome);
            // Whatever the outcome, the sidecar's header is kept as it was.
            assert_eq!(
                record[super::REPLACED_SIDECAR_KEY],
                bridge_header,
                "{outcome}"
            );
            assert!(!super::automatic_retry_replaces_output(&jsonl));
            assert!(crate::args::should_skip_process_one_processed(
                &facts.path,
                false,
                None,
                None
            ));
            assert_eq!(fs::read(&facts.path).unwrap(), original);
        }

        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl, _) = transcript_paths(&facts.path);
        let kept = [
            concat!(
                r#"{"raw":"clip.wav","model":"bridge"}"#,
                "\n",
                r#"{"start":"00:00:00","text":"their words"}"#,
                "\n"
            ),
            // Their speech starts after a row that holds none.
            concat!(
                r#"{"raw":"clip.wav","model":"bridge"}"#,
                "\n",
                r#"{"topics":"meeting"}"#,
                "\n",
                r#"{"start":"00:00:00","text":"their words"}"#,
                "\n"
            ),
        ];
        for theirs in kept {
            fs::write(&jsonl, theirs).unwrap();
            assert!(!super::automatic_retry_replaces_output(&jsonl), "{theirs}");
            assert!(crate::args::should_skip_process_one_processed(
                &facts.path,
                false,
                None,
                None
            ));
            assert_eq!(fs::read_to_string(&jsonl).unwrap(), theirs);
        }
    }

    #[test]
    fn parakeet_availability_failure_after_three_attempts_remains_ordinary_work() {
        for reason in ["server_not_ready", "no_port"] {
            let temporary = tempfile::tempdir().unwrap();
            let facts = input(temporary.path());
            let original = fs::read(&facts.path).unwrap();
            let output = facts.path.with_extension("jsonl");
            let old = json!({"raw":"clip.wav","_solstone_processing":{
                "schema":vocab::SCHEMA,"handler":"transcribe","state":"failed",
                "reason_code":reason,"attempts":3,"input_size":original.len()
            }});
            fs::write(&output, format!("{old}\n")).unwrap();
            let replaces = super::automatic_retry_replaces_output(&output);
            assert!(replaces);
            assert!(!crate::args::should_skip_process_one_processed(
                &facts.path,
                false,
                None,
                None
            ));
            let error = TranscribeError::ParakeetCppDeferred {
                reason: reason.into(),
                detail: "provider is still warming".into(),
            };
            assert_eq!(
                super::backend_failure(&facts, replaces, &error, None).unwrap(),
                TerminalOutcome::Failed
            );
            let record = read_header(&output)["_solstone_processing"].clone();
            assert_eq!(record["attempts"], 4);
            assert_eq!(record["reason_code"], reason);
            assert_eq!(record["state"], "failed");
            assert!(!is_failure_exhausted(&record));
            assert_eq!(
                evaluate_terminal_proof(Some(&record), "transcribe", facts.input_size),
                TerminalProofOutcome::Refused
            );
            assert!(!crate::args::should_skip_process_one_processed(
                &facts.path,
                false,
                None,
                None
            ));
            assert_eq!(fs::read(&facts.path).unwrap(), original);
        }
    }

    #[cfg(all(feature = "full-tests", feature = "embedded", unix))]
    #[test]
    fn deferred_provider_outcomes_keep_reason_and_existing_attempt_bound() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let original = fs::read(&facts.path).unwrap();
        let error = crate::TranscribeError::ConfidentialDeferred {
            reason: "local_endpoint_unreachable".into(),
            detail: "fixture connection interrupted".into(),
        };
        for attempt in 1..=3 {
            assert_eq!(
                super::backend_failure(&facts, false, &error, None).unwrap(),
                TerminalOutcome::Failed
            );
            let record =
                read_header(&facts.path.with_extension("jsonl"))["_solstone_processing"].clone();
            assert_eq!(record["attempts"], attempt);
            assert_eq!(record["reason_code"], "local_endpoint_unreachable");
            assert_eq!(record["error"], error.to_string());
            assert_eq!(
                crate::embedded::embedded_retryable_failure(&facts.path),
                attempt < 3
            );
        }
        assert_eq!(fs::read(&facts.path).unwrap(), original);
    }

    #[cfg(all(feature = "full-tests", feature = "embedded", unix))]
    #[test]
    fn corrected_provider_terminal_stays_skipped_after_retryable_failure() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let error = crate::TranscribeError::ConfidentialDeferred {
            reason: "local_endpoint_unreachable".into(),
            detail: "fixture connection interrupted".into(),
        };
        super::backend_failure(&facts, false, &error, None).unwrap();
        assert!(crate::embedded::embedded_retryable_failure(&facts.path));
        stt_zero_statements(&facts, true, None, None, None).unwrap();
        assert!(!crate::embedded::embedded_retryable_failure(&facts.path));
        assert!(crate::args::should_skip_process_one_processed(
            &facts.path,
            false,
            None,
            None
        ));
    }

    #[test]
    fn ac7_decode_failure_attempts_monotonic_clamped_increment() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);
        let error = AudioError::CorruptInput {
            path: facts.path.clone(),
            detail: "eio".to_owned(),
            errno: Some(5),
        };

        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["attempts"], 1);

        fs::write(
            &jsonl_path,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":null}}\n",
        )
        .unwrap();
        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["attempts"], 1);

        fs::write(
            &jsonl_path,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":-1}}\n",
        )
        .unwrap();
        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["attempts"], 1);

        fs::write(
            &jsonl_path,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":1}}\n",
        )
        .unwrap();
        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["attempts"], 2);

        fs::write(
            &jsonl_path,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":2}}\n",
        )
        .unwrap();
        assert_eq!(
            decode_failure(&facts, false, &error, None).unwrap(),
            TerminalOutcome::Failed
        );
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["attempts"], 3);
    }

    #[test]
    fn ac8_decode_failure_writes_errno_for_transient_error() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);
        let error = AudioError::CorruptInput {
            path: facts.path.clone(),
            detail: "eio".to_owned(),
            errno: Some(5),
        };

        decode_failure(&facts, false, &error, None).unwrap();
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["errno"], 5);
        assert_eq!(record["reason_code"], vocab::REASON_DECODE_TRANSIENT);
        assert!(!is_failure_exhausted(&record));
    }

    #[test]
    fn ac10_no_audio_stream_writes_reason_and_is_immediately_exhausted() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);
        let error = AudioError::NoAudioStream {
            path: facts.path.clone(),
        };

        decode_failure(&facts, false, &error, None).unwrap();
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();
        assert_eq!(record["state"], vocab::STATE_FAILED);
        assert_eq!(record["reason_code"], vocab::REASON_NO_AUDIO_STREAM);
        assert_eq!(record["attempts"], 1);
        assert!(record.get("errno").is_none());
        assert!(is_failure_exhausted(&record));
    }

    #[test]
    fn orphan_npz_is_removed_before_terminal_write() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (_, npz_path) = transcript_paths(&facts.path);
        fs::write(&npz_path, b"orphan").unwrap();

        assert_eq!(
            vad_no_speech(&facts, false, None, None, None).unwrap(),
            TerminalOutcome::Preserved
        );
        assert!(!npz_path.exists());
    }

    #[test]
    fn orphan_npz_removal_failure_stops_write_and_preserves_input() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, npz_path) = transcript_paths(&facts.path);
        fs::write(&npz_path, b"orphan").unwrap();
        let orphan_path = npz_path.clone();

        let error = vad_no_speech_with(
            &facts,
            false,
            None,
            None,
            None,
            |_| panic!("writer must not run after orphan removal failure"),
            move |_, _| {
                Err(TranscribeError::OrphanNpzRemove {
                    path: orphan_path,
                    detail: "injected removal failure".into(),
                })
            },
        )
        .unwrap_err();

        assert_eq!(error.exit_code(), 75);
        assert!(facts.path.exists());
        assert!(!jsonl_path.exists());
        assert!(npz_path.exists());
    }

    #[test]
    fn terminal_record_omits_attempts_and_has_parseable_attempted_at() {
        let temporary = tempfile::tempdir().unwrap();
        let facts = input(temporary.path());
        let (jsonl_path, _) = transcript_paths(&facts.path);

        vad_no_speech(&facts, false, None, None, None).unwrap();
        let record = read_header(&jsonl_path)["_solstone_processing"].clone();

        assert!(record.get("attempts").is_none());
        solstone_core_time::parse_rfc3339(
            record["attempted_at"]
                .as_str()
                .expect("attempted_at must be a string"),
        )
        .expect("attempted_at must be RFC 3339");
    }

    #[test]
    fn confidential_egress_gate_prevents_backend_dispatch() {
        let config = solstone_core_journal_config::JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(
                serde_json::json!({
                    "services": {"confidential": {}},
                    "providers": {"local": {"credential": "present"}},
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
        };
        let mut dispatched = false;
        let error = super::dispatch_after_egress_gate(&config, "remote", || {
            dispatched = true;
            Ok::<_, TranscribeError>(())
        })
        .unwrap_err();
        assert_eq!(error.exit_code(), 69);
        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("an unknown backend on an active confidential lane must defer");
        };
        assert_eq!(reason, "confidential_egress_blocked");
        assert!(!dispatched);
    }

    #[test]
    fn confidential_duration_cap_prevents_backend_dispatch() {
        let mut dispatched = false;
        // Oversized by BYTES now, which is the shim's actual contract.
        let error = super::dispatch_confidential_with_cap(usize::MAX / 4, 99_999.0, || {
            dispatched = true;
            Ok::<_, TranscribeError>(())
        })
        .unwrap_err();

        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("duration cap must defer");
        };
        assert_eq!(reason, "confidential_audio_too_long");
        assert!(!dispatched);
    }

    /// The confidential guard must mirror the shim's REAL contract: request bytes.
    ///
    /// `asr_shim.py` bounds a request at `MAX_REQUEST_BYTES = 11 MiB` and has no
    /// duration limit at all. The client mirrored that as a flat 300 s cap, which
    /// refused 301-305 s recordings the server would have accepted -- 60 of them on
    /// one owner's journal, every one comfortably inside the byte budget.
    #[test]
    fn the_confidential_guard_uses_the_shims_byte_budget() {
        let sample_rate = f64::from(solstone_core_observe_audio::SAMPLE_RATE);
        // A 302s recording is what was being refused; it must now dispatch.
        let samples_302s = (302.0 * sample_rate) as usize;
        let mut dispatched = false;
        super::dispatch_confidential_with_cap(samples_302s, 302.0, || {
            dispatched = true;
            Ok::<_, TranscribeError>(())
        })
        .expect("a 302s recording fits the 11 MiB budget");
        assert!(dispatched, "302s must reach the backend");

        // 🔒 Negative twin: genuinely oversized audio is still refused. That owner's
        // journal holds a 5626s segment, which is far past the budget.
        let samples_5626s = (5626.0 * sample_rate) as usize;
        let error = super::dispatch_confidential_with_cap(samples_5626s, 5626.0, || {
            Ok::<_, TranscribeError>(())
        })
        .unwrap_err();
        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("an oversized request must defer");
        };
        assert_eq!(reason, "confidential_audio_too_long");

        // The boundary itself is the shim's, not a duration.
        assert!(super::super::backend::confidential::confidential_request_fits(0));
        assert!(!super::super::backend::confidential::confidential_request_fits(usize::MAX / 4));
    }

    #[test]
    fn disabled_confidential_lane_prevents_backend_dispatch() {
        let config = solstone_core_journal_config::JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(
                serde_json::json!({
                    "services": {"confidential": {}},
                    "transcribe": {"confidential_audio": false},
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
        };
        let mut dispatched = false;
        let error = super::dispatch_after_egress_gate(&config, "confidential", || {
            dispatched = true;
            Ok::<_, TranscribeError>(())
        })
        .unwrap_err();

        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("disabled confidential lane must defer");
        };
        assert_eq!(reason, "confidential_audio_disabled");
        assert!(!dispatched);
    }

    #[test]
    fn inactive_confidential_lane_prevents_backend_dispatch() {
        let config = solstone_core_journal_config::JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(serde_json::Map::new()),
        };
        let mut dispatched = false;
        let error = super::dispatch_after_egress_gate(&config, "confidential", || {
            dispatched = true;
            Ok::<_, TranscribeError>(())
        })
        .unwrap_err();

        let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
            panic!("inactive confidential lane must defer");
        };
        assert_eq!(reason, "confidential_lane_inactive");
        assert!(!dispatched);
    }

    #[test]
    fn unknown_backend_returns_not_implemented_before_dispatch() {
        let active_config = solstone_core_journal_config::JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(
                serde_json::json!({
                    "services": {"confidential": {"device": "abc"}},
                    "providers": {"local": {"endpoint_url": "https://endpoint", "served_model_id": "served", "credential": "secret"}},
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
        };
        let empty_config = solstone_core_journal_config::JournalConfigRead {
            present: true,
            sha256: None,
            config: Some(serde_json::Map::new()),
        };
        let store = solstone_core_spp_ratls::AttestationStateStore::new();
        let dummy_journal = Path::new("/dummy/journal");

        for config in [&active_config, &empty_config] {
            let error = super::dispatch_backend(
                solstone_core_cli_copy::ENGLISH,
                config,
                dummy_journal,
                "remote",
                &[],
                &store,
                #[cfg(all(feature = "embedded", unix))]
                None,
            )
            .unwrap_err();
            match error {
                TranscribeError::BackendNotImplemented { backend } => {
                    assert_eq!(backend, "remote");
                }
                other => panic!("expected BackendNotImplemented, got {other:?}"),
            }
        }
    }

    #[test]
    fn parakeet_cpp_routing_covers_linux_macos_and_windows_in_one_host_test() {
        assert!(super::uses_parakeet_cpp_for("linux", "parakeet-cpp"));
        assert!(super::uses_parakeet_cpp_for("linux", "parakeet"));
        // `std::env::consts::OS` is "macos" on a Mac, never "darwin".
        assert!(!super::uses_parakeet_cpp_for("macos", "parakeet"));
        assert!(super::uses_parakeet_cpp_for("macos", "parakeet-cpp"));
        assert!(!super::uses_parakeet_cpp_for("linux", "confidential"));
        assert!(super::uses_parakeet_cpp_for("windows", "parakeet"));
        assert!(super::uses_parakeet_cpp_for("windows", "parakeet-cpp"));
        assert!(!super::uses_parakeet_cpp_for("windows", "confidential"));
    }

    #[test]
    fn backend_errors_emit_once_with_known_fields_only() {
        let temporary = tempfile::tempdir().unwrap();
        let segment = temporary.path().join("chronicle/20260810/audio/120000_60");
        fs::create_dir_all(&segment).unwrap();
        let audio = segment.join("clip.wav");
        fs::write(&audio, b"audio").unwrap();
        let timings = Timings::default();
        let vad = VadResult {
            duration_s: 1.0,
            speech_duration_s: 1.0,
            has_speech: true,
            speech_segments: vec![(0.0, 1.0)],
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };
        let resolution = TranscribeError::SttSurface {
            available_bytes: None,
            floor_bytes: None,
        };
        let coreml = TranscribeError::ParakeetCoremlDeferred {
            reason: "coreml_helper_missing".to_owned(),
            detail: "test".into(),
        };
        let confidential_err = TranscribeError::ConfidentialDeferred {
            reason: "attestation_failed".to_owned(),
            detail: "the confidential attestation channel is not ready".into(),
        };

        let context = || BackendErrorContext {
            audio_path: &audio,
            journal_path: temporary.path(),
            audio_seconds: 1.0,
            reduced_seconds: None,
            timings: &timings,
            vad: &vad,
        };
        emit_backend_error(context(), &resolution, None);
        emit_backend_error(context(), &coreml, Some("parakeet"));
        emit_backend_error(context(), &confidential_err, Some("confidential"));

        let events: Vec<Value> = fs::read_to_string(segment.join("events.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0]["outcome"], "failed");
        assert_eq!(events[0]["reason"], "stt_surface");
        assert!(events[0].get("backend").is_none());
        assert!(events[0].get("device").is_none());
        assert!(events[0].get("model").is_none());
        assert_eq!(events[1]["outcome"], "deferred");
        assert_eq!(events[1]["reason"], "coreml_helper_missing");
        assert_eq!(events[1]["backend"], "parakeet");
        assert!(events[1].get("device").is_none());
        assert!(events[1].get("model").is_none());
        assert_eq!(events[2]["outcome"], "deferred");
        assert_eq!(events[2]["reason"], "attestation_failed");
        assert_eq!(events[2]["backend"], "confidential");
        assert!(events[2].get("device").is_none());
        assert!(events[2].get("model").is_none());
        assert!(
            !temporary.path().join(super::STT_MEMORY_HOLD_REL).exists(),
            "unsupported SttSurface without available < floor must not write memory hold"
        );

        // SttSurface with available < floor writes the memory hold, and a
        // subsequent Transcribed outcome clears it cleanly.
        const GIB: u64 = 1024 * 1024 * 1024;
        let mem_hold = TranscribeError::SttSurface {
            available_bytes: Some(3 * GIB),
            floor_bytes: Some(4 * GIB),
        };
        emit_backend_error(context(), &mem_hold, None);
        let hold_bytes = fs::read(temporary.path().join(super::STT_MEMORY_HOLD_REL))
            .expect("memory-wait deferral writes health/stt-memory-hold.json");
        let hold_json: Value = serde_json::from_slice(&hold_bytes).unwrap();
        assert_eq!(hold_json["available_bytes"], 3 * GIB);
        assert_eq!(hold_json["floor_bytes"], 4 * GIB);
        assert!(hold_json["updated_at"].is_string());

        super::emit_event(
            &audio,
            temporary.path(),
            super::TranscribedOutcome::Transcribed,
            None,
            None,
            None,
            Some("parakeet-cpp"),
            Some("cpu"),
            Some("parakeet"),
            Some(1.0),
            None,
            Some(50),
            &timings,
            Some(&vad),
        );
        assert!(
            !temporary.path().join(super::STT_MEMORY_HOLD_REL).exists(),
            "successful transcription clears health/stt-memory-hold.json"
        );
    }

    fn read_header(path: &Path) -> Value {
        let contents = fs::read_to_string(path).expect("terminal JSONL must be readable");
        serde_json::from_str(contents.lines().next().expect("JSONL must contain header"))
            .expect("header must be JSON")
    }

    fn setup_retry_fixture(
        root: &Path,
        segment_name: &str,
        file_name: &str,
        attempts: u64,
        reason_code: &str,
    ) -> (
        InputFacts,
        PathBuf,
        solstone_core_system::work_retry::RetryContext,
        solstone_core_system::work_retry::Unit,
        String,
    ) {
        use solstone_core_system::work_retry::{self, RetryContext, raw};
        let segment = root
            .join("chronicle")
            .join("20260101")
            .join("desktop")
            .join(segment_name);
        fs::create_dir_all(&segment).unwrap();
        let audio = segment.join(file_name);
        fs::write(&audio, b"owner-media-content").unwrap();
        let facts = capture_input_facts(&audio).unwrap();
        let (jsonl, _) = transcript_paths(&facts.path);
        let raw_name = facts.path.file_name().unwrap().to_str().unwrap();
        let header = json!({
            "raw": raw_name,
            "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "state": "failed",
                "handler": "transcribe",
                "reason_code": reason_code,
                "attempts": attempts,
            }
        });
        fs::write(&jsonl, format!("{header}\n")).unwrap();
        let evidence = raw::inspect_output(root, &jsonl).unwrap().unwrap();
        raw::observe(root, &evidence).unwrap();
        work_retry::request(root, &evidence.unit).unwrap();
        let id = evidence.unit.id().unwrap();
        let attempt = work_retry::read(root, &id)
            .unwrap()
            .unwrap()
            .permission(&evidence.input, &[])
            .unwrap();
        let context = RetryContext {
            unit_id: id,
            attempt,
        };
        (facts, jsonl, context, evidence.unit, evidence.input)
    }

    #[test]
    fn retry_context_consumed_once_under_claim() {
        use solstone_core_segment::output_attempt::OutputClaims;
        use solstone_core_system::work_retry::raw;
        let root = tempfile::tempdir().unwrap();
        let (_facts, jsonl, context, _, _) =
            setup_retry_fixture(root.path(), "120000_300", "clip.wav", 3, "analysis_failed");
        let _claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
        let consumed = raw::consume_context(root.path(), &jsonl, "transcribe", &context).unwrap();
        assert_eq!(consumed, Some(context.attempt.clone()));

        let second = raw::consume_context(root.path(), &jsonl, "transcribe", &context);
        assert!(second.is_err());
    }

    #[test]
    fn retry_context_sibling_unit_unauthorized() {
        use solstone_core_segment::output_attempt::OutputClaims;
        use solstone_core_system::work_retry::{self, raw};
        let root = tempfile::tempdir().unwrap();
        let (_facts_a, _jsonl_a, context_a, _, input_a) = setup_retry_fixture(
            root.path(),
            "120000_300",
            "clip_a.wav",
            3,
            "analysis_failed",
        );
        let (_facts_b, jsonl_b, _context_b, _, _) = setup_retry_fixture(
            root.path(),
            "120000_300",
            "clip_b.wav",
            3,
            "analysis_failed",
        );

        let _claims = OutputClaims::acquire([jsonl_b.clone()], Default::default()).unwrap();
        let consumed =
            raw::consume_context(root.path(), &jsonl_b, "transcribe", &context_a).unwrap();
        assert_eq!(consumed, None);

        let record_a = work_retry::read(root.path(), &context_a.unit_id)
            .unwrap()
            .unwrap();
        assert!(record_a.permission(&input_a, &[]).is_some());
        assert_eq!(record_a.attempt, None);
    }

    #[test]
    fn retry_context_success_stamps_and_finishes() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        use solstone_core_system::work_retry::{self, raw};
        let root = tempfile::tempdir().unwrap();
        let (facts, jsonl, context, unit, _) =
            setup_retry_fixture(root.path(), "120000_300", "clip.wav", 3, "analysis_failed");
        let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
        let _input = InputObservation::capture(&claims, &facts.path).unwrap();
        let consumed = raw::consume_context(root.path(), &jsonl, "transcribe", &context).unwrap();
        assert_eq!(consumed, Some(context.attempt.clone()));

        let (_, npz) = transcript_paths(&facts.path);
        let result = crate::speakers::SpeakerAnalyzeResult {
            statements: vec![
                json!({"id":1,"start":0.0,"end":1.0,"text":"recovered words"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ],
            embedding_payload: None,
            speaker_evidence: "none".into(),
            speaker_evidence_multi_fraction: 0.0,
            overlap_fraction: 0.0,
            statement_labels: None,
            turn_ranges: None,
            overlap_ranges: None,
        };
        let mut processing = crate::processing::analyzed_record(facts.input_size);
        raw::stamp_attempt_from(&mut processing, &context.attempt).unwrap();
        super::write_full_transcript(super::FullTranscriptWrite {
            raw_path: &facts.path,
            jsonl_path: &jsonl,
            npz_path: &npz,
            base_time_us_of_day: 0,
            source: None,
            speaker_result: &result,
            backend: Some("parakeet-cpp"),
            model: Some("parakeet"),
            device: Some("cpu"),
            compute_type: None,
            observer: None,
            vad_result: None,
            segment_meta: None,
            overlap_detector: None,
            speaker_evidence_version: "windowed-slots-v1",
            processing: &processing,
            sound_tags: None,
            sound_tag_status: None,
            speaker_analysis_producer: None,
            redo: true,
        })
        .unwrap();

        raw::finish_output(root.path(), &unit, &context.attempt).unwrap();
        assert!(
            !work_retry::read(root.path(), &context.unit_id)
                .unwrap()
                .unwrap()
                .held
        );
        let header = read_header(&jsonl);
        assert_eq!(header["_solstone_processing"]["state"], "analyzed");
        assert_eq!(
            header["_solstone_processing"]["retry_attempt"]["cause"],
            context.attempt.cause
        );
    }

    #[test]
    fn retry_context_terminal_failure_stamps_and_finishes() {
        use solstone_core_segment::output_attempt::{InputObservation, OutputClaims};
        use solstone_core_system::work_retry::raw;
        let root = tempfile::tempdir().unwrap();
        let (facts, jsonl, context, unit, _) = setup_retry_fixture(
            root.path(),
            "120000_300",
            "clip.wav",
            3,
            vocab::REASON_DECODE_TRANSIENT,
        );
        let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
        let _input = InputObservation::capture(&claims, &facts.path).unwrap();
        let consumed = raw::consume_context(root.path(), &jsonl, "transcribe", &context).unwrap();
        assert_eq!(consumed, Some(context.attempt.clone()));

        let error = AudioError::CorruptInput {
            path: facts.path.clone(),
            detail: "eio".into(),
            errno: Some(5),
        };
        assert!(error.is_transient_decode());
        let terminal = decode_failure(&facts, true, &error, Some(&context.attempt)).unwrap();
        assert_eq!(terminal, TerminalOutcome::Failed);

        raw::finish_output(root.path(), &unit, &context.attempt).unwrap();
        let header = read_header(&jsonl);
        assert_eq!(header["_solstone_processing"]["state"], "failed");
        assert_eq!(
            header["_solstone_processing"]["reason_code"],
            vocab::REASON_DECODE_TRANSIENT
        );
        assert_eq!(
            header["_solstone_processing"]["retry_attempt"]["cause"],
            context.attempt.cause
        );
    }

    #[cfg(all(feature = "embedded", unix))]
    #[test]
    fn retry_context_decode_failure_publishes_and_settles_its_attempt() {
        use solstone_core_journal_config::JournalConfigRead;
        use solstone_core_segment::output_attempt::OutputClaims;
        use solstone_core_spp_ratls::AttestationStateStore;
        use solstone_core_system::work_retry::{self, RetryContext, raw};

        let root = tempfile::TempDir::new_in("/var/tmp").unwrap();
        let segment = root
            .path()
            .join("chronicle")
            .join("20260101")
            .join("desktop")
            .join("120000_300");
        fs::create_dir_all(&segment).unwrap();
        let audio = segment.join("sparse.wav");
        let file = std::fs::File::create(&audio).unwrap();
        file.set_len(17 * 1024 * 1024).unwrap();
        let (jsonl, _) = transcript_paths(&audio);
        let raw_name = audio.file_name().unwrap().to_str().unwrap();
        let header = json!({
            "raw": raw_name,
            "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "state": "failed",
                "handler": "transcribe",
                "reason_code": "analysis_failed",
                "attempts": 3,
            }
        });
        fs::write(&jsonl, format!("{header}\n")).unwrap();
        let evidence = raw::inspect_output(root.path(), &jsonl).unwrap().unwrap();
        raw::observe(root.path(), &evidence).unwrap();
        work_retry::request(root.path(), &evidence.unit).unwrap();
        let id = evidence.unit.id().unwrap();
        let attempt = work_retry::read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission(&evidence.input, &[])
            .unwrap();
        let context = RetryContext {
            unit_id: id,
            attempt,
        };

        struct StubAsr;
        impl crate::embedded::EmbeddedAsr for StubAsr {
            fn transcribe(&self, _samples: &[f32]) -> Result<Value, String> {
                panic!("stub asr must not run");
            }
            fn model_info(&self) -> crate::embedded::EmbeddedModelInfo {
                crate::embedded::EmbeddedModelInfo {
                    backend: "embedded".into(),
                    model: "stub".into(),
                    device: "cpu".into(),
                    compute_type: "float32".into(),
                }
            }
        }
        let stub_asr = StubAsr;
        let cancel_fn = || false;
        let embedded = crate::embedded::EmbeddedContext {
            observation: None,
            owner_original_deleted: &|| {},
            models: root.path(),
            scratch: root.path(),
            asr: &stub_asr,
            cancel: &cancel_fn,
            service_io: &|_| {},
        };
        let config = JournalConfigRead {
            present: false,
            sha256: None,
            config: None,
        };
        let attestation_state = AttestationStateStore::new();

        let outcome = super::process_one_with(
            &audio,
            root.path(),
            false,
            None,
            &config,
            &attestation_state,
            Some(&embedded),
            Some(&context),
        )
        .unwrap();
        assert_eq!(outcome, super::ProcessOutcome::Failed);

        let header = read_header(&jsonl);
        let reason = header["_solstone_processing"]["reason_code"]
            .as_str()
            .expect("decode failure records a reason");
        assert!(
            reason == vocab::REASON_CORRUPT_INPUT || reason == vocab::REASON_NO_AUDIO_STREAM,
            "{reason}"
        );
        assert_ne!(reason, "embedded-input-budget");
        assert!(solstone_core_processing_record::is_failure_exhausted(
            &header["_solstone_processing"]
        ));
        assert_eq!(std::fs::metadata(&audio).unwrap().len(), 17 * 1024 * 1024);
        assert!(!audio.with_extension("npz").exists());

        let record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(record.consumed.contains(&context.attempt.cause));
        assert_eq!(record.attempt, None);
        assert_eq!(record.reason, reason);
        assert!(record.held);
        assert_eq!(
            header["_solstone_processing"]["retry_attempt"]["cause"],
            context.attempt.cause
        );

        assert!(raw::finish_output(root.path(), &evidence.unit, &context.attempt).is_err());

        // A second pass does not consume again:
        let second = super::process_one_with(
            &audio,
            root.path(),
            false,
            None,
            &config,
            &attestation_state,
            Some(&embedded),
            Some(&context),
        );
        assert_eq!(second.unwrap(), super::ProcessOutcome::Skipped);

        let claims = OutputClaims::acquire([jsonl.clone()], Default::default()).unwrap();
        assert!(raw::consume_context(root.path(), &jsonl, "transcribe", &context).is_err());
        drop(claims);
    }

    #[cfg(all(feature = "embedded", unix))]
    fn panicking_embedded<'a>(
        root: &'a Path,
        asr: &'a dyn crate::embedded::EmbeddedAsr,
        cancel: &'a dyn Fn() -> bool,
    ) -> (
        crate::embedded::EmbeddedContext<'a>,
        solstone_core_journal_config::JournalConfigRead,
        solstone_core_spp_ratls::AttestationStateStore,
    ) {
        fn ignore_deleted() {}
        fn ignore_service_io(_: crate::ConfidentialIoPhase) {}
        let embedded = crate::embedded::EmbeddedContext {
            observation: None,
            owner_original_deleted: &ignore_deleted,
            models: root,
            scratch: root,
            asr,
            cancel,
            service_io: &ignore_service_io,
        };
        let config = solstone_core_journal_config::JournalConfigRead {
            present: false,
            sha256: None,
            config: None,
        };
        let attestation = solstone_core_spp_ratls::AttestationStateStore::new();
        (embedded, config, attestation)
    }

    #[cfg(all(feature = "embedded", unix))]
    struct PanicAsr;

    #[cfg(all(feature = "embedded", unix))]
    impl crate::embedded::EmbeddedAsr for PanicAsr {
        fn transcribe(&self, _samples: &[f32]) -> Result<serde_json::Value, String> {
            panic!("held retry must not run inference");
        }
        fn model_info(&self) -> crate::embedded::EmbeddedModelInfo {
            crate::embedded::EmbeddedModelInfo {
                backend: "embedded".into(),
                model: "stub".into(),
                device: "cpu".into(),
                compute_type: "float32".into(),
            }
        }
    }

    #[cfg(all(feature = "embedded", unix))]
    fn consume_then_drop(
        root: &Path,
        jsonl: &Path,
        context: &solstone_core_system::work_retry::RetryContext,
    ) {
        use solstone_core_segment::output_attempt::OutputClaims;
        use solstone_core_system::work_retry::raw;
        let claims = OutputClaims::acquire([jsonl.to_path_buf()], Default::default()).unwrap();
        raw::consume_context(root, jsonl, "transcribe", context)
            .unwrap()
            .unwrap();
        drop(claims);
    }

    #[cfg(all(feature = "embedded", unix))]
    #[test]
    fn resume_declines_when_the_held_input_changes() {
        use solstone_core_system::work_retry;
        let root = tempfile::tempdir().unwrap();
        let (facts, jsonl, context, _, _) =
            setup_retry_fixture(root.path(), "120000_300", "clip.wav", 3, "analysis_failed");
        consume_then_drop(root.path(), &jsonl, &context);
        fs::write(&facts.path, b"replacement-bytes-B").unwrap();
        let asr = PanicAsr;
        let cancel = || false;
        let (embedded, config, attestation) = panicking_embedded(root.path(), &asr, &cancel);
        let error = super::process_one_with(
            &facts.path,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&context),
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("retry permission changed"),
            "{error}"
        );
        let header = read_header(&jsonl);
        assert_eq!(header["_solstone_processing"]["state"], "failed");
        let record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(record.held);
        assert_eq!(record.attempt.as_ref(), Some(&context.attempt));

        // The same bytes match classification, then change before admission.
        #[cfg(feature = "full-tests")]
        {
            fs::write(&facts.path, b"owner-media-content").unwrap();
            let path = facts.path.clone();
            super::set_before_input_capture(Some(Box::new(move || {
                fs::write(&path, b"interval-bytes-C").unwrap();
            })));
            let error = super::process_one_with(
                &facts.path,
                root.path(),
                false,
                None,
                &config,
                &attestation,
                Some(&embedded),
                Some(&context),
            )
            .unwrap_err();
            super::set_before_input_capture(None);
            assert!(
                error.to_string().contains("retry permission changed"),
                "{error}"
            );
            let header = read_header(&jsonl);
            assert_eq!(header["_solstone_processing"]["state"], "failed");
            let record = work_retry::read(root.path(), &context.unit_id)
                .unwrap()
                .unwrap();
            assert!(record.held);
            assert_eq!(record.attempt.as_ref(), Some(&context.attempt));
            assert_eq!(fs::read(&facts.path).unwrap(), b"interval-bytes-C");
        }
    }

    #[cfg(all(feature = "embedded", unix))]
    #[test]
    fn resume_declines_when_the_failure_reason_changes() {
        use solstone_core_system::work_retry;
        let root = tempfile::tempdir().unwrap();
        let (facts, jsonl, context, _, _) =
            setup_retry_fixture(root.path(), "120000_301", "clip.wav", 3, "analysis_failed");
        consume_then_drop(root.path(), &jsonl, &context);
        let mut header = read_header(&jsonl);
        header["_solstone_processing"]["reason_code"] = json!("backend_failed");
        assert_eq!(header["_solstone_processing"]["attempts"], 3);
        fs::write(&jsonl, format!("{header}\n")).unwrap();
        let asr = PanicAsr;
        let cancel = || false;
        let (embedded, config, attestation) = panicking_embedded(root.path(), &asr, &cancel);
        let error = super::process_one_with(
            &facts.path,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&context),
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("retry permission changed"),
            "{error}"
        );
        let published = read_header(&jsonl);
        assert_eq!(published["_solstone_processing"]["state"], "failed");
        assert_eq!(
            published["_solstone_processing"]["reason_code"],
            "backend_failed"
        );
        let record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(record.held);
        assert_eq!(record.attempt.as_ref(), Some(&context.attempt));
    }

    #[cfg(all(feature = "embedded", unix))]
    #[test]
    fn resume_reconciles_an_already_accepted_output_without_inference() {
        use solstone_core_system::work_retry;
        let root = tempfile::tempdir().unwrap();
        let (facts, jsonl, context, _, _) =
            setup_retry_fixture(root.path(), "120000_302", "clip.wav", 3, "analysis_failed");
        consume_then_drop(root.path(), &jsonl, &context);
        let raw_name = facts.path.file_name().unwrap().to_str().unwrap();
        let accepted = json!({
            "raw": raw_name,
            "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "state": "analyzed",
                "handler": "transcribe",
                "attempts": 3,
                "retry_attempt": serde_json::to_value(&context.attempt).unwrap(),
            }
        });
        let bytes = format!("{accepted}\n");
        fs::write(&jsonl, &bytes).unwrap();
        let asr = PanicAsr;
        let cancel = || false;
        let (embedded, config, attestation) = panicking_embedded(root.path(), &asr, &cancel);
        let outcome = super::process_one_with(
            &facts.path,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&context),
        )
        .unwrap();
        assert_eq!(outcome, super::ProcessOutcome::Skipped);
        assert_eq!(fs::read(&jsonl).unwrap(), bytes.as_bytes());
        let record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(!record.held);
        assert!(record.attempt.is_none());
    }

    #[cfg(all(feature = "embedded", unix, feature = "full-tests"))]
    #[test]
    fn stop_during_held_fingerprint_preserves_the_recording() {
        use std::cell::Cell;

        use solstone_core_system::work_retry::{self, RetryContext, raw};

        let root = tempfile::tempdir().unwrap();
        let segment = root
            .path()
            .join("chronicle")
            .join("20260101")
            .join("desktop")
            .join("120000_303");
        fs::create_dir_all(&segment).unwrap();
        let audio = segment.join("clip.wav");
        // One byte past a 64 KiB fingerprint chunk, so the second poll is mid-scan.
        let original = vec![0x5A_u8; 65_537];
        fs::write(&audio, &original).unwrap();
        let (jsonl, npz) = super::transcript_paths(&audio);
        let raw_name = audio.file_name().unwrap().to_str().unwrap();
        let header = json!({
            "raw": raw_name,
            "_solstone_processing": {
                "schema": vocab::SCHEMA,
                "state": "failed",
                "handler": "transcribe",
                "reason_code": "analysis_failed",
                "attempts": 3,
            }
        });
        let header_bytes = format!("{header}\n");
        fs::write(&jsonl, &header_bytes).unwrap();
        let evidence = raw::inspect_output(root.path(), &jsonl).unwrap().unwrap();
        raw::observe(root.path(), &evidence).unwrap();
        work_retry::request(root.path(), &evidence.unit).unwrap();
        let id = evidence.unit.id().unwrap();
        let attempt = work_retry::read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission(&evidence.input, &[])
            .unwrap();
        let context = RetryContext {
            unit_id: id,
            attempt,
        };
        consume_then_drop(root.path(), &jsonl, &context);
        let polls = Cell::new(0_usize);
        // Entry poll, three polls to finish the first fingerprint, one poll that
        // reads the second scan's first chunk, then Stop before the remainder.
        let cancel = || {
            let seen = polls.get();
            polls.set(seen + 1);
            seen >= 5
        };
        let asr = PanicAsr;
        super::reset_input_capture_reached();
        let (embedded, config, attestation) = panicking_embedded(root.path(), &asr, &cancel);
        let error = super::process_one_with(
            &audio,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&context),
        )
        .unwrap_err();
        assert!(matches!(error, TranscribeError::Cancelled), "{error}");
        // The seventh poll is the cancellation result mapped back to Stop.
        assert_eq!(
            polls.get(),
            7,
            "stop landed after one chunk of the second scan"
        );
        assert!(!super::input_capture_reached());
        assert_eq!(fs::read(&audio).unwrap(), original);
        assert_eq!(fs::read(&jsonl).unwrap(), header_bytes.as_bytes());
        assert!(!npz.exists());
        let record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(record.held);
        assert_eq!(record.attempt.as_ref(), Some(&context.attempt));
    }

    #[cfg(all(feature = "embedded", unix, feature = "full-tests"))]
    #[test]
    fn embedded_held_watch_stub_reenters_to_empty_while_damaged_audio_stays_held() {
        use solstone_core_system::work_retry;

        const WATCH_STUB: &[u8] = &[
            0x00, 0x00, 0x00, 0x1c, b'f', b't', b'y', b'p', b'M', b'4', b'A', b' ', 0x00, 0x00,
            0x00, 0x00, b'M', b'4', b'A', b' ', b'm', b'p', b'4', b'2', b'i', b's', b'o', b'm',
        ];
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20261122/watch/180302_1");
        fs::create_dir_all(&segment).unwrap();
        let raw = segment.join("audio.m4a");
        let output = segment.join("audio.jsonl");
        fs::write(&raw, WATCH_STUB).unwrap();
        fs::write(
            &output,
            format!(
                "{}\n",
                json!({
                    "raw": "audio.m4a",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "state": vocab::STATE_FAILED,
                        "reason_code": vocab::REASON_CORRUPT_INPUT,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "input_size": WATCH_STUB.len(),
                        "attempts": 1,
                        "attempted_at": "2026-11-22T18:03:05Z",
                    }
                })
            ),
        )
        .unwrap();

        let evidence = work_retry::raw::inspect_output(root.path(), &output)
            .unwrap()
            .expect("held corrupt_input output");
        work_retry::raw::observe(root.path(), &evidence).unwrap();
        let context =
            work_retry::raw::context_for_output(root.path(), &output, vocab::HANDLER_TRANSCRIBE)
                .unwrap()
                .expect("declared fix grants one re-entry attempt");
        let asr = PanicAsr;
        let cancel = || false;
        let (embedded, config, attestation) = panicking_embedded(root.path(), &asr, &cancel);

        let outcome = super::process_one_with(
            &raw,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&context),
        )
        .unwrap();
        assert_eq!(outcome, super::ProcessOutcome::Preserved);
        let record = read_header(&output)["_solstone_processing"].clone();
        assert_eq!(record["state"], vocab::STATE_EMPTY);
        assert_eq!(record["reason_code"], vocab::REASON_NO_DECODABLE_AUDIO);
        let retry_record = work_retry::read(root.path(), &context.unit_id)
            .unwrap()
            .unwrap();
        assert!(!retry_record.held);

        // Negative twin on the embedded lane: a held damaged M4A consumes the
        // declared fix once, records failed/corrupt_input, and stays held.
        let mut damaged_bytes = WATCH_STUB.to_vec();
        damaged_bytes.extend_from_slice(&[0, 0, 0, 0, b'm', b'd', b'a', b't', 1, 2, 3, 4]);
        let damaged_segment = root.path().join("chronicle/20261122/phone/180400_180");
        fs::create_dir_all(&damaged_segment).unwrap();
        let damaged_raw = damaged_segment.join("audio.m4a");
        let damaged_output = damaged_segment.join("audio.jsonl");
        fs::write(&damaged_raw, &damaged_bytes).unwrap();
        fs::write(
            &damaged_output,
            format!(
                "{}\n",
                json!({
                    "raw": "audio.m4a",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "state": vocab::STATE_FAILED,
                        "reason_code": vocab::REASON_CORRUPT_INPUT,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "input_size": damaged_bytes.len(),
                        "attempts": 1,
                        "attempted_at": "2026-11-22T18:04:05Z",
                    }
                })
            ),
        )
        .unwrap();

        let damaged_evidence = work_retry::raw::inspect_output(root.path(), &damaged_output)
            .unwrap()
            .expect("held corrupt_input damaged output");
        work_retry::raw::observe(root.path(), &damaged_evidence).unwrap();
        let damaged_context = work_retry::raw::context_for_output(
            root.path(),
            &damaged_output,
            vocab::HANDLER_TRANSCRIBE,
        )
        .unwrap()
        .expect("declared fix grants one embedded check of damaged input");

        let damaged_outcome = super::process_one_with(
            &damaged_raw,
            root.path(),
            false,
            None,
            &config,
            &attestation,
            Some(&embedded),
            Some(&damaged_context),
        )
        .unwrap();
        assert_eq!(damaged_outcome, super::ProcessOutcome::Failed);
        let damaged_header = read_header(&damaged_output)["_solstone_processing"].clone();
        assert_eq!(damaged_header["state"], vocab::STATE_FAILED);
        assert_eq!(damaged_header["reason_code"], vocab::REASON_CORRUPT_INPUT);
        let damaged_retry = work_retry::read(root.path(), &damaged_context.unit_id)
            .unwrap()
            .unwrap();
        assert!(damaged_retry.held);
        assert!(
            work_retry::raw::context_for_output(
                root.path(),
                &damaged_output,
                vocab::HANDLER_TRANSCRIBE,
            )
            .unwrap()
            .is_none()
        );
    }
}
