// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native registry and command surface for recurring journal maintenance.

pub mod bodies;
mod copy;
use copy::Output;
mod parser;
pub mod registry;
pub mod schedule_sync;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::{Offset, TimeZone};
use registry::{RoutineDescriptor, routines};
use solstone_core_backup_runtime::{
    BackupServices, Clock, ClosedToolError, HttpTransport, NativeJournalMaintenance,
    SystemToolRunner, ToolRunner, UreqHttpTransport, prepare, resolve_operational_tools,
    resolve_tools,
};
use solstone_core_offload::{OffloadResult, format_offload_result};

pub use parser::USAGE;

/// Captured command output for the aggregate journal dispatcher.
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

/// Injectable dependencies for parser and routine-dispatch tests.
#[derive(Debug, Clone, Copy)]
pub struct MaintenanceServices<'a> {
    pub routines: &'a [RoutineDescriptor],
    #[cfg(windows)]
    discovery_generation: Option<&'a solstone_core_system::process::ChildLaunchContext>,
}

/// Injectable time and zone for health routines: `zone` is the journal's owner
/// zone in production, the same zone removal approval re-checks a date in.
pub struct HealthServices {
    pub now: Timestamp,
    pub zone: TimeZone,
}

impl<'a> MaintenanceServices<'a> {
    pub const fn new(routines: &'a [RoutineDescriptor]) -> Self {
        Self {
            routines,
            #[cfg(windows)]
            discovery_generation: None,
        }
    }
}

#[derive(Debug)]
#[must_use = "Retain the whole command outcome through printing and exit"]
pub enum CliOutcome {
    Rendered(CliRun),
    Offload(Box<solstone_core_offload::cli_run::OwnedOffloadCliRun>),
}
impl CliOutcome {
    pub fn output(&self) -> (&str, &str, i32) {
        match self {
            Self::Rendered(run) => (&run.stdout, &run.stderr, run.exit_code),
            Self::Offload(run) => run.output(),
        }
    }
}

/// Run the production maintenance command parser, retaining any offload owner.
pub fn run_cli(args: &[String], journal: &Path) -> CliOutcome {
    run_cli_output(
        Output::terminal(solstone_core_cli_copy::terminal_locale()),
        args,
        journal,
    )
}

pub fn run_cli_in(locale: Option<&str>, args: &[String], journal: &Path) -> CliOutcome {
    run_cli_output(Output::terminal(locale), args, journal)
}

fn run_cli_output(copy: Output<'_>, args: &[String], journal: &Path) -> CliOutcome {
    if let Some(dry_run) = owned_offload_options(args) {
        let run = solstone_core_offload::cli_run::run_cli_offload_in(
            journal,
            std::sync::Arc::new(ProductionClock),
            dry_run,
            copy.locale(),
        );
        if !dry_run {
            maybe_record_manual_completion(args, journal, run.output().2);
        }
        return CliOutcome::Offload(Box::new(run));
    }
    let run = run_rendered_cli(copy, args, journal);
    maybe_record_manual_completion(args, journal, run.exit_code);
    CliOutcome::Rendered(run)
}

fn manual_run_routine_id(args: &[String]) -> Option<&'static str> {
    let args = strip_maintenance_global_flags(args);
    if maintenance_has_help(&args) {
        return None;
    }
    let [run, id, rest @ ..] = args.as_slice() else {
        return None;
    };
    if run != "run" || rest.iter().any(|arg| arg == "--dry-run") {
        return None;
    }
    routines()
        .iter()
        .find(|descriptor| descriptor.id == id.as_str())
        .map(|descriptor| descriptor.id)
}

fn maybe_record_manual_completion(args: &[String], journal: &Path, exit_code: i32) {
    let is_scheduled = std::env::var_os(solstone_core_system::queue::SCHEDULED_TASK_ENV).is_some();
    maybe_record_manual_completion_with_flag(args, journal, exit_code, is_scheduled);
}

fn maybe_record_manual_completion_with_flag(
    args: &[String],
    journal: &Path,
    exit_code: i32,
    is_scheduled: bool,
) {
    if is_scheduled {
        return;
    }
    let status = solstone_core_system::process::exit_status_for_code(exit_code);
    if !matches!(status, "ok" | "empty") {
        return;
    }
    let Some(id) = manual_run_routine_id(args) else {
        return;
    };
    let state_path = journal.join("health/scheduler.json");
    if !state_path.is_file() {
        return;
    }
    let name = schedule_sync::schedule_name(id);
    let ended_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_secs_f64());
    let reference = format!("manual:{name}");
    let zone = solstone_core_journal_config::owner_zone(journal);
    if let Err(error) = solstone_core_system::schedule::record_manual_completion(
        &schedule_sync::schedules_path(journal),
        &state_path,
        &name,
        ended_at,
        status,
        &reference,
        &zone,
    ) {
        log::warn!("maintenance: failed to record manual completion for {name}: {error}");
    }
}

fn owned_offload_options(args: &[String]) -> Option<bool> {
    let args = strip_maintenance_global_flags(args);
    if maintenance_has_help(&args) {
        return None;
    }
    let options = args.strip_prefix(&["run".into(), "backup:offload".into()])?;
    let options = options.strip_prefix(&["--".into()]).unwrap_or(options);
    if options.iter().any(|option| option != "--dry-run") {
        return None;
    }
    Some(options.iter().any(|option| option == "--dry-run"))
}

