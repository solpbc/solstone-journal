// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows Task Scheduler service management.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use solstone_core_cli::{ServiceAction, ServiceInstallationGuardArguments};
use solstone_core_doctor::checks::directory_access;
use solstone_core_installation_identity::{
    ArtifactBindingEvidence, CleanUninstallPlan, CleanUninstallRequest, CleanupSkip,
    CleanupTargetDecision, CleanupTargetKind, GuardFields, IdentityError, InstallationBinding,
    JournalToken, LegacyManifestEvidence, OwnerBase, PlatformTag, ProtectedJournals, RootToken,
    SetupAdmission, SetupAdmissionRequest, admit_clean_uninstall, admit_journal_relocation,
    journal_token_from_path, load_installation_binding, may_remove_cleanup_target, owner_base,
    parse_service_guard_environment, read_installation_journal_census, root_token_from_path,
};
use solstone_core_journal::resolve_identity_root_from_executable_dir;
use solstone_core_journal_io::{DetailedAtomicOutcome, atomic_replace_detailed};
use solstone_core_service_unit::{
    OwnerRunIntent, WindowsRegistrationUpdateSteps, WindowsRunState, WindowsRunWait,
    WindowsServiceAction, WindowsTaskDefinition, WindowsTaskInput, WindowsTaskProfile,
    encode_windows_task_xml, parse_windows_task_xml, parse_windows_update_intent,
    render_windows_task_xml, windows_registration_is_current, windows_registration_profile,
    windows_service_update_plan, windows_update_intent_bytes, windows_update_present_registration,
    windows_update_quiesce, windows_update_restore, windows_update_stop_failure_restore,
    windows_wait_ready_or_ended,
};
use solstone_core_setup::WINDOWS_SERVICE_POST_UPDATE_DRIFT_EXIT_CODE;
use solstone_core_setup::args::InitialStartAtSignIn;
use solstone_core_setup::clean_uninstall::{
    CleanUninstallMark, CleanUninstallPreflight, CleanUninstallPreflightState, CleanUninstallState,
    CleanUninstallStepResult, clean_uninstall_preflight,
};
use solstone_core_setup::identity_evidence::gather_artifact_evidence;
use solstone_core_setup::user_config::{
    config_path, config_with_journal, read_cleanup_journal, restore_user_config,
    snapshot_user_config, write_user_config,
};
use solstone_core_system::lifecycle::{
    ReadinessMarker, SupervisorLiveness, supervisor_liveness, wait_ready,
};
use solstone_core_system::recognition_dirs::account_recognition_dirs;
mod native_process;
mod sign_in_resume;
mod switch_back;
mod task_scheduler;
use task_scheduler::{Operation, Snapshot, TaskInstance};

use crate::{discover_binary_home, resolve_process_journal_path};

const READY_TIMEOUT: Duration = Duration::from_secs(120);
/// A public stop waits out the supervisor's own worst-case standard shutdown
/// (all hosted children sharing one stop budget), then the forwarder's Job
/// drain and a Scheduler readback, before it may call cleanup unverified. The
/// former fixed 40 s sat below that ceiling, so a clean shutdown that was
/// still in progress was reported as a failed stop.
const STOP_TIMEOUT: Duration = Duration::from_secs(
    solstone_core_system::lifecycle::standard_shutdown_ceiling().as_secs() + 15,
);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// How long one look at readiness lasts before the task is looked at too.
const READY_WAIT_SLICE: Duration = Duration::from_secs(1);
const TASK_STATE_DISABLED: u32 = 1;
const TASK_STATE_READY: u32 = 3;

pub(crate) fn run(action: ServiceAction) -> ExitCode {
    // Explicit service entry may settle this process's failed independent launches;
    // unrelated pending work does not prevent an OS-manager control operation.
    let _ = solstone_core_system::process::retry_windows_launch_cleanup_until(
        Instant::now() + solstone_core_system::process::DRAIN_JOIN_TIMEOUT,
    );
    match action {
        ServiceAction::Install {
            port,
            installation_guard,
            initial_start_at_sign_in,
        } => run_install_action(
            port.as_ref()
                .map(|port| port.canonical_decimal().to_owned()),
            installation_guard,
            initial_start_at_sign_in,
        ),
        ServiceAction::Uninstall => run_uninstall_action(),
        ServiceAction::Start => run_start_action(),
        ServiceAction::Stop => run_stop_action(),
        ServiceAction::Restart { if_installed } => run_restart_action(if_installed),
        ServiceAction::Status => run_status(),
        ServiceAction::Up => run_up(),
        ServiceAction::Down => run_stop_action(),
        ServiceAction::ResumeAfterUpdate => run_resume_after_update(),
        ServiceAction::BeforeUninstall => run_before_uninstall(),
        ServiceAction::AppStatus => run_app_status(),
        ServiceAction::StopForUpdate => run_stop_for_update_action(),
        ServiceAction::RestoreUpdateIntent => run_restore_update_intent_action(),
        ServiceAction::SignIn { on } => run_sign_in(on),
        ServiceAction::Switch { journal } => run_switch_action(journal),
        ServiceAction::Logs { .. } => unreachable!("logs handled by service_logs"),
    }
}

struct ServiceContext {
    owner: OwnerBase,
    journal: PathBuf,
    sid: String,
    guard: GuardFields,
    task_path: String,
    public_solstone_exe: PathBuf,
    /// This command's Task Scheduler worker; it ends with the context.
    scheduler: task_scheduler::ControlSession,
}

fn resolve_context() -> Result<ServiceContext, ExitCode> {
    resolve_context_at(None)
}

fn resolve_context_at(selected: Option<&Path>) -> Result<ServiceContext, ExitCode> {
    let journal = match selected {
        Some(path) => path.to_path_buf(),
        None => match resolve_process_journal_path() {
            Ok(line) => line.path,
            Err(error) => {
                crate::eprint_journal_path_error(error);
                return Err(ExitCode::from(1));
            }
        },
    };
    context_for_journal(journal).map_err(|error| {
        eprintln!("{error}");
        ExitCode::from(1)
    })
}

/// The service context for `journal`, or the one-line reason there is none.
fn context_for_journal(journal: PathBuf) -> Result<ServiceContext, String> {
    let owner = owner_base().map_err(|error| {
        crate::host_display(
            "journal.cli.host.windows.service.could.not.locate.owner.base",
            [("error", &error)],
        )
    })?;
    let exe = std::env::current_exe().map_err(|error| {
        crate::host_display(
            "journal.cli.host.windows.service.could.not.inspect.current.executable",
            [("error", &error)],
        )
    })?;
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let root = resolve_identity_root_from_executable_dir(exe_dir)
        .ok_or_else(|| crate::host_text("journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory"))?;
    let root_token = root_token_from_path(&root).map_err(|error| {
        crate::host_display(
            "journal.cli.host.windows.service.could.not.resolve.root.token",
            [("error", &error)],
        )
    })?;
    let binding = load_installation_binding(&owner, &root_token).map_err(|error| {
        crate::host_display(
            "journal.cli.host.windows.service.could.not.load.installation.binding",
            [("error", &error)],
        )
    })?;

    if journal_token_from_path(&journal).ok().as_ref() != Some(&binding.journal_token) {
        return Err(crate::host_text(
            "journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding",
        ));
    }
    let sid = solstone_core_callosum::windows::sid::current_user_sid().map_err(|error| {
        crate::host_display(
            "journal.cli.host.windows.service.could.not.retrieve.user.sid",
            [("error", &error)],
        )
    })?;
    let public_solstone_exe = exe_dir.join("solstone.exe");
    if !public_solstone_exe.is_file() {
        return Err(crate::host_text(
            "journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable",
        ));
    }

    Ok(context_from_binding(
        owner,
        journal,
        sid,
        &binding,
        public_solstone_exe,
        task_scheduler::ControlSession::default(),
    ))
}

fn context_from_binding(
    owner: OwnerBase,
    journal: PathBuf,
    sid: String,
    binding: &InstallationBinding,
    public_solstone_exe: PathBuf,
    scheduler: task_scheduler::ControlSession,
) -> ServiceContext {
    let installation_id = binding.id.as_hex();
    let task_path = format!(r"\solstone-{sid}\{installation_id}");
    ServiceContext {
        owner,
        journal,
        sid,
        guard: GuardFields::from_binding(binding),
        task_path,
        public_solstone_exe,
        scheduler,
    }
}

/// How long `journal doctor` waits on the Task Scheduler for one readback.
const DOCTOR_INSPECT_TIMEOUT: Duration = Duration::from_secs(10);

/// `journal doctor`'s reading of this installation's service registration.
///
/// The doctor asks the same question of every platform -- is a service
/// registered, and does it run this install? -- and on Windows only this
/// command's Task Scheduler client can answer it. Nothing is printed: every
/// failure comes back as the reason the registration could not be read.
pub(crate) fn doctor_registration(
    context: &solstone_core_doctor::context::CheckContext,
) -> solstone_core_doctor::context::WindowsServiceRegistration {
    use solstone_core_doctor::context::WindowsServiceRegistration;

    let ctx = match context_for_journal(context.journal_path.clone()) {
        Ok(ctx) => ctx,
        Err(reason) => return WindowsServiceRegistration::Unreadable(reason),
    };
    let snapshot = match task_scheduler::execute_until(
        &ctx.scheduler,
        &ctx.sid,
        &ctx.guard.id.as_hex(),
        Operation::Inspect,
        Instant::now() + DOCTOR_INSPECT_TIMEOUT,
    ) {
        Ok(snapshot) => snapshot,
        Err(error) => return WindowsServiceRegistration::Unreadable(error.to_string()),
    };
    if !snapshot.present {
        return WindowsServiceRegistration::Absent;
    }
    let Some(xml) = snapshot.validation_xml.as_deref() else {
        return WindowsServiceRegistration::Unreadable(crate::host_text(
            "journal.cli.host.windows.service.the.registered.task.has.no.readable.definition",
        ));
    };
    let definition = match parse_windows_task_xml(xml) {
        Ok(definition) => definition,
        Err(error) => return WindowsServiceRegistration::Unreadable(error.to_string()),
    };
    let expected = ctx.public_solstone_exe.display().to_string();
    let legacy_expected = ctx
        .public_solstone_exe
        .with_file_name("journal.exe")
        .display()
        .to_string();
    let journal = ctx.journal.display().to_string();
    let mismatch = if definition.command != expected && definition.command != legacy_expected {
        Some(crate::host_display(
            "journal.cli.host.windows.service.is.registered.expected",
            [("registered", &definition.command), ("expected", &expected)],
        ))
    } else if definition.principal_sid != ctx.sid {
        Some(crate::host_text(
            "journal.cli.host.windows.service.it.is.registered.to.another.account",
        ))
    } else if definition.working_directory != journal || definition.action.journal != journal {
        Some(crate::host_display(
            "journal.cli.host.windows.service.it.runs.the.journal.at.expected",
            [
                ("registered", &definition.action.journal),
                ("journal", &journal),
            ],
        ))
    } else if definition.action.guard != ctx.guard {
        Some(crate::host_text(
            "journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal",
        ))
    } else {
        None
    };
    WindowsServiceRegistration::Present {
        command: definition.command,
        mismatch,
    }
}

fn task_error(error: impl std::fmt::Display) -> ExitCode {
    eprintln!(
        "{}",
        crate::host_display(
            "journal.cli.host.windows.service.journal",
            [("error", &error)]
        )
    );
    ExitCode::from(1)
}

fn inspect_task(ctx: &ServiceContext, deadline: Instant) -> Result<Snapshot, ExitCode> {
    task_scheduler::execute_until(
        &ctx.scheduler,
        &ctx.sid,
        &ctx.guard.id.as_hex(),
        Operation::Inspect,
        deadline,
    )
    .map_err(task_error)
}

fn validate_task(
    ctx: &ServiceContext,
    snapshot: &Snapshot,
) -> Result<WindowsTaskDefinition, ExitCode> {
    let xml = snapshot
        .validation_xml
        .as_deref()
        .filter(|_| snapshot.present)
        .ok_or_else(|| {
            task_error(crate::host_text(
                "journal.cli.host.windows.service.service.task.is.not.installed",
            ))
        })?;
    let definition = parse_windows_task_xml(xml).map_err(task_error)?;
    let command_matches = definition.command
        == ctx.public_solstone_exe.to_str().ok_or_else(|| {
            task_error(crate::host_text(
                "journal.cli.host.windows.service.installed.command.contains.invalid.text",
            ))
        })?
        || definition.command
            == ctx
                .public_solstone_exe
                .with_file_name("journal.exe")
                .to_str()
                .ok_or_else(|| {
                    task_error(crate::host_text(
                        "journal.cli.host.windows.service.installed.command.contains.invalid.text",
                    ))
                })?;
    if definition.principal_sid != ctx.sid
        || !command_matches
        || definition.working_directory
            != ctx.journal.to_str().ok_or_else(|| {
                task_error(crate::host_text(
                    "journal.cli.host.windows.service.journal.path.contains.invalid.text",
                ))
            })?
        || definition.action.journal != definition.working_directory
        || definition.action.guard != ctx.guard
    {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding",
        )));
    }
    Ok(definition)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InstallValidationError {
    ForeignBinding,
    RunningRetarget,
}

fn validate_task_definition_for_install(
    definition: &WindowsTaskDefinition,
    expected_sid: &str,
    expected_exe: &str,
    legacy_exe: &str,
    expected_journal: &str,
    expected_guard: &GuardFields,
    running_instances: usize,
) -> Result<bool, InstallValidationError> {
    let command_matches = definition.command == expected_exe || definition.command == legacy_exe;
    if definition.principal_sid != expected_sid
        || !command_matches
        || definition.action.journal != definition.working_directory
    {
        return Err(InstallValidationError::ForeignBinding);
    }
    if definition.working_directory == expected_journal
        && definition.action.guard == *expected_guard
    {
        return Ok(false);
    }
    if !definition.action.guard.same_identity(expected_guard) {
        return Err(InstallValidationError::ForeignBinding);
    }
    if running_instances > 0 {
        // Supervisor stop admission verifies the saved installation binding,
        // which already points at the new journal during `service install`.
        return Err(InstallValidationError::RunningRetarget);
    }
    Ok(true)
}

