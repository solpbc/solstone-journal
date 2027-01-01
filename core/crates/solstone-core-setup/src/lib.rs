// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Foundational types for the native `solstone journal setup` port.

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

#[cfg(target_os = "linux")]
pub mod after_logout;
pub mod args;
pub mod clean_uninstall;
pub mod events;
pub mod identity_evidence;
#[cfg(unix)]
pub mod legacy_health;
#[cfg(unix)]
mod legacy_launcher;
#[cfg(not(unix))]
#[path = "legacy_launcher_nonunix.rs"]
mod legacy_launcher;
pub mod manifest;
pub mod program_folder;
pub mod steps;
pub mod user_config;
#[cfg(unix)]
pub mod wrapper;
#[cfg(not(unix))]
#[path = "wrapper_nonunix.rs"]
pub mod wrapper;
mod wrapper_format;

pub use program_folder::refuse_journal_in_program_folder;

/// Exit code emitted by `solstone journal service install` and `__switch` on
/// Windows when Task Scheduler was already mutated and could not be reverted.
/// Callers must NOT roll identity or `config.toml` back to the prior journal
/// when they observe this code, or they would create split-brain state.
pub const WINDOWS_SERVICE_POST_UPDATE_DRIFT_EXIT_CODE: i32 = 2;

/// Whether a Windows setup run that retargeted an already-adopted installation
/// identity (`A -> B`) should roll back `config.toml` and identity to `A`.
#[must_use]
pub const fn should_rollback_windows_retarget(
    retargeted: bool,
    setup_exit_code: i32,
    models_only_failure: bool,
    service_install_exit: Option<i32>,
) -> bool {
    retargeted
        && setup_exit_code != 0
        && !models_only_failure
        && !matches!(
            service_install_exit,
            Some(0) | Some(WINDOWS_SERVICE_POST_UPDATE_DRIFT_EXIT_CODE)
        )
}

use args::{ResolutionContext, SetupArgs, resolve_mode, resolve_setup};
use clean_uninstall::{
    CleanUninstallContext, CleanUninstallOutcome, CleanUninstallPreflightState, IdentityHold,
    clean_uninstall_confirmation_lines, clean_uninstall_has_managed_paths,
    clean_uninstall_preflight, clean_uninstall_refusal, run_clean_uninstall,
};
use events::{EventSink, JsonlEmitter, StepName};
use identity_evidence::{
    gather_artifact_evidence, gather_setup_artifact_evidence, wrapper_targets_drifted,
};
use manifest::{legacy_manifest_evidence, manifest_path};
use solstone_core_installation_identity::{
    ArtifactBindingEvidence, CleanUninstallRequest, CleanUninstallSession,
    FOREIGN_ARTIFACTS_REFUSAL, IdentityError, InstallationBinding, JournalToken, OwnerBase,
    PROGRAM_FOLDER_JOURNAL_REFUSAL, PlatformTag, SetupAdmission, SetupAdmissionRequest,
    UNCERTAIN_ARTIFACTS_REFUSAL, admit_clean_uninstall,
    admit_setup_with_effective_journal_validator, journal_token_from_path,
    load_installation_binding, namespace_name, root_token_from_path,
};
use solstone_core_journal::{
    resolve_checkout_root_from_executable_dir, resolve_identity_root_from_executable_dir,
    resolve_installation_root_from_executable_dir,
};
use solstone_core_system::lifecycle::{SupervisorLiveness, supervisor_liveness};
use steps::{
    CheckReportBuilder, CommandRunner, ExistingJournalPrompt,
    INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE, NativeCheckReportBuilder, NativeServiceOps,
    ProcessCommandRunner, ServiceOps, SetupContext, native_already_keeps_journal_probe,
    render_plan, run_setup, step_specs,
};
use user_config::config_path;

pub struct Seams {
    pub runner: Box<dyn CommandRunner>,
    pub service_ops: Box<dyn ServiceOps>,
    pub check_report_builder: Box<dyn CheckReportBuilder>,
    pub already_keeps_journal_probe: fn(&SetupContext<'_>) -> Result<bool, String>,
    pub prompt: Box<dyn ExistingJournalPrompt>,
    pub confirm_clean_uninstall: Box<dyn FnMut() -> bool>,
    /// Where this account's downloaded speech and text recognition files are.
    pub recognition_dirs: Box<dyn Fn() -> io::Result<Vec<PathBuf>>>,
}

struct TerminalPrompt;
impl ExistingJournalPrompt for TerminalPrompt {
    fn accept_existing_journal(&mut self, path: &std::path::Path) -> Result<bool, String> {
        eprint!(
            "{}",
            solstone_core_cli_copy::display(
                "journal.cli.setup.prompt.existing.journal",
                [("path", &path.display())]
            )
        );
        let mut answer = String::new();
        io::stdin()
            .read_line(&mut answer)
            .map_err(|error| error.to_string())?;
        Ok(matches!(
            answer.trim().to_ascii_lowercase().as_str(),
            "y" | "yes"
        ))
    }
}

struct SetupIdentityAdmission {
    admission: SetupAdmission,
    repair_steps: Vec<StepName>,
    legacy_replacement: bool,
}

fn terminal_confirm() -> bool {
    print!(
        "{}",
        solstone_core_cli_copy::text("journal.cli.setup.prompt.proceed")
    );
    let _ = io::stdout().flush();
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn utc_now() -> String {
    solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Secs)
}

fn package_install_receipt_path(home_dir: &std::path::Path) -> PathBuf {
    home_dir.join(".local/share/solstone/package-install-receipt")
}

/// Write the package route's owner receipt after setup succeeds.
///
/// Packages deliberately have no maintainer scripts, so `/usr/bin` setup is
/// the first owner-scoped step that can record the installed route. This file
/// is diagnostic dispatch data only; package database state remains the route
/// authority.
fn write_package_install_receipt(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
) -> io::Result<()> {
    if !package_database_owns_journal(executable_dir) {
        return Ok(());
    }
    write_owned_package_install_receipt(home_dir)
}

fn package_database_owns_journal(executable_dir: &std::path::Path) -> bool {
    if executable_dir != std::path::Path::new("/usr/bin") {
        return false;
    }
    let journal = "/usr/bin/solstone";
    if let Ok(output) = Command::new("/usr/bin/dpkg-query")
        .args(["-S", journal])
        .output()
        && output.status.success()
        && dpkg_query_names_journal_package(&String::from_utf8_lossy(&output.stdout), journal)
    {
        return true;
    }
    Command::new("/usr/bin/rpm")
        .args(["-qf", "--qf", "%{NAME}\n", journal])
        .output()
        .is_ok_and(|output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout).trim() == "solstone-journal"
        })
}

fn dpkg_query_names_journal_package(output: &str, journal: &str) -> bool {
    output.lines().any(|line| {
        line.rsplit_once(": ").is_some_and(|(package, path)| {
            path == journal && package.split(':').next() == Some("solstone-journal")
        })
    })
}

fn write_owned_package_install_receipt(home_dir: &std::path::Path) -> io::Result<()> {
    let path = package_install_receipt_path(home_dir);
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("package receipt has no parent"))?;
    let mut directory = home_dir.to_path_buf();
    for component in [".local", "share", "solstone"] {
        directory.push(component);
        match fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(io::Error::other(format!(
                    "package receipt directory is not a real directory: {}",
                    directory.display()
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&directory)?;
            }
            Err(error) => return Err(error),
        }
    }
    debug_assert_eq!(directory, parent);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            return Err(io::Error::other(
                "package receipt target is not a regular file",
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let architecture = match env::consts::ARCH {
        "x86_64" => "linux-x86_64",
        "aarch64" => "linux-aarch64",
        other => other,
    };
    // `/usr/bin` selects the package-route receipt location, but it does not
    // prove which package manager (if any) owns this executable. Keep every
    // unobserved provenance field conservative; the package database remains
    // authoritative when the installer later detects a package route.
    let contents = format!(
        "schema_version=1\njournal_version={}\nlane=unknown\norigin=unknown\narchitecture={}\ninstaller_revision=unknown\nroute=package\nsignature_verification=unverified\n",
        env!("CARGO_PKG_VERSION"),
        architecture,
    );
    for attempt in 0..16_u8 {
        let partial = parent.join(format!(
            ".package-install-receipt-{}-{attempt}",
            std::process::id()
        ));
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&partial)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        if let Err(error) = file
            .write_all(contents.as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&partial, &path))
        {
            let _ = fs::remove_file(partial);
            return Err(error);
        }
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate package receipt staging file",
    ))
}

fn identity_error_code(error: &IdentityError) -> events::ErrorCode {
    match error {
        IdentityError::Io { .. } => events::ErrorCode::InstallationIdentityUnavailable,
        _ => events::ErrorCode::InstallationIdentityRefused,
    }
}

/// Whether `~/.local/bin/journal` is a managed wrapper from this installation.
///
/// A symlink is never followed. A guard is compared with `same_identity`, so a
/// stale journal token still matches and a different generation does not.
/// Branch 2, used when `binding` is `None` or the file has no guard, requires
/// the recorded target to sit lexically under this installation's `versions/`
/// directory. The target and that directory do not need to exist. A file that
/// carries a guard never takes branch 2.
pub fn legacy_journal_belongs_to_this_installation(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    binding: Option<&InstallationBinding>,
) -> bool {
    let path = wrapper::wrapper_paths(home_dir).legacy_journal;
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(_) => return false,
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return false;
    }
    let Ok(content) = fs::read_to_string(&path) else {
        return false;
    };
    let Some(parsed) = wrapper::parse_wrapper(wrapper::WrapperCommand::LegacyJournal, &content)
    else {
        return false;
    };
    if parsed.sol_bin.file_name().and_then(|name| name.to_str()) != Some("journal") {
        return false;
    }
    if let Some(guard) = parsed.guard.as_ref() {
        return binding.is_some_and(|binding| {
            guard.same_identity(
                &solstone_core_installation_identity::GuardFields::from_binding(binding),
            )
        });
    }
    let Some(root) = resolve_identity_root_from_executable_dir(executable_dir) else {
        return false;
    };
    parsed.sol_bin.starts_with(root.join("versions"))
}

/// The setup artifacts an owner must clear to recover from a refused admission.
///
/// ⚠ Every path here is created by `solstone journal setup` and rebuilt by it. 🔒 None of
/// them holds the owner's journal, and saying so in the copy is load-bearing: an
/// owner who is not certain of that will not run the commands, and this refusal
/// is otherwise a dead end.
///
/// 🔴 The identity entry is deliberately `installation-identity/v1/namespaces/
/// <namespace>` and NEVER its parent. That directory is **owner-wide**: it holds
/// one namespace entry per installation for this user, so removing the parent
/// would destroy a second, healthy installation's record along with this one.
/// When the namespace cannot be resolved, the identity entry is omitted rather
/// than widened -- an incomplete remedy is recoverable, a destructive one is not.
fn identity_recovery_paths(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    namespace: Option<&str>,
    binding: Option<&InstallationBinding>,
) -> Result<Vec<(PathBuf, &'static str)>, IdentityError> {
    let wrappers = wrapper::wrapper_paths(home_dir);
    // The `rm` flag is fixed per entry rather than probed from the filesystem, so
    // the printed remedy is the same on every host and cannot change under us
    // between rendering the message and the owner running it.
    let mut paths = vec![(wrappers.solstone, "-f")];
    if legacy_journal_belongs_to_this_installation(home_dir, executable_dir, binding) {
        paths.insert(0, (wrappers.legacy_journal, "-f"));
    }
    // A V1 `sol` is never a V2 wrapper, so setup would leave it answering the old
    // line; list it only when the exact V1 recognizer says the file is V1's.
    let sol = home_dir.join(".local/bin/sol");
    if matches!(
        legacy_launcher::classify(home_dir, &sol, "sol"),
        Ok(Some(_))
    ) {
        paths.push((sol, "-f"));
    }
    if let Some(service) = steps::service_artifact_path(home_dir)? {
        paths.push((service, "-f"));
    }
    if let Some(namespace) = namespace {
        paths.push((
            installation_identity_dir(home_dir)?
                .join("v1")
                .join("namespaces")
                .join(namespace),
            "-rf",
        ));
    }
    Ok(paths)
}

