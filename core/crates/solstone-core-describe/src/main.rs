// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;
use solstone_core_describe::selection::CategoryOverride;
use solstone_core_describe::{WinnowConfig, pipeline};
use solstone_core_journal::{
    detect_checkout_root, discover_home, installed_site_packages_from_executable_dir,
    read_config_journal, resolve_journal_path,
};
const EXIT_DECODE_FAILURE: u8 = 2;
const EXIT_USAGE: u8 = 2;
const EXIT_CONFIG: u8 = 78;
const EXIT_PROVIDER_BLOCKED: u8 = 69;
/// The same refusal code `solstone-core` returns when its launcher's admission
/// does not complete.
#[cfg(windows)]
const EXIT_HOSTED_LAUNCH_ADMISSION_REFUSED: u8 = 78;

fn invocation_locale() -> &'static str {
    solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH)
}

fn install_logger() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn"))
        .try_init();
}

fn main() -> ExitCode {
    // A hosted `journal describe` forwards here through a launch that waits for
    // this process to connect and acknowledge. Admission belongs to process
    // entry, before any work, and the admission is held until exit.
    #[cfg(windows)]
    let _admitted = match solstone_core_system::process::receive_windows_launch() {
        Ok(admitted) => admitted,
        Err(error) => {
            let detail = solstone_core_cli_copy::MessageDetail::from(error)
                .context("journal.cli.depict.admission");
            eprintln!("{}", detail.render(invocation_locale()));
            return ExitCode::from(EXIT_HOSTED_LAUNCH_ADMISSION_REFUSED);
        }
    };
    install_logger();
    match run(env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Usage(message)) => {
            eprintln!("{message}");
            ExitCode::from(EXIT_USAGE)
        }
        Err(CliError::Config(message)) => {
            eprintln!("{message}");
            ExitCode::from(EXIT_CONFIG)
        }
        Err(CliError::Decode(message)) => {
            eprintln!("{message}");
            ExitCode::from(EXIT_DECODE_FAILURE)
        }
        Err(CliError::Blocked(reason)) => {
            eprintln!("{}", describe_deferred_message(reason.as_deref()));
            ExitCode::from(EXIT_PROVIDER_BLOCKED)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        Err(CliError::FaceExit(code)) => ExitCode::from(code),
        Err(CliError::Internal(message)) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: impl IntoIterator<Item = OsString>) -> Result<(), CliError> {
    let arguments: Vec<_> = arguments.into_iter().collect();
    if arguments
        .first()
        .is_some_and(|a| a == solstone_core_segment::face_backfill::OPTION)
    {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        return run_face_backfill(&arguments[1..]);
        #[cfg(any(target_os = "ios", target_os = "android"))]
        return Err(usage("journal.cli.describe.usage.backfill.desktop"));
    }
    if arguments
        .first()
        .is_some_and(|a| a == solstone_core_segment::face_backfill::PHOTO_QUERY_OPTION)
    {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        return run_photo_faces_query(&arguments[1..], false);
        #[cfg(any(target_os = "ios", target_os = "android"))]
        return Err(usage("journal.cli.describe.usage.backfill.desktop"));
    }
    if arguments
        .first()
        .is_some_and(|a| a == solstone_core_segment::face_backfill::PHOTO_QUERY_BATCH_OPTION)
    {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        return run_photo_faces_query(&arguments[1..], true);
        #[cfg(any(target_os = "ios", target_os = "android"))]
        return Err(usage("journal.cli.describe.usage.backfill.desktop"));
    }
    solstone_core_cli_copy::begin_terminal_output();
    let locale = invocation_locale();
    match parse_arguments(arguments)? {
        Command::Version => {
            let version = ffmpeg_next::codec::version();
            println!(
                "solstone-core-describe libavcodec {}.{}.{}",
                version >> 16,
                (version >> 8) & 0xff,
                version & 0xff
            );
            Ok(())
        }
        Command::Help => {
            println!(
                "{}",
                solstone_core_cli_copy::render_for(locale, "journal.cli.describe.usage.help", &[])
            );
            Ok(())
        }
        Command::CategoryRegistry => {
            let rendered = serde_json::to_string_pretty(
                &solstone_core_describe::categories::category_registry(),
            )
            .map_err(|error| CliError::Internal(error.to_string()))?;
            println!("{rendered}");
            Ok(())
        }
        Command::FramesOnly(arguments) => {
            let journal = effective_journal(arguments.journal.as_deref())?;
            let config = read_config(&journal)?;
            let capture = pipeline::CaptureContext::from_environment_detail()
                .map_err(|e| CliError::Internal(e.render(locale)))?;
            let result = pipeline::frames(&journal, &arguments.video_path, config.winnow, &capture);
            if result.decode_failed {
                return Err(CliError::Decode(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.describe.decode.failed",
                    [("path", &arguments.video_path.display())],
                )));
            }
            let frames: Vec<Value> = result
                .qualified_frames
                .into_iter()
                .map(|frame| {
                    serde_json::json!({
                        "frame_id": frame.frame_id,
                        "timestamp": frame.timestamp,
                    })
                })
                .collect();
            let video = arguments
                .video_path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| {
                    CliError::Usage(solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.describe.file.encoding",
                        &[],
                    ))
                })?;
            let output = serde_json::json!({
                "video": video,
                "width": result.width,
                "height": result.height,
                "frames": frames,
            });
            let rendered = serde_json::to_string_pretty(&output).map_err(|error| {
                CliError::Decode(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.describe.output.encode",
                    [("error", &error)],
                ))
            })?;
            io::stdout()
                .write_all(format!("{rendered}\n").as_bytes())
                .map_err(|error| {
                    CliError::Decode(solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.describe.output.write",
                        [("error", &error)],
                    ))
                })
        }
        Command::Describe(arguments) => {
            pipeline::admit_input(&arguments.video_path)
                .map_err(|error| CliError::Usage(error.render(locale)))?;
            let journal = effective_journal(arguments.journal.as_deref())?;
            let config = read_config(&journal)?;
            let capture = pipeline::CaptureContext::from_environment_detail()
                .map_err(|e| CliError::Internal(e.render(locale)))?;
            pipeline::run(pipeline::DescribeOptions {
                video: &arguments.video_path,
                journal: &journal,
                explicit_journal: Some(&journal),
                jobs: arguments.jobs,
                redo: arguments.redo,
                config: config.winnow,
                redact_rules: config.redact_rules,
                max_extractions: config.max_extractions,
                category_overrides: config.category_overrides,
                capture,
            })
            .map_err(|error| match error {
                pipeline::RunError::Blocked(reason) => CliError::Blocked(reason),
                pipeline::RunError::Cancelled => {
                    CliError::Internal(solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.describe.cancelled",
                        &[],
                    ))
                }
                pipeline::RunError::Internal(message) => CliError::Internal(message.render(locale)),
            })
        }
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn run_face_backfill(args: &[OsString]) -> Result<(), CliError> {
    use solstone_core_describe::faces;
    use solstone_core_segment::{face_backfill, output_attempt::OutputClaims};
    if args.len() != 3 {
        return Err(usage("journal.cli.describe.usage.backfill.arguments"));
    }
    let seconds = args[2]
        .to_str()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0 && *n <= face_backfill::MAX_SECONDS)
        .ok_or_else(|| usage("journal.cli.describe.usage.backfill.budget"))?;
    let journal = Path::new(&args[0]);
    let raw = Path::new(&args[1]);
    let screen = raw.with_extension("jsonl");
    let start = std::time::Instant::now();
    let stop = || {
        start.elapsed() >= std::time::Duration::from_secs(seconds)
            || !faces::enabled(journal).unwrap_or(false)
            || solstone_core_system::work_inventory::newer_work_pending(journal).unwrap_or(true)
            || face_backfill::priority_requested(journal).unwrap_or(true)
    };
    if stop() {
        return Err(CliError::FaceExit(face_backfill::YIELDED as u8));
    }
    let claim = match OutputClaims::acquire(
        [screen.clone()],
        solstone_core_journal_io::LockOptions {
            timeout: std::time::Duration::ZERO,
            ..Default::default()
        },
    ) {
        Ok(c) => c,
        Err(_) => return Err(CliError::FaceExit(face_backfill::YIELDED as u8)),
    };
    let supported = faces::recording_supported(raw).map_err(CliError::Internal)?;
    drop(claim);
    if !supported {
        return Err(CliError::FaceExit(face_backfill::UNSUPPORTED as u8));
    }
    let lease = match face_backfill::backfill_lease(journal) {
        Ok(lease) => lease,
        Err(solstone_core_journal_io::LockError::Timeout(_)) => {
            return Err(CliError::FaceExit(face_backfill::YIELDED as u8));
        }
        Err(error) => return Err(CliError::Internal(error.to_string())),
    };
    match faces::run_segment_with_lease(journal, raw, &screen, &stop, lease) {
        Ok(_) => Ok(()),
        Err(faces::FacePassError::Cancelled) => {
            Err(CliError::FaceExit(face_backfill::YIELDED as u8))
        }
        Err(_) if stop() => Err(CliError::FaceExit(face_backfill::YIELDED as u8)),
        Err(err @ faces::FacePassError::MissingFrames { .. }) => {
            eprintln!("{err}");
            Err(CliError::FaceExit(face_backfill::UNSUPPORTED as u8))
        }
        Err(faces::FacePassError::Other(e)) => Err(CliError::Internal(e)),
    }
}

