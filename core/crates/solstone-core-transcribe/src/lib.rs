// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native transcription orchestration.

/// The owner's repair for a damaged or incomplete bundled helper. Every helper
/// ships inside the journal install, so reinstalling it is the whole fix on
/// every platform; on a mac the journal is an app.
#[cfg(target_os = "macos")]
macro_rules! the_journal {
    () => {
        "the journal app"
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! the_journal {
    () => {
        "the journal"
    };
}
macro_rules! reinstall_repair {
    () => {
        concat!("reinstall ", the_journal!())
    };
}

// Config extraction is implemented before the stage machine that consumes it.
mod acoustic_windows;
pub(crate) mod additional_recognizer;
#[allow(dead_code)]
mod args;
mod audio;
#[allow(dead_code)]
mod backend;
mod speech;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use backend::cohere_coreml;
pub use backend::confidential::ConfidentialIoPhase;
#[allow(dead_code)]
mod config;
#[cfg(all(feature = "embedded", unix))]
mod embedded;
#[cfg(all(feature = "embedded", unix))]
mod embedded_spool;
#[cfg(all(feature = "embedded", unix))]
mod embedded_units;
#[cfg(all(feature = "embedded", unix))]
mod statement_embed;
#[cfg(all(feature = "embedded", unix))]
pub use embedded::{
    EMBEDDED_AUDIO_MAX_SAMPLES, EmbeddedAsr, EmbeddedControl, EmbeddedModelInfo, RetryContext,
    embedded_already_processed, embedded_retry_context, embedded_retryable_failure,
    process_embedded,
};
#[cfg(all(feature = "embedded", unix))]
pub use embedded_units::{MOBILE_CED_CANCELLED, install_mobile_ced_engine};
#[allow(dead_code)]
mod event;
mod model_assets;
mod overload;
mod owner_voice;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod recording_jobs;
mod speakers_installation;
mod vad_runtime;
#[cfg(windows)]
mod windows_onnx;
// The standalone CLI is introduced in a later step; retain the completed
// stage pieces without treating that staged integration as a lint failure.
#[allow(dead_code)]
mod processing;
mod scratch;
#[allow(dead_code)]
mod speakers;
#[allow(dead_code)]
mod stage;
#[allow(dead_code)]
mod terminal;
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub mod test_hooks;
#[allow(dead_code)]
mod transcript;

pub use args::{
    CliError, ParsedArgs, check_speakers_analyze_installation,
    check_speakers_analyze_installation_in, check_speakers_analyze_installation_with,
    check_vad_runtime_with, parse_arguments, require_solstone, speakers_analyze_repair_text,
    speakers_installation_detail_in, speakers_repair_in, usage_error, vad_runtime_repair_for,
};
pub use model_assets::{
    FIRERED_VAD_SHA256, ModelAssetError, PYANNOTE_SEGMENTATION_SHA256, SFACE_SHA256,
    WESPEAKER_RESNET34_SHA256, YUNET_SHA256, resolve_model_asset,
};
pub use scratch::{ANALYSIS_SCRATCH_MAX_AGE, sweep_stale_analysis_scratch};
pub use speakers::SpeakerAnalyzeError;
pub use speakers_installation::{
    SpeakersAnalyzeGeneration, SpeakersAnalyzeOwnerRole, SpeakersAnalyzeOwnerView,
    enter_speakers_analyze_generation, enter_speakers_analyze_generation_in,
    read_speakers_analyze_owner,
};
pub use vad_runtime::{
    VAD_RUNTIME_PROBE_TIMEOUT, VadRuntimeStatus, probe_from_executable, probe_from_executable_in,
    probe_vad_runtime_in, repair_in, status_detail, status_detail_in,
};

use std::path::{Path, PathBuf};

use solstone_core_speaker_id::writer::SpeakerTranscriptWriteError;
use solstone_core_spp_ratls::AttestationStateStore;

/// Transcribe stage outcome for a single processed audio file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscribeOutcome {
    Skipped,
    Transcribed,
    Preserved,
    Failed,
}

/// Recorded outcome and output sidecar paths for a transcribed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscribeFile {
    pub outcome: TranscribeOutcome,
    pub transcript_path: PathBuf,
    pub embeddings_path: PathBuf,
}

/// The standalone binary's completed result, including Python-compatible batch summary text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CliRun {
    pub exit_code: i32,
    pub summary: Option<String>,
    pub stderr: Option<String>,
    pub files: Vec<TranscribeFile>,
}

/// A CLI-renderable failure without moving pipeline behavior into the binary crate.
#[derive(Debug)]
pub enum CliRunError {
    Cli(CliError),
    Transcribe(TranscribeError),
    Runtime(String),
}

impl CliRunError {
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Cli(error) => error.exit_code(),
            Self::Transcribe(error) => error.exit_code(),
            Self::Runtime(_) => 1,
        }
    }

    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Cli(cause) => {
                speakers_installation_detail_in(cause, locale).unwrap_or_else(|| self.to_string())
            }
            Self::Transcribe(cause) => cause.render(locale),
            Self::Runtime(message) => message.clone(),
        }
    }

    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Cli(error) => error.message(),
            Self::Transcribe(_) => None,
            Self::Runtime(message) => Some(message),
        }
    }
}

impl std::fmt::Display for CliRunError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cli(error) => error
                .message()
                .map_or(Ok(()), |message| formatter.write_str(message)),
            Self::Transcribe(error) => error.fmt(formatter),
            Self::Runtime(message) => formatter.write_str(message),
        }
    }
}

#[cfg(test)]
fn owner_route_when_stopped(error: CliError) -> CliRunError {
    owner_route_when_stopped_in(solstone_core_cli_copy::ENGLISH, error)
}

/// An owner-typed `journal transcribe` refuses in both of the journal's states:
/// stopped, because transcription needs the running journal, and running,
/// because the running journal holds the speaker-analysis generation and does
/// its own transcription. Both refusals name the route that works: importing
/// the recording, which the running journal then transcribes.
fn owner_route_when_stopped_in(locale: &str, error: CliError) -> CliRunError {
    match error {
        CliError::SupervisorUnavailable => CliRunError::Runtime(
            solstone_core_cli_copy::render_for(locale, "journal.cli.transcribe.owner.stopped", &[]),
        ),
        other => CliRunError::Cli(other),
    }
}

#[cfg(test)]
fn owner_route_when_contended(owner: SpeakersAnalyzeOwnerView, error: CliError) -> CliRunError {
    owner_route_when_contended_in(solstone_core_cli_copy::ENGLISH, owner, error)
}

/// Only the running journal's own hold gets the import route; a hold by any
/// other process keeps the refusal that names that process.
fn owner_route_when_contended_in(
    locale: &str,
    owner: SpeakersAnalyzeOwnerView,
    error: CliError,
) -> CliRunError {
    let held_by_running_journal = matches!(
        owner,
        SpeakersAnalyzeOwnerView::Available {
            role: SpeakersAnalyzeOwnerRole::Supervisor,
            ..
        }
    );
    if !held_by_running_journal {
        return CliRunError::Cli(error);
    }
    let detail = match &error {
        CliError::SpeakersGenerationHeld { diagnostic, .. } => diagnostic.render(locale),
        CliError::SpeakersInstallation { message }
            if message.starts_with(speakers_installation::GENERATION_CONTENDED) =>
        {
            message.clone()
        }
        _ => return CliRunError::Cli(error),
    };
    let route =
        solstone_core_cli_copy::render_for(locale, "journal.cli.transcribe.owner.running", &[]);
    CliRunError::Cli(CliError::SpeakersInstallation {
        message: format!("{route}\n{detail}"),
    })
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use recording_jobs::RecordingJobs;
pub use solstone_core_cli_copy::terminal_locale;

/// Run the standalone transcription contract against an explicitly resolved journal root.
pub fn run_cli(
    arguments: impl IntoIterator<Item = String>,
    journal_path: &Path,
    on_day: &mut dyn FnMut(&Path),
    #[cfg(windows)] admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
) -> Result<CliRun, CliRunError> {
    run_cli_in(
        None,
        arguments,
        journal_path,
        on_day,
        #[cfg(windows)]
        admitted,
    )
}

struct CliHostPolicy<'a> {
    local_backend: Option<&'a str>,
    available_bytes: Option<u64>,
    floor_bytes: Option<u64>,
    skip_supervisor_check: bool,
    /// Runs the recordings of a process that has more than one, so a warm worker can pass
    /// from each to the next.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    recognizer: Option<&'a backend::speech_worker::LiveAdditionalSpeechRecognizer>,
}

pub fn run_cli_in(
    terminal: Option<&str>,
    arguments: impl IntoIterator<Item = String>,
    journal_path: &Path,
    on_day: &mut dyn FnMut(&Path),
    #[cfg(windows)] admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
) -> Result<CliRun, CliRunError> {
    run_cli_in_with_policy(
        terminal,
        arguments,
        journal_path,
        on_day,
        CliHostPolicy {
            local_backend: backend::local_stt_backend(),
            available_bytes: backend::read_available_bytes(),
            floor_bytes: backend::platform_floor_bytes(),
            skip_supervisor_check: false,
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            recognizer: None,
        },
        #[cfg(windows)]
        admitted,
    )
}