#[cfg(test)]
mod owned_offload_tests {
    use super::*;

    #[test]
    fn production_offload_dispatch_retains_the_same_executor_root_refusal() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("missing-journal");
        for args in [
            vec!["run".into(), "backup:offload".into()],
            vec!["--verbose".into(), "run".into(), "backup:offload".into()],
            vec!["run".into(), "backup:offload".into(), "--".into()],
        ] {
            let outcome = run_cli(&args, &missing);
            let CliOutcome::Offload(run) = &outcome else {
                panic!("whole offload outcome required")
            };
            use solstone_core_offload::cli_run::{CliPrelaunchRefusal, CliRunPhase};
            assert_eq!(run.phase(), CliRunPhase::Prelaunch);
            assert!(
                matches!(run.prelaunch_refusal(), Some(CliPrelaunchRefusal::Root(_)))
                    && cfg!(any(
                        target_os = "linux",
                        target_os = "macos",
                        target_os = "windows"
                    ))
                    || matches!(
                        run.prelaunch_refusal(),
                        Some(CliPrelaunchRefusal::UnsupportedPlatform)
                    ) && !cfg!(any(
                        target_os = "linux",
                        target_os = "macos",
                        target_os = "windows"
                    ))
            );
            assert!(run.preparation_custody().is_none());
            assert!(run.observed().planning_phase.is_none());
            assert!(run.runtime().is_none());
            assert_ne!(outcome.output().2, 0);
            assert!(!missing.exists());
        }
    }

    #[test]
    fn valid_dry_run_retains_finite_prelaunch_outcome_without_resolution() {
        for args in [
            vec!["run".into(), "backup:offload".into(), "--dry-run".into()],
            vec![
                "--verbose".into(),
                "run".into(),
                "backup:offload".into(),
                "--".into(),
                "--dry-run".into(),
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
            vec!["run".into(), "backup:offload".into(), "--help".into()],
            vec!["run".into(), "backup:offload".into(), "--wat".into()],
        ] {
            assert_eq!(owned_offload_options(&args), None);
            assert_eq!(classify_maintenance_tool_resolution(&args), None);
        }
        assert_eq!(
            owned_offload_options(&["run".into(), "backup:offload".into()]),
            Some(false)
        );
    }

    #[test]
    fn clean_manual_run_clears_earlier_scheduler_error_and_respects_scheduled_env() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::create_dir_all(journal.join("health")).unwrap();
        std::fs::write(
            journal.join("config/schedules.json"),
            serde_json::json!({
                "daily_time": "02:00",
                "maintenance:faces:reconcile": {
                    "cmd": ["solstone", "journal", "maintenance", "run", "faces:reconcile"],
                    "every": "daily",
                    "enabled": true
                }
            })
            .to_string(),
        )
        .unwrap();
        let state_path = journal.join("health/scheduler.json");
        std::fs::write(
            &state_path,
            serde_json::json!({
                "maintenance:faces:reconcile": {
                    "last_run": 100.0,
                    "last_status": "error",
                    "last_ref": "sched:maintenance:faces:reconcile:100000"
                }
            })
            .to_string(),
        )
        .unwrap();

        let args = vec!["run".into(), "faces:reconcile".into()];
        // Scheduled runs leave completion recording to the supervisor.
        maybe_record_manual_completion_with_flag(&args, journal, 0, true);
        let state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(state["maintenance:faces:reconcile"]["last_status"], "error");

        // A failed manual run does not overwrite scheduler state.
        maybe_record_manual_completion_with_flag(&args, journal, 1, false);
        let state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(state["maintenance:faces:reconcile"]["last_status"], "error");

        // A clean manual run clears the earlier error and records its period.
        maybe_record_manual_completion_with_flag(&args, journal, 0, false);
        let state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        assert_eq!(state["maintenance:faces:reconcile"]["last_status"], "ok");
        assert_eq!(
            state["maintenance:faces:reconcile"]["last_ref"],
            "manual:maintenance:faces:reconcile"
        );
        assert!(
            state["maintenance:faces:reconcile"]["last_period"].is_string(),
            "manual completion must record daily period: {state}"
        );

        // An unscheduled routine not present in config or state does not add a
        // phantom entry to scheduler.json.
        let unscheduled = vec!["run".into(), "faces:backfill".into()];
        maybe_record_manual_completion_with_flag(&unscheduled, journal, 0, false);
        let state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        assert!(
            state.get("maintenance:faces:backfill").is_none(),
            "unscheduled routine must not create a phantom scheduler entry: {state}"
        );
    }
}

fn run_rendered_cli(copy: Output<'_>, args: &[String], journal: &Path) -> CliRun {
    let executable = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            let msg = err.to_string();
            let clock = ProductionClock;
            let error = ClosedToolError::ResticUnavailable {
                detail: msg.clone(),
                guidance: msg,
            };
            if is_bare_backup_run(args)
                && let Ok(capability) = prepare(journal, &clock)
            {
                return bodies::backup::backup_run_result(
                    copy,
                    capability.record_tool_error(&clock, error),
                );
            }
            return format_backup_resolution_error(copy, args, &error);
        }
    };
    let http = UreqHttpTransport;
    run_cli_with_deps(copy, args, journal, &SystemToolRunner, &http, &executable)
}

