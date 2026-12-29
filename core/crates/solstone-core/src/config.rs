// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native owner-facing `journal config`.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use solstone_core_cli::{ConfigAction, ConfigCommand, ConfigJournalOptions};
use solstone_core_installation_identity::{
    OwnerBase, PlatformTag, SetupAdmissionRequest, admit_journal_relocation,
    journal_token_from_path, namespace_name, root_token_from_path,
};
use solstone_core_journal::{
    JournalPathReportError, Source, discover_home, read_config_journal,
    resolve_current_journal_report_with,
};
use solstone_core_setup::{
    identity_evidence::gather_artifact_evidence,
    manifest::{legacy_manifest_evidence, manifest_path},
    refuse_journal_in_program_folder,
    wrapper::{
        WrapperCommand, parse_wrapper, render_wrapper, validate_wrapper_inputs, wrapper_lock,
        wrapper_paths, write_wrappers_atomically,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RequestedAction {
    Move,
    Switch,
    Force,
}
impl From<ConfigAction> for RequestedAction {
    fn from(v: ConfigAction) -> Self {
        match v {
            ConfigAction::Move => Self::Move,
            ConfigAction::Switch => Self::Switch,
            ConfigAction::Force => Self::Force,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Proceed,
    Move,
    Switch,
    Noop,
    Refuse,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JournalChange {
    pub current_path: PathBuf,
    pub target_path: PathBuf,
    pub paths_equal: bool,
    pub current_active: bool,
    pub target_active: bool,
    pub current_exists: bool,
    pub target_exists: bool,
    pub target_parent_exists: bool,
    pub current_device: Option<u64>,
    pub target_parent_device: Option<u64>,
    pub same_filesystem: Option<bool>,
    pub service_installed: bool,
    pub service_running: bool,
    pub action: Option<RequestedAction>,
    pub yes: bool,
    pub dry_run: bool,
    pub sol_bin: PathBuf,
    pub alias: PathBuf,
    pub home_dir: PathBuf,
    pub identity_root: PathBuf,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decision {
    pub action: Action,
    pub exit_code: u8,
    pub message: Option<String>,
    pub plan_only: bool,
}
fn decision(action: Action, exit_code: u8) -> Decision {
    Decision {
        action,
        exit_code,
        message: None,
        plan_only: false,
    }
}
fn state(active: bool) -> String {
    if active {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.state.active",
            &[],
        )
    } else {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.state.not.active",
            &[],
        )
    }
}
fn valid_flags(c: &JournalChange) -> &'static str {
    if c.current_active && !c.target_active {
        "--move, --switch"
    } else {
        "--switch, --force"
    }
}
fn refusal(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.refusal.current.current.state.and.target",
        [
            ("current_state", &state(c.current_active)),
            ("target_state", &state(c.target_active)),
            ("flags", &valid_flags(c)),
        ],
    )
}
fn missing_parent(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.missing.parent.move.target.parent.does.not",
        [("directory", &c.target_path.parent().unwrap().display())],
    )
}
fn missing_current(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.missing.current.move.source.does.not.exist",
        [("path", &c.current_path.display())],
    )
}
fn existing_target(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.existing.target.move.target.already.exists.path",
        [("path", &c.target_path.display())],
    )
}
fn cross_filesystem(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem",
        [
            (
                "source_device",
                &c.current_device
                    .map_or_else(|| "None".to_owned(), |v| v.to_string()),
            ),
            (
                "target_device",
                &c.target_parent_device
                    .map_or_else(|| "None".to_owned(), |v| v.to_string()),
            ),
        ],
    )
}
fn overlapping_paths(c: &JournalChange) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.overlap",
        [
            ("target", &c.target_path.display()),
            ("current", &c.current_path.display()),
        ],
    )
}
fn paths_overlap(current: &Path, target: &Path) -> bool {
    solstone_core_journal_io::path_overlap::posix_folders_overlap(current, target).unwrap_or(true)
}
pub(crate) fn decide(c: &JournalChange) -> Decision {
    if c.paths_equal {
        return decision(Action::Noop, 0);
    }
    if paths_overlap(&c.current_path, &c.target_path) {
        return Decision {
            action: Action::Refuse,
            exit_code: 1,
            message: Some(overlapping_paths(c)),
            plan_only: false,
        };
    }
    if c.action.is_none() {
        return if !c.current_active && !c.target_active {
            Decision {
                plan_only: c.dry_run,
                ..decision(Action::Proceed, 0)
            }
        } else {
            Decision {
                action: Action::Refuse,
                exit_code: 1,
                message: Some(refusal(c)),
                plan_only: false,
            }
        };
    }
    if c.action == Some(RequestedAction::Force) {
        return Decision {
            plan_only: c.dry_run,
            ..decision(Action::Switch, 0)
        };
    }
    if c.action == Some(RequestedAction::Move) {
        let message = if !c.target_parent_exists {
            Some(missing_parent(c))
        } else if !c.current_exists {
            Some(missing_current(c))
        } else if c.target_exists {
            Some(existing_target(c))
        } else if c.target_active {
            Some(solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.decide.move.requires.not.active.target",
                [
                    ("current_state", &state(c.current_active)),
                    ("target_state", &state(c.target_active)),
                ],
            ))
        } else if c.same_filesystem == Some(false) {
            Some(cross_filesystem(c))
        } else {
            None
        };
        if let Some(message) = message {
            return Decision {
                action: Action::Refuse,
                exit_code: 1,
                message: Some(message),
                plan_only: false,
            };
        }
        if c.dry_run {
            return Decision {
                action: Action::Move,
                exit_code: 0,
                message: None,
                plan_only: true,
            };
        }
        if !c.yes {
            return Decision {
                action: Action::Move,
                exit_code: 1,
                message: None,
                plan_only: true,
            };
        }
        return decision(Action::Move, 0);
    }
    if c.action == Some(RequestedAction::Switch) {
        if c.dry_run {
            return Decision {
                action: Action::Switch,
                exit_code: 0,
                message: None,
                plan_only: true,
            };
        }
        if !c.yes {
            return Decision {
                action: Action::Switch,
                exit_code: 1,
                message: None,
                plan_only: true,
            };
        }
        return decision(Action::Switch, 0);
    }
    Decision {
        action: Action::Refuse,
        exit_code: 1,
        message: Some(refusal(c)),
        plan_only: false,
    }
}
fn plan(c: &JournalChange, d: &Decision) -> String {
    let mut lines = vec![
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.plan.summary",
            &[],
        ),
        "".into(),
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.current.path.state",
            [
                ("path", &c.current_path.display()),
                ("state", &state(c.current_active)),
            ],
        ),
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.target.path.state",
            [
                ("path", &c.target_path.display()),
                ("state", &state(c.target_active)),
            ],
        ),
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.action.action",
            [(
                "action",
                &match d.action {
                    Action::Move => solstone_core_cli_copy::render_for(
                        crate::host_locale(),
                        "journal.cli.host.config.plan.move",
                        &[],
                    ),
                    Action::Switch => solstone_core_cli_copy::render_for(
                        crate::host_locale(),
                        "journal.cli.host.config.plan.switch",
                        &[],
                    ),
                    _ => solstone_core_cli_copy::render_for(
                        crate::host_locale(),
                        "journal.cli.host.config.plan.proceed",
                        &[],
                    ),
                },
            )],
        ),
        service_summary(c, d),
    ];
    if d.action == Action::Move {
        // Intentionally preserve Python's truthy collapse of an unknown device.
        lines.push(if c.same_filesystem.unwrap_or(false) {
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.plan.filesystem.same.device",
                &[],
            )
        } else {
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.plan.filesystem.different.devices",
                &[],
            )
        });
    }
    if d.action == Action::Switch {
        lines.push(String::new());
        lines.push(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.current.left.intact.re.adopt",
            [("path", &c.current_path.display())],
        ));
    }
    lines.push(String::new());
    lines.push(if c.dry_run {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.dry.run.yes.nothing.will",
            &[],
        )
    } else {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.plan.re.run.with.yes.proceed",
            &[],
        )
    });
    lines.join("\n")
}
fn service_summary(c: &JournalChange, d: &Decision) -> String {
    if d.action == Action::Move {
        if !c.service_installed {
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.service.summary.service.not.installed.will.move",
                &[],
            )
        } else if !c.service_running {
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.service.summary.service.installed.but.not.running",
                &[],
            )
        } else {
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.service.summary.service.installed.and.running.will",
                &[],
            )
        }
    } else if !c.service_installed {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.service.summary.service.not.installed.will.rewrite",
            &[],
        )
    } else if !c.service_running {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper",
            &[],
        )
    } else {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart",
            &[],
        )
    }
}

pub(crate) enum ServiceCommandResult {
    Exited {
        code: i32,
    },
    #[cfg(all(test, unix))]
    ExecutableMissing {
        error: io::Error,
    },
}
pub(crate) trait ServiceCommandRunner {
    fn prepare(&self, change: &JournalChange) -> Result<(bool, bool), String>;
    fn run(&self, executable: &Path, args: &[&str]) -> ServiceCommandResult;
    fn publish(
        &self,
        guard: &solstone_core_installation_identity::GuardFields,
    ) -> Result<(), String>;
}
struct RealServiceRunner {
    #[cfg(unix)]
    relocation: std::cell::RefCell<Option<crate::service::JournalRelocation>>,
}
impl ServiceCommandRunner for RealServiceRunner {
    fn prepare(&self, change: &JournalChange) -> Result<(bool, bool), String> {
        #[cfg(unix)]
        {
            let relocation = crate::service::JournalRelocation::prepare(
                &change.home_dir,
                &change.sol_bin,
                &change.current_path,
                &change.identity_root,
            )?;
            let state = (relocation.installed(), relocation.running());
            self.relocation.replace(Some(relocation));
            Ok(state)
        }
        #[cfg(not(unix))]
        {
            let _ = change;
            Err(solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.prepare.folder.relocation.requires.managed.posix",
                &[],
            ))
        }
    }
    fn run(&self, executable: &Path, args: &[&str]) -> ServiceCommandResult {
        #[cfg(unix)]
        {
            let _ = executable;
            let result = match args {
                ["journal", "service", "stop"] => self
                    .relocation
                    .borrow_mut()
                    .as_mut()
                    .expect("prepared relocation")
                    .stop(),
                ["journal", "service", "start"]
                | ["journal", "service", "restart", "--if-installed"] => self
                    .relocation
                    .borrow_mut()
                    .as_mut()
                    .expect("prepared relocation")
                    .start(),
                _ => Err(solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.unsupported.folder.service.action",
                    &[],
                )),
            };
            if let Err(error) = &result {
                eprintln!("{error}");
            }
            ServiceCommandResult::Exited {
                code: if result.is_ok() { 0 } else { 1 },
            }
        }
        #[cfg(not(unix))]
        {
            let _ = (executable, args);
            ServiceCommandResult::Exited { code: 1 }
        }
    }
    fn publish(
        &self,
        guard: &solstone_core_installation_identity::GuardFields,
    ) -> Result<(), String> {
        #[cfg(unix)]
        {
            self.relocation
                .borrow_mut()
                .as_mut()
                .expect("prepared relocation")
                .publish(guard)
        }
        #[cfg(not(unix))]
        {
            let _ = guard;
            Err(solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.prepare.folder.relocation.requires.managed.posix",
                &[],
            ))
        }
    }
}
fn wrapper_refusal(path: &Path) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run",
        [("wrapper", &path.display())],
    )
}
fn active(path: &Path) -> Result<bool, String> {
    if !path.is_dir() {
        return Ok(false);
    }
    let file = path.join("config/journal.json");
    let text = match fs::read_to_string(&file) {
        Ok(v) => v,
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(false);
        }
        Err(_) => return Err(corrupt(&file)),
    };
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| corrupt(&file))?;
    let Some(object) = value.as_object() else {
        return Err(corrupt(&file));
    };
    Ok(object
        .get("setup")
        .and_then(serde_json::Value::as_object)
        .and_then(|s| s.get("completed_at"))
        .and_then(serde_json::Value::as_f64)
        .is_some_and(|v| v > 0.0))
}
fn corrupt(path: &Path) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.config.corrupt.settings.file.at.path.couldn",
        [("path", &path.display())],
    )
}
fn home() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

#[cfg(unix)]
fn filesystem_device(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;

    fs::metadata(path).ok().map(|metadata| metadata.dev())
}

#[cfg(not(unix))]
fn filesystem_device(_path: &Path) -> Option<u64> {
    None
}

fn resolve_non_strict_in(path: &Path, owner_home: &Path) -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    resolve_non_strict_from(path, owner_home, &cwd)
}
fn resolve_non_strict_from(path: &Path, home: &Path, cwd: &Path) -> PathBuf {
    let mut components = path.components();
    let expanded = match components.next() {
        Some(std::path::Component::Normal(component)) if component == "~" => {
            home.join(components.as_path())
        }
        _ => path.to_path_buf(),
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        cwd.join(expanded)
    };

    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        match component {
            std::path::Component::Prefix(prefix) => resolved.push(prefix.as_os_str()),
            std::path::Component::RootDir => resolved.push(Path::new("/")),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                resolved.pop();
            }
            std::path::Component::Normal(component) => {
                let candidate = resolved.join(component);
                resolved = candidate.canonicalize().unwrap_or(candidate);
            }
        }
    }
    resolved
}
fn project_root() -> Option<PathBuf> {
    solstone_core::installation_context::project_root_from_current_executable()
}

fn identity_root_from_current_executable() -> Result<PathBuf, String> {
    solstone_core::installation_context::identity_root_from_current_executable().map_err(|error| {
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.identity.root.from.current.executable",
            [("error", &error)],
        )
    })
}

