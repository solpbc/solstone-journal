// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ordered setup steps and the native run loop.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value, json};
use solstone_core_check::{CheckReport, Severity, gather_host_inputs};
use solstone_core_installation_identity::{GuardFields, SetupAdmission, service_guard_environment};
use solstone_core_journal_config::{get_journal_config_path, read_journal_config};
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::{LockOptions, legacy_log_alias::cleanup_legacy_log_aliases};

use crate::args::{ResolvedSetup, SetupArgs, SetupMode, resolve_expanded_path};
use solstone_core_window_catalog::{cli_locale, strings, text};

use crate::events::{ErrorCode, EventSink, EventType, SkipReason, StepName};
use crate::manifest::{SetupManifest, can_skip, prior_steps, read_manifest, write_manifest};
use crate::user_config::{read_user_config, write_user_config};
#[cfg(not(windows))]
use crate::wrapper::{
    WrapperEnvironment, WrapperError, ensure_user_bin_on_path, provision_wrappers,
    retire_legacy_launchers,
};
use crate::wrapper::{is_live_app_owned_child_launcher, wrapper_paths};

#[cfg(test)]
const LOCAL_MODEL: &str = "local/qwen3.5-4b";
const LOCAL_INSTALL_HINT: &str = "solstone journal install-provider local";

fn sol_already_keeps_journal_narration() -> String {
    solstone_core_cli_copy::strings(
        "journal.cli.setup.narrate.sol.keeps.journal",
        [("line_break", "\n")],
    )
}

pub const ALL_STEP_NAMES: [StepName; 8] = [
    StepName::Doctor,
    StepName::Journal,
    StepName::InstallModels,
    StepName::SkillsUser,
    StepName::SkillsJournal,
    StepName::Wrapper,
    StepName::Service,
    StepName::Brain,
];

/// Steps whose failure is reported but does not halt the run.
///
/// `InstallModels` belongs here because it runs third of eight, ahead of
/// `Wrapper`, `Service` and `Brain`. Halting there leaves a brand-new owner with
/// no wrappers, no unit and no service — no journal at all — because one
/// *optional* inference asset did not verify. Continuing leaves them a working
/// journal missing one capability, which `journal doctor` reports and
/// `journal install-models` re-runs.
///
/// ⚠ This does not hide the failure: the aggregate below still returns the
/// step's own non-zero exit code and emits `SetupCompleted{status: "failed"}`.
/// Setup reports failure and still finishes building something the owner can use.
const CONTINUE_AFTER_FAILURE: [StepName; 3] = [
    StepName::InstallModels,
    StepName::SkillsUser,
    StepName::SkillsJournal,
];
// Readiness writes a progress line to stderr as each check starts and while it
// hashes a large signed member, so setup bounds doctor by how long it goes
// without output rather than by its total time. Windows doctor reads about
// 1 GB of signed package, most of it the speech model, and its isolated VAD
// helper verifies the package again (bounded by a 60s probe timeout). Fast
// disks finish in seconds; slow or Defender-contended ones have crossed 30s
// while still moving. Keep 90s on Windows so the 60s VAD probe always reports
// its own check failure before setup's silence bound fires.
#[cfg(windows)]
const DOCTOR_SILENCE_SECONDS: u64 = 90;
#[cfg(not(windows))]
const DOCTOR_SILENCE_SECONDS: u64 = 30;
/// Readiness that keeps reporting progress is still stopped after this long.
const DOCTOR_CEILING_SECONDS: u64 = 600;
/// Starts each line doctor's readiness battery writes to stderr to show it is
/// still moving. Setup keeps these lines when it stops a silent doctor and
/// drops them from the details of any other doctor failure.
pub const DOCTOR_PROGRESS_PREFIX: &str = "doctor progress: ";
/// Reserved for a setup run whose only failed step was model installation.
/// The platform installer uses this to give model-specific recovery guidance.
pub const INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE: i32 = 80;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRequest {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub timeout_seconds: Option<u64>,
    /// Stop the child once it has written nothing to stdout or stderr for this
    /// long. `timeout_seconds` still bounds the whole run.
    pub idle_timeout_seconds: Option<u64>,
    /// Added to the child's inherited environment.
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

pub trait CommandRunner {
    fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String>;

    fn run_streaming(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
        self.run(request)
    }
}

/// Service predicates stay independently fakeable while production uses native siblings.
pub trait ServiceOps {
    fn is_installed(
        &mut self,
        runner: &mut dyn CommandRunner,
        journal: &Path,
    ) -> Result<bool, String>;
    fn health_check(
        &mut self,
        runner: &mut dyn CommandRunner,
        journal: &Path,
    ) -> Result<bool, String>;
    fn restart(&mut self, runner: &mut dyn CommandRunner, journal: &Path) -> Result<(), String>;
    fn up(
        &mut self,
        runner: &mut dyn CommandRunner,
        journal: &Path,
    ) -> Result<CommandOutput, String>;
}

pub struct NativeServiceOps {
    solstone_bin: PathBuf,
}

pub(crate) fn solstone_executable(bin_dir: &Path) -> PathBuf {
    bin_dir.join(if cfg!(windows) {
        "solstone.exe"
    } else {
        "solstone"
    })
}

impl NativeServiceOps {
    pub fn new(bin_dir: &Path) -> Self {
        Self {
            solstone_bin: solstone_executable(bin_dir),
        }
    }

    fn run(&self, runner: &mut dyn CommandRunner, args: &[&str]) -> Result<CommandOutput, String> {
        runner.run(&CommandRequest {
            program: self.solstone_bin.clone(),
            args: std::iter::once("journal".to_owned())
                .chain(args.iter().map(|value| (*value).to_owned()))
                .collect(),
            timeout_seconds: None,
            idle_timeout_seconds: None,
            env: Vec::new(),
        })
    }
}

impl ServiceOps for NativeServiceOps {
    fn is_installed(
        &mut self,
        runner: &mut dyn CommandRunner,
        _journal: &Path,
    ) -> Result<bool, String> {
        self.run(runner, &["service", "status"])
            .map(|output| output.exit_code == 0)
    }
    fn health_check(
        &mut self,
        runner: &mut dyn CommandRunner,
        _journal: &Path,
    ) -> Result<bool, String> {
        self.run(runner, &["health"])
            .map(|output| output.exit_code == 0)
    }
    fn restart(&mut self, runner: &mut dyn CommandRunner, _journal: &Path) -> Result<(), String> {
        let output = self.run(runner, &["service", "restart"])?;
        if output.exit_code == 0 {
            Ok(())
        } else {
            Err(solstone_core_cli_copy::display(
                "journal.cli.setup.service.restart.exited",
                [("code", &output.exit_code)],
            ))
        }
    }
    fn up(
        &mut self,
        runner: &mut dyn CommandRunner,
        _journal: &Path,
    ) -> Result<CommandOutput, String> {
        self.run(runner, &["up"])
    }
}

/// What the `journal check` report says about running the bundled local model here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalProviderReadiness {
    /// The host can run the local model and nothing blocks its bootstrap.
    Ready,
    /// The host can run the local model, but another check blocks the bootstrap for now.
    BootstrapBlocked,
    /// The platform or GPU gate refuses the local model, GPU readiness is unknown,
    /// or the Mac memory row is blocked. Setup leaves the thinking provider
    /// unchosen rather than defaulting to local.
    Unavailable,
}

pub trait CheckReportBuilder {
    fn local_provider_readiness(&self, journal: &Path) -> LocalProviderReadiness;
}

pub struct NativeCheckReportBuilder;

impl CheckReportBuilder for NativeCheckReportBuilder {
    fn local_provider_readiness(&self, journal: &Path) -> LocalProviderReadiness {
        local_provider_readiness(&solstone_core_check::build_check_report(
            &gather_host_inputs(journal, env!("CARGO_PKG_VERSION")),
        ))
    }
}

/// Classify a `journal check` report for the local provider.
///
/// A new setup leaves thinking unchosen when the GPU row is blocked or unknown
/// and when the Mac memory row is blocked, and the installer allows an
/// unreadable Mac or Linux memory attempt and warns. Other blocked rows, such as
/// too little free disk, block only the bootstrap.
#[must_use]
pub fn local_provider_readiness(report: &CheckReport) -> LocalProviderReadiness {
    if report.checks.iter().any(|check| {
        (matches!(check.name, "platform" | "gpu")
            && matches!(check.severity, Severity::Blocked | Severity::Unknown))
            || (check.name == "memory" && check.severity == Severity::Blocked)
    }) {
        LocalProviderReadiness::Unavailable
    } else if report.overall == Severity::Blocked {
        LocalProviderReadiness::BootstrapBlocked
    } else {
        LocalProviderReadiness::Ready
    }
}

/// Production subprocess runner. Native setup's callers select sibling commands.
pub struct ProcessCommandRunner;

impl CommandRunner for ProcessCommandRunner {
    fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
        self.run_inner(request, false)
    }

    fn run_streaming(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
        self.run_inner(request, true)
    }
}

impl ProcessCommandRunner {
    fn run_inner(
        &self,
        request: &CommandRequest,
        stream_stderr: bool,
    ) -> Result<CommandOutput, String> {
        // Setup never writes a payload to a child. Leaving stdin inherited
        // stalls the first child that reads it through to EOF (`solstone call`
        // does) whenever the caller holds a non-TTY stdin open.
        let mut command = Command::new(&request.program);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if request
            .env
            .iter()
            .any(|(key, _)| key == solstone_core_local_endpoint::SOCKET_ENV)
        {
            command.env_remove("SOLSTONE_CONVEY_PORT");
        }
        let mut child = command
            .args(&request.args)
            .envs(request.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| error.to_string())?;
        // Drain both pipes while the child runs. A progress-writing child can
        // otherwise block on a full pipe before setup's deadline is checked.
        // Every read also marks the child as still moving.
        let started = Instant::now();
        let last_output = Arc::new(Mutex::new(started));
        let child_stdout = child.stdout.take().expect("piped stdout");
        let child_stderr = child.stderr.take().expect("piped stderr");
        let stdout_reader = {
            let last_output = Arc::clone(&last_output);
            thread::spawn(move || drain(child_stdout, &last_output, None))
        };
        let stderr_reader = {
            let last_output = Arc::clone(&last_output);
            let echo = stream_stderr.then(std::io::stderr);
            thread::spawn(move || drain(child_stderr, &last_output, echo))
        };
        let deadline = request
            .timeout_seconds
            .map(|seconds| started + Duration::from_secs(seconds));
        let silence = request.idle_timeout_seconds.map(Duration::from_secs);
        let timed_out = if deadline.is_some() || silence.is_some() {
            loop {
                if child
                    .try_wait()
                    .map_err(|error| error.to_string())?
                    .is_some()
                {
                    break false;
                }
                let now = Instant::now();
                let quiet = now.saturating_duration_since(
                    *last_output
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner),
                );
                if deadline.is_some_and(|deadline| now >= deadline)
                    || silence.is_some_and(|silence| quiet >= silence)
                {
                    child.kill().map_err(|error| error.to_string())?;
                    break true;
                }
                thread::sleep(Duration::from_millis(10));
            }
        } else {
            false
        };
        let status = child.wait().map_err(|error| error.to_string())?;
        let stdout = stdout_reader
            .join()
            .map_err(|_| "stdout reader panicked".to_owned())??;
        let stderr = stderr_reader
            .join()
            .map_err(|_| "stderr reader panicked".to_owned())??;
        Ok(CommandOutput {
            exit_code: status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            timed_out,
        })
    }
}

/// Read a child's pipe to its end, noting the time of every read.
fn drain(
    mut pipe: impl Read,
    last_output: &Mutex<Instant>,
    mut echo: Option<std::io::Stderr>,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let count = pipe.read(&mut chunk).map_err(|error| error.to_string())?;
        if count == 0 {
            return Ok(bytes);
        }
        *last_output
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Instant::now();
        bytes.extend_from_slice(&chunk[..count]);
        if let Some(echo) = echo.as_mut() {
            let _ = echo.write_all(&chunk[..count]);
        }
    }
}

pub trait ExistingJournalPrompt {
    fn accept_existing_journal(&mut self, path: &Path) -> Result<bool, String>;
}

pub struct NoPrompt;

impl ExistingJournalPrompt for NoPrompt {
    fn accept_existing_journal(&mut self, _path: &Path) -> Result<bool, String> {
        Ok(false)
    }
}

pub struct SetupContext<'a> {
    pub args: &'a SetupArgs,
    pub resolved: &'a ResolvedSetup,
    pub mode: SetupMode,
    pub home_dir: PathBuf,
    pub config_path: PathBuf,
    pub journal_path: PathBuf,
    pub current_dir: PathBuf,
    pub project_root: PathBuf,
    pub install_bin_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub stdin_is_tty: bool,
    pub stdout_is_tty: bool,
    pub now: fn() -> String,
    pub runner: &'a mut dyn CommandRunner,
    pub prompt: &'a mut dyn ExistingJournalPrompt,
    pub events: Option<&'a mut dyn EventSink>,
    pub wrapper_backup_dir: Option<PathBuf>,
    pub service_ops: &'a mut dyn ServiceOps,
    pub already_keeps_journal_probe: fn(&SetupContext<'_>) -> Result<bool, String>,
    pub is_macos: bool,
    pub check_report_builder: &'a dyn CheckReportBuilder,
    /// Holds setup leases until guarded service publication on Unix, or until
    /// complete guards are saved before service child execution on Windows.
    /// Windows also releases and re-acquires the admission around the read-only
    /// `doctor` child because `load_installation_binding` takes an exclusive
    /// provider lock there.
    pub installation_admission: Option<SetupAdmission>,
    /// Guard-drifted artifacts that must be reconciled even after a prior successful step.
    pub identity_guard_repair_steps: Vec<StepName>,
    /// Exact V1 launchers admitted together with a provider-less schema-v1 manifest.
    pub legacy_replacement: bool,
    /// Exit status of `solstone journal service install` when the service step ran it.
    pub service_install_exit: Option<i32>,
}

impl<'a> SetupContext<'a> {
    #[must_use]
    pub fn jsonl(&self) -> bool {
        self.args.jsonl
    }

    fn emit(&mut self, event: EventType, fields: Map<String, Value>) {
        if let Some(sink) = self.events.as_deref_mut() {
            let _ = sink.emit(event, &(self.now)(), fields);
        }
    }

    fn forward_line(&mut self, line: &str) {
        if let Some(sink) = self.events.as_deref_mut() {
            let _ = sink.forward_line(line);
        }
    }

    fn sol_already_keeps_journal(&self) -> bool {
        if !self.is_macos {
            return false;
        }
        match (self.already_keeps_journal_probe)(self) {
            Ok(value) => value,
            Err(error) => {
                eprintln!(
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.warning.launcher.ownership",
                        [("error", &error)]
                    )
                );
                false
            }
        }
    }
}

/// macOS currently implements the app-owned-child signal; native supervisor conflict
/// state has no reusable typed seam yet and deliberately remains a conservative false.
pub fn native_already_keeps_journal_probe(context: &SetupContext<'_>) -> Result<bool, String> {
    let journal = wrapper_paths(&context.home_dir).legacy_journal;
    // solstone-macos still writes the app-owned-child marker at this path.
    // Do not derive it from WrapperPaths; this repo only reads that file.
    let macos_app_owned_sol = context.home_dir.join(".local/bin/sol");
    Ok([macos_app_owned_sol, journal]
        .iter()
        .all(|path| is_live_app_owned_child_launcher(path)))
}

/// A setup diagnostic stays in source English in the manifest. The same
/// result can render its display fields in the invoking app's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupText {
    Diagnostic(String),
    ChildDisplay {
        source: String,
        locale: String,
        display: String,
    },
    Message(&'static str, Vec<(&'static str, String)>),
}

impl SetupText {
    fn message<const N: usize>(id: &'static str, args: [(&'static str, String); N]) -> Self {
        Self::Message(id, Vec::from(args))
    }

    fn render(&self, locale: &str) -> String {
        match self {
            Self::Diagnostic(value) => value.clone(),
            Self::ChildDisplay {
                source,
                locale: requested,
                display,
            } => {
                if locale == requested {
                    display.clone()
                } else {
                    source.clone()
                }
            }
            Self::Message(id, args) => {
                let values: Vec<_> = args
                    .iter()
                    .map(|(name, value)| {
                        (*name, solstone_core_window_catalog::Value::String(value))
                    })
                    .collect();
                solstone_core_window_catalog::render(locale, id, &values)
            }
        }
    }
}

impl From<String> for SetupText {
    fn from(value: String) -> Self {
        Self::Diagnostic(value)
    }
}

impl From<&str> for SetupText {
    fn from(value: &str) -> Self {
        Self::Diagnostic(value.to_owned())
    }
}

impl Serialize for SetupText {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.render(solstone_core_window_catalog::ENGLISH))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StepStatus {
    Ok,
    Skipped,
    Failed,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepError {
    pub code: ErrorCode,
    pub message: SetupText,
    pub details: SetupText,
    pub exit_code: i32,
}

/// Wrapper provisioning warnings intentionally have a smaller payload than failures.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WrapperWarning {
    pub message: SetupText,
    pub fix_hint: SetupText,
}

/// Project skill collision warnings share the same manifest shape as wrapper warnings.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkillsWarning {
    pub message: SetupText,
    pub fix_hint: SetupText,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BrainWarning {
    pub code: ErrorCode,
    pub message: SetupText,
    pub details: SetupText,
    pub exit_code: i32,
    pub fix_hint: SetupText,
}

/// Python stores failure and warning payloads under the same `error` manifest key.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum StepErrorPayload {
    Failure(StepError),
    WrapperWarning(WrapperWarning),
    SkillsWarning(SkillsWarning),
    BrainWarning(BrainWarning),
}

