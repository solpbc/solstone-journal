// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native owner for background-service lifecycle.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(test)]
use solstone_core::installation_context::installation_recovery_copy;
use solstone_core_cli::{ServiceAction, ServiceInstallationGuardArguments};
use solstone_core_installation_identity::{
    CleanupTargetKind, GuardFields, OwnerBase, PlatformTag, ProtectedJournals,
    load_installation_binding, may_remove_cleanup_target, parse_service_guard_environment,
    read_installation_journal_census, root_token_from_path,
};
use solstone_core_journal::resolve_identity_root_from_executable_dir;
use solstone_core_journal_io::{
    DetailedAtomicOutcome, acquire_existing_parent_lock, atomic_replace_detailed,
};
use solstone_core_service_unit::{
    SERVICE_STOP_TIMEOUT_SECONDS, SERVICE_UNIT_BYTE_LIMIT, build_service_environment,
    expected_service_launchers, is_managed_launchd_plist, managed_service_command_tail,
    render_launchd_plist, render_systemd_unit,
};
use solstone_core_setup::legacy_health::upgrade_legacy_supervisor_lock;
use solstone_core_system::lifecycle::{clear_readiness, wait_ready};
use solstone_core_system::process::SystemProcessInstanceSource;
use solstone_core_system_health::{SyncRescanDiagnosis, describe_sync_rescan_in};

use solstone_core_cli_copy::{display_for, render_for};

use crate::{discover_binary_home, resolve_process_journal_path};

const LABEL: &str = "org.solpbc.solstone";
const UNIT: &str = "solstone.service";
pub(crate) const LOCK_NAME: &str = ".solstone-service.lock";
const UNIT_LIMIT: u64 = SERVICE_UNIT_BYTE_LIMIT;
const OUTPUT_LIMIT: u64 = 256 * 1024;
const OBSERVATION_TIMEOUT: Duration = Duration::from_secs(15);
const START_TIMEOUT: Duration = Duration::from_secs(130);
const STOP_TIMEOUT: Duration = Duration::from_secs(40);
const MUTATION_TIMEOUT: Duration = Duration::from_secs(60);
const READY_TIMEOUT: Duration = Duration::from_secs(120);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const SERVICE_SYNC_DIAGNOSTIC_FILENAME: &str = "service-diagnostic.check";
#[cfg(test)]
const READY_TIMEOUT_MESSAGE: &str = "service did not become ready within 120 seconds";
const SERVICE_GUARD_ENVIRONMENT_NAMES: [&str; 4] = [
    "SOLSTONE_INSTALLATION_NAMESPACE",
    "SOLSTONE_INSTALLATION_ID",
    "SOLSTONE_INSTALLATION_GENERATION",
    "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Platform {
    Linux,
    Darwin,
}

#[derive(Debug)]
pub(crate) enum UnitTruth {
    Absent,
    Managed(UnitSnapshot),
    Foreign,
    Unknown(String),
}

#[derive(Clone, Debug)]
pub(crate) struct UnitSnapshot {
    device: u64,
    inode: u64,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RuntimeTruth {
    Absent,
    Managed {
        active: bool,
    },
    /// The registration exists but is not the one journal manages. The payload names
    /// which check rejected it, because the bare refusal is unactionable: an operator
    /// who added a drop-in deliberately cannot tell that from a corrupted unit, and
    /// journal correctly declines to overwrite either.
    Foreign(&'static str),
    Unknown(String),
}

/// The command the person typed. A refusal names it however deep in the work it
/// happened, and [`next_step`] says how to do the same thing by hand, if one
/// command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnerCommand {
    Install,
    Start,
    Stop,
    Down,
    Restart,
    Status,
    Up,
    Uninstall,
    ChangeFolder,
}

impl fmt::Display for OwnerCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Install => "solstone journal service install",
            Self::Start => "solstone journal service start",
            Self::Stop => "solstone journal service stop",
            Self::Down => "solstone journal service down",
            Self::Restart => "solstone journal service restart",
            Self::Status => "solstone journal service status",
            Self::Up => "solstone journal service up",
            Self::Uninstall => "solstone journal service uninstall",
            Self::ChangeFolder => "solstone journal config journal",
        })
    }
}

struct CommandResult {
    code: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
enum ServiceError {
    Detail(String),
    Complete(String),
}

impl From<String> for ServiceError {
    fn from(detail: String) -> Self {
        Self::Detail(detail)
    }
}

impl From<ServiceError> for String {
    fn from(error: ServiceError) -> Self {
        match error {
            ServiceError::Detail(text) | ServiceError::Complete(text) => text,
        }
    }
}

pub fn run(action: ServiceAction) -> ExitCode {
    match run_inner(action) {
        Ok(code) => code,
        Err(ServiceError::Complete(message)) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
        Err(ServiceError::Detail(message)) => {
            eprintln!(
                "{}",
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.error.details",
                    [("detail", &(safe(&message)))]
                )
            );
            ExitCode::FAILURE
        }
    }
}

/// Only the Windows journal app runs `__app-status` and `__sign-in`.
#[cfg(test)]
const WINDOWS_ONLY: &str = "this service command is only available on Windows";

fn run_inner(action: ServiceAction) -> Result<ExitCode, ServiceError> {
    // Refused before the platform probe, so the reason is always this one.
    if matches!(
        action,
        ServiceAction::AppStatus
            | ServiceAction::SignIn { .. }
            | ServiceAction::Switch { .. }
            | ServiceAction::StopForUpdate
            | ServiceAction::RestoreUpdateIntent
    ) {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.windows.only",
            &[],
        )
        .into());
    }
    if let ServiceAction::Install {
        port: _,
        installation_guard: _,
        initial_start_at_sign_in: Some(_),
    } = &action
    {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.windows.only",
            &[],
        )
        .into());
    }
    let platform = platform()?;
    let home = discover_binary_home().map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.home",
            [("error", &(format!("{:?}", error)))],
        )
    })?;
    match action {
        ServiceAction::Install {
            port,
            installation_guard,
            initial_start_at_sign_in,
        } => {
            if initial_start_at_sign_in.is_some() {
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.windows.only",
                    &[],
                )
                .into());
            }
            let guard = resolve_installation_guard(installation_guard, || {
                load_existing_installation_guard(&home)
            })?;
            let requested = port
                .as_ref()
                .map(|port| port.canonical_decimal().to_owned());
            install(platform, &home, requested.as_deref(), &guard)
                .map(ExitCode::from)
                .map_err(Into::into)
        }
        ServiceAction::Uninstall => uninstall(platform, &home)
            .map(ExitCode::from)
            .map_err(Into::into),
        ServiceAction::Start => start(platform, &home).map(ExitCode::from),
        ServiceAction::Stop => stop(OwnerCommand::Stop, platform, &home)
            .map(ExitCode::from)
            .map_err(Into::into),
        ServiceAction::Down => stop(OwnerCommand::Down, platform, &home)
            .map(ExitCode::from)
            .map_err(Into::into),
        ServiceAction::Restart { if_installed } => {
            restart(platform, &home, if_installed).map(ExitCode::from)
        }
        ServiceAction::Status => status(OwnerCommand::Status, platform, &home).map_err(Into::into),
        ServiceAction::Up => up(platform, &home),
        // Only the Windows installer's update hook runs this.
        ServiceAction::ResumeAfterUpdate => Ok(ExitCode::SUCCESS),
        ServiceAction::BeforeUninstall => Ok(ExitCode::SUCCESS),
        ServiceAction::AppStatus
        | ServiceAction::SignIn { .. }
        | ServiceAction::Switch { .. }
        | ServiceAction::StopForUpdate
        | ServiceAction::RestoreUpdateIntent => Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.windows.only",
            &[],
        )
        .into()),
        ServiceAction::Logs { .. } => unreachable!("logs dispatch is handled by main"),
    }
}

fn resolve_installation_guard(
    arguments: Option<ServiceInstallationGuardArguments>,
    load_existing: impl FnOnce() -> Result<GuardFields, String>,
) -> Result<GuardFields, ServiceError> {
    match arguments {
        Some(arguments) => parse_installation_guard(arguments).map_err(Into::into),
        None => {
            load_existing().map_err(|error| ServiceError::Complete(service_install_recovery(error)))
        }
    }
}

fn load_existing_installation_guard(home: &Path) -> Result<GuardFields, String> {
    let executable = std::env::current_exe().map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.resolve.the.solstone.executable",
            [("error", &(error))],
        )
    })?;
    let executable_dir = executable.parent().ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.the.solstone.executable.has.no.containing.directory",
            &[],
        )
    })?;
    let root = resolve_identity_root_from_executable_dir(executable_dir).ok_or_else(|| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.find.the.solstone.installation.from",
            [("path", &(executable_dir.display()))],
        )
    })?;
    let root_token = root_token_from_path(&root).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.verify.the.solstone.installation",
            [("error", &(error))],
        )
    })?;
    let owner =
        OwnerBase::at_home(home.to_path_buf(), PlatformTag::current()).map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.could.not.verify.the.solstone.setup.storage",
                [("error", &(error))],
            )
        })?;
    let binding = load_installation_binding(&owner, &root_token).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.verify.the.saved.installation",
            [("error", &(error))],
        )
    })?;
    Ok(GuardFields::from_binding(&binding))
}

/// Whether this process inherited the complete installation guard for the
/// executable and owner that launched it. Invalid, partial, stale, or missing
/// values deliberately remain indistinguishable from an unguarded foreground
/// invocation.
pub(crate) fn current_process_has_matching_installation_guard() -> bool {
    let environment = SERVICE_GUARD_ENVIRONMENT_NAMES
        .into_iter()
        .filter_map(|name| {
            std::env::var(name)
                .ok()
                .map(|value| (name.to_owned(), value))
        })
        .collect();
    environment_matches_installation_guard(
        &environment,
        discover_binary_home,
        load_existing_installation_guard,
    )
}

fn environment_matches_installation_guard<Discover, Load, DiscoverError, LoadError>(
    environment: &BTreeMap<String, String>,
    discover_home: Discover,
    load_guard: Load,
) -> bool
where
    Discover: FnOnce() -> Result<PathBuf, DiscoverError>,
    Load: FnOnce(&Path) -> Result<GuardFields, LoadError>,
{
    let Ok(Some(inherited)) = parse_service_guard_environment(environment) else {
        return false;
    };
    let Ok(home) = discover_home() else {
        return false;
    };
    load_guard(&home).is_ok_and(|expected| inherited == expected)
}

fn service_install_recovery(detail: String) -> String {
    solstone_core::installation_context::installation_recovery_copy_for(
        crate::host_locale(),
        &detail,
    )
}

pub(crate) fn platform() -> Result<Platform, String> {
    if cfg!(target_os = "linux") {
        Ok(Platform::Linux)
    } else if cfg!(target_os = "macos") {
        Ok(Platform::Darwin)
    } else {
        Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac",
            &[],
        ))
    }
}

/// Per-user unit path (`systemd --user` / LaunchAgents). The loopback port the
/// unit starts is machine-wide and shared across logins; do not derive a
/// per-user port from this.
pub(crate) fn unit_path(platform: Platform, home: &Path) -> PathBuf {
    match platform {
        Platform::Linux => home.join(".config/systemd/user").join(UNIT),
        Platform::Darwin => home
            .join("Library/LaunchAgents")
            .join(format!("{LABEL}.plist")),
    }
}

fn parse_installation_guard(
    arguments: ServiceInstallationGuardArguments,
) -> Result<GuardFields, String> {
    let environment = BTreeMap::from([
        (
            "SOLSTONE_INSTALLATION_NAMESPACE".to_owned(),
            arguments.namespace,
        ),
        ("SOLSTONE_INSTALLATION_ID".to_owned(), arguments.id),
        (
            "SOLSTONE_INSTALLATION_GENERATION".to_owned(),
            arguments.generation,
        ),
        (
            "SOLSTONE_INSTALLATION_JOURNAL_TOKEN".to_owned(),
            arguments.journal_token,
        ),
    ]);
    parse_service_guard_environment(&environment)
        .map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.service.install.invalid.installation.identity.arguments",
                [("error", &(error))],
            )
        })?
        .ok_or_else(|| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.install.requires.installation.identity.arguments",
                &[],
            )
        })
}

/// The port a first installation takes when nothing names one.
const DEFAULT_SERVICE_PORT: &str = "5015";

/// Resolve the port an install should register.
///
/// An explicit `--port` always wins. Without one, an existing registration
/// keeps the port it already carries: re-registering on the default moved an
/// established journal off its own port and reported success, which is the
/// same defect measured on Windows as `"supervisor" "6123"` becoming
/// `"supervisor" "5015"`.
fn resolve_install_port(
    platform: Platform,
    requested: Option<&str>,
    initial: &UnitTruth,
) -> String {
    if let Some(port) = requested {
        return port.to_owned();
    }
    let UnitTruth::Managed(snapshot) = initial else {
        return DEFAULT_SERVICE_PORT.to_owned();
    };
    let installed = match platform {
        Platform::Linux => String::from_utf8(snapshot.bytes.clone())
            .ok()
            .and_then(|unit| solstone_core_service_unit::systemd_unit_port(&unit)),
        Platform::Darwin => solstone_core_service_unit::launchd_plist_port(&snapshot.bytes),
    };
    installed.unwrap_or_else(|| DEFAULT_SERVICE_PORT.to_owned())
}

fn install(
    platform: Platform,
    home: &Path,
    requested_port: Option<&str>,
    guard: &GuardFields,
) -> Result<u8, String> {
    let _lock = service_lock(home)?;
    let journal = resolve_process_journal_path()
        .map_err(|_| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.install.could.not.resolve.journal",
                &[],
            )
        })?
        .path;
    if platform == Platform::Darwin {
        cleanup_stale_launchd(home)?;
    }
    let target = unit_path(platform, home);
    let initial = classify_unit(platform, &target)?;
    let upgrade_legacy_lock = platform == Platform::Linux
        && matches!(
            &initial,
            UnitTruth::Managed(snapshot) if !systemd_unit_has_installation_guard(&snapshot.bytes)
        );
    if matches!(initial, UnitTruth::Foreign | UnitTruth::Unknown(_)) {
        return Err(truth_error(OwnerCommand::Install, &target, &initial));
    }
    let port_owned = resolve_install_port(platform, requested_port, &initial);
    let port = port_owned.as_str();
    ensure_health_dir(&journal)?;
    let runtime = observe_runtime(platform, &target)?;
    if matches!(runtime, RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_)) {
        return Err(runtime_error(OwnerCommand::Install, platform, runtime));
    }

    let parent = target.parent().ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.has.no.parent",
            &[],
        )
    })?;
    ensure_real_dir_chain(home, parent)?;
    let launcher = home.join(".local/bin/solstone");
    let launcher_metadata = fs::metadata(&launcher).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.launcher.is.unavailable",
            [("error", &(error))],
        )
    })?;
    if !launcher_metadata.is_file() || launcher_metadata.permissions().mode() & 0o111 == 0 {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.launcher.is.not.an.executable.regular.file",
            &[],
        ));
    }
    let runtime_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .map(|dir| version_independent_runtime_dir(&dir))
        .ok_or_else(|| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.install.current.executable.has.no.directory",
                &[],
            )
        })?;
    let environment = build_service_environment(
        path_text(home)?,
        std::env::var("PATH").ok().as_deref(),
        path_text(&runtime_dir)?,
        guard,
    );
    let bytes = match platform {
        Platform::Linux => {
            render_systemd_unit(&environment, path_text(&launcher)?, port).into_bytes()
        }
        Platform::Darwin => render_launchd_plist(&environment, path_text(&launcher)?, port),
    };

    if matches!(runtime, RuntimeTruth::Managed { .. }) {
        remove_runtime_registration(OwnerCommand::Install, platform, &target)?;
    }
    revalidate_initial(platform, &target, &initial)?;
    if upgrade_legacy_lock {
        upgrade_legacy_supervisor_lock(&journal)?;
    }
    require_published(atomic_replace_detailed(&target, &bytes, 0o644))?;
    println!(
        "{}",
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.wrote",
            [("path", &(path_display(&target)))]
        )
    );

    match platform {
        Platform::Linux => {
            require_success(
                run_fixed(systemctl(&["--user", "daemon-reload"]), MUTATION_TIMEOUT)?,
                "journal.cli.host.service.manager.reload.systemd",
            )?;
            require_success(
                run_fixed(systemctl(&["--user", "enable", UNIT]), MUTATION_TIMEOUT)?,
                "journal.cli.host.service.manager.enable.service",
            )?;
            println!(
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.enabled",
                    &[]
                )
            );
        }
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective().as_raw();
            clear_readiness(&journal).map_err(|error| {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.could.not.clear.the.service.s.ready.state",
                    [("error", &(error))],
                )
            })?;
            require_success(
                run_fixed(
                    launchctl(&["bootstrap", &format!("gui/{uid}"), path_text(&target)?]),
                    START_TIMEOUT,
                )?,
                "journal.cli.host.service.manager.load.service",
            )?;
            println!(
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.loaded.into.launchd",
                    &[]
                )
            );
        }
    }
    Ok(0)
}

/// A journal-folder change holds the service lock before taking the wrapper
/// lock. Observation failures are refusals, and publication preserves the
/// existing registration's port and sign-in intent.
pub(crate) struct JournalRelocation {
    lock: Option<solstone_core_journal_io::ExistingParentLock>,
    platform: Platform,
    home: PathBuf,
    executable_dir: PathBuf,
    identity_root: PathBuf,
    published_guard: Option<GuardFields>,
    initial: UnitTruth,
    runtime: RuntimeTruth,
    journal: PathBuf,
    port: String,
}