fn run_cli_in_with_policy(
    terminal: Option<&str>,
    arguments: impl IntoIterator<Item = String>,
    journal_path: &Path,
    on_day: &mut dyn FnMut(&Path),
    policy: CliHostPolicy<'_>,
    #[cfg(windows)] admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
) -> Result<CliRun, CliRunError> {
    let locale = terminal.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let parsed = args::parse_arguments_in(locale, arguments).map_err(CliRunError::Cli)?;
    if !policy.skip_supervisor_check
        && !solstone_core_system::lifecycle::internal_worker_ready(journal_path)
    {
        args::require_solstone(journal_path).map_err(|e| owner_route_when_stopped_in(locale, e))?;
    }
    args::validate_selection_in(locale, &parsed).map_err(CliRunError::Cli)?;
    let single_audio_path = if parsed.all {
        None
    } else {
        Some(
            args::resolve_single_audio_path_in(
                locale,
                parsed
                    .audio_path
                    .as_deref()
                    .expect("selection was validated"),
                journal_path,
            )
            .map_err(|path_error| {
                match speakers_installation::standalone_supervisor_contention(journal_path) {
                    Some((owner, error)) => owner_route_when_contended_in(locale, owner, error),
                    None => CliRunError::Cli(path_error),
                }
            })?,
        )
    };
    let config = config::read_transcribe_config(journal_path).map_err(|error| {
        CliRunError::Runtime(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.compose.settings",
            [("detail", &error.render(locale))],
        ))
    })?;
    let requested_backend = requested_backend_in(locale, parsed.backend.as_deref(), &config)
        .map_err(CliRunError::Runtime)?;
    let backend = match backend::resolve_default_backend(
        requested_backend,
        policy.local_backend,
        policy.available_bytes,
        policy.floor_bytes,
        backend::confidential::confidential_channel_plausible(&config),
        config::confidential_audio_enabled(&config),
    ) {
        Ok(resolution) => resolution,
        // Neither memory nor an engine is what this recording waits for, so admission answers.
        Err(_)
            if single_audio_path.as_deref().is_some_and(|audio_path| {
                stage::recording_waits_for_its_language(journal_path, audio_path, &config)
            }) =>
        {
            backend::BackendResolution {
                backend: "parakeet".to_owned(),
                warnings: Vec::new(),
            }
        }
        Err(error) => {
            let is_memory_floor_hold = matches!(
                error,
                TranscribeError::SttSurface {
                    available_bytes: Some(available),
                    floor_bytes: Some(floor),
                } if available < floor
            );
            if parsed.all && is_memory_floor_hold {
                let mut day_errors = Vec::new();
                let mut skipped = 0_u64;
                let mut has_pending = false;
                {
                    let mut record_day_error = |day: &Path, detail: String| {
                        day_errors.push(format!("{}: {detail}", day.display()));
                    };
                    for audio_path in
                        discover_audio_files_in(locale, journal_path, on_day, &mut record_day_error)
                    {
                        if args::should_skip_batch_processed(&audio_path, parsed.redo) {
                            skipped += 1;
                        } else {
                            has_pending = true;
                            break;
                        }
                    }
                }
                if !has_pending && day_errors.is_empty() {
                    let summary = solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.transcribe.summary",
                        [("processed", &0_u64), ("skipped", &skipped)],
                    );
                    return Ok(CliRun {
                        exit_code: 0,
                        summary: Some(summary),
                        stderr: None,
                        files: Vec::new(),
                    });
                }
                if has_pending {
                    stage::record_stt_memory_hold_if_needed(journal_path, &error);
                }
            } else if !parsed.all {
                stage::record_stt_memory_hold_if_needed(journal_path, &error);
            }
            return Err(CliRunError::Transcribe(error));
        }
    };
    let _generation = enter_speakers_analyze_generation_in(
        locale,
        journal_path,
        SpeakersAnalyzeOwnerRole::Transcribe,
        #[cfg(windows)]
        admitted,
    )
    .map_err(|error| {
        owner_route_when_contended_in(locale, read_speakers_analyze_owner(journal_path), error)
    })?;
    #[cfg(windows)]
    let generation_context = _generation.child_launch_context();
    let attestation_state = AttestationStateStore::new();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let worker_speech_service =
        solstone_core_system::speech_routing::LiveHostSpeechPackService::production_worker(
            journal_path.to_path_buf(),
            solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        )
        .ok();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let worker_additional_recognizer = match policy.recognizer {
        Some(recognizer) => Some(recognizer.clone()),
        None => backend::speech_worker::LiveAdditionalSpeechRecognizer::production_dark()
            .ok()
            // Only a process with more recordings can reuse a warm worker. A single one
            // closes it at once rather than holding its memory through speaker analysis.
            .map(|recognizer| {
                if parsed.all {
                    recognizer
                } else {
                    recognizer.with_idle_timeout(None)
                }
            }),
    };
    let mut speech_runtime = additional_recognizer::SpeechRuntime::dark_default();
    speech_runtime.named_backend = parsed.backend.as_deref();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Some(service) = worker_speech_service.as_deref() {
        speech_runtime.readiness = service;
    }
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Some(recognizer) = worker_additional_recognizer.as_ref() {
        speech_runtime.recognizer = recognizer;
    }
    if parsed.all {
        return run_all(
            terminal,
            journal_path,
            parsed.redo,
            &backend.backend,
            &config,
            &attestation_state,
            on_day,
            &speech_runtime,
            #[cfg(windows)]
            &generation_context,
        );
    }
    let audio_path = single_audio_path.expect("single audio path was validated");
    let outcome = stage::process_one_in_with_speech_runtime(
        terminal,
        &audio_path,
        journal_path,
        parsed.redo,
        Some(&backend.backend),
        &config,
        &attestation_state,
        #[cfg(windows)]
        &generation_context,
        &speech_runtime,
    )
    .map_err(CliRunError::Transcribe)?;
    Ok(single_file_result_in(locale, outcome, &audio_path))
}

#[cfg(all(test, feature = "full-tests"))]
fn single_file_result(outcome: stage::ProcessOutcome, audio_path: &Path) -> CliRun {
    single_file_result_in(solstone_core_cli_copy::ENGLISH, outcome, audio_path)
}

fn single_file_result_in(
    locale: &str,
    outcome: stage::ProcessOutcome,
    audio_path: &Path,
) -> CliRun {
    let failed = outcome == stage::ProcessOutcome::Failed;
    CliRun {
        exit_code: if failed { 1 } else { 0 },
        stderr: failed.then(|| format!("{}\n", failed_transcription_line(locale, audio_path))),
        files: vec![record_transcribe_file(outcome, audio_path)],
        ..CliRun::default()
    }
}

fn failed_transcription_line(locale: &str, audio_path: &Path) -> String {
    let output = solstone_core_segment::glow::output(audio_path);
    let record = solstone_core_processing_record::read_processing_record_header(&output);
    let reason = record
        .as_ref()
        .and_then(|value| value.get("reason_code"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.transcribe.file.failed",
        [
            ("file", &(audio_path.display())),
            ("reason", &reason),
            ("output", &(output.display())),
        ],
    )
}

fn record_transcribe_file(outcome: stage::ProcessOutcome, audio_path: &Path) -> TranscribeFile {
    let (transcript_path, embeddings_path) = stage::transcript_paths(audio_path);
    let outcome = match outcome {
        stage::ProcessOutcome::Skipped => TranscribeOutcome::Skipped,
        stage::ProcessOutcome::Transcribed => TranscribeOutcome::Transcribed,
        stage::ProcessOutcome::Preserved => TranscribeOutcome::Preserved,
        stage::ProcessOutcome::Failed => TranscribeOutcome::Failed,
    };
    TranscribeFile {
        outcome,
        transcript_path,
        embeddings_path,
    }
}

/// Resolve the effective request without touching host policy: command-line
/// choice wins, then journal configuration, then the resource-aware default.
#[cfg(any(test, all(feature = "embedded", unix)))]
fn requested_backend<'a>(
    cli_backend: Option<&'a str>,
    config: &'a solstone_core_journal_config::JournalConfigRead,
) -> Result<Option<&'a str>, String> {
    requested_backend_in(solstone_core_cli_copy::ENGLISH, cli_backend, config)
}