impl StepErrorPayload {
    fn failure_exit_code(&self) -> Option<i32> {
        match self {
            Self::Failure(error) => Some(error.exit_code),
            Self::WrapperWarning(_) => None,
            Self::SkillsWarning(_) => None,
            Self::BrainWarning(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepResult {
    pub name: StepName,
    pub status: StepStatus,
    pub paths: Vec<String>,
    pub started_at: String,
    pub finished_at: String,
    pub error: Option<StepErrorPayload>,
    pub reason: Option<String>,
    /// Owner-facing lines the step's own subprocess already decided to disclose
    /// (e.g. a model-download notice) that a success result would otherwise drop.
    /// Empty for steps with nothing to say; omitted from the manifest when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl StepResult {
    fn new(name: StepName, status: StepStatus, paths: Vec<PathBuf>, now: String) -> Self {
        Self {
            name,
            status,
            paths: paths
                .into_iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
            started_at: now.clone(),
            finished_at: now,
            error: None,
            reason: None,
            notes: Vec::new(),
        }
    }

    fn failed(name: StepName, paths: Vec<PathBuf>, now: String, error: StepError) -> Self {
        let mut result = Self::new(name, StepStatus::Failed, paths, now);
        result.error = Some(StepErrorPayload::Failure(error));
        result
    }

    fn brain_warning(name: StepName, now: String, warning: BrainWarning) -> Self {
        let mut result = Self::new(name, StepStatus::Warning, Vec::new(), now);
        result.error = Some(StepErrorPayload::BrainWarning(warning));
        result.reason = Some(SkipReason::LocalBootstrapDidNotStart.as_str().to_owned());
        result
    }

    fn skills_warning(
        name: StepName,
        paths: Vec<PathBuf>,
        now: String,
        warning: SkillsWarning,
    ) -> Self {
        let mut result = Self::new(name, StepStatus::Warning, paths, now);
        result.error = Some(StepErrorPayload::SkillsWarning(warning));
        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepExecutionError {
    DeadEnd {
        message: String,
        exit_code: i32,
        step_name: Option<StepName>,
        error_code: Option<ErrorCode>,
    },
    Unhandled {
        message: SetupText,
    },
}

type Executor = fn(&mut SetupContext<'_>) -> Result<StepResult, StepExecutionError>;
type PlanRenderer = fn(&SetupContext<'_>) -> String;

#[derive(Clone, Copy)]
pub struct StepSpec {
    pub name: StepName,
    pub executor: Option<Executor>,
    pub plan: PlanRenderer,
}

/// One authoritative setup table: executor and plan body stay paired.
#[must_use]
pub fn step_specs() -> [StepSpec; 8] {
    [
        StepSpec {
            name: StepName::Doctor,
            executor: Some(step_doctor),
            plan: plan_doctor,
        },
        StepSpec {
            name: StepName::Journal,
            executor: Some(step_journal),
            plan: plan_journal,
        },
        StepSpec {
            name: StepName::InstallModels,
            executor: Some(step_install_models),
            plan: plan_install_models,
        },
        StepSpec {
            name: StepName::SkillsUser,
            executor: Some(step_skills_user),
            plan: plan_skills_user,
        },
        StepSpec {
            name: StepName::SkillsJournal,
            executor: Some(step_skills_journal),
            plan: plan_skills_journal,
        },
        StepSpec {
            name: StepName::Wrapper,
            executor: Some(step_wrapper),
            plan: plan_wrapper,
        },
        StepSpec {
            name: StepName::Service,
            executor: Some(step_service),
            plan: plan_service,
        },
        StepSpec {
            name: StepName::Brain,
            executor: Some(step_brain),
            plan: plan_brain,
        },
    ]
}

/// Native executors available in this implementation stage.
#[must_use]
pub fn implemented_step_specs() -> Vec<StepSpec> {
    step_specs()
        .into_iter()
        .filter(|spec| spec.executor.is_some())
        .collect()
}

/// Render the complete explain/dry-run plan without running a step.
#[must_use]
fn plan_value<'a>(resolved: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    resolved.get(key)?.as_object()?.get("value")
}

/// `  <key>: <value> (<source>)`, matching the reference's provenance line.
fn resolved_plan_line(
    resolved: &Map<String, Value>,
    key: &str,
    message_id: &str,
) -> Option<String> {
    let entry = resolved.get(key)?.as_object()?;
    let value = entry.get("value")?;
    let source = entry.get("source")?.as_str()?;
    let rendered = match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Some(solstone_core_cli_copy::display(
        message_id,
        [("indent", &"  "), ("value", &rendered), ("source", &source)],
    ))
}

pub fn render_plan(context: &SetupContext<'_>, dry_run: bool) -> Vec<String> {
    let heading = solstone_core_cli_copy::text(if dry_run {
        "journal.cli.setup.plan.heading.dry.run"
    } else {
        "journal.cli.setup.plan.heading.explain"
    });
    let mut lines = vec![
        heading,
        solstone_core_cli_copy::display(
            "journal.cli.setup.plan.mode",
            [("indent", &"  "), ("mode", &mode_name(context.mode))],
        ),
        solstone_core_cli_copy::display(
            "journal.cli.setup.plan.journal",
            [
                ("indent", &"  "),
                ("path", &context.journal_path.display()),
                ("source", &context.resolved.journal_source),
            ],
        ),
    ];
    // The plan exists to tell an owner what a run would do with the arguments
    // they just gave it, so every resolved value carries its provenance. An
    // owner who passes --port and is shown no port cannot tell whether it took
    // effect. The runtime already honours all of these; only the rendering was
    // short, which is the narrowing that is easiest to miss because nothing
    // fails.
    for (key, message_id) in [
        ("port", "journal.cli.setup.plan.port"),
        ("variant", "journal.cli.setup.plan.variant"),
        (
            "step_timeout_seconds",
            "journal.cli.setup.plan.step.timeout",
        ),
    ] {
        if let Some(line) = resolved_plan_line(&context.resolved.args_resolved, key, message_id) {
            lines.push(line);
        }
    }
    if !context.args.step_timeout_seconds_supplied() {
        lines.push(solstone_core_cli_copy::display(
            "journal.cli.setup.plan.model.download.default",
            [("indent", &"  ")],
        ));
    }
    if let Some(value) =
        plan_value(&context.resolved.args_resolved, "is_source_checkout").and_then(Value::as_bool)
    {
        lines.push(solstone_core_cli_copy::display(
            if value {
                "journal.cli.setup.plan.source.checkout.true"
            } else {
                "journal.cli.setup.plan.source.checkout.false"
            },
            [("indent", &"  ")],
        ));
    }
    for (index, spec) in step_specs().iter().enumerate() {
        lines.push(solstone_core_cli_copy::display(
            "journal.cli.setup.plan.step.header",
            [
                ("index", &(index + 1)),
                ("total", &ALL_STEP_NAMES.len()),
                ("name", &spec.name.as_str()),
            ],
        ));
        lines.push((spec.plan)(context));
    }
    lines
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    pub exit_code: i32,
    pub models_only_failure: bool,
    pub ran_steps: Vec<StepName>,
    pub dead_end: Option<DeadEndOutcome>,
    pub duration_ms: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeadEndOutcome {
    pub message: String,
    pub step_name: Option<StepName>,
    pub error_code: Option<ErrorCode>,
}

pub fn run_setup(context: &mut SetupContext<'_>, steps: &[StepSpec]) -> RunOutcome {
    let setup_started = Instant::now();
    if context.jsonl() {
        context.emit(
            EventType::SetupStarted,
            Map::from_iter([
                ("started_at".into(), json!((context.now)())),
                ("version".into(), json!(env!("CARGO_PKG_VERSION"))),
                ("mode".into(), json!(mode_name(context.mode))),
                (
                    "args_resolved".into(),
                    Value::Object(context.resolved.args_resolved.clone()),
                ),
            ]),
        );
    }
    if context.resolved.should_short_circuit() {
        if context.jsonl() {
            context.emit(
                EventType::SetupCompleted,
                Map::from_iter([
                    ("status".into(), json!("ok")),
                    (
                        "duration_ms".into(),
                        json!(setup_started.elapsed().as_millis()),
                    ),
                ]),
            );
        }
        return RunOutcome {
            exit_code: 0,
            models_only_failure: false,
            ran_steps: Vec::new(),
            dead_end: None,
            duration_ms: setup_started.elapsed().as_millis(),
        };
    }

    let prior: BTreeMap<String, Map<String, Value>> = if context.args.force {
        Default::default()
    } else {
        read_manifest(&context.manifest_path).map_or_else(Default::default, |manifest| {
            prior_steps(&manifest)
                .into_iter()
                .map(|(name, step)| (name, step.clone()))
                .collect()
        })
    };
    narrate_prior_run(context, read_manifest(&context.manifest_path).as_ref());
    let mut manifest = SetupManifest::initial(
        (context.now)(),
        mode_name(context.mode).to_owned(),
        context.resolved.args_resolved.clone(),
    );
    let mut aggregate = Vec::new();
    let mut ran_steps = Vec::new();
    for (offset, spec) in steps.iter().enumerate() {
        let index = offset + 1;
        let step_started = Instant::now();
        let command = command_for_step(context, spec.name);
        if let Some(command) = &command {
            let joined = command.join(" ");
            narrate(
                context,
                &solstone_core_cli_copy::display(
                    "journal.cli.setup.narrate.step.running.command",
                    [
                        ("index", &index),
                        ("total", &ALL_STEP_NAMES.len()),
                        ("name", &spec.name.as_str()),
                        ("command", &joined),
                    ],
                ),
            );
        } else {
            narrate(
                context,
                &solstone_core_cli_copy::display(
                    "journal.cli.setup.narrate.step.running",
                    [
                        ("index", &index),
                        ("total", &ALL_STEP_NAMES.len()),
                        ("name", &spec.name.as_str()),
                    ],
                ),
            );
        }
        let mut started_fields = Map::from_iter([
            ("step".into(), json!(spec.name.as_str())),
            ("index".into(), json!(index)),
            ("total".into(), json!(ALL_STEP_NAMES.len())),
        ]);
        if let Some(command) = command {
            started_fields.insert("command".into(), json!(command));
        }
        context.emit(EventType::StepStarted, started_fields);
        let result = if let Some(prior_step) = prior.get(spec.name.as_str()) {
            if can_skip(Some(prior_step))
                && !context.identity_guard_repair_steps.contains(&spec.name)
            {
                let paths = prior_step
                    .get("paths")
                    .and_then(Value::as_array)
                    .map_or_else(Vec::new, |paths| {
                        paths
                            .iter()
                            .filter_map(Value::as_str)
                            .map(PathBuf::from)
                            .collect()
                    });
                if spec.name == StepName::Service {
                    match resume_service(context, paths.clone()) {
                        Ok(Some(result)) => result,
                        Ok(None) => match spec
                            .executor
                            .expect("only implemented steps are runnable")(
                            context
                        ) {
                            Ok(result) => result,
                            Err(StepExecutionError::DeadEnd {
                                message,
                                exit_code,
                                step_name,
                                error_code,
                            }) => {
                                return dead_end_outcome(
                                    exit_code,
                                    ran_steps,
                                    message,
                                    step_name,
                                    error_code,
                                    setup_started,
                                );
                            }
                            Err(StepExecutionError::Unhandled { message }) => StepResult::failed(
                                spec.name,
                                Vec::new(),
                                (context.now)(),
                                StepError {
                                    code: ErrorCode::SetupUnhandledException,
                                    message,
                                    details: SetupText::Diagnostic(String::new()),
                                    exit_code: 1,
                                },
                            ),
                        },
                        Err(StepExecutionError::Unhandled { message }) => StepResult::failed(
                            spec.name,
                            Vec::new(),
                            (context.now)(),
                            StepError {
                                code: ErrorCode::SetupUnhandledException,
                                message,
                                details: SetupText::Diagnostic(String::new()),
                                exit_code: 1,
                            },
                        ),
                        Err(StepExecutionError::DeadEnd {
                            message,
                            exit_code,
                            step_name,
                            error_code,
                        }) => {
                            return dead_end_outcome(
                                exit_code,
                                ran_steps,
                                message,
                                step_name,
                                error_code,
                                setup_started,
                            );
                        }
                    }
                } else {
                    let mut skipped =
                        StepResult::new(spec.name, StepStatus::Skipped, paths, (context.now)());
                    skipped.reason = Some(SkipReason::PriorRunOk.as_str().to_owned());
                    skipped
                }
            } else {
                match spec.executor.expect("only implemented steps are runnable")(context) {
                    Ok(result) => result,
                    Err(StepExecutionError::DeadEnd {
                        message,
                        exit_code,
                        step_name,
                        error_code,
                    }) => {
                        return dead_end_outcome(
                            exit_code,
                            ran_steps,
                            message,
                            step_name,
                            error_code,
                            setup_started,
                        );
                    }
                    Err(StepExecutionError::Unhandled { message }) => StepResult::failed(
                        spec.name,
                        Vec::new(),
                        (context.now)(),
                        StepError {
                            code: ErrorCode::SetupUnhandledException,
                            message,
                            details: SetupText::Diagnostic(String::new()),
                            exit_code: 1,
                        },
                    ),
                }
            }
        } else {
            match spec.executor.expect("only implemented steps are runnable")(context) {
                Ok(result) => result,
                Err(StepExecutionError::DeadEnd {
                    message,
                    exit_code,
                    step_name,
                    error_code,
                }) => {
                    return dead_end_outcome(
                        exit_code,
                        ran_steps,
                        message,
                        step_name,
                        error_code,
                        setup_started,
                    );
                }
                Err(StepExecutionError::Unhandled { message }) => StepResult::failed(
                    spec.name,
                    Vec::new(),
                    (context.now)(),
                    StepError {
                        code: ErrorCode::SetupUnhandledException,
                        message,
                        details: SetupText::Diagnostic(String::new()),
                        exit_code: 1,
                    },
                ),
            }
        };
        ran_steps.push(spec.name);
        manifest
            .steps
            .push(serde_json::to_value(&result).expect("step result is serializable"));
        write_manifest(&context.manifest_path, &manifest);
        emit_step_result(context, &result, step_started.elapsed().as_millis());
        narrate_step_result(context, index, &result);
        if result.status == StepStatus::Failed {
            if CONTINUE_AFTER_FAILURE.contains(&result.name) {
                aggregate.push(result);
                continue;
            }
            let exit_code = result
                .error
                .as_ref()
                .and_then(StepErrorPayload::failure_exit_code)
                .unwrap_or(1);
            context.emit(
                EventType::SetupCompleted,
                Map::from_iter([
                    ("status".into(), json!("failed")),
                    ("failed_step".into(), json!(result.name.as_str())),
                    (
                        "duration_ms".into(),
                        json!(setup_started.elapsed().as_millis()),
                    ),
                ]),
            );
            return RunOutcome {
                exit_code,
                models_only_failure: false,
                ran_steps,
                dead_end: None,
                duration_ms: setup_started.elapsed().as_millis(),
            };
        }
    }
    let after_logout = after_logout_line(context);
    if let Some(first) = aggregate.first() {
        if let Some(line) = &after_logout {
            narrate(context, line);
        }
        let models_only = aggregate.len() == 1 && first.name == StepName::InstallModels;
        let exit_code = if models_only {
            narrate_error(context, &model_recovery_message(context));
            INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE
        } else {
            aggregate
                .iter()
                .filter_map(|result| {
                    result
                        .error
                        .as_ref()
                        .and_then(StepErrorPayload::failure_exit_code)
                })
                .max()
                .unwrap_or(1)
        };
        context.emit(
            EventType::SetupCompleted,
            Map::from_iter([
                ("status".into(), json!("failed")),
                ("failed_step".into(), json!(first.name.as_str())),
                (
                    "duration_ms".into(),
                    json!(setup_started.elapsed().as_millis()),
                ),
            ]),
        );
        return RunOutcome {
            exit_code,
            models_only_failure: models_only,
            ran_steps,
            dead_end: None,
            duration_ms: setup_started.elapsed().as_millis(),
        };
    }
    manifest.completed_at = Some((context.now)());
    write_manifest(&context.manifest_path, &manifest);
    context.emit(
        EventType::SetupCompleted,
        Map::from_iter([
            ("status".into(), json!("ok")),
            (
                "duration_ms".into(),
                json!(setup_started.elapsed().as_millis()),
            ),
        ]),
    );
    narrate_success(context, &manifest, after_logout.as_deref());
    RunOutcome {
        exit_code: 0,
        models_only_failure: false,
        ran_steps,
        dead_end: None,
        duration_ms: setup_started.elapsed().as_millis(),
    }
}

fn dead_end_outcome(
    exit_code: i32,
    ran_steps: Vec<StepName>,
    message: String,
    step_name: Option<StepName>,
    error_code: Option<ErrorCode>,
    setup_started: Instant,
) -> RunOutcome {
    RunOutcome {
        exit_code,
        models_only_failure: false,
        ran_steps,
        dead_end: Some(DeadEndOutcome {
            message,
            step_name,
            error_code,
        }),
        duration_ms: setup_started.elapsed().as_millis(),
    }
}

fn narrate(context: &SetupContext<'_>, line: &str) {
    if !context.jsonl() {
        println!("{line}");
    }
}

fn narrate_error(context: &SetupContext<'_>, line: &str) {
    if !context.jsonl() {
        eprintln!("{line}");
    }
}

fn recovery_journal_command(context: &SetupContext<'_>) -> String {
    let path = solstone_executable(&context.install_bin_dir);
    if cfg!(windows) {
        return format!(
            "& '{}' journal",
            path.display().to_string().replace('\'', "''")
        );
    }
    // The wrapper is installed after install_models and may not exist when
    // the owner interrupts a slow download. The binary running setup exists.
    format!(
        "'{}' journal",
        path.display().to_string().replace('\'', "'\\''")
    )
}

fn model_recovery_message(context: &SetupContext<'_>) -> String {
    let journal = recovery_journal_command(context);
    // A bootstrap owns its pending receipt and tells the owner which
    // installer command finishes the transaction. Direct setup can finish
    // with setup itself.
    let id = if context.args.installer_transaction {
        "journal.cli.setup.narrate.model.recovery.installer"
    } else {
        "journal.cli.setup.narrate.model.recovery.direct"
    };
    solstone_core_cli_copy::display(
        id,
        [("journal", &journal), ("variant", &context.args.variant)],
    )
}

fn narrate_prior_run(context: &SetupContext<'_>, previous: Option<&SetupManifest>) {
    let Some(previous) = previous else {
        return;
    };
    if previous.completed_at.is_some() {
        let completed_at = previous.completed_at.as_deref().unwrap_or_default();
        let id = if context.args.force {
            "journal.cli.setup.narrate.prior.clean.force"
        } else {
            "journal.cli.setup.narrate.prior.clean.verify"
        };
        narrate(
            context,
            &solstone_core_cli_copy::display(id, [("completed_at", &completed_at)]),
        );
        if !context.args.force {
            narrate(
                context,
                &solstone_core_cli_copy::text("journal.cli.setup.narrate.prior.force.hint"),
            );
        }
        return;
    }
    let failed = previous
        .steps
        .iter()
        .filter_map(Value::as_object)
        .filter(|step| step.get("status").and_then(Value::as_str) == Some("failed"))
        .filter_map(|step| step.get("name").and_then(Value::as_str))
        .collect::<Vec<_>>();
    if failed.is_empty() {
        return;
    }
    narrate(
        context,
        &solstone_core_cli_copy::display(
            "journal.cli.setup.narrate.prior.incomplete.header",
            [("started_at", &previous.started_at)],
        ),
    );
    for name in failed {
        narrate(
            context,
            &solstone_core_cli_copy::display(
                "journal.cli.setup.narrate.prior.incomplete.item",
                [("indent", &"  "), ("name", &name)],
            ),
        );
    }
    narrate(
        context,
        &solstone_core_cli_copy::text("journal.cli.setup.narrate.prior.incomplete.hint"),
    );
}

fn skills_warning_narration_lines(result: &StepResult, locale: &str) -> Vec<String> {
    if result.status != StepStatus::Warning {
        return Vec::new();
    }
    let Some(StepErrorPayload::SkillsWarning(warning)) = result.error.as_ref() else {
        return Vec::new();
    };
    let message = warning.message.render(locale);
    let fix_hint = warning.fix_hint.render(locale);
    let mut lines = vec![solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.setup.narrate.step.warning",
        [("name", &result.name.as_str()), ("message", &message)],
    )];
    if !fix_hint.is_empty() {
        lines.push(fix_hint);
    }
    lines
}

fn narrate_step_result(context: &SetupContext<'_>, index: usize, result: &StepResult) {
    if result.status == StepStatus::Skipped {
        let reason = result.reason.as_deref().unwrap_or("skipped");
        narrate(
            context,
            &solstone_core_cli_copy::display(
                "journal.cli.setup.narrate.step.skipped",
                [
                    ("index", &index),
                    ("total", &ALL_STEP_NAMES.len()),
                    ("name", &result.name.as_str()),
                    ("reason", &reason),
                ],
            ),
        );
    } else if result.status == StepStatus::Failed {
        let message = match result.error.as_ref() {
            Some(StepErrorPayload::Failure(error)) => error.message.render(cli_locale()),
            _ => text(cli_locale(), "journal.setup.step.failed"),
        };
        narrate_error(
            context,
            &solstone_core_cli_copy::display(
                "journal.cli.setup.narrate.step.failed",
                [("name", &result.name.as_str()), ("message", &message)],
            ),
        );
    } else if result.status == StepStatus::Warning {
        for line in skills_warning_narration_lines(result, cli_locale()) {
            narrate(context, &line);
        }
        for note in &result.notes {
            narrate(context, note);
        }
    } else {
        for note in &result.notes {
            narrate(context, note);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SetupClose {
    SkipService,
    FinishSetup,
    OpenJournal,
    HeldByInstaller,
}

fn determine_setup_close(
    skip_service: bool,
    installer_owns_handoff: bool,
    complete: bool,
) -> SetupClose {
    if skip_service {
        SetupClose::SkipService
    } else if installer_owns_handoff {
        SetupClose::HeldByInstaller
    } else if complete {
        SetupClose::OpenJournal
    } else {
        SetupClose::FinishSetup
    }
}

fn filter_existing_artifacts(paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| Path::new(path).exists())
        .cloned()
        .collect()
}

/// What to tell an owner whose journal service stops when they log out.
fn after_logout_line(context: &mut SetupContext<'_>) -> Option<String> {
    #[cfg(target_os = "linux")]
    if !context.jsonl()
        && !context.args.skip_service
        && !context.args.unattended_update
        && crate::after_logout::setup_stops_after_logout(&context.home_dir, context.runner)
    {
        return Some(crate::after_logout::stops_after_logout_line());
    }
    #[cfg(not(target_os = "linux"))]
    let _ = context;
    None
}

fn narrate_success(
    context: &SetupContext<'_>,
    manifest: &SetupManifest,
    after_logout: Option<&str>,
) {
    if context.jsonl() {
        return;
    }
    let complete = match read_journal_config(&context.journal_path) {
        Ok(read) => read.config.as_ref().is_some_and(journal_is_created),
        Err(err) => {
            narrate_error(context, &err.to_string());
            false
        }
    };
    println!();
    if complete {
        println!(
            "{}",
            solstone_core_cli_copy::text("journal.cli.setup.narrate.complete.set.up")
        );
    } else {
        println!(
            "{}",
            solstone_core_cli_copy::text("journal.cli.setup.narrate.complete.installed")
        );
    }
    println!();
    let skipped_prior = manifest
        .steps
        .iter()
        .filter_map(Value::as_object)
        .filter(|step| step.get("reason").and_then(Value::as_str) == Some("prior_run_ok"))
        .count();
    let skipped_other = manifest
        .steps
        .iter()
        .filter_map(Value::as_object)
        .filter(|step| {
            step.get("status").and_then(Value::as_str) == Some("skipped")
                && step.get("reason").and_then(Value::as_str) != Some("prior_run_ok")
        })
        .count();
    let ran = ALL_STEP_NAMES
        .len()
        .saturating_sub(skipped_prior + skipped_other);
    println!(
        "{}",
        solstone_core_cli_copy::display(
            "journal.cli.setup.narrate.complete.counts",
            [
                ("skipped", &skipped_prior),
                ("total", &ALL_STEP_NAMES.len()),
                ("ran", &ran),
            ]
        )
    );
    println!();
    println!(
        "{}",
        solstone_core_cli_copy::text("journal.cli.setup.narrate.artifacts.header")
    );
    let mut paths = Vec::new();
    for step in &manifest.steps {
        if let Some(items) = step.get("paths").and_then(Value::as_array) {
            for path in items.iter().filter_map(Value::as_str) {
                if !paths.iter().any(|seen: &String| seen == path) {
                    paths.push(path.to_owned());
                }
            }
        }
    }
    let manifest_path = context.manifest_path.to_string_lossy().into_owned();
    if !paths.contains(&manifest_path) {
        paths.push(manifest_path);
    }
    let existing_paths = filter_existing_artifacts(&paths);
    if existing_paths.is_empty() {
        println!(
            "{}",
            solstone_core_cli_copy::display(
                "journal.cli.setup.narrate.artifacts.none",
                [("indent", &"  ")]
            )
        );
    } else {
        for path in existing_paths {
            println!("  {path}");
        }
    }
    if let Some(line) = after_logout {
        println!();
        println!("{line}");
    }
    // Last, because it is what an owner does next: the rest of setup, pairing a phone included,
    // happens in the browser, and nothing here said where.
    let installer_owns_handoff =
        std::env::var("SOLSTONE_INSTALLER_NO_HANDOFF").as_deref() == Ok("1");
    let close = determine_setup_close(context.args.skip_service, installer_owns_handoff, complete);
    let url = journal_url(&context.journal_path, effective_port(context));
    // macOS and Linux open the journal with a one-time link from the command
    // that mints it; the bare address only works while local access is open.
    let unix = cfg!(any(target_os = "linux", target_os = "macos"));
    match close {
        SetupClose::SkipService => {
            println!();
            if unix {
                println!(
                    "{}",
                    solstone_core_cli_copy::text(
                        "journal.cli.setup.narrate.close.skip.service.unix"
                    )
                );
            } else {
                println!(
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.narrate.close.skip.service.url",
                        [("url", &url)]
                    )
                );
            }
        }
        SetupClose::HeldByInstaller => {}
        SetupClose::OpenJournal => {
            println!();
            if unix {
                println!(
                    "{}",
                    solstone_core_cli_copy::text("journal.cli.setup.narrate.close.open.unix")
                );
            } else {
                println!(
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.narrate.close.open.url",
                        [("url", &url)]
                    )
                );
            }
        }
        SetupClose::FinishSetup => {
            println!();
            if unix {
                println!(
                    "{}",
                    solstone_core_cli_copy::text("journal.cli.setup.narrate.close.finish.unix")
                );
            } else {
                println!(
                    "{}",
                    solstone_core_cli_copy::display(
                        "journal.cli.setup.narrate.close.finish.url",
                        [("url", &url)]
                    )
                );
            }
        }
    }
}

/// The port a service install should publish when `--port` was omitted.
///
/// Reads the unit `service_artifact_path` returns. An absent or unreadable
/// unit uses 5015. This does not mark the flag as supplied.
pub(crate) fn installed_service_port(home: &Path) -> u16 {
    const DEFAULT_PORT: u16 = 5015;
    let Ok(Some(path)) = service_artifact_path(home) else {
        return DEFAULT_PORT;
    };
    read_installed_service_port(&path).unwrap_or(DEFAULT_PORT)
}

fn read_installed_service_port(path: &Path) -> Option<u16> {
    #[cfg(target_os = "linux")]
    {
        let text = fs::read_to_string(path).ok()?;
        solstone_core_service_unit::systemd_unit_port(&text)?
            .parse()
            .ok()
    }
    #[cfg(target_os = "macos")]
    {
        let bytes = fs::read(path).ok()?;
        solstone_core_service_unit::launchd_plist_port(&bytes)?
            .parse()
            .ok()
    }
    #[cfg(windows)]
    {
        let bytes = fs::read(path).ok()?;
        let xml = solstone_core_service_unit::decode_windows_task_xml(&bytes).ok()?;
        let definition = solstone_core_service_unit::parse_windows_task_xml(&xml).ok()?;
        Some(definition.action.port)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = path;
        None
    }
}

fn effective_port(context: &SetupContext<'_>) -> u16 {
    if context.args.port_supplied() {
        context.args.port
    } else {
        installed_service_port(&context.home_dir)
    }
}

/// The port the running journal published, else the one setup resolved.
fn journal_url(journal: &Path, configured_port: u16) -> String {
    let published = fs::read_to_string(journal.join("health/convey.port"))
        .ok()
        .and_then(|text| text.trim().parse::<u16>().ok())
        .filter(|port| *port != 0);
    format!("http://localhost:{}", published.unwrap_or(configured_port))
}

fn append_initial_start_at_sign_in(
    args: &mut Vec<String>,
    initial_start_at_sign_in: Option<crate::args::InitialStartAtSignIn>,
) {
    if let Some(choice) = initial_start_at_sign_in {
        args.push("--initial-start-at-sign-in".to_owned());
        args.push(choice.as_str().to_owned());
    }
}

fn command_for_step(context: &SetupContext<'_>, name: StepName) -> Option<Vec<String>> {
    let journal = |args: Vec<String>| {
        [
            solstone_executable(&context.install_bin_dir)
                .to_string_lossy()
                .into_owned(),
            "journal".into(),
        ]
        .into_iter()
        .chain(args)
        .collect::<Vec<_>>()
    };
    let sol = |args: Vec<String>| {
        std::iter::once(
            solstone_executable(&context.install_bin_dir)
                .to_string_lossy()
                .into_owned(),
        )
        .chain(args)
        .collect::<Vec<_>>()
    };
    match name {
        StepName::Doctor => Some(journal(vec![
            "doctor".into(),
            "--readiness".into(),
            if context.jsonl() { "--jsonl" } else { "--json" }.into(),
            "--port".into(),
            effective_port(context).to_string(),
        ])),
        StepName::InstallModels => Some(journal(vec![
            "install-models".into(),
            "--variant".into(),
            context.args.variant.clone(),
        ])),
        StepName::SkillsUser => Some(sol(vec![
            "skills".into(),
            "install".into(),
            "--agent".into(),
            "all".into(),
        ])),
        StepName::SkillsJournal => Some(sol(vec![
            "skills".into(),
            "install".into(),
            "--project".into(),
            context.journal_path.to_string_lossy().into_owned(),
            "--agent".into(),
            "all".into(),
        ])),
        StepName::Service if !context.sol_already_keeps_journal() || context.args.skip_service => {
            let mut args = vec!["service".into(), "install".into()];
            if context.args.port_supplied() {
                args.push("--port".into());
                args.push(context.args.port.to_string());
            }
            append_initial_start_at_sign_in(&mut args, context.args.initial_start_at_sign_in);
            Some(journal(args))
        }
        StepName::Brain => Some(sol(vec![
            "call".into(),
            "thinking".into(),
            "local".into(),
            "bootstrap".into(),
        ])),
        StepName::Journal | StepName::Wrapper | StepName::Service => None,
    }
}

fn emit_step_result(context: &mut SetupContext<'_>, result: &StepResult, duration_ms: u128) {
    emit_step_result_for_locale(context, result, duration_ms, cli_locale());
}

fn emit_step_result_for_locale(
    context: &mut SetupContext<'_>,
    result: &StepResult,
    duration_ms: u128,
    locale: &str,
) {
    let outcome = if result.status == StepStatus::Skipped {
        "skipped"
    } else {
        "ok"
    };
    match result.status {
        StepStatus::Failed => {
            let error = result.error.as_ref().expect("failed result has an error");
            let mut fields = serde_json::to_value(error).expect("error serializable");
            if let StepErrorPayload::Failure(failure) = error {
                fields["message"] = json!(failure.message.render(locale));
                fields["details"] = json!(failure.details.render(locale));
            }
            context.emit(
                EventType::StepFailed,
                Map::from_iter([
                    ("step".into(), json!(result.name.as_str())),
                    ("duration_ms".into(), json!(duration_ms)),
                    ("error".into(), fields),
                ]),
            );
        }
        _ => {
            let mut fields = Map::from_iter([
                ("step".into(), json!(result.name.as_str())),
                ("outcome".into(), json!(outcome)),
                ("duration_ms".into(), json!(duration_ms)),
            ]);
            if let Some(reason) = &result.reason {
                fields.insert("reason".into(), json!(reason));
            }
            context.emit(EventType::StepCompleted, fields);
            if result.status == StepStatus::Warning {
                let (text, fix_hint) = match result.error.as_ref() {
                    Some(StepErrorPayload::WrapperWarning(warning)) => (
                        warning.message.render(locale),
                        warning.fix_hint.render(locale),
                    ),
                    Some(StepErrorPayload::SkillsWarning(warning)) => (
                        warning.message.render(locale),
                        warning.fix_hint.render(locale),
                    ),
                    Some(StepErrorPayload::BrainWarning(warning)) => (
                        warning.message.render(locale),
                        warning.fix_hint.render(locale),
                    ),
                    _ => (text(locale, "journal.setup.step.warning"), String::new()),
                };
                context.emit(
                    EventType::StepWarning,
                    Map::from_iter([
                        ("step".into(), json!(result.name.as_str())),
                        (
                            "text".into(),
                            json!(text.chars().take(512).collect::<String>()),
                        ),
                        ("fix_hint".into(), json!(fix_hint)),
                    ]),
                );
            }
        }
    }
}

#[cfg(windows)]
fn reacquire_doctor_admission(
    context: &SetupContext<'_>,
    expected: &solstone_core_installation_identity::InstallationBinding,
) -> Result<SetupAdmission, StepExecutionError> {
    use solstone_core_installation_identity::{
        IdentityError, LegacyManifestEvidence, OwnerBase, SetupAdmissionRequest,
        admit_journal_relocation,
    };

    let owner =
        OwnerBase::at_home(context.home_dir.clone(), expected.platform).map_err(|error| {
            StepExecutionError::Unhandled {
                message: SetupText::Diagnostic(format!(
                    "could not resolve installation identity store after readiness checks: {error}"
                )),
            }
        })?;
    let artifacts = crate::identity_evidence::gather_setup_artifact_evidence(
        &context.home_dir,
        &expected.namespace,
        true,
    )
    .artifacts()
    .clone();
    let validate_wrapper = !context.args.skip_wrapper;
    let reacquired = admit_journal_relocation(
        SetupAdmissionRequest {
            owner,
            root_token: expected.root_token.clone(),
            journal_token: expected.journal_token.clone(),
            journal_is_explicit: false,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts,
        },
        &|token| {
            crate::refuse_journal_in_program_folder(
                &token.to_path_buf(),
                &context.install_bin_dir,
            )?;
            if validate_wrapper {
                crate::validate_effective_wrapper_journal(token)?;
            }
            Ok(())
        },
    )
    .map_err(|error| {
        let message = match error {
            IdentityError::AdmissionRefused(reason) if reason.contains("changing") => {
                "installation identity is no longer adopted after readiness checks; re-run setup"
                    .to_owned()
            }
            other => format!(
                "could not re-acquire installation identity after readiness checks: {other}"
            ),
        };
        StepExecutionError::Unhandled {
            message: SetupText::Diagnostic(message),
        }
    })?;
    if reacquired.binding() != expected {
        return Err(StepExecutionError::Unhandled {
            message: SetupText::Diagnostic(
                "installation identity binding changed while readiness checks ran; re-run setup"
                    .to_owned(),
            ),
        });
    }
    Ok(reacquired)
}

fn step_doctor(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    // Windows `load_installation_binding` acquires the same exclusive provider
    // locks that `SetupAdmission` holds. When `doctor --readiness` probes a
    // running target journal over Callosum, holding the admission here
    // deadlocks the child until its 90 s silence timeout fires. Release across
    // the read-only child and verify the exact same binding before any
    // mutating step runs.
    #[cfg(windows)]
    let saved_binding = context
        .installation_admission
        .take()
        .map(|admission| admission.binding().clone());
    let outcome = run_doctor_step(context);
    #[cfg(windows)]
    if let (Some(expected), Ok(result)) = (saved_binding, &outcome)
        && result.status != StepStatus::Failed
    {
        context.installation_admission = Some(reacquire_doctor_admission(context, &expected)?);
    }
    outcome
}

fn run_doctor_step(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    let request = CommandRequest {
        program: solstone_executable(&context.install_bin_dir),
        args: vec![
            "journal".into(),
            "doctor".into(),
            "--readiness".into(),
            if context.jsonl() {
                "--jsonl".into()
            } else {
                "--json".into()
            },
            "--port".into(),
            effective_port(context).to_string(),
        ],
        timeout_seconds: Some(DOCTOR_CEILING_SECONDS),
        idle_timeout_seconds: Some(DOCTOR_SILENCE_SECONDS),
        // Doctor runs before the journal step records where the journal lives,
        // so it is told which journal this setup is for rather than reading
        // the old pointer or the default folder.
        env: vec![(
            "SOLSTONE_JOURNAL".into(),
            context.journal_path.to_string_lossy().into_owned(),
        )],
    };
    let started = Instant::now();
    let mut output =
        context
            .runner
            .run(&request)
            .map_err(|error| StepExecutionError::Unhandled {
                message: error.into(),
            })?;
    let now = (context.now)();
    if output.timed_out {
        let message = if started.elapsed() >= Duration::from_secs(DOCTOR_CEILING_SECONDS) {
            SetupText::message(
                "journal.setup.doctor.timeout",
                [("seconds", DOCTOR_CEILING_SECONDS.to_string())],
            )
        } else {
            SetupText::message(
                "journal.setup.doctor.silent",
                [("seconds", DOCTOR_SILENCE_SECONDS.to_string())],
            )
        };
        // The progress lines name the check, and any file, doctor stopped in.
        return Ok(StepResult::failed(
            StepName::Doctor,
            Vec::new(),
            now,
            StepError {
                code: ErrorCode::DoctorTimeout,
                message,
                details: tail(&output.stderr).into(),
                exit_code: 1,
            },
        ));
    }
    // A failure with a report explains itself; progress lines would bury it.
    // Without one, they name the check doctor stopped in.
    if !output.stdout.trim().is_empty() && output.stderr.contains(DOCTOR_PROGRESS_PREFIX) {
        output.stderr = output
            .stderr
            .lines()
            .filter(|line| !line.starts_with(DOCTOR_PROGRESS_PREFIX))
            .flat_map(|line| [line, "\n"])
            .collect();
    }
    if context.jsonl() {
        let mut completed = None;
        let mut advisories = Vec::new();
        let mut failed_checks = Vec::new();
        for line in output.stdout.lines() {
            let stripped = line.trim();
            if stripped.is_empty() {
                continue;
            }
            let Ok(value) = serde_json::from_str::<Value>(stripped) else {
                emit_doctor_warning(context, stripped, "");
                continue;
            };
            let Some(event) = value.get("event").and_then(Value::as_str) else {
                emit_doctor_warning(context, stripped, "");
                continue;
            };
            if !matches!(
                event,
                "doctor.started" | "check.completed" | "doctor.completed"
            ) {
                emit_doctor_warning(context, stripped, "");
                continue;
            }
            context.forward_line(line);
            if event == "doctor.completed" {
                completed = Some(value);
            } else if event == "check.completed" {
                let severity = value.get("severity").and_then(Value::as_str);
                let status = value.get("status").and_then(Value::as_str);
                let exec_error = execution_error_text(value.get("execution_error"));
                if exec_error.is_some()
                    || (severity != Some("advisory") && status == Some("failed"))
                {
                    let name = value
                        .get("name")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("");
                    let detail = value
                        .get("detail")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .or_else(|| exec_error.filter(|s| !s.is_empty()))
                        .unwrap_or_default();
                    let fix_hint = value
                        .get("fix")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("");
                    failed_checks.push((name.to_owned(), detail, fix_hint.to_owned()));
                } else if severity == Some("advisory")
                    && matches!(status, Some("warning" | "failed"))
                {
                    let text = value
                        .get("detail")
                        .and_then(Value::as_str)
                        .or_else(|| value.get("name").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_owned();
                    let fix_hint = value
                        .get("fix")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    advisories.push((text, fix_hint));
                }
            }
        }
        let Some(completed) = completed else {
            return Ok(StepResult::failed(
                StepName::Doctor,
                Vec::new(),
                now,
                StepError {
                    code: ErrorCode::DoctorJsonlIncomplete,
                    message: SetupText::message("journal.setup.doctor.incomplete", []),
                    details: tail(&output.stderr).into(),
                    exit_code: output.exit_code.max(1),
                },
            ));
        };
        if completed.get("status").and_then(Value::as_str) == Some("failed") {
            let details = format_failed_doctor_checks(&failed_checks, &output.stderr);
            return Ok(StepResult::failed(
                StepName::Doctor,
                Vec::new(),
                now,
                StepError {
                    code: ErrorCode::DoctorFailed,
                    message: SetupText::message("journal.setup.doctor.failed.status", []),
                    details: details.into(),
                    exit_code: output.exit_code.max(1),
                },
            ));
        }
        for (text, fix_hint) in advisories {
            emit_doctor_warning(context, &text, &fix_hint);
        }
        return Ok(StepResult::new(
            StepName::Doctor,
            StepStatus::Ok,
            Vec::new(),
            now,
        ));
    }
    if output.exit_code != 0 {
        return Ok(StepResult::failed(
            StepName::Doctor,
            Vec::new(),
            now,
            StepError {
                code: ErrorCode::DoctorFailed,
                message: SetupText::message("journal.setup.doctor.blocked", []),
                details: tail(&non_empty_output(&output)).into(),
                exit_code: output.exit_code,
            },
        ));
    }
    if serde_json::from_str::<Value>(&output.stdout).is_err() {
        return Ok(StepResult::failed(
            StepName::Doctor,
            Vec::new(),
            now,
            StepError {
                code: ErrorCode::DoctorJsonlIncomplete,
                message: SetupText::message("journal.setup.doctor.unreadable", []),
                details: tail(&output.stdout).into(),
                exit_code: 1,
            },
        ));
    }
    Ok(StepResult::new(
        StepName::Doctor,
        StepStatus::Ok,
        Vec::new(),
        now,
    ))
}

fn execution_error_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Null => None,
        Value::Object(obj) => {
            let text = obj
                .get("message")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    obj.get("type")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or("");
            Some(text.to_owned())
        }
        Value::String(text) => {
            let trimmed = text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        }
        other => Some(other.to_string()),
    }
}

fn format_failed_doctor_checks(failed: &[(String, String, String)], stderr: &str) -> String {
    let mut entries = Vec::new();
    for (name, detail, fix) in failed {
        let mut entry = match (name.is_empty(), detail.is_empty()) {
            (false, false) => format!("{name}: {detail}"),
            (false, true) => name.clone(),
            (true, false) => detail.clone(),
            (true, true) => continue,
        };
        if !fix.is_empty() {
            entry.push_str(&format!(" ({fix})"));
        }
        entries.push(entry);
    }
    let summary = entries.join("; ");
    let stderr_trimmed = stderr.trim();
    match (summary.is_empty(), stderr_trimmed.is_empty()) {
        (true, true) => String::new(),
        (false, true) => head_within(&summary, DETAILS_LIMIT).to_owned(),
        (true, false) => tail_within(stderr_trimmed, DETAILS_LIMIT).to_owned(),
        (false, false) => {
            let summary_bounded = head_within(&summary, DETAILS_LIMIT);
            let remaining = DETAILS_LIMIT.saturating_sub(summary_bounded.len() + 1);
            if remaining == 0 {
                summary_bounded.to_owned()
            } else {
                let stderr_tail = tail_within(stderr_trimmed, remaining);
                if stderr_tail.is_empty() {
                    summary_bounded.to_owned()
                } else {
                    format!("{summary_bounded}\n{stderr_tail}")
                }
            }
        }
    }
}

fn emit_doctor_warning(context: &mut SetupContext<'_>, text: &str, fix_hint: &str) {
    context.emit(
        EventType::StepWarning,
        Map::from_iter([
            ("step".into(), json!(StepName::Doctor.as_str())),
            (
                "text".into(),
                json!(text.chars().take(512).collect::<String>()),
            ),
            ("fix_hint".into(), json!(fix_hint)),
        ]),
    );
}

fn remove_retired_support_state(journal: &Path) -> Result<(), std::io::Error> {
    let portal = journal.join("apps/support/portal");
    let metadata = match fs::symlink_metadata(&portal) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_dir() {
        fs::remove_dir_all(portal)
    } else {
        fs::remove_file(portal)
    }
}

fn step_journal(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    if context.journal_path.exists() && !context.journal_path.is_dir() {
        return Err(StepExecutionError::DeadEnd {
            message: strings(
                cli_locale(),
                "journal.setup.journal.path.file",
                [("path", context.journal_path.to_string_lossy().as_ref())],
            ),
            exit_code: 2,
            step_name: Some(StepName::Journal),
            error_code: Some(ErrorCode::JournalDirInvalid),
        });
    }
    let persisted = read_user_config(&context.config_path)
        .get("journal")
        .cloned()
        .unwrap_or_default();
    let persisted = persisted.trim();
    let persisted_matches = !persisted.is_empty()
        && paths_match(
            persisted,
            &context.journal_path,
            &context.home_dir,
            &context.current_dir,
        );
    let existing_journal = non_empty_journal(&context.journal_path);
    if existing_journal && !context.args.accept_existing_journal && !persisted_matches {
        if context.mode == SetupMode::NonInteractive {
            return Err(StepExecutionError::DeadEnd {
                message: existing_journal_message(
                    &context.journal_path,
                    &recovery_journal_command(context),
                    context.args.installer_transaction,
                ),
                exit_code: 2,
                step_name: Some(StepName::Journal),
                error_code: Some(ErrorCode::JournalExistingBlocked),
            });
        }
        let accepted = context
            .prompt
            .accept_existing_journal(&context.journal_path)
            .map_err(|message| StepExecutionError::Unhandled {
                message: message.into(),
            })?;
        if !accepted {
            return Err(StepExecutionError::DeadEnd {
                message: text(cli_locale(), "journal.setup.journal.aborted"),
                exit_code: 2,
                step_name: None,
                error_code: None,
            });
        }
    }
    fs::create_dir_all(&context.journal_path).map_err(|error| StepExecutionError::Unhandled {
        message: error.to_string().into(),
    })?;
    if !persisted_matches {
        write_user_config(
            &context.config_path,
            &context.journal_path.to_string_lossy(),
        )
        .map_err(|error| StepExecutionError::Unhandled {
            message: error.to_string().into(),
        })?;
    }
    ensure_journal_config(&context.journal_path, !existing_journal).map_err(|error| {
        StepExecutionError::Unhandled {
            message: error.into(),
        }
    })?;
    if existing_journal {
        cleanup_legacy_log_aliases(&context.journal_path).map_err(|error| {
            StepExecutionError::Unhandled {
                message: SetupText::message(
                    "journal.setup.cleanup.legacy.log",
                    [("error", error.to_string())],
                ),
            }
        })?;
        remove_retired_support_state(&context.journal_path).map_err(|error| {
            StepExecutionError::Unhandled {
                message: SetupText::message(
                    "journal.setup.cleanup.retired.support",
                    [("error", error.to_string())],
                ),
            }
        })?;
    }
    Ok(StepResult::new(
        StepName::Journal,
        StepStatus::Ok,
        vec![
            context.config_path.clone(),
            context.journal_path.clone(),
            get_journal_config_path(&context.journal_path),
        ],
        (context.now)(),
    ))
}

fn step_install_models(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    if context.args.skip_models {
        let mut result = StepResult::new(
            StepName::InstallModels,
            StepStatus::Skipped,
            Vec::new(),
            (context.now)(),
        );
        result.reason = Some(SkipReason::SkipModels.as_str().to_owned());
        return Ok(result);
    }
    let paths = model_paths(context);
    let output = context
        .runner
        .run_streaming(&CommandRequest {
            program: solstone_executable(&context.install_bin_dir),
            args: vec![
                "journal".into(),
                "install-models".into(),
                "--variant".into(),
                context.args.variant.clone(),
            ],
            // The model is nearly a gigabyte. A default 30-minute wall-clock
            // cap deterministically fails an otherwise healthy slow link.
            // Keep an explicitly requested limit for operators.
            timeout_seconds: context
                .args
                .step_timeout_seconds_supplied()
                .then_some(context.args.step_timeout_seconds.max(0) as u64),
            idle_timeout_seconds: None,
            env: Vec::new(),
        })
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    let now = (context.now)();
    if output.timed_out || output.exit_code != 0 {
        return Ok(subprocess_failure(
            StepName::InstallModels,
            paths,
            now,
            output,
            context.args.step_timeout_seconds,
        ));
    }
    let mut result = StepResult::new(StepName::InstallModels, StepStatus::Ok, paths, now);
    result.notes = output
        .stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(result)
}

/// Windows setup skips symlink-based journal router skills (`StepName::SkillsJournal`)
/// while user-home skill copies run via `step_skills_user`.
#[cfg(windows)]
fn skipped_windows_skills(context: &SetupContext<'_>, name: StepName) -> StepResult {
    let mut result = StepResult::new(name, StepStatus::Skipped, Vec::new(), (context.now)());
    result.reason = Some(
        SkipReason::WindowsAgentSkillsUnavailable
            .as_str()
            .to_owned(),
    );
    result
}

fn step_skills_user(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    let paths = solstone_core_skill_state::user_skill_paths(&context.home_dir)
        .into_iter()
        .map(|path| path.join("SKILL.md"))
        .collect();
    run_skill_step(
        context,
        StepName::SkillsUser,
        paths,
        vec![
            "skills".into(),
            "install".into(),
            "--agent".into(),
            "all".into(),
        ],
    )
}

fn step_skills_journal(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    #[cfg(windows)]
    {
        Ok(skipped_windows_skills(context, StepName::SkillsJournal))
    }
    #[cfg(not(windows))]
    {
        let paths = vec![
            context.journal_path.join(".claude/skills"),
            context.journal_path.join(".agents/skills"),
        ];
        run_skill_step(
            context,
            StepName::SkillsJournal,
            paths,
            vec![
                "skills".into(),
                "install".into(),
                "--project".into(),
                context.journal_path.to_string_lossy().into_owned(),
                "--agent".into(),
                "all".into(),
            ],
        )
    }
}

fn step_wrapper(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    #[cfg(windows)]
    {
        let mut result = StepResult::new(
            StepName::Wrapper,
            StepStatus::Skipped,
            Vec::new(),
            (context.now)(),
        );
        result.reason = Some(SkipReason::WindowsPackageOwnsCommands.as_str().to_owned());
        Ok(result)
    }
    #[cfg(not(windows))]
    {
        let environment = WrapperEnvironment {
            home_dir: context.home_dir.clone(),
            curdir: context.project_root.clone(),
            executable_dir: context.install_bin_dir.clone(),
            backup_dir: context.wrapper_backup_dir.clone(),
            legacy_replacement: context.legacy_replacement,
        };
        // A mac never gets wrappers or shell-file edits: the journal app's admin
        // terminal provides the commands there, and nothing persists on PATH.
        let mac = cfg!(target_os = "macos");
        if context.args.skip_wrapper || mac {
            // The caller writes no wrapper of its own, but a recognized V1
            // launcher must not stay behind answering as the old version.
            let mut result = StepResult::new(
                StepName::Wrapper,
                StepStatus::Skipped,
                Vec::new(),
                (context.now)(),
            );
            let reason = if context.args.skip_wrapper {
                SkipReason::SkipWrapper
            } else {
                SkipReason::MacAppOwnsCommands
            };
            result.reason = Some(reason.as_str().to_owned());
            if context.legacy_replacement {
                match retire_legacy_launchers(&environment) {
                    Ok(removed) if !removed.is_empty() => result.notes.push(
                        solstone_core_cli_copy::text("journal.cli.setup.wrapper.retired.note"),
                    ),
                    Ok(_) => {}
                    // Optional cleanup: warn and let setup finish. Whatever
                    // could not be retired is restored, so nothing is worse
                    // than before, and the next run tries again.
                    Err(error) => {
                        result.status = StepStatus::Warning;
                        result.error = Some(StepErrorPayload::WrapperWarning(WrapperWarning {
                            message: SetupText::message(
                                "journal.setup.wrapper.retire.failed",
                                [("error", error.to_string())],
                            ),
                            fix_hint: SetupText::message("journal.setup.wrapper.retry", []),
                        }));
                    }
                }
            }
            return Ok(result);
        }
        let paths = wrapper_paths(&context.home_dir);
        match provision_wrappers(
            &environment,
            &context.journal_path,
            context
                .installation_admission
                .as_ref()
                .expect("setup identity admission precedes mutating wrapper step")
                .binding(),
        ) {
            Ok(provision) => {
                if context.args.skip_path {
                    narrate(
                        context,
                        &solstone_core_cli_copy::text("journal.cli.setup.wrapper.skip.path"),
                    );
                } else {
                    narrate(context, &ensure_user_bin_on_path(&context.home_dir));
                }
                let mut result = StepResult::new(
                    StepName::Wrapper,
                    if provision.legacy_journal_kept_for_service {
                        StepStatus::Warning
                    } else {
                        StepStatus::Ok
                    },
                    vec![paths.solstone],
                    (context.now)(),
                );
                if provision.legacy_journal_kept_for_service {
                    result.error = Some(StepErrorPayload::WrapperWarning(WrapperWarning {
                        message: SetupText::message("journal.setup.wrapper.legacy", []),
                        fix_hint: SetupText::message("journal.setup.wrapper.legacy.retry", []),
                    }));
                }
                Ok(result)
            }
            Err(error) => Ok(StepResult::failed(
                StepName::Wrapper,
                Vec::new(),
                (context.now)(),
                StepError {
                    code: ErrorCode::WrapperProvisionFailed,
                    message: SetupText::message(
                        "journal.setup.wrapper.provision",
                        [
                            (
                                "path",
                                context.home_dir.join(".local/bin").display().to_string(),
                            ),
                            (
                                "kind",
                                std::any::type_name::<WrapperError>()
                                    .rsplit("::")
                                    .next()
                                    .unwrap_or("WrapperError")
                                    .to_owned(),
                            ),
                            ("error", error.to_string()),
                        ],
                    ),
                    details: SetupText::message("journal.setup.wrapper.provision.remedy", []),
                    exit_code: 1,
                },
            )),
        }
    }
}

/// The native service artifact shared by setup and clean-uninstall.
pub(crate) fn service_artifact_path(
    home: &Path,
) -> Result<Option<PathBuf>, solstone_core_installation_identity::IdentityError> {
    #[cfg(all(windows, test))]
    {
        // Native fixture artifacts stay beside the supplied temporary home.
        Ok(Some(home.join("journal-service.xml")))
    }
    #[cfg(all(windows, not(test)))]
    {
        use solstone_core_installation_identity::{
            IdentityError, PlatformTag, namespace_name, owner_base, root_token_from_path,
        };
        let _ = home;
        let owner = owner_base()?;
        let provider = owner.path();
        let base = provider
            .ancestors()
            .nth(2)
            .ok_or(IdentityError::InvalidInput(
                "installation provider base has no application directory",
            ))?;
        let executable = std::env::current_exe()
            .map_err(|_| IdentityError::InvalidInput("current executable is unavailable"))?;
        let root = executable
            .parent()
            .and_then(solstone_core_journal::resolve_identity_root_from_executable_dir)
            .ok_or(IdentityError::InvalidInput(
                "installation root is unavailable",
            ))?;
        let namespace = namespace_name(PlatformTag::Windows, &root_token_from_path(&root)?);
        Ok(Some(
            base.join("journal-service")
                .join(format!("{namespace}.xml")),
        ))
    }
    #[cfg(not(windows))]
    {
        Ok(if cfg!(target_os = "macos") {
            Some(home.join("Library/LaunchAgents/org.solpbc.solstone.plist"))
        } else if cfg!(target_os = "linux") {
            Some(home.join(".config/systemd/user/solstone.service"))
        } else {
            None
        })
    }
}

fn skipped_result(
    name: StepName,
    paths: Vec<PathBuf>,
    now: String,
    reason: SkipReason,
) -> StepResult {
    let mut result = StepResult::new(name, StepStatus::Skipped, paths, now);
    result.reason = Some(reason.as_str().to_owned());
    result
}

fn step_service(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    // An automatic update never starts, stops or restarts the journal: a
    // running journal keeps running its version, and one the owner stopped
    // stays stopped. The new version starts the next time the journal does.
    if context.args.unattended_update {
        return Ok(skipped_result(
            StepName::Service,
            Vec::new(),
            (context.now)(),
            SkipReason::UnattendedUpdate,
        ));
    }
    step_service_with_guard(context, None)
}

fn step_service_with_guard(
    context: &mut SetupContext<'_>,
    saved_guard: Option<GuardFields>,
) -> Result<StepResult, StepExecutionError> {
    if context.args.skip_service {
        #[cfg(unix)]
        if let Err(message) =
            crate::legacy_health::upgrade_legacy_supervisor_lock(&context.journal_path)
        {
            return Ok(StepResult::failed(
                StepName::Service,
                vec![context.journal_path.join("health/supervisor.lock")],
                (context.now)(),
                StepError {
                    code: ErrorCode::LegacySupervisorLockRefused,
                    message: message.into(),
                    details: SetupText::Diagnostic(String::new()),
                    exit_code: 1,
                },
            ));
        }
        return Ok(skipped_result(
            StepName::Service,
            Vec::new(),
            (context.now)(),
            SkipReason::SkipService,
        ));
    }
    if context.sol_already_keeps_journal() {
        narrate(context, &sol_already_keeps_journal_narration());
        return Ok(skipped_result(
            StepName::Service,
            Vec::new(),
            (context.now)(),
            SkipReason::SolAlreadyKeepsJournal,
        ));
    }
    let paths = service_artifact_path(&context.home_dir)
        .map_err(|error| {
            let locale = cli_locale();
            StepExecutionError::Unhandled {
                message: SetupText::ChildDisplay {
                    source: error.to_string(),
                    locale: locale.to_owned(),
                    display: error.render(locale),
                },
            }
        })?
        .into_iter()
        .collect::<Vec<_>>();
    let guard = saved_guard.unwrap_or_else(|| {
        GuardFields::from_binding(
            context
                .installation_admission
                .as_ref()
                .expect("setup admission is retained until service guards are captured")
                .binding(),
        )
    });
    let service_guard = service_guard_environment(&guard);
    // Windows service commands reload the binding under the provider locks.
    // Save all guards before releasing those locks and waiting for the child.
    #[cfg(windows)]
    drop(context.installation_admission.take());
    #[cfg(target_os = "linux")]
    let first_install = !paths.iter().any(|unit| unit.exists());
    let mut args = vec!["journal".into(), "service".into(), "install".into()];
    if context.args.port_supplied() {
        args.push("--port".into());
        args.push(context.args.port.to_string());
    }
    args.extend([
        "--installation-namespace".into(),
        service_guard["SOLSTONE_INSTALLATION_NAMESPACE"].clone(),
        "--installation-id".into(),
        service_guard["SOLSTONE_INSTALLATION_ID"].clone(),
        "--installation-generation".into(),
        service_guard["SOLSTONE_INSTALLATION_GENERATION"].clone(),
        "--installation-journal-token".into(),
        service_guard["SOLSTONE_INSTALLATION_JOURNAL_TOKEN"].clone(),
    ]);
    append_initial_start_at_sign_in(&mut args, context.args.initial_start_at_sign_in);
    let output = context
        .runner
        .run(&CommandRequest {
            program: solstone_executable(&context.install_bin_dir),
            args,
            timeout_seconds: None,
            idle_timeout_seconds: None,
            env: Vec::new(),
        })
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    context.service_install_exit = Some(output.exit_code);
    if output.exit_code != 0 {
        return Ok(subprocess_failure(
            StepName::Service,
            paths,
            (context.now)(),
            output,
            context.args.step_timeout_seconds,
        ));
    }
    // Before the service starts, so that a first start that fails is still a new journal
    // when setup runs again. Told at once: the account's setting has changed.
    #[cfg(target_os = "linux")]
    if first_install
        && let Some(line) =
            crate::after_logout::keep_new_journal_running(&context.home_dir, context.runner)
    {
        narrate(context, &line);
    }
    // The Type=notify supervisor verifies the installed binding before it
    // announces readiness. Release setup's exclusive identity lease after the
    // guarded unit is published so the new process can perform that read.
    drop(context.installation_admission.take());
    let up = context
        .service_ops
        .up(context.runner, &context.journal_path)
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    if up.exit_code != 0 {
        return Ok(StepResult::failed(
            StepName::Service,
            paths,
            (context.now)(),
            StepError {
                code: ErrorCode::ServiceUpFailed,
                message: SetupText::message(
                    "journal.setup.service.failed",
                    [("status", up.exit_code.to_string())],
                ),
                details: tail(&up.stderr).into(),
                exit_code: 1,
            },
        ));
    }
    Ok(StepResult::new(
        StepName::Service,
        StepStatus::Ok,
        paths,
        (context.now)(),
    ))
}

/// Unix returns `Ok(None)` when installation must rerun. Windows performs that
/// rerun here with guards saved before releasing admission for the status child.
fn resume_service(
    context: &mut SetupContext<'_>,
    paths: Vec<PathBuf>,
) -> Result<Option<StepResult>, StepExecutionError> {
    // A prior service result cannot skip app-owned runtime convergence. The app
    // deliberately passes --skip-service, so the service step must still run
    // its legacy health admission without probing or starting an OS service.
    if context.args.skip_service {
        return Ok(None);
    }
    if context.args.unattended_update {
        return Ok(Some(skipped_result(
            StepName::Service,
            paths,
            (context.now)(),
            SkipReason::UnattendedUpdate,
        )));
    }
    if context.sol_already_keeps_journal() {
        narrate(context, &sol_already_keeps_journal_narration());
        return Ok(Some(skipped_result(
            StepName::Service,
            Vec::new(),
            (context.now)(),
            SkipReason::SolAlreadyKeepsJournal,
        )));
    }
    #[cfg(windows)]
    let saved_guard = {
        let guard = GuardFields::from_binding(
            context
                .installation_admission
                .as_ref()
                .expect("setup admission is retained until resume guards are captured")
                .binding(),
        );
        drop(context.installation_admission.take());
        guard
    };
    let installed = context
        .service_ops
        .is_installed(context.runner, &context.journal_path)
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    if !installed {
        #[cfg(windows)]
        return step_service_with_guard(context, Some(saved_guard)).map(Some);
        #[cfg(not(windows))]
        return Ok(None);
    }
    #[cfg(not(windows))]
    {
        if let Ok(Some(unit_path)) = service_artifact_path(&context.home_dir) {
            let is_legacy = if cfg!(target_os = "linux") {
                let unit_bytes = std::fs::read(&unit_path).unwrap_or_default();
                let unit_str = String::from_utf8_lossy(&unit_bytes);
                if solstone_core_service_unit::is_exact_legacy_systemd_unit(
                    &unit_str,
                    &context.home_dir,
                ) {
                    let unit_file_name = unit_path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("solstone.service");
                    let drop_in_dir = unit_path.with_file_name(format!("{unit_file_name}.d"));
                    if drop_in_dir.exists() {
                        match std::fs::read_dir(&drop_in_dir) {
                            Ok(entries) => {
                                let has_conf = entries.filter_map(|e| e.ok()).any(|entry| {
                                    entry.path().extension().is_some_and(|ext| ext == "conf")
                                });
                                !has_conf
                            }
                            Err(_) => false,
                        }
                    } else {
                        true
                    }
                } else {
                    false
                }
            } else if cfg!(target_os = "macos") {
                let unit_bytes = std::fs::read(&unit_path).unwrap_or_default();
                solstone_core_service_unit::is_exact_legacy_launchd_plist(
                    &unit_bytes,
                    &context.home_dir,
                )
            } else {
                false
            };

            if is_legacy {
                return Ok(None);
            }
        }
    }
    let healthy = context
        .service_ops
        .health_check(context.runner, &context.journal_path)
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    if healthy {
        return Ok(Some(skipped_result(
            StepName::Service,
            paths,
            (context.now)(),
            SkipReason::PriorRunOk,
        )));
    }
    // Re-publish the guarded unit before starting an unhealthy runtime.
    // Windows preserves the original guards across status/health and install.
    #[cfg(windows)]
    return step_service_with_guard(context, Some(saved_guard)).map(Some);
    #[cfg(not(windows))]
    Ok(None)
}

fn brain_skip_reason(context: &SetupContext<'_>) -> SkipReason {
    if context
        .resolved
        .args_resolved
        .get("skip_brain")
        .and_then(Value::as_object)
        .and_then(|entry| entry.get("source"))
        .and_then(Value::as_str)
        == Some("cli:--skip-models")
    {
        SkipReason::SkipModelsImpliesSkipBrain
    } else {
        SkipReason::SkipBrain
    }
}

/// The durable completion stamp written by journal setup finalization.
fn journal_is_created(config: &Map<String, Value>) -> bool {
    config
        .get("setup")
        .and_then(|setup| setup.get("completed_at"))
        .and_then(Value::as_f64)
        .is_some_and(|completed_at| completed_at > 0.0)
}

fn step_brain(context: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
    // Probe before taking the config lock: readiness gates local bootstrap for
    // a completed setup, and the probe can take seconds.
    let readiness = context
        .check_report_builder
        .local_provider_readiness(&context.journal_path);
    let mut journal_created = false;
    let mutation = mutate_journal_config(&context.journal_path, LockOptions::default(), |config| {
        journal_created = journal_is_created(config);
        let malformed = || JournalConfigMutation {
            changed: false,
            value: Some(SkipReason::ProviderConfigUnexpectedShape),
        };
        if config.contains_key("providers") && !config["providers"].is_object() {
            return malformed();
        }
        let providers = config
            .entry("providers")
            .or_insert_with(|| Value::Object(Map::new()));
        let Some(providers) = providers.as_object_mut() else {
            return malformed();
        };
        let active = providers.get("active").filter(|value| !value.is_null());
        if active.is_some_and(|value| !value.is_object()) {
            return malformed();
        }
        let active_provider = active
            .and_then(|value| value.get("provider"))
            .and_then(Value::as_str);
        if active_provider.is_some_and(|provider| provider != "local") {
            return JournalConfigMutation {
                changed: false,
                value: Some(SkipReason::ProviderAlreadyConfigured),
            };
        }
        JournalConfigMutation {
            changed: false,
            value: None,
        }
    })
    .map_err(|error| StepExecutionError::Unhandled {
        message: error.to_string().into(),
    })?;
    if let Some(reason) = mutation.value {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            reason,
        ));
    }
    if context.resolved.is_on("skip_brain") {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            brain_skip_reason(context),
        ));
    }
    if context.args.skip_service {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            SkipReason::SkipService,
        ));
    }
    if context.sol_already_keeps_journal() {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            SkipReason::SolAlreadyKeepsJournal,
        ));
    }
    if readiness != LocalProviderReadiness::Ready {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            SkipReason::LocalProviderUnavailable,
        ));
    }
    // Thinking routes require completed setup before bootstrap can start.
    // The setup page owns the stated choice and its initial local download.
    if !journal_created {
        return Ok(skipped_result(
            StepName::Brain,
            Vec::new(),
            (context.now)(),
            SkipReason::JournalNotCreatedYet,
        ));
    }
    let output = context
        .runner
        .run(&CommandRequest {
            program: context.install_bin_dir.join("solstone"),
            args: vec![
                "call".into(),
                "thinking".into(),
                "local".into(),
                "bootstrap".into(),
            ],
            timeout_seconds: Some(context.args.step_timeout_seconds.max(0) as u64),
            idle_timeout_seconds: None,
            env: brain_endpoint_environment(context),
        })
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    if output.exit_code == 0 && !output.timed_out {
        return Ok(StepResult::new(
            StepName::Brain,
            StepStatus::Ok,
            Vec::new(),
            (context.now)(),
        ));
    }
    let failure = subprocess_failure(
        StepName::Brain,
        Vec::new(),
        (context.now)(),
        output,
        context.args.step_timeout_seconds,
    );
    let StepErrorPayload::Failure(error) = failure.error.expect("subprocess failure payload")
    else {
        unreachable!()
    };
    Ok(StepResult::brain_warning(
        StepName::Brain,
        (context.now)(),
        BrainWarning {
            code: error.code,
            message: error.message,
            details: error.details,
            exit_code: error.exit_code,
            fix_hint: LOCAL_INSTALL_HINT.into(),
        },
    ))
}