impl JournalRelocation {
    pub(crate) fn prepare(
        home: &Path,
        executable: &Path,
        journal: &Path,
        identity_root: &Path,
    ) -> Result<Self, String> {
        let lock = service_lock(home)?;
        let platform = platform()?;
        let target = unit_path(platform, home);
        let initial = classify_unit(platform, &target)?;
        if matches!(initial, UnitTruth::Foreign | UnitTruth::Unknown(_)) {
            return Err(truth_error(OwnerCommand::ChangeFolder, &target, &initial));
        }
        let runtime = observe_runtime(platform, &target)?;
        if matches!(runtime, RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_)) {
            return Err(runtime_error(OwnerCommand::ChangeFolder, platform, runtime));
        }
        if matches!(initial, UnitTruth::Absent) && !matches!(runtime, RuntimeTruth::Absent) {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.registration.has.no.matching.managed.file",
                &[],
            ));
        }
        let port = match &initial {
            UnitTruth::Managed(snapshot) => match platform {
                Platform::Linux => systemd_route_repair_port(snapshot, &target)?,
                Platform::Darwin => solstone_core_service_unit::launchd_plist_port(&snapshot.bytes)
                    .ok_or_else(|| {
                        render_for(
                            crate::host_locale(),
                            "journal.cli.host.service.service.registration.has.no.valid.port",
                            &[],
                        )
                    })?,
            },
            _ => DEFAULT_SERVICE_PORT.into(),
        };
        Ok(Self {
            lock: Some(lock),
            platform,
            home: home.to_owned(),
            executable_dir: executable
                .parent()
                .ok_or_else(|| {
                    render_for(
                        crate::host_locale(),
                        "journal.cli.host.service.executable.parent",
                        &[],
                    )
                })?
                .to_owned(),
            identity_root: identity_root.to_owned(),
            published_guard: None,
            initial,
            runtime,
            journal: journal.to_owned(),
            port,
        })
    }

    pub(crate) fn installed(&self) -> bool {
        matches!(self.initial, UnitTruth::Managed(_))
    }
    pub(crate) fn running(&self) -> bool {
        matches!(self.runtime, RuntimeTruth::Managed { active: true })
    }

    pub(crate) fn stop(&mut self) -> Result<(), String> {
        let target = unit_path(self.platform, &self.home);
        revalidate_initial(self.platform, &target, &self.initial)?;
        let runtime = observe_runtime(self.platform, &target)?;
        if stop_requires_manager(
            OwnerCommand::ChangeFolder,
            self.platform,
            &self.initial,
            runtime,
        )? {
            let result = match self.platform {
                Platform::Linux => run_fixed(systemctl(&["--user", "stop", UNIT]), STOP_TIMEOUT)?,
                Platform::Darwin => run_fixed(
                    launchctl(&[
                        "kill",
                        "SIGTERM",
                        &format!("gui/{}/{LABEL}", nix::unistd::Uid::effective()),
                    ]),
                    STOP_TIMEOUT,
                )?,
            };
            require_success(
                result,
                "journal.cli.host.service.manager.stop.service.before.changing.journal.folder",
            )?;
            wait_runtime_quiescent(OwnerCommand::ChangeFolder, self.platform, &target)?;
        }
        clear_readiness(&self.journal).map_err(|error| error.to_string())
    }

    pub(crate) fn publish(&mut self, guard: &GuardFields) -> Result<(), String> {
        if !self.installed() {
            self.journal = guard.journal_token.to_path_buf();
            self.published_guard = Some(guard.clone());
            return Ok(());
        }
        let target = unit_path(self.platform, &self.home);
        revalidate_initial(self.platform, &target, &self.initial)?;
        let runtime = observe_runtime(self.platform, &target)?;
        if matches!(runtime, RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_)) {
            return Err(runtime_error(
                OwnerCommand::ChangeFolder,
                self.platform,
                runtime,
            ));
        }
        if matches!(runtime, RuntimeTruth::Managed { active: true }) {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.became.active.during.the.journal.folder.change",
                &[],
            ));
        }
        let runtime_dir = version_independent_runtime_dir(&self.executable_dir);
        let environment = build_service_environment(
            path_text(&self.home)?,
            std::env::var("PATH").ok().as_deref(),
            path_text(&runtime_dir)?,
            guard,
        );
        let launcher = self.home.join(".local/bin/solstone");
        let bytes = match self.platform {
            Platform::Linux => {
                render_systemd_unit(&environment, path_text(&launcher)?, &self.port).into_bytes()
            }
            Platform::Darwin => {
                render_launchd_plist(&environment, path_text(&launcher)?, &self.port)
            }
        };
        if self.platform == Platform::Darwin && matches!(runtime, RuntimeTruth::Managed { .. }) {
            remove_runtime_registration(OwnerCommand::ChangeFolder, self.platform, &target)?;
        }
        revalidate_initial(self.platform, &target, &self.initial)?;
        require_published(atomic_replace_detailed(&target, &bytes, 0o644))?;
        self.initial = classify_unit(self.platform, &target)?;
        self.journal = guard.journal_token.to_path_buf();
        self.published_guard = Some(guard.clone());
        if self.platform == Platform::Linux {
            require_success(
                run_fixed(systemctl(&["--user", "daemon-reload"]), MUTATION_TIMEOUT)?,
                "journal.cli.host.service.manager.reload.service.after.changing.journal.folder",
            )?;
        }
        Ok(())
    }

    pub(crate) fn start(&mut self) -> Result<(), String> {
        let target = unit_path(self.platform, &self.home);
        revalidate_initial(self.platform, &target, &self.initial)?;
        let runtime = observe_runtime(self.platform, &target)?;
        if matches!(runtime, RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_)) {
            return Err(runtime_error(
                OwnerCommand::ChangeFolder,
                self.platform,
                runtime,
            ));
        }
        clear_readiness(&self.journal).map_err(|error| error.to_string())?;
        if self.platform == Platform::Darwin && matches!(runtime, RuntimeTruth::Absent) {
            require_success(
                run_fixed(
                    launchctl(&[
                        "bootstrap",
                        &format!("gui/{}", nix::unistd::Uid::effective()),
                        path_text(&target)?,
                    ]),
                    START_TIMEOUT,
                )?,
                "journal.cli.host.service.manager.load.service.after.changing.journal.folder",
            )?;
        }
        let result = match self.platform {
            Platform::Linux => run_fixed(
                systemctl(&["--user", "--no-block", "start", UNIT]),
                START_TIMEOUT,
            )?,
            Platform::Darwin => run_fixed(
                launchctl(&[
                    "kickstart",
                    &format!("gui/{}/{LABEL}", nix::unistd::Uid::effective()),
                ]),
                START_TIMEOUT,
            )?,
        };
        require_success(
            result,
            "journal.cli.host.service.manager.start.after.changing.journal.folder",
        )?;
        // The notified supervisor must read identity. A concurrent setup may
        // hold identity while waiting to publish its service unit, so do not
        // retain service authority across that dependency.
        drop(self.lock.take());
        wait_started(&self.journal, READY_TIMEOUT, POLL_INTERVAL)?;
        if let Some(expected) = &self.published_guard {
            let owner = OwnerBase::at_home(self.home.clone(), PlatformTag::current())
                .map_err(|error| error.to_string())?;
            let token =
                root_token_from_path(&self.identity_root).map_err(|error| error.to_string())?;
            let binding =
                load_installation_binding(&owner, &token).map_err(|error| error.to_string())?;
            if GuardFields::from_binding(&binding) != *expected {
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder",
                    &[],
                ));
            }
        }
        let _lock = service_lock(&self.home)?;
        revalidate_initial(self.platform, &target, &self.initial)
    }
}

/// Republishes an already-classified Linux unit for journal-route repair.
///
/// The caller owns [`service_lock`] for this entire operation. The unit is
/// reloaded after publication and restarted only when it was already active,
/// preserving an intentionally inactive service.
pub(crate) fn republish_linux_unit_for_route_repair(
    home: &Path,
    executable_dir: &Path,
    guard: &GuardFields,
    initial_runtime: &RuntimeTruth,
) -> Result<(), String> {
    let target = unit_path(Platform::Linux, home);
    let initial = classify_unit(Platform::Linux, &target)?;
    let UnitTruth::Managed(snapshot) = &initial else {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written",
            &[],
        ));
    };
    let launcher = home.join(".local/bin/solstone");
    let launcher_metadata = fs::metadata(&launcher).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.route.repair.service.launcher.is.unavailable",
            [("error", &(error))],
        )
    })?;
    if !launcher_metadata.is_file() || launcher_metadata.permissions().mode() & 0o111 == 0 {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular",
            &[],
        ));
    }
    let port = systemd_route_repair_port(snapshot, &target)?;
    let runtime_dir = version_independent_runtime_dir(executable_dir);
    let environment = build_service_environment(
        path_text(home)?,
        std::env::var("PATH").ok().as_deref(),
        path_text(&runtime_dir)?,
        guard,
    );
    let bytes = render_systemd_unit(&environment, path_text(&launcher)?, &port).into_bytes();
    revalidate_initial(Platform::Linux, &target, &initial)?;
    require_published(atomic_replace_detailed(&target, &bytes, 0o644))?;
    refresh_linux_route_repair_runtime(initial_runtime, |args, timeout| {
        run_fixed(systemctl(args), timeout)
    })
}

fn refresh_linux_route_repair_runtime<F>(
    initial_runtime: &RuntimeTruth,
    mut run: F,
) -> Result<(), String>
where
    F: FnMut(&[&str], Duration) -> Result<CommandResult, String>,
{
    require_success(
        run(&["--user", "daemon-reload"], MUTATION_TIMEOUT)?,
        "journal.cli.host.service.manager.reload.systemd.for.route.repair",
    )?;
    if matches!(initial_runtime, RuntimeTruth::Managed { active: true }) {
        require_success(
            run(&["--user", "restart", UNIT], START_TIMEOUT)?,
            "journal.cli.host.service.manager.restart.service.for.route.repair",
        )?;
    }
    Ok(())
}

fn systemd_route_repair_port(snapshot: &UnitSnapshot, unit: &Path) -> Result<String, String> {
    let text = std::str::from_utf8(&snapshot.bytes).map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.route.repair.service.unit.is.not.utf",
            &[],
        )
    })?;
    let exec = text
        .lines()
        .find_map(|line| line.strip_prefix("ExecStart="))
        .ok_or_else(|| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.route.repair.service.unit.has.no.execstart",
                &[],
            )
        })?;
    let launchers = expected_launchers(Platform::Linux, unit).ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.has.no.trusted.home.ancestor",
            &[],
        )
    })?;
    let arguments = launchers
        .iter()
        .find_map(|launcher| systemd_unit_arguments(exec, launcher))
        .ok_or_else(|| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart",
                &[],
            )
        })?;
    let tail = match arguments.as_slice() {
        [_, journal, rest @ ..] if journal == "journal" => rest,
        [_, rest @ ..] => rest,
        _ => {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail",
                &[],
            ));
        }
    };
    match tail {
        [verb, port]
            if matches!(verb.as_str(), "start" | "supervisor")
                && solstone_core_operational_logs::parse_service_port(port).is_ok() =>
        {
            Ok(port.clone())
        }
        [verb] if verb == "supervisor" => Ok("5015".to_owned()),
        _ => Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail",
            &[],
        )),
    }
}

fn uninstall(platform: Platform, home: &Path) -> Result<u8, String> {
    let _lock = service_lock(home)?;
    let target = unit_path(platform, home);
    let initial = classify_unit(platform, &target)?;
    let runtime = observe_runtime(platform, &target)?;
    if matches!(runtime, RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_)) {
        return Err(runtime_error(OwnerCommand::Uninstall, platform, runtime));
    }
    if matches!(initial, UnitTruth::Foreign | UnitTruth::Unknown(_)) {
        return Err(truth_error(OwnerCommand::Uninstall, &target, &initial));
    }
    if matches!(initial, UnitTruth::Absent) {
        return match runtime {
            RuntimeTruth::Absent => {
                println!(
                    "{}",
                    render_for(
                        crate::host_locale(),
                        "journal.cli.host.service.service.was.not.installed",
                        &[]
                    )
                );
                Ok(0)
            }
            RuntimeTruth::Managed { .. } => {
                remove_runtime_registration(OwnerCommand::Uninstall, platform, &target)?;
                println!(
                    "{}",
                    render_for(
                        crate::host_locale(),
                        "journal.cli.host.service.removed.stale.service.registration",
                        &[]
                    )
                );
                Ok(0)
            }
            other => Err(runtime_error(OwnerCommand::Uninstall, platform, other)),
        };
    }
    let UnitTruth::Managed(snapshot) = initial else {
        unreachable!("foreign and unknown unit truth returned above")
    };
    verify_snapshot(platform, &target, &snapshot)?;
    match platform {
        Platform::Linux => {
            if matches!(runtime, RuntimeTruth::Managed { .. }) {
                require_success(
                    run_fixed(systemctl(&["--user", "stop", UNIT]), STOP_TIMEOUT)?,
                    "journal.cli.host.service.manager.stop.service",
                )?;
                require_success(
                    run_fixed(systemctl(&["--user", "disable", UNIT]), MUTATION_TIMEOUT)?,
                    "journal.cli.host.service.manager.disable.service",
                )?;
            }
        }
        Platform::Darwin if matches!(runtime, RuntimeTruth::Managed { .. }) => {
            let uid = nix::unistd::Uid::effective().as_raw();
            require_success(
                run_fixed(
                    launchctl(&["bootout", &format!("gui/{uid}/{LABEL}")]),
                    STOP_TIMEOUT,
                )?,
                "journal.cli.host.service.manager.request.launchd.unload",
            )?;
            wait_runtime_absent(OwnerCommand::Uninstall, platform, &target)?;
        }
        Platform::Darwin => {}
    }
    verify_snapshot(platform, &target, &snapshot)?;
    if !service_unit_may_be_removed(home, &target, platform) {
        println!(
            "{}",
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.preserved.service.unit",
                [("path", &(path_display(&target)))]
            )
        );
        return Ok(0);
    }
    fs::remove_file(&target).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.remove.service.unit",
            [("error", &(error))],
        )
    })?;
    if platform == Platform::Linux {
        require_success(
            run_fixed(systemctl(&["--user", "daemon-reload"]), MUTATION_TIMEOUT)?,
            "journal.cli.host.service.manager.reload.systemd",
        )?;
    }
    println!(
        "{}",
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.removed",
            [("path", &(path_display(&target)))]
        )
    );
    Ok(0)
}

/// The setup parent holds the identity lock while this Unix service child runs,
/// so this census intentionally reads without taking `owner.lock`.
fn service_unit_may_be_removed(home: &Path, target: &Path, platform: Platform) -> bool {
    let Ok(owner) = OwnerBase::at_home(
        home.to_path_buf(),
        match platform {
            Platform::Linux => PlatformTag::Linux,
            Platform::Darwin => PlatformTag::Macos,
        },
    ) else {
        return false;
    };
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    let executable_dir = executable.parent().unwrap_or_else(|| Path::new("."));
    let root = resolve_identity_root_from_executable_dir(executable_dir)
        .unwrap_or_else(|| executable_dir.to_path_buf());
    let Ok(root_token) = root_token_from_path(&root) else {
        return false;
    };
    let Ok(census) = read_installation_journal_census(&owner, &root_token, false) else {
        return false;
    };
    let mut protected = ProtectedJournals::new(owner.platform());
    for record in census.records {
        protected.insert(record.journal_token.to_path_buf());
    }
    may_remove_cleanup_target(
        target,
        CleanupTargetKind::PerInstall,
        false,
        census.registry_known,
        &protected,
        owner.platform(),
    ) == solstone_core_installation_identity::CleanupTargetDecision::Remove
}

fn remove_runtime_registration(
    command: OwnerCommand,
    platform: Platform,
    target: &Path,
) -> Result<(), String> {
    match platform {
        Platform::Linux => {
            require_success(
                run_fixed(systemctl(&["--user", "stop", UNIT]), STOP_TIMEOUT)?,
                "journal.cli.host.service.manager.stop.stale.service",
            )?;
            require_success(
                run_fixed(systemctl(&["--user", "disable", UNIT]), MUTATION_TIMEOUT)?,
                "journal.cli.host.service.manager.disable.stale.service",
            )?;
            wait_runtime_quiescent(command, platform, target)
        }
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective().as_raw();
            require_success(
                run_fixed(
                    launchctl(&["bootout", &format!("gui/{uid}/{LABEL}")]),
                    STOP_TIMEOUT,
                )?,
                "journal.cli.host.service.manager.unload.stale.service",
            )?;
            wait_runtime_absent(command, platform, target)
        }
    }
}

fn start(platform: Platform, home: &Path) -> Result<u8, ServiceError> {
    let journal = kickstart(OwnerCommand::Start, platform, home)?;
    wait_started(&journal, READY_TIMEOUT, POLL_INTERVAL)?;
    println!(
        "{}",
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.started",
            &[]
        )
    );
    Ok(0)
}

fn wait_started(journal: &Path, timeout: Duration, poll: Duration) -> Result<(), ServiceError> {
    match wait_ready(journal, timeout, poll) {
        Some(_) => Ok(()),
        None => Err(ready_timeout_message(journal)),
    }
}

/// Asks the service manager to start the unit and returns the journal it serves;
/// the caller owns waiting for readiness.
fn kickstart(command: OwnerCommand, platform: Platform, home: &Path) -> Result<PathBuf, String> {
    kickstart_with_journal(command, platform, home, resolved_journal)
}