/// Busy exits with the backfill yield code so the caller retries without
/// counting it as a failure; anything else stays an internal error.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn photo_query_failure(error: solstone_core_describe::faces::PhotoQueryError) -> CliError {
    use solstone_core_describe::faces::PhotoQueryError;
    match error {
        PhotoQueryError::Busy(detail) => {
            eprintln!("{detail}");
            CliError::FaceExit(solstone_core_segment::face_backfill::YIELDED as u8)
        }
        PhotoQueryError::Failed(detail) => CliError::Internal(detail),
    }
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn run_photo_faces_query(args: &[OsString], batch: bool) -> Result<(), CliError> {
    use io::BufRead;
    use solstone_core_describe::faces;
    use solstone_core_segment::face_backfill;

    let mut with_crops = false;
    let mut journal: Option<PathBuf> = None;
    let mut image_path: Option<PathBuf> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == face_backfill::PHOTO_WITH_CROPS_FLAG {
            with_crops = true;
        } else if arg == face_backfill::PHOTO_JOURNAL_FLAG {
            let Some(path) = iter.next() else {
                return Err(CliError::Usage(
                    "--journal requires a path argument".to_owned(),
                ));
            };
            journal = Some(PathBuf::from(path));
        } else if !batch && image_path.is_none() {
            image_path = Some(PathBuf::from(arg));
        } else {
            return Err(CliError::Usage(format!(
                "unexpected argument for photo face query: {}",
                arg.to_string_lossy()
            )));
        }
    }
    if batch {
        let mut paths = Vec::new();
        for line in io::stdin().lock().lines() {
            let line = line.map_err(|e| CliError::Internal(e.to_string()))?;
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                paths.push(PathBuf::from(trimmed));
            }
        }
        let entries = faces::query_photo_faces_batch(&paths, journal.as_deref(), with_crops)
            .map_err(photo_query_failure)?;
        let mut stdout = io::stdout().lock();
        for entry in entries {
            let encoded =
                serde_json::to_string(&entry).map_err(|e| CliError::Internal(e.to_string()))?;
            writeln!(stdout, "{encoded}").map_err(|e| CliError::Internal(e.to_string()))?;
        }
        Ok(())
    } else {
        let Some(path) = image_path else {
            return Err(CliError::Usage(
                "photo face query requires an image path".to_owned(),
            ));
        };
        let output = faces::query_photo_faces(&path, journal.as_deref(), with_crops)
            .map_err(photo_query_failure)?;
        let encoded =
            serde_json::to_string(&output).map_err(|e| CliError::Internal(e.to_string()))?;
        println!("{encoded}");
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Version,
    Help,
    CategoryRegistry,
    FramesOnly(FramesOnlyArguments),
    Describe(DescribeArguments),
}

