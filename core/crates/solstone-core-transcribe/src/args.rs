// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI syntax, host preflight, and input guards without stage-machine wiring.

use solstone_core_cli_copy::ENGLISH;
use std::env;
#[cfg(not(windows))]
use std::fs;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::{TranscribeError, backend::KNOWN_BACKENDS};

static SUPERVISOR_MESSAGE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    solstone_core_cli_copy::render_for(ENGLISH, "journal.cli.streams.supervisor", &[])
});
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
const SUPERVISOR_TIMEOUT: Duration = Duration::from_millis(200);
const SUPPORTED_AUDIO_FORMATS: [&str; 6] = [".flac", ".m4a", ".mp3", ".ogg", ".opus", ".wav"];

/// Arguments accepted by the standalone transcription seam.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedArgs {
    pub audio_path: Option<PathBuf>,
    pub all: bool,
    pub redo: bool,
    pub backend: Option<String>,
}

/// A CLI-preflight outcome with an intentional process status and optional stderr text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliError {
    /// argparse-compatible semantic or syntax rejection.
    Usage {
        message: String,
    },
    /// The supervised child must retry without emitting a duplicate parent-facing message.
    SupervisorSpawnedUnavailable,
    /// An interactive invocation needs a concrete instruction.
    SupervisorUnavailable,
    /// The sibling speaker-analysis runtime is missing an executable or model asset.
    SpeakersInstallation {
        message: String,
    },
    /// A failed installation check, with its original diagnostic for display in another language.
    SpeakersPrerequisite {
        detail: String,
        message: String,
    },
    SpeakersStorageFull {
        detail: String,
        message: String,
    },
    SpeakersGenerationHeld {
        diagnostic: solstone_core_cli_copy::Diagnostic,
        message: String,
    },
}

impl CliError {
    /// The process status established by the Python CLI contract.
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::Usage { .. } => 2,
            Self::SupervisorSpawnedUnavailable => 75,
            Self::SupervisorUnavailable => 1,
            Self::SpeakersInstallation { .. }
            | Self::SpeakersPrerequisite { .. }
            | Self::SpeakersStorageFull { .. }
            | Self::SpeakersGenerationHeld { .. } => 78,
        }
    }

    /// Stderr text, deliberately absent for supervisor-spawned temporary failure.
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Usage { message }
            | Self::SpeakersInstallation { message }
            | Self::SpeakersPrerequisite { message, .. }
            | Self::SpeakersStorageFull { message, .. }
            | Self::SpeakersGenerationHeld { message, .. } => Some(message),
            Self::SupervisorUnavailable => Some(&SUPERVISOR_MESSAGE),
            Self::SupervisorSpawnedUnavailable => None,
        }
    }
}

/// Parse command-line syntax without performing semantic file validation.
pub fn parse_arguments(
    arguments: impl IntoIterator<Item = String>,
) -> Result<ParsedArgs, CliError> {
    parse_arguments_in(ENGLISH, arguments)
}

pub(crate) fn parse_arguments_in(
    locale: &str,
    arguments: impl IntoIterator<Item = String>,
) -> Result<ParsedArgs, CliError> {
    let mut parsed = ParsedArgs {
        audio_path: None,
        all: false,
        redo: false,
        backend: None,
    };
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--all" => parsed.all = true,
            "--redo" => parsed.redo = true,
            "--backend" => {
                let backend = arguments.next().ok_or_else(|| {
                    usage(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.think.argument.value",
                        [("option", &"--backend")],
                    ))
                })?;
                if !KNOWN_BACKENDS.contains(&backend.as_str()) {
                    return Err(usage(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.transcribe.backend.choice",
                        [
                            ("backend", &(backend)),
                            ("choices", &(KNOWN_BACKENDS.join(", "))),
                        ],
                    )));
                }
                if parsed.backend.replace(backend).is_some() {
                    return Err(usage(solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.transcribe.backend.duplicate",
                        &[],
                    )));
                }
            }
            option if option.starts_with('-') => {
                return Err(usage(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.think.argument.unknown",
                    [("argument", &option)],
                )));
            }
            path => {
                if parsed.audio_path.replace(PathBuf::from(path)).is_some() {
                    return Err(usage(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.think.argument.unknown",
                        [("argument", &path)],
                    )));
                }
            }
        }
    }
    Ok(parsed)
}