fn kickstart_with_journal(
    command: OwnerCommand,
    platform: Platform,
    home: &Path,
    resolve_journal: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let _lock = service_lock(home)?;
    let target = unit_path(platform, home);
    let unit = require_managed(command, platform, &target)?;
    let runtime = require_owned_runtime(command, platform, &target)?;
    let journal = resolve_journal()?;
    if matches!(runtime, RuntimeTruth::Managed { active: true }) {
        // An active manager does not republish readiness for a repeated start.
        // Bind the caller's selected journal before preserving its ready marker.
        if !active_service_uses_journal(platform, &unit, &journal) {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal",
                &[],
            ));
        }
        return Ok(journal);
    }
    clear_readiness(&journal).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.clear.the.service.s.ready.state",
            [("error", &(error))],
        )
    })?;
    if platform == Platform::Darwin && matches!(runtime, RuntimeTruth::Absent) {
        require_success(
            run_fixed(
                launchctl(&[
                    "bootstrap",
                    &format!("gui/{}", nix::unistd::Uid::effective()),
                    path_text(&target)?,
                ]),
                START_TIMEOUT,
            )?,
            "journal.cli.host.service.manager.load.installed.service",
        )?;
    }
    let result = match platform {
        Platform::Linux => run_fixed(systemctl(&["--user", "start", UNIT]), START_TIMEOUT)?,
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective().as_raw();
            run_fixed(
                launchctl(&["kickstart", &format!("gui/{uid}/{LABEL}")]),
                START_TIMEOUT,
            )?
        }
    };
    require_success(result, "journal.cli.host.service.manager.start.service")?;
    Ok(journal)
}

fn active_service_uses_journal(platform: Platform, unit: &UnitSnapshot, journal: &Path) -> bool {
    let environment = match platform {
        Platform::Linux => {
            let Ok(text) = std::str::from_utf8(&unit.bytes) else {
                return false;
            };
            text.lines()
                .filter_map(|line| line.strip_prefix("Environment="))
                .filter_map(|line| line.trim_matches('"').split_once('='))
                .filter(|(name, _)| SERVICE_GUARD_ENVIRONMENT_NAMES.contains(name))
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect()
        }
        Platform::Darwin => {
            let Ok(plist) = plist::Value::from_reader(std::io::Cursor::new(&unit.bytes)) else {
                return false;
            };
            let Some(values) = plist
                .as_dictionary()
                .and_then(|dict| dict.get("EnvironmentVariables"))
                .and_then(plist::Value::as_dictionary)
            else {
                return false;
            };
            values
                .iter()
                .filter(|(name, _)| SERVICE_GUARD_ENVIRONMENT_NAMES.contains(&name.as_str()))
                .filter_map(|(name, value)| {
                    value
                        .as_string()
                        .map(|value| (name.clone(), value.to_owned()))
                })
                .collect()
        }
    };
    let Ok(Some(guard)) = parse_service_guard_environment(&environment) else {
        return false;
    };
    solstone_core_installation_identity::journal_path_matches_token(journal, &guard.journal_token)
        .unwrap_or(false)
}

fn stop(command: OwnerCommand, platform: Platform, home: &Path) -> Result<u8, String> {
    let _lock = service_lock(home)?;
    let target = unit_path(platform, home);
    let unit = classify_unit(platform, &target)?;
    if matches!(unit, UnitTruth::Foreign | UnitTruth::Unknown(_)) {
        return Err(truth_error(command, &target, &unit));
    }
    let runtime = observe_runtime(platform, &target)?;
    if stop_requires_manager(command, platform, &unit, runtime)? {
        let result = match platform {
            Platform::Linux => run_fixed(systemctl(&["--user", "stop", UNIT]), STOP_TIMEOUT)?,
            Platform::Darwin => {
                let uid = nix::unistd::Uid::effective().as_raw();
                run_fixed(
                    launchctl(&["kill", "SIGTERM", &format!("gui/{uid}/{LABEL}")]),
                    STOP_TIMEOUT,
                )?
            }
        };
        require_success(result, "journal.cli.host.service.manager.stop.service")?;
    }
    if let Ok(journal) = resolved_journal() {
        clear_readiness(&journal).map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be",
                [("error", &(error))],
            )
        })?;
    }
    println!(
        "{}",
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.stopped",
            &[]
        )
    );
    Ok(0)
}

fn stop_requires_manager(
    command: OwnerCommand,
    platform: Platform,
    unit: &UnitTruth,
    runtime: RuntimeTruth,
) -> Result<bool, String> {
    match runtime {
        RuntimeTruth::Foreign(_) | RuntimeTruth::Unknown(_) => {
            Err(runtime_error(command, platform, runtime))
        }
        RuntimeTruth::Absent if matches!(unit, UnitTruth::Absent) => Err(not_installed()),
        RuntimeTruth::Absent | RuntimeTruth::Managed { active: false } => Ok(false),
        RuntimeTruth::Managed { active: true } => Ok(true),
    }
}

fn restart(platform: Platform, home: &Path, if_installed: bool) -> Result<u8, ServiceError> {
    let _lock = service_lock(home)?;
    let target = unit_path(platform, home);
    let unit = classify_unit(platform, &target)?;
    match &unit {
        UnitTruth::Absent => {}
        UnitTruth::Managed(_) => {}
        other => return Err(truth_error(OwnerCommand::Restart, &target, other).into()),
    }
    let runtime = require_owned_runtime(OwnerCommand::Restart, platform, &target)?;
    if matches!(unit, UnitTruth::Absent) && matches!(runtime, RuntimeTruth::Absent) {
        return if if_installed {
            Ok(0)
        } else {
            Err(not_installed().into())
        };
    }
    let journal = resolved_journal()?;
    clear_readiness(&journal).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.could.not.clear.the.service.s.ready.state",
            [("error", &(error))],
        )
    })?;
    let result = match platform {
        Platform::Linux => run_fixed(systemctl(&["--user", "restart", UNIT]), START_TIMEOUT)?,
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective().as_raw();
            if matches!(runtime, RuntimeTruth::Managed { active: true }) {
                let kill = run_fixed(
                    launchctl(&["kill", "SIGTERM", &format!("gui/{uid}/{LABEL}")]),
                    STOP_TIMEOUT,
                )?;
                require_success(
                    kill,
                    "journal.cli.host.service.manager.stop.service.before.restart",
                )?;
            }
            run_fixed(
                launchctl(&["kickstart", &format!("gui/{uid}/{LABEL}")]),
                START_TIMEOUT,
            )?
        }
    };
    require_success(result, "journal.cli.host.service.manager.restart.service")?;
    if wait_ready(&journal, READY_TIMEOUT, POLL_INTERVAL).is_none() {
        return Err(ready_timeout_message(&journal));
    }
    println!(
        "{}",
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.restarted",
            &[]
        )
    );
    Ok(0)
}

fn status(command: OwnerCommand, platform: Platform, home: &Path) -> Result<ExitCode, String> {
    let target = unit_path(platform, home);
    match classify_unit(platform, &target)? {
        UnitTruth::Absent => {
            println!(
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.not.installed",
                    &[]
                )
            );
            println!(
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install",
                    &[]
                )
            );
            print_no_supervisor_sync_diagnosis();
            Ok(ExitCode::from(1))
        }
        UnitTruth::Managed(_) => {
            println!(
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.installed",
                    &[]
                )
            );
            match observe_runtime(platform, &target)? {
                RuntimeTruth::Managed { active: true } => {
                    println!(
                        "{}",
                        display_for(
                            crate::host_locale(),
                            "journal.cli.host.service.state.running",
                            [(
                                "manager",
                                &(if platform == Platform::Linux {
                                    "systemd"
                                } else {
                                    "launchd"
                                })
                            )]
                        )
                    );
                    #[cfg(target_os = "linux")]
                    if let Some(line) = after_logout_line(home) {
                        println!("{line}");
                    }
                    println!();
                    return Ok(crate::health::run(false, false));
                }
                RuntimeTruth::Managed { active: false } | RuntimeTruth::Absent => {
                    println!(
                        "{}",
                        render_for(
                            crate::host_locale(),
                            "journal.cli.host.service.state.stopped",
                            &[]
                        )
                    );
                    print_no_supervisor_sync_diagnosis();
                }
                other => return Err(runtime_error(command, platform, other)),
            }
            Ok(ExitCode::SUCCESS)
        }
        other => Err(truth_error(command, &target, &other)),
    }
}

fn up(platform: Platform, home: &Path) -> Result<ExitCode, ServiceError> {
    up_with_journal(platform, home, resolved_journal)
}

fn up_with_journal(
    platform: Platform,
    home: &Path,
    resolve_journal: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<ExitCode, ServiceError> {
    let target = unit_path(platform, home);
    require_managed(OwnerCommand::Up, platform, &target)?;
    let started = match observe_runtime(platform, &target)? {
        RuntimeTruth::Absent | RuntimeTruth::Managed { active: false } => {
            kickstart(OwnerCommand::Up, platform, home)?;
            true
        }
        RuntimeTruth::Managed { active: true } => false,
        other => return Err(runtime_error(OwnerCommand::Up, platform, other).into()),
    };
    let journal = resolve_journal()?;
    wait_started(&journal, READY_TIMEOUT, POLL_INTERVAL)?;
    if started {
        println!(
            "{}",
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.started",
                &[]
            )
        );
    }
    let _ = status(OwnerCommand::Up, platform, home)?;
    // The rest of setup, pairing included, happens in the browser, and an owner who brought the
    // journal up from a terminal was never told where that is.
    println!();
    if cfg!(any(target_os = "linux", target_os = "macos")) {
        println!(
            "{}",
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.open.your.journal.solstone.journal.open",
                &[]
            )
        );
    } else {
        println!(
            "{}",
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.open.your.journal",
                [("url", &(crate::settings::journal_url(&journal)))]
            )
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn resolved_journal() -> Result<PathBuf, String> {
    resolve_process_journal_path()
        .map(|line| line.path)
        .map_err(|_| {
            render_for(
                crate::host_locale(),
                "journal.cli.host.service.could.not.resolve.journal",
                &[],
            )
        })
}

fn ready_timeout_message(journal: &Path) -> ServiceError {
    match sync_rescan_diagnosis(journal) {
        Some(message) => message,
        None => ServiceError::Detail(render_for(
            crate::host_locale(),
            "journal.cli.host.service.ready.timeout",
            &[],
        )),
    }
}

fn sync_rescan_diagnosis(journal: &Path) -> Option<ServiceError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_secs_f64());
    let process_source = SystemProcessInstanceSource;
    service_sync_error(describe_sync_rescan_in(
        journal,
        SERVICE_SYNC_DIAGNOSTIC_FILENAME,
        now,
        &process_source,
        crate::host_locale(),
    ))
}

fn service_sync_error(diagnosis: SyncRescanDiagnosis) -> Option<ServiceError> {
    match diagnosis {
        SyncRescanDiagnosis::Clean(_) => None,
        SyncRescanDiagnosis::Waiting(message) => Some(ServiceError::Detail(message)),
        SyncRescanDiagnosis::HeartbeatNeedsAttention(message)
        | SyncRescanDiagnosis::AdmissionWaitNeedsAttention(message)
        | SyncRescanDiagnosis::Unsafe(message) => Some(ServiceError::Complete(message)),
    }
}

fn print_no_supervisor_sync_diagnosis() {
    if let Ok(journal) = resolved_journal()
        && let Some(message) = sync_rescan_diagnosis(&journal)
    {
        println!("{}", String::from(message));
    }
}

pub(crate) fn service_lock(
    home: &Path,
) -> Result<solstone_core_journal_io::ExistingParentLock, String> {
    acquire_existing_parent_lock(
        home,
        OsStr::new(LOCK_NAME),
        Duration::from_secs(10),
        Duration::from_millis(50),
    )
    .map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.lock",
            [("error", &(error))],
        )
    })
}

pub(crate) fn classify_unit(platform: Platform, path: &Path) -> Result<UnitTruth, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(UnitTruth::Absent);
        }
        Err(error) => {
            return Ok(UnitTruth::Unknown(display_for(
                crate::host_locale(),
                "journal.cli.host.service.metadata",
                [("error", &(error))],
            )));
        }
    };
    if !metadata.file_type().is_file() {
        return Ok(UnitTruth::Foreign);
    }
    if metadata.len() > UNIT_LIMIT {
        return Ok(UnitTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.unit.exceeds.mib",
            &[],
        )));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    match File::open(path).and_then(|file| file.take(UNIT_LIMIT + 1).read_to_end(&mut bytes)) {
        Ok(_) if bytes.len() as u64 <= UNIT_LIMIT => {}
        Ok(_) => {
            return Ok(UnitTruth::Unknown(render_for(
                crate::host_locale(),
                "journal.cli.host.service.unit.exceeds.mib",
                &[],
            )));
        }
        Err(error) => {
            return Ok(UnitTruth::Unknown(display_for(
                crate::host_locale(),
                "journal.cli.host.service.read",
                [("error", &(error))],
            )));
        }
    }
    let Some(launchers) = expected_launchers(platform, path) else {
        return Ok(UnitTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.unit.path.has.no.trusted.home.ancestor",
            &[],
        )));
    };
    let managed = match platform {
        Platform::Linux => launchers
            .iter()
            .any(|launcher| systemd_managed(&bytes, launcher)),
        Platform::Darwin => launchers
            .iter()
            .any(|launcher| launchd_managed(&bytes, launcher, LABEL)),
    };
    Ok(if managed {
        UnitTruth::Managed(UnitSnapshot {
            device: metadata.dev(),
            inode: metadata.ino(),
            bytes,
        })
    } else {
        UnitTruth::Foreign
    })
}

fn systemd_managed(bytes: &[u8], launcher: &Path) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let sections = text
        .lines()
        .filter(|line| line.starts_with('['))
        .collect::<Vec<_>>();
    if sections != ["[Unit]", "[Service]", "[Install]"] {
        return false;
    }
    let mut singleton = BTreeMap::new();
    let mut environment = BTreeMap::new();
    let allowed = BTreeSet::from([
        "Description",
        "After",
        "StartLimitIntervalSec",
        "StartLimitBurst",
        "UMask",
        "Type",
        "TimeoutStartSec",
        "ExecStart",
        "Restart",
        "RestartSec",
        "KillMode",
        "TimeoutStopSec",
        "LimitNOFILE",
        "StandardOutput",
        "StandardError",
        "WantedBy",
    ]);
    for line in text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('['))
    {
        let Some((key, value)) = line.split_once('=') else {
            return false;
        };
        if key == "Environment" {
            let value = value.trim_matches('"');
            let Some((name, value)) = value.split_once('=') else {
                return false;
            };
            if !matches!(
                name,
                "HOME"
                    | "PATH"
                    | "PYTHONUNBUFFERED"
                    | "_SOLSTONE_JOURNAL_OVERRIDE"
                    | "ANTHROPIC_API_KEY"
                    | "GOOGLE_API_KEY"
                    | "OPENAI_API_KEY"
                    | "PLAUD_ACCESS_TOKEN"
                    | "REVAI_ACCESS_TOKEN"
                    | "SOLSTONE_INSTALLATION_NAMESPACE"
                    | "SOLSTONE_INSTALLATION_ID"
                    | "SOLSTONE_INSTALLATION_GENERATION"
                    | "SOLSTONE_INSTALLATION_JOURNAL_TOKEN"
            ) || environment.insert(name, value).is_some()
            {
                return false;
            }
        } else if !allowed.contains(key) || singleton.insert(key, value).is_some() {
            return false;
        }
    }
    let Some(exec) = singleton.get("ExecStart") else {
        return false;
    };
    let service_type = singleton.get("Type").copied();
    let safety_fields = match (
        singleton.get("KillMode").copied(),
        singleton.get("TimeoutStopSec").copied(),
    ) {
        (Some("control-group"), Some(timeout))
            if timeout == SERVICE_STOP_TIMEOUT_SECONDS.to_string() || timeout == "30" =>
        {
            true
        }
        (None, None) => {
            service_type == Some("simple") && systemd_unit_is_legacy_supervisor(exec, launcher)
        }
        _ => false,
    };
    singleton.get("Description") == Some(&"Solstone Supervisor")
        && singleton.get("After") == Some(&"default.target")
        && systemd_unit_exec_matches(exec, launcher)
        && environment.contains_key("HOME")
        && environment.contains_key("PATH")
        && service_guard_is_valid(&environment)
        && environment
            .get("PYTHONUNBUFFERED")
            .is_none_or(|value| *value == "1")
        && matches!(service_type, Some("notify" | "simple"))
        && singleton
            .get("StartLimitIntervalSec")
            .is_none_or(|value| *value == "120")
        && singleton
            .get("StartLimitBurst")
            .is_none_or(|value| *value == "10")
        && singleton.contains_key("StartLimitIntervalSec")
            == singleton.contains_key("StartLimitBurst")
        && singleton
            .get("TimeoutStartSec")
            .is_none_or(|value| *value == "120")
        && singleton.get("UMask").is_none_or(|value| *value == "0077")
        && singleton.get("Restart") == Some(&"on-failure")
        && singleton.get("RestartSec") == Some(&"5")
        && safety_fields
        && singleton
            .get("LimitNOFILE")
            .is_none_or(|value| *value == "4096")
        && singleton.get("WantedBy") == Some(&"default.target")
        && systemd_logs_are_managed(&singleton)
}

fn service_guard_is_valid(environment: &BTreeMap<&str, &str>) -> bool {
    let mut guard = BTreeMap::new();
    for name in [
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ] {
        if let Some(value) = environment.get(name) {
            guard.insert(name.to_owned(), (*value).to_owned());
        }
    }
    parse_service_guard_environment(&guard).is_ok()
}

fn systemd_unit_has_installation_guard(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    text.lines()
        .filter_map(|line| line.strip_prefix("Environment="))
        .map(|value| value.trim_matches('"'))
        .any(|value| value.starts_with("SOLSTONE_INSTALLATION_NAMESPACE="))
}

fn systemd_unit_exec_matches(value: &str, launcher: &Path) -> bool {
    systemd_unit_arguments(value, launcher)
        .is_some_and(|arguments| managed_command_tail(&arguments[1..]))
}

fn systemd_unit_is_legacy_supervisor(value: &str, launcher: &Path) -> bool {
    systemd_unit_arguments(value, launcher)
        .is_some_and(|arguments| arguments.get(1).is_some_and(|verb| verb == "supervisor"))
}