fn validate_task_for_install(
    ctx: &ServiceContext,
    snapshot: &Snapshot,
) -> Result<(WindowsTaskDefinition, bool), ExitCode> {
    let xml = snapshot
        .validation_xml
        .as_deref()
        .filter(|_| snapshot.present)
        .ok_or_else(|| {
            task_error(crate::host_text(
                "journal.cli.host.windows.service.service.task.is.not.installed",
            ))
        })?;
    let definition = parse_windows_task_xml(xml).map_err(task_error)?;
    let expected_exe = ctx.public_solstone_exe.to_str().ok_or_else(|| {
        task_error(crate::host_text(
            "journal.cli.host.windows.service.installed.command.contains.invalid.text",
        ))
    })?;
    let legacy_exe_path = ctx.public_solstone_exe.with_file_name("journal.exe");
    let legacy_exe = legacy_exe_path.to_str().ok_or_else(|| {
        task_error(crate::host_text(
            "journal.cli.host.windows.service.installed.command.contains.invalid.text",
        ))
    })?;
    let expected_journal = ctx.journal.to_str().ok_or_else(|| {
        task_error(crate::host_text(
            "journal.cli.host.windows.service.journal.path.contains.invalid.text",
        ))
    })?;
    let is_retarget = validate_task_definition_for_install(
        &definition,
        &ctx.sid,
        expected_exe,
        legacy_exe,
        expected_journal,
        &ctx.guard,
        snapshot.instances.len(),
    )
    .map_err(|error| match error {
        InstallValidationError::ForeignBinding => task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding",
        )),
        InstallValidationError::RunningRetarget => task_error(crate::host_text(
            "journal.cli.host.windows.service.stop.before.switching",
        )),
    })?;
    Ok((definition, is_retarget))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PostMutationDisposition {
    PreUpdate,
    RolledBack,
    Drift,
}

fn classify_post_mutation_failure(
    mutated: bool,
    revert: impl FnOnce() -> bool,
) -> PostMutationDisposition {
    if !mutated {
        PostMutationDisposition::PreUpdate
    } else if revert() {
        PostMutationDisposition::RolledBack
    } else {
        PostMutationDisposition::Drift
    }
}

enum InstallTaskError {
    PreUpdate(ExitCode),
    RolledBack(ExitCode),
    PostUpdateDrift(ExitCode),
}

impl InstallTaskError {
    fn exit_code(self) -> ExitCode {
        match self {
            Self::PreUpdate(code) | Self::RolledBack(code) | Self::PostUpdateDrift(code) => code,
        }
    }
}

fn post_update_drift_exit_code() -> ExitCode {
    ExitCode::from(WINDOWS_SERVICE_POST_UPDATE_DRIFT_EXIT_CODE as u8)
}

fn revert_task_mutation(
    ctx: &ServiceContext,
    before_present: bool,
    registered: Option<&WindowsTaskDefinition>,
    before_utf8_xml: Option<&str>,
    after: &Snapshot,
) -> bool {
    let deadline = Instant::now() + STOP_TIMEOUT;
    if !before_present {
        return task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::Delete { before: after },
            deadline,
        )
        .is_ok_and(|deleted| !deleted.present);
    }
    let (Some(def), Some(prev_xml)) = (registered, before_utf8_xml) else {
        return false;
    };
    let Ok(reverted) = task_scheduler::execute_until(
        &ctx.scheduler,
        &ctx.sid,
        &ctx.guard.id.as_hex(),
        Operation::Update {
            before: after,
            xml: prev_xml,
        },
        deadline,
    ) else {
        return false;
    };
    reverted
        .validation_xml
        .as_deref()
        .filter(|_| reverted.present)
        .and_then(|xml| parse_windows_task_xml(xml).ok())
        .is_some_and(|parsed| {
            parsed.principal_sid == def.principal_sid
                && parsed.command == def.command
                && parsed.working_directory == def.working_directory
                && parsed.action == def.action
                && parsed.enabled == def.enabled
                && parsed.starts_at_sign_in == def.starts_at_sign_in
        })
}

/// The port a first installation takes when nothing names one.
const DEFAULT_SERVICE_PORT: u16 = 5015;

fn install_task(
    ctx: &ServiceContext,
    requested_port: Option<u16>,
    initial_start_at_sign_in: Option<InitialStartAtSignIn>,
) -> Result<(), ExitCode> {
    install_task_detailed(ctx, requested_port, initial_start_at_sign_in)
        .map_err(InstallTaskError::exit_code)
}

fn install_task_detailed(
    ctx: &ServiceContext,
    requested_port: Option<u16>,
    initial_start_at_sign_in: Option<InitialStartAtSignIn>,
) -> Result<(), InstallTaskError> {
    let deadline = Instant::now() + STOP_TIMEOUT;
    let before = inspect_task(ctx, deadline).map_err(InstallTaskError::PreUpdate)?;
    install_task_from_snapshot(
        ctx,
        requested_port,
        initial_start_at_sign_in,
        before,
        deadline,
    )
}

fn install_task_from_snapshot(
    ctx: &ServiceContext,
    requested_port: Option<u16>,
    initial_start_at_sign_in: Option<InitialStartAtSignIn>,
    before: Snapshot,
    deadline: Instant,
) -> Result<(), InstallTaskError> {
    let (registered, is_retarget) = if before.present {
        let (def, retarget) =
            validate_task_for_install(ctx, &before).map_err(InstallTaskError::PreUpdate)?;
        (Some(def), retarget)
    } else {
        (None, false)
    };
    let before_utf8_xml = match registered.as_ref() {
        Some(def) => Some(
            render_windows_task_xml(&WindowsTaskInput {
                principal_sid: &def.principal_sid,
                command: &def.command,
                action: &def.action,
                working_directory: &def.working_directory,
                enabled: def.enabled,
                starts_at_sign_in: def.starts_at_sign_in,
            })
            .map_err(|error| InstallTaskError::PreUpdate(task_error(error)))?,
        ),
        None => None,
    };
    // An explicit `--port` wins. Without one, keep the port the registration
    // already carries: re-registering an established journal on the 5015
    // default moved it off its own port and exited 0 -- measured here as
    // `"supervisor" "6123"` becoming `"supervisor" "5015"`.
    let port = requested_port.unwrap_or_else(|| {
        registered
            .as_ref()
            .map_or(DEFAULT_SERVICE_PORT, |definition| definition.action.port)
    });
    let journal_display = ctx.journal.to_str().ok_or_else(|| {
        InstallTaskError::PreUpdate(task_error(crate::host_text(
            "journal.cli.host.windows.service.journal.path.contains.invalid.text",
        )))
    })?;
    let command = ctx.public_solstone_exe.to_str().ok_or_else(|| {
        InstallTaskError::PreUpdate(task_error(crate::host_text(
            "journal.cli.host.windows.service.installed.command.contains.invalid.text",
        )))
    })?;
    let enabled = registered.as_ref().is_none_or(|definition| {
        let intent_journal = if is_retarget {
            Path::new(&definition.action.journal)
        } else {
            &ctx.journal
        };
        registered_run_intent_at(intent_journal, definition, !before.instances.is_empty())
    });
    let profile = windows_registration_profile(
        initial_start_at_sign_in.map(InitialStartAtSignIn::as_bool),
        registered
            .as_ref()
            .map(|definition| definition.starts_at_sign_in),
        enabled,
        port,
    );
    let action = WindowsServiceAction {
        port: profile.port,
        journal: journal_display.to_owned(),
        guard: ctx.guard.clone(),
    };
    let input = WindowsTaskInput {
        principal_sid: &ctx.sid,
        command,
        action: &action,
        working_directory: journal_display,
        enabled: profile.enabled,
        starts_at_sign_in: profile.starts_at_sign_in,
    };
    let xml = render_windows_task_xml(&input)
        .map_err(|error| InstallTaskError::PreUpdate(task_error(error)))?;
    // The Scheduler accepts an update only against an idle task, so a
    // registration that is running is stopped first and started again after
    // the new profile reads back -- and one the owner had already stopped
    // stays stopped. A registration that already carries this profile is not
    // rewritten, so a running one is not stopped at all (see
    // `windows_service_update_plan`). Each phase proves itself before the next
    // begins, and a failed phase returns nonzero carrying the operation's own
    // diagnostic.
    let plan = windows_service_update_plan(
        before.instances.len(),
        registered
            .as_ref()
            .is_some_and(|definition| windows_registration_is_current(definition, &input)),
        registered
            .as_ref()
            .is_none_or(|definition| definition.enabled),
    );
    let (updated, created);
    let (after, mutated) = if before.present {
        updated = windows_update_present_registration(
            plan,
            &before,
            WindowsRegistrationUpdateSteps {
                enable: &mut |running| set_task_enabled(ctx, running, true, deadline),
                stop: &mut || stop_task(ctx, true),
                restore_enabled: &mut || {
                    if !restore_enabled_after_failed_stop(ctx) {
                        log::error!(
                            "could not restore the service registration after a failed update"
                        );
                    }
                },
                read_stopped: &mut || {
                    let idle = inspect_task(ctx, Instant::now() + STOP_TIMEOUT)?;
                    let idle_definition = validate_task(ctx, &idle)?;
                    // The stop records itself as a disabled registration, which
                    // is the only difference the update may find; anything
                    // else is a change someone else made.
                    if !same_task_security(&before, &idle)
                        || registered.as_ref().is_none_or(|definition| {
                            definition.action != idle_definition.action
                                || definition.profile != idle_definition.profile
                                || definition.starts_at_sign_in != idle_definition.starts_at_sign_in
                                || idle_definition.enabled
                        })
                    {
                        // The owner is left with a stopped service and no
                        // update, so the line says both, in the same words the
                        // rest of this surface uses for the thing that was
                        // stopped.
                        return Err(task_error(
                            "background support for your journal was stopped so it could be updated. \
                             its registration with windows changed first, so the update didn't happen, \
                             and background support is stopped now.\n\
                             run `solstone journal service status` to check it, then `solstone journal service install` \
                             again.",
                        ));
                    }
                    Ok(idle)
                },
                update: &mut |current| {
                    task_scheduler::execute_until(
                        &ctx.scheduler,
                        &ctx.sid,
                        &ctx.guard.id.as_hex(),
                        Operation::Update {
                            before: current,
                            xml: &xml,
                        },
                        Instant::now() + STOP_TIMEOUT,
                    )
                    .map_err(task_error)
                },
            },
        )
        .map_err(InstallTaskError::PreUpdate)?;
        let did_mutate = updated.is_some();
        (updated.as_ref().unwrap_or(&before), did_mutate)
    } else {
        created = task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::Create { xml: &xml },
            Instant::now() + STOP_TIMEOUT,
        )
        .map_err(|error| InstallTaskError::PreUpdate(task_error(error)))?;
        (&created, true)
    };
    let verify_and_save = || -> Result<(), ExitCode> {
        let installed = validate_task(ctx, after)?;
        if installed.action != action || installed.starts_at_sign_in != profile.starts_at_sign_in {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback",
            )));
        }
        // Preserve the setup artifact only after actual scheduler readback succeeds.
        // It is never authorization to replace/delete the registered task.
        // Save the natively normalized profile that was just validated, not the
        // raw Scheduler readback: raw XML embeds the registration ACL and spells
        // the trigger principal as an account name, and the strict profile parser
        // that later reads this artifact (setup evidence) performs no native
        // normalization, so a raw artifact refuses every later setup as malformed.
        let directory = task_artifact_directory(&ctx.owner).ok_or_else(|| {
            task_error(crate::host_text(
                "journal.cli.host.windows.service.installation.provider.location.is.unavailable",
            ))
        })?;
        fs::create_dir_all(&directory).map_err(task_error)?;
        let encoded =
            encode_windows_task_xml(after.validation_xml.as_deref().ok_or_else(|| {
                task_error(crate::host_text(
                    "journal.cli.host.windows.service.task.xml.readback.missing",
                ))
            })?)
            .map_err(task_error)?;
        let artifact_path = directory.join(format!("{}.xml", ctx.guard.namespace));
        let outcome =
            atomic_replace_detailed(&artifact_path, &encoded, 0o600).map_err(task_error)?;
        if !matches!(outcome, DetailedAtomicOutcome::Published) {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.task.profile.unconfirmed",
            )));
        }
        Ok(())
    };
    if let Err(code) = verify_and_save() {
        return Err(
            match classify_post_mutation_failure(mutated, || {
                revert_task_mutation(
                    ctx,
                    before.present,
                    registered.as_ref(),
                    before_utf8_xml.as_deref(),
                    after,
                )
            }) {
                PostMutationDisposition::PreUpdate => InstallTaskError::PreUpdate(code),
                PostMutationDisposition::RolledBack => InstallTaskError::RolledBack(code),
                PostMutationDisposition::Drift => {
                    InstallTaskError::PostUpdateDrift(post_update_drift_exit_code())
                }
            },
        );
    }
    if plan.start_after_update {
        start_task(ctx).map_err(InstallTaskError::PostUpdateDrift)?;
    }
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadyForwarder {
    instance: solstone_core_system::process::ProcessInstance,
    launch_id: String,
}

struct RetainedTaskRun {
    selected: TaskInstance,
    supervisor_instance: solstone_core_system::process::ProcessInstance,
    supervisor: native_process::RetainedProcess,
    forwarder: native_process::RetainedProcess,
}

fn same_task_profile(left: &Snapshot, right: &Snapshot) -> bool {
    same_task_security(left, right) && left.xml == right.xml
}

fn same_task_security(left: &Snapshot, right: &Snapshot) -> bool {
    left.present
        && right.present
        && left.task_sddl == right.task_sddl
        && left.folder_sddl == right.folder_sddl
}

/// Whether the owner wants this registration running, read before it is
/// replaced.
///
/// A current profile carries the answer: `service stop` disables it. A running
/// task is wanted by definition. A legacy (logon-only) registration came from
/// a build whose stop left the task enabled, so an idle legacy task is only
/// wanted if its resident was taken down rather than stopped: an orderly stop
/// or sign-out clears the supervisor's lifecycle markers, while an update or a
/// kill leaves them on disk with no live process behind them.
fn registered_run_intent(
    ctx: &ServiceContext,
    definition: &WindowsTaskDefinition,
    running: bool,
) -> bool {
    registered_run_intent_at(&ctx.journal, definition, running)
}

fn registered_run_intent_at(
    journal: &Path,
    definition: &WindowsTaskDefinition,
    running: bool,
) -> bool {
    running
        || (definition.enabled
            && (definition.profile == WindowsTaskProfile::Current
                || resident_was_taken_down(journal)))
}

fn resident_was_taken_down(journal: &Path) -> bool {
    let health = journal.join("health");
    [
        "supervisor.ready",
        "supervisor.pid",
        "supervisor.process_instance",
    ]
    .iter()
    .any(|marker| health.join(marker).exists())
        && !solstone_core_system::lifecycle::readiness_is_valid(journal)
}

/// Record the owner's run intent on the registration and return its readback.
fn set_task_enabled(
    ctx: &ServiceContext,
    before: &Snapshot,
    enabled: bool,
    deadline: Instant,
) -> Result<Snapshot, ExitCode> {
    let after = task_scheduler::execute_until(
        &ctx.scheduler,
        &ctx.sid,
        &ctx.guard.id.as_hex(),
        Operation::SetEnabled { before, enabled },
        deadline,
    )
    .map_err(task_error)?;
    let definition = validate_task(ctx, &after)?;
    if definition.enabled != enabled || !same_task_security(before, &after) {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.changed.while.recording.its.state",
        )));
    }
    Ok(after)
}