fn brain_endpoint_environment(context: &SetupContext<'_>) -> Vec<(String, String)> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        if let Ok(Some(path)) =
            solstone_core_local_endpoint::socket_for_journal(&context.journal_path)
            && solstone_core_local_endpoint::owned_socket(&path)
            && solstone_core_local_endpoint::ping(
                Some(&path),
                context.args.port,
                &context.journal_path,
                None,
            )
        {
            return vec![(
                solstone_core_local_endpoint::SOCKET_ENV.into(),
                path.to_string_lossy().into_owned(),
            )];
        }
        vec![
            (
                solstone_core_local_endpoint::SOCKET_ENV.into(),
                String::new(),
            ),
            ("SOLSTONE_CONVEY_PORT".into(), context.args.port.to_string()),
        ]
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = context;
        Vec::new()
    }
}

fn run_skill_step(
    context: &mut SetupContext<'_>,
    name: StepName,
    paths: Vec<PathBuf>,
    args: Vec<String>,
) -> Result<StepResult, StepExecutionError> {
    run_skill_step_for_locale(context, name, paths, args, cli_locale())
}

fn run_skill_step_for_locale(
    context: &mut SetupContext<'_>,
    name: StepName,
    paths: Vec<PathBuf>,
    args: Vec<String>,
    locale: &str,
) -> Result<StepResult, StepExecutionError> {
    if context.args.skip_skills {
        let mut result = StepResult::new(name, StepStatus::Skipped, Vec::new(), (context.now)());
        result.reason = Some(SkipReason::SkipSkills.as_str().to_owned());
        return Ok(result);
    }
    let output = context
        .runner
        .run(&CommandRequest {
            program: solstone_executable(&context.install_bin_dir),
            args,
            timeout_seconds: Some(context.args.step_timeout_seconds.max(0) as u64),
            idle_timeout_seconds: None,
            env: vec![
                (
                    "SOLSTONE_LOCALE".into(),
                    solstone_core_window_catalog::ENGLISH.into(),
                ),
                (
                    solstone_core_skill_state::setup_failure::DISPLAY_LOCALE_ENV.into(),
                    locale.into(),
                ),
            ],
        })
        .map_err(|message| StepExecutionError::Unhandled {
            message: message.into(),
        })?;
    let now = (context.now)();
    if output.timed_out || output.exit_code != 0 {
        let display = (!output.timed_out && locale != solstone_core_window_catalog::ENGLISH)
            .then(|| {
                solstone_core_skill_state::setup_failure::display(
                    &output.stdout,
                    &output.stderr,
                    locale,
                )
            })
            .flatten();
        let mut result =
            subprocess_failure(name, paths, now, output, context.args.step_timeout_seconds);
        if let (Some(display), Some(StepErrorPayload::Failure(error))) =
            (display, result.error.as_mut())
            && let Some(display) = first_line(&display)
        {
            error.message = SetupText::ChildDisplay {
                source: error.message.render(solstone_core_window_catalog::ENGLISH),
                locale: locale.to_owned(),
                display,
            };
        }
        return Ok(result);
    }
    if name == StepName::SkillsJournal
        && let Some(warning) =
            solstone_core_skill_state::setup_failure::decode_warning(&output.stdout)
    {
        return Ok(StepResult::skills_warning(
            name,
            paths,
            now,
            SkillsWarning {
                message: SetupText::ChildDisplay {
                    source: warning.skills_warning_v1,
                    locale: warning.locale.clone(),
                    display: warning.display_message,
                },
                fix_hint: SetupText::ChildDisplay {
                    source: warning.fix_hint,
                    locale: warning.locale,
                    display: warning.display_fix_hint,
                },
            },
        ));
    }
    Ok(StepResult::new(name, StepStatus::Ok, paths, now))
}