fn requested_backend_in<'a>(
    locale: &str,
    cli_backend: Option<&'a str>,
    config: &'a solstone_core_journal_config::JournalConfigRead,
) -> Result<Option<&'a str>, String> {
    match cli_backend {
        Some(backend) => Ok(Some(backend)),
        None => config::transcribe_backend_in(locale, config),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_all(
    terminal: Option<&str>,
    journal_path: &Path,
    redo: bool,
    backend: &str,
    config: &solstone_core_journal_config::JournalConfigRead,
    attestation_state: &AttestationStateStore,
    on_day: &mut dyn FnMut(&Path),
    speech_runtime: &additional_recognizer::SpeechRuntime<'_>,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<CliRun, CliRunError> {
    let locale = terminal.unwrap_or(solstone_core_cli_copy::ENGLISH);
    let mut day_errors = Vec::new();
    let mut result = run_all_with_in(
        locale,
        discover_audio_files_in(locale, journal_path, on_day, &mut |day, detail| {
            day_errors.push(format!("{}: {detail}", day.display()));
        }),
        redo,
        |audio_path| {
            stage::process_one_in_with_speech_runtime(
                terminal,
                audio_path,
                journal_path,
                redo,
                Some(backend),
                config,
                attestation_state,
                #[cfg(windows)]
                generation,
                speech_runtime,
            )
        },
    )?;
    if !day_errors.is_empty() {
        result.exit_code = 1;
        let count = day_errors.len();
        let message = if terminal.is_some() {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.transcribe.batch.day",
                &[(
                    "count",
                    solstone_core_cli_copy::Value::Cardinal(count as i64),
                )],
            )
        } else {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.batch.day.record",
                [("count", &count)],
            )
        };
        let mut block = format!("{message}\n");
        for line in &day_errors {
            block.push_str(line);
            block.push('\n');
        }
        result.stderr = Some(match result.stderr.take() {
            Some(existing) => format!("{existing}{block}"),
            None => block,
        });
    }
    Ok(result)
}

#[cfg(test)]
fn run_all_with<I, F>(audio_paths: I, redo: bool, process: F) -> Result<CliRun, CliRunError>
where
    I: IntoIterator<Item = PathBuf>,
    F: FnMut(&Path) -> Result<stage::ProcessOutcome, TranscribeError>,
{
    run_all_with_in(solstone_core_cli_copy::ENGLISH, audio_paths, redo, process)
}

fn run_all_with_in<I, F>(
    locale: &str,
    audio_paths: I,
    redo: bool,
    mut process: F,
) -> Result<CliRun, CliRunError>
where
    I: IntoIterator<Item = PathBuf>,
    F: FnMut(&Path) -> Result<stage::ProcessOutcome, TranscribeError>,
{
    let (mut processed, mut skipped, mut failed, mut deferred) = (0_u64, 0_u64, 0_u64, 0_u64);
    let mut failed_lines = Vec::new();
    let mut files = Vec::new();
    for audio_path in audio_paths {
        if args::should_skip_batch_processed(&audio_path, redo) {
            skipped += 1;
            continue;
        }
        match process(&audio_path) {
            Ok(outcome) => {
                if outcome == stage::ProcessOutcome::Failed {
                    failed += 1;
                    failed_lines.push(failed_transcription_line(locale, &audio_path));
                } else {
                    processed += 1;
                }
                files.push(record_transcribe_file(outcome, &audio_path));
            }
            Err(error @ TranscribeError::SpeakerAnalysis(_)) => {
                failed += 1;
                failed_lines.push(format!(
                    "{}: {}",
                    audio_path.display(),
                    error.render(locale)
                ));
            }
            Err(error) if error.exit_code() == 69 => deferred += 1,
            Err(error) => return Err(CliRunError::Transcribe(error)),
        }
    }
    let summary = match (deferred > 0, failed > 0) {
        (false, false) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.summary",
            [("processed", &processed), ("skipped", &skipped)],
        ),
        (false, true) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.summary.failed",
            [
                ("processed", &processed),
                ("skipped", &skipped),
                ("failed", &failed),
            ],
        ),
        (true, false) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.summary.deferred",
            [
                ("processed", &processed),
                ("skipped", &skipped),
                ("deferred", &deferred),
            ],
        ),
        (true, true) => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.summary.deferred.failed",
            [
                ("processed", &processed),
                ("skipped", &skipped),
                ("deferred", &deferred),
                ("failed", &failed),
            ],
        ),
    };
    let stderr = (failed > 0).then(|| {
        let mut block = format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.batch.failed",
                [("failed", &failed)]
            )
        );
        for line in &failed_lines {
            block.push_str(line);
            block.push('\n');
        }
        block
    });
    Ok(CliRun {
        exit_code: if failed > 0 { 1 } else { 0 },
        summary: Some(summary),
        stderr,
        files,
    })
}

/// Yield every transcribable audio file, one chronicle day at a time.
///
/// Collecting the whole journal before returning meant `--all` walked every day,
/// stream and segment on disk before touching a single file. On an owner journal
/// with hundreds of days that is minutes of directory walking during which the CLI
/// looks idle and no audio is transcribed -- measured at 673 s with zero files
/// processed on a 570-day journal. Streaming per day starts work immediately.
///
/// Days are walked newest-first, and `on_day` fires as each day's walk begins, so a
/// caller can report progress without waiting for the whole tree.
///
/// Visits both chronicle segment layouts (a segment directly under the day, and a
/// segment under a named stream directory) via the shared [`iter_segments`]
/// layout reader, rather than a hand-rolled walk that only reaches the named-stream
/// shape. A day whose segment listing cannot be read (for example, a permission
/// error) reports that failure through `on_day_error` instead of silently yielding
/// zero files for the day; discovery of the remaining days is unaffected.
pub fn discover_audio_files<'a>(
    journal_path: &'a Path,
    on_day: &'a mut dyn FnMut(&Path),
    on_day_error: &'a mut dyn FnMut(&Path, String),
) -> impl Iterator<Item = PathBuf> + 'a {
    discover_audio_files_in(
        solstone_core_cli_copy::ENGLISH,
        journal_path,
        on_day,
        on_day_error,
    )
}

fn discover_audio_files_in<'a>(
    locale: &'a str,
    journal_path: &'a Path,
    on_day: &'a mut dyn FnMut(&Path),
    on_day_error: &'a mut dyn FnMut(&Path, String),
) -> impl Iterator<Item = PathBuf> + 'a {
    let mut days = match solstone_core_journal_io::day_dirs(journal_path) {
        Ok(days) => days.into_values().collect::<Vec<_>>(),
        Err(error) => {
            on_day_error(
                &journal_path.join("chronicle"),
                solstone_core_journal_io::cli_diagnostics::path_detail(locale, &error),
            );
            Vec::new()
        }
    };
    days.sort_by(|left, right| right.cmp(left));
    days.into_iter().flat_map(move |day| {
        on_day(&day);
        let mut day_files = Vec::new();
        match solstone_core_journal_io::paths::iter_segments(
            journal_path,
            solstone_core_journal_io::paths::PathOrDay::Directory(&day),
        ) {
            Ok(segments) => {
                for segment in segments {
                    if let Some(g) = solstone_core_segment::glow::load(segment.path()) {
                        for run in g.voice_runs() {
                            let leader = segment.path().join(&run[0].file);
                            if solstone_core_segment::glow::handler(&leader) == Some("transcribe") {
                                day_files.push(leader);
                            }
                        }
                    }
                    let Ok(entries) = std::fs::read_dir(segment.path()) else {
                        continue;
                    };
                    for entry in entries.flatten() {
                        let path = entry.path();
                        let extension = path
                            .extension()
                            .and_then(|value| value.to_str())
                            .map(str::to_ascii_lowercase);
                        if path.is_file()
                            && matches!(
                                extension.as_deref(),
                                Some("flac" | "m4a" | "mp3" | "ogg" | "opus" | "wav")
                            )
                        {
                            day_files.push(path);
                        }
                    }
                }
            }
            Err(error) => on_day_error(
                &day,
                solstone_core_journal_io::cli_diagnostics::path_detail(locale, &error),
            ),
        }
        day_files.sort();
        day_files
    })
}