fn is_source_checkout() -> bool {
    project_root().is_some_and(|root| root.join(".git").exists())
}
enum RewriteError {
    Refusal(String),
    Install(String),
}

struct WrapperTargets {
    solstone: PathBuf,
}

fn legacy_manifest_for_rewrite(
    change: &JournalChange,
) -> solstone_core_installation_identity::LegacyManifestEvidence {
    // A switch keeps the current journal in place, whereas a move has already
    // renamed it to the target before wrapper rewriting begins.
    let journal = if change.current_path.exists() {
        &change.current_path
    } else {
        &change.target_path
    };
    legacy_manifest_evidence(&manifest_path(journal))
}

fn read_wrapper_targets(change: &JournalChange) -> Result<WrapperTargets, RewriteError> {
    let sol_alias = change.alias.clone();
    let sol_content = fs::read_to_string(&sol_alias).map_err(|e| {
        RewriteError::Refusal(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.read.wrapper.targets.cannot.read.path.e",
            [("path", &sol_alias.display()), ("e", &e)],
        ))
    })?;
    let Some(sol_wrapper) = parse_wrapper(WrapperCommand::Solstone, &sol_content) else {
        return Err(RewriteError::Refusal(wrapper_refusal(&sol_alias)));
    };
    if resolve_non_strict_in(Path::new(&sol_wrapper.journal), &change.home_dir)
        != change.current_path
    {
        return Err(RewriteError::Refusal(solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command",
            &[],
        )));
    }
    validate_wrapper_inputs(
        WrapperCommand::Solstone,
        &change.target_path,
        &sol_wrapper.sol_bin,
    )
    .map_err(|error| RewriteError::Refusal(error.to_string()))?;
    Ok(WrapperTargets {
        solstone: sol_wrapper.sol_bin,
    })
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! { static BEFORE_RELOCATION_ADMISSION: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) }; }

fn admit_rewrite(
    change: &JournalChange,
) -> Result<solstone_core_installation_identity::SetupAdmission, RewriteError> {
    #[cfg(all(test, feature = "full-tests"))]
    BEFORE_RELOCATION_ADMISSION.with(|slot| {
        if let Some(hook) = slot.borrow_mut().take() {
            hook();
        }
    });
    let root_token = root_token_from_path(&change.identity_root).map_err(|error| {
        RewriteError::Refusal(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.admit.rewrite.identity.root",
            [("error", &error)],
        ))
    })?;
    let namespace = namespace_name(PlatformTag::current(), &root_token);
    admit_journal_relocation(
        SetupAdmissionRequest {
            owner: OwnerBase::at_home(change.home_dir.clone(), PlatformTag::current()).map_err(
                |error| {
                    RewriteError::Refusal(solstone_core_cli_copy::display_for(
                        crate::host_locale(),
                        "journal.cli.host.config.admit.rewrite.identity.owner",
                        [("error", &error)],
                    ))
                },
            )?,
            root_token,
            journal_token: journal_token_from_path(&change.current_path).map_err(|error| {
                RewriteError::Refusal(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.admit.rewrite.path",
                    [("error", &error)],
                ))
            })?,
            journal_is_explicit: false,
            accept_prepared_retarget: false,
            legacy_manifest: legacy_manifest_for_rewrite(change),
            artifacts: gather_artifact_evidence(&change.home_dir, &namespace),
        },
        &|token| refuse_journal_in_program_folder(&token.to_path_buf(), &change.sol_bin),
    )
    .map_err(|error| {
        RewriteError::Refusal(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.admit.rewrite.identity.admission",
            [("error", &error)],
        ))
    })
}

fn rewrite_preflighted(
    change: &JournalChange,
    targets: &WrapperTargets,
    admission: &mut solstone_core_installation_identity::SetupAdmission,
) -> Result<(PathBuf, solstone_core_installation_identity::GuardFields), RewriteError> {
    rewrite_preflighted_with(change, targets, admission, write_wrappers_atomically)
}

fn rewrite_preflighted_with(
    change: &JournalChange,
    targets: &WrapperTargets,
    admission: &mut solstone_core_installation_identity::SetupAdmission,
    publish_wrappers: impl FnOnce(
        &[(PathBuf, String)],
    ) -> Result<(), solstone_core_setup::wrapper::WrapperError>,
) -> Result<(PathBuf, solstone_core_installation_identity::GuardFields), RewriteError> {
    let sol_alias = change.alias.clone();
    admission
        .retarget_journal(
            journal_token_from_path(&change.target_path)
                .map_err(|error| RewriteError::Refusal(error.to_string()))?,
        )
        .map_err(|error| RewriteError::Install(error.to_string()))?;
    let guard = solstone_core_installation_identity::GuardFields::from_binding(admission.binding());
    publish_wrappers(&[(
        sol_alias,
        render_wrapper(
            WrapperCommand::Solstone,
            &change.target_path,
            &targets.solstone,
            &guard,
        )
        .map_err(|error| RewriteError::Refusal(error.to_string()))?,
    )])
    .map_err(|error| RewriteError::Install(error.to_string()))?;
    solstone_core_setup::user_config::write_user_config(
        &solstone_core_setup::user_config::config_path(&change.home_dir),
        change.target_path.to_str().ok_or_else(|| {
            RewriteError::Install(solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.rewrite.preflighted.with.path.not.utf8",
                &[],
            ))
        })?,
    )
    .map_err(|error| RewriteError::Install(error.to_string()))?;
    Ok((targets.solstone.clone(), guard))
}

fn shell_word(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

fn coordinates_agree(change: &JournalChange) -> bool {
    if read_config_journal(&change.home_dir)
        .ok()
        .flatten()
        .map(PathBuf::from)
        .as_ref()
        != Some(&change.target_path)
    {
        return false;
    }
    let Ok(root) = root_token_from_path(&change.identity_root) else {
        return false;
    };
    let Ok(owner) = OwnerBase::at_home(change.home_dir.clone(), PlatformTag::current()) else {
        return false;
    };
    let Ok(binding) = solstone_core_installation_identity::load_installation_binding(&owner, &root)
    else {
        return false;
    };
    if binding.journal_token.to_path_buf() != change.target_path {
        return false;
    }
    let expected = solstone_core_installation_identity::GuardFields::from_binding(&binding);
    let evidence = solstone_core_setup::identity_evidence::gather_setup_artifact_evidence(
        &change.home_dir,
        &binding.namespace,
        false,
    );
    evidence.solstone_wrapper().guard() == Some(&expected)
        && if change.service_installed {
            evidence.service().guard() == Some(&expected)
        } else {
            matches!(
                evidence.service().evidence(),
                solstone_core_setup::identity_evidence::ArtifactSlotEvidence::Fresh
            )
        }
}

/// What a rewrite refuses on before it takes a lock or writes anything.
fn preflight_rewrite(change: &JournalChange) -> Result<(), String> {
    preflight_coordinates(change)?;
    match read_wrapper_targets(change) {
        Ok(_) => Ok(()),
        Err(RewriteError::Refusal(message) | RewriteError::Install(message)) => Err(message),
    }
}

fn preflight_coordinates(change: &JournalChange) -> Result<(), String> {
    solstone_core_setup::user_config::validate_user_config(
        &solstone_core_setup::user_config::config_path(&change.home_dir),
    )
    .map_err(|error| {
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.config.preflight.coordinates.settings.could.not.be.read",
            [("error", &error)],
        )
    })?;
    let root = root_token_from_path(&change.identity_root).map_err(|error| error.to_string())?;
    let namespace = namespace_name(PlatformTag::current(), &root);
    match gather_artifact_evidence(&change.home_dir, &namespace) {
        solstone_core_installation_identity::ArtifactBindingEvidence::Foreign
        | solstone_core_installation_identity::ArtifactBindingEvidence::Malformed
        | solstone_core_installation_identity::ArtifactBindingEvidence::Ambiguous => {
            Err(solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or",
                &[],
            ))
        }
        _ => Ok(()),
    }
}