#[derive(Debug, PartialEq, Eq)]
struct FramesOnlyArguments {
    video_path: PathBuf,
    journal: Option<PathBuf>,
}
#[derive(Debug, PartialEq, Eq)]
struct DescribeArguments {
    video_path: PathBuf,
    journal: Option<PathBuf>,
    jobs: usize,
    redo: bool,
}

#[derive(Debug)]
enum CliError {
    Usage(String),
    Config(String),
    Decode(String),
    Blocked(Option<String>),
    Internal(String),
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    FaceExit(u8),
}

fn describe_deferred_message(reason: Option<&str>) -> String {
    match reason {
        Some(token) if !token.is_empty() => solstone_core_cli_copy::display_for(
            invocation_locale(),
            "journal.cli.describe.deferred.reason",
            [("reason", &token)],
        ),
        _ => solstone_core_cli_copy::render_for(
            invocation_locale(),
            "journal.cli.describe.deferred",
            &[],
        ),
    }
}

fn parse_arguments(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, CliError> {
    let mut values = arguments.into_iter();
    let Some(first) = values.next() else {
        return Err(usage("journal.cli.describe.usage.file.required"));
    };
    if first == "--version" {
        if values.next().is_some() {
            return Err(usage("journal.cli.describe.usage.version.extra"));
        }
        return Ok(Command::Version);
    }
    if first == "--category-registry" {
        if values.next().is_some() {
            return Err(usage("journal.cli.describe.usage.registry.extra"));
        }
        return Ok(Command::CategoryRegistry);
    }

    let mut frames_only = false;
    let mut describe = false;
    let mut redo = false;
    let mut jobs = None;
    let mut journal = None;
    let mut video_path = None;
    let mut pending = Some(first);
    while let Some(argument) = pending.take().or_else(|| values.next()) {
        if argument == "-h" || argument == "--help" {
            if values.next().is_some() {
                return Err(usage("journal.cli.describe.usage.help.extra"));
            }
            return Ok(Command::Help);
        } else if argument == "--frames-only" {
            if frames_only {
                return Err(usage("journal.cli.describe.usage.frames.repeated"));
            }
            frames_only = true;
        } else if argument == "--describe" {
            if describe {
                return Err(usage("journal.cli.describe.usage.describe.repeated"));
            }
            describe = true;
        } else if matches!(
            argument.to_str(),
            Some("-d" | "--debug" | "-v" | "--verbose")
        ) {
            // Owner-facing dispatcher flags are intentionally accepted as no-ops.
        } else if argument == "--redo" {
            if redo {
                return Err(usage("journal.cli.describe.usage.redo.repeated"));
            }
            redo = true;
        } else if argument == "-j" || argument == "--jobs" {
            let Some(value) = values.next() else {
                return Err(usage("journal.cli.describe.usage.jobs.positive"));
            };
            let value = value
                .to_string_lossy()
                .parse::<usize>()
                .ok()
                .filter(|value| *value > 0)
                .ok_or_else(|| usage("journal.cli.describe.usage.jobs.positive"))?;
            if jobs.replace(value).is_some() {
                return Err(usage("journal.cli.describe.usage.jobs.repeated"));
            }
        } else if argument == "--journal" {
            let Some(path) = values.next() else {
                return Err(usage("journal.cli.describe.usage.journal.path"));
            };
            if journal.replace(PathBuf::from(path)).is_some() {
                return Err(usage("journal.cli.describe.usage.journal.repeated"));
            }
        } else if argument.to_string_lossy().starts_with('-') {
            return Err(CliError::Usage(solstone_core_cli_copy::display_for(
                invocation_locale(),
                "journal.cli.describe.usage.argument.unknown",
                [("argument", &argument.to_string_lossy())],
            )));
        } else if video_path.replace(PathBuf::from(argument)).is_some() {
            return Err(usage("journal.cli.describe.usage.file.extra"));
        }
    }

    if frames_only == describe {
        return Err(usage("journal.cli.describe.usage.mode.required"));
    }
    let Some(video_path) = video_path else {
        return Err(usage("journal.cli.describe.usage.file.required"));
    };
    if frames_only {
        if redo {
            return Err(usage("journal.cli.describe.usage.redo.mode"));
        }
        Ok(Command::FramesOnly(FramesOnlyArguments {
            video_path,
            journal,
        }))
    } else {
        Ok(Command::Describe(DescribeArguments {
            video_path,
            journal,
            jobs: jobs.unwrap_or(1),
            redo,
        }))
    }
}

struct DescribeConfig {
    winnow: WinnowConfig,
    redact_rules: Vec<String>,
    max_extractions: u32,
    category_overrides: BTreeMap<String, CategoryOverride>,
}

fn effective_journal(explicit: Option<&Path>) -> Result<PathBuf, CliError> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    let env_journal = env::var_os("SOLSTONE_JOURNAL");
    if let Some(path) = env_journal.as_deref().filter(|value| !value.is_empty()) {
        return Ok(path.into());
    }
    let home_env = env::var_os("HOME");
    let fallback_home = env::home_dir();
    let home = discover_home(home_env.as_deref(), fallback_home.as_deref()).map_err(|error| {
        CliError::Config(solstone_core_cli_copy::display_for(
            invocation_locale(),
            "journal.cli.describe.path.home",
            [("reason", &format_args!("{error:?}"))],
        ))
    })?;
    let config_journal = read_config_journal(&home).map_err(|error| {
        CliError::Config(solstone_core_cli_copy::display_for(
            invocation_locale(),
            "journal.cli.describe.path.config",
            [("reason", &format_args!("{error:?}"))],
        ))
    })?;
    let checkout_root = env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(Path::to_path_buf))
        .filter(|directory| installed_site_packages_from_executable_dir(directory).is_none())
        .and_then(|directory| directory.ancestors().find_map(detect_checkout_root));
    Ok(resolve_journal_path(
        env_journal.as_deref(),
        config_journal.as_deref(),
        checkout_root.as_deref(),
        &home,
    )
    .path)
}

