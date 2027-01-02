// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{self, IsTerminal, Read};
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use solstone_core_backup::{
    Destination, HostedBinding, backup_paused_at, confirm_recovery_key,
    format_recovery_key_display, generate_and_store_keys, get_backup_config, get_destination,
    get_keys, save_hosted_binding, set_backup_paused, set_enabled, set_recovery_key_confirmed,
    status_view,
};
use solstone_core_backup_runtime::restore::{
    RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND, RESTORE_REASON_JOURNAL_ALREADY_SET_UP,
    RESTORE_REASON_RESTORE_RECORD_FAILED,
};
use solstone_core_backup_runtime::storage_use::{CHECKING, DAMAGED, TURNING_OFF};
use solstone_core_backup_runtime::{
    BackupResult, BackupServices, Clock, ClosedToolError, DestinationChange,
    DestinationEditRefusal, EditConfirmations, HttpTransport, KeysLeft, LOOK_LIMIT,
    NativeJournalMaintenance, NativeRestoreRecorder, OwnKeys, OwnSetupRefusal, PruneResult,
    RestoreDraft, RestoreOutcome, RestoreRecorder, RotationResult, SystemToolRunner, ToolRunner,
    UnreadableSources, UreqHttpTransport, backup_paused, destination_usable, edit_destination,
    init_own_repository, own_repository, prepare, publish_restore_outcome,
    resolve_operational_tools, resolve_restic_member, resolve_tools, rotate_recovery_key,
    run_prune, validate_destination,
};
use solstone_core_cli_copy as copy;
use solstone_core_offload::cli_run::{OwnedOffloadCliRun, run_cli_offload};
use solstone_core_offload::restore::restore_step;
use solstone_core_offload::{
    RestoreResult as OffloadRestoreResult, restore_all_offload, restore_offload_day,
};
use solstone_core_offload::{
    measurement::{device_free_bytes, device_total_bytes, suggest_offload_defaults},
    status::build_checked_offload_status,
};
use solstone_core_window_catalog as window;

mod error_copy;
use error_copy::{backup_error, tool_error};
mod hosted_restore;
mod owned_restore;
mod owned_teardown;
mod way_out;
pub use owned_restore::OwnedRestoreCliOutcome;
pub use owned_teardown::OwnedTeardownCliRun;

pub const USAGE: &str = "usage: solstone journal backup <command> [options]\n";
pub const DESTINATION_USAGE: &str =
    "usage: solstone journal backup destination <command> [options]\n";
pub const OFFLOAD_USAGE: &str = "usage: solstone journal backup offload <command> [options]\n";
pub const RECOVERY_KEY_USAGE: &str =
    "usage: solstone journal backup recovery-key <command> [options]\n";
const CONFIRM_NEW_REPOSITORY: &str = "--confirm-new-repository";
const USE_EXISTING_BACKUP: &str = "--use-existing-backup";
const MAX_JSON_STDIN_BYTES: usize = 1024 * 1024; // Keep in lockstep with solstone-core main.rs.

#[derive(PartialEq, Eq)]
pub struct CliRun {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
impl std::fmt::Debug for CliRun {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CliRun")
            .field("stdout", &"<redacted>")
            .field("stderr", &"<redacted>")
            .field("exit_code", &self.exit_code)
            .finish()
    }
}

#[derive(Debug)]
#[must_use = "Retain the whole command outcome through printing and exit"]
pub enum CliOutcome {
    Rendered(CliRun),
    Offload(Box<OwnedOffloadCliRun>),
    Restore(Box<OwnedRestoreCliOutcome>),
    Teardown(Box<OwnedTeardownCliRun>),
}
impl CliOutcome {
    pub fn output(&self) -> (&str, &str, i32) {
        match self {
            Self::Rendered(run) => (&run.stdout, &run.stderr, run.exit_code),
            Self::Offload(run) => run.output(),
            Self::Restore(run) => run.output(),
            Self::Teardown(run) => run.output(),
        }
    }
}

pub fn run_cli(args: &[String], journal: &Path) -> CliOutcome {
    if let Some(dry_run) = owned_offload_options(args) {
        return CliOutcome::Offload(Box::new(run_cli_offload(
            journal,
            Arc::new(ProductionClock),
            dry_run,
        )));
    }
    if asks_to_turn_off(args) && already_off(journal) {
        let line = copy::text("journal.cli.backup.teardown.already.off");
        return CliOutcome::Rendered(success(format!("{line}\n")));
    }
    if let Some(answer) = owned_teardown_options(args) {
        let run = owned_teardown::run(journal, answer.as_deref());
        return CliOutcome::Teardown(Box::new(run));
    }
    if let Some((day, json_output)) = owned_restore_options(args) {
        return CliOutcome::Restore(Box::new(owned_restore::run(
            journal,
            day.as_deref(),
            json_output,
        )));
    }
    if hosted_restore::is_hosted_restore_invocation(args) {
        return CliOutcome::Rendered(hosted_restore::run(args, journal));
    }
    CliOutcome::Rendered(run_rendered_cli(args, journal))
}

/// Nothing to turn off: backup is off and nothing of one is left. A turn-off that
/// stopped partway leaves its storage or its link, and goes on from there.
fn already_off(journal: &Path) -> bool {
    // Settings that were never written say off too, and so does a wrong folder.
    if !journal.is_dir() {
        return false;
    }
    let Ok(backup) = get_backup_config(journal) else {
        return false;
    };
    let saved = |path: std::path::PathBuf| !matches!(path.try_exists(), Ok(false));
    backup.get("enabled") == Some(&Value::Bool(false))
        && backup.get("destination").is_none_or(|saved| {
            saved.get("repository").is_none_or(Value::is_null)
                && saved.get("credentials").is_none_or(|kept| {
                    kept.is_null() || kept.as_object().is_some_and(Map::is_empty)
                })
        })
        && !saved(solstone_core_backup::hosted_binding_read_path(journal))
        && !saved(solstone_core_backup::teardown_recovery_path(journal))
}

/// A well-formed `offload restore` on a platform where the owned restore runs.
/// Anything else keeps the rendered path and its usage and selection answers.
fn owned_restore_options(args: &[String]) -> Option<(Option<String>, bool)> {
    if !cfg!(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "windows"
    )) {
        return None;
    }
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return None;
    }
    let options = args.strip_prefix(&["offload".into(), "restore".into()])?;
    let (flags, positionals) = split_terminator(options);
    let mut json_output = false;
    let mut all = false;
    let mut day = None;
    for argument in flags {
        match argument.as_str() {
            "--json" => json_output = true,
            "--all" => all = true,
            option if option.starts_with('-') => return None,
            _ if day.is_none() => day = Some(argument.clone()),
            _ => return None,
        }
    }
    for argument in positionals {
        if day.replace(argument.clone()).is_some() {
            return None;
        }
    }
    match (all, day) {
        (true, None) => Some((None, json_output)),
        (false, Some(day)) if valid_day(&day) => Some((Some(day), json_output)),
        _ => None,
    }
}

/// A well-formed `off`, confirmed or not.
fn asks_to_turn_off(args: &[String]) -> bool {
    let args = normalize_global_flags(args);
    let Some(options) = args.strip_prefix(&["off".into()]) else {
        return false;
    };
    let (flags, positionals) = split_terminator(options);
    !has_help(&args) && positionals.is_empty() && off_options(flags).is_some()
}

/// A confirmed `off`, with the code of the question it also answers. The code
/// alone confirms nothing.
fn owned_teardown_options(args: &[String]) -> Option<Option<String>> {
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return None;
    }
    let options = args.strip_prefix(&["off".into()])?;
    let (flags, positionals) = split_terminator(options);
    let (confirmed, answer) = off_options(flags)?;
    (confirmed && positionals.is_empty()).then_some(answer)
}

/// Whether `off` was confirmed, and the code it came with.
fn off_options(flags: &[String]) -> Option<(bool, Option<String>)> {
    let mut confirmed = false;
    let mut answer = None;
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match flag.as_str() {
            "--yes" => confirmed = true,
            "--also-delete" if answer.is_none() => answer = Some(flags.next()?.clone()),
            _ => return None,
        }
    }
    Some((confirmed, answer))
}

fn owned_offload_options(args: &[String]) -> Option<bool> {
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return None;
    }
    let options = args.strip_prefix(&["offload".into(), "run".into()])?;
    let (flags, positionals) = split_terminator(options);
    if !positionals.is_empty() || flags.iter().any(|flag| flag != "--dry-run") {
        return None;
    }
    Some(flags.iter().any(|flag| flag == "--dry-run"))
}

#[cfg(test)]
mod owned_offload_tests {
    use super::*;

    #[test]
    fn valid_dry_run_retains_finite_prelaunch_outcome_without_resolution() {
        for args in [
            vec!["offload".into(), "run".into(), "--dry-run".into()],
            vec![
                "--verbose".into(),
                "offload".into(),
                "run".into(),
                "--dry-run".into(),
                "--".into(),
            ],
        ] {
            let outcome = run_cli(&args, Path::new("/does-not-exist/owned-offload-cli"));
            let CliOutcome::Offload(run) = &outcome else {
                panic!("whole offload outcome required")
            };
            assert!(matches!(
                run.prelaunch_refusal(),
                Some(solstone_core_offload::cli_run::CliPrelaunchRefusal::DryRun)
            ));
            assert!(run.preparation_custody().is_none());
            assert_ne!(outcome.output().2, 0);
        }
    }

    #[test]
    fn help_and_invalid_options_do_not_select_owning_execution() {
        for args in [
            vec!["offload".into(), "run".into(), "--help".into()],
            vec!["offload".into(), "run".into(), "--wat".into()],
            vec![
                "offload".into(),
                "run".into(),
                "--".into(),
                "--dry-run".into(),
            ],
        ] {
            assert_eq!(owned_offload_options(&args), None);
            assert_eq!(classify_tool_resolution(&args), None);
        }
        assert_eq!(
            owned_offload_options(&["offload".into(), "run".into()]),
            Some(false)
        );
    }
}

fn run_rendered_cli(args: &[String], journal: &Path) -> CliRun {
    let executable = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            let msg = err.to_string();
            let clock = ProductionClock;
            let recorder = NativeRestoreRecorder;
            let error = ClosedToolError::ResticUnavailable {
                detail: msg.clone(),
                guidance: msg,
            };
            if is_bare_backup_run(args)
                && let Ok(capability) = prepare(journal, &clock)
            {
                let result = capability.record_tool_error(&clock, error);
                return finished_run(journal, None, result);
            }
            return format_resolution_error(args, journal, &clock, &recorder, &error);
        }
    };
    let http = UreqHttpTransport;
    let recorder = NativeRestoreRecorder;
    run_cli_with_deps(
        args,
        journal,
        &SystemToolRunner,
        &http,
        &recorder,
        &executable,
    )
}

fn run_cli_with_deps(
    args: &[String],
    journal: &Path,
    runner: &dyn ToolRunner,
    http: &dyn HttpTransport,
    recorder: &dyn RestoreRecorder,
    executable: &Path,
) -> CliRun {
    let clock = ProductionClock;
    let maintenance = NativeJournalMaintenance;
    let placeholder = BackupServices {
        runner,
        http,
        clock: &clock,
        restic: None,
        rclone_path: None,
        version: env!("CARGO_PKG_VERSION"),
        journal_maintenance: &maintenance,
    };
    if is_bare_backup_run(args) {
        return run_admitted_backup(journal, &clock, runner, executable, placeholder);
    }
    match classify_tool_resolution(args) {
        None => run_cli_with(args, journal, &placeholder, recorder, executable),
        Some(append_only) => {
            match resolve_operational_tools(runner, journal, append_only, executable) {
                Ok(tools) => {
                    let services = BackupServices {
                        restic: Some(tools.restic.invocation()),
                        rclone_path: tools.rclone_path.as_deref(),
                        ..placeholder
                    };
                    run_cli_with(args, journal, &services, recorder, executable)
                }
                // Restore needs a real tool even before backup is turned on.
                Err(_)
                    if !solstone_core_backup_runtime::backup_enabled(journal)
                        && normalize_global_flags(args).first().map(String::as_str)
                            != Some("restore") =>
                {
                    run_cli_with(args, journal, &placeholder, recorder, executable)
                }
                Err(error) => format_resolution_error(args, journal, &clock, recorder, &error),
            }
        }
    }
}

fn format_resolution_error(
    args: &[String],
    journal: &Path,
    clock: &dyn Clock,
    recorder: &dyn RestoreRecorder,
    error: &ClosedToolError,
) -> CliRun {
    let reason = error.to_string();
    let detail = error.detail();
    let args = normalize_global_flags(args);
    match args.first().map(String::as_str) {
        Some("prune") => runtime_error(copy::strings(
            match error {
                ClosedToolError::ResticUnavailable { .. } => {
                    "journal.cli.backup.prune.detail.failure.restic.unavailable"
                }
                ClosedToolError::RcloneUnavailable { .. } => {
                    "journal.cli.backup.prune.detail.failure.rclone.unavailable"
                }
            },
            [("detail", detail)],
        )),
        Some("restore") => {
            let json_output = restore_options(&args[1..]).expect("classified restore options");
            restore_result(
                publish_restore_outcome(
                    journal,
                    clock,
                    recorder,
                    RestoreDraft {
                        status: "error".into(),
                        reason_code: Some(reason),
                        integrity_ok: false,
                        resumable: false,
                        files_expected: None,
                        files_restored: None,
                        bytes_expected: None,
                        bytes_restored: None,
                        error_text: Some(detail.to_owned()),
                        untold: None,
                    },
                ),
                json_output,
            )
        }
        Some("recovery-key") => recovery_key_rotate_result(RotationResult {
            status: "error".into(),
            reason_code: Some(reason),
            recovery_key: None,
            recovery_key_display: None,
            error_text: Some(detail.to_owned()),
            keys: KeysLeft::untouched(journal),
        }),
        Some("offload") => match args.get(1).map(String::as_str) {
            Some("restore") => offload_restore_result(
                OffloadRestoreResult {
                    status: "error".into(),
                    reason: Some(reason),
                    scope: "day".into(),
                    day: None,
                    segments_selected: 0,
                    segments_restored: 0,
                    files_expected: 0,
                    files_restored: 0,
                    bytes_expected: 0,
                    bytes_restored: 0,
                    reason_detail: Some(detail.to_owned()),
                    files_unreadable: 0,
                    error_text: None,
                    details: vec![],
                },
                false,
            ),
            _ => runtime_error(format!("{reason} detail={detail}")),
        },
        _ => runtime_error(format!("{reason} detail={detail}")),
    }
}

fn is_bare_backup_run(args: &[String]) -> bool {
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return false;
    }
    matches!(args.split_first(), Some((command, rest)) if command == "run" && no_positionals(rest))
}

/// Keep in sync with the `run_cli_with` match below. `Some(append_only)` means
/// this argv reaches an operational restic/rclone verb and must resolve pinned
/// tools first.
fn classify_tool_resolution(args: &[String]) -> Option<bool> {
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return None;
    }
    let (command, rest) = args.split_first()?;
    match command.as_str() {
        "prune" if no_positionals(rest) => Some(false),
        "restore" => restore_options(rest).map(|_| false),
        "recovery-key" => {
            let (options, positionals) = split_terminator(rest);
            match options {
                [subcommand] if subcommand == "rotate" && positionals.is_empty() => Some(false),
                _ => None,
            }
        }
        "off" => None,
        "offload" => {
            let (subcommand, _options) = rest.split_first()?;
            match subcommand.as_str() {
                "run" => None,
                // The owning interim restore path is read-only and launches no helper.
                "restore" => None,
                _ => None,
            }
        }
        _ => None,
    }
}

struct ProductionClock;