#[cfg(all(test, unix))]
fn rewrite(change: &JournalChange) -> Result<PathBuf, RewriteError> {
    let mut admission = admit_rewrite(change)?;
    let _wrapper_lock =
        wrapper_lock(&change.home_dir).map_err(|error| RewriteError::Install(error.to_string()))?;
    let targets = read_wrapper_targets(change)?;
    rewrite_preflighted(change, &targets, &mut admission).map(|(binary, _)| binary)
}
fn execute(c: &JournalChange, d: &Decision, service: &dyn ServiceCommandRunner) -> u8 {
    if let Err(error) =
        validate_wrapper_inputs(WrapperCommand::Solstone, &c.target_path, &c.sol_bin)
    {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.execute.before.mutation",
                [("error", &error)]
            )
        );
        return 1;
    }
    if c.action == Some(RequestedAction::Force) {
        eprintln!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.execute.warning.force.bypasses.confirmation.and",
                &[]
            )
        );
    }
    match d.action {
        Action::Refuse => {
            eprintln!("{}", d.message.as_ref().unwrap());
            1
        }
        // A prior interrupted publication may already have changed the wrapper.
        // Reconcile the remaining owned coordinates instead of claiming success.
        Action::Noop if c.dry_run => 0,
        Action::Noop if coordinates_agree(c) => {
            println!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.execute.already.set.path",
                    [("path", &c.target_path.display())]
                )
            );
            0
        }
        Action::Noop => run_switch(c, service),
        _ if d.plan_only => {
            if matches!(d.action, Action::Move | Action::Switch | Action::Proceed)
                && let Err(error) = refuse_journal_in_program_folder(&c.target_path, &c.sol_bin)
            {
                eprintln!("{error}");
                return 1;
            }
            if matches!(c.action, None | Some(RequestedAction::Force))
                && let Err(error) = preflight_rewrite(c)
            {
                eprintln!("{error}");
                return 1;
            }
            println!("{}", plan(c, d));
            d.exit_code
        }
        Action::Proceed | Action::Switch => run_switch(c, service),
        Action::Move => run_move(c, service),
    }
}
fn run_switch(c: &JournalChange, service: &dyn ServiceCommandRunner) -> u8 {
    if let Err(error) = refuse_journal_in_program_folder(&c.target_path, &c.sol_bin) {
        eprintln!("{error}");
        return 1;
    }
    if !c.paths_equal && paths_overlap(&c.current_path, &c.target_path) {
        eprintln!("{}", overlapping_paths(c));
        return 1;
    }
    if let Err(error) = preflight_rewrite(c) {
        eprintln!("{error}");
        return 1;
    }
    let mut admission = match admit_rewrite(c) {
        Ok(value) => value,
        Err(RewriteError::Refusal(message) | RewriteError::Install(message)) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let state = match service.prepare(c) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let mut refreshed = c.clone();
    refreshed.service_installed = state.0;
    refreshed.service_running = state.1;
    let c = &refreshed;
    let _wrapper_lock = match wrapper_lock(&c.home_dir) {
        Ok(lock) => lock,
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.cannot.lock.managed.wrappers",
                    [("error", &error)]
                )
            );
            return 1;
        }
    };
    let targets = match read_wrapper_targets(c) {
        Ok(targets) => targets,
        Err(RewriteError::Refusal(message)) => {
            eprintln!("{message}");
            return 1;
        }
        Err(RewriteError::Install(error)) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers",
                    [("error", &error)]
                )
            );
            return 1;
        }
    };
    if let Err(error) = preflight_coordinates(c) {
        eprintln!("{error}");
        return 1;
    }
    if c.service_running
        && !matches!(
            service.run(&c.sol_bin, &["journal", "service", "stop"]),
            ServiceCommandResult::Exited { code: 0 }
        )
    {
        eprintln!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.run.switch.could.not.stop.service.before",
                &[]
            )
        );
        return 2;
    }
    if let Err(e) = solstone_core_journal::ensure_journal_dir_with_label(&c.target_path, "config") {
        // The unix wrapper lock is a guard; release it before the admission.
        #[cfg(unix)]
        drop(_wrapper_lock);
        drop(admission);
        maybe_restart_current_service(c, service);
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.run.switch.cannot.create.path.e",
                [("path", &c.target_path.display()), ("e", &e)]
            )
        );
        return 1;
    }
    let restart = match rewrite_preflighted(c, &targets, &mut admission) {
        Ok((binary, guard)) => {
            if let Err(error) = service.publish(&guard) {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::display_for(
                        crate::host_locale(),
                        "journal.cli.host.config.run.switch.now.at.target.could.not",
                        [
                            ("target", &c.target_path.display()),
                            ("error", &error),
                            ("path", &shell_word(&c.target_path))
                        ]
                    )
                );
                return 2;
            }
            binary
        }
        Err(RewriteError::Refusal(message)) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.could.not.finish.saving.new",
                    [("message", &message), ("path", &shell_word(&c.target_path))]
                )
            );
            return 2;
        }
        Err(RewriteError::Install(e)) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes",
                    [("e", &e), ("path", &shell_word(&c.target_path))]
                )
            );
            return 2;
        }
    };
    // The unix wrapper lock is a guard; release it before the admission.
    #[cfg(unix)]
    drop(_wrapper_lock);
    drop(admission);
    if !c.service_installed {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.run.switch.service.not.installed.wrapper.updated",
                &[]
            )
        );
        return 0;
    }
    if !c.service_running {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.run.switch.service.installed.but.not.running",
                &[]
            )
        );
        return 0;
    }
    match service.run(
        &restart,
        &["journal", "service", "restart", "--if-installed"],
    ) {
        ServiceCommandResult::Exited { code: 0 } => {
            println!(
                "{}",
                solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.wrapper.updated.service.restarted",
                    &[]
                )
            );
            0
        }
        #[cfg(all(test, unix))]
        ServiceCommandResult::ExecutableMissing { error } => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service",
                    [("target", &c.target_path.display()), ("error", &error)]
                )
            );
            2
        }
        ServiceCommandResult::Exited { code } => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually",
                    [("target", &c.target_path.display()), ("code", &code)]
                )
            );
            2
        }
    }
}
fn maybe_restart_current_service(c: &JournalChange, service: &dyn ServiceCommandRunner) {
    if !c.service_running {
        return;
    }
    if !matches!(
        service.run(&c.sol_bin, &["journal", "service", "start"]),
        ServiceCommandResult::Exited { code: 0 }
    ) {
        eprintln!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at",
                &[]
            )
        );
    }
}
fn run_move(c: &JournalChange, service: &dyn ServiceCommandRunner) -> u8 {
    if !c.target_parent_exists {
        eprintln!("{}", missing_parent(c));
        return 1;
    }
    if !c.current_path.exists() {
        eprintln!("{}", missing_current(c));
        return 1;
    }
    if c.target_path.exists() || c.target_path.is_symlink() {
        eprintln!("{}", existing_target(c));
        return 1;
    }
    if c.same_filesystem == Some(false) {
        eprintln!("{}", cross_filesystem(c));
        return 1;
    }
    if let Err(error) = refuse_journal_in_program_folder(&c.target_path, &c.sol_bin) {
        eprintln!("{error}");
        return 1;
    }
    if !c.paths_equal && paths_overlap(&c.current_path, &c.target_path) {
        eprintln!("{}", overlapping_paths(c));
        return 1;
    }
    if let Err(error) = preflight_rewrite(c) {
        eprintln!("{error}");
        return 1;
    }
    let mut admission = match admit_rewrite(c) {
        Ok(value) => value,
        Err(RewriteError::Refusal(message) | RewriteError::Install(message)) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let state = match service.prepare(c) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let mut refreshed = c.clone();
    refreshed.service_installed = state.0;
    refreshed.service_running = state.1;
    let c = &refreshed;
    let _wrapper_lock = match wrapper_lock(&c.home_dir) {
        Ok(lock) => lock,
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.cannot.lock.managed.wrappers",
                    [("error", &error)]
                )
            );
            return 1;
        }
    };
    let targets = match read_wrapper_targets(c) {
        Ok(targets) => targets,
        Err(RewriteError::Refusal(message)) => {
            eprintln!("{message}");
            return 1;
        }
        Err(RewriteError::Install(error)) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers",
                    [("error", &error)]
                )
            );
            return 1;
        }
    };
    if let Err(error) = preflight_coordinates(c) {
        eprintln!("{error}");
        return 1;
    }
    if !c.current_path.exists() {
        eprintln!("{}", missing_current(c));
        return 1;
    }
    if c.target_path.exists() || c.target_path.is_symlink() {
        eprintln!("{}", existing_target(c));
        return 1;
    }
    if !c.target_path.parent().is_some_and(Path::is_dir) {
        eprintln!("{}", missing_parent(c));
        return 1;
    }
    if filesystem_device(&c.current_path)
        .zip(c.target_path.parent().and_then(filesystem_device))
        .is_some_and(|(a, b)| a != b)
    {
        eprintln!("{}", cross_filesystem(c));
        return 1;
    }
    if c.service_running {
        match service.run(&c.sol_bin, &["journal", "service", "stop"]) {
            ServiceCommandResult::Exited { code: 0 } => {}
            #[cfg(all(test, unix))]
            ServiceCommandResult::ExecutableMissing { error } => {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::display_for(
                        crate::host_locale(),
                        "journal.cli.host.config.run.move.could.not.stop.service.before",
                        [("error", &error)]
                    )
                );
                return 2;
            }
            ServiceCommandResult::Exited { .. } => {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::render_for(
                        crate::host_locale(),
                        "journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move",
                        &[]
                    )
                );
                return 2;
            }
        }
    }
    if let Err(e) = fs::rename(&c.current_path, &c.target_path) {
        // The unix wrapper lock is a guard; release it before the admission.
        #[cfg(unix)]
        drop(_wrapper_lock);
        drop(admission);
        maybe_restart_current_service(c, service);
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.run.move.move.failed.e",
                [("e", &e)]
            )
        );
        return 1;
    }
    let restart = match rewrite_preflighted(c, &targets, &mut admission) {
        Ok((binary, guard)) => {
            if let Err(error) = service.publish(&guard) {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::display_for(
                        crate::host_locale(),
                        "journal.cli.host.config.run.switch.now.at.target.could.not",
                        [
                            ("target", &c.target_path.display()),
                            ("error", &error),
                            ("path", &shell_word(&c.target_path))
                        ]
                    )
                );
                return 2;
            }
            binary
        }
        Err(RewriteError::Refusal(message)) => {
            eprintln!("{message}");
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.move.remains.at.target.retry.path",
                    [
                        ("target", &c.target_path.display()),
                        ("path", &shell_word(&c.target_path))
                    ]
                )
            );
            return 1;
        }
        Err(RewriteError::Install(e)) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.move.remains.at.target.could.not",
                    [
                        ("target", &c.target_path.display()),
                        ("e", &e),
                        ("path", &shell_word(&c.target_path))
                    ]
                )
            );
            return 2;
        }
    };
    // The unix wrapper lock is a guard; release it before the admission.
    #[cfg(unix)]
    drop(_wrapper_lock);
    drop(admission);
    if !c.service_installed {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.run.move.service.not.installed.moved.wrapper",
                &[]
            )
        );
        return 0;
    }
    if !c.service_running {
        println!(
            "{}",
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                "journal.cli.host.config.run.move.service.installed.but.not.running",
                &[]
            )
        );
        return 0;
    }
    match service.run(&restart, &["journal", "service", "start"]) {
        ServiceCommandResult::Exited { code: 0 } => {
            println!(
                "{}",
                solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted",
                    &[]
                )
            );
            0
        }
        _ => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.run.move.wrapper.updated.target.but.service",
                    [("target", &c.target_path.display())]
                )
            );
            2
        }
    }
}
pub(crate) fn run(command: ConfigCommand) -> ExitCode {
    match command {
        ConfigCommand::Show => show(),
        ConfigCommand::Journal(options) => journal(options),
    }
}

fn wrapper_status(alias: &Path) -> (&'static str, Option<String>) {
    if !alias.exists() && !alias.is_symlink() {
        ("absent", None)
    } else if alias.is_symlink() {
        ("legacy-symlink", None)
    } else {
        fs::read_to_string(alias)
            .ok()
            .and_then(|text| parse_wrapper(WrapperCommand::Solstone, &text))
            .map_or(("unmanaged", None), |wrapper| {
                ("managed", Some(wrapper.journal))
            })
    }
}

fn wrapper_next_in(status: &str, alias: &Path, locale: &str) -> Option<String> {
    (status == "unmanaged").then(|| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.host.config.wrapper.next.move.path.aside.then.run",
            [("path", &alias.display())],
        )
    })
}

fn show_source_in(
    source: Source,
    embedded: Option<&str>,
    env_journal: Option<&str>,
    locale: &str,
) -> String {
    match source {
        Source::Env if embedded == env_journal => "wrapper-embedded".to_owned(),
        Source::Env => "caller-override".to_owned(),
        Source::Config => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.config.show.source.user.toml",
            &[],
        ),
        Source::Default => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.config.show.source.built.in.default",
            &[],
        ),
        Source::Source => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.config.show.source.source.tree.fallback",
            &[],
        ),
    }
}

fn render_show_with(
    env_journal: Option<&OsStr>,
    home_env: Option<&OsStr>,
    passwd_home: Option<&Path>,
    executable: Option<&Path>,
    locale: &str,
) -> Result<String, JournalPathReportError> {
    render_show_with_wrapper_probe(
        env_journal,
        home_env,
        passwd_home,
        executable,
        locale,
        wrapper_status,
    )
}

fn render_show_with_wrapper_probe(
    env_journal: Option<&OsStr>,
    home_env: Option<&OsStr>,
    passwd_home: Option<&Path>,
    executable: Option<&Path>,
    locale: &str,
    mut inspect_wrapper: impl FnMut(&Path) -> (&'static str, Option<String>),
) -> Result<String, JournalPathReportError> {
    let resolved =
        resolve_current_journal_report_with(env_journal, home_env, passwd_home, executable)?;
    let (wrapper_path, wrapper) = match discover_home(home_env, passwd_home) {
        Ok(discovered_home) => {
            let alias = wrapper_paths(&discovered_home).solstone;
            let status = inspect_wrapper(&alias);
            (Some(alias), status)
        }
        Err(_) => (None, ("absent", None)),
    };
    let env_path = (resolved.source == Source::Env).then_some(resolved.path.as_str());
    let source = show_source_in(resolved.source, wrapper.1.as_deref(), env_path, locale);
    let mut output = format!(
        "path: {}\nsource: {}\nwrapper-status: {}\n",
        resolved.path, source, wrapper.0
    );
    if let Some(next) = wrapper_path
        .as_deref()
        .and_then(|alias| wrapper_next_in(wrapper.0, alias, locale))
    {
        output.push_str(&solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.host.config.show.next.next",
            [("next", &next)],
        ));
        output.push('\n');
    }
    Ok(output)
}

fn show() -> ExitCode {
    let env_journal = env::var_os("SOLSTONE_JOURNAL");
    let home_env = env::var_os("HOME");
    let passwd_home = home_env.is_none().then(env::home_dir).flatten();
    let executable = env::current_exe().ok();
    let locale = crate::host_locale();
    match render_show_with(
        env_journal.as_deref(),
        home_env.as_deref(),
        passwd_home.as_deref(),
        executable.as_deref(),
        locale,
    ) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.native_message(locale));
            ExitCode::from(crate::EXIT_TEMPFAIL)
        }
    }
}
fn journal(o: ConfigJournalOptions) -> ExitCode {
    journal_in(o, home())
}