/// Select only an actual discovery body; help and other maintenance verbs need no generation.
#[cfg(windows)]
pub fn needs_inference_generation(args: &[String], journal: &Path) -> bool {
    let args = strip_maintenance_global_flags(args);
    if maintenance_has_help(&args) {
        return false;
    }
    let [run, id, rest @ ..] = args.as_slice() else {
        return false;
    };
    if run != "run"
        || !matches!(
            id.as_str(),
            "speakers:discover-voices" | "faces:backfill" | "faces:reconcile"
        )
    {
        return false;
    }
    (rest.is_empty() || rest == ["--"])
        && (id == "speakers:discover-voices"
            || solstone_core_entity::faceprints::enabled(journal).unwrap_or(false))
}

/// The executable has acquired or authenticated and journal-validated this generation.
#[cfg(windows)]
pub fn run_cli_with_discovery_generation(
    args: &[String],
    journal: &Path,
    generation: &solstone_core_system::process::ChildLaunchContext,
) -> CliRun {
    let services = MaintenanceServices {
        routines: routines(),
        discovery_generation: Some(generation),
    };
    let run = parser::run(
        Output::terminal(solstone_core_cli_copy::terminal_locale()),
        args,
        journal,
        &services,
        None,
        None,
    );
    maybe_record_manual_completion(args, journal, run.exit_code);
    run
}

/// The maintenance requests emitted by the embedded backup owner routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbeddedBackupRoutine {
    Run,
    Verify,
    Prune,
}

/// Run an app-owned backup maintenance request through the production command
/// path, including capability admission and installed-tool resolution.
///
/// The embedding owner must admit the actual worker into its backup lifetime
/// and retain it through completion. Its transports carry that lifetime's
/// cancellation token; dropping an awaiting request must not retire the worker.
pub fn run_embedded_backup(
    journal: &Path,
    routine: EmbeddedBackupRoutine,
    runner: &dyn ToolRunner,
    http: &dyn HttpTransport,
    executable: &Path,
) -> CliRun {
    let id = match routine {
        EmbeddedBackupRoutine::Run => "backup:run",
        EmbeddedBackupRoutine::Verify => "backup:verify",
        EmbeddedBackupRoutine::Prune => "backup:prune",
    };
    run_cli_with_deps(
        Output::canonical(),
        &["run".to_owned(), id.to_owned()],
        journal,
        runner,
        http,
        executable,
    )
}

fn run_cli_with_deps(
    copy: Output<'_>,
    args: &[String],
    journal: &Path,
    runner: &dyn ToolRunner,
    http: &dyn HttpTransport,
    executable: &Path,
) -> CliRun {
    let clock = ProductionClock;
    let restore_hooks = NativeJournalMaintenance;
    let now = Timestamp::now();
    let placeholder = BackupServices {
        runner,
        http,
        clock: &clock,
        restic: None,
        rclone_path: None,
        version: env!("CARGO_PKG_VERSION"),
        journal_maintenance: &restore_hooks,
    };
    if is_bare_backup_run(args) {
        return run_admitted_backup(copy, journal, &clock, runner, executable, placeholder);
    }
    let maintenance_services = MaintenanceServices::new(routines());
    let health = HealthServices {
        now,
        zone: solstone_core_journal_config::owner_zone(journal),
    };
    match classify_maintenance_tool_resolution(args) {
        None => run_cli_with_services_in(
            copy,
            args,
            journal,
            &maintenance_services,
            Some(&placeholder),
            Some(&health),
        ),
        Some(append_only) => {
            match resolve_operational_tools(runner, journal, append_only, executable) {
                Ok(tools) => {
                    let backup_services = BackupServices {
                        restic: Some(tools.restic.invocation()),
                        rclone_path: tools.rclone_path.as_deref(),
                        ..placeholder
                    };
                    run_cli_with_services_in(
                        copy,
                        args,
                        journal,
                        &maintenance_services,
                        Some(&backup_services),
                        Some(&health),
                    )
                }
                // A journal without backup turned on skips these bodies before
                // running any tool, so a missing tool is not its error.
                Err(_) if !solstone_core_backup_runtime::backup_enabled(journal) => {
                    run_cli_with_services_in(
                        copy,
                        args,
                        journal,
                        &maintenance_services,
                        Some(&placeholder),
                        Some(&health),
                    )
                }
                Err(error) => format_backup_resolution_error(copy, args, &error),
            }
        }
    }
}