/// Wait for the registered run to report ready or to end, until `deadline`.
///
/// With `own_run_only`, readiness published by a supervisor this task did not
/// start is not its run being ready.
fn wait_ready_or_ended(
    ctx: &ServiceContext,
    own_run_only: bool,
    deadline: Instant,
) -> WindowsRunWait<ReadinessMarker> {
    let remaining = || deadline.saturating_duration_since(Instant::now());
    let forwarder = Cell::new(None);
    windows_wait_ready_or_ended(
        &mut || {
            let marker = wait_ready(
                &ctx.journal,
                remaining().min(READY_WAIT_SLICE),
                POLL_INTERVAL,
            )?;
            let own = || {
                marker
                    .extra
                    .get("windows_task_forwarder")
                    .cloned()
                    .and_then(|value| serde_json::from_value::<ReadyForwarder>(value).ok())
                    .map(|ready| ready.instance.pid)
            };
            if own_run_only && (forwarder.get().is_none() || own() != forwarder.get()) {
                std::thread::sleep(remaining().min(READY_WAIT_SLICE));
                return None;
            }
            Some(marker)
        },
        &mut || {
            let Ok(now) = task_scheduler::execute_until(
                &ctx.scheduler,
                &ctx.sid,
                &ctx.guard.id.as_hex(),
                Operation::Inspect,
                deadline.min(Instant::now() + STOP_TIMEOUT),
            ) else {
                return WindowsRunState::Unknown;
            };
            forwarder.set(now.instances.first().map(|instance| instance.engine_pid));
            match now.state {
                _ if !now.instances.is_empty() => WindowsRunState::Present,
                None | Some(TASK_STATE_DISABLED | TASK_STATE_READY) => WindowsRunState::Absent,
                Some(_) => WindowsRunState::Present,
            }
        },
        &mut || Instant::now() >= deadline,
    )
}

fn not_ready_error() -> ExitCode {
    task_error(crate::host_text(
        "journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can",
    ))
}

fn retain_task_run(
    ctx: &ServiceContext,
    before: &Snapshot,
    selected_guid: &str,
    marker: &ReadinessMarker,
    inspect: impl Fn() -> Result<Snapshot, ExitCode>,
) -> Result<RetainedTaskRun, ExitCode> {
    let supervisor_instance: solstone_core_system::process::ProcessInstance =
        serde_json::from_value(
            marker
                .extra
                .get("windows_process_instance")
                .cloned()
                .ok_or_else(|| task_error(crate::host_text("journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity")))?,
        )
        .map_err(task_error)?;
    let current_instance: solstone_core_system::process::ProcessInstance = serde_json::from_slice(
        &fs::read(ctx.journal.join("health/supervisor.process_instance")).map_err(task_error)?,
    )
    .map_err(task_error)?;
    if marker.pid != supervisor_instance.pid || current_instance != supervisor_instance {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.readiness.identity.changed",
        )));
    }
    let root: ReadyForwarder = serde_json::from_value(
        marker
            .extra
            .get("windows_task_forwarder")
            .cloned()
            .ok_or_else(|| task_error(crate::host_text("journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission")))?,
    )
    .map_err(task_error)?;
    if root.launch_id.len() != 48
        || !root.launch_id.bytes().all(|byte| byte.is_ascii_hexdigit())
        || root.instance.pid == supervisor_instance.pid
    {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.forwarder.admission.is.invalid",
        )));
    }
    let current = inspect()?;
    validate_task(ctx, &current)?;
    if !same_task_profile(before, &current) || current.instances.len() != 1 {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.changed.during.run.admission",
        )));
    }
    let selected = current.instances[0].clone();
    if selected.guid != selected_guid
        || selected.engine_pid != root.instance.pid
        || selected.current_action != "journal-supervisor"
    {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder",
        )));
    }
    let supervisor =
        native_process::RetainedProcess::open(supervisor_instance).map_err(task_error)?;
    let forwarder = native_process::RetainedProcess::open(root.instance).map_err(task_error)?;
    if supervisor.exit_code().map_err(task_error)?.is_some()
        || forwarder.exit_code().map_err(task_error)?.is_some()
    {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.run.exited.during.admission",
        )));
    }
    let after = inspect()?;
    validate_task(ctx, &after)?;
    if !same_task_profile(&current, &after) || after.instances != [selected.clone()] {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles",
        )));
    }
    Ok(RetainedTaskRun {
        selected,
        supervisor_instance,
        supervisor,
        forwarder,
    })
}

fn start_task(ctx: &ServiceContext) -> Result<(), ExitCode> {
    solstone_core_setup::refuse_journal_in_program_folder(&ctx.journal, &ctx.public_solstone_exe)
        .map_err(task_error)?;
    let deadline = Instant::now() + READY_TIMEOUT;
    let mut before = inspect_task(ctx, deadline)?;
    if !validate_task(ctx, &before)?.enabled {
        // A stopped service is a disabled registration; starting it is the
        // owner taking that back, so every trigger resumes with it.
        set_task_enabled(ctx, &before, true, deadline)?;
        before = inspect_task(ctx, deadline)?;
        validate_task(ctx, &before)?;
    }
    let selected_guid = match before.instances.as_slice() {
        [] => {
            let started = task_scheduler::execute_until(
                &ctx.scheduler,
                &ctx.sid,
                &ctx.guard.id.as_hex(),
                Operation::Run { before: &before },
                deadline,
            )
            .map_err(task_error)?;
            validate_task(ctx, &started)?;
            if !same_task_profile(&before, &started) {
                return Err(task_error(crate::host_text(
                    "journal.cli.host.windows.service.service.task.changed.during.start",
                )));
            }
            started
                .run_instance
                .ok_or_else(|| {
                    task_error(crate::host_text(
                        "journal.cli.host.windows.service.scheduler.returned.no.task.run.instance",
                    ))
                })?
                .guid
        }
        [instance] => instance.guid.clone(),
        _ => {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.cannot.identify.one.running.service.task",
            )));
        }
    };
    let WindowsRunWait::Ready(marker) = wait_ready_or_ended(ctx, false, deadline) else {
        return Err(not_ready_error());
    };
    let _run = retain_task_run(ctx, &before, &selected_guid, &marker, || {
        inspect_task(ctx, deadline)
    })?;
    sign_in_resume::clear(&ctx.owner.path(), &ctx.guard.id.as_hex()).map_err(task_error)?;
    println!(
        "{}",
        crate::host_text("journal.cli.host.windows.service.your.journal.is.ready")
    );
    Ok(())
}

// A stalled exchange discards the worker. Give its replacement one bounded
// read, never a second mutation. Only report a failure if that read fails too.
fn inspect_for_stop(ctx: &ServiceContext) -> Result<Snapshot, ExitCode> {
    read_stop_snapshot(|| {
        task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::Inspect,
            Instant::now() + STOP_TIMEOUT,
        )
    })
}

fn read_stop_snapshot(
    mut read: impl FnMut() -> Result<Snapshot, String>,
) -> Result<Snapshot, ExitCode> {
    read().or_else(|first| read().map_err(|second| task_error(format!("{first} / {second}"))))
}

fn check_registration(
    before: &Snapshot,
    after: &Snapshot,
    mut expected: WindowsTaskDefinition,
    actual: &WindowsTaskDefinition,
) -> Result<(), ExitCode> {
    expected.enabled = actual.enabled;
    if !same_task_security(before, after) || expected != *actual {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.changed.during.stop",
        )));
    }
    Ok(())
}

fn confirmed_stopped(before: &Snapshot, after: &Snapshot) -> bool {
    same_task_profile(before, after)
        && after.state == Some(TASK_STATE_DISABLED)
        && after.instances.is_empty()
}

fn public_stop(ctx: &ServiceContext) -> Result<(), ExitCode> {
    let before = inspect_for_stop(ctx)?;
    let definition = validate_task(ctx, &before)?;
    set_sign_in_resume(ctx, definition.starts_at_sign_in)?;
    let result = stop_from_snapshot(ctx, &before, true);
    if result.is_err() && definition.enabled {
        // A lost disable reply may hide a successful write. Only put back
        // the registration we saw, without launching another instance.
        let after = inspect_for_stop(ctx)?;
        let actual = validate_task(ctx, &after)?;
        check_registration(&before, &after, definition, &actual)?;
        if !actual.enabled {
            set_task_enabled(ctx, &after, true, Instant::now() + STOP_TIMEOUT)?;
        }
        sign_in_resume::clear(&ctx.owner.path(), &ctx.guard.id.as_hex()).map_err(task_error)?;
    }
    result
}

fn stop_task(ctx: &ServiceContext, disable: bool) -> Result<(), ExitCode> {
    stop_from_snapshot(ctx, &inspect_for_stop(ctx)?, disable)
}

fn stop_from_snapshot(
    ctx: &ServiceContext,
    before: &Snapshot,
    disable: bool,
) -> Result<(), ExitCode> {
    if !before.present {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be",
        )));
    }
    // Disable first when requested, so the five-minute recovery trigger cannot
    // race the stop. A public stop arms a separate hidden sign-in resume before
    // reaching here.
    let definition = validate_task(ctx, before)?;
    let disabled;
    let before = if disable && definition.enabled {
        disabled = task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::SetEnabled {
                before,
                enabled: false,
            },
            Instant::now() + STOP_TIMEOUT,
        )
        .or_else(|error| {
            log::warn!("checking the registration after disable failed: {error}");
            inspect_for_stop(ctx)
        })?;
        let actual = validate_task(ctx, &disabled)?;
        check_registration(before, &disabled, definition, &actual)?;
        if actual.enabled {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.service.task.changed.while.recording.its.state",
            )));
        }
        &disabled
    } else {
        before
    };
    let selected = match before.instances.as_slice() {
        [instance] => instance,
        [] if !disable || before.state == Some(TASK_STATE_DISABLED) => {
            println!(
                "{}",
                crate::host_text("journal.cli.host.windows.service.background.service.stopped")
            );
            return Ok(());
        }
        _ => {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.cannot.identify.one.running.service.task",
            )));
        }
    };
    // A run that is not ready yet takes no stop request. It either becomes
    // ready, or its forwarder gives up and it ends on its own.
    let marker = match wait_ready_or_ended(ctx, false, Instant::now() + READY_TIMEOUT) {
        WindowsRunWait::Ready(marker) => marker,
        WindowsRunWait::Ended => {
            let after = inspect_for_stop(ctx)?;
            validate_task(ctx, &after)?;
            if !confirmed_stopped(before, &after) {
                return Err(task_error(crate::host_text(
                    "journal.cli.host.windows.service.service.task.changed.during.stop",
                )));
            }
            println!(
                "{}",
                crate::host_text("journal.cli.host.windows.service.background.service.stopped")
            );
            return Ok(());
        }
        WindowsRunWait::TimedOut => {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified",
            )));
        }
    };
    let run = retain_task_run(ctx, before, &selected.guid, &marker, || {
        inspect_for_stop(ctx)
    })?;
    let deadline = Instant::now() + STOP_TIMEOUT;
    let frame = serde_json::json!({"tract":"supervisor", "event":"service_stop", "target":run.supervisor_instance,
        "guard":solstone_core_installation_identity::service_guard_environment(&ctx.guard)});
    let mut line = serde_json::to_string(&frame).map_err(task_error)?;
    line.push('\n');
    // The one-shot pipe handshake is bounded to a few seconds and a busy
    // resident can miss that window (observed once as "transport unavailable"
    // while the tree was healthy), so the stop request retries. A readiness
    // marker proves the supervisor process exists, not that its Callosum
    // listener has finished coming up -- measured up to and past 30 s on a
    // `restart` issued shortly after `start` -- so this retries against the
    // same command deadline the rest of `stop_task` already uses, rather than
    // a separate, tighter sub-window with no basis in the resident's own
    // worst-case startup latency.
    loop {
        let attempt = solstone_core_callosum::CallosumOneShotSender::new(
            ctx.journal.join("health/callosum.sock"),
            deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(3)),
        )
        .send_line(&line);
        match attempt {
            Ok(()) => break,
            Err(error) => {
                if Instant::now() >= deadline {
                    return Err(task_error(error));
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    }
    loop {
        if Instant::now() >= deadline {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified",
            )));
        }
        let supervisor_exit = run.supervisor.exit_code().map_err(task_error)?;
        let forwarder_exit = run.forwarder.exit_code().map_err(task_error)?;
        if supervisor_exit.is_some_and(|code| code != 0)
            || forwarder_exit.is_some_and(|code| code != 0)
        {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified",
            )));
        }
        if supervisor_exit == Some(0) && forwarder_exit == Some(0) {
            let after = inspect_for_stop(ctx)?;
            validate_task(ctx, &after)?;
            if !same_task_profile(before, &after) {
                return Err(task_error(crate::host_text(
                    "journal.cli.host.windows.service.service.task.changed.during.stop",
                )));
            }
            if confirmed_stopped(before, &after) {
                println!(
                    "{}",
                    crate::host_text("journal.cli.host.windows.service.background.service.stopped")
                );
                return Ok(());
            }
            if after.instances.len() != 1 || after.instances[0].guid != run.selected.guid {
                return Err(task_error(crate::host_text(
                    "journal.cli.host.windows.service.service.task.instance.changed.during.stop",
                )));
            }
        }
        std::thread::sleep(POLL_INTERVAL.min(deadline.saturating_duration_since(Instant::now())));
    }
}

fn delete_task(ctx: &ServiceContext) -> Result<(), ExitCode> {
    let deadline = Instant::now() + STOP_TIMEOUT;
    let before = inspect_task(ctx, deadline)?;
    if !before.present {
        return Ok(());
    }
    validate_task(ctx, &before)?;
    let after = task_scheduler::execute_until(
        &ctx.scheduler,
        &ctx.sid,
        &ctx.guard.id.as_hex(),
        Operation::Delete { before: &before },
        deadline,
    )
    .map_err(task_error)?;
    if after.present {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.service.task.deletion.was.not.observed",
        )));
    }
    Ok(())
}

const BEFORE_UNINSTALL_FALLBACK_TIMEOUT: Duration = Duration::from_secs(20);
const RECOGNITION_STEP: &str = "recognition-files";

fn clean_hook_preflight() -> Result<
    (
        PathBuf,
        OwnerBase,
        solstone_core_installation_identity::RootToken,
        CleanUninstallPreflight,
    ),
    ExitCode,
> {
    let home =
        discover_binary_home().map_err(|error| task_error(format!("service home: {error:?}")))?;
    let owner = owner_base().map_err(task_error)?;
    let executable = std::env::current_exe().map_err(task_error)?;
    let executable_dir = executable.parent().unwrap_or_else(|| Path::new("."));
    let root = resolve_identity_root_from_executable_dir(executable_dir)
        .unwrap_or_else(|| executable_dir.to_path_buf());
    let root_token = root_token_from_path(&root).map_err(task_error)?;
    let preflight = clean_uninstall_preflight(&owner, &root_token, &config_path(&home))
        .map_err(|error| task_error(format!("clean uninstall refused: {error}")))?;
    Ok((home, owner, root_token, preflight))
}