/// A journal this run creates starts with local access closed, written before
/// its port first listens. One that already exists keeps what its owner has.
fn ensure_journal_config(journal: &Path, created: bool) -> Result<(), String> {
    mutate_journal_config(journal, LockOptions::default(), |config| {
        if created {
            config.insert("local_access".into(), json!({ "open": false }));
        }
        JournalConfigMutation {
            changed: created,
            value: (),
        }
    })
    .map(|_| ())
    .map_err(|error| error.to_string())
}

fn subprocess_failure(
    name: StepName,
    paths: Vec<PathBuf>,
    now: String,
    output: CommandOutput,
    timeout: i64,
) -> StepResult {
    let details = non_empty_output(&output);
    let error = if output.timed_out {
        StepError {
            code: ErrorCode::StepSubprocessTimeout,
            message: SetupText::message(
                "journal.setup.step.timeout",
                [
                    ("step", name.as_str().to_owned()),
                    ("seconds", timeout.to_string()),
                ],
            ),
            details: tail(&details).into(),
            exit_code: 1,
        }
    } else {
        StepError {
            code: ErrorCode::StepSubprocessFailed,
            message: first_line(&output.stderr)
                .map(SetupText::from)
                .unwrap_or_else(|| {
                    SetupText::message(
                        "journal.setup.step.exit",
                        [
                            ("step", name.as_str().to_owned()),
                            ("status", output.exit_code.to_string()),
                        ],
                    )
                }),
            details: tail(&details).into(),
            exit_code: output.exit_code,
        }
    };
    StepResult::failed(name, paths, now, error)
}

fn model_paths(context: &SetupContext<'_>) -> Vec<PathBuf> {
    if cfg!(target_os = "linux") {
        return solstone_core_system::provider_runtime::parakeet_cpp_artifacts(
            &context.journal_path,
            "linux",
            std::env::consts::ARCH,
        )
        .map_or_else(|_| Vec::new(), |artifacts| vec![artifacts.model]);
    }
    if cfg!(target_os = "macos") {
        return vec![
            solstone_core_journal_config::parakeet_coreml::parakeet_coreml_sentinel_path(
                &context.home_dir,
            ),
        ];
    }
    Vec::new()
}
fn non_empty_output(output: &CommandOutput) -> String {
    if output.stderr.is_empty() {
        output.stdout.clone()
    } else {
        output.stderr.clone()
    }
}
fn first_line(value: &str) -> Option<String> {
    value
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
}
const DETAILS_LIMIT: usize = 8192;
fn head_within(value: &str, limit: usize) -> &str {
    if value.len() <= limit {
        return value;
    }
    let mut end = limit;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}
fn tail_within(value: &str, limit: usize) -> &str {
    if value.len() <= limit {
        return value;
    }
    let mut start = value.len() - limit;
    while start < value.len() && !value.is_char_boundary(start) {
        start += 1;
    }
    &value[start..]
}
fn tail(value: &str) -> String {
    tail_within(value, DETAILS_LIMIT).to_owned()
}
fn mode_name(mode: SetupMode) -> &'static str {
    match mode {
        SetupMode::Interactive => "interactive",
        SetupMode::NonInteractive => "non_interactive",
        SetupMode::DryRun => "dry_run",
        SetupMode::Explain => "explain",
    }
}
/// The owner's configured journal and the journal this run resolved are the same
/// directory when they resolve to the same place, however each is spelled.
///
/// 🔴 The configured side goes through `canonicalize`, which on Windows returns the
/// verbatim `\\?\C:\...` form once the directory exists, while the effective journal
/// is the spelled `C:\...` path. Comparing one resolved side against one spelled side
/// never matched on Windows, so `solstone journal setup` refused the owner's own journal as
/// "already contains journal data" whenever its prior-run skip did not apply.
fn paths_match(configured: &str, journal: &Path, home: &Path, current_dir: &Path) -> bool {
    resolve_expanded_path(configured, home, current_dir)
        == crate::args::canonicalize_or_normalize(journal)
}