fn format_backup_resolution_error(
    copy: Output<'_>,
    args: &[String],
    error: &ClosedToolError,
) -> CliRun {
    let outer = error.to_string();
    let detail = error.detail();
    let id = classify_maintenance_routine_id(args);
    let line = match id.as_deref() {
        Some("backup:prune") => copy.message(
            "journal.cli.maintenance.backup.prune.error.detail",
            [("reason", &outer), ("detail", &detail)],
        ),
        Some("backup:erase") => copy.message(
            "journal.cli.maintenance.backup.erase.error.detail",
            [("reason", &outer), ("detail", &detail)],
        ),
        Some("backup:verify") => copy.message(
            "journal.cli.maintenance.backup.verify.error.detail",
            [("reason", &outer), ("detail", &detail)],
        ),
        Some("backup:offload") => format_offload_result(&OffloadResult {
            status: "stalled".into(),
            reason: Some(outer),
            files_marked: 0,
            bytes_marked: 0,
            files_already_marked: 0,
            bytes_already_marked: 0,
            ran_out_of_markable_media: false,
            dry_run: false,
            reason_detail: Some(detail.to_owned()),
            details: vec![],
            audit_recording_failure: None,
            recording_failure: None,
        }),
        _ => copy.message(
            "journal.cli.maintenance.backup.error.detail",
            [("reason", &outer), ("detail", &detail)],
        ),
    };
    CliRun {
        stdout: format!("{line}\n"),
        stderr: String::new(),
        exit_code: 1,
    }
}

fn run_admitted_backup(
    copy: Output<'_>,
    journal: &Path,
    clock: &dyn Clock,
    runner: &dyn ToolRunner,
    executable: &Path,
    placeholder: BackupServices<'_>,
) -> CliRun {
    match prepare(journal, clock) {
        Ok(capability) => match resolve_tools(&capability, runner, executable) {
            Ok(tools) => {
                let services = BackupServices {
                    restic: Some(tools.restic.invocation()),
                    rclone_path: tools.rclone_path.as_deref(),
                    ..placeholder
                };
                bodies::backup::backup_run_result(copy, capability.execute(&services))
            }
            Err(tool_error) => bodies::backup::backup_run_result(
                copy,
                capability.record_tool_error(clock, tool_error),
            ),
        },
        Err(result) => bodies::backup::backup_run_result(copy, result),
    }
}

fn classify_maintenance_routine_id(args: &[String]) -> Option<String> {
    let args = strip_maintenance_global_flags(args);
    let rest = args.strip_prefix(&["run".to_owned()])?;
    rest.first().cloned()
}

fn is_bare_backup_run(args: &[String]) -> bool {
    let args = strip_maintenance_global_flags(args);
    if maintenance_has_help(&args) {
        return false;
    }
    let Some((command, rest)) = args.split_first() else {
        return false;
    };
    if command != "run" {
        return false;
    }
    let Some((id, routine_args)) = rest.split_first() else {
        return false;
    };
    let forwarded = routine_args
        .strip_prefix(&["--".to_owned()])
        .unwrap_or(routine_args);
    id == "backup:run" && forwarded.is_empty()
}

/// Keep in sync with `parser::run` / `parser::run_routine` backup id matching.
fn classify_maintenance_tool_resolution(args: &[String]) -> Option<bool> {
    let args = strip_maintenance_global_flags(args);
    if maintenance_has_help(&args) {
        return None;
    }
    let (command, rest) = args.split_first()?;
    if command != "run" {
        return None;
    }
    let (id, routine_args) = rest.split_first()?;
    let forwarded = routine_args
        .strip_prefix(&["--".to_owned()])
        .unwrap_or(routine_args);
    match id.as_str() {
        "backup:prune" if forwarded.is_empty() => Some(false),
        "backup:erase" if forwarded.is_empty() => Some(false),
        "backup:verify" if forwarded.is_empty() => Some(false),
        "backup:offload" => None,
        _ => None,
    }
}

fn strip_maintenance_global_flags(args: &[String]) -> Vec<String> {
    let mut first_command = 0;
    while first_command < args.len()
        && matches!(
            args[first_command].as_str(),
            "-v" | "--verbose" | "-d" | "--debug"
        )
    {
        first_command += 1;
    }
    args[first_command..].to_vec()
}

fn maintenance_has_help(args: &[String]) -> bool {
    let end = args.iter().position(|argument| argument == "--");
    let options = end.map_or(args, |index| &args[..index]);
    options
        .iter()
        .any(|argument| matches!(argument.as_str(), "-h" | "--help"))
}

/// Run the maintenance parser with an injected registry.
pub fn run_cli_with(args: &[String], journal: &Path, services: &MaintenanceServices<'_>) -> CliRun {
    parser::run(
        Output::terminal(solstone_core_cli_copy::terminal_locale()),
        args,
        journal,
        services,
        None,
        None,
    )
}

/// Run the maintenance parser with an injected backup runtime service set.
pub fn run_cli_with_backup(
    args: &[String],
    journal: &Path,
    services: &MaintenanceServices<'_>,
    backup_services: &BackupServices<'_>,
) -> CliRun {
    parser::run(
        Output::terminal(solstone_core_cli_copy::terminal_locale()),
        args,
        journal,
        services,
        Some(backup_services),
        None,
    )
}

/// Run the maintenance parser with injected backup and health routine services.
pub fn run_cli_with_services(
    args: &[String],
    journal: &Path,
    services: &MaintenanceServices<'_>,
    backup_services: Option<&BackupServices<'_>>,
    health_services: Option<&HealthServices>,
) -> CliRun {
    run_cli_with_services_in(
        Output::terminal(solstone_core_cli_copy::terminal_locale()),
        args,
        journal,
        services,
        backup_services,
        health_services,
    )
}

