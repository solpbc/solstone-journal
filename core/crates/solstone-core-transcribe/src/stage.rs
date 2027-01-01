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
use crate::additional_recognizer::{
    AdditionalRecognizeError, AdditionalSessionRequest, SpeechRuntime,
};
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
#[cfg(test)]
use crate::transcript::write_full_transcript;
use crate::transcript::{
    FullTranscriptWrite, remove_orphan_npz, restore_statement_timestamps,
    write_full_transcript_with_provenance,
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

pub(crate) fn joined_voice(
    raw: &Path,
    output: &Path,
) -> Result<Option<solstone_core_segment::glow::runs::VoiceRun>, TranscribeError> {
    use solstone_core_segment::glow::runs;
    if !runs::is_run_output(output) {
        return Ok(None);
    }
    runs::voice_run(raw)
        .map(Some)
        .ok_or_else(|| TranscribeError::ProcessingClaim {
            path: raw.to_owned(),
            detail: claim_detail(&std::io::Error::from(std::io::ErrorKind::InvalidData)),
        })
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
type TestSpeakersHook = Box<
    dyn FnOnce(
        &[Map<String, Value>],
    ) -> Result<
        crate::speakers::SpeakerAnalyzeResult,
        crate::speakers::SpeakerAnalyzeError,
    >,
>;

/// What sound tagging returned: the tags, and why there are none.
#[cfg(all(test, feature = "full-tests"))]
type TestSoundTags = (
    Option<Value>,
    Option<solstone_core_local::install::capability_status::CapabilityStatus>,
);

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static BEFORE_PROCESSING_COMMIT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static PROCESSING_TEST_VAD: std::cell::RefCell<Option<solstone_core_observe_audio::VadResult>> = const { std::cell::RefCell::new(None) };
    static PROCESSING_TEST_MASKED_VAD: std::cell::RefCell<Option<solstone_core_observe_audio::VadResult>> = const { std::cell::RefCell::new(None) };
    static PROCESSING_TEST_SOUND_TAGS: std::cell::RefCell<Option<TestSoundTags>> = const { std::cell::RefCell::new(None) };
    static PROCESSING_TEST_SPEAKERS: std::cell::RefCell<Option<TestSpeakersHook>> = const { std::cell::RefCell::new(None) };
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
    let dark_runtime = SpeechRuntime::dark_default();
    process_one_in_with_speech_runtime(
        terminal_locale,
        audio_path,
        journal_path,
        redo,
        explicit_backend,
        config,
        attestation_state,
        #[cfg(windows)]
        generation,
        &dark_runtime,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn process_one_in_with_speech_runtime(
    terminal_locale: Option<&str>,
    audio_path: &Path,
    journal_path: &Path,
    redo: bool,
    explicit_backend: Option<&str>,
    config: &JournalConfigRead,
    attestation_state: &AttestationStateStore,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
    speech_runtime: &SpeechRuntime<'_>,
) -> Result<ProcessOutcome, TranscribeError> {
    process_one_with_speech_runtime(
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
        speech_runtime,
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
pub(crate) use solstone_core_processing_record::vocab::REPLACED_SIDECAR_KEY;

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
    resume_held_attempt(
        journal_path,
        &solstone_core_segment::glow::output(audio_path),
        context,
    )
    .map_err(|detail| TranscribeError::ProcessingClaim {
        path: audio_path.to_path_buf(),
        detail: detail.into(),
    })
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
    let dark_runtime = SpeechRuntime::dark_default();
    process_one_with_speech_runtime(
        locale,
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
        &dark_runtime,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn process_one_with_speech_runtime(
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
    speech_runtime: &SpeechRuntime<'_>,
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
    let output = solstone_core_segment::glow::output(audio_path);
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
    let is_embedded = {
        #[cfg(all(feature = "embedded", unix))]
        {
            embedded.is_some()
        }
        #[cfg(not(all(feature = "embedded", unix)))]
        {
            false
        }
    };
    let mut speech_route = if is_embedded {
        AdmittedSpeechRoute::Baseline {
            guard: SpeechPublicationGuard::noop(),
            waits_with: None,
        }
    } else {
        match admit_desktop_speech(
            journal_path,
            audio_path,
            &output,
            &observation,
            config,
            speech_runtime,
        ) {
            Ok(admitted) => admitted,
            Err(error) => {
                if matches!(error, TranscribeError::SpeechPrerequisiteDeferred { .. })
                    && resumed_attempt.is_some()
                {
                    release_uncommitted_retry_attempt(
                        journal_path,
                        &output,
                        resumed_attempt.as_ref(),
                        audio_path,
                        &checkpoint,
                    )?;
                }
                return Err(error);
            }
        }
    };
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
                &solstone_core_segment::glow::output(audio_path),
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
    // Only an attempt nobody asked for waits out an overload. An asked retry has
    // already spent its permission here, so it goes on to a real try.
    if automatic_retry
        && !redo
        && !admitted_retry
        && std::env::var_os(solstone_core_processing_record::vocab::OWNER_ASKED_ENV).is_none()
        && !is_embedded
        && speech_route.uses_hosted_service(explicit_backend, config)
        && crate::overload::is_resting(
            journal_path,
            audio_path,
            observation.input_size(),
            Some(&sha256_hex(observation.input_sha256())),
            jiff::Timestamp::now(),
        )
    {
        return Err(crate::overload::still_waiting());
    }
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
    let run = joined_voice(audio_path, &output)?;
    if let Some(r) = &run {
        facts.record_extra.insert(
            solstone_core_segment::glow::runs::RUN.into(),
            r.proof.clone(),
        );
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
        let backend =
            crate::embedded::select_backend(resolve_backend(), runtime, explicit_backend, config);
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
    let decoded = match run {
        Some(r) => Ok(r.samples().collect::<Vec<_>>()),
        None if solstone_core_segment::glow::is_input(audio_path) => {
            solstone_core_observe_audio::decode_f32_mono_bounded(
                audio_path,
                solstone_core_segment::glow::RECORDING_SAMPLES as usize,
            )
        }
        None => decode_f32_mono(audio_path),
    };
    let full_audio = match decoded {
        Ok(audio) => audio,
        Err(error) => {
            timings.add_ms("decode", elapsed_ms(decoded_at));
            let write_at = Instant::now();
            let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
            let (commit, intent_lock) = lock_speech_for_commit(
                speech_route.guard(),
                journal_path,
                &output,
                audio_path,
                admitted_retry,
                context_attempt.as_ref(),
                &checkpoint,
                &timings,
                None,
                None,
                None,
                commit,
                false,
            )?;
            let terminal = decode_failure(&facts, redo, &error, context_attempt.as_ref())?;
            let is_terminal_settled = terminal == TerminalOutcome::Preserved
                || source_output_is_exhausted_failed(audio_path, facts.input_size);
            if is_terminal_settled {
                speech_route
                    .guard()
                    .remove_intent_after_publish(journal_path, intent_lock);
            } else {
                drop(intent_lock);
            }
            if terminal == TerminalOutcome::Preserved {
                drop(observation);
                finish_voice_only_deletion(
                    locale,
                    journal_path,
                    &facts,
                    &claim,
                    &commit,
                    #[cfg(all(feature = "embedded", unix))]
                    None,
                );
            }
            drop(commit);
            if is_terminal_settled {
                speech_route
                    .guard()
                    .withdraw_demand_after_publish(journal_path, speech_runtime);
            }
            finish_context_output(
                journal_path,
                &solstone_core_segment::glow::output(&facts.path),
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
    let vad_at = Instant::now();
    let compute_vad = || {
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
                        None,
                        #[cfg(windows)]
                        generation,
                    )
                },
            );
            timings.add_ms("owner_voice_filter", elapsed_ms(filter_at));
            let step = match step {
                Ok(step) => step,
                Err(crate::owner_voice::FirstPassProblem::HelperOutdated) => {
                    let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
                    let (commit, intent_lock) = lock_speech_for_commit(
                        speech_route.guard(),
                        journal_path,
                        &output,
                        audio_path,
                        admitted_retry,
                        context_attempt.as_ref(),
                        &checkpoint,
                        &timings,
                        Some(audio_seconds),
                        None,
                        Some(&vad),
                        commit,
                        false,
                    )?;
                    let processing = crate::processing::outdated_helper_record(facts.input_size);
                    write_failed_record(&facts, redo, processing, context_attempt.as_ref())?;
                    let is_exhausted =
                        source_output_is_exhausted_failed(audio_path, facts.input_size);
                    if is_exhausted {
                        speech_route
                            .guard()
                            .remove_intent_after_publish(journal_path, intent_lock);
                    } else {
                        drop(intent_lock);
                    }
                    drop(commit);
                    if is_exhausted {
                        speech_route
                            .guard()
                            .withdraw_demand_after_publish(journal_path, speech_runtime);
                    }
                    finish_context_output(
                        journal_path,
                        &solstone_core_segment::glow::output(&facts.path),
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
                #[cfg(windows)]
                generation,
            )?;
            (step.audio, masked_vad)
        }
    };
    let compute_tags = || tag_audio(&full_audio, journal_path, locale);
    #[cfg(all(test, feature = "full-tests"))]
    let (sound_tags, sound_tag_status) = PROCESSING_TEST_SOUND_TAGS
        .with(|result| result.borrow_mut().take())
        .unwrap_or_else(compute_tags);
    #[cfg(not(all(test, feature = "full-tests")))]
    let (sound_tags, sound_tag_status) = compute_tags();

    // An empty transcript ends here for both reasons. The order matters: nothing before
    // the write may remove the original, and everything after it stands even if this
    // process stops, because a voice-only deletion left undone stays owed.
    let finish_empty = |guard: &SpeechPublicationGuard,
                        observation: InputObservation,
                        mut timings: Timings,
                        reason: EmptyReason,
                        reduced_seconds: Option<f64>,
                        engine: Option<(&str, &crate::speech::ModelInfo)>|
     -> Result<ProcessOutcome, TranscribeError> {
        let write_at = Instant::now();
        let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
        let (commit, intent_lock) = lock_speech_for_commit(
            guard,
            journal_path,
            &output,
            audio_path,
            admitted_retry,
            context_attempt.as_ref(),
            &checkpoint,
            &timings,
            Some(audio_seconds),
            reduced_seconds,
            Some(&vad),
            commit,
            false,
        )?;
        write_empty(
            &facts,
            reason,
            redo,
            sound_tags.as_ref(),
            sound_tag_status.as_ref(),
            context_attempt.as_ref(),
        )?;
        guard.remove_intent_after_publish(journal_path, intent_lock);
        drop(observation);
        finish_voice_only_deletion(
            locale,
            journal_path,
            &facts,
            &claim,
            &commit,
            #[cfg(all(feature = "embedded", unix))]
            None,
        );
        drop(commit);
        guard.withdraw_demand_after_publish(journal_path, speech_runtime);
        finish_context_output(
            journal_path,
            &output,
            context_attempt.as_ref(),
            audio_path,
            &checkpoint,
        )?;
        timings.add_ms("write", elapsed_ms(write_at));
        emit_event(
            audio_path,
            journal_path,
            TranscribedOutcome::Preserved,
            None,
            None,
            None,
            engine.map(|(backend, _)| backend),
            engine.map(|(_, info)| info.device.as_str()),
            engine.map(|(_, info)| info.model.as_str()),
            Some(audio_seconds),
            reduced_seconds,
            None,
            &timings,
            Some(&vad),
        );
        Ok(ProcessOutcome::Preserved)
    };

    if !vad.has_speech {
        return finish_empty(
            speech_route.guard(),
            observation,
            timings,
            EmptyReason::NoSpeech,
            None,
            None,
        );
    }

    let backend = match &speech_route {
        AdmittedSpeechRoute::Baseline { .. } => resolve_default_backend(
            explicit_backend,
            local_stt_backend(),
            read_available_bytes(),
            platform_floor_bytes(),
            confidential::confidential_channel_plausible(config),
            confidential_audio_enabled(config),
        )
        .map(|resolution| resolution.backend)
        .inspect_err(|error| {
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
        })?,
        AdmittedSpeechRoute::AdditionalLocal { profile_id, .. } => {
            format!("additional-local:{profile_id}")
        }
        AdmittedSpeechRoute::HostedAdditional { .. } => "confidential".to_owned(),
    };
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
    let dispatched: Result<
        (
            crate::speech::Recognition,
            crate::speech::ModelInfo,
            Option<Value>,
        ),
        TranscribeError,
    > = match &mut speech_route {
        AdmittedSpeechRoute::Baseline { .. } => {
            let mut parakeet_connection: Option<parakeet_cpp::ParakeetConnection> = None;
            let dispatch = |samples: &[f32]| {
                asr_at.get_or_insert_with(Instant::now);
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
                    None,
                )
            };
            let result = if backend == "confidential" {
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
            };
            result.map(|(recognition, info)| (recognition, info, None))
        }
        AdmittedSpeechRoute::AdditionalLocal {
            language_tag,
            profile_id,
            lease,
            ..
        } => {
            // Take the generation lease into this scope so the recording's own hold on it
            // drops strictly BEFORE `analyze_speakers` runs. A recognizer that keeps its
            // worker warm for the next recording holds its own clone of the lease, with the
            // component lease, until that worker exits (idle timeout, flush or drop).
            let lease_guard = lease.take();
            let result = match lease_guard.as_ref() {
                None => Err(TranscribeError::SpeechPrerequisiteDeferred {
                    reason: "speech_pack_generation_unavailable".to_owned(),
                    detail: crate::TranscribeDetail::from(
                        "speech pack generation lease was not held at dispatch",
                    ),
                }),
                Some(active_lease) => {
                    let mut session = speech_runtime
                        .recognizer
                        .open_session(AdditionalSessionRequest {
                            language_tag,
                            profile_id,
                            lease: active_lease,
                        })
                        .map_err(map_additional_recognize_error);
                    match session {
                        Err(error) => Err(error),
                        Ok(ref mut active_session) => {
                            let recognized = transcribe_retained_intervals(
                                statement_audio,
                                reduction.as_ref(),
                                &vad,
                                |samples| {
                                    asr_at.get_or_insert_with(Instant::now);
                                    let recognition = active_session
                                        .recognize_window(samples, &checkpoint)
                                        .map_err(map_additional_recognize_error)?;
                                    Ok((recognition, active_session.model_info()))
                                },
                            );
                            match recognized {
                                Ok((recognition, info)) => {
                                    if let Some(line) = speech_without_words(
                                        &recognition,
                                        active_session.left_windows_empty_on_purpose(),
                                        &active_lease.generation.family_id,
                                        language_tag,
                                        &vad,
                                    ) {
                                        log::warn!("{line}");
                                    }
                                    let provenance = active_session.provenance();
                                    if let Err(detail) =
                                        provenance.validate_spans(&recognition.spans)
                                    {
                                        Err(TranscribeError::AdditionalSpeechFailure {
                                            reason: "speech_provenance_precision_mismatch"
                                                .to_owned(),
                                            detail: crate::TranscribeDetail::from(detail),
                                        })
                                    } else {
                                        Ok((recognition, info, Some(provenance.to_header_value())))
                                    }
                                }
                                Err(error) => Err(error),
                            }
                        }
                    }
                }
            };
            drop(lease_guard);
            result
        }
        AdmittedSpeechRoute::HostedAdditional {
            language_tag,
            profile_id,
            ..
        } => {
            let lang = *language_tag;
            let profile = *profile_id;
            let mut runner = confidential::HostedV2Runner::new(
                lang,
                profile,
                locale,
                journal_path,
                config,
                attestation_state,
                speech_runtime.hosted_caps,
                &checkpoint,
                &|_| {},
                None,
            );
            let result = dispatch_after_egress_gate(config, "confidential", || {
                let requires_exact_f32 = matches!(
                    crate::backend::confidential_v2::classify_v2_samples(statement_audio)?,
                    crate::backend::confidential_v2::HostedV2SampleFormat::PcmF32Le
                );
                runner.set_recording_requires_exact_f32(requires_exact_f32);
                transcribe_retained_intervals(
                    statement_audio,
                    reduction.as_ref(),
                    &vad,
                    |samples| {
                        asr_at.get_or_insert_with(Instant::now);
                        runner.recognize_interval(samples)
                    },
                )
            });
            let admitted_precision = runner
                .admitted_tuple()
                .map(|tuple| tuple.precision.to_timing_precision());
            result.and_then(|(recognition, info)| {
                let timing_precision = admitted_precision
                    .or_else(|| {
                        speech_runtime
                            .catalog
                            .offer_for(lang)
                            .map(|offer| offer.timing_precision)
                    })
                    .unwrap_or(
                        solstone_core_journal_config::speech_language::SpeechTimingPrecision::TokenStarts,
                    );
                let provenance = crate::additional_recognizer::AdditionalProvenance {
                    spoken_tag: lang.to_owned(),
                    timing_precision,
                    profile_id: profile.to_owned(),
                    allows_untimed_windows: false,
                };
                if let Err(detail) = provenance.validate_spans(&recognition.spans) {
                    return Err(TranscribeError::AdditionalSpeechFailure {
                        reason: "speech_provenance_precision_mismatch".to_owned(),
                        detail: crate::TranscribeDetail::from(detail),
                    });
                }
                Ok((recognition, info, Some(provenance.to_header_value())))
            })
        }
    };
    if let Some(asr_at) = asr_at {
        timings.add_ms("asr", elapsed_ms(asr_at));
    }
    let (transcription, model_info, speech_provenance) = match dispatched {
        Ok(result) => result,
        Err(error) => {
            if matches!(error, TranscribeError::Cancelled) {
                return Err(error);
            }
            if matches!(error, TranscribeError::SpeechPrerequisiteDeferred { .. }) {
                if admitted_retry || context_attempt.is_some() {
                    release_uncommitted_retry_attempt(
                        journal_path,
                        &output,
                        context_attempt.as_ref(),
                        audio_path,
                        &checkpoint,
                    )?;
                }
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
            let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
            let (commit, intent_lock) = lock_speech_for_commit(
                speech_route.guard(),
                journal_path,
                &output,
                audio_path,
                admitted_retry,
                context_attempt.as_ref(),
                &checkpoint,
                &timings,
                Some(audio_seconds),
                reduced_seconds,
                Some(&vad),
                commit,
                false,
            )?;
            backend_failure(&facts, redo, &error, context_attempt.as_ref())?;
            let is_exhausted = source_output_is_exhausted_failed(audio_path, facts.input_size);
            if is_exhausted {
                speech_route
                    .guard()
                    .remove_intent_after_publish(journal_path, intent_lock);
            } else {
                drop(intent_lock);
            }
            drop(commit);
            if is_exhausted {
                speech_route
                    .guard()
                    .withdraw_demand_after_publish(journal_path, speech_runtime);
            }
            if let AdmittedSpeechRoute::Baseline {
                guard,
                waits_with: Some(waiting),
            } = &speech_route
            {
                wake_when_parakeet_has_started(journal_path, guard, waiting, &error);
            }
            finish_context_output(
                journal_path,
                &solstone_core_segment::glow::output(&facts.path),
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
        return finish_empty(
            speech_route.guard(),
            observation,
            timings,
            EmptyReason::NoTranscript,
            reduced_seconds,
            Some((&backend, &model_info)),
        );
    }

    let statements = statements_from_spans(&transcription.spans, reduction.as_ref());
    let restored = reduction.as_ref().map_or_else(
        || statements.clone(),
        |mapping| restore_statement_timestamps(&statements, mapping),
    );
    let speakers_at = Instant::now();
    let compute_speakers = || {
        analyze_speakers(
            audio_path,
            &full_audio,
            statement_audio,
            reduced_audio.as_deref(),
            &statements,
            &restored,
            SAMPLE_RATE,
            #[cfg(windows)]
            generation,
        )
    };
    #[cfg(all(test, feature = "full-tests"))]
    let speaker_analysis = PROCESSING_TEST_SPEAKERS
        .with(|hook| hook.borrow_mut().take())
        .map_or_else(compute_speakers, |hook| hook(&restored));
    #[cfg(not(all(test, feature = "full-tests")))]
    let speaker_analysis = compute_speakers();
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
    let commit = commit_input(&observation, &claim, audio_path, &checkpoint)?;
    let (commit, intent_lock) = lock_speech_for_commit(
        speech_route.guard(),
        journal_path,
        &output,
        audio_path,
        admitted_retry,
        context_attempt.as_ref(),
        &checkpoint,
        &timings,
        Some(audio_seconds),
        reduced_seconds,
        Some(&vad),
        commit,
        true,
    )?;
    write_full_transcript_with_provenance(
        FullTranscriptWrite {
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
        },
        speech_provenance.as_ref(),
    )?;
    speech_route
        .guard()
        .remove_intent_after_publish(journal_path, intent_lock);
    drop(observation);
    let index_path = if jsonl_path.extension().is_some_and(|s| s == "gtext") {
        jsonl_path.with_file_name("glow.json")
    } else {
        jsonl_path.clone()
    };
    if let Err(error) = solstone_core_indexer_todo::enqueue_path(journal_path, &index_path) {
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
        None,
    );
    drop(commit);
    speech_route
        .guard()
        .withdraw_demand_after_publish(journal_path, speech_runtime);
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

fn already_has_words(audio_path: &Path, input_size: u64) -> bool {
    let (Some(segment_dir), Some(raw_name)) = (
        audio_path.parent(),
        audio_path.file_name().and_then(|name| name.to_str()),
    ) else {
        return false;
    };
    solstone_core_system::speech_routing::source_is_analyzed(segment_dir, raw_name, input_size)
}

struct SpeechPublicationGuard {
    unit_id: Option<String>,
    /// `(correction_revision, language, input_sha256, input_size)` expected at publication.
    expected_intent: Option<(u64, String, String, u64)>,
    registered_demand: Option<solstone_core_system::speech_routing::PackDemand>,
    enforce_intent_lock: bool,
    input_sha256: String,
    input_size: u64,
}

impl SpeechPublicationGuard {
    fn noop() -> Self {
        Self {
            unit_id: None,
            expected_intent: None,
            registered_demand: None,
            enforce_intent_lock: false,
            input_sha256: String::new(),
            input_size: 0,
        }
    }

    fn lock_and_verify_for_commit(
        &self,
        journal_path: &Path,
        audio_path: &Path,
        writes_words: bool,
    ) -> Result<Option<(solstone_core_journal_io::FileLock, bool)>, TranscribeError> {
        let Some(unit_id) = self.unit_id.as_deref() else {
            return Ok(None);
        };
        if !self.enforce_intent_lock
            && self.expected_intent.is_none()
            && !solstone_core_system::speech_routing::intent_dir_exists(journal_path)
        {
            return Ok(None);
        }
        let lock =
            solstone_core_system::speech_routing::hold_intent_shard_lock(journal_path, unit_id)
                .map_err(|error| TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: error.to_string().into(),
                })?;
        let current =
            solstone_core_system::speech_routing::read_intent_strict(journal_path, unit_id)
                .map_err(|error| TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: error.to_string().into(),
                })?;
        match (&self.expected_intent, current) {
            (Some((exp_rev, exp_lang, exp_sha, exp_size)), Some(record))
                if record.correction_revision == *exp_rev
                    && record.language == *exp_lang
                    && record.input_sha256 == *exp_sha
                    && record.input_size == *exp_size =>
            {
                Ok(Some((lock, true)))
            }
            // A wake pass clears the saved language of a recording that already has words, and
            // this run may be doing one over. It can't be a change by the owner: a change is
            // saved, and a recording with words refuses one. A run that ends without words
            // stops here instead, so it can't replace the ones already there.
            (Some(_), None) if writes_words && already_has_words(audio_path, self.input_size) => {
                Ok(Some((lock, false)))
            }
            (Some(_), _) => Err(TranscribeError::SpeechPrerequisiteDeferred {
                reason: "speech_intent_superseded".to_owned(),
                detail: crate::TranscribeDetail::from(
                    "spoken language intent changed before transcript publication",
                ),
            }),
            (None, None) => Ok(Some((lock, false))),
            (None, Some(record))
                if record.input_sha256 == self.input_sha256
                    && record.input_size == self.input_size =>
            {
                Err(TranscribeError::SpeechPrerequisiteDeferred {
                    reason: "speech_intent_superseded".to_owned(),
                    detail: crate::TranscribeDetail::from(
                        "spoken language intent was retargeted before transcript publication",
                    ),
                })
            }
            (None, Some(_stale)) => Ok(Some((lock, true))),
        }
    }

    fn remove_intent_after_publish(
        &self,
        journal_path: &Path,
        intent_lock: Option<(solstone_core_journal_io::FileLock, bool)>,
    ) {
        let Some((lock, should_remove)) = intent_lock else {
            return;
        };
        if should_remove
            && let Some(unit_id) = self.unit_id.as_deref()
            && let Err(error) = solstone_core_system::speech_routing::remove_intent_locked(
                journal_path,
                &lock,
                unit_id,
            )
        {
            log::warn!(
                target: "solstone::transcribe",
                "failed to remove published speech intent for {unit_id}: {error}"
            );
        }
        drop(lock);
    }

    fn withdraw_demand_after_publish(
        &self,
        journal_path: &Path,
        speech_runtime: &SpeechRuntime<'_>,
    ) {
        if let (Some(unit_id), Some(demand)) =
            (self.unit_id.as_deref(), self.registered_demand.as_ref())
        {
            let claimant_id =
                solstone_core_system::speech_routing::claimant_id_for(journal_path, unit_id);
            speech_runtime
                .readiness
                .withdraw_demand(demand, &claimant_id);
        }
    }
}

enum AdmittedSpeechRoute {
    Baseline {
        guard: SpeechPublicationGuard,
        /// Saved if Parakeet turns out to be still starting, so that the recording is woken later.
        /// `None` where it is saved already or the recording isn't the journal's to wake.
        waits_with: Option<WaitingLanguage>,
    },
    AdditionalLocal {
        language_tag: &'static str,
        profile_id: &'static str,
        lease: Option<solstone_core_system::speech_routing::GenerationLease>,
        guard: SpeechPublicationGuard,
    },
    HostedAdditional {
        language_tag: &'static str,
        profile_id: &'static str,
        guard: SpeechPublicationGuard,
    },
}

/// A recording and the language it would wait with.
struct WaitingLanguage {
    unit: solstone_core_system::work_retry::Unit,
    raw_name: String,
    language: String,
    origin: solstone_core_journal_config::speech_language::SpeechLanguageOrigin,
}

impl AdmittedSpeechRoute {
    /// Whether this attempt would send audio to the hosted service. A route that
    /// cannot be resolved is left for the attempt itself to report.
    fn uses_hosted_service(
        &self,
        explicit_backend: Option<&str>,
        config: &JournalConfigRead,
    ) -> bool {
        match self {
            Self::Baseline { .. } => resolve_default_backend(
                explicit_backend,
                local_stt_backend(),
                read_available_bytes(),
                platform_floor_bytes(),
                confidential::confidential_channel_plausible(config),
                confidential_audio_enabled(config),
            )
            .is_ok_and(|resolution| resolution.backend == "confidential"),
            Self::AdditionalLocal { .. } => false,
            Self::HostedAdditional { .. } => true,
        }
    }

    fn guard(&self) -> &SpeechPublicationGuard {
        match self {
            Self::Baseline { guard, .. }
            | Self::AdditionalLocal { guard, .. }
            | Self::HostedAdditional { guard, .. } => guard,
        }
    }
}

/// What to log when voice detection kept speech, and the pack returned no words and gave no reason.
/// The recording is saved without words as always. This line, which says nothing about what was
/// recorded, is how a pack that misses real speech gets noticed.
fn speech_without_words(
    recognition: &crate::speech::Recognition,
    left_empty_on_purpose: bool,
    engine: &str,
    language: &str,
    vad: &solstone_core_observe_audio::VadResult,
) -> Option<String> {
    if !vad.has_speech || left_empty_on_purpose || !recognition.spans.is_empty() {
        return None;
    }
    Some(format!(
        "speech pack returned no words for detected speech: engine={engine} language={language} speech_s={:.1} intervals={}",
        vad.speech_duration_s,
        vad.speech_segments.len()
    ))
}

/// Whether this recording only waits for its own language. [`admit_desktop_speech`]
/// decides again under the output claim; this only says that no engine will be needed.
pub(crate) fn recording_waits_for_its_language(
    journal_path: &Path,
    audio_path: &Path,
    config: &JournalConfigRead,
) -> bool {
    let bound = solstone_core_system::speech_routing::bound_intent(journal_path, audio_path);
    solstone_core_system::speech_routing::speech_wait(
        journal_path,
        config.config.as_ref(),
        bound
            .as_ref()
            .map(|record| (record.language.as_str(), record.origin)),
    )
    .is_some_and(|wait| wait.state.waits_for_a_change())
}

/// Where speech in this language is transcribed: where the journal's settings send its audio,
/// unless the owner named this computer's engine for the run. The engine the command settled on
/// can't say it. It turns an audio setting nobody wrote into the service, and a service that can't
/// be reached into this computer. Both are right only for the languages the standard engine covers.
fn speech_lane_for_stage(
    config: &JournalConfigRead,
    speech_runtime: &SpeechRuntime<'_>,
    language: &str,
) -> solstone_core_journal_config::speech_language::ActiveSpeechLane {
    use solstone_core_journal_config::speech_language::ActiveSpeechLane;
    if names_parakeet(speech_runtime) {
        return ActiveSpeechLane::Local;
    }
    solstone_core_system::speech_routing::speech_lane(
        config.config.as_ref(),
        language,
        speech_runtime.os,
        speech_runtime.arch,
    )
}

fn names_parakeet(speech_runtime: &SpeechRuntime<'_>) -> bool {
    matches!(
        speech_runtime.named_backend,
        Some("parakeet" | "parakeet-cpp")
    )
}

/// A Mac and a phone run Parakeet without one.
fn parakeet_runs_in_a_server(speech_runtime: &SpeechRuntime<'_>) -> bool {
    solstone_core_system::stt_backend_choice::stt_host_policy(
        speech_runtime.os,
        speech_runtime.arch,
    )
    .uses_parakeet_cpp()
}

/// The service runs Parakeet's server only for a journal that uses it. An owner who names Parakeet
/// for a run wants it too, so the service keeps it up for a while.
fn keep_named_parakeet_running(journal_path: &Path, speech_runtime: &SpeechRuntime<'_>) {
    if names_parakeet(speech_runtime)
        && parakeet_runs_in_a_server(speech_runtime)
        && let Err(error) = solstone_core_system::speech_routing::ask_for_parakeet(journal_path)
    {
        log::warn!("couldn't ask for Parakeet to keep running: {error}");
    }
}

/// Ask the running journal to look at its waiting recordings again. A phone has no service that
/// would.
fn ask_to_look_again(journal_path: &Path) -> Result<(), String> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    return solstone_core_system::speech_routing::ask_to_recheck_waiting_speech(journal_path);
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = journal_path;
        Ok(())
    }
}

/// Parakeet can take a minute to start after it was installed, and nothing else looks at a
/// recording that came in the meantime until much later. So save its language, which makes the
/// journal wake it once Parakeet answers, as it does for one that came before the install.
fn wake_when_parakeet_has_started(
    journal_path: &Path,
    guard: &SpeechPublicationGuard,
    waiting: &WaitingLanguage,
    error: &TranscribeError,
) {
    use solstone_core_system::speech_routing::bind_intent_at_admission;

    if !matches!(error, TranscribeError::ParakeetCppDeferred { reason, .. } if reason == "server_not_ready")
    {
        return;
    }
    let saved = bind_intent_at_admission(
        journal_path,
        &waiting.unit,
        &waiting.raw_name,
        &guard.input_sha256,
        guard.input_size,
        &waiting.language,
        waiting.origin,
    )
    .map_err(|error| error.to_string())
    .and_then(|_| ask_to_look_again(journal_path));
    if let Err(error) = saved {
        log::debug!("this recording is left for the next full look: {error}");
    }
}

fn admit_desktop_speech(
    journal_path: &Path,
    audio_path: &Path,
    output: &Path,
    observation: &InputObservation,
    config: &JournalConfigRead,
    speech_runtime: &SpeechRuntime<'_>,
) -> Result<AdmittedSpeechRoute, TranscribeError> {
    use solstone_core_journal_config::speech_language::{
        ResolvedSpeechLanguage, SpeechSelectionInput, explicit_transcribe_language,
        raw_identity_language, read_journal_speech_pack_policy, resolve_speech_language,
    };
    use solstone_core_system::speech_routing::{
        HostPackReadinessState, PARAKEET_NOT_INSTALLED, SpeechIntentRecord, SpeechRouteDecision,
        SpeechRouter, SpeechWait, bind_intent_at_admission, claimant_id_for,
        hold_intent_shard_lock, intent_dir_exists, pack_demand_for_language, read_intent_strict,
        remove_intent_locked,
    };

    let input_sha256 = sha256_hex(observation.input_sha256());
    let input_size = observation.input_size();
    let explicit_lang = config
        .config
        .as_ref()
        .and_then(explicit_transcribe_language);
    let raw_identity_lang = config.config.as_ref().and_then(raw_identity_language);
    let has_intent_dir = intent_dir_exists(journal_path);
    let unit_opt = solstone_core_system::work_retry::raw::unit_for_output(
        journal_path,
        output,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    )
    .ok();
    let unit_id_opt = unit_opt.as_ref().and_then(|unit| unit.id().ok());
    let catalog = speech_runtime.catalog;
    let enforce_intent_lock = catalog.has_any_additional_offer() || has_intent_dir;

    // Zero-byte raw files never bind a speech intent or request a pack download.
    if input_size == 0 {
        return Ok(AdmittedSpeechRoute::Baseline {
            guard: SpeechPublicationGuard {
                unit_id: unit_id_opt,
                expected_intent: None,
                registered_demand: None,
                enforce_intent_lock,
                input_sha256,
                input_size,
            },
            waits_with: None,
        });
    }

    // Strict zero-footprint fast path on dark builds when no explicit speech setting and no
    // speech-intent directory exist: creates zero directories/locks and never touches readiness.
    // A journal language whose recordings wait for their own speech never takes it.
    let journal_language_waits = catalog.waits_until_offered(
        resolve_speech_language(SpeechSelectionInput {
            raw_configured_journal_language: raw_identity_lang,
            ..Default::default()
        })
        .tag_str(),
    );
    if !has_intent_dir
        && explicit_lang.is_none()
        && !catalog.has_any_additional_offer()
        && !journal_language_waits
    {
        return Ok(AdmittedSpeechRoute::Baseline {
            guard: SpeechPublicationGuard {
                unit_id: unit_id_opt,
                expected_intent: None,
                registered_demand: None,
                enforce_intent_lock: false,
                input_sha256,
                input_size,
            },
            waits_with: None,
        });
    }

    // Read any existing intent record strictly under the bounded shard lock.
    let (existing_matching, existing_stale) =
        if has_intent_dir && let Some(unit_id) = unit_id_opt.as_deref() {
            let lock = hold_intent_shard_lock(journal_path, unit_id).map_err(|error| {
                TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: error.to_string().into(),
                }
            })?;
            let existing = read_intent_strict(journal_path, unit_id).map_err(|error| {
                TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: error.to_string().into(),
                }
            })?;
            drop(lock);
            match existing {
                Some(record)
                    if record.input_sha256 == input_sha256 && record.input_size == input_size =>
                {
                    (Some(record), None)
                }
                other => (None, other),
            }
        } else {
            (None, None)
        };

    if let (Some(stale), Some(unit_id)) = (existing_stale.as_ref(), unit_id_opt.as_deref())
        && let Some(stale_demand) = pack_demand_for_language(catalog, &stale.language)
    {
        let claimant_id = claimant_id_for(journal_path, unit_id);
        speech_runtime
            .readiness
            .withdraw_demand(&stale_demand, &claimant_id);
    }

    let policy = config
        .config
        .as_ref()
        .map(read_journal_speech_pack_policy)
        .unwrap_or_default();
    let mut bound_record = existing_matching;

    let effective_hosted_caps = speech_runtime
        .hosted_caps
        .enforcing_production_pins(solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS);
    let router = SpeechRouter {
        config: config.config.as_ref(),
        catalog,
        readiness: speech_runtime.readiness,
        hosted_caps: &effective_hosted_caps,
        os: speech_runtime.os,
        arch: speech_runtime.arch,
    };
    let route = |bound: Option<&SpeechIntentRecord>| {
        let bound = bound.map(|record| (record.language.as_str(), record.origin));
        let resolved = router.language_of(bound);
        // An engine named for the run is the engine, where it covers the language at all.
        if resolved.is_baseline() && names_parakeet(speech_runtime) {
            let decision = if speech_runtime.readiness.parakeet_installed() {
                SpeechRouteDecision::BaselineLocal { pack: None }
            } else {
                // Naming it isn't asking for a large download.
                SpeechRouteDecision::Wait(SpeechWait {
                    state: HostPackReadinessState::NotInstalledManual,
                    reason_code: PARAKEET_NOT_INSTALLED,
                    demand: None,
                    eligible_for_local_demand: false,
                })
            };
            return (resolved, decision);
        }
        let lane = speech_lane_for_stage(config, speech_runtime, resolved.tag_str());
        let decision = router.route_on(lane, &resolved, bound);
        let decision = router
            .wait_for(&decision)
            .map_or(decision, SpeechRouteDecision::Wait);
        (resolved, decision)
    };
    let (mut resolved, mut decision) = route(bound_record.as_ref());

    // Parakeet takes this recording because the pack isn't here yet, so ask for the pack. One that
    // another language already put on this disk is ready at once.
    let mut pack_asked_for = None;
    if let SpeechRouteDecision::BaselineLocal { pack: Some(demand) } = &decision
        && let Some(unit_id) = unit_id_opt.as_deref()
    {
        let claimant_id = claimant_id_for(journal_path, unit_id);
        let snapshot = speech_runtime.readiness.ensure_demand(demand, &claimant_id);
        pack_asked_for = Some(demand.clone());
        if snapshot.state == HostPackReadinessState::Ready {
            (resolved, decision) = route(bound_record.as_ref());
        }
    }

    // Being installed: the journal fetches Parakeet by itself when its speech needs it.
    let waits_for_parakeet = matches!(
        &decision,
        SpeechRouteDecision::Wait(SpeechWait {
            reason_code: PARAKEET_NOT_INSTALLED,
            state: HostPackReadinessState::NotInstalledAuto,
            ..
        })
    );

    // Persist an initial portable per-source intent for a recording that uses a pack or waits. It
    // is what wakes the recording later. Parakeet hears every language it covers without being
    // told which, so one that can run now needs none.
    let for_parakeet = resolved.is_baseline()
        && !waits_for_parakeet
        && !matches!(
            decision,
            SpeechRouteDecision::AdditionalLocal { .. }
                | SpeechRouteDecision::Wait(SpeechWait {
                    demand: Some(_),
                    ..
                })
        );
    let should_bind_intent = bound_record.is_none()
        && !for_parakeet
        && !catalog.keeps_legacy_dark_follow_mode(&resolved);
    if should_bind_intent
        && let (Some(unit), Some(raw_name)) = (
            unit_opt.as_ref(),
            audio_path.file_name().and_then(|name| name.to_str()),
        )
    {
        let bind_target = match &resolved {
            ResolvedSpeechLanguage::Known { tag, origin, .. } => Some((*tag, *origin)),
            ResolvedSpeechLanguage::Unsupported { raw, origin }
                if !raw.is_empty() && !raw.eq_ignore_ascii_case("follow") =>
            {
                Some((raw.as_str(), *origin))
            }
            _ => None,
        };
        if let Some((bind_lang, bind_origin)) = bind_target {
            let (persisted, _) = bind_intent_at_admission(
                journal_path,
                unit,
                raw_name,
                &input_sha256,
                input_size,
                bind_lang,
                bind_origin,
            )
            .map_err(|error| TranscribeError::ProcessingClaim {
                path: audio_path.to_path_buf(),
                detail: error.to_string().into(),
            })?;
            let changed_by_race = persisted.language != bind_lang;
            bound_record = Some(persisted);
            if changed_by_race {
                (resolved, decision) = route(bound_record.as_ref());
            }
        }
    } else if bound_record.is_none()
        && existing_stale.is_some()
        && let Some(unit_id) = unit_id_opt.as_deref()
        && let Ok(lock) = hold_intent_shard_lock(journal_path, unit_id)
        && let Ok(Some(current)) = read_intent_strict(journal_path, unit_id)
        && (current.input_sha256 != input_sha256 || current.input_size != input_size)
    {
        let _ = remove_intent_locked(journal_path, &lock, unit_id);
    }

    if let SpeechRouteDecision::Wait(wait) = &decision
        && wait.eligible_for_local_demand
        && let (Some(unit_id), Some(demand)) = (unit_id_opt.as_deref(), wait.demand.as_ref())
    {
        let claimant_id = claimant_id_for(journal_path, unit_id);
        let snapshot = speech_runtime.readiness.ensure_demand(demand, &claimant_id);
        // Another language or journal can have put this pack on disk already, and then asking
        // for it is enough. The wake went out just now, so a recording that still waited would
        // be missed.
        if snapshot.state == HostPackReadinessState::Ready {
            // That wake also drops the saved language of a recording that already has words,
            // and this run may be doing one over, so save it again.
            if let (Some(record), Some(unit)) = (bound_record.take(), unit_opt.as_ref()) {
                let (current, _) = bind_intent_at_admission(
                    journal_path,
                    unit,
                    &record.raw_name,
                    &input_sha256,
                    input_size,
                    &record.language,
                    record.origin,
                )
                .map_err(|error| TranscribeError::ProcessingClaim {
                    path: audio_path.to_path_buf(),
                    detail: error.to_string().into(),
                })?;
                bound_record = Some(current);
            }
            (resolved, decision) = route(bound_record.as_ref());
        }
    }

    if waits_for_parakeet
        && bound_record.is_some()
        && let Err(error) = ask_to_look_again(journal_path)
    {
        log::debug!("this recording will be found at the next look: {error}");
    }

    let expected_intent = bound_record.as_ref().map(|record| {
        (
            record.correction_revision,
            record.language.clone(),
            record.input_sha256.clone(),
            record.input_size,
        )
    });
    let enforce_lock_now = enforce_intent_lock || bound_record.is_some();

    match decision {
        SpeechRouteDecision::BaselineLocal { .. } | SpeechRouteDecision::BaselineConfidential => {
            keep_named_parakeet_running(journal_path, speech_runtime);
            let waits_with = match (&resolved, unit_opt, audio_path.file_name()) {
                (ResolvedSpeechLanguage::Known { tag, origin, .. }, Some(unit), Some(raw_name))
                    if bound_record.is_none()
                        && !names_parakeet(speech_runtime)
                        && parakeet_runs_in_a_server(speech_runtime) =>
                {
                    raw_name.to_str().map(|raw_name| WaitingLanguage {
                        unit,
                        raw_name: raw_name.to_owned(),
                        language: (*tag).to_owned(),
                        origin: *origin,
                    })
                }
                _ => None,
            };
            Ok(AdmittedSpeechRoute::Baseline {
                guard: SpeechPublicationGuard {
                    unit_id: unit_id_opt,
                    expected_intent,
                    registered_demand: pack_asked_for,
                    enforce_intent_lock: enforce_lock_now,
                    input_sha256,
                    input_size,
                },
                waits_with,
            })
        }
        SpeechRouteDecision::Wait(wait)
            if resolved.is_baseline() && wait.state == HostPackReadinessState::LaneDisabled =>
        {
            // Baseline European speech with disabled local lane flows into existing
            // `resolve_default_backend` so existing `SttSurface` / memory-hold behavior holds.
            Ok(AdmittedSpeechRoute::Baseline {
                guard: SpeechPublicationGuard {
                    unit_id: unit_id_opt,
                    expected_intent,
                    registered_demand: None,
                    enforce_intent_lock: enforce_lock_now,
                    input_sha256,
                    input_size,
                },
                waits_with: None,
            })
        }
        SpeechRouteDecision::AdditionalLocal {
            language_tag,
            profile_id,
            demand,
            generation,
        } => match speech_runtime.readiness.acquire_generation_lease(&demand) {
            Ok(lease) => Ok(AdmittedSpeechRoute::AdditionalLocal {
                language_tag,
                profile_id,
                lease: Some(lease),
                guard: SpeechPublicationGuard {
                    unit_id: unit_id_opt,
                    expected_intent,
                    registered_demand: Some(demand),
                    enforce_intent_lock: true,
                    input_sha256,
                    input_size,
                },
            }),
            Err(_snapshot) => {
                if policy.auto_download
                    && !policy.is_suppressed(language_tag)
                    && let Some(unit_id) = unit_id_opt.as_deref()
                {
                    let claimant_id = claimant_id_for(journal_path, unit_id);
                    let _ = speech_runtime
                        .readiness
                        .ensure_demand(&demand, &claimant_id);
                }
                let error = TranscribeError::SpeechPrerequisiteDeferred {
                    reason: "speech_pack_generation_unavailable".to_owned(),
                    detail: crate::TranscribeDetail::from(format!(
                        "speech pack generation '{}' was unavailable for leasing",
                        generation.generation_id
                    )),
                };
                emit_event(
                    audio_path,
                    journal_path,
                    TranscribedOutcome::Deferred,
                    Some("speech_pack_generation_unavailable"),
                    Some("SpeechPrerequisiteDeferred"),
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
                Err(error)
            }
        },
        SpeechRouteDecision::HostedAdditional {
            language_tag,
            profile_id,
        } => Ok(AdmittedSpeechRoute::HostedAdditional {
            language_tag,
            profile_id,
            guard: SpeechPublicationGuard {
                unit_id: unit_id_opt,
                expected_intent,
                registered_demand: None,
                enforce_intent_lock: true,
                input_sha256,
                input_size,
            },
        }),
        SpeechRouteDecision::Wait(wait) => {
            let error = TranscribeError::SpeechPrerequisiteDeferred {
                reason: wait.reason_code.to_owned(),
                // Only a run that named Parakeet leaves the download to the owner.
                detail: if wait.reason_code == PARAKEET_NOT_INSTALLED && !waits_for_parakeet {
                    crate::TranscribeDetail::message(
                        "journal.cli.transcribe.parakeet.not.installed",
                        [],
                    )
                } else {
                    crate::TranscribeDetail::from(format!(
                        "speech prerequisite wait: {}",
                        wait.reason_code
                    ))
                },
            };
            emit_event(
                audio_path,
                journal_path,
                TranscribedOutcome::Deferred,
                Some(wait.reason_code),
                Some("SpeechPrerequisiteDeferred"),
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
            Err(error)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn lock_speech_for_commit<'a>(
    guard: &SpeechPublicationGuard,
    journal_path: &Path,
    output: &Path,
    audio_path: &Path,
    admitted_retry: bool,
    context_attempt: Option<&solstone_core_system::work_retry::Attempt>,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
    timings: &Timings,
    audio_seconds: Option<f64>,
    reduced_seconds: Option<f64>,
    vad: Option<&solstone_core_observe_audio::VadResult>,
    commit: solstone_core_segment::output_attempt::SegmentCommit<'a>,
    writes_words: bool,
) -> Result<
    (
        solstone_core_segment::output_attempt::SegmentCommit<'a>,
        Option<(solstone_core_journal_io::FileLock, bool)>,
    ),
    TranscribeError,
> {
    match guard.lock_and_verify_for_commit(journal_path, audio_path, writes_words) {
        Ok(intent_lock) => Ok((commit, intent_lock)),
        Err(error @ TranscribeError::SpeechPrerequisiteDeferred { .. }) => {
            drop(commit);
            if admitted_retry || context_attempt.is_some() {
                release_uncommitted_retry_attempt(
                    journal_path,
                    output,
                    context_attempt,
                    audio_path,
                    checkpoint,
                )?;
            }
            emit_event(
                audio_path,
                journal_path,
                TranscribedOutcome::Deferred,
                Some(backend_error_reason(&error)),
                Some("SpeechPrerequisiteDeferred"),
                Some(&error),
                None,
                None,
                None,
                audio_seconds,
                reduced_seconds,
                None,
                timings,
                vad,
            );
            Err(error)
        }
        Err(error) => Err(error),
    }
}

fn release_uncommitted_retry_attempt(
    journal_path: &Path,
    output: &Path,
    context_attempt: Option<&solstone_core_system::work_retry::Attempt>,
    audio_path: &Path,
    checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
) -> Result<(), TranscribeError> {
    solstone_core_system::work_retry::raw::release_uncommitted_for_output_checked(
        journal_path,
        output,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
        context_attempt,
        &|| checkpoint().map_err(|error| error.to_string()),
    )
    .map_err(|detail| {
        checkpoint()
            .err()
            .unwrap_or_else(|| TranscribeError::ProcessingClaim {
                path: audio_path.to_path_buf(),
                detail: detail.into(),
            })
    })
}

fn source_output_is_exhausted_failed(audio_path: &Path, input_size: u64) -> bool {
    let Some(segment_dir) = audio_path.parent() else {
        return false;
    };
    let Some(raw_name) = audio_path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    solstone_core_system::speech_routing::source_is_exhausted_failed(
        segment_dir,
        raw_name,
        input_size,
    )
}

fn map_additional_recognize_error(error: AdditionalRecognizeError) -> TranscribeError {
    match error {
        AdditionalRecognizeError::PrerequisiteUnavailable { reason, detail } => {
            TranscribeError::SpeechPrerequisiteDeferred {
                reason: reason.to_owned(),
                detail: crate::TranscribeDetail::from(detail),
            }
        }
        AdditionalRecognizeError::Cancelled => TranscribeError::Cancelled,
        AdditionalRecognizeError::DecodeFailed { reason, detail } => {
            TranscribeError::AdditionalSpeechFailure {
                reason: reason.to_owned(),
                detail: crate::TranscribeDetail::from(detail),
            }
        }
    }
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
        #[cfg(windows)]
        generation,
    )
}

/// VAD over the voice-only masked audio, through the same transport as the first VAD.
pub(crate) fn masked_audio_vad(
    audio: &[f32],
    config: &JournalConfigRead,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<solstone_core_observe_audio::VadResult, TranscribeError> {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(vad) = PROCESSING_TEST_MASKED_VAD.with(|result| result.borrow_mut().take()) {
        return Ok(vad);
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
        if !combined.text.is_empty()
            && !transcript.text.is_empty()
            && !combined.text.ends_with(char::is_whitespace)
            && !transcript.text.starts_with(char::is_whitespace)
            && transcript.spans.first().is_none_or(|span| {
                span.precision == crate::speech::Precision::Word
                    || span.text.starts_with(char::is_whitespace)
            })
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
        | TranscribeError::ConfidentialDeferred { reason, .. }
        | TranscribeError::SpeechPrerequisiteDeferred { reason, .. }
        | TranscribeError::AdditionalSpeechFailure { reason, .. } => reason,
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
    let output = (outcome == TranscribedOutcome::Transcribed).then(|| {
        journal_relative(
            journal_path,
            &solstone_core_segment::glow::output(audio_path),
        )
    });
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

/// What a recording's own process would have found in its environment. `None` until this
/// process has run more than one recording, when the environment still describes the first.
static LATER_RECORDING: std::sync::RwLock<Option<RecordingEnvironment>> =
    std::sync::RwLock::new(None);

#[derive(Clone, Debug, Default)]
pub(crate) struct RecordingEnvironment {
    pub(crate) segment_meta: Option<String>,
    pub(crate) queue_wait_ms: Option<String>,
}

/// Describe the recording about to run, in place of the one this process was started for.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn set_later_recording(environment: RecordingEnvironment) {
    // `peak_rss_mib` reads the highest value since this process started. "5" starts it
    // again from what is resident now, so one recording's peak isn't reported for another.
    #[cfg(target_os = "linux")]
    if let Err(error) = fs::write("/proc/self/clear_refs", "5") {
        log::warn!("peak memory still includes earlier recordings: {error}");
    }
    *LATER_RECORDING
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(environment);
}

fn recording_value(
    name: &str,
    later: impl FnOnce(&RecordingEnvironment) -> Option<&String>,
) -> Option<String> {
    match &*LATER_RECORDING
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
    {
        Some(environment) => later(environment).cloned(),
        None => std::env::var(name).ok(),
    }
}

pub(crate) fn queue_wait_ms() -> Option<u64> {
    recording_value("SOL_QUEUE_WAIT_MS", |later| later.queue_wait_ms.as_ref())?
        .parse()
        .ok()
}
pub(crate) fn segment_meta() -> Option<Map<String, Value>> {
    recording_value("SEGMENT_META", |later| later.segment_meta.as_ref())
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

    if let Some(item) = solstone_core_segment::glow::input(path) {
        return base.saturating_add(item.at_ms.saturating_mul(1000));
    }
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
        .filter(|name| solstone_core_journal_io::is_segment_key(name))
        .map(str::to_owned)
}
pub(crate) fn day_from_path(path: &Path) -> Option<String> {
    path.components()
        .filter_map(|component| component.as_os_str().to_str())
        .find(|part| solstone_core_journal_io::is_day_key(part))
        .map(str::to_owned)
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

/// Publish an empty transcript that names its reason. The original is not touched.
pub(crate) fn write_empty(
    facts: &InputFacts,
    reason: EmptyReason,
    redo: bool,
    sound_tags: Option<&Value>,
    sound_tag_status: Option<&solstone_core_local::install::capability_status::CapabilityStatus>,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> Result<TerminalOutcome, TranscribeError> {
    terminal_empty(
        facts,
        reason,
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
        return write_empty(
            facts,
            EmptyReason::NoDecodableAudio,
            redo || jsonl_path.exists(),
            None,
            None,
            attempt,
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
    // Neither an overload nor a Parakeet that isn't up yet says anything about the recording.
    let counts = !matches!(
        processing["reason_code"].as_str(),
        Some(crate::overload::REASON | "server_not_ready" | "no_port")
    );
    processing["attempts"] = json!(if !counts {
        let held = prior_header
            .as_ref()
            .is_some_and(solstone_core_processing_record::is_failure_exhausted);
        crate::overload::attempts_after(base, held)
    } else {
        base + 1
    });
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
    let jsonl = solstone_core_segment::glow::output(&facts.path);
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
        solstone_core_segment::glow::output(audio_path),
        solstone_core_segment::glow::output(audio_path).with_extension(
            if solstone_core_segment::glow::is_input(audio_path) {
                "gnpz"
            } else {
                "npz"
            },
        ),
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
        BackendErrorContext, EmptyReason, InputFacts, TerminalOutcome, capture_input_facts,
        decode_failure, emit_backend_error, merge_record_extra, remove_orphan_npz, terminal_empty,
        transcript_paths, write_empty, write_failed_record,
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
                        write_empty(&facts, EmptyReason::NoSpeech, admitted, None, None, None)
                            .unwrap();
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
                            write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None)?;
                        }
                        "stt" => {
                            write_empty(
                                &facts,
                                EmptyReason::NoTranscript,
                                false,
                                None,
                                None,
                                None,
                            )?;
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
                        write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None)
                            .unwrap();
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoSpeech,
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoSpeech,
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoTranscript,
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoTranscript,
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
            write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None).unwrap(),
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
            write_empty(&facts, EmptyReason::NoTranscript, false, None, None, None).unwrap(),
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoSpeech,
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
            write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None).unwrap(),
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
            write_empty(
                &facts,
                EmptyReason::NoSpeech,
                false,
                Some(&sound_tags),
                None,
                None
            )
            .unwrap(),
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
            write_empty(
                &facts,
                EmptyReason::NoSpeech,
                false,
                None,
                Some(&status_missing),
                None
            )
            .unwrap(),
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
            write_empty(
                &facts,
                EmptyReason::NoSpeech,
                true,
                None,
                Some(&status_changed),
                None
            )
            .unwrap(),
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
                write_empty(
                    &facts,
                    EmptyReason::NoTranscript,
                    replaces,
                    None,
                    None,
                    None,
                )
                .unwrap();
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
                    write_empty(
                        &facts,
                        EmptyReason::NoTranscript,
                        replaces,
                        None,
                        None,
                        None,
                    )
                    .unwrap();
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
            assert_eq!(record["attempts"], 2, "it still has a try");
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
        write_empty(&facts, EmptyReason::NoTranscript, true, None, None, None).unwrap();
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
            write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None).unwrap(),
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

        let error = terminal_empty(
            &facts,
            EmptyReason::NoSpeech,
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

        write_empty(&facts, EmptyReason::NoSpeech, false, None, None, None).unwrap();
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

    #[cfg(feature = "full-tests")]
    mod speech_routing_stage_tests {
        use std::fs;
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};

        use serde_json::{Value, json};
        use solstone_core_journal_config::JournalConfigRead;
        use solstone_core_journal_config::speech_language::{
            ActiveSpeechLane, ReleaseCatalog, ReleaseOfferState, SpeechTimingPrecision,
        };
        use solstone_core_observe_audio::{VadResult, audio_to_wav_bytes};
        use solstone_core_processing_record::vocab;
        use solstone_core_spp_ratls::AttestationStateStore;
        use solstone_core_system::speech_routing::{
            GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechReadiness,
            HostedSpeechCapabilities, InstalledPackGeneration, MeteredConnectionState,
            PARAKEET_NOT_INSTALLED, PackDemand, PackTransferEstimate, PackUpdateStatus,
            RetargetRequest, SpeechWakeCoordinator, SpeechWakeEnvelope, SpeechWakeSink,
            hash_raw_file, intent_dir, intent_dir_exists, intent_path, retarget_pending_source,
            unit_for_segment_raw,
        };
        use solstone_core_system::work_retry;

        use crate::TranscribeError;
        use crate::additional_recognizer::{
            AdditionalProvenance, AdditionalRecognizeError, AdditionalSessionRequest,
            AdditionalSpeechRecognizer, AdditionalSpeechSession, SpeechRuntime,
            UnavailableAdditionalRecognizer,
        };
        use crate::speech::{ModelInfo, Precision, Recognition, SpeechSpan};
        use crate::stage::{
            PROCESSING_TEST_MASKED_VAD, PROCESSING_TEST_SOUND_TAGS, PROCESSING_TEST_SPEAKERS,
            PROCESSING_TEST_VAD, ProcessOutcome, process_one_with_speech_runtime,
            set_before_processing_commit,
        };

        fn read_jsonl_lines(path: &Path) -> Vec<Value> {
            fs::read_to_string(path)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap())
                .collect()
        }

        fn config_read(value: Value) -> JournalConfigRead {
            JournalConfigRead {
                present: true,
                sha256: None,
                config: value.as_object().cloned(),
            }
        }

        fn write_wav(path: &Path, seconds: usize) {
            let samples = vec![0.05_f32; 16_000 * seconds];
            fs::write(path, audio_to_wav_bytes(&samples, 16_000).unwrap()).unwrap();
        }

        fn install_vad(vad: VadResult) {
            PROCESSING_TEST_VAD.with(|cell| *cell.borrow_mut() = Some(vad));
        }

        fn install_passthrough_speakers(on_enter: impl FnOnce() + 'static) {
            PROCESSING_TEST_SPEAKERS.with(|cell| {
                *cell.borrow_mut() = Some(Box::new(move |restored| {
                    on_enter();
                    Ok(crate::speakers::SpeakerAnalyzeResult {
                        statements: restored.to_vec(),
                        embedding_payload: None,
                        speaker_evidence: "none".to_owned(),
                        speaker_evidence_multi_fraction: 0.0,
                        overlap_fraction: 0.0,
                        statement_labels: None,
                        turn_ranges: None,
                        overlap_ranges: None,
                    })
                }));
            });
        }

        fn run_stage(
            audio_path: &Path,
            journal_path: &Path,
            explicit_backend: Option<&str>,
            config: &JournalConfigRead,
            retry: Option<&work_retry::RetryContext>,
            runtime: &SpeechRuntime<'_>,
        ) -> Result<ProcessOutcome, TranscribeError> {
            run_stage_with_redo(
                false,
                audio_path,
                journal_path,
                explicit_backend,
                config,
                retry,
                runtime,
            )
        }

        fn run_stage_with_redo(
            redo: bool,
            audio_path: &Path,
            journal_path: &Path,
            explicit_backend: Option<&str>,
            config: &JournalConfigRead,
            retry: Option<&work_retry::RetryContext>,
            runtime: &SpeechRuntime<'_>,
        ) -> Result<ProcessOutcome, TranscribeError> {
            let attestation = AttestationStateStore::new();
            process_one_with_speech_runtime(
                solstone_core_cli_copy::ENGLISH,
                audio_path,
                journal_path,
                redo,
                explicit_backend,
                config,
                &attestation,
                #[cfg(windows)]
                &solstone_core_system::process::ChildLaunchContext::default(),
                #[cfg(all(feature = "embedded", unix))]
                None,
                retry,
                runtime,
            )
        }

        struct LeaseDropCounter(Arc<AtomicUsize>);
        impl Drop for LeaseDropCounter {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }

        struct FakeReadiness {
            state: Mutex<HostPackReadinessState>,
            generation_id: Mutex<Option<String>>,
            probe_calls: AtomicUsize,
            ensure_calls: Mutex<Vec<(String, PackDemand)>>,
            withdraw_calls: Mutex<Vec<(String, PackDemand)>>,
            active_leases: Arc<AtomicUsize>,
            parakeet: bool,
        }

        impl FakeReadiness {
            fn new(state: HostPackReadinessState, generation_id: Option<&str>) -> Self {
                Self {
                    state: Mutex::new(state),
                    generation_id: Mutex::new(generation_id.map(str::to_owned)),
                    probe_calls: AtomicUsize::new(0),
                    ensure_calls: Mutex::new(Vec::new()),
                    withdraw_calls: Mutex::new(Vec::new()),
                    active_leases: Arc::new(AtomicUsize::new(0)),
                    parakeet: true,
                }
            }

            fn set_ready(&self, generation_id: &str) {
                *self.state.lock().unwrap() = HostPackReadinessState::Ready;
                *self.generation_id.lock().unwrap() = Some(generation_id.to_owned());
            }
        }

        impl HostSpeechReadiness for FakeReadiness {
            fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
                self.probe_calls.fetch_add(1, Ordering::SeqCst);
                let state = *self.state.lock().unwrap();
                let usable_generation = if state == HostPackReadinessState::Ready {
                    self.generation_id
                        .lock()
                        .unwrap()
                        .clone()
                        .map(|generation_id| InstalledPackGeneration {
                            generation_id,
                            family_id: demand.family_id.clone(),
                            profile_id: demand.profile_id.clone(),
                            host_bundle_path: Some(PathBuf::from("/fake/host/bundle/indic")),
                            revision: Some("r1".to_owned()),
                            verified_members: Vec::new(),
                        })
                } else {
                    None
                };
                HostPackSnapshot {
                    state,
                    usable_generation,
                    predecessor_usable: false,
                    update_status: PackUpdateStatus::None,
                    upgrade_error_code: None,
                    metered_connection: MeteredConnectionState::Unmetered,
                    metered_detection_supported: true,
                    transfer: PackTransferEstimate::partial_model_only(Some(660_678_093)),
                    disk_used_bytes: if state == HostPackReadinessState::Ready {
                        660_678_093
                    } else {
                        0
                    },
                    reclaimable_bytes: if state == HostPackReadinessState::Ready {
                        660_678_093
                    } else {
                        0
                    },
                    peak_install_bytes: Some(1_400_000_000),
                    shared_with_other_languages: false,
                    shared_with_other_journals: false,
                    rollback_available: false,
                    notices_available: state == HostPackReadinessState::Ready,
                    operation_id: None,
                    operation_epoch: 0,
                    claim_epoch: None,
                    reason_code: None,
                }
            }

            fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
                self.ensure_calls
                    .lock()
                    .unwrap()
                    .push((claimant_id.to_owned(), demand.clone()));
                self.probe(demand)
            }

            fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
                self.withdraw_calls
                    .lock()
                    .unwrap()
                    .push((claimant_id.to_owned(), demand.clone()));
            }

            fn acquire_generation_lease(
                &self,
                demand: &PackDemand,
            ) -> Result<GenerationLease, HostPackSnapshot> {
                let snap = self.probe(demand);
                let Some(generation) = snap.usable_generation.clone() else {
                    return Err(snap);
                };
                self.active_leases.fetch_add(1, Ordering::SeqCst);
                let guard = Arc::new(LeaseDropCounter(Arc::clone(&self.active_leases)));
                Ok(GenerationLease::new(generation, guard))
            }

            fn parakeet_installed(&self) -> bool {
                self.parakeet
            }
        }

        #[derive(Clone, Copy)]
        enum FakeRecognizerMode {
            TokenStarts,
            NoWords,
            PrecisionMismatch,
            PrerequisiteUnavailable,
        }

        struct FakeRecognizer {
            mode: FakeRecognizerMode,
            open_calls: Arc<AtomicUsize>,
            window_calls: Arc<AtomicUsize>,
            active_leases: Arc<AtomicUsize>,
            observed_leases_in_window: Arc<Mutex<Vec<usize>>>,
        }

        struct FakeSession {
            mode: FakeRecognizerMode,
            language_tag: String,
            profile_id: String,
            window_calls: Arc<AtomicUsize>,
            active_leases: Arc<AtomicUsize>,
            observed_leases_in_window: Arc<Mutex<Vec<usize>>>,
        }

        impl AdditionalSpeechSession for FakeSession {
            fn recognize_window(
                &mut self,
                _pcm_16k_mono: &[f32],
                _checkpoint: &dyn Fn() -> Result<(), TranscribeError>,
            ) -> Result<Recognition, AdditionalRecognizeError> {
                self.window_calls.fetch_add(1, Ordering::SeqCst);
                self.observed_leases_in_window
                    .lock()
                    .unwrap()
                    .push(self.active_leases.load(Ordering::SeqCst));
                match self.mode {
                    FakeRecognizerMode::PrerequisiteUnavailable => {
                        Err(AdditionalRecognizeError::PrerequisiteUnavailable {
                            reason: "speech_pack_failed_runtime",
                            detail: "simulated mid-attempt runtime disappearance".to_owned(),
                        })
                    }
                    FakeRecognizerMode::TokenStarts => Ok(Recognition {
                        text: "నమస్కారం".to_owned(),
                        spans: vec![
                            SpeechSpan {
                                precision: Precision::Token,
                                text: "నమ".to_owned(),
                                start: 0.0,
                                end: 0.0,
                                probability: None,
                            },
                            SpeechSpan {
                                precision: Precision::Token,
                                text: "స్కారం".to_owned(),
                                start: 0.12,
                                end: 0.12,
                                probability: None,
                            },
                        ],
                    }),
                    FakeRecognizerMode::NoWords => Ok(Recognition {
                        text: String::new(),
                        spans: Vec::new(),
                    }),
                    FakeRecognizerMode::PrecisionMismatch => Ok(Recognition {
                        text: "mismatched".to_owned(),
                        spans: vec![SpeechSpan {
                            precision: Precision::Word,
                            text: "mismatched".to_owned(),
                            start: 0.0,
                            end: 0.3,
                            probability: None,
                        }],
                    }),
                }
            }

            fn model_info(&self) -> ModelInfo {
                ModelInfo {
                    model: "indic-conformer-600m".to_owned(),
                    device: "cpu".to_owned(),
                    compute_type: "int8".to_owned(),
                }
            }

            fn provenance(&self) -> AdditionalProvenance {
                AdditionalProvenance {
                    spoken_tag: self.language_tag.clone(),
                    timing_precision: SpeechTimingPrecision::TokenStarts,
                    profile_id: self.profile_id.clone(),
                    allows_untimed_windows: false,
                }
            }
        }

        impl AdditionalSpeechRecognizer for FakeRecognizer {
            fn open_session<'a>(
                &self,
                request: AdditionalSessionRequest<'a>,
            ) -> Result<Box<dyn AdditionalSpeechSession + 'a>, AdditionalRecognizeError>
            {
                self.open_calls.fetch_add(1, Ordering::SeqCst);
                Ok(Box::new(FakeSession {
                    mode: self.mode,
                    language_tag: request.language_tag.to_owned(),
                    profile_id: request.profile_id.to_owned(),
                    window_calls: Arc::clone(&self.window_calls),
                    active_leases: Arc::clone(&self.active_leases),
                    observed_leases_in_window: Arc::clone(&self.observed_leases_in_window),
                }))
            }
        }

        #[test]
        fn dark_baseline_and_dark_follow_mode_create_zero_intent_state_and_touch_zero_readiness() {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("120000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("mic_audio.wav");
            write_wav(&wav, 1);

            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let dark_catalog = ReleaseCatalog::dark();
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let runtime = SpeechRuntime {
                catalog: &dark_catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };

            // 1. Dark European journal: silent VAD publishes baseline empty terminal with zero
            //    config/speech-intent directory and zero readiness calls.
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.0,
                speech_segments: Vec::new(),
                has_speech: false,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let cfg_en = config_read(json!({"identity": {"language": "en-US"}}));
            let outcome = run_stage(&wav, root, Some("parakeet"), &cfg_en, None, &runtime).unwrap();
            assert_eq!(outcome, ProcessOutcome::Preserved);
            assert!(!intent_dir_exists(root));
            assert_eq!(readiness.probe_calls.load(Ordering::SeqCst), 0);
            assert!(readiness.ensure_calls.lock().unwrap().is_empty());
            let header = &read_jsonl_lines(&wav.with_extension("jsonl"))[0];
            assert!(header.get("speech_provenance").is_none());

            // 2. Dark follow-mode with identity.language = "te" and unset transcribe.language
            //    preserves legacy baseline behavior instead of trapping in waits.
            let wav2 = seg.join("mic2_audio.wav");
            write_wav(&wav2, 1);
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.0,
                speech_segments: Vec::new(),
                has_speech: false,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let cfg_te_follow = config_read(json!({"identity": {"language": "te"}}));
            let outcome2 = run_stage(
                &wav2,
                root,
                Some("parakeet"),
                &cfg_te_follow,
                None,
                &runtime,
            )
            .unwrap();
            assert_eq!(outcome2, ProcessOutcome::Preserved);
            assert!(!intent_dir_exists(root));
            assert_eq!(readiness.probe_calls.load(Ordering::SeqCst), 0);

            // 3. Explicit transcribe.language = "te" on dark build waits visibly (exit 69),
            //    never silently coercing to English.
            let wav3 = seg.join("mic3_audio.wav");
            write_wav(&wav3, 1);
            let cfg_te_explicit = config_read(json!({"transcribe": {"language": "te"}}));
            let err = run_stage(
                &wav3,
                root,
                Some("parakeet"),
                &cfg_te_explicit,
                None,
                &runtime,
            )
            .unwrap_err();
            assert_eq!(err.exit_code(), 69);
            assert!(!wav3.with_extension("jsonl").exists());
        }

        #[test]
        fn indonesian_requests_its_pack_unless_it_is_switched_off_or_not_offered() {
            use solstone_core_system::speech_routing::list_intents;

            // (catalog, config, wait reason, pack requested)
            for (catalog, config, waits_with, requests_pack) in [
                (
                    ReleaseCatalog::dark(),
                    json!({"identity": {"language": "id"}}),
                    None,
                    false,
                ),
                (
                    ReleaseCatalog::default(),
                    json!({"transcribe": {"language": "id"}}),
                    Some(HostPackReadinessState::NotInstalledAuto.defer_reason()),
                    true,
                ),
                (
                    ReleaseCatalog::default(),
                    json!({"transcribe": {
                        "speech_packs": {"suppressed_languages": ["id-ID"]},
                        "language": "id"
                    }}),
                    Some(HostPackReadinessState::Suppressed.defer_reason()),
                    false,
                ),
                (
                    ReleaseCatalog::default(),
                    json!({"identity": {"language": "id"}}),
                    Some(HostPackReadinessState::NotInstalledAuto.defer_reason()),
                    true,
                ),
            ] {
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path();
                let segment = root
                    .join("chronicle")
                    .join("20260812")
                    .join("field")
                    .join("120000_60");
                fs::create_dir_all(&segment).unwrap();
                let wav = segment.join("mic_audio.wav");
                write_wav(&wav, 1);
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 0.0,
                    speech_segments: Vec::new(),
                    has_speech: false,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                let hosted_caps = HostedSpeechCapabilities::production_default();
                let runtime = SpeechRuntime {
                    catalog: &catalog,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os: "linux",
                    arch: "x86_64",
                    named_backend: None,
                };
                let label = config.to_string();
                let result = run_stage(
                    &wav,
                    root,
                    Some("parakeet"),
                    &config_read(config),
                    None,
                    &runtime,
                );
                match waits_with {
                    None => {
                        assert_eq!(result.unwrap(), ProcessOutcome::Preserved, "{label}");
                        assert!(list_intents(root).0.is_empty(), "{label}");
                        assert!(!intent_dir_exists(root), "{label}");
                        assert_eq!(readiness.probe_calls.load(Ordering::SeqCst), 0, "{label}");
                    }
                    Some(expected) => {
                        let err = result.unwrap_err();
                        assert!(
                            matches!(&err, TranscribeError::SpeechPrerequisiteDeferred { reason, .. } if reason == expected),
                            "{label}: {err:?}"
                        );
                        let (records, _) = list_intents(root);
                        assert_eq!(records.len(), 1, "{label}");
                        assert_eq!(records[0].language, "id", "{label}");
                        assert!(!wav.with_extension("jsonl").exists(), "{label}");
                    }
                }
                let requested: Vec<_> = readiness
                    .ensure_calls
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|(_, demand)| demand.family_id.clone())
                    .collect();
                let expected: &[&str] = if requests_pack {
                    &["perkutut-0.6b-ext2"]
                } else {
                    &[]
                };
                assert_eq!(requested, expected, "{label}");
            }
        }

        fn silent_vad() -> VadResult {
            VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.0,
                speech_segments: Vec::new(),
                has_speech: false,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            }
        }

        fn field_recording(root: &Path) -> PathBuf {
            let segment = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("120000_60");
            fs::create_dir_all(&segment).unwrap();
            let wav = segment.join("mic_audio.wav");
            write_wav(&wav, 1);
            wav
        }

        /// The confidential lane of [`hosted_v2_config`] with only the journal's language set.
        fn journal_language_config(
            language: Option<&str>,
            confidential: bool,
        ) -> JournalConfigRead {
            let mut read = if confidential {
                hosted_v2_config(None)
            } else {
                config_read(json!({}))
            };
            if let (Some(language), Some(config)) = (language, read.config.as_mut()) {
                config.insert("identity".to_owned(), json!({ "language": language }));
            }
            read
        }

        #[test]
        fn a_waiting_languages_new_recording_waits_unheard_on_either_lane_until_offered() {
            use solstone_core_system::speech_routing::list_intents;

            // Records what would have been sent, for as long as the test runs.
            let _hook = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            // Not offered without a pack, and not offered with one.
            let catalogs = [
                ("no pack", ReleaseCatalog::dark()),
                (
                    "pack not offered",
                    ReleaseCatalog::dark()
                        .with_language_pack("ko", "ko-family", "ko-family-r1-ko")
                        .with_language_pack("ja", "ja-family", "ja-family-r1-ja")
                        .with_language_pack("mr", "mr-family", "mr-family-r1-mr")
                        .with_language_pack("vi", "vi-family", "vi-family-r1-vi")
                        .with_language_pack("ar", "ar-family", "ar-family-r1-ar"),
                ),
            ];
            for (name, catalog) in &catalogs {
                for confidential in [false, true] {
                    for (language, bound) in [
                        ("ko", "ko"),
                        ("ko-KR", "ko"),
                        ("ja", "ja"),
                        ("ja-JP", "ja"),
                        ("mr", "mr"),
                        ("mr-IN", "mr"),
                        ("vi", "vi"),
                        ("vi-VN", "vi"),
                        ("ar", "ar"),
                        ("ar-EG", "ar"),
                    ] {
                        let label = format!("{name}, confidential {confidential}, {language}");
                        let tmp = tempfile::tempdir().unwrap();
                        let root = tmp.path();
                        let wav = field_recording(root);
                        let readiness =
                            FakeReadiness::new(HostPackReadinessState::Ready, Some("g"));
                        let hosted_caps = HostedSpeechCapabilities::production_default();
                        let runtime = SpeechRuntime {
                            catalog,
                            readiness: &readiness,
                            hosted_caps: &hosted_caps,
                            recognizer: &UnavailableAdditionalRecognizer,
                            os: "linux",
                            arch: "x86_64",
                            named_backend: None,
                        };
                        // No VAD is installed: listening for speech would already fail this.
                        let err = run_stage(
                            &wav,
                            root,
                            Some(if confidential {
                                "confidential"
                            } else {
                                "parakeet"
                            }),
                            &journal_language_config(Some(language), confidential),
                            None,
                            &runtime,
                        )
                        .unwrap_err();
                        assert!(
                            matches!(&err, TranscribeError::SpeechPrerequisiteDeferred { reason, .. }
                                if reason == "speech_language_not_offered_yet"),
                            "{label}: {err:?}"
                        );
                        assert_eq!(err.exit_code(), 69, "{label}");
                        assert!(wav.is_file(), "{label}");
                        assert!(!wav.with_extension("jsonl").exists(), "{label}");
                        assert!(
                            crate::backend::confidential::take_confidential_sends().is_empty(),
                            "{label}"
                        );
                        assert!(readiness.ensure_calls.lock().unwrap().is_empty(), "{label}");
                        let (records, errors) = list_intents(root);
                        assert!(errors.is_empty(), "{label}: {errors:?}");
                        assert_eq!(records.len(), 1, "{label}");
                        assert_eq!(records[0].language, bound, "{label}");
                    }
                }
            }

            // The same journal in a language the service covers does send, so none above was missed.
            let tmp = tempfile::tempdir().unwrap();
            let wav = field_recording(tmp.path());
            let catalog = ReleaseCatalog::default();
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let runtime = SpeechRuntime {
                catalog: &catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.8,
                speech_segments: vec![(0.0, 0.8)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            install_passthrough_speakers(|| {});
            let outcome = run_stage(
                &wav,
                tmp.path(),
                Some("confidential"),
                &journal_language_config(Some("en-US"), true),
                None,
                &runtime,
            );
            assert_eq!(outcome.unwrap(), ProcessOutcome::Transcribed);
            assert_eq!(
                crate::backend::confidential::take_confidential_sends().len(),
                1
            );
        }

        /// What the added languages wait for never reaches a journal in another one.
        #[test]
        fn a_journal_waits_only_for_a_language_this_release_adds() {
            use solstone_core_journal_config::speech_language::OFFERED_LANGUAGE_TAGS;

            let others = [
                None,
                Some("en-US"),
                Some("de"),
                Some("zh-Hant"),
                Some("tlh"),
            ];
            for (language, waits) in others
                .into_iter()
                .map(|language| (language, false))
                .chain(OFFERED_LANGUAGE_TAGS.map(|tag| (Some(tag), true)))
            {
                let label = format!("{language:?}");
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path();
                let wav = field_recording(root);
                let catalog = ReleaseCatalog::for_target("linux", "x86_64");
                let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                let hosted_caps = HostedSpeechCapabilities::production_default();
                let runtime = SpeechRuntime {
                    catalog: &catalog,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os: "linux",
                    arch: "x86_64",
                    named_backend: None,
                };
                install_vad(silent_vad());
                let outcome = run_stage(
                    &wav,
                    root,
                    Some("parakeet"),
                    &journal_language_config(language, false),
                    None,
                    &runtime,
                );
                let saved = solstone_core_system::speech_routing::list_intents(root).0;
                assert_eq!(saved.len(), usize::from(waits), "{label}");
                if waits {
                    outcome.unwrap_err();
                    assert!(!wav.with_extension("jsonl").exists(), "{label}");
                    assert!(
                        !readiness.ensure_calls.lock().unwrap().is_empty(),
                        "{label}"
                    );
                } else {
                    assert_eq!(outcome.unwrap(), ProcessOutcome::Preserved, "{label}");
                    assert_eq!(readiness.probe_calls.load(Ordering::SeqCst), 0, "{label}");
                }
            }
        }

        #[test]
        fn a_journal_switched_to_another_language_is_not_held_by_what_waited_before() {
            use solstone_core_system::speech_routing::list_intents;

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let waiting = field_recording(root);
            let catalog = ReleaseCatalog::for_target("linux", "x86_64");
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let runtime = SpeechRuntime {
                catalog: &catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let run = |wav: &Path, language: &str| {
                install_vad(silent_vad());
                let config = journal_language_config(Some(language), false);
                run_stage(wav, root, Some("parakeet"), &config, None, &runtime)
            };
            run(&waiting, "mr").unwrap_err();
            assert_eq!(list_intents(root).0.len(), 1);

            for language in ["en-US", "de", "zh-Hant", "tlh"] {
                let new = waiting
                    .parent()
                    .unwrap()
                    .with_file_name(format!("13{:04}_60", language.len()))
                    .join("mic_audio.wav");
                fs::create_dir_all(new.parent().unwrap()).unwrap();
                write_wav(&new, 1);
                let outcome = run(&new, language);
                assert_eq!(outcome.unwrap(), ProcessOutcome::Preserved, "{language}");
                fs::remove_dir_all(new.parent().unwrap()).unwrap();
            }
            // The recording that was waiting still is.
            assert_eq!(list_intents(root).0.len(), 1);
            run(&waiting, "zh-Hant").unwrap_err();
        }

        #[derive(Default)]
        struct Woken(Mutex<Vec<SpeechWakeEnvelope>>);
        impl SpeechWakeSink for Woken {
            fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
                self.0.lock().unwrap().push(envelope.clone());
                Ok(())
            }
        }

        /// A pack another language put on disk. As in the live service, asking for it makes it
        /// ready and runs the wake before the answer comes back.
        struct PackOnDisk<'a> {
            readiness: FakeReadiness,
            root: &'a Path,
            config: &'a JournalConfigRead,
            catalog: &'a ReleaseCatalog,
            hosted_caps: &'a HostedSpeechCapabilities,
            os: &'a str,
            arch: &'a str,
        }

        impl HostSpeechReadiness for PackOnDisk<'_> {
            fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
                self.readiness.probe(demand)
            }

            fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
                self.readiness.set_ready("shared");
                SpeechWakeCoordinator::new().wake_runnable(
                    self.root,
                    self.config.config.as_ref(),
                    self.catalog,
                    &self.readiness,
                    self.hosted_caps,
                    &Woken::default(),
                    self.os,
                    self.arch,
                );
                self.readiness.ensure_demand(demand, claimant_id)
            }

            fn acquire_generation_lease(
                &self,
                demand: &PackDemand,
            ) -> Result<GenerationLease, HostPackSnapshot> {
                self.readiness.acquire_generation_lease(demand)
            }
        }

        #[test]
        fn a_pack_already_on_disk_is_used_at_once_instead_of_waited_for() {
            use solstone_core_system::speech_routing::list_intents;

            let hosted_caps = HostedSpeechCapabilities::production_default();
            for (os, arch, language) in [
                ("macos", "aarch64", "vi"),
                ("linux", "x86_64", "hi"),
                ("windows", "x86_64", "vi"),
            ] {
                let label = format!("{os} {language}");
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path();
                let wav = field_recording(root);
                let catalog = ReleaseCatalog::for_target(os, arch);
                let config = journal_language_config(Some(language), false);
                let pack = PackOnDisk {
                    readiness: FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None),
                    root,
                    config: &config,
                    catalog: &catalog,
                    hosted_caps: &hosted_caps,
                    os,
                    arch,
                };
                let open_calls = Arc::new(AtomicUsize::new(0));
                let recognizer = FakeRecognizer {
                    mode: FakeRecognizerMode::TokenStarts,
                    open_calls: Arc::clone(&open_calls),
                    window_calls: Arc::new(AtomicUsize::new(0)),
                    active_leases: Arc::clone(&pack.readiness.active_leases),
                    observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
                };
                let runtime = SpeechRuntime {
                    catalog: &catalog,
                    readiness: &pack,
                    hosted_caps: &hosted_caps,
                    recognizer: &recognizer,
                    os,
                    arch,
                    named_backend: None,
                };

                // The first recording, and then the same one done over: the wake finds words
                // beside it and drops its saved language.
                for (redo, opened) in [(false, 1), (true, 2)] {
                    *pack.readiness.state.lock().unwrap() =
                        HostPackReadinessState::NotInstalledAuto;
                    install_vad(VadResult {
                        speech_duration_s: 0.8,
                        speech_segments: vec![(0.0, 0.8)],
                        has_speech: true,
                        ..silent_vad()
                    });
                    install_passthrough_speakers(|| {});
                    let outcome =
                        run_stage_with_redo(redo, &wav, root, None, &config, None, &runtime);
                    assert_eq!(
                        outcome.unwrap_or_else(|error| panic!("{label} redo={redo}: {error:?}")),
                        ProcessOutcome::Transcribed,
                        "{label} redo={redo}"
                    );
                    assert_eq!(open_calls.load(Ordering::SeqCst), opened, "{label}");
                    let header = &read_jsonl_lines(&wav.with_extension("jsonl"))[0];
                    assert_eq!(header["speech_provenance"]["spoken_tag"], language);
                    assert_eq!(pack.readiness.active_leases.load(Ordering::SeqCst), 0);
                    assert!(list_intents(root).0.is_empty(), "{label} redo={redo}");
                }
            }
        }

        #[test]
        fn a_redo_keeps_its_new_words_when_a_wake_pass_clears_its_saved_language() {
            use solstone_core_system::speech_routing::{intent_dir, list_intents};

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().to_path_buf();
            let wav = field_recording(&root);
            let transcript = wav.with_extension("jsonl");
            let catalog = ReleaseCatalog::for_target("linux", "x86_64");
            let config = journal_language_config(Some("hi"), false);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::Ready, Some("shared"));
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::TokenStarts,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let runtime = SpeechRuntime {
                catalog: &catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let run = |redo: bool, speech: bool, before_commit: Box<dyn FnOnce()>| {
                install_vad(if speech {
                    VadResult {
                        speech_duration_s: 0.8,
                        speech_segments: vec![(0.0, 0.8)],
                        has_speech: true,
                        ..silent_vad()
                    }
                } else {
                    silent_vad()
                });
                install_passthrough_speakers(|| {});
                set_before_processing_commit(Some(before_commit));
                run_stage_with_redo(redo, &wav, &root, None, &config, None, &runtime)
            };
            let superseded = |outcome: Result<ProcessOutcome, TranscribeError>| {
                matches!(
                    outcome,
                    Err(TranscribeError::SpeechPrerequisiteDeferred { reason, .. })
                        if reason == "speech_intent_superseded"
                )
            };
            let wake_pass = || -> Box<dyn FnOnce()> {
                let (root, catalog, config) = (root.clone(), catalog.clone(), config.clone());
                Box::new(move || {
                    let report = SpeechWakeCoordinator::new().wake_runnable(
                        &root,
                        config.config.as_ref(),
                        &catalog,
                        &FakeReadiness::new(HostPackReadinessState::Ready, Some("shared")),
                        &HostedSpeechCapabilities::production_default(),
                        &Woken::default(),
                        "linux",
                        "x86_64",
                    );
                    assert_eq!(report.pruned_intents, 1);
                })
            };

            // With no words yet, a language that is gone stops the run.
            let saved = intent_dir(&root);
            let outcome = run(
                false,
                true,
                Box::new(move || fs::remove_dir_all(saved).unwrap()),
            );
            assert!(superseded(outcome));
            assert!(!transcript.exists());

            let outcome = run(false, true, Box::new(|| {}));
            assert_eq!(outcome.unwrap(), ProcessOutcome::Transcribed);

            let outcome = run(true, true, wake_pass());
            assert_eq!(outcome.unwrap(), ProcessOutcome::Transcribed);
            assert_eq!(recognizer.open_calls.load(Ordering::SeqCst), 3);
            assert!(list_intents(&root).0.is_empty());

            // A redo that ends without words leaves the ones already there.
            let words = fs::read(&transcript).unwrap();
            assert!(superseded(run(true, false, wake_pass())));
            assert_eq!(fs::read(&transcript).unwrap(), words);
        }

        #[test]
        fn a_waiting_korean_recording_is_woken_and_transcribed_once_korean_is_offered() {
            use solstone_core_system::speech_routing::list_intents;

            let registered =
                ReleaseCatalog::dark().with_language_pack("ko", "ko-family", "ko-family-r1-ko");
            let offered = registered
                .clone()
                .with_language_release_state("ko", ReleaseOfferState::Available);
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let wav = field_recording(root);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::TokenStarts,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let runtime_with = |catalog| SpeechRuntime {
                catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let wake = |catalog: &ReleaseCatalog, config: &JournalConfigRead| {
                let woken = Woken::default();
                let report = SpeechWakeCoordinator::new().wake_runnable(
                    root,
                    config.config.as_ref(),
                    catalog,
                    &readiness,
                    &hosted_caps,
                    &woken,
                    "linux",
                    "x86_64",
                );
                (report, woken.0.into_inner().unwrap())
            };
            let config = config_read(json!({"identity": {"language": "ko"}}));
            run_stage(&wav, root, None, &config, None, &runtime_with(&registered)).unwrap_err();
            readiness.set_ready("gen-ko");
            let (report, woken) = wake(&registered, &config);
            assert_eq!((report.waiting_files, woken.len()), (1, 0));

            let (_, woken) = wake(&offered, &config);
            assert_eq!(woken.len(), 1);
            assert_eq!(woken[0].files, ["mic_audio.wav"]);

            install_vad(VadResult {
                speech_duration_s: 0.8,
                speech_segments: vec![(0.0, 0.8)],
                has_speech: true,
                ..silent_vad()
            });
            install_passthrough_speakers(|| {});
            let outcome =
                run_stage(&wav, root, None, &config, None, &runtime_with(&offered)).unwrap();
            assert_eq!(outcome, ProcessOutcome::Transcribed);
            let header = &read_jsonl_lines(&wav.with_extension("jsonl"))[0];
            assert_eq!(header["speech_provenance"]["spoken_tag"], "ko");
            assert!(list_intents(root).0.is_empty());
        }

        /// The command falls back to this computer's engine when the service can't be reached. That is
        /// not the owner moving their audio here.
        #[test]
        fn an_added_language_waits_when_the_service_chosen_for_audio_cannot_be_reached() {
            let mut config = hosted_v2_config(None);
            let stored = config.config.as_mut().unwrap();
            stored.insert("identity".to_owned(), json!({ "language": "hi" }));
            stored["providers"]["local"]
                .as_object_mut()
                .unwrap()
                .remove("credential");
            let settled = |available| {
                crate::backend::resolve_default_backend(
                    None,
                    Some("parakeet"),
                    Some(available),
                    Some(2),
                    crate::backend::confidential::confidential_channel_plausible(&config),
                    crate::config::confidential_audio_enabled(&config),
                )
            };
            assert_eq!(settled(u64::MAX).unwrap().backend, "parakeet");

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("config").join("journal.json"),
                serde_json::to_vec(config.config.as_ref().unwrap()).unwrap(),
            )
            .unwrap();
            let wav = field_recording(root);
            // Short of memory there is no engine at all, and the same recording still only waits.
            assert!(settled(1).is_err());
            assert!(super::super::recording_waits_for_its_language(
                root, &wav, &config
            ));

            let catalog = ReleaseCatalog::default();
            let hosted_caps = HostedSpeechCapabilities::production_default();
            for (named_backend, state, asked) in [
                (None, HostPackReadinessState::HostedUnavailable, 0),
                (
                    Some("parakeet"),
                    HostPackReadinessState::NotInstalledAuto,
                    1,
                ),
            ] {
                let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                let runtime = SpeechRuntime {
                    catalog: &catalog,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os: "linux",
                    arch: "x86_64",
                    named_backend,
                };
                let error =
                    run_stage(&wav, root, Some("parakeet"), &config, None, &runtime).unwrap_err();
                assert!(
                    matches!(&error, TranscribeError::SpeechPrerequisiteDeferred { reason, .. }
                        if reason == state.defer_reason()),
                    "{named_backend:?}: {error:?}"
                );
                assert_eq!(
                    readiness.ensure_calls.lock().unwrap().len(),
                    asked,
                    "{named_backend:?}"
                );
            }
        }

        #[test]
        fn speech_a_pack_has_no_words_for_is_logged_without_saying_what_it_was() {
            let speech = VadResult {
                speech_duration_s: 12.34,
                speech_segments: vec![(0.0, 4.0), (5.0, 13.34)],
                has_speech: true,
                ..silent_vad()
            };
            let nothing = Recognition {
                spans: Vec::new(),
                text: String::new(),
            };
            let line = |recognition: &Recognition, on_purpose, vad: &VadResult| {
                super::super::speech_without_words(
                    recognition,
                    on_purpose,
                    "cohere-nano-ext",
                    "en-US",
                    vad,
                )
            };
            assert_eq!(
                line(&nothing, false, &speech).unwrap(),
                "speech pack returned no words for detected speech: engine=cohere-nano-ext \
                 language=en-US speech_s=12.3 intervals=2"
            );
            // The pack left the windows empty itself, nobody spoke, or there are words.
            assert_eq!(line(&nothing, true, &speech), None);
            assert_eq!(line(&nothing, false, &silent_vad()), None);
            let words = Recognition {
                spans: vec![SpeechSpan {
                    precision: Precision::Token,
                    text: "hello".to_owned(),
                    start: 0.0,
                    end: 0.5,
                    probability: None,
                }],
                text: "hello".to_owned(),
            };
            assert_eq!(line(&words, false, &speech), None);
        }

        /// English has a pack and Parakeet. Which of them takes a recording, what is asked for, and
        /// whether the owner naming Parakeet makes the service keep it.
        #[test]
        fn english_goes_to_its_pack_to_parakeet_or_waits() {
            use HostPackReadinessState::{NotInstalledAuto, NotInstalledManual, Ready};
            let asked_for_parakeet = |root: &Path| root.join("health/parakeet-asked-for").exists();
            let hosted_caps = HostedSpeechCapabilities::production_default();
            for (os, arch) in [
                ("linux", "x86_64"),
                ("macos", "aarch64"),
                ("windows", "x86_64"),
            ] {
                let catalog = ReleaseCatalog::for_target(os, arch);
                for (state, parakeet, named, waits, asks, marks) in [
                    // Nothing here yet: it waits, and the pack is on its way.
                    (NotInstalledAuto, false, None, Some("pack"), 1, false),
                    // Parakeet does it meanwhile.
                    (NotInstalledAuto, true, None, None, 1, false),
                    // Downloads are off, so Parakeet does it without asking.
                    (NotInstalledManual, true, None, None, 0, false),
                    // Without Parakeet either, it waits while the journal fetches Parakeet.
                    (NotInstalledManual, false, None, Some("parakeet"), 0, false),
                    // Named, Parakeet does it whatever the pack is, and never downloads itself.
                    (Ready, true, Some("parakeet"), None, 0, os != "macos"),
                    (Ready, false, Some("parakeet"), Some("parakeet"), 0, false),
                ] {
                    let case = format!("{os} {state:?} parakeet: {parakeet} named: {named:?}");
                    let tmp = tempfile::tempdir().unwrap();
                    let wav = field_recording(tmp.path());
                    install_vad(silent_vad());
                    let readiness = FakeReadiness {
                        parakeet,
                        ..FakeReadiness::new(state, (state == Ready).then_some("g"))
                    };
                    let runtime = SpeechRuntime {
                        catalog: &catalog,
                        readiness: &readiness,
                        hosted_caps: &hosted_caps,
                        recognizer: &UnavailableAdditionalRecognizer,
                        os,
                        arch,
                        named_backend: named,
                    };
                    let config = config_read(json!({"transcribe": {
                        "language_check": {"version": 1, "found": null}
                    }}));
                    let result =
                        run_stage(&wav, tmp.path(), Some("parakeet"), &config, None, &runtime);
                    match (waits, result) {
                        (None, Ok(outcome)) => {
                            assert_eq!(outcome, ProcessOutcome::Preserved, "{case}");
                        }
                        (
                            Some(engine),
                            Err(TranscribeError::SpeechPrerequisiteDeferred { reason, detail }),
                        ) => {
                            let of_parakeet = reason == PARAKEET_NOT_INSTALLED;
                            assert_eq!(of_parakeet, engine == "parakeet", "{case}: {reason}");
                            assert_eq!(
                                detail.to_string().contains("install-models --force"),
                                named.is_some(),
                                "{case}: {detail}"
                            );
                            assert!(!wav.with_extension("jsonl").exists(), "{case}");
                        }
                        (waits, result) => panic!("{case}: {waits:?} {result:?}"),
                    }
                    let asked = readiness.ensure_calls.lock().unwrap().len();
                    assert_eq!(asked, asks, "{case}");
                    assert_eq!(asked_for_parakeet(tmp.path()), marks, "{case}");
                }
            }
        }

        /// Swedish goes to Parakeet, which the journal fetches by itself. A recording made before
        /// that is done waits, so its tries aren't spent on an engine that can't be there.
        #[test]
        fn speech_for_parakeet_waits_until_it_is_installed() {
            use solstone_core_system::speech_routing::list_intents;

            let hosted_caps = HostedSpeechCapabilities::production_default();
            for (os, arch) in [("linux", "x86_64"), ("macos", "aarch64")] {
                let catalog = ReleaseCatalog::for_target(os, arch);
                let tmp = tempfile::tempdir().unwrap();
                let wav = field_recording(tmp.path());
                let config = config_read(json!({"transcribe": {"language": "sv"}}));
                let mut readiness =
                    FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                for parakeet in [false, true] {
                    readiness.parakeet = parakeet;
                    install_vad(silent_vad());
                    let runtime = SpeechRuntime {
                        catalog: &catalog,
                        readiness: &readiness,
                        hosted_caps: &hosted_caps,
                        recognizer: &UnavailableAdditionalRecognizer,
                        os,
                        arch,
                        named_backend: None,
                    };
                    let result =
                        run_stage(&wav, tmp.path(), Some("parakeet"), &config, None, &runtime);
                    let saved: Vec<_> = list_intents(tmp.path())
                        .0
                        .into_iter()
                        .map(|intent| intent.language)
                        .collect();
                    if parakeet {
                        assert_eq!(result.unwrap(), ProcessOutcome::Preserved, "{os}");
                        assert!(saved.is_empty(), "{os}: {saved:?}");
                    } else {
                        let Err(TranscribeError::SpeechPrerequisiteDeferred { reason, detail }) =
                            result
                        else {
                            panic!("{os}: {result:?}");
                        };
                        assert_eq!(reason, PARAKEET_NOT_INSTALLED, "{os}");
                        assert!(!detail.to_string().contains("--force"), "{os}: {detail}");
                        assert!(!wav.with_extension("jsonl").exists(), "{os}");
                        assert_eq!(saved, ["sv"], "{os}");
                    }
                }
                assert!(readiness.ensure_calls.lock().unwrap().is_empty(), "{os}");
            }
        }

        /// Parakeet was just installed and its server isn't up yet.
        #[cfg(target_os = "linux")]
        #[test]
        fn speech_that_finds_parakeet_still_starting_is_kept_to_be_woken() {
            use solstone_core_system::speech_routing::list_intents;

            let hosted_caps = HostedSpeechCapabilities::production_default();
            let (os, arch) = ("linux", "x86_64");
            let catalog = ReleaseCatalog::for_target(os, arch);
            let config = config_read(json!({"transcribe": {"language": "sv"}}));
            let mut readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            readiness.parakeet = true;
            for (named_backend, kept) in [(None, vec!["sv"]), (Some("parakeet"), vec![])] {
                let tmp = tempfile::tempdir().unwrap();
                let wav = field_recording(tmp.path());
                let runtime = SpeechRuntime {
                    catalog: &catalog,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os,
                    arch,
                    named_backend,
                };
                for attempt in 1..=3 {
                    install_vad(VadResult {
                        duration_s: 1.0,
                        speech_duration_s: 0.8,
                        speech_segments: vec![(0.0, 0.8)],
                        has_speech: true,
                        ..silent_vad()
                    });
                    let result =
                        run_stage(&wav, tmp.path(), Some("parakeet"), &config, None, &runtime);
                    assert!(
                        matches!(
                            &result,
                            Err(TranscribeError::ParakeetCppDeferred { reason, .. })
                                if reason == "server_not_ready"
                        ),
                        "{attempt}: {result:?}"
                    );
                    let saved: Vec<_> = list_intents(tmp.path())
                        .0
                        .into_iter()
                        .map(|intent| intent.language)
                        .collect();
                    assert_eq!(saved, kept, "{named_backend:?} {attempt}");
                    let record = crate::stage::tests::read_header(&wav.with_extension("jsonl"));
                    assert_eq!(record["_solstone_processing"]["attempts"], 0, "{attempt}");
                }
            }
        }

        #[test]
        fn an_added_language_is_transcribed_here_until_the_service_is_chosen_for_audio() {
            use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
            use solstone_core_system::speech_routing::{bind_intent_at_admission, list_intents};

            // Records what would have been sent, for as long as the test runs.
            let _hook = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            // Confidential processing is set up and its audio setting was never written.
            let journal = |language: &str| {
                let mut config = hosted_v2_config(None);
                let stored = config.config.as_mut().unwrap();
                stored.insert("identity".to_owned(), json!({ "language": language }));
                stored.insert("transcribe".to_owned(), json!({}));
                config
            };
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let speech = || VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.8,
                speech_segments: vec![(0.0, 0.8)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            };

            let (day, stream, key, raw) = ("20260812", "field", "120000_60", "mic_audio.wav");
            for language in ["zh-Hans", "hi", "th", "te", "my", "id"] {
                for already_waiting in [false, true] {
                    let label = format!("{language}, already waiting {already_waiting}");
                    let tmp = tempfile::tempdir().unwrap();
                    let root = tmp.path();
                    let segment = root.join("chronicle").join(day).join(stream).join(key);
                    fs::create_dir_all(&segment).unwrap();
                    let wav = segment.join(raw);
                    write_wav(&wav, 1);

                    let config = journal(language);
                    // What the command hands the stage in that journal.
                    let backend = crate::backend::resolve_default_backend(
                        None,
                        Some("parakeet"),
                        Some(u64::MAX),
                        Some(1),
                        crate::backend::confidential::confidential_channel_plausible(&config),
                        crate::config::confidential_audio_enabled(&config),
                    )
                    .unwrap()
                    .backend;
                    assert_eq!(backend, "confidential", "{label}");

                    let catalog = ReleaseCatalog::default();
                    let readiness =
                        FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                    let recognizer = FakeRecognizer {
                        mode: FakeRecognizerMode::TokenStarts,
                        open_calls: Arc::new(AtomicUsize::new(0)),
                        window_calls: Arc::new(AtomicUsize::new(0)),
                        active_leases: Arc::clone(&readiness.active_leases),
                        observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
                    };
                    let runtime = SpeechRuntime {
                        catalog: &catalog,
                        readiness: &readiness,
                        hosted_caps: &hosted_caps,
                        recognizer: &recognizer,
                        os: "linux",
                        arch: "x86_64",
                        named_backend: None,
                    };

                    if already_waiting {
                        let digest = hash_raw_file(&wav).unwrap();
                        let unit = unit_for_segment_raw(day, stream, key, raw, false).unwrap();
                        bind_intent_at_admission(
                            root,
                            &unit,
                            raw,
                            &digest.sha256,
                            digest.size,
                            language,
                            SpeechLanguageOrigin::JournalFollow,
                        )
                        .unwrap();
                    } else {
                        let err = run_stage(&wav, root, Some(&backend), &config, None, &runtime)
                            .unwrap_err();
                        assert!(
                            matches!(&err, TranscribeError::SpeechPrerequisiteDeferred { reason, .. }
                                if reason == HostPackReadinessState::NotInstalledAuto.defer_reason()),
                            "{label}: {err:?}"
                        );
                        assert_eq!(
                            readiness.ensure_calls.lock().unwrap().len(),
                            1,
                            "{label}: its pack is asked for"
                        );
                    }

                    readiness.set_ready("gen-ready");
                    let woken = Woken::default();
                    SpeechWakeCoordinator::new().wake_runnable(
                        root,
                        config.config.as_ref(),
                        &catalog,
                        &readiness,
                        &hosted_caps,
                        &woken,
                        "linux",
                        "x86_64",
                    );
                    assert_eq!(woken.0.lock().unwrap().len(), 1, "{label}");

                    install_vad(speech());
                    install_passthrough_speakers(|| {});
                    let outcome = run_stage(&wav, root, Some(&backend), &config, None, &runtime)
                        .unwrap_or_else(|error| panic!("{label}: {error:?}"));
                    assert_eq!(outcome, ProcessOutcome::Transcribed, "{label}");
                    let header = &read_jsonl_lines(&wav.with_extension("jsonl"))[0];
                    assert_eq!(
                        header["speech_provenance"]["spoken_tag"], language,
                        "{label}"
                    );
                    assert!(list_intents(root).0.is_empty(), "{label}");
                    assert!(
                        crate::backend::confidential::take_confidential_sends().is_empty(),
                        "{label}: nothing was sent"
                    );
                }
            }

            // A language the standard engine covers still goes to the service in that journal.
            let tmp = tempfile::tempdir().unwrap();
            let wav = tmp.path().join("english.wav");
            write_wav(&wav, 1);
            let catalog = ReleaseCatalog::default();
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let runtime = SpeechRuntime {
                catalog: &catalog,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            install_vad(speech());
            install_passthrough_speakers(|| {});
            let outcome = run_stage(
                &wav,
                tmp.path(),
                Some("confidential"),
                &journal("en-US"),
                None,
                &runtime,
            );
            assert_eq!(outcome.unwrap(), ProcessOutcome::Transcribed);
            assert_eq!(
                crate::backend::confidential::take_confidential_sends().len(),
                1
            );
        }

        #[test]
        fn relocated_journal_portability_single_session_reuse_lease_drop_and_provenance_write() {
            let src_tmp = tempfile::tempdir().unwrap();
            let src_root = src_tmp.path();
            let seg = src_root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("120000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("mic_audio.wav");
            write_wav(&wav, 2);

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let open_calls = Arc::new(AtomicUsize::new(0));
            let window_calls = Arc::new(AtomicUsize::new(0));
            let observed_leases = Arc::new(Mutex::new(Vec::new()));
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::TokenStarts,
                open_calls: Arc::clone(&open_calls),
                window_calls: Arc::clone(&window_calls),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::clone(&observed_leases),
            };
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };

            let cfg = config_read(json!({"transcribe": {"language": "te"}}));
            // 1. First attempt while pack is NotInstalledAuto: defers (69), persists portable
            //    intent under config/speech-intent/, registers demand, calls open_session 0 times.
            let wait_err =
                run_stage(&wav, src_root, Some("parakeet"), &cfg, None, &runtime).unwrap_err();
            assert_eq!(wait_err.exit_code(), 69);
            assert_eq!(open_calls.load(Ordering::SeqCst), 0);
            assert_eq!(readiness.ensure_calls.lock().unwrap().len(), 1);
            assert!(!wav.with_extension("jsonl").exists());

            let unit =
                unit_for_segment_raw("20260812", "field", "120000_60", "mic_audio.wav", false)
                    .unwrap();
            let unit_id = unit.id().unwrap();
            let intent_file = intent_path(src_root, &unit_id);
            let intent_text = fs::read_to_string(&intent_file).unwrap();
            // Portable contract: zero host paths, URLs, tokens, or processing lane fields.
            assert!(!intent_text.contains("/fake/host/bundle"));
            assert!(!intent_text.contains("host_bundle"));
            assert!(!intent_text.contains("http://"));
            assert!(!intent_text.contains("https://"));
            assert!(!intent_text.contains("active_lane"));

            // 2. Relocate ONLY config/ and chronicle/ to a brand-new directory (wiping health/).
            let dst_tmp = tempfile::tempdir().unwrap();
            let dst_root = dst_tmp.path();
            let dst_seg = dst_root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("120000_60");
            fs::create_dir_all(&dst_seg).unwrap();
            fs::create_dir_all(intent_dir(dst_root)).unwrap();
            fs::copy(&wav, dst_seg.join("mic_audio.wav")).unwrap();
            fs::copy(&intent_file, intent_path(dst_root, &unit_id)).unwrap();
            let dst_wav = dst_seg.join("mic_audio.wav");

            // 3. Flip pack to Ready with 2 distinct VAD speech intervals; prove ONE session is
            //    opened across both intervals, GenerationLease is held during both windows and
            //    DROPPED before speakers-analyze runs, provenance is written via speaker-id, and
            //    intent is deleted after durable write.
            readiness.set_ready("gen-indic-sha256-test");
            install_vad(VadResult {
                duration_s: 2.0,
                speech_duration_s: 0.8,
                speech_segments: vec![(0.0, 0.4), (1.2, 1.6)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let leases_at_speakers = Arc::new(AtomicUsize::new(99));
            let leases_at_speakers_cb = Arc::clone(&leases_at_speakers);
            let active_leases_cb = Arc::clone(&readiness.active_leases);
            install_passthrough_speakers(move || {
                leases_at_speakers_cb
                    .store(active_leases_cb.load(Ordering::SeqCst), Ordering::SeqCst);
            });

            // Journal config no longer even needs transcribe.language because the bound intent travels!
            let dst_cfg = config_read(json!({"identity": {"language": "en-US"}}));
            let outcome = run_stage(
                &dst_wav,
                dst_root,
                Some("parakeet"),
                &dst_cfg,
                None,
                &runtime,
            )
            .unwrap();
            assert_eq!(outcome, ProcessOutcome::Transcribed);
            assert_eq!(open_calls.load(Ordering::SeqCst), 1);
            assert_eq!(window_calls.load(Ordering::SeqCst), 2);
            assert_eq!(*observed_leases.lock().unwrap(), vec![1, 1]);
            assert_eq!(
                leases_at_speakers.load(Ordering::SeqCst),
                0,
                "the recording's GenerationLease must be dropped BEFORE speakers-analyze runs"
            );
            assert_eq!(readiness.active_leases.load(Ordering::SeqCst), 0);
            assert!(!intent_path(dst_root, &unit_id).exists());
            assert_eq!(readiness.withdraw_calls.lock().unwrap().len(), 1);

            let lines = read_jsonl_lines(&dst_wav.with_extension("jsonl"));
            assert_eq!(
                lines[0]["speech_provenance"],
                json!({
                    "spoken_tag": "te",
                    "timing_precision": "token_starts",
                    "profile_id": "indic-600m-ext2-r1-te"
                })
            );
            assert_eq!(lines[1]["timing_granularity"], "token");
        }

        #[test]
        fn silent_corrupt_and_zero_byte_audio_never_open_recognizer_or_leak_demand() {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("130000_60");
            fs::create_dir_all(&seg).unwrap();

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-1"));
            let open_calls = Arc::new(AtomicUsize::new(0));
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::TokenStarts,
                open_calls: Arc::clone(&open_calls),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg = config_read(json!({"transcribe": {"language": "te"}}));

            // 1. Silent audio with ready pack: 0 open_session calls, ordinary empty/no_speech.
            let silent = seg.join("silent_audio.wav");
            write_wav(&silent, 1);
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.0,
                speech_segments: Vec::new(),
                has_speech: false,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let out_silent =
                run_stage(&silent, root, Some("parakeet"), &cfg, None, &runtime).unwrap();
            assert_eq!(out_silent, ProcessOutcome::Preserved);
            assert_eq!(open_calls.load(Ordering::SeqCst), 0);
            assert_eq!(readiness.active_leases.load(Ordering::SeqCst), 0);

            // 2. Corrupt audio with ready pack: 0 open_session calls, ordinary failed/corrupt_input.
            let corrupt = seg.join("corrupt_audio.wav");
            fs::write(&corrupt, b"not-a-valid-wav-file-at-all").unwrap();
            let out_corrupt =
                run_stage(&corrupt, root, Some("parakeet"), &cfg, None, &runtime).unwrap();
            assert_eq!(out_corrupt, ProcessOutcome::Failed);
            assert_eq!(open_calls.load(Ordering::SeqCst), 0);
            assert_eq!(readiness.active_leases.load(Ordering::SeqCst), 0);

            // 3. Zero-byte raw file: never binds intent and never calls ensure_demand.
            let zero_readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let zero_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &zero_readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let zero_file = seg.join("zero_audio.wav");
            fs::write(&zero_file, b"").unwrap();
            let out_zero = run_stage(
                &zero_file,
                root,
                Some("parakeet"),
                &cfg,
                None,
                &zero_runtime,
            )
            .unwrap();
            assert_eq!(out_zero, ProcessOutcome::Preserved);
            assert!(zero_readiness.ensure_calls.lock().unwrap().is_empty());
            let zero_unit =
                unit_for_segment_raw("20260812", "field", "130000_60", "zero_audio.wav", false)
                    .unwrap();
            assert!(!intent_path(root, &zero_unit.id().unwrap()).exists());
        }

        /// Two short voices with a long gap, or none at all.
        fn vad_with(has_speech: bool) -> VadResult {
            VadResult {
                duration_s: 10.0,
                speech_duration_s: if has_speech { 1.0 } else { 0.0 },
                speech_segments: if has_speech {
                    vec![(0.0, 0.5), (9.0, 9.5)]
                } else {
                    Vec::new()
                },
                has_speech,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            }
        }

        /// Turn "keep only my voice" on or off, and set up the voices one run will hear.
        fn keep_only_the_owner(root: &Path, on: bool, no_words: bool) -> JournalConfigRead {
            fs::create_dir_all(root.join("entities/owner")).unwrap();
            fs::create_dir_all(root.join("config")).unwrap();
            fs::write(
                root.join("entities/owner/entity.json"),
                json!({"id":"owner","name":"Owner","type":"Person","is_principal":true})
                    .to_string(),
            )
            .unwrap();
            let mut centroid = vec![
                0.0;
                solstone_core_speaker_resolve::owner_centroid::OWNER_VOICE_PRINT_DIMENSIONS
            ];
            centroid[0] = 1.0;
            solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
                root,
                "owner",
                &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                    centroid,
                    cluster_size: 5,
                    timestamp: "2026-08-08T00:00:00Z".to_owned(),
                    evidence_tier: "standard".to_owned(),
                },
            )
            .unwrap();
            let settings = json!({"transcribe": {"language": "te", "owner_voice_only": on}});
            fs::write(root.join("config/journal.json"), settings.to_string()).unwrap();
            // With the setting on, the first pass hears nobody and the second decides.
            install_vad(vad_with(no_words && !on));
            PROCESSING_TEST_MASKED_VAD.with(|cell| {
                *cell.borrow_mut() = on.then(|| vad_with(no_words));
            });
            config_read(settings)
        }

        /// Run one recording to an empty ending: no voice found, or no words recognized.
        fn run_to_empty(
            wav: &Path,
            root: &Path,
            no_words: bool,
            config: &JournalConfigRead,
            retry: Option<&work_retry::RetryContext>,
        ) -> Result<ProcessOutcome, TranscribeError> {
            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-empty"));
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::NoWords,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let result = run_stage(wav, root, Some("parakeet"), config, retry, &runtime);
            assert_eq!(
                recognizer.open_calls.load(Ordering::SeqCst),
                usize::from(no_words),
                "a recording with no voice never reaches an engine"
            );
            result
        }

        /// A held recording whose owner asked for another try.
        fn held_retry(
            root: &Path,
            segment: &str,
        ) -> (
            PathBuf,
            String,
            work_retry::raw::Evidence,
            work_retry::RetryContext,
        ) {
            let (facts, jsonl, ..) =
                super::setup_retry_fixture(root, segment, "mic_audio.wav", 3, "analysis_failed");
            write_wav(&facts.path, 10);
            let held = format!(
                "{}\n",
                json!({"raw": "mic_audio.wav", "_solstone_processing": {
                    "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_FAILED, "reason_code": "analysis_failed",
                    "attempts": 3, "input_size": fs::metadata(&facts.path).unwrap().len(),
                    "attempted_at": "2026-01-01T14:00:05Z"
                }})
            );
            fs::write(&jsonl, &held).unwrap();
            let evidence = work_retry::raw::inspect_output(root, &jsonl)
                .unwrap()
                .expect("exhausted failed evidence");
            work_retry::raw::observe(root, &evidence).unwrap();
            let _ = work_retry::request(root, &evidence.unit).unwrap();
            let context =
                work_retry::raw::context_for_output(root, &jsonl, vocab::HANDLER_TRANSCRIBE)
                    .unwrap()
                    .expect("retry context");
            (facts.path, held, evidence, context)
        }

        #[test]
        fn an_empty_ending_keeps_the_original_when_the_file_or_language_changes_first() {
            for no_words in [false, true] {
                // With only the owner's voice kept, an ending nothing interrupts deletes the original.
                for change in ["nothing", "file", "language"] {
                    let case = format!("no_words={no_words} change={change}");
                    let tmp = tempfile::tempdir().unwrap();
                    let root = tmp.path().to_path_buf();
                    let (wav, held, evidence, context) = held_retry(&root, "140000_60");
                    let jsonl = wav.with_extension("jsonl");
                    let unit = evidence.unit.clone();
                    let (hook_root, hook_wav) = (root.clone(), wav.clone());
                    set_before_processing_commit(Some(Box::new(move || {
                        if change == "nothing" {
                            return;
                        }
                        if change == "file" {
                            write_wav(&hook_wav, 11);
                            return;
                        }
                        // The page that corrects a language runs on another thread.
                        std::thread::spawn(move || {
                            let work_retry::Unit::Raw {
                                day,
                                stream,
                                segment,
                                direct,
                                ..
                            } = &unit
                            else {
                                panic!("expected a recording unit");
                            };
                            let revision =
                                solstone_core_system::speech_routing::format_cas_revision(
                                    &unit.id().unwrap(),
                                    0,
                                    &hash_raw_file(&hook_wav).unwrap().sha256,
                                );
                            fs::remove_file(hook_wav.with_extension("jsonl")).unwrap();
                            retarget_pending_source(
                                &hook_root,
                                &ReleaseCatalog::with_offered(&["te"]),
                                RetargetRequest {
                                    day,
                                    stream,
                                    segment,
                                    raw_name: "mic_audio.wav",
                                    direct: *direct,
                                    requested_language: "en-US",
                                    expected_revision: &revision,
                                    os: "linux",
                                    arch: "x86_64",
                                    active_lane: ActiveSpeechLane::Local,
                                    hosted_admits_language: true,
                                },
                            )
                            .expect("a correction during the final step is accepted");
                        })
                        .join()
                        .unwrap();
                    })));
                    let config = keep_only_the_owner(&root, true, no_words);
                    let result = run_to_empty(&wav, &root, no_words, &config, Some(&context));
                    if change == "nothing" {
                        assert_eq!(result.unwrap(), ProcessOutcome::Preserved, "{case}");
                        assert!(!wav.exists(), "{case}");
                        continue;
                    }
                    let error = result.unwrap_err();
                    assert!(wav.exists(), "{case}: {error}");
                    if change == "file" {
                        assert!(
                            matches!(error, TranscribeError::ProcessingClaim { .. }),
                            "{case}: {error:?}"
                        );
                        assert_eq!(fs::read_to_string(&jsonl).unwrap(), held, "{case}");
                        // The spent permission stays on this attempt, so it can still finish.
                        let retry = work_retry::read(&root, &context.unit_id).unwrap().unwrap();
                        assert_eq!(retry.attempt.as_ref(), Some(&context.attempt), "{case}");
                    } else {
                        assert!(
                            matches!(
                                error,
                                TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                                    if reason == "speech_intent_superseded"
                            ),
                            "{case}: {error:?}"
                        );
                        assert!(!jsonl.exists(), "{case}: a stale ending was published");
                        let retry = work_retry::read(&root, &context.unit_id).unwrap().unwrap();
                        assert_eq!(retry.attempt, None, "{case}");
                        assert!(retry.permission(&evidence.input, &[]).is_some(), "{case}");
                    }
                }
            }
        }

        #[test]
        fn an_empty_ending_reports_its_reason_and_the_engine_it_used() {
            use solstone_core_local::install::capability_status::CapabilityStatus;
            for (no_words, tagged) in [(false, false), (false, true), (true, false), (true, true)] {
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path();
                let (wav, _, evidence, context) = held_retry(root, "150000_60");
                install_vad(vad_with(no_words));
                let tags = json!({"tags": {"Music": 0.9}});
                PROCESSING_TEST_SOUND_TAGS.with(|cell| {
                    *cell.borrow_mut() = Some(if tagged {
                        (Some(tags.clone()), None)
                    } else {
                        let status = CapabilityStatus::Absent {
                            capability: "ced".to_owned(),
                            detail: "stand-in".into(),
                        };
                        (None, Some(status))
                    });
                });
                let config = config_read(json!({"transcribe": {"language": "te"}}));
                let outcome = run_to_empty(&wav, root, no_words, &config, Some(&context)).unwrap();
                assert_eq!(outcome, ProcessOutcome::Preserved);
                assert!(wav.exists());

                let header = read_jsonl_lines(&wav.with_extension("jsonl")).remove(0);
                let record = &header["_solstone_processing"];
                assert_eq!(record["state"], vocab::STATE_EMPTY);
                assert_eq!(
                    record["reason_code"],
                    if no_words {
                        vocab::REASON_NO_TRANSCRIPT
                    } else {
                        vocab::REASON_NO_SPEECH
                    }
                );
                assert_eq!(
                    record["retry_attempt"],
                    serde_json::to_value(&context.attempt).unwrap()
                );
                if tagged {
                    assert_eq!(header["sound_tags"], tags, "{header}");
                } else {
                    assert_eq!(header["sound_tag_status"]["detail"], "stand-in", "{header}");
                }
                assert!(!intent_path(root, &evidence.unit.id().unwrap()).exists());
                let retry = work_retry::read(root, &context.unit_id).unwrap().unwrap();
                assert!(!retry.held, "the accepted result finishes the owner's ask");

                let event = read_jsonl_lines(&wav.with_file_name("events.jsonl"))
                    .into_iter()
                    .rfind(|event| event["event"] == "transcribed")
                    .expect("one transcribed event");
                assert_eq!(event["outcome"], "preserved");
                assert_eq!(event["audio_seconds"], 10.0);
                assert!(event["timings"]["write_ms"].is_u64());
                if no_words {
                    assert!(
                        event["backend"]
                            .as_str()
                            .is_some_and(|backend| backend.starts_with("additional-local:")),
                        "{event}"
                    );
                    assert_eq!(event["device"], "cpu");
                    assert_eq!(event["model"], "indic-conformer-600m");
                    assert!(event["reduced_seconds"].as_f64().unwrap() < 10.0);
                } else {
                    for field in ["backend", "device", "model", "reduced_seconds"] {
                        assert!(event.get(field).is_none(), "{field}: {event}");
                    }
                }
            }
        }

        #[test]
        fn an_empty_voice_only_recording_loses_its_original_only_while_the_setting_is_on() {
            for no_words in [false, true] {
                for voice_only in [false, true] {
                    let case = format!("no_words={no_words} voice_only={voice_only}");
                    let tmp = tempfile::tempdir().unwrap();
                    let root = tmp.path();
                    let segment = root
                        .join("chronicle")
                        .join("20260812")
                        .join("field")
                        .join("160000_60");
                    fs::create_dir_all(&segment).unwrap();
                    let wav = segment.join("mic_audio.wav");
                    write_wav(&wav, 10);

                    let config = keep_only_the_owner(root, voice_only, no_words);
                    let outcome = run_to_empty(&wav, root, no_words, &config, None).unwrap();
                    assert_eq!(outcome, ProcessOutcome::Preserved, "{case}");
                    assert_eq!(wav.exists(), !voice_only, "{case}");
                    let record = read_jsonl_lines(&wav.with_extension("jsonl")).remove(0)
                        ["_solstone_processing"]
                        .clone();
                    assert_eq!(record["state"], vocab::STATE_EMPTY, "{case}");
                    assert_eq!(
                        solstone_core_processing_record::owner_voice_filtered(&record),
                        voice_only,
                        "{case}"
                    );
                }
            }
        }

        #[test]
        fn an_empty_ending_whose_deletion_cannot_finish_leaves_it_owed() {
            use solstone_core_journal_io::{JournalRoot, activity::ActivityLease};
            use solstone_core_retention::owner_voice::owner_voice_deletion_owed;
            for no_words in [false, true] {
                let case = format!("no_words={no_words}");
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path();
                let segment = root
                    .join("chronicle")
                    .join("20260812")
                    .join("field")
                    .join("170000_60");
                fs::create_dir_all(&segment).unwrap();
                let wav = segment.join("mic_audio.wav");
                let jsonl = wav.with_extension("jsonl");
                write_wav(&wav, 10);
                let config = keep_only_the_owner(root, true, no_words);
                // Other work holds the journal, so no original can be deleted yet.
                let busy =
                    ActivityLease::try_acquire(Arc::new(JournalRoot::open(root).unwrap())).unwrap();
                let outcome = run_to_empty(&wav, root, no_words, &config, None).unwrap();
                drop(busy);
                assert_eq!(outcome, ProcessOutcome::Preserved, "{case}");
                let header = read_jsonl_lines(&jsonl).remove(0);
                assert_eq!(
                    header["_solstone_processing"]["state"],
                    vocab::STATE_EMPTY,
                    "{case}"
                );
                assert!(wav.exists(), "{case}");
                assert!(owner_voice_deletion_owed(&segment, &jsonl), "{case}");
            }
        }

        const OVERLOADED: &str = "hosted_transcribe_backpressure";

        /// A journal whose recordings go to the hosted service, which answers each
        /// send with the next status. A status of 200 returns recognized words.
        struct HostedService {
            root: tempfile::TempDir,
            wav: PathBuf,
            language: Option<&'static str>,
            statuses: Arc<Mutex<std::collections::VecDeque<u16>>>,
            channels: Arc<AtomicUsize>,
            _transport: crate::backend::confidential::HostedV2TestTransportGuard,
        }

        impl HostedService {
            /// `language` picks the lane: an added language, or the first hosted lane.
            fn new(language: Option<&'static str>, probe_status: u16) -> Self {
                let statuses = Arc::new(Mutex::new(std::collections::VecDeque::<u16>::new()));
                let channels = Arc::new(AtomicUsize::new(0));
                let (answers, opened) = (statuses.clone(), channels.clone());
                let transport = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            opened.fetch_add(1, Ordering::SeqCst);
                            let answers = answers.clone();
                            Ok((
                                hosted_v2_verdict(V2_TEST_PCR),
                                Box::new(StageMockV2Stream::new(
                                    probe_status,
                                    Arc::new(Mutex::new(Vec::new())),
                                    Arc::new(Mutex::new(Vec::new())),
                                    move |_, req| {
                                        let status = answers
                                            .lock()
                                            .unwrap()
                                            .pop_front()
                                            .expect("an unexpected send");
                                        let body = json!({
                                            "protocol_version": 2,
                                            "request_id": req.meta["request_id"],
                                            "profile_id": V2_TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": req.meta["samples_len"],
                                            "audio_sha256": req.meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": "ఈ",
                                            "fragments": [{"join": "ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                        });
                                        v2_http_response(
                                            status,
                                            &serde_json::to_vec(&body).unwrap(),
                                            &[],
                                        )
                                    },
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                let root = tempfile::tempdir().unwrap();
                let segment = root
                    .path()
                    .join("chronicle")
                    .join("20260812")
                    .join("field")
                    .join("120000_60");
                fs::create_dir_all(&segment).unwrap();
                let wav = segment.join("mic_audio.wav");
                write_wav(&wav, 1);
                Self {
                    root,
                    wav,
                    language,
                    statuses,
                    channels,
                    _transport: transport,
                }
            }

            fn jsonl(&self) -> PathBuf {
                self.wav.with_extension("jsonl")
            }

            fn record(&self) -> Value {
                read_jsonl_lines(&self.jsonl()).remove(0)["_solstone_processing"].clone()
            }

            fn edit_record(&self, change: impl FnOnce(&mut Value)) {
                let mut header = read_jsonl_lines(&self.jsonl()).remove(0);
                change(&mut header["_solstone_processing"]);
                fs::write(self.jsonl(), format!("{header}\n")).unwrap();
            }

            /// Move the saved answer back in time.
            fn age(&self, seconds: i64) {
                self.edit_record(|record| {
                    record["attempted_at"] = json!(
                        (jiff::Timestamp::now() - jiff::SignedDuration::from_secs(seconds))
                            .to_string()
                    );
                });
            }

            fn hold(&self, reason: &str, attempts: i64) {
                let header = json!({"raw": "mic_audio.wav", "_solstone_processing": {
                    "schema": vocab::SCHEMA, "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_FAILED, "reason_code": reason, "attempts": attempts,
                    "input_size": fs::metadata(&self.wav).unwrap().len(),
                    "attempted_at": "2026-08-12T12:00:05Z"
                }});
                fs::write(self.jsonl(), format!("{header}\n")).unwrap();
            }

            fn evidence(&self) -> work_retry::raw::Evidence {
                work_retry::raw::inspect_output(self.root.path(), &self.jsonl())
                    .unwrap()
                    .expect("held evidence")
            }

            fn permission(&self) -> Option<work_retry::RetryContext> {
                work_retry::raw::context_for_output(
                    self.root.path(),
                    &self.jsonl(),
                    vocab::HANDLER_TRANSCRIBE,
                )
                .unwrap()
            }

            /// Nothing carries over between tries except what is on disk.
            fn attempt(
                &self,
                status: Option<u16>,
                redo: bool,
                retry: Option<&work_retry::RetryContext>,
            ) -> Result<ProcessOutcome, TranscribeError> {
                crate::backend::confidential::set_confidential_send_hook(self.language.is_none());
                crate::backend::confidential::set_confidential_send_status(
                    status.filter(|status| *status != 200),
                );
                *self.statuses.lock().unwrap() = status.into_iter().collect();
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 1.0,
                    speech_segments: vec![(0.0, 1.0)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                install_passthrough_speakers(|| {});
                let offered = ReleaseCatalog::with_offered(&["te"]);
                let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
                let hosted_caps =
                    HostedSpeechCapabilities::with_capability(te_capability_for(V2_TEST_PCR));
                let runtime = SpeechRuntime {
                    catalog: &offered,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os: "linux",
                    arch: "x86_64",
                    named_backend: None,
                };
                process_one_with_speech_runtime(
                    solstone_core_cli_copy::ENGLISH,
                    &self.wav,
                    self.root.path(),
                    redo,
                    Some("confidential"),
                    &hosted_v2_config(self.language),
                    &AttestationStateStore::new(),
                    #[cfg(windows)]
                    &solstone_core_system::process::ChildLaunchContext::default(),
                    #[cfg(all(feature = "embedded", unix))]
                    None,
                    retry,
                    &runtime,
                )
            }

            fn sends(&self) -> usize {
                if self.language.is_none() {
                    crate::backend::confidential::take_confidential_sends().len()
                } else {
                    self.channels.swap(0, Ordering::SeqCst)
                }
            }
        }

        impl Drop for HostedService {
            fn drop(&mut self) {
                crate::backend::confidential::set_confidential_send_hook(false);
            }
        }

        fn reason(result: Result<ProcessOutcome, TranscribeError>) -> String {
            match result.unwrap_err() {
                error @ TranscribeError::ConfidentialDeferred { .. } => {
                    assert_eq!(error.exit_code(), 69);
                    let TranscribeError::ConfidentialDeferred { reason, .. } = error else {
                        unreachable!()
                    };
                    reason
                }
                other => panic!("expected a deferral: {other:?}"),
            }
        }

        #[test]
        fn a_recording_outlasts_any_number_of_overloads_and_then_gets_its_words() {
            for language in [None, Some("te")] {
                let service = HostedService::new(language, 404);
                let unit =
                    unit_for_segment_raw("20260812", "field", "120000_60", "mic_audio.wav", false)
                        .unwrap();
                let intent = intent_path(service.root.path(), &unit.id().unwrap());
                for status in [429, 503, 504, 429, 503] {
                    assert_eq!(
                        reason(service.attempt(Some(status), false, None)),
                        OVERLOADED
                    );
                    assert_eq!(service.sends(), 1, "{language:?} {status}");
                    let record = service.record();
                    assert_eq!(record["reason_code"], OVERLOADED);
                    assert_eq!(record["attempts"], 0, "{language:?} {status}");
                    assert!(record["input_sha256"].is_string());
                    assert_eq!(intent.exists(), language.is_some(), "the language is kept");
                    service.age(300);
                }
                assert_eq!(
                    service.attempt(Some(200), false, None).unwrap(),
                    ProcessOutcome::Transcribed,
                    "{language:?}"
                );
                assert!(service.wav.exists());
                assert!(!intent.exists());
            }
        }

        #[test]
        fn real_failures_still_run_out_around_an_overload() {
            for language in [None, Some("te")] {
                let service = HostedService::new(language, 404);
                // 418 is not an overload, so it counts.
                for (status, attempts) in [
                    (429, 0),
                    (503, 0),
                    (418, 1),
                    (504, 1),
                    (418, 2),
                    (429, 2),
                    (429, 2),
                    (418, 3),
                ] {
                    let _ = reason(service.attempt(Some(status), false, None));
                    let record = service.record();
                    assert_eq!(record["attempts"], attempts, "{language:?} {status}");
                    assert_eq!(
                        solstone_core_processing_record::is_failure_exhausted(&record),
                        attempts == 3
                    );
                    service.age(300);
                }
                assert!(
                    service.permission().is_none(),
                    "nothing reopens it by itself"
                );
            }
        }

        #[test]
        fn a_service_that_is_not_ready_still_counts() {
            // The admission check answers 503, so no audio is sent.
            let service = HostedService::new(Some("te"), 503);
            for attempts in 1..=3 {
                assert_eq!(
                    reason(service.attempt(None, false, None)),
                    "local_endpoint_unreachable"
                );
                assert_eq!(service.record()["attempts"], attempts);
            }
            assert!(solstone_core_processing_record::is_failure_exhausted(
                &service.record()
            ));
        }

        #[test]
        fn an_overloaded_recording_rests_without_a_trace_until_five_minutes_pass() {
            for language in [None, Some("te")] {
                let service = HostedService::new(language, 404);
                let events = service.wav.with_file_name("events.jsonl");
                assert_eq!(reason(service.attempt(Some(429), false, None)), OVERLOADED);
                assert_eq!(service.sends(), 1);
                for seconds in [0, 290] {
                    service.age(seconds);
                    let saved = (
                        fs::read(service.jsonl()).unwrap(),
                        fs::read(&events).unwrap(),
                    );
                    assert_eq!(reason(service.attempt(None, false, None)), OVERLOADED);
                    assert_eq!(service.sends(), 0, "{language:?} after {seconds} s");
                    assert_eq!(
                        (
                            fs::read(service.jsonl()).unwrap(),
                            fs::read(&events).unwrap()
                        ),
                        saved
                    );
                }
                service.age(300);
                assert_eq!(reason(service.attempt(Some(503), false, None)), OVERLOADED);
                assert_eq!(service.sends(), 1, "{language:?}");
            }
        }

        #[test]
        fn an_explicit_redo_and_a_day_request_do_not_wait() {
            let service = HostedService::new(Some("te"), 404);
            assert_eq!(reason(service.attempt(Some(429), false, None)), OVERLOADED);
            assert_eq!(service.sends(), 1);
            assert_eq!(reason(service.attempt(Some(429), true, None)), OVERLOADED);
            assert_eq!(service.sends(), 1, "redo");
            service.age(20);
            solstone_core_system::work_intent::register(service.root.path(), "20260812", false)
                .unwrap();
            assert_eq!(
                service.attempt(Some(200), false, None).unwrap(),
                ProcessOutcome::Transcribed
            );
        }

        /// Trying again on a recording keeps its saved failure and starts an
        /// ordinary run, so only the environment says that an owner asked.
        #[cfg(all(test, feature = "full-tests"))]
        #[test]
        fn a_run_an_owner_asked_for_does_not_wait() {
            let asked = vocab::OWNER_ASKED_ENV;
            if std::env::var_os(asked).is_none() {
                let (_, module) = module_path!().split_once("::").unwrap();
                let child = std::process::Command::new(std::env::current_exe().unwrap())
                    .arg(format!("{module}::a_run_an_owner_asked_for_does_not_wait"))
                    .args(["--exact", "--nocapture"])
                    .env(asked, "1")
                    .output()
                    .unwrap();
                let printed = String::from_utf8_lossy(&child.stdout);
                assert!(
                    child.status.success() && printed.contains("1 passed"),
                    "{printed}{}",
                    String::from_utf8_lossy(&child.stderr)
                );
                return;
            }
            for language in [None, Some("te")] {
                let service = HostedService::new(language, 404);
                for _ in 0..2 {
                    assert_eq!(reason(service.attempt(Some(429), false, None)), OVERLOADED);
                    assert_eq!(service.sends(), 1, "{language:?}");
                    assert_eq!(service.record()["attempts"], 0, "{language:?}");
                }
                assert_eq!(
                    service.attempt(Some(200), false, None).unwrap(),
                    ProcessOutcome::Transcribed,
                    "{language:?}"
                );
            }
        }

        #[test]
        fn a_recording_that_can_be_transcribed_here_does_not_wait() {
            let service = HostedService::new(Some("te"), 404);
            assert_eq!(reason(service.attempt(Some(429), false, None)), OVERLOADED);
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 1.0,
                speech_segments: vec![(0.0, 1.0)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let local = config_read(json!({"transcribe": {"language": "te"}}));
            assert_eq!(
                run_to_empty(&service.wav, service.root.path(), true, &local, None).unwrap(),
                ProcessOutcome::Preserved
            );
        }

        #[test]
        fn a_held_recording_stays_held_through_an_overload_until_a_retry_succeeds() {
            // An old hold, damaged audio held after one failure, and replaced audio.
            for (held_for, attempts, replaced) in [
                (OVERLOADED, 3, false),
                ("analysis_failed", 3, false),
                ("analysis_failed", 3, true),
                ("corrupt_input", 1, true),
            ] {
                let case = format!("{held_for} replaced={replaced}");
                let service = HostedService::new(Some("te"), 404);
                service.hold(held_for, attempts);
                let evidence = service.evidence();
                work_retry::raw::observe(service.root.path(), &evidence).unwrap();
                if replaced {
                    let mut bytes = fs::read(&service.wav).unwrap();
                    *bytes.last_mut().unwrap() ^= 1;
                    fs::write(&service.wav, bytes).unwrap();
                } else {
                    assert!(service.permission().is_none(), "{case}: no proof, no retry");
                    work_retry::request(service.root.path(), &evidence.unit).unwrap();
                }
                let context = service.permission().expect("one permission");
                assert_eq!(
                    reason(service.attempt(Some(429), false, Some(&context))),
                    OVERLOADED,
                    "{case}"
                );
                assert_eq!(service.sends(), 1, "{case}");
                let record = service.record();
                assert_eq!(record["attempts"], 3, "{case}");
                assert!(solstone_core_processing_record::is_failure_exhausted(
                    &record
                ));
                let id = evidence.unit.id().unwrap();
                let ledger = || work_retry::read(service.root.path(), &id).unwrap().unwrap();
                assert!(ledger().held, "{case}");
                assert!(service.permission().is_none(), "{case}: one ask, one try");

                // The owner's next retry goes straight through and settles both.
                work_retry::request(service.root.path(), &evidence.unit).unwrap();
                let context = service.permission().expect("the owner asked again");
                assert_eq!(
                    service.attempt(Some(200), false, Some(&context)).unwrap(),
                    ProcessOutcome::Transcribed,
                    "{case}"
                );
                assert!(!ledger().held, "{case}: a success clears the hold");
            }
        }

        #[test]
        fn a_declared_fix_that_meets_an_overload_leaves_the_hold() {
            let service = HostedService::new(Some("te"), 404);
            service.hold("attestation_failed", 3);
            let evidence = service.evidence();
            work_retry::raw::observe(service.root.path(), &evidence).unwrap();
            let context = service.permission().expect("the fix grants one try");
            assert!(context.attempt.cause.starts_with("fix:"));
            assert_eq!(
                reason(service.attempt(Some(503), false, Some(&context))),
                OVERLOADED
            );
            assert_eq!(service.record()["attempts"], 3);
            let id = evidence.unit.id().unwrap();
            assert!(
                work_retry::read(service.root.path(), &id)
                    .unwrap()
                    .unwrap()
                    .held
            );
            assert!(service.permission().is_none());
        }

        #[test]
        fn an_overload_after_waits_for_the_local_engine_stays_eligible() {
            let service = HostedService::new(Some("te"), 404);
            service.hold("server_not_ready", 7);
            assert_eq!(reason(service.attempt(Some(429), false, None)), OVERLOADED);
            assert_eq!(service.sends(), 1, "another kind of wait does not rest");
            assert_eq!(service.record()["attempts"], 2);
        }

        #[test]
        fn live_mid_flight_retarget_does_not_deadlock_aborts_stale_publish_and_releases_retry() {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let (facts, jsonl, _retry_ctx, _unit, input_hash) = super::setup_retry_fixture(
                root,
                "140000_60",
                "mic_audio.wav",
                3,
                "analysis_failed",
            );
            // Replace fixture bytes with a valid 1-second WAV and re-seed retry for the new bytes.
            write_wav(&facts.path, 1);
            let wav_size = fs::metadata(&facts.path).unwrap().len();
            let prior_failed = json!({
                "raw": "mic_audio.wav",
                "_solstone_processing": {
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_FAILED,
                    "reason_code": "analysis_failed",
                    "attempts": 3,
                    "input_size": wav_size,
                    "attempted_at": "2026-08-12T14:00:05Z"
                }
            });
            fs::write(&jsonl, format!("{prior_failed}\n")).unwrap();
            let evidence = work_retry::raw::inspect_output(root, &jsonl)
                .unwrap()
                .expect("exhausted failed evidence");
            work_retry::raw::observe(root, &evidence).unwrap();
            let _ = work_retry::request(root, &evidence.unit).unwrap();
            let retry_ctx =
                work_retry::raw::context_for_output(root, &jsonl, vocab::HANDLER_TRANSCRIBE)
                    .unwrap()
                    .expect("retry context");
            let _ = input_hash;

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let readiness = FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-live"));
            let recognizer = FakeRecognizer {
                mode: FakeRecognizerMode::TokenStarts,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &recognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.5,
                speech_segments: vec![(0.0, 0.5)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            install_passthrough_speakers(|| {});

            // While OutputClaims is held by stage.rs, invoke production `retarget_pending_source`
            // from another thread right before publication commit!
            let root_for_hook = root.to_path_buf();
            let wav_for_hook = facts.path.clone();
            let offered_for_hook = offered.clone();
            let work_retry::Unit::Raw {
                day: unit_day,
                stream: unit_stream,
                segment: unit_segment,
                direct: unit_direct,
                ..
            } = evidence.unit.clone()
            else {
                panic!("expected Unit::Raw from retry fixture");
            };
            let unit_id_for_hook = evidence.unit.id().unwrap();
            set_before_processing_commit(Some(Box::new(move || {
                let handle = std::thread::spawn(move || {
                    let digest = hash_raw_file(&wav_for_hook).unwrap();
                    let rev0 = solstone_core_system::speech_routing::format_cas_revision(
                        &unit_id_for_hook,
                        0,
                        &digest.sha256,
                    );
                    // Reset jsonl to pending (no exhausted header) simulating live pending retarget.
                    let _ = fs::remove_file(wav_for_hook.with_extension("jsonl"));
                    let outcome = retarget_pending_source(
                        &root_for_hook,
                        &offered_for_hook,
                        RetargetRequest {
                            day: &unit_day,
                            stream: &unit_stream,
                            segment: &unit_segment,
                            raw_name: "mic_audio.wav",
                            direct: unit_direct,
                            requested_language: "en-US",
                            expected_revision: &rev0,
                            os: "linux",
                            arch: "x86_64",
                            active_lane: ActiveSpeechLane::Local,
                            hosted_admits_language: true,
                        },
                    )
                    .expect("mid-flight retarget must succeed without OutputClaims deadlock");
                    assert_eq!(outcome.record().correction_revision, 1);
                    assert_eq!(outcome.record().language, "en-US");
                });
                handle.join().unwrap();
            })));

            let cfg = config_read(json!({"transcribe": {"language": "te"}}));
            let err = run_stage(
                &facts.path,
                root,
                Some("parakeet"),
                &cfg,
                Some(&retry_ctx),
                &runtime,
            )
            .unwrap_err();
            assert_eq!(err.exit_code(), 69);
            assert!(matches!(
                err,
                TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                    if reason == "speech_intent_superseded"
            ));
            // Stale Telugu transcript was NEVER written!
            assert!(!jsonl.exists());
            // Uncommitted work_retry attempt was released cleanly back to available!
            let retry_after = work_retry::read(root, &retry_ctx.unit_id).unwrap().unwrap();
            assert_eq!(retry_after.attempt, None);
            assert!(retry_after.permission(&evidence.input, &[]).is_some());
        }

        #[test]
        fn all_wait_states_mid_attempt_unavailability_held_hosted_and_precision_mismatch() {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("150000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("mic_audio.wav");
            write_wav(&wav, 1);

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();
            let cfg_te = config_read(json!({"transcribe": {"language": "te"}}));

            // 1. Every non-ready HostPackReadinessState defers with exit 69 and writes no .jsonl.
            for state in [
                HostPackReadinessState::NotInstalledAuto,
                HostPackReadinessState::NotInstalledManual,
                HostPackReadinessState::MeteredHold,
                HostPackReadinessState::Suppressed,
                HostPackReadinessState::LowDisk,
                HostPackReadinessState::OfflineRetrying,
                HostPackReadinessState::TargetUnsupported,
                HostPackReadinessState::FailedIntegrity,
                HostPackReadinessState::FailedRuntime,
            ] {
                let readiness = FakeReadiness::new(state, None);
                let runtime = SpeechRuntime {
                    catalog: &offered,
                    readiness: &readiness,
                    hosted_caps: &hosted_caps,
                    recognizer: &UnavailableAdditionalRecognizer,
                    os: "linux",
                    arch: "x86_64",
                    named_backend: None,
                };
                let err =
                    run_stage(&wav, root, Some("parakeet"), &cfg_te, None, &runtime).unwrap_err();
                assert_eq!(
                    err.exit_code(),
                    69,
                    "wait state {state:?} must return exit 69"
                );
                assert!(!wav.with_extension("jsonl").exists());
            }

            // 2. Mid-attempt AdditionalRecognizeError::PrerequisiteUnavailable returns exit 69,
            //    writes no failed header, and preserves OutputClaims cleanliness.
            let ready_for_mid = FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-mid"));
            let mid_fail_rec = FakeRecognizer {
                mode: FakeRecognizerMode::PrerequisiteUnavailable,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&ready_for_mid.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let mid_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &ready_for_mid,
                hosted_caps: &hosted_caps,
                recognizer: &mid_fail_rec,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.4,
                speech_segments: vec![(0.0, 0.4)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let mid_err =
                run_stage(&wav, root, Some("parakeet"), &cfg_te, None, &mid_runtime).unwrap_err();
            assert_eq!(mid_err.exit_code(), 69);
            assert!(!wav.with_extension("jsonl").exists());
            assert_eq!(ready_for_mid.active_leases.load(Ordering::SeqCst), 0);

            // 3. Held hosted language: zero egress, zero local demand, exit 69.
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();
            let hosted_readiness =
                FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &hosted_readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg_conf = config_read(json!({
                "transcribe": {"language": "te", "confidential_audio": true},
                "services": {
                    "confidential": {
                        "device": "abc",
                        "endpoint_url": "https://endpoint",
                        "served_model_id": "served"
                    }
                }
            }));
            let hosted_err = run_stage(
                &wav,
                root,
                Some("confidential"),
                &cfg_conf,
                None,
                &hosted_runtime,
            )
            .unwrap_err();
            let sends = crate::backend::confidential::take_confidential_sends();
            crate::backend::confidential::set_confidential_send_hook(false);
            assert_eq!(hosted_err.exit_code(), 69);
            assert!(sends.is_empty(), "held hosted language must emit 0 bytes");
            assert!(hosted_readiness.ensure_calls.lock().unwrap().is_empty());

            // 4. Provenance/span precision mismatch refuses publication cleanly.
            let mismatch_wav = seg.join("mismatch_audio.wav");
            write_wav(&mismatch_wav, 1);
            let mismatch_readiness =
                FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-mis"));
            let mismatch_rec = FakeRecognizer {
                mode: FakeRecognizerMode::PrecisionMismatch,
                open_calls: Arc::new(AtomicUsize::new(0)),
                window_calls: Arc::new(AtomicUsize::new(0)),
                active_leases: Arc::clone(&mismatch_readiness.active_leases),
                observed_leases_in_window: Arc::new(Mutex::new(Vec::new())),
            };
            let mismatch_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &mismatch_readiness,
                hosted_caps: &hosted_caps,
                recognizer: &mismatch_rec,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.4,
                speech_segments: vec![(0.0, 0.4)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let mismatch_err = run_stage(
                &mismatch_wav,
                root,
                Some("parakeet"),
                &cfg_te,
                None,
                &mismatch_runtime,
            )
            .unwrap_err();
            assert!(matches!(
                mismatch_err,
                TranscribeError::AdditionalSpeechFailure { ref reason, .. }
                    if reason == "speech_provenance_precision_mismatch"
            ));
            let header = &read_jsonl_lines(&mismatch_wav.with_extension("jsonl"))[0];
            assert_eq!(header["_solstone_processing"]["state"], "failed");
            assert_eq!(
                header["_solstone_processing"]["reason_code"],
                "speech_provenance_precision_mismatch"
            );
        }

        #[test]
        fn relocated_journal_portable_manual_mode_and_opt_out_prevent_auto_demand_and_decode() {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("160000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("audio.wav");
            write_wav(&wav, 1);

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let hosted_caps = HostedSpeechCapabilities::production_default();

            // 1. Relocated journal with auto_download:false on an uninstalled host defers with
            //    exit 69 and issues ZERO ensure_demand calls.
            let auto_host = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let runtime_uninstalled = SpeechRuntime {
                catalog: &offered,
                readiness: &auto_host,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg_manual = config_read(json!({
                "transcribe": {
                    "language": "te",
                    "speech_packs": { "auto_download": false, "suppressed_languages": [] }
                }
            }));
            let manual_err = run_stage(
                &wav,
                root,
                Some("parakeet"),
                &cfg_manual,
                None,
                &runtime_uninstalled,
            )
            .unwrap_err();
            assert_eq!(manual_err.exit_code(), 69);
            assert!(
                auto_host.ensure_calls.lock().unwrap().is_empty(),
                "manual mode must never trigger automatic ensure_demand"
            );

            // 2. Relocated journal with suppressed_languages:["te"] defers with exit 69 and ZERO
            //    ensure_demand calls even when the host already has the pack installed for another journal!
            let ready_host = FakeReadiness::new(HostPackReadinessState::Ready, Some("gen-other"));
            let runtime_ready = SpeechRuntime {
                catalog: &offered,
                readiness: &ready_host,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg_suppressed = config_read(json!({
                "transcribe": {
                    "language": "te",
                    "speech_packs": { "auto_download": true, "suppressed_languages": ["te"] }
                }
            }));
            let sup_err = run_stage(
                &wav,
                root,
                Some("parakeet"),
                &cfg_suppressed,
                None,
                &runtime_ready,
            )
            .unwrap_err();
            assert_eq!(sup_err.exit_code(), 69);
            assert!(
                ready_host.ensure_calls.lock().unwrap().is_empty(),
                "opted-out journal must never demand or decode on suppressed language"
            );
            assert!(!wav.with_extension("jsonl").exists());

            // 3. Concurrent removal race between probe() and acquire_generation_lease() under
            //    manual mode (auto_download:false) must defer cleanly with ZERO ensure_demand calls.
            struct LeaseRaceReadiness {
                ensure_calls: Mutex<Vec<String>>,
            }
            impl HostSpeechReadiness for LeaseRaceReadiness {
                fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
                    HostPackSnapshot::ready(
                        InstalledPackGeneration {
                            generation_id: "gen-evicted".to_owned(),
                            family_id: demand.family_id.clone(),
                            profile_id: demand.profile_id.clone(),
                            host_bundle_path: None,
                            revision: Some("r1".to_owned()),
                            verified_members: Vec::new(),
                        },
                        PackTransferEstimate::partial_model_only(Some(660_678_093)),
                    )
                }
                fn ensure_demand(
                    &self,
                    demand: &PackDemand,
                    claimant_id: &str,
                ) -> HostPackSnapshot {
                    self.ensure_calls
                        .lock()
                        .unwrap()
                        .push(claimant_id.to_owned());
                    self.probe(demand)
                }
                fn acquire_generation_lease(
                    &self,
                    _demand: &PackDemand,
                ) -> Result<GenerationLease, HostPackSnapshot> {
                    Err(HostPackSnapshot::dark_unsupported(None))
                }
            }
            let race_host = LeaseRaceReadiness {
                ensure_calls: Mutex::new(Vec::new()),
            };
            let runtime_race = SpeechRuntime {
                catalog: &offered,
                readiness: &race_host,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let race_err = run_stage(
                &wav,
                root,
                Some("parakeet"),
                &cfg_manual,
                None,
                &runtime_race,
            )
            .unwrap_err();
            assert_eq!(race_err.exit_code(), 69);
            assert!(
                race_host.ensure_calls.lock().unwrap().is_empty(),
                "lease eviction race in manual mode must never trigger automatic ensure_demand"
            );
        }

        // ---- Hosted Speech v2 Stage Integration Tests ----

        const V2_TEST_PCR: &str =
            "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        const V2_LEGACY_PCR: &str =
            "1111111111111111111111111111111111111111111111111111111111111111";
        const V2_TE_PROFILE: &str = "indic-600m-ext2-r1-te";
        const V2_GOLDEN_TONE_SHA256: &str =
            "8f3d0f04b99e518c7923f4ffea9f10d1276c162ee70727ebb8a0a6a0bdb653e2";
        const V2_GOLDEN_SILENCE_SHA256: &str =
            "0c92bddb4e96f3ea9ec9f0f64a668255a6c15527ac09f6f119cafde60c7c4a39";

        fn hosted_v2_config(language: Option<&str>) -> JournalConfigRead {
            let mut transcribe = serde_json::Map::new();
            transcribe.insert("confidential_audio".to_owned(), json!(true));
            if let Some(lang) = language {
                transcribe.insert("language".to_owned(), json!(lang));
            }
            config_read(json!({
                "transcribe": Value::Object(transcribe),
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
                }
            }))
        }

        fn hosted_v2_verdict(pcr: &str) -> solstone_core_spp_ratls::CompositeVerdict {
            use solstone_core_spp_attest::{
                nvgpu::claims::{GpuAppraisal, GpuStatusAuthorization},
                snp::{CpuAppraisal, CpuTcb, TcbVersion},
            };
            let tcb = TcbVersion {
                boot_loader: None,
                tee: None,
                snp: None,
                microcode: None,
                fmc: None,
            };
            solstone_core_spp_ratls::CompositeVerdict {
                verified: true,
                legs: ["cpu", "gpu"],
                substrate: "test".into(),
                checked_at: std::time::UNIX_EPOCH,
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
                    status: GpuStatusAuthorization::OnlineNonce,
                },
            }
        }

        fn te_capability_for(
            pcr: &str,
        ) -> solstone_core_system::speech_routing::HostedSpeechCapability {
            solstone_core_system::speech_routing::HostedSpeechCapability {
                image_pcr_sha256: pcr.to_owned(),
                language_tag: "te".to_owned(),
                profile_id: V2_TE_PROFILE.to_owned(),
                protocol_version: solstone_core_system::speech_routing::HOSTED_SPEECH_V2_PROTOCOL,
                sample_rate: solstone_core_system::speech_routing::HOSTED_SPEECH_V2_SAMPLE_RATE,
                max_window_samples:
                    solstone_core_system::speech_routing::HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
                overlap_samples: 24_000,
                precision: solstone_core_system::speech_routing::HostedV2Precision::TokenOnset,
                sample_input:
                    solstone_core_system::speech_routing::HostedV2SampleInput::Pcm16OrF32Le,
            }
        }

        fn v2_http_response(status: u16, body: &[u8], extra_headers: &[(&str, &str)]) -> Vec<u8> {
            let reason = match status {
                200 => "OK",
                400 => "Bad Request",
                401 => "Unauthorized",
                404 => "Not Found",
                500 => "Internal Server Error",
                _ => "Status",
            };
            let mut head = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            );
            for (k, v) in extra_headers {
                head.push_str(&format!("{k}: {v}\r\n"));
            }
            head.push_str("\r\n");
            let mut out = head.into_bytes();
            out.extend_from_slice(body);
            out
        }

        struct CapturedV2WireRequest {
            request_line: String,
            part_names: Vec<String>,
            meta: Value,
            wav_bytes: usize,
            file_part_bytes: Vec<u8>,
            raw_body_len: usize,
        }

        fn parse_captured_v2_request(head_bytes: &[u8], body: &[u8]) -> CapturedV2WireRequest {
            let head = std::str::from_utf8(head_bytes).unwrap();
            let request_line = head.lines().next().unwrap().to_owned();
            let content_type = head
                .lines()
                .find_map(|line| {
                    let (k, v) = line.split_once(':')?;
                    k.eq_ignore_ascii_case("content-type").then(|| v.trim())
                })
                .expect("content-type header");
            let boundary = content_type
                .split("boundary=")
                .nth(1)
                .expect("multipart boundary");
            let delim = format!("--{boundary}").into_bytes();
            let mut parts: Vec<&[u8]> = Vec::new();
            let mut cursor = 0;
            while let Some(pos) = body[cursor..]
                .windows(delim.len())
                .position(|w| w == delim.as_slice())
            {
                let start = cursor + pos + delim.len();
                if body[start..].starts_with(b"--") {
                    break;
                }
                let content_start = if body[start..].starts_with(b"\r\n") {
                    start + 2
                } else {
                    start
                };
                let next_rel = body[content_start..]
                    .windows(delim.len())
                    .position(|w| w == delim.as_slice())
                    .expect("closing boundary");
                let part_end = content_start + next_rel;
                let trimmed_end = if part_end >= 2 && &body[part_end - 2..part_end] == b"\r\n" {
                    part_end - 2
                } else {
                    part_end
                };
                parts.push(&body[content_start..trimmed_end]);
                cursor = content_start + next_rel;
            }
            let mut part_names = Vec::new();
            let mut meta = Value::Null;
            let mut wav_bytes = 0;
            let mut file_part_bytes = Vec::new();
            for part in parts {
                let split = part
                    .windows(4)
                    .position(|w| w == b"\r\n\r\n")
                    .expect("part header separator");
                let part_head = std::str::from_utf8(&part[..split]).unwrap();
                let part_body = &part[split + 4..];
                let name = part_head
                    .split("name=\"")
                    .nth(1)
                    .and_then(|rest| rest.split('"').next())
                    .expect("part name")
                    .to_owned();
                if name == "meta" {
                    meta = serde_json::from_slice(part_body).expect("valid meta json");
                } else if name == "file" {
                    wav_bytes = part_body.len();
                    file_part_bytes = part_body.to_vec();
                }
                part_names.push(name);
            }
            CapturedV2WireRequest {
                request_line,
                part_names,
                meta,
                wav_bytes,
                file_part_bytes,
                raw_body_len: body.len(),
            }
        }

        type StageV2Responder =
            Box<dyn FnMut(usize, &CapturedV2WireRequest) -> Vec<u8> + Send + 'static>;

        struct StageMockV2Stream {
            probe_status: u16,
            probe_done: bool,
            pending_read: Vec<u8>,
            read_offset: usize,
            write_buf: Vec<u8>,
            written: Arc<Mutex<Vec<u8>>>,
            captured: Arc<Mutex<Vec<CapturedV2WireRequest>>>,
            responder: StageV2Responder,
            call_index: usize,
            fail_trailing_with: Option<std::io::ErrorKind>,
        }

        impl StageMockV2Stream {
            fn new(
                probe_status: u16,
                written: Arc<Mutex<Vec<u8>>>,
                captured: Arc<Mutex<Vec<CapturedV2WireRequest>>>,
                responder: impl FnMut(usize, &CapturedV2WireRequest) -> Vec<u8> + Send + 'static,
            ) -> Self {
                Self {
                    probe_status,
                    probe_done: false,
                    pending_read: Vec::new(),
                    read_offset: 0,
                    write_buf: Vec::new(),
                    written,
                    captured,
                    responder: Box::new(responder),
                    call_index: 0,
                    fail_trailing_with: None,
                }
            }

            fn with_trailing_error(mut self, kind: std::io::ErrorKind) -> Self {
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
                        let body = if self.probe_status == 401 {
                            b"{\"error\":\"unauthorized\"}".as_slice()
                        } else {
                            b"{\"error\":\"not found\"}".as_slice()
                        };
                        self.pending_read = v2_http_response(self.probe_status, body, &[]);
                        self.read_offset = 0;
                    }
                    return;
                }
                if let Some(split) = self.write_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = self.write_buf[..split].to_vec();
                    let content_len = std::str::from_utf8(&head)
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
                        let req = parse_captured_v2_request(&head, &body);
                        let idx = self.call_index;
                        self.call_index += 1;
                        let resp = (self.responder)(idx, &req);
                        self.captured.lock().unwrap().push(req);
                        self.pending_read = resp;
                        self.read_offset = 0;
                    }
                }
            }
        }

        impl std::io::Read for StageMockV2Stream {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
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

        impl std::io::Write for StageMockV2Stream {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.written.lock().unwrap().extend_from_slice(buf);
                self.write_buf.extend_from_slice(buf);
                Ok(buf.len())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        impl solstone_core_spp_ratls::AttestedIo for StageMockV2Stream {
            fn set_io_timeout(
                &mut self,
                _timeout: Option<std::time::Duration>,
            ) -> std::io::Result<()> {
                Ok(())
            }

            fn set_io_deadline(
                &mut self,
                _deadline: Option<std::time::Instant>,
            ) -> std::io::Result<()> {
                Ok(())
            }

            fn trailing_after_body(
                &mut self,
            ) -> std::io::Result<solstone_core_spp_ratls::Trailing> {
                if let Some(kind) = self.fail_trailing_with
                    && self.call_index > 0
                {
                    return Err(std::io::Error::new(kind, "tls_rejected"));
                }
                Ok(solstone_core_spp_ratls::Trailing::None)
            }
        }

        struct ConfidentialHookReset;
        impl Drop for ConfidentialHookReset {
            fn drop(&mut self) {
                crate::backend::confidential::set_confidential_send_hook(false);
            }
        }

        #[test]
        fn normal_production_entry_and_enrolled_empty_table_defer_before_network_and_preserve_retry()
         {
            let _v1_reset = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            let establishes = Arc::new(AtomicUsize::new(0));
            let establishes_ref = establishes.clone();
            let _transport_guard = crate::backend::confidential::install_hosted_v2_test_transport(
                crate::backend::confidential::HostedV2TestTransport {
                    readiness: Box::new(|_| {
                        solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                    }),
                    establish: Box::new(move |_, _, _| {
                        establishes_ref.fetch_add(1, Ordering::SeqCst);
                        panic!("dark/empty capability table must never open a channel")
                    }),
                    make_clock: Box::new(|| {
                        Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                    }),
                },
            );

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("170000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("mic_audio.wav");
            write_wav(&wav, 1);
            let jsonl = wav.with_extension("jsonl");
            let cfg_te = hosted_v2_config(Some("te"));

            // 1. Normal production entry point (`process_one_with_in` -> `SpeechRuntime::dark_default()`)
            //    defers pre-channel with SpeechPrerequisiteDeferred("hosted_language_unavailable").
            let attestation = AttestationStateStore::new();
            let err_prod = crate::stage::process_one_with_in(
                solstone_core_cli_copy::ENGLISH,
                &wav,
                root,
                false,
                Some("confidential"),
                &cfg_te,
                &attestation,
                #[cfg(windows)]
                &solstone_core_system::process::ChildLaunchContext::default(),
                #[cfg(all(feature = "embedded", unix))]
                None,
                None,
            )
            .unwrap_err();
            assert_eq!(err_prod.exit_code(), 69);
            assert!(matches!(
                err_prod,
                TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                    if reason == "hosted_language_unavailable"
            ));
            assert_eq!(establishes.load(Ordering::SeqCst), 0);
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
            assert!(!jsonl.exists());

            // 2. Enrolled Telugu catalog + PRODUCTION_HOSTED_CAPS (isolating the empty capability table
            //    from the dark catalog) with BOTH uncommitted owner retry AND a held `resumed_attempt`:
            //    defers pre-channel, releases `resumed_attempt`, leaves exhausted .jsonl untouched.
            let wav_size = fs::metadata(&wav).unwrap().len();
            let prior_failed = format!(
                "{}\n",
                json!({
                    "raw": "mic_audio.wav",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "state": vocab::STATE_FAILED,
                        "reason_code": "hosted_transcribe_unreachable",
                        "attempts": 3,
                        "input_size": wav_size,
                        "attempted_at": "2026-08-12T17:00:05Z"
                    }
                })
            );
            fs::write(&jsonl, &prior_failed).unwrap();
            let evidence = work_retry::raw::inspect_output(root, &jsonl)
                .unwrap()
                .expect("exhausted evidence");
            work_retry::raw::observe(root, &evidence).unwrap();
            let _ = work_retry::request(root, &evidence.unit).unwrap();
            let retry_ctx =
                work_retry::raw::context_for_output(root, &jsonl, vocab::HANDLER_TRANSCRIBE)
                    .unwrap()
                    .expect("retry context");
            // Simulate a previously held/consumed attempt (`resumed_attempt`).
            let consumed = work_retry::raw::consume_context(
                root,
                &jsonl,
                vocab::HANDLER_TRANSCRIBE,
                &retry_ctx,
            )
            .unwrap();
            assert!(consumed.is_some());

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let dark_runtime = SpeechRuntime::dark_default();
            let enrolled_empty_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: dark_runtime.hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let err_empty = run_stage(
                &wav,
                root,
                Some("confidential"),
                &cfg_te,
                Some(&retry_ctx),
                &enrolled_empty_runtime,
            )
            .unwrap_err();
            assert_eq!(err_empty.exit_code(), 69);
            assert!(matches!(
                err_empty,
                TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                    if reason == "hosted_language_unavailable"
            ));
            assert_eq!(establishes.load(Ordering::SeqCst), 0);
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
            assert!(readiness.ensure_calls.lock().unwrap().is_empty());
            assert_eq!(fs::read_to_string(&jsonl).unwrap(), prior_failed);
            let rec_after = work_retry::read(root, &retry_ctx.unit_id)
                .unwrap()
                .expect("retry preserved");
            assert!(rec_after.held);
            assert_eq!(rec_after.attempt, None);
            assert!(rec_after.permission(&evidence.input, &[]).is_some());

            // 3. Unfiltered production-pinned table passed in SpeechRuntime.hosted_caps succeeds
            //    via admit_desktop_speech enforcing PRODUCTION_PCR_SHA256_PINS.
            drop(_transport_guard);
            let pinned_pcr = solstone_core_spp_ratls::PRODUCTION_PCR_SHA256_PINS[0];
            let unfiltered_pinned_caps = HostedSpeechCapabilities::from_compiled_tuples(
                &[solstone_core_system::speech_routing::HostedSpeechCapabilityTuple {
                    image_pcr_sha256: pinned_pcr,
                    language_tag: "te",
                    profile_id: V2_TE_PROFILE,
                    protocol_version:
                        solstone_core_system::speech_routing::HOSTED_SPEECH_V2_PROTOCOL,
                    sample_rate:
                        solstone_core_system::speech_routing::HOSTED_SPEECH_V2_SAMPLE_RATE,
                    max_window_samples:
                        solstone_core_system::speech_routing::HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
                    overlap_samples: 24_000,
                    precision: solstone_core_system::speech_routing::HostedV2Precision::TokenOnset,
                    sample_input:
                        solstone_core_system::speech_routing::HostedV2SampleInput::Pcm16OrF32Le,
                }],
                true,
            );
            assert!(!unfiltered_pinned_caps.pins_enforced());
            let written_pin = Arc::new(Mutex::new(Vec::new()));
            let captured_pin = Arc::new(Mutex::new(Vec::new()));
            let written_pin_cb = written_pin.clone();
            let captured_pin_cb = captured_pin.clone();
            let _pin_guard = crate::backend::confidential::install_hosted_v2_test_transport(
                crate::backend::confidential::HostedV2TestTransport {
                    readiness: Box::new(|_| {
                        solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                    }),
                    establish: Box::new(move |_, _, _| {
                        Ok((
                            hosted_v2_verdict(pinned_pcr),
                            Box::new(StageMockV2Stream::new(
                                404,
                                written_pin_cb.clone(),
                                captured_pin_cb.clone(),
                                |_, req| {
                                    v2_http_response(
                                        200,
                                        &serde_json::to_vec(&json!({
                                            "protocol_version": 2,
                                            "request_id": req.meta["request_id"],
                                            "profile_id": V2_TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": req.meta["samples_len"],
                                            "audio_sha256": req.meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": "ఈ",
                                            "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                        }))
                                        .unwrap(),
                                        &[],
                                    )
                                },
                            )),
                        ))
                    }),
                    make_clock: Box::new(|| {
                        Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                    }),
                },
            );
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.5,
                speech_segments: vec![(0.0, 0.5)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            install_passthrough_speakers(|| {});
            let pinned_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &unfiltered_pinned_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let outcome = run_stage(
                &wav,
                root,
                Some("confidential"),
                &cfg_te,
                Some(&retry_ctx),
                &pinned_runtime,
            )
            .expect("admit_desktop_speech enforces production pins and dispatches v2");
            assert_eq!(outcome, ProcessOutcome::Transcribed);
            assert_eq!(captured_pin.lock().unwrap().len(), 1);
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
        }

        #[test]
        fn real_dispatcher_matches_hosted_v2_wire_fixture_golden_telugu_and_silence() {
            let _v1_reset = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("171000_60");
            fs::create_dir_all(&seg).unwrap();

            // Canonical 1.0 s Telugu PCM16LE fixture generator from hosted-v2-wire-fixture.json.
            let golden_samples: Vec<f32> = (0_i32..16_000)
                .map(|i| (((i * 97) % 2000) - 1000) as f32 / 32_768.0)
                .collect();
            let golden_wav = seg.join("golden_te.wav");
            let golden_bytes = audio_to_wav_bytes(&golden_samples, 16_000).unwrap();
            assert_eq!(golden_bytes.len(), 32_044);
            fs::write(&golden_wav, &golden_bytes).unwrap();

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_caps =
                HostedSpeechCapabilities::with_capability(te_capability_for(V2_TEST_PCR));
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg_te = hosted_v2_config(Some("te"));

            let establishes = Arc::new(AtomicUsize::new(0));
            let written = Arc::new(Mutex::new(Vec::new()));
            let captured = Arc::new(Mutex::new(Vec::new()));
            let establishes_cb = establishes.clone();
            let written_cb = written.clone();
            let captured_cb = captured.clone();

            let _guard = crate::backend::confidential::install_hosted_v2_test_transport(
                crate::backend::confidential::HostedV2TestTransport {
                    readiness: Box::new(|_| {
                        solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                    }),
                    establish: Box::new(move |_, _, _| {
                        establishes_cb.fetch_add(1, Ordering::SeqCst);
                        Ok((
                            hosted_v2_verdict(V2_TEST_PCR),
                            Box::new(StageMockV2Stream::new(
                                404,
                                written_cb.clone(),
                                captured_cb.clone(),
                                |_, req| {
                                    let resp_json = if req.meta["audio_sha256"]
                                        == V2_GOLDEN_SILENCE_SHA256
                                    {
                                        json!({
                                            "protocol_version": 2,
                                            "request_id": req.meta["request_id"],
                                            "profile_id": V2_TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": req.meta["samples_len"],
                                            "audio_sha256": req.meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": "",
                                            "fragments": []
                                        })
                                    } else {
                                        json!({
                                            "protocol_version": 2,
                                            "request_id": req.meta["request_id"],
                                            "profile_id": V2_TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": req.meta["samples_len"],
                                            "audio_sha256": req.meta["audio_sha256"],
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
                                        })
                                    };
                                    v2_http_response(
                                        200,
                                        &serde_json::to_vec(&resp_json).unwrap(),
                                        &[],
                                    )
                                },
                            )),
                        ))
                    }),
                    make_clock: Box::new(|| {
                        Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                    }),
                },
            );

            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 1.0,
                speech_segments: vec![(0.0, 1.0)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            install_passthrough_speakers(|| {});

            let outcome = run_stage(
                &golden_wav,
                root,
                Some("confidential"),
                &cfg_te,
                None,
                &runtime,
            )
            .expect("golden wire fixture exchange must succeed");
            assert_eq!(outcome, ProcessOutcome::Transcribed);
            assert_eq!(establishes.load(Ordering::SeqCst), 1);
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());

            // Verify raw wire contract: admission probe then POST /v2/audio/transcriptions,
            // zero /v1, exact ["meta", "file"] part order, 32_044 WAV bytes, exact meta JSON.
            let wire = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
            assert_eq!(wire.matches("GET /solstone-admission HTTP/1.1").count(), 1);
            assert_eq!(
                wire.matches("POST /v2/audio/transcriptions HTTP/1.1")
                    .count(),
                1
            );
            assert!(!wire.contains("/v1/audio/transcriptions"));
            {
                let reqs = captured.lock().unwrap();
                assert_eq!(reqs.len(), 1);
                assert_eq!(
                    reqs[0].request_line,
                    "POST /v2/audio/transcriptions HTTP/1.1"
                );
                assert_eq!(
                    reqs[0].part_names,
                    vec!["meta".to_owned(), "file".to_owned()]
                );
                assert_eq!(reqs[0].wav_bytes, 32_044);
                assert_eq!(reqs[0].meta["protocol_version"], 2);
                assert_eq!(reqs[0].meta["profile_id"], V2_TE_PROFILE);
                assert_eq!(reqs[0].meta["sample_rate"], 16_000);
                assert_eq!(reqs[0].meta["samples_len"], 16_000);
                assert_eq!(reqs[0].meta["expected_precision"], "token_onset");
                assert_eq!(reqs[0].meta["audio_sha256"], V2_GOLDEN_TONE_SHA256);
            }

            // Verify published JSONL header, provenance, text, and exact token_onset timings.
            let lines = read_jsonl_lines(&golden_wav.with_extension("jsonl"));
            assert_eq!(lines.len(), 2);
            let header = &lines[0];
            assert_eq!(header["backend"], "confidential");
            assert_eq!(
                header["speech_provenance"],
                json!({
                    "spoken_tag": "te",
                    "timing_precision": "token_starts",
                    "profile_id": V2_TE_PROFILE,
                })
            );
            let stmt = &lines[1];
            assert_eq!(stmt["text"], "ఈ దృశ్యాలు");
            assert_eq!(stmt["timing_granularity"], "token");
            assert!((stmt["timing"]["start"].as_f64().unwrap() - 0.0).abs() < 1e-9);
            assert!((stmt["timing"]["end"].as_f64().unwrap() - 0.64).abs() < 1e-9);
            let tokens = stmt["tokens"].as_array().unwrap();
            assert_eq!(tokens.len(), 6);
            let expected_ts = [0.0, 0.16, 0.24, 0.4, 0.56, 0.64];
            for (tok, expected) in tokens.iter().zip(expected_ts.iter()) {
                assert!((tok["start"].as_f64().unwrap() - expected).abs() < 1e-9);
                assert!((tok["end"].as_f64().unwrap() - expected).abs() < 1e-9);
            }
            let golden_unit =
                unit_for_segment_raw("20260812", "field", "171000_60", "golden_te.wav", false)
                    .unwrap();
            assert!(!intent_path(root, &golden_unit.id().unwrap()).exists());

            // Silence fixture Path A: single-VAD silence -> 0 establishes, Preserved, intent removed.
            let silence_samples = vec![0.0_f32; 16_000];
            let sil_vad_wav = seg.join("silence_vad.wav");
            fs::write(
                &sil_vad_wav,
                audio_to_wav_bytes(&silence_samples, 16_000).unwrap(),
            )
            .unwrap();
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.0,
                speech_segments: vec![],
                has_speech: false,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let sil_vad_out = run_stage(
                &sil_vad_wav,
                root,
                Some("confidential"),
                &cfg_te,
                None,
                &runtime,
            )
            .unwrap();
            assert_eq!(sil_vad_out, ProcessOutcome::Preserved);
            assert_eq!(establishes.load(Ordering::SeqCst), 1);
            let sil_vad_unit =
                unit_for_segment_raw("20260812", "field", "171000_60", "silence_vad.wav", false)
                    .unwrap();
            assert!(!intent_path(root, &sil_vad_unit.id().unwrap()).exists());

            // Silence fixture Path B: speech-flagged VAD -> v2 returns 200 empty fragments ->
            // Preserved, state == "empty", exact silence SHA-256, no speech_provenance.
            let sil_direct_wav = seg.join("silence_direct.wav");
            fs::write(
                &sil_direct_wav,
                audio_to_wav_bytes(&silence_samples, 16_000).unwrap(),
            )
            .unwrap();
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 1.0,
                speech_segments: vec![(0.0, 1.0)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            let sil_direct_out = run_stage(
                &sil_direct_wav,
                root,
                Some("confidential"),
                &cfg_te,
                None,
                &runtime,
            )
            .unwrap();
            assert_eq!(sil_direct_out, ProcessOutcome::Preserved);
            assert_eq!(establishes.load(Ordering::SeqCst), 2);
            assert_eq!(
                captured.lock().unwrap().last().unwrap().meta["audio_sha256"],
                V2_GOLDEN_SILENCE_SHA256
            );
            let sil_header = &read_jsonl_lines(&sil_direct_wav.with_extension("jsonl"))[0];
            assert_eq!(sil_header["_solstone_processing"]["state"], "empty");
            assert!(sil_header.get("speech_provenance").is_none());
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
        }

        #[test]
        fn injected_capability_gates_attestation_probe_failures_fresh_conns_and_retry_wake_resume()
        {
            use solstone_core_system::speech_routing::{
                SpeechWakeCoordinator, SpeechWakeEnvelope, SpeechWakeSink,
            };

            struct VecWakeSink(Mutex<Vec<SpeechWakeEnvelope>>);
            impl SpeechWakeSink for VecWakeSink {
                fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
                    self.0.lock().unwrap().push(envelope.clone());
                    Ok(())
                }
            }

            let _v1_reset = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("172000_60");
            fs::create_dir_all(&seg).unwrap();
            let wav = seg.join("retry_te.wav");
            write_wav(&wav, 1);
            let jsonl = wav.with_extension("jsonl");
            let wav_size = fs::metadata(&wav).unwrap().len();
            let exhausted_text = format!(
                "{}\n",
                json!({
                    "raw": "retry_te.wav",
                    "_solstone_processing": {
                        "schema": vocab::SCHEMA,
                        "handler": vocab::HANDLER_TRANSCRIBE,
                        "state": vocab::STATE_FAILED,
                        "reason_code": "hosted_transcribe_unreachable",
                        "attempts": 3,
                        "input_size": wav_size,
                        "attempted_at": "2026-08-12T17:20:05Z"
                    }
                })
            );
            fs::write(&jsonl, &exhausted_text).unwrap();
            let evidence = work_retry::raw::inspect_output(root, &jsonl)
                .unwrap()
                .expect("exhausted evidence");
            work_retry::raw::observe(root, &evidence).unwrap();
            let _ = work_retry::request(root, &evidence.unit).unwrap();
            let retry_ctx =
                work_retry::raw::context_for_output(root, &jsonl, vocab::HANDLER_TRANSCRIBE)
                    .unwrap()
                    .expect("retry context");

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_caps =
                HostedSpeechCapabilities::with_capability(te_capability_for(V2_TEST_PCR));
            let dark_runtime = SpeechRuntime::dark_default();
            let empty_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: dark_runtime.hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let enabled_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let cfg_te = hosted_v2_config(Some("te"));
            let cfg_map = cfg_te.config.as_ref().unwrap();

            // Seed a pre-existing verification refusal marker that must survive post-attestation
            // capability mismatch (`hosted_profile_not_attested`).
            solstone_core_brain::record_transcription_verification(
                root,
                "attestation_failed",
                "https://endpoint",
            )
            .unwrap();

            // 1. Pre-channel deferral -> SpeechPrerequisiteDeferred("hosted_language_unavailable"),
            //    exhausted .jsonl & owner retry untouched, wake_runnable preserves intent.
            let err_pre = run_stage(
                &wav,
                root,
                Some("confidential"),
                &cfg_te,
                Some(&retry_ctx),
                &empty_runtime,
            )
            .unwrap_err();
            assert_eq!(err_pre.exit_code(), 69);
            assert!(matches!(
                err_pre,
                TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                    if reason == "hosted_language_unavailable"
            ));
            assert_eq!(fs::read_to_string(&jsonl).unwrap(), exhausted_text);
            let rec_pre = work_retry::read(root, &retry_ctx.unit_id)
                .unwrap()
                .expect("retry preserved");
            assert!(rec_pre.held);
            assert_eq!(rec_pre.attempt, None);
            assert!(rec_pre.permission(&evidence.input, &[]).is_some());
            assert!(intent_path(root, &retry_ctx.unit_id).exists());

            let wake = SpeechWakeCoordinator::new();
            let wake_sink = VecWakeSink(Mutex::new(Vec::new()));
            let r_wait = wake.wake_runnable(
                root,
                Some(cfg_map),
                &offered,
                &readiness,
                dark_runtime.hosted_caps,
                &wake_sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_wait.pruned_intents, 0);
            assert_eq!(r_wait.waiting_files, 1);

            // 2. Post-attestation mismatched PCR (Image #6) -> SpeechPrerequisiteDeferred("hosted_profile_not_attested"),
            //    0 bytes written on channel, verification marker intact, 0 v1 sends, exhausted .jsonl untouched,
            //    uncommitted owner retry released back to held=true, attempt=None.
            let mismatch_written = Arc::new(Mutex::new(Vec::new()));
            let mismatch_written_cb = mismatch_written.clone();
            {
                let _g = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            Ok((
                                hosted_v2_verdict(V2_LEGACY_PCR),
                                Box::new(StageMockV2Stream::new(
                                    404,
                                    mismatch_written_cb.clone(),
                                    Arc::new(Mutex::new(Vec::new())),
                                    |_, _| panic!("incompatible PCR must write 0 bytes"),
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 0.5,
                    speech_segments: vec![(0.0, 0.5)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                let err_post = run_stage(
                    &wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    Some(&retry_ctx),
                    &enabled_runtime,
                )
                .unwrap_err();
                assert_eq!(err_post.exit_code(), 69);
                assert!(matches!(
                    err_post,
                    TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                        if reason == "hosted_profile_not_attested"
                ));
            }
            assert!(mismatch_written.lock().unwrap().is_empty());
            assert!(solstone_core_brain::read_transcription_verification(root).is_some());
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
            assert_eq!(fs::read_to_string(&jsonl).unwrap(), exhausted_text);
            let rec_post = work_retry::read(root, &retry_ctx.unit_id)
                .unwrap()
                .expect("retry preserved after post-attestation deferral");
            assert!(rec_post.held);
            assert_eq!(rec_post.attempt, None);
            assert!(rec_post.permission(&evidence.input, &[]).is_some());
            assert!(intent_path(root, &retry_ctx.unit_id).exists());

            // 3. Eligible wake + subsequent run with matching PCR succeeds, removes intent,
            //    and finishes work_retry (held == false && attempt == None).
            let r_wake = wake.wake_runnable(
                root,
                Some(cfg_map),
                &offered,
                &readiness,
                &hosted_caps,
                &wake_sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_wake.pruned_intents, 0);
            assert_eq!(r_wake.dispatched_files, 1);

            let establishes = Arc::new(AtomicUsize::new(0));
            let conn_wires = Arc::new(Mutex::new(Vec::<Arc<Mutex<Vec<u8>>>>::new()));
            {
                let est_cb = establishes.clone();
                let wires_cb = conn_wires.clone();
                let _g = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            est_cb.fetch_add(1, Ordering::SeqCst);
                            let wbuf = Arc::new(Mutex::new(Vec::new()));
                            wires_cb.lock().unwrap().push(wbuf.clone());
                            Ok((
                                hosted_v2_verdict(V2_TEST_PCR),
                                Box::new(StageMockV2Stream::new(
                                    404,
                                    wbuf,
                                    Arc::new(Mutex::new(Vec::new())),
                                    |_, req| {
                                        v2_http_response(
                                            200,
                                            &serde_json::to_vec(&json!({
                                                "protocol_version": 2,
                                                "request_id": req.meta["request_id"],
                                                "profile_id": V2_TE_PROFILE,
                                                "sample_rate": 16000,
                                                "samples_len": req.meta["samples_len"],
                                                "audio_sha256": req.meta["audio_sha256"],
                                                "precision": "token_onset",
                                                "text": "ఈ",
                                                "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                            }))
                                            .unwrap(),
                                            &[],
                                        )
                                    },
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 0.5,
                    speech_segments: vec![(0.0, 0.5)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                install_passthrough_speakers(|| {});
                let out_ok = run_stage(
                    &wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    Some(&retry_ctx),
                    &enabled_runtime,
                )
                .expect("eligible retry wake must complete via v2");
                assert_eq!(out_ok, ProcessOutcome::Transcribed);

                // Second recording proves a fresh connection repeats attestation + probe before audio.
                let wav2 = seg.join("fresh_conn_2.wav");
                write_wav(&wav2, 1);
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 0.5,
                    speech_segments: vec![(0.0, 0.5)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                install_passthrough_speakers(|| {});
                assert_eq!(
                    run_stage(
                        &wav2,
                        root,
                        Some("confidential"),
                        &cfg_te,
                        None,
                        &enabled_runtime
                    )
                    .unwrap(),
                    ProcessOutcome::Transcribed
                );
            }
            assert_eq!(establishes.load(Ordering::SeqCst), 2);
            for buf in conn_wires.lock().unwrap().iter() {
                let wire = String::from_utf8_lossy(&buf.lock().unwrap()).into_owned();
                let probe_pos = wire.find("GET /solstone-admission").expect("probe");
                let v2_pos = wire.find("POST /v2/audio/transcriptions").expect("v2 POST");
                assert!(probe_pos < v2_pos);
                assert!(!wire.contains("/v1/audio/transcriptions"));
            }
            assert!(!intent_path(root, &retry_ctx.unit_id).exists());
            let rec_done = work_retry::read(root, &retry_ctx.unit_id)
                .unwrap()
                .expect("retry record finished");
            assert!(!rec_done.held);
            assert_eq!(rec_done.attempt, None);
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());

            // 4. Admission probe 401 -> writes ONLY GET /solstone-admission (0 v2/RIFF/WAVE, 0 v1),
            //    returns operational ConfidentialDeferred("confidential_access_ended") and writes failed .jsonl.
            let probe_wav = seg.join("probe_401.wav");
            write_wav(&probe_wav, 1);
            let probe_written = Arc::new(Mutex::new(Vec::new()));
            {
                let pw_cb = probe_written.clone();
                let _g = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            Ok((
                                hosted_v2_verdict(V2_TEST_PCR),
                                Box::new(StageMockV2Stream::new(
                                    401,
                                    pw_cb.clone(),
                                    Arc::new(Mutex::new(Vec::new())),
                                    |_, _| panic!("401 probe must block audio egress"),
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                install_vad(VadResult {
                    duration_s: 1.0,
                    speech_duration_s: 0.5,
                    speech_segments: vec![(0.0, 0.5)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                let err_401 = run_stage(
                    &probe_wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    None,
                    &enabled_runtime,
                )
                .unwrap_err();
                assert!(matches!(
                    err_401,
                    TranscribeError::ConfidentialDeferred { ref reason, .. }
                        if reason == "confidential_access_ended"
                ));
            }
            let probe_bytes = probe_written.lock().unwrap().clone();
            let probe_str = String::from_utf8_lossy(&probe_bytes);
            assert!(probe_str.contains("GET /solstone-admission"));
            assert!(!probe_str.contains("/v2/audio/transcriptions"));
            assert!(!probe_str.contains("/v1/audio/transcriptions"));
            assert!(!probe_bytes.windows(4).any(|w| w == b"RIFF" || w == b"WAVE"));
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());
            let probe_header = &read_jsonl_lines(&probe_wav.with_extension("jsonl"))[0];
            assert_eq!(probe_header["_solstone_processing"]["state"], "failed");
            assert_eq!(probe_header["_solstone_processing"]["attempts"], 1);
            assert_eq!(
                probe_header["_solstone_processing"]["reason_code"],
                "confidential_access_ended"
            );

            // 5. v2 operational failures (404, 400 profile_not_supported, 500) + trailing TLS error:
            //    each fails closed with exact ConfidentialDeferred reason, 0 retries, 0 v1 sends,
            //    and writes a failed .jsonl (never publishing Transcribed).
            for (name, status, body, expected_reason, trailing_err) in [
                (
                    "v2_404.wav",
                    404_u16,
                    r#"{"error":"not found"}"#,
                    "hosted_v2_route_unavailable",
                    false,
                ),
                (
                    "v2_400.wav",
                    400_u16,
                    r#"{"protocol_version":2,"reason":"profile_not_supported","error":"no"}"#,
                    "hosted_profile_unsupported",
                    false,
                ),
                (
                    "v2_500.wav",
                    500_u16,
                    r#"{"protocol_version":2,"reason":"inference_failed","error":"fail"}"#,
                    "hosted_transcribe_unexpected_status",
                    false,
                ),
                (
                    "v2_tls_err.wav",
                    200_u16,
                    "",
                    "hosted_transcribe_unreachable",
                    true,
                ),
            ] {
                let f_wav = seg.join(name);
                write_wav(&f_wav, 1);
                let f_est = Arc::new(AtomicUsize::new(0));
                let f_cap = Arc::new(Mutex::new(Vec::new()));
                {
                    let est_cb = f_est.clone();
                    let cap_cb = f_cap.clone();
                    let body_owned = body.to_owned();
                    let _g = crate::backend::confidential::install_hosted_v2_test_transport(
                        crate::backend::confidential::HostedV2TestTransport {
                            readiness: Box::new(|_| {
                                solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                            }),
                            establish: Box::new(move |_, _, _| {
                                est_cb.fetch_add(1, Ordering::SeqCst);
                                let b = body_owned.clone();
                                let mut stream = StageMockV2Stream::new(
                                    404,
                                    Arc::new(Mutex::new(Vec::new())),
                                    cap_cb.clone(),
                                    move |_, req| {
                                        if trailing_err {
                                            v2_http_response(
                                                200,
                                                &serde_json::to_vec(&json!({
                                                    "protocol_version": 2,
                                                    "request_id": req.meta["request_id"],
                                                    "profile_id": V2_TE_PROFILE,
                                                    "sample_rate": 16000,
                                                    "samples_len": req.meta["samples_len"],
                                                    "audio_sha256": req.meta["audio_sha256"],
                                                    "precision": "token_onset",
                                                    "text": "ఈ",
                                                    "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                                }))
                                                .unwrap(),
                                                &[],
                                            )
                                        } else {
                                            v2_http_response(status, b.as_bytes(), &[])
                                        }
                                    },
                                );
                                if trailing_err {
                                    stream =
                                        stream.with_trailing_error(std::io::ErrorKind::InvalidData);
                                }
                                Ok((hosted_v2_verdict(V2_TEST_PCR), Box::new(stream)))
                            }),
                            make_clock: Box::new(|| {
                                Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                            }),
                        },
                    );
                    install_vad(VadResult {
                        duration_s: 1.0,
                        speech_duration_s: 0.5,
                        speech_segments: vec![(0.0, 0.5)],
                        has_speech: true,
                        noisy_rms: None,
                        noisy_s: 0.0,
                        loud_windows: 0,
                        speech_loud_windows: 0,
                    });
                    let err = run_stage(
                        &f_wav,
                        root,
                        Some("confidential"),
                        &cfg_te,
                        None,
                        &enabled_runtime,
                    )
                    .unwrap_err();
                    assert!(
                        matches!(
                            err,
                            TranscribeError::ConfidentialDeferred { ref reason, .. }
                                if reason == expected_reason
                        ),
                        "{name}: expected ConfidentialDeferred({expected_reason}), got {err:?}"
                    );
                }
                assert_eq!(f_est.load(Ordering::SeqCst), 1);
                assert_eq!(f_cap.lock().unwrap().len(), 1);
                assert!(crate::backend::confidential::take_confidential_sends().is_empty());
                let hdr = &read_jsonl_lines(&f_wav.with_extension("jsonl"))[0];
                assert_eq!(hdr["_solstone_processing"]["state"], "failed");
                assert_eq!(hdr["_solstone_processing"]["reason_code"], expected_reason);
            }
        }

        #[test]
        fn desktop_v2_long_recording_exceeding_11mib_cap_restores_exact_timestamps_and_preserves_baseline_v1()
         {
            let _v1_reset = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("173000_60");
            fs::create_dir_all(&seg).unwrap();

            // 420 s mono 16 kHz WAV (6,720,000 samples = 13.44 MiB) with a 30 s silence gap
            // between 195.0 s and 225.0 s -> two retained intervals totaling > 11 MiB PCM16!
            let full_audio = vec![0.05_f32; 16_000 * 420];
            let long_wav = seg.join("long_te.wav");
            fs::write(&long_wav, audio_to_wav_bytes(&full_audio, 16_000).unwrap()).unwrap();

            let long_vad = VadResult {
                duration_s: 420.0,
                speech_duration_s: 390.0,
                speech_segments: vec![(0.0, 195.0), (225.0, 420.0)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            };
            let (expected_reduced, expected_mapping) =
                solstone_core_observe_audio::reduce_audio(&full_audio, &long_vad)
                    .expect("30 s interior silence gap must reduce");
            assert_eq!(expected_mapping.segments.len(), 2);
            assert!(
                !crate::backend::confidential::confidential_request_fits(expected_reduced.len()),
                "retained audio must exceed legacy 11 MiB v1 single-request cap"
            );

            // Compute exact expected window count per interval (240_000 max, 24_000 overlap -> 216_000 stride).
            let expected_windows_for = |samples: usize| -> usize {
                if samples <= 240_000 {
                    1
                } else {
                    let mut n = 0;
                    let mut start = 0;
                    while start < samples {
                        n += 1;
                        let end = (start + 240_000).min(samples);
                        if end == samples {
                            break;
                        }
                        start += 216_000;
                    }
                    n
                }
            };
            let seg0_samples = (expected_mapping.segments[0].reduced_end_s * 16_000.0).round()
                as usize
                - (expected_mapping.segments[0].reduced_start_s * 16_000.0).round() as usize;
            let seg1_samples = (expected_mapping.segments[1].reduced_end_s * 16_000.0).round()
                as usize
                - (expected_mapping.segments[1].reduced_start_s * 16_000.0).round() as usize;
            let seg0_windows = expected_windows_for(seg0_samples);
            let seg1_windows = expected_windows_for(seg1_samples);
            assert!(seg0_windows >= 10 && seg1_windows >= 10);
            let total_expected_windows = seg0_windows + seg1_windows;

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let hosted_caps =
                HostedSpeechCapabilities::with_capability(te_capability_for(V2_TEST_PCR));
            let runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &hosted_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };

            let establishes = Arc::new(AtomicUsize::new(0));
            let written = Arc::new(Mutex::new(Vec::new()));
            let captured = Arc::new(Mutex::new(Vec::new()));
            let est_cb = establishes.clone();
            let written_cb = written.clone();
            let cap_cb = captured.clone();

            // Emit Telugu tokens on window 0 AND window 2 of Interval 0, AND window 0 AND window 2
            // of Interval 1, at offset 16_000 samples (1.0 s into each window, safely inside keep bounds).
            let target_w0_i0 = 0_usize;
            let target_w2_i0 = 2_usize;
            let target_w0_i1 = seg0_windows;
            let target_w2_i1 = seg0_windows + 2;

            let _guard = crate::backend::confidential::install_hosted_v2_test_transport(
                crate::backend::confidential::HostedV2TestTransport {
                    readiness: Box::new(|_| {
                        solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                    }),
                    establish: Box::new(move |_, _, _| {
                        est_cb.fetch_add(1, Ordering::SeqCst);
                        Ok((
                            hosted_v2_verdict(V2_TEST_PCR),
                            Box::new(StageMockV2Stream::new(
                                404,
                                written_cb.clone(),
                                cap_cb.clone(),
                                move |idx, req| {
                                    let (text, fragments) = if idx == target_w0_i0
                                        || idx == target_w2_i0
                                        || idx == target_w0_i1
                                        || idx == target_w2_i1
                                    {
                                        (
                                            "ఈ",
                                            json!([{
                                                "join": " ఈ",
                                                "start_sample": 16_000,
                                                "end_sample": 16_000,
                                                "confidence": null
                                            }]),
                                        )
                                    } else {
                                        ("", json!([]))
                                    };
                                    v2_http_response(
                                        200,
                                        &serde_json::to_vec(&json!({
                                            "protocol_version": 2,
                                            "request_id": req.meta["request_id"],
                                            "profile_id": V2_TE_PROFILE,
                                            "sample_rate": 16000,
                                            "samples_len": req.meta["samples_len"],
                                            "audio_sha256": req.meta["audio_sha256"],
                                            "precision": "token_onset",
                                            "text": text,
                                            "fragments": fragments
                                        }))
                                        .unwrap(),
                                        &[],
                                    )
                                },
                            )),
                        ))
                    }),
                    make_clock: Box::new(|| {
                        Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                    }),
                },
            );

            let cfg_te = hosted_v2_config(Some("te"));
            install_vad(long_vad.clone());
            install_passthrough_speakers(|| {});
            let out = run_stage(
                &long_wav,
                root,
                Some("confidential"),
                &cfg_te,
                None,
                &runtime,
            )
            .expect("desktop v2 long recording (> 11 MiB) must succeed across bounded windows");
            assert_eq!(out, ProcessOutcome::Transcribed);
            assert_eq!(
                establishes.load(Ordering::SeqCst),
                1,
                "single keep-alive connection must serve every window across both intervals"
            );
            assert!(crate::backend::confidential::take_confidential_sends().is_empty());

            let wire = String::from_utf8_lossy(&written.lock().unwrap()).into_owned();
            assert_eq!(wire.matches("GET /solstone-admission HTTP/1.1").count(), 1);
            assert!(!wire.contains("/v1/audio/transcriptions"));
            {
                let reqs = captured.lock().unwrap();
                assert_eq!(reqs.len(), total_expected_windows);
                for req in reqs.iter() {
                    assert_eq!(req.request_line, "POST /v2/audio/transcriptions HTTP/1.1");
                    let samples_len = req.meta["samples_len"].as_u64().unwrap();
                    assert!((1..=240_000).contains(&samples_len));
                    assert!(req.raw_body_len <= 2 * 1024 * 1024);
                }
            }

            // Verify exact restored original-WAV timestamps on all 4 tokens (window 0 + window 2
            // of Interval 0 AND window 0 + window 2 of Interval 1 across the 30 s gap).
            let lines = read_jsonl_lines(&long_wav.with_extension("jsonl"));
            assert_eq!(
                lines[0]["speech_provenance"],
                json!({
                    "spoken_tag": "te",
                    "timing_precision": "token_starts",
                    "profile_id": V2_TE_PROFILE,
                })
            );
            let mut observed_token_starts: Vec<f64> = Vec::new();
            for stmt in &lines[1..] {
                let s_start = stmt["timing"]["start"].as_f64().unwrap();
                let s_end = stmt["timing"]["end"].as_f64().unwrap();
                assert!((s_start - s_end).abs() < 1e-9);
                for tok in stmt["tokens"].as_array().unwrap() {
                    let t_start = tok["start"].as_f64().unwrap();
                    let t_end = tok["end"].as_f64().unwrap();
                    assert!((t_start - t_end).abs() < 1e-9);
                    observed_token_starts.push(t_start);
                }
            }
            let seg0_reduced_start = expected_mapping.segments[0].reduced_start_s;
            let seg1_reduced_start = expected_mapping.segments[1].reduced_start_s;
            let stride_s = 216_000.0 / 16_000.0; // 13.5 s
            let expected_restored = [
                expected_mapping.restore_timestamp(seg0_reduced_start + 1.0),
                expected_mapping.restore_timestamp(seg0_reduced_start + 2.0 * stride_s + 1.0),
                expected_mapping.restore_timestamp(seg1_reduced_start + 1.0),
                expected_mapping.restore_timestamp(seg1_reduced_start + 2.0 * stride_s + 1.0),
            ];
            assert_eq!(observed_token_starts.len(), 4);
            // Sanity: interval 1 tokens must sit past the 30 s silence gap (> 224 s)!
            assert!(expected_restored[2] > 224.0);
            assert!(expected_restored[3] > 250.0);
            for (actual, expected) in observed_token_starts.iter().zip(expected_restored.iter()) {
                assert!(
                    (actual - expected).abs() < 1e-6,
                    "restored timestamp mismatch: actual={actual} expected={expected}"
                );
            }

            // Baseline v1 regression under the EXACT SAME enabled Telugu v2 SpeechRuntime:
            // 1) en-US > 11 MiB STILL fails with ConfidentialDeferred("confidential_audio_too_long")
            let cfg_en = hosted_v2_config(Some("en-US"));
            let long_en_wav = seg.join("long_en.wav");
            fs::copy(&long_wav, &long_en_wav).unwrap();
            install_vad(long_vad);
            let err_en_long = run_stage(
                &long_en_wav,
                root,
                Some("confidential"),
                &cfg_en,
                None,
                &runtime,
            )
            .unwrap_err();
            assert!(matches!(
                err_en_long,
                TranscribeError::ConfidentialDeferred { ref reason, .. }
                    if reason == "confidential_audio_too_long"
            ));
            assert_eq!(establishes.load(Ordering::SeqCst), 1);

            // 2) short en-US takes baseline v1 (1 v1 send, 0 v2 establishes, no speech_provenance)
            let short_en_wav = seg.join("short_en.wav");
            write_wav(&short_en_wav, 1);
            install_vad(VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.5,
                speech_segments: vec![(0.0, 0.5)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            });
            install_passthrough_speakers(|| {});
            let out_en = run_stage(
                &short_en_wav,
                root,
                Some("confidential"),
                &cfg_en,
                None,
                &runtime,
            )
            .unwrap();
            assert_eq!(out_en, ProcessOutcome::Transcribed);
            assert_eq!(
                crate::backend::confidential::take_confidential_sends().len(),
                1
            );
            assert_eq!(establishes.load(Ordering::SeqCst), 1);
            let en_header = &read_jsonl_lines(&short_en_wav.with_extension("jsonl"))[0];
            assert!(en_header.get("speech_provenance").is_none());
        }

        #[test]
        fn stage_hosted_v2_native_pcm16_compat_resampled_f32le_and_legacy_peer_deferral() {
            let _v1_reset = ConfidentialHookReset;
            crate::backend::confidential::set_confidential_send_hook(true);
            let _ = crate::backend::confidential::take_confidential_sends();

            fn write_48k_stereo_wav(path: &Path, seconds: usize) {
                let sample_rate = 48_000u32;
                let channels = 2u16;
                let frames = sample_rate as usize * seconds;
                let data_bytes = frames * usize::from(channels) * 2;
                let mut out = Vec::with_capacity(44 + data_bytes);
                out.extend_from_slice(b"RIFF");
                out.extend_from_slice(&(36 + data_bytes as u32).to_le_bytes());
                out.extend_from_slice(b"WAVEfmt ");
                out.extend_from_slice(&16u32.to_le_bytes());
                out.extend_from_slice(&1u16.to_le_bytes());
                out.extend_from_slice(&channels.to_le_bytes());
                out.extend_from_slice(&sample_rate.to_le_bytes());
                out.extend_from_slice(&(sample_rate * u32::from(channels) * 2).to_le_bytes());
                out.extend_from_slice(&(channels * 2).to_le_bytes());
                out.extend_from_slice(&16u16.to_le_bytes());
                out.extend_from_slice(b"data");
                out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
                for i in 0..frames {
                    let t = i as f32 / sample_rate as f32;
                    let left = ((t * 440.0 * std::f32::consts::TAU).sin() * 12_000.0) as i16;
                    let right = ((t * 660.0 * std::f32::consts::TAU).cos() * 10_000.0) as i16;
                    out.extend_from_slice(&left.to_le_bytes());
                    out.extend_from_slice(&right.to_le_bytes());
                }
                fs::write(path, out).unwrap();
            }

            fn write_16k_f32_multi_interval_wav(path: &Path) {
                // 3-second 16 kHz mono IEEE-float32 WAV (fmt tag 3):
                // - Interval 0 [0.0..1.0 s]: exact PCM16 value 0.25_f32
                // - Silence [1.0..2.0 s]: 0.0_f32
                // - Interval 1 [2.0..3.0 s]: non-PCM16 continuous value 0.12345679_f32
                let sample_rate = 16_000u32;
                let total_samples = sample_rate as usize * 3;
                let data_bytes = total_samples * 4;
                let mut out = Vec::with_capacity(44 + data_bytes);
                out.extend_from_slice(b"RIFF");
                out.extend_from_slice(&(36 + data_bytes as u32).to_le_bytes());
                out.extend_from_slice(b"WAVEfmt ");
                out.extend_from_slice(&16u32.to_le_bytes());
                out.extend_from_slice(&3u16.to_le_bytes()); // WAVE_FORMAT_IEEE_FLOAT
                out.extend_from_slice(&1u16.to_le_bytes());
                out.extend_from_slice(&sample_rate.to_le_bytes());
                out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
                out.extend_from_slice(&4u16.to_le_bytes());
                out.extend_from_slice(&32u16.to_le_bytes());
                out.extend_from_slice(b"data");
                out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
                for i in 0..total_samples {
                    let s: f32 = if i < 16_000 {
                        0.25_f32
                    } else if i < 32_000 {
                        0.0_f32
                    } else {
                        0.123_456_79_f32
                    };
                    out.extend_from_slice(&s.to_le_bytes());
                }
                fs::write(path, out).unwrap();
            }

            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let seg = root
                .join("chronicle")
                .join("20260812")
                .join("field")
                .join("174500_60");
            fs::create_dir_all(&seg).unwrap();

            let native_wav = seg.join("native_16k.wav");
            write_wav(&native_wav, 1);
            let resampled_wav = seg.join("resampled_48k.wav");
            write_48k_stereo_wav(&resampled_wav, 1);
            let local_resampled_f32 =
                solstone_core_observe_audio::decode_f32_mono(&resampled_wav).unwrap();
            let expected_resampled_bytes: Vec<u8> = local_resampled_f32
                .iter()
                .flat_map(|s| s.to_le_bytes())
                .collect();

            let offered = ReleaseCatalog::with_offered(&["te"]);
            let readiness = FakeReadiness::new(HostPackReadinessState::NotInstalledAuto, None);
            let cfg_te = hosted_v2_config(Some("te"));
            let vad_1s = || VadResult {
                duration_s: 1.0,
                speech_duration_s: 0.8,
                speech_segments: vec![(0.0, 0.8)],
                has_speech: true,
                noisy_rms: None,
                noisy_s: 0.0,
                loud_windows: 0,
                speech_loud_windows: 0,
            };

            // 1. Legacy Pcm16WavOnly peer: native 16k WAV succeeds with legacy 7-key req / 9-key resp.
            let legacy_cap = solstone_core_system::speech_routing::HostedSpeechCapability {
                sample_input:
                    solstone_core_system::speech_routing::HostedV2SampleInput::Pcm16WavOnly,
                ..te_capability_for(V2_TEST_PCR)
            };
            let legacy_caps = HostedSpeechCapabilities::with_capability(legacy_cap);
            let legacy_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &legacy_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let establishes_1 = Arc::new(AtomicUsize::new(0));
            let captured_1 = Arc::new(Mutex::new(Vec::new()));
            let establishes_1_cb = establishes_1.clone();
            let captured_1_cb = captured_1.clone();
            {
                let _guard = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            establishes_1_cb.fetch_add(1, Ordering::SeqCst);
                            Ok((
                                hosted_v2_verdict(V2_TEST_PCR),
                                Box::new(StageMockV2Stream::new(
                                    404,
                                    Arc::new(Mutex::new(Vec::new())),
                                    captured_1_cb.clone(),
                                    |_, req| {
                                        assert!(req.meta.get("sample_format").is_none());
                                        v2_http_response(
                                            200,
                                            &serde_json::to_vec(&json!({
                                                "protocol_version": 2,
                                                "request_id": req.meta["request_id"],
                                                "profile_id": V2_TE_PROFILE,
                                                "sample_rate": 16_000,
                                                "samples_len": req.meta["samples_len"],
                                                "audio_sha256": req.meta["audio_sha256"],
                                                "precision": "token_onset",
                                                "text": "ఈ",
                                                "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                            }))
                                            .unwrap(),
                                            &[],
                                        )
                                    },
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                install_vad(vad_1s());
                install_passthrough_speakers(|| {});
                let out_native = run_stage(
                    &native_wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    None,
                    &legacy_runtime,
                )
                .expect("native 16k PCM16 must succeed against legacy Pcm16WavOnly peer");
                assert_eq!(out_native, ProcessOutcome::Transcribed);
                assert_eq!(establishes_1.load(Ordering::SeqCst), 1);
                assert_eq!(captured_1.lock().unwrap().len(), 1);
                assert!(
                    captured_1.lock().unwrap()[0]
                        .meta
                        .get("sample_format")
                        .is_none()
                );

                // 2. Same legacy Pcm16WavOnly peer with resampled 48k WAV:
                //    defers pre-channel with hosted_exact_samples_unsupported, 0 new channels,
                //    0 published .jsonl/.txt/.npz, and uncommitted work_retry preserved cleanly!
                let resampled_jsonl = resampled_wav.with_extension("jsonl");
                let resampled_txt = resampled_wav.with_extension("txt");
                let resampled_npz = resampled_wav.with_extension("npz");
                let wav_size = fs::metadata(&resampled_wav).unwrap().len();
                let prior_failed = format!(
                    "{}\n",
                    json!({
                        "raw": "resampled_48k.wav",
                        "_solstone_processing": {
                            "schema": vocab::SCHEMA,
                            "handler": vocab::HANDLER_TRANSCRIBE,
                            "state": vocab::STATE_FAILED,
                            "reason_code": "hosted_transcribe_unreachable",
                            "attempts": 3,
                            "input_size": wav_size,
                            "attempted_at": "2026-08-12T17:45:05Z"
                        }
                    })
                );
                fs::write(&resampled_jsonl, &prior_failed).unwrap();
                let evidence = work_retry::raw::inspect_output(root, &resampled_jsonl)
                    .unwrap()
                    .expect("exhausted evidence");
                work_retry::raw::observe(root, &evidence).unwrap();
                let _ = work_retry::request(root, &evidence.unit).unwrap();
                let retry_ctx = work_retry::raw::context_for_output(
                    root,
                    &resampled_jsonl,
                    vocab::HANDLER_TRANSCRIBE,
                )
                .unwrap()
                .expect("retry context");

                install_vad(vad_1s());
                let err_resampled_legacy = run_stage(
                    &resampled_wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    Some(&retry_ctx),
                    &legacy_runtime,
                )
                .unwrap_err();
                assert_eq!(err_resampled_legacy.exit_code(), 69);
                assert!(matches!(
                    err_resampled_legacy,
                    TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                        if reason == "hosted_exact_samples_unsupported"
                ));
                assert_eq!(establishes_1.load(Ordering::SeqCst), 1);
                assert_eq!(fs::read_to_string(&resampled_jsonl).unwrap(), prior_failed);
                assert!(!resampled_txt.exists());
                assert!(!resampled_npz.exists());
                let rec_after = work_retry::read(root, &retry_ctx.unit_id)
                    .unwrap()
                    .expect("retry preserved");
                assert!(rec_after.held);
                assert_eq!(rec_after.attempt, None);
                assert!(rec_after.permission(&evidence.input, &[]).is_some());
                fs::remove_file(&resampled_jsonl).unwrap();

                // 2b. Multi-interval recording where Interval 0 is exact PCM16 (0.25) and Interval 1
                //     is continuous non-PCM16 f32 (0.12345679): upfront statement_audio classification
                //     in stage.rs MUST defer pre-channel BEFORE opening or sending Interval 0!
                let mixed_intervals_wav = seg.join("mixed_intervals_16k_f32.wav");
                write_16k_f32_multi_interval_wav(&mixed_intervals_wav);
                let mixed_jsonl = mixed_intervals_wav.with_extension("jsonl");
                let mixed_txt = mixed_intervals_wav.with_extension("txt");
                let mixed_npz = mixed_intervals_wav.with_extension("npz");
                let mixed_size = fs::metadata(&mixed_intervals_wav).unwrap().len();
                let mixed_prior_failed = format!(
                    "{}\n",
                    json!({
                        "raw": "mixed_intervals_16k_f32.wav",
                        "_solstone_processing": {
                            "schema": vocab::SCHEMA,
                            "handler": vocab::HANDLER_TRANSCRIBE,
                            "state": vocab::STATE_FAILED,
                            "reason_code": "hosted_transcribe_unreachable",
                            "attempts": 3,
                            "input_size": mixed_size,
                            "attempted_at": "2026-08-12T17:45:05Z"
                        }
                    })
                );
                fs::write(&mixed_jsonl, &mixed_prior_failed).unwrap();
                let mixed_ev = work_retry::raw::inspect_output(root, &mixed_jsonl)
                    .unwrap()
                    .expect("mixed exhausted evidence");
                work_retry::raw::observe(root, &mixed_ev).unwrap();
                let _ = work_retry::request(root, &mixed_ev.unit).unwrap();
                let mixed_retry_ctx = work_retry::raw::context_for_output(
                    root,
                    &mixed_jsonl,
                    vocab::HANDLER_TRANSCRIBE,
                )
                .unwrap()
                .expect("mixed retry context");

                install_vad(VadResult {
                    duration_s: 3.0,
                    speech_duration_s: 1.6,
                    speech_segments: vec![(0.0, 0.8), (2.0, 2.8)],
                    has_speech: true,
                    noisy_rms: None,
                    noisy_s: 0.0,
                    loud_windows: 0,
                    speech_loud_windows: 0,
                });
                let err_mixed_legacy = run_stage(
                    &mixed_intervals_wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    Some(&mixed_retry_ctx),
                    &legacy_runtime,
                )
                .unwrap_err();
                assert_eq!(err_mixed_legacy.exit_code(), 69);
                assert!(matches!(
                    err_mixed_legacy,
                    TranscribeError::SpeechPrerequisiteDeferred { ref reason, .. }
                        if reason == "hosted_exact_samples_unsupported"
                ));
                assert_eq!(
                    establishes_1.load(Ordering::SeqCst),
                    1,
                    "upfront recording scan must defer before opening channel for Interval 0"
                );
                assert_eq!(
                    captured_1.lock().unwrap().len(),
                    1,
                    "zero wire requests may be sent for Interval 0"
                );
                assert_eq!(
                    fs::read_to_string(&mixed_jsonl).unwrap(),
                    mixed_prior_failed
                );
                assert!(!mixed_txt.exists());
                assert!(!mixed_npz.exists());
                let mixed_after = work_retry::read(root, &mixed_retry_ctx.unit_id)
                    .unwrap()
                    .expect("mixed retry preserved");
                assert!(mixed_after.held);
                assert_eq!(mixed_after.attempt, None);
                assert!(mixed_after.permission(&mixed_ev.input, &[]).is_some());
                fs::remove_file(&mixed_jsonl).unwrap();
            }

            // 3. Upgraded Pcm16OrF32Le peer: same resampled 48k WAV succeeds over pcm_f32le with
            //    byte-for-byte identical f32le samples matching local decode_f32_mono!
            let lossless_caps =
                HostedSpeechCapabilities::with_capability(te_capability_for(V2_TEST_PCR));
            let lossless_runtime = SpeechRuntime {
                catalog: &offered,
                readiness: &readiness,
                hosted_caps: &lossless_caps,
                recognizer: &UnavailableAdditionalRecognizer,
                os: "linux",
                arch: "x86_64",
                named_backend: None,
            };
            let captured_2 = Arc::new(Mutex::new(Vec::new()));
            let captured_2_cb = captured_2.clone();
            {
                let _guard = crate::backend::confidential::install_hosted_v2_test_transport(
                    crate::backend::confidential::HostedV2TestTransport {
                        readiness: Box::new(|_| {
                            solstone_core_spp_ratls::NvattestEnsureStatus::AlreadyInstalled
                        }),
                        establish: Box::new(move |_, _, _| {
                            Ok((
                                hosted_v2_verdict(V2_TEST_PCR),
                                Box::new(StageMockV2Stream::new(
                                    404,
                                    Arc::new(Mutex::new(Vec::new())),
                                    captured_2_cb.clone(),
                                    |_, req| {
                                        assert_eq!(req.meta["sample_format"], "pcm_f32le");
                                        v2_http_response(
                                            200,
                                            &serde_json::to_vec(&json!({
                                                "protocol_version": 2,
                                                "request_id": req.meta["request_id"],
                                                "profile_id": V2_TE_PROFILE,
                                                "sample_rate": 16_000,
                                                "samples_len": req.meta["samples_len"],
                                                "audio_sha256": req.meta["audio_sha256"],
                                                "sample_format": "pcm_f32le",
                                                "precision": "token_onset",
                                                "text": "ఈ",
                                                "fragments": [{"join": " ఈ", "start_sample": 0, "end_sample": 0, "confidence": null}]
                                            }))
                                            .unwrap(),
                                            &[],
                                        )
                                    },
                                )),
                            ))
                        }),
                        make_clock: Box::new(|| {
                            Box::new(solstone_core_spp_ratls::SystemAdmissionClock)
                        }),
                    },
                );
                install_vad(vad_1s());
                install_passthrough_speakers(|| {});
                let out_lossless = run_stage(
                    &resampled_wav,
                    root,
                    Some("confidential"),
                    &cfg_te,
                    None,
                    &lossless_runtime,
                )
                .expect("resampled 48k WAV must succeed over pcm_f32le on upgraded peer");
                assert_eq!(out_lossless, ProcessOutcome::Transcribed);
                let reqs = captured_2.lock().unwrap();
                assert_eq!(reqs.len(), 1);
                assert_eq!(reqs[0].meta["sample_format"], "pcm_f32le");
                assert_eq!(reqs[0].file_part_bytes, expected_resampled_bytes);
            }
        }
    }
}