fn read_config(journal_path: &Path) -> Result<DescribeConfig, CliError> {
    let settings = solstone_core_describe::read_config_in(invocation_locale(), journal_path)
        .map_err(CliError::Config)?;
    Ok(DescribeConfig {
        winnow: settings.winnow,
        redact_rules: settings.redact_rules,
        max_extractions: settings.max_extractions,
        category_overrides: settings.category_overrides,
    })
}

fn usage(id: &str) -> CliError {
    CliError::Usage(solstone_core_cli_copy::render_for(
        invocation_locale(),
        id,
        &[],
    ))
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::{CliError, Command, DescribeArguments, parse_arguments};

    #[test]
    fn explicit_describe_mode_is_required_and_parses_arguments() {
        let parsed = parse_arguments([
            OsString::from("--describe"),
            OsString::from("screen.webm"),
            OsString::from("-j"),
            OsString::from("2"),
        ])
        .expect("explicit describe arguments parse");

        assert_eq!(
            parsed,
            Command::Describe(DescribeArguments {
                video_path: PathBuf::from("screen.webm"),
                journal: None,
                jobs: 2,
                redo: false,
            })
        );
        assert!(parse_arguments(["screen.webm"].map(OsString::from)).is_err());
    }

    #[test]
    fn owner_debug_and_verbose_flags_are_noops() {
        assert!(matches!(
            parse_arguments(["--describe", "screen.webm", "-d", "-v"].map(OsString::from)),
            Ok(Command::Describe(_))
        ));
    }

    #[test]
    fn describe_mode_rejects_duplicates_and_frames_only_rejects_redo() {
        let duplicate =
            parse_arguments(["--describe", "--describe", "screen.webm"].map(OsString::from));
        assert!(matches!(
            duplicate,
            Err(CliError::Usage(message)) if message.contains("--describe was provided more than once")
        ));
        let redo = parse_arguments(["--frames-only", "--redo", "screen.webm"].map(OsString::from));
        assert!(matches!(
            redo,
            Err(CliError::Usage(message)) if message.contains("--redo requires --describe")
        ));
    }

    #[test]
    fn logger_install_is_idempotent_and_defaults_to_warn() {
        super::install_logger();
        super::install_logger();
        if std::env::var("RUST_LOG").is_err() {
            assert!(log::max_level() >= log::LevelFilter::Warn);
        }
    }

    #[test]
    fn describe_deferred_message_omits_empty_tokens() {
        assert_eq!(super::describe_deferred_message(None), "describe deferred");
        assert_eq!(
            super::describe_deferred_message(Some("")),
            "describe deferred"
        );
        assert_eq!(
            super::describe_deferred_message(Some("binary_missing")),
            "describe deferred: binary_missing"
        );
    }
}