fn run_cli_with_services_in(
    copy: Output<'_>,
    args: &[String],
    journal: &Path,
    services: &MaintenanceServices<'_>,
    backup_services: Option<&BackupServices<'_>>,
    health_services: Option<&HealthServices>,
) -> CliRun {
    parser::run(
        copy,
        args,
        journal,
        services,
        backup_services,
        health_services,
    )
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
        Offset::UTC
            .to_datetime(Timestamp::now())
            .date()
            .iso_week_date()
            .week()
            .unsigned_abs()
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "the composed fixture owns its temporary journal and fake services"
)]
mod composed_tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::io;
    use std::path::Path;

    use super::{HealthServices, MaintenanceServices, Output, registry, run_cli_with_services};
    use jiff::tz::TimeZone;
    use serde_json::json;
    use solstone_core_backup_runtime::hosted_runtime::HttpError;
    use solstone_core_backup_runtime::{
        BackupServices, Clock, HttpRequest, HttpResponse, HttpTransport, JournalMaintenance,
        JournalMaintenanceError, ToolOutput, ToolRequest, ToolRunner,
    };

    #[test]
    fn offload_tool_resolution_failures_report_failure() {
        use solstone_core_backup_runtime::ClosedToolError;
        for error in [
            ClosedToolError::ResticUnavailable {
                detail: "restic member missing".into(),
                guidance: "repair installed tools".into(),
            },
            ClosedToolError::RcloneUnavailable {
                detail: "rclone member missing".into(),
                guidance: "repair installed tools".into(),
            },
        ] {
            for dry_run in [false, true] {
                let mut args = vec!["run".into(), "backup:offload".into()];
                if dry_run {
                    args.push("--dry-run".into());
                }
                let result = super::format_backup_resolution_error(
                    Output::terminal(Some(solstone_core_cli_copy::ENGLISH)),
                    &args,
                    &error,
                );
                assert_eq!(result.exit_code, 1);
                assert!(result.stdout.starts_with("backup offload: stalled"));
                assert!(result.stdout.contains(error.detail()));
                assert!(result.stderr.is_empty());
            }
        }
    }

    struct Runner(RefCell<VecDeque<ToolOutput>>);

    impl ToolRunner for Runner {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            Ok(self.0.borrow_mut().pop_front().unwrap_or(ToolOutput {
                returncode: 0,
                stdout: Vec::new(),
                stderr: Vec::new(),
            }))
        }
    }

    struct Http;

    impl HttpTransport for Http {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("the composed maintenance fixture does not use HTTP")
        }
    }

    struct FixtureClock;

    impl Clock for FixtureClock {
        fn now_unix(&self) -> i64 {
            1_772_323_200
        }

        fn iso_week(&self) -> u8 {
            9
        }
    }

    struct Hooks;

    impl JournalMaintenance for Hooks {
        fn full_scan(&self, _: &Path) -> Result<(), JournalMaintenanceError> {
            panic!("maintenance routines do not restore")
        }
    }

    #[test]
    fn all_routines_compose_through_parser_registry_and_schedule_without_python() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::create_dir_all(journal.path().join("chronicle")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            json!({
                "retention": {
                    "raw_media": "keep",
                    "journal_logs": {"enabled": false}
                }
            })
            .to_string(),
        )
        .unwrap();
        let runner = Runner(RefCell::new(VecDeque::new()));
        let http = Http;
        let clock = FixtureClock;
        let hooks = Hooks;
        let backup = BackupServices {
            runner: &runner,
            http: &http,
            clock: &clock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: &hooks,
        };
        let now: jiff::Timestamp = "2026-03-02T00:00:00Z".parse().unwrap();
        let health = HealthServices {
            now,
            zone: TimeZone::UTC,
        };
        let services = MaintenanceServices::new(registry::routines());
        let run = |arguments: &[&str]| {
            run_cli_with_services(
                &arguments
                    .iter()
                    .map(|argument| (*argument).to_owned())
                    .collect::<Vec<_>>(),
                journal.path(),
                &services,
                Some(&backup),
                Some(&health),
            )
        };

        assert!(run(&["list"]).stdout.contains("backup:run"));
        assert_eq!(run(&["sync"]).exit_code, 0);

        for (id, witness, expected_exit) in [
            ("backup:run", "backup: skipped", 0),
            ("backup:prune", "backup prune:", 0),
            ("backup:verify", "backup verify:", 0),
            (
                "backup:offload",
                "offload_status=held reason=dry_run_unavailable",
                1,
            ),
            ("health:mark-raw", "new items: 0", 0),
            ("health:prune-logs", "prune-logs: disabled", 0),
        ] {
            let mut args = vec!["run", id];
            if id == "backup:offload" {
                args.push("--dry-run");
            }
            let result = run(&args);
            assert_eq!(result.exit_code, expected_exit, "{id}: {result:?}");
            assert!(result.stdout.contains(witness), "{id}: {result:?}");
        }
    }
}