fn admitted_clean_session(
    owner: &OwnerBase,
    root_token: &solstone_core_installation_identity::RootToken,
    ctx: &ServiceContext,
) -> Result<solstone_core_installation_identity::CleanUninstallSession, ExitCode> {
    admit_clean_uninstall(CleanUninstallRequest {
        owner: owner.clone(),
        root_token: root_token.clone(),
        artifacts: ArtifactBindingEvidence::Guarded(ctx.guard.clone()),
    })
    .map_err(task_error)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UninstallIdentityHold {
    Release,
    Reacquire,
}

/// Stops and removes the service task with the installation identity hold released.
///
/// A running supervisor admits `service_stop` only after loading the installation
/// binding under the owner identity lock, so a stop requested while this process
/// holds a clean-uninstall admission waits until its timeout and leaves the task
/// running. Release the hold for the stop and removal, then admit again (the caller
/// requires the same plan) before anything else is removed, as setup's clean
/// uninstall does around this command. A failure names the step that failed;
/// nothing after it runs.
fn remove_task_with_identity_released(
    hold: &mut dyn FnMut(UninstallIdentityHold) -> Result<(), String>,
    stop: &mut dyn FnMut() -> Result<(), String>,
    delete: &mut dyn FnMut() -> Result<(), String>,
) -> Result<(), (&'static str, String)> {
    hold(UninstallIdentityHold::Release).map_err(|reason| ("identity", reason))?;
    stop().map_err(|reason| ("task", reason))?;
    delete().map_err(|reason| ("task", reason))?;
    hold(UninstallIdentityHold::Reacquire).map_err(|reason| ("identity", reason))
}

fn admitted_protected_journals(
    preflight: &CleanUninstallPreflight,
    plan: &CleanUninstallPlan,
) -> ProtectedJournals {
    let mut protected = preflight.protected_journals.clone();
    for journal in &plan.protected_journals {
        protected.insert(journal.to_path_buf());
    }
    protected
}

fn saved_task_artifact_paths(ctx: &ServiceContext) -> Result<(PathBuf, PathBuf), ExitCode> {
    let directory = task_artifact_directory(&ctx.owner).ok_or_else(|| {
        task_error(crate::host_text(
            "journal.cli.host.windows.service.installation.provider.location.is.unavailable",
        ))
    })?;
    Ok((
        directory.join(format!("{}.xml", ctx.guard.namespace)),
        directory.join(format!("{}.after-update.json", ctx.guard.namespace)),
    ))
}

fn task_artifact_directory(owner: &OwnerBase) -> Option<PathBuf> {
    owner
        .path()
        .ancestors()
        .nth(2)
        .map(|parent| parent.join("journal-service"))
}

fn journal_app_paths() -> Option<[PathBuf; 4]> {
    let state_dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("solstone-journal");
    Some([
        state_dir.join("journal-app.json"),
        state_dir.join("journal-mark.ico"),
        state_dir.join("journal-app-webview"),
        state_dir.join("journal-app.json.tmp"),
    ])
}

fn decision_mark(decision: CleanupTargetDecision) -> CleanUninstallMark {
    match decision {
        CleanupTargetDecision::Remove => CleanUninstallMark::None,
        CleanupTargetDecision::Skip(CleanupSkip::ProtectedJournal) => {
            CleanUninstallMark::ProtectedJournal
        }
        CleanupTargetDecision::Skip(CleanupSkip::AnotherInstallation) => {
            CleanUninstallMark::AnotherInstallation
        }
        CleanupTargetDecision::Skip(CleanupSkip::RegistryUnreadable) => {
            CleanUninstallMark::RegistryUnreadable
        }
    }
}

fn hook_step(
    name: &'static str,
    state: CleanUninstallState,
    path: Option<PathBuf>,
    mark: CleanUninstallMark,
    reason: Option<String>,
) -> CleanUninstallStepResult {
    CleanUninstallStepResult {
        name,
        state,
        path,
        reason,
        mark,
    }
}

fn remove_hook_file(
    name: &'static str,
    path: PathBuf,
    kind: CleanupTargetKind,
    last_installation: bool,
    registry_known: bool,
    protected: &ProtectedJournals,
    platform: PlatformTag,
) -> CleanUninstallStepResult {
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return hook_step(
                name,
                CleanUninstallState::AlreadyAbsent,
                Some(path),
                CleanUninstallMark::None,
                None,
            );
        }
        Err(error) => {
            return hook_step(
                name,
                CleanUninstallState::Failed,
                Some(path),
                CleanUninstallMark::None,
                Some(error.to_string()),
            );
        }
        Ok(_) => {}
    }
    let decision = may_remove_cleanup_target(
        &path,
        kind,
        last_installation,
        registry_known,
        protected,
        platform,
    );
    if let CleanupTargetDecision::Skip(skip) = decision {
        return hook_step(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            decision_mark(CleanupTargetDecision::Skip(skip)),
            Some(format!("{skip:?}")),
        );
    }
    match fs::remove_file(&path) {
        Ok(()) => hook_step(
            name,
            CleanUninstallState::Removed,
            Some(path),
            CleanUninstallMark::None,
            None,
        ),
        Err(error) => hook_step(
            name,
            CleanUninstallState::Failed,
            Some(path),
            CleanUninstallMark::None,
            Some(error.to_string()),
        ),
    }
}

fn remove_hook_directory(
    name: &'static str,
    path: PathBuf,
    last_installation: bool,
    registry_known: bool,
    protected: &ProtectedJournals,
    platform: PlatformTag,
) -> CleanUninstallStepResult {
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return hook_step(
                name,
                CleanUninstallState::AlreadyAbsent,
                Some(path),
                CleanUninstallMark::None,
                None,
            );
        }
        Err(error) => {
            return hook_step(
                name,
                CleanUninstallState::Failed,
                Some(path),
                CleanUninstallMark::None,
                Some(error.to_string()),
            );
        }
        Ok(_) => {}
    }
    let decision = may_remove_cleanup_target(
        &path,
        CleanupTargetKind::Shared,
        last_installation,
        registry_known,
        protected,
        platform,
    );
    if let CleanupTargetDecision::Skip(skip) = decision {
        return hook_step(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            decision_mark(CleanupTargetDecision::Skip(skip)),
            Some(format!("{skip:?}")),
        );
    }
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => hook_step(
            name,
            CleanUninstallState::AlreadyAbsent,
            Some(path),
            CleanUninstallMark::None,
            None,
        ),
        Err(error) => hook_step(
            name,
            CleanUninstallState::Failed,
            Some(path),
            CleanUninstallMark::None,
            Some(error.to_string()),
        ),
        Ok(metadata) if metadata.file_type().is_symlink() => hook_step(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            CleanUninstallMark::Foreign,
            Some("Foreign".into()),
        ),
        Ok(metadata) if !metadata.is_dir() => hook_step(
            name,
            CleanUninstallState::Preserved,
            Some(path),
            CleanUninstallMark::Foreign,
            Some("Foreign".into()),
        ),
        Ok(_) => match fs::remove_dir_all(&path) {
            Ok(()) => hook_step(
                name,
                CleanUninstallState::Removed,
                Some(path),
                CleanUninstallMark::None,
                None,
            ),
            Err(error) => hook_step(
                name,
                CleanUninstallState::Failed,
                Some(path),
                CleanUninstallMark::None,
                Some(error.to_string()),
            ),
        },
    }
}

fn no_binding_hook_results(home: &Path) -> Vec<CleanUninstallStepResult> {
    let mut results = vec![
        ("task", None),
        ("task-xml", None),
        ("after-update-receipt", None),
        ("config", Some(config_path(home))),
        ("resume-script", None),
    ]
    .into_iter()
    .map(|(name, path)| {
        hook_step(
            name,
            CleanUninstallState::Preserved,
            path,
            CleanUninstallMark::Foreign,
            Some("NoAdoptedBinding".into()),
        )
    })
    .collect::<Vec<_>>();
    if let Some(paths) = journal_app_paths() {
        results.extend(paths.into_iter().enumerate().map(|(index, path)| {
            hook_step(
                [
                    "journal-app-prefs",
                    "journal-app-icon",
                    "journal-app-webview",
                    "journal-app-prefs-temp",
                ][index],
                CleanUninstallState::Preserved,
                Some(path),
                CleanUninstallMark::Foreign,
                Some("NoAdoptedBinding".into()),
            )
        }));
    } else {
        results.extend(
            [
                "journal-app-prefs",
                "journal-app-icon",
                "journal-app-webview",
                "journal-app-prefs-temp",
            ]
            .into_iter()
            .map(|name| {
                hook_step(
                    name,
                    CleanUninstallState::Preserved,
                    None,
                    CleanUninstallMark::NoOwnedPath,
                    Some("NoAdoptedBinding".into()),
                )
            }),
        );
    }
    results.extend(
        account_recognition_dirs()
            .unwrap_or_default()
            .into_iter()
            .map(|path| {
                hook_step(
                    RECOGNITION_STEP,
                    CleanUninstallState::Preserved,
                    Some(path),
                    CleanUninstallMark::Foreign,
                    Some("NoAdoptedBinding".into()),
                )
            }),
    );
    results
}

fn print_uninstall_report(
    journal: Option<&Path>,
    status: &str,
    results: &[CleanUninstallStepResult],
) {
    if let Some(journal) = journal {
        eprintln!("journal: {}", journal.display());
    }
    eprintln!("before-uninstall: {status}");
    for result in results {
        let path = result.path.as_deref().map_or_else(
            || "<no owned path>".to_owned(),
            |path| path.display().to_string(),
        );
        let reason = match &result.reason {
            Some(reason) if result.state == CleanUninstallState::Failed => format!(": {reason}"),
            _ => String::new(),
        };
        eprintln!(
            "{}: {} [{}] {path}{reason}",
            result.name,
            result.state.as_str(),
            result.mark.as_str(),
        );
    }
}

fn before_uninstall_deadline() -> Result<Instant, String> {
    let Some(value) = std::env::var_os("SOLSTONE_BEFORE_UNINSTALL_DEADLINE_UNIX_MS") else {
        return Ok(Instant::now() + BEFORE_UNINSTALL_FALLBACK_TIMEOUT);
    };
    let unix_millis = value
        .to_str()
        .ok_or("before-uninstall deadline is not Unicode")?
        .parse::<u64>()
        .map_err(|_| "before-uninstall deadline is invalid")?;
    let wall_deadline = std::time::UNIX_EPOCH
        .checked_add(Duration::from_millis(unix_millis))
        .ok_or("before-uninstall deadline is out of range")?;
    let remaining = wall_deadline
        .duration_since(std::time::SystemTime::now())
        .unwrap_or_default();
    Instant::now().checked_add(remaining).ok_or_else(|| {
        crate::host_text(
            "journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range",
        )
    })
}

fn hook_cleanup_inventory(
    ctx: &ServiceContext,
    home: &Path,
    include_config: bool,
) -> Vec<(&'static str, Option<PathBuf>)> {
    let (task_xml, after_update) = saved_task_artifact_paths(ctx)
        .map(|(task_xml, receipt)| (Some(task_xml), Some(receipt)))
        .unwrap_or((None, None));
    let resume =
        sign_in_resume::cleanup_script_path(&ctx.owner.path(), &ctx.guard.id.as_hex()).ok();
    let mut steps = vec![
        ("task-xml", task_xml),
        ("after-update-receipt", after_update),
        ("resume-script", resume),
    ];
    if include_config {
        steps.push(("config", Some(config_path(home))));
    }
    if let Some(paths) = journal_app_paths() {
        steps.extend([
            ("journal-app-prefs", Some(paths[0].clone())),
            ("journal-app-icon", Some(paths[1].clone())),
            ("journal-app-webview", Some(paths[2].clone())),
            ("journal-app-prefs-temp", Some(paths[3].clone())),
        ]);
    } else {
        steps.extend([
            ("journal-app-prefs", None),
            ("journal-app-icon", None),
            ("journal-app-webview", None),
            ("journal-app-prefs-temp", None),
        ]);
    }
    // Only the full uninstall removes these, as it alone removes the config:
    // `service uninstall` is also a step of moving a journal.
    if include_config {
        steps.extend(
            account_recognition_dirs()
                .unwrap_or_default()
                .into_iter()
                .map(|path| (RECOGNITION_STEP, Some(path))),
        );
    }
    steps
}

#[allow(clippy::too_many_arguments)] // The failed step plus the inventory inputs that name the steps it skips.
fn stop_after_failed_cleanup_step(
    journal: Option<&Path>,
    mut results: Vec<CleanUninstallStepResult>,
    name: &'static str,
    path: Option<PathBuf>,
    reason: impl std::fmt::Display,
    ctx: &ServiceContext,
    home: &Path,
    include_config: bool,
) -> ExitCode {
    results.push(hook_step(
        name,
        CleanUninstallState::Failed,
        path,
        CleanUninstallMark::None,
        Some(reason.to_string()),
    ));
    let steps = hook_cleanup_inventory(ctx, home, include_config);
    let skip_from = if name == "task" {
        0
    } else {
        steps
            .iter()
            .position(|(step_name, _)| *step_name == name)
            .map_or(steps.len(), |index| index + 1)
    };
    results.extend(steps.into_iter().skip(skip_from).map(|(name, path)| {
        hook_step(
            name,
            CleanUninstallState::Skipped,
            path,
            CleanUninstallMark::NotRun,
            Some("NotRun".into()),
        )
    }));
    print_uninstall_report(journal, "failed", &results);
    ExitCode::from(1)
}

/// An uninstall that failed after its task was removed is run again with the task
/// already gone. Only a journal known to be down needs no stop then.
fn already_stopped(task_present: bool, journal: SupervisorLiveness) -> bool {
    !task_present && journal == SupervisorLiveness::Down
}

/// The program is gone once this hook returns, so nothing can try again later.
/// Every folder gets a turn, and one that won't go (a scanner can hold a new
/// file for a moment) is tried again until the hook's deadline.
fn remove_recognition_dirs(
    dirs: std::io::Result<Vec<PathBuf>>,
    deadline: Instant,
    remove: &mut dyn FnMut(PathBuf) -> CleanUninstallStepResult,
) -> Vec<CleanUninstallStepResult> {
    const RETRY_PAUSE: Duration = Duration::from_millis(250);
    let dirs = match dirs {
        Ok(dirs) => dirs,
        Err(error) => {
            return vec![hook_step(
                RECOGNITION_STEP,
                CleanUninstallState::Failed,
                None,
                CleanUninstallMark::None,
                Some(error.to_string()),
            )];
        }
    };
    let mut results: Vec<_> = dirs.into_iter().map(&mut *remove).collect();
    while any_failed(&results) && Instant::now() + RETRY_PAUSE < deadline {
        std::thread::sleep(RETRY_PAUSE);
        for result in &mut results {
            if result.state == CleanUninstallState::Failed
                && let Some(path) = result.path.clone()
            {
                *result = remove(path);
            }
        }
    }
    results
}