// The retry commands name the binary running setup: during a first install the
// `journal` wrapper is not on PATH yet, so a bare `solstone journal setup` cannot run.
// Under an installer, rerunning it alone meets this same refusal, so the
// installer command comes after the setup command, not instead of it.
fn existing_journal_message(path: &Path, journal: &str, installer_transaction: bool) -> String {
    let id = if installer_transaction {
        "journal.setup.journal.existing.installer"
    } else {
        "journal.setup.journal.existing"
    };
    strings(
        cli_locale(),
        id,
        [
            ("path", &path.display().to_string()),
            (
                "accept",
                &format!("{journal} setup --accept-existing-journal"),
            ),
            (
                "new",
                &format!(
                    "{journal} setup --journal /path/to/new-journal --accept-existing-journal"
                ),
            ),
            ("verb", &format!("{journal} setup")),
            ("explain", &format!("{journal} setup --explain")),
        ],
    )
}
fn non_empty_journal(path: &Path) -> bool {
    path.is_dir()
        && (path.join("config").is_dir()
            || fs::read_dir(path).is_ok_and(|entries| {
                entries.flatten().any(|entry| {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    name.ends_with(".jsonl")
                        || (entry.path().is_dir()
                            && name.len() == 8
                            && name.chars().all(|character| character.is_ascii_digit()))
                })
            }))
}
fn plan_doctor(context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.plan.doctor",
        [(
            "binary",
            &solstone_executable(&context.install_bin_dir).display(),
        )],
    )
}
fn plan_journal(context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.plan.write.config",
        [("path", &context.config_path.display())],
    )
}
fn plan_install_models(context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.plan.install.models",
        [
            (
                "binary",
                &solstone_executable(&context.install_bin_dir).display(),
            ),
            ("variant", &context.args.variant),
        ],
    )
}
fn plan_skills_user(context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.plan.skills.user",
        [(
            "binary",
            &solstone_executable(&context.install_bin_dir).display(),
        )],
    )
}
fn plan_skills_journal(context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.plan.skills.journal",
        [
            (
                "binary",
                &context.install_bin_dir.join("solstone").display(),
            ),
            ("journal", &context.journal_path.display()),
        ],
    )
}
fn plan_wrapper(_context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::text(if cfg!(windows) {
        "journal.cli.setup.plan.wrapper.windows"
    } else {
        "journal.cli.setup.plan.wrapper.unix"
    })
}
fn plan_service(_context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::text("journal.cli.setup.plan.service")
}
fn plan_brain(_context: &SetupContext<'_>) -> String {
    solstone_core_cli_copy::text("journal.cli.setup.plan.brain")
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_journal_url_uses_the_port_the_journal_published_else_the_configured_one() {
        let root = std::env::temp_dir().join(format!(
            "solstone-core-setup-steps-journal-url-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("health")).unwrap();
        assert_eq!(journal_url(&root, 5015), "http://localhost:5015");
        fs::write(root.join("health/convey.port"), "6123\n").unwrap();
        assert_eq!(journal_url(&root, 5015), "http://localhost:6123");
        fs::write(root.join("health/convey.port"), "not a port").unwrap();
        assert_eq!(journal_url(&root, 5016), "http://localhost:5016");
        fs::write(root.join("health/convey.port"), "0").unwrap();
        assert_eq!(journal_url(&root, 5016), "http://localhost:5016");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn setup_close_and_completion_determination() {
        // missing setup
        let mut config = Map::new();
        assert!(!journal_is_created(&config));
        assert_eq!(
            determine_setup_close(false, false, journal_is_created(&config)),
            SetupClose::FinishSetup
        );

        // null completed_at
        config.insert("setup".into(), json!({ "completed_at": null }));
        assert!(!journal_is_created(&config));
        assert_eq!(
            determine_setup_close(false, false, journal_is_created(&config)),
            SetupClose::FinishSetup
        );

        // 0 completed_at
        config.insert("setup".into(), json!({ "completed_at": 0 }));
        assert!(!journal_is_created(&config));
        assert_eq!(
            determine_setup_close(false, false, journal_is_created(&config)),
            SetupClose::FinishSetup
        );

        // negative completed_at
        config.insert("setup".into(), json!({ "completed_at": -1.0 }));
        assert!(!journal_is_created(&config));
        assert_eq!(
            determine_setup_close(false, false, journal_is_created(&config)),
            SetupClose::FinishSetup
        );

        // completed_at 1 -> complete -> OpenJournal
        config.insert("setup".into(), json!({ "completed_at": 1.0 }));
        assert!(journal_is_created(&config));
        assert_eq!(
            determine_setup_close(false, false, journal_is_created(&config)),
            SetupClose::OpenJournal
        );

        // skip_service true -> SkipService even when installer owns handoff and even when complete
        assert_eq!(
            determine_setup_close(true, true, true),
            SetupClose::SkipService
        );
        assert_eq!(
            determine_setup_close(true, false, true),
            SetupClose::SkipService
        );
        assert_eq!(
            determine_setup_close(true, true, false),
            SetupClose::SkipService
        );
        assert_eq!(
            determine_setup_close(true, false, false),
            SetupClose::SkipService
        );

        // installer owns handoff and skip is false -> HeldByInstaller for both complete and not complete
        assert_eq!(
            determine_setup_close(false, true, true),
            SetupClose::HeldByInstaller
        );
        assert_eq!(
            determine_setup_close(false, true, false),
            SetupClose::HeldByInstaller
        );
    }

    #[test]
    fn setup_close_artifact_filter() {
        let root = std::env::temp_dir().join(format!(
            "solstone-core-setup-steps-artifact-filter-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let real_file = root.join("real.txt");
        fs::write(&real_file, "data").unwrap();
        let missing_file = root.join("missing.txt");

        #[cfg(unix)]
        let symlink_file = root.join("symlink.txt");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&real_file, &symlink_file).unwrap();

        #[cfg(unix)]
        let paths = vec![
            real_file.to_string_lossy().into_owned(),
            symlink_file.to_string_lossy().into_owned(),
            missing_file.to_string_lossy().into_owned(),
        ];
        #[cfg(not(unix))]
        let paths = vec![
            real_file.to_string_lossy().into_owned(),
            missing_file.to_string_lossy().into_owned(),
        ];

        let filtered = filter_existing_artifacts(&paths);
        #[cfg(unix)]
        assert_eq!(
            filtered,
            vec![
                real_file.to_string_lossy().into_owned(),
                symlink_file.to_string_lossy().into_owned(),
            ]
        );
        #[cfg(not(unix))]
        assert_eq!(filtered, vec![real_file.to_string_lossy().into_owned()]);

        // Empty result is empty (the none branch)
        let empty: Vec<String> = Vec::new();
        assert!(filter_existing_artifacts(&empty).is_empty());
        let all_missing = vec![missing_file.to_string_lossy().into_owned()];
        assert!(filter_existing_artifacts(&all_missing).is_empty());

        let _ = fs::remove_dir_all(&root);
    }

    /// Two spellings of one directory: the configured one resolves through the
    /// filesystem, the effective one is as typed. On Windows the spellings are the
    /// verbatim and drive-letter forms; a symlink gives the same shape here.
    #[cfg(unix)]
    #[test]
    fn a_configured_journal_matches_its_own_directory_however_it_is_spelled() {
        let root = std::env::temp_dir().join(format!(
            "solstone-core-setup-steps-spelled-journal-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let real = root.join("real-journal");
        fs::create_dir(&real).unwrap();
        let link = root.join("linked-journal");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert!(paths_match(link.to_str().unwrap(), &link, &root, &root));
        assert!(paths_match(real.to_str().unwrap(), &link, &root, &root));
        let other = root.join("other-journal");
        fs::create_dir(&other).unwrap();
        assert!(!paths_match(other.to_str().unwrap(), &link, &root, &root));
    }

    use super::*;
    use crate::args::{ResolutionContext, parse_args_at, resolve_mode, resolve_setup};
    use crate::events::{EventSink, EventType};
    use crate::manifest::manifest_path;
    use crate::user_config::config_path;
    #[cfg(all(unix, not(target_os = "macos")))]
    use crate::wrapper::{WrapperCommand, render_wrapper_version};
    use solstone_core_installation_identity::{
        ArtifactBindingEvidence, LegacyManifestEvidence, OwnerBase, PlatformTag,
        SetupAdmissionRequest, admit_setup, journal_token_from_path, root_token_from_path,
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    use solstone_core_installation_identity::{Generation, InstallationId};
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::ffi::OsString;
    use std::io;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    struct FakeRunner {
        outputs: VecDeque<Result<CommandOutput, String>>,
        requests: Vec<CommandRequest>,
        /// When set, a service-install argv rewrites that home's unit. Default
        /// off, so existing tests stay record-only.
        rewrite_service_unit: Option<PathBuf>,
    }
    impl FakeRunner {
        fn new(outputs: Vec<Result<CommandOutput, String>>) -> Self {
            Self {
                outputs: outputs.into(),
                requests: Vec::new(),
                rewrite_service_unit: None,
            }
        }

        #[cfg(target_os = "linux")]
        fn rewrite_service_units(mut self, home: PathBuf) -> Self {
            self.rewrite_service_unit = Some(home);
            self
        }

        fn maybe_rewrite_unit(&self, request: &CommandRequest) {
            let Some(home) = &self.rewrite_service_unit else {
                return;
            };
            let args = &request.args;
            if args.first().map(String::as_str) != Some("journal")
                || args.get(1).map(String::as_str) != Some("service")
                || args.get(2).map(String::as_str) != Some("install")
            {
                return;
            }
            #[cfg(target_os = "linux")]
            {
                let supplied = args
                    .windows(2)
                    .find_map(|pair| (pair[0] == "--port").then(|| pair[1].clone()));
                let Ok(Some(path)) = service_artifact_path(home) else {
                    return;
                };
                let port = supplied.unwrap_or_else(|| {
                    fs::read_to_string(&path)
                        .ok()
                        .as_deref()
                        .and_then(solstone_core_service_unit::systemd_unit_port)
                        .unwrap_or_else(|| "5015".to_owned())
                });
                if let Some(parent) = path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let launcher = home.join(".local/bin/solstone");
                let unit = solstone_core_service_unit::render_systemd_unit(
                    &std::collections::BTreeMap::new(),
                    &launcher.to_string_lossy(),
                    &port,
                );
                let _ = fs::write(path, unit);
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = home;
            }
        }
    }
    impl CommandRunner for FakeRunner {
        fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
            self.requests.push(request.clone());
            self.maybe_rewrite_unit(request);
            // The outputs a test lines up are for the steps' own commands.
            let queued = (!request.program.ends_with("loginctl"))
                .then(|| self.outputs.pop_front())
                .flatten();
            queued.unwrap_or_else(|| {
                Ok(CommandOutput {
                    exit_code: 0,
                    stdout: "{}".into(),
                    stderr: String::new(),
                    timed_out: false,
                })
            })
        }
    }
    fn service_installs(runner: &FakeRunner) -> usize {
        runner
            .requests
            .iter()
            .filter(|request| request.args.get(2).is_some_and(|arg| arg == "install"))
            .count()
    }
    fn doctor_runs(runner: &FakeRunner) -> usize {
        runner
            .requests
            .iter()
            .filter(|request| request.args.get(1).is_some_and(|arg| arg == "doctor"))
            .count()
    }
    struct Prompt(bool);
    #[test]
    fn native_service_up_preserves_the_child_output() {
        let expected = CommandOutput {
            exit_code: 70,
            stdout: "unused output".into(),
            stderr: "native journal process launch failed: access denied\n".into(),
            timed_out: false,
        };
        let mut runner = FakeRunner::new(vec![Ok(expected.clone())]);
        let mut ops = NativeServiceOps::new(Path::new("/install/bin"));
        assert_eq!(
            ops.up(&mut runner, Path::new("/journal")).unwrap(),
            expected
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn failed_service_up_keeps_bounded_stderr_in_manifest_and_log() {
        let (args, resolved, root, home) = fixture("service-up-stderr", &["--jsonl"]);
        let diagnostic = "native journal process launch failed: access denied\n";
        let stderr = "x".repeat(12000) + diagnostic;
        let output = |exit_code, stderr| {
            Ok(CommandOutput {
                exit_code,
                stdout: "not diagnostic".into(),
                stderr,
                timed_out: false,
            })
        };
        let mut runner =
            FakeRunner::new(vec![output(0, String::new()), output(70, stderr.clone())]);
        let mut prompt = Prompt(false);
        let mut ops = NativeServiceOps::new(&root.join("bin"));
        let mut log = crate::events::JsonlEmitter::new(Vec::new());
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut log),
        );
        setup.service_ops = &mut ops;
        let result = run_setup(
            &mut setup,
            &[StepSpec {
                name: StepName::Service,
                executor: Some(step_service),
                plan: plan_service,
            }],
        );
        assert_eq!(result.exit_code, 1);
        let manifest = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        let error = &manifest.steps[0]["error"];
        assert_eq!(error["code"], "service_up_failed");
        let details = error["details"].as_str().unwrap();
        assert_eq!(details.len(), 8192);
        assert!(details.ends_with(diagnostic));
        assert!(!details.contains("not diagnostic"));
        let events: Vec<Value> = String::from_utf8(log.into_inner())
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let failed = events
            .iter()
            .find(|event| event["event"] == EventType::StepFailed.as_str())
            .unwrap();
        assert_eq!(failed["error"], *error);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn native_service_operations_use_the_canonical_sibling() {
        let bin_dir = Path::new("/install/bin");
        let mut ops = NativeServiceOps::new(bin_dir);
        let mut runner = FakeRunner::new(Vec::new());
        let journal = Path::new("/owner/journal");
        assert!(ops.is_installed(&mut runner, journal).unwrap());
        assert!(ops.health_check(&mut runner, journal).unwrap());
        ops.restart(&mut runner, journal).unwrap();
        assert_eq!(ops.up(&mut runner, journal).unwrap().exit_code, 0);
        assert_eq!(runner.requests.len(), 4);
        for (request, tail) in runner.requests.iter().zip([
            &["service", "status"][..],
            &["health"],
            &["service", "restart"],
            &["up"],
        ]) {
            assert_eq!(request.program, solstone_executable(bin_dir));
            assert_eq!(
                request.args,
                std::iter::once("journal")
                    .chain(tail.iter().copied())
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            );
        }
    }
    impl ExistingJournalPrompt for Prompt {
        fn accept_existing_journal(&mut self, _path: &Path) -> Result<bool, String> {
            Ok(self.0)
        }
    }
    struct NoopServiceOps;
    impl ServiceOps for NoopServiceOps {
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
    struct NoopCheck;
    impl CheckReportBuilder for NoopCheck {
        fn local_provider_readiness(&self, _journal: &Path) -> LocalProviderReadiness {
            LocalProviderReadiness::Ready
        }
    }
    static NOOP_CHECK: NoopCheck = NoopCheck;
    fn no_probe(_context: &SetupContext<'_>) -> Result<bool, String> {
        Ok(false)
    }
    fn keeps_journal(_context: &SetupContext<'_>) -> Result<bool, String> {
        Ok(true)
    }
    struct SequenceServiceOps {
        installed: VecDeque<bool>,
        healthy: VecDeque<bool>,
        restarts: usize,
        up: i32,
    }
    impl ServiceOps for SequenceServiceOps {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(self.installed.pop_front().unwrap_or(false))
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Ok(self.healthy.pop_front().unwrap_or(false))
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<(), String> {
            self.restarts += 1;
            Ok(())
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<CommandOutput, String> {
            Ok(CommandOutput {
                exit_code: self.up,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }
    struct FailingServiceOps;
    impl ServiceOps for FailingServiceOps {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            Err("status spawn failed".into())
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<bool, String> {
            unreachable!()
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<(), String> {
            unreachable!()
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal: &Path,
        ) -> Result<CommandOutput, String> {
            unreachable!()
        }
    }
    #[derive(Default)]
    struct Recorder(RefCell<Vec<String>>);
    impl EventSink for Recorder {
        fn emit(
            &mut self,
            event: EventType,
            _timestamp: &str,
            _fields: Map<String, Value>,
        ) -> io::Result<()> {
            self.0.borrow_mut().push(event.as_str().into());
            Ok(())
        }
        fn forward_line(&mut self, line: &str) -> io::Result<()> {
            self.0.borrow_mut().push(line.into());
            Ok(())
        }
    }
    #[derive(Default)]
    struct FieldRecorder(RefCell<Vec<(EventType, Map<String, Value>)>>);
    impl EventSink for FieldRecorder {
        fn emit(
            &mut self,
            event: EventType,
            _timestamp: &str,
            fields: Map<String, Value>,
        ) -> io::Result<()> {
            self.0.borrow_mut().push((event, fields));
            Ok(())
        }
        fn forward_line(&mut self, _line: &str) -> io::Result<()> {
            Ok(())
        }
    }
    fn now() -> String {
        "2026-01-01T00:00:00Z".into()
    }
    fn fixture(name: &str, argv: &[&str]) -> (SetupArgs, ResolvedSetup, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "solstone-core-setup-steps-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("cwd")).unwrap();
        // Windows owner storage ignores the home directory and resolves the
        // account's LocalAppData, so without this every fixture would register
        // in the build account's real registry. The override is thread-local and
        // each test runs on its own thread, so it is kept for the rest of the test.
        #[cfg(windows)]
        {
            let local_app_data = root.join("local-app-data");
            fs::create_dir_all(&local_app_data).unwrap();
            std::mem::forget(solstone_core_installation_identity::TestLocalAppData::new(
                local_app_data,
            ));
        }
        let resolution = ResolutionContext {
            home_dir: root.join("home"),
            current_dir: root.join("cwd"),
            journal_env: Some(root.join("journal").to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let args = parse_args_at(
            &argv.iter().map(OsString::from).collect::<Vec<_>>(),
            &resolution.current_dir,
        )
        .unwrap();
        let resolved = resolve_setup(&args, &resolution);
        (args, resolved, root, resolution.home_dir)
    }
    fn context<'a>(
        args: &'a SetupArgs,
        resolved: &'a ResolvedSetup,
        root: &Path,
        home: &Path,
        runner: &'a mut dyn CommandRunner,
        prompt: &'a mut dyn ExistingJournalPrompt,
        events: Option<&'a mut dyn EventSink>,
    ) -> SetupContext<'a> {
        SetupContext {
            args,
            resolved,
            mode: resolve_mode(args, false, false),
            home_dir: home.to_path_buf(),
            config_path: config_path(home),
            journal_path: resolved.journal_path.clone(),
            current_dir: root.join("cwd"),
            project_root: root.join("repo"),
            install_bin_dir: root.join("bin"),
            manifest_path: manifest_path(&resolved.journal_path),
            stdin_is_tty: false,
            stdout_is_tty: false,
            now,
            runner,
            prompt,
            events,
            wrapper_backup_dir: Some(root.join("wrapper-backups")),
            service_ops: Box::leak(Box::new(NoopServiceOps)),
            already_keeps_journal_probe: no_probe,
            is_macos: false,
            check_report_builder: &NOOP_CHECK,
            installation_admission: {
                let identity_root = root.join("repo");
                fs::create_dir_all(&identity_root).expect("create identity root");
                Some(
                    admit_setup(SetupAdmissionRequest {
                        owner: OwnerBase::at_home(
                            home.to_path_buf(),
                            if cfg!(windows) {
                                PlatformTag::Windows
                            } else {
                                PlatformTag::Linux
                            },
                        )
                        .expect("owner base"),
                        root_token: root_token_from_path(&identity_root).expect("root token"),
                        journal_token: journal_token_from_path(&resolved.journal_path)
                            .expect("journal token"),
                        journal_is_explicit: true,
                        accept_prepared_retarget: false,
                        legacy_manifest: LegacyManifestEvidence::Absent,
                        artifacts: ArtifactBindingEvidence::Fresh,
                    })
                    .expect("test setup admission"),
                )
            },
            identity_guard_repair_steps: Vec::new(),
            legacy_replacement: false,
            service_install_exit: None,
        }
    }
    #[test]
    fn short_circuit_emits_only_setup_start_and_completion() {
        let (args, resolved, root, home) = fixture("short", &["--jsonl", "--explain"]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                Some(&mut recorder),
            ),
            &implemented_step_specs(),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(outcome.ran_steps.is_empty());
        let events = recorder.0.borrow();
        assert_eq!(
            events.iter().map(|(event, _)| *event).collect::<Vec<_>>(),
            [EventType::SetupStarted, EventType::SetupCompleted]
        );
        assert_eq!(events[0].1["version"], env!("CARGO_PKG_VERSION"));
        assert!(events[1].1["duration_ms"].is_u64());
    }

    #[test]
    fn jsonl_step_events_include_the_documented_command_and_duration() {
        let (args, resolved, root, home) = fixture("jsonl-metadata", &["--jsonl"]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: concat!(
                "{\"event\":\"doctor.started\"}\n",
                "{\"event\":\"check.completed\"}\n",
                "{\"event\":\"doctor.completed\",\"status\":\"ok\"}\n"
            )
            .into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        let doctor = [StepSpec {
            name: StepName::Doctor,
            executor: Some(step_doctor),
            plan: plan_doctor,
        }];
        run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                Some(&mut recorder),
            ),
            &doctor,
        );
        let events = recorder.0.borrow();
        let started = events
            .iter()
            .find(|(event, _)| *event == EventType::StepStarted)
            .unwrap();
        assert_eq!(started.1["step"], "doctor");
        assert_eq!(started.1["command"][1], "journal");
        assert_eq!(started.1["command"][2], "doctor");
        assert_eq!(
            started.1["command"][0],
            runner.requests[0].program.display().to_string()
        );
        let completed = events
            .iter()
            .find(|(event, _)| *event == EventType::StepCompleted)
            .unwrap();
        assert!(completed.1["duration_ms"].is_u64());
    }
    #[test]
    fn table_has_the_fixed_eight_step_order_and_complete_plan_shape() {
        let specs = step_specs();
        assert_eq!(ALL_STEP_NAMES, specs.map(|spec| spec.name));
        assert_eq!(implemented_step_specs().len(), 8);
    }
    #[test]
    fn service_resume_covers_all_five_branches_and_fallthroughs_execute_install() {
        let service_spec = [StepSpec {
            name: StepName::Service,
            executor: Some(step_service),
            plan: plan_service,
        }];
        let run =
            |name: &str, args: &[&str], installed: Vec<bool>, healthy: Vec<bool>, keep: bool| {
                let (args, resolved, root, home) = fixture(name, args);
                let prior_path = root.join("prior");
                fs::write(&prior_path, "present").unwrap();
                let mut manifest =
                    SetupManifest::initial(now(), "non_interactive".into(), Map::new());
                manifest
                    .steps
                    .push(json!({"name":"service","status":"ok","paths":[prior_path]}));
                write_manifest(&manifest_path(&resolved.journal_path), &manifest);
                let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
                    exit_code: 0,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: false,
                })]);
                let mut prompt = Prompt(false);
                let mut ops = SequenceServiceOps {
                    installed: installed.into(),
                    healthy: healthy.into(),
                    restarts: 0,
                    up: 0,
                };
                let mut setup = context(
                    &args,
                    &resolved,
                    &root,
                    &home,
                    &mut runner,
                    &mut prompt,
                    None,
                );
                setup.service_ops = &mut ops;
                setup.is_macos = keep;
                setup.already_keeps_journal_probe = keeps_journal;
                let outcome = run_setup(&mut setup, &service_spec);
                (outcome, service_installs(&runner), ops.restarts)
            };
        let (outcome, requests, _) = run("service-solstone", &[], vec![], vec![], true);
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 0);
        let (outcome, requests, _) = run("service-missing", &[], vec![false], vec![], false);
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 1);
        let (outcome, requests, _) = run("service-healthy", &[], vec![true], vec![true], false);
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 0);
        let (outcome, requests, restarts) = run(
            "service-restarted",
            &[],
            vec![true],
            vec![false, true],
            false,
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 1);
        assert_eq!(restarts, 0);
        let (outcome, requests, restarts) = run(
            "service-still-bad",
            &[],
            vec![true],
            vec![false, false],
            false,
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 1);
        assert_eq!(restarts, 0);
        let (outcome, requests, _) =
            run("service-force", &["--force"], vec![true], vec![true], false);
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(requests, 1);
    }
    #[test]
    fn service_resume_predicate_error_becomes_an_unhandled_failure() {
        let (args, resolved, root, home) = fixture("service-resume-error", &[]);
        let path = root.join("prior");
        fs::write(&path, "present").unwrap();
        let mut manifest = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
        manifest
            .steps
            .push(json!({"name":"service","status":"ok","paths":[path]}));
        write_manifest(&manifest_path(&resolved.journal_path), &manifest);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut ops = FailingServiceOps;
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut ops;
        let outcome = run_setup(
            &mut setup,
            &[StepSpec {
                name: StepName::Service,
                executor: Some(step_service),
                plan: plan_service,
            }],
        );
        assert_eq!(outcome.exit_code, 1);
        let written = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        assert_eq!(
            written.steps[0]["error"]["code"],
            "setup_unhandled_exception"
        );
    }
    #[test]
    fn service_start_releases_the_setup_identity_lease_after_unit_publication() {
        let (args, resolved, root, home) = fixture("service-identity-release", &[]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut ops = SequenceServiceOps {
            installed: VecDeque::new(),
            healthy: VecDeque::new(),
            restarts: 0,
            up: 0,
        };
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut ops;

        let result = step_service(&mut setup).expect("service step");

        assert_eq!(result.status, StepStatus::Ok);
        assert!(setup.installation_admission.is_none());
        assert_eq!(service_installs(&runner), 1);
        assert_eq!(
            runner.requests[0].program,
            solstone_executable(&root.join("bin"))
        );
    }
    /// Answers `loginctl`, and lets every other command succeed.
    #[cfg(target_os = "linux")]
    struct Logind {
        lingering: bool,
        allowed: bool,
    }
    #[cfg(target_os = "linux")]
    impl CommandRunner for Logind {
        fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
            let mut answer = CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            };
            if request.program == Path::new(crate::after_logout::LOGINCTL) {
                if request.args.iter().any(|arg| arg == "enable-linger") {
                    self.lingering = self.allowed;
                    answer.exit_code = i32::from(!self.allowed);
                } else {
                    let state = if self.lingering { "yes" } else { "no" };
                    answer.stdout = format!("Linger={state}\n");
                }
            }
            Ok(answer)
        }
    }

    /// Whether installing the service leaves lingering on, when it starts off. `allowed` is
    /// whether the system lets the account choose.
    #[cfg(target_os = "linux")]
    fn lingering_after_service_install(name: &str, already_installed: bool, allowed: bool) -> bool {
        let (args, resolved, root, home) = fixture(name, &[]);
        if already_installed {
            write_unit(&home, "[Service]\nExecStart=/usr/bin/true\n");
        }
        let mut runner = Logind {
            lingering: false,
            allowed,
        };
        let mut prompt = Prompt(false);
        let mut ops = SequenceServiceOps {
            installed: VecDeque::new(),
            healthy: VecDeque::new(),
            restarts: 0,
            up: 0,
        };
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut ops;
        let result = step_service(&mut setup).expect("service step");
        assert_eq!(result.status, StepStatus::Ok);
        drop(setup);
        runner.lingering
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_a_new_journal_is_kept_running_after_logout() {
        assert!(lingering_after_service_install("linger-new", false, true));
        assert!(!lingering_after_service_install(
            "linger-existing",
            true,
            true
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_system_that_refuses_lingering_does_not_fail_setup() {
        assert!(!lingering_after_service_install(
            "linger-refused",
            false,
            false
        ));
    }

    #[test]
    fn an_automatic_update_leaves_the_journal_service_as_it_is() {
        let (mut args, resolved, root, home) = fixture("unattended-update-service", &[]);
        args.unattended_update = true;
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut ops = SequenceServiceOps {
            installed: VecDeque::from([true]),
            healthy: VecDeque::from([false]),
            restarts: 0,
            up: 0,
        };
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut ops;

        // Neither the step itself nor its resume after a prior run starts,
        // stops or restarts anything, even for a journal that isn't healthy.
        let result = step_service(&mut setup).expect("service step");
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(result.reason.as_deref(), Some("unattended_update"));
        let resumed = resume_service(&mut setup, Vec::new())
            .expect("resume")
            .expect("a result, not a rerun");
        assert_eq!(resumed.reason.as_deref(), Some("unattended_update"));
        drop(setup);
        assert!(runner.requests.is_empty());
        assert_eq!((ops.restarts, ops.up), (0, 0));
        assert_eq!(ops.installed.len(), 1, "the service was not even probed");
    }
    #[cfg(unix)]
    #[test]
    fn skip_service_converges_only_a_quiescent_legacy_supervisor_lock() {
        use nix::fcntl::{Flock, FlockArg};
        use std::os::unix::fs::PermissionsExt;

        let (args, resolved, root, home) = fixture(
            "skip-service-legacy-lock",
            &[
                "--skip-service",
                "--skip-models",
                "--skip-skills",
                "--skip-brain",
            ],
        );
        let health = resolved.journal_path.join("health");
        fs::create_dir_all(&health).unwrap();
        let lock = health.join("supervisor.lock");
        fs::write(&lock, b"").unwrap();
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_service(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(result.reason.as_deref(), Some("--skip-service"));
        assert_eq!(
            fs::metadata(&lock).unwrap().permissions().mode() & 0o7777,
            0o600
        );
        assert!(runner.requests.is_empty());

        fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
        let held = Flock::lock(
            fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lock)
                .unwrap(),
            FlockArg::LockExclusiveNonblock,
        )
        .unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_service(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Failed);
        assert!(matches!(
            result.error,
            Some(StepErrorPayload::Failure(StepError {
                code: ErrorCode::LegacySupervisorLockRefused,
                ..
            }))
        ));
        assert_eq!(
            fs::metadata(&lock).unwrap().permissions().mode() & 0o7777,
            0o644
        );
        drop(held);
    }
    #[cfg(unix)]
    #[test]
    fn prior_ok_service_cannot_bypass_skip_service_lock_admission() {
        use nix::fcntl::{Flock, FlockArg};
        use std::os::unix::fs::PermissionsExt;

        let setup_case = |name: &str| {
            let (args, resolved, root, home) = fixture(
                name,
                &[
                    "--skip-service",
                    "--skip-models",
                    "--skip-skills",
                    "--skip-brain",
                ],
            );
            let health = resolved.journal_path.join("health");
            fs::create_dir_all(&health).unwrap();
            let lock = health.join("supervisor.lock");
            fs::write(&lock, b"").unwrap();
            fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
            let mut prior = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
            prior.steps.push(json!({
                "name": "service",
                "status": "ok",
                "paths": [lock],
            }));
            write_manifest(&manifest_path(&resolved.journal_path), &prior);
            (args, resolved, root, home, lock)
        };
        let service_spec = [StepSpec {
            name: StepName::Service,
            executor: Some(step_service),
            plan: plan_service,
        }];

        let (args, resolved, root, home, lock) = setup_case("prior-skip-service-quiescent");
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut failing_ops = FailingServiceOps;
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut failing_ops;
        let outcome = run_setup(&mut setup, &service_spec);
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(
            fs::metadata(&lock).unwrap().permissions().mode() & 0o7777,
            0o600
        );
        let written = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        assert_eq!(written.steps[0]["reason"], "--skip-service");

        let (args, resolved, root, home, lock) = setup_case("prior-skip-service-active");
        let held = Flock::lock(
            fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lock)
                .unwrap(),
            FlockArg::LockExclusiveNonblock,
        )
        .unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut failing_ops = FailingServiceOps;
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.service_ops = &mut failing_ops;
        let outcome = run_setup(&mut setup, &service_spec);
        assert_eq!(outcome.exit_code, 1);
        assert_eq!(
            fs::metadata(&lock).unwrap().permissions().mode() & 0o7777,
            0o644
        );
        let written = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        assert_eq!(
            written.steps[0]["error"]["code"],
            "legacy_supervisor_lock_refused"
        );
        drop(held);
    }
    #[test]
    fn service_reinstall_uses_all_saved_guards_after_admission_release() {
        let (args, resolved, root, home) = fixture("service-saved-guard", &["--port", "6123"]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let guard = GuardFields::from_binding(
            setup
                .installation_admission
                .as_ref()
                .expect("admission")
                .binding(),
        );
        let expected = service_guard_environment(&guard);
        drop(setup.installation_admission.take());
        let result = step_service_with_guard(&mut setup, Some(guard)).expect("reinstall");
        assert_eq!(result.status, StepStatus::Ok);
        assert!(setup.installation_admission.is_none());
        assert_eq!(service_installs(&runner), 1);
        assert_eq!(
            runner.requests[0].args,
            vec![
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "6123".to_owned(),
                "--installation-namespace".to_owned(),
                expected["SOLSTONE_INSTALLATION_NAMESPACE"].clone(),
                "--installation-id".to_owned(),
                expected["SOLSTONE_INSTALLATION_ID"].clone(),
                "--installation-generation".to_owned(),
                expected["SOLSTONE_INSTALLATION_GENERATION"].clone(),
                "--installation-journal-token".to_owned(),
                expected["SOLSTONE_INSTALLATION_JOURNAL_TOKEN"].clone(),
            ]
        );
    }

    struct TrackingServiceOps {
        up_count: usize,
    }
    impl ServiceOps for TrackingServiceOps {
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
            self.up_count += 1;
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })
        }
    }

    #[test]
    fn service_install_argv_composition_and_up_dispatch() {
        let (args_on, resolved_on, root_on, home_on) = fixture(
            "service-on",
            &["--port", "5016", "--initial-start-at-sign-in", "on"],
        );
        let mut runner_on = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt_on = Prompt(false);
        let mut service_ops_on = TrackingServiceOps { up_count: 0 };
        let mut setup_on = context(
            &args_on,
            &resolved_on,
            &root_on,
            &home_on,
            &mut runner_on,
            &mut prompt_on,
            None,
        );
        let cmd_on =
            command_for_step(&setup_on, StepName::Service).expect("command for service on");
        assert_eq!(
            cmd_on,
            vec![
                solstone_executable(&setup_on.install_bin_dir)
                    .to_string_lossy()
                    .into_owned(),
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "5016".to_owned(),
                "--initial-start-at-sign-in".to_owned(),
                "on".to_owned(),
            ]
        );
        let guard_on = GuardFields::from_binding(
            setup_on
                .installation_admission
                .as_ref()
                .expect("admission on")
                .binding(),
        );
        let expected_on = service_guard_environment(&guard_on);
        setup_on.service_ops = &mut service_ops_on;
        let result_on = step_service_with_guard(&mut setup_on, None).expect("install on");
        assert_eq!(result_on.status, StepStatus::Ok);
        drop(setup_on);
        assert_eq!(service_ops_on.up_count, 1);
        assert_eq!(service_installs(&runner_on), 1);
        assert_eq!(
            runner_on.requests[0].args,
            vec![
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "5016".to_owned(),
                "--installation-namespace".to_owned(),
                expected_on["SOLSTONE_INSTALLATION_NAMESPACE"].clone(),
                "--installation-id".to_owned(),
                expected_on["SOLSTONE_INSTALLATION_ID"].clone(),
                "--installation-generation".to_owned(),
                expected_on["SOLSTONE_INSTALLATION_GENERATION"].clone(),
                "--installation-journal-token".to_owned(),
                expected_on["SOLSTONE_INSTALLATION_JOURNAL_TOKEN"].clone(),
                "--initial-start-at-sign-in".to_owned(),
                "on".to_owned(),
            ]
        );

        let (args_off, resolved_off, root_off, home_off) = fixture(
            "service-off",
            &["--port", "5016", "--initial-start-at-sign-in", "off"],
        );
        let mut runner_off = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt_off = Prompt(false);
        let mut service_ops_off = TrackingServiceOps { up_count: 0 };
        let mut setup_off = context(
            &args_off,
            &resolved_off,
            &root_off,
            &home_off,
            &mut runner_off,
            &mut prompt_off,
            None,
        );
        setup_off.service_ops = &mut service_ops_off;
        let guard_off = GuardFields::from_binding(
            setup_off
                .installation_admission
                .as_ref()
                .expect("admission")
                .binding(),
        );
        let expected_off = service_guard_environment(&guard_off);
        drop(setup_off.installation_admission.take());
        let result_off =
            step_service_with_guard(&mut setup_off, Some(guard_off)).expect("install off");
        assert_eq!(result_off.status, StepStatus::Ok);
        assert_ne!(result_off.status, StepStatus::Skipped);
        drop(setup_off);
        assert_eq!(service_ops_off.up_count, 1);
        assert_eq!(service_installs(&runner_off), 1);
        assert_eq!(
            runner_off.requests[0].args,
            vec![
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "5016".to_owned(),
                "--installation-namespace".to_owned(),
                expected_off["SOLSTONE_INSTALLATION_NAMESPACE"].clone(),
                "--installation-id".to_owned(),
                expected_off["SOLSTONE_INSTALLATION_ID"].clone(),
                "--installation-generation".to_owned(),
                expected_off["SOLSTONE_INSTALLATION_GENERATION"].clone(),
                "--installation-journal-token".to_owned(),
                expected_off["SOLSTONE_INSTALLATION_JOURNAL_TOKEN"].clone(),
                "--initial-start-at-sign-in".to_owned(),
                "off".to_owned(),
            ]
        );

        let (args_fail, resolved_fail, root_fail, home_fail) = fixture(
            "service-fail",
            &["--port", "5016", "--initial-start-at-sign-in", "on"],
        );
        let mut runner_fail = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: String::new(),
            stderr: "failed".into(),
            timed_out: false,
        })]);
        let mut prompt_fail = Prompt(false);
        let mut service_ops_fail = TrackingServiceOps { up_count: 0 };
        let mut setup_fail = context(
            &args_fail,
            &resolved_fail,
            &root_fail,
            &home_fail,
            &mut runner_fail,
            &mut prompt_fail,
            None,
        );
        setup_fail.service_ops = &mut service_ops_fail;
        let result_fail = step_service_with_guard(&mut setup_fail, None).expect("failed install");
        assert_eq!(result_fail.status, StepStatus::Failed);
        drop(setup_fail);
        assert_eq!(service_ops_fail.up_count, 0);

        let (args_omitted, resolved_omitted, root_omitted, home_omitted) =
            fixture("service-explain-omitted", &["--port", "5016"]);
        let mut runner_omitted = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt_omitted = Prompt(false);
        let mut service_ops_omitted = TrackingServiceOps { up_count: 0 };
        let mut setup_omitted = context(
            &args_omitted,
            &resolved_omitted,
            &root_omitted,
            &home_omitted,
            &mut runner_omitted,
            &mut prompt_omitted,
            None,
        );
        let cmd_omitted =
            command_for_step(&setup_omitted, StepName::Service).expect("command for service");
        assert_eq!(
            cmd_omitted,
            vec![
                solstone_executable(&setup_omitted.install_bin_dir)
                    .to_string_lossy()
                    .into_owned(),
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "5016".to_owned(),
            ]
        );
        let guard_omitted = GuardFields::from_binding(
            setup_omitted
                .installation_admission
                .as_ref()
                .expect("admission omitted")
                .binding(),
        );
        let expected_omitted = service_guard_environment(&guard_omitted);
        setup_omitted.service_ops = &mut service_ops_omitted;
        let result_omitted =
            step_service_with_guard(&mut setup_omitted, None).expect("install omitted");
        assert_eq!(result_omitted.status, StepStatus::Ok);
        drop(setup_omitted);
        assert_eq!(service_ops_omitted.up_count, 1);
        assert_eq!(service_installs(&runner_omitted), 1);
        assert_eq!(
            runner_omitted.requests[0].args,
            vec![
                "journal".to_owned(),
                "service".to_owned(),
                "install".to_owned(),
                "--port".to_owned(),
                "5016".to_owned(),
                "--installation-namespace".to_owned(),
                expected_omitted["SOLSTONE_INSTALLATION_NAMESPACE"].clone(),
                "--installation-id".to_owned(),
                expected_omitted["SOLSTONE_INSTALLATION_ID"].clone(),
                "--installation-generation".to_owned(),
                expected_omitted["SOLSTONE_INSTALLATION_GENERATION"].clone(),
                "--installation-journal-token".to_owned(),
                expected_omitted["SOLSTONE_INSTALLATION_JOURNAL_TOKEN"].clone(),
            ]
        );
        assert!(
            !runner_omitted.requests[0]
                .args
                .contains(&"--initial-start-at-sign-in".to_owned())
        );
    }
    #[test]
    fn brain_mutates_local_provider_before_skipping_and_warning_keeps_its_distinct_shape() {
        let (args, resolved, root, home) = fixture("brain-skip", &["--skip-brain"]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let skipped = step_brain(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(skipped.status, StepStatus::Skipped);
        let config: Value = serde_json::from_slice(
            &fs::read(get_journal_config_path(&resolved.journal_path)).unwrap(),
        )
        .unwrap();
        assert!(
            config["providers"].get("active").is_none() || config["providers"]["active"].is_null()
        );
        let (args, resolved, root, home) = fixture("brain-warning", &[]);
        mark_journal_created(&resolved.journal_path);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 7,
            stdout: String::new(),
            stderr: "bootstrap failed\n".into(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let warning = step_brain(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(warning.status, StepStatus::Warning);
        assert_eq!(
            warning.reason.as_deref(),
            Some(SkipReason::LocalBootstrapDidNotStart.as_str())
        );
        assert_eq!(
            serde_json::to_value(warning).unwrap()["error"],
            json!({"code":"step_subprocess_failed","message":"bootstrap failed","details":"bootstrap failed\n","exit_code":7,"fix_hint":LOCAL_INSTALL_HINT})
        );
    }
    fn mark_journal_created(journal: &Path) {
        mutate_journal_config(journal, LockOptions::default(), |config| {
            config.insert("setup".into(), json!({"completed_at": 1_791_570_000.0}));
            JournalConfigMutation {
                changed: true,
                value: (),
            }
        })
        .unwrap();
    }

    #[test]
    fn brain_waits_for_the_owner_to_create_the_journal() {
        let (args, resolved, root, home) = fixture("brain-uncreated", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_brain(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::JournalNotCreatedYet.as_str())
        );
        assert!(runner.requests.is_empty(), "no bootstrap before creation");
        let config: Value = serde_json::from_slice(
            &fs::read(get_journal_config_path(&resolved.journal_path)).unwrap(),
        )
        .unwrap();
        assert!(
            config["providers"].get("active").is_none() || config["providers"]["active"].is_null()
        );
    }

    #[test]
    fn brain_runs_only_when_neither_skip_flag_was_given() {
        let run = |name: &str, argv: &[&str], config: Option<Value>| {
            let (args, resolved, root, home) = fixture(name, argv);
            if let Some(config) = config {
                let path = get_journal_config_path(&resolved.journal_path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, config.to_string()).unwrap();
            }
            let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            })]);
            let mut prompt = Prompt(false);
            let result = step_brain(&mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ))
            .unwrap();
            (result.status, result.reason, runner.requests.len())
        };
        let created = json!({"setup": {"completed_at": 1_791_570_000.0}});
        let skipped = |reason: SkipReason| (StepStatus::Skipped, Some(reason.as_str().into()), 0);

        for (name, argv, config, expected) in [
            (
                "brain-models",
                &["--skip-models"][..],
                Some(created.clone()),
                skipped(SkipReason::SkipModelsImpliesSkipBrain),
            ),
            (
                "brain-brain",
                &["--skip-brain"],
                Some(created.clone()),
                skipped(SkipReason::SkipBrain),
            ),
            (
                "brain-both",
                &["--skip-models", "--skip-brain"],
                Some(created.clone()),
                skipped(SkipReason::SkipBrain),
            ),
            (
                "brain-neither",
                &[],
                Some(created.clone()),
                (StepStatus::Ok, None, 1),
            ),
            (
                "brain-models-service",
                &["--skip-models", "--skip-service"],
                Some(created),
                skipped(SkipReason::SkipModelsImpliesSkipBrain),
            ),
            (
                "brain-models-uncreated",
                &["--skip-models"],
                None,
                skipped(SkipReason::SkipModelsImpliesSkipBrain),
            ),
            (
                "brain-models-provider",
                &["--skip-models"],
                Some(json!({"providers": {"active": {"provider": "openai"}}})),
                skipped(SkipReason::ProviderAlreadyConfigured),
            ),
            (
                "brain-models-malformed",
                &["--skip-models"],
                Some(json!({"providers": "openai"})),
                skipped(SkipReason::ProviderConfigUnexpectedShape),
            ),
        ] {
            assert_eq!(run(name, argv, config), expected, "{name}");
        }
    }

    fn check_report(
        os: &str,
        arch: &str,
        vulkan_probe_ok: bool,
        devices: Value,
        free_gib: u64,
    ) -> CheckReport {
        let gib = 1024 * 1024 * 1024_u64;
        let inputs = serde_json::from_value(json!({
            "platform": {"os": os, "os_version": "x", "arch": arch},
            "memory": {"total_bytes": 32 * gib, "available_bytes": 32 * gib},
            "disk": {"kind": "ok", "free_bytes": free_gib * gib},
            "journal_path": "/journal",
            "nvidia": {"detected": false, "vram_mib": null, "tiering_memory_mib": null, "memory_source": "unavailable"},
            "vulkan": {"probe_ok": vulkan_probe_ok, "devices": devices},
            "render_nodes_present_but_inaccessible": false,
            "bundled_local_selected_or_planned": true,
            "gpu_evaluation_error": null,
            "version": "x"
        }))
        .expect("check inputs");
        solstone_core_check::build_check_report(&inputs)
    }

    #[test]
    fn local_readiness_follows_the_check_gpu_gate_on_every_gpu_gated_platform() {
        let discrete = json!([{"index":0,"name":"Radeon RX 7600","device_type":2,"vram_mib":8192}]);
        let software_only =
            json!([{"index":0,"name":"llvmpipe (LLVM 17)","device_type":4,"vram_mib":0}]);
        for (os, arch) in [
            ("Windows", "x86_64"),
            ("Windows", "aarch64"),
            ("Linux", "x86_64"),
        ] {
            assert_eq!(
                local_provider_readiness(&check_report(os, arch, true, discrete.clone(), 100)),
                LocalProviderReadiness::Ready,
                "{os}/{arch}: eligible hardware allows local setup"
            );
            for (label, probe_ok, devices) in [
                ("no devices", true, json!([])),
                ("software device only", true, software_only.clone()),
                ("probe could not run", false, json!([])),
            ] {
                assert_eq!(
                    local_provider_readiness(&check_report(os, arch, probe_ok, devices, 100)),
                    LocalProviderReadiness::Unavailable,
                    "{os}/{arch}: {label}"
                );
            }
            assert_eq!(
                local_provider_readiness(&check_report(os, arch, true, discrete.clone(), 1)),
                LocalProviderReadiness::BootstrapBlocked,
                "{os}/{arch}: low disk blocks only the bootstrap"
            );
        }
        let unsupported = check_report("Windows", "x86", true, discrete, 100);
        assert_eq!(
            local_provider_readiness(&unsupported),
            LocalProviderReadiness::Unavailable
        );
    }

    #[test]
    fn windows_setup_readiness_enforces_6_gib_minimum() {
        for arch in ["x86_64", "aarch64"] {
            for (mib, expected) in [
                (4096, LocalProviderReadiness::Unavailable),
                (6143, LocalProviderReadiness::Unavailable),
                (0, LocalProviderReadiness::Unavailable),
                (6144, LocalProviderReadiness::Ready),
                (8192, LocalProviderReadiness::Ready),
            ] {
                let dev = json!([{"index": 0, "name": "RTX", "device_type": 2, "vram_mib": mib}]);
                let report = check_report("Windows", arch, true, dev, 100);
                assert_eq!(
                    local_provider_readiness(&report),
                    expected,
                    "Windows/{arch} setup readiness for mib={mib}"
                );
            }
            let failed_probe = check_report("Windows", arch, false, json!([]), 100);
            assert_eq!(
                local_provider_readiness(&failed_probe),
                LocalProviderReadiness::Unavailable,
                "Windows/{arch} setup readiness for failed probe"
            );
        }
    }

    struct FixedCheck(LocalProviderReadiness);
    impl CheckReportBuilder for FixedCheck {
        fn local_provider_readiness(&self, _journal: &Path) -> LocalProviderReadiness {
            self.0
        }
    }

    struct DynamicCheck(CheckReport);
    impl CheckReportBuilder for DynamicCheck {
        fn local_provider_readiness(&self, _journal: &Path) -> LocalProviderReadiness {
            local_provider_readiness(&self.0)
        }
    }

    fn darwin_arm64_check_report(
        total_bytes: Option<u64>,
        available_bytes: Option<u64>,
        free_gib: u64,
    ) -> CheckReport {
        let gib = 1024 * 1024 * 1024;
        let inputs = serde_json::from_value(json!({
            "platform": {"os": "Darwin", "os_version": "x", "arch": "arm64"},
            "memory": {
                "total_bytes": total_bytes,
                "available_bytes": available_bytes,
            },
            "disk": {"kind": "ok", "free_bytes": free_gib * gib},
            "journal_path": "/journal",
            "nvidia": {"detected": false, "vram_mib": null, "tiering_memory_mib": null, "memory_source": "unavailable"},
            "vulkan": {"probe_ok": true, "devices": []},
            "render_nodes_present_but_inaccessible": false,
            "bundled_local_selected_or_planned": true,
            "gpu_evaluation_error": null,
            "version": "x"
        }))
        .expect("darwin check inputs");
        solstone_core_check::build_check_report(&inputs)
    }

    #[test]
    fn setup_leaves_provider_unchosen_on_below_bar_apple_silicon_mac() {
        let gib = 1024 * 1024 * 1024;
        let report = darwin_arm64_check_report(Some(16 * gib - 1), Some(16 * gib - 1), 100);
        assert_eq!(
            local_provider_readiness(&report),
            LocalProviderReadiness::Unavailable
        );

        let dynamic_check = DynamicCheck(report);
        let (args, resolved, root, home) = fixture("brain-below-bar-mac", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &dynamic_check;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        let config_path = get_journal_config_path(&resolved.journal_path);
        let active = fs::read(&config_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|config| config.pointer("/providers/active").cloned());
        assert_eq!(active, None, "no provider is chosen for below-bar Mac");
        assert!(runner.requests.is_empty(), "bootstrap must not run");
    }

    #[test]
    fn setup_keeps_local_provider_on_eligible_or_unknown_total_memory_mac() {
        let gib = 1024 * 1024 * 1024;
        // Exactly 16 GiB with available at/above 13 GiB warning floor: Ready
        let report_16g = darwin_arm64_check_report(Some(16 * gib), Some(14 * gib), 100);
        assert_eq!(
            local_provider_readiness(&report_16g),
            LocalProviderReadiness::Ready
        );

        // Free-memory Warning (total >= 16 GiB, available < 13 GiB): Ready
        let report_warning = darwin_arm64_check_report(Some(16 * gib), Some(8 * gib), 100);
        assert_eq!(
            local_provider_readiness(&report_warning),
            LocalProviderReadiness::Ready
        );

        // total_bytes: None: Ready
        let report_unknown = darwin_arm64_check_report(None, None, 100);
        assert_eq!(
            local_provider_readiness(&report_unknown),
            LocalProviderReadiness::Ready
        );

        // Test step_brain selects local when Ready
        let dynamic_check = DynamicCheck(report_16g);
        let (args, resolved, root, home) = fixture("brain-eligible-mac", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &dynamic_check;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::JournalNotCreatedYet.as_str())
        );
        let config_path = get_journal_config_path(&resolved.journal_path);
        let active = fs::read(&config_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|config| config.pointer("/providers/active").cloned());
        assert_eq!(active, None);
        // Windows setup admissions share the real LocalAppData owner gate,
        // even when fixtures supply different home paths.
        drop(setup);

        // Existing local selection on a below-bar Mac stays selected and does not bootstrap:
        let report_below_bar = darwin_arm64_check_report(Some(16 * gib - 1), Some(8 * gib), 100);
        let below_bar_check = DynamicCheck(report_below_bar);
        let (args, resolved, root, home) = fixture("brain-owner-below-bar-mac", &[]);
        let config_path = get_journal_config_path(&resolved.journal_path);
        let owner = json!({"providers":{"active":{"provider":"local","model":LOCAL_MODEL}}});
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(&config_path, serde_json::to_vec(&owner).unwrap()).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &below_bar_check;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::LocalProviderUnavailable.as_str())
        );
        let config: Value = serde_json::from_slice(&fs::read(config_path).unwrap()).unwrap();
        assert_eq!(config["providers"]["active"], owner["providers"]["active"]);
        drop(setup);
        assert!(runner.requests.is_empty(), "bootstrap must not run");

        // A different provider stays:
        let (args, resolved, root, home) = fixture("brain-owner-remote-mac", &[]);
        let config_path = get_journal_config_path(&resolved.journal_path);
        let owner_remote = json!({"providers":{"active":{"provider":"remote"}}});
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(&config_path, serde_json::to_vec(&owner_remote).unwrap()).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &below_bar_check;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::ProviderAlreadyConfigured.as_str())
        );
        let config: Value = serde_json::from_slice(&fs::read(config_path).unwrap()).unwrap();
        assert_eq!(
            config["providers"]["active"],
            owner_remote["providers"]["active"]
        );
        assert!(runner.requests.is_empty());
    }

    #[test]
    fn brain_leaves_thinking_unchosen_when_the_host_cannot_run_local() {
        let unavailable = FixedCheck(LocalProviderReadiness::Unavailable);
        for (name, flags) in [
            ("brain-no-gpu", &[][..]),
            ("brain-no-gpu-skip", &["--skip-brain"][..]),
        ] {
            let (args, resolved, root, home) = fixture(name, flags);
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            setup.check_report_builder = &unavailable;
            let result = step_brain(&mut setup).unwrap();
            assert_eq!(result.status, StepStatus::Skipped, "{name}");
            let config_path = get_journal_config_path(&resolved.journal_path);
            let active = fs::read(&config_path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                .and_then(|config| config.pointer("/providers/active").cloned());
            assert_eq!(active, None, "{name}: no provider is chosen for the owner");
            assert!(runner.requests.is_empty(), "{name}: bootstrap must not run");
        }
    }

    #[test]
    fn brain_keeps_local_default_when_only_the_bootstrap_is_blocked() {
        let blocked = FixedCheck(LocalProviderReadiness::BootstrapBlocked);
        let (args, resolved, root, home) = fixture("brain-bootstrap-blocked", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &blocked;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::LocalProviderUnavailable.as_str())
        );
        let config: Value = serde_json::from_slice(
            &fs::read(get_journal_config_path(&resolved.journal_path)).unwrap(),
        )
        .unwrap();
        assert!(
            config["providers"].get("active").is_none() || config["providers"]["active"].is_null()
        );
        assert!(runner.requests.is_empty());
    }

    #[test]
    fn brain_keeps_an_owner_chosen_local_provider_on_a_host_without_a_gpu() {
        let unavailable = FixedCheck(LocalProviderReadiness::Unavailable);
        let (args, resolved, root, home) = fixture("brain-owner-local", &[]);
        let config_path = get_journal_config_path(&resolved.journal_path);
        let owner = json!({"providers":{"active":{"provider":"local","model":LOCAL_MODEL}}});
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(&config_path, serde_json::to_vec(&owner).unwrap()).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.check_report_builder = &unavailable;
        let result = step_brain(&mut setup).unwrap();
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::LocalProviderUnavailable.as_str())
        );
        let config: Value = serde_json::from_slice(&fs::read(config_path).unwrap()).unwrap();
        assert_eq!(config["providers"]["active"], owner["providers"]["active"]);
        assert!(runner.requests.is_empty());
    }

    #[test]
    fn brain_preserves_owner_provider_and_rejects_malformed_provider_shape() {
        for (name, config, reason) in [
            (
                "brain-owner",
                json!({"providers":{"active":{"provider":"remote"}}}),
                SkipReason::ProviderAlreadyConfigured,
            ),
            (
                "brain-malformed",
                json!({"providers":"bad"}),
                SkipReason::ProviderConfigUnexpectedShape,
            ),
        ] {
            let (args, resolved, root, home) = fixture(name, &[]);
            let config_path = get_journal_config_path(&resolved.journal_path);
            fs::create_dir_all(config_path.parent().unwrap()).unwrap();
            fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let result = step_brain(&mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ))
            .unwrap();
            assert_eq!(result.status, StepStatus::Skipped);
            assert_eq!(result.reason.as_deref(), Some(reason.as_str()));
            assert_eq!(
                serde_json::from_slice::<Value>(&fs::read(config_path).unwrap()).unwrap(),
                config
            );
        }
    }
    #[cfg(not(target_os = "macos"))]
    // Exercises Unix shell provisioning; Windows exposes native executables.
    #[cfg(unix)]
    #[test]
    fn wrapper_shell_path_refusal_is_failed_and_worktree_still_provisions_path() {
        let (args, resolved, root, home) = fixture("wrapper-warning", &[]);
        fs::create_dir_all(root.join("repo")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.journal_path = root.join("bad$journal");
        let warning = step_wrapper(&mut setup).unwrap();
        assert_eq!(warning.status, StepStatus::Failed);
        assert_eq!(
            serde_json::to_value(&warning).unwrap()["error"],
            json!({
                "code": "wrapper_provision_failed",
                "message": format!(
                    "could not provision the solstone wrapper at {} (WrapperError: journal path contains shell-active character '$': {:?})",
                    home.join(".local/bin").display(),
                    root.join("bad$journal").to_string_lossy(),
                ),
                "details": "fix permissions on ~/.local/bin and re-run `solstone journal setup`, or invoke solstone directly from the runtime",
                "exit_code": 1,
            })
        );
        fs::write(root.join("repo/.git"), "gitdir: x").unwrap();
        fs::write(home.join(".bashrc"), "# rc\n").unwrap();
        setup.journal_path = root.join("journal");
        let okay = step_wrapper(&mut setup).unwrap();
        assert_eq!(okay.status, StepStatus::Ok);
        assert!(!home.join(".local/bin/solstone").exists());
        assert!(
            fs::read_to_string(home.join(".bashrc"))
                .unwrap()
                .contains(".local/bin")
        );
    }

    #[cfg(not(target_os = "macos"))]
    // Exercises Unix shell provisioning; Windows exposes native executables.
    #[cfg(unix)]
    #[test]
    fn skip_path_provisions_wrappers_without_touching_login_files() {
        let (args, resolved, root, home) = fixture("wrapper-skip-path", &["--skip-path"]);
        fs::create_dir_all(root.join("bin")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_wrapper(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        assert!(!home.join(".local/bin/journal").exists());
        assert!(home.join(".local/bin/solstone").exists());
        for login_file in [".profile", ".bashrc", ".zshrc", ".config/fish/config.fish"] {
            assert!(
                !home.join(login_file).exists(),
                "--skip-path must not create {login_file}"
            );
        }
    }

    /// A mac gets no wrappers and no login-file edits from setup, even without
    /// `--skip-wrapper`: the journal app's admin terminal provides the commands.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_mac_writes_no_wrappers_and_edits_no_login_files() {
        let (args, resolved, root, home) = fixture("wrapper-mac", &[]);
        fs::create_dir_all(root.join("bin")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_wrapper(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::MacAppOwnsCommands.as_str())
        );
        assert!(!home.join(".local/bin").exists());
        for login_file in [".profile", ".bashrc", ".zshrc", ".config/fish/config.fish"] {
            assert!(
                !home.join(login_file).exists(),
                "setup created {login_file}"
            );
        }
    }

    /// Journal.app always passes `--skip-wrapper`, so a V1 launcher it finds would
    /// otherwise keep answering as the old version for good.
    #[cfg(unix)]
    #[test]
    fn skip_wrapper_retires_recognized_v1_launchers_only_when_replacing_v1() {
        use std::os::unix::fs::PermissionsExt;
        let (args, resolved, root, home) = fixture("wrapper-skip-retire", &["--skip-wrapper"]);
        let home = fs::canonicalize(&home).unwrap();
        let generation = home
            .join("Library/Application Support/sol/runtime/1.4.16_py20260601_0123456789abcdef/bin");
        let public_bin = home.join(".local/bin");
        fs::create_dir_all(&generation).unwrap();
        fs::create_dir_all(&public_bin).unwrap();
        for command in ["sol", "journal"] {
            let target = generation.join(command);
            fs::write(&target, "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
            let public = public_bin.join(command);
            fs::write(
                &public,
                format!(
                    "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
                    target.display()
                ),
            )
            .unwrap();
            fs::set_permissions(&public, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);

        // Not replacing V1: skipped, and nothing is touched.
        let result = step_wrapper(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert!(public_bin.join("journal").exists() && public_bin.join("sol").exists());

        // Replacing V1: still skipped, but the recognized launchers are retired,
        // backed up, and no V2 wrapper is written in their place.
        let mut ctx = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        ctx.legacy_replacement = true;
        let result = step_wrapper(&mut ctx).unwrap();
        assert_eq!(result.status, StepStatus::Skipped);
        assert_eq!(
            result.reason.as_deref(),
            Some(SkipReason::SkipWrapper.as_str())
        );
        for command in ["sol", "journal", "solstone"] {
            assert!(!public_bin.join(command).exists(), "{command} must be gone");
        }
        assert_eq!(
            fs::read_dir(root.join("wrapper-backups")).unwrap().count(),
            2
        );
        assert_eq!(
            result.notes.len(),
            1,
            "the manifest keeps a trace of the retirement"
        );
    }

    /// The cleanup is optional: when it cannot complete, setup still finishes and
    /// the launchers are left exactly as found.
    #[cfg(unix)]
    #[test]
    fn skip_wrapper_retirement_failure_is_a_warning_not_a_failed_setup() {
        use std::os::unix::fs::PermissionsExt;
        let (args, resolved, root, home) = fixture("wrapper-skip-retire-warn", &["--skip-wrapper"]);
        let home = fs::canonicalize(&home).unwrap();
        let generation = home
            .join("Library/Application Support/sol/runtime/1.4.16_py20260601_0123456789abcdef/bin");
        let public_bin = home.join(".local/bin");
        fs::create_dir_all(&generation).unwrap();
        fs::create_dir_all(&public_bin).unwrap();
        let target = generation.join("journal");
        fs::write(&target, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        let public = public_bin.join("journal");
        let body = format!(
            "#!/bin/sh\n# managed-version: app-owned-child\nexec '{}' \"$@\"\n",
            target.display()
        );
        fs::write(&public, &body).unwrap();
        fs::set_permissions(&public, fs::Permissions::from_mode(0o755)).unwrap();
        // A regular file where the backup directory must be makes retirement fail.
        fs::write(root.join("wrapper-backups"), "not a directory").unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut ctx = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        ctx.legacy_replacement = true;

        let result = step_wrapper(&mut ctx).unwrap();

        assert_eq!(result.status, StepStatus::Warning);
        assert!(matches!(
            result.error,
            Some(StepErrorPayload::WrapperWarning(_))
        ));
        assert_eq!(fs::read_to_string(&public).unwrap(), body);
    }

    /// A degraded optional asset must not cost the owner their whole journal.
    ///
    /// `InstallModels` runs third of eight. When it halted the run, a brand-new
    /// install ended with no wrappers, no unit and no service — observed on the
    /// an owner's machine, where setup aborted with
    /// `install_models failed: … CED assets are unavailable` and only
    /// `--skip-models` got through. Setup must finish building the journal and
    /// still report the failure.
    #[test]
    fn install_models_failure_does_not_halt_setup_before_the_journal_is_usable() {
        // The steps that actually make a journal usable run after this one.
        let models = ALL_STEP_NAMES
            .iter()
            .position(|name| *name == StepName::InstallModels)
            .expect("install_models is a setup step");
        for later in [StepName::Wrapper, StepName::Service, StepName::Brain] {
            let index = ALL_STEP_NAMES
                .iter()
                .position(|name| *name == later)
                .expect("step is in the canonical order");
            assert!(
                index > models,
                "{} runs after install_models, so halting there strands the owner",
                later.as_str()
            );
        }

        let (args, resolved, root, home) = fixture("models-continue", &[]);
        let mut runner = FakeRunner::new(vec![
            Ok(CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 9,
                stdout: String::new(),
                stderr: "CED assets are unavailable".into(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            }),
        ]);
        let mut prompt = Prompt(false);
        let specs = [
            StepSpec {
                name: StepName::Doctor,
                executor: Some(step_doctor),
                plan: plan_doctor,
            },
            StepSpec {
                name: StepName::InstallModels,
                executor: Some(step_install_models),
                plan: plan_install_models,
            },
            StepSpec {
                name: StepName::SkillsUser,
                executor: Some(step_skills_user),
                plan: plan_skills_user,
            },
            StepSpec {
                name: StepName::SkillsJournal,
                executor: Some(step_skills_journal),
                plan: plan_skills_journal,
            },
        ];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(
            outcome.ran_steps,
            vec![
                StepName::Doctor,
                StepName::InstallModels,
                StepName::SkillsUser,
                StepName::SkillsJournal
            ],
            "setup must keep going after a failed install_models"
        );
        // ...and must still report the failure rather than claiming success.
        assert_eq!(outcome.exit_code, INSTALL_MODELS_SETUP_FAILURE_EXIT_CODE);
    }

    /// The success path used to drop the subprocess's captured stdout
    /// entirely, so an owner-facing disclosure the verb printed (a model
    /// download notice) never reached the owner on the first-run path.
    #[test]
    fn install_models_success_surfaces_captured_stdout_as_notes() {
        let (args, resolved, root, home) = fixture("models-notes", &[]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: "  fetching acoustic model from example.origin  \n\nbundled asset included\n"
                .into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let result = step_install_models(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("install_models step runs");
        assert_eq!(result.status, StepStatus::Ok);
        assert_eq!(
            result.notes,
            vec![
                "fetching acoustic model from example.origin".to_owned(),
                "bundled asset included".to_owned(),
            ]
        );
        assert_eq!(runner.requests[0].timeout_seconds, None);
    }

    #[test]
    fn install_models_honors_an_explicit_timeout() {
        let (args, resolved, root, home) =
            fixture("models-explicit-timeout", &["--step-timeout-seconds", "45"]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        step_install_models(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("install_models step runs");
        assert_eq!(runner.requests[0].timeout_seconds, Some(45));
    }

    #[test]
    fn install_models_failure_still_uses_subprocess_failure_details() {
        let (args, resolved, root, home) = fixture("models-notes-failure", &[]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 9,
            stdout: "fetching acoustic model from example.origin".into(),
            stderr: "CED assets are unavailable".into(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let result = step_install_models(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("install_models step runs");
        assert_eq!(result.status, StepStatus::Failed);
        assert!(
            result.notes.is_empty(),
            "a failed step reports through its error, not notes"
        );
    }

    // Windows intentionally skips skill installation; keep the portable run-loop
    // aggregation exercised while Unix still calls the real skill adapters.
    fn fixture_skill_failure(_: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
        Ok(StepResult::failed(
            StepName::SkillsUser,
            Vec::new(),
            now(),
            StepError {
                code: ErrorCode::StepSubprocessFailed,
                message: "fixture skill failure".into(),
                details: SetupText::Diagnostic(String::new()),
                exit_code: 7,
            },
        ))
    }

    fn fixture_skill_success(_: &mut SetupContext<'_>) -> Result<StepResult, StepExecutionError> {
        Ok(StepResult::new(
            StepName::SkillsJournal,
            StepStatus::Ok,
            Vec::new(),
            now(),
        ))
    }

    #[test]
    fn skills_failures_continue_and_single_failure_uses_its_exit_code() {
        let (args, resolved, root, home) = fixture("aggregate", &[]);
        let mut runner = FakeRunner::new(vec![
            Ok(CommandOutput {
                exit_code: 0,
                stdout: "{}".into(),
                stderr: String::new(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 7,
                stdout: String::new(),
                stderr: "user failed".into(),
                timed_out: false,
            }),
            Ok(CommandOutput {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
            }),
        ]);
        let mut prompt = Prompt(false);
        let specs = [
            StepSpec {
                name: StepName::Doctor,
                executor: Some(step_doctor),
                plan: plan_doctor,
            },
            StepSpec {
                name: StepName::InstallModels,
                executor: Some(step_install_models),
                plan: plan_install_models,
            },
            StepSpec {
                name: StepName::SkillsUser,
                executor: Some(if cfg!(windows) {
                    fixture_skill_failure
                } else {
                    step_skills_user
                }),
                plan: plan_skills_user,
            },
            StepSpec {
                name: StepName::SkillsJournal,
                executor: Some(if cfg!(windows) {
                    fixture_skill_success
                } else {
                    step_skills_journal
                }),
                plan: plan_skills_journal,
            },
        ];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(outcome.exit_code, 7);
        assert_eq!(
            outcome.ran_steps,
            vec![
                StepName::Doctor,
                StepName::InstallModels,
                StepName::SkillsUser,
                StepName::SkillsJournal
            ]
        );
    }
    #[test]
    fn force_reruns_prior_ok_step() {
        let (args, resolved, root, home) = fixture("force", &["--force"]);
        fs::create_dir_all(&resolved.journal_path).unwrap();
        fs::write(resolved.journal_path.join("present"), "x").unwrap();
        let mut old = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
        old.steps.push(
            json!({"name":"doctor","status":"ok","paths":[resolved.journal_path.join("present")]}),
        );
        write_manifest(&manifest_path(&resolved.journal_path), &old);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: "{}".into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let specs = [StepSpec {
            name: StepName::Doctor,
            executor: Some(step_doctor),
            plan: plan_doctor,
        }];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(doctor_runs(&runner), 1);
    }

    #[test]
    fn prior_ok_step_is_skipped_without_force() {
        let (args, resolved, root, home) = fixture("skip", &[]);
        fs::create_dir_all(&resolved.journal_path).unwrap();
        fs::write(resolved.journal_path.join("present"), "x").unwrap();
        let mut old = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
        old.steps.push(
            json!({"name":"doctor","status":"ok","paths":[resolved.journal_path.join("present")]}),
        );
        write_manifest(&manifest_path(&resolved.journal_path), &old);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let specs = [StepSpec {
            name: StepName::Doctor,
            executor: Some(step_doctor),
            plan: plan_doctor,
        }];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(doctor_runs(&runner), 0);
    }

    #[test]
    fn unhandled_executor_error_is_a_fixed_exit_one_failure() {
        let (args, resolved, root, home) = fixture("unhandled", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let error = |_context: &mut SetupContext<'_>| {
            Err(StepExecutionError::Unhandled {
                message: "broken seam".into(),
            })
        };
        let specs = [StepSpec {
            name: StepName::Doctor,
            executor: Some(error),
            plan: plan_doctor,
        }];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(outcome.exit_code, 1);
        let manifest = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        assert_eq!(
            manifest.steps[0]["error"]["code"],
            "setup_unhandled_exception"
        );
    }

    #[test]
    fn doctor_jsonl_forwards_only_the_documented_doctor_events() {
        let (args, resolved, root, home) = fixture("doctor-jsonl", &["--jsonl"]);
        let stdout = concat!(
            "{\"event\":\"doctor.started\"}\n",
            "not-json\n",
            "{\"event\":\"other\"}\n",
            "{\"event\":\"check.completed\"}\n",
            "{\"event\":\"doctor.completed\",\"status\":\"ok\"}\n"
        );
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut recorder = Recorder::default();
        let result = step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut recorder),
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        assert_eq!(recorder.0.borrow().len(), 5);
    }
    #[test]
    fn doctor_checks_the_journal_this_setup_is_for() {
        let (args, resolved, root, home) = fixture("doctor-journal", &["--jsonl"]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: "{\"event\":\"doctor.completed\",\"status\":\"ok\"}\n".into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(
            runner.requests[0].env,
            vec![(
                "SOLSTONE_JOURNAL".to_owned(),
                resolved.journal_path.to_string_lossy().into_owned()
            )]
        );
    }

    #[test]
    fn a_silent_doctor_is_stopped_naming_where_it_was() {
        let (args, resolved, root, home) = fixture("doctor-silent", &["--jsonl"]);
        let stderr = format!(
            "{DOCTOR_PROGRESS_PREFIX}0.0s checking disk_space\n\
             {DOCTOR_PROGRESS_PREFIX}0.1s checking default_stt\n\
             {DOCTOR_PROGRESS_PREFIX}5.1s verifying lib/model.gguf: 40 of 897 MB\n"
        );
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: String::new(),
            stderr: stderr.clone(),
            timed_out: true,
        })]);
        let mut prompt = Prompt(false);
        let result = step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        // Doctor may run past the silence bound while it keeps reporting.
        let request = &runner.requests[0];
        assert_eq!(request.idle_timeout_seconds, Some(DOCTOR_SILENCE_SECONDS));
        assert!(request.timeout_seconds > request.idle_timeout_seconds);
        let Some(StepErrorPayload::Failure(error)) = &result.error else {
            panic!("doctor did not fail: {result:?}");
        };
        assert_eq!(error.code, ErrorCode::DoctorTimeout);
        assert_eq!(
            error.details.render(solstone_core_window_catalog::ENGLISH),
            stderr
        );
    }

    #[test]
    fn a_failed_doctor_explains_itself_without_its_progress_lines() {
        let (args, resolved, root, home) = fixture("doctor-blocker", &[]);
        let report = "{\"checks\":[{\"name\":\"writable\",\"status\":\"fail\"}]}";
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: report.into(),
            stderr: format!("{DOCTOR_PROGRESS_PREFIX}0.0s checking writable\n"),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let result = step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error)) = &result.error else {
            panic!("doctor did not fail: {result:?}");
        };
        assert_eq!(error.code, ErrorCode::DoctorFailed);
        assert_eq!(
            error.details.render(solstone_core_window_catalog::ENGLISH),
            report
        );
    }

    #[test]
    fn doctor_jsonl_records_failed_blocker_and_advisory_execution_errors_in_details() {
        let (args, resolved, root, home) = fixture("doctor-jsonl-fail", &["--jsonl"]);
        let stdout = concat!(
            "{\"event\":\"doctor.started\"}\n",
            "{\"event\":\"check.completed\",\"name\":\"disk_space\",\"severity\":\"advisory\",\"status\":\"warning\",\"detail\":\"disk low\",\"fix\":\"free space\",\"execution_error\":null}\n",
            "{\"event\":\"check.completed\",\"name\":\"optional_helper\",\"severity\":\"advisory\",\"status\":\"failed\",\"detail\":\"optional helper unavailable\",\"fix\":\"\",\"execution_error\":null}\n",
            "{\"event\":\"check.completed\",\"name\":\"vad_runtime_ready\",\"severity\":\"blocker\",\"status\":\"failed\",\"detail\":\"VAD runtime probe timed out after 60s\",\"fix\":\"restart the journal\",\"execution_error\":null}\n",
            "{\"event\":\"doctor.completed\",\"status\":\"failed\"}\n"
        );
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: stdout.into(),
            stderr: format!("{DOCTOR_PROGRESS_PREFIX}0.1s checking vad_runtime_ready\n"),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let result = step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error)) = &result.error else {
            panic!("doctor did not fail: {result:?}");
        };
        assert_eq!(error.code, ErrorCode::DoctorFailed);
        let details = error.details.render(solstone_core_window_catalog::ENGLISH);
        assert_eq!(
            details,
            "vad_runtime_ready: VAD runtime probe timed out after 60s (restart the journal)"
        );
        assert!(!details.contains("disk_space"));
        assert!(!details.contains("optional_helper"));

        // Advisory check with real wire-shape execution_error JSON object is a blocking
        // failure, and its summary survives even when stderr exceeds 8 KiB.
        let (args2, resolved2, root2, home2) = fixture("doctor-jsonl-exec-err", &["--jsonl"]);
        let stdout2 = concat!(
            "{\"event\":\"check.completed\",\"name\":\"default_stt_ready\",\"severity\":\"advisory\",\"status\":\"failed\",\"detail\":\"\",\"fix\":\"\",\"execution_error\":{\"type\":\"panic\",\"message\":\"runner panicked\"}}\n",
            "{\"event\":\"doctor.completed\",\"status\":\"failed\"}\n"
        );
        let mut runner2 = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: stdout2.into(),
            stderr: "x".repeat(10_000),
            timed_out: false,
        })]);
        let mut prompt2 = Prompt(false);
        let result2 = step_doctor(&mut context(
            &args2,
            &resolved2,
            &root2,
            &home2,
            &mut runner2,
            &mut prompt2,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error2)) = &result2.error else {
            panic!("doctor did not fail: {result2:?}");
        };
        let details2 = error2.details.render(solstone_core_window_catalog::ENGLISH);
        assert!(details2.len() <= 8192, "details must stay bounded");
        assert!(
            details2.starts_with("default_stt_ready: runner panicked\n"),
            "failed check summary must survive >8 KiB stderr: {details2}"
        );
        assert!(details2.contains('x'));

        // Advisory execution_error with blank detail + empty stderr records check name and error message.
        let mut runner3 = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: stdout2.into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt3 = Prompt(false);
        let result3 = step_doctor(&mut context(
            &args2,
            &resolved2,
            &root2,
            &home2,
            &mut runner3,
            &mut prompt3,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error3)) = &result3.error else {
            panic!("doctor did not fail: {result3:?}");
        };
        assert_eq!(
            error3.details.render(solstone_core_window_catalog::ENGLISH),
            "default_stt_ready: runner panicked"
        );

        // Advisory execution_error with populated detail prefers detail over execution_error.message.
        let stdout4 = concat!(
            "{\"event\":\"check.completed\",\"name\":\"default_stt_ready\",\"severity\":\"advisory\",\"status\":\"failed\",\"detail\":\"speech check could not finish\",\"fix\":\"try again\",\"execution_error\":{\"type\":\"timeout\",\"message\":\"raw timeout\"}}\n",
            "{\"event\":\"doctor.completed\",\"status\":\"failed\"}\n"
        );
        let mut runner4 = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: stdout4.into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt4 = Prompt(false);
        let result4 = step_doctor(&mut context(
            &args2,
            &resolved2,
            &root2,
            &home2,
            &mut runner4,
            &mut prompt4,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error4)) = &result4.error else {
            panic!("doctor did not fail: {result4:?}");
        };
        assert_eq!(
            error4.details.render(solstone_core_window_catalog::ENGLISH),
            "default_stt_ready: speech check could not finish (try again)"
        );

        // doctor.completed failed with no check.completed lines and empty stderr yields empty details.
        let mut runner5 = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: "{\"event\":\"doctor.completed\",\"status\":\"failed\"}\n".into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt5 = Prompt(false);
        let result5 = step_doctor(&mut context(
            &args2,
            &resolved2,
            &root2,
            &home2,
            &mut runner5,
            &mut prompt5,
            None,
        ))
        .unwrap();
        let Some(StepErrorPayload::Failure(error5)) = &result5.error else {
            panic!("doctor did not fail: {result5:?}");
        };
        assert_eq!(
            error5.details.render(solstone_core_window_catalog::ENGLISH),
            ""
        );
    }

    #[test]
    fn doctor_jsonl_emits_advisory_warning_fields() {
        let (args, resolved, root, home) = fixture("doctor-advisory", &["--jsonl"]);
        let stdout = concat!(
            "{\"event\":\"check.completed\",\"severity\":\"advisory\",\"status\":\"warning\",\"detail\":\"disk low\",\"fix\":\"free space\"}\n",
            "{\"event\":\"doctor.completed\",\"status\":\"ok\"}\n"
        );
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        step_doctor(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut recorder),
        ))
        .unwrap();
        let events = recorder.0.borrow();
        let (_, fields) = events
            .iter()
            .find(|(event, _)| *event == EventType::StepWarning)
            .unwrap();
        assert_eq!(fields["step"], "doctor");
        assert_eq!(fields["text"], "disk low");
        assert_eq!(fields["fix_hint"], "free space");
    }
    #[test]
    fn journal_persisted_match_keeps_user_config_and_bootstraps_config() {
        let (args, resolved, root, home) = fixture("journal-match", &[]);
        fs::create_dir_all(config_path(&home).parent().unwrap()).unwrap();
        let existing = format!(
            "journal = {}\nother = \"keep\"\n",
            serde_json::to_string(&resolved.journal_path.to_string_lossy()).unwrap()
        );
        fs::write(config_path(&home), &existing).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        assert_eq!(fs::read_to_string(config_path(&home)).unwrap(), existing);
        assert!(get_journal_config_path(&resolved.journal_path).is_file());
    }

    #[test]
    fn a_created_journal_starts_closed_and_an_existing_one_keeps_its_choice() {
        let local_access = |resolved: &ResolvedSetup| {
            read_journal_config(&resolved.journal_path)
                .unwrap()
                .config
                .unwrap()
                .get("local_access")
                .cloned()
        };
        let run = |args, resolved, root, home| {
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            step_journal(&mut context(
                args,
                resolved,
                root,
                home,
                &mut runner,
                &mut prompt,
                None,
            ))
            .expect("journal step");
        };

        let (args, resolved, root, home) = fixture("journal-created-closed", &[]);
        assert!(!non_empty_journal(&resolved.journal_path));
        run(&args, &resolved, &root, &home);
        assert_eq!(local_access(&resolved), Some(json!({ "open": false })));
        // Setup again over the journal it made: still the owner's to change.
        mutate_journal_config(&resolved.journal_path, LockOptions::default(), |config| {
            config.insert("local_access".into(), json!({ "open": true }));
            JournalConfigMutation {
                changed: true,
                value: (),
            }
        })
        .unwrap();
        run(&args, &resolved, &root, &home);
        assert_eq!(local_access(&resolved), Some(json!({ "open": true })));

        // Set up before this release, no choice saved: nothing changes.
        let (args, resolved, root, home) =
            fixture("journal-existing-open", &["--accept-existing-journal"]);
        fs::create_dir_all(resolved.journal_path.join("config")).unwrap();
        fs::write(
            resolved.journal_path.join("config/journal.json"),
            r#"{"setup":{"completed_at":1}}"#,
        )
        .unwrap();
        run(&args, &resolved, &root, &home);
        assert_eq!(local_access(&resolved), None);
    }

    #[cfg(unix)]
    #[test]
    fn existing_journal_converges_retired_log_aliases() {
        let (args, resolved, root, home) =
            fixture("journal-legacy-alias", &["--accept-existing-journal"]);
        fs::create_dir_all(resolved.journal_path.join("config")).expect("existing journal config");
        let alias = resolved.journal_path.join("health/heartbeat.log");
        fs::create_dir_all(alias.parent().expect("health directory")).expect("health directory");
        symlink(
            "../chronicle/20240101/health/launch-1_heartbeat.log",
            &alias,
        )
        .expect("retired managed-process alias");
        assert!(
            non_empty_journal(&resolved.journal_path),
            "the pre-creation journal is classified as existing"
        );

        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("existing journal setup");

        assert_eq!(result.status, StepStatus::Ok);
        assert!(
            alias.symlink_metadata().is_err(),
            "retired alias was removed"
        );
    }

    #[test]
    fn existing_journal_removes_retired_support_state() {
        let (args, resolved, root, home) = fixture(
            "journal-retired-support-state",
            &["--accept-existing-journal"],
        );
        let portal = resolved.journal_path.join("apps/support/portal");
        fs::create_dir_all(resolved.journal_path.join("config"))
            .expect("existing journal config directory");
        fs::create_dir_all(&portal).expect("retired portal state directory");
        fs::write(portal.join("keypair.pem"), "retired private key").expect("retired private key");

        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("existing journal setup");

        assert!(!portal.exists(), "retired support portal state was removed");
    }

    #[test]
    fn fresh_journal_does_not_create_legacy_alias_namespaces() {
        let (args, resolved, root, home) = fixture("journal-fresh-no-cleanup", &[]);
        assert!(!resolved.journal_path.exists(), "the journal starts absent");

        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .expect("fresh journal setup");

        for namespace in ["health", "chronicle", "talents", "agents"] {
            assert!(
                !resolved.journal_path.join(namespace).exists(),
                "fresh setup does not create {namespace} for legacy cleanup"
            );
        }
    }

    #[test]
    fn journal_fresh_write_preserves_user_settings_and_existing_journal_config() {
        let (args, resolved, root, home) = fixture("journal-fresh", &["--accept-existing-journal"]);
        fs::create_dir_all(config_path(&home).parent().unwrap()).unwrap();
        fs::write(config_path(&home), "other = \"drop\"\n").unwrap();
        fs::create_dir_all(resolved.journal_path.join("config")).unwrap();
        let config = get_journal_config_path(&resolved.journal_path);
        fs::write(&config, "{\"known\":\"existing\"}").unwrap();
        let before = fs::read(&config).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        let user_config = read_user_config(&config_path(&home));
        assert_eq!(user_config.len(), 2);
        assert_eq!(user_config.get("other").map(String::as_str), Some("drop"));
        assert_eq!(
            user_config.get("journal").map(String::as_str),
            Some(resolved.journal_path.to_string_lossy().as_ref())
        );
        assert_eq!(fs::read(&config).unwrap(), before);
    }
    #[test]
    fn journal_dead_end_retains_prior_manifest_entries() {
        let (args, resolved, root, home) = fixture("dead-end", &[]);
        fs::create_dir_all(resolved.journal_path.join("config")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let ok = |context: &mut SetupContext<'_>| {
            Ok(StepResult::new(
                StepName::Doctor,
                StepStatus::Ok,
                Vec::new(),
                (context.now)(),
            ))
        };
        let specs = [
            StepSpec {
                name: StepName::Doctor,
                executor: Some(ok),
                plan: plan_doctor,
            },
            StepSpec {
                name: StepName::Journal,
                executor: Some(step_journal),
                plan: plan_journal,
            },
        ];
        let outcome = run_setup(
            &mut context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            ),
            &specs,
        );
        assert_eq!(outcome.exit_code, 2);
        let dead_end = outcome.dead_end.unwrap();
        assert_eq!(dead_end.step_name, Some(StepName::Journal));
        assert_eq!(dead_end.error_code, Some(ErrorCode::JournalExistingBlocked));
        let journal = solstone_executable(&root.join("bin"));
        assert!(dead_end.message.contains(&format!(
            "'{}' journal setup --accept-existing-journal",
            journal.display()
        )));
        let manifest = read_manifest(&manifest_path(&resolved.journal_path)).unwrap();
        assert_eq!(manifest.steps.len(), 1);
        assert_eq!(manifest.completed_at, None);
    }

    #[test]
    fn journal_file_dead_end_carries_the_reference_error_code() {
        let (args, resolved, root, home) = fixture("journal-file", &[]);
        fs::create_dir_all(resolved.journal_path.parent().unwrap()).unwrap();
        fs::write(&resolved.journal_path, "not a directory").unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let error = step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap_err();
        assert_eq!(
            error,
            StepExecutionError::DeadEnd {
                message: format!(
                    "expected a directory at {}; got a regular file. Re-run with --journal <other-path>.",
                    resolved.journal_path.display()
                ),
                exit_code: 2,
                step_name: Some(StepName::Journal),
                error_code: Some(ErrorCode::JournalDirInvalid)
            }
        );
    }

    #[test]
    fn tail_handles_a_multibyte_truncation_boundary() {
        let value = format!("{}😀{}", "a".repeat(8190), "b".repeat(8189));
        let output = tail(&value);
        assert!(output.is_char_boundary(0));
        assert!(!output.is_empty());
    }

    #[test]
    fn persisted_journal_match_trims_and_canonicalizes_existing_paths() {
        let (args, mut resolved, root, home) = fixture("canonical-match", &[]);
        let journal = root.join("journal/sub");
        fs::create_dir_all(&journal).unwrap();
        resolved.journal_path = journal.clone().canonicalize().unwrap();
        fs::create_dir_all(config_path(&home).parent().unwrap()).unwrap();
        fs::write(
            config_path(&home),
            format!(
                "journal = {}\n",
                serde_json::to_string(&format!(
                    "  {}/./sub/../sub  ",
                    root.join("journal").display()
                ))
                .unwrap()
            ),
        )
        .unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        step_journal(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert!(runner.requests.is_empty());
        assert!(get_journal_config_path(&journal).is_file());
    }

    /// The plan is the surface whose whole job is telling an owner what a run
    /// would do with the arguments they just gave it, so every resolved value
    /// carries its provenance. This pins all four lines because the runtime
    /// honoured them while the rendering did not, and a narrowing that nothing
    /// fails on is the one that survives.
    #[test]
    fn plan_header_carries_every_resolved_value_with_its_source() {
        let (args, resolved, root, home) = fixture(
            "plan-header",
            &["--explain", "--port", "6000", "--variant", "cuda"],
        );
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let context = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let lines = render_plan(&context, false);

        assert_eq!(lines[0], "setup plan:");
        assert_eq!(lines[1], "  mode: explain");
        assert!(lines[2].starts_with("  journal: "), "{:?}", lines[2]);
        assert_eq!(lines[3], "  port: 6000 (cli)");
        assert_eq!(lines[4], "  variant: cuda (cli)");
        assert_eq!(lines[5], "  step_timeout_seconds: 1800 (default)");
        assert_eq!(lines[6], "  model download: no setup time limit (default)");
        assert_eq!(lines[7], "  source checkout: False");
    }

    #[test]
    fn skipped_wrapper_recovery_uses_the_binary_setup_ran() {
        let (args, resolved, root, home) = fixture("models-skip-wrapper", &["--skip-wrapper"]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let context = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let command = recovery_journal_command(&context);
        assert!(
            command.contains(
                &solstone_executable(&context.install_bin_dir)
                    .display()
                    .to_string()
            )
        );
        assert_ne!(command, "~/.local/bin/journal");
    }

    #[test]
    fn model_recovery_does_not_require_a_wrapper_installed_later() {
        let (args, resolved, root, home) = fixture("models-before-wrapper", &[]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let context = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let command = recovery_journal_command(&context);
        assert!(
            command.contains(
                &solstone_executable(&context.install_bin_dir)
                    .display()
                    .to_string()
            )
        );
        assert_ne!(command, "~/.local/bin/journal");
    }

    #[test]
    fn installer_transaction_leaves_receipt_recovery_to_bootstrap() {
        let (args, resolved, root, home) =
            fixture("models-installer-recovery", &["--installer-transaction"]);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let context = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let message = model_recovery_message(&context);
        assert!(message.contains("install-models --variant auto"));
        assert!(!message.contains("setup."));
    }

    #[cfg(unix)]
    fn write_app_owned_child_marker(path: &Path, target: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let escaped = target.to_string_lossy().replace('\'', "'\\''");
        fs::write(
            path,
            format!("#!/bin/sh\n# managed-version: app-owned-child\nexec '{escaped}' \"$@\"\n"),
        )
        .unwrap();
    }

    // Exercises Unix shell provisioning; Windows exposes native executables.
    #[cfg(unix)]
    #[test]
    fn native_probe_detects_macos_app_owned_child_marker_at_literal_sol_path() {
        let (args, resolved, root, home) = fixture("app-owned-child-probe", &[]);
        let runtime = root.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let target = runtime.join("child");
        fs::write(&target, "#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        }
        write_app_owned_child_marker(&home.join(".local/bin/sol"), &target);
        write_app_owned_child_marker(&home.join(".local/bin/journal"), &target);
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        assert!(native_already_keeps_journal_probe(&setup).unwrap());
        assert!(!home.join(".local/bin/solstone").exists());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn guard_of(setup: &SetupContext<'_>) -> GuardFields {
        GuardFields::from_binding(
            setup
                .installation_admission
                .as_ref()
                .expect("admission")
                .binding(),
        )
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn plant_legacy_journal(
        home: &Path,
        journal: &Path,
        sol_bin: &Path,
        guard: Option<&GuardFields>,
        version: u8,
    ) -> String {
        let path = home.join(".local/bin/journal");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let body = render_wrapper_version(
            WrapperCommand::LegacyJournal,
            journal,
            sol_bin,
            guard,
            version,
        )
        .unwrap();
        fs::write(&path, &body).unwrap();
        body
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn versioned_install_bin(root: &Path) -> (PathBuf, PathBuf) {
        let prefix = root.join("prefix");
        let version = prefix.join("versions/1.0.0-aaaaaaaaaaaa");
        fs::create_dir_all(version.join("bin")).unwrap();
        symlink("versions/1.0.0-aaaaaaaaaaaa", prefix.join("current")).unwrap();
        let current = prefix.join("current/bin");
        (prefix, current)
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn journal_backup_matches(root: &Path, body: &str) -> bool {
        let Ok(entries) = fs::read_dir(root.join("wrapper-backups")) else {
            return false;
        };
        entries.filter_map(Result::ok).any(|entry| {
            entry.file_name().to_string_lossy().contains("journal")
                && fs::read(entry.path()).ok().as_deref() == Some(body.as_bytes())
        })
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn wrapper_and_service_specs() -> [StepSpec; 2] {
        let specs = step_specs();
        [specs[5], specs[6]]
    }

    #[cfg(target_os = "linux")]
    fn write_unit(home: &Path, body: &str) -> PathBuf {
        let path = home.join(".config/systemd/user/solstone.service");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
        path
    }

    /// (a) A fresh setup writes the solstone wrapper and no journal wrapper.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn fresh_setup_writes_the_solstone_wrapper_and_no_journal_wrapper() {
        let (args, resolved, root, home) = fixture("fresh-solstone-wrapper", &[]);
        fs::create_dir_all(root.join("bin")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let result = step_wrapper(&mut context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        ))
        .unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        assert!(home.join(".local/bin/solstone").is_file());
        assert!(!home.join(".local/bin/journal").exists());
        assert_eq!(
            result.paths,
            vec![home.join(".local/bin/solstone").display().to_string()]
        );
    }

    /// (b) Setup removes this installation's journal wrapper, and leaves a
    /// different installation's file byte-identical.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn setup_retires_this_installations_journal_wrapper_and_backs_it_up() {
        let removed = [
            "guarded-previous",
            "guarded-pruned",
            "stale-token",
            "unguarded-v7",
        ];
        for name in removed {
            let (args, resolved, root, home) = fixture(name, &[]);
            fs::create_dir_all(root.join("bin")).unwrap();
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            let guard = guard_of(&setup);
            let (journal, sol_bin, planted_guard, version) = match name {
                "guarded-previous" | "guarded-pruned" => (
                    resolved.journal_path.clone(),
                    root.join("old-version/bin/journal"),
                    Some(guard.clone()),
                    8,
                ),
                "stale-token" => {
                    let other = root.join("other-journal");
                    fs::create_dir_all(&other).unwrap();
                    let mut stale = guard.clone();
                    stale.journal_token = journal_token_from_path(&other).unwrap();
                    (other, root.join("old-version/bin/journal"), Some(stale), 8)
                }
                "unguarded-v7" => {
                    let (prefix, install_bin) = versioned_install_bin(&root);
                    setup.install_bin_dir = install_bin;
                    (
                        resolved.journal_path.clone(),
                        prefix.join("versions/0.9.0-bbbbbbbbbbbb/bin/journal"),
                        None,
                        7,
                    )
                }
                _ => unreachable!(),
            };
            let body =
                plant_legacy_journal(&home, &journal, &sol_bin, planted_guard.as_ref(), version);
            let result = step_wrapper(&mut setup).unwrap();
            assert_eq!(result.status, StepStatus::Ok, "{name}");
            assert!(!home.join(".local/bin/journal").exists(), "{name}");
            assert!(journal_backup_matches(&root, &body), "{name}");
            assert!(home.join(".local/bin/solstone").is_file(), "{name}");
        }

        for name in ["different-id", "different-generation"] {
            let (args, resolved, root, home) = fixture(name, &[]);
            fs::create_dir_all(root.join("bin")).unwrap();
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            let guard = guard_of(&setup);
            let (prefix, install_bin) = versioned_install_bin(&root);
            setup.install_bin_dir = install_bin;
            let mut other = guard.clone();
            if name == "different-id" {
                other.id = InstallationId::parse("ffeeddccbbaa99887766554433221100").unwrap();
            } else {
                other.generation = Generation::new(guard.generation.get() + 1).unwrap();
            }
            let sol_bin = prefix.join("versions/0.9.0-bbbbbbbbbbbb/bin/journal");
            let body =
                plant_legacy_journal(&home, &resolved.journal_path, &sol_bin, Some(&other), 8);
            let result = step_wrapper(&mut setup).unwrap();
            assert_eq!(result.status, StepStatus::Ok, "{name}");
            assert_eq!(
                fs::read_to_string(home.join(".local/bin/journal")).unwrap(),
                body,
                "{name}"
            );
            assert!(!journal_backup_matches(&root, &body), "{name}");
        }
    }

    /// (c) `--skip-service` still retires an owned journal wrapper.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn skip_service_still_retires_an_owned_journal_wrapper() {
        let (args, resolved, root, home) = fixture("skip-service-retire", &["--skip-service"]);
        fs::create_dir_all(root.join("bin")).unwrap();
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let guard = guard_of(&setup);
        let body = plant_legacy_journal(
            &home,
            &resolved.journal_path,
            &root.join("missing-version/bin/journal"),
            Some(&guard),
            8,
        );
        let result = step_wrapper(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        assert!(!home.join(".local/bin/journal").exists());
        assert!(journal_backup_matches(&root, &body));
    }

    /// (d) A unit that still execs `~/.local/bin/journal` keeps that wrapper
    /// until a later run sees a solstone start program.
    #[cfg(target_os = "linux")]
    #[test]
    fn legacy_unit_keeps_the_journal_wrapper_until_the_service_moves() {
        let (args, resolved, root, home) = fixture("legacy-unit-keep", &["--jsonl"]);
        fs::create_dir_all(root.join("bin")).unwrap();
        let legacy = format!(
            "[Service]\nExecStart={} start 6123\n",
            home.join(".local/bin/journal").display()
        );
        write_unit(&home, &legacy);
        let mut runner = FakeRunner::new(Vec::new()).rewrite_service_units(home.clone());
        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut recorder),
        );
        let guard = guard_of(&setup);
        let body = plant_legacy_journal(
            &home,
            &resolved.journal_path,
            &root.join("bin/journal"),
            Some(&guard),
            8,
        );
        let outcome = run_setup(&mut setup, &wrapper_and_service_specs());
        assert_eq!(outcome.exit_code, 0);
        let manifest = read_manifest(&setup.manifest_path).unwrap();
        let wrapper = manifest
            .steps
            .iter()
            .find(|step| step["name"] == "wrapper")
            .unwrap();
        assert_eq!(wrapper["status"], "warning");
        assert_eq!(
            wrapper["error"]["message"],
            "the service still starts through ~/.local/bin/journal"
        );
        assert_eq!(
            wrapper["paths"],
            json!([home.join(".local/bin/solstone").display().to_string()])
        );
        assert_eq!(
            fs::read_to_string(home.join(".local/bin/journal")).unwrap(),
            body
        );
        drop(setup);
        let install = runner
            .requests
            .iter()
            .find(|request| {
                request.args.get(1).map(String::as_str) == Some("service")
                    && request.args.get(2).map(String::as_str) == Some("install")
            })
            .unwrap();
        assert!(!install.args.iter().any(|arg| arg == "--port"));
        let unit = fs::read_to_string(home.join(".config/systemd/user/solstone.service")).unwrap();
        assert!(unit.contains(&home.join(".local/bin/solstone").display().to_string()));
        assert!(!unit.contains(&home.join(".local/bin/journal").display().to_string()));
        assert!(unit.contains("6123"));
        assert!(recorder.0.borrow().iter().any(|(event, fields)| {
            *event == EventType::SetupCompleted && fields["status"] == "ok"
        }));

        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut recorder),
        );
        let outcome = run_setup(&mut setup, &wrapper_and_service_specs());
        assert_eq!(outcome.exit_code, 0);
        assert!(!home.join(".local/bin/journal").exists());
        assert!(journal_backup_matches(&root, &body));
        let manifest = read_manifest(&setup.manifest_path).unwrap();
        let wrapper = manifest
            .steps
            .iter()
            .find(|step| step["name"] == "wrapper")
            .unwrap();
        assert_eq!(wrapper["status"], "ok");
        assert!(wrapper.get("error").is_none() || wrapper["error"].is_null());
        assert!(
            !wrapper["paths"]
                .as_array()
                .unwrap()
                .iter()
                .any(|path| path.as_str().unwrap().ends_with("/journal"))
        );

        let (args, resolved, root, home) =
            fixture("legacy-unit-skip-service", &["--jsonl", "--skip-service"]);
        fs::create_dir_all(root.join("bin")).unwrap();
        write_unit(
            &home,
            &format!(
                "[Service]\nExecStart={} start 6123\n",
                home.join(".local/bin/journal").display()
            ),
        );
        let mut runner = FakeRunner::new(Vec::new()).rewrite_service_units(home.clone());
        let mut prompt = Prompt(false);
        let setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let guard = guard_of(&setup);
        let body = plant_legacy_journal(
            &home,
            &resolved.journal_path,
            &root.join("bin/journal"),
            Some(&guard),
            8,
        );
        drop(setup);
        for _ in 0..2 {
            let mut prompt = Prompt(false);
            let mut recorder = FieldRecorder::default();
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                Some(&mut recorder),
            );
            let outcome = run_setup(&mut setup, &wrapper_and_service_specs());
            assert_eq!(outcome.exit_code, 0);
            assert_eq!(
                fs::read_to_string(home.join(".local/bin/journal")).unwrap(),
                body
            );
            let manifest_path = setup.manifest_path.clone();
            drop(setup);
            let manifest = read_manifest(&manifest_path).unwrap();
            assert_eq!(manifest.steps[0]["status"], "warning");
            assert!(recorder.0.borrow().iter().any(|(event, fields)| {
                *event == EventType::SetupCompleted && fields["status"] == "ok"
            }));
        }
        assert!(
            runner
                .requests
                .iter()
                .all(|request| request.args.get(2).map(String::as_str) != Some("install"))
        );
        assert_eq!(
            fs::read_to_string(home.join(".config/systemd/user/solstone.service")).unwrap(),
            format!(
                "[Service]\nExecStart={} start 6123\n",
                home.join(".local/bin/journal").display()
            )
        );
    }

    /// (e) A foreign, malformed, other-installation, or symlink journal file
    /// stays byte-identical and setup still succeeds.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn unrecognized_journal_files_stay_byte_identical() {
        for name in ["foreign", "malformed", "other-installation", "symlink"] {
            let (args, resolved, root, home) = fixture(name, &[]);
            fs::create_dir_all(root.join("bin")).unwrap();
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            let path = home.join(".local/bin/journal");
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let guard = guard_of(&setup);
            match name {
                "foreign" => fs::write(&path, "foreign wrapper\n").unwrap(),
                "malformed" => {
                    fs::write(&path, "#!/bin/sh\n# managed-version: 8\nnot a wrapper\n").unwrap()
                }
                "other-installation" => {
                    let mut other = guard.clone();
                    other.id = InstallationId::parse("ffeeddccbbaa99887766554433221100").unwrap();
                    plant_legacy_journal(
                        &home,
                        &resolved.journal_path,
                        &root.join("elsewhere/bin/journal"),
                        Some(&other),
                        8,
                    );
                }
                "symlink" => {
                    let target = root.join("elsewhere-journal");
                    fs::write(&target, "target bytes\n").unwrap();
                    symlink(&target, &path).unwrap();
                }
                _ => unreachable!(),
            }
            let before = fs::read(&path).unwrap();
            let symlink_before = path.symlink_metadata().unwrap().file_type().is_symlink();
            let result = step_wrapper(&mut setup).unwrap();
            assert_eq!(result.status, StepStatus::Ok, "{name}");
            assert!(home.join(".local/bin/solstone").is_file(), "{name}");
            if name == "symlink" {
                assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
                assert_eq!(
                    fs::read(root.join("elsewhere-journal")).unwrap(),
                    b"target bytes\n"
                );
                assert!(symlink_before);
            } else {
                assert_eq!(fs::read(&path).unwrap(), before, "{name}");
            }
        }
    }

    /// (f) A second run over an unrecognized or already-retired journal file
    /// does not run the service step when the canonical unit is healthy.
    #[cfg(target_os = "linux")]
    #[test]
    fn second_run_skips_service_when_the_canonical_unit_is_healthy() {
        for name in [
            "foreign",
            "malformed",
            "other-installation",
            "symlink",
            "owned",
        ] {
            let (args, resolved, root, home) = fixture(&format!("second-{name}"), &[]);
            fs::create_dir_all(root.join("bin")).unwrap();
            let unit = format!(
                "[Service]\nExecStart={} journal start 6123\n",
                home.join(".local/bin/solstone").display()
            );
            write_unit(&home, &unit);
            let mut runner = FakeRunner::new(Vec::new());
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            let path = home.join(".local/bin/journal");
            let guard = guard_of(&setup);
            let owned_body = if name == "owned" {
                Some(plant_legacy_journal(
                    &home,
                    &resolved.journal_path,
                    &root.join("old/bin/journal"),
                    Some(&guard),
                    8,
                ))
            } else {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                match name {
                    "foreign" => fs::write(&path, "foreign wrapper\n").unwrap(),
                    "malformed" => {
                        fs::write(&path, "#!/bin/sh\n# managed-version: 8\nnot a wrapper\n")
                            .unwrap()
                    }
                    "other-installation" => {
                        let mut other = guard.clone();
                        other.id =
                            InstallationId::parse("ffeeddccbbaa99887766554433221100").unwrap();
                        plant_legacy_journal(
                            &home,
                            &resolved.journal_path,
                            &root.join("elsewhere/bin/journal"),
                            Some(&other),
                            8,
                        );
                    }
                    "symlink" => {
                        let target = root.join("elsewhere-journal");
                        fs::write(&target, "target bytes\n").unwrap();
                        symlink(&target, &path).unwrap();
                    }
                    _ => unreachable!(),
                }
                None
            };
            let before = if name == "symlink" {
                None
            } else if path.is_file() {
                Some(fs::read(&path).unwrap())
            } else {
                None
            };
            run_setup(&mut setup, &wrapper_and_service_specs());
            drop(setup);
            let installs = |runner: &FakeRunner| {
                runner
                    .requests
                    .iter()
                    .filter(|request| {
                        request.args.get(1).map(String::as_str) == Some("service")
                            && request.args.get(2).map(String::as_str) == Some("install")
                    })
                    .count()
            };
            assert_eq!(installs(&runner), 1, "{name}");
            if let Some(body) = &owned_body {
                assert!(!path.exists(), "{name}");
                assert!(journal_backup_matches(&root, body), "{name}");
            }

            let mut ops = SequenceServiceOps {
                installed: VecDeque::from([true]),
                healthy: VecDeque::from([true]),
                restarts: 0,
                up: 0,
            };
            let mut prompt = Prompt(false);
            let mut setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                None,
            );
            setup.service_ops = &mut ops;
            run_setup(&mut setup, &wrapper_and_service_specs());
            let manifest_path = setup.manifest_path.clone();
            drop(setup);
            assert_eq!(installs(&runner), 1, "{name}");
            let manifest = read_manifest(&manifest_path).unwrap();
            let service = manifest
                .steps
                .iter()
                .find(|step| step["name"] == "service")
                .unwrap();
            assert_eq!(service["status"], "skipped", "{name}");
            assert_eq!(service["reason"], SkipReason::PriorRunOk.as_str(), "{name}");
            assert_eq!(
                fs::read_to_string(home.join(".config/systemd/user/solstone.service")).unwrap(),
                unit,
                "{name}"
            );
            if name == "owned" {
                assert!(!path.exists());
            } else if name == "symlink" {
                assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
                assert_eq!(
                    fs::read(root.join("elsewhere-journal")).unwrap(),
                    b"target bytes\n"
                );
            } else {
                assert_eq!(fs::read(&path).unwrap(), before.unwrap(), "{name}");
            }
        }
    }

    /// Port (1): an exact legacy unit on a non-default port is republished
    /// through solstone with that port, and the install argv omits `--port`.
    #[cfg(target_os = "linux")]
    #[test]
    fn legacy_unit_republish_keeps_its_port_without_passing_port() {
        let (args, resolved, root, home) = fixture("legacy-port", &[]);
        fs::create_dir_all(root.join("bin")).unwrap();
        write_unit(
            &home,
            &format!(
                "[Service]\nExecStart={} start 6123\n",
                home.join(".local/bin/journal").display()
            ),
        );
        let mut runner = FakeRunner::new(Vec::new()).rewrite_service_units(home.clone());
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let result = step_service(&mut setup).unwrap();
        assert_eq!(result.status, StepStatus::Ok);
        drop(setup);
        let install = &runner.requests[0];
        assert!(!install.args.iter().any(|arg| arg == "--port"));
        let unit = fs::read_to_string(home.join(".config/systemd/user/solstone.service")).unwrap();
        assert!(unit.contains(&format!(
            "ExecStart={} journal start 6123",
            home.join(".local/bin/solstone").display()
        )));
        assert!(!unit.contains(&home.join(".local/bin/journal").display().to_string()));
    }

    /// Port (2): an omitted `--port` keeps the installed port for the unit,
    /// doctor, and handed-off URL. An explicit `--port` wins.
    #[cfg(target_os = "linux")]
    #[test]
    fn omitted_port_keeps_the_installed_port_and_an_explicit_port_wins() {
        let (args, _, root, home) = fixture("installed-port", &[]);
        write_unit(
            &home,
            &format!(
                "[Service]\nExecStart={} journal start 6123\n",
                home.join(".local/bin/solstone").display()
            ),
        );
        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: root.join("cwd"),
            journal_env: Some(root.join("journal").to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let resolved = resolve_setup(&args, &resolution);
        assert_eq!(resolved.args_resolved["port"]["value"], 6123);
        assert_eq!(resolved.args_resolved["port"]["source"], "default");
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        assert_eq!(effective_port(&setup), 6123);
        let doctor = command_for_step(&setup, StepName::Doctor).unwrap();
        assert_eq!(doctor[doctor.len() - 2], "--port");
        assert_eq!(doctor.last().map(String::as_str), Some("6123"));
        let service = command_for_step(&setup, StepName::Service).unwrap();
        assert!(!service.iter().any(|arg| arg == "--port"));
        assert_eq!(
            journal_url(&resolved.journal_path, effective_port(&setup)),
            "http://localhost:6123"
        );
        fs::create_dir_all(resolved.journal_path.join("health")).unwrap();
        fs::write(resolved.journal_path.join("health/convey.port"), "7001\n").unwrap();
        assert_eq!(
            journal_url(&resolved.journal_path, effective_port(&setup)),
            "http://localhost:7001"
        );

        let (explicit, _, root, home) = fixture("explicit-port", &["--port", "5016"]);
        write_unit(
            &home,
            &format!(
                "[Service]\nExecStart={} journal start 6123\n",
                home.join(".local/bin/solstone").display()
            ),
        );
        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: root.join("cwd"),
            journal_env: Some(root.join("journal").to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let resolved = resolve_setup(&explicit, &resolution);
        assert_eq!(resolved.args_resolved["port"]["value"], 5016);
        assert_eq!(resolved.args_resolved["port"]["source"], "cli");
        let mut runner = FakeRunner::new(Vec::new());
        let mut prompt = Prompt(false);
        let setup = context(
            &explicit,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        assert_eq!(effective_port(&setup), 5016);
        let service = command_for_step(&setup, StepName::Service).unwrap();
        let port_at = service.iter().position(|arg| arg == "--port").unwrap();
        assert_eq!(service[port_at + 1], "5016");
    }

    #[test]
    fn skills_user_command_and_plan_use_platform_solstone_executable() {
        let (args, resolved, root, home) = fixture("skills-user-exec", &[]);
        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        let expected_bin = solstone_executable(&setup.install_bin_dir);
        let expected_bin_str = expected_bin.to_string_lossy().into_owned();
        let cmd = command_for_step(&setup, StepName::SkillsUser).unwrap();
        assert_eq!(cmd[0], expected_bin_str);
        assert_eq!(&cmd[1..], ["skills", "install", "--agent", "all"]);
        let plan_text = plan_skills_user(&setup);
        assert!(plan_text.contains(&expected_bin_str), "{plan_text}");

        let user_step = step_skills_user(&mut setup).expect("step_skills_user succeeds");
        assert_eq!(user_step.status, StepStatus::Ok);

        #[cfg(windows)]
        {
            let journal_step =
                step_skills_journal(&mut setup).expect("step_skills_journal skips on Windows");
            assert_eq!(journal_step.status, StepStatus::Skipped);
            assert_eq!(
                journal_step.reason.as_deref(),
                Some(SkipReason::WindowsAgentSkillsUnavailable.as_str())
            );
        }

        assert_eq!(runner.requests.len(), 1);
        assert_eq!(runner.requests[0].program, expected_bin);
        assert_eq!(
            runner.requests[0].args,
            vec!["skills", "install", "--agent", "all"]
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn skills_journal_collision_warning_surfaces_localized_and_keeps_setup_ok() {
        use solstone_core_skill_state::setup_failure::{
            DISPLAY_LOCALE_ENV, SetupSkillWarning, encode_warning,
        };

        let (args, resolved, root, home) = fixture("skills-journal-warning", &["--jsonl"]);
        let conflict_path = resolved.journal_path.join(".claude/skills/journal");
        let en_message = format!("kept what was already at {}", conflict_path.display());
        let en_fix = format!(
            "move {} aside if you want solstone's there, then run {}",
            conflict_path.display(),
            solstone_core_skill_state::project_install_command(&resolved.journal_path)
        );
        let fr_message = format!("entrées conservées à {}", conflict_path.display());
        let fr_fix = format!(
            "déplacez {} de côté puis exécutez {}",
            conflict_path.display(),
            solstone_core_skill_state::project_install_command(&resolved.journal_path)
        );
        let receipt = encode_warning(&SetupSkillWarning {
            skills_warning_v1: en_message.clone(),
            fix_hint: en_fix.clone(),
            locale: "fr".into(),
            display_message: fr_message.clone(),
            display_fix_hint: fr_fix.clone(),
        });

        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: receipt.clone(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut recorder = FieldRecorder::default();
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            Some(&mut recorder),
        );
        let result = run_skill_step_for_locale(
            &mut setup,
            StepName::SkillsJournal,
            vec![
                resolved.journal_path.join(".claude/skills"),
                resolved.journal_path.join(".agents/skills"),
            ],
            vec![
                "skills".into(),
                "install".into(),
                "--project".into(),
                resolved.journal_path.to_string_lossy().into_owned(),
                "--agent".into(),
                "all".into(),
            ],
            "fr",
        )
        .expect("skills_journal warning step runs");
        assert_eq!(result.status, StepStatus::Warning);
        assert!(matches!(
            result.error,
            Some(StepErrorPayload::SkillsWarning(_))
        ));

        // Serialized manifest record stays in English and prevents skipping on future runs.
        let serialized = serde_json::to_value(&result).expect("manifest entry serializes");
        assert_eq!(serialized["status"], "warning");
        assert_eq!(serialized["error"]["message"], en_message);
        assert_eq!(serialized["error"]["fix_hint"], en_fix);
        assert!(!can_skip(serialized.as_object()));

        // French JSONL event and terminal narration use the localized child display strings.
        emit_step_result_for_locale(&mut setup, &result, 12, "fr");
        drop(setup);
        assert_eq!(
            runner.requests[0].env,
            vec![
                (
                    "SOLSTONE_LOCALE".to_owned(),
                    solstone_core_window_catalog::ENGLISH.to_owned(),
                ),
                (DISPLAY_LOCALE_ENV.to_owned(), "fr".to_owned()),
            ]
        );
        let events = recorder.0.borrow();
        assert!(events.iter().any(|(event, fields)| {
            *event == EventType::StepCompleted
                && fields["step"] == "skills_journal"
                && fields["outcome"] == "ok"
        }));
        assert!(events.iter().any(|(event, fields)| {
            *event == EventType::StepWarning
                && fields["step"] == "skills_journal"
                && fields["text"] == fr_message
                && fields["fix_hint"] == fr_fix
        }));
        drop(events);
        let narrated = skills_warning_narration_lines(&result, "fr");
        assert_eq!(narrated.len(), 2);
        assert!(narrated[0].contains(&fr_message), "{narrated:?}");
        assert_eq!(narrated[1], fr_fix);

        // Locale mismatch fails open to English source while remaining StepStatus::Warning.
        let mut mismatch_recorder = FieldRecorder::default();
        {
            let mut mismatch_setup = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut runner,
                &mut prompt,
                Some(&mut mismatch_recorder),
            );
            emit_step_result_for_locale(&mut mismatch_setup, &result, 12, "de");
        }
        let mismatch_events = mismatch_recorder.0.borrow();
        assert!(mismatch_events.iter().any(|(event, fields)| {
            *event == EventType::StepWarning
                && fields["step"] == "skills_journal"
                && fields["text"] == en_message
                && fields["fix_hint"] == en_fix
        }));
        drop(mismatch_events);

        // Full run_setup with skills_journal warning completes ok with exit 0.
        let mut run_runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: receipt,
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut run_recorder = FieldRecorder::default();
        let specs = [StepSpec {
            name: StepName::SkillsJournal,
            executor: Some(step_skills_journal),
            plan: plan_skills_journal,
        }];
        let outcome = {
            let mut run_setup_ctx = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut run_runner,
                &mut prompt,
                Some(&mut run_recorder),
            );
            run_setup(&mut run_setup_ctx, &specs)
        };
        assert_eq!(outcome.exit_code, 0);
        let run_events = run_recorder.0.borrow();
        assert!(run_events.iter().any(|(event, fields)| {
            *event == EventType::StepWarning && fields["step"] == "skills_journal"
        }));
        assert!(run_events.iter().any(|(event, fields)| {
            *event == EventType::SetupCompleted && fields["status"] == "ok"
        }));
        drop(run_events);

        // Genuine failure control: nonzero exit still fails skills_journal and setup.
        let mut fail_runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 1,
            stdout: String::new(),
            stderr: "install failed on blocked .agents\n".into(),
            timed_out: false,
        })]);
        let mut fail_recorder = FieldRecorder::default();
        let fail_outcome = {
            let mut fail_ctx = context(
                &args,
                &resolved,
                &root,
                &home,
                &mut fail_runner,
                &mut prompt,
                Some(&mut fail_recorder),
            );
            run_setup(&mut fail_ctx, &specs)
        };
        assert_eq!(fail_outcome.exit_code, 1);
        let fail_events = fail_recorder.0.borrow();
        assert!(fail_events.iter().any(|(event, fields)| {
            *event == EventType::StepFailed && fields["step"] == "skills_journal"
        }));
        assert!(fail_events.iter().any(|(event, fields)| {
            *event == EventType::SetupCompleted && fields["status"] == "failed"
        }));
    }

    #[cfg(not(windows))]
    #[test]
    fn repair_step_reruns_skills_journal_past_prior_ok_manifest_and_honors_skip_skills() {
        let (args, resolved, root, home) = fixture("repair-skills-journal", &["--skip-service"]);
        let claude = resolved.journal_path.join(".claude/skills");
        let agents = resolved.journal_path.join(".agents/skills");
        let user_skill = home.join(".claude/skills/solstone/SKILL.md");
        fs::create_dir_all(&claude).unwrap();
        fs::create_dir_all(&agents).unwrap();
        fs::create_dir_all(user_skill.parent().unwrap()).unwrap();
        fs::write(&user_skill, "# solstone\n").unwrap();

        let mut prior = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
        prior.steps.push(json!({
            "name": "skills_user",
            "status": "ok",
            "paths": [user_skill],
        }));
        prior.steps.push(json!({
            "name": "skills_journal",
            "status": "ok",
            "paths": [&claude, &agents],
        }));
        write_manifest(&manifest_path(&resolved.journal_path), &prior);

        let mut runner = FakeRunner::new(vec![Ok(CommandOutput {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
        })]);
        let mut prompt = Prompt(false);
        let mut setup = context(
            &args,
            &resolved,
            &root,
            &home,
            &mut runner,
            &mut prompt,
            None,
        );
        setup.identity_guard_repair_steps = vec![
            StepName::Wrapper,
            StepName::Service,
            StepName::SkillsJournal,
        ];
        let specs = [
            StepSpec {
                name: StepName::SkillsUser,
                executor: Some(step_skills_user),
                plan: plan_skills_user,
            },
            StepSpec {
                name: StepName::SkillsJournal,
                executor: Some(step_skills_journal),
                plan: plan_skills_journal,
            },
        ];
        let outcome = run_setup(&mut setup, &specs);
        assert_eq!(outcome.exit_code, 0);
        // Only `skills_journal` invoked the subprocess; `skills_user` stayed skipped via prior OK.
        assert_eq!(runner.requests.len(), 1);
        assert!(
            runner.requests[0].args.iter().any(|arg| arg == "--project"),
            "{:?}",
            runner.requests[0].args
        );

        // `--skip-skills` still skips `skills_journal` even when forced by wrapper drift.
        let (skip_args, skip_resolved, skip_root, skip_home) = fixture(
            "repair-skills-journal-skip",
            &["--skip-service", "--skip-skills"],
        );
        let skip_claude = skip_resolved.journal_path.join(".claude/skills");
        let skip_agents = skip_resolved.journal_path.join(".agents/skills");
        fs::create_dir_all(&skip_claude).unwrap();
        fs::create_dir_all(&skip_agents).unwrap();
        let mut skip_prior = SetupManifest::initial(now(), "non_interactive".into(), Map::new());
        skip_prior.steps.push(json!({
            "name": "skills_journal",
            "status": "ok",
            "paths": [&skip_claude, &skip_agents],
        }));
        write_manifest(&manifest_path(&skip_resolved.journal_path), &skip_prior);
        let mut skip_runner = FakeRunner::new(Vec::new());
        let mut skip_setup = context(
            &skip_args,
            &skip_resolved,
            &skip_root,
            &skip_home,
            &mut skip_runner,
            &mut prompt,
            None,
        );
        skip_setup.identity_guard_repair_steps = vec![StepName::SkillsJournal];
        let skip_outcome = run_setup(&mut skip_setup, &specs[1..]);
        assert_eq!(skip_outcome.exit_code, 0);
        assert!(skip_runner.requests.is_empty());
        let manifest = read_manifest(&manifest_path(&skip_resolved.journal_path)).unwrap();
        assert_eq!(manifest.steps[0]["status"], "skipped");
        assert_eq!(manifest.steps[0]["reason"], SkipReason::SkipSkills.as_str());
    }
}