/// Preserve Python's observable ordering: supervisor preflight precedes selection errors.
pub(crate) fn preflight_arguments_with<E, C>(
    arguments: impl IntoIterator<Item = String>,
    lookup_env: E,
    connectivity: C,
) -> Result<ParsedArgs, CliError>
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
{
    let parsed = parse_arguments(arguments)?;
    require_solstone_with(lookup_env, connectivity)?;
    validate_selection(&parsed)?;
    Ok(parsed)
}

/// Perform the current process's supervisor check against `journal/health/convey.port`.
///
/// This is shared host-preflight while native journal verbs still lack a common
/// owner; callers must reuse this single owner-facing contract.
pub fn require_solstone(journal_path: &Path) -> Result<(), CliError> {
    require_solstone_with(|name| env::var(name).ok(), || is_solstone_up(journal_path))
}

/// Testable three-branch supervisor preflight.
fn require_solstone_with<E, C>(lookup_env: E, connectivity: C) -> Result<(), CliError>
where
    E: Fn(&str) -> Option<String>,
    C: FnOnce() -> bool,
{
    if lookup_env("SOL_SKIP_SUPERVISOR_CHECK").as_deref() == Some("1") || connectivity() {
        return Ok(());
    }
    if lookup_env("SOL_SUPERVISOR_SPAWNED").as_deref() == Some("1") {
        return Err(CliError::SupervisorSpawnedUnavailable);
    }
    Err(CliError::SupervisorUnavailable)
}

/// Check this journal over its desktop endpoint, or the recorded TCP port elsewhere.
pub(crate) fn is_solstone_up(journal_path: &Path) -> bool {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        solstone_core_local_endpoint::journal_is_up(journal_path)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let Some(port) = read_convey_port(journal_path) else {
            return false;
        };
        TcpStream::connect_timeout(
            &SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port),
            SUPERVISOR_TIMEOUT,
        )
        .is_ok()
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn read_convey_port(journal_path: &Path) -> Option<u16> {
    fs::read_to_string(journal_path.join("health/convey.port"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

pub fn check_speakers_analyze_installation_with<B, M>(binary: B, model: M) -> Result<(), CliError>
where
    B: FnOnce() -> Result<PathBuf, String>,
    M: Fn(&str) -> Result<PathBuf, TranscribeError>,
{
    let locale = ENGLISH;
    let helper = binary().map_err(installation_error)?;
    if !is_executable(&helper) {
        return Err(coded_installation_error(
            locale,
            "helper-not-executable",
            &helper.display(),
        ));
    }
    for asset in [
        "wespeaker-resnet34-256.onnx",
        "pyannote-segmentation-3.0.onnx",
    ] {
        model(asset).map_err(|error| {
            coded_installation_error(locale, "asset-missing", &error.render(locale))
        })?;
    }
    Ok(())
}

/// Check the native helper and pinned model assets for host diagnostics.
pub fn check_speakers_analyze_installation() -> Result<(), CliError> {
    crate::speakers_installation::validate_speakers_analyze_runtime().map(|_| ())
}

/// Run host diagnostics using the caller's display language.
pub fn check_speakers_analyze_installation_in(locale: &str) -> Result<(), CliError> {
    crate::speakers_installation::validate_speakers_analyze_runtime_in(locale).map(|_| ())
}

/// The repair guidance paired with speakers-analyze installation failures.
pub fn speakers_analyze_repair_text() -> &'static str {
    reinstall_repair!()
}

/// Probe an explicit VAD helper path with an explicit deadline.
pub fn check_vad_runtime_with(
    binary: impl AsRef<Path>,
    timeout: Duration,
) -> crate::VadRuntimeStatus {
    crate::vad_runtime::probe_vad_runtime(binary.as_ref(), timeout)
}

/// Per-variant VAD runtime repair text.
pub fn vad_runtime_repair_for(status: &crate::VadRuntimeStatus) -> Option<&'static str> {
    crate::vad_runtime::vad_runtime_repair_for(status)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    fs::metadata(path)
        .ok()
        .is_some_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// Validate the two `--all` / positional-input semantic rules after supervisor preflight.
pub(crate) fn validate_selection(args: &ParsedArgs) -> Result<(), CliError> {
    validate_selection_in(ENGLISH, args)
}

pub(crate) fn validate_selection_in(locale: &str, args: &ParsedArgs) -> Result<(), CliError> {
    if args.all && args.audio_path.is_some() {
        return Err(usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.transcribe.selection.conflict",
            &[],
        )));
    }
    if !args.all && args.audio_path.is_none() {
        return Err(usage(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.transcribe.selection.missing",
            &[],
        )));
    }
    Ok(())
}