fn any_failed(results: &[CleanUninstallStepResult]) -> bool {
    results
        .iter()
        .any(|result| result.state == CleanUninstallState::Failed)
}

fn remove_app_paths(
    results: &mut Vec<CleanUninstallStepResult>,
    last_installation: bool,
    registry_known: bool,
    protected: &ProtectedJournals,
    platform: PlatformTag,
) {
    let Some(paths) = journal_app_paths() else {
        results.extend(
            [
                "journal-app-prefs",
                "journal-app-icon",
                "journal-app-webview",
                "journal-app-prefs-temp",
            ]
            .into_iter()
            .map(|name| {
                hook_step(
                    name,
                    CleanUninstallState::Preserved,
                    None,
                    CleanUninstallMark::NoOwnedPath,
                    Some("NoOwnedPath".into()),
                )
            }),
        );
        return;
    };
    for (index, (name, path)) in [
        ("journal-app-prefs", paths[0].clone()),
        ("journal-app-icon", paths[1].clone()),
        ("journal-app-webview", paths[2].clone()),
        ("journal-app-prefs-temp", paths[3].clone()),
    ]
    .into_iter()
    .enumerate()
    {
        let result = if index == 2 {
            remove_hook_directory(
                name,
                path,
                last_installation,
                registry_known,
                protected,
                platform,
            )
        } else {
            remove_hook_file(
                name,
                path,
                CleanupTargetKind::Shared,
                last_installation,
                registry_known,
                protected,
                platform,
            )
        };
        let failed = result.state == CleanUninstallState::Failed;
        results.push(result);
        if failed {
            for (name, path) in [
                ("journal-app-prefs", Some(paths[0].clone())),
                ("journal-app-icon", Some(paths[1].clone())),
                ("journal-app-webview", Some(paths[2].clone())),
                ("journal-app-prefs-temp", Some(paths[3].clone())),
            ]
            .into_iter()
            .skip(index + 1)
            {
                results.push(hook_step(
                    name,
                    CleanUninstallState::Skipped,
                    path,
                    CleanUninstallMark::NotRun,
                    Some("NotRun".into()),
                ));
            }
            return;
        }
    }
}

fn run_install_action(
    port: Option<String>,
    supplied: Option<ServiceInstallationGuardArguments>,
    initial_start_at_sign_in: Option<InitialStartAtSignIn>,
) -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    if let Err(error) = solstone_core_setup::refuse_journal_in_program_folder(
        &ctx.journal,
        &ctx.public_solstone_exe,
    ) {
        eprintln!("{error}");
        return ExitCode::from(1);
    }
    if let Some(supplied) = supplied {
        let environment = BTreeMap::from([
            (
                "SOLSTONE_INSTALLATION_NAMESPACE".to_owned(),
                supplied.namespace,
            ),
            ("SOLSTONE_INSTALLATION_ID".to_owned(), supplied.id),
            (
                "SOLSTONE_INSTALLATION_GENERATION".to_owned(),
                supplied.generation,
            ),
            (
                "SOLSTONE_INSTALLATION_JOURNAL_TOKEN".to_owned(),
                supplied.journal_token,
            ),
        ]);
        if parse_service_guard_environment(&environment)
            .ok()
            .flatten()
            .as_ref()
            != Some(&ctx.guard)
        {
            eprintln!(
                "{}",
                crate::host_text(
                    "journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding"
                )
            );
            return ExitCode::from(1);
        }
    }
    // `parse_service_port` accepts integer text without imposing a machine
    // range, so a value that got this far can still be out of range for a port.
    // It used to exit 1 with nothing on stderr, which is the same silence
    // `service install <port>` used to have: the owner sees a failed command
    // and no reason. The refusal is the locked one for an invalid `--port`
    // value, so this adds no new owner-facing string.
    let port = match port.as_deref().map(|text| (text, text.parse::<u16>())) {
        Some((_, Ok(port))) => Some(port),
        Some((text, Err(_))) => {
            eprintln!(
                "{}",
                crate::host_display(
                    "journal.cli.host.windows.service.error.invalid.port",
                    [(
                        "port",
                        &(solstone_core_system_health::sanitize_str_for_terminal_bounded(text))
                    )]
                )
            );
            return ExitCode::from(1);
        }
        None => None,
    };
    match install_task_detailed(&ctx, port, initial_start_at_sign_in) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => error.exit_code(),
    }
}

fn restore_old_run_intent(ctx: &ServiceContext, was_running: bool, was_enabled: bool) {
    if was_running && was_enabled && !restore_enabled_after_failed_stop(ctx) {
        let _ = prepare_sign_in_resume(ctx);
        log::error!("could not restore the previous service registration after a failed switch");
    }
}

/// Admit moving an adopted installation's journal away from `leaving`.
///
/// Nothing in the folder being left decides whether it may be left: a folder
/// that cannot be read, or is gone, is when an owner most needs to move. Its
/// setup manifest only vouches for an installation that has no record yet,
/// and this one was just loaded.
fn admit_journal_move(
    home: &Path,
    owner: OwnerBase,
    root_token: RootToken,
    binding: &InstallationBinding,
    leaving: JournalToken,
) -> Result<SetupAdmission, IdentityError> {
    admit_journal_relocation(
        SetupAdmissionRequest {
            owner,
            root_token,
            journal_token: leaving,
            journal_is_explicit: false,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: gather_artifact_evidence(home, &binding.namespace),
        },
        &|_| Ok(()),
    )
}

/// Whether `config.toml` names `journal`. A file that is missing, unreadable or
/// names no folder does not.
fn config_names(path: &Path, journal: &JournalToken) -> bool {
    read_cleanup_journal(path)
        .ok()
        .flatten()
        .and_then(|named| journal_token_from_path(&named).ok())
        .is_some_and(|named| named == *journal)
}

/// Coherently switch the Windows installation binding, saved `config.toml`,
/// Task Scheduler registration, and saved task XML profile to `target_raw`,
/// leaving the previous journal folder untouched and preserving
/// `starts_at_sign_in` and port intent.
fn run_switch_action(target_raw: String) -> ExitCode {
    let target_input = PathBuf::from(&target_raw);
    if !target_input.is_dir() {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.switch.folder.missing",
        ));
    }
    let home = match discover_binary_home() {
        Ok(home) => home,
        Err(error) => return task_error(format!("service home: {error:?}")),
    };
    let owner = match owner_base() {
        Ok(owner) => owner,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.locate.owner.base",
                [("error", &error)],
            ));
        }
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.inspect.current.executable",
                [("error", &error)],
            ));
        }
    };
    let exe_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let public_solstone_exe = exe_dir.join("solstone.exe");
    if !public_solstone_exe.is_file() {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable",
        ));
    }
    if let Err(error) =
        solstone_core_setup::refuse_journal_in_program_folder(&target_input, &public_solstone_exe)
    {
        return task_error(error);
    }
    let Some(root) = resolve_identity_root_from_executable_dir(exe_dir) else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory",
        ));
    };
    let root_token = match root_token_from_path(&root) {
        Ok(token) => token,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.resolve.root.token",
                [("error", &error)],
            ));
        }
    };
    let old_binding = match load_installation_binding(&owner, &root_token) {
        Ok(binding) => binding,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.load.installation.binding",
                [("error", &error)],
            ));
        }
    };
    let target_token = match journal_token_from_path(&target_input) {
        Ok(token) => token,
        Err(error) => return task_error(error),
    };
    let target_canonical = target_token.to_path_buf();
    let Some(target_str) = target_canonical.to_str() else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.journal.path.contains.invalid.text",
        ));
    };
    let sid = match solstone_core_callosum::windows::sid::current_user_sid() {
        Ok(sid) => sid,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.retrieve.user.sid",
                [("error", &error)],
            ));
        }
    };
    let old_journal = old_binding.journal_token.to_path_buf();
    let mut old_ctx = context_from_binding(
        owner.clone(),
        old_journal.clone(),
        sid.clone(),
        &old_binding,
        public_solstone_exe.clone(),
        task_scheduler::ControlSession::default(),
    );
    if target_token == old_binding.journal_token {
        // Choosing the saved folder again also repairs a switch that could not
        // be finished or undone: the other two records are brought to it.
        let before = match inspect_task(&old_ctx, Instant::now() + STOP_TIMEOUT) {
            Ok(snapshot) => snapshot,
            Err(code) => return code,
        };
        let registered = if before.present {
            match validate_task_for_install(&old_ctx, &before) {
                Ok((_, elsewhere)) => !elsewhere,
                Err(code) => return code,
            }
        } else {
            false
        };
        if !config_names(&config_path(&home), &target_token)
            && let Err(error) = write_user_config(&config_path(&home), target_str)
        {
            return task_error(error);
        }
        if !registered && let Err(code) = install_task(&old_ctx, None, None) {
            return code;
        }
        if let Err(code) = clear_update_intent(&old_ctx) {
            return code;
        }
        if let Err(code) = start_task(&old_ctx) {
            return code;
        }
        return ExitCode::SUCCESS;
    }

    // Asked before anything is stopped: a folder Windows won't let this account
    // save in cannot hold the journal, and the running one stays as it is.
    if !directory_access::writable(&target_canonical) {
        return task_error(crate::host_display(
            "journal.cli.host.windows.service.switch.folder.unwritable",
            [
                ("path", &target_canonical.display()),
                ("current", &old_journal.display()),
            ],
        ));
    }

    let cfg_path = config_path(&home);
    let prev_config = match snapshot_user_config(&cfg_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.switch.config.unreadable",
                [("error", &error)],
            ));
        }
    };
    let before = match inspect_task(&old_ctx, Instant::now() + STOP_TIMEOUT) {
        Ok(snapshot) => snapshot,
        Err(code) => return code,
    };
    let before_def = if before.present {
        // An idle task this installation left on another folder is the remains
        // of a switch that could not be undone, and this one settles it.
        match validate_task_for_install(&old_ctx, &before) {
            Ok((definition, _)) => Some(definition),
            Err(code) => return code,
        }
    } else {
        None
    };
    let was_running = !before.instances.is_empty();
    let was_enabled = before_def
        .as_ref()
        .is_some_and(|def| registered_run_intent(&old_ctx, def, was_running));
    if was_running && let Err(code) = stop_task(&old_ctx, true) {
        restore_old_run_intent(&old_ctx, was_running, was_enabled);
        return code;
    }

    let prev_token = old_binding.journal_token.clone();
    let mut admission = match admit_journal_move(
        &home,
        owner.clone(),
        root_token.clone(),
        &old_binding,
        prev_token.clone(),
    ) {
        Ok(admission) => admission,
        Err(error) => {
            restore_old_run_intent(&old_ctx, was_running, was_enabled);
            return task_error(error);
        }
    };
    // Stop may have taken minutes. Check the binding under admission and
    // prepare the exact config pair before publishing either change.
    let same_binding = admission.binding() == &old_binding;
    let prepared = snapshot_user_config(&cfg_path)
        .map_err(switch_back::config_error)
        .and_then(|before| {
            let switched = switch_back::prepare_switch(
                same_binding,
                prev_config.as_deref(),
                before.as_deref(),
                target_str,
            )?;
            Ok((before, switched))
        });
    let (config_before, config_switched) = match prepared {
        Ok(pair) => pair,
        Err(code) => {
            drop(admission);
            if same_binding {
                restore_old_run_intent(&old_ctx, was_running, was_enabled);
            }
            return code;
        }
    };
    if let Err(error) = admission.retarget_journal(target_token.clone()) {
        drop(admission);
        restore_old_run_intent(&old_ctx, was_running, was_enabled);
        return task_error(error);
    }
    let mut switch = switch_back::FolderSwitch {
        target: context_from_binding(
            owner,
            target_canonical,
            sid,
            admission.binding(),
            public_solstone_exe,
            std::mem::take(&mut old_ctx.scheduler),
        ),
        previous: old_ctx,
        previous_binding: old_binding,
        target_token,
        root_token,
        home,
        config_path: cfg_path,
        config_before,
        config_switched,
        task_before: before_def.map(|definition| definition.working_directory),
        registered: false,
        restart_previous: was_enabled,
    };
    if let Err(error) = restore_user_config(&switch.config_path, Some(&switch.config_switched)) {
        let rollback = admission.retarget_journal(prev_token);
        drop(admission);
        return switch.config_failed(error, rollback, was_running);
    }

    // Hold the admission across registration, then release it before start.
    // A failed registration may still have landed. Undo by readback in either case.
    switch.registered = install_task_detailed(&switch.target, None, None).is_ok();
    drop(admission);
    if switch.registered
        && clear_update_intent(&switch.target)
            .and_then(|()| start_task(&switch.target))
            .is_ok()
    {
        return ExitCode::SUCCESS;
    }
    switch.undo()
}

fn task_error_with_code(error: impl std::fmt::Display, code: ExitCode) -> ExitCode {
    let _ = task_error(error);
    code
}