/// Process boundary: setup stops a child that goes quiet, not one that is slow.
#[cfg(all(test, feature = "full-tests"))]
mod silence_bound {
    use std::io::{self, Write};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{CommandOutput, CommandRequest, CommandRunner, ProcessCommandRunner};

    const CHILD_ARG: &str = "--solstone-setup-silence-child";

    fn run_child(
        test_name: &str,
        idle_timeout_seconds: u64,
        timeout_seconds: u64,
    ) -> (CommandOutput, Duration) {
        let started = Instant::now();
        let output = ProcessCommandRunner
            .run(&CommandRequest {
                program: std::env::current_exe().expect("test executable"),
                args: vec![
                    "--exact".into(),
                    test_name.into(),
                    "--".into(),
                    CHILD_ARG.into(),
                ],
                timeout_seconds: Some(timeout_seconds),
                idle_timeout_seconds: Some(idle_timeout_seconds),
                env: Vec::new(),
            })
            .expect("run child");
        (output, started.elapsed())
    }

    fn report_every(interval: Duration, for_how_long: Duration) {
        let started = Instant::now();
        while started.elapsed() < for_how_long {
            let _ = writeln!(io::stderr(), "still working");
            thread::sleep(interval);
        }
    }

    #[test]
    fn a_child_that_keeps_reporting_finishes_past_the_silence_bound() {
        const TEST_NAME: &str =
            "steps::silence_bound::a_child_that_keeps_reporting_finishes_past_the_silence_bound";
        if std::env::args().any(|arg| arg == CHILD_ARG) {
            report_every(Duration::from_millis(200), Duration::from_secs(7));
            std::process::exit(0);
        }
        let (output, elapsed) = run_child(TEST_NAME, 3, 30);
        assert!(!output.timed_out, "stopped after {elapsed:?}");
        assert_eq!(output.exit_code, 0);
        assert!(elapsed > Duration::from_secs(6), "{elapsed:?}");
        assert!(output.stderr.contains("still working"));
    }