/// Resolve and validate one input using the journal-relative convention from Python.
pub(crate) fn resolve_single_audio_path_in(
    locale: &str,
    audio_path: &Path,
    journal_path: &Path,
) -> Result<PathBuf, CliError> {
    resolve_single_audio_path_with(locale, audio_path, journal_path, Path::exists)
}

fn resolve_single_audio_path_with<F>(
    locale: &str,
    audio_path: &Path,
    journal_path: &Path,
    exists: F,
) -> Result<PathBuf, CliError>
where
    F: Fn(&Path) -> bool,
{
    let resolved = if exists(audio_path) {
        audio_path.to_path_buf()
    } else {
        let journal_relative = journal_relative_candidate(audio_path, journal_path);
        if exists(&journal_relative) {
            journal_relative
        } else {
            return Err(usage(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.audio.missing",
                [
                    ("absolute", &(audio_path.display())),
                    ("relative", &(journal_relative.display())),
                ],
            )));
        }
    };
    let extension = resolved
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    if !SUPPORTED_AUDIO_FORMATS.contains(&extension.as_str())
        && solstone_core_segment::glow::handler(&resolved) != Some("transcribe")
    {
        return Err(usage(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.audio.format",
            [
                ("extension", &(extension)),
                ("formats", &(SUPPORTED_AUDIO_FORMATS.join(", "))),
            ],
        )));
    }
    let parent = resolved
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if !is_segment_directory(parent) {
        return Err(usage(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.audio.directory",
            [("parent", &(parent))],
        )));
    }
    Ok(resolved)
}

use solstone_core_system::work_retry::RetryContext;

/// Independent guards for batch discovery, `_process_one`, and `process_audio`.
pub(crate) fn should_skip_batch_processed(audio_path: &Path, redo: bool) -> bool {
    already_processed(audio_path, redo, None, None)
}

pub(crate) fn should_skip_process_one_processed(
    audio_path: &Path,
    redo: bool,
    journal: Option<&Path>,
    retry: Option<&RetryContext>,
) -> bool {
    already_processed(audio_path, redo, journal, retry)
}

pub(crate) fn should_skip_process_audio_processed(audio_path: &Path, redo: bool) -> bool {
    already_processed(audio_path, redo, None, None)
}

fn already_processed(
    audio_path: &Path,
    redo: bool,
    journal: Option<&Path>,
    retry: Option<&RetryContext>,
) -> bool {
    if redo {
        return false;
    }
    let jsonl = solstone_core_segment::glow::output(audio_path);
    if !jsonl.exists() {
        return false;
    }
    let record = solstone_core_processing_record::read_processing_record_header(&jsonl);
    if solstone_core_processing_record::should_reenter_analysis_output(
        record.as_ref(),
        &jsonl,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    ) {
        return false;
    }
    if solstone_core_system::work_retry::raw::waiting_from_environment(
        &jsonl,
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    ) {
        return false;
    }
    if let (Some(context), Some(journal)) = (retry, journal)
        && solstone_core_system::work_retry::raw::waiting_context(
            journal,
            &jsonl,
            solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
            context,
        )
    {
        return false;
    }
    true
}

fn journal_relative_candidate(audio_path: &Path, journal_path: &Path) -> PathBuf {
    if audio_path.is_absolute() {
        let stripped = audio_path
            .components()
            .filter_map(|component| match component {
                std::path::Component::Normal(part) => Some(part),
                _ => None,
            })
            .collect::<PathBuf>();
        return journal_path.join(stripped);
    }
    let first = audio_path
        .components()
        .next()
        .and_then(|component| match component {
            std::path::Component::Normal(part) => part.to_str(),
            _ => None,
        });
    if first.is_some_and(is_day_name) {
        journal_path.join("chronicle").join(audio_path)
    } else {
        journal_path.join(audio_path)
    }
}