fn run_uninstall_action() -> ExitCode {
    let (home, owner, root_token, preflight) = match clean_hook_preflight() {
        Ok(value) => value,
        Err(code) => return code,
    };
    if preflight.state == CleanUninstallPreflightState::AlreadyComplete {
        print_uninstall_report(preflight.journal_path.as_deref(), "already complete", &[]);
        return ExitCode::SUCCESS;
    }
    if preflight.state == CleanUninstallPreflightState::NoBinding || preflight.root_record.is_none()
    {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity",
        ));
    }
    let Some(journal) = preflight.journal_path.as_deref() else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.adopted.installation.has.no.journal.path",
        ));
    };
    let ctx = match context_for_journal(journal.to_path_buf()) {
        Ok(ctx) => ctx,
        Err(error) => return task_error(error),
    };
    let session = match admitted_clean_session(&owner, &root_token, &ctx) {
        Ok(session) => session,
        Err(code) => return code,
    };
    let plan = session.plan().clone();
    let protected_journals = admitted_protected_journals(&preflight, &plan);
    let platform = owner.platform();
    let mut results = Vec::new();
    let mut session = Some(session);
    let mut present = true;
    let removed = remove_task_with_identity_released(
        &mut |hold| match hold {
            UninstallIdentityHold::Release => {
                session = None;
                Ok(())
            }
            UninstallIdentityHold::Reacquire => {
                let again = admitted_clean_session(&owner, &root_token, &ctx)
                    .map_err(|code| format!("ReadmissionFailed: {code:?}"))?;
                if again.plan() != &plan {
                    return Err("PlanChangedAfterTaskRemoval".into());
                }
                session = Some(again);
                Ok(())
            }
        },
        &mut || {
            let before =
                inspect_for_stop(&ctx).map_err(|code| format!("TaskStopFailed: {code:?}"))?;
            present = before.present;
            if already_stopped(present, supervisor_liveness(journal)) {
                return Ok(());
            }
            stop_from_snapshot(&ctx, &before, true)
                .map_err(|code| format!("TaskStopFailed: {code:?}"))
        },
        &mut || delete_task(&ctx).map_err(|code| format!("TaskDeleteFailed: {code:?}")),
    );
    if let Err((name, reason)) = removed {
        return stop_after_failed_cleanup_step(
            Some(journal),
            results,
            name,
            None,
            reason,
            &ctx,
            &home,
            false,
        );
    }
    results.push(hook_step(
        "task",
        if present {
            CleanUninstallState::Removed
        } else {
            CleanUninstallState::AlreadyAbsent
        },
        None,
        CleanUninstallMark::None,
        None,
    ));
    let (task_xml, after_update) = match saved_task_artifact_paths(&ctx) {
        Ok(paths) => paths,
        Err(code) => {
            return stop_after_failed_cleanup_step(
                Some(journal),
                results,
                "task-xml",
                None,
                format!("TaskArtifactPathsUnavailable: {code:?}"),
                &ctx,
                &home,
                false,
            );
        }
    };
    for (name, path) in [
        ("task-xml", task_xml),
        ("after-update-receipt", after_update),
    ] {
        let result = remove_hook_file(
            name,
            path,
            CleanupTargetKind::PerInstall,
            false,
            preflight.registry_known,
            &protected_journals,
            platform,
        );
        if result.state == CleanUninstallState::Failed {
            return stop_after_failed_cleanup_step(
                Some(journal),
                results,
                result.name,
                result.path,
                result.reason.unwrap_or_else(|| "CleanupFailed".into()),
                &ctx,
                &home,
                false,
            );
        }
        results.push(result);
    }
    let id = ctx.guard.id.as_hex();
    let resume_path = match sign_in_resume::cleanup_script_path(&ctx.owner.path(), &id) {
        Ok(path) => path,
        Err(error) => {
            return stop_after_failed_cleanup_step(
                Some(journal),
                results,
                "resume-script",
                None,
                error,
                &ctx,
                &home,
                false,
            );
        }
    };
    if let Err(error) = sign_in_resume::clear_run_value(&id) {
        return stop_after_failed_cleanup_step(
            Some(journal),
            results,
            "resume-script",
            Some(resume_path),
            format!("RunValueClearFailed: {error}"),
            &ctx,
            &home,
            false,
        );
    }
    let resume_result = remove_hook_file(
        "resume-script",
        resume_path,
        CleanupTargetKind::PerInstall,
        false,
        preflight.registry_known,
        &protected_journals,
        platform,
    );
    if resume_result.state == CleanUninstallState::Failed {
        return stop_after_failed_cleanup_step(
            Some(journal),
            results,
            resume_result.name,
            resume_result.path,
            resume_result
                .reason
                .unwrap_or_else(|| "CleanupFailed".into()),
            &ctx,
            &home,
            false,
        );
    }
    results.push(resume_result);
    remove_app_paths(
        &mut results,
        plan.remove_owner_config,
        preflight.registry_known,
        &protected_journals,
        platform,
    );
    let failed = results
        .iter()
        .any(|result| result.state == CleanUninstallState::Failed);
    print_uninstall_report(
        Some(journal),
        if failed { "failed" } else { "complete" },
        &results,
    );
    if failed {
        return ExitCode::from(1);
    }
    drop(session);
    ExitCode::SUCCESS
}

fn clear_update_intent(ctx: &ServiceContext) -> Result<(), ExitCode> {
    let directory = task_artifact_directory(&ctx.owner).ok_or_else(|| {
        task_error(crate::host_text(
            "journal.cli.host.windows.service.cannot.resolve.task.artifact.directory",
        ))
    })?;
    let path = directory.join(format!("{}.update-intent.json", ctx.guard.namespace));
    sign_in_resume::remove_or_gone(&path).map_err(|error| {
        task_error(crate::host_display(
            "journal.cli.host.windows.service.could.not.clear.prior.update.intent",
            [("error", &error)],
        ))
    })
}

fn run_start_action() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    if let Err(code) = clear_update_intent(&ctx) {
        return code;
    }
    match start_task(&ctx) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn run_stop_action() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    if let Err(code) = clear_update_intent(&ctx) {
        return code;
    }
    match public_stop(&ctx) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn run_stop_for_update_action() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    let deadline = Instant::now() + STOP_TIMEOUT;
    let snapshot = match inspect_task(&ctx, deadline) {
        Ok(s) => s,
        Err(code) => return code,
    };
    if !snapshot.present {
        return ExitCode::SUCCESS;
    }
    if snapshot.instances.len() > 1 {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.cannot.identify.one.running.service.task",
        ));
    }
    let Some(artifact_dir) = task_artifact_directory(&ctx.owner) else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.cannot.resolve.task.artifact.directory",
        ));
    };
    let intent_path = artifact_dir.join(format!("{}.update-intent.json", ctx.guard.namespace));
    let saved_intent = match fs::read(&intent_path) {
        Ok(bytes) => match parse_windows_update_intent(&bytes) {
            Some(intent) => Some(intent),
            None => {
                return task_error(crate::host_text(
                    "journal.cli.host.windows.service.update.intent.record.is.invalid",
                ));
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.read.update.intent.record",
                [("error", &error)],
            ));
        }
    };
    let definition = match validate_task(&ctx, &snapshot) {
        Ok(definition) => definition,
        Err(code) => return code,
    };
    let was_running = !snapshot.instances.is_empty();
    let intent = saved_intent.unwrap_or(OwnerRunIntent {
        was_running,
        was_enabled: registered_run_intent(&ctx, &definition, was_running),
    });

    // Publish the recovery record before disabling or stopping anything. A
    // retry after an interrupted stop must retain the original owner intent.
    if saved_intent.is_none() {
        let temp_path = artifact_dir.join(format!("{}.update-intent.tmp", ctx.guard.namespace));
        let publish = || -> std::io::Result<()> {
            use std::io::Write;
            fs::create_dir_all(&artifact_dir)?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&temp_path)?;
            file.write_all(&windows_update_intent_bytes(intent))?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp_path, &intent_path)
        };
        if let Err(error) = publish() {
            let _ = fs::remove_file(&temp_path);
            return task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.write.update.intent.record",
                [("error", &error)],
            ));
        }
    }

    match stop_from_snapshot(
        &ctx,
        &snapshot,
        windows_update_quiesce().disable_before_stop,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => {
            if windows_update_stop_failure_restore(intent.was_enabled).enable_without_start
                && !restore_enabled_after_failed_stop(&ctx)
            {
                log::error!(
                    "could not restore the service registration after a failed update stop; saved intent remains"
                );
            }
            code
        }
    }
}

/// A stop or update that failed after the task was disabled leaves the journal
/// under a registration that will never start it again, so the registration
/// is enabled again. Best effort, returning whether it held: the failure that
/// called for it is what is reported.
fn restore_enabled_after_failed_stop(ctx: &ServiceContext) -> bool {
    let restore_deadline = Instant::now() + STOP_TIMEOUT;
    inspect_task(ctx, restore_deadline)
        .and_then(|after| {
            if after.present {
                // Do not enable a different journal that replaced this one.
                validate_task(ctx, &after)?;
                set_task_enabled(ctx, &after, true, restore_deadline)?;
            }
            Ok(())
        })
        .is_ok()
}

fn run_restart_action(if_installed: bool) -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    if let Err(code) = clear_update_intent(&ctx) {
        return code;
    }
    let installed = match inspect_task(&ctx, Instant::now() + STOP_TIMEOUT) {
        Ok(snapshot) => snapshot.present,
        Err(code) => return code,
    };
    if !installed {
        if if_installed {
            return ExitCode::SUCCESS;
        } else {
            eprintln!(
                "{}",
                crate::host_text("journal.cli.host.windows.service.service.task.is.not.installed")
            );
            return ExitCode::from(1);
        }
    }
    if let Err(code) = stop_task(&ctx, true) {
        // A restart wants the journal running. A stop that failed after it
        // disabled the task (a resident still in its first launch never
        // acknowledges one) would leave it running under a task that never
        // starts it again.
        if !restore_enabled_after_failed_stop(&ctx) {
            log::error!("could not restore the service registration after a failed restart");
        }
        return code;
    }
    match start_task(&ctx) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

/// A public stop comes back at the owner's next sign-in only when the
/// registration starts at sign-in; otherwise it holds until the owner starts
/// the journal again. An absent task is armed as before: the stop that
/// follows refuses it, and the resume script removes itself when it finds no
/// task.
fn prepare_sign_in_resume(ctx: &ServiceContext) -> Result<(), ExitCode> {
    let before = inspect_task(ctx, Instant::now() + STOP_TIMEOUT)?;
    set_sign_in_resume(
        ctx,
        !before.present || validate_task(ctx, &before)?.starts_at_sign_in,
    )
}

fn set_sign_in_resume(ctx: &ServiceContext, starts_at_sign_in: bool) -> Result<(), ExitCode> {
    if !starts_at_sign_in {
        return sign_in_resume::clear(&ctx.owner.path(), &ctx.guard.id.as_hex())
            .map_err(task_error);
    }
    sign_in_resume::arm(&ctx.owner.path(), &ctx.guard.id.as_hex(), &ctx.task_path)
        .map_err(task_error)
}

fn run_up() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    if let Err(code) = clear_update_intent(&ctx) {
        return code;
    }
    let before = match inspect_task(&ctx, Instant::now() + STOP_TIMEOUT) {
        Ok(snapshot) => snapshot,
        Err(code) => return code,
    };
    if before.present {
        if let Err(code) = validate_task(&ctx, &before) {
            return code;
        }
    } else if let Err(code) = install_task(&ctx, None, None) {
        return code;
    }
    match start_task(&ctx) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn run_status() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    let snapshot = match inspect_task(&ctx, Instant::now() + STOP_TIMEOUT) {
        Ok(snapshot) => snapshot,
        Err(code) => return code,
    };
    if !snapshot.present {
        println!(
            "{}",
            crate::host_text(
                "journal.cli.host.windows.service.background.service.is.not.installed"
            )
        );
        return ExitCode::from(3);
    }
    let definition = match validate_task(&ctx, &snapshot) {
        Ok(definition) => definition,
        Err(code) => return code,
    };
    let ready = solstone_core_system::lifecycle::readiness_is_valid(&ctx.journal);
    println!(
        "{}",
        crate::host_display(
            "journal.cli.host.windows.service.task",
            [("task", &ctx.task_path)]
        )
    );
    println!(
        "{}",
        if ready {
            crate::host_text("journal.cli.host.windows.service.supervisor.readiness.ready")
        } else {
            crate::host_text("journal.cli.host.windows.service.supervisor.readiness.not.ready")
        }
    );
    if !definition.enabled {
        println!(
            "{}",
            if definition.starts_at_sign_in {
                crate::host_text(
                    "journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you",
                )
            } else {
                crate::host_text(
                    "journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you",
                )
            }
        );
    }
    ExitCode::SUCCESS
}

const APP_STATUS_SCHEMA: &str = "solstone-journal-app-status-v1";

/// One JSON line for the Windows journal app to poll. It exits 0 with
/// `"journal": null` when this installation has not been set up yet, so the
/// app can tell that apart from a failure, which exits nonzero with the
/// reason on stderr. One inspect, so one Task Scheduler worker.
fn run_app_status() -> ExitCode {
    match app_binding() {
        Ok(AppBinding::NotSetUp { journal }) => {
            println!(
                "{}",
                serde_json::json!({
                    "schema": APP_STATUS_SCHEMA,
                    "journal": journal.as_deref().and_then(Path::to_str),
                    "installed": false,
                    "wants_running": false,
                    "running": false,
                    "ready": false,
                    "starts_at_sign_in": false,
                    "port": null,
                    "other_account_journal": solstone_core_local_endpoint::other_account_journal_running(),
                })
            );
            return ExitCode::SUCCESS;
        }
        Ok(AppBinding::Adopted) => {}
        Err(code) => return code,
    }
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    let snapshot = match inspect_task(&ctx, Instant::now() + STOP_TIMEOUT) {
        Ok(snapshot) => snapshot,
        Err(code) => return code,
    };
    let definition = if snapshot.present {
        match validate_task(&ctx, &snapshot) {
            Ok(definition) => Some(definition),
            Err(code) => return code,
        }
    } else {
        None
    };
    let Some(journal) = ctx.journal.to_str() else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.journal.path.contains.invalid.text",
        ));
    };
    println!(
        "{}",
        serde_json::json!({
            "schema": APP_STATUS_SCHEMA,
            "journal": journal,
            "installed": definition.is_some(),
            "wants_running": definition.as_ref().is_some_and(|definition| definition.enabled),
            "running": !snapshot.instances.is_empty(),
            "ready": solstone_core_system::lifecycle::readiness_is_valid(&ctx.journal),
            "starts_at_sign_in": definition
                .as_ref()
                .is_some_and(|definition| definition.starts_at_sign_in),
            "port": definition.as_ref().map(|definition| definition.action.port),
            "other_account_journal": solstone_core_local_endpoint::other_account_journal_running(),
        })
    );
    ExitCode::SUCCESS
}