/// A path as one POSIX shell word. The printed steps are meant to be pasted, and
/// a Mac's identity storage lives under `Application Support`, which has a space.
fn shell_quote(path: &std::path::Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

fn installation_identity_dir(home_dir: &std::path::Path) -> Result<PathBuf, IdentityError> {
    #[cfg(windows)]
    {
        let _ = home_dir;
        let owner = solstone_core_installation_identity::owner_base()?;
        owner
            .path()
            .parent()
            .map(std::path::Path::to_path_buf)
            .ok_or(IdentityError::InvalidInput(
                "installation provider base has no parent",
            ))
    }
    #[cfg(not(windows))]
    {
        Ok(if cfg!(target_os = "macos") {
            home_dir.join("Library/Application Support/solstone/installation-identity")
        } else {
            home_dir.join(".local/share/solstone/installation-identity")
        })
    }
}

/// This installation's identity namespace, derived exactly as admission derives it.
fn setup_identity_namespace(
    executable_dir: &std::path::Path,
    project_root: &std::path::Path,
) -> Option<String> {
    let root = resolve_identity_root(executable_dir, project_root);
    let root_token = root_token_from_path(&root).ok()?;
    Some(namespace_name(PlatformTag::current(), &root_token).to_string())
}

#[cfg(unix)]
fn report_drive_cannot_run<W: Write>(
    jsonl: bool,
    stdout: &mut W,
    stderr: &mut impl Write,
) -> ExitCode {
    let message = solstone_core_window_catalog::text(
        solstone_core_window_catalog::cli_locale(),
        "journal.setup.drive.unsupported",
    );
    if jsonl {
        let mut emitter = JsonlEmitter::new(stdout);
        let _ = emitter.emit(
            events::EventType::StepFailed,
            &utc_now(),
            serde_json::Map::from_iter([
                ("step".into(), serde_json::json!("journal")),
                ("duration_ms".into(), serde_json::json!(0)),
                (
                    "error".into(),
                    serde_json::json!({
                        "code": events::ErrorCode::JournalDirInvalid,
                        "message": message,
                        "exit_code": 1,
                    }),
                ),
            ]),
        );
        let _ = emitter.emit(
            events::EventType::SetupCompleted,
            &utc_now(),
            serde_json::Map::from_iter([
                ("status".into(), serde_json::json!("failed")),
                ("failed_step".into(), serde_json::json!("journal")),
                ("duration_ms".into(), serde_json::json!(0)),
            ]),
        );
    } else {
        let _ = writeln!(stderr, "{message}");
    }
    ExitCode::from(1)
}

fn report_identity_failure<W: Write>(
    jsonl: bool,
    stdout: &mut W,
    stderr: &mut impl Write,
    error: &IdentityError,
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    namespace: Option<&str>,
) -> ExitCode {
    use solstone_core_window_catalog::{cli_locale, strings};
    let code = identity_error_code(error);
    // A foreign guard or uncertain ownership cannot justify the standard
    // cleanup: those paths may be another installation's working artifacts.
    let foreign = matches!(
        error,
        IdentityError::AdmissionRefused(reason) if *reason == FOREIGN_ARTIFACTS_REFUSAL
    );
    let uncertain = matches!(
        error,
        IdentityError::AdmissionRefused(reason) if *reason == UNCERTAIN_ARTIFACTS_REFUSAL
    );
    let program_folder = matches!(
        error,
        IdentityError::AdmissionRefused(reason) if *reason == PROGRAM_FOLDER_JOURNAL_REFUSAL
    );
    let (recovery, recovery_error) = if foreign || uncertain || program_folder {
        (Vec::new(), None)
    } else {
        match identity_recovery_paths(home_dir, executable_dir, namespace, None) {
            Ok(paths) => (paths, None),
            Err(error) => (Vec::new(), Some(error)),
        }
    };
    // Shape follows the shared setup/service-install recovery copy: the
    // owner-visible line first, the internal reason under `details:`.
    //
    // ⚠ It deliberately DIVERGES from that lock's prescribed second line ("run
    // `solstone journal setup` to check it. if setup finishes successfully, try again"),
    // because for this particular refusal that instruction is a loop -- the
    // admission is deterministic, so re-running setup fails identically. ⛔ And
    // `--clean-uninstall` is not the way out either: `admit_clean_uninstall` runs
    // against the same registry and answers "installation identity does not
    // exist" in exactly this state. An amendment adding a row for the
    // no-bootstrap-evidence state is the dedicated recovery for this branch.
    let steps = recovery
        .iter()
        .map(|(path, flag)| format!("\n    rm {flag} {}", shell_quote(path)))
        .collect::<String>();
    // ⚠ Platform-specific, and it must follow the same cfg as
    // `service_artifact_path` -- on macOS that path is a LaunchAgent plist, so a
    // `systemctl` line here would tell a Mac owner to run a command their system
    // does not have, next to an `rm` of a plist.
    let stop_service = if !matches!(steps::service_artifact_path(home_dir), Ok(Some(_))) {
        ""
    } else if cfg!(target_os = "macos") {
        "\n    launchctl bootout gui/$(id -u)/org.solpbc.solstone"
    } else {
        "\n    systemctl --user disable --now solstone.service"
    };
    let locale = cli_locale();
    let rendered_error = error.render(locale);
    let mut message = strings(
        locale,
        "journal.setup.identity.recover",
        [
            ("error", rendered_error.as_str()),
            ("stop_service", stop_service),
            ("steps", &steps),
        ],
    );
    if foreign {
        message = strings(
            locale,
            "journal.setup.identity.foreign",
            [("error", rendered_error.as_str())],
        );
    } else if uncertain {
        message = strings(
            locale,
            "journal.setup.identity.uncertain",
            [("error", rendered_error.as_str())],
        );
    } else if program_folder {
        message = rendered_error.clone();
    } else if cfg!(windows) {
        let commands = recovery
            .iter()
            .map(|(path, flag)| {
                let quoted = path.to_string_lossy().replace('\'', "''");
                let recurse = if *flag == "-rf" { " -Recurse" } else { "" };
                format!("\n    Remove-Item -LiteralPath '{quoted}' -Force{recurse}")
            })
            .collect::<String>();
        message = strings(
            locale,
            "journal.setup.identity.windows",
            [("error", rendered_error.as_str()), ("commands", &commands)],
        );
    }
    if let Some(location_error) = recovery_error {
        let rendered_location = location_error.render(locale);
        message = strings(
            locale,
            "journal.setup.identity.locations",
            [
                ("error", rendered_error.as_str()),
                ("location_error", rendered_location.as_str()),
            ],
        );
    }
    if jsonl {
        let mut emitter = JsonlEmitter::new(stdout);
        let _ = emitter.emit(
            events::EventType::StepFailed,
            &utc_now(),
            serde_json::Map::from_iter([
                ("step".into(), serde_json::json!("identity")),
                ("duration_ms".into(), serde_json::json!(0)),
                (
                    "error".into(),
                    serde_json::json!({
                        "code": code,
                        "message": message,
                        "details": error.to_string(),
                        "remedy": recovery
                            .iter()
                            .map(|(path, _)| path.display().to_string())
                            .collect::<Vec<_>>(),
                        "exit_code": 2,
                    }),
                ),
            ]),
        );
        let _ = emitter.emit(
            events::EventType::SetupCompleted,
            &utc_now(),
            serde_json::Map::from_iter([
                ("status".into(), serde_json::json!("failed")),
                ("failed_step".into(), serde_json::json!("identity")),
                ("duration_ms".into(), serde_json::json!(0)),
            ]),
        );
    } else {
        let _ = writeln!(stderr, "{message}");
    }
    ExitCode::from(2)
}

fn resolve_identity_root(
    executable_dir: &std::path::Path,
    project_root: &std::path::Path,
) -> PathBuf {
    resolve_identity_root_from_executable_dir(executable_dir)
        .unwrap_or_else(|| project_root.to_path_buf())
}

fn allows_recognized_legacy_path_shadow(
    platform: PlatformTag,
    executable_dir: &std::path::Path,
    artifacts: &ArtifactBindingEvidence,
    legacy_transition: bool,
) -> bool {
    matches!(platform, PlatformTag::Linux)
        && executable_dir == std::path::Path::new("/usr/bin")
        && legacy_transition
        && matches!(artifacts, ArtifactBindingEvidence::LegacyUnguarded)
}

fn admit_setup_identity(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    project_root: &std::path::Path,
    resolved: &args::ResolvedSetup,
    validate_wrapper_journal: bool,
    accept_prepared_retarget: bool,
) -> Result<SetupIdentityAdmission, IdentityError> {
    let root = resolve_identity_root(executable_dir, project_root);
    let root_token = root_token_from_path(&root)?;
    let namespace = namespace_name(PlatformTag::current(), &root_token);
    let manifest = legacy_manifest_evidence(&manifest_path(&resolved.journal_path));
    let owner = OwnerBase::at_home(home_dir.to_path_buf(), PlatformTag::current())?;
    let admitted_retry = load_installation_binding(&owner, &root_token).is_ok();
    let artifacts = gather_setup_artifact_evidence(
        home_dir,
        &namespace,
        admitted_retry
            || matches!(
                manifest,
                solstone_core_installation_identity::LegacyManifestEvidence::ValidProviderlessSchemaV1
            ),
    );
    if std::env::var_os("HOME").is_some_and(|home| std::path::Path::new(&home) == home_dir)
        && legacy_launcher::validate_effective_path(home_dir, project_root, executable_dir).is_err()
        && !allows_recognized_legacy_path_shadow(
            PlatformTag::current(),
            executable_dir,
            artifacts.artifacts(),
            artifacts.legacy_transition(),
        )
    {
        return Err(IdentityError::AdmissionRefused(
            "PATH resolves outside the V2 installation",
        ));
    }
    if !home_dir.exists()
        && matches!(artifacts.artifacts(), ArtifactBindingEvidence::Fresh)
        && matches!(
            manifest,
            solstone_core_installation_identity::LegacyManifestEvidence::Absent
        )
    {
        std::fs::create_dir_all(home_dir).map_err(|source| IdentityError::Io {
            operation: "create setup home directory",
            source,
        })?;
    }
    let journal_is_explicit = matches!(resolved.journal_source.as_str(), "cli" | "env");
    let request = SetupAdmissionRequest {
        owner,
        root_token,
        journal_token: journal_token_from_path(&resolved.journal_path)?,
        journal_is_explicit,
        accept_prepared_retarget,
        legacy_manifest: manifest,
        artifacts: artifacts.artifacts().clone(),
    };
    let admission = admit_setup_with_effective_journal_validator(request, &|token| {
        refuse_journal_in_program_folder(&token.to_path_buf(), executable_dir)?;
        if validate_wrapper_journal {
            validate_effective_wrapper_journal(token)?;
        }
        Ok(())
    })?;
    let mut repair_steps = artifacts.repair_steps(admission.binding());
    if journal_is_explicit {
        let expected_journal = admission.effective_journal().to_path_buf();
        let persisted_journal = user_config::read_user_config(&config_path(home_dir))
            .get("journal")
            .map(PathBuf::from);
        if persisted_journal
            .as_ref()
            .is_some_and(|saved| saved != &expected_journal)
            && !repair_steps.contains(&StepName::Journal)
        {
            repair_steps.push(StepName::Journal);
        }
    }
    if wrapper_targets_drifted(home_dir, executable_dir) {
        // A version swap since the last setup run: the wrapper's own
        // `SOL_BIN=` still names the old build even though identity admission
        // above found nothing wrong (same namespace, same guard). Force the
        // wrapper, service, and project skills steps so the owner ends up on
        // the build they just installed instead of wrappers, service, or
        // journal skill links silently left pointed at the old one.
        for step in [
            StepName::Wrapper,
            StepName::Service,
            StepName::SkillsJournal,
        ] {
            if !repair_steps.contains(&step) {
                repair_steps.push(step);
            }
        }
    }
    let legacy_replacement = artifacts.legacy_transition();
    Ok(SetupIdentityAdmission {
        admission,
        repair_steps,
        legacy_replacement,
    })
}

pub(crate) fn validate_effective_wrapper_journal(
    journal: &JournalToken,
) -> Result<(), IdentityError> {
    wrapper::validate_journal_path_for_wrapper(&journal.to_path_buf()).map_err(|_| {
        IdentityError::AdmissionRefused(
            "effective journal path cannot be represented safely in managed wrappers",
        )
    })
}

fn admit_clean_identity(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    project_root: &std::path::Path,
) -> Result<CleanUninstallSession, IdentityError> {
    let root = resolve_identity_root(executable_dir, project_root);
    let root_token = root_token_from_path(&root)?;
    let namespace = namespace_name(PlatformTag::current(), &root_token);
    admit_clean_uninstall(CleanUninstallRequest {
        owner: OwnerBase::at_home(home_dir.to_path_buf(), PlatformTag::current())?,
        root_token,
        artifacts: gather_artifact_evidence(home_dir, &namespace),
    })
}

pub fn run_owner_setup(
    args: SetupArgs,
    home_dir: PathBuf,
    executable_dir: PathBuf,
    seams: Seams,
) -> ExitCode {
    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let stdin_is_tty = io::stdin().is_terminal();
    let stdout_is_tty = io::stdout().is_terminal();
    let mut stdout = io::stdout().lock();
    // The model step streams child stderr from a reader thread. Holding the
    // global stderr lock across setup would block that thread until setup
    // returned, while setup waits for the child: a progress-pipe deadlock.
    let mut stderr = io::stderr();
    run_owner_setup_with_io(
        args,
        home_dir,
        executable_dir,
        current_dir,
        stdin_is_tty,
        stdout_is_tty,
        seams,
        &mut stdout,
        &mut stderr,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_owner_setup_with_io<W: Write, E: Write>(
    args: SetupArgs,
    home_dir: PathBuf,
    executable_dir: PathBuf,
    current_dir: PathBuf,
    stdin_is_tty: bool,
    stdout_is_tty: bool,
    seams: Seams,
    stdout: &mut W,
    stderr: &mut E,
) -> ExitCode {
    run_owner_setup_with_io_with_resolution_env(
        args,
        home_dir,
        executable_dir,
        current_dir,
        env::var("SOLSTONE_JOURNAL").ok(),
        env::var("JOURNAL_VARIANT").ok(),
        stdin_is_tty,
        stdout_is_tty,
        seams,
        stdout,
        stderr,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_owner_setup_with_io_with_resolution_env<W: Write, E: Write>(
    args: SetupArgs,
    home_dir: PathBuf,
    executable_dir: PathBuf,
    current_dir: PathBuf,
    journal_env: Option<String>,
    journal_variant_env: Option<String>,
    stdin_is_tty: bool,
    stdout_is_tty: bool,
    mut seams: Seams,
    stdout: &mut W,
    stderr: &mut E,
) -> ExitCode {
    let receipt_executable_dir = executable_dir.clone();
    // Setup's `project_root` is a REPOSITORY root wherever there is one: the
    // wrapper step joins `.venv/bin` onto it and reads `.git` beside it to
    // recognise a worktree, and neither is true of the payload root the
    // installation resolver returns inside a checkout. Asking for the checkout
    // first restores the value this had when the two roots were the same
    // directory, in all three layouts.
    let project_root = resolve_checkout_root_from_executable_dir(&executable_dir)
        .or_else(|| resolve_installation_root_from_executable_dir(&executable_dir))
        .unwrap_or_else(|| executable_dir.clone());
    // Asked by name rather than derived from `project_root`, so this keeps
    // answering the right question if that fallback chain ever changes.
    let is_source_checkout = resolve_checkout_root_from_executable_dir(&executable_dir).is_some();
    let resolution = ResolutionContext {
        home_dir: home_dir.clone(),
        current_dir: current_dir.clone(),
        journal_env,
        journal_variant_env,
        is_source_checkout,
    };
    if args.clean_uninstall {
        if let Some(message) = clean_uninstall_refusal(&args) {
            let _ = writeln!(stderr, "{message}");
            return ExitCode::from(2);
        }
        let identity_root = resolve_identity_root(&executable_dir, &project_root);
        let root_token = match root_token_from_path(&identity_root) {
            Ok(token) => token,
            Err(error) => {
                let _ = writeln!(
                    stderr,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.clean.preflight.failed",
                        [("error", &error.render(solstone_core_cli_copy::cli_locale()))]
                    )
                );
                return ExitCode::from(1);
            }
        };
        let owner = match OwnerBase::at_home(home_dir.clone(), PlatformTag::current()) {
            Ok(owner) => owner,
            Err(error) => {
                let _ = writeln!(
                    stderr,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.clean.preflight.failed",
                        [("error", &error.render(solstone_core_cli_copy::cli_locale()))]
                    )
                );
                return ExitCode::from(1);
            }
        };
        let preflight =
            match clean_uninstall_preflight(&owner, &root_token, &config_path(&home_dir)) {
                Ok(preflight) => preflight,
                Err(reason) => {
                    let _ = writeln!(
                        stderr,
                        "{}",
                        solstone_core_cli_copy::display(
                            "journal.cli.setup.clean.refused",
                            [("reason", &reason)]
                        )
                    );
                    return ExitCode::from(1);
                }
            };
        if preflight.state == CleanUninstallPreflightState::AlreadyComplete {
            let outcome =
                CleanUninstallOutcome::already_complete(preflight.journal_path, owner.platform());
            if let Some(journal) = &outcome.journal_path {
                let _ = writeln!(
                    stdout,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.clean.journal.line",
                        [("path", &journal.display())]
                    )
                );
            }
            for result in &outcome.results {
                let path = result.path.as_deref().map_or_else(
                    || {
                        format!(
                            "<{}>",
                            solstone_core_cli_copy::text("journal.cli.setup.clean.no.owned.path")
                        )
                    },
                    |path| path.display().to_string(),
                );
                let _ = writeln!(
                    stdout,
                    "{} {} [{}] {}",
                    result.state.as_str(),
                    result.name,
                    result.mark.as_str(),
                    path
                );
            }
            let _ = writeln!(stdout, "{}", outcome.message);
            return ExitCode::SUCCESS;
        }
        if preflight.state == CleanUninstallPreflightState::NoBinding {
            let _ = writeln!(
                stderr,
                "{}",
                solstone_core_cli_copy::text("journal.cli.setup.clean.no.binding")
            );
            return ExitCode::from(1);
        }
        // Computed before `executable_dir` moves into the clean-uninstall context below.
        let clean_namespace = setup_identity_namespace(&executable_dir, &project_root);
        let clean_session = match admit_clean_identity(&home_dir, &executable_dir, &project_root) {
            Ok(session) => session,
            Err(error) => {
                return report_identity_failure(
                    false,
                    stdout,
                    stderr,
                    &error,
                    &home_dir,
                    &executable_dir,
                    setup_identity_namespace(&executable_dir, &project_root).as_deref(),
                );
            }
        };
        let recognition_dirs = match (seams.recognition_dirs)() {
            Ok(dirs) => dirs,
            Err(error) => {
                let _ = writeln!(
                    stderr,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.clean.preflight.failed",
                        [("error", &error)]
                    )
                );
                return ExitCode::from(1);
            }
        };
        let clean_plan = clean_session.plan().clone();
        let mut protected_journals = preflight.protected_journals;
        for journal in &clean_plan.protected_journals {
            protected_journals.insert(journal.to_path_buf());
        }
        let admitted_plan = clean_plan.clone();
        let identity_executable_dir = executable_dir.clone();
        let mut clean_session = Some(clean_session);
        // Windows service commands reload the binding under the identity locks, so the
        // service child would wait on this process until its timeout. Release the hold
        // for the child, then re-admit and require the same plan before removing more.
        let mut identity_hold = |hold: IdentityHold| -> Result<(), String> {
            if !cfg!(windows) {
                return Ok(());
            }
            match hold {
                IdentityHold::Release => {
                    clean_session = None;
                    Ok(())
                }
                IdentityHold::Reacquire => {
                    let session =
                        admit_clean_identity(&home_dir, &identity_executable_dir, &project_root)
                            .map_err(|error| {
                                solstone_core_cli_copy::display(
                                    "journal.cli.setup.clean.readmit.failed",
                                    [(
                                        "error",
                                        &error.render(solstone_core_cli_copy::cli_locale()),
                                    )],
                                )
                            })?;
                    if session.plan() != &admitted_plan {
                        return Err(solstone_core_cli_copy::text(
                            "journal.cli.setup.clean.changed.during.service",
                        ));
                    }
                    clean_session = Some(session);
                    Ok(())
                }
            }
        };
        let journal = clean_plan.binding.journal_token.to_path_buf();
        let artifact_evidence = gather_artifact_evidence(&home_dir, &clean_plan.binding.namespace);
        let mut clean = CleanUninstallContext {
            journal_path: journal.clone(),
            home_dir: home_dir.clone(),
            config_path: config_path(&home_dir),
            manifest_path: manifest_path(&journal),
            plan: clean_plan,
            protected_journals,
            registry_known: preflight.registry_known,
            platform: PlatformTag::current(),
            bundled_user_skill: project_root.join("solstone/talent/solstone"),
            artifact_evidence,
            curdir: current_dir,
            executable_dir: executable_dir.clone(),
            recognition_dirs,
            // Windows can also answer that it can't tell. That isn't a stopped journal.
            journal_running: |journal| supervisor_liveness(journal) != SupervisorLiveness::Down,
            yes: args.yes,
            stdin_is_tty,
            confirm: seams.confirm_clean_uninstall.as_mut(),
            runner: seams.runner.as_mut(),
            identity_hold: &mut identity_hold,
        };
        if !clean.yes && clean.stdin_is_tty && clean_uninstall_has_managed_paths(&clean) {
            for line in clean_uninstall_confirmation_lines(&clean) {
                let _ = writeln!(stdout, "{line}");
            }
        }
        let outcome = run_clean_uninstall(&mut clean);
        // Report each structured cleanup result, including preserved targets.
        if let Some(journal) = &outcome.journal_path {
            let _ = writeln!(
                stdout,
                "{}",
                solstone_core_cli_copy::display(
                    "journal.cli.setup.clean.journal.line",
                    [("path", &journal.display())]
                )
            );
        }
        let total = outcome.results.len();
        for (index, result) in outcome.results.iter().enumerate() {
            let step = index + 1;
            let _ = writeln!(
                stdout,
                "{}",
                solstone_core_cli_copy::display(
                    "journal.cli.setup.clean.step.running",
                    [("step", &step), ("total", &total), ("name", &result.name),]
                )
            );
            let detail = match (&result.path, &result.reason) {
                // Several folders share a step name, so a failure says which one.
                (Some(path), Some(reason))
                    if result.state == clean_uninstall::CleanUninstallState::Failed =>
                {
                    format!("{}: {reason}", path.display())
                }
                (_, Some(reason)) => reason.clone(),
                (Some(path), None) => path.display().to_string(),
                (None, None) => String::new(),
            };
            if detail.is_empty() {
                let _ = writeln!(
                    stdout,
                    "[step {step}/{total}] {} {} [{}]",
                    result.state.as_str(),
                    result.name,
                    result.mark.as_str()
                );
            } else {
                let _ = writeln!(
                    stdout,
                    "[step {step}/{total}] {} {} [{}]: {detail}",
                    result.state.as_str(),
                    result.name,
                    result.mark.as_str()
                );
            }
        }
        let _ = writeln!(stdout, "{}", outcome.message);
        drop(clean);
        if outcome.exit_code == 0
            && !outcome
                .results
                .iter()
                .any(|result| result.state == clean_uninstall::CleanUninstallState::Failed)
            && let Err(error) = clean_session
                .take()
                .expect("a successful clean uninstall holds its identity admission")
                .commit_tombstone()
        {
            return report_identity_failure(
                false,
                stdout,
                stderr,
                &error,
                &home_dir,
                &executable_dir,
                clean_namespace.as_deref(),
            );
        }
        return ExitCode::from(outcome.exit_code as u8);
    }
    if cfg!(unix) && args.initial_start_at_sign_in.is_some() {
        let _ = writeln!(
            stderr,
            "{}",
            solstone_core_cli_copy::text("journal.cli.setup.error.sign.in.windows.only")
        );
        return ExitCode::from(2);
    }
    let resolved = resolve_setup(&args, &resolution);
    #[cfg(unix)]
    if !resolved.should_short_circuit()
        && solstone_core_system::storage_privacy::drive_cannot_run_journal(&resolved.journal_path)
    {
        return report_drive_cannot_run(args.jsonl, stdout, stderr);
    }
    let mode = resolve_mode(&args, stdin_is_tty, stdout_is_tty);
    if !resolved.should_short_circuit()
        && !args.skip_wrapper
        && let Err(error) = wrapper::validate_wrapper_pair(&resolved.journal_path, &executable_dir)
    {
        let _ = writeln!(
            stderr,
            "{}",
            solstone_core_cli_copy::display(
                "journal.cli.setup.error.refused.before.mutation",
                [("error", &error)]
            )
        );
        return ExitCode::from(1);
    }
    #[cfg(windows)]
    let windows_retarget_snapshot = if resolved.should_short_circuit() {
        None
    } else {
        let cfg_path = config_path(&home_dir);
        let prev_config = match user_config::snapshot_user_config(&cfg_path) {
            Ok(bytes) => bytes,
            Err(error) => {
                let _ = writeln!(
                    stderr,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.retarget.config.unreadable",
                        [("error", &error)]
                    )
                );
                return ExitCode::from(1);
            }
        };
        let root = resolve_identity_root(&executable_dir, &project_root);
        let prev_binding = root_token_from_path(&root).ok().and_then(|root_token| {
            OwnerBase::at_home(home_dir.clone(), PlatformTag::current())
                .ok()
                .and_then(|owner| load_installation_binding(&owner, &root_token).ok())
        });
        Some((prev_binding, prev_config))
    };
    let mut effective_resolved = resolved.clone();
    let (mut admission, identity_guard_repair_steps, legacy_replacement) = if resolved
        .should_short_circuit()
    {
        (None, Vec::new(), false)
    } else {
        let identity_admission = match admit_setup_identity(
            &home_dir,
            &executable_dir,
            &project_root,
            &resolved,
            !args.skip_wrapper,
            cfg!(windows) && args.accept_existing_journal,
        ) {
            Ok(admission) => admission,
            Err(error) => {
                return report_identity_failure(
                    args.jsonl,
                    stdout,
                    stderr,
                    &error,
                    &home_dir,
                    &executable_dir,
                    setup_identity_namespace(&executable_dir, &project_root).as_deref(),
                );
            }
        };
        #[allow(unused_mut)]
        let mut admitted = identity_admission.admission;
        let effective_journal = admitted.effective_journal().to_path_buf();
        if effective_journal != effective_resolved.journal_path {
            effective_resolved.journal_path = effective_journal.clone();
            if let Some(serde_json::Value::Object(journal)) =
                effective_resolved.args_resolved.get_mut("journal")
            {
                journal.insert("value".into(), serde_json::json!(effective_journal));
            }
        }
        if !args.skip_wrapper
            && let Err(error) = wrapper::validate_wrapper_pair(&effective_journal, &executable_dir)
        {
            #[cfg(windows)]
            if let Some((Some(ref prev_binding), _)) = windows_retarget_snapshot
                && prev_binding.journal_token != admitted.binding().journal_token
                && let Err(rollback_error) =
                    admitted.retarget_journal(prev_binding.journal_token.clone())
            {
                let _ = writeln!(
                    stderr,
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.retarget.rollback.failed",
                        [("error", &rollback_error)]
                    )
                );
            }
            let _ = writeln!(
                stderr,
                "{}",
                solstone_core_cli_copy::display(
                    "journal.cli.setup.error.refused.before.mutation",
                    [("error", &error)]
                )
            );
            return ExitCode::from(1);
        }
        (
            Some(admitted),
            identity_admission.repair_steps,
            identity_admission.legacy_replacement,
        )
    };
    #[cfg(windows)]
    let windows_retarget = windows_retarget_snapshot.and_then(|(prev_binding, prev_config)| {
        let prev = prev_binding?;
        let admitted = admission.as_ref()?.binding();
        if prev.journal_token != admitted.journal_token {
            Some((prev, admitted.journal_token.clone(), prev_config))
        } else {
            None
        }
    });
    if resolved.should_short_circuit()
        && let Err(error) =
            refuse_journal_in_program_folder(&resolved.journal_path, &executable_dir)
    {
        return report_identity_failure(
            args.jsonl,
            stdout,
            stderr,
            &error,
            &home_dir,
            &executable_dir,
            setup_identity_namespace(&executable_dir, &project_root).as_deref(),
        );
    }
    if !args.jsonl && resolved.should_short_circuit() {
        let plan_context = SetupContext {
            args: &args,
            resolved: &effective_resolved,
            mode,
            home_dir: home_dir.clone(),
            config_path: config_path(&home_dir),
            journal_path: effective_resolved.journal_path.clone(),
            current_dir: resolution.current_dir.clone(),
            project_root: project_root.clone(),
            install_bin_dir: executable_dir.clone(),
            manifest_path: manifest_path(&effective_resolved.journal_path),
            stdin_is_tty,
            stdout_is_tty,
            now: utc_now,
            runner: seams.runner.as_mut(),
            prompt: seams.prompt.as_mut(),
            events: None,
            wrapper_backup_dir: None,
            service_ops: seams.service_ops.as_mut(),
            already_keeps_journal_probe: seams.already_keeps_journal_probe,
            is_macos: cfg!(target_os = "macos"),
            check_report_builder: seams.check_report_builder.as_ref(),
            installation_admission: None,
            identity_guard_repair_steps: Vec::new(),
            legacy_replacement: false,
            service_install_exit: None,
        };
        for line in render_plan(&plan_context, args.dry_run) {
            let _ = writeln!(stdout, "{line}");
        }
        let _ = writeln!(
            stdout,
            "{}",
            solstone_core_cli_copy::text("journal.cli.setup.plan.identity.admission")
        );
    }
    #[cfg(windows)]
    let rollback_project_root = project_root.clone();
    #[cfg(windows)]
    let rollback_executable_dir = executable_dir.clone();
    let (outcome, _service_install_exit) = {
        let mut jsonl = args.jsonl.then(|| JsonlEmitter::new(&mut *stdout));
        let mut context = SetupContext {
            args: &args,
            resolved: &effective_resolved,
            mode,
            home_dir: home_dir.clone(),
            config_path: config_path(&home_dir),
            journal_path: effective_resolved.journal_path.clone(),
            current_dir: resolution.current_dir.clone(),
            project_root,
            install_bin_dir: executable_dir,
            manifest_path: manifest_path(&effective_resolved.journal_path),
            stdin_is_tty,
            stdout_is_tty,
            now: utc_now,
            runner: seams.runner.as_mut(),
            prompt: seams.prompt.as_mut(),
            events: jsonl.as_mut().map(|emitter| emitter as &mut dyn EventSink),
            wrapper_backup_dir: None,
            service_ops: seams.service_ops.as_mut(),
            already_keeps_journal_probe: seams.already_keeps_journal_probe,
            is_macos: cfg!(target_os = "macos"),
            check_report_builder: seams.check_report_builder.as_ref(),
            installation_admission: admission.take(),
            identity_guard_repair_steps,
            legacy_replacement,
            service_install_exit: None,
        };
        let outcome = run_setup(&mut context, &step_specs());
        let service_install_exit = context.service_install_exit;
        (outcome, service_install_exit)
    };
    #[cfg(windows)]
    if let Some((prev_binding, new_journal_token, prev_config)) = windows_retarget
        && should_rollback_windows_retarget(
            true,
            outcome.exit_code,
            outcome.models_only_failure,
            _service_install_exit,
        )
        && let Err(rollback_error) = rollback_windows_retarget(
            &home_dir,
            &rollback_executable_dir,
            &rollback_project_root,
            &prev_binding,
            &new_journal_token,
            prev_config.as_deref(),
        )
    {
        let _ = writeln!(
            stderr,
            "{}",
            solstone_core_cli_copy::display(
                "journal.cli.setup.retarget.rollback.failed",
                [("error", &rollback_error)]
            )
        );
    }
    if outcome.exit_code == 0
        && !args.dry_run
        && !args.explain
        && let Err(error) = write_package_install_receipt(&home_dir, &receipt_executable_dir)
    {
        let _ = writeln!(
            stderr,
            "{}",
            solstone_core_cli_copy::display(
                "journal.cli.setup.warning.package.receipt",
                [("error", &error)]
            )
        );
    }
    if let Some(dead_end) = outcome.dead_end {
        if args.jsonl
            && let (Some(step_name), Some(error_code)) = (dead_end.step_name, dead_end.error_code)
        {
            let mut emitter = JsonlEmitter::new(&mut *stdout);
            let _ = emitter.emit(
                events::EventType::StepFailed,
                &utc_now(),
                serde_json::Map::from_iter([
                    ("step".into(), serde_json::json!(step_name.as_str())),
                    ("duration_ms".into(), serde_json::json!(0)),
                    (
                        "error".into(),
                        serde_json::json!({
                            "code": error_code,
                            "message": dead_end.message,
                            "details": "",
                            "exit_code": outcome.exit_code,
                        }),
                    ),
                ]),
            );
            let _ = emitter.emit(
                events::EventType::SetupCompleted,
                &utc_now(),
                serde_json::Map::from_iter([
                    ("status".into(), serde_json::json!("failed")),
                    ("failed_step".into(), serde_json::json!(step_name.as_str())),
                    ("duration_ms".into(), serde_json::json!(outcome.duration_ms)),
                ]),
            );
        } else {
            let _ = writeln!(stderr, "{}", dead_end.message);
        }
    }
    ExitCode::from(setup_exit_code(
        args.installer_transaction,
        outcome.exit_code,
        outcome.models_only_failure,
    ) as u8)
}