impl Clock for ProductionClock {
    fn now_unix(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| i64::try_from(duration.as_secs()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }

    fn iso_week(&self) -> u8 {
        jiff::tz::Offset::UTC
            .to_datetime(jiff::Timestamp::now())
            .date()
            .iso_week_date()
            .week()
            .unsigned_abs()
    }
}

fn annotate_last_backup(view: &mut Map<String, Value>) {
    let Some(last_backup) = view.get_mut("last_backup").and_then(Value::as_object_mut) else {
        return;
    };
    let Some(detail_str) = last_backup
        .get("detail")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    last_backup.insert(
        "detail_line".into(),
        Value::String(format!("detail={detail_str}")),
    );
}

fn run_cli_with(
    args: &[String],
    journal: &Path,
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
    executable: &Path,
) -> CliRun {
    let args = normalize_global_flags(args);
    if has_help(&args) {
        return success(usage_for_scope(&args));
    }
    let Some((command, rest)) = args.split_first() else {
        return missing_command_error(
            "journal.cli.backup.help.root",
            "journal.cli.backup.usage.missing.root",
        );
    };
    match command.as_str() {
        "status" if no_positionals(rest) => {
            let read = status_view(journal)
                .and_then(|view| Ok((view, way_out::for_status(journal, executable)?)));
            let mut run = render_json(read.map_err(backup_error).map(|(mut view, next)| {
                annotate_last_backup(&mut view);
                view.insert("next".into(), next);
                // The configured `schedule` is a default nothing runs; report what the
                // scheduler will actually do, as the owner's server status does.
                view.insert(
                    "schedule".into(),
                    solstone_core_backup_runtime::effective_backup_schedule(journal),
                );
                Value::Object(view)
            }));
            if run.exit_code != 0 {
                run.stderr += &way_out::unread();
            }
            run
        }
        "destination" => destination_command(rest, journal, services, executable),
        "recovery-key" => recovery_key_command(rest, journal, services),
        "enable" if no_positionals(rest) => enable(journal, services, executable, false),
        "enable" if matches!(rest, [flag] if flag == USE_EXISTING_BACKUP) => {
            enable(journal, services, executable, true)
        }
        "pause" if no_positionals(rest) => pause_command(journal, services, true),
        "resume" if no_positionals(rest) => pause_command(journal, services, false),
        "prune" if no_positionals(rest) => backup_prune(journal, services),
        "offload" => offload_command(rest, journal, services),
        "off" => off_command(rest, journal, services),
        "restore" => restore_command(rest, journal, services, recorder),
        _ => usage_error(&args.join(" ")),
    }
}

fn normalize_global_flags(args: &[String]) -> Vec<String> {
    let mut options = true;
    let mut normalized = Vec::new();
    for argument in args {
        if options && argument == "--" {
            options = false;
            normalized.push(argument.clone());
        } else if options && matches!(argument.as_str(), "-v" | "--verbose" | "-d" | "--debug") {
        } else {
            normalized.push(argument.clone());
        }
    }
    normalized
}

fn split_terminator(args: &[String]) -> (&[String], &[String]) {
    match args.iter().position(|argument| argument == "--") {
        Some(index) => (&args[..index], &args[index + 1..]),
        None => (args, &[]),
    }
}

fn no_positionals(args: &[String]) -> bool {
    let (options, positionals) = split_terminator(args);
    options.is_empty() && positionals.is_empty()
}

fn has_help(args: &[String]) -> bool {
    let (options, _) = split_terminator(args);
    options
        .iter()
        .any(|argument| matches!(argument.as_str(), "-h" | "--help"))
}

fn usage_for_scope(args: &[String]) -> String {
    match args.first().map(String::as_str) {
        Some("destination") => format!("{}\n", copy::text("journal.cli.backup.help.destination")),
        Some("offload") => format!("{}\n", copy::text("journal.cli.backup.help.offload")),
        Some("recovery-key") => format!("{}\n", copy::text("journal.cli.backup.help.recovery.key")),
        _ => format!("{}\n", copy::text("journal.cli.backup.help.root")),
    }
}

fn destination_command(
    args: &[String],
    journal: &Path,
    services: &BackupServices<'_>,
    executable: &Path,
) -> CliRun {
    if args.is_empty() {
        return missing_command_error(
            "journal.cli.backup.help.destination",
            "journal.cli.backup.usage.missing.destination",
        );
    }
    let (options, positionals) = split_terminator(args);
    if !positionals.is_empty() {
        return destination_usage_error(&args.join(" "));
    }
    match options {
        [command] if command == "show" => match status_view(journal) {
            Ok(view) => render_json(Ok::<_, String>(
                view.get("destination")
                    .cloned()
                    .expect("status has destination"),
            )),
            Err(error) => runtime_error(backup_error(error)),
        },
        [command] if command == "set-hosted" => set_hosted(journal),
        [command, flags @ ..] if command == "set" => match edit_confirmations(flags) {
            Some(confirmed) => destination_set(journal, services, executable, confirmed),
            None => destination_usage_error(&args.join(" ")),
        },
        _ => destination_usage_error(&args.join(" ")),
    }
}

/// The flags of `destination set`, each at most once, in either order.
fn edit_confirmations(flags: &[String]) -> Option<EditConfirmations> {
    let mut confirmed = EditConfirmations::default();
    for flag in flags {
        let said = match flag.as_str() {
            CONFIRM_NEW_REPOSITORY => &mut confirmed.new_repository,
            USE_EXISTING_BACKUP => &mut confirmed.existing_backup,
            _ => return None,
        };
        if std::mem::replace(said, true) {
            return None;
        }
    }
    Some(confirmed)
}

fn recovery_key_command(args: &[String], journal: &Path, services: &BackupServices<'_>) -> CliRun {
    if args.is_empty() {
        return missing_command_error(
            "journal.cli.backup.help.recovery.key",
            "journal.cli.backup.usage.missing.recovery.key",
        );
    }
    let (options, positionals) = split_terminator(args);
    if !positionals.is_empty() {
        return recovery_key_usage_error(&args.join(" "));
    }
    match options {
        [command] if command == "show" => recovery_key_show(journal),
        [command] if command == "rotate" => recovery_key_rotate(journal, services),
        _ => recovery_key_usage_error(&args.join(" ")),
    }
}

fn off_command(args: &[String], journal: &Path, services: &BackupServices<'_>) -> CliRun {
    let (options, positionals) = split_terminator(args);
    let Some(confirmed) = off_options(options).filter(|_| positionals.is_empty()) else {
        return usage_error(&format!("off {}", args.join(" ")));
    };
    turn_off(confirmed.0, journal, services)
}

fn enable(
    journal: &Path,
    services: &BackupServices<'_>,
    executable: &Path,
    use_existing_backup: bool,
) -> CliRun {
    let entered = if io::stdin().is_terminal() {
        String::new()
    } else {
        let mut input = String::new();
        if let Err(error) = io::stdin().lock().read_to_string(&mut input) {
            return runtime_error(error.to_string());
        }
        input.trim().to_owned()
    };
    enable_with(
        journal,
        services,
        &entered,
        || resolve_restic_member(executable).map_err(tool_error),
        |destination, daily_key, recovery_key, restic_path| {
            init_own_repository(
                journal,
                services.runner,
                destination,
                daily_key,
                recovery_key,
                restic_path,
                use_existing_backup,
            )
            .map(drop)
        },
    )
}

fn enable_with(
    journal: &Path,
    services: &BackupServices<'_>,
    entered: &str,
    ensure: impl FnOnce() -> Result<std::path::PathBuf, String>,
    init: impl FnOnce(&Destination, &str, &str, &Path) -> Result<(), OwnSetupRefusal>,
) -> CliRun {
    let destination = match get_destination(journal) {
        Ok(Some(destination)) => destination,
        Ok(None) => {
            return runtime_error(copy::text("journal.cli.backup.enable.destination.required"));
        }
        Err(error) => return runtime_error(backup_error(error)),
    };
    let config = match get_backup_config(journal) {
        Ok(config) => config,
        Err(error) => return runtime_error(backup_error(error)),
    };
    let daily = config.get("daily_key").and_then(Value::as_str);
    let recovery = config.get("recovery_key").and_then(Value::as_str);
    let confirmed = config.get("confirmed_recovery_key") == Some(&Value::Bool(true));

    if confirmed || (daily.is_some() && recovery.is_none()) {
        if daily.is_none()
            && let Err(error) = solstone_core_backup::prepare_daily_key(journal)
        {
            return runtime_error(backup_error(error));
        }
        let keys = match get_keys(journal) {
            Ok(keys) => keys,
            Err(error) => return runtime_error(backup_error(error)),
        };
        let restic_path = match ensure() {
            Ok(path) => path,
            Err(error) => return runtime_error(error),
        };
        if let Some(keys) = keys {
            if let Err(error) = init(
                &destination,
                &keys.daily_key,
                &keys.recovery_key,
                &restic_path,
            ) {
                return init_error(error);
            }
        } else {
            let Some(daily) = daily else {
                return runtime_error(copy::text("journal.cli.backup.enable.repository.missing"));
            };
            let status = match validate_destination(
                services.runner,
                &destination,
                daily,
                &restic_path,
                Some(LOOK_LIMIT),
            ) {
                Ok(status) => status,
                Err(error) => return runtime_error(backup_error(error)),
            };
            // Deliberately tests only repo_exists: locked/auth_failed still enable daily-only backup.
            if !status.repo_exists {
                return runtime_error(copy::text("journal.cli.backup.enable.repository.missing"));
            }
        }
        return match set_enabled(journal, true) {
            Ok(()) => success(format!(
                "{}\n",
                copy::text("journal.cli.backup.enable.complete")
            )),
            Err(error) => runtime_error(backup_error(error)),
        };
    }

    let keys = match generate_and_store_keys(journal) {
        Ok(keys) => keys,
        Err(error) => return runtime_error(backup_error(error)),
    };
    if entered.is_empty() {
        let display = match format_recovery_key_display(&keys.recovery_key) {
            Ok(display) => display,
            Err(error) => return runtime_error(backup_error(error)),
        };
        keep_when_shown(journal);
        return success(format!(
            "{}\n",
            copy::display(
                "journal.cli.backup.enable.confirm.key",
                [("key_grid", &(recovery_key_grid(&display)))]
            )
        ));
    }
    if !confirm_recovery_key(entered, &keys.recovery_key) {
        return runtime_error(copy::text("journal.cli.backup.enable.key.mismatch"));
    }
    if let Err(error) = set_recovery_key_confirmed(journal, true) {
        return runtime_error(backup_error(error));
    }
    let restic_path = match ensure() {
        Ok(path) => path,
        Err(error) => return runtime_error(error),
    };
    if let Err(error) = init(
        &destination,
        &keys.daily_key,
        &keys.recovery_key,
        &restic_path,
    ) {
        return init_error(error);
    }
    if let Err(error) = set_enabled(journal, true) {
        return runtime_error(backup_error(error));
    }
    let display = match format_recovery_key_display(&keys.recovery_key) {
        Ok(display) => display,
        Err(error) => return runtime_error(backup_error(error)),
    };
    keep_when_shown(journal);
    success(copy::display(
        "journal.cli.backup.enable.complete.key",
        [("key_grid", &(recovery_key_grid(&display)))],
    ))
}

fn init_error(refusal: OwnSetupRefusal) -> CliRun {
    use solstone_core_backup_runtime::repo::RepoError;
    let text = |id| runtime_error(copy::text(id));
    let said = refusal.error_text().map(str::to_owned);
    let explained = |id| runtime_error(with_help(copy::text(id), said.as_deref()));
    match refusal.reason_code() {
        // The words are the whole cause, and the step is in them.
        "existing_backup" => return runtime_error(existing_backup_for_enable()),
        "repository_key_refused" => {
            return text("journal.cli.backup.enable.refused.repository.key.refused");
        }
        "setup_cut_short" => return text("journal.cli.backup.enable.refused.setup.cut.short"),
        "bucket_not_found" => {
            return explained("journal.cli.backup.enable.refused.bucket.not.found");
        }
        "locked" => return explained("journal.cli.backup.enable.refused.locked"),
        "timeout" => return explained("journal.cli.backup.enable.refused.timeout"),
        "credentials_refused" => return explained("journal.cli.backup.enable.refused.auth.failed"),
        "access" => return explained("journal.cli.backup.enable.refused.access"),
        _ => {}
    }
    match refusal {
        OwnSetupRefusal::Found(_) | OwnSetupRefusal::Failed(RepoError::Unusable(_)) => {
            explained("journal.cli.backup.enable.refused.other")
        }
        OwnSetupRefusal::Failed(RepoError::Key(error)) => runtime_error(with_help(
            copy::display(
                "journal.cli.backup.init.code",
                [("returncode", &error.returncode)],
            ),
            error.error_text.as_deref(),
        )),
        OwnSetupRefusal::Failed(RepoError::Backup(error)) => runtime_error(backup_error(error)),
        #[cfg(target_os = "ios")]
        OwnSetupRefusal::Failed(RepoError::Callable(_)) => text("journal.cli.backup.init.retained"),
        OwnSetupRefusal::Failed(_) => explained("journal.cli.backup.init.failed"),
    }
}

/// What a backup already in the owner's storage means, and how to go on from it
/// while backup is off.
fn existing_backup_for_enable() -> String {
    format!(
        "{} {}",
        copy::text("journal.cli.backup.existing.lead"),
        copy::text("journal.cli.backup.existing.enable")
    )
}

fn destination_set(
    journal: &Path,
    services: &BackupServices<'_>,
    executable: &Path,
    confirmed: EditConfirmations,
) -> CliRun {
    let payload = match read_stdin_json() {
        Ok(payload) => payload,
        Err(message) => return runtime_error(message),
    };
    destination_set_with(journal, services, &payload, confirmed, || {
        resolve_restic_member(executable).map_err(tool_error)
    })
}

#[cfg(test)]
fn destination_set_from_payload(
    journal: &Path,
    services: &BackupServices<'_>,
    payload: &Map<String, Value>,
    ensure: impl FnOnce() -> Result<std::path::PathBuf, String>,
) -> CliRun {
    destination_set_with(
        journal,
        services,
        payload,
        EditConfirmations::default(),
        ensure,
    )
}

fn destination_set_with(
    journal: &Path,
    services: &BackupServices<'_>,
    payload: &Map<String, Value>,
    confirmed: EditConfirmations,
    ensure: impl FnOnce() -> Result<std::path::PathBuf, String>,
) -> CliRun {
    let destination = match destination_from_payload(payload) {
        Ok(destination) => destination,
        Err(message) => return runtime_error(message),
    };
    if !solstone_core_backup::repository_names_backend(&destination) {
        return runtime_error(copy::display(
            "journal.cli.backup.destination.backend.prefix",
            [
                ("backend", &destination.backend),
                (
                    "example",
                    &(if destination.backend == "b2" {
                        "b2:your-bucket:journal"
                    } else {
                        "s3:s3.amazonaws.com/your-bucket"
                    }),
                ),
            ],
        ));
    }
    // With backup on, this is an edit: checked before anything is saved.
    if let Ok(config) = get_backup_config(journal)
        && solstone_core_backup::destination_in_use(&config)
    {
        return destination_edit(journal, services, &destination, &config, confirmed, ensure);
    }
    let save = || solstone_core_backup::set_first_destination(journal, &destination);
    // Nothing was learned against it, so it is saved and the reason given.
    let unchecked = |error: String| {
        runtime_error(match save() {
            Ok(true) => copy::strings(
                "journal.cli.backup.destination.saved.unchecked",
                [("error", &error)],
            ),
            Ok(false) => copy::strings(
                "journal.cli.backup.destination.concurrent",
                [("error", &error)],
            ),
            Err(error) => backup_error(error),
        })
    };
    let backup = match get_keys(journal).and_then(|_| get_backup_config(journal)) {
        Ok(backup) => backup,
        Err(error) => return unchecked(backup_error(error)),
    };
    let keys = OwnKeys {
        daily: backup.get("daily_key").and_then(Value::as_str),
        recovery: backup.get("recovery_key").and_then(Value::as_str),
    };
    let restic_path = match ensure() {
        Ok(path) => path,
        Err(error) => return unchecked(error),
    };
    let status = match own_repository(services.runner, &destination, keys, &restic_path) {
        Ok(found) => found.status(),
        Err(error) => return unchecked(backup_error(error)),
    };
    let saved = destination_usable(status.reason_code);
    if saved {
        match save() {
            Ok(true) => {}
            // Turned on from the page while this was being checked, so it's an edit.
            Ok(false) => {
                return match get_backup_config(journal) {
                    Ok(now) => {
                        destination_edit(journal, services, &destination, &now, confirmed, || {
                            Ok(restic_path)
                        })
                    }
                    Err(error) => runtime_error(backup_error(error)),
                };
            }
            Err(error) => return runtime_error(backup_error(error)),
        }
    }
    let message = if status.reason_code == "existing_backup" {
        existing_backup_for_enable()
    } else {
        status.message()
    };
    let mut output = render_json(Ok::<_, String>(json!({
        "saved": saved,
        "reachable": status.reachable,
        "repo_exists": status.repo_exists,
        "reason_code": status.reason_code,
        "message": message,
        // An empty place reads as an error to the tool, and is what was wanted.
        "error_text": status.error_text.filter(|_| !saved),
    })));
    if !saved {
        output.exit_code = 1;
    }
    output
}

fn destination_edit(
    journal: &Path,
    services: &BackupServices<'_>,
    destination: &Destination,
    config: &Map<String, Value>,
    confirmed: EditConfirmations,
    ensure: impl FnOnce() -> Result<std::path::PathBuf, String>,
) -> CliRun {
    if config.get("mode").and_then(Value::as_str) != Some("byo") {
        return runtime_error(hosted_destination_message());
    }
    let change = get_destination(journal)
        .ok()
        .flatten()
        .map(|current| solstone_core_backup_runtime::destination_change(&current, destination));
    if change == Some(DestinationChange::Repository) && !confirmed.new_repository {
        return runtime_error(new_repository_warning(journal, config));
    }
    let restic_path = match ensure() {
        Ok(path) => path,
        Err(error) => return runtime_error(error),
    };
    match edit_destination(
        services.runner,
        journal,
        destination,
        &restic_path,
        confirmed,
    ) {
        Ok((change, status)) => render_json(Ok::<_, String>(json!({
            "saved": true,
            "change": change.as_str(),
            "reachable": status.reachable,
            "repo_exists": status.repo_exists,
            "reason_code": status.reason_code,
            "message": status.message(),
        }))),
        Err(DestinationEditRefusal::NeedsConfirmation) => {
            runtime_error(new_repository_warning(journal, config))
        }
        Err(DestinationEditRefusal::Unusable(status)) => {
            let line = destination_reason_text(status.reason_code);
            // The words are the whole cause, and the step is in them.
            runtime_error(match status.reason_code {
                "repository_key_refused" | "existing_backup" => line,
                _ => with_help(line, status.error_text.as_deref()),
            })
        }
        Err(DestinationEditRefusal::SetupFailed {
            reason: "setup_cut_short",
            ..
        }) => runtime_error(copy::text(
            "journal.cli.backup.destination.refused.setup.cut.short",
        )),
        Err(DestinationEditRefusal::SetupFailed { reason, error_text }) => {
            let line = match reason {
                "credentials_refused" | "access" | "bucket_not_found" | "locked" | "timeout" => {
                    destination_reason_text(reason)
                }
                _ => copy::display(
                    "journal.cli.backup.destination.setup.failed",
                    [("reason", &reason)],
                ),
            };
            runtime_error(with_help(line, error_text.as_deref()))
        }
        Err(DestinationEditRefusal::Unchanged) => runtime_error(window::text(
            copy::cli_locale(),
            "journal.window.backup.copy.destination.edit.refusals.destination.unchanged",
        )),
        Err(DestinationEditRefusal::NotEditable) => runtime_error(hosted_destination_message()),
        Err(DestinationEditRefusal::Config(error)) => runtime_error(backup_error(error)),
    }
}

fn hosted_destination_message() -> String {
    copy::text("journal.cli.backup.destination.hosted")
}

fn destination_reason_text(reason: &str) -> String {
    match reason {
        "credentials_refused" => copy::text("journal.cli.backup.destination.refused.auth.failed"),
        "access" => copy::text("journal.cli.backup.destination.refused.access"),
        "backup_key_refused" => {
            copy::text("journal.cli.backup.destination.refused.backup.key.refused")
        }
        "bucket_not_found" => copy::text("journal.cli.backup.destination.refused.bucket.not.found"),
        "repository_key_refused" => {
            copy::text("journal.cli.backup.destination.refused.repository.key.refused")
        }
        "existing_backup" => format!(
            "{} {}",
            copy::text("journal.cli.backup.existing.lead"),
            copy::text("journal.cli.backup.existing.switch")
        ),
        "repo_missing" => copy::text("journal.cli.backup.destination.refused.repo.missing"),
        "locked" => copy::text("journal.cli.backup.destination.refused.locked"),
        "timeout" => copy::text("journal.cli.backup.destination.refused.timeout"),
        _ => copy::text("journal.cli.backup.destination.refused.other"),
    }
}

fn format_display_day(day: &str) -> String {
    solstone_core_time::parse_day(day)
        .map(|date| date.to_string())
        .unwrap_or_else(|| day.to_owned())
}

fn render_storage_notice(place: &str, dates: Vec<&str>) -> String {
    let mut unique = Vec::new();
    for day in dates {
        if !unique.contains(&day) {
            unique.push(day);
        }
    }
    if unique.len() <= 3 {
        let shown = unique
            .into_iter()
            .map(format_display_day)
            .collect::<Vec<_>>()
            .join(", ");
        let key = if place == "elsewhere" {
            "journal.cli.backup.offload.restore.storage.elsewhere"
        } else {
            "journal.cli.backup.offload.restore.storage.unknown"
        };
        return copy::render(key, &[("dates", copy::Value::String(&shown))]);
    }
    let key = if place == "elsewhere" {
        "journal.cli.backup.offload.restore.storage.elsewhere.days"
    } else {
        "journal.cli.backup.offload.restore.storage.unknown.days"
    };
    let count = unique.len();
    copy::render(
        key,
        &[
            (
                "days_quantity",
                copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
            ),
            ("days", copy::Value::String(&count.to_string())),
        ],
    )
}

fn storage_notices(value: &Value) -> String {
    let mut text = String::new();

    if let Some(days) = value["days"].as_array() {
        for place in ["elsewhere", "unknown"] {
            let dates = days
                .iter()
                .filter(|day| {
                    day["recording_storage"]
                        .as_array()
                        .is_some_and(|locations| locations.iter().any(|v| v == place))
                })
                .filter_map(|day| day["day"].as_str())
                .collect::<Vec<_>>();
            if !dates.is_empty() {
                text.push(' ');
                text.push_str(&render_storage_notice(place, dates));
            }
        }
    }

    text
}

/// The different-repository warning, with the days kept only in the current
/// backup when media offload is on (the same totals turn off & delete shows).
fn new_repository_warning(journal: &Path, config: &Map<String, Value>) -> String {
    let mut text = copy::text("journal.cli.backup.destination.switch.lead");
    // Days offloaded earlier stay only in that backup even after offload is
    // turned off, so the count is read whenever offload has ever run.
    let listed = solstone_core_offload::ledger::earlier_offload(journal).is_some();
    if listed || solstone_core_offload::teardown::offload_recorded(config) {
        // A list that was lost reads as one with nothing in it.
        let known = listed || !solstone_core_backup::offload_marked(config);
        let status = known
            .then(|| build_checked_offload_status(journal).ok())
            .flatten();
        let notices = status
            .as_ref()
            .map(|s| storage_notices(&s.value))
            .unwrap_or_default();
        text.push_str(&notices);
        let totals = status.and_then(|status| {
            let backup_only = status.value.get("backup_only")?.clone();
            (backup_only.get("degraded") == Some(&Value::Bool(false))).then_some(())?;
            Some((
                backup_only.get("total_days")?.as_u64()?,
                backup_only.get("total_bytes")?.as_u64()?,
            ))
        });
        let caution = match totals {
            Some(_) if !notices.is_empty() => None,
            Some((0, 0)) => None,
            Some((days, bytes)) => Some(window::render(
                copy::cli_locale(),
                "journal.window.backup.consent.destination.backup.only.days",
                &[
                    (
                        "days_quantity",
                        window::Value::Cardinal(i64::try_from(days).unwrap_or(i64::MAX)),
                    ),
                    ("days", window::Value::String(&days.to_string())),
                    ("backup_size", window::Value::String(&human_bytes(bytes))),
                ],
            )),
            None => Some(window::text(
                copy::cli_locale(),
                "journal.window.backup.copy.destination.edit.confirm.days.unavailable",
            )),
        };
        if let Some(caution) = caution {
            text.push(' ');
            text.push_str(&caution);
        }
    }
    text.push(' ');
    text.push_str(&copy::text("journal.cli.backup.destination.switch.confirm"));
    text
}

fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        copy::figure(copy::cli_locale(), &format!("{value:.1} {}", UNITS[unit]))
    }
}

fn pause_command(journal: &Path, services: &BackupServices<'_>, pause: bool) -> CliRun {
    let config = match get_backup_config(journal) {
        Ok(config) if config.get("enabled") == Some(&Value::Bool(true)) => config,
        Ok(_) if pause => {
            return runtime_error(copy::text("journal.cli.backup.pause.off"));
        }
        Ok(_) => return runtime_error(copy::text("journal.cli.backup.resume.not.paused")),
        Err(error) => return runtime_error(backup_error(error)),
    };
    match (pause, backup_paused_at(&config).is_some()) {
        (true, true) => return runtime_error(copy::text("journal.cli.backup.pause.already")),
        (false, false) => return runtime_error(copy::text("journal.cli.backup.resume.not.paused")),
        _ => {}
    }
    let paused_at = pause.then(|| services.clock.now_unix());
    if let Err(error) = set_backup_paused(journal, paused_at) {
        return runtime_error(backup_error(error));
    }
    if pause {
        // A pause ends a backup failure notice without a word.
        solstone_core_backup_runtime::owner_notice::observe(journal);
    }
    success(if pause {
        format!("{}\n", copy::text("journal.cli.backup.pause.complete"))
    } else {
        format!("{}\n", copy::text("journal.cli.backup.resume.complete"))
    })
}

fn destination_from_payload(payload: &Map<String, Value>) -> Result<Destination, String> {
    let field = |name: &'static str| {
        payload
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let repository =
        field("repository").ok_or_else(|| copy::text("journal.cli.backup.payload.repository"))?;
    let backend =
        field("backend").ok_or_else(|| copy::text("journal.cli.backup.payload.backend"))?;
    let required = match backend.as_str() {
        "s3" => ["access_key_id", "secret_access_key"].as_slice(),
        "b2" => ["account_id", "account_key"].as_slice(),
        _ => return Err(copy::text("journal.cli.backup.payload.unsupported")),
    };
    let credentials = payload
        .get("credentials")
        .and_then(Value::as_object)
        .ok_or_else(|| copy::text("journal.cli.backup.payload.credentials"))?;
    let credentials = required
        .iter()
        .map(|key| {
            credentials
                .get(*key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| ((*key).to_owned(), Value::String(value.to_owned())))
                .ok_or_else(|| {
                    copy::display("journal.cli.backup.payload.credential", [("key", &key)])
                })
        })
        .collect::<Result<Map<_, _>, _>>()?;
    Ok(Destination {
        repository,
        backend,
        credentials,
    })
}

fn restore_options(args: &[String]) -> Option<bool> {
    let (options, positionals) = split_terminator(args);
    if !positionals.is_empty() {
        return None;
    }
    match options {
        [] => Some(false),
        [option] if option == "--json" => Some(true),
        _ => None,
    }
}

#[cfg(target_os = "ios")]
fn restore_command(
    args: &[String],
    _: &Path,
    _: &BackupServices<'_>,
    _: &dyn RestoreRecorder,
) -> CliRun {
    if restore_options(args).is_none() {
        return usage_error(&format!("restore {}", args.join(" ")));
    }
    // An iPhone restores during its in-app setup, never from here.
    runtime_error(copy::text("journal.cli.backup.restore.already.set.up"))
}

#[cfg(not(target_os = "ios"))]
fn restore_command(
    args: &[String],
    journal: &Path,
    services: &BackupServices<'_>,
    recorder: &dyn RestoreRecorder,
) -> CliRun {
    let Some(json_output) = restore_options(args) else {
        return usage_error(&format!("restore {}", args.join(" ")));
    };
    let payload = match read_stdin_json() {
        Ok(payload) => payload,
        Err(message) => return runtime_error(message),
    };
    let mut came_back = false;
    let mut run = restore_from_payload(
        &payload,
        |destination, recovery_key| {
            let result = solstone_core_backup_runtime::restore::restore_during_setup(
                journal,
                services,
                recorder,
                destination,
                recovery_key,
            );
            came_back = matches!(result.status.as_str(), "ok" | "degraded");
            result
        },
        json_output,
    );
    if came_back && !json_output {
        run.stdout += &way_out::left_by_a_restore(journal);
    }
    run
}

#[cfg(not(target_os = "ios"))]
fn restore_from_payload(
    payload: &Map<String, Value>,
    restore: impl FnOnce(Destination, &str) -> RestoreOutcome,
    json_output: bool,
) -> CliRun {
    let destination = match destination_from_payload(payload) {
        Ok(destination) => destination,
        Err(message) => return runtime_error(message),
    };
    let recovery_key = payload
        .get("recovery_key")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let Some(recovery_key) = recovery_key else {
        return runtime_error(copy::text("journal.cli.backup.payload.recovery.key"));
    };
    restore_result(restore(destination, recovery_key), json_output)
}

fn restore_counter_text(result: &RestoreOutcome) -> String {
    let display =
        |value: Option<u64>| value.map_or_else(|| "unknown".to_owned(), |value| value.to_string());
    format!(
        "files_expected={}, files_restored={}, bytes_expected={}, bytes_restored={}",
        display(result.files_expected),
        display(result.files_restored),
        display(result.bytes_expected),
        display(result.bytes_restored),
    )
}

fn restore_json(result: &RestoreOutcome) -> Value {
    json!({
        "status": result.status,
        "reason_code": result.reason_code,
        "recording_failure": result.recording_failure,
        "integrity_ok": result.integrity_ok,
        "resumable": result.resumable,
        "files_expected": result.files_expected,
        "files_restored": result.files_restored,
        "bytes_expected": result.bytes_expected,
        "bytes_restored": result.bytes_restored,
        "error_text": result.error_text,
    })
}

/// The words for these are the whole cause, and the step is in them.
pub(crate) fn plain_restore_reason(reason: &str) -> bool {
    matches!(
        reason,
        RESTORE_REASON_JOURNAL_ALREADY_SET_UP
            | RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND
            | "missing_required_field"
            | "invalid_key"
            | "insufficient_free_space"
            | "journal_snapshot_not_found"
            | "no_hosted_backup"
            | "hosted_backup_expired"
            | "hosted_entitlement_inactive"
            | "restore_prepare_expired"
            | "expired"
            | "cancelled"
            | "restore_storage_needed"
    )
}

fn restore_result(result: RestoreOutcome, json_output: bool) -> CliRun {
    let plain = result
        .reason_code
        .as_deref()
        .is_none_or(plain_restore_reason);
    let error_text = result.error_text.clone();
    let mut output = restore_result_line(result, json_output);
    if !json_output && output.exit_code != 0 && !plain {
        let help = copy::text("journal.cli.backup.step.support");
        for line in error_text.into_iter().chain([help]) {
            output.stderr.push_str(&line);
            output.stderr.push('\n');
        }
    }
    output
}

fn restore_result_line(result: RestoreOutcome, json_output: bool) -> CliRun {
    if json_output {
        let mut output = render_json(Ok::<_, String>(restore_json(&result)));
        if result.status != "ok" {
            output.exit_code = 1;
        }
        return output;
    }
    let counters = restore_counter_text(&result);
    let reason = result.reason_code.as_deref();
    match result.status.as_str() {
        "ok" => success(format!(
            "{}\n",
            copy::display(
                "journal.cli.backup.restore.complete",
                [
                    ("counters", &counters),
                    ("integrity", &(python_bool(result.integrity_ok))),
                    ("resumable", &(python_bool(result.resumable)))
                ]
            )
        )),
        "degraded" => runtime_error(match reason {
            Some("integrity_unverified") => copy::display(
                "journal.cli.backup.restore.degraded.integrity.unverified",
                [
                    ("counters", &counters),
                    ("code", &(reason.unwrap_or("unknown"))),
                ],
            ),
            Some("integrity_failed") => copy::display(
                "journal.cli.backup.restore.degraded.integrity.failed",
                [
                    ("counters", &counters),
                    ("code", &(reason.unwrap_or("unknown"))),
                ],
            ),
            Some("restore_summary_missing") => copy::display(
                "journal.cli.backup.restore.degraded.restore.summary.missing",
                [
                    ("counters", &counters),
                    ("code", &(reason.unwrap_or("unknown"))),
                ],
            ),
            _ => copy::display(
                "journal.cli.backup.restore.degraded.other",
                [
                    ("counters", &counters),
                    ("code", &(reason.unwrap_or("unknown"))),
                ],
            ),
        }),
        _ if reason == Some(RESTORE_REASON_RESTORE_RECORD_FAILED)
            && result.recording_failure.as_deref()
                == Some(RESTORE_REASON_RESTORE_RECORD_FAILED) =>
        {
            runtime_error(copy::display(
                "journal.cli.backup.restore.unrecorded",
                [("counters", &counters)],
            ))
        }
        // Nothing started, so there is nothing to count.
        _ if reason == Some(RESTORE_REASON_JOURNAL_ALREADY_SET_UP) => {
            runtime_error(copy::text("journal.cli.backup.restore.already.set.up"))
        }
        _ if reason == Some(RESTORE_REASON_BEGUN_BACKUP_NOT_FOUND) => runtime_error(copy::text(
            "journal.cli.backup.restore.begun.backup.not.found",
        )),
        _ => match (reason, result.recording_failure.as_deref()) {
            (Some(reason), Some(recording_failure)) => runtime_error(format!(
                "{} {}",
                restore_failure(reason, RestoreFailure::Failed, &counters),
                restore_failure(recording_failure, RestoreFailure::Recording, &counters)
            )),
            (Some(reason), None) => {
                runtime_error(restore_failure(reason, RestoreFailure::Failed, &counters))
            }
            (None, Some(recording_failure)) => runtime_error(format!(
                "{} {}",
                copy::display(
                    "journal.cli.backup.restore.failed.counters",
                    [("counters", &counters)]
                ),
                restore_failure(recording_failure, RestoreFailure::Recording, &counters)
            )),
            (None, None) => runtime_error(copy::display(
                "journal.cli.backup.restore.failed.counters",
                [("counters", &counters)],
            )),
        },
    }
}

fn offload_command(args: &[String], journal: &Path, services: &BackupServices<'_>) -> CliRun {
    let Some((command, options)) = args.split_first() else {
        return missing_command_error(
            "journal.cli.backup.help.offload",
            "journal.cli.backup.usage.missing.offload",
        );
    };
    match command.as_str() {
        "status" => offload_status(options, journal),
        "run" => offload_run(options, journal, services),
        "restore" => offload_restore(options, journal, services),
        _ => offload_usage_error(&args.join(" ")),
    }
}

fn offload_status(args: &[String], journal: &Path) -> CliRun {
    let (options, positionals) = split_terminator(args);
    if !positionals.is_empty() || options.iter().any(|option| option != "--json") {
        return offload_usage_error(&args.join(" "));
    }
    let json = options.iter().any(|option| option == "--json");
    use solstone_core_offload::status::{OffloadStatusError, checked_offload_status};
    let mut value = match checked_offload_status(journal) {
        Ok(status) => status.value,
        Err(OffloadStatusError::Config(error)) => return runtime_error(backup_error(error)),
        Err(OffloadStatusError::Media(error)) => {
            return runtime_error(copy::text(match error {
                solstone_core_offload::measurement::MediaTotalOverflow::Bytes => {
                    "journal.cli.backup.offload.media.byte.overflow"
                }
                solstone_core_offload::measurement::MediaTotalOverflow::Files => {
                    "journal.cli.backup.offload.media.file.overflow"
                }
            }));
        }
        Err(OffloadStatusError::TotalOverflow) => {
            return runtime_error(copy::text("journal.cli.backup.offload.status.overflow"));
        }
    };
    let free_bytes = device_free_bytes(journal).ok();
    let total_bytes = device_total_bytes(journal).ok();
    value["device"] = json!({"free_bytes": free_bytes, "total_bytes": total_bytes});
    value["suggested_defaults"] = total_bytes
        .and_then(|total| suggest_offload_defaults(total).ok())
        .map(|defaults| json!({"budget_bytes":defaults.budget_bytes,"floor_bytes":defaults.floor_bytes}))
        .unwrap_or(Value::Null);
    if json {
        return render_json(Ok::<_, String>(value));
    }
    offload_status_line(&value)
        .map(|mut line| {
            let notices = storage_notices(&value);
            if !notices.is_empty() {
                line.push_str(notices.trim_start());
                line.push('\n');
            }
            success(line)
        })
        .unwrap_or_else(runtime_error)
}

fn offload_status_line(value: &Value) -> Result<String, String> {
    let field = |path: &[&str]| {
        path.iter()
            .try_fold(value, |current, field| current.get(*field))
            .ok_or_else(|| copy::text("journal.cli.backup.offload.status.invalid"))
    };
    let flag = |path: &[&str]| {
        field(path)?
            .as_bool()
            .ok_or_else(|| copy::text("journal.cli.backup.offload.status.invalid"))
    };
    let bytes = |path: &[&str]| -> Result<String, String> {
        let value = field(path)?;
        if value.is_null() {
            return Ok("unavailable".into());
        }
        value
            .as_u64()
            .map(|amount| amount.to_string())
            .ok_or_else(|| copy::text("journal.cli.backup.offload.status.invalid"))
    };
    let enabled = flag(&["offload", "enabled"])?;
    let raw_complete = flag(&["raw_media", "complete"])?;
    let backup_complete = flag(&["backup_only", "complete"])?;
    let degraded = flag(&["backup_only", "degraded"])?;
    let available = flag(&["proposed_release", "available"])?;
    let mut raw = bytes(&["raw_media", "total_bytes"])?;
    let mut backup_only = bytes(&["backup_only", "total_bytes"])?;
    let mut pending = bytes(&["pending_release", "total_bytes"])?;
    let known_raw = bytes(&["raw_media", "known_bytes"])?;
    let known_backup = bytes(&["backup_only", "known_bytes"])?;
    let proposed = bytes(&["proposed_release", "structural_bytes"])?;
    let mut eligible = bytes(&["proposed_release", "eligible_bytes"])?;
    let mut projected = bytes(&["proposed_release", "projected_local_bytes"])?;
    let free = bytes(&["device", "free_bytes"])?;
    let total = bytes(&["device", "total_bytes"])?;
    if !raw_complete {
        raw = "unavailable".into();
    }
    if !backup_complete {
        backup_only = "unavailable".into();
    }
    if !available {
        eligible = "unavailable".into();
        pending = "unavailable".into();
    }
    if !available || !raw_complete {
        projected = "unavailable".into();
    }
    Ok(format!(
        "{heading} enabled={} raw_media_bytes={raw} pending_release_bytes={pending} backup_only_bytes={backup_only} degraded={} raw_media_known_bytes={known_raw} raw_media_complete={} backup_only_known_bytes={known_backup} backup_only_complete={} proposed_bytes={proposed} eligible_bytes={eligible} projected_local_bytes={projected} device_free_bytes={free} device_total_bytes={total}\n",
        python_bool(enabled),
        python_bool(degraded),
        python_bool(raw_complete),
        python_bool(backup_complete),
        heading = copy::text("journal.cli.backup.offload.status.heading")
    ))
}