/// Errors currently emitted by the native transcription contract.
#[derive(Debug)]
pub enum TranscribeError {
    /// Cooperative cancellation stopped an embedded attempt before publication.
    Cancelled,
    /// A bundled model asset could not be resolved.
    ModelAsset(ModelAssetError),
    /// The transcript writer refused or could not publish its requested output.
    SpeakerTranscriptWrite(SpeakerTranscriptWriteError),
    /// A stale NPZ sidecar could not be removed before publication.
    OrphanNpzRemove {
        path: PathBuf,
        detail: TranscribeDetail,
    },
    /// The temporary zero-row embedding payload could not be prepared or removed.
    TerminalPayload {
        path: Option<PathBuf>,
        detail: TranscribeDetail,
    },
    /// A non-writer terminal publication failure occurred.
    TerminalWrite { detail: TranscribeDetail },
    /// Exclusive ownership of this transcription attempt could not be acquired.
    ProcessingClaim {
        path: PathBuf,
        detail: TranscribeDetail,
    },
    /// Input metadata could not be captured before processing began.
    InputMetadata {
        path: PathBuf,
        detail: TranscribeDetail,
    },
    /// A terminal writer request could not be serialized.
    TerminalRequest { detail: TranscribeDetail },
    /// A full transcript writer request could not be serialized.
    TranscriptRequest { detail: TranscribeDetail },
    /// The temporary embedding payload for a full transcript could not be handled.
    TranscriptPayload {
        path: Option<PathBuf>,
        detail: TranscribeDetail,
    },
    /// The VAD helper binary is unavailable from this installation.
    VadBinary { detail: TranscribeDetail },
    /// Preparing or invoking the VAD helper failed temporarily.
    VadTemporary { detail: TranscribeDetail },
    /// The VAD helper returned a typed non-success outcome.
    VadHelper {
        helper_exit_code: i32,
        reason: String,
        detail: TranscribeDetail,
    },
    /// The VAD helper violated its JSON wire contract.
    VadResponse {
        helper_exit_code: Option<i32>,
        stderr: String,
        detail: TranscribeDetail,
    },
    /// No configured, confidential, or resource-admissible STT backend exists.
    SttSurface {
        available_bytes: Option<u64>,
        floor_bytes: Option<u64>,
    },
    /// The supervised parakeet.cpp service is unavailable for retryable work.
    ParakeetCppDeferred {
        reason: String,
        detail: TranscribeDetail,
    },
    /// The parakeet.cpp service or client contract failed permanently.
    ParakeetCppFailure {
        reason: String,
        detail: TranscribeDetail,
    },
    /// The CoreML Parakeet helper is unavailable for retryable work.
    ParakeetCoremlDeferred {
        reason: String,
        detail: TranscribeDetail,
    },
    /// The CoreML Parakeet helper or its contract failed permanently.
    ParakeetCoremlFailure {
        reason: String,
        detail: TranscribeDetail,
    },
    /// Confidential transcription was refused or unavailable for retryable work.
    ConfidentialDeferred {
        reason: String,
        detail: TranscribeDetail,
    },
    /// Voice-only transcription applies but no saved owner voice is usable; the input waits.
    OwnerVoiceUnavailable { detail: TranscribeDetail },
    /// Spoken-language prerequisite (pack, target, hosted image, or superseded mid-flight
    /// retarget) requires waiting without spending decode attempts.
    SpeechPrerequisiteDeferred {
        reason: String,
        detail: TranscribeDetail,
    },
    /// Optional additional-language speech recognition or provenance validation failed.
    AdditionalSpeechFailure {
        reason: String,
        detail: TranscribeDetail,
    },
    /// The native speaker-analysis helper could not produce a usable result.
    SpeakerAnalysis(SpeakerAnalyzeError),
    /// Audio decoding failed before a terminal failure record was written.
    Decode { detail: TranscribeDetail },
    /// The resolved backend is unavailable on this host platform.
    BackendNotImplemented { backend: String },
}

impl TranscribeError {
    /// Process exit status for this error.
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Cancelled => 75,
            Self::ModelAsset(_) => 78,
            Self::SpeakerTranscriptWrite(error) => match error {
                SpeakerTranscriptWriteError::PayloadUnreadable { .. }
                | SpeakerTranscriptWriteError::PayloadInvalid { .. }
                | SpeakerTranscriptWriteError::PayloadNonFinite { .. } => 69,
                SpeakerTranscriptWriteError::OutputUnwritable { .. }
                | SpeakerTranscriptWriteError::NpzVerificationFailed { .. }
                | SpeakerTranscriptWriteError::Internal { .. }
                | SpeakerTranscriptWriteError::Cancelled => 75,
                SpeakerTranscriptWriteError::MalformedRequest { .. }
                | SpeakerTranscriptWriteError::UnknownSchema { .. }
                | SpeakerTranscriptWriteError::MissingStatementId { .. }
                | SpeakerTranscriptWriteError::InvalidStatementId { .. }
                | SpeakerTranscriptWriteError::DuplicateStatementId { .. }
                | SpeakerTranscriptWriteError::InvalidStatement { .. }
                | SpeakerTranscriptWriteError::InvalidHeader { .. }
                | SpeakerTranscriptWriteError::InvalidOutputPath { .. }
                | SpeakerTranscriptWriteError::DestinationExists { .. } => 1,
            },
            Self::ProcessingClaim { .. }
            | Self::OrphanNpzRemove { .. }
            | Self::TerminalPayload { .. }
            | Self::TerminalRequest { .. }
            | Self::TranscriptRequest { .. }
            | Self::TranscriptPayload { .. }
            | Self::VadTemporary { .. } => 75,
            Self::VadBinary { .. } => 78,
            Self::VadHelper {
                helper_exit_code, ..
            } => match helper_exit_code {
                69 => 69,
                75 => 75,
                _ => 1,
            },
            Self::TerminalWrite { .. } | Self::InputMetadata { .. } | Self::VadResponse { .. } => 1,
            // Below the local floor only for want of free memory, the segment waits like any
            // other held backend and is taken up again once memory frees. Reporting it as a
            // failure told an importer the segment had failed when it was only waiting.
            Self::SttSurface {
                available_bytes: Some(available),
                floor_bytes: Some(floor),
            } if *available < *floor => 69,
            Self::SttSurface { .. } => 1,
            Self::ParakeetCppDeferred { .. } => 69,
            Self::ParakeetCppFailure { .. } => 1,
            Self::ParakeetCoremlDeferred { .. } => 69,
            Self::ParakeetCoremlFailure { .. } => 1,
            Self::ConfidentialDeferred { .. } => 69,
            Self::OwnerVoiceUnavailable { .. } => 69,
            Self::SpeechPrerequisiteDeferred { .. } => 69,
            Self::AdditionalSpeechFailure { .. } => 1,
            Self::SpeakerAnalysis(_) => 1,
            Self::Decode { .. } | Self::BackendNotImplemented { .. } => 1,
        }
    }
}

impl From<ModelAssetError> for TranscribeError {
    fn from(error: ModelAssetError) -> Self {
        Self::ModelAsset(error)
    }
}

impl From<SpeakerTranscriptWriteError> for TranscribeError {
    fn from(error: SpeakerTranscriptWriteError) -> Self {
        match error {
            SpeakerTranscriptWriteError::Cancelled => Self::Cancelled,
            other => Self::SpeakerTranscriptWrite(other),
        }
    }
}

pub use solstone_core_cli_copy::MessageDetail as TranscribeDetail;