fn is_day_name(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_segment_directory(value: &str) -> bool {
    let Some((time, length)) = value.split_once('_') else {
        return false;
    };
    if time.len() != 6
        || length.is_empty()
        || !time.bytes().all(|byte| byte.is_ascii_digit())
        || !length.bytes().all(|byte| byte.is_ascii_digit())
    {
        return false;
    }
    let hour = time[0..2].parse::<u8>().ok();
    let minute = time[2..4].parse::<u8>().ok();
    let second = time[4..6].parse::<u8>().ok();
    matches!(
        (hour, minute, second),
        (Some(0..=23), Some(0..=59), Some(0..=59))
    )
}

/// A speakers-analyze generation write that failed.
///
/// 🔴 A full disk is not a broken installation. Under disk pressure the
/// supervisor's restart used to refuse with "installation is incomplete …
/// reinstall", measured on Windows with the owner's quota filled: freeing space
/// and starting the journal was the whole repair, and reinstalling would have
/// fixed nothing. Out-of-space (including a disk quota) gets its own copy;
/// every other write failure keeps the installation remediation.
pub(crate) fn generation_write_error<E>(locale: &str, step: &str, error: E) -> CliError
where
    E: std::error::Error + 'static,
{
    let detail = coded_detail(locale, step, &error);
    if is_out_of_space(&error) {
        CliError::SpeakersStorageFull {
            message: disk_full_message(&detail, locale),
            detail,
        }
    } else {
        installation_error_in(locale, detail)
    }
}

pub(crate) const DISK_FULL_COPY: &str = "Your journal has run out of space on its disk";
pub(crate) const DISK_FULL_REPAIR: &str =
    "free up space on that disk, then start your journal again";

fn is_out_of_space(error: &(dyn std::error::Error + 'static)) -> bool {
    let mut current = Some(error);
    while let Some(error) = current {
        if let Some(io) = error.downcast_ref::<std::io::Error>()
            && matches!(
                io.kind(),
                std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded
            )
        {
            return true;
        }
        current = error.source();
    }
    false
}

fn disk_full_message(detail: &str, locale: &str) -> String {
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.think.preflight.disk",
        [("detail", &(detail))],
    )
}

pub fn speakers_installation_detail_in(error: &CliError, locale: &str) -> Option<String> {
    match error {
        CliError::SpeakersPrerequisite { detail, .. } => Some(prerequisite_message(detail, locale)),
        CliError::SpeakersStorageFull { detail, .. } => Some(disk_full_message(detail, locale)),
        CliError::SpeakersGenerationHeld { diagnostic, .. } => Some(diagnostic.render(locale)),
        CliError::SupervisorUnavailable => Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.streams.supervisor",
            &[],
        )),
        _ => error.message().map(str::to_owned),
    }
}

fn coded_detail(locale: &str, code: &str, detail: &dyn std::fmt::Display) -> String {
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.transcribe.installation.coded",
        [("code", &(code)), ("detail", &(detail))],
    )
}

pub(crate) fn coded_installation_error(
    locale: &str,
    code: &str,
    detail: &dyn std::fmt::Display,
) -> CliError {
    installation_error_in(locale, coded_detail(locale, code, detail))
}

fn prerequisite_message(detail: &str, locale: &str) -> String {
    if cfg!(target_os = "macos") {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.speakers.installation.app",
            [("detail", &detail)],
        )
    } else {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.speakers.installation.journal",
            [("detail", &detail)],
        )
    }
}

pub fn speakers_repair_in(locale: &str) -> String {
    if cfg!(target_os = "macos") {
        solstone_core_cli_copy::render_for(locale, "journal.cli.doctor.speakers.reinstall.app", &[])
    } else {
        solstone_core_cli_copy::render_for(locale, "journal.cli.doctor.parakeet.reinstall", &[])
    }
}

pub(crate) fn installation_error(detail: impl Into<String>) -> CliError {
    installation_error_in(ENGLISH, detail)
}

pub(crate) fn installation_error_in(locale: &str, detail: impl Into<String>) -> CliError {
    let detail = detail.into();
    let message = prerequisite_message(&detail, locale);
    CliError::SpeakersPrerequisite { detail, message }
}