fn python_bool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

fn offload_run(args: &[String], _journal: &Path, _services: &BackupServices<'_>) -> CliRun {
    let (options, positionals) = split_terminator(args);
    if !positionals.is_empty() || options.iter().any(|option| option != "--dry-run") {
        return offload_usage_error(&args.join(" "));
    }
    let dry_run = options.iter().any(|option| option == "--dry-run");
    CliRun {
        stdout: format!(
            "offload_status=held reason={}\n",
            if dry_run {
                "dry_run_unavailable"
            } else {
                "owned_operation_required"
            }
        ),
        stderr: if dry_run {
            format!(
                "{}\n",
                copy::text("journal.cli.backup.offload.preview.held")
            )
        } else {
            format!(
                "{}\n",
                copy::text("journal.cli.backup.offload.use.installed")
            )
        },
        exit_code: 1,
    }
}

fn offload_restore(args: &[String], journal: &Path, services: &BackupServices<'_>) -> CliRun {
    let (options, positionals) = split_terminator(args);
    let mut json_output = false;
    let mut all = false;
    let mut day = None;
    for argument in options {
        match argument.as_str() {
            "--json" => json_output = true,
            "--all" => all = true,
            option if option.starts_with('-') => return offload_usage_error(&args.join(" ")),
            _ if day.is_none() => day = Some(argument.as_str()),
            _ => return offload_usage_error(&args.join(" ")),
        }
    }
    for argument in positionals {
        if day.replace(argument.as_str()).is_some() {
            return offload_usage_error(&args.join(" "));
        }
    }
    if all && day.is_some() {
        return runtime_error(copy::text("journal.cli.backup.offload.restore.day.or.all"));
    }
    let result = if all {
        restore_all_offload(journal, services)
    } else {
        let Some(day) = day else {
            return runtime_error(copy::text(
                "journal.cli.backup.offload.restore.day.required",
            ));
        };
        if !valid_day(day) {
            return runtime_error(copy::text("journal.cli.backup.offload.restore.day.invalid"));
        }
        restore_offload_day(journal, services, day)
    };
    offload_restore_result(result, json_output)
}

fn valid_day(day: &str) -> bool {
    solstone_core_time::parse_day(day).is_some()
}

fn offload_restore_result(result: OffloadRestoreResult, json_output: bool) -> CliRun {
    let mut output = if json_output {
        render_json(Ok::<_, String>(offload_restore_json(&result)))
    } else {
        success(format!(
            "{heading} status={} reason={}{} segments_restored={} files_restored={} bytes_restored={}\n",
            result.status,
            result
                .reason
                .as_deref()
                .map(|reason| offload_restore_failure_reason(reason, result.files_unreadable))
                .unwrap_or_else(|| "None".to_owned()),
            result
                .reason_detail
                .as_deref()
                .map(|detail| format!(" detail={detail}"))
                .unwrap_or_default(),
            result.segments_restored,
            result.files_restored,
            result.bytes_restored,
            heading = copy::text("journal.cli.backup.offload.restore.heading")
        ))
    };
    if !json_output {
        for line in what_a_restore_adds(&result) {
            output.stdout.push_str(&line);
            output.stdout.push('\n');
        }
    }
    if matches!(result.status.as_str(), "refused" | "degraded" | "error") {
        output.exit_code = 1;
    }
    output
}

/// How many files it couldn't read, unless its reason said so already. Then what
/// the backup tool said, and what to do.
fn what_a_restore_adds(result: &OffloadRestoreResult) -> Vec<String> {
    let count = result.files_unreadable;
    let reason = result.reason.as_deref();
    let said_so = matches!(
        reason,
        Some("file_unreadable" | "legacy_read_failed" | "legacy_verification_failed")
    );
    let mut lines = Vec::new();
    for (why, place) in [
        ("repository_mismatch", "elsewhere"),
        ("archive_unbound", "unknown"),
    ] {
        let dates = result
            .details
            .iter()
            .filter(|d| {
                d.reason.as_deref() == Some(why)
                    || (why == "repository_mismatch" && d.skipped_elsewhere)
            })
            .map(|d| d.day.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        if !dates.is_empty() {
            lines.push(render_storage_notice(place, dates.into_iter().collect()));
        }
    }
    if count > 0 && !said_so {
        lines.push(files_unreadable(count));
    }
    lines.extend(result.error_text.clone());
    if count > 0 {
        lines.push(copy::text(
            "journal.cli.backup.offload.restore.step.unreadable",
        ));
    } else if let Some(step) = reason.and_then(restore_step) {
        lines.push(way_out::restore_step_text(step));
    }
    if !lines.is_empty() {
        lines.push(copy::text("journal.cli.backup.step.support"));
    }
    lines
}

fn files_unreadable(count: u64) -> String {
    copy::render(
        "journal.cli.backup.offload.restore.reason.file.unreadable",
        &[
            (
                "quantity",
                copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
            ),
            ("count", copy::Value::String(&count.to_string())),
        ],
    )
}

fn offload_restore_json(result: &OffloadRestoreResult) -> Value {
    json!({
        "status": result.status,
        "reason": result.reason,
        "scope": result.scope,
        "day": result.day,
        "segments_selected": result.segments_selected,
        "segments_restored": result.segments_restored,
        "files_expected": result.files_expected,
        "files_restored": result.files_restored,
        "bytes_expected": result.bytes_expected,
        "bytes_restored": result.bytes_restored,
        "reason_detail": result.reason_detail,
        "files_unreadable": result.files_unreadable,
        "error_text": result.error_text,
        "details": result.details.iter().map(|detail| json!({
            "status": detail.status,
            "reason": detail.reason,
            "day": detail.day,
            "stream": detail.stream,
            "segment": detail.segment,
            "snapshot_id": detail.snapshot_id,
            "files_expected": detail.files_expected,
            "files_restored": detail.files_restored,
            "bytes_expected": detail.bytes_expected,
            "bytes_restored": detail.bytes_restored,
        })).collect::<Vec<_>>(),
    })
}

fn run_admitted_backup(
    journal: &Path,
    clock: &dyn Clock,
    runner: &dyn ToolRunner,
    executable: &Path,
    placeholder: BackupServices<'_>,
) -> CliRun {
    let result = match prepare(journal, clock) {
        Ok(capability) => match resolve_tools(&capability, runner, executable) {
            Ok(tools) => {
                let services = BackupServices {
                    restic: Some(tools.restic.invocation()),
                    rclone_path: tools.rclone_path.as_deref(),
                    ..placeholder
                };
                capability.execute(&services)
            }
            Err(tool_error) => capability.record_tool_error(clock, tool_error),
        },
        Err(result) => result,
    };
    finished_run(journal, Some(executable), result)
}

fn finished_run(journal: &Path, executable: Option<&Path>, result: BackupResult) -> CliRun {
    let way_out = way_out::after_run(journal, executable, &result);
    let mut run = backup_run_result(result);
    if run.exit_code == 0 {
        run.stdout += &way_out;
    } else {
        run.stderr += &way_out;
    }
    run
}

fn backup_run_result(result: BackupResult) -> CliRun {
    if result.status == "ok" {
        let snapshot = result.snapshot_id.as_deref();
        let mut line = if result.error_reason.as_deref() == Some("incomplete") {
            incomplete_backup_message(snapshot, result.unreadable.as_ref())
        } else {
            copy::strings(
                "journal.cli.backup.run.complete",
                [("snapshot", snapshot.unwrap_or_default())],
            )
        };
        if !result.linked_folders.is_empty() {
            let locale = copy::cli_locale();
            let names: Vec<_> = result
                .linked_folders
                .iter()
                .map(|name| solstone_core_system_health::sanitize_str_for_terminal_bounded(name))
                .collect();
            let folders = solstone_core_window_catalog::list(locale, &names);
            line.push('\n');
            line.push_str(&solstone_core_window_catalog::strings(
                locale,
                "journal.window.backup.linked.folders",
                [("folders", &folders)],
            ));
        }
        return success(format!("{line}\n"));
    }
    match (result.status.as_str(), result.error_reason.as_deref()) {
        ("skipped", _) => success(format!(
            "{}\n",
            match result.detail.as_deref() {
                Some(TURNING_OFF) => copy::text("journal.cli.backup.skipped.turning.off"),
                Some("paused") => copy::text("journal.cli.backup.paused"),
                _ => copy::text("journal.cli.backup.run.skipped"),
            }
        )),
        // `incomplete` is the one failure where the backup partly worked:
        // restic wrote a snapshot and could not read every source file. The
        // owner used to be told only "incomplete", which names neither the
        // snapshot they now have, nor what was left out of it, nor what to do
        // -- measured on the Windows checkpoint guest, where a real repository
        // and ~740 KB of data landed under a message that reads like nothing
        // happened.
        (_, Some("incomplete")) => runtime_error(incomplete_backup_message(
            result.snapshot_id.as_deref(),
            result.unreadable.as_ref(),
        )),
        ("cleared_superseded", _) => runtime_error(copy::text("journal.cli.backup.run.taken.over")),
        // `way_out::after_run` adds the error, the step and where to get help.
        (_, reason) => runtime_error(backup_failure(
            reason.unwrap_or("failed"),
            BackupFailure::Run,
        )),
    }
}

#[derive(Clone, Copy)]
enum BackupFailure {
    Run,
    Prune,
    Rotate,
}

fn backup_failure(reason: &str, context: BackupFailure) -> String {
    if matches!(context, BackupFailure::Rotate) {
        // Only a key change ends with these.
        let own = match reason {
            "credentials_refused" => {
                Some("journal.cli.backup.rotation.failure.credentials.refused")
            }
            "recovery_key_refused" => {
                Some("journal.cli.backup.rotation.failure.recovery.key.refused")
            }
            "journal_busy" => Some("journal.cli.backup.rotation.failure.journal.busy"),
            "backup_setup_changed" => {
                Some("journal.cli.backup.rotation.failure.backup.setup.changed")
            }
            "pds_recovery_bound" => Some("journal.cli.backup.rotation.failure.pds.recovery.bound"),
            _ => None,
        };
        if let Some(id) = own {
            return copy::text(id);
        }
    }
    let mut args = Vec::new();
    let code;
    if reason == "linked_chronicle" {
        return solstone_core_window_catalog::text(
            copy::cli_locale(),
            "journal.window.backup.linked.chronicle",
        );
    }
    let ids = match reason {
        "repo_missing" => [
            "journal.cli.backup.run.failure.repo.missing",
            "journal.cli.backup.prune.failure.repo.missing",
            "journal.cli.backup.rotation.failure.repo.missing",
        ],
        "repo_exists" => [
            "journal.cli.backup.run.failure.repo.exists",
            "journal.cli.backup.prune.failure.repo.exists",
            "journal.cli.backup.rotation.failure.repo.exists",
        ],
        "locked" => [
            "journal.cli.backup.run.failure.locked",
            "journal.cli.backup.prune.failure.locked",
            "journal.cli.backup.rotation.failure.locked",
        ],
        "auth_failed" => [
            "journal.cli.backup.run.failure.auth.failed",
            "journal.cli.backup.prune.failure.auth.failed",
            "journal.cli.backup.rotation.failure.auth.failed",
        ],
        "access" => [
            "journal.cli.backup.run.failure.access",
            "journal.cli.backup.prune.failure.access",
            "journal.cli.backup.rotation.failure.access",
        ],
        "unreachable" => [
            "journal.cli.backup.run.failure.unreachable",
            "journal.cli.backup.prune.failure.unreachable",
            "journal.cli.backup.rotation.failure.unreachable",
        ],
        "bucket_not_found" => [
            "journal.cli.backup.run.failure.bucket.not.found",
            "journal.cli.backup.prune.failure.bucket.not.found",
            "journal.cli.backup.rotation.failure.bucket.not.found",
        ],
        "timeout" => [
            "journal.cli.backup.run.failure.timeout",
            "journal.cli.backup.prune.failure.timeout",
            "journal.cli.backup.rotation.failure.timeout",
        ],
        "restic_unavailable" => [
            "journal.cli.backup.run.failure.restic.unavailable",
            "journal.cli.backup.prune.failure.restic.unavailable",
            "journal.cli.backup.rotation.failure.restic.unavailable",
        ],
        "rclone_unavailable" => [
            "journal.cli.backup.run.failure.rclone.unavailable",
            "journal.cli.backup.prune.failure.rclone.unavailable",
            "journal.cli.backup.rotation.failure.rclone.unavailable",
        ],
        "journal_path_unresolved" => [
            "journal.cli.backup.run.failure.journal.path.unresolved",
            "journal.cli.backup.prune.failure.journal.path.unresolved",
            "journal.cli.backup.rotation.failure.journal.path.unresolved",
        ],
        "broker_unreachable" => [
            "journal.cli.backup.run.failure.broker.unreachable",
            "journal.cli.backup.prune.failure.broker.unreachable",
            "journal.cli.backup.rotation.failure.broker.unreachable",
        ],
        "broker_error" => [
            "journal.cli.backup.run.failure.broker.error",
            "journal.cli.backup.prune.failure.broker.error",
            "journal.cli.backup.rotation.failure.broker.error",
        ],
        "hosted_entitlement_inactive" => [
            "journal.cli.backup.run.failure.not.turned.on.in.portal",
            "journal.cli.backup.prune.failure.not.turned.on.in.portal",
            "journal.cli.backup.rotation.failure.not.turned.on.in.portal",
        ],
        "binding_invalid" => [
            "journal.cli.backup.run.failure.binding.invalid",
            "journal.cli.backup.prune.failure.binding.invalid",
            "journal.cli.backup.rotation.failure.binding.invalid",
        ],
        "binding_superseded" => [
            "journal.cli.backup.run.failure.binding.superseded",
            "journal.cli.backup.prune.failure.binding.superseded",
            "journal.cli.backup.rotation.failure.binding.superseded",
        ],
        "repository_unsupported" => [
            "journal.cli.backup.run.failure.repository.unsupported",
            "journal.cli.backup.prune.failure.repository.unsupported",
            "journal.cli.backup.rotation.failure.repository.unsupported",
        ],
        "failed" | "unknown" => [
            "journal.cli.backup.run.failure.failed",
            "journal.cli.backup.prune.failure.failed",
            "journal.cli.backup.rotation.failure.failed",
        ],
        _ => {
            code = solstone_core_system_health::sanitize_str_for_terminal_bounded(reason);
            args.push(("code", copy::Value::String(&code)));
            [
                "journal.cli.backup.run.failure.unknown.code",
                "journal.cli.backup.prune.failure.unknown.code",
                "journal.cli.backup.rotation.failure.unknown.code",
            ]
        }
    };
    let id = ids[context as usize];
    copy::render(id, &args)
}

#[derive(Clone, Copy)]
enum RestoreFailure {
    Failed,
    Recording,
}

fn restore_failure(reason: &str, context: RestoreFailure, counters: &str) -> String {
    let mut args = Vec::new();
    let code;
    let ids = match reason {
        // Only the restore itself ends with these: what restic or storage said.
        "auth_failed" => ["journal.cli.backup.restore.failure.auth.failed"; 2],
        "credentials_refused" => ["journal.cli.backup.restore.failure.credentials.refused"; 2],
        "access" => ["journal.cli.backup.restore.failure.access"; 2],
        "bucket_not_found" => ["journal.cli.backup.restore.failure.bucket.not.found"; 2],
        "repo_missing" => ["journal.cli.backup.restore.failure.repo.missing"; 2],
        "timeout" => ["journal.cli.backup.restore.failure.timeout"; 2],
        "locked" => ["journal.cli.backup.restore.failure.locked"; 2],
        "invalid_key" => [
            "journal.cli.backup.restore.failure.invalid.key",
            "journal.cli.backup.restore.recording.failure.invalid.key",
        ],
        "restic_unavailable" => [
            "journal.cli.backup.restore.failure.restic.unavailable",
            "journal.cli.backup.restore.recording.failure.restic.unavailable",
        ],
        "destination_invalid" => [
            "journal.cli.backup.restore.failure.destination.invalid",
            "journal.cli.backup.restore.recording.failure.destination.invalid",
        ],
        "destination_admission_failed" => [
            "journal.cli.backup.restore.failure.destination.admission.failed",
            "journal.cli.backup.restore.recording.failure.destination.admission.failed",
        ],
        "snapshot_list_io_failed" => [
            "journal.cli.backup.restore.failure.snapshot.list.io.failed",
            "journal.cli.backup.restore.recording.failure.snapshot.list.io.failed",
        ],
        "snapshot_list_failed" => [
            "journal.cli.backup.restore.failure.snapshot.list.failed",
            "journal.cli.backup.restore.recording.failure.snapshot.list.failed",
        ],
        "snapshot_catalog_invalid" => [
            "journal.cli.backup.restore.failure.snapshot.catalog.invalid",
            "journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid",
        ],
        "journal_snapshot_not_found" => [
            "journal.cli.backup.restore.failure.journal.snapshot.not.found",
            "journal.cli.backup.restore.recording.failure.journal.snapshot.not.found",
        ],
        "snapshot_selection_ambiguous" => [
            "journal.cli.backup.restore.failure.snapshot.selection.ambiguous",
            "journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous",
        ],
        "restore_io_failed" => [
            "journal.cli.backup.restore.failure.restore.io.failed",
            "journal.cli.backup.restore.recording.failure.restore.io.failed",
        ],
        "restore_failed" => [
            "journal.cli.backup.restore.failure.restore.failed",
            "journal.cli.backup.restore.recording.failure.restore.failed",
        ],
        "restore_summary_missing" => [
            "journal.cli.backup.restore.failure.restore.summary.missing",
            "journal.cli.backup.restore.recording.failure.restore.summary.missing",
        ],
        "integrity_check_io_failed" => [
            "journal.cli.backup.restore.failure.integrity.check.io.failed",
            "journal.cli.backup.restore.recording.failure.integrity.check.io.failed",
        ],
        "journal_already_set_up" => [
            "journal.cli.backup.restore.failure.journal.already.set.up",
            "journal.cli.backup.restore.recording.failure.journal.already.set.up",
        ],
        "insufficient_free_space" => [
            "journal.cli.backup.restore.failure.insufficient.free.space",
            "journal.cli.backup.restore.recording.failure.insufficient.free.space",
        ],
        "integrity_unverified" => [
            "journal.cli.backup.restore.failure.integrity.unverified",
            "journal.cli.backup.restore.recording.failure.integrity.unverified",
        ],
        "integrity_failed" => [
            "journal.cli.backup.restore.failure.integrity.failed",
            "journal.cli.backup.restore.recording.failure.integrity.failed",
        ],
        "body_rebuild_failed" => [
            "journal.cli.backup.restore.failure.body.rebuild.failed",
            "journal.cli.backup.restore.recording.failure.body.rebuild.failed",
        ],
        "destination_publish_failed" => [
            "journal.cli.backup.restore.failure.destination.publish.failed",
            "journal.cli.backup.restore.recording.failure.destination.publish.failed",
        ],
        "recovery_key_publish_failed" => [
            "journal.cli.backup.restore.failure.recovery.key.publish.failed",
            "journal.cli.backup.restore.recording.failure.recovery.key.publish.failed",
        ],
        "recovery_confirmation_publish_failed" => [
            "journal.cli.backup.restore.failure.recovery.confirmation.publish.failed",
            "journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed",
        ],
        "full_scan_failed" => [
            "journal.cli.backup.restore.failure.full.scan.failed",
            "journal.cli.backup.restore.recording.failure.full.scan.failed",
        ],
        "restore_record_failed" => [
            "journal.cli.backup.restore.failure.restore.record.failed",
            "journal.cli.backup.restore.recording.failure.restore.record.failed",
        ],
        _ => {
            code = solstone_core_system_health::sanitize_str_for_terminal_bounded(reason);
            args.push(("code", copy::Value::String(&code)));
            [
                "journal.cli.backup.restore.failure.unknown.code",
                "journal.cli.backup.restore.recording.failure.unknown.code",
            ]
        }
    };
    let id = ids[context as usize];
    if matches!(context, RestoreFailure::Failed) {
        args.push(("counters", copy::Value::String(counters)));
    }
    copy::render(id, &args)
}

/// The owner-facing sentence for an offload-restore reason code.
///
/// Offload restore brings back raw media that was previously archived off
/// this device — a different operation from [`restore_failure`]'s
/// whole-journal restore, with its own closed vocabulary
/// (`solstone_core_offload::restore::OFFLOAD_RESTORE_REASONS`).
/// Several codes share a name with `backup_failure`'s or
/// `restore_failure`'s own arms (`locked`, `auth_failed`,
/// `repo_missing`, `restic_unavailable`, `rclone_unavailable`, `timeout`,
/// `failed`) because they trace back to the same restic return codes
/// (`reason_for_returncode`) — routing through either of those maps blind
/// would still miss codes unique to this operation, so each has its own arm.
fn offload_restore_failure_reason(reason: &str, unreadable: u64) -> String {
    match reason {
        "repository_mismatch" => copy::text("journal.cli.backup.offload.restore.storage.skipped"),
        "archive_unbound" => {
            copy::text("journal.cli.backup.offload.restore.reason.archive.unbound")
        }
        "auth_failed" => copy::text("journal.cli.backup.offload.restore.reason.auth.failed"),
        "backup_not_ready" => {
            copy::text("journal.cli.backup.offload.restore.reason.backup.not.ready")
        }
        "destination_admission_failed" => {
            copy::text("journal.cli.backup.offload.restore.reason.destination.admission.failed")
        }
        "failed" => copy::text("journal.cli.backup.offload.restore.reason.failed"),
        "file_unreadable" => files_unreadable(unreadable),
        "hosted_entitlement_inactive" => {
            copy::text("journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive")
        }
        "insufficient_free_space" => {
            copy::text("journal.cli.backup.offload.restore.reason.insufficient.free.space")
        }
        "ledger_degraded" => {
            copy::text("journal.cli.backup.offload.restore.reason.ledger.degraded")
        }
        "legacy_read_failed" => {
            copy::text("journal.cli.backup.offload.restore.reason.legacy.read.failed")
        }
        "legacy_review_held" => {
            copy::text("journal.cli.backup.offload.restore.reason.legacy.review.held")
        }
        "legacy_verification_failed" => {
            copy::text("journal.cli.backup.offload.restore.reason.legacy.verification.failed")
        }
        "locked" => copy::text("journal.cli.backup.offload.restore.reason.locked"),
        "missing_file_after_restore" => {
            copy::text("journal.cli.backup.offload.restore.reason.missing.file.after.restore")
        }
        // Status is "no_op" here, not a failure: nothing offloaded matched
        // what was asked for.
        "nothing_to_restore" => {
            copy::text("journal.cli.backup.offload.restore.reason.nothing.to.restore")
        }
        "repo_missing" => copy::text("journal.cli.backup.offload.restore.reason.repo.missing"),
        "restic_unavailable" => {
            copy::text("journal.cli.backup.offload.restore.reason.restic.unavailable")
        }
        "restore_conflict" => {
            copy::text("journal.cli.backup.offload.restore.reason.restore.conflict")
        }
        "restore_held" => copy::text("journal.cli.backup.offload.restore.reason.restore.held"),
        "restore_not_published" => {
            copy::text("journal.cli.backup.offload.restore.reason.restore.not.published")
        }
        "rclone_unavailable" => {
            copy::text("journal.cli.backup.offload.restore.reason.rclone.unavailable")
        }
        "segment_identity" => {
            copy::text("journal.cli.backup.offload.restore.reason.segment.identity")
        }
        "segment_missing" => {
            copy::text("journal.cli.backup.offload.restore.reason.segment.missing")
        }
        "stream_marker_failed" => {
            copy::text("journal.cli.backup.offload.restore.reason.stream.marker.failed")
        }
        "timeout" => copy::text("journal.cli.backup.offload.restore.reason.timeout"),
        "verification_failed" => {
            copy::text("journal.cli.backup.offload.restore.reason.verification.failed")
        }
        other => copy::display(
            "journal.cli.backup.offload.restore.reason.unknown.code",
            [(
                "code",
                &(solstone_core_system_health::sanitize_str_for_terminal_bounded(other)),
            )],
        ),
    }
}

fn incomplete_backup_message(
    snapshot_id: Option<&str>,
    unreadable: Option<&UnreadableSources>,
) -> String {
    let reason = unreadable
        .and_then(|sources| sources.first_reason.as_deref())
        .map(solstone_core_system_health::sanitize_str_for_terminal_bounded);
    match (
        snapshot_id,
        unreadable.map(|sources| sources.count),
        reason.as_deref(),
    ) {
        (Some(snapshot), Some(count), Some(reason)) => copy::render(
            "journal.cli.backup.run.partial.snapshot.count.reason",
            &[
                (
                    "quantity",
                    copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
                ),
                ("count", copy::Value::String(&count.to_string())),
                ("snapshot", copy::Value::String(snapshot)),
                ("reason", copy::Value::String(reason)),
            ],
        ),
        (Some(snapshot), Some(count), None) => copy::render(
            "journal.cli.backup.run.partial.snapshot.count",
            &[
                (
                    "quantity",
                    copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
                ),
                ("count", copy::Value::String(&count.to_string())),
                ("snapshot", copy::Value::String(snapshot)),
            ],
        ),
        (Some(snapshot), None, _) => copy::display(
            "journal.cli.backup.run.partial.snapshot.unmeasured",
            [("snapshot", &snapshot)],
        ),
        (None, Some(count), Some(reason)) => copy::render(
            "journal.cli.backup.run.partial.unconfirmed.count.reason",
            &[
                (
                    "quantity",
                    copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
                ),
                ("count", copy::Value::String(&count.to_string())),
                ("reason", copy::Value::String(reason)),
            ],
        ),
        (None, Some(count), None) => copy::render(
            "journal.cli.backup.run.partial.unconfirmed.count",
            &[
                (
                    "quantity",
                    copy::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX)),
                ),
                ("count", copy::Value::String(&count.to_string())),
            ],
        ),
        (None, None, _) => copy::text("journal.cli.backup.run.partial.unconfirmed.unmeasured"),
    }
}

fn backup_prune(journal: &Path, services: &BackupServices<'_>) -> CliRun {
    let result = run_prune(journal, services);
    backup_prune_result(result, backup_paused(journal))
}