fn systemd_unit_arguments(value: &str, launcher: &Path) -> Option<Vec<String>> {
    let expected = launcher.to_str()?;
    if let Some(tail) = value
        .strip_prefix(expected)
        .and_then(|tail| tail.strip_prefix(' '))
    {
        let mut arguments = vec![expected.to_owned()];
        arguments.extend(tail.split_whitespace().map(str::to_owned));
        return Some(arguments);
    }
    parse_systemd_words(value)
        .filter(|arguments| arguments.first().is_some_and(|value| value == expected))
}

fn systemd_logs_are_managed(singleton: &BTreeMap<&str, &str>) -> bool {
    match (
        singleton.get("StandardOutput"),
        singleton.get("StandardError"),
    ) {
        (None, None) => true,
        (Some(output), Some(error)) => {
            output.starts_with("append:")
                && output.ends_with("/health/service.log")
                && (*error == *output || *error == "inherit")
        }
        _ => false,
    }
}

fn launchd_managed(bytes: &[u8], launcher: &Path, expected_label: &str) -> bool {
    is_managed_launchd_plist(bytes, launcher, expected_label)
}

fn cleanup_stale_launchd(home: &Path) -> Result<(), String> {
    let directory = home.join("Library/LaunchAgents");
    let metadata = match fs::symlink_metadata(&directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(display_for(
                crate::host_locale(),
                "journal.cli.host.service.inspect.launchd.directory",
                [("error", &(error))],
            ));
        }
    };
    if !metadata.file_type().is_dir() {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.launchd.directory.is.not.a.real.directory",
            &[],
        ));
    }
    let canonical = directory.join(format!("{LABEL}.plist"));
    let mut candidates = fs::read_dir(&directory)
        .map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.scan.launchd.directory",
                [("error", &(error))],
            )
        })?
        .map(|entry| {
            entry.map(|entry| entry.path()).map_err(|error| {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.scan.launchd.entry",
                    [("error", &(error))],
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    candidates.sort();
    for candidate in candidates {
        if candidate != canonical && !stale_launchd_name(&candidate) {
            continue;
        }
        // The file's path says which of several agents stopped the install.
        let refused = |truth| truth_error(OwnerCommand::Install, &candidate, &truth);
        let snapshot =
            read_unit_snapshot(&candidate).map_err(|error| refused(UnitTruth::Unknown(error)))?;
        let value = plist::Value::from_reader_xml(snapshot.bytes.as_slice())
            .map_err(|error| refused(UnitTruth::Unknown(error.to_string())))?;
        let dictionary = value
            .as_dictionary()
            .ok_or_else(|| refused(UnitTruth::Foreign))?;
        let label = dictionary
            .get("Label")
            .and_then(plist::Value::as_string)
            .ok_or_else(|| refused(UnitTruth::Foreign))?;
        if label != LABEL && !label.starts_with(&format!("{LABEL}.")) {
            return Err(refused(UnitTruth::Foreign));
        }
        let arguments = dictionary
            .get("ProgramArguments")
            .and_then(plist::Value::as_array);
        let program = dictionary.get("Program").and_then(plist::Value::as_string);
        if arguments.is_some() && program.is_some() {
            return Err(refused(UnitTruth::Foreign));
        }
        let launcher = arguments
            .and_then(|arguments| arguments.first())
            .and_then(plist::Value::as_string)
            .or(program)
            .map(PathBuf::from)
            .ok_or_else(|| refused(UnitTruth::Foreign))?;
        let current_launchers = [
            home.join(".local/bin/journal"),
            home.join(".local/bin/solstone"),
            home.join(".local/bin/sol"),
        ];
        if candidate == canonical && current_launchers.contains(&launcher) {
            continue;
        }
        let program_only = arguments.is_none();
        if !matches!(
            launcher.file_name().and_then(OsStr::to_str),
            Some("journal" | "solstone" | "sol")
        ) || !stale_launchd_managed(dictionary, label, &launcher)
        {
            return Err(refused(UnitTruth::Foreign));
        }
        let launchers = [launcher.clone(), launcher.clone()];
        match observe_launchd_registration(label, &candidate, &launchers, program_only)? {
            RuntimeTruth::Absent => {}
            RuntimeTruth::Managed { .. } => {
                let uid = nix::unistd::Uid::effective().as_raw();
                require_success(
                    run_fixed(
                        launchctl(&["bootout", &format!("gui/{uid}"), path_text(&candidate)?]),
                        STOP_TIMEOUT,
                    )?,
                    "journal.cli.host.service.manager.unload.stale.launchd.service",
                )?;
                wait_launchd_absent(label, &candidate, &launchers, program_only)?;
            }
            other => return Err(stale_launchd_error(label, other)),
        }
        let actual = read_unit_snapshot(&candidate).map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.recheck.stale.launchd.unit",
                [("error", &(error))],
            )
        })?;
        if !same_snapshot(&snapshot, &actual) {
            return Err(display_for(
                crate::host_locale(),
                "journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved",
                [("path", &(path_display(&candidate)))],
            ));
        }
        fs::remove_file(&candidate).map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.remove.stale.launchd.unit",
                [("error", &(error))],
            )
        })?;
        println!(
            "{}",
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.removed.stale.launchd.plist",
                [("path", &(path_display(&candidate)))]
            )
        );
    }
    Ok(())
}

fn stale_launchd_managed(dictionary: &plist::Dictionary, label: &str, launcher: &Path) -> bool {
    let allowed = BTreeSet::from([
        "EnvironmentVariables",
        "ExitTimeOut",
        "KeepAlive",
        "Label",
        "Program",
        "ProgramArguments",
        "RunAtLoad",
        "SoftResourceLimits",
        "StandardErrorPath",
        "StandardOutPath",
    ]);
    if !dictionary.keys().all(|key| allowed.contains(key.as_str()))
        || dictionary.get("Label").and_then(plist::Value::as_string) != Some(label)
    {
        return false;
    }
    match (
        dictionary
            .get("ProgramArguments")
            .and_then(plist::Value::as_array),
        dictionary.get("Program").and_then(plist::Value::as_string),
    ) {
        (Some(arguments), None) => {
            let arguments = arguments
                .iter()
                .map(plist::Value::as_string)
                .collect::<Option<Vec<_>>>();
            arguments.is_some_and(|arguments| {
                arguments.first().copied() == launcher.to_str()
                    && managed_command_tail(&arguments[1..])
            })
        }
        (None, Some(program)) => Some(program) == launcher.to_str(),
        _ => false,
    }
}

fn stale_launchd_name(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let bytes = name.as_encoded_bytes();
    bytes.starts_with(b"org.solpbc.solstone.") && bytes.ends_with(b".plist")
}

fn read_unit_snapshot(path: &Path) -> Result<UnitSnapshot, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.metadata",
            [("error", &(error))],
        )
    })?;
    if !metadata.file_type().is_file() {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.entry.is.not.a.regular.file",
            &[],
        ));
    }
    if metadata.len() > UNIT_LIMIT {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.unit.exceeds.mib",
            &[],
        ));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    File::open(path)
        .and_then(|file| file.take(UNIT_LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.read",
                [("error", &(error))],
            )
        })?;
    if bytes.len() as u64 > UNIT_LIMIT {
        return Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.unit.exceeds.mib",
            &[],
        ));
    }
    Ok(UnitSnapshot {
        device: metadata.dev(),
        inode: metadata.ino(),
        bytes,
    })
}

fn parse_systemd_words(value: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut characters = value.chars().peekable();
    let mut quoted = false;
    while let Some(character) = characters.next() {
        match character {
            '"' => quoted = !quoted,
            '\\' => {
                let escaped = characters.next()?;
                match escaped {
                    'n' => word.push('\n'),
                    'r' => word.push('\r'),
                    't' => word.push('\t'),
                    'x' => word.push(char::from_u32(parse_hex(&mut characters, 2)?)?),
                    'u' => word.push(char::from_u32(parse_hex(&mut characters, 4)?)?),
                    other => word.push(other),
                }
            }
            '$' if characters.peek() == Some(&'$') => {
                characters.next();
                word.push('$');
            }
            '%' if characters.peek() == Some(&'%') => {
                characters.next();
                word.push('%');
            }
            character if character.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            character => word.push(character),
        }
    }
    if quoted {
        return None;
    }
    if !word.is_empty() {
        words.push(word);
    }
    Some(words)
}

fn systemd_drop_ins_are_trusted(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    let Some(paths) = parse_systemd_words(value) else {
        return false;
    };
    !paths.is_empty()
        && paths
            .iter()
            .all(|path| trusted_systemd_vendor_drop_in(Path::new(path)))
}

fn trusted_systemd_vendor_drop_in(path: &Path) -> bool {
    let vendor_directory = Path::new("/usr/lib/systemd/user/service.d");
    if path.parent() != Some(vendor_directory)
        || path.extension() != Some(OsStr::new("conf"))
        || path.file_stem().is_none()
    {
        return false;
    }
    let trusted_directories = [
        Path::new("/"),
        Path::new("/usr"),
        Path::new("/usr/lib"),
        Path::new("/usr/lib/systemd"),
        Path::new("/usr/lib/systemd/user"),
        vendor_directory,
    ];
    if !trusted_directories
        .iter()
        .all(|directory| trusted_root_owned_directory(directory))
    {
        return false;
    }
    let Ok(file) = fs::symlink_metadata(path) else {
        return false;
    };
    file.file_type().is_file() && file.uid() == 0 && file.permissions().mode() & 0o022 == 0
}

fn trusted_root_owned_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| {
        metadata.file_type().is_dir()
            && metadata.uid() == 0
            && metadata.permissions().mode() & 0o022 == 0
    })
}

fn parse_hex(
    characters: &mut std::iter::Peekable<impl Iterator<Item = char>>,
    digits: usize,
) -> Option<u32> {
    let mut value = 0_u32;
    for _ in 0..digits {
        value = value.checked_mul(16)?;
        value = value.checked_add(characters.next()?.to_digit(16)?)?;
    }
    Some(value)
}

pub(crate) fn observe_runtime(
    platform: Platform,
    canonical: &Path,
) -> Result<RuntimeTruth, String> {
    let launchers = expected_launchers(platform, canonical).ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.has.no.trusted.home.ancestor",
            &[],
        )
    })?;
    match platform {
        Platform::Linux => {
            let result = run_fixed(
                systemctl(&[
                    "--user",
                    "show",
                    UNIT,
                    "--property=Id,LoadState,ActiveState,SubState,FragmentPath,SourcePath,DropInPaths,ExecStart,UnitFileState",
                    "--no-pager",
                ]),
                OBSERVATION_TIMEOUT,
            )?;
            classify_systemd_runtime(&result, canonical, &launchers)
        }
        Platform::Darwin => observe_launchd_registration(LABEL, canonical, &launchers, false),
    }
}

fn classify_systemd_runtime(
    result: &CommandResult,
    canonical: &Path,
    launchers: &[PathBuf],
) -> Result<RuntimeTruth, String> {
    if result.code != 0 || !result.stderr.is_empty() {
        return Ok(RuntimeTruth::Unknown(result_message(result)));
    }
    let text = std::str::from_utf8(&result.stdout).map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.systemd.observation.was.not.utf",
            &[],
        )
    })?;
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Ok(RuntimeTruth::Unknown(render_for(
                crate::host_locale(),
                "journal.cli.host.service.malformed.systemd.property",
                &[],
            )));
        };
        if values.insert(key, value).is_some() {
            return Ok(RuntimeTruth::Unknown(display_for(
                crate::host_locale(),
                "journal.cli.host.service.duplicate.systemd.property",
                [("key", &(key))],
            )));
        }
    }
    let absent_keys = BTreeSet::from([
        "Id",
        "LoadState",
        "ActiveState",
        "SubState",
        "FragmentPath",
        "SourcePath",
        "DropInPaths",
        "UnitFileState",
    ]);
    let Some(id) = values.get("Id") else {
        return Ok(RuntimeTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.incomplete.systemd.property.set",
            &[],
        )));
    };
    let Some(load_state) = values.get("LoadState") else {
        return Ok(RuntimeTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.incomplete.systemd.property.set",
            &[],
        )));
    };
    if *id != UNIT {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.unit.name",
        ));
    }
    if *load_state == "not-found" {
        return if values.keys().copied().collect::<BTreeSet<_>>() == absent_keys
            && values["ActiveState"] == "inactive"
            && values["SubState"] == "dead"
            && values["FragmentPath"].is_empty()
            && values["SourcePath"].is_empty()
            && values["DropInPaths"].is_empty()
            && values["UnitFileState"].is_empty()
        {
            Ok(RuntimeTruth::Absent)
        } else {
            Ok(RuntimeTruth::Unknown(render_for(
                crate::host_locale(),
                "journal.cli.host.service.conflicting.absent.systemd.state",
                &[],
            )))
        };
    }
    let loaded_keys = BTreeSet::from([
        "Id",
        "LoadState",
        "ActiveState",
        "SubState",
        "FragmentPath",
        "SourcePath",
        "DropInPaths",
        "ExecStart",
        "UnitFileState",
    ]);
    if values.keys().copied().collect::<BTreeSet<_>>() != loaded_keys {
        return Ok(RuntimeTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.incomplete.systemd.property.set",
            &[],
        )));
    }
    // Report which check rejected the unit, in the order an operator would fix them.
    if !systemd_drop_ins_are_trusted(values["DropInPaths"]) {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.unit.dropin",
        ));
    }
    if values["FragmentPath"] != path_text(canonical)? {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.unit.file",
        ));
    }
    if !launchers
        .iter()
        .any(|launcher| systemd_runtime_exec_matches(values["ExecStart"], launcher))
    {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.unit.launcher",
        ));
    }
    if values["LoadState"] != "loaded"
        || !values["SourcePath"].is_empty()
        || !matches!(values["UnitFileState"], "enabled" | "disabled" | "static")
    {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.unit.state",
        ));
    }
    let active = match (values["ActiveState"], values["SubState"]) {
        ("active", "running") => true,
        ("inactive", "dead") | ("failed", "failed") => false,
        ("activating", "start")
        | ("activating", "start-pre")
        | ("deactivating", "stop")
        | ("deactivating", "stop-sigterm") => false,
        _ => {
            return Ok(RuntimeTruth::Unknown(render_for(
                crate::host_locale(),
                "journal.cli.host.service.unrecognized.systemd.active.substate.pair",
                &[],
            )));
        }
    };
    Ok(RuntimeTruth::Managed { active })
}

fn systemd_runtime_exec_matches(value: &str, launcher: &Path) -> bool {
    let Some(expected) = launcher.to_str() else {
        return false;
    };
    let Some(value) = value
        .strip_prefix("{ ")
        .and_then(|value| value.strip_suffix(" }"))
    else {
        return false;
    };
    let allowed = BTreeSet::from([
        "path",
        "argv[]",
        "ignore_errors",
        "start_time",
        "stop_time",
        "pid",
        "code",
        "status",
    ]);
    let mut fields = BTreeMap::new();
    for field in value.split(" ; ") {
        let Some((name, value)) = field.split_once('=') else {
            return false;
        };
        if !allowed.contains(name) || fields.insert(name, value).is_some() {
            return false;
        }
    }
    let Some(arguments) = fields
        .get("argv[]")
        .and_then(|value| parse_systemd_words(value))
    else {
        return false;
    };
    fields.get("path") == Some(&expected)
        && arguments.first().is_some_and(|value| value == expected)
        && managed_command_tail(&arguments[1..])
        && fields.get("ignore_errors") == Some(&"no")
}

fn observe_launchd_registration(
    label: &str,
    canonical: &Path,
    launchers: &[PathBuf],
    program_only: bool,
) -> Result<RuntimeTruth, String> {
    let uid = nix::unistd::Uid::effective().as_raw();
    let result = run_fixed(
        launchctl(&["print", &format!("gui/{uid}/{label}")]),
        OBSERVATION_TIMEOUT,
    )?;
    let absent =
        format!("Bad request.\nCould not find service \"{label}\" in domain for user gui: {uid}\n");
    if result.code == 113 && result.stdout.is_empty() && result.stderr == absent.as_bytes() {
        return Ok(RuntimeTruth::Absent);
    }
    if result.code != 0 || !result.stderr.is_empty() {
        return Ok(RuntimeTruth::Unknown(result_message(&result)));
    }
    classify_launchd_runtime(&result, label, canonical, launchers, uid, program_only)
}

fn classify_launchd_runtime(
    result: &CommandResult,
    label: &str,
    canonical: &Path,
    launchers: &[PathBuf],
    uid: u32,
    program_only: bool,
) -> Result<RuntimeTruth, String> {
    if result.code != 0 || !result.stderr.is_empty() {
        return Ok(RuntimeTruth::Unknown(result_message(result)));
    }
    let text = std::str::from_utf8(&result.stdout).map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.launchd.observation.was.not.utf",
            &[],
        )
    })?;
    if !text.starts_with(&format!("gui/{uid}/{label} = {{\n"))
        || field(text, "path") != Some(path_text(canonical)?)
        || field(text, "type") != Some("LaunchAgent")
    {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.agent.other",
        ));
    }
    let Some(arguments) = launchd_arguments(text) else {
        return Ok(RuntimeTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.launchd.omitted.or.malformed.arguments",
            &[],
        )));
    };
    if !launchers.iter().any(|launcher| {
        field(text, "program") == launcher.to_str()
            && arguments.first().copied() == launcher.to_str()
    }) || !(managed_command_tail(&arguments[1..]) || (program_only && arguments.len() == 1))
    {
        return Ok(RuntimeTruth::Foreign(
            "journal.cli.host.service.refused.agent.program",
        ));
    }
    match field(text, "state") {
        Some("running") => Ok(RuntimeTruth::Managed { active: true }),
        Some(_) => Ok(RuntimeTruth::Managed { active: false }),
        None => Ok(RuntimeTruth::Unknown(render_for(
            crate::host_locale(),
            "journal.cli.host.service.launchd.omitted.the.runtime.state",
            &[],
        ))),
    }
}