    #[test]
    fn a_silent_child_stops_at_the_silence_bound() {
        const TEST_NAME: &str = "steps::silence_bound::a_silent_child_stops_at_the_silence_bound";
        if std::env::args().any(|arg| arg == CHILD_ARG) {
            let _ = writeln!(io::stderr(), "about to go quiet");
            thread::sleep(Duration::from_secs(60));
            std::process::exit(0);
        }
        let (output, elapsed) = run_child(TEST_NAME, 3, 30);
        assert!(output.timed_out);
        assert!(elapsed < Duration::from_secs(15), "{elapsed:?}");
        assert!(output.stderr.contains("about to go quiet"));
    }

    #[test]
    fn a_child_that_reports_forever_stops_at_the_ceiling() {
        const TEST_NAME: &str =
            "steps::silence_bound::a_child_that_reports_forever_stops_at_the_ceiling";
        if std::env::args().any(|arg| arg == CHILD_ARG) {
            report_every(Duration::from_millis(100), Duration::from_secs(60));
            std::process::exit(0);
        }
        let (output, elapsed) = run_child(TEST_NAME, 3, 6);
        assert!(output.timed_out);
        assert!(elapsed >= Duration::from_secs(6), "{elapsed:?}");
        assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
    }
}

/// Process boundary: a held-open stdin is not the routine unit harness.
#[cfg(all(test, feature = "full-tests"))]
mod held_stdin {
    use std::io::{self, Write};
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{CommandRequest, CommandRunner, ProcessCommandRunner};