fn backup_prune_result(result: PruneResult, paused: bool) -> CliRun {
    match result.status.as_str() {
        "ok" => success(format!(
            "{}\n",
            copy::text("journal.cli.backup.prune.complete")
        )),
        "skipped" => success(format!(
            "{}\n",
            match result.error_reason.as_deref() {
                Some(TURNING_OFF) => copy::text("journal.cli.backup.skipped.turning.off"),
                Some(CHECKING) => copy::text("journal.cli.backup.prune.busy"),
                Some(DAMAGED) => format!(
                    "{}\n{}",
                    copy::text("journal.cli.backup.prune.damaged"),
                    copy::text("journal.cli.backup.step.support")
                ),
                _ if paused => copy::text("journal.cli.backup.paused"),
                _ => copy::text("journal.cli.backup.prune.skipped"),
            }
        )),
        _ => runtime_error(with_help(
            backup_failure(
                result.error_reason.as_deref().unwrap_or("failed"),
                BackupFailure::Prune,
            ),
            [
                result.error_text,
                Some(copy::text("journal.cli.backup.step.if.this.stays")),
            ]
            .into_iter()
            .flatten()
            .reduce(|said, step| format!("{said}\n{step}"))
            .as_deref(),
        )),
    }
}

fn recovery_key_rotate(journal: &Path, services: &BackupServices<'_>) -> CliRun {
    let result = rotate_recovery_key(journal, services);
    if result.recovery_key_display.is_some() {
        keep_when_shown(journal);
    }
    recovery_key_rotate_result(result)
}

/// What to do with the keys after a change that didn't finish.
fn keys_after_rotation(keys: Option<KeysLeft>, reason: &str) -> Option<String> {
    let id = match (reason, keys?) {
        // Its own line says what to do with both keys.
        ("backup_setup_changed", _) => return None,
        (_, KeysLeft::Changing) => "journal.cli.backup.rotation.keys.changing",
        (_, KeysLeft::Replaced) => "journal.cli.backup.rotation.keys.replaced",
        ("recovery_key_refused", KeysLeft::Unchanged) => return None,
        (_, KeysLeft::Unchanged) => "journal.cli.backup.rotation.keys.unchanged",
    };
    Some(copy::text(id))
}

fn recovery_key_rotate_result(result: RotationResult) -> CliRun {
    match result.status.as_str() {
        "ok" => match result.recovery_key_display {
            Some(display) => success(copy::display(
                "journal.cli.backup.rotation.key",
                [("key_grid", &(recovery_key_grid(&display)))],
            )),
            None => runtime_error(copy::text("journal.cli.backup.rotation.failed")),
        },
        "skipped" => success(format!(
            "{}\n",
            copy::text("journal.cli.backup.rotation.skipped")
        )),
        _ => {
            let reason = result.reason_code.as_deref().unwrap_or("failed");
            let line = backup_failure(reason, BackupFailure::Rotate);
            // Nothing went wrong in these two, so there's no error to show.
            match reason {
                "journal_busy" => return runtime_error(line),
                "pds_recovery_bound" => return runtime_error(with_help(line, None)),
                _ => {}
            }
            let line = match keys_after_rotation(result.keys, reason) {
                Some(keys) => format!("{line}\n{keys}"),
                None => line,
            };
            runtime_error(with_help(line, result.error_text.as_deref()))
        }
    }
}

fn turn_off(confirmed: bool, _journal: &Path, _services: &BackupServices<'_>) -> CliRun {
    if !confirmed {
        return runtime_error(copy::text("journal.cli.backup.teardown.confirm"));
    }
    // Borrowed injected services cannot replace the original owning admission.
    runtime_error(owned_teardown::prelaunch_held())
}

fn set_hosted(journal: &Path) -> CliRun {
    let payload = match read_stdin_json() {
        Ok(payload) => payload,
        Err(message) => return runtime_error(message),
    };
    let field = |name: &'static str| -> Result<String, String> {
        payload
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| copy::display("journal.cli.backup.hosted.field", [("name", &name)]))
    };
    let binding = match (
        field("broker_endpoint"),
        field("account_id"),
        field("instance_id"),
        field("bucket"),
        field("prefix"),
        field("broker_token"),
    ) {
        (
            Ok(broker_endpoint),
            Ok(account_id),
            Ok(instance_id),
            Ok(bucket),
            Ok(prefix),
            Ok(broker_token),
        ) => HostedBinding {
            broker_endpoint,
            account_id,
            instance_id,
            bucket,
            prefix,
            broker_token,
        },
        (Err(error), _, _, _, _, _)
        | (_, Err(error), _, _, _, _)
        | (_, _, Err(error), _, _, _)
        | (_, _, _, Err(error), _, _)
        | (_, _, _, _, Err(error), _)
        | (_, _, _, _, _, Err(error)) => return runtime_error(error),
    };
    if let Err(error) = save_hosted_binding(journal, &binding) {
        return runtime_error(backup_error(error));
    }
    render_json(Ok::<_, String>(Value::Object(Map::from_iter([
        (
            "broker_endpoint".into(),
            Value::String(binding.broker_endpoint),
        ),
        ("account_id".into(), Value::String(binding.account_id)),
        ("instance_id".into(), Value::String(binding.instance_id)),
        ("bucket".into(), Value::String(binding.bucket)),
        ("prefix".into(), Value::String(binding.prefix)),
        ("bound".into(), Value::Bool(true)),
    ]))))
}
fn recovery_key_show(journal: &Path) -> CliRun {
    let recovery = match solstone_core_backup::journal_recovery_key(journal) {
        Ok(Some(key)) => key,
        Ok(None) => return runtime_error(copy::text("journal.cli.backup.recovery.key.missing")),
        Err(error) => return runtime_error(backup_error(error)),
    };
    let display = match solstone_core_backup::format_recovery_key_display(&recovery) {
        Ok(display) => display,
        Err(error) => return runtime_error(backup_error(error)),
    };
    keep_when_shown(journal);
    success(recovery_key_grid(&display))
}

/// The key is about to be printed. Typing it soon after says little about having
/// it, so the journal keeps when that was. Whoever asks for it gets it either way.
fn keep_when_shown(journal: &Path) {
    let now = jiff::Timestamp::now().as_second();
    let _ = solstone_core_backup::note_recovery_key_shown(journal, now);
}

fn recovery_key_grid(display: &str) -> String {
    let groups = display.split(' ').collect::<Vec<_>>();
    (0..groups.len())
        .step_by(4)
        .map(|index| format!("{}\n", groups[index..index + 4].join(" ")))
        .collect()
}
fn read_stdin_json() -> Result<Map<String, Value>, String> {
    let mut bytes = Vec::new();
    let result = io::stdin()
        .lock()
        .take((MAX_JSON_STDIN_BYTES + 1) as u64)
        .read_to_end(&mut bytes);
    if result.is_err() {
        return Err(copy::text("journal.cli.backup.input.io"));
    }
    if bytes.len() > MAX_JSON_STDIN_BYTES {
        return Err(copy::text("journal.cli.backup.input.limit"));
    }
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(copy::text("journal.cli.backup.input.object"));
    }
    let value = serde_json::from_slice::<Value>(&bytes)
        .map_err(|error| copy::display("journal.cli.backup.input.json", [("error", &error)]))?;
    value
        .as_object()
        .cloned()
        .ok_or_else(|| copy::text("journal.cli.backup.input.object"))
}
fn render_json<E: std::fmt::Display>(result: Result<Value, E>) -> CliRun {
    match result {
        Ok(mut value) => {
            sort_json_keys(&mut value);
            match serde_json::to_string_pretty(&value) {
                Ok(rendered) => success(format!("{rendered}\n")),
                Err(_) => runtime_error(copy::text("journal.cli.backup.output.json")),
            }
        }
        Err(error) => runtime_error(error.to_string()),
    }
}
fn sort_json_keys(value: &mut Value) {
    match value {
        Value::Object(object) => {
            let mut fields = std::mem::take(object).into_iter().collect::<Vec<_>>();
            fields.sort_by(|left, right| left.0.cmp(&right.0));
            for (_, value) in &mut fields {
                sort_json_keys(value)
            }
            *object = Map::from_iter(fields)
        }
        Value::Array(values) => {
            for value in values {
                sort_json_keys(value)
            }
        }
        _ => {}
    }
}
fn success(stdout: String) -> CliRun {
    CliRun {
        stdout,
        stderr: String::new(),
        exit_code: 0,
    }
}
/// A failure line, what went wrong underneath, and where to get help.
fn with_help(line: String, error_text: Option<&str>) -> String {
    let help = copy::text("journal.cli.backup.step.support");
    [Some(line.as_str()), error_text, Some(help.as_str())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n")
}

fn runtime_error(message: String) -> CliRun {
    // Native backup intentionally normalizes Python's inconsistent error prefix.
    CliRun {
        stdout: String::new(),
        stderr: format!(
            "{}\n",
            copy::display("journal.cli.backup.error", [("message", &message)])
        ),
        exit_code: 1,
    }
}
fn missing_command_error(help_id: &'static str, error_id: &'static str) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!("{}\n{}\n", copy::text(help_id), copy::text(error_id)),
        exit_code: 2,
    }
}

fn usage_error(arguments: &str) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!(
            "{}\n{}\n",
            copy::text("journal.cli.backup.help.root"),
            copy::display("journal.cli.backup.usage.root", [("arguments", &arguments)])
        ),
        exit_code: 2,
    }
}

fn offload_usage_error(arguments: &str) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!(
            "{}\n{}\n",
            copy::text("journal.cli.backup.help.offload"),
            copy::display(
                "journal.cli.backup.usage.offload",
                [("arguments", &arguments)]
            )
        ),
        exit_code: 2,
    }
}

fn destination_usage_error(arguments: &str) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!(
            "{}\n{}\n",
            copy::text("journal.cli.backup.help.destination"),
            copy::display(
                "journal.cli.backup.usage.destination",
                [("arguments", &arguments)]
            )
        ),
        exit_code: 2,
    }
}