fn launchd_arguments(text: &str) -> Option<Vec<&str>> {
    let tail = text.split_once("\targuments = {\n")?.1;
    let block = tail.split_once("\t}\n")?.0;
    let arguments = block
        .lines()
        .map(|line| line.strip_prefix("\t\t"))
        .collect::<Option<Vec<_>>>()?;
    (!arguments.is_empty()).then_some(arguments)
}

fn managed_command_tail(arguments: &[impl AsRef<str>]) -> bool {
    managed_service_command_tail(arguments)
}

fn expected_launchers(platform: Platform, unit: &Path) -> Option<[PathBuf; 3]> {
    let home = match platform {
        Platform::Linux => unit.ancestors().nth(4),
        Platform::Darwin => unit.ancestors().nth(3),
    }?;
    Some(expected_service_launchers(home))
}

fn wait_launchd_absent(
    label: &str,
    target: &Path,
    launchers: &[PathBuf],
    program_only: bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        match observe_launchd_registration(label, target, launchers, program_only)? {
            RuntimeTruth::Absent => return Ok(()),
            RuntimeTruth::Managed { .. } | RuntimeTruth::Unknown(_)
                if Instant::now() < deadline =>
            {
                thread::sleep(POLL_INTERVAL);
            }
            RuntimeTruth::Managed { .. } => {
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is",
                    &[],
                ));
            }
            other => return Err(stale_launchd_error(label, other)),
        }
    }
}

fn wait_runtime_absent(
    command: OwnerCommand,
    platform: Platform,
    target: &Path,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        match observe_runtime(platform, target)? {
            RuntimeTruth::Absent => return Ok(()),
            RuntimeTruth::Managed { .. } | RuntimeTruth::Unknown(_)
                if Instant::now() < deadline =>
            {
                thread::sleep(POLL_INTERVAL);
            }
            RuntimeTruth::Managed { .. } => {
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is",
                    &[],
                ));
            }
            other => return Err(runtime_error(command, platform, other)),
        }
    }
}

fn wait_runtime_quiescent(
    command: OwnerCommand,
    platform: Platform,
    target: &Path,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        match observe_runtime(platform, target)? {
            RuntimeTruth::Absent => return Ok(()),
            RuntimeTruth::Managed { active: false } if platform == Platform::Linux => return Ok(()),
            RuntimeTruth::Managed { .. } | RuntimeTruth::Unknown(_)
                if Instant::now() < deadline =>
            {
                thread::sleep(POLL_INTERVAL);
            }
            RuntimeTruth::Managed { .. } => {
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.the.previous.service.did.not.stop.before.replacement",
                    &[],
                ));
            }
            other => return Err(runtime_error(command, platform, other)),
        }
    }
}

fn require_owned_runtime(
    command: OwnerCommand,
    platform: Platform,
    target: &Path,
) -> Result<RuntimeTruth, String> {
    let truth = observe_runtime(platform, target)?;
    match truth {
        RuntimeTruth::Managed { .. } | RuntimeTruth::Absent => Ok(truth),
        other => Err(runtime_error(command, platform, other)),
    }
}

fn require_managed(
    command: OwnerCommand,
    platform: Platform,
    path: &Path,
) -> Result<UnitSnapshot, String> {
    match classify_unit(platform, path)? {
        UnitTruth::Managed(snapshot) => Ok(snapshot),
        UnitTruth::Absent => Err(not_installed()),
        other => Err(truth_error(command, path, &other)),
    }
}

fn revalidate_initial(platform: Platform, path: &Path, initial: &UnitTruth) -> Result<(), String> {
    match (initial, classify_unit(platform, path)?) {
        (UnitTruth::Absent, UnitTruth::Absent) => Ok(()),
        (UnitTruth::Managed(expected), UnitTruth::Managed(actual))
            if same_snapshot(expected, &actual) =>
        {
            Ok(())
        }
        _ => Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written",
            &[],
        )),
    }
}

fn verify_snapshot(platform: Platform, path: &Path, expected: &UnitSnapshot) -> Result<(), String> {
    match classify_unit(platform, path)? {
        UnitTruth::Managed(actual) if same_snapshot(expected, &actual) => Ok(()),
        _ => Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement",
            &[],
        )),
    }
}

fn same_snapshot(left: &UnitSnapshot, right: &UnitSnapshot) -> bool {
    left.device == right.device && left.inode == right.inode && left.bytes == right.bytes
}

fn ensure_real_dir_chain(home: &Path, target: &Path) -> Result<(), String> {
    let relative = target.strip_prefix(home).map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.directory.escaped.home",
            &[],
        )
    })?;
    let mut current = home.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(component) = component else {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.directory.contains.unsafe.component",
                &[],
            ));
        };
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_dir() => {}
            Ok(_) => {
                return Err(display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.unsafe.service.directory",
                    [("path", &(path_display(&current)))],
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|source| {
                    display_for(
                        crate::host_locale(),
                        "journal.cli.host.service.create.service.directory",
                        [("source", &(source))],
                    )
                })?;
            }
            Err(error) => {
                return Err(display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.inspect.service.directory",
                    [("error", &(error))],
                ));
            }
        }
    }
    Ok(())
}

fn ensure_health_dir(journal: &Path) -> Result<(), String> {
    match fs::metadata(journal) {
        Ok(metadata) if metadata.file_type().is_dir() => {}
        Ok(_) => {
            return Err(render_for(
                crate::host_locale(),
                "journal.cli.host.service.service.journal.root.is.not.a.real.directory",
                &[],
            ));
        }
        Err(error) => {
            return Err(display_for(
                crate::host_locale(),
                "journal.cli.host.service.inspect.service.journal.root",
                [("error", &(error))],
            ));
        }
    }
    let health = journal.join("health");
    match fs::symlink_metadata(&health) {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.health.path.is.not.a.real.directory",
            &[],
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&health).map_err(|source| {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.create.service.health.directory",
                    [("source", &(source))],
                )
            })
        }
        Err(error) => Err(display_for(
            crate::host_locale(),
            "journal.cli.host.service.inspect.service.health.directory",
            [("error", &(error))],
        )),
    }
}

fn require_published(
    result: Result<DetailedAtomicOutcome, solstone_core_journal_io::DetailedAtomicError>,
) -> Result<(), String> {
    match result {
        Ok(DetailedAtomicOutcome::Published) => Ok(()),
        Ok(other) => Err(display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.published.with.uncertain.durability",
            [("other", &(format!("{:?}", other)))],
        )),
        Err(error) => Err(display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.unit.publication.failed",
            [("error", &(error))],
        )),
    }
}

fn systemctl(args: &[&str]) -> Command {
    manager_command("/usr/bin/systemctl", args)
}

fn manager_command(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("LANG", "C")
        .env("LC_ALL", "C")
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    command
}

/// What to tell an owner whose journal stops when they log out.
#[cfg(target_os = "linux")]
fn after_logout_line(home: &Path) -> Option<String> {
    use solstone_core_setup::after_logout::{
        LOGINCTL, stops_after_logout, stops_after_logout_line,
    };
    stops_after_logout(home, &mut |args| {
        run_fixed(manager_command(LOGINCTL, args), MUTATION_TIMEOUT)
            .ok()
            .filter(|result| result.code == 0)
            .and_then(|result| String::from_utf8(result.stdout).ok())
    })
    .then(stops_after_logout_line)
}

fn launchctl(args: &[&str]) -> Command {
    manager_command("/bin/launchctl", args)
}

#[cfg(all(test, feature = "full-tests"))]
type ManagerReplay = std::collections::VecDeque<(String, Vec<String>, CommandResult)>;

#[cfg(all(test, feature = "full-tests"))]
pub(crate) struct ManagerReplayStep {
    program: String,
    args: Vec<String>,
    result: CommandResult,
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn absent_runtime_replay_step() -> ManagerReplayStep {
    match platform().expect("supported Unix platform") {
        Platform::Linux => ManagerReplayStep {
            program: "/usr/bin/systemctl".to_owned(),
            args: vec![
                "--user".into(),
                "show".into(),
                UNIT.into(),
                "--property=Id,LoadState,ActiveState,SubState,FragmentPath,SourcePath,DropInPaths,ExecStart,UnitFileState".into(),
                "--no-pager".into(),
            ],
            result: CommandResult {
                code: 0,
                stdout: format!(
                    "Id={UNIT}\nLoadState=not-found\nActiveState=inactive\nSubState=dead\nFragmentPath=\nSourcePath=\nDropInPaths=\nUnitFileState=\n"
                )
                .into_bytes(),
                stderr: vec![],
            },
        },
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective();
            ManagerReplayStep {
                program: "/bin/launchctl".to_owned(),
                args: vec!["print".into(), format!("gui/{uid}/{LABEL}")],
                result: CommandResult {
                    code: 113,
                    stdout: vec![],
                    stderr: format!(
                        "Bad request.\nCould not find service \"{LABEL}\" in domain for user gui: {uid}\n"
                    )
                    .into_bytes(),
                },
            }
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn foreign_runtime_replay_step() -> ManagerReplayStep {
    match platform().expect("supported Unix platform") {
        Platform::Linux => ManagerReplayStep {
            program: "/usr/bin/systemctl".to_owned(),
            args: vec![
                "--user".into(),
                "show".into(),
                UNIT.into(),
                "--property=Id,LoadState,ActiveState,SubState,FragmentPath,SourcePath,DropInPaths,ExecStart,UnitFileState".into(),
                "--no-pager".into(),
            ],
            result: CommandResult {
                code: 0,
                stdout: format!(
                    "Id={UNIT}\nLoadState=loaded\nActiveState=active\nSubState=running\nFragmentPath=/etc/systemd/user/{UNIT}\nSourcePath=\nDropInPaths=\nExecStart={{ path=/usr/local/bin/foreign ; argv[]=/usr/local/bin/foreign ; ignore_errors=no }}\nUnitFileState=enabled\n"
                )
                .into_bytes(),
                stderr: vec![],
            },
        },
        Platform::Darwin => {
            let uid = nix::unistd::Uid::effective();
            ManagerReplayStep {
                program: "/bin/launchctl".to_owned(),
                args: vec!["print".into(), format!("gui/{uid}/{LABEL}")],
                result: CommandResult {
                    code: 0,
                    stdout: format!(
                        "gui/{uid}/{LABEL} = {{\n\tpath = /Library/LaunchAgents/{LABEL}.plist\n\ttype = LaunchAgent\n\tstate = running\n\tprogram = /usr/local/bin/foreign\n\targuments = {{\n\t\t/usr/local/bin/foreign\n\t}}\n}}\n"
                    )
                    .into_bytes(),
                    stderr: vec![],
                },
            }
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn with_manager_replay<R>(
    steps: impl IntoIterator<Item = ManagerReplayStep>,
    f: impl FnOnce() -> R,
) -> R {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            MANAGER_REPLAY.with(|r| {
                r.replace(None);
            });
        }
    }
    let queue: ManagerReplay = steps
        .into_iter()
        .map(|step| (step.program, step.args, step.result))
        .collect();
    MANAGER_REPLAY.with(|r| {
        r.replace(Some(queue));
    });
    let guard = Guard;
    let out = f();
    let remaining = MANAGER_REPLAY.with(|r| {
        r.borrow()
            .as_ref()
            .map_or(0, std::collections::VecDeque::len)
    });
    drop(guard);
    assert_eq!(
        remaining, 0,
        "all queued native service-manager commands must be consumed"
    );
    out
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    // Only native service tests install this replay; normal commands remain fixed.
    static MANAGER_REPLAY: std::cell::RefCell<Option<ManagerReplay>> = const { std::cell::RefCell::new(None) };
}

fn run_fixed(mut command: Command, timeout: Duration) -> Result<CommandResult, String> {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(result) = MANAGER_REPLAY.with(|replay| {
        let mut replay = replay.borrow_mut();
        replay.as_mut().map(|steps| {
            let (program, expected, result) =
                steps.pop_front().expect("unexpected manager command");
            assert_eq!(command.get_program(), OsStr::new(&program));
            assert_eq!(
                command
                    .get_args()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect::<Vec<_>>(),
                expected
            );
            result
        })
    }) {
        return Ok(result);
    }

    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|error| {
        display_for(
            crate::host_locale(),
            "journal.cli.host.service.service.command.spawn.failed",
            [("error", &(error))],
        )
    })?;
    let stdout = child.stdout.take().ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.stdout.unavailable",
            &[],
        )
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.stderr.unavailable",
            &[],
        )
    })?;
    let out_thread = thread::spawn(move || read_bounded(stdout));
    let err_thread = thread::spawn(move || read_bounded(stderr));
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.command.timed.out",
                    &[],
                ));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.service.command.wait.failed",
                    [("error", &(error))],
                ));
            }
        }
    };
    let stdout = out_thread.join().map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.stdout.reader.panicked",
            &[],
        )
    })??;
    let stderr = err_thread.join().map_err(|_| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.stderr.reader.panicked",
            &[],
        )
    })??;
    Ok(CommandResult {
        code: status.code().unwrap_or(128 + status.signal().unwrap_or(0)),
        stdout,
        stderr,
    })
}

fn read_bounded(reader: impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .take(OUTPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| {
            display_for(
                crate::host_locale(),
                "journal.cli.host.service.service.command.output.failed",
                [("error", &(error))],
            )
        })?;
    if bytes.len() as u64 > OUTPUT_LIMIT {
        Err(render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.command.output.exceeded.kib",
            &[],
        ))
    } else {
        Ok(bytes)
    }
}

fn require_success(result: CommandResult, id: &str) -> Result<(), String> {
    if result.code == 0 {
        Ok(())
    } else {
        Err(display_for(
            crate::host_locale(),
            id,
            [("result", &result_message(&result))],
        ))
    }
}

fn result_message(result: &CommandResult) -> String {
    format!(
        "exit={} stdout={} stderr={}",
        result.code,
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    )
}

fn field<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("\t{name} = ")))
}

fn truth_error(command: OwnerCommand, path: &Path, truth: &UnitTruth) -> String {
    match truth {
        UnitTruth::Foreign => display_for(
            crate::host_locale(),
            "journal.cli.host.service.refused.file",
            [("command", &(command)), ("path", &(path_display(path)))],
        ),
        UnitTruth::Unknown(cause) => display_for(
            crate::host_locale(),
            "journal.cli.host.service.unchecked.file",
            [
                ("command", &(command)),
                ("path", &(path_display(path))),
                ("cause", &(cause)),
            ],
        ),
        UnitTruth::Absent | UnitTruth::Managed(_) => {
            unreachable!("only a foreign or unknown unit is refused")
        }
    }
}

/// Why a registration was refused, without a next step.
fn registration_error(command: OwnerCommand, truth: RuntimeTruth) -> String {
    match truth {
        RuntimeTruth::Foreign(id) => {
            display_for(crate::host_locale(), id, [("command", &(command))])
        }
        RuntimeTruth::Unknown(cause) => display_for(
            crate::host_locale(),
            "journal.cli.host.service.unchecked.registration",
            [("command", &(command)), ("cause", &(cause))],
        ),
        RuntimeTruth::Absent | RuntimeTruth::Managed { .. } => {
            unreachable!("only a foreign or unknown registration is refused")
        }
    }
}

fn runtime_error(command: OwnerCommand, platform: Platform, truth: RuntimeTruth) -> String {
    let step = match truth {
        RuntimeTruth::Foreign(_) => next_step(command, platform),
        _ => None,
    };
    let refusal = registration_error(command, truth);
    match step {
        // Joined by a space: `run` escapes a line break before printing.
        Some(step) => format!("{refusal} {step}"),
        None => refusal,
    }
}

/// Install stopped while clearing away an earlier launch agent. Restarting an older
/// agent, under a label of its own, wouldn't install anything.
fn stale_launchd_error(label: &str, truth: RuntimeTruth) -> String {
    if label == LABEL {
        runtime_error(OwnerCommand::Install, Platform::Darwin, truth)
    } else {
        registration_error(OwnerCommand::Install, truth)
    }
}

fn next_step(command: OwnerCommand, platform: Platform) -> Option<String> {
    let agent_step = |verb: &str| format!("launchctl {verb} gui/$(id -u)/{LABEL}");
    let (unit_verb, agent_verb) = match command {
        OwnerCommand::Stop | OwnerCommand::Down => ("stop", "kill SIGTERM"),
        OwnerCommand::Uninstall => ("disable --now", "bootout"),
        OwnerCommand::Status => ("status", "print"),
        // No service manager command moves the journal folder.
        OwnerCommand::ChangeFolder => return None,
        OwnerCommand::Install | OwnerCommand::Start | OwnerCommand::Restart | OwnerCommand::Up => {
            return Some(match platform {
                Platform::Linux => render_for(
                    crate::host_locale(),
                    "journal.cli.host.service.refused.restart.unit",
                    &[],
                ),
                // launchd only knows the wrapper script, so it can't confirm the build.
                Platform::Darwin => display_for(
                    crate::host_locale(),
                    "journal.cli.host.service.refused.restart.agent",
                    [("step", &(agent_step("kickstart -k")))],
                ),
            });
        }
    };
    let step = match platform {
        Platform::Linux => format!("systemctl --user {unit_verb} {UNIT}"),
        Platform::Darwin => agent_step(agent_verb),
    };
    Some(display_for(
        crate::host_locale(),
        "journal.cli.host.service.refused.run",
        [("step", &(step))],
    ))
}

fn not_installed() -> String {
    render_for(
        crate::host_locale(),
        "journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first",
        &[],
    )
}

fn path_text(path: &Path) -> Result<&str, String> {
    path.to_str().ok_or_else(|| {
        render_for(
            crate::host_locale(),
            "journal.cli.host.service.service.path.is.not.utf",
            &[],
        )
    })
}