#[cfg(test)]
mod resolution_tests {
    use super::*;
    use serde_json::{Value, json};
    #[cfg(unix)]
    use solstone_core_backup::get_backup_config;
    use solstone_core_backup::{
        Destination, HostedBinding, generate_and_store_keys, record_backup_result,
        record_verification_result, save_hosted_binding, set_destination, set_enabled, set_mode,
        set_offload,
    };
    use solstone_core_backup_runtime::hosted_runtime::{HttpError, HttpRequest, HttpResponse};
    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    use solstone_core_backup_runtime::install_backup_tool_resolution_started_hook;
    use solstone_core_backup_runtime::{HttpTransport, ToolOutput, ToolRequest, ToolRunner};
    fn run_cli_with_deps(
        args: &[String],
        journal: &Path,
        runner: &dyn ToolRunner,
        http: &dyn HttpTransport,
        executable: &Path,
    ) -> CliRun {
        super::run_cli_with_deps(
            Output::terminal(Some(solstone_core_cli_copy::ENGLISH)),
            args,
            journal,
            runner,
            http,
            executable,
        )
    }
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
    #[cfg(unix)]
    use solstone_core_installed_payload::code;
    use std::cell::{Cell, RefCell};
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

    fn write_file(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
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

    fn byo_journal_configured(
        repository: &str,
        backend: &str,
        access_key: &str,
        secret_key: &str,
    ) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        set_destination(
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

    fn byo_journal() -> tempfile::TempDir {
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
        assert_eq!(
            output.stdout,
            format!(
                "backup: error reason=restic_unavailable detail={}\n",
                code::MANIFEST_MISSING
            )
        );
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit_code, 1);
    }

    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    fn assert_rclone_unavailable_output(output: &CliRun) {
        assert_eq!(
            output.stdout,
            format!(
                "backup: error reason=rclone_unavailable detail={}\n",
                code::MEMBER_MISSING
            )
        );
        assert_eq!(output.stderr, "");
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
        record_verification_result(journal, "ok", json!(now), Value::Null, json!("1/52")).unwrap();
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
    fn ac2_backup_run_uses_pinned_restic_not_decoy() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        let journal = byo_journal();
        let runner = RecordingRunner::new();
        run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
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
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.contains("restic_unavailable"));
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        assert_eq!(last_backup_status(journal.path()).as_deref(), Some("error"));
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(code::MANIFEST_MISSING)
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
        let byo_output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            byo.path(),
            &byo_runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(byo_output.stdout, "backup: ok snapshot_id=snap\n");
        assert_eq!(byo_output.exit_code, 0);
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
            &args(&["run", "backup:run"]),
            operated.path(),
            &operated_runner,
            &broker,
            &exe,
        );
        assert_eq!(operated_output.stdout, "backup: ok snapshot_id=snap\n");
        assert_eq!(operated_output.exit_code, 0);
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
        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );
        assert_eq!(output.stdout, "backup: ok snapshot_id=snap\n");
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
        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &broker,
            &exe,
        );
        assert_eq!(output.stdout, "backup: ok snapshot_id=snap\n");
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
            &args(&["run", "backup:run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_eq!(output.stdout, "backup: ok snapshot_id=snap\n");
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

        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            Path::new("alias"),
            &runner,
            &broker,
            &exe,
        );

        assert_eq!(output.stdout, "backup: ok snapshot_id=snap\n");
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
            &args(&["run", "backup:run"]),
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
            Some(code::MANIFEST_MISSING)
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
            &args(&["run", "backup:run"]),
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
            Some(code::MEMBER_MISSING)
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
            &args(&["run", "backup:run"]),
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
            &args(&["run", "backup:run"]),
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
            &args(&["run", "backup:run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(output.stdout, "backup: skipped\n");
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
            &args(&["run", "backup:run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(
            output.stdout,
            "backup: error reason=journal_path_unresolved\n"
        );
        assert_eq!(output.stderr, "");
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
            &args(&["run", "backup:run"]),
            Path::new("alias"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );

        assert_eq!(output.stdout, "backup: error reason=broker_error\n");
        assert_eq!(output.stderr, "");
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
            &args(&["run", "backup:run"]),
            skipped_journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(skipped.stdout, "backup: skipped\n");
        assert_eq!(skipped.exit_code, 0);
        assert!(runner.programs.borrow().is_empty());

        let runner = RecordingRunner::new();
        let unresolved_journal = tempfile::tempdir().unwrap();
        let unresolved = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            &unresolved_journal.path().join("missing"),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(
            unresolved.stdout,
            "backup: error reason=journal_path_unresolved\n"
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
            &args(&["run", "backup:run"]),
            config_error_journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert_eq!(config_error.stdout, "backup: error reason=broker_error\n");
        assert_eq!(config_error.exit_code, 1);
        assert!(runner.programs.borrow().is_empty());
    }

    #[test]
    fn run_cli_with_deps_excludes_invalid_and_help_forms_from_capability_path() {
        let journal = tempfile::tempdir().unwrap();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        for (args, expected_exit, expected_usage) in [
            (
                args(&["run", "backup:run", "extra"]),
                2,
                "usage: solstone journal maintenance run backup:run [-h]\n",
            ),
            (
                args(&["run", "-h"]),
                0,
                "usage: solstone journal maintenance run ID [ARGS...]\n",
            ),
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
            let services = MaintenanceServices::new(crate::registry::routines());
            let expected = super::run_cli_with_services(
                &args,
                journal.path(),
                &services,
                Some(&placeholder),
                None,
            );
            let output = run_cli_with_deps(&args, journal.path(), &runner, &UnusedHttp, &temp_exe);
            assert_eq!(output, expected);
            assert_eq!(output.exit_code, expected_exit);
            if expected_exit == 0 {
                assert_eq!(output.stdout, expected_usage);
            } else {
                assert!(output.stderr.starts_with(expected_usage));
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
            &args(&["run", "backup:run"]),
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
            &args(&["run", "backup:offload"]),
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
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &BrokerHttp::new(),
            &exe,
        );
        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.contains("rclone_unavailable"));
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("rclone_unavailable")
        );
        assert_eq!(
            get_backup_config(journal.path()).unwrap()["last_backup"]["detail"].as_str(),
            Some(code::MEMBER_MISSING)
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
    fn ac7_byo_backup_routines_resolve_restic_without_rclone() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        for argv in [
            args(&["run", "backup:prune"]),
            args(&["run", "backup:verify"]),
        ] {
            let journal = byo_journal();
            let runner = RecordingRunner::new();
            run_cli_with_deps(&argv, journal.path(), &runner, &UnusedHttp, &exe);
            assert_resolved_restic(&runner.programs.borrow(), &expected, &decoy);
        }

        let journal = byo_journal();
        configure_offload(journal.path());
        for argv in [
            args(&["run", "backup:offload"]),
            args(&["run", "backup:offload", "--dry-run"]),
        ] {
            assert_eq!(classify_maintenance_tool_resolution(&argv), None);
            let runner = RecordingRunner::new();
            let run = run_cli_with_deps(&argv, journal.path(), &runner, &UnusedHttp, &exe);
            assert_ne!(run.exit_code, 0);
            assert!(runner.programs.borrow().is_empty());
        }
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn ac8_operated_prune_and_verify_do_not_resolve_rclone() {
        let package_dir = tempfile::tempdir().unwrap();
        let decoy_dir = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(package_dir.path(), b"restic", b"rclone");
        let expected = package_dir.path().join("lib/solstone-restic/restic");
        let decoy = decoy_dir.path().join("restic");
        fs::write(&decoy, b"decoy").unwrap();
        let journal = operated_journal();
        for argv in [
            args(&["run", "backup:prune"]),
            args(&["run", "backup:verify"]),
        ] {
            let runner = RecordingRunner::new();
            run_cli_with_deps(&argv, journal.path(), &runner, &BrokerHttp::new(), &exe);
            assert_resolved_restic(&runner.programs.borrow(), &expected, &decoy);
        }
    }

    #[test]
    fn ac11_list_does_not_resolve_tools() {
        let journal = tempfile::tempdir().unwrap();
        let runner = RecordingRunner::new();
        let temp_dir = tempfile::tempdir().unwrap();
        let temp_exe = temp_dir.path().join("fake_exe");
        fs::write(&temp_exe, b"placeholder").unwrap();
        run_cli_with_deps(
            &args(&["list"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &temp_exe,
        );
        assert!(runner.programs.borrow().is_empty());
    }

    #[test]
    fn injected_service_entry_points_execute_backup_run() {
        for entry_point in ["backup", "services"] {
            let journal = byo_journal();
            let runner = RecordingRunner::new();
            let http = UnusedHttp;
            let clock = ProductionClock;
            let maintenance = NativeJournalMaintenance;
            let backup_services = BackupServices {
                runner: &runner,
                http: &http,
                clock: &clock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: None,
                version: "test",
                journal_maintenance: &maintenance,
            };
            let services = MaintenanceServices::new(crate::registry::routines());
            let run_args = args(&["run", "backup:run"]);
            let output = match entry_point {
                "backup" => {
                    run_cli_with_backup(&run_args, journal.path(), &services, &backup_services)
                }
                "services" => run_cli_with_services(
                    &run_args,
                    journal.path(),
                    &services,
                    Some(&backup_services),
                    None,
                ),
                _ => unreachable!("fixed entry point"),
            };
            assert_eq!(output.stdout, "backup: ok snapshot_id=snap\n");
            assert_eq!(output.exit_code, 0);
        }
    }

    #[test]
    fn injected_service_entry_points_render_backup_run_admission_terminals_without_tools() {
        for (terminal, expected) in [
            ("skip", "backup: skipped\n"),
            (
                "unresolved",
                "backup: error reason=journal_path_unresolved\n",
            ),
            ("config-error", "backup: error reason=broker_error\n"),
        ] {
            for entry_point in ["backup", "services"] {
                let journal = tempfile::tempdir().expect("terminal journal creates");
                let journal_path = match terminal {
                    "skip" => journal.path().to_path_buf(),
                    "unresolved" => journal.path().join("missing"),
                    "config-error" => {
                        fs::create_dir_all(journal.path().join("config"))
                            .expect("config directory creates");
                        fs::write(journal.path().join("config/journal.json"), b"{")
                            .expect("malformed config writes");
                        journal.path().to_path_buf()
                    }
                    _ => unreachable!("fixed terminal"),
                };
                let runner = RecordingRunner::new();
                let http = UnusedHttp;
                let clock = ProductionClock;
                let maintenance = NativeJournalMaintenance;
                let backup_services = BackupServices {
                    runner: &runner,
                    http: &http,
                    clock: &clock,
                    restic: Some((Path::new("/fixture/bin/restic")).into()),
                    rclone_path: None,
                    version: "test",
                    journal_maintenance: &maintenance,
                };
                let services = MaintenanceServices::new(crate::registry::routines());
                let run_args = args(&["run", "backup:run"]);
                let output = match entry_point {
                    "backup" => {
                        run_cli_with_backup(&run_args, &journal_path, &services, &backup_services)
                    }
                    "services" => run_cli_with_services(
                        &run_args,
                        &journal_path,
                        &services,
                        Some(&backup_services),
                        None,
                    ),
                    _ => unreachable!("fixed entry point"),
                };
                assert_eq!(output.stdout, expected, "{terminal}/{entry_point}");
                assert_eq!(output.stderr, "", "{terminal}/{entry_point}");
                assert_eq!(
                    output.exit_code,
                    i32::from(terminal != "skip"),
                    "{terminal}/{entry_point}"
                );
                assert!(
                    runner.programs.borrow().is_empty(),
                    "{terminal}/{entry_point}"
                );
            }
        }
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
        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.contains("reason=restic_unavailable"));
        assert!(output.stdout.contains("detail=manifest-missing"));
        assert!(runner.programs.borrow().is_empty());
        fallbacks.verify();
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn altered_member_refuses_backup_run() {
        use solstone_core_installed_payload::code;

        let pkg = tempfile::tempdir().unwrap();
        let exe = build_fixture_tree(pkg.path(), b"restic", b"rclone");

        // Flip one byte of lib/solstone-restic/restic and keep same length
        let restic_path = pkg.path().join("lib/solstone-restic/restic");
        let mut bytes = fs::read(&restic_path).unwrap();
        bytes[0] ^= 0xFF;
        fs::write(&restic_path, bytes).unwrap();

        let journal = byo_journal();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.contains("reason=restic_unavailable"));
        assert!(
            output
                .stdout
                .contains(&format!("detail={}", code::MEMBER_CHANGED))
        );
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
    }

    // This fixture admits a Unix bin/lib payload; Windows requires verified native workers.
    #[cfg(unix)]
    #[test]
    fn scheduled_restart_record_and_output() {
        use solstone_core_installed_payload::{
            INSTALLED_PAYLOAD_MANIFEST, PRODUCT, code, compiled_target, render_installed_payload,
        };

        let pkg = tempfile::tempdir().unwrap();
        let exe = pkg.path().join("bin/solstone");
        write_file(pkg.path(), "bin/solstone", b"launcher");
        write_file(pkg.path(), "lib/solstone-restic/restic", b"restic");
        write_file(pkg.path(), "lib/solstone-rclone/rclone", b"rclone");
        let manifest = render_installed_payload(
            pkg.path(),
            PRODUCT,
            "999.0.0",
            compiled_target(),
            "fixture-commit",
        )
        .unwrap();
        write_file(pkg.path(), INSTALLED_PAYLOAD_MANIFEST, &manifest);

        let journal = byo_journal();
        let runner = RecordingRunner::new();
        let output = run_cli_with_deps(
            &args(&["run", "backup:run"]),
            journal.path(),
            &runner,
            &UnusedHttp,
            &exe,
        );

        assert_eq!(output.exit_code, 1);
        assert!(output.stdout.contains("reason=restic_unavailable"));
        assert!(
            output
                .stdout
                .contains(&format!("detail={}", code::RESTART_TO_FINISH_UPDATE))
        );
        assert_eq!(
            last_backup_reason(journal.path()).as_deref(),
            Some("restic_unavailable")
        );
        let config = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            config["last_backup"]["detail"].as_str(),
            Some(code::RESTART_TO_FINISH_UPDATE)
        );
        assert!(runner.programs.borrow().is_empty());
    }

    #[cfg(target_os = "ios")]
    #[test]
    fn ios_prune_reaches_callable_without_a_process() {
        struct RefuseRunner;
        impl ToolRunner for RefuseRunner {
            fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                panic!("ios prune must not run a tool");
            }
        }
        struct RefuseHttp;
        impl HttpTransport for RefuseHttp {
            fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
                panic!("ios prune must not call http");
            }
        }
        let journal = byo_journal();
        let root =
            solstone_core_journal_io::JournalRoot::open(journal.path()).expect("journal root");
        let path = root.canonical_path().to_owned();
        let runner = solstone_core_backup_runtime::ios_callable::IosRootToolRunner::new(
            std::sync::Arc::new(root),
            std::sync::Arc::new(RefuseRunner),
        )
        .expect("root runner");
        let run = run_embedded_backup(
            &path,
            EmbeddedBackupRoutine::Prune,
            &runner,
            &RefuseHttp,
            Path::new("unused"),
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.is_empty());
        assert!(run.stdout.contains("ios_backup_startup_admission_missing"));
        assert!(!run.stdout.contains("prune is not available"));
    }
}