/// Set whether signing in starts the journal, from the Windows journal app.
fn run_sign_in(on: bool) -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    match set_sign_in(&ctx, on) {
        Ok(()) => {
            println!("{}", serde_json::json!({ "starts_at_sign_in": on }));
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

/// Flip both triggers without touching a running journal or the owner's run
/// intent, then keep the sign-in resume consistent with the switch: a journal
/// the owner stopped comes back at the next sign-in only while the switch is
/// on, as it would have had it been on when the owner stopped it.
fn set_sign_in(ctx: &ServiceContext, on: bool) -> Result<(), ExitCode> {
    let deadline = Instant::now() + STOP_TIMEOUT;
    let before = inspect_task(ctx, deadline)?;
    let registered = validate_task(ctx, &before)?;
    let enabled = if registered.starts_at_sign_in == on {
        registered.enabled
    } else {
        // Rendered from the registration itself, so only the switch differs.
        // A legacy registration (always on) is moved to the current profile
        // the first time it is switched off, as an install would move it.
        let xml = render_windows_task_xml(&WindowsTaskInput {
            principal_sid: &registered.principal_sid,
            command: &registered.command,
            action: &registered.action,
            working_directory: &registered.working_directory,
            enabled: registered.enabled,
            starts_at_sign_in: on,
        })
        .map_err(task_error)?;
        let after = task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::SetSignIn {
                before: &before,
                on,
                xml: &xml,
            },
            deadline,
        )
        .map_err(task_error)?;
        let changed = validate_task(ctx, &after)?;
        if changed.starts_at_sign_in != on
            || changed.enabled != registered.enabled
            || changed.action != registered.action
            || changed.principal_sid != registered.principal_sid
            || changed.command != registered.command
            || changed.working_directory != registered.working_directory
            || !same_task_security(&before, &after)
        {
            return Err(task_error(crate::host_text(
                "journal.cli.host.windows.service.service.task.changed.while.recording.its.state",
            )));
        }
        changed.enabled
    };
    if !on {
        sign_in_resume::clear(&ctx.owner.path(), &ctx.guard.id.as_hex()).map_err(task_error)
    } else if !enabled {
        sign_in_resume::arm(&ctx.owner.path(), &ctx.guard.id.as_hex(), &ctx.task_path)
            .map_err(task_error)
    } else {
        Ok(())
    }
}

/// This gives itself 30 seconds. Velopack waits 60, which leaves time to retire
/// the installation when a folder is held for all of them. Velopack stops every
/// process under the install root just before this hook, and again after it,
/// before it deletes the program. So there is no service to stop here: this
/// removes the recovery trigger before the files it points at disappear.
fn run_before_uninstall() -> ExitCode {
    let (home, owner, root_token, preflight) = match clean_hook_preflight() {
        Ok(value) => value,
        Err(code) => return code,
    };
    let journal = preflight.journal_path.clone();
    match preflight.state {
        CleanUninstallPreflightState::AlreadyComplete => {
            print_uninstall_report(journal.as_deref(), "already complete", &[]);
            return ExitCode::SUCCESS;
        }
        CleanUninstallPreflightState::NoBinding => {
            let results = no_binding_hook_results(&home);
            print_uninstall_report(journal.as_deref(), "NoAdoptedBinding", &results);
            return ExitCode::SUCCESS;
        }
        CleanUninstallPreflightState::Proceed => {}
    }
    if preflight.root_record.is_none() {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.installation.identity.census.is.unreadable",
        ));
    }
    let Some(journal_path) = journal.as_deref() else {
        return task_error(crate::host_text(
            "journal.cli.host.windows.service.adopted.installation.has.no.journal.path",
        ));
    };
    let ctx = match context_for_journal(journal_path.to_path_buf()) {
        Ok(ctx) => ctx,
        Err(error) => return task_error(error),
    };
    let session = match admitted_clean_session(&owner, &root_token, &ctx) {
        Ok(session) => session,
        Err(code) => return code,
    };
    let plan = session.plan().clone();
    let protected_journals = admitted_protected_journals(&preflight, &plan);
    let deadline = match before_uninstall_deadline() {
        Ok(deadline) => deadline,
        Err(error) => {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                Vec::new(),
                "task",
                None,
                error,
                &ctx,
                &home,
                true,
            );
        }
    };
    if Instant::now() >= deadline {
        return stop_after_failed_cleanup_step(
            journal.as_deref(),
            Vec::new(),
            "task",
            None,
            "DeadlineElapsed",
            &ctx,
            &home,
            true,
        );
    }
    let mut results = Vec::new();
    let before = match inspect_task(&ctx, deadline) {
        Ok(before) => before,
        Err(code) => {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                "task",
                None,
                format!("TaskInspectFailed: {code:?}"),
                &ctx,
                &home,
                true,
            );
        }
    };
    if before.present {
        if let Err(code) = validate_task(&ctx, &before) {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                "task",
                None,
                format!("TaskGuardMismatch: {code:?}"),
                &ctx,
                &home,
                true,
            );
        }
        let after = match task_scheduler::execute_until(
            &ctx.scheduler,
            &ctx.sid,
            &ctx.guard.id.as_hex(),
            Operation::DeleteBeforeUninstall { before: &before },
            deadline,
        ) {
            Ok(after) => after,
            Err(error) => {
                return stop_after_failed_cleanup_step(
                    journal.as_deref(),
                    results,
                    "task",
                    None,
                    error,
                    &ctx,
                    &home,
                    true,
                );
            }
        };
        if after.present {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                "task",
                None,
                "TaskRemainedRegistered",
                &ctx,
                &home,
                true,
            );
        }
        results.push(hook_step(
            "task",
            CleanUninstallState::Removed,
            None,
            CleanUninstallMark::None,
            None,
        ));
    } else {
        results.push(hook_step(
            "task",
            CleanUninstallState::AlreadyAbsent,
            None,
            CleanUninstallMark::None,
            None,
        ));
    }

    let (task_xml, after_update) = match saved_task_artifact_paths(&ctx) {
        Ok(paths) => paths,
        Err(code) => {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                "task-xml",
                None,
                format!("TaskArtifactPathsUnavailable: {code:?}"),
                &ctx,
                &home,
                true,
            );
        }
    };
    for (name, path) in [
        ("task-xml", task_xml),
        ("after-update-receipt", after_update),
    ] {
        let result = remove_hook_file(
            name,
            path,
            CleanupTargetKind::PerInstall,
            false,
            preflight.registry_known,
            &protected_journals,
            owner.platform(),
        );
        if result.state == CleanUninstallState::Failed {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                result.name,
                result.path,
                result.reason.unwrap_or_else(|| "CleanupFailed".into()),
                &ctx,
                &home,
                true,
            );
        }
        results.push(result);
    }
    let id = ctx.guard.id.as_hex();
    let resume_path = match sign_in_resume::cleanup_script_path(&ctx.owner.path(), &id) {
        Ok(path) => path,
        Err(error) => {
            return stop_after_failed_cleanup_step(
                journal.as_deref(),
                results,
                "resume-script",
                None,
                error,
                &ctx,
                &home,
                true,
            );
        }
    };
    if let Err(error) = sign_in_resume::clear_run_value(&id) {
        return stop_after_failed_cleanup_step(
            journal.as_deref(),
            results,
            "resume-script",
            Some(resume_path),
            format!("RunValueClearFailed: {error}"),
            &ctx,
            &home,
            true,
        );
    }
    let resume_result = remove_hook_file(
        "resume-script",
        resume_path,
        CleanupTargetKind::PerInstall,
        false,
        preflight.registry_known,
        &protected_journals,
        owner.platform(),
    );
    if resume_result.state == CleanUninstallState::Failed {
        return stop_after_failed_cleanup_step(
            journal.as_deref(),
            results,
            resume_result.name,
            resume_result.path,
            resume_result
                .reason
                .unwrap_or_else(|| "CleanupFailed".into()),
            &ctx,
            &home,
            true,
        );
    }
    results.push(resume_result);
    let config_result = remove_hook_file(
        "config",
        config_path(&home),
        CleanupTargetKind::Shared,
        plan.remove_owner_config,
        preflight.registry_known,
        &protected_journals,
        owner.platform(),
    );
    if config_result.state == CleanUninstallState::Failed {
        return stop_after_failed_cleanup_step(
            journal.as_deref(),
            results,
            config_result.name,
            config_result.path,
            config_result
                .reason
                .unwrap_or_else(|| "CleanupFailed".into()),
            &ctx,
            &home,
            true,
        );
    }
    results.push(config_result);
    remove_app_paths(
        &mut results,
        plan.remove_owner_config,
        preflight.registry_known,
        &protected_journals,
        owner.platform(),
    );
    let recognition = remove_recognition_dirs(account_recognition_dirs(), deadline, &mut |path| {
        remove_hook_directory(
            RECOGNITION_STEP,
            path,
            plan.remove_owner_config,
            preflight.registry_known,
            &protected_journals,
            owner.platform(),
        )
    });
    let ending = hook_ending(&results, &recognition);
    results.extend(recognition);
    print_uninstall_report(
        journal.as_deref(),
        if ending == HookEnding::Retired {
            "complete"
        } else {
            "failed"
        },
        &results,
    );
    if ending == HookEnding::StillOnRecord {
        return ExitCode::from(1);
    }
    match session.commit_tombstone() {
        Ok(()) if ending == HookEnding::Retired => ExitCode::SUCCESS,
        Ok(()) => ExitCode::from(1),
        Err(error) => task_error(error),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum HookEnding {
    Retired,
    RetiredWithLeftovers,
    StillOnRecord,
}

/// A leftover recognition folder doesn't keep the installation on record. With
/// the program gone nothing could retire it later, and every other installation
/// would go on reading as not the last.
fn hook_ending(
    installed: &[CleanUninstallStepResult],
    recognition: &[CleanUninstallStepResult],
) -> HookEnding {
    if any_failed(installed) {
        HookEnding::StillOnRecord
    } else if any_failed(recognition) {
        HookEnding::RetiredWithLeftovers
    } else {
        HookEnding::Retired
    }
}

/// Whether this install has an adopted journal, as the Windows journal app asks
/// at every launch before it offers setup or opens the journal.
#[derive(Debug, PartialEq, Eq)]
enum AppBinding {
    Adopted,
    /// No record, a record an uninstall retired (tombstoned), or one an
    /// unfinished setup left (prepared). `journal` is the folder that record
    /// last named, which an uninstall keeps, so the app can offer it again.
    NotSetUp {
        journal: Option<PathBuf>,
    },
}

/// A retired or unfinished record is "not set up" to the app, as no record is:
/// setup re-adopts a retired record under a new identity and finishes an
/// unfinished one, and the app offers setup only to an install that is not set
/// up. Reporting either as an error left a reinstalled app on that error at
/// every launch, since its try-again only read the same record again.
fn app_binding() -> Result<AppBinding, ExitCode> {
    let owner = owner_base().map_err(task_error)?;
    let exe = std::env::current_exe().map_err(task_error)?;
    let root =
        resolve_identity_root_from_executable_dir(exe.parent().unwrap_or_else(|| Path::new(".")))
            .ok_or_else(|| {
            task_error(crate::host_text(
                "journal.cli.host.windows.service.could.not.resolve.uninstall.root",
            ))
        })?;
    let token = root_token_from_path(&root).map_err(task_error)?;
    app_binding_at(&owner, &token).map_err(task_error)
}

fn app_binding_at(
    owner: &OwnerBase,
    token: &solstone_core_installation_identity::RootToken,
) -> Result<AppBinding, IdentityError> {
    match load_installation_binding(owner, token) {
        Ok(_) => Ok(AppBinding::Adopted),
        Err(IdentityError::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
            Ok(AppBinding::NotSetUp { journal: None })
        }
        Err(IdentityError::NotAdopted(_)) => Ok(AppBinding::NotSetUp {
            // Only an offer for the folder step: an unreadable census offers none.
            journal: read_installation_journal_census(owner, token, true)
                .ok()
                .and_then(|census| census.root_record)
                .map(|record| record.journal_token.to_path_buf()),
        }),
        Err(error) => Err(error),
    }
}

/// The step an update or reinstall owes the resident it took down.
///
/// 🔴 Velopack stops every process under the app directory to apply an update,
/// and a Setup run over an existing install does the same, and nothing started
/// the resident again: the task sat Ready with stale lifecycle markers until
/// the owner ran `journal service start` (measured on Windows 11 after
/// `Update.exe apply` and after a Setup over an installed build). Velopack
/// runs its hooks from the *new* build, which starts this action detached.
/// It moves the registration to the current profile (re-registering an
/// already-current one changes nothing) and starts the service if the owner
/// wants it running. A service the owner stopped stays stopped.
fn run_resume_after_update() -> ExitCode {
    let Ok(ctx) = resolve_context() else {
        // A first install has no binding yet: setup registers the service.
        return ExitCode::SUCCESS;
    };
    let outcome = resume_after_update(&ctx);
    record_after_update(
        &ctx,
        match &outcome {
            Ok(outcome) => outcome,
            Err(_) => "failed",
        },
    );
    match outcome {
        Ok(_) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn run_restore_update_intent_action() -> ExitCode {
    let ctx = match resolve_context() {
        Ok(ctx) => ctx,
        Err(code) => return code,
    };
    match consume_saved_intent(&ctx) {
        Ok(_) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn consume_saved_intent(ctx: &ServiceContext) -> Result<Option<&'static str>, ExitCode> {
    let Some(directory) = task_artifact_directory(&ctx.owner) else {
        return Ok(None);
    };
    let intent_path = directory.join(format!("{}.update-intent.json", ctx.guard.namespace));
    let bytes = match fs::read(&intent_path) {
        Ok(b) => b,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            log::warn!("could not read update intent file: {e}");
            return Err(task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.read.update.intent.record",
                [("error", &e)],
            )));
        }
    };
    let Some(intent) = parse_windows_update_intent(&bytes) else {
        return Err(task_error(crate::host_text(
            "journal.cli.host.windows.service.update.intent.record.is.invalid",
        )));
    };

    let restore = windows_update_restore(intent);
    let deadline = Instant::now() + STOP_TIMEOUT;
    let after = inspect_task(ctx, deadline)?;
    if !after.present {
        let _ = fs::remove_file(&intent_path);
        return Ok(Some("not-installed"));
    }
    let is_running = !after.instances.is_empty();
    let is_enabled = validate_task(ctx, &after)?.enabled;

    if restore.start {
        if !is_enabled {
            set_task_enabled(ctx, &after, true, deadline)?;
        }
        if !is_running {
            start_task(ctx)?;
        }
        sign_in_resume::remove_or_gone(&intent_path).map_err(|error| {
            task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.consume.update.intent",
                [("error", &error)],
            ))
        })?;
        Ok(Some("started"))
    } else if restore.enable_without_start {
        if !is_enabled {
            set_task_enabled(ctx, &after, true, deadline)?;
        }
        sign_in_resume::remove_or_gone(&intent_path).map_err(|error| {
            task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.consume.update.intent",
                [("error", &error)],
            ))
        })?;
        Ok(Some("enabled"))
    } else {
        if is_enabled || is_running {
            stop_task(ctx, true)?;
        }
        sign_in_resume::remove_or_gone(&intent_path).map_err(|error| {
            task_error(crate::host_display(
                "journal.cli.host.windows.service.could.not.consume.update.intent",
                [("error", &error)],
            ))
        })?;
        Ok(Some("stopped"))
    }
}

fn resume_after_update(ctx: &ServiceContext) -> Result<&'static str, ExitCode> {
    if !inspect_task(ctx, Instant::now() + STOP_TIMEOUT)?.present {
        return Ok("not-installed");
    }
    install_task(ctx, None, None)?;
    if let Some(outcome) = consume_saved_intent(ctx)? {
        return Ok(outcome);
    }
    let after = inspect_task(ctx, Instant::now() + STOP_TIMEOUT)?;
    if !validate_task(ctx, &after)?.enabled {
        return Ok("stopped");
    }
    start_task(ctx)?;
    Ok("started")
}