fn path_display(path: &Path) -> String {
    solstone_core_system_health::sanitize_os_bytes_for_terminal(path.as_os_str().as_encoded_bytes())
}

fn safe(value: &str) -> String {
    solstone_core_system_health::sanitize_for_terminal(value)
}

/// Rewrite `<root>/versions/<version>/bin` to `<root>/current/bin`.
///
/// 🔴 This unit's `PATH` is written once, at setup, and read forever after. Baking the
/// *resolved* version directory into it means every PATH-resolved subprocess keeps
/// running whichever build was current when setup last succeeded -- and setup refuses
/// whenever the unit carries a user drop-in, so "last succeeded" can be many deploys
/// ago. Measured on an owner's journal 2026-09-02: the supervisor was running a new
/// build while `think` and `transcribe` workers, spawned through `PATH`, were still
/// executing a binary from two deploys earlier, silently missing every fix in between.
///
/// Naming `current/bin` instead makes the unit version-independent, so a deploy that
/// only flips the symlink is enough and a stale unit can no longer pin an old build.
/// A directory that is not in the versioned layout (a dev build, a test tree) is
/// returned unchanged.
pub(crate) fn version_independent_runtime_dir(runtime_dir: &Path) -> PathBuf {
    let mut components: Vec<_> = runtime_dir.components().collect();
    // Expect the tail to be `versions/<version>/bin`.
    if components.len() < 3 {
        return runtime_dir.to_path_buf();
    }
    let bin = components.pop().expect("checked length");
    let _version = components.pop().expect("checked length");
    let versions = components.pop().expect("checked length");
    if bin.as_os_str() != "bin" || versions.as_os_str() != "versions" {
        return runtime_dir.to_path_buf();
    }
    let mut stable: PathBuf = components.iter().collect();
    stable.push("current");
    stable.push("bin");
    stable
}