fn recovery_key_usage_error(arguments: &str) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!(
            "{}\n{}\n",
            copy::text("journal.cli.backup.help.recovery.key"),
            copy::display(
                "journal.cli.backup.usage.recovery.key",
                [("arguments", &arguments)]
            )
        ),
        exit_code: 2,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    use solstone_core_backup::{
        generate_and_store_keys, get_backup_config, get_destination, set_destination, set_offload,
        set_recovery_key_confirmed,
    };
    use solstone_core_backup_runtime::hosted_runtime::HttpError;
    use solstone_core_backup_runtime::repo::RepoError;
    use solstone_core_backup_runtime::{
        HttpRequest, HttpResponse, HttpTransport, JournalMaintenance, JournalMaintenanceError,
        ResticKeyError, ToolOutput, ToolRequest, ToolRunner,
    };

    fn run_cli_with(args: &[String], journal: &Path, services: &BackupServices<'_>) -> CliRun {
        super::run_cli_with(
            args,
            journal,
            services,
            &NativeRestoreRecorder,
            Path::new("/unused/exe"),
        )
    }

    struct UnusedRunner;

    impl ToolRunner for UnusedRunner {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            panic!("unconfigured commands must not start restic")
        }
    }

    /// Answers each call with the next exit code, and keeps the limit it had.
    struct CodeRunner(RefCell<VecDeque<i32>>, RefCell<Vec<Option<Duration>>>);

    impl CodeRunner {
        fn new(codes: VecDeque<i32>) -> Self {
            Self(RefCell::new(codes), RefCell::default())
        }
    }

    impl ToolRunner for CodeRunner {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            self.1.borrow_mut().push(request.timeout);
            Ok(ToolOutput {
                returncode: self.0.borrow_mut().pop_front().expect("fixture output"),
                stdout: vec![],
                stderr: vec![],
            })
        }
    }

    struct WontStart;

    impl ToolRunner for WontStart {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            Err(io::ErrorKind::NotFound.into())
        }
    }

    fn offload_status_fixture() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let first = journal.path().join("chronicle/20260101/010000_001");
        let second = journal.path().join("chronicle/20260102/020000_001");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        fs::write(first.join("pending.webm"), b"abc").unwrap();
        fs::write(first.join("other.webm"), b"0123456789").unwrap();
        fs::write(second.join("raw.webm"), b"01234567890123456789").unwrap();
        solstone_core_offload::ledger::v1_sample::append_v1_archive(
            journal.path(),
            "20260101",
            "_default",
            "010000_001",
            "snapshot-a",
            &[solstone_core_retention::archive_catalog::OffloadFile {
                name: "pending.webm".into(),
                bytes: 3,
                sha256: "a".repeat(64),
            }],
            1,
        )
        .unwrap();
        solstone_core_offload::ledger::v1_sample::append_v1_archive(
            journal.path(),
            "20260102",
            "_default",
            "020000_001",
            "snapshot-b",
            &[solstone_core_retention::archive_catalog::OffloadFile {
                name: "backup.webm".into(),
                bytes: 7,
                sha256: "b".repeat(64),
            }],
            2,
        )
        .unwrap();
        journal
    }

    fn offload_result(status: &str, reason: Option<&str>) -> OffloadRestoreResult {
        OffloadRestoreResult {
            status: status.into(),
            reason: reason.map(str::to_owned),
            scope: "day".into(),
            day: Some("20260101".into()),
            segments_selected: 2,
            segments_restored: 1,
            files_expected: 4,
            files_restored: 3,
            bytes_expected: 50,
            bytes_restored: 40,
            reason_detail: None,
            files_unreadable: 0,
            error_text: None,
            details: vec![],
        }
    }

    struct UnusedHttp;

    impl HttpTransport for UnusedHttp {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("unconfigured commands must not contact the broker")
        }
    }

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_unix(&self) -> i64 {
            0
        }

        fn iso_week(&self) -> u8 {
            1
        }
    }

    struct UnusedMaintenance;

    impl JournalMaintenance for UnusedMaintenance {
        fn full_scan(&self, _: &Path) -> Result<(), JournalMaintenanceError> {
            panic!("backup maintenance is not reached")
        }
    }

    struct SuccessfulMaintenance;

    impl JournalMaintenance for SuccessfulMaintenance {
        fn full_scan(&self, _: &Path) -> Result<(), JournalMaintenanceError> {
            Ok(())
        }
    }

    fn unconfigured_services<'a>(
        runner: &'a UnusedRunner,
        http: &'a UnusedHttp,
        clock: &'a FixedClock,
        maintenance: &'a UnusedMaintenance,
    ) -> BackupServices<'a> {
        BackupServices {
            runner,
            http,
            clock,
            restic: None,
            rclone_path: None,
            version: "test",
            journal_maintenance: maintenance,
        }
    }

    fn services_with_runner<'a>(
        runner: &'a dyn ToolRunner,
        http: &'a UnusedHttp,
        clock: &'a FixedClock,
        maintenance: &'a UnusedMaintenance,
    ) -> BackupServices<'a> {
        BackupServices {
            runner,
            http,
            clock,
            restic: None,
            rclone_path: None,
            version: "test",
            journal_maintenance: maintenance,
        }
    }

    fn payload(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn journal_with_own_storage_on() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        set_destination(
            journal.path(),
            &destination_from_payload(&payload(json!({"repository":"s3:host/bucket/old",
                "backend":"s3","credentials":{"access_key_id":"OLD","secret_access_key":"s"}})))
            .unwrap(),
        )
        .unwrap();
        solstone_core_backup::set_mode(journal.path(), "byo").unwrap();
        set_enabled(journal.path(), true).unwrap();
        journal
    }

    #[test]
    fn pause_and_resume_say_what_happened_and_refuse_a_repeat() {
        let journal = journal_with_own_storage_on();
        let (runner, http, clock, maintenance) =
            (UnusedRunner, UnusedHttp, FixedClock, UnusedMaintenance);
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let pause = pause_command(journal.path(), &services, true);
        assert_eq!(pause.exit_code, 0);
        assert!(pause.stdout.starts_with("backup paused."));
        assert_eq!(
            pause_command(journal.path(), &services, true).stderr,
            "Error: backup is already paused.\n"
        );
        assert!(status_view(journal.path()).unwrap()["paused_at"].is_i64());
        assert_eq!(pause_command(journal.path(), &services, false).exit_code, 0);
        assert_eq!(
            pause_command(journal.path(), &services, false).stderr,
            "Error: backup isn't paused.\n"
        );
    }

    #[test]
    fn destination_set_with_backup_on_needs_the_flag_for_a_different_repository() {
        let journal = journal_with_own_storage_on();
        let (runner, http, clock, maintenance) =
            (UnusedRunner, UnusedHttp, FixedClock, UnusedMaintenance);
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let output = destination_set_from_payload(
            journal.path(),
            &services,
            &payload(json!({"repository":"s3:host/bucket/new","backend":"s3",
                "credentials":{"access_key_id":"OLD","secret_access_key":"s"}})),
            || panic!("no tool runs before the owner confirms"),
        );
        assert_eq!(output.exit_code, 1);
        assert!(
            output.stderr.contains("--confirm-new-repository"),
            "{}",
            output.stderr
        );
        assert!(
            output
                .stderr
                .contains("your existing backup stays where it is, untouched")
        );
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:host/bucket/old"
        );
    }

    #[test]
    fn the_new_repository_warning_counts_days_offloaded_before_there_was_a_record() {
        let journal = journal_with_own_storage_on();
        let warning = || {
            let config = get_backup_config(journal.path()).unwrap();
            assert!(
                config["last_offload"]["time"].is_null(),
                "no run was recorded"
            );
            new_repository_warning(journal.path(), &config)
        };
        let none = warning();
        fs::create_dir_all(journal.path().join("chronicle/20260101/010000_001")).unwrap();
        let ledger =
            solstone_core_offload::ledger_path_for_day(journal.path(), "20260101").unwrap();
        fs::create_dir_all(ledger.parent().unwrap()).unwrap();
        let row = json!({
            "event_kind":"offload_archive_v2", "schema_version":2, "time":7,
            "day":"20260101", "stream":"_default", "segment":"010000_001",
            "segment_dir":"010000_001", "layout":"direct",
            "journal_id":"native-root-v1:unix:0000000000000001:0000000000000002",
            "repository_id":"c".repeat(64), "snapshot_id":"b".repeat(64),
            "manifest_id":"manifest", "files":[{
                "witness_id":"witness", "name":"clip.webm", "bytes":3,
                "sha256":"a".repeat(64), "archive_path":"/stage/clip.webm",
                "processing":{"record":null,"has_analysis_row":true}
            }]
        });
        fs::write(&ledger, format!("{row}\n")).unwrap();
        let some = warning();
        assert_ne!(some, none);
        assert!(some.contains("2026-01-01"), "{some}");
        let config = get_backup_config(journal.path()).unwrap();
        let storage = solstone_core_backup::read_setup_in_use(journal.path(), &config)
            .storage
            .unwrap();
        solstone_core_backup::remember_repository(journal.path(), &storage, Some(&"c".repeat(64)));
        assert!(warning().contains(&human_bytes(3)));
        solstone_core_backup::remember_repository(journal.path(), &storage, Some(&"d".repeat(64)));
        assert!(warning().contains("2026-01-01"));
        let checked = build_checked_offload_status(journal.path()).unwrap();
        let single_notice = storage_notices(&checked.value);
        assert!(
            single_notice.contains("2026-01-01") && !single_notice.contains("20260101"),
            "{single_notice}"
        );
        let days: Vec<_> = (1..=4)
            .map(|d| json!({"day":format!("2026010{d}"),"recording_storage":["elsewhere"]}))
            .collect();
        let notice = storage_notices(&json!({"days":days}));
        let expected_elsewhere = copy::render(
            "journal.cli.backup.offload.restore.storage.elsewhere.days",
            &[
                ("days_quantity", copy::Value::Cardinal(4)),
                ("days", copy::Value::String("4")),
            ],
        );
        assert_eq!(notice, format!(" {expected_elsewhere}"));
        let unknown_days: Vec<_> = (1..=4)
            .map(|d| json!({"day":format!("2026010{d}"),"recording_storage":["unknown"]}))
            .collect();
        let unknown_notice = storage_notices(&json!({"days":unknown_days}));
        let expected_unknown = copy::render(
            "journal.cli.backup.offload.restore.storage.unknown.days",
            &[
                ("days_quantity", copy::Value::Cardinal(4)),
                ("days", copy::Value::String("4")),
            ],
        );
        assert_eq!(unknown_notice, format!(" {expected_unknown}"));

        // Once the list is lost, only the record is left to say there were any.
        solstone_core_offload::run_record::record_earlier_runs(journal.path());
        fs::remove_dir_all(journal.path().join("health/offload")).unwrap();
        let config = get_backup_config(journal.path()).unwrap();
        let lost = new_repository_warning(journal.path(), &config);
        assert!(
            lost.contains(&window::text(
                copy::cli_locale(),
                "journal.window.backup.copy.destination.edit.confirm.days.unavailable",
            )),
            "{lost}"
        );
    }

    #[test]
    fn debug_redacts_cli_output_that_may_contain_a_recovery_key() {
        let output = CliRun {
            stdout: "RECOVERY_KEY_SECRET".into(),
            stderr: "ERROR_SECRET".into(),
            exit_code: 1,
        };
        let rendered = format!("{output:?}");
        assert!(!rendered.contains("RECOVERY_KEY_SECRET"));
        assert!(!rendered.contains("ERROR_SECRET"));
    }

    fn s3_payload() -> Map<String, Value> {
        payload(json!({
            "repository": "s3:bucket/prefix",
            "backend": "s3",
            "credentials": {"access_key_id": "access", "secret_access_key": "fixture-credential"},
        }))
    }

    fn set_test_destination(journal: &Path) {
        set_destination(journal, &destination_from_payload(&s3_payload()).unwrap()).unwrap();
    }

    fn daily_only_journal() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        set_test_destination(journal.path());
        let config_path = journal.path().join("config/journal.json");
        let mut config: Value = serde_json::from_slice(&fs::read(&config_path).unwrap()).unwrap();
        config["backup"]["daily_key"] = Value::String("daily".into());
        config["backup"]["recovery_key"] = Value::Null;
        fs::write(config_path, serde_json::to_vec(&config).unwrap()).unwrap();
        journal
    }

    fn is_enabled(journal: &Path) -> bool {
        get_backup_config(journal)
            .unwrap()
            .get("enabled")
            .and_then(Value::as_bool)
            == Some(true)
    }
    #[test]
    fn malformed_uses_owned_usage() {
        let output = run_cli(&["wat".into()], Path::new("/unused"));
        assert_eq!(output.output().2, 2);
        assert_eq!(
            output.output().1,
            "usage: solstone journal backup <command> [options]\nsolstone journal backup: error: unrecognized arguments: wat\n"
        );
    }

    #[test]
    fn missing_subcommand_reports_required_command_instead_of_empty_unrecognized_args() {
        for (argv, scope) in [
            (vec![], "solstone journal backup"),
            (vec!["-v".into()], "solstone journal backup"),
            (vec!["offload".into()], "solstone journal backup offload"),
            (
                vec!["destination".into()],
                "solstone journal backup destination",
            ),
            (
                vec!["destination".into(), "-v".into()],
                "solstone journal backup destination",
            ),
            (
                vec!["recovery-key".into()],
                "solstone journal backup recovery-key",
            ),
        ] {
            let output = run_cli(&argv, Path::new("/unused"));
            let (stdout, stderr, exit_code) = output.output();
            assert_eq!(exit_code, 2, "argv={argv:?}");
            assert_eq!(stdout, "", "argv={argv:?}");
            assert_eq!(
                stderr,
                format!(
                    "usage: {scope} <command> [options]\n{scope}: error: the following arguments are required: command\n"
                ),
                "argv={argv:?}"
            );
            assert!(!stderr.contains("unrecognized arguments"), "argv={argv:?}");
        }

        let terminator = run_cli(&["destination".into(), "--".into()], Path::new("/unused"));
        assert_eq!(terminator.output().2, 2);
        assert_eq!(
            terminator.output().1,
            "usage: solstone journal backup destination <command> [options]\nsolstone journal backup destination: error: unrecognized arguments: --\n"
        );
    }

    #[test]
    fn linked_folders_are_named_on_chronicle_failure() {
        let output = backup_run_result(BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("linked_chronicle".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        });
        assert_eq!(output.exit_code, 1);
        assert!(output.stderr.contains(&solstone_core_window_catalog::text(
            copy::cli_locale(),
            "journal.window.backup.linked.chronicle"
        )));
    }

    #[test]
    fn linked_folders_are_named_for_clean_and_partial_snapshots() {
        for reason in [None, Some("incomplete".into())] {
            let output = backup_run_result(BackupResult {
                status: "ok".into(),
                snapshot_id: Some("snapshot-1".into()),
                error_reason: reason,
                linked_folders: vec![
                    "chronicle/20250101".into(),
                    "facets".into(),
                    "old\nfolder\x1b".into(),
                ],
                unreadable: None,
                detail: None,
                error_text: None,
            });
            assert_eq!(output.exit_code, 0);
            assert!(!output.stdout.contains("old\nfolder") && !output.stdout.contains('\x1b'));
            for name in ["snapshot-1", "chronicle/20250101", "facets"] {
                assert!(output.stdout.contains(name), "{}", output.stdout);
            }
        }
    }

    #[test]
    fn run_result_branches_use_owner_output() {
        let ok = backup_run_result(BackupResult {
            status: "ok".into(),
            snapshot_id: Some("snapshot-1".into()),
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        });
        assert_eq!(ok.stdout, "Backup complete (snapshot snapshot-1).\n");
        let skipped = backup_run_result(BackupResult {
            status: "skipped".into(),
            snapshot_id: None,
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        });
        assert_eq!(
            skipped.stdout,
            "Backup skipped (not enabled or not configured).\n"
        );
        let turning_off = backup_run_result(BackupResult {
            status: "skipped".into(),
            snapshot_id: None,
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: Some(TURNING_OFF.into()),
            error_text: None,
        });
        let turning_off_text = copy::text("journal.cli.backup.skipped.turning.off");
        assert_eq!(turning_off.stdout, format!("{turning_off_text}\n"));
        assert_ne!(turning_off.stdout, skipped.stdout);
        let error = backup_run_result(BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("timeout".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        });
        assert!(
            error
                .stderr
                .starts_with("Error: Backup failed: it ran too long and stopped.\n"),
            "{}",
            error.stderr
        );
    }

    /// ⛔ No internal identifier reaches an owner, and the closed set is the
    /// point: every one of these used to print verbatim.
    #[test]
    fn no_backup_reason_code_reaches_the_owner_as_an_identifier() {
        const EVERY_REASON: &[&str] = &[
            "repo_missing",
            "repo_exists",
            "locked",
            "auth_failed",
            "access",
            "unreachable",
            "bucket_not_found",
            "timeout",
            "restic_unavailable",
            "rclone_unavailable",
            "journal_path_unresolved",
            "broker_unreachable",
            "broker_error",
            "hosted_entitlement_inactive",
            "binding_invalid",
            "binding_superseded",
            "repository_unsupported",
            "failed",
            "unknown",
        ];
        for reason in [
            "credentials_refused",
            "recovery_key_refused",
            "journal_busy",
            "pds_recovery_bound",
            "backup_setup_changed",
        ] {
            let rendered = backup_failure(reason, BackupFailure::Rotate);
            assert!(!rendered.contains(reason), "{rendered}");
        }
        for reason in EVERY_REASON {
            for command in [BackupFailure::Prune, BackupFailure::Rotate] {
                assert!(!backup_failure(reason, command).contains("solstone doesn't know"));
            }
            let rendered = backup_failure(reason, BackupFailure::Run);
            // ⚠ Not a substring check: "access" and "failed" are ordinary
            // English words and a sentence is allowed to contain them. The
            // identifier tell is the underscore and the bare code standing
            // alone as the whole clause.
            assert_ne!(rendered, *reason, "{reason} reaches the owner verbatim");
        }
        // ⛔ An unmapped code still reaches support rather than being swallowed.
        let unmapped = backup_failure("some_new_code", BackupFailure::Run);
        assert!(unmapped.contains("some_new_code"), "{unmapped}");
    }

    #[test]
    fn no_offload_restore_reason_code_reaches_the_owner_as_an_identifier() {
        const EVERY_REASON: &[&str] = &[
            "archive_unbound",
            "repository_mismatch",
            "auth_failed",
            "backup_not_ready",
            "destination_admission_failed",
            "failed",
            "file_unreadable",
            "hosted_entitlement_inactive",
            "insufficient_free_space",
            "ledger_degraded",
            "legacy_read_failed",
            "legacy_review_held",
            "legacy_verification_failed",
            "locked",
            "missing_file_after_restore",
            "nothing_to_restore",
            "repo_missing",
            "restic_unavailable",
            "restore_conflict",
            "restore_held",
            "restore_not_published",
            "rclone_unavailable",
            "segment_identity",
            "segment_missing",
            "stream_marker_failed",
            "timeout",
            "verification_failed",
        ];
        assert_eq!(
            EVERY_REASON,
            solstone_core_offload::restore::OFFLOAD_RESTORE_REASONS
        );
        for reason in EVERY_REASON {
            let rendered = offload_restore_failure_reason(reason, 1);
            assert_ne!(rendered, *reason, "{reason} reaches the owner verbatim");
        }
        // ⛔ An unmapped code still reaches support rather than being swallowed.
        let unmapped = offload_restore_failure_reason("some_new_code", 0);
        assert!(unmapped.contains("some_new_code"), "{unmapped}");
    }

    #[test]
    fn offload_restore_result_plain_text_carries_a_sentence_not_a_code() {
        let rendered =
            offload_restore_result(offload_result("error", Some("segment_missing")), false);
        assert_eq!(rendered.exit_code, 1);
        assert!(
            rendered.stdout.contains(
                "reason=the recording some files belong to isn't in your journal anymore, so those weren't restored"
            ),
            "{}",
            rendered.stdout
        );
        assert!(
            !rendered.stdout.contains("segment_missing"),
            "{}",
            rendered.stdout
        );
    }

    #[test]
    fn a_partial_backup_names_its_snapshot_what_is_missing_and_the_next_step() {
        // ✅ Opens in the success form this surface already uses, carries the
        // count and restic's OWN reason, and never names a cause.
        let partial = backup_run_result(BackupResult {
            status: "ok".into(),
            snapshot_id: Some("ab12cd34".into()),
            error_reason: Some("incomplete".into()),
            linked_folders: Vec::new(),
            unreadable: Some(UnreadableSources {
                count: 3,
                first_reason: Some("open /journal/b.txt: permission denied".into()),
            }),
            detail: None,
            error_text: None,
        });
        assert_eq!(
            partial.stdout,
            "Backup partial (snapshot ab12cd34). 3 files couldn't be read, so they aren't in it. \
             The first: open /journal/b.txt: permission denied. Run `solstone journal backup run` again \
             once that's fixed.\n"
        );
        // 🔴 Exit 0 and stdout: a snapshot exists, so the run SUCCEEDED. A
        // scheduler or health check reading the exit code must not learn
        // "failed" from a backup that worked.
        assert_eq!(partial.exit_code, 0);
        assert!(partial.stderr.is_empty());

        // One file reads as one file.
        let single = backup_run_result(BackupResult {
            status: "ok".into(),
            snapshot_id: Some("ab12cd34".into()),
            error_reason: Some("incomplete".into()),
            linked_folders: Vec::new(),
            unreadable: Some(UnreadableSources {
                count: 1,
                first_reason: None,
            }),
            detail: None,
            error_text: None,
        });
        assert!(
            single
                .stdout
                .starts_with("Backup partial (snapshot ab12cd34). 1 file couldn't be read, so it isn't in it. Run"),
            "{}",
            single.stdout
        );

        // ⛔ Without an id the snapshot is UNCONFIRMED, never absent: a
        // source-read failure is exactly the condition that writes one.
        let without_id = backup_run_result(BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("incomplete".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        });
        assert_eq!(
            without_id.stderr,
            "Error: Backup partial. some files couldn't be read, so they aren't in it, and the \
             snapshot couldn't be confirmed. Run `solstone journal backup run` again once that's fixed.\n"
        );
    }

    #[test]
    fn prune_result_branches_use_owner_output() {
        let result = |result| backup_prune_result(result, false);
        let ok = result(PruneResult {
            status: "ok".into(),
            error_reason: None,
            error_text: None,
        });
        assert_eq!(ok.stdout, "Retention prune complete.\n");
        let skipped = result(PruneResult {
            status: "skipped".into(),
            error_reason: None,
            error_text: None,
        });
        assert_eq!(
            skipped.stdout,
            "Prune skipped (not enabled or not configured).\n"
        );
        let turning_off = result(PruneResult {
            status: "skipped".into(),
            error_reason: Some(TURNING_OFF.into()),
            error_text: None,
        });
        let turning_off_text = copy::text("journal.cli.backup.skipped.turning.off");
        assert_eq!(turning_off.stdout, format!("{turning_off_text}\n"));
        let waits = |reason: Option<&str>| {
            let skipped = PruneResult {
                status: "skipped".into(),
                error_reason: reason.map(str::to_owned),
                error_text: None,
            };
            let run = backup_prune_result(skipped, true);
            assert_eq!((run.exit_code, run.stderr.as_str()), (0, ""));
            run.stdout
        };
        let said = |name: &str| copy::text(&format!("journal.cli.backup.{name}")) + "\n";
        assert_eq!(waits(None), said("paused"));
        assert_eq!(waits(Some(CHECKING)), said("prune.busy"));
        let damaged = said("prune.damaged") + &said("step.support");
        assert_eq!(waits(Some(DAMAGED)), damaged);
        let error = result(PruneResult {
            status: "error".into(),
            error_reason: Some("locked".into()),
            error_text: None,
        });
        let locked = copy::text("journal.cli.backup.prune.failure.locked");
        assert!(error.stderr.contains(&locked), "{}", error.stderr);
        assert!(
            error
                .stderr
                .contains(&copy::text("journal.cli.backup.step.support")),
            "{}",
            error.stderr
        );
        let step = copy::text("journal.cli.backup.step.if.this.stays");
        assert!(error.stderr.contains(&step), "{}", error.stderr);
    }

    /// Nothing but the archive's bundles needs the key, so no tool is needed for
    /// a new one.
    #[test]
    fn a_new_key_for_bundles_alone_needs_no_tools() {
        let journal = tempfile::tempdir().unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        std::fs::create_dir_all(journal.path().join("bundles")).unwrap();
        std::fs::write(journal.path().join("bundles/keys.age"), "").unwrap();
        let none = journal.path().join("no/bin/solstone");
        let rotate = ["recovery-key", "rotate"].map(str::to_owned);
        let run = run_cli_with_deps(
            &rotate,
            journal.path(),
            &UnusedRunner,
            &UnusedHttp,
            &solstone_core_backup_runtime::NativeRestoreRecorder,
            &none,
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.lines().count() >= 4);
        let earlier = solstone_core_backup::earlier_bundle_secrets(journal.path()).unwrap();
        assert_eq!(earlier.len(), 1);
    }

    #[test]
    fn rotation_result_branches_use_four_group_rows() {
        let display =
            "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo pppp";
        let ok = recovery_key_rotate_result(RotationResult {
            status: "ok".into(),
            reason_code: None,
            recovery_key: Some("test-key".into()),
            recovery_key_display: Some(display.into()),
            error_text: None,
            keys: None,
        });
        let rows = ok.stdout.lines().skip(1).collect::<Vec<_>>();
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|row| row.split(' ').count() == 4));
        let skipped = recovery_key_rotate_result(RotationResult {
            status: "skipped".into(),
            reason_code: None,
            recovery_key: None,
            recovery_key_display: None,
            error_text: None,
            keys: None,
        });
        assert_eq!(
            skipped.stdout,
            "Recovery key rotation skipped (backup not configured).\n"
        );
        let left = |keys: Option<KeysLeft>, reason: &str, text: Option<&str>| {
            let run = recovery_key_rotate_result(RotationResult {
                status: "error".into(),
                reason_code: Some(reason.into()),
                recovery_key: None,
                recovery_key_display: None,
                error_text: text.map(str::to_owned),
                keys,
            });
            assert_eq!((run.exit_code, run.stdout.as_str()), (1, ""));
            run.stderr
        };
        let failed = |reason: &str, text: Option<&str>| left(None, reason, text);
        let said = |name: &str| copy::text(&format!("journal.cli.backup.{name}"));
        // Only a change that left the old key alone tells the owner to keep it.
        for (keys, line) in [
            (KeysLeft::Unchanged, "rotation.keys.unchanged"),
            (KeysLeft::Changing, "rotation.keys.changing"),
            (KeysLeft::Replaced, "rotation.keys.replaced"),
        ] {
            let told = left(Some(keys), "failed", None);
            for one in ["unchanged", "changing", "replaced"] {
                let one = format!("rotation.keys.{one}");
                assert_eq!(told.contains(&said(&one)), one == line, "{told}");
            }
        }
        assert!(
            !left(Some(KeysLeft::Unchanged), "recovery_key_refused", None)
                .contains(&said("rotation.keys.unchanged"))
        );
        // What the tool said comes under the reason, then support.
        let refused = failed("credentials_refused", Some("Stat: made up"));
        assert!(refused.contains(&said("rotation.failure.credentials.refused")));
        assert!(refused.contains("Stat: made up"), "{refused}");
        assert!(refused.contains(&said("step.support")), "{refused}");
        // This journal's own key is told apart from the storage's credentials.
        let own = failed("auth_failed", None);
        assert!(own.contains(&said("rotation.failure.auth.failed")));
        assert_ne!(
            said("rotation.failure.auth.failed"),
            said("rotation.failure.credentials.refused")
        );
        // Trying again is all another change still running needs.
        let busy = failed("journal_busy", None);
        assert!(!busy.contains(&said("step.support")), "{busy}");
    }

    #[test]
    fn off_without_yes_refuses_before_constructing_a_teardown_request() {
        let output = run_cli(&["off".into()], Path::new("/unused"));
        assert_eq!(output.output().2, 1);
        assert_eq!(
            output.output().1,
            "Error: Refusing to tear down backup without --yes. This forgets all snapshots.\n"
        );
    }

    #[test]
    fn off_unknown_option_uses_root_usage() {
        let output = run_cli(&["off".into(), "--wat".into()], Path::new("/unused"));
        assert_eq!(output.output().2, 2);
        assert!(output.output().1.starts_with(USAGE));
    }

    #[test]
    fn two_subcommands_reach_their_unconfigured_runtime_bodies() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);

        for (args, expected) in [
            (
                vec!["prune".into()],
                "Prune skipped (not enabled or not configured).\n",
            ),
            (
                vec!["recovery-key".into(), "rotate".into()],
                "Recovery key rotation skipped (backup not configured).\n",
            ),
        ] {
            let output = run_cli_with(&args, journal.path(), &services);
            assert_eq!(output.stdout, expected);
        }
    }

    #[test]
    fn offload_status_line_preserves_nullable_totals_and_independent_geometry() {
        let mut value = json!({
            "offload": {"enabled":true},
            "raw_media": {"total_bytes":23,"known_bytes":23,"complete":true},
            "backup_only": {"total_bytes":3,"known_bytes":3,"complete":true,"degraded":false},
            "pending_release": {"total_bytes":7},
            "proposed_release": {"structural_bytes":11,"eligible_bytes":7,"projected_local_bytes":16,"available":true},
            "device": {"free_bytes":31,"total_bytes":100}
        });
        let fields = offload_status_fields(&value);
        for (name, expected) in [
            ("raw_media_bytes", "23"),
            ("proposed_bytes", "11"),
            ("eligible_bytes", "7"),
            ("projected_local_bytes", "16"),
            ("device_free_bytes", "31"),
            ("device_total_bytes", "100"),
        ] {
            assert_eq!(fields[name], expected);
        }

        value["proposed_release"]["available"] = json!(false);
        let fields = offload_status_fields(&value);
        assert_eq!(fields["eligible_bytes"], "unavailable");
        assert_eq!(fields["pending_release_bytes"], "unavailable");
        assert_eq!(fields["projected_local_bytes"], "unavailable");
        assert_eq!(fields["proposed_bytes"], "11");
        value["backup_only"] =
            json!({"total_bytes":null,"known_bytes":5,"complete":false,"degraded":true});
        let fields = offload_status_fields(&value);
        assert_eq!(fields["raw_media_bytes"], "23");
        assert_eq!(fields["backup_only_bytes"], "unavailable");
        assert_eq!(fields["backup_only_known_bytes"], "5");
        assert_eq!(fields["backup_only_complete"], "False");

        value["raw_media"] = json!({"total_bytes":null,"known_bytes":13,"complete":false});
        value["proposed_release"]["available"] = json!(true);
        let fields = offload_status_fields(&value);
        assert_eq!(fields["raw_media_bytes"], "unavailable");
        assert_eq!(fields["raw_media_known_bytes"], "13");
        assert_eq!(fields["raw_media_complete"], "False");
        assert_eq!(fields["projected_local_bytes"], "unavailable");

        for (free, total, expected_free, expected_total) in [
            (json!(31), Value::Null, "31", "unavailable"),
            (Value::Null, json!(100), "unavailable", "100"),
            (json!(0), json!(0), "0", "0"),
        ] {
            value["device"] = json!({"free_bytes":free,"total_bytes":total});
            let fields = offload_status_fields(&value);
            assert_eq!(fields["device_free_bytes"], expected_free);
            assert_eq!(fields["device_total_bytes"], expected_total);
            assert_eq!(fields["raw_media_known_bytes"], "13");
        }
        value["raw_media"] = json!({"total_bytes":0,"known_bytes":0,"complete":true});
        value["backup_only"] =
            json!({"total_bytes":0,"known_bytes":0,"complete":true,"degraded":false});
        value["proposed_release"] = json!({"structural_bytes":0,"eligible_bytes":0,"projected_local_bytes":0,"available":true});
        value["pending_release"]["total_bytes"] = json!(0);
        let fields = offload_status_fields(&value);
        for name in [
            "raw_media_bytes",
            "backup_only_bytes",
            "proposed_bytes",
            "eligible_bytes",
            "projected_local_bytes",
            "pending_release_bytes",
        ] {
            assert_eq!(fields[name], "0");
        }
        for invalid in [json!(-1), json!("0"), json!(true)] {
            value["raw_media"]["total_bytes"] = invalid;
            assert!(offload_status_line(&value).is_err());
        }
    }

    fn offload_status_fields(value: &Value) -> std::collections::BTreeMap<String, String> {
        offload_status_line(value)
            .unwrap()
            .split_whitespace()
            .filter_map(|word| word.split_once('='))
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect()
    }

    #[test]
    fn offload_status_renders_distinct_human_and_json_values_without_writing() {
        let journal = offload_status_fixture();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let ledger =
            solstone_core_offload::ledger_path_for_day(journal.path(), "20260101").unwrap();
        let before = fs::read(&ledger).unwrap();
        let config = journal.path().join("config/journal.json");
        assert!(!config.exists());

        let human = run_cli_with(
            &["offload".into(), "status".into()],
            journal.path(),
            &services,
        );
        assert_eq!(human.exit_code, 0);
        assert!(human.stdout.contains("raw_media_bytes=33 "));
        assert!(human.stdout.contains("pending_release_bytes=unavailable "));
        assert!(human.stdout.contains("backup_only_bytes=unavailable "));
        assert!(human.stdout.contains("raw_media_known_bytes=33 "));
        assert!(human.stdout.contains("backup_only_complete=False "));
        let machine = run_cli_with(
            &["offload".into(), "status".into(), "--json".into()],
            journal.path(),
            &services,
        );
        assert_eq!(machine.exit_code, 0);
        let value: Value = serde_json::from_str(&machine.stdout).unwrap();
        assert_eq!(value["raw_media"]["total_bytes"], 33);
        assert_eq!(value["raw_media"]["complete"], true);
        assert!(value["pending_release"]["total_bytes"].is_null());
        assert!(value["backup_only"]["total_bytes"].is_null());
        assert_eq!(value["backup_only"]["unbound_files"], 2);
        assert_eq!(value["backup_only"]["complete"], false);
        assert_eq!(value["proposed_release"]["available"], false);
        assert!(value["proposed_release"]["eligible_bytes"].is_null());
        assert!(value["device"].get("free_bytes").is_some());
        assert!(value["device"].get("total_bytes").is_some());
        assert_eq!(fs::read(ledger).unwrap(), before, "status is read-only");
        assert!(!config.exists(), "status must not create journal config");
    }

    #[test]
    fn borrowed_services_offload_refuses_before_work() {
        let journal = tempfile::tempdir().unwrap();
        set_offload(
            journal.path(),
            &Map::from_iter([
                ("enabled".into(), Value::Bool(true)),
                ("budget_bytes".into(), Value::Null),
                ("floor_bytes".into(), Value::Null),
            ]),
        )
        .unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);

        let normal = run_cli_with(&["offload".into(), "run".into()], journal.path(), &services);
        assert_eq!(normal.exit_code, 1);
        assert_eq!(
            normal.stdout,
            "offload_status=held reason=owned_operation_required\n"
        );
        let dry_run = run_cli_with(
            &["offload".into(), "run".into(), "--dry-run".into()],
            journal.path(),
            &services,
        );
        assert_eq!(dry_run.exit_code, 1);
        assert_eq!(
            dry_run.stdout,
            "offload_status=held reason=dry_run_unavailable\n"
        );
    }

    #[test]
    fn offload_restore_conflicts_and_invalid_days_are_body_errors() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        for (args, message) in [
            (
                vec!["offload".into(), "restore".into()],
                "Provide a day or --all.",
            ),
            (
                vec![
                    "offload".into(),
                    "restore".into(),
                    "20260101".into(),
                    "--all".into(),
                ],
                "Use either a day or --all, not both.",
            ),
            (
                vec!["offload".into(), "restore".into(), "20260230".into()],
                "Invalid day.",
            ),
        ] {
            let output = run_cli_with(&args, journal.path(), &services);
            assert_eq!(output.exit_code, 1);
            assert_eq!(output.stderr, format!("Error: {message}\n"));
        }
    }

    #[test]
    fn offload_restore_exit_codes_and_json_follow_the_owner_result() {
        assert_eq!(
            offload_restore_result(offload_result("ok", None), false).exit_code,
            0
        );
        assert_eq!(
            offload_restore_result(offload_result("no_op", Some("nothing_to_restore")), false)
                .exit_code,
            0
        );
        for status in ["refused", "degraded", "error"] {
            assert_eq!(
                offload_restore_result(offload_result(status, Some("failed")), false).exit_code,
                1
            );
        }
        let json = offload_restore_result(offload_result("ok", None), true);
        let value: Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(value["bytes_restored"], 40);
        assert_eq!(value["reason"], Value::Null);
        let mut held = offload_result("degraded", Some("restore_held"));
        let cause = "Repair(CatalogChanged); settlement native reason=unsettled_transaction";
        held.reason_detail = Some(cause.into());
        let output = offload_restore_result(held, true);
        let value: Value = serde_json::from_str(&output.stdout).unwrap();
        assert_eq!(output.exit_code, 1);
        assert_eq!(value["reason"], "restore_held");
        assert_eq!(value["reason_detail"], cause);
        assert_eq!(value["bytes_restored"], 40);
        assert_eq!(value["error_text"], Value::Null);
        // Each file it couldn't read is named, with what the tool said.
        let said = "20260101/_default/110000_001/a.webm: no answer";
        let step = copy::text("journal.cli.backup.offload.restore.step.unreadable");
        let support = copy::text("journal.cli.backup.step.support");
        let again = way_out::restore_step_text(solstone_core_offload::restore::RestoreStep::Again);
        let keep = way_out::restore_step_text(solstone_core_offload::restore::RestoreStep::Keep);
        let room = way_out::restore_step_text(solstone_core_offload::restore::RestoreStep::Space);
        let six = "6 files couldn't be read from your backup";
        let mut some = offload_result("degraded", Some("file_unreadable"));
        some.error_text = Some(said.into());
        for (reason, unreadable, adds) in [
            ("file_unreadable", 6, vec![said, &step, &support]),
            ("restore_held", 6, vec![six, said, &step, &support]),
            ("legacy_review_held", 6, vec![six, said, &step, &support]),
            ("legacy_read_failed", 6, vec![said, &step, &support]),
            ("restore_held", 0, vec![said, &again, &support]),
            ("auth_failed", 0, vec![said, &keep, &support]),
            ("insufficient_free_space", 0, vec![said, &room, &support]),
            ("locked", 0, vec![said, &support]),
        ] {
            some.reason = Some(reason.into());
            some.files_unreadable = unreadable;
            let plain = offload_restore_result(some.clone(), false);
            let mut lines = plain.stdout.lines();
            let first = lines.next().unwrap();
            assert_eq!(first.contains(six), reason == "file_unreadable", "{first}");
            assert_eq!(lines.collect::<Vec<_>>(), adds, "{reason}");
            let json = offload_restore_result(some.clone(), true);
            let value: Value = serde_json::from_str(&json.stdout).unwrap();
            assert_eq!(value["error_text"], said);
            assert_eq!(value["files_unreadable"], unreadable);
        }
    }

    #[test]
    fn offload_parser_owns_wrong_options_and_unknown_subcommands() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        for args in [
            vec!["offload".into(), "run".into(), "--json".into()],
            vec!["offload".into(), "status".into(), "--dry-run".into()],
            vec!["offload".into(), "wat".into()],
        ] {
            let output = run_cli_with(&args, journal.path(), &services);
            assert_eq!(output.exit_code, 2);
            assert!(output.stderr.starts_with(OFFLOAD_USAGE));
        }
        let help = run_cli(&["offload".into(), "--help".into()], journal.path());
        assert_eq!(help.output().0, OFFLOAD_USAGE);
    }

    #[test]
    fn parser_accepts_repeated_boolean_flags_idempotently() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        for args in [
            vec![
                "offload".into(),
                "status".into(),
                "--json".into(),
                "--json".into(),
            ],
            vec![
                "offload".into(),
                "run".into(),
                "--dry-run".into(),
                "--dry-run".into(),
            ],
            vec![
                "offload".into(),
                "restore".into(),
                "--all".into(),
                "--all".into(),
                "--json".into(),
                "--json".into(),
            ],
        ] {
            assert_ne!(
                run_cli_with(&args, journal.path(), &services).exit_code,
                2,
                "valid repeated flags: {args:?}"
            );
        }
    }

    #[test]
    fn parser_honors_terminator_and_reports_the_owning_usage_scope() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);

        let day = run_cli_with(
            &[
                "offload".into(),
                "restore".into(),
                "--".into(),
                "20260101".into(),
            ],
            journal.path(),
            &services,
        );
        assert_eq!(day.exit_code, 0);

        for (args, usage) in [
            (vec!["status".into(), "--".into(), "extra".into()], USAGE),
            (vec!["destination".into(), "wat".into()], DESTINATION_USAGE),
            (vec!["offload".into(), "wat".into()], OFFLOAD_USAGE),
            (
                vec!["recovery-key".into(), "wat".into()],
                RECOVERY_KEY_USAGE,
            ),
        ] {
            let output = run_cli_with(&args, journal.path(), &services);
            assert_eq!(output.exit_code, 2);
            assert!(output.stderr.starts_with(usage));
        }
    }

    #[test]
    fn destination_payload_rejects_every_required_field_and_trims_both_backends() {
        for (value, message) in [
            (json!({}), "Missing repository."),
            (json!({"repository":"repo"}), "Missing backend."),
            (
                json!({"repository":"repo", "backend":"azure"}),
                "Unsupported backend.",
            ),
            (
                json!({"repository":"repo", "backend":"s3"}),
                "Missing credentials.",
            ),
            (
                json!({"repository":"repo", "backend":"s3", "credentials":{"secret_access_key":"key"}}),
                "Missing credential: access_key_id.",
            ),
            (
                json!({"repository":"repo", "backend":"s3", "credentials":{"access_key_id":"access"}}),
                "Missing credential: secret_access_key.",
            ),
            (
                json!({"repository":"repo", "backend":"b2", "credentials":{"account_key":"key"}}),
                "Missing credential: account_id.",
            ),
            (
                json!({"repository":"repo", "backend":"b2", "credentials":{"account_id":"account"}}),
                "Missing credential: account_key.",
            ),
        ] {
            assert_eq!(
                destination_from_payload(&payload(value)),
                Err(message.into())
            );
        }
        let s3 = destination_from_payload(&payload(json!({
            "repository":"  s3:bucket/prefix  ", "backend":" s3 ",
            "credentials":{"access_key_id":" access ","secret_access_key":" key "}
        })))
        .unwrap();
        assert_eq!(s3.repository, "s3:bucket/prefix");
        assert_eq!(s3.backend, "s3");
        assert_eq!(s3.credentials["access_key_id"], "access");
        let b2 = destination_from_payload(&payload(json!({
            "repository":" b2:bucket/prefix ", "backend":" b2 ",
            "credentials":{"account_id":" account ","account_key":" key "}
        })))
        .unwrap();
        assert_eq!(b2.repository, "b2:bucket/prefix");
        assert_eq!(b2.backend, "b2");
        assert_eq!(b2.credentials["account_key"], "key");
    }

    #[test]
    fn destination_set_saves_only_what_can_be_used_and_maps_status_exits() {
        for (code, reason, exit_code) in [
            (0, "repo_exists", 0),
            (10, "repo_missing", 0),
            (11, "locked", 0),
            (12, "repository_key_refused", 1),
            (124, "timeout", 1),
            (1, "unreachable", 1),
        ] {
            let journal = tempfile::tempdir().unwrap();
            if code == 0 {
                generate_and_store_keys(journal.path()).unwrap();
            }
            let runner = CodeRunner::new(VecDeque::from([code]));
            let http = UnusedHttp;
            let clock = FixedClock;
            let maintenance = UnusedMaintenance;
            let services = services_with_runner(&runner, &http, &clock, &maintenance);
            let output =
                destination_set_from_payload(journal.path(), &services, &s3_payload(), || {
                    Ok(PathBuf::from("/fixture/bin/restic"))
                });
            assert_eq!(output.exit_code, exit_code);
            let value: Value = serde_json::from_str(&output.stdout).unwrap();
            assert_eq!(value["reason_code"], reason);
            assert_eq!(value["saved"], exit_code == 0);
            assert_eq!(
                get_destination(journal.path()).unwrap().is_some(),
                exit_code == 0
            );
        }
    }

    #[test]
    fn a_refused_destination_stays_one_answer_with_what_the_storage_said() {
        struct Refuses;
        impl ToolRunner for Refuses {
            fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                Ok(ToolOutput {
                    returncode: 1,
                    stdout: vec![],
                    stderr:
                        b"Fatal: unable to open config file: Stat: Access Denied (made-up-secret)\n"
                            .to_vec(),
                })
            }
        }
        let journal = tempfile::tempdir().unwrap();
        let (http, clock, maintenance) = (UnusedHttp, FixedClock, UnusedMaintenance);
        let services = services_with_runner(&Refuses, &http, &clock, &maintenance);
        let output = destination_set_from_payload(
            journal.path(),
            &services,
            &payload(
                json!({"repository":"s3:s3.example.invalid/bucket","backend":"s3",
                "credentials":{"access_key_id":"made-up-id","secret_access_key":"made-up-secret"}}),
            ),
            || Ok(PathBuf::from("/fixture/bin/restic")),
        );
        assert_eq!(output.exit_code, 1);
        assert_eq!(output.stderr, "");
        let answer: Value = serde_json::from_str(&output.stdout).unwrap();
        assert_eq!(answer["reason_code"], "access");
        assert_eq!(answer["saved"], false);
        let said = answer["error_text"].as_str().unwrap();
        assert!(said.contains("Access Denied"), "{said}");
        assert!(!output.stdout.contains("made-up-secret"));
    }

    #[test]
    fn credentials_that_can_read_but_not_write_get_the_sentence_about_them() {
        /// Finds nothing there, then isn't let in to set a backup up.
        struct ReadsOnly;
        impl ToolRunner for ReadsOnly {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                let writes = request.argv.iter().any(|arg| arg == "init");
                Ok(ToolOutput {
                    returncode: if writes { 1 } else { 10 },
                    stdout: vec![],
                    stderr: if writes {
                        b"Fatal: create repository failed: Access Denied\n".to_vec()
                    } else {
                        vec![]
                    },
                })
            }
        }
        let journal = journal_with_own_storage_on();
        let (http, clock, maintenance) = (UnusedHttp, FixedClock, UnusedMaintenance);
        let services = services_with_runner(&ReadsOnly, &http, &clock, &maintenance);
        let wanted = destination_from_payload(&payload(json!({"repository":"s3:host/bucket/new",
            "backend":"s3","credentials":{"access_key_id":"NEW","secret_access_key":"NEW-SECRET"}})))
        .unwrap();
        let run = destination_edit(
            journal.path(),
            &services,
            &wanted,
            &get_backup_config(journal.path()).unwrap(),
            EditConfirmations {
                new_repository: true,
                ..EditConfirmations::default()
            },
            || Ok(PathBuf::from("/fixture/bin/restic")),
        );
        assert_eq!(run.exit_code, 1);
        assert!(
            run.stderr.contains(&destination_reason_text("access")),
            "{}",
            run.stderr
        );
        assert!(run.stderr.contains("Access Denied"), "{}", run.stderr);
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:host/bucket/old"
        );
    }

    #[test]
    fn turning_off_says_when_backup_is_already_off_and_goes_on_with_a_half_finished_one() {
        let journal = tempfile::tempdir().unwrap();
        let line = copy::text("journal.cli.backup.teardown.already.off");
        for off in [&["off"][..], &["off", "--yes"]] {
            let off: Vec<_> = off.iter().map(|&word| word.to_owned()).collect();
            let CliOutcome::Rendered(run) = run_cli(&off, journal.path()) else {
                panic!("nothing to turn off")
            };
            assert_eq!((run.stdout, run.exit_code), (format!("{line}\n"), 0));
        }

        // What a turn-off that stopped partway leaves behind.
        let note = solstone_core_backup::teardown_recovery_path(journal.path());
        fs::create_dir_all(note.parent().unwrap()).unwrap();
        fs::write(&note, b"{}").unwrap();
        assert!(!already_off(journal.path()));
        let storage = tempfile::tempdir().unwrap();
        set_test_destination(storage.path());
        assert!(!already_off(storage.path()));
        // A folder that isn't there says nothing about a backup.
        assert!(!already_off(&journal.path().join("elsewhere")));
    }

    /// Turns backup on, with storage of its own, while a destination is checked.
    struct TurnsOn<'a>(&'a Path);

    impl ToolRunner for TurnsOn<'_> {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            if !is_enabled(self.0) {
                let mut other = s3_payload();
                other["repository"] = json!("s3:bucket/on-now");
                generate_and_store_keys(self.0).unwrap();
                set_destination(self.0, &destination_from_payload(&other).unwrap()).unwrap();
                set_enabled(self.0, true).unwrap();
            }
            Ok(ToolOutput {
                returncode: 10,
                stdout: vec![],
                stderr: vec![],
            })
        }
    }

    #[test]
    fn a_first_destination_never_replaces_one_turned_on_while_it_was_checked() {
        let journal = tempfile::tempdir().unwrap();
        let runner = TurnsOn(journal.path());
        let (http, clock, maintenance) = (UnusedHttp, FixedClock, UnusedMaintenance);
        let services = services_with_runner(&runner, &http, &clock, &maintenance);
        let output = destination_set_from_payload(journal.path(), &services, &s3_payload(), || {
            Ok(PathBuf::from("/fixture/bin/restic"))
        });
        assert_eq!(output.exit_code, 1);
        assert!(
            output.stderr.contains(CONFIRM_NEW_REPOSITORY),
            "{}",
            output.stderr
        );
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:bucket/on-now"
        );
    }

    #[test]
    fn turning_on_says_why_it_stopped_wherever_it_stopped() {
        use solstone_core_backup_runtime::DestinationStatus;
        let found = |reason_code, repo_exists| DestinationStatus {
            reachable: true,
            repo_exists,
            reason_code,
            message_id: "",
            error_text: None,
        };
        let key = |returncode, reason_code| {
            RepoError::Key(ResticKeyError {
                returncode,
                reason_code,
                error_text: Some("Stat: made up".into()),
            })
        };
        let id = "journal.cli.backup.enable.refused.";
        for (error, words) in [
            (key(124, "timeout"), "timeout"),
            (key(11, "locked"), "locked"),
            (key(124, "credentials_refused"), "auth.failed"),
            (key(1, "access"), "access"),
            (RepoError::Unusable(found("timeout", false)), "timeout"),
            (RepoError::Unusable(found("locked", true)), "locked"),
            (RepoError::Unusable(found("auth_failed", true)), "other"),
            (
                RepoError::Unusable(found("credentials_refused", false)),
                "auth.failed",
            ),
            (RepoError::Unusable(found("access", false)), "access"),
            (RepoError::Unusable(found("unreachable", false)), "other"),
            (RepoError::HalfMade, "setup.cut.short"),
        ] {
            let said = init_error(OwnSetupRefusal::Failed(error)).stderr;
            assert!(
                said.contains(&copy::text(&format!("{id}{words}"))),
                "{said}"
            );
        }
    }

    /// Storage only the recovery key opens, with a backup in it.
    struct ExistingBackup(RefCell<u32>);

    impl ToolRunner for ExistingBackup {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            let listing = request.argv.iter().any(|word| word == "list");
            let first = std::mem::replace(&mut *self.0.borrow_mut(), 1) == 0;
            Ok(ToolOutput {
                returncode: if first { 12 } else { 0 },
                stdout: if listing { b"ab12\n".to_vec() } else { vec![] },
                stderr: vec![],
            })
        }
    }

    #[test]
    fn a_backup_already_there_names_the_flags_that_use_it() {
        let journal = tempfile::tempdir().unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        let runner = ExistingBackup(RefCell::new(0));
        let (http, clock, maintenance) = (UnusedHttp, FixedClock, UnusedMaintenance);
        let services = services_with_runner(&runner, &http, &clock, &maintenance);
        let ensure = || Ok(PathBuf::from("/fixture/bin/restic"));
        let set = destination_set_from_payload(journal.path(), &services, &s3_payload(), ensure);
        assert_eq!(set.exit_code, 0);
        let value: Value = serde_json::from_str(&set.stdout).unwrap();
        assert_eq!(value["reason_code"], "existing_backup");
        assert_eq!(value["saved"], true);
        let flag = "backup enable --use-existing-backup";
        assert!(value["message"].as_str().unwrap().contains(flag));

        set_recovery_key_confirmed(journal.path(), true).unwrap();
        runner.0.replace(0);
        let turn_on = |yes: bool| {
            enable_with(
                journal.path(),
                &services,
                "",
                ensure,
                |destination, daily, recovery, restic| {
                    init_own_repository(
                        journal.path(),
                        &runner,
                        destination,
                        daily,
                        recovery,
                        restic,
                        yes,
                    )
                    .map(drop)
                },
            )
        };
        let refused = turn_on(false);
        assert_eq!(refused.exit_code, 1);
        assert!(refused.stderr.contains(flag), "{}", refused.stderr);
        assert!(!is_enabled(journal.path()));
        runner.0.replace(0);
        assert_eq!(turn_on(true).exit_code, 0);
        assert!(is_enabled(journal.path()));

        let both = [CONFIRM_NEW_REPOSITORY, USE_EXISTING_BACKUP];
        let edit = destination_reason_text("existing_backup");
        assert!(both.iter().all(|flag| edit.contains(flag)), "{edit}");
    }

    #[test]
    fn destination_set_takes_each_flag_once_in_either_order() {
        let parse = |flags: &[&str]| {
            edit_confirmations(
                &flags
                    .iter()
                    .map(|flag| (*flag).to_owned())
                    .collect::<Vec<_>>(),
            )
            .map(|said| (said.new_repository, said.existing_backup))
        };
        let (new, existing) = (CONFIRM_NEW_REPOSITORY, USE_EXISTING_BACKUP);
        assert_eq!(parse(&[]), Some((false, false)));
        assert_eq!(parse(&[new]), Some((true, false)));
        assert_eq!(parse(&[existing]), Some((false, true)));
        assert_eq!(parse(&[new, existing]), Some((true, true)));
        assert_eq!(parse(&[existing, new]), Some((true, true)));
        assert_eq!(parse(&[new, new]), None);
        assert_eq!(parse(&["--force"]), None);
    }

    #[test]
    fn destination_set_tool_failure_keeps_destination_without_status_or_daily_key() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let output = destination_set_from_payload(journal.path(), &services, &s3_payload(), || {
            Err("restic unavailable".into())
        });
        assert_eq!(output.stdout, "");
        assert_eq!(output.exit_code, 1);
        let explanation = |id| copy::strings(id, [("error", "restic unavailable")]);
        assert!(output.stderr.contains(&explanation(
            "journal.cli.backup.destination.saved.unchecked"
        )));
        let concurrent = tempfile::tempdir().unwrap();
        let root = concurrent.path();
        let output = destination_set_from_payload(root, &services, &s3_payload(), || {
            generate_and_store_keys(root).unwrap();
            let mut other = destination_from_payload(&s3_payload()).unwrap();
            other.repository = "s3:bucket/other".into();
            set_destination(root, &other).unwrap();
            solstone_core_backup::set_mode(root, "byo").unwrap();
            set_enabled(root, true).unwrap();
            Err("restic unavailable".into())
        });
        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.is_empty());
        assert_eq!(
            get_destination(root).unwrap().unwrap().repository,
            "s3:bucket/other"
        );
        assert!(
            output
                .stderr
                .contains(&explanation("journal.cli.backup.destination.concurrent"))
        );
        assert!(get_destination(journal.path()).unwrap().is_some());
        let config = get_backup_config(journal.path()).unwrap();
        assert!(config.get("daily_key").is_none_or(Value::is_null));
    }

    #[test]
    fn destination_set_key_and_validation_failures_keep_destination_without_status() {
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let key_failure = tempfile::tempdir().unwrap();
        fs::create_dir_all(key_failure.path().join("config")).unwrap();
        fs::write(
            key_failure.path().join("config/journal.json"),
            serde_json::to_vec(&json!({"backup":{"daily_key":"daily","recovery_key":"bad"}}))
                .unwrap(),
        )
        .unwrap();
        let runner = UnusedRunner;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let output =
            destination_set_from_payload(key_failure.path(), &services, &s3_payload(), || {
                panic!("key failure must precede tool acquisition")
            });
        assert!(output.stdout.is_empty());
        assert!(get_destination(key_failure.path()).unwrap().is_some());

        let validation_failure = tempfile::tempdir().unwrap();
        let runner = WontStart;
        let services = services_with_runner(&runner, &http, &clock, &maintenance);
        let output = destination_set_from_payload(
            validation_failure.path(),
            &services,
            &s3_payload(),
            || Ok(PathBuf::from("/fixture/bin/restic")),
        );
        assert!(output.stdout.is_empty());
        assert!(
            get_destination(validation_failure.path())
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn invalid_destination_payload_never_mutates_the_journal() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let before = fs::read_dir(journal.path()).unwrap().count();
        let output = destination_set_from_payload(
            journal.path(),
            &services,
            &payload(json!({"repository":"repo", "backend":"s3", "credentials":[]})),
            || panic!("invalid input must not acquire restic"),
        );
        assert_eq!(output.stderr, "Error: Missing credentials.\n");
        assert_eq!(fs::read_dir(journal.path()).unwrap().count(), before);
    }

    #[test]
    fn a_repository_without_its_backend_prefix_never_mutates_the_journal() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let before = fs::read_dir(journal.path()).unwrap().count();
        let output = destination_set_from_payload(
            journal.path(),
            &services,
            &payload(json!({"repository":"solstone-backup", "backend":"b2",
                "credentials":{"account_id":"id","account_key":"key"}})),
            || panic!("a refused repository must not acquire restic"),
        );
        assert_eq!(
            output.stderr,
            "Error: The repository must start with b2: (for example b2:your-bucket:journal).\n"
        );
        assert_eq!(fs::read_dir(journal.path()).unwrap().count(), before);
    }

    #[test]
    fn restore_requires_a_recovery_key_and_uses_exact_owner_messages() {
        let recorder = solstone_core_backup_runtime::test_support::RestoreRecorderSpy::new();
        for recovery_key in [Value::Null, Value::String("   ".into())] {
            let mut input = s3_payload();
            input.insert("recovery_key".into(), recovery_key);
            let output = restore_from_payload(
                &input,
                |_, _| panic!("missing recovery key must not restore"),
                false,
            );
            assert_eq!(output.stderr, "Error: Missing recovery_key.\n");
        }
        assert!(
            recorder.calls().is_empty(),
            "request validation is unrecorded"
        );

        let outcome = |status: &str, reason_code: Option<&str>, counters: Option<u64>| {
            publish_restore_outcome(
                Path::new("/unused"),
                &FixedClock,
                &recorder,
                RestoreDraft {
                    status: status.into(),
                    reason_code: reason_code.map(str::to_owned),
                    integrity_ok: false,
                    resumable: false,
                    files_expected: counters,
                    files_restored: counters,
                    bytes_expected: counters,
                    bytes_restored: counters,
                    error_text: None,
                    untold: None,
                },
            )
        };
        let mut input = s3_payload();
        input.insert(
            "recovery_key".into(),
            Value::String(" recovery-key ".into()),
        );
        let trimmed = restore_from_payload(
            &input,
            |_, recovery_key| {
                assert_eq!(recovery_key, "recovery-key");
                outcome("error", Some("timeout"), None)
            },
            false,
        );
        assert_eq!(
            trimmed.stderr,
            "Error: restore failed: it ran too long and stopped; files_expected=unknown, files_restored=unknown, bytes_expected=unknown, bytes_restored=unknown.\nget help: https://support.solstone.app/\n"
        );
        assert_eq!(
            restore_result(outcome("error", Some("timeout"), Some(42)), false).stderr,
            "Error: restore failed: it ran too long and stopped; files_expected=42, files_restored=42, bytes_expected=42, bytes_restored=42.\nget help: https://support.solstone.app/\n"
        );
        assert_eq!(
            restore_result(
                outcome("degraded", Some("integrity_unverified"), Some(42)),
                false,
            )
            .stderr,
            "Error: restore finished with a problem: files_expected=42, files_restored=42, bytes_expected=42, bytes_restored=42; the check afterward couldn't confirm the backup is intact, so your journal isn't set to the backup (reason_code=integrity_unverified).\nget help: https://support.solstone.app/\n"
        );
        assert_eq!(
            restore_result(
                outcome("degraded", Some("integrity_failed"), Some(42)),
                false
            )
            .stderr,
            "Error: restore finished with a problem: files_expected=42, files_restored=42, bytes_expected=42, bytes_restored=42; the backup failed its integrity check and may be damaged, so your journal isn't set to the backup (reason_code=integrity_failed).\nget help: https://support.solstone.app/\n"
        );
        let mut ok = outcome("ok", None, Some(42));
        ok.integrity_ok = true;
        ok.resumable = true;
        assert_eq!(
            restore_result(ok, false).stdout,
            "restore complete: files_expected=42, files_restored=42, bytes_expected=42, bytes_restored=42, integrity_ok=True, resumable=True.\n"
        );
        let summary_missing = outcome("degraded", Some("restore_summary_missing"), None);
        assert_eq!(
            restore_result(summary_missing, false).stderr,
            "Error: restore finished with a problem: files_expected=unknown, files_restored=unknown, bytes_expected=unknown, bytes_restored=unknown; restore summary was missing or malformed (reason_code=restore_summary_missing).\nget help: https://support.solstone.app/\n"
        );

        let mut said = outcome("error", Some("timeout"), Some(42));
        said.error_text = Some("synthetic: no route".into());
        assert!(
            restore_result(said.clone(), false)
                .stderr
                .ends_with(".\nsynthetic: no route\nget help: https://support.solstone.app/\n")
        );
        let json: Value = serde_json::from_str(&restore_result(said, true).stdout).unwrap();
        assert_eq!(json["error_text"], "synthetic: no route");
        // The words are the whole cause here, so there is nothing more to open.
        let space = outcome("error", Some("insufficient_free_space"), None);
        assert_eq!(restore_result(space, false).stderr.lines().count(), 1);
    }

    #[test]
    fn restore_json_uses_the_shared_argv_fixture_and_records_one_attempt() {
        let journal = tempfile::tempdir().expect("journal");
        let key = solstone_core_backup::generate_recovery_key().expect("key");
        let runner = solstone_core_backup_runtime::test_support::ArgvResticFixture::new(
            "[{\"id\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"time\":\"2026-01-01T00:00:00.000000000+00:00\",\"paths\":[\"/journal\"],\"summary\":{\"total_files_processed\":4}}]",
            ToolOutput {
                returncode: 0,
                stdout: b"[{\"message_type\":\"summary\",\"total_files\":4,\"files_restored\":4,\"total_bytes\":12,\"bytes_restored\":12}]".to_vec(),
                stderr: vec![],
            },
            ToolOutput {
                returncode: 0,
                stdout: vec![],
                stderr: vec![],
            },
        );
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = SuccessfulMaintenance;
        let services = BackupServices {
            runner: &runner,
            http: &http,
            clock: &clock,
            restic: Some((Path::new("/fixture/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: &maintenance,
        };
        let recorder = solstone_core_backup_runtime::test_support::RestoreRecorderSpy::new();
        let mut input = s3_payload();
        input.insert("recovery_key".into(), Value::String(key));

        let output = restore_from_payload(
            &input,
            |destination, recovery_key| {
                solstone_core_backup_runtime::restore::restore_during_setup(
                    journal.path(),
                    &services,
                    &recorder,
                    destination,
                    recovery_key,
                )
            },
            true,
        );

        assert_eq!(output.exit_code, 0);
        let rendered: Value = serde_json::from_str(&output.stdout).expect("restore json");
        assert_eq!(rendered["status"], "ok");
        assert_eq!(rendered["reason_code"], Value::Null);
        assert_eq!(rendered["recording_failure"], Value::Null);
        assert_eq!(
            rendered["files_expected"],
            if cfg!(target_os = "linux") {
                Value::Null
            } else {
                json!(4)
            }
        );
        assert_eq!(rendered["bytes_restored"], 12);
        assert_eq!(recorder.calls().len(), 1);
        let mut restore_argv = vec![
            "restore".into(),
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef:/journal".into(),
            "--target".into(),
            if cfg!(windows) {
                journal.path().to_owned()
            } else {
                journal.path().canonicalize().unwrap()
            }
            .display()
            .to_string(),
            "--exclude".into(),
            "/health/supervisor.process_instance".into(),
            "--exclude".into(),
            "/health/callosum.pipe-*".into(),
        ];
        #[cfg(not(target_os = "ios"))]
        restore_argv.extend([
            "--exclude".into(),
            "/health/whole-journal-restore.json".into(),
            "--exclude".into(),
            "/health/!solstone-claim-00000000-*".into(),
        ]);
        #[cfg(target_os = "linux")]
        restore_argv.extend(["--exclude".into(), "backup-activity.lock".into()]);
        restore_argv.push("--json".into());
        assert_eq!(
            runner
                .calls()
                .iter()
                .map(|argv| solstone_core_backup_runtime::test_support::without_copy_excludes(argv))
                .collect::<Vec<_>>(),
            vec![
                vec!["snapshots".into(), "--json".into()],
                restore_argv,
                vec!["check".into()],
            ]
        );
        assert!(runner.refusals().is_empty());
    }

    #[test]
    fn destination_and_restore_positionals_use_their_own_usage_scopes() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        for (args, usage) in [
            (
                vec!["destination".into(), "set".into(), "extra".into()],
                DESTINATION_USAGE,
            ),
            (vec!["restore".into(), "extra".into()], USAGE),
        ] {
            let output = run_cli_with(&args, journal.path(), &services);
            assert_eq!(output.exit_code, 2);
            assert!(output.stderr.starts_with(usage));
        }
    }

    #[test]
    fn enable_without_destination_refuses_before_tool_acquisition() {
        let journal = tempfile::tempdir().unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let output = enable_with(
            journal.path(),
            &services,
            "",
            || panic!("destination failure must not acquire restic"),
            |_, _, _, _| panic!("destination failure must not initialize"),
        );
        assert_eq!(
            output.stderr,
            "Error: Set a destination first: solstone journal backup destination set\n"
        );
    }

    #[test]
    fn enable_confirmed_full_keys_initializes_then_enables() {
        let journal = tempfile::tempdir().unwrap();
        set_test_destination(journal.path());
        generate_and_store_keys(journal.path()).unwrap();
        set_recovery_key_confirmed(journal.path(), true).unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let order = RefCell::new(vec![]);
        let output = enable_with(
            journal.path(),
            &services,
            "",
            || {
                order.borrow_mut().push("ensure");
                Ok(PathBuf::from("/fixture/bin/restic"))
            },
            |_, _, _, _| {
                order.borrow_mut().push("init");
                Ok(())
            },
        );
        assert_eq!(output.stdout, "Backup enabled.\n");
        assert_eq!(&*order.borrow(), &["ensure", "init"]);
        assert!(is_enabled(journal.path()));
    }

    #[test]
    fn custody_enable_after_clear_keeps_the_verified_recovery_key() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let old = generate_and_store_keys(root).unwrap();
        set_recovery_key_confirmed(root, true).unwrap();
        solstone_core_backup::clear_backup_config(root).unwrap();
        set_test_destination(root);
        let result = enable_with(
            root,
            &unconfigured_services(&UnusedRunner, &UnusedHttp, &FixedClock, &UnusedMaintenance),
            "",
            || Ok(PathBuf::from("/fixture/bin/restic")),
            |_, daily, recovery, _| {
                assert_ne!(daily, old.daily_key);
                assert_eq!(recovery, old.recovery_key);
                Ok(())
            },
        );
        assert_eq!(result.exit_code, 0);
        assert!(is_enabled(root));
    }

    #[test]
    fn enable_daily_only_deliberately_enables_locked_and_auth_failed_repositories() {
        for code in [11, 12] {
            let journal = daily_only_journal();
            let runner = CodeRunner::new(VecDeque::from([code]));
            let http = UnusedHttp;
            let clock = FixedClock;
            let maintenance = UnusedMaintenance;
            let services = services_with_runner(&runner, &http, &clock, &maintenance);
            let output = enable_with(
                journal.path(),
                &services,
                "",
                || Ok(PathBuf::from("/fixture/bin/restic")),
                |_, _, _, _| panic!("daily-only branch does not initialize"),
            );
            assert_eq!(output.stdout, "Backup enabled.\n");
            assert!(is_enabled(journal.path()));
            assert_eq!(*runner.1.borrow(), [Some(LOOK_LIMIT)]);
        }
    }

    #[test]
    fn enable_daily_only_refuses_missing_timeout_and_unreachable_without_inventing_keys() {
        for code in [10, 124, 1] {
            let journal = daily_only_journal();
            let runner = CodeRunner::new(VecDeque::from([code]));
            let http = UnusedHttp;
            let clock = FixedClock;
            let maintenance = UnusedMaintenance;
            let services = services_with_runner(&runner, &http, &clock, &maintenance);
            let output = enable_with(
                journal.path(),
                &services,
                "",
                || Ok(PathBuf::from("/fixture/bin/restic")),
                |_, _, _, _| panic!("daily-only refusal does not initialize"),
            );
            assert_eq!(
                output.stderr,
                "Error: Repository not found; pre-initialize it or set backup.recovery_key in config.\n"
            );
            assert!(!is_enabled(journal.path()));
            assert!(get_keys(journal.path()).unwrap().is_none());
        }
    }

    #[test]
    fn enable_empty_terminal_like_input_prints_grid_and_stays_disabled() {
        let journal = tempfile::tempdir().unwrap();
        set_test_destination(journal.path());
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let output = enable_with(
            journal.path(),
            &services,
            "",
            || panic!("empty confirmation must not acquire restic"),
            |_, _, _, _| panic!("empty confirmation must not initialize"),
        );
        let lines = output.stdout.lines().collect::<Vec<_>>();
        assert_eq!(
            lines[0],
            "Your recovery key (write it down - it is the only way to restore):"
        );
        assert!(lines[1..5].iter().all(|line| line.split(' ').count() == 4));
        assert_eq!(lines[5], "");
        assert_eq!(
            lines[6],
            "Confirm by piping the key back: solstone journal backup enable"
        );
        assert!(!is_enabled(journal.path()));
    }

    #[test]
    fn enable_confirmation_precedes_tool_and_preserves_keys_on_repeat() {
        let journal = tempfile::tempdir().unwrap();
        set_test_destination(journal.path());
        let keys = generate_and_store_keys(journal.path()).unwrap();
        let before = get_backup_config(journal.path()).unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let order = RefCell::new(vec![]);
        let output = enable_with(
            journal.path(),
            &services,
            &keys.recovery_key,
            || {
                assert!(
                    get_backup_config(journal.path()).unwrap()["confirmed_recovery_key"].as_bool()
                        == Some(true)
                );
                order.borrow_mut().push("ensure");
                Ok(PathBuf::from("/fixture/bin/restic"))
            },
            |_, _, _, _| {
                order.borrow_mut().push("init");
                Ok(())
            },
        );
        assert!(
            output
                .stdout
                .starts_with("Backup enabled. Your recovery key:\n")
        );
        assert_eq!(&*order.borrow(), &["ensure", "init"]);
        assert!(is_enabled(journal.path()));

        let second = tempfile::tempdir().unwrap();
        set_test_destination(second.path());
        let first = enable_with(
            second.path(),
            &services,
            "",
            || panic!("unconfirmed key display must not acquire restic"),
            |_, _, _, _| panic!("unconfirmed key display must not initialize"),
        );
        assert_eq!(first.exit_code, 0);
        // When it was last shown is the only thing that changes.
        let settings = || {
            let mut backup = get_backup_config(second.path()).unwrap();
            let shown = backup.remove("recovery_key_test").unwrap();
            assert!(shown["shown"].is_i64() && shown.get("tested").is_none());
            backup
        };
        let saved = settings();
        let repeated = enable_with(
            second.path(),
            &services,
            "",
            || panic!("repeated key display must not acquire restic"),
            |_, _, _, _| panic!("repeated key display must not initialize"),
        );
        assert_eq!(repeated.exit_code, 0);
        assert_eq!(settings(), saved);
        assert_ne!(before, saved);
    }

    /// Whoever types the key right after it was printed may have it from there.
    /// And typed here it's never a test of having it.
    #[test]
    fn a_printed_key_was_shown_and_a_typed_one_is_no_test() {
        let journal = tempfile::tempdir().unwrap();
        let journal = journal.path();
        set_test_destination(journal);
        let keys = generate_and_store_keys(journal).unwrap();
        let about = || {
            let about = get_backup_config(journal).unwrap();
            about.get("recovery_key_test").cloned().unwrap_or_default()
        };
        assert!(about().is_null());
        let shown = recovery_key_show(journal);
        assert_eq!(shown.exit_code, 0);
        assert!(about()["shown"].is_i64());
        let services =
            unconfigured_services(&UnusedRunner, &UnusedHttp, &FixedClock, &UnusedMaintenance);
        enable_with(
            journal,
            &services,
            &keys.recovery_key,
            || Err("tool unavailable".into()),
            |_, _, _, _| panic!("there's nothing to start it with"),
        );
        assert_eq!(
            get_backup_config(journal).unwrap()["confirmed_recovery_key"],
            true
        );
        assert!(about().get("tested").is_none());
        assert_eq!(
            solstone_core_backup::recovery_key_test(journal).unwrap(),
            None
        );
    }

    #[test]
    fn enable_confirmation_failures_keep_confirmation_before_init_and_do_not_use_friendly_tool_error()
     {
        for init_failure in [true, false] {
            let journal = tempfile::tempdir().unwrap();
            set_test_destination(journal.path());
            let keys = generate_and_store_keys(journal.path()).unwrap();
            let runner = UnusedRunner;
            let http = UnusedHttp;
            let clock = FixedClock;
            let maintenance = UnusedMaintenance;
            let services = unconfigured_services(&runner, &http, &clock, &maintenance);
            let output = enable_with(
                journal.path(),
                &services,
                &keys.recovery_key,
                || {
                    if init_failure {
                        Ok(PathBuf::from("/fixture/bin/restic"))
                    } else {
                        Err("tool unavailable".into())
                    }
                },
                |_, _, _, _| {
                    Err(OwnSetupRefusal::Failed(RepoError::Key(ResticKeyError {
                        returncode: 12,
                        reason_code: "auth_failed",
                        error_text: None,
                    })))
                },
            );
            assert_eq!(
                output.stderr,
                if init_failure {
                    "Error: Repository initialization failed (code=12).\nget help: https://support.solstone.app/\n"
                } else {
                    "Error: tool unavailable\n"
                }
            );
            assert!(
                get_backup_config(journal.path()).unwrap()["confirmed_recovery_key"].as_bool()
                    == Some(true)
            );
            assert!(!is_enabled(journal.path()));
        }
    }

    #[test]
    fn enable_mismatch_and_positionals_leave_backup_disabled() {
        let journal = tempfile::tempdir().unwrap();
        set_test_destination(journal.path());
        let keys = generate_and_store_keys(journal.path()).unwrap();
        let runner = UnusedRunner;
        let http = UnusedHttp;
        let clock = FixedClock;
        let maintenance = UnusedMaintenance;
        let services = unconfigured_services(&runner, &http, &clock, &maintenance);
        let mismatch = enable_with(
            journal.path(),
            &services,
            "not-the-entered-key",
            || panic!("mismatch must not acquire restic"),
            |_, _, _, _| panic!("mismatch must not initialize"),
        );
        assert_eq!(mismatch.stderr, "Error: Recovery key did not match.\n");
        assert!(!is_enabled(journal.path()));
        assert_eq!(get_keys(journal.path()).unwrap().unwrap(), keys);
        let positional = run_cli_with(
            &["enable".into(), "extra".into()],
            journal.path(),
            &services,
        );
        assert_eq!(positional.exit_code, 2);
        assert!(positional.stderr.starts_with(USAGE));
    }
}