/// Nobody reads a detached hook's output, so its outcome is kept beside the
/// saved task profile, where support and the Windows proofs can find it.
fn record_after_update(ctx: &ServiceContext, outcome: &str) {
    let Some(directory) = task_artifact_directory(&ctx.owner) else {
        return;
    };
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let record = serde_json::json!({
        "schema": "solstone-windows-after-update-v1",
        "outcome": outcome,
        "at_unix_seconds": at,
        "version": env!("CARGO_PKG_VERSION"),
    });
    let _ = fs::write(
        directory.join(format!("{}.after-update.json", ctx.guard.namespace)),
        record.to_string(),
    );
}

/// Recognize the exact installed action before logger/runtime initialization.
/// A task guard never authorizes a speakers-generation borrow.
pub(crate) struct AdmittedTaskAction {
    pub(crate) arguments: Vec<OsString>,
    pub(crate) journal: PathBuf,
    pub(crate) launch: solstone_core_system::process::InstalledTaskLaunchRequest,
}

pub(crate) fn admit_task_action(args: &[OsString]) -> Result<Option<AdmittedTaskAction>, String> {
    let declared_task = args.iter().any(|arg| arg == "--windows-service");
    let supervisor_guard = args.first().is_some_and(|arg| arg == "supervisor")
        && args
            .iter()
            .any(|arg| arg.to_string_lossy().starts_with("--installation-"));
    if !declared_task && !supervisor_guard {
        return Ok(None);
    }
    let arguments = args
        .iter()
        .map(|arg| {
            arg.to_str()
                .map(str::to_owned)
                .ok_or_else(|| crate::host_text("journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let action = WindowsServiceAction::parse(&arguments).map_err(str::to_owned)?;
    let context = resolve_context_at(Some(Path::new(&action.journal))).map_err(|_| {
        crate::host_text("journal.cli.host.windows.service.windows.service.binding.unavailable")
    })?;
    if action.guard != context.guard {
        return Err(crate::host_text(
            "journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding",
        ));
    }
    Ok(Some(AdmittedTaskAction {
        arguments: arguments[..4].iter().map(OsString::from).collect(),
        journal: context.journal.clone(),
        launch: solstone_core_system::process::InstalledTaskLaunchRequest {
            journal: context.journal,
            guard: context.guard,
            arguments,
            acknowledgement_timeout: Duration::from_secs(3),
        },
    }))
}

#[cfg(test)]
mod stop_tests {
    use super::*;

    fn idle() -> Snapshot {
        serde_json::from_value(serde_json::json!({
            "schema": "solstone-windows-task-operation-v1", "present": true,
            "task_sddl": "task", "folder_sddl": "folder", "xml": "disabled",
            "state": TASK_STATE_DISABLED, "instances": []
        }))
        .unwrap()
    }

    #[test]
    fn a_lost_read_needs_fresh_evidence_and_stops_after_one_retry() {
        let mut replies = [Err("timeout".to_owned()), Ok(idle())].into_iter();
        let result = read_stop_snapshot(|| replies.next().unwrap()).unwrap();
        assert_eq!(result.state, Some(TASK_STATE_DISABLED));
        let mut attempts = 0;
        assert!(
            read_stop_snapshot(|| {
                attempts += 1;
                Err("offline".to_owned())
            })
            .is_err()
        );
        assert_eq!(attempts, 2);
    }

    #[test]
    fn stop_rejects_security_profile_or_instance_drift() {
        let before = idle();
        let mut after = idle();
        assert!(confirmed_stopped(&before, &after));
        after.task_sddl = Some("other".into());
        assert!(!confirmed_stopped(&before, &after));
        let mut after = idle();
        after.xml = Some("other".into());
        assert!(!confirmed_stopped(&before, &after));
        let mut after = idle();
        after.instances.push(TaskInstance {
            guid: "live".into(),
            engine_pid: 123,
            current_action: "journal-supervisor".into(),
        });
        assert!(!confirmed_stopped(&before, &after));
        after.instances.clear();
        after.state = Some(TASK_STATE_READY);
        assert!(!confirmed_stopped(&before, &after));
    }
}

#[cfg(test)]
mod recognition_dir_tests {
    use super::*;

    fn step(path: PathBuf, state: CleanUninstallState) -> CleanUninstallStepResult {
        hook_step(
            RECOGNITION_STEP,
            state,
            Some(path),
            CleanUninstallMark::None,
            None,
        )
    }

    #[test]
    fn every_folder_gets_a_turn_and_a_brief_hold_is_waited_out() {
        let mut tried = Vec::new();
        let results = remove_recognition_dirs(
            Ok(vec!["held".into(), "free".into()]),
            Instant::now() + Duration::from_secs(20),
            &mut |path| {
                tried.push(path.clone());
                let held = path == Path::new("held") && tried.len() < 5;
                step(
                    path,
                    if held {
                        CleanUninstallState::Failed
                    } else {
                        CleanUninstallState::Removed
                    },
                )
            },
        );
        assert!(!any_failed(&results), "{results:?}");
        // The free folder goes on the first pass and is not touched again.
        assert_eq!(
            tried,
            ["held", "free", "held", "held", "held"].map(PathBuf::from)
        );
    }

    #[test]
    fn a_folder_held_past_the_deadline_is_reported_and_the_rest_still_go() {
        let results = remove_recognition_dirs(
            Ok(vec!["held".into(), "free".into()]),
            Instant::now(),
            &mut |path| {
                let state = if path == Path::new("held") {
                    CleanUninstallState::Failed
                } else {
                    CleanUninstallState::Removed
                };
                step(path, state)
            },
        );
        assert_eq!(
            results
                .iter()
                .map(|result| result.state)
                .collect::<Vec<_>>(),
            [CleanUninstallState::Failed, CleanUninstallState::Removed]
        );
    }

    #[test]
    fn only_a_missing_task_with_its_journal_down_skips_the_stop() {
        for (present, journal, skips) in [
            (false, SupervisorLiveness::Down, true),
            (false, SupervisorLiveness::Up, false),
            (false, SupervisorLiveness::Unverifiable, false),
            (true, SupervisorLiveness::Down, false),
        ] {
            assert_eq!(already_stopped(present, journal), skips, "{journal:?}");
        }
    }

    #[test]
    fn a_leftover_folder_still_retires_the_installation_and_a_failed_app_path_does_not() {
        let failed = || [step("a".into(), CleanUninstallState::Failed)];
        let removed = || [step("b".into(), CleanUninstallState::Removed)];
        for (installed, recognition, ending) in [
            (removed(), removed(), HookEnding::Retired),
            (removed(), failed(), HookEnding::RetiredWithLeftovers),
            (failed(), removed(), HookEnding::StillOnRecord),
            (failed(), failed(), HookEnding::StillOnRecord),
        ] {
            assert_eq!(hook_ending(&installed, &recognition), ending);
        }
    }

    #[test]
    fn folders_that_cannot_be_found_are_a_failure_not_an_empty_list() {
        let results = remove_recognition_dirs(
            Err(std::io::Error::other("no profile")),
            Instant::now(),
            &mut |_| panic!("nothing to remove"),
        );
        assert!(any_failed(&results));
    }
}

#[cfg(test)]
mod uninstall_identity_hold_tests {
    use super::{UninstallIdentityHold, remove_task_with_identity_released};
    use std::cell::{Cell, RefCell};

    #[test]
    fn a_running_task_is_stopped_and_removed_while_the_identity_hold_is_released() {
        let held = Cell::new(true);
        let order = RefCell::new(Vec::new());
        let result = remove_task_with_identity_released(
            &mut |hold| {
                order.borrow_mut().push(format!("{hold:?}"));
                held.set(hold == UninstallIdentityHold::Reacquire);
                Ok(())
            },
            // The supervisor's stop admission loads the binding under the same lock.
            &mut || {
                order.borrow_mut().push("stop".into());
                if held.get() {
                    Err("stop waited on the identity lock".into())
                } else {
                    Ok(())
                }
            },
            &mut || {
                order.borrow_mut().push("delete".into());
                if held.get() {
                    Err("delete ran under the identity lock".into())
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result, Ok(()));
        assert_eq!(*order.borrow(), ["Release", "stop", "delete", "Reacquire"]);
        assert!(held.get());
    }

    #[test]
    fn a_failed_stop_or_a_refused_readmission_names_its_step_and_runs_nothing_after_it() {
        let deleted = Cell::new(false);
        let stopped = remove_task_with_identity_released(
            &mut |_| Ok(()),
            &mut || Err("TaskStopFailed".into()),
            &mut || {
                deleted.set(true);
                Ok(())
            },
        );
        assert_eq!(stopped, Err(("task", "TaskStopFailed".to_string())));
        assert!(!deleted.get());

        let readmitted = remove_task_with_identity_released(
            &mut |hold| match hold {
                UninstallIdentityHold::Release => Ok(()),
                UninstallIdentityHold::Reacquire => Err("PlanChangedAfterTaskRemoval".into()),
            },
            &mut || Ok(()),
            &mut || Ok(()),
        );
        assert_eq!(
            readmitted,
            Err(("identity", "PlanChangedAfterTaskRemoval".to_string()))
        );
    }

    #[test]
    fn install_validation_permits_idle_same_identity_retarget_and_refuses_running_or_foreign() {
        use super::{
            InstallValidationError, PostMutationDisposition, classify_post_mutation_failure,
            validate_task_definition_for_install,
        };
        use solstone_core_installation_identity::{
            Generation, GuardFields, InstallationId, NamespaceName, journal_token_from_path,
        };
        use solstone_core_service_unit::{
            WindowsServiceAction, WindowsTaskDefinition, WindowsTaskProfile,
        };

        let make_guard = |ns: &str, id_hex: &str, generation: u64, journal: &str| GuardFields {
            namespace: NamespaceName::parse(ns).unwrap(),
            id: InstallationId::parse(id_hex).unwrap(),
            generation: Generation::new(generation).unwrap(),
            journal_token: journal_token_from_path(std::path::Path::new(journal)).unwrap(),
        };
        let ns = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let old_guard = make_guard(
            ns,
            "11111111111111111111111111111111",
            1,
            r"C:\Users\o\journal",
        );
        let new_guard = make_guard(
            ns,
            "11111111111111111111111111111111",
            1,
            r"C:\Users\o\journal-2",
        );
        let foreign_guard = make_guard(
            ns,
            "22222222222222222222222222222222",
            1,
            r"C:\Users\o\journal-2",
        );
        let def = WindowsTaskDefinition {
            principal_sid: "S-1-5-21-1-2-3-1001".to_owned(),
            command: r"C:\app\solstone.exe".to_owned(),
            working_directory: r"C:\Users\o\journal".to_owned(),
            action: WindowsServiceAction {
                port: 6123,
                journal: r"C:\Users\o\journal".to_owned(),
                guard: old_guard.clone(),
            },
            enabled: false,
            starts_at_sign_in: true,
            profile: WindowsTaskProfile::Current,
        };
        // Exact match (even running) is not a retarget.
        assert_eq!(
            validate_task_definition_for_install(
                &def,
                "S-1-5-21-1-2-3-1001",
                r"C:\app\solstone.exe",
                r"C:\app\journal.exe",
                r"C:\Users\o\journal",
                &old_guard,
                1,
            ),
            Ok(false)
        );
        // Same-identity idle retarget is accepted.
        assert_eq!(
            validate_task_definition_for_install(
                &def,
                "S-1-5-21-1-2-3-1001",
                r"C:\app\solstone.exe",
                r"C:\app\journal.exe",
                r"C:\Users\o\journal-2",
                &new_guard,
                0,
            ),
            Ok(true)
        );
        // Same-identity running retarget is refused pre-mutation.
        assert_eq!(
            validate_task_definition_for_install(
                &def,
                "S-1-5-21-1-2-3-1001",
                r"C:\app\solstone.exe",
                r"C:\app\journal.exe",
                r"C:\Users\o\journal-2",
                &new_guard,
                1,
            ),
            Err(InstallValidationError::RunningRetarget)
        );
        // Foreign installation id is refused even when idle.
        assert_eq!(
            validate_task_definition_for_install(
                &def,
                "S-1-5-21-1-2-3-1001",
                r"C:\app\solstone.exe",
                r"C:\app\journal.exe",
                r"C:\Users\o\journal-2",
                &foreign_guard,
                0,
            ),
            Err(InstallValidationError::ForeignBinding)
        );
        assert_eq!(
            classify_post_mutation_failure(false, || unreachable!()),
            PostMutationDisposition::PreUpdate
        );
        assert_eq!(
            classify_post_mutation_failure(true, || true),
            PostMutationDisposition::RolledBack
        );
        assert_eq!(
            classify_post_mutation_failure(true, || false),
            PostMutationDisposition::Drift
        );
    }

    /// The app reads this before it offers setup. A record an uninstall retired
    /// is not set up and names the journal it kept, and setup takes it back.
    #[cfg(feature = "full-tests")]
    #[test]
    fn retired_installation_reads_as_not_set_up_with_its_journal() {
        use super::{AppBinding, app_binding_at};
        use solstone_core_installation_identity::{
            ArtifactBindingEvidence, CleanUninstallRequest, LegacyManifestEvidence, OwnerBase,
            PlatformTag, SetupAdmissionRequest, TestLocalAppData, admit_clean_uninstall,
            admit_setup, journal_token_from_path, root_token_from_path,
        };
        let directory = tempfile::tempdir().unwrap();
        let local_app_data = directory.path().join("local-app-data");
        let root = directory.path().join("program");
        let journal = directory.path().join("journal");
        for path in [&local_app_data, &root, &journal] {
            std::fs::create_dir_all(path).unwrap();
        }
        let _local_app_data = TestLocalAppData::new(local_app_data);
        let owner =
            OwnerBase::at_home(directory.path().to_path_buf(), PlatformTag::current()).unwrap();
        let root_token = root_token_from_path(&root).unwrap();
        let journal_token = journal_token_from_path(&journal).unwrap();
        assert_eq!(
            app_binding_at(&owner, &root_token).unwrap(),
            AppBinding::NotSetUp { journal: None }
        );
        let setup = || {
            admit_setup(SetupAdmissionRequest {
                owner: owner.clone(),
                root_token: root_token.clone(),
                journal_token: journal_token.clone(),
                journal_is_explicit: true,
                accept_prepared_retarget: false,
                legacy_manifest: LegacyManifestEvidence::Absent,
                artifacts: ArtifactBindingEvidence::Fresh,
            })
            .unwrap()
        };
        drop(setup());
        assert_eq!(
            app_binding_at(&owner, &root_token).unwrap(),
            AppBinding::Adopted
        );
        admit_clean_uninstall(CleanUninstallRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap()
        .commit_tombstone()
        .unwrap();
        assert_eq!(
            app_binding_at(&owner, &root_token).unwrap(),
            AppBinding::NotSetUp {
                journal: Some(journal_token.to_path_buf())
            }
        );
        drop(setup());
        assert_eq!(
            app_binding_at(&owner, &root_token).unwrap(),
            AppBinding::Adopted
        );
    }
}