impl TranscribeError {
    /// Render a terminal diagnostic while keeping stored and wire errors in English.
    pub fn render(&self, locale: &str) -> String {
        self.render_for_output(Some(locale))
    }
    fn render_for_output(&self, requested: Option<&str>) -> String {
        let locale = requested.unwrap_or(solstone_core_cli_copy::ENGLISH);
        match self {
            Self::Cancelled => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.transcribe.error.cancelled",
                &[],
            ),
            Self::ModelAsset(error) => error.render(locale),
            Self::SpeakerTranscriptWrite(error) => error.render(locale),
            Self::SpeakerAnalysis(error) => error.render(locale),
            Self::OrphanNpzRemove { path, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.orphan",
                [
                    ("path", &(path.display())),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::ProcessingClaim { path, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.claim",
                [
                    ("path", &(path.display())),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::InputMetadata { path, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.input.inspect",
                [
                    ("path", &(path.display())),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::TerminalRequest { detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.terminal.request",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::TerminalPayload {
                path: Some(path),
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.terminal.payload.path",
                [
                    ("path", &(path.display())),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::TerminalPayload { path: None, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.terminal.payload",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::TranscriptRequest { detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.transcript.request",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::TranscriptPayload {
                path: Some(path),
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.transcript.payload.path",
                [
                    ("path", &(path.display())),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::TranscriptPayload { path: None, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.transcript.payload",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::TerminalWrite { detail }
            | Self::VadBinary { detail }
            | Self::VadTemporary { detail }
            | Self::Decode { detail } => detail.render_for_output(requested),
            Self::VadResponse {
                helper_exit_code: Some(code),
                stderr,
                detail,
            } if !stderr.is_empty() => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.vad.contract.exit.stderr",
                [
                    ("code", &(code)),
                    ("detail", &(detail.render_for_output(requested))),
                    ("stderr", &(stderr)),
                ],
            ),
            Self::VadResponse {
                helper_exit_code: Some(code),
                stderr: _,
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.vad.contract.exit",
                [
                    ("code", &(code)),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::VadResponse {
                helper_exit_code: None,
                stderr,
                detail,
            } if !stderr.is_empty() => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.vad.contract.signal.stderr",
                [
                    ("detail", &(detail.render_for_output(requested))),
                    ("stderr", &(stderr)),
                ],
            ),
            Self::VadResponse {
                helper_exit_code: None,
                stderr: _,
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.vad.contract.signal",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::VadHelper {
                helper_exit_code,
                reason,
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.vad.helper",
                [
                    ("reason", &reason),
                    ("code", &(helper_exit_code)),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::SttSurface {
                available_bytes,
                floor_bytes,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.backend.memory",
                [
                    ("available", &(format!("{available_bytes:?}"))),
                    ("floor", &(format!("{floor_bytes:?}"))),
                ],
            ),
            Self::ParakeetCppDeferred { reason, detail }
            | Self::ParakeetCppFailure { reason, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.cpp.failure",
                [
                    ("reason", &reason),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::ParakeetCoremlDeferred { reason, detail }
            | Self::ParakeetCoremlFailure { reason, detail } => {
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.transcribe.error.coreml.failure",
                    [
                        ("reason", &reason),
                        ("detail", &(detail.render_for_output(requested))),
                    ],
                )
            }
            Self::ConfidentialDeferred { reason, detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.confidential.failure",
                [
                    ("reason", &reason),
                    ("detail", &(detail.render_for_output(requested))),
                ],
            ),
            Self::OwnerVoiceUnavailable { detail } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.voice.wait",
                [("detail", &(detail.render_for_output(requested)))],
            ),
            Self::SpeechPrerequisiteDeferred { reason, detail }
            | Self::AdditionalSpeechFailure { reason, detail } => {
                format!("{reason}: {}", detail.render_for_output(requested))
            }
            Self::BackendNotImplemented { backend } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.backend.platform",
                [("backend", &(backend))],
            ),
        }
    }
}

impl std::fmt::Display for TranscribeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.render_for_output(None))
    }
}

impl std::error::Error for TranscribeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Cancelled => None,
            Self::ModelAsset(error) => Some(error),
            Self::SpeakerTranscriptWrite(error) => Some(error),
            Self::SpeakerAnalysis(error) => Some(error),
            Self::ProcessingClaim { .. }
            | Self::OrphanNpzRemove { .. }
            | Self::TerminalPayload { .. }
            | Self::TerminalWrite { .. }
            | Self::InputMetadata { .. }
            | Self::TerminalRequest { .. }
            | Self::TranscriptRequest { .. }
            | Self::TranscriptPayload { .. }
            | Self::VadBinary { .. }
            | Self::VadTemporary { .. }
            | Self::VadHelper { .. }
            | Self::VadResponse { .. }
            | Self::SttSurface { .. }
            | Self::ParakeetCppDeferred { .. }
            | Self::ParakeetCppFailure { .. }
            | Self::ParakeetCoremlDeferred { .. }
            | Self::ParakeetCoremlFailure { .. }
            | Self::ConfidentialDeferred { .. }
            | Self::OwnerVoiceUnavailable { .. }
            | Self::SpeechPrerequisiteDeferred { .. }
            | Self::AdditionalSpeechFailure { .. } => None,
            Self::Decode { .. } | Self::BackendNotImplemented { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{
        CliError, CliRun, ModelAssetError, SpeakersAnalyzeOwnerRole, SpeakersAnalyzeOwnerView,
        TranscribeError, TranscribeOutcome, discover_audio_files, owner_route_when_contended,
        owner_route_when_stopped, record_transcribe_file, requested_backend, run_all_with, stage,
    };
    use crate::speakers::SpeakerAnalyzeError;
    use solstone_core_journal_config::read_journal_config;

    fn owner(role: SpeakersAnalyzeOwnerRole) -> SpeakersAnalyzeOwnerView {
        SpeakersAnalyzeOwnerView::Available {
            role,
            pid: 4242,
            started_at: "2026-09-28T00:00:00Z".to_owned(),
            install_generation_id: "abc".to_owned(),
        }
    }

    fn contended() -> CliError {
        CliError::SpeakersInstallation {
            message: "generation-lease-contended: owner_role=supervisor owner_pid=4242".to_owned(),
        }
    }

    /// Stopped, the owner is sent somewhere that works, not into the running
    /// journal's refusal; the exit status stays the stopped-journal one.
    #[test]
    fn nested_audio_error_preserves_supervised_spelling() {
        let error = solstone_core_observe_audio::AudioError::ResamplerFlushDidNotConverge {
            path: "synthetic.wav".into(),
            iterations: 1,
            flushed_samples: 1,
            remaining_samples: 0,
        };
        let error = super::TranscribeError::VadTemporary {
            detail: super::TranscribeDetail::from(&error)
                .context("journal.cli.transcribe.error.vad.write"),
        };
        assert_eq!(
            error.to_string(),
            "could not write VAD input: resampler flush did not converge for synthetic.wav after 1 iterations (1 samples flushed; 0 still delayed)"
        );
        assert_eq!(
            error.render(solstone_core_cli_copy::ENGLISH),
            "could not write VAD input: resampler flush did not converge for synthetic.wav after 1 iteration (1 sample flushed; 0 still delayed)"
        );
    }

    #[test]
    fn a_stopped_journal_names_the_import_route_and_keeps_its_exit() {
        let error = owner_route_when_stopped(CliError::SupervisorUnavailable);
        assert_eq!(
            error.exit_code(),
            CliError::SupervisorUnavailable.exit_code()
        );
        let message = error.message().expect("an owner line");
        assert!(message.contains("solstone import"), "{message}");
        assert_ne!(Some(message), CliError::SupervisorUnavailable.message());

        let spawned = owner_route_when_stopped(CliError::SupervisorSpawnedUnavailable);
        assert_eq!(spawned.message(), None, "a supervised child stays silent");
    }

    /// Beside the running journal the refusal names the import route and keeps
    /// the diagnostic; beside anything else it is unchanged.
    #[test]
    fn contention_names_the_import_route_only_when_the_running_journal_holds_it() {
        let routed =
            owner_route_when_contended(owner(SpeakersAnalyzeOwnerRole::Supervisor), contended());
        assert_eq!(routed.exit_code(), contended().exit_code());
        let message = routed.message().expect("an owner line");
        assert!(message.contains("solstone import"), "{message}");
        assert!(
            message.contains("generation-lease-contended: owner_role=supervisor"),
            "{message}"
        );

        for other in [
            owner(SpeakersAnalyzeOwnerRole::Transcribe),
            SpeakersAnalyzeOwnerView::Unavailable,
        ] {
            let kept = owner_route_when_contended(other, contended());
            assert_eq!(kept.message(), contended().message());
        }
        let unrelated = CliError::SpeakersInstallation {
            message: "Speakers-analyze installation is incomplete (x). Repair: y.".to_owned(),
        };
        let kept = owner_route_when_contended(
            owner(SpeakersAnalyzeOwnerRole::Supervisor),
            unrelated.clone(),
        );
        assert_eq!(kept.message(), unrelated.message());
    }

    /// The discovery order is the contract: `--all` used to build one global sorted
    /// list. Streaming per day must produce exactly the same sequence, because a
    /// full path sorts by its day directory first.
    #[test]
    fn discovery_streams_per_day_in_the_same_order_a_global_sort_produced() {
        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        let mut expected = Vec::new();
        for day in ["20260902", "20260831", "20260901"] {
            for stream in ["watch", "device_mobile"] {
                for segment in ["101500_300", "090000_301"] {
                    let dir = root.join("chronicle").join(day).join(stream).join(segment);
                    fs::create_dir_all(&dir).unwrap();
                    for name in ["audio.m4a", "notes.txt", "audio.wav"] {
                        fs::write(dir.join(name), b"x").unwrap();
                    }
                    expected.push(dir.join("audio.m4a"));
                    expected.push(dir.join("audio.wav"));
                }
            }
        }
        // Days are walked newest-first (`sweep --all` reports recent work first);
        // within a day the order is the plain ascending walk. A stable re-sort by
        // descending day over an ascending list produces exactly that.
        expected.sort();
        expected.sort_by_key(|path| {
            let day = path
                .components()
                .skip_while(|part| part.as_os_str() != "chronicle")
                .nth(1)
                .map(|part| part.as_os_str().to_owned())
                .unwrap_or_default();
            std::cmp::Reverse(day)
        });

        let streamed: Vec<_> = discover_audio_files(root, &mut |_| {}, &mut |_, _| {}).collect();
        assert_eq!(streamed, expected);
        // `notes.txt` is not transcribable and must not appear.
        assert!(
            streamed
                .iter()
                .all(|path| path.extension().is_some_and(|extension| extension != "txt"))
        );
    }

    #[test]
    fn discovery_yields_nothing_when_the_chronicle_is_absent() {
        let temporary = tempfile::TempDir::new().unwrap();
        assert_eq!(
            discover_audio_files(temporary.path(), &mut |_| {}, &mut |_, _| {}).count(),
            0
        );
    }

    #[test]
    fn cli_backend_precedes_config_and_config_precedes_auto_selection() {
        let temporary = tempfile::tempdir().unwrap();
        fs::create_dir_all(temporary.path().join("config")).unwrap();
        fs::write(
            temporary.path().join("config/journal.json"),
            br#"{"transcribe":{"backend":"parakeet-cpp"}}"#,
        )
        .unwrap();
        let config = read_journal_config(temporary.path()).unwrap();

        assert_eq!(
            requested_backend(Some("parakeet"), &config).unwrap(),
            Some("parakeet")
        );
        assert_eq!(
            requested_backend(None, &config).unwrap(),
            Some("parakeet-cpp")
        );
    }

    #[test]
    fn cli_backend_can_recover_from_invalid_config_without_silent_auto_fallback() {
        let temporary = tempfile::tempdir().unwrap();
        fs::create_dir_all(temporary.path().join("config")).unwrap();
        fs::write(
            temporary.path().join("config/journal.json"),
            br#"{"transcribe":{"backend":"paid-cloud"}}"#,
        )
        .unwrap();
        let config = read_journal_config(temporary.path()).unwrap();

        assert_eq!(
            requested_backend(Some("parakeet"), &config).unwrap(),
            Some("parakeet")
        );
        assert!(requested_backend(None, &config).is_err());
    }

    fn write_audio(temporary: &tempfile::TempDir, name: &str) -> std::path::PathBuf {
        let path = temporary.path().join(name);
        fs::write(&path, b"audio").unwrap();
        path
    }

    fn write_chronicle_file(
        journal: &Path,
        day: &str,
        stream: &str,
        segment: &str,
        filename: &str,
        contents: &[u8],
    ) -> PathBuf {
        let directory = journal
            .join("chronicle")
            .join(day)
            .join(stream)
            .join(segment);
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(filename);
        fs::write(&path, contents).unwrap();
        path
    }

    /// A direct-layout segment: `chronicle/<day>/<key>/<filename>`, no stream
    /// subdirectory. `key` must parse as `HHMMSS_LEN` for `iter_segments` to
    /// recognize it as a segment rather than a named-stream directory.
    fn write_direct_layout_file(
        journal: &Path,
        day: &str,
        key: &str,
        filename: &str,
        contents: &[u8],
    ) -> PathBuf {
        let directory = journal.join("chronicle").join(day).join(key);
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(filename);
        fs::write(&path, contents).unwrap();
        path
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_single_failed_transcription_returns_nonzero_without_claiming_success() {
        let raw = std::path::Path::new("audio.flac");
        let run = super::single_file_result(crate::stage::ProcessOutcome::Failed, raw);
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.unwrap().contains("transcription failed"));
        assert_eq!(run.files[0].outcome, super::TranscribeOutcome::Failed);
        for outcome in [
            crate::stage::ProcessOutcome::Skipped,
            crate::stage::ProcessOutcome::Transcribed,
            crate::stage::ProcessOutcome::Preserved,
        ] {
            let run = super::single_file_result(outcome, raw);
            assert_eq!(run.exit_code, 0);
            assert!(run.stderr.is_none());
        }
    }

    #[cfg(all(feature = "full-tests", not(windows)))]
    #[test]
    fn real_m4a_and_flac_decode_failures_reach_the_single_file_cli_status() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20261015/phone/160000_300");
        fs::create_dir_all(&segment).unwrap();
        for suffix in ["m4a", "flac"] {
            let raw = segment.join(format!("audio.{suffix}"));
            fs::write(&raw, b"invalid audio container").unwrap();
            let outcome = crate::stage::process_one(
                &raw,
                root.path(),
                false,
                None,
                &solstone_core_journal_config::read_journal_config(root.path()).unwrap(),
                &solstone_core_spp_ratls::AttestationStateStore::new(),
            )
            .unwrap();
            let run = super::single_file_result(outcome, &raw);
            assert_eq!(run.exit_code, 1);
            let record = solstone_core_processing_record::read_processing_record_header(
                &raw.with_extension("jsonl"),
            )
            .unwrap();
            assert_eq!(record["state"], "failed");
            assert!(
                run.stderr
                    .unwrap()
                    .contains(record["reason_code"].as_str().unwrap())
            );
            assert!(raw.exists(), "failed decoding retains the input");
            fs::remove_file(raw.with_extension("jsonl")).unwrap();
        }
    }

    #[test]
    fn model_asset_errors_are_configuration_failures() {
        let error = TranscribeError::from(ModelAssetError::AssetNotFound {
            asset: "firered_vad.onnx".to_owned(),
            searched: Vec::new(),
        });

        assert_eq!(error.exit_code(), 78);
    }

    #[test]
    fn too_little_free_memory_waits_and_no_local_backend_fails() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let short = TranscribeError::SttSurface {
            available_bytes: Some(3 * GIB),
            floor_bytes: Some(4 * GIB),
        };
        assert_eq!(short.exit_code(), 69, "a memory wait is a deferral");
        let unsupported = TranscribeError::SttSurface {
            available_bytes: Some(3 * GIB),
            floor_bytes: None,
        };
        assert_eq!(
            unsupported.exit_code(),
            1,
            "no local backend stays a failure"
        );
    }

    #[test]
    fn batch_absorbs_deferred_and_speaker_analysis_failures_then_exits_zero() {
        let temporary = tempfile::tempdir().unwrap();
        let deferred = temporary.path().join("deferred.wav");
        let speaker = temporary.path().join("speaker.wav");
        fs::write(&deferred, b"audio").unwrap();
        fs::write(&speaker, b"audio").unwrap();
        let result = run_all_with(vec![deferred.clone(), speaker.clone()], false, |path| {
            if path.file_stem().unwrap() == "deferred" {
                return Err(TranscribeError::ParakeetCppDeferred {
                    reason: "server_not_ready".to_owned(),
                    detail: "test".into(),
                });
            }
            Err(TranscribeError::SpeakerAnalysis(SpeakerAnalyzeError::new(
                path,
                "invoke",
                "timeout",
                Some(75),
            )))
        })
        .unwrap();
        assert_eq!(result.exit_code, 1);
        assert_eq!(
            result.summary.as_deref(),
            Some(
                "0 processed, 0 skipped (already transcribed), 1 deferred (provider not ready, will retry), 1 failed"
            )
        );
        let stderr = result.stderr.expect("failed items must report a cause");
        assert!(stderr.contains("transcription: 1 failed"), "{stderr}");
        assert!(
            stderr.contains(&format!(
                "{}: speaker analysis failed: invoke/timeout",
                speaker.display()
            )),
            "{stderr}"
        );
        assert!(
            !stderr.contains(&deferred.display().to_string()),
            "{stderr}"
        );
    }

    #[test]
    fn batch_one_failed_exits_one_and_reports_the_path() {
        let temporary = tempfile::tempdir().unwrap();
        let failed = write_audio(&temporary, "failed.wav");
        let result = run_all_with(vec![failed.clone()], false, |_| {
            Ok(crate::stage::ProcessOutcome::Failed)
        })
        .unwrap();
        assert_eq!(result.exit_code, 1);
        assert_eq!(
            result.summary.as_deref(),
            Some("0 processed, 0 skipped (already transcribed), 1 failed")
        );
        let stderr = result.stderr.expect("failed items must report a cause");
        assert!(stderr.contains("transcription: 1 failed"), "{stderr}");
        assert!(
            stderr.contains(&format!("{}: transcription failed", failed.display())),
            "{stderr}"
        );
    }

    #[test]
    fn batch_multi_failed_exits_one_and_reports_both_paths() {
        let temporary = tempfile::tempdir().unwrap();
        let first = write_audio(&temporary, "first.wav");
        let second = write_audio(&temporary, "second.wav");
        let result = run_all_with(vec![first.clone(), second.clone()], false, |_| {
            Ok(crate::stage::ProcessOutcome::Failed)
        })
        .unwrap();
        assert_eq!(result.exit_code, 1);
        assert_eq!(
            result.summary.as_deref(),
            Some("0 processed, 0 skipped (already transcribed), 2 failed")
        );
        let stderr = result.stderr.expect("failed items must report a cause");
        assert!(stderr.contains("transcription: 2 failed"), "{stderr}");
        assert!(
            stderr.contains(&format!("{}: transcription failed", first.display())),
            "{stderr}"
        );
        assert!(
            stderr.contains(&format!("{}: transcription failed", second.display())),
            "{stderr}"
        );
    }

    #[test]
    fn batch_all_success_exits_zero_without_stderr() {
        let temporary = tempfile::tempdir().unwrap();
        let transcribed = write_audio(&temporary, "ok.wav");
        let result = run_all_with(vec![transcribed], false, |_| {
            Ok(crate::stage::ProcessOutcome::Transcribed)
        })
        .unwrap();
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.summary.as_deref(),
            Some("1 processed, 0 skipped (already transcribed)")
        );
        assert_eq!(result.stderr, None);
    }

    #[test]
    fn batch_deferred_only_exits_zero_without_stderr() {
        let temporary = tempfile::tempdir().unwrap();
        let deferred = write_audio(&temporary, "deferred.wav");
        let result = run_all_with(vec![deferred], false, |_| {
            Err(TranscribeError::ParakeetCppDeferred {
                reason: "server_not_ready".to_owned(),
                detail: "test".into(),
            })
        })
        .unwrap();
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.summary.as_deref(),
            Some(
                "0 processed, 0 skipped (already transcribed), 1 deferred (provider not ready, will retry)"
            )
        );
        assert_eq!(result.stderr, None);
    }

    #[test]
    fn batch_stops_at_the_first_non_absorbed_error() {
        let temporary = tempfile::tempdir().unwrap();
        let first = temporary.path().join("first.wav");
        let second = temporary.path().join("second.wav");
        fs::write(&first, b"audio").unwrap();
        fs::write(&second, b"audio").unwrap();
        let calls = Cell::new(0);
        let error = run_all_with(vec![first, second], false, |_| {
            calls.set(calls.get() + 1);
            Err(TranscribeError::BackendNotImplemented {
                backend: "confidential".to_owned(),
            })
        })
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn discover_fires_once_per_day_newest_first() {
        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        write_chronicle_file(
            journal,
            "20260101",
            "audio",
            "120000_1",
            "audio.wav",
            b"audio",
        );
        write_chronicle_file(journal, "20260315", "audio", "110000_1", "a.wav", b"audio");
        write_chronicle_file(journal, "20260315", "audio", "120000_1", "b.wav", b"audio");
        write_chronicle_file(journal, "20260315", "screen", "130000_1", "c.wav", b"audio");
        write_chronicle_file(
            journal,
            "20260201",
            "audio",
            "120000_1",
            "audio.wav",
            b"audio",
        );
        write_chronicle_file(
            journal,
            "20260401",
            "audio",
            "120000_1",
            "notes.txt",
            b"not audio",
        );

        let mut fired = Vec::new();
        // The walk is lazy: without consuming the iterator `on_day` never fires and
        // this test would pass while exercising nothing.
        discover_audio_files(
            journal,
            &mut |day| fired.push(day.to_path_buf()),
            &mut |_, _| {},
        )
        .for_each(drop);

        let expected = ["20260401", "20260315", "20260201", "20260101"]
            .map(|day| journal.join("chronicle").join(day));
        assert_eq!(fired, expected);
    }

    #[test]
    fn discover_orders_days_descending_and_files_ascending_within_day() {
        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let january = write_chronicle_file(
            journal,
            "20260101",
            "audio",
            "120000_1",
            "audio.wav",
            b"audio",
        );
        let march_screen =
            write_chronicle_file(journal, "20260315", "screen", "130000_1", "c.wav", b"audio");
        let march_early =
            write_chronicle_file(journal, "20260315", "audio", "110000_1", "a.wav", b"audio");
        let february = write_chronicle_file(
            journal,
            "20260201",
            "audio",
            "120000_1",
            "audio.wav",
            b"audio",
        );
        let march_late =
            write_chronicle_file(journal, "20260315", "audio", "120000_1", "b.wav", b"audio");

        let files: Vec<_> = discover_audio_files(journal, &mut |_| {}, &mut |_, _| {}).collect();

        let mut march = vec![march_early, march_late, march_screen];
        march.sort();
        let expected = [march, vec![february], vec![january]].concat();
        assert_eq!(files, expected);
    }

    /// Regression: `discover_audio_files` used to hand-walk `day -> stream -> segment`
    /// only, so a direct-layout segment's key directory was mistaken for a stream
    /// directory and its contents (files, not subdirectories) were invisible to the
    /// old `read_child_directories` grandchild scan -- confirmed by reading the prior
    /// implementation, which filtered for directories two levels below the day and so
    /// could never reach a file sitting one level below it. Routing through the shared
    /// `iter_segments` layout reader reaches both layouts.
    #[test]
    fn discovery_reaches_direct_layout_segments_alongside_named_stream() {
        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let direct = write_direct_layout_file(journal, "20260410", "090000_60", "audio.flac", b"a");
        let named =
            write_chronicle_file(journal, "20260410", "watch", "110000_60", "audio.m4a", b"a");

        let files: Vec<_> = discover_audio_files(journal, &mut |_| {}, &mut |_, _| {}).collect();

        assert!(
            files.contains(&direct),
            "direct-layout segment must be discovered: {files:?}"
        );
        assert!(
            files.contains(&named),
            "named-stream segment must still be discovered: {files:?}"
        );
    }

    /// A day containing only a direct-layout segment (no named-stream segment at all)
    /// must still be discovered -- guards a fix that only unions results when both
    /// shapes are present in the same day.
    #[test]
    fn discovery_reaches_a_day_with_only_direct_layout_segments() {
        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let direct = write_direct_layout_file(journal, "20260410", "090000_60", "audio.flac", b"a");

        let files: Vec<_> = discover_audio_files(journal, &mut |_| {}, &mut |_, _| {}).collect();

        assert_eq!(files, vec![direct]);
    }

    /// A day whose segment layout cannot be read (permission error) must not be
    /// silently treated as "zero segments, nothing else happened": the failure is
    /// reported through `on_day_error`, and discovery of the other days is
    /// unaffected. This is the "no unwrap_or_default" requirement -- a naive port of
    /// the offload/restore precedent (which discards this same `Result`) would pass
    /// the file-discovery half of this test while failing the error-visibility half.
    #[cfg(unix)]
    #[test]
    fn discovery_read_error_on_one_day_is_reported_and_other_days_still_yield() {
        use std::os::unix::fs::PermissionsExt;

        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let readable_day =
            write_chronicle_file(journal, "20260420", "watch", "090000_60", "audio.m4a", b"a");
        let unreadable_dir = journal.join("chronicle").join("20260410");
        write_chronicle_file(journal, "20260410", "watch", "090000_60", "audio.m4a", b"a");
        fs::set_permissions(&unreadable_dir, fs::Permissions::from_mode(0o000)).unwrap();

        let mut errors = Vec::new();
        let mut on_day = |_: &Path| {};
        let mut on_day_error =
            |day: &Path, detail: String| errors.push((day.to_path_buf(), detail));
        let files: Vec<_> = discover_audio_files(journal, &mut on_day, &mut on_day_error).collect();

        // Restore permissions so the tempdir can be cleaned up.
        fs::set_permissions(&unreadable_dir, fs::Permissions::from_mode(0o755)).unwrap();

        // Nor is a journal whose days can't be listed one with no audio.
        let chronicle = journal.join("chronicle");
        fs::set_permissions(&chronicle, fs::Permissions::from_mode(0o000)).unwrap();
        let mut unlisted = Vec::new();
        let mut on_unlisted = |path: &Path, _: String| unlisted.push(path.to_path_buf());
        let none = discover_audio_files(journal, &mut |_| {}, &mut on_unlisted).count();
        fs::set_permissions(&chronicle, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!((none, unlisted), (0, vec![chronicle]));

        assert_eq!(
            files,
            vec![readable_day],
            "the readable day's file must still be yielded"
        );
        assert_eq!(
            errors.len(),
            1,
            "exactly one day-level error expected: {errors:?}"
        );
        assert_eq!(errors[0].0, unreadable_dir);
        assert!(
            !errors[0].1.is_empty(),
            "the error detail must not be empty"
        );
    }

    /// Laziness guard: the newest (readable) day's file must be yielded by the
    /// iterator before the older (unreadable) day is even walked -- i.e. discovery
    /// does not regress to a full-tree preload that would surface the error before
    /// any file is produced.
    #[cfg(unix)]
    #[test]
    fn discovery_yields_the_newest_day_before_touching_an_older_unreadable_day() {
        use std::os::unix::fs::PermissionsExt;

        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let newest =
            write_chronicle_file(journal, "20260501", "watch", "090000_60", "audio.m4a", b"a");
        let unreadable_dir = journal.join("chronicle").join("20260401");
        write_chronicle_file(journal, "20260401", "watch", "090000_60", "audio.m4a", b"a");
        fs::set_permissions(&unreadable_dir, fs::Permissions::from_mode(0o000)).unwrap();

        let mut errors = Vec::new();
        let mut on_day = |_: &Path| {};
        let mut on_day_error =
            |day: &Path, detail: String| errors.push((day.to_path_buf(), detail));
        let mut iterator = discover_audio_files(journal, &mut on_day, &mut on_day_error);
        let first = iterator.next();

        fs::set_permissions(&unreadable_dir, fs::Permissions::from_mode(0o755)).unwrap();
        drop(iterator);

        assert_eq!(first, Some(newest));
        assert!(
            errors.is_empty(),
            "the older day's read error must not have surfaced yet: {errors:?}"
        );
    }

    #[test]
    fn single_file_helper_records_transcribe_file_for_each_outcome() {
        let base = Path::new("/journal/chronicle/20260101/mic/090000_60/audio.flac");
        let expected_jsonl = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio.jsonl");
        let expected_npz = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio.npz");

        for (stage_outcome, expected_outcome) in [
            (stage::ProcessOutcome::Skipped, TranscribeOutcome::Skipped),
            (
                stage::ProcessOutcome::Transcribed,
                TranscribeOutcome::Transcribed,
            ),
            (
                stage::ProcessOutcome::Preserved,
                TranscribeOutcome::Preserved,
            ),
            (stage::ProcessOutcome::Failed, TranscribeOutcome::Failed),
        ] {
            let file = record_transcribe_file(stage_outcome, base);
            assert_eq!(file.outcome, expected_outcome);
            assert_eq!(file.transcript_path, expected_jsonl);
            assert_eq!(file.embeddings_path, expected_npz);

            let run = CliRun {
                files: vec![file],
                ..CliRun::default()
            };
            assert_eq!(run.exit_code, 0);
            assert_eq!(run.summary, None);
            assert_eq!(run.stderr, None);
            assert_eq!(run.files.len(), 1);
        }
    }

    #[test]
    fn run_all_with_collects_transcribe_files_preserving_batch_summary_and_exit_code() {
        let p1 = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio1.flac");
        let p2 = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio2.flac");
        let p3 = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio3.flac");
        let p4 = PathBuf::from("/journal/chronicle/20260101/mic/090000_60/audio4.flac");
        let paths = vec![p1.clone(), p2.clone(), p3.clone(), p4.clone()];

        let run = run_all_with(paths, true, |path| {
            if path == p1 {
                Ok(stage::ProcessOutcome::Transcribed)
            } else if path == p2 {
                Ok(stage::ProcessOutcome::Preserved)
            } else if path == p3 {
                Ok(stage::ProcessOutcome::Failed)
            } else {
                Err(TranscribeError::ParakeetCppDeferred {
                    reason: "provider not ready".to_owned(),
                    detail: "busy".into(),
                })
            }
        })
        .expect("run_all_with succeeds");

        assert_eq!(run.exit_code, 1);
        assert_eq!(
            run.summary.as_deref(),
            Some(
                "2 processed, 0 skipped (already transcribed), 1 deferred (provider not ready, will retry), 1 failed"
            )
        );
        assert!(run.stderr.is_some());
        assert!(
            run.stderr
                .as_ref()
                .unwrap()
                .contains("transcription: 1 failed")
        );
        assert!(
            run.stderr
                .as_ref()
                .unwrap()
                .contains("audio3.flac: transcription failed")
        );
        assert_eq!(run.files.len(), 3);
        assert_eq!(run.files[0].outcome, TranscribeOutcome::Transcribed);
        assert_eq!(run.files[0].transcript_path, p1.with_extension("jsonl"));
        assert_eq!(run.files[1].outcome, TranscribeOutcome::Preserved);
        assert_eq!(run.files[1].transcript_path, p2.with_extension("jsonl"));
        assert_eq!(run.files[2].outcome, TranscribeOutcome::Failed);
        assert_eq!(run.files[2].transcript_path, p3.with_extension("jsonl"));
    }

    #[test]
    fn run_cli_in_records_stt_memory_hold_only_when_memory_floor_blocks_pending_audio() {
        use crate::{CliHostPolicy, CliRunError, run_cli_in_with_policy};

        let make_journal = || {
            let dir = tempfile::tempdir().expect("tempdir");
            std::fs::create_dir_all(dir.path().join("config")).expect("config dir");
            std::fs::write(dir.path().join("config/journal.json"), b"{}").expect("journal config");
            dir
        };
        let hold_path = |root: &Path| root.join("health/stt-memory-hold.json");
        let avail = 3_435_973_837_u64; // 3.2 GiB
        let floor = 4_294_967_296_u64; // 4.0 GiB
        let low_memory_policy = || CliHostPolicy {
            local_backend: Some("parakeet"),
            available_bytes: Some(avail),
            floor_bytes: Some(floor),
            skip_supervisor_check: true,
            recognizer: None,
        };

        // 1. Single pending audio file below memory floor writes the 3-key hold file and exits 69.
        {
            let dir = make_journal();
            let seg = dir.path().join("chronicle/20261130/mic/090000_60");
            std::fs::create_dir_all(&seg).unwrap();
            let audio = seg.join("audio.flac");
            std::fs::write(&audio, b"fake").unwrap();
            let err = run_cli_in_with_policy(
                None,
                [audio.to_string_lossy().into_owned()],
                dir.path(),
                &mut |_| {},
                low_memory_policy(),
                #[cfg(windows)]
                None,
            )
            .expect_err("below memory floor should defer with SttSurface");
            assert_eq!(err.exit_code(), 69);
            assert!(matches!(
                err,
                CliRunError::Transcribe(TranscribeError::SttSurface {
                    available_bytes: Some(a),
                    floor_bytes: Some(f),
                }) if a == avail && f == floor
            ));
            let record: serde_json::Value =
                serde_json::from_slice(&std::fs::read(hold_path(dir.path())).unwrap()).unwrap();
            let obj = record.as_object().expect("hold JSON object");
            assert_eq!(obj.len(), 3, "exact 3-key hold schema: {obj:?}");
            assert_eq!(obj["available_bytes"].as_u64(), Some(avail));
            assert_eq!(obj["floor_bytes"].as_u64(), Some(floor));
            let updated_at = obj["updated_at"].as_str().expect("updated_at string");
            assert!(
                updated_at.parse::<jiff::Timestamp>().is_ok(),
                "updated_at must be RFC3339: {updated_at}"
            );
        }

        // 1b. A recording that waits for its own language is not held for memory. Admission answers
        // it, past the packaged voice models a test has none of.
        {
            let dir = make_journal();
            let seg = dir.path().join("chronicle/20261130/mic/090000_60");
            std::fs::create_dir_all(&seg).unwrap();
            let audio = seg.join("audio.flac");
            std::fs::write(&audio, b"fake").unwrap();
            let run = |language: &str| {
                std::fs::write(
                    dir.path().join("config/journal.json"),
                    format!(r#"{{"identity": {{"language": "{language}"}}}}"#),
                )
                .unwrap();
                run_cli_in_with_policy(
                    None,
                    [audio.to_string_lossy().into_owned()],
                    dir.path(),
                    &mut |_| {},
                    low_memory_policy(),
                    #[cfg(windows)]
                    None,
                )
                .expect_err("defers")
            };
            let held_for_memory = |error: &CliRunError| {
                matches!(
                    error,
                    CliRunError::Transcribe(TranscribeError::SttSurface { .. })
                )
            };
            assert!(!held_for_memory(&run("mr")));
            let digest = solstone_core_system::speech_routing::hash_raw_file(&audio).unwrap();
            solstone_core_system::speech_routing::bind_intent_at_admission(
                dir.path(),
                &solstone_core_system::speech_routing::unit_for_segment_raw(
                    "20261130",
                    "mic",
                    "090000_60",
                    "audio.flac",
                    false,
                )
                .unwrap(),
                "audio.flac",
                &digest.sha256,
                digest.size,
                "mr",
                solstone_core_journal_config::speech_language::SpeechLanguageOrigin::JournalFollow,
            )
            .unwrap();
            // It is bound, so it still waits whatever the journal says since.
            assert!(!held_for_memory(&run("de")));
            assert!(!hold_path(dir.path()).exists());
            assert!(audio.is_file());
        }

        // 2. --all with a pending audio file below floor writes the hold file and exits 69.
        {
            let dir = make_journal();
            let seg = dir.path().join("chronicle/20261130/mic/090000_60");
            std::fs::create_dir_all(&seg).unwrap();
            std::fs::write(seg.join("audio.flac"), b"fake").unwrap();
            let err = run_cli_in_with_policy(
                None,
                ["--all".to_owned()],
                dir.path(),
                &mut |_| {},
                low_memory_policy(),
                #[cfg(windows)]
                None,
            )
            .expect_err("--all with pending audio should defer");
            assert_eq!(err.exit_code(), 69);
            assert!(hold_path(dir.path()).exists());
        }

        // 3. Negative twin: SttSurface without measured bytes (no local backend) writes no hold file.
        {
            let dir = make_journal();
            let seg = dir.path().join("chronicle/20261130/mic/090000_60");
            std::fs::create_dir_all(&seg).unwrap();
            let audio = seg.join("audio.flac");
            std::fs::write(&audio, b"fake").unwrap();
            let err = run_cli_in_with_policy(
                None,
                [audio.to_string_lossy().into_owned()],
                dir.path(),
                &mut |_| {},
                CliHostPolicy {
                    local_backend: None,
                    available_bytes: None,
                    floor_bytes: None,
                    skip_supervisor_check: true,
                    recognizer: None,
                },
                #[cfg(windows)]
                None,
            )
            .expect_err("no local backend should return SttSurface");
            assert_eq!(err.exit_code(), 1);
            assert!(matches!(
                err,
                CliRunError::Transcribe(TranscribeError::SttSurface {
                    available_bytes: None,
                    floor_bytes: None,
                })
            ));
            assert!(!hold_path(dir.path()).exists());
        }

        // 4. Negative twin: invalid single audio path fails CLI validation before writing any hold.
        {
            let dir = make_journal();
            let err = run_cli_in_with_policy(
                None,
                ["does-not-exist.flac".to_owned()],
                dir.path(),
                &mut |_| {},
                low_memory_policy(),
                #[cfg(windows)]
                None,
            )
            .expect_err("missing single audio path should fail CLI validation");
            assert!(matches!(err, CliRunError::Cli(_)), "got {err:?}");
            assert!(!hold_path(dir.path()).exists());
        }

        // 5. Negative twin: --all with zero pending segments (empty or already processed) writes no hold.
        {
            let dir = make_journal();
            let run = run_cli_in_with_policy(
                None,
                ["--all".to_owned()],
                dir.path(),
                &mut |_| {},
                low_memory_policy(),
                #[cfg(windows)]
                None,
            )
            .expect("--all with no pending audio should succeed without hold");
            assert_eq!(run.exit_code, 0);
            assert!(!hold_path(dir.path()).exists());

            // Already-transcribed file is also skipped without writing a hold.
            let seg = dir.path().join("chronicle/20261130/mic/090000_60");
            std::fs::create_dir_all(&seg).unwrap();
            std::fs::write(seg.join("audio.flac"), b"fake").unwrap();
            std::fs::write(
                seg.join("audio.jsonl"),
                b"{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:00\",\"text\":\"hello\"}\n",
            )
            .unwrap();
            let run2 = run_cli_in_with_policy(
                None,
                ["--all".to_owned()],
                dir.path(),
                &mut |_| {},
                low_memory_policy(),
                #[cfg(windows)]
                None,
            )
            .expect("--all with only processed audio should succeed without hold");
            assert_eq!(run2.exit_code, 0);
            assert!(!hold_path(dir.path()).exists());
        }
    }
}