    /// A caller that keeps a non-TTY stdin open must not stall a setup child.
    /// The child reads stdin through to EOF, as `solstone call` does, while the
    /// parent's write end stays open for the whole run.
    #[test]
    fn held_open_non_tty_stdin_cannot_stall_a_setup_child() {
        const PROBE: &str = "SOLSTONE_SETUP_STDIN_PROBE";
        const TEST_NAME: &str =
            "steps::held_stdin::held_open_non_tty_stdin_cannot_stall_a_setup_child";
        const READER_ARG: &str = "--solstone-setup-stdin-reader";
        if std::env::args().any(|arg| arg == READER_ARG) {
            let mut sink = Vec::new();
            io::Read::read_to_end(&mut io::stdin(), &mut sink).expect("read child stdin");
            std::process::exit(42);
        }
        if std::env::var_os(PROBE).is_some() {
            let output = ProcessCommandRunner
                .run(&CommandRequest {
                    program: std::env::current_exe().expect("test executable"),
                    args: vec![
                        "--exact".into(),
                        TEST_NAME.into(),
                        "--test-threads".into(),
                        "1".into(),
                        "--".into(),
                        READER_ARG.into(),
                    ],
                    timeout_seconds: Some(15),
                    idle_timeout_seconds: None,
                    env: Vec::new(),
                })
                .expect("spawn reader");
            if output.timed_out || output.exit_code != 42 {
                eprintln!(
                    "reader timed_out={} exit={} stdout={} stderr={}",
                    output.timed_out, output.exit_code, output.stdout, output.stderr
                );
                std::process::exit(1);
            }
            std::process::exit(0);
        }

        let (read, write) = io::pipe().expect("pipe");
        let mut child = Command::new(std::env::current_exe().expect("test executable"));
        child
            .args(["--exact", TEST_NAME, "--test-threads", "1"])
            .env(PROBE, "1")
            .stdin(Stdio::from(read));
        let mut child = child.spawn().expect("spawn probe");
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().expect("probe wait") {
                break status;
            }
            if started.elapsed() > Duration::from_secs(30) {
                let _ = child.kill();
                let _ = child.wait();
                panic!("probe did not finish; a held-open stdin stalled setup's child");
            }
            thread::sleep(Duration::from_millis(20));
        };
        drop(write);
        assert!(
            status.success(),
            "setup child stalled or failed under a held-open non-TTY stdin: {status}"
        );
    }

    #[test]
    fn output_larger_than_both_pipes_cannot_stall_a_setup_child() {
        const TEST_NAME: &str =
            "steps::held_stdin::output_larger_than_both_pipes_cannot_stall_a_setup_child";
        const WRITER_ARG: &str = "--solstone-setup-pipe-writer";
        if std::env::args().any(|arg| arg == WRITER_ARG) {
            let chunk = vec![b'x'; 256 * 1024];
            io::stdout().write_all(&chunk).expect("write child stdout");
            io::stderr().write_all(&chunk).expect("write child stderr");
            std::process::exit(0);
        }
        let output = ProcessCommandRunner
            .run(&CommandRequest {
                program: std::env::current_exe().expect("test executable"),
                args: vec![
                    "--exact".into(),
                    TEST_NAME.into(),
                    "--".into(),
                    WRITER_ARG.into(),
                ],
                timeout_seconds: Some(15),
                idle_timeout_seconds: None,
                env: Vec::new(),
            })
            .expect("run writer");
        assert!(!output.timed_out);
        assert_eq!(output.exit_code, 0);
        let payload = "x".repeat(256 * 1024);
        assert!(output.stdout.contains(&payload));
        assert!(output.stderr.contains(&payload));
    }
}

#[cfg(all(test, windows, feature = "full-tests"))]
mod doctor_admission_tests {
    use std::fs;
    use std::sync::mpsc;
    use std::time::Duration;

    use solstone_core_installation_identity::{
        ArtifactBindingEvidence, LegacyManifestEvidence, OwnerBase, PlatformTag,
        SetupAdmissionRequest, TestLocalAppData, admit_journal_relocation, admit_setup,
        journal_token_from_path, load_installation_binding, root_token_from_path,
    };

    use super::{
        CheckReportBuilder, CommandOutput, CommandRequest, CommandRunner, LocalProviderReadiness,
        NoPrompt, ServiceOps, SetupContext, StepStatus, run_setup, step_doctor, step_specs,
    };
    use crate::args::{ResolutionContext, parse_args_at, resolve_mode, resolve_setup};
    use crate::events::{ErrorCode, StepName};
    use crate::manifest::manifest_path;
    use crate::user_config::config_path;

    struct DummyServiceOps;
    impl ServiceOps for DummyServiceOps {
        fn is_installed(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal_path: &std::path::Path,
        ) -> Result<bool, String> {
            Ok(false)
        }
        fn health_check(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal_path: &std::path::Path,
        ) -> Result<bool, String> {
            Ok(false)
        }
        fn restart(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal_path: &std::path::Path,
        ) -> Result<(), String> {
            Ok(())
        }
        fn up(
            &mut self,
            _runner: &mut dyn CommandRunner,
            _journal_path: &std::path::Path,
        ) -> Result<CommandOutput, String> {
            Ok(ok_doctor_output())
        }
    }

    struct DummyCheck;
    impl CheckReportBuilder for DummyCheck {
        fn local_provider_readiness(&self, _journal: &std::path::Path) -> LocalProviderReadiness {
            LocalProviderReadiness::Ready
        }
    }

    struct HookRunner<F: FnMut(&CommandRequest) -> CommandOutput>(F);
    impl<F: FnMut(&CommandRequest) -> CommandOutput> CommandRunner for HookRunner<F> {
        fn run(&mut self, request: &CommandRequest) -> Result<CommandOutput, String> {
            Ok((self.0)(request))
        }
    }

    fn no_probe(_: &SetupContext<'_>) -> Result<bool, String> {
        Ok(false)
    }

    fn fixed_now() -> String {
        "2026-01-01T00:00:00Z".into()
    }

    fn ok_doctor_output() -> CommandOutput {
        CommandOutput {
            exit_code: 0,
            stdout: "{}".into(),
            stderr: String::new(),
            timed_out: false,
        }
    }

    #[test]
    fn windows_step_doctor_releases_and_reacquires_admission() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let cwd = root.join("cwd");
        let repo = root.join("repo");
        let bin = root.join("bin");
        let journal = root.join("journal");
        let local_app_data = root.join("local-app-data");
        for d in [&home, &cwd, &repo, &bin, &journal, &local_app_data] {
            fs::create_dir_all(d).unwrap();
        }
        let _override = TestLocalAppData::new(local_app_data);
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Windows).unwrap();
        let root_token = root_token_from_path(&repo).unwrap();
        let journal_token = journal_token_from_path(&journal).unwrap();
        let admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        let expected = admission.binding().clone();

        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: cwd.clone(),
            journal_env: Some(journal.to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let args = parse_args_at(&[], &cwd).unwrap();
        let resolved = resolve_setup(&args, &resolution);
        let owner_for_runner = owner.clone();
        let root_for_runner = root_token.clone();
        let mut runner = HookRunner(move |_req| {
            let (tx, rx) = mpsc::channel();
            let thread_owner = owner_for_runner.clone();
            let thread_root = root_for_runner.clone();
            std::thread::spawn(move || {
                let _ = tx.send(load_installation_binding(&thread_owner, &thread_root));
            });
            let loaded = rx
                .recv_timeout(Duration::from_secs(5))
                .expect("load_installation_binding deadlocked while step_doctor ran")
                .expect("load_installation_binding succeeds");
            assert_eq!(loaded, expected);
            ok_doctor_output()
        });
        let mut prompt = NoPrompt;
        let mut ops = DummyServiceOps;
        let check = DummyCheck;
        let expected_after = admission.binding().clone();
        let mut ctx = SetupContext {
            args: &args,
            resolved: &resolved,
            mode: resolve_mode(&args, false, false),
            home_dir: home.clone(),
            config_path: config_path(&home),
            journal_path: resolved.journal_path.clone(),
            current_dir: cwd,
            project_root: repo,
            install_bin_dir: bin,
            manifest_path: manifest_path(&resolved.journal_path),
            stdin_is_tty: false,
            stdout_is_tty: false,
            now: fixed_now,
            runner: &mut runner,
            prompt: &mut prompt,
            events: None,
            wrapper_backup_dir: None,
            service_ops: &mut ops,
            already_keeps_journal_probe: no_probe,
            is_macos: false,
            check_report_builder: &check,
            installation_admission: Some(admission),
            identity_guard_repair_steps: Vec::new(),
            legacy_replacement: false,
            service_install_exit: None,
        };

        let result = step_doctor(&mut ctx).expect("step_doctor succeeds");
        assert_eq!(result.status, StepStatus::Ok);
        assert_eq!(
            ctx.installation_admission
                .as_ref()
                .expect("admission restored after step_doctor")
                .binding(),
            &expected_after
        );
    }

    #[test]
    fn windows_step_doctor_fails_when_binding_changes_concurrently() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let cwd = root.join("cwd");
        let repo = root.join("repo");
        let bin = root.join("bin");
        let journal_a = root.join("journal-a");
        let journal_c = root.join("journal-c");
        let local_app_data = root.join("local-app-data");
        for d in [
            &home,
            &cwd,
            &repo,
            &bin,
            &journal_a,
            &journal_c,
            &local_app_data,
        ] {
            fs::create_dir_all(d).unwrap();
        }
        let _override = TestLocalAppData::new(local_app_data);
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Windows).unwrap();
        let root_token = root_token_from_path(&repo).unwrap();
        let token_a = journal_token_from_path(&journal_a).unwrap();
        let token_c = journal_token_from_path(&journal_c).unwrap();
        let admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: root_token.clone(),
            journal_token: token_a.clone(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();

        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: cwd.clone(),
            journal_env: Some(journal_a.to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let args = parse_args_at(&[], &cwd).unwrap();
        let resolved = resolve_setup(&args, &resolution);
        let owner_for_runner = owner.clone();
        let root_for_runner = root_token.clone();
        let token_a_for_runner = token_a.clone();
        let token_c_for_runner = token_c.clone();
        let mut runner = HookRunner(move |_req| {
            let mut other = admit_journal_relocation(
                SetupAdmissionRequest {
                    owner: owner_for_runner.clone(),
                    root_token: root_for_runner.clone(),
                    journal_token: token_a_for_runner.clone(),
                    journal_is_explicit: false,
                    accept_prepared_retarget: false,
                    legacy_manifest: LegacyManifestEvidence::Absent,
                    artifacts: ArtifactBindingEvidence::Fresh,
                },
                &|_| Ok(()),
            )
            .expect("concurrent writer acquires admission during doctor");
            other.retarget_journal(token_c_for_runner.clone()).unwrap();
            ok_doctor_output()
        });
        let mut prompt = NoPrompt;
        let mut ops = DummyServiceOps;
        let check = DummyCheck;
        let mut ctx = SetupContext {
            args: &args,
            resolved: &resolved,
            mode: resolve_mode(&args, false, false),
            home_dir: home.clone(),
            config_path: config_path(&home),
            journal_path: resolved.journal_path.clone(),
            current_dir: cwd,
            project_root: repo,
            install_bin_dir: bin,
            manifest_path: manifest_path(&resolved.journal_path),
            stdin_is_tty: false,
            stdout_is_tty: false,
            now: fixed_now,
            runner: &mut runner,
            prompt: &mut prompt,
            events: None,
            wrapper_backup_dir: None,
            service_ops: &mut ops,
            already_keeps_journal_probe: no_probe,
            is_macos: false,
            check_report_builder: &check,
            installation_admission: Some(admission),
            identity_guard_repair_steps: Vec::new(),
            legacy_replacement: false,
            service_install_exit: None,
        };

        let outcome = run_setup(&mut ctx, &step_specs());
        assert_ne!(outcome.exit_code, 0);
        assert_eq!(outcome.ran_steps, vec![StepName::Doctor]);
        assert!(ctx.installation_admission.is_none());
    }

    #[test]
    fn windows_step_doctor_timeout_is_not_masked_by_readmission() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let cwd = root.join("cwd");
        let repo = root.join("repo");
        let bin = root.join("bin");
        let journal = root.join("journal");
        let local_app_data = root.join("local-app-data");
        for d in [&home, &cwd, &repo, &bin, &journal, &local_app_data] {
            fs::create_dir_all(d).unwrap();
        }
        let _override = TestLocalAppData::new(local_app_data.clone());
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Windows).unwrap();
        let root_token = root_token_from_path(&repo).unwrap();
        let journal_token = journal_token_from_path(&journal).unwrap();
        let admission = admit_setup(SetupAdmissionRequest {
            owner,
            root_token,
            journal_token,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();

        let resolution = ResolutionContext {
            home_dir: home.clone(),
            current_dir: cwd.clone(),
            journal_env: Some(journal.to_string_lossy().into_owned()),
            journal_variant_env: None,
            is_source_checkout: false,
        };
        let args = parse_args_at(&[], &cwd).unwrap();
        let resolved = resolve_setup(&args, &resolution);
        let owner_path = local_app_data;
        let mut runner = HookRunner(move |_req| {
            let _ = fs::remove_dir_all(&owner_path);
            CommandOutput {
                exit_code: 1,
                stdout: String::new(),
                stderr: "timed out".into(),
                timed_out: true,
            }
        });
        let mut prompt = NoPrompt;
        let mut ops = DummyServiceOps;
        let check = DummyCheck;
        let mut ctx = SetupContext {
            args: &args,
            resolved: &resolved,
            mode: resolve_mode(&args, false, false),
            home_dir: home.clone(),
            config_path: config_path(&home),
            journal_path: resolved.journal_path.clone(),
            current_dir: cwd,
            project_root: repo,
            install_bin_dir: bin,
            manifest_path: manifest_path(&resolved.journal_path),
            stdin_is_tty: false,
            stdout_is_tty: false,
            now: fixed_now,
            runner: &mut runner,
            prompt: &mut prompt,
            events: None,
            wrapper_backup_dir: None,
            service_ops: &mut ops,
            already_keeps_journal_probe: no_probe,
            is_macos: false,
            check_report_builder: &check,
            installation_admission: Some(admission),
            identity_guard_repair_steps: Vec::new(),
            legacy_replacement: false,
            service_install_exit: None,
        };

        let result = step_doctor(&mut ctx).expect("returns DoctorTimeout rather than Unhandled");
        assert_eq!(result.status, StepStatus::Failed);
        assert!(matches!(
            result.error,
            Some(super::StepErrorPayload::Failure(ref e)) if e.code == ErrorCode::DoctorTimeout
        ));
        assert!(ctx.installation_admission.is_none());
    }
}