#[cfg(windows)]
fn rollback_windows_retarget(
    home_dir: &std::path::Path,
    executable_dir: &std::path::Path,
    project_root: &std::path::Path,
    prev_binding: &InstallationBinding,
    new_journal_token: &JournalToken,
    prev_config: Option<&[u8]>,
) -> Result<(), String> {
    let mut errors = Vec::new();
    let root = resolve_identity_root(executable_dir, project_root);
    let identity_result = (|| -> Result<(), String> {
        let root_token = root_token_from_path(&root).map_err(|e| e.to_string())?;
        let owner = OwnerBase::at_home(home_dir.to_path_buf(), PlatformTag::current())
            .map_err(|e| e.to_string())?;
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let mut admission = solstone_core_installation_identity::admit_journal_relocation(
            SetupAdmissionRequest {
                owner,
                root_token,
                journal_token: new_journal_token.clone(),
                journal_is_explicit: false,
                accept_prepared_retarget: false,
                legacy_manifest:
                    solstone_core_installation_identity::LegacyManifestEvidence::Absent,
                artifacts: gather_setup_artifact_evidence(home_dir, &namespace, true)
                    .artifacts()
                    .clone(),
            },
            &|token| refuse_journal_in_program_folder(&token.to_path_buf(), executable_dir),
        )
        .map_err(|e| e.to_string())?;
        let prev_guard =
            solstone_core_installation_identity::GuardFields::from_binding(prev_binding);
        let cur_guard =
            solstone_core_installation_identity::GuardFields::from_binding(admission.binding());
        if !cur_guard.same_identity(&prev_guard)
            || admission.binding().journal_token != *new_journal_token
        {
            return Ok(());
        }
        admission
            .retarget_journal(prev_binding.journal_token.clone())
            .map_err(|e| e.to_string())?;
        if let Err(error) = user_config::restore_user_config(&config_path(home_dir), prev_config) {
            errors.push(format!("config.toml: {error}"));
        }
        Ok(())
    })();
    if let Err(error) = identity_result {
        errors.push(format!("identity: {error}"));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

fn setup_exit_code(installer_transaction: bool, exit_code: i32, models_only_failure: bool) -> i32 {
    if models_only_failure {
        INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE
    } else if installer_transaction && exit_code != 0 {
        // Crossing into `run_setup` means setup may have mutated owner state.
        // The archive installer may roll back only failures returned before
        // this boundary; code 3 is its explicit leave-the-candidate marker.
        3
    } else if exit_code == INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE {
        // A child may coincidentally use 80. Reserve it for the model step so
        // the platform installer never shows the wrong recovery command.
        1
    } else {
        exit_code
    }
}

pub fn run_owner_args(
    argv: &[OsString],
    home_dir: PathBuf,
    executable_dir: PathBuf,
    seams: Seams,
) -> ExitCode {
    let locale = solstone_core_cli_copy::cli_locale();
    match args::parse_args_at_for(
        locale,
        argv,
        &env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    ) {
        Ok(args) => run_owner_setup(args, home_dir, executable_dir, seams),
        Err(error) => {
            eprint!(
                "{}",
                solstone_core_cli_copy::render_for(locale, "journal.cli.host.setup.usage", &[])
            );
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.host.setup.error",
                    [("detail", &error.0)]
                )
            );
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
fn native_windows_setup_home(
    home_env: Option<&std::ffi::OsStr>,
    profile_home: Option<&std::path::Path>,
) -> Result<PathBuf, solstone_core_journal::HomeError> {
    // Match the public journal path reader. This is configuration placement,
    // not installation identity: OwnerBase remains the provider authority.
    solstone_core_journal::discover_home(home_env, profile_home)
}

pub fn run_owner_setup_native(args: SetupArgs) -> ExitCode {
    #[cfg(not(windows))]
    let home_dir = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(windows)]
    let home_dir = {
        match solstone_core_journal::discover_current_home() {
            Ok(home) => home,
            Err(_) => {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::text("journal.cli.setup.error.home.dir")
                );
                return ExitCode::from(1);
            }
        }
    };
    let executable_dir = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    run_owner_setup(
        args,
        home_dir,
        executable_dir.clone(),
        Seams {
            runner: Box::new(ProcessCommandRunner),
            service_ops: Box::new(NativeServiceOps::new(&executable_dir)),
            check_report_builder: Box::new(NativeCheckReportBuilder),
            already_keeps_journal_probe: native_already_keeps_journal_probe,
            prompt: Box::new(TerminalPrompt),
            recognition_dirs: Box::new(
                solstone_core_system::recognition_dirs::account_recognition_dirs,
            ),
            confirm_clean_uninstall: Box::new(terminal_confirm),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::parse_args_at;
    use crate::identity_evidence::gather_artifact_evidence;
    #[cfg(unix)]
    use crate::identity_evidence::gather_wrapper_artifact_evidence;
    use crate::manifest::{SetupManifest, write_manifest};
    use crate::steps::service_artifact_path;
    use crate::steps::{CommandOutput, CommandRequest};
    #[cfg(unix)]
    use crate::wrapper::{
        WrapperEnvironment, provision_wrappers, wrapper_lock, wrapper_paths,
        write_wrappers_atomically_with,
    };
    use solstone_core_installation_identity::{
        ArtifactBindingEvidence, OwnerBase, PlatformTag, journal_token_from_path, namespace_name,
        root_token_from_path,
    };
    use solstone_core_installation_identity::{
        GuardFields, LegacyManifestEvidence, SetupAdmissionRequest, admit_setup,
    };
    #[cfg(unix)]
    use solstone_core_installation_identity::{LifecycleState, decode_record, encode_record};
    use std::collections::VecDeque;
    use std::fs;
    #[cfg(unix)]
    use std::io;
    use std::ops::Deref;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn model_failure_exit_code_cannot_be_spoofed_by_another_child() {
        assert_eq!(setup_exit_code(false, 80, false), 1);
        assert_eq!(setup_exit_code(true, 80, false), 3);
        assert_eq!(setup_exit_code(false, 80, true), 80);
        assert_eq!(setup_exit_code(true, 80, true), 80);
    }

    #[test]
    fn native_windows_setup_home_uses_profile_when_home_is_absent() {
        let profile = std::env::temp_dir().join("setup owner ü");
        let home = native_windows_setup_home(None, Some(&profile)).unwrap();
        assert_eq!(home, profile);
        assert_eq!(
            config_path(&home),
            profile.join(".config/solstone/config.toml")
        );
        assert_eq!(user_config::default_journal(&home), profile.join("journal"));
    }

    #[test]
    fn native_windows_setup_home_preserves_explicit_home_precedence() {
        let explicit = std::env::temp_dir().join("explicit setup owner");
        let profile = std::env::temp_dir().join("different profile");
        assert_eq!(
            native_windows_setup_home(Some(explicit.as_os_str()), Some(&profile)).unwrap(),
            explicit
        );
        assert!(
            native_windows_setup_home(Some(std::ffi::OsStr::new("~unresolved")), Some(&profile))
                .is_err()
        );
    }

    #[test]
    fn native_windows_setup_home_refuses_missing_home_and_profile() {
        assert_eq!(
            native_windows_setup_home(None, None),
            Err(solstone_core_journal::HomeError::Unavailable)
        );
    }

    struct Runner(VecDeque<CommandOutput>);
    impl CommandRunner for Runner {
        fn run(&mut self, _request: &CommandRequest) -> Result<CommandOutput, String> {
            Ok(self.0.pop_front().unwrap_or(CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            }))
        }
    }

    struct ServiceArtifactRunner {
        artifact_path: PathBuf,
    }

    impl ServiceArtifactRunner {
        fn new(artifact_path: PathBuf) -> Self {
            Self { artifact_path }
        }
    }

    impl CommandRunner for ServiceArtifactRunner {
        fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
            if request
                .args
                .starts_with(&["journal".into(), "service".into(), "install".into()])
            {
                let mut environment = std::collections::BTreeMap::new();
                for (argument, key) in [
                    (
                        "--installation-namespace",
                        "SOLSTONE_INSTALLATION_NAMESPACE",
                    ),
                    ("--installation-id", "SOLSTONE_INSTALLATION_ID"),
                    (
                        "--installation-generation",
                        "SOLSTONE_INSTALLATION_GENERATION",
                    ),
                    (
                        "--installation-journal-token",
                        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
                    ),
                ] {
                    let value = request
                        .args
                        .iter()
                        .position(|value| value == argument)
                        .and_then(|index| request.args.get(index + 1))
                        .ok_or_else(|| format!("missing {argument} from service install"))?;
                    environment.insert(key.to_owned(), value.clone());
                }
                fs::create_dir_all(
                    self.artifact_path
                        .parent()
                        .expect("service artifact parent"),
                )
                .map_err(|error| error.to_string())?;
                #[cfg(not(windows))]
                let content = environment
                    .iter()
                    .map(|(key, value)| format!("Environment=\"{key}={value}\""))
                    .collect::<Vec<_>>()
                    .join("\n")
                    .into_bytes();
                #[cfg(windows)]
                let content = {
                    use solstone_core_service_unit::{
                        WindowsServiceAction, WindowsTaskInput, encode_windows_task_xml,
                        render_windows_task_xml,
                    };
                    let guard =
                        solstone_core_installation_identity::parse_service_guard_environment(
                            &environment,
                        )
                        .map_err(|error| error.to_string())?
                        .ok_or("fixture service guard missing")?;
                    let action = WindowsServiceAction {
                        port: 5015,
                        journal: guard
                            .journal_token
                            .to_path_buf()
                            .to_string_lossy()
                            .into_owned(),
                        guard,
                    };
                    let xml = render_windows_task_xml(&WindowsTaskInput {
                        principal_sid: "S-1-5-21-1-2-3-1001",
                        command: request.program.to_str().unwrap(),
                        working_directory: &action.journal,
                        action: &action,
                        enabled: true,
                        starts_at_sign_in: true,
                    })
                    .map_err(str::to_owned)?;
                    encode_windows_task_xml(&xml).map_err(str::to_owned)?
                };
                fs::write(&self.artifact_path, content).map_err(|error| error.to_string())?;
            }
            Ok(CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    struct CountingRunner(Arc<AtomicUsize>);
    impl CommandRunner for CountingRunner {
        fn run(&mut self, _request: &CommandRequest) -> Result<CommandOutput, String> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Ok(CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    struct Service;
    impl ServiceOps for Service {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(false)
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(false)
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<(), String> {
            Ok(())
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<CommandOutput, String> {
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    struct HealthyService;
    impl ServiceOps for HealthyService {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(true)
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(true)
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<(), String> {
            Ok(())
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<CommandOutput, String> {
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    struct Check;
    impl CheckReportBuilder for Check {
        fn local_provider_readiness(&self, _journal: &Path) -> steps::LocalProviderReadiness {
            steps::LocalProviderReadiness::Ready
        }
    }

    struct Prompt;
    impl ExistingJournalPrompt for Prompt {
        fn accept_existing_journal(&mut self, _path: &Path) -> Result<bool, String> {
            Ok(false)
        }
    }

    fn no_probe(_context: &SetupContext<'_>) -> Result<bool, String> {
        Ok(false)
    }

    fn seams(outputs: Vec<CommandOutput>) -> Seams {
        Seams {
            runner: Box::new(Runner(outputs.into())),
            service_ops: Box::new(Service),
            check_report_builder: Box::new(Check),
            already_keeps_journal_probe: no_probe,
            prompt: Box::new(Prompt),
            recognition_dirs: Box::new(|| Ok(Vec::new())),
            confirm_clean_uninstall: Box::new(|| true),
        }
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn native_owner_fixture_is_scoped_and_restores_the_real_known_folder() {
        use solstone_core_installation_identity::{TestLocalAppData, owner_base};
        let fixture = tempfile::tempdir().unwrap();
        let real = owner_base().unwrap();
        assert_eq!(
            OwnerBase::at_home(fixture.path().to_path_buf(), PlatformTag::Windows).unwrap(),
            real
        );
        {
            let _outer = TestLocalAppData::new(fixture.path().join("outer"));
            let outer = owner_base().unwrap();
            assert!(outer.path().starts_with(fixture.path()));
            assert_eq!(
                std::thread::spawn(|| owner_base().unwrap()).join().unwrap(),
                real
            );
            let refusal = std::panic::catch_unwind(|| {
                let _inner = TestLocalAppData::new(fixture.path().join("inner"));
                assert_ne!(owner_base().unwrap(), outer);
                panic!("fixture unwind");
            });
            assert!(refusal.is_err());
            assert_eq!(owner_base().unwrap(), outer);
            assert!(
                !outer.path().exists(),
                "resolving a fixture creates no owner storage"
            );
        }
        assert_eq!(owner_base().unwrap(), real);
    }

    struct TestRoot {
        root: PathBuf,
        #[cfg(windows)]
        _local_app_data: solstone_core_installation_identity::TestLocalAppData,
    }

    impl TestRoot {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "solstone-core-setup-lib-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            let root = journal_token_from_path(&root.canonicalize().unwrap())
                .unwrap()
                .to_path_buf();
            #[cfg(windows)]
            let local_app_data = root.join("local-app-data");
            #[cfg(windows)]
            fs::create_dir_all(&local_app_data).unwrap();
            Self {
                root,
                #[cfg(windows)]
                _local_app_data: solstone_core_installation_identity::TestLocalAppData::new(
                    local_app_data,
                ),
            }
        }
    }

    impl Deref for TestRoot {
        type Target = Path;

        fn deref(&self) -> &Self::Target {
            &self.root
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn root(name: &str) -> TestRoot {
        TestRoot::new(name)
    }

    fn parsed(values: &[String], current_dir: &Path) -> SetupArgs {
        parse_args_at(
            &values
                .iter()
                .cloned()
                .map(OsString::from)
                .collect::<Vec<_>>(),
            current_dir,
        )
        .unwrap()
    }

    #[test]
    fn owner_boundary_prints_dead_end_or_emits_terminal_jsonl_events() {
        let root = root("dead-end");
        let home = root.join("home");
        let cwd = root.join("cwd");
        fs::create_dir_all(&cwd).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        let journal = root.join("journal-file");
        fs::write(&journal, "not a directory").unwrap();
        let doctor = CommandOutput {
            exit_code: 0,
            stdout: "{}".into(),
            stderr: String::new(),
            timed_out: false,
        };
        let args = parsed(
            &[
                "--yes".into(),
                "--installer-transaction".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &cwd,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            root.join("bin"),
            cwd.clone(),
            false,
            false,
            seams(vec![doctor]),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(
            exit,
            ExitCode::from(3),
            "an installer transaction must mark every failure after entering the setup run loop as potentially mutating"
        );
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            format!(
                "expected a directory at {}; got a regular file. Re-run with --journal <other-path>.\n",
                journal.display()
            )
        );

        let jsonl_doctor = CommandOutput {
            exit_code: 0,
            stdout: concat!(
                "{\"event\":\"doctor.started\"}\n",
                "{\"event\":\"check.completed\"}\n",
                "{\"event\":\"doctor.completed\",\"status\":\"ok\"}\n"
            )
            .into(),
            stderr: String::new(),
            timed_out: false,
        };
        let args = parsed(
            &[
                "--yes".into(),
                "--jsonl".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &cwd,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home,
            root.join("bin"),
            cwd,
            false,
            false,
            seams(vec![jsonl_doctor]),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(2));
        assert!(stderr.is_empty());
        let events = String::from_utf8(stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .collect::<Vec<_>>();
        let tail = &events[events.len() - 2..];
        assert_eq!(tail[0]["event"], "step.failed");
        assert_eq!(tail[0]["step"], "journal");
        assert_eq!(tail[0]["duration_ms"], 0);
        assert_eq!(tail[0]["error"]["code"], "journal_dir_invalid");
        assert_eq!(tail[1]["event"], "setup.completed");
        assert_eq!(tail[1]["status"], "failed");
        assert_eq!(tail[1]["failed_step"], "journal");
    }

    #[test]
    fn wrapper_worktree_detection_uses_executable_install_root_not_caller_directory() {
        let root = root("worktree-root");
        let executable_dir = root.join(".venv/bin");
        let home = root.join("home");
        let caller_dir = root.join("unrelated-caller");
        fs::create_dir_all(&executable_dir).unwrap();
        fs::create_dir_all(&caller_dir).unwrap();
        fs::write(
            root.join("pyproject.toml"),
            "[project]\nname = \"fixture\"\n",
        )
        .unwrap();
        fs::write(root.join(".git"), "gitdir: elsewhere\n").unwrap();
        // A checkout is recognised by its payload root carrying the three
        // layout anchors, not by a `solstone` package directory.
        for anchor in [
            solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
            solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
            solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
        ] {
            let path = root
                .join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT)
                .join(anchor);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, anchor).unwrap();
        }
        let args = parsed(
            &[
                "--yes".into(),
                "--skip-models".into(),
                "--skip-skills".into(),
                "--skip-service".into(),
            ],
            &caller_dir,
        );
        let doctor = CommandOutput {
            exit_code: 0,
            stdout: "{}".into(),
            stderr: String::new(),
            timed_out: false,
        };
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir,
            caller_dir,
            false,
            false,
            seams(vec![doctor]),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::SUCCESS);
        assert!(!home.join(".local/bin/solstone").exists());
        assert!(!home.join(".local/bin/journal").exists());
    }

    /// Missing identity is refused before setup creates owner storage or runs
    /// the child service command.
    #[test]
    fn clean_uninstall_refuses_before_destructive_steps_without_an_identity() {
        let root = root("clean-narration");
        let executable_dir = root.join(".venv/bin");
        let home = root.join("home");
        fs::create_dir_all(&executable_dir).unwrap();
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::write(home.join(".local/bin/solstone"), "#!/bin/sh\necho owner\n").unwrap();
        let args = parsed(&["--clean-uninstall".into(), "--yes".into()], &root);
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        // The journal resolves from the sandboxed HOME rather than from an
        // environment variable: `set_var` is process-global and racy under the
        // default test runner, and this assertion is about narration, not
        // about which journal was chosen.
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir,
            root.to_path_buf(),
            false,
            false,
            seams(vec![CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            }]),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(1));
        assert!(stdout.is_empty());
        assert!(!stderr.is_empty());
        assert!(
            home.join(".local/bin/solstone").exists(),
            "an owner-authored alias must never be removed"
        );
        assert!(
            !home
                .join(".local/share/solstone/installation-identity")
                .exists()
        );
    }

    /// A refusal that names no remedy is a dead end.
    ///
    /// Observed on an owner's machine 2026-08-31: the previous wording said
    /// only "Repair the managed wrapper/service artifacts or identity storage",
    /// and the sole route back was hand-removing paths nobody would guess.
    /// ⛔ `--clean-uninstall` is not the answer -- it runs the same admission and
    /// refuses in this exact state -- so the refusal has to carry the paths.
    #[test]
    fn a_refused_identity_admission_names_every_path_the_owner_must_clear() {
        let home_path = std::env::temp_dir().join("setup owner's 😀");
        let home = home_path.as_path();
        let namespace = "a".repeat(64);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let exit = report_identity_failure(
            false,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused("existing artifacts have no valid bootstrap evidence"),
            home,
            home,
            Some(namespace.as_str()),
        );
        let text = String::from_utf8(stderr).expect("stderr");
        assert!(
            !text.contains(".local/bin/journal"),
            "a refusal with no loaded binding must not name the journal wrapper unless branch 2 matches: {text}"
        );
        for (path, flag) in identity_recovery_paths(home, home, Some(namespace.as_str()), None)
            .expect("resolve recovery paths")
        {
            let command = if cfg!(windows) {
                let quoted = path.to_string_lossy().replace('\'', "''");
                let recurse = if flag == "-rf" { " -Recurse" } else { "" };
                format!("Remove-Item -LiteralPath '{quoted}' -Force{recurse}")
            } else {
                format!("rm {flag} {}", shell_quote(&path))
            };
            assert!(text.contains(&command), "missing command {command}: {text}");
        }
        assert!(
            text.contains("run `solstone journal setup` again"),
            "the remedy must say what to run afterwards; got:\n{text}"
        );
        // An owner who is not sure their journal is safe will not run the commands.
        assert!(
            text.contains("your journal itself is untouched"),
            "the remedy must state that the journal is untouched; got:\n{text}"
        );
        // Stopping the service first, so the removed unit is not left running --
        // and with this platform's own command. ⛔ A macOS owner must never be
        // handed `systemctl` next to an `rm` of a LaunchAgent plist.
        let (expected_stop, foreign_stop) = if cfg!(windows) {
            assert!(!text.contains("\n    rm "));
            assert!(!text.contains("launchctl"));
            assert!(text.contains("if it fails, stop here"));
            ("solstone journal service uninstall", "systemctl")
        } else if cfg!(target_os = "macos") {
            ("launchctl bootout", "systemctl")
        } else {
            (
                "systemctl --user disable --now solstone.service",
                "launchctl",
            )
        };
        assert!(
            text.contains(expected_stop),
            "the remedy must stop the service with this platform's command; got:\n{text}"
        );
        assert!(
            !text.contains(foreign_stop),
            "the remedy must not name another platform's service manager; got:\n{text}"
        );
        assert_eq!(format!("{exit:?}"), format!("{:?}", ExitCode::from(2)));
    }

    /// (l) Recovery names `~/.local/bin/journal` only for an unguarded wrapper
    /// whose target sits under this installation's `versions/` directory.
    #[cfg(unix)]
    #[test]
    fn identity_recovery_lists_an_unguarded_versioned_journal_wrapper() {
        let root = root("recovery-branch-2");
        let home = root.join("home");
        let journal = root.join("journal");
        fs::create_dir_all(&journal).unwrap();
        let prefix = root.join("prefix");
        let live = prefix.join("versions/1.0.0-aaaaaaaaaaaa/bin");
        fs::create_dir_all(&live).unwrap();
        std::os::unix::fs::symlink("versions/1.0.0-aaaaaaaaaaaa", prefix.join("current")).unwrap();
        let executable_dir = prefix.join("current/bin");
        let path = home.join(".local/bin/journal");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let body = crate::wrapper::render_wrapper_version(
            crate::wrapper::WrapperCommand::LegacyJournal,
            &journal,
            &prefix.join("versions/0.9.0-bbbbbbbbbbbb/bin/journal"),
            None,
            7,
        )
        .unwrap();
        fs::write(&path, &body).unwrap();
        let listed = identity_recovery_paths(&home, &executable_dir, None, None)
            .expect("resolve recovery paths");
        assert_eq!(listed[0].0, path);

        let guard = GuardFields {
            namespace: solstone_core_installation_identity::NamespaceName::parse(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap(),
            id: solstone_core_installation_identity::InstallationId::parse(
                "00112233445566778899aabbccddeeff",
            )
            .unwrap(),
            generation: solstone_core_installation_identity::Generation::new(1).unwrap(),
            journal_token: journal_token_from_path(&journal).unwrap(),
        };
        let guarded = crate::wrapper::render_wrapper_version(
            crate::wrapper::WrapperCommand::LegacyJournal,
            &journal,
            &prefix.join("versions/0.9.0-bbbbbbbbbbbb/bin/journal"),
            Some(&guard),
            8,
        )
        .unwrap();
        fs::write(&path, guarded).unwrap();
        let listed = identity_recovery_paths(&home, &executable_dir, None, None)
            .expect("resolve recovery paths");
        assert!(listed.iter().all(|(listed_path, _)| listed_path != &path));
    }

    /// (k) Setup is admitted after an owned journal wrapper has been retired.
    /// The PATH probe is the direct check: `~/.local/bin` then a directory
    /// whose only command is an unrelated `journal`.
    #[cfg(unix)]
    #[test]
    fn setup_is_admitted_after_an_owned_journal_wrapper_is_retired() {
        let root = root("admit-retired-journal");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal = root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&journal).unwrap();
        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &root,
        );
        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: root.to_path_buf(),
            journal_env: None,
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let resolved = resolve_setup(&args, &resolution);
        let first =
            admit_setup_identity(&home, &executable_dir, &root, &resolved, true, false).unwrap();
        let binding = first.admission.binding().clone();
        drop(first);
        let guard = GuardFields::from_binding(&binding);
        let path = home.join(".local/bin/journal");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            crate::wrapper::render_wrapper_version(
                crate::wrapper::WrapperCommand::LegacyJournal,
                &journal,
                &executable_dir.join("journal"),
                Some(&guard),
                8,
            )
            .unwrap(),
        )
        .unwrap();
        assert!(legacy_journal_belongs_to_this_installation(
            &home,
            &executable_dir,
            Some(&binding),
        ));
        fs::remove_file(&path).unwrap();
        admit_setup_identity(&home, &executable_dir, &root, &resolved, true, false).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_wrapper_drift_forces_skills_journal_without_home_skills() {
        use std::os::unix::fs::symlink;

        let root = root("wrapper-drift-skills-journal");
        let home = root.join("home");
        let journal = root.join("journal");
        let prefix = root.join("prefix");
        let old_dir = prefix.join("versions/2.0.123-aaaaaaaaaaaa");
        let new_dir = prefix.join("versions/2.0.124-bbbbbbbbbbbb");
        let old_bin = old_dir.join("bin");
        let new_bin = new_dir.join("bin");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&journal).unwrap();
        fs::create_dir_all(&old_bin).unwrap();
        fs::create_dir_all(&new_bin).unwrap();
        symlink(&old_dir, prefix.join("current")).unwrap();

        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &root,
        );
        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: root.to_path_buf(),
            journal_env: None,
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let resolved = resolve_setup(&args, &resolution);
        let first = admit_setup_identity(&home, &old_bin, &old_dir, &resolved, true, false)
            .expect("first version admitted");
        let binding = first.admission.binding().clone();
        drop(first);

        let guard = GuardFields::from_binding(&binding);
        let wrapper_path = home.join(".local/bin/solstone");
        fs::create_dir_all(wrapper_path.parent().unwrap()).unwrap();
        fs::write(
            &wrapper_path,
            crate::wrapper::render_wrapper(
                crate::wrapper::WrapperCommand::Solstone,
                &journal,
                &old_bin.join("solstone"),
                &guard,
            )
            .unwrap(),
        )
        .unwrap();

        // Flip `current` to the new version and re-run setup identity admission.
        fs::remove_file(prefix.join("current")).unwrap();
        symlink(&new_dir, prefix.join("current")).unwrap();
        let upgraded = admit_setup_identity(&home, &new_bin, &new_dir, &resolved, true, false)
            .expect("upgraded version admitted");
        assert!(upgraded.repair_steps.contains(&StepName::Wrapper));
        assert!(upgraded.repair_steps.contains(&StepName::Service));
        assert!(upgraded.repair_steps.contains(&StepName::SkillsJournal));
        assert!(!upgraded.repair_steps.contains(&StepName::SkillsUser));
    }

    /// 🔴 The remedy must never tell an owner to remove the owner-wide registry.
    ///
    /// `installation-identity/v1/namespaces/` holds one entry per installation
    /// for this user. Naming its parent would destroy a second, healthy
    /// installation's record along with the broken one.
    #[test]
    fn the_remedy_scopes_identity_removal_to_this_installation_only() {
        let home = std::path::Path::new("/home/tester");
        let namespace = "b".repeat(64);
        let registry = installation_identity_dir(home).expect("resolve identity location");

        let scoped = identity_recovery_paths(home, home, Some(namespace.as_str()), None)
            .expect("resolve recovery paths");
        let identity: Vec<_> = scoped
            .iter()
            .filter(|(path, _)| path.starts_with(&registry))
            .collect();
        assert_eq!(identity.len(), 1, "exactly one identity path belongs here");
        assert_eq!(
            identity[0].0,
            registry.join("v1").join("namespaces").join(&namespace),
            "the identity path must be this installation's namespace directory"
        );
        for (path, _) in &scoped {
            assert_ne!(
                *path, registry,
                "the owner-wide identity registry must never be a removal target"
            );
        }

        // ...and when the namespace cannot be resolved, omit rather than widen.
        let unscoped =
            identity_recovery_paths(home, home, None, None).expect("resolve recovery paths");
        assert!(
            !unscoped.iter().any(|(path, _)| path.starts_with(&registry)),
            "an unresolvable namespace must drop the identity path, not broaden it"
        );
    }

    #[test]
    fn dry_run_and_explain_do_not_create_identity_storage() {
        for flag in ["--dry-run", "--explain"] {
            let root = root(flag.trim_start_matches("--"));
            let home = root.join("home");
            let executable_dir = if flag == "--explain" {
                PathBuf::from("/usr/bin")
            } else {
                root.join("bin")
            };
            let journal = root.join("journal");
            if executable_dir != Path::new("/usr/bin") {
                fs::create_dir_all(&executable_dir).unwrap();
            }
            let args = parsed(
                &[
                    flag.into(),
                    "--journal".into(),
                    journal.display().to_string(),
                ],
                &root,
            );
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            assert_eq!(
                run_owner_setup_with_io(
                    args,
                    home.clone(),
                    executable_dir,
                    root.to_path_buf(),
                    false,
                    false,
                    seams(Vec::new()),
                    &mut stdout,
                    &mut stderr,
                ),
                ExitCode::SUCCESS
            );
            assert!(stderr.is_empty());
            assert!(
                !OwnerBase::at_home(home.clone(), PlatformTag::current())
                    .expect("identity owner")
                    .path()
                    .exists()
            );
            assert!(
                !package_install_receipt_path(&home).exists(),
                "{flag} must not claim a package install completed"
            );
        }
    }

    #[test]
    fn malformed_artifacts_refuse_before_any_setup_command_runs() {
        let root = root("identity-refusal");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::create_dir_all(&executable_dir).unwrap();
        fs::write(home.join(".local/bin/solstone"), "owner-authored wrapper").unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                root.join("journal").display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir,
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(2));
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(stdout.is_empty());
        assert!(
            String::from_utf8(stderr)
                .unwrap()
                .contains("this installation couldn't be verified")
        );
        assert!(
            !OwnerBase::at_home(home.clone(), PlatformTag::current())
                .expect("identity owner")
                .path()
                .exists()
        );
    }

    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn unsafe_wrapper_input_refuses_before_identity_or_setup_mutation() {
        let root = root("wrapper-preflight");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        fs::create_dir_all(&executable_dir).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--yes".into(),
                "--installer-transaction".into(),
                "--journal".into(),
                root.join("bad}journal").display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir,
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(1));
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(stdout.is_empty());
        assert!(
            String::from_utf8(stderr)
                .unwrap()
                .contains("refused before mutation")
        );
        assert!(
            !OwnerBase::at_home(home, PlatformTag::current())
                .unwrap()
                .path()
                .exists()
        );
    }

    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn unsafe_prepared_journal_refuses_without_adopting_identity() {
        let root = root("wrapper-preflight-prepared");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let safe_journal = root.join("safe-journal");
        let unsafe_journal = root.join("old}journal");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&executable_dir).unwrap();

        let root_token = root_token_from_path(&executable_dir).unwrap();
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).unwrap();
        let initial = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token,
            journal_token: journal_token_from_path(&safe_journal).unwrap(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        drop(initial);

        let namespace_path = owner.path().join("namespaces").join(namespace.as_hex());
        let record_path = namespace_path.join("record");
        let marker_path = namespace_path.join("adoption.marker");
        let mut record = decode_record(&fs::read(&record_path).unwrap()).unwrap();
        record.state = LifecycleState::Prepared;
        record.journal_token = journal_token_from_path(&unsafe_journal).unwrap();
        fs::write(&record_path, encode_record(&record).unwrap()).unwrap();
        fs::remove_file(&marker_path).unwrap();
        let record_before = fs::read(&record_path).unwrap();

        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                safe_journal.display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home,
            executable_dir,
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(2));
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(stdout.is_empty());
        assert!(
            String::from_utf8(stderr)
                .unwrap()
                .contains("cannot be represented safely")
        );
        assert_eq!(fs::read(&record_path).unwrap(), record_before);
        assert!(!marker_path.exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn program_folder_skip_wrapper_refuses_before_service() {
        let root = root("program-folder-skip-wrapper");
        let home = root.join("home");
        let program_root = root.join("program");
        let executable_dir = program_root.join("current");
        let journal = program_root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        fs::write(program_root.join("Update.exe"), b"exe").unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--yes".into(),
                "--skip-wrapper".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir.clone(),
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(2));
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        let root_token = root_token_from_path(&executable_dir).unwrap();
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let owner = OwnerBase::at_home(home, PlatformTag::current()).unwrap();
        let record_path = owner
            .path()
            .join("namespaces")
            .join(namespace.as_hex())
            .join("record");
        assert!(!record_path.exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn program_folder_dry_run_refuses_without_writing() {
        let root = root("program-folder-dry-run");
        let home = root.join("home");
        let program_root = root.join("program");
        let executable_dir = program_root.join("current");
        let journal = program_root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        fs::write(program_root.join("Update.exe"), b"exe").unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--dry-run".into(),
                "--journal".into(),
                journal.display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir.clone(),
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_ne!(exit, ExitCode::SUCCESS);
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        let root_token = root_token_from_path(&executable_dir).unwrap();
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let owner = OwnerBase::at_home(home, PlatformTag::current()).unwrap();
        let record_path = owner
            .path()
            .join("namespaces")
            .join(namespace.as_hex())
            .join("record");
        assert!(!record_path.exists());
        assert!(!journal.exists());
    }

    /// Negative twin for the version-swap fix: a wrapper that is
    /// well-formed and guarded, but bound to a genuinely different
    /// installation's namespace, must still refuse rather than be silently
    /// adopted. Recognising "current still points at this exact sibling
    /// version directory" (the fix) must not widen into recognising an
    /// unrelated installation's wrapper as this one's own.
    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn foreign_wrapper_from_a_different_installation_still_refuses() {
        let root = root("identity-foreign-refusal");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        fs::create_dir_all(home.join(".local/bin")).unwrap();
        fs::create_dir_all(&executable_dir).unwrap();

        let foreign_root = root.join("a-completely-different-installation");
        fs::create_dir_all(&foreign_root).unwrap();
        let foreign_root_token = root_token_from_path(&foreign_root).unwrap();
        let foreign_namespace = namespace_name(PlatformTag::current(), &foreign_root_token);
        let foreign_guard = GuardFields {
            namespace: foreign_namespace,
            id: solstone_core_installation_identity::InstallationId::parse(
                "00112233445566778899aabbccddeeff",
            )
            .unwrap(),
            generation: solstone_core_installation_identity::Generation::new(1).unwrap(),
            journal_token: journal_token_from_path(&root.join("journal")).unwrap(),
        };
        let wrapper_path = home.join(".local/bin/solstone");
        let wrapper_before = crate::wrapper::render_wrapper(
            crate::wrapper::WrapperCommand::Solstone,
            &root.join("journal"),
            &executable_dir.join("solstone"),
            &foreign_guard,
        )
        .unwrap();
        fs::write(&wrapper_path, &wrapper_before).unwrap();

        let calls = Arc::new(AtomicUsize::new(0));
        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                root.join("journal").display().to_string(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run_owner_setup_with_io(
            args,
            home.clone(),
            executable_dir,
            root.to_path_buf(),
            false,
            false,
            Seams {
                runner: Box::new(CountingRunner(calls.clone())),
                service_ops: Box::new(Service),
                check_report_builder: Box::new(Check),
                already_keeps_journal_probe: no_probe,
                prompt: Box::new(Prompt),
                recognition_dirs: Box::new(|| Ok(Vec::new())),
                confirm_clean_uninstall: Box::new(|| true),
            },
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(exit, ExitCode::from(2));
        assert_eq!(
            calls.load(Ordering::Relaxed),
            0,
            "no step may run after a refusal"
        );
        assert!(stdout.is_empty());
        let stderr = String::from_utf8(stderr).unwrap();
        assert!(
            stderr.contains("this installation couldn't be verified"),
            "stderr: {stderr}"
        );
        assert!(
            stderr.contains("bound to a different installation"),
            "must name the foreign-binding reason rather than a generic refusal: {stderr}"
        );
        assert_eq!(
            fs::read_to_string(&wrapper_path).unwrap(),
            wrapper_before,
            "a refused admission must never rewrite the foreign wrapper it could not vouch for"
        );
        // Another installation's working tools are not this one's to remove, so
        // the refusal prints no command at all.
        for command in ["rm ", "launchctl", "systemctl", "Remove-Item"] {
            assert!(
                !stderr.contains(command),
                "a foreign-installation refusal must print no commands, found {command:?}: {stderr}"
            );
        }
        assert!(
            stderr.contains("were set up by a different solstone installation")
                && stderr.contains("nothing was changed"),
            "stderr: {stderr}"
        );
    }

    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn a_foreign_journal_wrapper_does_not_refuse_an_admitted_setup() {
        let root = root("identity-foreign-journal");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal = root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        let run = |stdout: &mut Vec<u8>, stderr: &mut Vec<u8>| {
            let args = parsed(
                &[
                    "--yes".into(),
                    "--journal".into(),
                    journal.display().to_string(),
                    "--skip-models".into(),
                    "--skip-skills".into(),
                    "--skip-service".into(),
                    "--skip-brain".into(),
                ],
                &root,
            );
            let doctor = CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            };
            run_owner_setup_with_io(
                args,
                home.clone(),
                executable_dir.clone(),
                root.to_path_buf(),
                false,
                false,
                seams(vec![doctor]),
                stdout,
                stderr,
            )
        };
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(run(&mut stdout, &mut stderr), ExitCode::SUCCESS);

        let foreign_root = root.join("another-installation");
        fs::create_dir_all(&foreign_root).unwrap();
        let foreign_guard = GuardFields {
            namespace: namespace_name(
                PlatformTag::current(),
                &root_token_from_path(&foreign_root).unwrap(),
            ),
            id: solstone_core_installation_identity::InstallationId::parse(
                "00112233445566778899aabbccddeeff",
            )
            .unwrap(),
            generation: solstone_core_installation_identity::Generation::new(1).unwrap(),
            journal_token: journal_token_from_path(&journal).unwrap(),
        };
        let journal_path = home.join(".local/bin/journal");
        let journal_before = crate::wrapper::render_wrapper_version(
            crate::wrapper::WrapperCommand::LegacyJournal,
            &journal,
            &foreign_root.join("journal"),
            Some(&foreign_guard),
            8,
        )
        .unwrap();
        fs::create_dir_all(journal_path.parent().unwrap()).unwrap();
        fs::write(&journal_path, &journal_before).unwrap();

        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(
            run(&mut stdout, &mut stderr),
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert_eq!(fs::read_to_string(&journal_path).unwrap(), journal_before);
    }

    /// The same refusal reached by a root that setup already admitted: it must not
    /// print the standard steps either, because they would delete the other
    /// installation's wrappers.
    #[cfg(not(target_os = "macos"))]
    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn an_admitted_root_meeting_another_installations_wrappers_prints_no_commands() {
        let root = root("identity-admitted-foreign");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal = root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        let run = |stdout: &mut Vec<u8>, stderr: &mut Vec<u8>| {
            let args = parsed(
                &[
                    "--yes".into(),
                    "--journal".into(),
                    journal.display().to_string(),
                    "--skip-models".into(),
                    "--skip-skills".into(),
                    "--skip-service".into(),
                    "--skip-brain".into(),
                ],
                &root,
            );
            let doctor = CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            };
            run_owner_setup_with_io(
                args,
                home.clone(),
                executable_dir.clone(),
                root.to_path_buf(),
                false,
                false,
                seams(vec![doctor]),
                stdout,
                stderr,
            )
        };
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(run(&mut stdout, &mut stderr), ExitCode::SUCCESS);

        // Another installation now owns both wrappers.
        let foreign_root = root.join("a-completely-different-installation");
        fs::create_dir_all(&foreign_root).unwrap();
        let foreign_namespace = namespace_name(
            PlatformTag::current(),
            &root_token_from_path(&foreign_root).unwrap(),
        );
        let foreign_guard = GuardFields {
            namespace: foreign_namespace,
            id: solstone_core_installation_identity::InstallationId::parse(
                "00112233445566778899aabbccddeeff",
            )
            .unwrap(),
            generation: solstone_core_installation_identity::Generation::new(1).unwrap(),
            journal_token: journal_token_from_path(&journal).unwrap(),
        };
        let foreign_solstone = crate::wrapper::render_wrapper(
            crate::wrapper::WrapperCommand::Solstone,
            &journal,
            &foreign_root.join("solstone"),
            &foreign_guard,
        )
        .unwrap();
        fs::write(home.join(".local/bin/solstone"), &foreign_solstone).unwrap();
        let foreign_journal = crate::wrapper::render_wrapper_version(
            crate::wrapper::WrapperCommand::LegacyJournal,
            &journal,
            &foreign_root.join("journal"),
            Some(&foreign_guard),
            8,
        )
        .unwrap();
        fs::write(home.join(".local/bin/journal"), &foreign_journal).unwrap();

        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(run(&mut stdout, &mut stderr), ExitCode::from(2));
        let stderr = String::from_utf8(stderr).unwrap();
        assert!(
            stderr.contains("were set up by a different solstone installation"),
            "{stderr}"
        );
        for command in ["rm ", "launchctl", "systemctl"] {
            assert!(!stderr.contains(command), "found {command:?}: {stderr}");
        }
    }

    #[test]
    fn a_foreign_installation_refusal_lists_no_remedy_paths_in_jsonl() {
        let home = std::env::temp_dir().join("setup foreign owner");
        let namespace = "c".repeat(64);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let exit = report_identity_failure(
            true,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused(FOREIGN_ARTIFACTS_REFUSAL),
            &home,
            &home,
            Some(namespace.as_str()),
        );
        assert_eq!(format!("{exit:?}"), format!("{:?}", ExitCode::from(2)));
        let failed: serde_json::Value = String::from_utf8(stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|event| event["event"] == "step.failed")
            .expect("a step.failed event");
        assert_eq!(failed["error"]["remedy"], serde_json::json!([]));
        assert!(
            !failed["error"]["message"].as_str().unwrap().contains("rm "),
            "{failed}"
        );
    }

    #[test]
    fn uncertain_artifact_refusal_lists_no_remedy_paths_in_jsonl() {
        let home = std::env::temp_dir().join("setup uncertain owner");
        let namespace = "c".repeat(64);
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let exit = report_identity_failure(
            true,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused(UNCERTAIN_ARTIFACTS_REFUSAL),
            &home,
            &home,
            Some(namespace.as_str()),
        );
        assert_eq!(exit, ExitCode::from(2));
        let failed: serde_json::Value = String::from_utf8(stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|event| event["event"] == "step.failed")
            .expect("a step.failed event");
        assert_eq!(failed["error"]["remedy"], serde_json::json!([]));
        let message = failed["error"]["message"].as_str().unwrap();
        assert!(message.contains("leave them in place"), "{message}");
        assert!(!message.contains("rm "), "{message}");
        assert!(stderr.is_empty());
    }

    #[test]
    fn program_folder_jsonl_refusal_is_not_artifact_deletion() {
        let home = std::env::temp_dir().join("setup program folder owner");
        let namespace = "c".repeat(64);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let exit = report_identity_failure(
            true,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused(PROGRAM_FOLDER_JOURNAL_REFUSAL),
            &home,
            &home,
            Some(namespace.as_str()),
        );
        assert_eq!(exit, ExitCode::from(2));
        let failed: serde_json::Value = String::from_utf8(stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|event| event["event"] == "step.failed")
            .expect("a step.failed event");
        assert_eq!(failed["error"]["remedy"], serde_json::json!([]));
        let message = failed["error"]["message"].as_str().unwrap();
        assert!(!message.contains("rm "));
        assert!(!message.contains("Remove-Item"));
        assert!(stderr.is_empty());
    }

    /// The printed steps are pasted into a shell. An unquoted path with a space in
    /// it (a Mac's `Application Support`) splits into two words and the `rm` does
    /// nothing, so read each printed line back the way a POSIX shell would.
    #[cfg(unix)]
    #[test]
    fn printed_recovery_commands_are_one_shell_word_per_path() {
        /// POSIX word splitting for the quoting the printed lines use.
        fn shell_words(line: &str) -> Vec<String> {
            let (mut words, mut word, mut quoted, mut started) =
                (Vec::new(), String::new(), false, false);
            let mut chars = line.chars();
            while let Some(character) = chars.next() {
                match character {
                    '\'' => {
                        quoted = !quoted;
                        started = true;
                    }
                    '\\' if !quoted => {
                        word.push(chars.next().expect("a character after a backslash"));
                        started = true;
                    }
                    character if character.is_whitespace() && !quoted => {
                        if started {
                            words.push(std::mem::take(&mut word));
                            started = false;
                        }
                    }
                    character => {
                        word.push(character);
                        started = true;
                    }
                }
            }
            assert!(!quoted, "unterminated quote in {line:?}");
            if started {
                words.push(word);
            }
            words
        }

        let root = root("recovery-shell");
        fs::create_dir_all(root.join("owner's home/Library/Application Support")).unwrap();
        let home = fs::canonicalize(root.join("owner's home")).unwrap();
        let namespace = "d".repeat(64);
        let recovery =
            identity_recovery_paths(&home, &home, Some(namespace.as_str()), None).unwrap();
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        report_identity_failure(
            false,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused("existing artifacts have no valid bootstrap evidence"),
            &home,
            &home,
            Some(namespace.as_str()),
        );
        let text = String::from_utf8(stderr).unwrap();
        let commands = text
            .lines()
            .filter(|line| line.starts_with("    rm "))
            .map(shell_words)
            .collect::<Vec<_>>();
        assert_eq!(commands.len(), recovery.len(), "{text}");
        for (words, (path, flag)) in commands.iter().zip(&recovery) {
            assert_eq!(
                words,
                &vec![
                    "rm".to_owned(),
                    (*flag).to_owned(),
                    path.to_string_lossy().into_owned()
                ],
                "the printed line must be exactly `rm {flag} <one word>`: {text}"
            );
        }
    }

    /// A V1 `sol` is listed for removal only when the exact V1 recognizer claims
    /// it; an owner-authored file at the same path is never named.
    #[cfg(unix)]
    #[test]
    fn the_remedy_lists_sol_only_when_it_is_a_recognized_v1_launcher() {
        use std::os::unix::fs::PermissionsExt;
        let root = root("recovery-sol");
        fs::create_dir_all(root.join("home/.local/bin")).unwrap();
        let home = fs::canonicalize(root.join("home")).unwrap();
        let sol = home.join(".local/bin/sol");
        let listed = |home: &Path| {
            identity_recovery_paths(home, home, None, None)
                .unwrap()
                .iter()
                .any(|(path, flag)| path.ends_with(".local/bin/sol") && *flag == "-f")
        };

        fs::write(&sol, "#!/bin/sh\necho owner\n").unwrap();
        fs::set_permissions(&sol, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!listed(&home), "an unrecognized sol must not be listed");

        let target = home.join(
            "Library/Application Support/sol/runtime/1.4.16_py20260601_0123456789abcdef/bin/sol",
        );
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(
            &sol,
            format!(
                "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
                target.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&sol, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(listed(&home), "a recognized V1 sol must be listed");

        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        report_identity_failure(
            false,
            &mut stdout,
            &mut stderr,
            &IdentityError::AdmissionRefused("existing artifacts have no valid bootstrap evidence"),
            &home,
            &home,
            None,
        );
        let text = String::from_utf8(stderr).unwrap();
        assert!(
            text.contains(&format!("rm -f {}", shell_quote(&sol))),
            "the printed recovery must name the V1 sol: {text}"
        );
    }

    #[test]
    fn path_shadow_admission_requires_a_recognized_legacy_transition() {
        assert!(allows_recognized_legacy_path_shadow(
            PlatformTag::Linux,
            std::path::Path::new("/usr/bin"),
            &ArtifactBindingEvidence::LegacyUnguarded,
            true,
        ));
        for artifacts in [
            ArtifactBindingEvidence::Fresh,
            ArtifactBindingEvidence::Malformed,
            ArtifactBindingEvidence::Ambiguous,
        ] {
            assert!(!allows_recognized_legacy_path_shadow(
                PlatformTag::Linux,
                std::path::Path::new("/usr/bin"),
                &artifacts,
                true,
            ));
        }
        assert!(!allows_recognized_legacy_path_shadow(
            PlatformTag::Linux,
            std::path::Path::new("/usr/bin"),
            &ArtifactBindingEvidence::LegacyUnguarded,
            false,
        ));
        assert!(!allows_recognized_legacy_path_shadow(
            PlatformTag::Macos,
            std::path::Path::new("/usr/bin"),
            &ArtifactBindingEvidence::LegacyUnguarded,
            true,
        ));
        assert!(!allows_recognized_legacy_path_shadow(
            PlatformTag::Linux,
            std::path::Path::new("/opt/solstone/bin"),
            &ArtifactBindingEvidence::LegacyUnguarded,
            true,
        ));
    }

    #[test]
    fn native_setup_seam_publishes_an_adopted_identity_record() {
        let root = root("identity-e2e");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal = root.join("journal");
        fs::create_dir_all(&executable_dir).unwrap();
        let args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                journal.display().to_string(),
                "--skip-models".into(),
                "--skip-skills".into(),
                "--skip-service".into(),
                "--skip-brain".into(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let doctor = CommandOutput {
            exit_code: 0,
            stdout: "{}".into(),
            stderr: String::new(),
            timed_out: false,
        };
        assert_eq!(
            run_owner_setup_with_io(
                args,
                home.clone(),
                executable_dir.clone(),
                root.to_path_buf(),
                false,
                false,
                seams(vec![doctor]),
                &mut stdout,
                &mut stderr,
            ),
            ExitCode::SUCCESS
        );
        assert!(stderr.is_empty());
        let root_token = root_token_from_path(&executable_dir).unwrap();
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let record = OwnerBase::at_home(home.clone(), PlatformTag::current())
            .expect("identity owner")
            .path()
            .join("namespaces")
            .join(namespace.as_hex())
            .join("record");
        assert!(
            fs::read_to_string(record)
                .unwrap()
                .contains("state=adopted\n")
        );
    }

    #[test]
    fn entrypoint_preserves_an_implicit_journal_and_updates_an_explicit_one() {
        let root = root("identity-journal-source");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal_one = root.join("journal-one");
        let journal_two = root.join("journal-two");
        fs::create_dir_all(&executable_dir).unwrap();

        let setup = |journal: Option<&Path>| {
            let mut values = vec![
                "--yes".to_owned(),
                "--skip-models".to_owned(),
                "--skip-skills".to_owned(),
                "--skip-service".to_owned(),
                "--skip-brain".to_owned(),
            ];
            if let Some(journal) = journal {
                values.extend(["--journal".to_owned(), journal.display().to_string()]);
            }
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            assert_eq!(
                run_owner_setup_with_io_with_resolution_env(
                    parsed(&values, &root),
                    home.clone(),
                    executable_dir.clone(),
                    root.to_path_buf(),
                    None,
                    None,
                    false,
                    false,
                    seams(vec![CommandOutput {
                        exit_code: 0,
                        stdout: "{}".into(),
                        stderr: String::new(),
                        timed_out: false,
                    }]),
                    &mut stdout,
                    &mut stderr,
                ),
                ExitCode::SUCCESS
            );
            assert!(stderr.is_empty());
        };

        setup(Some(&journal_one));
        let root_token = root_token_from_path(&executable_dir).unwrap();
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let record_path = OwnerBase::at_home(home.clone(), PlatformTag::current())
            .expect("identity owner")
            .path()
            .join("namespaces")
            .join(namespace.as_hex())
            .join("record");
        let first_bytes = fs::read(&record_path).unwrap();
        let first = solstone_core_installation_identity::decode_record(&first_bytes).unwrap();
        assert_eq!(first.journal_token.to_path_buf(), journal_one);

        // Simulate another root changing the owner-wide selection.  This invocation
        // has neither a CLI journal nor an environment override, so its config value
        // must remain implicit and cannot replace this root's adopted journal.
        crate::user_config::write_user_config(&config_path(&home), &journal_two.to_string_lossy())
            .unwrap();
        setup(None);
        let implicit_bytes = fs::read(&record_path).unwrap();
        let implicit = solstone_core_installation_identity::decode_record(&implicit_bytes).unwrap();
        assert_eq!(implicit.journal_token.to_path_buf(), journal_one);
        let implicit_manifest = crate::manifest::read_manifest(&manifest_path(&journal_one))
            .expect("implicit rerun writes its manifest at the adopted journal");
        assert_eq!(
            implicit_manifest.args_resolved["journal"]["value"],
            serde_json::json!(journal_one)
        );
        assert_eq!(
            implicit_manifest.args_resolved["journal"]["source"],
            "config"
        );
        assert_eq!(implicit_bytes, first_bytes);

        setup(Some(&journal_two));
        let explicit_bytes = fs::read(&record_path).unwrap();
        let explicit = solstone_core_installation_identity::decode_record(&explicit_bytes).unwrap();
        assert_eq!(explicit.journal_token.to_path_buf(), journal_two);
        assert_ne!(
            explicit_bytes, implicit_bytes,
            "journal update must refresh checksum bytes"
        );
        assert_ne!(
            explicit_bytes
                .split(|byte| *byte == b'\n')
                .find(|line| line.starts_with(b"checksum=")),
            implicit_bytes
                .split(|byte| *byte == b'\n')
                .find(|line| line.starts_with(b"checksum="))
        );
    }

    #[test]
    fn plain_setup_repairs_the_service_guard_after_a_config_journal_change() {
        let root = root("identity-service-drift");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal_one = root.join("journal-one");
        let journal_two = root.join("journal-two");
        fs::create_dir_all(&executable_dir).expect("create executable directory");
        let service_path = service_artifact_path(&home)
            .expect("resolve service artifact")
            .expect("native service artifact");

        let initial_args = parsed(
            &[
                "--yes".into(),
                "--journal".into(),
                journal_one.display().to_string(),
                "--skip-models".into(),
                "--skip-skills".into(),
                "--skip-brain".into(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        assert_eq!(
            run_owner_setup_with_io_with_resolution_env(
                initial_args,
                home.clone(),
                executable_dir.clone(),
                root.to_path_buf(),
                None,
                None,
                false,
                false,
                Seams {
                    runner: Box::new(ServiceArtifactRunner::new(service_path.clone())),
                    service_ops: Box::new(HealthyService),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(|| true),
                },
                &mut stdout,
                &mut stderr,
            ),
            ExitCode::SUCCESS
        );
        assert!(stderr.is_empty());

        assert!(
            service_path.is_file(),
            "the fixture must publish a real service artifact"
        );
        let original_service = fs::read(&service_path).unwrap();

        let root_token = root_token_from_path(&executable_dir).expect("root token");
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).expect("owner");
        let updated = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: journal_token_from_path(&journal_two).expect("second journal token"),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: {
                #[cfg(unix)]
                {
                    gather_wrapper_artifact_evidence(&home, &namespace)
                }
                #[cfg(windows)]
                {
                    ArtifactBindingEvidence::Fresh
                }
            },
        })
        .expect("config-equivalent explicit admission");
        let expected = GuardFields::from_binding(updated.binding());
        #[cfg(unix)]
        provision_wrappers(
            &WrapperEnvironment {
                home_dir: home.clone(),
                curdir: executable_dir.clone(),
                executable_dir: executable_dir.clone(),
                backup_dir: Some(root.join("backups")),
                legacy_replacement: false,
            },
            &journal_two,
            updated.binding(),
        )
        .expect("config-equivalent wrapper rewrite");
        drop(updated);

        #[cfg(unix)]
        let paths = wrapper_paths(&home);
        let mut prior = SetupManifest::initial(
            "2026-01-01T00:00:00Z".into(),
            "non_interactive".into(),
            serde_json::Map::new(),
        );
        prior.completed_at = Some("2026-01-01T00:00:01Z".into());
        #[cfg(unix)]
        prior.steps.push(serde_json::json!({
            "name":"wrapper", "status":"ok", "paths":[paths.solstone.clone()],
        }));
        prior.steps.push(serde_json::json!({
            "name":"service", "status":"ok", "paths":[service_path.clone()],
        }));
        write_manifest(&manifest_path(&journal_two), &prior);

        let plain_args = parsed(
            &[
                "--yes".into(),
                "--skip-models".into(),
                "--skip-skills".into(),
                "--skip-brain".into(),
            ],
            &root,
        );
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        assert_eq!(
            run_owner_setup_with_io_with_resolution_env(
                plain_args,
                home.clone(),
                executable_dir,
                root.to_path_buf(),
                None,
                None,
                false,
                false,
                Seams {
                    runner: Box::new(ServiceArtifactRunner::new(service_path.clone())),
                    service_ops: Box::new(HealthyService),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(|| true),
                },
                &mut stdout,
                &mut stderr,
            ),
            ExitCode::SUCCESS
        );
        assert!(stderr.is_empty());
        assert_ne!(
            fs::read(&service_path).unwrap(),
            original_service,
            "the stale service guard must be rewritten"
        );
        assert_eq!(
            gather_artifact_evidence(&home, &namespace),
            ArtifactBindingEvidence::Guarded(expected)
        );
    }

    // Requires Unix managed shell wrappers or service artifacts.
    #[cfg(unix)]
    #[test]
    fn wrapper_write_failure_after_an_explicit_journal_update_is_retryable() {
        let root = root("identity-wrapper-retry");
        let home = root.join("home");
        let executable_dir = root.join("bin");
        let journal_one = root.join("journal-one");
        let journal_two = root.join("journal-two");
        fs::create_dir_all(&home).expect("create home directory");
        fs::create_dir_all(&executable_dir).expect("create executable directory");
        let root_token = root_token_from_path(&executable_dir).expect("root token");
        let namespace = namespace_name(PlatformTag::current(), &root_token);
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).expect("owner");
        let environment = WrapperEnvironment {
            home_dir: home.clone(),
            curdir: executable_dir.clone(),
            executable_dir: executable_dir.clone(),
            backup_dir: Some(root.join("backups")),
            legacy_replacement: false,
        };

        let initial = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: journal_token_from_path(&journal_one).expect("first journal token"),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .expect("initial admission");
        provision_wrappers(&environment, &journal_one, initial.binding())
            .expect("initial wrapper write");
        drop(initial);

        let updated = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: journal_token_from_path(&journal_two).expect("second journal token"),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: gather_wrapper_artifact_evidence(&home, &namespace),
        })
        .expect("explicit admission before wrapper write");
        let updated_guard = GuardFields::from_binding(updated.binding());
        let paths = wrapper_paths(&home);
        let _lock = wrapper_lock(&home).expect("wrapper lock");
        assert!(
            write_wrappers_atomically_with(
                &[(
                    paths.solstone.clone(),
                    crate::wrapper::render_wrapper(
                        crate::wrapper::WrapperCommand::Solstone,
                        &journal_two,
                        &executable_dir.join("solstone"),
                        &updated_guard,
                    )
                    .unwrap(),
                ),],
                |_from, _to| Err(io::Error::other("injected wrapper replacement failure")),
            )
            .is_err()
        );
        drop(_lock);
        drop(updated);

        let retry = admit_setup(SetupAdmissionRequest {
            owner,
            root_token,
            journal_token: journal_token_from_path(&journal_two).expect("retry journal token"),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: gather_wrapper_artifact_evidence(&home, &namespace),
        })
        .expect("same-identity wrapper drift is retryable");
        assert_eq!(GuardFields::from_binding(retry.binding()), updated_guard);
        provision_wrappers(&environment, &journal_two, retry.binding())
            .expect("retry rewrites wrappers");
        assert_eq!(
            gather_wrapper_artifact_evidence(&home, &namespace),
            ArtifactBindingEvidence::Guarded(updated_guard)
        );
    }

    #[cfg(unix)]
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn setup_after_current_flip_admits_old_sibling_wrappers_and_repoints_them() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let root = root("identity-version-swap-integration");
        let home = root.join("home");
        let prefix = root.join("prefix");
        let old_bin = prefix.join("versions/2.0.0-aaaaaaaaaaaa/bin");
        let new_bin = prefix.join("versions/2.0.1-bbbbbbbbbbbb/bin");
        let journal = root.join("journal");
        let service_path = service_artifact_path(&home)
            .expect("resolve service artifact")
            .expect("linux service artifact");
        for bin in [&old_bin, &new_bin] {
            fs::create_dir_all(bin).unwrap();
            for name in ["journal", "solstone"] {
                let path = bin.join(name);
                fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
                fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        symlink("versions/2.0.0-aaaaaaaaaaaa", prefix.join("current")).unwrap();
        let setup_args = || {
            parsed(
                &[
                    "--yes".into(),
                    "--journal".into(),
                    journal.display().to_string(),
                    "--skip-models".into(),
                    "--skip-skills".into(),
                    "--skip-brain".into(),
                ],
                &root,
            )
        };
        let run = |args: SetupArgs, executable_dir: PathBuf| {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let exit = run_owner_setup_with_io_with_resolution_env(
                args,
                home.clone(),
                executable_dir,
                root.to_path_buf(),
                None,
                None,
                false,
                false,
                Seams {
                    runner: Box::new(ServiceArtifactRunner::new(service_path.clone())),
                    service_ops: Box::new(HealthyService),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(|| true),
                },
                &mut stdout,
                &mut stderr,
            );
            (exit, stderr)
        };

        let (initial, initial_stderr) = run(setup_args(), old_bin.clone());
        assert_eq!(initial, ExitCode::SUCCESS, "{initial_stderr:?}");
        fs::remove_file(prefix.join("current")).unwrap();
        symlink("versions/2.0.1-bbbbbbbbbbbb", prefix.join("current")).unwrap();

        let (upgraded, upgraded_stderr) = run(setup_args(), new_bin.clone());
        assert_eq!(
            upgraded,
            ExitCode::SUCCESS,
            "the post-flip setup must not classify its own old sibling wrappers as Foreign: {}",
            String::from_utf8_lossy(&upgraded_stderr)
        );
        assert!(
            !wrapper_paths(&home).legacy_journal.exists(),
            "setup does not publish a journal wrapper"
        );
        let content = fs::read_to_string(wrapper_paths(&home).solstone).unwrap();
        let parsed =
            crate::wrapper::parse_wrapper(crate::wrapper::WrapperCommand::Solstone, &content)
                .unwrap();
        assert_eq!(parsed.sol_bin.parent(), Some(new_bin.as_path()));
    }

    #[test]
    fn successful_package_setup_receipt_has_the_dispatch_fields() {
        let root = root("package-install-receipt");
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        write_owned_package_install_receipt(&home).unwrap();
        let receipt = fs::read_to_string(package_install_receipt_path(&home)).unwrap();
        for field in [
            "schema_version=1",
            concat!("journal_version=", env!("CARGO_PKG_VERSION")),
            "lane=unknown",
            "origin=unknown",
            "route=package",
            "installer_revision=unknown",
            "signature_verification=unverified",
        ] {
            assert!(receipt.lines().any(|line| line == field), "{field}");
        }
        assert!(
            receipt
                .lines()
                .any(|line| line.starts_with("architecture="))
        );

        let other_home = root.join("other-home");
        write_package_install_receipt(&other_home, &root.join("tree/bin")).unwrap();
        assert!(!package_install_receipt_path(&other_home).exists());

        let symlink_home = root.join("symlink-home");
        let outside = root.join("outside");
        fs::create_dir_all(&symlink_home).unwrap();
        fs::create_dir_all(&outside).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, symlink_home.join(".local")).unwrap();
            assert!(write_owned_package_install_receipt(&symlink_home).is_err());
            assert!(
                !outside
                    .join("share/solstone/package-install-receipt")
                    .exists()
            );
        }
    }

    #[test]
    fn package_database_output_requires_the_exact_journal_package_and_path() {
        assert!(dpkg_query_names_journal_package(
            "solstone-journal: /usr/bin/solstone\n",
            "/usr/bin/solstone"
        ));
        assert!(dpkg_query_names_journal_package(
            "solstone-journal:amd64: /usr/bin/solstone\n",
            "/usr/bin/solstone"
        ));
        assert!(!dpkg_query_names_journal_package(
            "another-package: /usr/bin/solstone\n",
            "/usr/bin/solstone"
        ));
        assert!(!dpkg_query_names_journal_package(
            "solstone-journal: /opt/solstone\n",
            "/usr/bin/solstone"
        ));
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn full_install(
        home: &Path,
        executable_dir: &Path,
        journal: &Path,
    ) -> (
        OwnerBase,
        solstone_core_installation_identity::InstallationBinding,
    ) {
        fs::create_dir_all(home).unwrap();
        fs::create_dir_all(executable_dir).unwrap();
        fs::create_dir_all(journal).unwrap();
        let owner = OwnerBase::at_home(home.to_path_buf(), PlatformTag::current()).unwrap();
        let admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token_from_path(executable_dir).unwrap(),
            journal_token: journal_token_from_path(journal).unwrap(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        let binding = admission.binding().clone();
        drop(admission);
        user_config::write_user_config(&config_path(home), &journal.to_string_lossy()).unwrap();
        (owner, binding)
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn run_clean_entry(
        home: &Path,
        executable_dir: &Path,
        cwd: &Path,
    ) -> (ExitCode, Vec<u8>, Vec<u8>) {
        run_clean_entry_with(home, executable_dir, cwd, || Ok(Vec::new()))
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn run_clean_entry_with(
        home: &Path,
        executable_dir: &Path,
        cwd: &Path,
        recognition_dirs: impl Fn() -> io::Result<Vec<PathBuf>> + 'static,
    ) -> (ExitCode, Vec<u8>, Vec<u8>) {
        let args = parsed(&["--clean-uninstall".into(), "--yes".into()], cwd);
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let exit = run_owner_setup_with_io_with_resolution_env(
            args,
            home.to_path_buf(),
            executable_dir.to_path_buf(),
            cwd.to_path_buf(),
            None,
            None,
            false,
            false,
            Seams {
                recognition_dirs: Box::new(recognition_dirs),
                ..seams(Vec::new())
            },
            &mut stdout,
            &mut stderr,
        );
        (exit, stdout, stderr)
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn run_admitted_clean_cleanup(
        home: &Path,
        executable_dir: &Path,
        cwd: &Path,
        journal: &Path,
        owner: &OwnerBase,
        binding: &solstone_core_installation_identity::InstallationBinding,
    ) -> crate::clean_uninstall::CleanUninstallOutcome {
        use crate::clean_uninstall::{CleanUninstallContext, IdentityHold, run_clean_uninstall};
        use crate::identity_evidence::gather_artifact_evidence;
        use solstone_core_installation_identity::{
            CleanUninstallRequest, admit_clean_uninstall, namespace_name,
        };

        let root = root_token_from_path(executable_dir).unwrap();
        let preflight =
            crate::clean_uninstall::clean_uninstall_preflight(owner, &root, &config_path(home))
                .unwrap();
        let session = admit_clean_uninstall(CleanUninstallRequest {
            owner: owner.clone(),
            root_token: root,
            artifacts: gather_artifact_evidence(home, &binding.namespace),
        })
        .unwrap();
        let plan = session.plan().clone();
        let mut protected = preflight.protected_journals;
        for journal in &plan.protected_journals {
            protected.insert(journal.to_path_buf());
        }
        let mut runner = Runner(VecDeque::new());
        let mut confirm = || true;
        let journal_path = journal.to_path_buf();
        let mut hold = |_hold: IdentityHold| Ok(());
        let mut context = CleanUninstallContext {
            manifest_path: crate::manifest::manifest_path(&journal_path),
            journal_path,
            home_dir: home.to_path_buf(),
            config_path: config_path(home),
            plan,
            protected_journals: protected,
            registry_known: preflight.registry_known,
            platform: owner.platform(),
            bundled_user_skill: executable_dir.join("solstone/talent/solstone"),
            artifact_evidence: gather_artifact_evidence(
                home,
                &namespace_name(
                    owner.platform(),
                    &root_token_from_path(executable_dir).unwrap(),
                ),
            ),
            curdir: cwd.to_path_buf(),
            executable_dir: executable_dir.to_path_buf(),
            recognition_dirs: Vec::new(),
            journal_running: |_| false,
            yes: true,
            stdin_is_tty: false,
            confirm: &mut confirm,
            runner: &mut runner,
            identity_hold: &mut hold,
        };
        let outcome = run_clean_uninstall(&mut context);
        drop(context);
        if outcome.exit_code == 0
            && !outcome
                .results
                .iter()
                .any(|result| result.state == crate::clean_uninstall::CleanUninstallState::Failed)
        {
            session.commit_tombstone().unwrap();
        }
        outcome
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn rclone_preservation_mark(
        platform: PlatformTag,
    ) -> crate::clean_uninstall::CleanUninstallMark {
        if platform == PlatformTag::Linux {
            crate::clean_uninstall::CleanUninstallMark::ProtectedJournal
        } else {
            crate::clean_uninstall::CleanUninstallMark::NoOwnedPath
        }
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn identity_snapshot(path: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
        fn visit(path: &Path, entries: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
            let metadata = fs::symlink_metadata(path).unwrap();
            if metadata.is_dir() {
                entries.push((path.to_path_buf(), None));
                for child in fs::read_dir(path).unwrap() {
                    visit(&child.unwrap().path(), entries);
                }
            } else if metadata.file_type().is_symlink() {
                entries.push((path.to_path_buf(), None));
            } else {
                entries.push((path.to_path_buf(), Some(fs::read(path).unwrap())));
            }
        }
        let mut entries = Vec::new();
        visit(path, &mut entries);
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        entries
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn create_private_nested_dir(home: &Path, path: &Path) {
        use std::os::unix::fs::PermissionsExt;

        let relative = path.strip_prefix(home).unwrap();
        let mut current = home.to_path_buf();
        for component in relative.components() {
            current.push(component);
            match fs::create_dir(&current) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("create {}: {error}", current.display()),
            }
            fs::set_permissions(&current, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    fn census_generation(
        owner: &OwnerBase,
        executable_dir: &Path,
    ) -> solstone_core_installation_identity::Generation {
        solstone_core_installation_identity::read_installation_journal_census(
            owner,
            &root_token_from_path(executable_dir).unwrap(),
            true,
        )
        .unwrap()
        .root_record
        .unwrap()
        .generation
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn a_recognition_folder_that_will_not_go_fails_the_run_and_the_next_run_finishes() {
        use std::os::unix::fs::PermissionsExt;

        let root = root("clean-recognition-retry");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, _binding) = full_install(&home, &executable_dir, &journal);
        let stores = [root.join("cache/speech-packs"), root.join("data/ocr-packs")];
        for store in &stores {
            fs::create_dir_all(store.join("generations")).unwrap();
            fs::write(store.join("generations/model.bin"), "model").unwrap();
        }
        let held = stores[0].join("generations");
        fs::set_permissions(&held, fs::Permissions::from_mode(0o500)).unwrap();
        let lifecycle = || {
            solstone_core_installation_identity::read_installation_journal_census(
                &owner,
                &root_token_from_path(&executable_dir).unwrap(),
                true,
            )
            .unwrap()
            .root_record
            .unwrap()
            .lifecycle
        };

        let (unresolved, _, _) = run_clean_entry_with(&home, &executable_dir, &root, || {
            Err(io::Error::other("no account folders"))
        });
        assert_eq!(unresolved, ExitCode::from(1));
        assert!(config_path(&home).is_file(), "nothing may go before this");

        let dirs = stores.to_vec();
        let (first, stdout, _) =
            run_clean_entry_with(&home, &executable_dir, &root, move || Ok(dirs.clone()));
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(first, ExitCode::from(1));
        let stdout = String::from_utf8_lossy(&stdout);
        let failed = format!("failed recognition-files [None]: {}: ", stores[0].display());
        assert!(stdout.contains(&failed), "{stdout}");
        assert!(stores[0].exists());
        assert!(
            !stores[1].exists(),
            "one held folder must not save the rest"
        );
        assert_eq!(lifecycle(), LifecycleState::Adopted);

        let dirs = stores.to_vec();
        let (second, _, stderr) =
            run_clean_entry_with(&home, &executable_dir, &root, move || Ok(dirs.clone()));
        assert_eq!(
            second,
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert!(!stores[0].exists());
        assert_eq!(lifecycle(), LifecycleState::Tombstoned);
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn clean_uninstall_preserves_manifest_and_second_run_is_generation_stable() {
        let root = root("clean-journal-idempotent");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, _binding) = full_install(&home, &executable_dir, &journal);
        let manifest = manifest::manifest_path(&journal);
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "manifest canary").unwrap();
        let unrelated = journal.join("unrelated-canary");
        fs::write(&unrelated, "journal data").unwrap();
        let generation = census_generation(&owner, &executable_dir);

        let (exit, _, stderr) = run_clean_entry(&home, &executable_dir, &root);
        assert_eq!(
            exit,
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert_eq!(
            solstone_core_installation_identity::read_installation_journal_census(
                &owner,
                &root_token_from_path(&executable_dir).unwrap(),
                true,
            )
            .unwrap()
            .root_record
            .unwrap()
            .lifecycle,
            LifecycleState::Tombstoned
        );
        assert!(manifest.exists());
        assert!(unrelated.exists());

        let preflight = crate::clean_uninstall::clean_uninstall_preflight(
            &owner,
            &root_token_from_path(&executable_dir).unwrap(),
            &config_path(&home),
        )
        .unwrap();
        assert_eq!(
            preflight.state,
            crate::clean_uninstall::CleanUninstallPreflightState::AlreadyComplete
        );
        let outcome = CleanUninstallOutcome::already_complete(
            preflight.journal_path.clone(),
            owner.platform(),
        );
        assert!(outcome.already_complete);
        assert_eq!(outcome.journal_path.as_deref(), Some(journal.as_path()));
        let (second_exit, _, second_stderr) = run_clean_entry(&home, &executable_dir, &root);
        assert_eq!(
            second_exit,
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&second_stderr)
        );
        assert_eq!(census_generation(&owner, &executable_dir), generation);
        assert!(manifest.exists());
        assert!(unrelated.exists());
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn clean_uninstall_preserves_journal_nested_in_or_equal_to_rclone_target() {
        for equal in [false, true] {
            let root = root(if equal {
                "clean-rclone-equal"
            } else {
                "clean-rclone-child"
            });
            let home = root.join("home");
            let executable_dir = root.join("install/bin");
            let rclone = home.join(".cache/solstone/rclone");
            let journal = if equal {
                rclone.clone()
            } else {
                rclone.join("journal")
            };
            let (owner, binding) = full_install(&home, &executable_dir, &journal);
            let manifest = manifest::manifest_path(&journal);
            fs::create_dir_all(manifest.parent().unwrap()).unwrap();
            fs::write(&manifest, "manifest canary").unwrap();
            let canary = journal.join("journal-canary");
            fs::write(&canary, "journal data").unwrap();

            let outcome = run_admitted_clean_cleanup(
                &home,
                &executable_dir,
                &root,
                &journal,
                &owner,
                &binding,
            );
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert!(outcome.results.iter().any(|result| {
                result.name == "rclone"
                    && result.state == crate::clean_uninstall::CleanUninstallState::Preserved
                    && result.mark == rclone_preservation_mark(owner.platform())
            }));
            assert!(manifest.exists());
            assert_eq!(fs::read(&manifest).unwrap(), b"manifest canary");
            assert!(canary.exists());
            assert_eq!(fs::read(&canary).unwrap(), b"journal data");
        }
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn tombstoned_rclone_journal_is_preserved_when_last_adopted_root_uninstalls() {
        let root = root("clean-rclone-tombstone");
        let home = root.join("home");
        let install_a = root.join("install-a/bin");
        let install_b = root.join("install-b/bin");
        let journal_a = home.join(".cache/solstone/rclone/old-journal");
        let journal_b = root.join("journal-b");
        let (owner, binding_a) = full_install(&home, &install_a, &journal_a);
        let manifest_a = manifest::manifest_path(&journal_a);
        fs::create_dir_all(manifest_a.parent().unwrap()).unwrap();
        fs::write(&manifest_a, "old manifest").unwrap();
        let session_a = solstone_core_installation_identity::admit_clean_uninstall(
            solstone_core_installation_identity::CleanUninstallRequest {
                owner: owner.clone(),
                root_token: root_token_from_path(&install_a).unwrap(),
                artifacts: ArtifactBindingEvidence::Fresh,
            },
        )
        .unwrap();
        session_a.commit_tombstone().unwrap();
        let (_same_owner, binding_b) = full_install(&home, &install_b, &journal_b);
        let manifest_b = manifest::manifest_path(&journal_b);
        fs::create_dir_all(manifest_b.parent().unwrap()).unwrap();
        fs::write(&manifest_b, "current manifest").unwrap();

        let outcome =
            run_admitted_clean_cleanup(&home, &install_b, &root, &journal_b, &owner, &binding_b);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(outcome.results.iter().any(|result| {
            result.name == "rclone"
                && result.state == crate::clean_uninstall::CleanUninstallState::Preserved
                && result.mark == rclone_preservation_mark(owner.platform())
        }));
        assert!(manifest_a.exists());
        assert_eq!(fs::read(&manifest_a).unwrap(), b"old manifest");
        assert!(manifest_b.exists());
        assert_eq!(fs::read(&manifest_b).unwrap(), b"current manifest");
        assert!(!config_path(&home).exists());
        assert_ne!(binding_a.namespace, binding_b.namespace);
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn invalid_config_refuses_clean_uninstall_without_mutation() {
        let root = root("clean-invalid-config");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        let config = config_path(&home);
        fs::write(&config, b"journal = [").unwrap();
        let record_path = owner
            .path()
            .join("namespaces")
            .join(binding.namespace.to_string())
            .join("record");
        let record = fs::read(&record_path).unwrap();
        let lock_path = owner.path().join("owner.lock");
        let lock = fs::read(&lock_path).unwrap();
        let config_bytes = fs::read(&config).unwrap();
        let canary = journal.join("canary");
        fs::write(&canary, "journal data").unwrap();

        let (exit, _, _) = run_clean_entry(&home, &executable_dir, &root);
        assert_eq!(exit, ExitCode::from(1));
        assert_eq!(fs::read(&record_path).unwrap(), record);
        assert_eq!(fs::read(&lock_path).unwrap(), lock);
        assert_eq!(fs::read(&config).unwrap(), config_bytes);
        assert!(canary.exists());
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn unreadable_identity_census_refuses_without_creating_or_mutating() {
        let root = root("clean-unreadable-census");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        let manifest = manifest::manifest_path(&journal);
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "manifest canary").unwrap();
        let unrelated = journal.join("unrelated-canary");
        fs::write(&unrelated, "journal data").unwrap();

        let lock_path = owner.path().join("owner.lock");
        fs::remove_file(&lock_path).unwrap();
        let identity_before = identity_snapshot(&owner.path());
        let config = config_path(&home);
        let config_before = fs::read(&config).unwrap();
        let manifest_before = fs::read(&manifest).unwrap();
        let unrelated_before = fs::read(&unrelated).unwrap();

        let (exit, _, stderr) = run_clean_entry(&home, &executable_dir, &root);
        assert_ne!(
            exit,
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert!(!lock_path.exists());
        assert_eq!(identity_snapshot(&owner.path()), identity_before);
        assert_eq!(fs::read(&config).unwrap(), config_before);
        assert_eq!(fs::read(&manifest).unwrap(), manifest_before);
        assert_eq!(fs::read(&unrelated).unwrap(), unrelated_before);
        let record_path = owner
            .path()
            .join("namespaces")
            .join(binding.namespace.to_string())
            .join("record");
        let record = decode_record(&fs::read(record_path).unwrap()).unwrap();
        assert_eq!(record.state, LifecycleState::Adopted);
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn disagreeing_config_journal_refuses_clean_uninstall_without_mutation() {
        let root = root("clean-disagreeing-config");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        let config = config_path(&home);
        let other_journal = root.join("other-journal");
        user_config::write_user_config(&config, &other_journal.to_string_lossy()).unwrap();
        let record_path = owner
            .path()
            .join("namespaces")
            .join(binding.namespace.to_string())
            .join("record");
        let record = fs::read(&record_path).unwrap();
        let config_bytes = fs::read(&config).unwrap();
        let canary = journal.join("canary");
        fs::write(&canary, "journal data").unwrap();

        let (exit, _, _) = run_clean_entry(&home, &executable_dir, &root);
        assert_eq!(exit, ExitCode::from(1));
        assert_eq!(fs::read(&record_path).unwrap(), record);
        assert_eq!(fs::read(&config).unwrap(), config_bytes);
        assert!(canary.exists());
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn journal_overlapping_identity_base_refuses_before_identity_writes() {
        for use_parent in [false, true] {
            let root = root(if use_parent {
                "clean-identity-parent"
            } else {
                "clean-identity-base"
            });
            let home = root.join("home");
            let executable_dir = root.join("install/bin");
            fs::create_dir_all(&home).unwrap();
            fs::create_dir_all(&executable_dir).unwrap();
            let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).unwrap();
            let journal = if use_parent {
                owner.path().ancestors().nth(2).unwrap().to_path_buf()
            } else {
                owner.path()
            };
            create_private_nested_dir(&home, &journal);
            let (owner, binding) = full_install(&home, &executable_dir, &journal);
            let config = config_path(&home);
            let config_bytes = fs::read(&config).unwrap();
            let record_path = owner
                .path()
                .join("namespaces")
                .join(binding.namespace.to_string())
                .join("record");
            let record = fs::read(&record_path).unwrap();
            let canary = journal.join("canary");
            fs::write(&canary, "journal data").unwrap();
            let identity_before = identity_snapshot(&owner.path());

            let (exit, _, _) = run_clean_entry(&home, &executable_dir, &root);
            assert_eq!(exit, ExitCode::from(1));
            assert_eq!(fs::read(&record_path).unwrap(), record);
            assert_eq!(fs::read(&config).unwrap(), config_bytes);
            assert_eq!(identity_snapshot(&owner.path()), identity_before);
            assert!(canary.exists());
        }
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn clean_uninstall_removes_only_bundled_user_skill_symlinks() {
        use std::os::unix::fs::symlink;

        let root = root("clean-user-skill");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        let bundled = executable_dir.join("solstone/talent/solstone");
        fs::create_dir_all(&bundled).unwrap();
        fs::write(bundled.join("SKILL.md"), "published skill\n").unwrap();
        let claude = home.join(".claude/skills/solstone");
        let codex = home.join(".codex/skills/solstone");
        let gemini = home.join(".gemini/skills/solstone");
        fs::create_dir_all(claude.parent().unwrap()).unwrap();
        fs::create_dir_all(codex.parent().unwrap()).unwrap();
        fs::create_dir_all(gemini.parent().unwrap()).unwrap();
        symlink(&bundled, &claude).unwrap();
        fs::create_dir(&codex).unwrap();
        fs::write(codex.join("owner.md"), "owner content").unwrap();
        let foreign = root.join("foreign-skill");
        fs::create_dir_all(&foreign).unwrap();
        symlink(&foreign, &gemini).unwrap();

        let outcome =
            run_admitted_clean_cleanup(&home, &executable_dir, &root, &journal, &owner, &binding);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(!claude.exists() && !claude.is_symlink());
        assert!(codex.is_dir());
        assert_eq!(
            fs::read_to_string(codex.join("owner.md")).unwrap(),
            "owner content"
        );
        assert!(gemini.is_symlink());
        assert!(outcome.results.iter().any(|result| {
            result.name == "user-skill"
                && result.path.as_deref() == Some(codex.as_path())
                && result.mark == crate::clean_uninstall::CleanUninstallMark::Foreign
        }));
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn clean_uninstall_preserves_symlinked_shared_target() {
        use std::os::unix::fs::symlink;

        let root = root("clean-rclone-symlink");
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        let manifest = manifest::manifest_path(&journal);
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "manifest canary").unwrap();
        let canary = journal.join("canary");
        fs::write(&canary, "journal data").unwrap();
        let rclone = home.join(".cache/solstone/rclone");
        fs::create_dir_all(rclone.parent().unwrap()).unwrap();
        symlink(&journal, &rclone).unwrap();

        let outcome =
            run_admitted_clean_cleanup(&home, &executable_dir, &root, &journal, &owner, &binding);
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(outcome.results.iter().any(|result| {
            result.name == "rclone"
                && result.state == crate::clean_uninstall::CleanUninstallState::Preserved
                && result.mark == rclone_preservation_mark(owner.platform())
        }));
        assert!(rclone.is_symlink());
        assert_eq!(fs::read_link(&rclone).unwrap(), journal);
        assert!(manifest.exists());
        assert_eq!(fs::read(&manifest).unwrap(), b"manifest canary");
        assert!(canary.exists());
        assert_eq!(fs::read(&canary).unwrap(), b"journal data");
    }
    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn clean_uninstall_copy_inspection_failure_never_tombstones_and_retry_preserves_journal() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let home = root.join("home");
        let executable_dir = root.join("install/bin");
        let journal = root.join("journal");
        let (owner, binding) = full_install(&home, &executable_dir, &journal);
        fs::write(journal.join("owner.txt"), "owner bytes\n").unwrap();
        fs::create_dir(journal.join("empty")).unwrap();
        let journal_before = identity_snapshot(&journal);
        let state_before = identity_snapshot(&owner.path());
        let skill = home.join(".claude/skills/solstone");
        create_private_nested_dir(&home, &skill);
        fs::write(skill.join("SKILL.md"), "published skill\n").unwrap();
        let (failed, _, _) = run_clean_entry(&home, &executable_dir, root);
        assert_ne!(failed, ExitCode::SUCCESS);
        assert_eq!(identity_snapshot(&journal), journal_before);
        assert_eq!(identity_snapshot(&owner.path()), state_before);
        assert_eq!(
            fs::read(skill.join("SKILL.md")).unwrap(),
            b"published skill\n"
        );
        let bundled = executable_dir.join("solstone/talent/solstone");
        fs::create_dir_all(&bundled).unwrap();
        fs::write(bundled.join("SKILL.md"), "published skill\n").unwrap();
        let (retry, _, stderr) = run_clean_entry(&home, &executable_dir, root);
        assert_eq!(
            retry,
            ExitCode::SUCCESS,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert!(!skill.exists());
        assert_eq!(identity_snapshot(&journal), journal_before);
        let record = solstone_core_installation_identity::read_installation_journal_census(
            &owner,
            &root_token_from_path(&executable_dir).unwrap(),
            true,
        )
        .unwrap()
        .root_record
        .unwrap();
        assert_eq!(record.lifecycle, LifecycleState::Tombstoned);
        assert_eq!(record.generation, binding.generation);
    }

    #[cfg(unix)]
    struct PanickingRunner;
    #[cfg(unix)]
    impl CommandRunner for PanickingRunner {
        fn run(&mut self, _request: &CommandRequest) -> Result<CommandOutput, String> {
            panic!("command runner must not be called when setup refuses argument on Unix");
        }
    }

    #[cfg(unix)]
    struct PanickingServiceOps;
    #[cfg(unix)]
    impl ServiceOps for PanickingServiceOps {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            panic!("service ops must not be called");
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            panic!("service ops must not be called");
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<(), String> {
            panic!("service ops must not be called");
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<CommandOutput, String> {
            panic!("service up must not be called");
        }
    }

    #[cfg(unix)]
    #[test]
    fn unix_refuses_explicit_initial_start_at_sign_in_before_any_runner_or_step() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("home");
        let executable_dir = temp.path().join("bin");
        let root = temp.path().join("root");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&executable_dir).unwrap();
        fs::create_dir_all(&root).unwrap();

        for choice in ["on", "off"] {
            let parsed_args = parse_args_at(
                &[
                    OsString::from("--yes"),
                    OsString::from("--initial-start-at-sign-in"),
                    OsString::from(choice),
                ],
                &root,
            )
            .unwrap();
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let exit = run_owner_setup_with_io_with_resolution_env(
                parsed_args,
                home.clone(),
                executable_dir.clone(),
                root.clone(),
                None,
                None,
                false,
                false,
                Seams {
                    runner: Box::new(PanickingRunner),
                    service_ops: Box::new(PanickingServiceOps),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(|| true),
                },
                &mut stdout,
                &mut stderr,
            );
            assert_eq!(exit, ExitCode::from(2));
        }
    }

    #[test]
    fn windows_retarget_rollback_policy_guards_every_boundary() {
        assert!(!should_rollback_windows_retarget(false, 1, false, None));
        assert!(!should_rollback_windows_retarget(true, 0, false, Some(0)));
        assert!(!should_rollback_windows_retarget(true, 1, true, Some(0)));
        assert!(!should_rollback_windows_retarget(true, 1, false, Some(0)));
        assert!(!should_rollback_windows_retarget(
            true,
            1,
            false,
            Some(WINDOWS_SERVICE_POST_UPDATE_DRIFT_EXIT_CODE)
        ));
        // Failures before `service install` ran, or pre-update/rolled-back exit 1, roll back.
        assert!(should_rollback_windows_retarget(true, 1, false, None));
        assert!(should_rollback_windows_retarget(true, 2, false, None));
        assert!(should_rollback_windows_retarget(true, 1, false, Some(1)));
    }

    #[cfg(windows)]
    #[test]
    fn rollback_windows_retarget_does_not_clobber_config_after_concurrent_switch() {
        let root = TestRoot::new("rollback-concurrent");
        let home = root.join("home");
        let bin = root.join("bin");
        let repo = root.join("repo");
        let journal_a = root.join("journal-a");
        let journal_b = root.join("journal-b");
        let journal_c = root.join("journal-c");
        for dir in [&home, &bin, &repo, &journal_a, &journal_b, &journal_c] {
            fs::create_dir_all(dir).unwrap();
        }
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Windows).unwrap();
        let root_token = root_token_from_path(&repo).unwrap();
        let token_a = journal_token_from_path(&journal_a).unwrap();
        let token_b = journal_token_from_path(&journal_b).unwrap();
        let token_c = journal_token_from_path(&journal_c).unwrap();
        let mut admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: token_a,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: solstone_core_installation_identity::LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        let prev_binding = admission.binding().clone();
        let cfg = config_path(&home);
        user_config::write_user_config(&cfg, &journal_a.to_string_lossy()).unwrap();
        let prev_config = user_config::snapshot_user_config(&cfg).unwrap();

        // Simulate retarget A -> B followed by a concurrent switch B -> C.
        admission.retarget_journal(token_b.clone()).unwrap();
        admission.retarget_journal(token_c.clone()).unwrap();
        drop(admission);
        user_config::write_user_config(&cfg, &journal_c.to_string_lossy()).unwrap();

        rollback_windows_retarget(
            &home,
            &bin,
            &repo,
            &prev_binding,
            &token_b,
            prev_config.as_deref(),
        )
        .unwrap();

        let current = load_installation_binding(&owner, &root_token).unwrap();
        assert_eq!(current.journal_token, token_c);
        assert_eq!(
            user_config::read_user_config(&cfg)
                .get("journal")
                .map(String::as_str),
            Some(journal_c.to_string_lossy().as_ref())
        );
    }

    #[cfg(windows)]
    #[test]
    fn rollback_windows_retarget_restores_identity_and_config_when_uncontended() {
        let root = TestRoot::new("rollback-uncontended");
        let home = root.join("home");
        let bin = root.join("bin");
        let repo = root.join("repo");
        let journal_a = root.join("journal-a");
        let journal_b = root.join("journal-b");
        for dir in [&home, &bin, &repo, &journal_a, &journal_b] {
            fs::create_dir_all(dir).unwrap();
        }
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Windows).unwrap();
        let root_token = root_token_from_path(&repo).unwrap();
        let token_a = journal_token_from_path(&journal_a).unwrap();
        let token_b = journal_token_from_path(&journal_b).unwrap();
        let mut admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: token_a.clone(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: solstone_core_installation_identity::LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        let prev_binding = admission.binding().clone();
        let cfg = config_path(&home);
        user_config::write_user_config(&cfg, &journal_a.to_string_lossy()).unwrap();
        let prev_config = user_config::snapshot_user_config(&cfg).unwrap();

        admission.retarget_journal(token_b.clone()).unwrap();
        drop(admission);
        user_config::write_user_config(&cfg, &journal_b.to_string_lossy()).unwrap();

        rollback_windows_retarget(
            &home,
            &bin,
            &repo,
            &prev_binding,
            &token_b,
            prev_config.as_deref(),
        )
        .unwrap();

        let current = load_installation_binding(&owner, &root_token).unwrap();
        assert_eq!(current.journal_token, token_a);
        assert_eq!(
            user_config::read_user_config(&cfg)
                .get("journal")
                .map(String::as_str),
            Some(journal_a.to_string_lossy().as_ref())
        );
    }

    #[test]
    fn user_config_snapshot_and_restore_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        assert_eq!(user_config::snapshot_user_config(&path).unwrap(), None);
        user_config::write_user_config(&path, "/tmp/journal-b").unwrap();
        assert!(path.exists());
        user_config::restore_user_config(&path, None).unwrap();
        assert!(!path.exists());

        std::fs::write(&path, b"journal = \"/tmp/journal-a\"\ncustom = true\n").unwrap();
        let saved = user_config::snapshot_user_config(&path).unwrap();
        user_config::write_user_config(&path, "/tmp/journal-b").unwrap();
        user_config::restore_user_config(&path, saved.as_deref()).unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"journal = \"/tmp/journal-a\"\ncustom = true\n"
        );
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn setup_upgrades_older_wrapper_without_force_and_honors_skip_wrapper() {
        for skip_wrapper in [false, true] {
            let label = if skip_wrapper {
                "wrapper-version-skip"
            } else {
                "wrapper-version-upgrade"
            };
            let root = root(label);
            let home = root.join("home");
            let executable_dir = root.join("usr/bin");
            let journal = root.join("journal");
            fs::create_dir_all(&executable_dir).unwrap();
            let wrapper_path = home.join(".local/bin/solstone");

            let make_seams = || {
                let doctor = CommandOutput {
                    exit_code: 0,
                    stdout: "{}".into(),
                    stderr: String::new(),
                    timed_out: false,
                };
                Seams {
                    runner: Box::new(Runner(vec![doctor].into())),
                    service_ops: Box::new(HealthyService),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(|| true),
                }
            };

            let run_with = |extra: &[&str]| {
                let mut argv = vec![
                    "--yes".to_owned(),
                    "--journal".to_owned(),
                    journal.display().to_string(),
                    "--skip-models".to_owned(),
                    "--skip-skills".to_owned(),
                    "--skip-brain".to_owned(),
                ];
                argv.extend(extra.iter().map(|s| (*s).to_owned()));
                let args = parsed(&argv, &root);
                let mut stdout = Vec::new();
                let mut stderr = Vec::new();
                let exit = run_owner_setup_with_io(
                    args,
                    home.clone(),
                    executable_dir.clone(),
                    root.to_path_buf(),
                    false,
                    false,
                    make_seams(),
                    &mut stdout,
                    &mut stderr,
                );
                (
                    exit,
                    String::from_utf8_lossy(&stdout).into_owned(),
                    String::from_utf8_lossy(&stderr).into_owned(),
                )
            };

            // 1. Initial setup installs wrapper (current version) and records service ok.
            let (exit, _, stderr) = run_with(&[]);
            assert_eq!(exit, ExitCode::SUCCESS, "{label}: {stderr}");
            let installed_wrapper = fs::read_to_string(&wrapper_path).unwrap();
            let parsed_v9 = crate::wrapper::parse_wrapper(
                crate::wrapper::WrapperCommand::Solstone,
                &installed_wrapper,
            )
            .expect("v9 wrapper");
            assert_eq!(parsed_v9.version, crate::wrapper::WRAPPER_VERSION);
            let guard = parsed_v9.guard.expect("wrapper guard");

            // Write the guarded service artifact on disk (matching what real `service install`
            // writes so `can_skip` sees the recorded service unit path and identity evidence
            // sees a matching guarded service unit).
            let service_path = steps::service_artifact_path(&home)
                .expect("resolve service artifact")
                .expect("supported test platform");
            fs::create_dir_all(service_path.parent().unwrap()).unwrap();
            let unit_body = solstone_core_installation_identity::service_guard_environment(&guard)
                .into_iter()
                .map(|(k, v)| format!("Environment={k}={v}"))
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(&service_path, &unit_body).unwrap();

            // 2. Replace with a real published v8 wrapper targeting the SAME executable_dir
            //    (the .deb/.rpm in-place upgrade shape where /usr/bin and guard fields do not change).
            let published_v8 = crate::wrapper::render_wrapper_version(
                crate::wrapper::WrapperCommand::Solstone,
                &journal,
                &executable_dir.join("solstone"),
                Some(&guard),
                8,
            )
            .unwrap()
            .replacen(
                "managed by 'solstone journal config'.",
                "managed by 'journal config'.",
                1,
            );
            fs::write(&wrapper_path, &published_v8).unwrap();

            // 3. Re-run WITHOUT --force (with or without --skip-wrapper).
            let extra: &[&str] = if skip_wrapper {
                &["--skip-wrapper"]
            } else {
                &[]
            };
            let (exit, _, stderr) = run_with(extra);
            assert_eq!(exit, ExitCode::SUCCESS, "{label}: {stderr}");

            let manifest =
                manifest::read_manifest(&manifest::manifest_path(&journal)).expect("manifest");
            let wrapper_step = manifest
                .steps
                .iter()
                .find(|s| s["name"] == "wrapper")
                .unwrap();
            let service_step = manifest
                .steps
                .iter()
                .find(|s| s["name"] == "service")
                .unwrap();

            assert_eq!(
                service_step["status"], "skipped",
                "{label}: service must not be reinstalled on wrapper version bump"
            );
            assert_eq!(service_step["reason"], "prior_run_ok", "{label}");

            if skip_wrapper {
                assert_eq!(fs::read_to_string(&wrapper_path).unwrap(), published_v8);
                assert_eq!(wrapper_step["status"], "skipped");
                assert_eq!(wrapper_step["reason"], "--skip-wrapper");
            } else {
                let upgraded = fs::read_to_string(&wrapper_path).unwrap();
                let parsed_upgraded = crate::wrapper::parse_wrapper(
                    crate::wrapper::WrapperCommand::Solstone,
                    &upgraded,
                )
                .expect("upgraded wrapper");
                assert_eq!(parsed_upgraded.version, crate::wrapper::WRAPPER_VERSION);
                assert_eq!(parsed_upgraded.guard, Some(guard));
                assert_eq!(wrapper_step["status"], "ok");
            }
        }
    }

    // Setup writes no launchers on a Mac, so there is none to replace.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn clean_uninstall_flow_spares_guarded_launcher_replaced_during_confirmation() {
        for swap_kind in ["foreign", "symlink-to-valid"] {
            let root = root(&format!("clean-flow-swap-{swap_kind}"));
            let home = root.join("home");
            let executable_dir = root.join("bin");
            let journal = root.join("journal");
            fs::create_dir_all(&home).unwrap();
            fs::create_dir_all(&executable_dir).unwrap();
            fs::write(executable_dir.join("solstone"), "#!/bin/sh\nexit 0\n").unwrap();
            fs::create_dir_all(&journal).unwrap();

            let service_path = steps::service_artifact_path(&home)
                .expect("resolve service artifact")
                .expect("supported unix test platform");
            let mut setup_stdout = Vec::new();
            let mut setup_stderr = Vec::new();
            let setup_args = parsed(
                &[
                    "--yes".into(),
                    "--journal".into(),
                    journal.to_string_lossy().into_owned(),
                    "--skip-models".into(),
                    "--skip-skills".into(),
                    "--skip-brain".into(),
                ],
                &root,
            );
            assert_eq!(
                run_owner_setup_with_io_with_resolution_env(
                    setup_args,
                    home.clone(),
                    executable_dir.clone(),
                    root.to_path_buf(),
                    None,
                    None,
                    false,
                    false,
                    Seams {
                        runner: Box::new(ServiceArtifactRunner::new(service_path.clone())),
                        service_ops: Box::new(HealthyService),
                        check_report_builder: Box::new(Check),
                        already_keeps_journal_probe: no_probe,
                        prompt: Box::new(Prompt),
                        recognition_dirs: Box::new(|| Ok(Vec::new())),
                        confirm_clean_uninstall: Box::new(|| true),
                    },
                    &mut setup_stdout,
                    &mut setup_stderr,
                ),
                ExitCode::SUCCESS
            );

            let wrappers = wrapper_paths(&home);
            let original_wrapper = fs::read_to_string(&wrappers.solstone).unwrap();
            let parsed_wrapper = crate::wrapper::parse_wrapper(
                crate::wrapper::WrapperCommand::Solstone,
                &original_wrapper,
            )
            .expect("installed guarded wrapper");
            let guard = parsed_wrapper.guard.expect("wrapper guard");
            let legacy_body = crate::wrapper::render_wrapper_version(
                crate::wrapper::WrapperCommand::LegacyJournal,
                &journal,
                &root.join("older/bin/journal"),
                Some(&guard),
                8,
            )
            .unwrap();
            fs::write(&wrappers.legacy_journal, &legacy_body).unwrap();

            let solstone_path = wrappers.solstone.clone();
            let backup_valid = root.join("valid-guarded-target");
            let original_clone = original_wrapper.clone();
            let mut clean_stdout = Vec::new();
            let mut clean_stderr = Vec::new();
            let clean_args = parsed(&["--clean-uninstall".into()], &root);
            let exit = run_owner_setup_with_io_with_resolution_env(
                clean_args,
                home.clone(),
                executable_dir,
                root.to_path_buf(),
                None,
                None,
                true,
                false,
                Seams {
                    runner: Box::new(ServiceArtifactRunner::new(service_path)),
                    service_ops: Box::new(HealthyService),
                    check_report_builder: Box::new(Check),
                    already_keeps_journal_probe: no_probe,
                    prompt: Box::new(Prompt),
                    recognition_dirs: Box::new(|| Ok(Vec::new())),
                    confirm_clean_uninstall: Box::new(move || {
                        fs::remove_file(&solstone_path).unwrap();
                        if swap_kind == "foreign" {
                            fs::write(&solstone_path, "#!/bin/sh\necho custom\n").unwrap();
                        } else {
                            fs::write(&backup_valid, &original_clone).unwrap();
                            std::os::unix::fs::symlink(&backup_valid, &solstone_path).unwrap();
                        }
                        true
                    }),
                },
                &mut clean_stdout,
                &mut clean_stderr,
            );
            assert_eq!(exit, ExitCode::SUCCESS, "{swap_kind}");
            let stdout_text = String::from_utf8_lossy(&clean_stdout);
            let locale = solstone_core_cli_copy::cli_locale();
            let remove_badge = format!(
                "[{}]",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.setup.clean.confirm.marker.remove",
                    &[],
                )
            );
            assert!(
                stdout_text.lines().any(|line| {
                    line.trim_start().starts_with(&remove_badge)
                        && line.contains(&wrappers.solstone.display().to_string())
                }),
                "{swap_kind}: preview must show solstone as removable before swap:\n{stdout_text}"
            );
            assert!(
                stdout_text.lines().any(|line| {
                    line.trim_start().starts_with(&remove_badge)
                        && line.contains(&wrappers.legacy_journal.display().to_string())
                }),
                "{swap_kind}: preview must show legacy journal as removable before swap:\n{stdout_text}"
            );
            assert!(
                stdout_text.contains("skipped wrapper"),
                "{swap_kind}: wrapper step must skip after swap:\n{stdout_text}"
            );
            if swap_kind == "foreign" {
                assert_eq!(
                    fs::read_to_string(&wrappers.solstone).unwrap(),
                    "#!/bin/sh\necho custom\n"
                );
            } else {
                assert!(
                    wrappers
                        .solstone
                        .symlink_metadata()
                        .unwrap()
                        .file_type()
                        .is_symlink()
                );
            }
            assert_eq!(
                fs::read_to_string(&wrappers.legacy_journal).unwrap(),
                legacy_body
            );
        }
    }
}