#[cfg(test)]
mod resolution_tests {
    use super::*;

    /// Under a failure that left nothing on record.
    const ONLY_HELP: &str = "get help with this one.\nget help: https://support.solstone.app/\n";
    use serde_json::{Value, json};
    use solstone_core_backup::{
        record_backup_result, record_verification_result, set_mode, set_offload,
    };
    use solstone_core_backup_runtime::hosted_runtime::{HttpError, HttpRequest, HttpResponse};
    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    use solstone_core_backup_runtime::install_backup_tool_resolution_started_hook;
    use solstone_core_backup_runtime::{HttpTransport, ToolOutput, ToolRequest};
    #[cfg(unix)]
    use solstone_core_backup_runtime::{
        backup_journal_resolved_hook_armed, backup_path_resolution_attempts,
        install_backup_journal_resolved_hook, reset_backup_journal_resolved_hook,
        reset_backup_path_resolution_attempts,
    };
    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    use solstone_core_backup_runtime::{
        backup_record_failure_hook_armed, backup_record_failure_hook_consumed_target,
        backup_tool_resolution_started_hook_armed, install_backup_record_failure_hook,
        reset_backup_record_failure_hook, reset_backup_tool_resolution_started_hook,
    };
    use std::cell::{Cell, RefCell};

    fn run_cli_with_deps(
        args: &[String],
        journal: &Path,
        runner: &dyn ToolRunner,
        http: &dyn HttpTransport,
        executable: &Path,
    ) -> CliRun {
        super::run_cli_with_deps(
            args,
            journal,
            runner,
            http,
            &NativeRestoreRecorder,
            executable,
        )
    }
    use std::ffi::OsString;
    use std::fs;
    use std::io;
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    use std::os::unix::fs::MetadataExt;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    use std::rc::Rc;
    #[cfg(unix)]
    use std::sync::{LazyLock, Mutex};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(unix)]
    static CURRENT_DIRECTORY: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    #[cfg(unix)]
    struct CurrentDirectoryGuard(PathBuf);

    #[cfg(unix)]
    impl CurrentDirectoryGuard {
        fn change_to(path: &Path) -> Self {
            let original = std::env::current_dir().expect("working directory reads");
            std::env::set_current_dir(path).expect("working directory sets");
            Self(original)
        }
    }

    #[cfg(unix)]
    impl Drop for CurrentDirectoryGuard {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }

    struct RecordingRunner {
        programs: RefCell<Vec<OsString>>,
        argvs: RefCell<Vec<Vec<String>>>,
        on_first_call: RefCell<Option<Box<dyn FnOnce()>>>,
    }

    impl RecordingRunner {
        fn new() -> Self {
            Self {
                programs: RefCell::new(vec![]),
                argvs: RefCell::new(vec![]),
                on_first_call: RefCell::new(None),
            }
        }

        #[cfg(unix)]
        fn with_on_first_call(callback: impl FnOnce() + 'static) -> Self {
            Self {
                programs: RefCell::new(vec![]),
                argvs: RefCell::new(vec![]),
                on_first_call: RefCell::new(Some(Box::new(callback))),
            }
        }
    }

    impl ToolRunner for RecordingRunner {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            if let Some(out) = solstone_core_backup_runtime::test_support::dumped_settings(request)
            {
                return Ok(out);
            }
            if let Some(callback) = self.on_first_call.borrow_mut().take() {
                callback();
            }
            self.programs.borrow_mut().push(request.program.clone());
            self.argvs.borrow_mut().push(
                request
                    .argv
                    .iter()
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect(),
            );
            let name = Path::new(&request.program)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let version = request.argv.iter().any(|value| value == "version");
            let stdout = if version && name == "rclone" {
                "rclone v0.19.0\n".to_owned()
            } else if version {
                "restic 0.19.0\n".to_owned()
            } else {
                "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}\n".to_owned()
            };
            Ok(ToolOutput {
                returncode: 0,
                stdout: stdout.into_bytes(),
                stderr: vec![],
            })
        }
    }

    struct UnusedHttp;

    impl HttpTransport for UnusedHttp {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("BYO must not fetch broker credentials")
        }
    }

    struct BrokerHttp {
        calls: Cell<u32>,
    }

    impl BrokerHttp {
        fn new() -> Self {
            Self {
                calls: Cell::new(0),
            }
        }
    }

    impl HttpTransport for BrokerHttp {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            self.calls.set(self.calls.get() + 1);
            Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: serde_json::to_vec(&json!({
                    "access_key_id": "access",
                    "secret_access_key": "secret",
                    "session_token": "token",
                    "endpoint": "https://example.invalid",
                    "expires_at": "2099-01-01T00:00:00Z",
                }))
                .unwrap(),
            })
        }
    }

    fn write_file(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
    }

    fn build_fixture_tree(root: &Path, restic_bytes: &[u8], rclone_bytes: &[u8]) -> PathBuf {
        use solstone_core_installed_payload::{
            COMPILED_VERSION, INSTALLED_PAYLOAD_MANIFEST, PRODUCT, compiled_target,
            render_installed_payload,
        };
        let exe = root.join("bin/solstone");
        write_file(root, "bin/solstone", b"launcher");
        write_file(root, "lib/solstone-restic/restic", restic_bytes);
        write_file(root, "lib/solstone-rclone/rclone", rclone_bytes);
        let manifest = render_installed_payload(
            root,
            PRODUCT,
            COMPILED_VERSION,
            compiled_target(),
            "fixture-commit",
        )
        .unwrap();
        write_file(root, INSTALLED_PAYLOAD_MANIFEST, &manifest);
        exe
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[cfg(unix)]
    fn rclone_program(argvs: &[Vec<String>]) -> Option<String> {
        argvs.iter().find_map(|argv| {
            argv.windows(2).find_map(|pair| {
                pair[1]
                    .strip_prefix("rclone.program=")
                    .filter(|_| pair[0] == "-o")
                    .map(str::to_owned)
            })
        })
    }

    #[cfg(unix)]
    fn last_backup_reason(journal: &Path) -> Option<String> {
        get_backup_config(journal)
            .unwrap()
            .get("last_backup")
            .and_then(Value::as_object)
            .and_then(|backup| backup.get("error_reason"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    #[cfg(unix)]
    fn last_backup_status(journal: &Path) -> Option<String> {
        get_backup_config(journal)
            .unwrap()
            .get("last_backup")
            .and_then(Value::as_object)
            .and_then(|backup| backup.get("status"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    fn operated_journal_configured(
        broker_endpoint: &str,
        account_id: &str,
        instance_id: &str,
        bucket: &str,
        prefix: &str,
        broker_token: &str,
    ) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        set_mode(journal.path(), "operated").unwrap();
        set_enabled(journal.path(), true).unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        save_hosted_binding(
            journal.path(),
            &HostedBinding {
                broker_endpoint: broker_endpoint.into(),
                account_id: account_id.into(),
                instance_id: instance_id.into(),
                bucket: bucket.into(),
                prefix: prefix.into(),
                broker_token: broker_token.into(),
            },
        )
        .unwrap();
        journal
    }

    fn operated_journal() -> tempfile::TempDir {
        operated_journal_configured(
            "https://broker.example.invalid",
            "account",
            "instance",
            "bucket",
            "prefix",
            "token",
        )
    }

    #[cfg(any(unix, feature = "full-tests"))]
    fn byo_journal_configured(
        repository: &str,
        backend: &str,
        access_key: &str,
        secret_key: &str,
    ) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        solstone_core_backup::set_destination(
            journal.path(),
            &Destination {
                repository: repository.to_owned(),
                backend: backend.to_owned(),
                credentials: serde_json::Map::from_iter([
                    (
                        "access_key_id".to_owned(),
                        Value::String(access_key.to_owned()),
                    ),
                    (
                        "secret_access_key".to_owned(),
                        Value::String(secret_key.to_owned()),
                    ),
                ]),
            },
        )
        .unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        set_enabled(journal.path(), true).unwrap();
        journal
    }

    #[cfg(any(unix, feature = "full-tests"))]
    pub(super) fn byo_journal() -> tempfile::TempDir {
        byo_journal_configured("s3:bucket/prefix", "s3", "access", "secret")
    }

    #[cfg(unix)]
    fn journal_config_bytes(journal: &Path) -> Vec<u8> {
        fs::read(journal.join("config/journal.json")).expect("journal config reads")
    }

    #[cfg(unix)]
    fn assert_alias_resolved_once() {
        assert_eq!(backup_path_resolution_attempts(), 1);
        assert!(!backup_journal_resolved_hook_armed());
    }

    #[cfg(unix)]
    fn install_alias_retarget(
        alias: PathBuf,
        replacement: PathBuf,
        next_directory: PathBuf,
        after_retarget: impl FnOnce() + 'static,
    ) {
        install_backup_journal_resolved_hook(move || {
            fs::remove_file(&alias).expect("source alias removes");
            symlink(&replacement, &alias).expect("replacement alias creates");
            std::env::set_current_dir(&next_directory)
                .expect("working directory changes after admission");
            after_retarget();
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    fn install_tool_resolution_alias_retarget(
        alias: PathBuf,
        replacement: PathBuf,
        next_directory: PathBuf,
        after_retarget: impl FnOnce(&Path) + 'static,
    ) {
        install_backup_tool_resolution_started_hook(move |resolved_journal| {
            fs::remove_file(&alias).expect("source alias removes");
            symlink(&replacement, &alias).expect("replacement alias creates");
            std::env::set_current_dir(&next_directory)
                .expect("working directory changes after tool resolution starts");
            after_retarget(resolved_journal);
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[derive(Debug, PartialEq, Eq)]
    struct FileMetadataSnapshot {
        device: u64,
        inode: u64,
        file_type: fs::FileType,
        mode: u32,
        len: u64,
        mtime: i64,
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[derive(Debug, PartialEq, Eq)]
    struct ConfigStateSnapshot {
        journal_config_bytes: Vec<u8>,
        directory: FileMetadataSnapshot,
        entries: Vec<(String, FileMetadataSnapshot)>,
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    fn file_metadata_snapshot(path: &Path) -> FileMetadataSnapshot {
        let metadata = fs::symlink_metadata(path).expect("config metadata reads");
        FileMetadataSnapshot {
            device: metadata.dev(),
            inode: metadata.ino(),
            file_type: metadata.file_type(),
            mode: metadata.mode(),
            len: metadata.len(),
            mtime: metadata.mtime(),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    fn config_state_snapshot(journal: &Path) -> ConfigStateSnapshot {
        let config = journal.join("config");
        let mut entries: Vec<_> = fs::read_dir(&config)
            .expect("config directory reads")
            .map(|entry| {
                let entry = entry.expect("config entry reads");
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    file_metadata_snapshot(&entry.path()),
                )
            })
            .collect();
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        ConfigStateSnapshot {
            journal_config_bytes: journal_config_bytes(journal),
            directory: file_metadata_snapshot(&config),
            entries,
        }
    }

    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn assert_restic_unavailable_output(output: &CliRun) {
        assert_eq!(output.stdout, "");
        assert_eq!(
            output.stderr,
            format!(
                "Error: Backup failed: the restic backup program isn't available.\n{ONLY_HELP}"
            )
        );
        assert_eq!(output.exit_code, 1);
    }

    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn assert_rclone_unavailable_output(output: &CliRun) {
        assert_eq!(output.stdout, "");
        assert_eq!(
            output.stderr,
            format!("Error: Backup failed: the rclone program isn't available.\n{ONLY_HELP}")
        );
        assert_eq!(output.exit_code, 1);
    }

    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn assert_no_backup_execution(runner: &RecordingRunner) {
        assert!(
            runner
                .argvs
                .borrow()
                .iter()
                .all(|argv| argv.first().map(String::as_str) != Some("backup"))
        );
    }

    fn configure_offload(journal: &Path) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        record_backup_result(
            journal,
            "ok",
            json!(now),
            json!("ready"),
            Value::Null,
            None,
            None,
        )
        .unwrap();
        record_verification_result(journal, "ok", json!(now), Value::Null, json!("1/52"), None)
            .unwrap();
        set_offload(
            journal,
            json!({"enabled": true, "budget_bytes": 1, "floor_bytes": 1})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        let raw = journal.join("chronicle/20260101/010000_001/raw.webm");
        fs::create_dir_all(raw.parent().unwrap()).unwrap();
        fs::write(&raw, b"one").unwrap();
        let size = raw.metadata().unwrap().len();
        fs::write(
            raw.with_extension("jsonl"),
            format!(
                "{}\n",
                json!({"_solstone_processing": {
                    "schema": "solstone.processing.v1",
                    "state": "empty",
                    "reason_code": "no_decodable_frames",
                    "handler": "describe",
                    "attempted_at": "2026-01-01T00:00:00Z",
                    "input_size": size
                }})
            ),
        )
        .unwrap();
    }

    #[cfg(unix)]
    fn assert_resolved_restic(programs: &[OsString], expected: &Path, decoy: &Path) {
        assert!(
            programs
                .iter()
                .any(|program| program == expected.as_os_str()),
            "missing restic spawn at {expected:?}: {programs:?}"
        );
        assert!(programs.iter().all(|program| program != decoy.as_os_str()));
        assert!(programs.iter().all(|program| program != "restic"));
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac1_backup_run_uses_pinned_restic_not_decoy() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        let journal = byo_journal();
        let runner = RecordingRunner::new();
        run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &UnusedHttp, &exe);
        assert_resolved_restic(&runner.programs.borrow(), &expected, &decoy);
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac3_backup_run_persists_restic_unavailable() {
        let temp_dir = tempfile::tempdir().unwrap();
        let bin_dir = temp_dir.path().join("bin");
        fs::create_dir_all(&bin_dir).unwrap();
        let temp_exe = bin_dir.join("solstone");
        fs::write(&temp_exe, b"launcher").unwrap();
        let journal = byo_journal();
        record_backup_result(
            journal.path(),
            "ok",
            json!(1),
            json!("prior"),
            Value::Null,
            None,
            None,
        )
        .unwrap();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(
            &args(&["run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(output.exit_code, 1);
        // ✅ The owner reads a sentence; the PERSISTED reason stays the stable
        // machine code, which is what the status surface and support key off.
        assert!(
            output
                .stderr
                .contains("the restic backup program isn't available"),
            "{}",
            output.stderr
        );
        assert!(
            !output.stderr.contains("restic_unavailable"),
            "{}",
            output.stderr
        );
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        assert_eq!(last_backup_status(journal.path()).as_deref(), Some("error"));
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(solstone_core_installed_payload::code::MANIFEST_MISSING)
        );
        assert!(runner.programs.borrow().is_empty());
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn backup_run_success_twin_byo_and_operated() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected_restic = package_dir.path().join("lib/solstone-restic/restic");
        let expected_rclone = package_dir.path().join("lib/solstone-rclone/rclone");
        let byo = byo_journal();
        let byo_runner = RecordingRunner::new();
        let byo_output =
            run_cli_with_deps(&args(&["run"]), byo.path(), &byo_runner, &UnusedHttp, &exe);
        assert_eq!(
            byo_output.exit_code, 0,
            "BYO fixture stderr: {}",
            byo_output.stderr
        );
        assert_eq!(byo_output.stdout, "Backup complete (snapshot snap).\n");
        assert!(
            byo_runner
                .programs
                .borrow()
                .iter()
                .any(|program| program == expected_restic.as_os_str())
        );
        assert!(rclone_program(&byo_runner.argvs.borrow()).is_none());

        let operated = operated_journal();
        let operated_runner = RecordingRunner::new();
        let broker = BrokerHttp::new();
        let operated_output = run_cli_with_deps(
            &args(&["run"]),
            operated.path(),
            &operated_runner,
            &broker,
            &exe,
        );
        assert_eq!(
            operated_output.exit_code, 0,
            "operated fixture stderr: {}",
            operated_output.stderr
        );
        assert_eq!(operated_output.stdout, "Backup complete (snapshot snap).\n");
        assert_eq!(
            rclone_program(&operated_runner.argvs.borrow()),
            Some(format!("\"{}\"", expected_rclone.display()))
        );
        assert!(broker.calls.get() > 0);
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn backup_run_pins_admitted_byo_mode_despite_config_flip_to_operated_during_resolution() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let journal = byo_journal();
        let journal_path = journal.path().to_path_buf();
        let runner = RecordingRunner::with_on_first_call(move || {
            set_mode(&journal_path, "operated").unwrap();
        });
        let output = run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &UnusedHttp, &exe);
        assert_eq!(output.stdout, "Backup complete (snapshot snap).\n");
        assert!(rclone_program(&runner.argvs.borrow()).is_none());
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn backup_run_pins_admitted_operated_mode_despite_config_flip_to_byo_during_resolution() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected_rclone = package_dir.path().join("lib/solstone-rclone/rclone");
        let journal = operated_journal();
        let journal_path = journal.path().to_path_buf();
        let runner = RecordingRunner::with_on_first_call(move || {
            set_mode(&journal_path, "byo").unwrap();
        });
        let broker = BrokerHttp::new();
        let output = run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &broker, &exe);
        assert_eq!(output.stdout, "Backup complete (snapshot snap).\n");
        assert_eq!(
            rclone_program(&runner.argvs.borrow()),
            Some(format!("\"{}\"", expected_rclone.display()))
        );
        assert!(broker.calls.get() > 0);
    }

    #[cfg(unix)]
    #[test]
    fn backup_run_admission_resolves_relative_byo_alias_once_and_keeps_admitted_mode() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = byo_journal_configured(
            "s3:source-bucket/source-prefix",
            "s3",
            "source-access",
            "source-secret",
        );
        let journal_b = operated_journal_configured(
            "https://replacement-broker.example.invalid",
            "replacement-account",
            "replacement-instance",
            "replacement-bucket",
            "replacement-prefix",
            "replacement-token",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let package_dir = tempfile::tempdir().expect("package directory creates");
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected_restic = package_dir.path().join("lib/solstone-restic/restic");
        let journal_a_path = journal_a.path().to_path_buf();
        let runner = RecordingRunner::with_on_first_call(move || {
            set_mode(&journal_a_path, "operated").expect("source mode flips");
        });
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_eq!(output.stdout, "Backup complete (snapshot snap).\n");
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
        assert!(
            runner
                .programs
                .borrow()
                .iter()
                .all(|program| program == expected_restic.as_os_str())
        );
        assert!(rclone_program(&runner.argvs.borrow()).is_none());
        assert_eq!(last_backup_status(journal_a.path()).as_deref(), Some("ok"));
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(unix)]
    #[test]
    fn backup_run_admission_resolves_relative_operated_alias_once_and_keeps_admitted_mode() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = operated_journal_configured(
            "https://source-broker.example.invalid",
            "source-account",
            "source-instance",
            "source-bucket",
            "source-prefix",
            "source-token",
        );
        let journal_b = byo_journal_configured(
            "s3:replacement-bucket/replacement-prefix",
            "s3",
            "replacement-access",
            "replacement-secret",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let package_dir = tempfile::tempdir().expect("package directory creates");
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected_rclone = package_dir.path().join("lib/solstone-rclone/rclone");
        let journal_a_path = journal_a.path().to_path_buf();
        let runner = RecordingRunner::with_on_first_call(move || {
            set_mode(&journal_a_path, "byo").expect("source mode flips");
        });
        let broker = BrokerHttp::new();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(&args(&["run"]), Path::new("alias"), &runner, &broker, &exe);

        assert_eq!(output.stdout, "Backup complete (snapshot snap).\n");
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
        assert_eq!(
            rclone_program(&runner.argvs.borrow()),
            Some(format!("\"{}\"", expected_rclone.display()))
        );
        assert_eq!(broker.calls.get(), 1);
        assert_eq!(last_backup_status(journal_a.path()).as_deref(), Some("ok"));
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn backup_run_admission_records_restic_unavailable_at_resolved_alias_once() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = byo_journal_configured(
            "s3:source-bucket/source-prefix",
            "s3",
            "source-access",
            "source-secret",
        );
        let journal_b = operated_journal_configured(
            "https://replacement-broker.example.invalid",
            "replacement-account",
            "replacement-instance",
            "replacement-bucket",
            "replacement-prefix",
            "replacement-token",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let temp_dir = tempfile::tempdir().expect("temp dir creates");
        let bin_dir = temp_dir.path().join("bin");
        fs::create_dir_all(&bin_dir).unwrap();
        let temp_exe = bin_dir.join("solstone");
        fs::write(&temp_exe, b"launcher").unwrap();
        let runner = RecordingRunner::new();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_restic_unavailable_output(&output);
        assert_eq!(
            last_backup_reason(journal_a.path()).as_deref(),
            Some("restic_unavailable")
        );
        assert_eq!(
            last_backup_status(journal_a.path()).as_deref(),
            Some("error")
        );
        assert_eq!(
            get_backup_config(journal_a.path()).unwrap()["last_backup"]["detail"].as_str(),
            Some(solstone_core_installed_payload::code::MANIFEST_MISSING)
        );
        assert!(runner.programs.borrow().is_empty());
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn backup_run_admission_records_rclone_unavailable_at_resolved_alias_once() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = operated_journal_configured(
            "https://source-broker.example.invalid",
            "source-account",
            "source-instance",
            "source-bucket",
            "source-prefix",
            "source-token",
        );
        let journal_b = byo_journal_configured(
            "s3:replacement-bucket/replacement-prefix",
            "s3",
            "replacement-access",
            "replacement-secret",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let package_dir = tempfile::tempdir().expect("package directory creates");
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        fs::remove_file(package_dir.path().join("lib/solstone-rclone/rclone")).unwrap();
        let runner = RecordingRunner::new();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_rclone_unavailable_output(&output);
        assert_eq!(
            last_backup_reason(journal_a.path()).as_deref(),
            Some("rclone_unavailable")
        );
        assert_eq!(
            last_backup_status(journal_a.path()).as_deref(),
            Some("error")
        );
        assert_eq!(
            get_backup_config(journal_a.path()).unwrap()["last_backup"]["detail"].as_str(),
            Some(solstone_core_installed_payload::code::MEMBER_MISSING)
        );
        assert_no_backup_execution(&runner);
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn backup_run_admission_restic_unavailable_ignores_record_mutation_failure() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();
        reset_backup_tool_resolution_started_hook();
        reset_backup_record_failure_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = byo_journal_configured(
            "s3:source-bucket/source-prefix",
            "s3",
            "source-access",
            "source-secret",
        );
        let journal_b = operated_journal_configured(
            "https://replacement-broker.example.invalid",
            "replacement-account",
            "replacement-instance",
            "replacement-bucket",
            "replacement-prefix",
            "replacement-token",
        );
        let canonical_a = fs::canonicalize(journal_a.path()).expect("source journal resolves");
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let temp_dir = tempfile::tempdir().expect("temp dir creates");
        let bin_dir = temp_dir.path().join("bin");
        fs::create_dir_all(&bin_dir).unwrap();
        let temp_exe = bin_dir.join("solstone");
        fs::write(&temp_exe, b"launcher").unwrap();
        let runner = RecordingRunner::new();
        let checkpoint_calls = Rc::new(Cell::new(0));
        let hook_calls = Rc::clone(&checkpoint_calls);
        let snapshots = Rc::new(RefCell::new(None));
        let hook_snapshots = Rc::clone(&snapshots);
        let source_path = journal_a.path().to_path_buf();
        let replacement_path = journal_b.path().to_path_buf();
        let hook_canonical_a = canonical_a.clone();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_backup_record_failure_hook(canonical_a.clone());
        install_tool_resolution_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            move |resolved_journal| {
                assert_eq!(resolved_journal, hook_canonical_a.as_path());
                hook_calls.set(hook_calls.get() + 1);
                *hook_snapshots.borrow_mut() = Some((
                    config_state_snapshot(&source_path),
                    config_state_snapshot(&replacement_path),
                ));
            },
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_restic_unavailable_output(&output);
        assert!(runner.programs.borrow().is_empty());
        assert_alias_resolved_once();
        assert_eq!(checkpoint_calls.get(), 1);
        assert!(!backup_tool_resolution_started_hook_armed());
        assert!(!backup_record_failure_hook_armed());
        assert_eq!(
            backup_record_failure_hook_consumed_target().as_deref(),
            Some(canonical_a.as_path())
        );
        let (source_before, replacement_before) = snapshots
            .borrow_mut()
            .take()
            .expect("tool-resolution snapshots capture");
        assert_eq!(config_state_snapshot(journal_a.path()), source_before);
        assert_eq!(config_state_snapshot(journal_b.path()), replacement_before);
        reset_backup_record_failure_hook();
        reset_backup_tool_resolution_started_hook();
        reset_backup_journal_resolved_hook();
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn backup_run_admission_rclone_unavailable_ignores_record_mutation_failure() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();
        reset_backup_tool_resolution_started_hook();
        reset_backup_record_failure_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = operated_journal_configured(
            "https://source-broker.example.invalid",
            "source-account",
            "source-instance",
            "source-bucket",
            "source-prefix",
            "source-token",
        );
        let journal_b = byo_journal_configured(
            "s3:replacement-bucket/replacement-prefix",
            "s3",
            "replacement-access",
            "replacement-secret",
        );
        let canonical_a = fs::canonicalize(journal_a.path()).expect("source journal resolves");
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let package_dir = tempfile::tempdir().expect("package directory creates");
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        fs::remove_file(package_dir.path().join("lib/solstone-rclone/rclone")).unwrap();
        let runner = RecordingRunner::new();
        let checkpoint_calls = Rc::new(Cell::new(0));
        let hook_calls = Rc::clone(&checkpoint_calls);
        let snapshots = Rc::new(RefCell::new(None));
        let hook_snapshots = Rc::clone(&snapshots);
        let source_path = journal_a.path().to_path_buf();
        let replacement_path = journal_b.path().to_path_buf();
        let hook_canonical_a = canonical_a.clone();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_backup_record_failure_hook(canonical_a.clone());
        install_tool_resolution_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            move |resolved_journal| {
                assert_eq!(resolved_journal, hook_canonical_a.as_path());
                hook_calls.set(hook_calls.get() + 1);
                *hook_snapshots.borrow_mut() = Some((
                    config_state_snapshot(&source_path),
                    config_state_snapshot(&replacement_path),
                ));
            },
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_rclone_unavailable_output(&output);
        assert_no_backup_execution(&runner);
        assert_alias_resolved_once();
        assert_eq!(checkpoint_calls.get(), 1);
        assert!(!backup_tool_resolution_started_hook_armed());
        assert!(!backup_record_failure_hook_armed());
        assert_eq!(
            backup_record_failure_hook_consumed_target().as_deref(),
            Some(canonical_a.as_path())
        );
        let (source_before, replacement_before) = snapshots
            .borrow_mut()
            .take()
            .expect("tool-resolution snapshots capture");
        assert_eq!(config_state_snapshot(journal_a.path()), source_before);
        assert_eq!(config_state_snapshot(journal_b.path()), replacement_before);
        reset_backup_record_failure_hook();
        reset_backup_tool_resolution_started_hook();
        reset_backup_journal_resolved_hook();
    }

    #[cfg(unix)]
    #[test]
    fn backup_run_admission_skip_resolves_relative_alias_once() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = tempfile::tempdir().expect("unconfigured journal creates");
        let journal_b = byo_journal_configured(
            "s3:replacement-bucket/replacement-prefix",
            "s3",
            "replacement-access",
            "replacement-secret",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(
            output.stdout,
            "Backup skipped (not enabled or not configured).\n"
        );
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 0);
        assert!(runner.programs.borrow().is_empty());
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(unix)]
    #[test]
    fn backup_run_admission_unresolved_relative_alias_attempts_once() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = byo_journal_configured(
            "s3:source-bucket/source-prefix",
            "s3",
            "source-access",
            "source-secret",
        );
        let missing_source = journal_a.path().to_path_buf();
        journal_a.close().expect("source journal removes");
        let journal_b = operated_journal_configured(
            "https://replacement-broker.example.invalid",
            "replacement-account",
            "replacement-instance",
            "replacement-bucket",
            "replacement-prefix",
            "replacement-token",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let alias = neutral.path().join("alias");
        symlink(&missing_source, &alias).expect("dangling source alias creates");
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(output.stdout, "");
        assert_eq!(
            output.stderr,
            format!("Error: Backup failed: couldn't find your journal.\n{ONLY_HELP}")
        );
        assert_eq!(output.exit_code, 1);
        assert!(runner.programs.borrow().is_empty());
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[cfg(unix)]
    #[test]
    fn backup_run_admission_config_error_resolves_relative_alias_once() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        reset_backup_path_resolution_attempts();
        reset_backup_journal_resolved_hook();

        let neutral = tempfile::tempdir().expect("neutral directory creates");
        let journal_a = tempfile::tempdir().expect("malformed journal creates");
        fs::create_dir_all(journal_a.path().join("config")).expect("config directory creates");
        fs::write(journal_a.path().join("config/journal.json"), b"{")
            .expect("malformed config writes");
        let journal_b = byo_journal_configured(
            "s3:replacement-bucket/replacement-prefix",
            "s3",
            "replacement-access",
            "replacement-secret",
        );
        let replacement_before = journal_config_bytes(journal_b.path());
        let source_before = journal_config_bytes(journal_a.path());
        let alias = neutral.path().join("alias");
        symlink(journal_a.path(), &alias).expect("source alias creates");
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        let _directory = CurrentDirectoryGuard::change_to(neutral.path());
        install_alias_retarget(
            alias,
            journal_b.path().to_path_buf(),
            journal_b.path().to_path_buf(),
            || {},
        );

        let output = run_cli_with_deps(
            &args(&["run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(output.stdout, "");
        assert_eq!(
            output.stderr,
            format!(
                "Error: Backup failed: it stopped with an error.\nthe settings file isn't valid\n{ONLY_HELP}"
            )
        );
        assert_eq!(output.exit_code, 1);
        assert!(runner.programs.borrow().is_empty());
        assert_alias_resolved_once();
        assert_eq!(journal_config_bytes(journal_a.path()), source_before);
        assert_eq!(journal_config_bytes(journal_b.path()), replacement_before);
    }

    #[test]
    fn backup_run_admission_terminals_do_not_resolve_tools() {
        let runner = RecordingRunner::new();
        let skipped_journal = tempfile::tempdir().unwrap();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();

        let skipped = run_cli_with_deps(
            &args(&["run"]),
            skipped_journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(
            skipped.stdout,
            "Backup skipped (not enabled or not configured).\n"
        );
        assert_eq!(skipped.exit_code, 0);
        assert!(runner.programs.borrow().is_empty());

        let runner = RecordingRunner::new();
        let unresolved_journal = tempfile::tempdir().unwrap();
        let unresolved = run_cli_with_deps(
            &args(&["run"]),
            &unresolved_journal.path().join("missing"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(
            unresolved.stderr,
            format!("Error: Backup failed: couldn't find your journal.\n{ONLY_HELP}")
        );
        assert_eq!(unresolved.exit_code, 1);
        assert!(runner.programs.borrow().is_empty());

        let runner = RecordingRunner::new();
        let config_error_journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(config_error_journal.path().join("config")).unwrap();
        fs::write(
            config_error_journal.path().join("config/journal.json"),
            b"{",
        )
        .unwrap();
        let config_error = run_cli_with_deps(
            &args(&["run"]),
            config_error_journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(
            config_error.stderr,
            format!(
                "Error: Backup failed: it stopped with an error.\nthe settings file isn't valid\n{ONLY_HELP}"
            )
        );
        assert_eq!(config_error.exit_code, 1);
        assert!(runner.programs.borrow().is_empty());
    }

    #[test]
    fn run_cli_with_deps_excludes_invalid_and_help_forms_from_capability_path() {
        let journal = tempfile::tempdir().unwrap();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        for (args, expected_exit, help) in [
            (args(&["run", "extra"]), 2, false),
            (args(&["run", "-h"]), 0, true),
            (args(&["run", "--help"]), 0, true),
        ] {
            let runner = RecordingRunner::new();
            let clock = ProductionClock;
            let maintenance = NativeJournalMaintenance;
            let placeholder = BackupServices {
                runner: &runner,
                http: &UnusedHttp,
                clock: &clock,
                restic: None,
                rclone_path: None,
                version: env!("CARGO_PKG_VERSION"),
                journal_maintenance: &maintenance,
            };
            let expected = super::run_cli_with(
                &args,
                journal.path(),
                &placeholder,
                &NativeRestoreRecorder,
                &temp_exe,
            );
            let output = run_cli_with_deps(&args, journal.path(), &runner, &UnusedHttp, &temp_exe);
            assert_eq!(output, expected);
            assert_eq!(output.exit_code, expected_exit);
            if help {
                assert_eq!(output.stdout, USAGE);
            } else {
                assert!(output.stderr.starts_with(USAGE));
            }
            assert!(runner.programs.borrow().is_empty());
        }
    }

    // The operated run passes the verified rclone member path.
    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac4_operated_run_passes_absolute_rclone_program() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected_rclone = package_dir.path().join("lib/solstone-rclone/rclone");
        let decoy = decoy_dir.path().join("rclone");
        fs::write(&decoy, b"decoy").unwrap();
        let journal = operated_journal();
        let runner = RecordingRunner::new();
        run_cli_with_deps(
            &args(&["run"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        let program = rclone_program(&runner.argvs.borrow()).expect("rclone.program");
        assert_eq!(program, format!("\"{}\"", expected_rclone.display()));
        assert_ne!(program, decoy.display().to_string());
        assert_ne!(program, "rclone");
    }

    #[test]
    fn ac5_borrowed_offload_refuses_without_invoking_rclone() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let journal = operated_journal();
        configure_offload(journal.path());
        let before = fs::read(journal.path().join("config/journal.json")).unwrap();
        let runner = RecordingRunner::new();
        let result = run_cli_with_deps(
            &args(&["offload", "run"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        assert_ne!(result.exit_code, 0);
        assert!(runner.programs.borrow().is_empty());
        assert!(runner.argvs.borrow().is_empty());
        assert_eq!(
            fs::read(journal.path().join("config/journal.json")).unwrap(),
            before
        );
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac6_operated_run_persists_rclone_unavailable() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        fs::remove_file(package_dir.path().join("lib/solstone-rclone/rclone")).unwrap();
        let journal = operated_journal();
        record_backup_result(
            journal.path(),
            "ok",
            json!(1),
            json!("prior"),
            Value::Null,
            None,
            None,
        )
        .unwrap();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(
            &args(&["run"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        assert_eq!(output.exit_code, 1);
        // ✅ The owner reads a sentence; the PERSISTED reason stays the stable
        // machine code, which is what the status surface and support key off.
        assert!(
            output.stderr.contains("the rclone program isn't available"),
            "{}",
            output.stderr
        );
        assert!(
            !output.stderr.contains("rclone_unavailable"),
            "{}",
            output.stderr
        );
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("rclone_unavailable")
        );
        assert_eq!(
            get_backup_config(journal.path()).unwrap()["last_backup"]["detail"].as_str(),
            Some(solstone_core_installed_payload::code::MEMBER_MISSING)
        );
        assert!(
            runner
                .argvs
                .borrow()
                .iter()
                .all(|argv| rclone_program(std::slice::from_ref(argv)).is_none())
        );
        assert!(
            runner
                .programs
                .borrow()
                .iter()
                .all(|program| program != "rclone")
        );
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac7_byo_operational_verbs_resolve_restic_without_rclone() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        for argv in [args(&["prune"]), args(&["recovery-key", "rotate"])] {
            let journal = byo_journal();
            let runner = RecordingRunner::new();
            run_cli_with_deps(&argv, journal.path(), &runner, &UnusedHttp, &exe);
            assert_resolved_restic(&runner.programs.borrow(), &expected, &decoy);
        }

        let journal = byo_journal();
        let runner = RecordingRunner::new();
        let off = args(&["off", "--yes", "--yes"]);
        assert_eq!(classify_tool_resolution(&off), None);
        let held = run_cli_with_deps(&off, journal.path(), &runner, &UnusedHttp, &exe);
        assert_ne!(held.exit_code, 0);
        assert!(held.stderr.contains("turning off and deleting your backup isn't available here. no backup changes were made."));
        assert!(runner.programs.borrow().is_empty());

        configure_offload(journal.path());
        for argv in [
            args(&["offload", "run"]),
            args(&["offload", "run", "--dry-run"]),
        ] {
            assert_eq!(classify_tool_resolution(&argv), None);
            let runner = RecordingRunner::new();
            let run = run_cli_with_deps(&argv, journal.path(), &runner, &UnusedHttp, &exe);
            assert_ne!(run.exit_code, 0);
            assert!(runner.programs.borrow().is_empty());
        }

        // `restore` is JSON-on-stdin. Exercising its command body here blocks
        // the unit harness while stdin stays open, so prove its resolver
        // boundary directly; restore payload tests cover the command body.
        let restore = args(&["restore"]);
        assert_eq!(classify_tool_resolution(&restore), Some(false));
        let runner = RecordingRunner::new();
        let tools = resolve_operational_tools(&runner, journal.path(), false, &exe)
            .expect("restore resolves its pinned restic dependency");
        assert_eq!(tools.restic.executable_path().unwrap(), expected.as_path());
        assert!(tools.rclone_path.is_none());
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac8_operated_prune_does_not_resolve_rclone() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        let journal = operated_journal();
        let runner = RecordingRunner::new();
        run_cli_with_deps(
            &args(&["prune"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        assert_resolved_restic(&runner.programs.borrow(), &expected, &decoy);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn ac9_held_offload_restore_bypasses_tool_resolution_and_preserves_state() {
        let package_dir = tempfile::tempdir().unwrap();
        let executable = package_dir.path().join("missing-package/bin/solstone-core");
        let journal = byo_journal();
        configure_offload(journal.path());
        solstone_core_offload::ledger::v1_sample::append_v1_archive(
            journal.path(),
            "20260101",
            "_default",
            "010000_001",
            "legacy-snapshot",
            &[solstone_core_retention::archive_catalog::OffloadFile {
                name: "raw.webm".into(),
                bytes: 3,
                sha256: "a".repeat(64),
            }],
            1,
        )
        .unwrap();
        let before = get_backup_config(journal.path()).unwrap();
        let restore = args(&["offload", "restore", "--all", "--json"]);
        assert_eq!(classify_tool_resolution(&restore), None);
        assert_eq!(classify_tool_resolution(&args(&["prune"])), Some(false));
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(
            &restore,
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &executable,
        );
        let value: Value = serde_json::from_str(&output.stdout).unwrap();
        assert_eq!(output.exit_code, 1, "{output:?}");
        assert_eq!(value["status"], "refused");
        assert_eq!(value["reason"], "archive_unbound");
        assert_eq!(value["bytes_restored"], 0);
        assert!(runner.programs.borrow().is_empty());
        assert_eq!(get_backup_config(journal.path()).unwrap(), before);
        assert_eq!(
            fs::read(
                journal
                    .path()
                    .join("chronicle/20260101/010000_001/raw.webm")
            )
            .unwrap(),
            b"one"
        );
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac10_operated_run_resolves_rclone_member() {
        let package_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let journal = operated_journal();
        let runner = RecordingRunner::new();
        run_cli_with_deps(
            &args(&["run"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        assert!(rclone_program(&runner.argvs.borrow()).is_some());
    }

    #[test]
    fn status_reports_the_schedulers_backup_cadence_not_the_config_default() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/schedules.json"),
            r#"{"maintenance:backup:run":{"cmd":["solstone","journal","maintenance","run","backup:run"],"every":"hourly","enabled":true}}"#,
        )
        .unwrap();
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();

        let output = run_cli_with_deps(
            &args(&["status"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        let value: Value = serde_json::from_str(&output.stdout).unwrap();
        assert_eq!(
            value["schedule"],
            json!({"enabled": true, "every": "hourly"})
        );
    }

    #[test]
    fn ac11_read_only_verbs_do_not_resolve_tools() {
        let journal = tempfile::tempdir().unwrap();
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        for argv in [
            args(&["status"]),
            args(&["destination", "show"]),
            args(&["recovery-key", "show"]),
            args(&["--help"]),
            args(&["offload", "status"]),
        ] {
            run_cli_with_deps(&argv, journal.path(), &runner, &UnusedHttp, &temp_exe);
        }
        assert!(runner.programs.borrow().is_empty());
    }

    #[cfg(unix)]
    struct PlantedFallbacks {
        _home: tempfile::TempDir,
        _path_dir: tempfile::TempDir,
        _bundle_dir: tempfile::TempDir,
        script_dirs: Vec<PathBuf>,
        recorded_files: Vec<(PathBuf, Vec<u8>)>,
        prev_home: Option<std::ffi::OsString>,
        prev_path: Option<std::ffi::OsString>,
        prev_restic_bundle: Option<std::ffi::OsString>,
        prev_rclone_bundle: Option<std::ffi::OsString>,
    }

    #[cfg(unix)]
    #[allow(unsafe_code)]
    impl Drop for PlantedFallbacks {
        fn drop(&mut self) {
            unsafe {
                if let Some(ref val) = self.prev_home {
                    std::env::set_var("HOME", val);
                } else {
                    std::env::remove_var("HOME");
                }
                if let Some(ref val) = self.prev_path {
                    std::env::set_var("PATH", val);
                } else {
                    std::env::remove_var("PATH");
                }
                if let Some(ref val) = self.prev_restic_bundle {
                    std::env::set_var("SOLSTONE_RESTIC_BUNDLE", val);
                } else {
                    std::env::remove_var("SOLSTONE_RESTIC_BUNDLE");
                }
                if let Some(ref val) = self.prev_rclone_bundle {
                    std::env::set_var("SOLSTONE_RCLONE_BUNDLE", val);
                } else {
                    std::env::remove_var("SOLSTONE_RCLONE_BUNDLE");
                }
            }
        }
    }

    #[cfg(unix)]
    impl PlantedFallbacks {
        fn verify(&self) {
            for dir in &self.script_dirs {
                assert!(
                    !dir.join("marker").exists(),
                    "marker file was created in {:?}",
                    dir
                );
            }
            for (path, expected_bytes) in &self.recorded_files {
                let actual = fs::read(path).unwrap_or_else(|_| panic!("read {:?}", path));
                assert_eq!(&actual, expected_bytes, "file {:?} was modified", path);
            }
        }
    }

    #[cfg(unix)]
    #[allow(unsafe_code)]
    fn plant_fallbacks(pkg_root: &Path) -> PlantedFallbacks {
        let home = tempfile::tempdir().unwrap();
        let path_dir = tempfile::tempdir().unwrap();
        let bundle_dir = tempfile::tempdir().unwrap();

        let prev_home = std::env::var_os("HOME");
        let prev_path = std::env::var_os("PATH");
        let prev_restic_bundle = std::env::var_os("SOLSTONE_RESTIC_BUNDLE");
        let prev_rclone_bundle = std::env::var_os("SOLSTONE_RCLONE_BUNDLE");

        let script_content = b"#!/bin/sh\ntouch \"$(dirname \"$0\")/marker\"\n";
        let sentinel_content = b"sentinel-complete";
        let license_content = b"LICENSE-TEXT";

        let mut recorded_files = Vec::new();
        let mut script_dirs = Vec::new();

        let mut plant = |dir: &Path, name: &str| -> PathBuf {
            fs::create_dir_all(dir).unwrap();
            let script = dir.join(name);
            fs::write(&script, script_content).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
            }
            recorded_files.push((script.clone(), script_content.to_vec()));

            let sentinel = dir.join(".install-complete");
            fs::write(&sentinel, sentinel_content).unwrap();
            recorded_files.push((sentinel, sentinel_content.to_vec()));

            let license = dir.join("LICENSE");
            fs::write(&license, license_content).unwrap();
            recorded_files.push((license, license_content.to_vec()));

            if !script_dirs.contains(&dir.to_path_buf()) {
                script_dirs.push(dir.to_path_buf());
            }
            script
        };

        let cache_dir = home.path().join(".cache/solstone");
        plant(&cache_dir, "restic");
        plant(&cache_dir, "rclone");

        let app_support_dir = home.path().join("Library/Application Support/solstone");
        plant(&app_support_dir, "restic");
        plant(&app_support_dir, "rclone");

        let pkg_bin_dir = pkg_root.join("_bin");
        plant(&pkg_bin_dir, "restic");
        plant(&pkg_bin_dir, "rclone");

        let restic_bundle = plant(bundle_dir.path(), "bundle-restic");
        let rclone_bundle = plant(bundle_dir.path(), "bundle-rclone");

        plant(path_dir.path(), "restic");
        plant(path_dir.path(), "rclone");

        unsafe {
            std::env::set_var("HOME", home.path());
            std::env::set_var("SOLSTONE_RESTIC_BUNDLE", &restic_bundle);
            std::env::set_var("SOLSTONE_RCLONE_BUNDLE", &rclone_bundle);
        }

        let new_path = if let Some(ref old) = prev_path {
            let mut p = path_dir.path().as_os_str().to_os_string();
            p.push(":");
            p.push(old);
            p
        } else {
            path_dir.path().as_os_str().to_os_string()
        };
        unsafe {
            std::env::set_var("PATH", new_path);
        }

        PlantedFallbacks {
            _home: home,
            _path_dir: path_dir,
            _bundle_dir: bundle_dir,
            script_dirs,
            recorded_files,
            prev_home,
            prev_path,
            prev_restic_bundle,
            prev_rclone_bundle,
        }
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn fallback_negative_ignores_markers_and_env() {
        let _lock = CURRENT_DIRECTORY.lock().unwrap();

        let pkg = tempfile::tempdir().unwrap();
        let exe = pkg.path().join("bin/solstone");
        write_file(pkg.path(), "bin/solstone", b"launcher");

        let fallbacks = plant_fallbacks(pkg.path());

        let journal = byo_journal();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &UnusedHttp, &exe);

        assert_eq!(output.exit_code, 1);
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(solstone_core_installed_payload::code::MANIFEST_MISSING)
        );
        assert!(runner.programs.borrow().is_empty());
        fallbacks.verify();
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn altered_member_refuses_backup_run() {
        use solstone_core_installed_payload::{code, guidance};

        let pkg = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(pkg.path(), b"restic", b"rclone");

        // Flip one byte of lib/solstone-restic/restic and keep same length
        let restic_path = pkg.path().join("lib/solstone-restic/restic");
        let mut bytes = fs::read(&restic_path).unwrap();
        bytes[0] ^= 0xFF;
        fs::write(&restic_path, bytes).unwrap();

        let journal = byo_journal();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &UnusedHttp, &exe);

        assert_eq!(output.exit_code, 1);
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(code::MEMBER_CHANGED)
        );
        assert!(runner.programs.borrow().is_empty());

        let status_output = run_cli_with_deps(
            &args(&["status"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(status_output.exit_code, 0);
        let status_json: Value = serde_json::from_str(&status_output.stdout).unwrap();
        assert_eq!(
            status_json["last_backup"]["detail"].as_str(),
            Some(code::MEMBER_CHANGED)
        );
        assert_eq!(
            status_json["next"]["step"].as_str(),
            Some(guidance::PACKAGE_MISMATCH)
        );
        assert_eq!(
            status_json["last_backup"]["error_reason"].as_str(),
            Some("restic_unavailable")
        );
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn scheduled_restart_status_annotation() {
        use solstone_core_installed_payload::{
            COMPILED_VERSION, INSTALLED_PAYLOAD_MANIFEST, PRODUCT, code, compiled_target, guidance,
            render_installed_payload,
        };

        // 1. Package rendered at version 999.0.0
        let pkg = tempfile::tempdir().unwrap();
        let exe = pkg.path().join("bin/solstone");
        write_file(pkg.path(), "bin/solstone", b"launcher");
        write_file(pkg.path(), "lib/solstone-restic/restic", b"restic");
        write_file(pkg.path(), "lib/solstone-rclone/rclone", b"rclone");
        let manifest_newer = render_installed_payload(
            pkg.path(),
            PRODUCT,
            "999.0.0",
            compiled_target(),
            "fixture-commit",
        )
        .unwrap();
        write_file(pkg.path(), INSTALLED_PAYLOAD_MANIFEST, &manifest_newer);

        let journal = byo_journal();
        let runner = RecordingRunner::new();

        // `run` persists restart detail
        let run_output =
            run_cli_with_deps(&args(&["run"]), journal.path(), &runner, &UnusedHttp, &exe);
        assert_eq!(run_output.exit_code, 1);
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(code::RESTART_TO_FINISH_UPDATE)
        );

        // `status` stdout is one JSON document:
        // last_backup.detail_line == "detail=restart-to-finish-update",
        // next.step == guidance::RESTART_UPDATE,
        // error_reason == "restic_unavailable"
        let status1 = run_cli_with_deps(
            &args(&["status"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(status1.exit_code, 0);
        let doc1: Value = serde_json::from_str(&status1.stdout).unwrap();
        assert_eq!(
            doc1["last_backup"]["detail_line"].as_str(),
            Some("detail=restart-to-finish-update")
        );
        assert_eq!(
            doc1["next"]["step"].as_str(),
            Some(guidance::RESTART_UPDATE)
        );
        assert_eq!(
            doc1["last_backup"]["error_reason"].as_str(),
            Some("restic_unavailable")
        );

        // Rewrite manifest at COMPILED_VERSION with same member bytes (do not change last_backup)
        let manifest_ok = render_installed_payload(
            pkg.path(),
            PRODUCT,
            COMPILED_VERSION,
            compiled_target(),
            "fixture-commit",
        )
        .unwrap();
        write_file(pkg.path(), INSTALLED_PAYLOAD_MANIFEST, &manifest_ok);

        // `status` again: detail_line and stored detail are unchanged, and the step is to try again
        let status2 = run_cli_with_deps(
            &args(&["status"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(status2.exit_code, 0);
        let doc2: Value = serde_json::from_str(&status2.stdout).unwrap();
        assert_eq!(
            doc2["last_backup"]["detail_line"].as_str(),
            Some("detail=restart-to-finish-update")
        );
        assert_eq!(
            doc2["next"]["step"].as_str(),
            Some(
                "run `solstone journal backup run` to try again. if this happens again, get help."
            )
        );
        assert_eq!(
            doc2["last_backup"]["detail"].as_str(),
            Some(code::RESTART_TO_FINISH_UPDATE)
        );

        // Assert a last_backup object with only time, snapshot_id, status, error_reason (no detail) renders without detail_line
        let journal_bare = byo_journal();
        record_backup_result(
            journal_bare.path(),
            "error",
            Value::Null,
            json!("some_error"),
            Value::Null,
            None,
            None,
        )
        .unwrap();
        let status_bare = run_cli_with_deps(
            &args(&["status"]),
            journal_bare.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(status_bare.exit_code, 0);
        let doc_bare: Value = serde_json::from_str(&status_bare.stdout).unwrap();
        assert!(doc_bare["last_backup"].get("detail_line").is_none());
    }
}