#[cfg(test)]
mod tests {
    #[test]
    fn linked_journal_root_allows_only_real_health_directory() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        let link = dir.path().join("link");
        std::fs::create_dir(&root).unwrap();
        symlink(&root, &link).unwrap();
        super::ensure_health_dir(&link).unwrap();
        let health = root.join("health");
        std::fs::remove_dir(&health).unwrap();
        symlink(dir.path(), &health).unwrap();
        assert!(super::ensure_health_dir(&link).is_err());
        std::fs::write(dir.path().join("file"), b"").unwrap();
        assert!(super::ensure_health_dir(&dir.path().join("file")).is_err());
    }

    /// The unit's `PATH` is written once and read forever. A resolved version
    /// directory in it pins every PATH-resolved subprocess to whichever build was
    /// current when setup last succeeded -- and setup refuses while a user drop-in
    /// exists, so that can be several deploys stale.
    #[test]
    fn the_service_path_names_current_not_a_resolved_version() {
        use super::version_independent_runtime_dir;
        assert_eq!(
            version_independent_runtime_dir(Path::new(
                "/home/owner/.local/solstone-journal/versions/2.0.0-7568daa6e1c9/bin"
            )),
            Path::new("/home/owner/.local/solstone-journal/current/bin")
        );
        // A tree that is not the versioned layout is left alone.
        for untouched in [
            "/home/owner/.local/bin",
            "/usr/bin",
            "/home/owner/src/solstone/target/debug",
        ] {
            assert_eq!(
                version_independent_runtime_dir(Path::new(untouched)),
                Path::new(untouched),
                "{untouched}"
            );
        }
    }

    use super::*;

    #[test]
    fn clean_sync_rescan_preserves_ready_timeout_message() {
        let journal = tempfile::tempdir_in("/var/tmp").unwrap();

        assert_eq!(
            String::from(ready_timeout_message(journal.path())),
            READY_TIMEOUT_MESSAGE
        );
        assert!(!journal.path().join("health").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn start_does_not_report_success_for_a_service_that_never_became_ready() {
        let journal = tempfile::tempdir_in("/var/tmp").unwrap();

        assert_eq!(
            wait_started(
                journal.path(),
                Duration::from_millis(200),
                Duration::from_millis(20),
            ),
            Err(ServiceError::Detail(READY_TIMEOUT_MESSAGE.to_owned()))
        );
    }

    #[test]
    fn complete_sync_diagnoses_preserve_their_original_detail() {
        let detail = "same words, different source".to_owned();
        assert_eq!(
            service_sync_error(SyncRescanDiagnosis::Waiting(detail.clone())),
            Some(ServiceError::Detail(detail.clone()))
        );
        assert_eq!(
            service_sync_error(SyncRescanDiagnosis::Unsafe(detail.clone())),
            Some(ServiceError::Complete(detail))
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn repeated_service_start_preserves_owned_readiness_and_refuses_other_journals() {
        use solstone_core_system::lifecycle::{SupervisorLifecycle, WriterId};

        struct ReplayDrop;
        impl Drop for ReplayDrop {
            fn drop(&mut self) {
                MANAGER_REPLAY.with(|r| {
                    r.replace(None);
                });
            }
        }
        let _replay = ReplayDrop;
        for platform in [Platform::Linux, Platform::Darwin] {
            for case in [
                "ready",
                "linked",
                "missing",
                "malformed",
                "dead",
                "other-journal",
                "stopped",
                "foreign-unit",
                "unknown-runtime",
                "foreign-runtime",
                "absent-unit",
                "unguarded",
            ] {
                let temp = tempfile::tempdir().unwrap();
                let home = temp.path().canonicalize().unwrap();
                let journal = home.join("journal A-日誌");
                fs::create_dir(&journal).unwrap();
                let mut lifecycle = SupervisorLifecycle::boot(
                    &journal,
                    WriterId::parse("0123456789abcdef0123456789abcdef").unwrap(),
                )
                .unwrap();
                lifecycle.signal_ready(1.0, Default::default()).unwrap();
                let ready = journal.join("health/supervisor.ready");
                match case {
                    "missing" => fs::remove_file(&ready).unwrap(),
                    "malformed" => fs::write(&ready, b"not-json").unwrap(),
                    "dead" => {
                        fs::write(journal.join("health/supervisor.pid"), "4294967295").unwrap();
                        fs::write(
                            &ready,
                            br#"{"pid":4294967295,"ready_at":1.0,"start_time":1.0}"#,
                        )
                        .unwrap();
                    }
                    _ => {}
                }
                let before = fs::read(&ready).ok();
                let inode = fs::metadata(&ready).ok().map(|m| (m.dev(), m.ino()));
                let mut guard = test_guard();
                guard.journal_token =
                    solstone_core_installation_identity::journal_token_from_path(&journal).unwrap();
                let mut environment =
                    build_service_environment(home.to_str().unwrap(), None, "/runtime/bin", &guard);
                if case == "unguarded" {
                    for name in SERVICE_GUARD_ENVIRONMENT_NAMES {
                        environment.remove(name);
                    }
                }
                let target = unit_path(platform, &home);
                fs::create_dir_all(target.parent().unwrap()).unwrap();
                let launcher = home.join(".local/bin/solstone");
                let bytes = match platform {
                    Platform::Linux => {
                        render_systemd_unit(&environment, path_text(&launcher).unwrap(), "6123")
                            .into_bytes()
                    }
                    Platform::Darwin => {
                        render_launchd_plist(&environment, path_text(&launcher).unwrap(), "6123")
                    }
                };
                fs::write(&target, bytes).unwrap();
                if case == "foreign-unit" {
                    fs::write(&target, "foreign unit").unwrap();
                }
                if case == "absent-unit" {
                    fs::remove_file(&target).unwrap();
                }
                let active = case != "stopped";
                let uid = nix::unistd::Uid::effective();
                let (program, args, mut result) = match platform {
                    Platform::Linux => (
                        "/usr/bin/systemctl".to_owned(),
                        vec!["--user".into(), "show".into(), UNIT.into(), "--property=Id,LoadState,ActiveState,SubState,FragmentPath,SourcePath,DropInPaths,ExecStart,UnitFileState".into(), "--no-pager".into()],
                        CommandResult {code:0,stdout:format!("Id={UNIT}\nLoadState=loaded\nActiveState={state}\nSubState={substate}\nFragmentPath={target}\nSourcePath=\nDropInPaths=\nExecStart={{ path={launcher} ; argv[]={launcher} journal start 6123 ; ignore_errors=no }}\nUnitFileState=enabled\n", state=if active {"active"} else {"inactive"}, substate=if active {"running"} else {"dead"}, target=target.display(),launcher=launcher.display()).into_bytes(),stderr:vec![]},
                    ),
                    Platform::Darwin => (
                        "/bin/launchctl".to_owned(),
                        vec!["print".into(),format!("gui/{uid}/{LABEL}")],
                        CommandResult {code:0,stdout:format!("gui/{uid}/{LABEL} = {{\n\tpath = {}\n\ttype = LaunchAgent\n\tstate = {}\n\tprogram = {}\n\targuments = {{\n\t\t{}\n\t\tjournal\n\t\tstart\n\t\t6123\n\t}}\n}}\n", target.display(),if active {"running"} else {"waiting"},launcher.display(),launcher.display()).into_bytes(),stderr:vec![]},
                    ),
                };
                if case == "unknown-runtime" {
                    result.code = 1;
                    result.stderr = b"unavailable".to_vec();
                }
                if case == "foreign-runtime" {
                    result.stdout = String::from_utf8(result.stdout)
                        .unwrap()
                        .replace("/.local/bin/solstone", "/.local/bin/foreign")
                        .into_bytes();
                }
                let mut calls = std::collections::VecDeque::new();
                if !matches!(case, "foreign-unit" | "absent-unit") {
                    calls.push_back((program.clone(), args, result));
                }
                if case == "stopped" {
                    let args = match platform {
                        Platform::Linux => vec!["--user".into(), "start".into(), UNIT.into()],
                        Platform::Darwin => vec!["kickstart".into(), format!("gui/{uid}/{LABEL}")],
                    };
                    calls.push_back((
                        program,
                        args,
                        CommandResult {
                            code: 0,
                            stdout: vec![],
                            stderr: vec![],
                        },
                    ));
                }
                MANAGER_REPLAY.with(|r| {
                    r.replace(Some(calls));
                });
                let mut other_lifecycle = None;
                let selected = if case == "other-journal" {
                    let other = home.join("journal B");
                    fs::create_dir(&other).unwrap();
                    let mut live = SupervisorLifecycle::boot(
                        &other,
                        WriterId::parse("1123456789abcdef0123456789abcdef").unwrap(),
                    )
                    .unwrap();
                    live.signal_ready(1.0, Default::default()).unwrap();
                    other_lifecycle = Some(live);
                    other
                } else if case == "linked" {
                    let link = home.join("linked");
                    std::os::unix::fs::symlink(&journal, &link).unwrap();
                    link
                } else {
                    journal.clone()
                };
                let other_before = fs::read(selected.join("health/supervisor.ready")).ok();
                let result = kickstart_with_journal(OwnerCommand::Start, platform, &home, || {
                    Ok(selected.clone())
                });
                if matches!(
                    case,
                    "other-journal"
                        | "foreign-unit"
                        | "unknown-runtime"
                        | "foreign-runtime"
                        | "absent-unit"
                        | "unguarded"
                ) {
                    assert!(result.is_err(), "{platform:?}/{case}: {result:?}");
                } else {
                    assert_eq!(result.unwrap(), selected, "{platform:?}/{case}");
                    let ready_result = wait_started(
                        &selected,
                        Duration::from_millis(20),
                        Duration::from_millis(1),
                    );
                    assert_eq!(
                        ready_result.is_ok(),
                        matches!(case, "ready" | "linked"),
                        "{platform:?}/{case}: {ready_result:?}"
                    );
                }
                if case == "stopped" {
                    assert!(!ready.exists());
                } else {
                    assert_eq!(fs::read(&ready).ok(), before, "{platform:?}/{case}");
                    assert_eq!(
                        fs::metadata(&ready).ok().map(|m| (m.dev(), m.ino())),
                        inode,
                        "{platform:?}/{case}"
                    );
                }
                if case == "other-journal" {
                    assert_eq!(
                        fs::read(selected.join("health/supervisor.ready")).ok(),
                        other_before
                    );
                }
                MANAGER_REPLAY.with(|r| {
                    assert!(
                        r.borrow().as_ref().unwrap().is_empty(),
                        "{platform:?}/{case}: all exact manager commands consumed"
                    );
                    r.replace(None);
                });
                drop(other_lifecycle);
                drop(lifecycle);
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn inactive_darwin_relocation_rewrites_the_guard_and_preserves_the_port() {
        struct ReplayDrop;
        impl Drop for ReplayDrop {
            fn drop(&mut self) {
                MANAGER_REPLAY.with(|r| {
                    r.replace(None);
                });
            }
        }
        let _replay = ReplayDrop;
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().canonicalize().unwrap();
        let target = unit_path(Platform::Darwin, &home);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        let mut old = test_guard();
        old.journal_token =
            solstone_core_installation_identity::journal_token_from_path(&home.join("old"))
                .unwrap();
        let mut new = old.clone();
        new.journal_token = solstone_core_installation_identity::journal_token_from_path(
            &home.join("new folder-日誌"),
        )
        .unwrap();
        let environment =
            build_service_environment(home.to_str().unwrap(), None, "/runtime/bin", &old);
        let launcher = home.join(".local/bin/solstone");
        let bytes = render_launchd_plist(&environment, launcher.to_str().unwrap(), "6123");
        std::fs::write(&target, bytes).unwrap();
        let initial = classify_unit(Platform::Darwin, &target).unwrap();
        assert!(matches!(initial, UnitTruth::Managed(_)));
        let uid = nix::unistd::Uid::effective();
        let stdout = format!(
            "gui/{uid}/{LABEL} = {{\n\tpath = {}\n\ttype = LaunchAgent\n\tstate = waiting\n\tprogram = {}\n\targuments = {{\n\t\t{}\n\t\tjournal\n\t\tsupervisor\n\t\t6123\n\t}}\n}}\n",
            target.display(),
            launcher.display(),
            launcher.display()
        );
        let absent = || CommandResult {
            code: 113,
            stdout: vec![],
            stderr: format!(
                "Bad request.\nCould not find service \"{LABEL}\" in domain for user gui: {uid}\n"
            )
            .into_bytes(),
        };
        MANAGER_REPLAY.with(|r| {
            r.replace(Some(std::collections::VecDeque::from([
                (
                    "/bin/launchctl".into(),
                    vec!["print".into(), format!("gui/{uid}/{LABEL}")],
                    CommandResult {
                        code: 0,
                        stdout: stdout.into_bytes(),
                        stderr: vec![],
                    },
                ),
                (
                    "/bin/launchctl".into(),
                    vec!["bootout".into(), format!("gui/{uid}/{LABEL}")],
                    CommandResult {
                        code: 0,
                        stdout: vec![],
                        stderr: vec![],
                    },
                ),
                (
                    "/bin/launchctl".into(),
                    vec!["print".into(), format!("gui/{uid}/{LABEL}")],
                    absent(),
                ),
            ])))
        });
        let mut relocation = JournalRelocation {
            lock: Some(service_lock(&home).unwrap()),
            platform: Platform::Darwin,
            home: home.clone(),
            executable_dir: home.join("runtime/bin"),
            identity_root: home.clone(),
            published_guard: None,
            initial,
            runtime: RuntimeTruth::Managed { active: false },
            journal: old.journal_token.to_path_buf(),
            port: "6123".into(),
        };
        relocation.publish(&new).unwrap();
        let published = std::fs::read(&target).unwrap();
        assert_eq!(
            solstone_core_service_unit::launchd_plist_port(&published).as_deref(),
            Some("6123")
        );
        let plist = plist::Value::from_reader(std::io::Cursor::new(&published)).unwrap();
        let environment = plist
            .as_dictionary()
            .unwrap()
            .get("EnvironmentVariables")
            .unwrap()
            .as_dictionary()
            .unwrap();
        let values = environment
            .iter()
            .map(|(k, v)| (k.clone(), v.as_string().unwrap().to_owned()))
            .collect();
        assert_eq!(parse_service_guard_environment(&values).unwrap(), Some(new));
        MANAGER_REPLAY.with(|r| {
            assert!(
                r.borrow().as_ref().unwrap().is_empty(),
                "all native manager observations consumed; no start requested"
            )
        });
    }

    fn test_guard() -> GuardFields {
        parse_service_guard_environment(&BTreeMap::from([
            (
                "SOLSTONE_INSTALLATION_NAMESPACE".to_owned(),
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned(),
            ),
            (
                "SOLSTONE_INSTALLATION_ID".to_owned(),
                "0123456789abcdef0123456789abcdef".to_owned(),
            ),
            (
                "SOLSTONE_INSTALLATION_GENERATION".to_owned(),
                "1".to_owned(),
            ),
            (
                "SOLSTONE_INSTALLATION_JOURNAL_TOKEN".to_owned(),
                "2f6a6f75726e616c".to_owned(),
            ),
        ]))
        .unwrap()
        .unwrap()
    }

    fn guarded_environment() -> BTreeMap<String, String> {
        let mut environment = BTreeMap::from([
            ("HOME".to_owned(), "/home/owner".to_owned()),
            ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
            ("PYTHONUNBUFFERED".to_owned(), "1".to_owned()),
        ]);
        let guard = test_guard();
        environment.extend(solstone_core_installation_identity::service_guard_environment(&guard));
        environment
    }

    #[test]
    fn direct_service_install_loads_the_existing_guard() {
        let expected = test_guard();
        let actual = resolve_installation_guard(None, || Ok(expected.clone())).unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn direct_service_install_offers_setup_when_the_existing_guard_is_unavailable() {
        let error = resolve_installation_guard(None, || {
            Err("the saved installation record is unreadable".to_owned())
        })
        .unwrap_err();

        assert_eq!(
            String::from(error),
            installation_recovery_copy("the saved installation record is unreadable")
        );
    }

    #[test]
    fn matching_inherited_guard_activates_service_capture() {
        let expected = test_guard();
        let environment = solstone_core_installation_identity::service_guard_environment(&expected);
        assert!(environment_matches_installation_guard(
            &environment,
            || Ok::<_, ()>(PathBuf::from("/home/owner")),
            |home| {
                assert_eq!(home, Path::new("/home/owner"));
                Ok::<_, ()>(expected)
            },
        ));
    }

    #[test]
    fn partial_inherited_guard_does_not_activate_service_capture() {
        let environment =
            solstone_core_installation_identity::service_guard_environment(&test_guard());
        for missing_mask in 1..(1 << SERVICE_GUARD_ENVIRONMENT_NAMES.len()) {
            let mut partial = environment.clone();
            for (index, name) in SERVICE_GUARD_ENVIRONMENT_NAMES.into_iter().enumerate() {
                if missing_mask & (1 << index) != 0 {
                    partial.remove(name);
                }
            }
            assert!(!environment_matches_installation_guard(
                &partial,
                || -> Result<PathBuf, ()> { panic!("partial guard must not resolve a home") },
                |_| -> Result<GuardFields, ()> { panic!("partial guard must not load a binding") },
            ));
        }
    }

    #[test]
    fn malformed_inherited_guard_does_not_activate_service_capture() {
        let mut environment =
            solstone_core_installation_identity::service_guard_environment(&test_guard());
        environment.insert(
            "SOLSTONE_INSTALLATION_GENERATION".to_owned(),
            "not-a-generation".to_owned(),
        );
        assert!(!environment_matches_installation_guard(
            &environment,
            || -> Result<PathBuf, ()> { panic!("malformed guard must not resolve a home") },
            |_| -> Result<GuardFields, ()> { panic!("malformed guard must not load a binding") },
        ));
    }

    #[test]
    fn mismatched_inherited_guard_does_not_activate_service_capture() {
        let expected = test_guard();
        let environment = solstone_core_installation_identity::service_guard_environment(&expected);
        for (name, value) in [
            ("SOLSTONE_INSTALLATION_GENERATION", "2"),
            ("SOLSTONE_INSTALLATION_JOURNAL_TOKEN", "3f6a6f75726e616c"),
        ] {
            let mut mismatched = environment.clone();
            mismatched.insert(name.to_owned(), value.to_owned());
            assert!(!environment_matches_installation_guard(
                &mismatched,
                || Ok::<_, ()>(PathBuf::from("/home/owner")),
                |_| Ok::<_, ()>(expected.clone()),
            ));
        }
    }

    /// A service manager must never SIGKILL a supervisor that is still making
    /// progress through its own bounded shutdown. 2026-09-15: a stop overran
    /// systemd's 30 s and both lifecycle authorities died. launchd's bootout
    /// kills 5 s after SIGTERM unless the plist sets `ExitTimeOut`, so the
    /// launchd boundary is read from the plist the service install writes.
    #[test]
    fn the_shutdown_budget_clears_every_service_managers_kill_boundary_with_margin() {
        let ceiling = solstone_core_system::lifecycle::standard_shutdown_ceiling().as_secs();
        let plist =
            render_launchd_plist(&BTreeMap::new(), "/home/owner/.local/bin/journal", "5015");
        let launchd = plist::Value::from_reader_xml(plist.as_slice())
            .unwrap()
            .as_dictionary()
            .and_then(|dict| dict.get("ExitTimeOut"))
            .and_then(plist::Value::as_unsigned_integer)
            .expect("the rendered plist sets ExitTimeOut");
        for (manager, timeout) in [
            ("launchd", launchd),
            ("systemd", u64::from(SERVICE_STOP_TIMEOUT_SECONDS)),
        ] {
            assert!(
                ceiling + 5 <= timeout,
                "shutdown ceiling {ceiling}s needs at least 5s under {manager}'s {timeout}s"
            );
        }
    }

    #[test]
    fn unavailable_installation_binding_does_not_activate_service_capture() {
        let environment =
            solstone_core_installation_identity::service_guard_environment(&test_guard());
        assert!(!environment_matches_installation_guard(
            &environment,
            || Ok::<_, ()>(PathBuf::from("/home/owner")),
            |_| Err::<GuardFields, _>(()),
        ));
    }

    #[test]
    fn unit_truth_accepts_current_renderers_and_rejects_extensions() {
        let environment = BTreeMap::from([
            ("HOME".to_owned(), "/home/owner".to_owned()),
            ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
            ("PYTHONUNBUFFERED".to_owned(), "1".to_owned()),
        ]);
        let systemd = render_systemd_unit(&environment, "/home/owner/.local/bin/journal", "5015");
        let launcher = Path::new("/home/owner/.local/bin/journal");
        assert!(systemd_managed(systemd.as_bytes(), launcher));
        assert!(!systemd_managed(
            systemd
                .replace("KillMode=control-group\n", "")
                .replace(
                    &format!("TimeoutStopSec={SERVICE_STOP_TIMEOUT_SECONDS}\n"),
                    ""
                )
                .as_bytes(),
            launcher,
        ));
        assert!(!systemd_managed(
            systemd.replace("KillMode=control-group\n", "").as_bytes(),
            launcher,
        ));
        assert!(!systemd_managed(
            format!("{systemd}ExecStartPre=/bin/false\n").as_bytes(),
            launcher,
        ));
        assert!(!systemd_managed(
            systemd
                .replace("KillMode=control-group", "KillMode=process")
                .as_bytes(),
            launcher,
        ));
        assert!(systemd_managed(
            systemd
                .replace(
                    &format!("TimeoutStopSec={SERVICE_STOP_TIMEOUT_SECONDS}\n"),
                    "TimeoutStopSec=30\n"
                )
                .as_bytes(),
            launcher,
        ));
        assert!(!systemd_managed(
            systemd
                .replace(
                    &format!("TimeoutStopSec={SERVICE_STOP_TIMEOUT_SECONDS}\n"),
                    "TimeoutStopSec=15\n"
                )
                .as_bytes(),
            launcher,
        ));
        assert!(!systemd_managed(
            systemd
                .replace(
                    &format!("TimeoutStopSec={SERVICE_STOP_TIMEOUT_SECONDS}\n"),
                    "TimeoutStopSec=45\n"
                )
                .as_bytes(),
            launcher,
        ));
        let plist = render_launchd_plist(&environment, "/home/owner/.local/bin/journal", "5015");
        assert!(launchd_managed(&plist, launcher, LABEL));
        let hostile_launcher = Path::new("/tmp/foreign/journal");
        assert!(!launchd_managed(&plist, hostile_launcher, LABEL));
    }

    #[test]
    fn guarded_units_are_managed_only_with_a_complete_valid_guard() {
        let environment = guarded_environment();
        let launcher = Path::new("/home/owner/.local/bin/journal");
        let systemd = render_systemd_unit(&environment, path_text(launcher).unwrap(), "5015");
        assert!(systemd_managed(systemd.as_bytes(), launcher));
        assert!(systemd_unit_has_installation_guard(systemd.as_bytes()));
        assert!(!systemd_managed(
            systemd
                .replace(
                    "Environment=SOLSTONE_INSTALLATION_ID=0123456789abcdef0123456789abcdef\n",
                    "",
                )
                .as_bytes(),
            launcher,
        ));
        let plist = render_launchd_plist(&environment, path_text(launcher).unwrap(), "5015");
        assert!(launchd_managed(&plist, launcher, LABEL));
        let mut partial = plist::Value::from_reader_xml(plist.as_slice()).unwrap();
        partial
            .as_dictionary_mut()
            .unwrap()
            .get_mut("EnvironmentVariables")
            .unwrap()
            .as_dictionary_mut()
            .unwrap()
            .remove("SOLSTONE_INSTALLATION_ID");
        let mut partial_bytes = Vec::new();
        partial.to_writer_xml(&mut partial_bytes).unwrap();
        assert!(!launchd_managed(&partial_bytes, launcher, LABEL));
    }

    /// `ExitTimeOut` lets launchd's bootout allow a full shutdown. A plist
    /// carrying it must be uninstalled, stopped and replaced through both the
    /// ordinary and the stale-plist paths, and a malformed value is not ours.
    #[test]
    fn a_plist_carrying_exit_timeout_is_still_ours() {
        let launcher = Path::new("/home/owner/.local/bin/journal");
        let plist =
            render_launchd_plist(&guarded_environment(), path_text(launcher).unwrap(), "5015");
        let with_exit_timeout = |value: plist::Value| {
            let mut parsed = plist::Value::from_reader_xml(plist.as_slice()).unwrap();
            parsed
                .as_dictionary_mut()
                .unwrap()
                .insert("ExitTimeOut".to_owned(), value);
            let mut bytes = Vec::new();
            parsed.to_writer_xml(&mut bytes).unwrap();
            (parsed, bytes)
        };

        let (next, next_bytes) = with_exit_timeout(plist::Value::Integer(20_i64.into()));
        assert!(launchd_managed(&next_bytes, launcher, LABEL));
        assert!(stale_launchd_managed(
            next.as_dictionary().unwrap(),
            LABEL,
            launcher
        ));

        for malformed in [
            plist::Value::Integer(0_i64.into()),
            plist::Value::Integer((-1_i64).into()),
            plist::Value::String("20".to_owned()),
        ] {
            let (_, bytes) = with_exit_timeout(malformed);
            assert!(!launchd_managed(&bytes, launcher, LABEL));
        }

        let mut older = plist::Value::from_reader_xml(plist.as_slice()).unwrap();
        older.as_dictionary_mut().unwrap().remove("ExitTimeOut");
        let mut older_bytes = Vec::new();
        older.to_writer_xml(&mut older_bytes).unwrap();
        assert!(launchd_managed(&older_bytes, launcher, LABEL));
        assert!(stale_launchd_managed(
            older.as_dictionary().unwrap(),
            LABEL,
            launcher
        ));
    }

    #[test]
    fn unit_truth_derives_launcher_and_unbounded_port_values() {
        let launcher = Path::new("/home/owner space/$runtime%/.local/bin/journal");
        let environment = BTreeMap::from([
            ("HOME".to_owned(), "/home/owner space/$runtime%".to_owned()),
            ("PATH".to_owned(), "/runtime:/usr/bin:/bin".to_owned()),
            ("PYTHONUNBUFFERED".to_owned(), "1".to_owned()),
        ]);
        let port = "123456789012345678901234567890";
        let systemd = render_systemd_unit(&environment, path_text(launcher).unwrap(), port);
        assert!(systemd_managed(systemd.as_bytes(), launcher));
        let plist = render_launchd_plist(&environment, path_text(launcher).unwrap(), port);
        assert!(launchd_managed(&plist, launcher, LABEL));
    }

    #[test]
    fn route_repair_reloads_and_restarts_only_an_active_service() {
        fn successful_command() -> CommandResult {
            CommandResult {
                code: 0,
                stdout: Vec::new(),
                stderr: Vec::new(),
            }
        }

        let mut active_calls = Vec::new();
        refresh_linux_route_repair_runtime(&RuntimeTruth::Managed { active: true }, |args, _| {
            active_calls.push(args.iter().map(ToString::to_string).collect::<Vec<_>>());
            Ok(successful_command())
        })
        .expect("active route repair manager refresh");
        assert_eq!(
            active_calls,
            vec![
                vec!["--user".to_owned(), "daemon-reload".to_owned()],
                vec!["--user".to_owned(), "restart".to_owned(), UNIT.to_owned()],
            ]
        );

        for runtime in [
            RuntimeTruth::Absent,
            RuntimeTruth::Managed { active: false },
        ] {
            let mut calls = Vec::new();
            refresh_linux_route_repair_runtime(&runtime, |args, _| {
                calls.push(args.iter().map(ToString::to_string).collect::<Vec<_>>());
                Ok(successful_command())
            })
            .expect("inactive route repair manager refresh");
            assert_eq!(
                calls,
                vec![vec!["--user".to_owned(), "daemon-reload".to_owned()]]
            );
        }
    }

    #[test]
    fn historical_wrappers_and_units_remain_managed() {
        let sol = Path::new("/home/owner/.local/bin/solstone");
        let legacy_systemd = concat!(
            "[Unit]\n",
            "Description=Solstone Supervisor\n",
            "After=default.target\n",
            "\n[Service]\n",
            "Type=simple\n",
            "Environment=HOME=/home/owner\n",
            "Environment=PATH=/usr/bin:/bin\n",
            "ExecStart=/home/owner/.local/bin/solstone supervisor 5015\n",
            "Restart=on-failure\n",
            "RestartSec=5\n",
            "\n[Install]\n",
            "WantedBy=default.target\n",
        );
        assert!(systemd_managed(legacy_systemd.as_bytes(), sol));
        assert!(!systemd_unit_has_installation_guard(
            legacy_systemd.as_bytes()
        ));

        let environment = BTreeMap::from([
            ("HOME".to_owned(), "/home/owner".to_owned()),
            ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
            ("PYTHONUNBUFFERED".to_owned(), "1".to_owned()),
        ]);
        let current = render_launchd_plist(&environment, "/home/owner/.local/bin/journal", "5015");
        let historical = String::from_utf8(current)
            .unwrap()
            .replace(
                "/home/owner/.local/bin/journal",
                "/home/owner/.local/bin/solstone",
            )
            .replace("<string>start</string>", "<string>supervisor</string>");
        assert!(launchd_managed(historical.as_bytes(), sol, LABEL));
    }

    #[test]
    fn runtime_truth_requires_complete_managed_identity() {
        let canonical = Path::new("/home/owner/.config/systemd/user/solstone.service");
        let launchers = [
            PathBuf::from("/home/owner/.local/bin/journal"),
            PathBuf::from("/home/owner/.local/bin/solstone"),
            PathBuf::from("/home/owner/.local/bin/sol"),
        ];
        let absent = CommandResult {
            code: 0,
            stdout: concat!(
                "Id=solstone.service\n",
                "LoadState=not-found\n",
                "ActiveState=inactive\n",
                "SubState=dead\n",
                "FragmentPath=\n",
                "SourcePath=\n",
                "DropInPaths=\n",
                "UnitFileState=\n",
            )
            .as_bytes()
            .to_vec(),
            stderr: Vec::new(),
        };
        assert_eq!(
            classify_systemd_runtime(&absent, canonical, &launchers).unwrap(),
            RuntimeTruth::Absent
        );

        let loaded_stdout = concat!(
            "Id=solstone.service\n",
            "LoadState=loaded\n",
            "ActiveState=active\n",
            "SubState=running\n",
            "FragmentPath=/home/owner/.config/systemd/user/solstone.service\n",
            "SourcePath=\n",
            "DropInPaths=\n",
            "ExecStart={ path=/home/owner/.local/bin/solstone ; argv[]=/home/owner/.local/bin/solstone supervisor 5015 ; ignore_errors=no }\n",
            "UnitFileState=enabled\n",
        );
        let loaded = CommandResult {
            code: 0,
            stdout: loaded_stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        };
        assert_eq!(
            classify_systemd_runtime(&loaded, canonical, &launchers).unwrap(),
            RuntimeTruth::Managed { active: true }
        );
        let legacy_sol = CommandResult {
            code: 0,
            stdout: loaded_stdout
                .replace("/.local/bin/solstone", "/.local/bin/sol")
                .into_bytes(),
            stderr: Vec::new(),
        };
        assert_eq!(
            classify_systemd_runtime(&legacy_sol, canonical, &launchers).unwrap(),
            RuntimeTruth::Managed { active: true }
        );
        let near_twin = CommandResult {
            code: 0,
            stdout: loaded_stdout
                .replace("/.local/bin/solstone", "/.local/bin/sol-old")
                .into_bytes(),
            stderr: Vec::new(),
        };
        assert!(matches!(
            classify_systemd_runtime(&near_twin, canonical, &launchers).unwrap(),
            RuntimeTruth::Foreign(_)
        ));
        let drop_in = CommandResult {
            code: 0,
            stdout: loaded_stdout
                .replace("DropInPaths=\n", "DropInPaths=/tmp/foreign.conf\n")
                .into_bytes(),
            stderr: Vec::new(),
        };
        assert!(matches!(
            classify_systemd_runtime(&drop_in, canonical, &launchers).unwrap(),
            RuntimeTruth::Foreign(_)
        ));
        assert!(!trusted_systemd_vendor_drop_in(Path::new(
            "/etc/systemd/user/service.d/foreign.conf"
        )));
        assert!(!trusted_systemd_vendor_drop_in(Path::new(
            "/usr/lib/systemd/user/service.d/nested/foreign.conf"
        )));
        assert!(!trusted_systemd_vendor_drop_in(Path::new(
            "/usr/lib/systemd/user/service.d/foreign.txt"
        )));
        assert!(!trusted_root_owned_directory(Path::new("/tmp")));
    }

    #[test]
    fn stop_plan_preserves_absent_and_runtime_ownership_failures() {
        let plan = |unit: &UnitTruth, runtime| {
            stop_requires_manager(OwnerCommand::Stop, Platform::Linux, unit, runtime)
        };
        assert_eq!(
            plan(&UnitTruth::Absent, RuntimeTruth::Absent).unwrap_err(),
            "service not installed. run 'solstone journal service install' first."
        );
        let refusal = plan(
            &UnitTruth::Absent,
            RuntimeTruth::Foreign("journal.cli.host.service.refused.unit.dropin"),
        )
        .unwrap_err();
        assert!(
            refusal.contains("`solstone journal service stop`"),
            "{refusal}"
        );
        assert!(
            refusal.contains("`systemctl --user stop solstone.service`"),
            "{refusal}"
        );
        assert!(!refusal.contains("restart"), "{refusal}");
        let managed_unit = UnitTruth::Managed(UnitSnapshot {
            device: 1,
            inode: 2,
            bytes: Vec::new(),
        });
        assert!(!plan(&managed_unit, RuntimeTruth::Absent).unwrap());
        assert!(!plan(&UnitTruth::Absent, RuntimeTruth::Managed { active: false }).unwrap());
        assert!(plan(&UnitTruth::Absent, RuntimeTruth::Managed { active: true }).unwrap());
    }

    #[test]
    fn a_refusal_names_its_command_and_a_step_for_its_own_manager() {
        const RESTART: (&str, &str) = (
            "systemctl --user daemon-reload && systemctl --user restart solstone.service",
            "launchctl kickstart -k",
        );
        const STOP: (&str, &str) = (
            "systemctl --user stop solstone.service",
            "launchctl kill SIGTERM",
        );
        for (command, typed, (unit_step, agent_step)) in [
            (
                OwnerCommand::Install,
                "solstone journal service install",
                RESTART,
            ),
            (
                OwnerCommand::Start,
                "solstone journal service start",
                RESTART,
            ),
            (OwnerCommand::Stop, "solstone journal service stop", STOP),
            (OwnerCommand::Down, "solstone journal service down", STOP),
            (
                OwnerCommand::Restart,
                "solstone journal service restart",
                RESTART,
            ),
            (
                OwnerCommand::Status,
                "solstone journal service status",
                (
                    "systemctl --user status solstone.service",
                    "launchctl print",
                ),
            ),
            (OwnerCommand::Up, "solstone journal service up", RESTART),
            (
                OwnerCommand::Uninstall,
                "solstone journal service uninstall",
                (
                    "systemctl --user disable --now solstone.service",
                    "launchctl bootout",
                ),
            ),
        ] {
            let typed = format!("`{typed}`");
            for reason in [
                "journal.cli.host.service.refused.unit.dropin",
                "journal.cli.host.service.refused.unit.file",
                "journal.cli.host.service.refused.unit.launcher",
                "journal.cli.host.service.refused.unit.name",
                "journal.cli.host.service.refused.unit.state",
            ] {
                let refusal =
                    runtime_error(command, Platform::Linux, RuntimeTruth::Foreign(reason));
                assert!(refusal.contains(&typed), "{refusal}");
                assert!(refusal.contains(&format!("`{unit_step}`")), "{refusal}");
                assert_eq!(
                    refusal.contains("`readlink /proc/$("),
                    unit_step == RESTART.0,
                    "{refusal}"
                );
                assert!(!refusal.contains("launchctl"), "{refusal}");
            }
            for reason in [
                "journal.cli.host.service.refused.agent.other",
                "journal.cli.host.service.refused.agent.program",
            ] {
                let refusal =
                    runtime_error(command, Platform::Darwin, RuntimeTruth::Foreign(reason));
                assert!(refusal.contains(&typed), "{refusal}");
                assert!(
                    refusal.contains(&format!("`{agent_step} gui/$(id -u)/{LABEL}`")),
                    "{refusal}"
                );
                assert!(!refusal.contains("systemctl"), "{refusal}");
                assert!(!refusal.contains("/proc"), "{refusal}");
            }
            for refusal in [
                runtime_error(
                    command,
                    Platform::Linux,
                    RuntimeTruth::Unknown("no answer".into()),
                ),
                truth_error(command, Path::new("/unit"), &UnitTruth::Foreign),
                truth_error(
                    command,
                    Path::new("/unit"),
                    &UnitTruth::Unknown("no answer".into()),
                ),
            ] {
                assert!(refusal.contains(&typed), "{refusal}");
            }
        }
    }

    #[test]
    fn a_refused_folder_change_gives_no_step() {
        for (platform, reason) in [
            (
                Platform::Linux,
                "journal.cli.host.service.refused.unit.dropin",
            ),
            (
                Platform::Darwin,
                "journal.cli.host.service.refused.agent.other",
            ),
        ] {
            let refusal = runtime_error(
                OwnerCommand::ChangeFolder,
                platform,
                RuntimeTruth::Foreign(reason),
            );
            assert!(
                refusal.contains("`solstone journal config journal`"),
                "{refusal}"
            );
            assert!(!refusal.contains("systemctl"), "{refusal}");
            assert!(!refusal.contains("launchctl"), "{refusal}");
        }
    }

    #[test]
    fn install_stopped_by_an_older_launch_agent_gives_no_step() {
        let foreign = || RuntimeTruth::Foreign("journal.cli.host.service.refused.agent.program");
        let older = stale_launchd_error("org.solpbc.solstone.older", foreign());
        assert!(
            older.contains("`solstone journal service install`"),
            "{older}"
        );
        assert!(!older.contains("launchctl"), "{older}");
        let main = stale_launchd_error(LABEL, foreign());
        assert!(main.contains("`launchctl kickstart -k "), "{main}");
    }

    #[test]
    fn install_names_the_launch_agent_file_it_left_alone() {
        const PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">BODY</plist>"#;
        for body in [
            "<string>not a service</string>",
            "<dict></dict>",
            "<dict><key>Label</key><string>com.example.other</string></dict>",
            "<dict><key>Label</key><string>LABEL</string></dict>",
            "<dict><key>Label</key><string>LABEL</string><key>Program</key><string>/opt/other</string></dict>",
            "<dict><key>Label</key><string>LABEL</string><key>Program</key><string>/opt/journal</string><key>ProgramArguments</key><array><string>/opt/journal</string></array></dict>",
            "<dict",
        ] {
            let home = tempfile::tempdir().unwrap();
            let home = home.path().canonicalize().unwrap();
            let agents = home.join("Library/LaunchAgents");
            fs::create_dir_all(&agents).unwrap();
            let file = agents.join(format!("{LABEL}.plist"));
            let written = PLIST.replace("BODY", body).replace("LABEL", LABEL);
            fs::write(&file, &written).unwrap();

            let refusal = cleanup_stale_launchd(&home).unwrap_err();
            assert!(
                refusal.contains("`solstone journal service install`"),
                "{body}: {refusal}"
            );
            assert!(refusal.contains(&path_display(&file)), "{body}: {refusal}");
            assert_eq!(fs::read_to_string(&file).unwrap(), written);
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn every_path_to_a_refusal_names_the_command_that_was_typed() {
        use solstone_core_system::lifecycle::{SupervisorLifecycle, WriterId};

        type Run<'a> = &'a dyn Fn() -> Result<(), ServiceError>;

        fn step(program: &str, args: &[&str], stdout: String) -> ManagerReplayStep {
            ManagerReplayStep {
                program: program.to_owned(),
                args: args.iter().map(ToString::to_string).collect(),
                result: CommandResult {
                    code: 0,
                    stdout: stdout.into_bytes(),
                    stderr: vec![],
                },
            }
        }

        for platform in [Platform::Linux, Platform::Darwin] {
            let temp = tempfile::tempdir().unwrap();
            let home = temp.path().canonicalize().unwrap();
            let journal = home.join("journal");
            fs::create_dir(&journal).unwrap();
            let mut lifecycle = SupervisorLifecycle::boot(
                &journal,
                WriterId::parse("0123456789abcdef0123456789abcdef").unwrap(),
            )
            .unwrap();
            lifecycle.signal_ready(1.0, Default::default()).unwrap();
            let target = unit_path(platform, &home);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            let launcher = home.join(".local/bin/solstone");
            let environment = build_service_environment(
                home.to_str().unwrap(),
                None,
                "/runtime/bin",
                &test_guard(),
            );
            let unit = match platform {
                Platform::Linux => {
                    render_systemd_unit(&environment, path_text(&launcher).unwrap(), "6123")
                        .into_bytes()
                }
                Platform::Darwin => {
                    render_launchd_plist(&environment, path_text(&launcher).unwrap(), "6123")
                }
            };
            fs::write(&target, &unit).unwrap();

            let uid = nix::unistd::Uid::effective();
            let domain = format!("gui/{uid}/{LABEL}");
            let answer = |label: &str, path: &Path, runs: &Path| match platform {
                Platform::Linux => step(
                    "/usr/bin/systemctl",
                    &[
                        "--user",
                        "show",
                        UNIT,
                        "--property=Id,LoadState,ActiveState,SubState,FragmentPath,SourcePath,DropInPaths,ExecStart,UnitFileState",
                        "--no-pager",
                    ],
                    format!(
                        "Id={UNIT}\nLoadState=loaded\nActiveState=active\nSubState=running\nFragmentPath={path}\nSourcePath=\nDropInPaths=\nExecStart={{ path={runs} ; argv[]={runs} journal start 6123 ; ignore_errors=no }}\nUnitFileState=enabled\n",
                        path = path.display(),
                        runs = runs.display()
                    ),
                ),
                Platform::Darwin => step(
                    "/bin/launchctl",
                    &["print", &format!("gui/{uid}/{label}")],
                    format!(
                        "gui/{uid}/{label} = {{\n\tpath = {path}\n\ttype = LaunchAgent\n\tstate = running\n\tprogram = {runs}\n\targuments = {{\n\t\t{runs}\n\t\tjournal\n\t\tstart\n\t\t6123\n\t}}\n}}\n",
                        path = path.display(),
                        runs = runs.display()
                    ),
                ),
            };
            let foreign = Path::new("/usr/local/bin/foreign");
            let ours = || answer(LABEL, &target, &launcher);
            let refused = || answer(LABEL, &target, foreign);
            let stop_accepted = || match platform {
                Platform::Linux => step(
                    "/usr/bin/systemctl",
                    &["--user", "stop", UNIT],
                    String::new(),
                ),
                Platform::Darwin => step(
                    "/bin/launchctl",
                    &["kill", "SIGTERM", &domain],
                    String::new(),
                ),
            };
            let check = |typed: &str, steps: Vec<ManagerReplayStep>, run: Run<'_>| {
                let refusal = String::from(with_manager_replay(steps, run).unwrap_err());
                assert!(
                    refusal.starts_with(&format!("`solstone journal {typed}` ")),
                    "{platform:?}: {refusal}"
                );
            };
            let change_folder = || {
                JournalRelocation {
                    lock: None,
                    platform,
                    home: home.clone(),
                    executable_dir: home.join("runtime/bin"),
                    identity_root: home.clone(),
                    published_guard: None,
                    initial: classify_unit(platform, &target).unwrap(),
                    runtime: RuntimeTruth::Managed { active: true },
                    journal: journal.clone(),
                    port: "6123".into(),
                }
                .stop()
                .map_err(ServiceError::from)
            };
            let up = || up_with_journal(platform, &home, || Ok(journal.clone())).map(drop);

            check("service start", vec![refused()], &|| {
                start(platform, &home).map(drop)
            });
            for (typed, command) in [
                ("service stop", OwnerCommand::Stop),
                ("service down", OwnerCommand::Down),
            ] {
                check(typed, vec![refused()], &|| {
                    Ok(stop(command, platform, &home).map(drop)?)
                });
            }
            check("service restart", vec![refused()], &|| {
                restart(platform, &home, false).map(drop)
            });
            check("service status", vec![refused()], &|| {
                Ok(status(OwnerCommand::Status, platform, &home).map(drop)?)
            });
            check("service uninstall", vec![refused()], &|| {
                Ok(uninstall(platform, &home).map(drop)?)
            });
            check("service up", vec![refused()], &up);
            // Ready at the first look, refused at the status it ends with.
            check("service up", vec![ours(), refused()], &up);
            // Refused before the stop, and while waiting for it.
            check("config journal", vec![refused()], &change_folder);
            check(
                "config journal",
                vec![ours(), stop_accepted(), refused()],
                &change_folder,
            );

            let install = || -> Result<(), ServiceError> {
                Ok(install(platform, &home, None, &test_guard()).map(drop)?)
            };
            if platform == Platform::Linux {
                fs::write(&target, "foreign unit").unwrap();
                check("service install", vec![], &install);
            } else {
                // Install clears away older launch agents first.
                let label = "org.solpbc.solstone.older";
                let older = target.with_file_name(format!("{label}.plist"));
                let plist = String::from_utf8(unit).unwrap().replace(LABEL, label);
                fs::write(&older, plist).unwrap();
                check(
                    "service install",
                    vec![answer(label, &older, foreign)],
                    &install,
                );
            }
        }
    }

    #[test]
    fn launchd_runtime_requires_path_program_and_arguments() {
        let canonical = Path::new("/home/owner/Library/LaunchAgents/org.solpbc.solstone.plist");
        let launchers = [
            PathBuf::from("/home/owner/.local/bin/journal"),
            PathBuf::from("/home/owner/.local/bin/solstone"),
        ];
        let stdout = concat!(
            "gui/501/org.solpbc.solstone = {\n",
            "\tpath = /home/owner/Library/LaunchAgents/org.solpbc.solstone.plist\n",
            "\ttype = LaunchAgent\n",
            "\tstate = running\n",
            "\tprogram = /home/owner/.local/bin/solstone\n",
            "\targuments = {\n",
            "\t\t/home/owner/.local/bin/solstone\n",
            "\t\tsupervisor\n",
            "\t\t5015\n",
            "\t}\n",
            "}\n",
        );
        let managed = CommandResult {
            code: 0,
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        };
        assert_eq!(
            classify_launchd_runtime(&managed, LABEL, canonical, &launchers, 501, false).unwrap(),
            RuntimeTruth::Managed { active: true }
        );
        let foreign = CommandResult {
            code: 0,
            stdout: stdout.replace("\t\t5015\n", "\t\t--foreign\n").into_bytes(),
            stderr: Vec::new(),
        };
        assert!(matches!(
            classify_launchd_runtime(&foreign, LABEL, canonical, &launchers, 501, false).unwrap(),
            RuntimeTruth::Foreign(_)
        ));
        let pending = CommandResult {
            code: 0,
            stdout: stdout
                .replace("\tstate = running\n", "\tstate = pending\n")
                .into_bytes(),
            stderr: Vec::new(),
        };
        assert_eq!(
            classify_launchd_runtime(&pending, LABEL, canonical, &launchers, 501, false).unwrap(),
            RuntimeTruth::Managed { active: false }
        );
    }

    #[test]
    fn stale_launchd_truth_accepts_retained_program_shapes() {
        let launcher = Path::new("/old/checkout/.venv/bin/solstone");
        for value in [
            plist::Value::Dictionary(plist::Dictionary::from_iter([
                ("Label".to_owned(), plist::Value::String(LABEL.to_owned())),
                (
                    "ProgramArguments".to_owned(),
                    plist::Value::Array(vec![
                        plist::Value::String(path_text(launcher).unwrap().to_owned()),
                        plist::Value::String("supervisor".to_owned()),
                        plist::Value::String("5015".to_owned()),
                    ]),
                ),
            ])),
            plist::Value::Dictionary(plist::Dictionary::from_iter([
                ("Label".to_owned(), plist::Value::String(LABEL.to_owned())),
                (
                    "Program".to_owned(),
                    plist::Value::String(path_text(launcher).unwrap().to_owned()),
                ),
            ])),
        ] {
            assert!(stale_launchd_managed(
                value.as_dictionary().unwrap(),
                LABEL,
                launcher
            ));
        }
    }

    #[test]
    fn managed_command_tail_accepts_canonical_and_legacy_and_rejects_malformed() {
        // Legacy tails
        assert!(managed_command_tail(&["start", "5015"]));
        assert!(managed_command_tail(&["supervisor", "6123"]));

        // Canonical tails (with leading "journal")
        assert!(managed_command_tail(&["journal", "start", "5015"]));
        assert!(managed_command_tail(&["journal", "supervisor", "6123"]));

        // Duplicate "journal"
        assert!(!managed_command_tail(&[
            "journal", "journal", "start", "5015"
        ]));

        // Missing port
        assert!(!managed_command_tail(&["start"]));
        assert!(!managed_command_tail(&["journal", "start"]));

        // Unrelated verb
        assert!(!managed_command_tail(&["status"]));
        assert!(!managed_command_tail(&["journal", "status"]));
        assert!(!managed_command_tail(&["journal", "up"]));
    }

    #[test]
    fn systemd_route_repair_reads_port_from_canonical_and_legacy_units() {
        let home = Path::new("/home/owner");
        let unit_path = home.join(".config/systemd/user/solstone.service");

        // Canonical unit with solstone launcher and journal first arg
        let canonical_text =
            "[Service]\nExecStart=/home/owner/.local/bin/solstone journal start 6123\n";
        let canonical_snapshot = UnitSnapshot {
            device: 1,
            inode: 2,
            bytes: canonical_text.as_bytes().to_vec(),
        };
        assert_eq!(
            systemd_route_repair_port(&canonical_snapshot, &unit_path).unwrap(),
            "6123"
        );

        // Legacy unit with journal launcher and direct start verb
        let legacy_text = "[Service]\nExecStart=/home/owner/.local/bin/journal start 5015\n";
        let legacy_snapshot = UnitSnapshot {
            device: 1,
            inode: 3,
            bytes: legacy_text.as_bytes().to_vec(),
        };
        assert_eq!(
            systemd_route_repair_port(&legacy_snapshot, &unit_path).unwrap(),
            "5015"
        );
    }

    #[test]
    fn explicit_initial_sign_in_is_refused_before_install() {
        for choice in [
            solstone_core_setup::args::InitialStartAtSignIn::On,
            solstone_core_setup::args::InitialStartAtSignIn::Off,
        ] {
            let action = ServiceAction::Install {
                port: None,
                installation_guard: None,
                initial_start_at_sign_in: Some(choice),
            };
            assert_eq!(
                run_inner(action),
                Err(ServiceError::Detail(WINDOWS_ONLY.to_owned()))
            );
        }
    }

    #[test]
    fn stop_for_update_is_refused_on_non_windows() {
        assert_eq!(
            run_inner(ServiceAction::StopForUpdate),
            Err(ServiceError::Detail(WINDOWS_ONLY.to_owned()))
        );
        assert_eq!(
            run_inner(ServiceAction::RestoreUpdateIntent),
            Err(ServiceError::Detail(WINDOWS_ONLY.to_owned()))
        );
    }
}