fn journal_in(o: ConfigJournalOptions, owner_home: PathBuf) -> ExitCode {
    let target = resolve_non_strict_in(Path::new(&o.path), &owner_home);
    if o.path
        .chars()
        .any(|c| matches!(c, '$' | '`' | '"' | '\\' | '}' | '\n' | '\0'))
    {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.journal.path.contains.shell.active.character",
                [("path", &format!("{:?}", o.path))]
            )
        );
        return ExitCode::from(1);
    }
    if let Some(root) = project_root()
        && target == root.join("journal")
        && !is_source_checkout()
    {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.journal.path.source.tree.fallback.path",
                [("path", &target.display())]
            )
        );
        return ExitCode::from(1);
    }
    let alias = wrapper_paths(&owner_home).solstone;
    if !alias.exists() || alias.is_symlink() {
        if o.action == Some(ConfigAction::Move) && !target.parent().is_some_and(Path::exists) {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.missing.parent.move.target.parent.does.not",
                    [("directory", &target.parent().unwrap().display())]
                )
            );
            return ExitCode::from(1);
        }
        eprintln!("{}", wrapper_refusal(&alias));
        return ExitCode::from(1);
    }
    let content = match fs::read_to_string(&alias) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.config.read.wrapper.targets.cannot.read.path.e",
                    [("path", &alias.display()), ("e", &e)]
                )
            );
            return ExitCode::from(1);
        }
    };
    let Some(wrapper) = parse_wrapper(WrapperCommand::Solstone, &content) else {
        eprintln!("{}", wrapper_refusal(&alias));
        return ExitCode::from(1);
    };
    let current = resolve_non_strict_in(Path::new(&wrapper.journal), &owner_home);
    if current != target && paths_overlap(&current, &target) {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.overlap",
                [
                    ("target", &target.display()),
                    ("current", &current.display()),
                ]
            )
        );
        return ExitCode::from(1);
    }
    if o.action == Some(ConfigAction::Move) && !target.parent().is_some_and(Path::exists) {
        eprintln!(
            "{}",
            solstone_core_cli_copy::display_for(
                crate::host_locale(),
                "journal.cli.host.config.missing.parent.move.target.parent.does.not",
                [("directory", &target.parent().unwrap().display())]
            )
        );
        return ExitCode::from(1);
    }
    let current_active = match active(&current) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let target_active = match active(&target) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let current_device = filesystem_device(&current);
    let target_parent_device = target.parent().and_then(filesystem_device);
    let identity_root = match identity_root_from_current_executable() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    #[cfg(unix)]
    let relocation = match crate::service::JournalRelocation::prepare(
        &owner_home,
        &wrapper.sol_bin,
        &current,
        &identity_root,
    ) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    #[cfg(unix)]
    let service_state = (relocation.installed(), relocation.running());
    #[cfg(unix)]
    drop(relocation);
    #[cfg(not(unix))]
    let service_state = (false, false);
    let service = RealServiceRunner {
        #[cfg(unix)]
        relocation: std::cell::RefCell::new(None),
    };
    let c = JournalChange {
        paths_equal: current == target,
        current_exists: current.exists(),
        target_exists: target.exists() || target.is_symlink(),
        target_parent_exists: target.parent().is_some_and(Path::exists),
        same_filesystem: current_device
            .zip(target_parent_device)
            .map(|(a, b)| a == b),
        current_device,
        target_parent_device,
        service_installed: service_state.0,
        service_running: service_state.1,
        action: o.action.map(Into::into),
        yes: o.yes,
        dry_run: o.dry_run,
        sol_bin: wrapper.sol_bin,
        alias,
        home_dir: owner_home,
        identity_root,
        current_path: current,
        target_path: target,
        current_active,
        target_active,
    };
    let d = decide(&c);
    ExitCode::from(execute(&c, &d, &service))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::ops::Deref;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

    struct FakeServiceRunner {
        results: Mutex<VecDeque<ServiceCommandResult>>,
        calls: Mutex<Vec<(PathBuf, Vec<String>)>>,
        published: Mutex<Vec<solstone_core_installation_identity::GuardFields>>,
        publish_fails: bool,
        prepare_fails: bool,
        prepare_calls: AtomicUsize,
    }
    impl FakeServiceRunner {
        fn new(results: impl IntoIterator<Item = ServiceCommandResult>) -> Self {
            Self {
                results: Mutex::new(results.into_iter().collect()),
                calls: Mutex::new(Vec::new()),
                published: Mutex::new(Vec::new()),
                publish_fails: false,
                prepare_fails: false,
                prepare_calls: AtomicUsize::new(0),
            }
        }
    }
    impl ServiceCommandRunner for FakeServiceRunner {
        fn prepare(&self, change: &JournalChange) -> Result<(bool, bool), String> {
            self.prepare_calls.fetch_add(1, Ordering::Relaxed);
            if self.prepare_fails {
                return Err("injected service-lock refusal".into());
            }
            Ok((change.service_installed, change.service_running))
        }
        fn publish(
            &self,
            guard: &solstone_core_installation_identity::GuardFields,
        ) -> Result<(), String> {
            if self.publish_fails {
                return Err("injected service publication failure".into());
            }
            self.published.lock().unwrap().push(guard.clone());
            Ok(())
        }
        fn run(&self, executable: &Path, args: &[&str]) -> ServiceCommandResult {
            self.calls.lock().unwrap().push((
                executable.to_path_buf(),
                args.iter().map(|s| (*s).to_owned()).collect(),
            ));
            self.results
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(ServiceCommandResult::Exited { code: 0 })
        }
    }

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new(label: &str) -> Self {
            let root = PathBuf::from("/var/tmp").join(format!(
                "config-{label}-{}-{}",
                std::process::id(),
                TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).unwrap();
            Self(fs::canonicalize(root).unwrap())
        }
    }

    impl Deref for TestRoot {
        type Target = Path;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_root(label: &str) -> TestRoot {
        TestRoot::new(label)
    }

    fn move_change(root: &Path) -> JournalChange {
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(source.join("health")).unwrap();
        fs::write(
            source.join("health/setup-state.json"),
            r#"{"schema_version":1,"started_at":"2026-01-01T00:00:00Z","completed_at":null,"mode":"setup","args_resolved":{},"steps":[]}"#,
        )
        .unwrap();
        let alias = root.join(".local/bin/solstone");
        fs::create_dir_all(alias.parent().unwrap()).unwrap();
        fs::write(
            &alias,
            legacy_wrapper("solstone", &source, Path::new("/service/solstone")),
        )
        .unwrap();
        fs::write(
            alias.with_file_name("journal"),
            legacy_wrapper("journal", &source, Path::new("/restart/journal")),
        )
        .unwrap();
        let mut c = change(Some(RequestedAction::Move));
        c.current_path = source;
        c.target_path = target;
        c.alias = alias;
        c.sol_bin = PathBuf::from("/service/solstone");
        c.home_dir = root.to_path_buf();
        c.identity_root = root.to_path_buf();
        c.yes = true;
        c
    }

    fn legacy_wrapper(binary: &str, journal: &Path, sol_bin: &Path) -> String {
        format!(
            "#!/bin/bash\n# {binary} — managed by 'journal config'. Edits will be overwritten.\n# managed-version: 7\n: \"${{SOLSTONE_JOURNAL:={}}}\"\nexport SOLSTONE_JOURNAL\nSOL_BIN='{}'\n# Warn when pyproject.toml or uv.lock is newer than .installed.\n# Skipped silently if .installed is absent.\nREPO_ROOT=\"${{SOL_BIN%/.venv/bin/{binary}}}\"\nif [ -f \"$REPO_ROOT/.installed\" ]; then\n  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n    echo \"{binary}: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n  fi\nfi\nif [ ! -x \"$SOL_BIN\" ]; then\n    printf '{binary}: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n    exit 127\nfi\nexec \"$SOL_BIN\" \"$@\"\n",
            journal.display(),
            sol_bin.display().to_string().replace('\'', "'\\''")
        )
    }

    fn change(action: Option<RequestedAction>) -> JournalChange {
        JournalChange {
            current_path: PathBuf::from("/current"),
            target_path: PathBuf::from("/target"),
            paths_equal: false,
            current_active: false,
            target_active: false,
            current_exists: true,
            target_exists: false,
            target_parent_exists: true,
            current_device: Some(1),
            target_parent_device: Some(1),
            same_filesystem: Some(true),
            service_installed: false,
            service_running: false,
            action,
            yes: false,
            dry_run: false,
            sol_bin: PathBuf::from("/bin/solstone"),
            alias: PathBuf::from("/home/.local/bin/solstone"),
            home_dir: PathBuf::from("/home"),
            identity_root: PathBuf::from("/identity-root"),
        }
    }

    #[test]
    fn decide_preserves_reference_order_and_dry_run_landmines() {
        let mut c = change(None);
        for dry_run in [false, true] {
            c.dry_run = dry_run;
            c.paths_equal = true;
            c.action = None;
            assert_eq!(decide(&c), decision(Action::Noop, 0), "dry_run={dry_run}");
            c.paths_equal = false;
            for (action, expected) in [
                (None, Action::Proceed),
                (Some(RequestedAction::Force), Action::Switch),
            ] {
                c.action = action;
                assert_eq!(
                    decide(&c),
                    Decision {
                        plan_only: dry_run,
                        ..decision(expected, 0)
                    },
                    "action={action:?} dry_run={dry_run}"
                );
            }
            // An active folder needs an explicit action, dry or not.
            c.target_active = true;
            assert_eq!(decide(&c).action, Action::Switch, "dry_run={dry_run}");
            c.action = None;
            assert_eq!(
                (decide(&c).action, decide(&c).exit_code),
                (Action::Refuse, 1),
                "dry_run={dry_run}"
            );
            c.target_active = false;
        }
        c.action = Some(RequestedAction::Switch);
        assert!(decide(&c).plan_only);
    }

    #[test]
    fn decide_covers_every_move_and_switch_branch() {
        let mut c = change(Some(RequestedAction::Move));
        c.target_parent_exists = false;
        assert_eq!(decide(&c).message, Some(missing_parent(&c)));
        c.target_parent_exists = true;
        c.current_exists = false;
        assert_eq!(decide(&c).message, Some(missing_current(&c)));
        c.current_exists = true;
        c.target_exists = true;
        assert_eq!(decide(&c).message, Some(existing_target(&c)));
        c.target_exists = false;
        c.target_active = true;
        assert!(
            decide(&c)
                .message
                .unwrap()
                .contains("--move requires a not active target")
        );
        c.target_active = false;
        c.same_filesystem = Some(false);
        c.current_device = Some(1);
        c.target_parent_device = Some(2);
        assert_eq!(
            decide(&c).message,
            Some("solstone journal config: refused: cannot move across filesystems (filesystem ids 1 and 2); stop your journal with 'solstone journal down', copy the journal folder to the new path, use --switch, then start it again with 'solstone journal up'".to_owned())
        );
        c.same_filesystem = Some(true);
        c.dry_run = true;
        assert_eq!(
            decide(&c),
            Decision {
                action: Action::Move,
                exit_code: 0,
                message: None,
                plan_only: true
            }
        );
        c.dry_run = false;
        assert_eq!(
            decide(&c),
            Decision {
                action: Action::Move,
                exit_code: 1,
                message: None,
                plan_only: true
            }
        );
        c.yes = true;
        assert_eq!(decide(&c), decision(Action::Move, 0));
        c.action = Some(RequestedAction::Switch);
        c.yes = false;
        assert_eq!(
            decide(&c),
            Decision {
                action: Action::Switch,
                exit_code: 1,
                message: None,
                plan_only: true
            }
        );
        c.dry_run = true;
        assert_eq!(
            decide(&c),
            Decision {
                action: Action::Switch,
                exit_code: 0,
                message: None,
                plan_only: true
            }
        );
        c.dry_run = false;
        c.yes = true;
        assert_eq!(decide(&c), decision(Action::Switch, 0));
    }

    #[cfg(unix)]
    #[test]
    fn run_move_covers_the_eleven_reference_exit_sites() {
        let no_service = FakeServiceRunner::new([]);

        let root = test_root("move-parent");
        let mut c = move_change(&root);
        c.target_parent_exists = false;
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(c.current_path.exists());

        let root = test_root("move-source");
        let c = move_change(&root);
        fs::remove_dir_all(&c.current_path).unwrap();
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(!c.current_path.exists());

        let root = test_root("move-target");
        let c = move_change(&root);
        fs::create_dir_all(&c.target_path).unwrap();
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(c.current_path.exists());
        assert!(c.target_path.exists());

        let root = test_root("move-device");
        let mut c = move_change(&root);
        c.same_filesystem = Some(false);
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(c.current_path.exists());

        let root = test_root("move-stop-missing");
        let mut c = move_change(&root);
        c.service_running = true;
        let missing = FakeServiceRunner::new([ServiceCommandResult::ExecutableMissing {
            error: io::Error::new(io::ErrorKind::NotFound, "stop"),
        }]);
        assert_eq!(run_move(&c, &missing), 2);
        assert!(c.current_path.exists());

        let root = test_root("move-stop-nonzero");
        let mut c = move_change(&root);
        c.service_running = true;
        let nonzero = FakeServiceRunner::new([ServiceCommandResult::Exited { code: 1 }]);
        assert_eq!(run_move(&c, &nonzero), 2);
        assert!(c.current_path.exists());

        let root = test_root("move-rename");
        let mut c = move_change(&root);
        let not_a_directory = root.join("not-a-directory");
        fs::write(&not_a_directory, "file").unwrap();
        c.target_path = not_a_directory.join("target");
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(c.current_path.exists());

        let root = test_root("move-wrapper-refusal");
        let c = move_change(&root);
        fs::write(&c.alias, "foreign wrapper").unwrap();
        assert_eq!(run_move(&c, &no_service), 1);
        assert!(c.current_path.exists());
        assert!(!c.target_path.exists());

        let root = test_root("move-start-missing");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = true;
        let start_missing = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::ExecutableMissing {
                error: io::Error::new(io::ErrorKind::NotFound, "start"),
            },
        ]);
        assert_eq!(run_move(&c, &start_missing), 2);
        assert!(!c.current_path.exists());
        assert!(c.target_path.exists());

        let root = test_root("move-start-nonzero");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = true;
        let start_nonzero = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 1 },
        ]);
        assert_eq!(run_move(&c, &start_nonzero), 2);
        assert!(!c.current_path.exists());
        assert!(c.target_path.exists());
    }

    #[test]
    fn execute_refuses_unsafe_wrapper_input_before_move_or_service() {
        let root = test_root("unsafe-wrapper-preflight");
        let mut c = move_change(&root);
        c.target_path = root.join("bad}journal");
        let service = FakeServiceRunner::new([]);
        let decision = decision(Action::Move, 0);
        assert_eq!(execute(&c, &decision, &service), 1);
        assert!(c.current_path.exists());
        assert!(!c.target_path.exists());
        assert!(service.calls.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn program_folder_move_refuses_before_rename() {
        let root = test_root("program-folder-move");
        let mut c = move_change(&root);
        let program_root = root.join("program");
        let app_dir = program_root.join("current");
        fs::create_dir_all(&app_dir).unwrap();
        fs::write(program_root.join("Update.exe"), b"exe").unwrap();
        let target_in_root = program_root.join("nested/journal");
        fs::create_dir_all(target_in_root.parent().unwrap()).unwrap();
        c.sol_bin = app_dir.join("solstone.exe");
        c.target_path = target_in_root;
        let service = FakeServiceRunner::new([]);
        let decision = decision(Action::Move, 0);
        assert_eq!(execute(&c, &decision, &service), 1);
        assert!(c.current_path.exists());
        assert!(!c.target_path.exists());
        assert!(service.calls.lock().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn move_uses_service_bin_to_stop_and_journal_wrapper_bin_to_start() {
        let root = test_root("service-bins");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = true;
        let service = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 0 },
        ]);
        assert_eq!(run_move(&c, &service), 0);
        assert_eq!(
            *service.calls.lock().unwrap(),
            vec![
                (
                    PathBuf::from("/service/solstone"),
                    vec!["journal".into(), "service".into(), "stop".into()],
                ),
                (
                    PathBuf::from("/service/solstone"),
                    vec!["journal".into(), "service".into(), "start".into()],
                ),
            ]
        );
    }

    #[test]
    fn moved_legacy_manifest_remains_admission_evidence() {
        let root = test_root("moved-legacy-manifest");
        let c = move_change(&root);
        fs::rename(&c.current_path, &c.target_path).expect("move legacy journal");
        assert!(matches!(
            legacy_manifest_for_rewrite(&c),
            solstone_core_installation_identity::LegacyManifestEvidence::ValidProviderlessSchemaV1
        ));
    }

    #[cfg(unix)]
    #[test]
    fn move_failures_restart_a_service_stopped_before_the_move() {
        let root = test_root("move-restart-rename");
        let mut c = move_change(&root);
        c.service_running = true;
        let blocked_parent = root.join("not-a-directory");
        fs::write(&blocked_parent, "file").unwrap();
        c.target_path = blocked_parent.join("target");
        let service = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 0 },
        ]);
        assert_eq!(run_move(&c, &service), 1);
        assert!(
            service.calls.lock().unwrap().is_empty(),
            "refused before stopping the service"
        );

        let root = test_root("move-restart-refusal");
        let mut c = move_change(&root);
        c.service_running = true;
        let journal_alias = c.alias.with_file_name("journal");
        fs::write(&journal_alias, "foreign wrapper").unwrap();
        let service = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 0 },
        ]);
        assert_eq!(run_move(&c, &service), 0);
        assert_eq!(
            fs::read_to_string(&journal_alias).unwrap(),
            "foreign wrapper"
        );
        assert!(!c.current_path.exists());
        assert!(c.target_path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn config_switch_and_move_invoke_solstone_executable_with_journal_service_argv() {
        // switch restart
        {
            let root = test_root("switch-restart-argv");
            let mut c = move_change(&root);
            c.action = Some(RequestedAction::Switch);
            c.service_installed = true;
            c.service_running = true;
            let service = FakeServiceRunner::new([ServiceCommandResult::Exited { code: 0 }]);
            assert_eq!(run_switch(&c, &service), 0);
            assert_eq!(
                *service.calls.lock().unwrap(),
                vec![
                    (
                        PathBuf::from("/service/solstone"),
                        vec!["journal".into(), "service".into(), "stop".into()]
                    ),
                    (
                        PathBuf::from("/service/solstone"),
                        vec![
                            "journal".into(),
                            "service".into(),
                            "restart".into(),
                            "--if-installed".into()
                        ]
                    ),
                ]
            );
        }

        // move stop and move start
        {
            let root = test_root("move-stop-start-argv");
            let mut c = move_change(&root);
            c.service_installed = true;
            c.service_running = true;
            let service = FakeServiceRunner::new([
                ServiceCommandResult::Exited { code: 0 },
                ServiceCommandResult::Exited { code: 0 },
            ]);
            assert_eq!(run_move(&c, &service), 0);
            assert_eq!(
                *service.calls.lock().unwrap(),
                vec![
                    (
                        PathBuf::from("/service/solstone"),
                        vec!["journal".into(), "service".into(), "stop".into()],
                    ),
                    (
                        PathBuf::from("/service/solstone"),
                        vec!["journal".into(), "service".into(), "start".into()],
                    ),
                ]
            );
        }

        // rollback start in maybe_restart_current_service
        {
            let root = test_root("move-rollback-argv");
            let mut c = move_change(&root);
            c.service_running = true;
            let blocked_parent = root.join("not-a-directory");
            fs::write(&blocked_parent, "file").unwrap();
            c.target_path = blocked_parent.join("target");
            let service = FakeServiceRunner::new([
                ServiceCommandResult::Exited { code: 0 },
                ServiceCommandResult::Exited { code: 0 },
            ]);
            assert_eq!(run_move(&c, &service), 1);
            assert!(
                service.calls.lock().unwrap().is_empty(),
                "refused before stopping the service"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn switch_leaves_a_foreign_journal_wrapper_byte_identical() {
        let root = test_root("switch-wrapper-preflight");
        let mut c = move_change(&root);
        c.action = Some(RequestedAction::Switch);
        c.service_installed = true;
        c.service_running = true;
        let journal_alias = c.alias.with_file_name("journal");
        fs::write(&journal_alias, "foreign wrapper").unwrap();
        let service = FakeServiceRunner::new([ServiceCommandResult::Exited { code: 0 }]);
        assert_eq!(run_switch(&c, &service), 0);
        assert_eq!(
            fs::read_to_string(&journal_alias).unwrap(),
            "foreign wrapper"
        );
        assert!(c.target_path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn rewrite_leaves_an_unmanaged_journal_alias_byte_identical() {
        let root = test_root("rewrite-journal-alias");
        let mut c = move_change(&root);
        let journal_alias = c.alias.with_file_name("journal");
        for kind in ["foreign", "symlink", "unreadable"] {
            let _ = fs::remove_file(&journal_alias);
            let _ = fs::remove_dir(&journal_alias);
            let before = match kind {
                "foreign" => {
                    fs::write(&journal_alias, "foreign wrapper").unwrap();
                    Some(fs::read(&journal_alias).unwrap())
                }
                "symlink" => {
                    std::os::unix::fs::symlink("old-journal", &journal_alias).unwrap();
                    None
                }
                "unreadable" => {
                    fs::create_dir(&journal_alias).unwrap();
                    None
                }
                _ => unreachable!(),
            };
            if let Err(error) = rewrite(&c) {
                match error {
                    RewriteError::Refusal(message) | RewriteError::Install(message) => {
                        panic!("{kind}: {message}")
                    }
                }
            }
            c.current_path = c.target_path.clone();
            match kind {
                "foreign" => assert_eq!(fs::read(&journal_alias).unwrap(), before.unwrap()),
                "symlink" => assert!(
                    journal_alias
                        .symlink_metadata()
                        .unwrap()
                        .file_type()
                        .is_symlink()
                ),
                "unreadable" => assert!(journal_alias.is_dir()),
                _ => unreachable!(),
            }
        }
    }

    /// (h) `journal config` switch, move, and rewrite succeed with no journal
    /// wrapper and with a file this installation does not own. The file is
    /// left byte-identical and no journal wrapper is written.
    #[cfg(unix)]
    #[test]
    fn config_leaves_an_unowned_journal_slot_byte_identical() {
        for kind in [
            "absent",
            "foreign",
            "malformed",
            "other-installation",
            "symlink",
        ] {
            for action in ["switch", "move", "rewrite"] {
                let root = test_root(&format!("{action}-{kind}"));
                let c = move_change(&root);
                let journal_alias = c.alias.with_file_name("journal");
                let before = match kind {
                    "absent" => {
                        fs::remove_file(&journal_alias).unwrap();
                        None
                    }
                    "foreign" => {
                        fs::write(&journal_alias, "foreign wrapper\n").unwrap();
                        Some(fs::read(&journal_alias).unwrap())
                    }
                    "malformed" => {
                        let body = b"#!/bin/sh\nnot a wrapper\n".to_vec();
                        fs::write(&journal_alias, &body).unwrap();
                        Some(body)
                    }
                    "other-installation" => {
                        let guard = solstone_core_installation_identity::GuardFields {
                            namespace: solstone_core_installation_identity::NamespaceName::parse(
                                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                            )
                            .unwrap(),
                            id: solstone_core_installation_identity::InstallationId::parse(
                                "ffeeddccbbaa99887766554433221100",
                            )
                            .unwrap(),
                            generation: solstone_core_installation_identity::Generation::new(1)
                                .unwrap(),
                            journal_token:
                                solstone_core_installation_identity::journal_token_from_path(
                                    &c.current_path,
                                )
                                .unwrap(),
                        };
                        let body = solstone_core_setup::wrapper::render_wrapper_version(
                            WrapperCommand::LegacyJournal,
                            &c.current_path,
                            Path::new("/other/bin/journal"),
                            Some(&guard),
                            8,
                        )
                        .unwrap();
                        fs::write(&journal_alias, &body).unwrap();
                        Some(body.into_bytes())
                    }
                    "symlink" => {
                        fs::remove_file(&journal_alias).unwrap();
                        std::os::unix::fs::symlink("old-journal", &journal_alias).unwrap();
                        None
                    }
                    _ => unreachable!(),
                };
                let service = FakeServiceRunner::new([]);
                match action {
                    "switch" => {
                        let mut switched = c.clone();
                        switched.action = Some(RequestedAction::Switch);
                        assert_eq!(run_switch(&switched, &service), 0, "{action} {kind}");
                    }
                    "move" => assert_eq!(run_move(&c, &service), 0, "{action} {kind}"),
                    "rewrite" => assert!(rewrite(&c).is_ok(), "{action} {kind}"),
                    _ => unreachable!(),
                }
                match kind {
                    "absent" => assert!(!journal_alias.exists(), "{action}"),
                    "symlink" => assert!(
                        journal_alias
                            .symlink_metadata()
                            .unwrap()
                            .file_type()
                            .is_symlink(),
                        "{action}"
                    ),
                    _ => assert_eq!(
                        fs::read(&journal_alias).unwrap(),
                        before.unwrap(),
                        "{action} {kind}"
                    ),
                }
            }
        }
    }

    #[test]
    fn plan_matches_all_six_reference_service_summaries() {
        for (action, installed, running, expected) in [
            (
                Action::Move,
                false,
                false,
                "service: not installed; will move and rewrite wrapper",
            ),
            (
                Action::Move,
                true,
                false,
                "service: installed but not running; will move and rewrite wrapper",
            ),
            (
                Action::Move,
                true,
                true,
                "service: installed and running; will stop, move, rewrite wrapper, restart",
            ),
            (
                Action::Switch,
                false,
                false,
                "service: not installed; will rewrite wrapper",
            ),
            (
                Action::Switch,
                true,
                false,
                "service: installed but not running; will rewrite wrapper",
            ),
            (
                Action::Switch,
                true,
                true,
                "service: installed and running; will rewrite wrapper, restart",
            ),
        ] {
            let mut c = change(None);
            c.service_installed = installed;
            c.service_running = running;
            let d = decision(action, 0);
            assert_eq!(service_summary(&c, &d), expected);
        }

        let c = change(Some(RequestedAction::Switch));
        let d = decision(Action::Switch, 1);
        assert_eq!(
            plan(&c, &d),
            "solstone journal config journal - plan summary\n\ncurrent: /current (not active)\ntarget:  /target (not active)\naction:  switch\nservice: not installed; will rewrite wrapper\n\ncurrent journal is left intact. to re-adopt it later: solstone journal config journal /current --switch --yes\n\nre-run with --yes to proceed"
        );

        let c = change(Some(RequestedAction::Move));
        let d = decision(Action::Move, 0);
        assert_eq!(
            plan(&c, &d),
            "solstone journal config journal - plan summary\n\ncurrent: /current (not active)\ntarget:  /target (not active)\naction:  move\nservice: not installed; will move and rewrite wrapper\nfilesystem: same device\n\nre-run with --yes to proceed"
        );
    }

    #[test]
    fn show_source_covers_all_reference_labels() {
        let en = solstone_core_cli_copy::ENGLISH;
        assert_eq!(
            show_source_in(Source::Env, Some("/wrapper"), Some("/wrapper"), en),
            "wrapper-embedded"
        );
        assert_eq!(
            show_source_in(Source::Env, Some("/wrapper"), Some("/caller"), en),
            "caller-override"
        );
        assert_eq!(
            show_source_in(Source::Config, None, None, en),
            "user config (~/.config/solstone/config.toml)"
        );
        assert_eq!(
            show_source_in(Source::Default, None, None, en),
            "built-in default (~/journal)"
        );
        assert_eq!(
            show_source_in(Source::Source, None, None, en),
            "source-tree fallback"
        );
    }

    #[cfg(unix)]
    #[test]
    fn wrapper_status_covers_all_reference_states() {
        let root = test_root("wrapper-status");
        let alias = root.join("sol");
        assert_eq!(wrapper_status(&alias), ("absent", None));

        std::os::unix::fs::symlink("old-sol", &alias).unwrap();
        assert_eq!(wrapper_status(&alias), ("legacy-symlink", None));
        fs::remove_file(&alias).unwrap();

        fs::write(&alias, "not a wrapper").unwrap();
        assert_eq!(wrapper_status(&alias), ("unmanaged", None));
        fs::remove_file(&alias).unwrap();
        fs::create_dir(&alias).unwrap();
        assert_eq!(wrapper_status(&alias), ("unmanaged", None));
        fs::remove_dir(&alias).unwrap();

        let legacy = legacy_wrapper("solstone", Path::new("/legacy"), Path::new("/bin/solstone"))
            .replace("# managed-version: 7", "# managed-version: 5");
        fs::write(&alias, legacy).unwrap();
        assert_eq!(wrapper_status(&alias), ("unmanaged", None));
    }

    #[test]
    fn only_unmanaged_wrapper_status_has_a_recovery_action() {
        let en = solstone_core_cli_copy::ENGLISH;
        let alias = Path::new("/home/owner/.local/bin/solstone");
        for status in ["absent", "legacy-symlink", "managed"] {
            assert_eq!(wrapper_next_in(status, alias, en), None);
        }
        let next = wrapper_next_in("unmanaged", alias, en)
            .expect("unmanaged wrapper should name recovery");
        assert!(next.contains(&alias.display().to_string()));
        assert!(next.contains("solstone journal setup"));
    }

    #[test]
    fn native_resolution_has_no_unconfigured_error_state() {
        let resolved =
            solstone_core_journal::resolve_journal_path(None, None, None, Path::new("/home/owner"));
        assert_eq!(resolved.source, Source::Default);
        assert_eq!(resolved.path, PathBuf::from("/home/owner/journal"));
        assert_eq!(
            show_source_in(resolved.source, None, None, solstone_core_cli_copy::ENGLISH),
            "built-in default (~/journal)"
        );
    }

    #[cfg(unix)]
    #[test]
    fn rewrite_always_emits_the_current_wrapper_marker() {
        let root = test_root("wrapper-version");
        let c = move_change(&root);
        assert_eq!(run_move(&c, &FakeServiceRunner::new([])), 0);
        assert!(
            fs::read_to_string(&c.alias)
                .unwrap()
                .contains(solstone_core_setup::wrapper::WRAPPER_MARKER)
        );
    }

    #[test]
    fn non_strict_resolution_matches_pathlib_for_relative_home_and_missing_paths() {
        let root = PathBuf::from("/var/tmp").join(format!("config-resolve-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let cwd = root.join("cwd");
        let home = root.join("home");
        fs::create_dir_all(cwd.join("existing")).unwrap();
        fs::create_dir_all(&home).unwrap();
        let root = fs::canonicalize(root).unwrap();
        let cwd = root.join("cwd");
        let home = root.join("home");

        assert_eq!(
            resolve_non_strict_from(Path::new("existing/../relative"), &home, &cwd),
            cwd.join("relative")
        );
        assert_eq!(
            resolve_non_strict_from(Path::new("~/journal"), &home, &cwd),
            home.join("journal")
        );
        assert_eq!(
            resolve_non_strict_from(Path::new("existing/new-leaf"), &home, &cwd),
            cwd.join("existing/new-leaf")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn move_refusal_is_strict_but_plan_collapses_indeterminate() {
        let mut c = change(Some(RequestedAction::Move));
        c.dry_run = true;
        c.same_filesystem = None;
        let d = decide(&c);
        assert_eq!(d.action, Action::Move);
        assert!(plan(&c, &d).contains("filesystem: different devices"));
        c.same_filesystem = Some(false);
        assert_eq!(decide(&c).action, Action::Refuse);
    }

    #[test]
    fn parser_accepts_only_canonical_supported_wrapper_syntax() {
        let content = legacy_wrapper(
            "solstone",
            Path::new("/journal"),
            Path::new("/bin/it's/solstone"),
        );
        let wrapper = parse_wrapper(WrapperCommand::Solstone, &content).unwrap();
        assert_eq!(wrapper.journal, "/journal");
        assert_eq!(wrapper.sol_bin, PathBuf::from("/bin/it's/solstone"));
        assert_eq!(wrapper.version, 7);
        assert!(parse_wrapper(WrapperCommand::LegacyJournal, &content).is_none());
        assert!(
            parse_wrapper(
                WrapperCommand::Solstone,
                "# managed-version: 10\nSOL_BIN='/bin/solstone'\n"
            )
            .is_none()
        );
    }

    #[test]
    fn active_distinguishes_missing_and_corrupt() {
        let root = PathBuf::from("/var/tmp").join(format!("config-active-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        assert_eq!(active(&root), Ok(false));
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"), "[]").unwrap();
        assert!(
            active(&root)
                .unwrap_err()
                .starts_with("your settings file at ")
        );
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn folder_changes_publish_owner_config_and_keep_adopted_identity() {
        for moving in [false, true] {
            for installed in [false, true] {
                let root = test_root("coherent-folder");
                let mut c = move_change(&root);
                let mut initial = c.clone();
                initial.target_path = c.current_path.clone();
                rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
                let before = parse_wrapper(
                    WrapperCommand::Solstone,
                    &fs::read_to_string(&c.alias).unwrap(),
                )
                .unwrap()
                .guard
                .unwrap();
                let config = solstone_core_setup::user_config::config_path(&c.home_dir);
                fs::write(
                    &config,
                    format!(
                        "journal = {:?}\ncount = 7\n[owner]\nenabled = true\n",
                        c.current_path.to_str().unwrap()
                    ),
                )
                .unwrap();
                fs::write(c.current_path.join("original.txt"), "owner bytes").unwrap();
                c.target_path = root.join("new journal-日誌");
                c.service_installed = installed;
                c.service_running = false;
                let service = FakeServiceRunner::new([]);
                let code = if moving {
                    run_move(&c, &service)
                } else {
                    run_switch(&c, &service)
                };
                assert_eq!(code, 0);
                let wrapper = parse_wrapper(
                    WrapperCommand::Solstone,
                    &fs::read_to_string(&c.alias).unwrap(),
                )
                .unwrap();
                let after = wrapper.guard.unwrap();
                assert!(before.same_identity(&after));
                assert_eq!(after.journal_token.to_path_buf(), c.target_path);
                assert_eq!(service.published.lock().unwrap().as_slice(), &[after]);
                assert!(
                    service.calls.lock().unwrap().is_empty(),
                    "inactive and absent services stay inactive"
                );
                let content = fs::read_to_string(config).unwrap();
                assert!(content.contains("count = 7") && content.contains("enabled = true"));
                assert_eq!(
                    solstone_core_journal::read_config_journal(&c.home_dir)
                        .unwrap()
                        .map(PathBuf::from),
                    Some(c.target_path.clone())
                );
                let original = if moving {
                    &c.target_path
                } else {
                    &c.current_path
                };
                assert_eq!(
                    fs::read_to_string(original.join("original.txt")).unwrap(),
                    "owner bytes"
                );
                assert_eq!(c.current_path.exists(), !moving);
            }
        }
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn rename_failure_after_stop_keeps_the_old_binding_and_restarts_the_old_journal() {
        use std::os::unix::fs::PermissionsExt;
        let root = test_root("rename-permission");
        let mut c = move_change(&root);
        let admission = admit_rewrite(&c)
            .ok()
            .expect("admitted current installation");
        let before = admission.binding().clone();
        drop(admission);
        let parent = root.join("read-only-target");
        fs::create_dir(&parent).unwrap();
        c.target_path = parent.join("target");
        c.service_installed = true;
        c.service_running = true;
        fs::write(c.current_path.join("owner.txt"), "unchanged").unwrap();
        let service = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 0 },
        ]);
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o500)).unwrap();
        let result = run_move(&c, &service);
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(result, 1);
        assert_eq!(
            fs::read_to_string(c.current_path.join("owner.txt")).unwrap(),
            "unchanged"
        );
        assert!(!c.target_path.exists());
        let after = admit_rewrite(&c)
            .ok()
            .expect("admitted current installation");
        assert_eq!(after.binding(), &before);
        let calls = service.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].1, vec!["journal", "service", "stop"]);
        assert_eq!(calls[1].1, vec!["journal", "service", "start"]);
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn malformed_owner_config_refuses_before_service_stop_or_move() {
        let root = test_root("bad-user-config");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = true;
        let config = solstone_core_setup::user_config::config_path(&c.home_dir);
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "journal = [").unwrap();
        let original = fs::read(&c.alias).unwrap();
        let service = FakeServiceRunner::new([]);
        assert_eq!(run_move(&c, &service), 1);
        assert!(c.current_path.exists() && !c.target_path.exists());
        assert!(service.calls.lock().unwrap().is_empty());
        assert_eq!(fs::read(&c.alias).unwrap(), original);
        assert_eq!(fs::read_to_string(config).unwrap(), "journal = [");
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn service_publication_failure_is_recoverable_even_when_wrapper_already_names_target() {
        let root = test_root("publication-retry");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = false;
        fs::write(c.current_path.join("original.txt"), "owner bytes").unwrap();
        let mut failed = FakeServiceRunner::new([]);
        failed.publish_fails = true;
        assert_eq!(run_move(&c, &failed), 2);
        assert!(!c.current_path.exists());
        assert_eq!(
            fs::read_to_string(c.target_path.join("original.txt")).unwrap(),
            "owner bytes"
        );
        c.current_path = c.target_path.clone();
        c.paths_equal = true;
        let retry = FakeServiceRunner::new([]);
        assert_eq!(execute(&c, &decide(&c), &retry), 0);
        assert_eq!(retry.published.lock().unwrap().len(), 1);
        assert!(retry.calls.lock().unwrap().is_empty());
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn retry_finishes_identity_publication_when_wrapper_replacement_failed() {
        let root = test_root("identity-publication-retry");
        let mut c = move_change(&root);
        c.service_installed = true;
        c.service_running = false;
        let mut initial = c.clone();
        initial.target_path = c.current_path.clone();
        rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
        let wrapper_before = fs::read(&c.alias).unwrap();
        let config_path = solstone_core_setup::user_config::config_path(&c.home_dir);
        let config_before = fs::read(&config_path).unwrap();
        fs::write(c.current_path.join("original.txt"), "owner bytes").unwrap();
        let targets = read_wrapper_targets(&c).unwrap_or_else(|_| panic!("managed targets"));
        let mut admission = admit_rewrite(&c).unwrap_or_else(|_| panic!("retained admission"));
        fs::rename(&c.current_path, &c.target_path).unwrap();
        let failed = rewrite_preflighted_with(&c, &targets, &mut admission, |contents| {
            solstone_core_setup::wrapper::write_wrappers_atomically_with(contents, |_, _| {
                Err(io::Error::other("injected publication failure"))
            })
        });
        assert!(matches!(failed, Err(RewriteError::Install(_))));
        drop(admission);
        assert_eq!(fs::read(&c.alias).unwrap(), wrapper_before);
        assert_eq!(fs::read(&config_path).unwrap(), config_before);
        let owner = OwnerBase::at_home(c.home_dir.clone(), PlatformTag::current()).unwrap();
        let token = root_token_from_path(&c.identity_root).unwrap();
        let binding =
            solstone_core_installation_identity::load_installation_binding(&owner, &token).unwrap();
        assert_eq!(binding.journal_token.to_path_buf(), c.target_path);
        let service = FakeServiceRunner::new([]);
        assert_eq!(run_switch(&c, &service), 0);
        let final_wrapper = parse_wrapper(
            WrapperCommand::Solstone,
            &fs::read_to_string(&c.alias).unwrap(),
        )
        .unwrap();
        assert_eq!(
            final_wrapper.guard,
            Some(solstone_core_installation_identity::GuardFields::from_binding(&binding))
        );
        assert_eq!(
            read_config_journal(&c.home_dir).unwrap().map(PathBuf::from),
            Some(c.target_path.clone())
        );
        assert_eq!(
            fs::read_to_string(c.target_path.join("original.txt")).unwrap(),
            "owner bytes"
        );
        assert!(service.calls.lock().unwrap().is_empty());
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn switch_wrapper_write_failure_keeps_both_journals_and_retries_without_an_old_root_start() {
        use std::os::unix::fs::PermissionsExt;
        let root = test_root("switch-wrapper-permission");
        let mut c = move_change(&root);
        let mut initial = c.clone();
        initial.target_path = c.current_path.clone();
        rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
        fs::create_dir(&c.target_path).unwrap();
        fs::write(c.current_path.join("original.txt"), "source owner bytes").unwrap();
        fs::write(c.target_path.join("original.txt"), "target owner bytes").unwrap();
        let old_wrapper = fs::read(&c.alias).unwrap();
        let config = solstone_core_setup::user_config::config_path(&c.home_dir);
        let old_config = fs::read(&config).unwrap();
        c.service_installed = true;
        c.service_running = true;
        let stopped = FakeServiceRunner::new([ServiceCommandResult::Exited { code: 0 }]);
        let bin = c.alias.parent().unwrap();
        fs::set_permissions(bin, fs::Permissions::from_mode(0o500)).unwrap();
        let result = run_switch(&c, &stopped);
        fs::set_permissions(bin, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(result, 2, "partial publication has a recoverable exit");
        assert_eq!(fs::read(&c.alias).unwrap(), old_wrapper);
        assert_eq!(fs::read(&config).unwrap(), old_config);
        let owner = OwnerBase::at_home(c.home_dir.clone(), PlatformTag::current()).unwrap();
        let token = root_token_from_path(&c.identity_root).unwrap();
        let binding =
            solstone_core_installation_identity::load_installation_binding(&owner, &token).unwrap();
        assert_eq!(binding.journal_token.to_path_buf(), c.target_path);
        assert_eq!(
            stopped.calls.lock().unwrap()[0].1,
            vec!["journal", "service", "stop"]
        );
        assert_eq!(
            stopped.calls.lock().unwrap().len(),
            1,
            "no unintended-root start"
        );
        c.service_running = false;
        let retry = FakeServiceRunner::new([]);
        assert_eq!(run_switch(&c, &retry), 0);
        assert!(
            retry.calls.lock().unwrap().is_empty(),
            "stopped state is preserved"
        );
        assert_eq!(
            retry.published.lock().unwrap().as_slice(),
            &[solstone_core_installation_identity::GuardFields::from_binding(&binding)]
        );
        assert_eq!(
            read_config_journal(&c.home_dir).unwrap().map(PathBuf::from),
            Some(c.target_path.clone())
        );
        assert_eq!(
            fs::read_to_string(c.current_path.join("original.txt")).unwrap(),
            "source owner bytes"
        );
        assert_eq!(
            fs::read_to_string(c.target_path.join("original.txt")).unwrap(),
            "target owner bytes"
        );
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn relocation_waits_for_setup_before_taking_service_or_wrapper_authority() {
        use nix::fcntl::{Flock, FlockArg};
        use std::sync::{Arc, mpsc};
        use std::time::Duration;
        let root = test_root("setup-relocation-overlap");
        let c = move_change(&root);
        let mut initial = c.clone();
        initial.target_path = c.current_path.clone();
        rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
        let setup = admit_rewrite(&initial).unwrap_or_else(|_| panic!("retained setup"));
        let service = Arc::new(FakeServiceRunner::new([]));
        let worker_service = Arc::clone(&service);
        let worker_change = c.clone();
        let (arrived_tx, arrived_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            BEFORE_RELOCATION_ADMISSION.with(|slot| {
                *slot.borrow_mut() = Some(Box::new(move || {
                    arrived_tx.send(()).unwrap();
                    let _ = release_rx.recv();
                }));
            });
            run_move(&worker_change, &*worker_service)
        });
        arrived_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(service.prepare_calls.load(Ordering::Relaxed), 0);
        let service_lock = crate::service::service_lock(&c.home_dir).unwrap();
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(c.home_dir.join(".local/bin/.sol.lock"))
            .unwrap();
        let wrapper_lock = Flock::lock(file, FlockArg::LockExclusiveNonblock).unwrap();
        assert!(c.current_path.exists() && !c.target_path.exists());
        let bytes = fs::read_to_string(&c.alias).unwrap();
        write_wrappers_atomically(&[(c.alias.clone(), bytes)]).unwrap();
        drop(wrapper_lock);
        drop(service_lock);
        drop(setup);
        release_tx.send(()).unwrap();
        assert_eq!(worker.join().unwrap(), 0);
        assert!(!c.current_path.exists() && c.target_path.exists());
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn service_lock_refusal_keeps_the_adopted_coordinate_and_source_location() {
        let root = test_root("service-lock-refused");
        let c = move_change(&root);
        let mut initial = c.clone();
        initial.target_path = c.current_path.clone();
        rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
        let owner = OwnerBase::at_home(c.home_dir.clone(), PlatformTag::current()).unwrap();
        let token = root_token_from_path(&c.identity_root).unwrap();
        let before =
            solstone_core_installation_identity::load_installation_binding(&owner, &token).unwrap();
        let mut service = FakeServiceRunner::new([]);
        service.prepare_fails = true;
        assert_eq!(run_move(&c, &service), 1);
        let after =
            solstone_core_installation_identity::load_installation_binding(&owner, &token).unwrap();
        assert_eq!(before, after);
        assert!(c.current_path.exists() && !c.target_path.exists());
        assert!(service.calls.lock().unwrap().is_empty());
    }

    /// Every name under `root`, with the bytes of each file.
    #[cfg(unix)]
    fn tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut found = std::collections::BTreeMap::new();
        let mut folders = vec![root.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path.clone());
                    found.insert(path, None);
                } else {
                    let bytes = fs::read(&path).unwrap();
                    found.insert(path, Some(bytes));
                }
            }
        }
        found
    }

    /// A home whose journal, wrapper, settings and binding agree, with its
    /// service running and `action` asking for a folder that isn't there yet.
    #[cfg(unix)]
    fn adopted_change(root: &Path, action: Option<RequestedAction>) -> JournalChange {
        let mut c = move_change(root);
        let mut initial = c.clone();
        initial.target_path = c.current_path.clone();
        rewrite(&initial).unwrap_or_else(|_| panic!("initial adoption"));
        c.action = action;
        c.yes = false;
        c.service_installed = true;
        c.service_running = true;
        c
    }

    #[cfg(unix)]
    #[test]
    fn an_accepted_dry_run_changes_nothing_and_never_reaches_the_service() {
        for action in [
            None,
            Some(RequestedAction::Force),
            Some(RequestedAction::Switch),
        ] {
            let root = test_root("dry-run-plans");
            let mut c = adopted_change(&root, action);
            c.dry_run = true;
            c.target_active = action.is_some();
            let before = tree(&root);
            let service = FakeServiceRunner::new([]);

            assert_eq!(execute(&c, &decide(&c), &service), 0, "{action:?}");

            assert_eq!(tree(&root), before, "{action:?}");
            assert!(!c.target_path.exists(), "{action:?}");
            assert_eq!(service.prepare_calls.load(Ordering::Relaxed), 0);
            assert!(service.published.lock().unwrap().is_empty(), "{action:?}");
            assert!(service.calls.lock().unwrap().is_empty(), "{action:?}");
        }

        // The same change without a dry run is what the plan was for.
        let root = test_root("dry-run-counterpart");
        let c = adopted_change(&root, Some(RequestedAction::Force));
        let before = tree(&root);
        let service = FakeServiceRunner::new([
            ServiceCommandResult::Exited { code: 0 },
            ServiceCommandResult::Exited { code: 0 },
        ]);
        assert_eq!(execute(&c, &decide(&c), &service), 0);
        let after = tree(&root);
        assert!(c.target_path.is_dir());
        assert_ne!(after[&c.alias], before[&c.alias]);
        assert_eq!(service.prepare_calls.load(Ordering::Relaxed), 1);
        assert_eq!(service.published.lock().unwrap().len(), 1);
        assert_eq!(service.calls.lock().unwrap().len(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn a_dry_run_still_refuses_what_a_switch_refuses_before_it_writes() {
        for action in [None, Some(RequestedAction::Force)] {
            for damage in ["wrapper", "settings"] {
                let root = test_root("dry-run-refuses");
                let mut c = adopted_change(&root, action);
                c.dry_run = true;
                match damage {
                    "wrapper" => fs::write(&c.alias, "#!/bin/sh\nexec something-else\n").unwrap(),
                    _ => fs::write(
                        solstone_core_setup::user_config::config_path(&c.home_dir),
                        "journal = [not toml",
                    )
                    .unwrap(),
                }
                let before = tree(&root);
                let service = FakeServiceRunner::new([]);
                assert_eq!(execute(&c, &decide(&c), &service), 1, "{action:?} {damage}");
                assert_eq!(tree(&root), before, "{action:?} {damage}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn decide_and_execute_refuse_overlapping_parent_and_child_paths_without_stopping_service() {
        let root = test_root("overlap-refusal");
        let base = move_change(&root);
        let current = root.join("journal");
        fs::create_dir_all(&current).unwrap();
        for (target, label) in [
            (current.join("nested"), "direct child"),
            (current.join("missing").join("nested"), "deep missing child"),
            (root.to_path_buf(), "parent directory"),
        ] {
            for (action, dry_run) in [
                (None, false),
                (None, true),
                (Some(RequestedAction::Move), false),
                (Some(RequestedAction::Move), true),
                (Some(RequestedAction::Switch), false),
                (Some(RequestedAction::Switch), true),
                (Some(RequestedAction::Force), false),
                (Some(RequestedAction::Force), true),
            ] {
                let mut c = base.clone();
                c.current_path = current.clone();
                c.target_path = target.clone();
                c.paths_equal = false;
                c.current_active = false;
                c.target_active = false;
                c.target_parent_exists = target.parent().is_some_and(Path::exists);
                c.service_installed = true;
                c.service_running = true;
                c.action = action;
                c.yes = true;
                c.dry_run = dry_run;
                let d = decide(&c);
                assert_eq!(
                    d.action,
                    Action::Refuse,
                    "{label} action={action:?} dry_run={dry_run}"
                );
                assert_eq!(d.message, Some(overlapping_paths(&c)));
                let service = FakeServiceRunner::new([]);
                assert_eq!(execute(&c, &d, &service), 1);
                assert!(
                    service.calls.lock().unwrap().is_empty(),
                    "{label} called service stop on overlap"
                );
            }
        }
        // Sibling with shared prefix is permitted.
        let mut sibling = base.clone();
        sibling.current_path = current.clone();
        sibling.target_path = root.join("journal-2");
        sibling.paths_equal = false;
        sibling.action = Some(RequestedAction::Switch);
        sibling.yes = true;
        assert_eq!(decide(&sibling).action, Action::Switch);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn journal_in_isolates_native_service_manager_via_replay_across_corrupt_switch_and_foreign() {
        let root = test_root("journal-in-replay");
        let owner_home = root.join("home");
        fs::create_dir_all(owner_home.join(".local/bin")).expect("create isolated home bin");
        let sol_bin = root.join("runtime/solstone");
        let write_wrapper = |current: &Path| {
            let wrapper = format!(
                "#!/bin/bash\n# solstone — managed by 'journal config'. Edits will be overwritten.\n# managed-version: 7\n: \"${{SOLSTONE_JOURNAL:={}}}\"\nexport SOLSTONE_JOURNAL\nSOL_BIN='{}'\n# Warn when pyproject.toml or uv.lock is newer than .installed.\n# Skipped silently if .installed is absent.\nREPO_ROOT=\"${{SOL_BIN%/.venv/bin/solstone}}\"\nif [ -f \"$REPO_ROOT/.installed\" ]; then\n  if [ \"$REPO_ROOT/pyproject.toml\" -nt \"$REPO_ROOT/.installed\" ] \\\n     || [ \"$REPO_ROOT/uv.lock\" -nt \"$REPO_ROOT/.installed\" ]; then\n    echo \"solstone: WARNING — venv is stale (pyproject.toml or uv.lock changed since last install). Run: cd $REPO_ROOT && make install\" >&2\n  fi\nfi\nif [ ! -x \"$SOL_BIN\" ]; then\n    printf 'solstone: venv binary missing or not executable: %s\\n' \"$SOL_BIN\" >&2\n    exit 127\nfi\nexec \"$SOL_BIN\" \"$@\"\n",
                current.display(),
                sol_bin.display(),
            );
            assert!(
                parse_wrapper(WrapperCommand::Solstone, &wrapper).is_some(),
                "test fixture wrapper must parse as managed"
            );
            fs::write(owner_home.join(".local/bin/solstone"), wrapper).expect("write wrapper");
        };
        let write_cfg = |journal: &Path, body: &str| {
            fs::create_dir_all(journal.join("config")).expect("config dir");
            fs::write(journal.join("config/journal.json"), body).expect("journal.json");
        };
        let write_legacy_manifest = |journal: &Path| {
            fs::create_dir_all(journal.join("health")).expect("health dir");
            fs::write(
                journal.join("health/setup-state.json"),
                r#"{"schema_version":1,"started_at":"2026-01-01T00:00:00Z","completed_at":null,"mode":"non_interactive","args_resolved":{},"steps":[]}"#,
            )
            .expect("setup-state.json");
        };

        // 1. Corrupt current refuses with exit 1 before touching the OS service manager
        //    (empty Some(VecDeque::new()) replay fails immediately if any command runs),
        //    and resolves `~` relative to owner_home rather than process HOME.
        let corrupt = owner_home.join("corrupt");
        let corrupt_target = owner_home.join("corrupt-target");
        write_cfg(&corrupt, "{bad json");
        write_wrapper(&corrupt);
        let exit = crate::service::with_manager_replay([], || {
            journal_in(
                ConfigJournalOptions {
                    path: "~/corrupt-target".to_owned(),
                    action: Some(ConfigAction::Switch),
                    yes: true,
                    dry_run: false,
                },
                owner_home.clone(),
            )
        });
        assert_eq!(exit, ExitCode::from(1));
        assert!(!corrupt_target.exists());

        // 2. Inactive current switching to a missing target consumes the exact two
        //    platform-native absent observations, creates the target, updates the
        //    wrapper, and writes config.toml.
        let inactive = owner_home.join("inactive");
        let missing_target = owner_home.join("missing-target");
        write_cfg(&inactive, r#"{"setup": {}}"#);
        write_legacy_manifest(&inactive);
        write_wrapper(&inactive);
        let exit = crate::service::with_manager_replay(
            [
                crate::service::absent_runtime_replay_step(),
                crate::service::absent_runtime_replay_step(),
            ],
            || {
                journal_in(
                    ConfigJournalOptions {
                        path: "~/missing-target".to_owned(),
                        action: Some(ConfigAction::Switch),
                        yes: true,
                        dry_run: false,
                    },
                    owner_home.clone(),
                )
            },
        );
        assert_eq!(exit, ExitCode::SUCCESS);
        assert!(missing_target.is_dir());
        let rewritten =
            fs::read_to_string(owner_home.join(".local/bin/solstone")).expect("rewritten wrapper");
        let parsed = parse_wrapper(WrapperCommand::Solstone, &rewritten).expect("valid wrapper");
        assert_eq!(PathBuf::from(&parsed.journal), missing_target);
        let user_config = solstone_core_setup::user_config::config_path(&owner_home);
        assert!(
            user_config.is_file(),
            "config.toml was written under isolated owner_home"
        );
        assert!(
            fs::read_to_string(&user_config)
                .expect("read config.toml")
                .contains(&missing_target.display().to_string()),
            "config.toml points to missing_target"
        );

        // 3. A foreign live host service fails closed on its first observation without
        //    creating the target.
        let foreign_target = owner_home.join("foreign-target");
        write_wrapper(&inactive);
        let exit = crate::service::with_manager_replay(
            [crate::service::foreign_runtime_replay_step()],
            || {
                journal_in(
                    ConfigJournalOptions {
                        path: foreign_target.display().to_string(),
                        action: Some(ConfigAction::Switch),
                        yes: true,
                        dry_run: false,
                    },
                    owner_home.clone(),
                )
            },
        );
        assert_eq!(exit, ExitCode::from(1));
        assert!(!foreign_target.exists());
    }

    fn write_show_config(home: &Path, bytes: &[u8]) {
        let dir = home.join(".config").join("solstone");
        fs::create_dir_all(&dir).expect("create config dir");
        fs::write(dir.join("config.toml"), bytes).expect("write config.toml");
    }

    fn seed_show_checkout(root: &Path) -> PathBuf {
        fs::create_dir_all(root.join(".git")).expect("create .git");
        fs::write(
            root.join("pyproject.toml"),
            "[project]\nname = \"solstone\"\n",
        )
        .expect("write pyproject.toml");
        let exe = root.join("core/target/debug/solstone-core");
        fs::create_dir_all(exe.parent().expect("exe parent")).expect("create exe dir");
        exe
    }

    fn write_managed_show_wrapper(home: &Path, journal: &Path, bin: &Path) -> PathBuf {
        let alias = wrapper_paths(home).solstone;
        fs::create_dir_all(alias.parent().expect("wrapper parent")).expect("create wrapper dir");
        let journal_token = journal_token_from_path(journal).expect("test journal token");
        // On Windows, `TestRoot::new` canonicalizes to a `\\?\` verbatim path while
        // `journal_token_from_path` strips `\\?\` to the ordinary spelling compared
        // by `render_wrapper` and `parse_wrapper`.
        let embedded_journal = journal_token.to_path_buf();
        let guard = solstone_core_installation_identity::GuardFields {
            namespace: solstone_core_installation_identity::NamespaceName::parse(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .expect("test namespace"),
            id: solstone_core_installation_identity::InstallationId::parse(
                "ffeeddccbbaa99887766554433221100",
            )
            .expect("test installation id"),
            generation: solstone_core_installation_identity::Generation::new(1)
                .expect("test generation"),
            journal_token,
        };
        fs::write(
            &alias,
            render_wrapper(WrapperCommand::Solstone, &embedded_journal, bin, &guard)
                .expect("render managed wrapper"),
        )
        .expect("write managed wrapper");
        embedded_journal
    }

    fn parse_show_path(output: &str) -> &str {
        output
            .lines()
            .find_map(|line| line.strip_prefix("path: "))
            .expect("config show output must contain a literal `path: ` line")
    }

    #[test]
    fn render_show_agrees_with_shared_resolver_across_layouts_and_config_states() {
        let en = solstone_core_cli_copy::ENGLISH;
        let root = test_root("render-show-layouts");
        let home = root.join("home");
        fs::create_dir_all(&home).expect("create home");
        let checkout = root.join("checkout");
        let checkout_exe = seed_show_checkout(&checkout);
        let installed_exe = root.join("installed/bin/solstone-core");
        fs::create_dir_all(installed_exe.parent().expect("installed bin"))
            .expect("create installed bin");
        let venv_exe = checkout.join(".venv/bin/solstone-core");
        let site_pkg = checkout.join(".venv/lib/python3.12/site-packages/solstone");
        fs::create_dir_all(venv_exe.parent().expect("venv bin")).expect("create venv bin");
        fs::create_dir_all(&site_pkg).expect("create site-packages");
        fs::write(site_pkg.join("__init__.py"), "").expect("write __init__.py");

        // Valid config.toml wins over checkout.
        let configured = root.join("configured");
        let cfg_toml = format!("journal = {:?}\n", configured.to_string_lossy());
        write_show_config(&home, cfg_toml.as_bytes());
        let expected = resolve_current_journal_report_with(
            None,
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
        )
        .expect("shared resolver config");
        let rendered =
            render_show_with(None, Some(home.as_os_str()), None, Some(&checkout_exe), en)
                .expect("render show config");
        assert_eq!(parse_show_path(&rendered), expected.path);
        assert!(rendered.contains("source: user config (~/.config/solstone/config.toml)\n"));
        assert!(rendered.contains("wrapper-status: absent\n"));

        // Malformed UTF-8 TOML falls through to checkout for checkout exe, home default for installed and site-packages exe.
        write_show_config(&home, b"journal = [broken\n");
        for (exe, expected_source) in [
            (&checkout_exe, "source-tree fallback"),
            (&installed_exe, "built-in default (~/journal)"),
            (&venv_exe, "built-in default (~/journal)"),
        ] {
            let expected =
                resolve_current_journal_report_with(None, Some(home.as_os_str()), None, Some(exe))
                    .expect("shared resolver malformed fallthrough");
            let rendered = render_show_with(None, Some(home.as_os_str()), None, Some(exe), en)
                .expect("render show malformed fallthrough");
            assert_eq!(parse_show_path(&rendered), expected.path);
            assert!(
                rendered.contains(&format!("source: {expected_source}\n")),
                "{rendered}"
            );
        }

        // Invalid UTF-8 config.toml fails closed without env override.
        write_show_config(&home, &[0xff]);
        assert_eq!(
            render_show_with(None, Some(home.as_os_str()), None, Some(&checkout_exe), en,),
            Err(JournalPathReportError::Resolution(
                solstone_core_journal::JournalResolutionError::Config
            ))
        );

        // Env override over 0xff config.toml with valid HOME + matching managed wrapper reports wrapper-embedded.
        let override_dir = root.join("override-journal");
        let solstone_bin = root.join("installed/bin/solstone");
        let embedded_override = write_managed_show_wrapper(&home, &override_dir, &solstone_bin);
        let override_os = embedded_override.as_os_str();
        let expected = resolve_current_journal_report_with(
            Some(override_os),
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
        )
        .expect("shared resolver env over corrupt config");
        let rendered = render_show_with(
            Some(override_os),
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
            en,
        )
        .expect("render show env over corrupt config");
        assert_eq!(parse_show_path(&rendered), expected.path);
        assert!(
            rendered.contains("source: wrapper-embedded\n"),
            "{rendered}"
        );
        assert!(rendered.contains("wrapper-status: managed\n"), "{rendered}");

        // Env override differing from managed wrapper reports caller-override.
        let other_dir = root.join("other-override");
        let rendered = render_show_with(
            Some(other_dir.as_os_str()),
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
            en,
        )
        .expect("render show caller-override");
        assert_eq!(parse_show_path(&rendered), other_dir.to_string_lossy());
        assert!(rendered.contains("source: caller-override\n"), "{rendered}");
        assert!(rendered.contains("wrapper-status: managed\n"), "{rendered}");
    }

    #[test]
    fn render_show_uses_discovered_native_home_and_skips_wrapper_probes_when_home_unavailable() {
        let en = solstone_core_cli_copy::ENGLISH;
        let root = test_root("render-show-home");
        let native_home = root.join("native-home");
        let native_journal = native_home.join("custom");
        let bin = root.join("bin/solstone");
        fs::create_dir_all(&native_home).expect("create native home");
        let embedded_native = write_managed_show_wrapper(&native_home, &native_journal, &bin);

        // Missing HOME with injected native home resolves both path and <native_home>/.local/bin/solstone wrapper.
        let rendered = render_show_with(None, None, Some(&native_home), None, en)
            .expect("native home default");
        assert_eq!(
            parse_show_path(&rendered),
            native_home.join("journal").to_string_lossy()
        );
        assert!(rendered.contains("wrapper-status: managed\n"), "{rendered}");

        let rendered = render_show_with(
            Some(embedded_native.as_os_str()),
            None,
            Some(&native_home),
            None,
            en,
        )
        .expect("native home env matching managed wrapper");
        assert_eq!(
            parse_show_path(&rendered),
            embedded_native.to_string_lossy()
        );
        assert!(
            rendered.contains("source: wrapper-embedded\n"),
            "{rendered}"
        );
        assert!(rendered.contains("wrapper-status: managed\n"), "{rendered}");

        // Unavailable HOME without env fails closed.
        assert_eq!(
            render_show_with(None, None, None, None, en),
            Err(JournalPathReportError::Resolution(
                solstone_core_journal::JournalResolutionError::Home
            ))
        );
        assert_eq!(
            render_show_with(
                None,
                Some(OsStr::new("~unavailable")),
                Some(&native_home),
                None,
                en
            ),
            Err(JournalPathReportError::Resolution(
                solstone_core_journal::JournalResolutionError::Home
            ))
        );

        // Unavailable HOME with env succeeds with zero wrapper-lookup probes (never checks /.local/bin/solstone).
        let mut probe_count = 0usize;
        let rendered = render_show_with_wrapper_probe(
            Some(OsStr::new("/override/only")),
            None,
            None,
            None,
            en,
            |_alias| {
                probe_count += 1;
                ("unmanaged", None)
            },
        )
        .expect("unavailable home with env should succeed");
        assert_eq!(
            probe_count, 0,
            "must never probe wrapper when home is unavailable"
        );
        assert_eq!(
            rendered,
            "path: /override/only\nsource: caller-override\nwrapper-status: absent\n"
        );
    }

    #[test]
    fn render_show_preserves_wrapper_statuses_and_localizes_in_fr_and_ja() {
        let root = test_root("render-show-locales");
        let home = root.join("home");
        fs::create_dir_all(&home).expect("create home");
        let checkout = root.join("checkout");
        let checkout_exe = seed_show_checkout(&checkout);

        // Unmanaged wrapper emits localized next: line while keeping literal path: line.
        let alias = wrapper_paths(&home).solstone;
        fs::create_dir_all(alias.parent().expect("alias parent")).expect("create alias dir");
        fs::write(&alias, "#!/bin/sh\necho custom\n").expect("write unmanaged file");

        let default_en = render_show_with(None, Some(home.as_os_str()), None, None, "en-US")
            .expect("en default");
        let default_fr =
            render_show_with(None, Some(home.as_os_str()), None, None, "fr").expect("fr default");
        let default_ja =
            render_show_with(None, Some(home.as_os_str()), None, None, "ja").expect("ja default");
        let alias_display = alias.display().to_string();
        for rendered in [&default_en, &default_fr, &default_ja] {
            assert_eq!(
                parse_show_path(rendered),
                home.join("journal").to_string_lossy()
            );
            assert!(
                rendered.contains("wrapper-status: unmanaged\n"),
                "{rendered}"
            );
            assert_eq!(
                rendered.lines().count(),
                4,
                "unmanaged wrapper must emit path, source, wrapper-status, and next lines: {rendered}"
            );
            let next_line = rendered.lines().nth(3).expect("4th line must be next");
            assert!(
                next_line.contains(&alias_display),
                "next line should name unmanaged alias path: {next_line}"
            );
        }
        assert_ne!(
            default_fr.lines().nth(1),
            default_en.lines().nth(1),
            "French default source line must differ from English"
        );
        assert_ne!(
            default_ja.lines().nth(1),
            default_en.lines().nth(1),
            "Japanese default source line must differ from English"
        );
        assert_ne!(
            default_fr.lines().nth(3),
            default_en.lines().nth(3),
            "French unmanaged next line must differ from English"
        );
        assert_ne!(
            default_ja.lines().nth(3),
            default_en.lines().nth(3),
            "Japanese unmanaged next line must differ from English"
        );

        // Source-tree fallback and user config localize source: while keeping literal `path: <path>`.
        let source_en = render_show_with(
            None,
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
            "en-US",
        )
        .expect("en source");
        let source_fr = render_show_with(
            None,
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
            "fr",
        )
        .expect("fr source");
        let source_ja = render_show_with(
            None,
            Some(home.as_os_str()),
            None,
            Some(&checkout_exe),
            "ja",
        )
        .expect("ja source");
        for rendered in [&source_en, &source_fr, &source_ja] {
            assert_eq!(
                parse_show_path(rendered),
                checkout.join("journal").to_string_lossy()
            );
        }
        assert_ne!(
            source_fr.lines().nth(1),
            source_en.lines().nth(1),
            "French source-tree label should differ from English"
        );
        assert_ne!(
            source_ja.lines().nth(1),
            source_en.lines().nth(1),
            "Japanese source-tree label should differ from English"
        );

        let configured = root.join("configured");
        write_show_config(
            &home,
            format!("journal = {:?}\n", configured.to_string_lossy()).as_bytes(),
        );
        let cfg_en =
            render_show_with(None, Some(home.as_os_str()), None, None, "en-US").expect("en config");
        let cfg_fr =
            render_show_with(None, Some(home.as_os_str()), None, None, "fr").expect("fr config");
        let cfg_ja =
            render_show_with(None, Some(home.as_os_str()), None, None, "ja").expect("ja config");
        for rendered in [&cfg_en, &cfg_fr, &cfg_ja] {
            assert_eq!(parse_show_path(rendered), configured.to_string_lossy());
        }
        assert_ne!(cfg_fr.lines().nth(1), cfg_en.lines().nth(1));
        assert_ne!(cfg_ja.lines().nth(1), cfg_en.lines().nth(1));

        // Legacy symlink status preserved on Unix.
        #[cfg(unix)]
        {
            fs::remove_file(&alias).expect("remove unmanaged file");
            std::os::unix::fs::symlink("old-solstone", &alias).expect("create legacy symlink");
            let rendered = render_show_with(None, Some(home.as_os_str()), None, None, "en-US")
                .expect("legacy symlink show");
            assert!(
                rendered.contains("wrapper-status: legacy-symlink\n"),
                "{rendered}"
            );
            assert_eq!(
                rendered.lines().count(),
                3,
                "no next line for legacy-symlink"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn render_show_rejects_non_utf8_selected_paths_and_allows_non_utf8_unselected_home() {
        use std::ffi::OsString;
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let en = solstone_core_cli_copy::ENGLISH;
        let root = test_root("render-show-non-utf8");
        let bad_home = root.join(OsString::from_vec(b"home-\xff".to_vec()));

        // Non-UTF-8 env path rejected (no filesystem write needed).
        let mut bad_env = root.as_os_str().as_bytes().to_vec();
        bad_env.extend_from_slice(b"/env-\xfe");
        let bad_env = OsString::from_vec(bad_env);
        assert_eq!(
            render_show_with(Some(&bad_env), Some(bad_home.as_os_str()), None, None, en),
            Err(JournalPathReportError::NonUtf8Path)
        );

        // Non-UTF-8 HOME default rejected (no filesystem write needed).
        assert_eq!(
            render_show_with(None, Some(bad_home.as_os_str()), None, None, en),
            Err(JournalPathReportError::NonUtf8Path)
        );

        // Negative twin 1: non-UTF-8 HOME with valid UTF-8 SOLSTONE_JOURNAL succeeds.
        let ok_env = render_show_with(
            Some(OsStr::new("/tmp/valid-env-show")),
            Some(bad_home.as_os_str()),
            None,
            None,
            en,
        )
        .expect("valid UTF-8 env must succeed under non-UTF-8 HOME");
        assert_eq!(parse_show_path(&ok_env), "/tmp/valid-env-show");
        assert!(ok_env.contains("source: caller-override\n"), "{ok_env}");

        // On-disk non-UTF-8 fixtures (APFS on macOS rejects invalid UTF-8 names with EILSEQ=92).
        let bad_checkout = root.join(OsString::from_vec(b"checkout-\xfe".to_vec()));
        match fs::create_dir_all(&bad_checkout) {
            Ok(()) => {
                let bad_checkout_exe = seed_show_checkout(&bad_checkout);
                let good_home = root.join("good-home");
                fs::create_dir_all(&good_home).expect("create good home");
                assert_eq!(
                    render_show_with(
                        None,
                        Some(good_home.as_os_str()),
                        None,
                        Some(&bad_checkout_exe),
                        en,
                    ),
                    Err(JournalPathReportError::NonUtf8Path)
                );
            }
            Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {}
            Err(error) => panic!("create non-utf8 checkout dir: {error}"),
        }

        match fs::create_dir_all(&bad_home) {
            Ok(()) => {
                // Negative twin 2: non-UTF-8 HOME with valid UTF-8 journal in config.toml succeeds.
                write_show_config(&bad_home, b"journal = \"/tmp/valid-config-show\"\n");
                let ok_cfg = render_show_with(None, Some(bad_home.as_os_str()), None, None, en)
                    .expect("valid UTF-8 config must succeed under non-UTF-8 HOME");
                assert_eq!(parse_show_path(&ok_cfg), "/tmp/valid-config-show");
                assert!(
                    ok_cfg.contains("source: user config (~/.config/solstone/config.toml)\n"),
                    "{ok_cfg}"
                );
            }
            Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {}
            Err(error) => panic!("create non-utf8 home dir: {error}"),
        }
    }
}