/// The complete argument error emitted by the installed journal command.
pub fn usage_error(locale: &str, message: &str) -> String {
    format!(
        "{}\n",
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.transcribe.usage.error",
            [("message", &(message))]
        )
    )
}

fn usage(message: String) -> CliError {
    CliError::Usage { message }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{
        CliError, ENGLISH, check_speakers_analyze_installation_with, parse_arguments,
        preflight_arguments_with, require_solstone_with, resolve_single_audio_path_with,
        should_skip_batch_processed, should_skip_process_audio_processed,
        should_skip_process_one_processed, validate_selection,
    };
    use crate::TranscribeError;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn empty_env(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn a_full_disk_is_named_as_one_and_never_sent_to_reinstall() {
        for kind in [
            std::io::ErrorKind::StorageFull,
            std::io::ErrorKind::QuotaExceeded,
        ] {
            let error = super::generation_write_error(
                ENGLISH,
                "generation-record",
                std::io::Error::new(kind, "There is not enough space on the disk."),
            );
            let message = error.message().unwrap();
            assert!(
                message.starts_with(
                    "Your journal has run out of space on its disk (generation-record: "
                )
            );
            assert!(
                message.ends_with(
                    "Repair: free up space on that disk, then start your journal again."
                )
            );
            assert!(!message.contains("reinstall"), "{message}");
            assert_eq!(error.exit_code(), 78);
        }
    }

    #[test]
    fn a_full_disk_is_found_behind_a_wrapping_error() {
        #[derive(Debug)]
        struct Wrapped(std::io::Error);
        impl std::fmt::Display for Wrapped {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    formatter,
                    "C:\\journal\\install-generation.json: {}",
                    self.0
                )
            }
        }
        impl std::error::Error for Wrapped {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        let error = super::generation_write_error(
            ENGLISH,
            "generation-record",
            Wrapped(std::io::Error::from(std::io::ErrorKind::StorageFull)),
        );
        assert!(
            error
                .message()
                .unwrap()
                .starts_with("Your journal has run out of space on its disk")
        );
    }

    #[test]
    fn any_other_generation_write_failure_keeps_the_installation_repair() {
        let error = super::generation_write_error(
            ENGLISH,
            "generation-token",
            std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        );
        let message = error.message().unwrap();
        assert!(
            message.starts_with("Speakers-analyze installation is incomplete (generation-token: ")
        );
        assert!(message.contains("Repair: reinstall"));
    }

    #[test]
    fn supervisor_skip_override_bypasses_connectivity() {
        let result = require_solstone_with(
            |name| (name == "SOL_SKIP_SUPERVISOR_CHECK").then(|| "1".to_owned()),
            || false,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn supervisor_spawned_without_listener_is_silent_tempfail() {
        let error = require_solstone_with(
            |name| (name == "SOL_SUPERVISOR_SPAWNED").then(|| "1".to_owned()),
            || false,
        )
        .unwrap_err();
        assert_eq!(error, CliError::SupervisorSpawnedUnavailable);
        assert_eq!(error.exit_code(), 75);
        assert_eq!(error.message(), None);
    }

    #[test]
    fn unavailable_interactive_supervisor_has_exact_message() {
        let error = require_solstone_with(empty_env, || false).unwrap_err();
        assert_eq!(error, CliError::SupervisorUnavailable);
        assert_eq!(error.exit_code(), 1);
        assert_eq!(
            error.message(),
            Some("journal isn't running. start it with 'solstone journal up' and retry.")
        );
    }

    #[test]
    fn supervisor_preflight_precedes_selection_validation() {
        let error = preflight_arguments_with(args(&["--all", "clip.wav"]), empty_env, || false)
            .unwrap_err();
        assert_eq!(error, CliError::SupervisorUnavailable);
    }

    #[test]
    fn mutually_exclusive_all_and_audio_path_is_usage_error() {
        let parsed = parse_arguments(args(&["--all", "clip.wav"])).unwrap();
        assert_eq!(
            validate_selection(&parsed).unwrap_err(),
            CliError::Usage {
                message: "--all and audio_path are mutually exclusive".to_owned()
            }
        );
    }

    #[test]
    fn missing_all_and_audio_path_is_usage_error() {
        let parsed = parse_arguments(Vec::<String>::new()).unwrap();
        assert_eq!(
            validate_selection(&parsed).unwrap_err(),
            CliError::Usage {
                message: "provide audio_path or --all".to_owned()
            }
        );
    }

    #[test]
    fn invalid_backend_is_usage_error() {
        assert_eq!(
            parse_arguments(args(&["--backend", "not-a-backend", "--all"])).unwrap_err(),
            CliError::Usage {
                message: "argument --backend: invalid choice: 'not-a-backend' (choose from parakeet, parakeet-cpp, confidential)".to_owned()
            }
        );
    }

    #[test]
    fn unsupported_audio_format_is_usage_error() {
        let audio = Path::new("/journal/chronicle/20260810/stream/120000_60/clip.txt");
        let error = resolve_single_audio_path_with(ENGLISH, audio, Path::new("/journal"), |path| {
            path == audio
        })
        .unwrap_err();
        assert_eq!(error.exit_code(), 2);
        assert_eq!(
            error.message(),
            Some(
                "Unsupported audio format: .txt. Supported formats: .flac, .m4a, .mp3, .ogg, .opus, .wav"
            )
        );
    }

    #[test]
    fn wrong_parent_directory_is_usage_error() {
        let audio = Path::new("/journal/chronicle/20260810/stream/not-a-segment/clip.wav");
        let error = resolve_single_audio_path_with(ENGLISH, audio, Path::new("/journal"), |path| {
            path == audio
        })
        .unwrap_err();
        assert_eq!(error.exit_code(), 2);
        assert_eq!(
            error.message(),
            Some(
                "Audio file must be in a segment directory (HHMMSS_LEN/), but parent is: not-a-segment"
            )
        );
    }

    #[test]
    fn missing_audio_path_has_exact_absolute_and_journal_relative_message() {
        let audio = Path::new("clip.wav");
        let temporary = tempfile::tempdir().unwrap();
        let journal = temporary.path();
        let error = resolve_single_audio_path_with(ENGLISH, audio, journal, |_| false).unwrap_err();
        assert_eq!(error.exit_code(), 2);
        let expected = format!(
            "Audio file not found.\n  Tried absolute:         clip.wav\n  Tried journal-relative: {}",
            journal.join(audio).display()
        );
        assert_eq!(error.message(), Some(expected.as_str()));
    }

    #[test]
    fn batch_and_per_file_processed_guards_are_independent() {
        let temporary = tempfile::tempdir().unwrap();
        let audio = temporary.path().join("120000_60.wav");
        fs::write(
            audio.with_extension("jsonl"),
            b"{\"raw\":\"120000_60.wav\"}\n{\"start\":\"00:00:00\",\"text\":\"done\"}\n",
        )
        .unwrap();
        assert!(should_skip_batch_processed(&audio, false));
        assert!(should_skip_process_one_processed(&audio, false, None, None));
        assert!(should_skip_process_audio_processed(&audio, false));
        assert!(!should_skip_batch_processed(&audio, true));
        assert!(!should_skip_process_one_processed(&audio, true, None, None));
        assert!(!should_skip_process_audio_processed(&audio, true));
    }

    #[test]
    fn retryable_transcribe_sidecar_is_not_skipped_by_guards() {
        let temporary = tempfile::tempdir().unwrap();
        let audio = temporary.path().join("120000_60.wav");
        let jsonl = audio.with_extension("jsonl");
        fs::write(
            &jsonl,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":1}}\n",
        )
        .unwrap();
        assert!(!should_skip_batch_processed(&audio, false));
        assert!(!should_skip_process_one_processed(
            &audio, false, None, None
        ));
        assert!(!should_skip_process_audio_processed(&audio, false));

        fs::write(
            &jsonl,
            "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"handler\":\"transcribe\",\"attempts\":3}}\n",
        )
        .unwrap();
        assert!(should_skip_batch_processed(&audio, false));
        assert!(should_skip_process_one_processed(&audio, false, None, None));
        assert!(should_skip_process_audio_processed(&audio, false));
    }

    #[test]
    fn installation_failure_is_exit_78() {
        let error = check_speakers_analyze_installation_with(
            || Err("helper-missing: /bin/helper".to_owned()),
            |_| -> Result<PathBuf, TranscribeError> { unreachable!() },
        )
        .unwrap_err();
        assert_eq!(error.exit_code(), 78);
        assert!(error.message().unwrap().contains("helper-missing"));
    }
}
