// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::{self, IsTerminal, Read, Result as IoResult, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, fs};

use serde_json::json;
use solstone_core_sol_client::command::{CommandContext, CommandOutput, Stdin, StdinSource};
use solstone_core_sol_client::convey_port::{
    EXIT_CONFIG, ResolvedConveyPort, resolve_convey_port_with,
};
use solstone_core_sol_client::resident::{ResidentHandler, ShutdownSignal};
use solstone_core_sol_client::seam::{
    BuildIdentityProvider, ClientItemIdProvider, Clock, FileProvider, HttpTransport,
    LinkJoinPairingSeam, LinkServeRunner, LinkStatusProbe, ProcessOutput, ProcessSpawner,
};
#[cfg(target_os = "ios")]
use solstone_core_sol_client::seam::{
    LinkJoinDirectRequest, LinkJoinPairingError, LinkJoinPairingErrorKind, LinkJoinRelayRequest,
    LinkServeError, LinkServeErrorKind,
};
use solstone_core_sol_client::transport::UreqLinkStatusProbe;
use solstone_core_sol_client_cli::{
    DispatchSeams, LinkDispatch, LinkDispatchSeams, Outcome, dispatch_sol_call_streaming,
    dispatch_sol_import_with_seams, dispatch_sol_link_with_seams, dispatch_sol_status_with_seams,
    evaluate_args, help,
};
#[cfg(not(target_os = "ios"))]
use solstone_core_sol_link::{SplLinkJoinPairingSeam, SplLinkServeRunner};

mod entry;
mod skills;

pub use entry::process_main;

pub use solstone_core_cli_boundary::{JOURNAL_HOST_COMMAND_COUNT, JOURNAL_HOST_COMMANDS};

const EXIT_USAGE: u8 = 64;
const EXIT_TEMPFAIL: u8 = 75;
const SERVICE_MOVED_EXIT: i32 = 2;

fn diagnostic_locale_with<S: AsRef<str>>(
    args: &[OsString],
    get: impl Fn(&str) -> Option<S>,
) -> &'static str {
    if args.iter().any(|arg| arg == "--json" || arg == "--jsonl") {
        solstone_core_cli_copy::ENGLISH
    } else {
        solstone_core_cli_copy::cli_locale_from_env(get)
    }
}

fn diagnostic_locale(args: &[OsString]) -> &'static str {
    diagnostic_locale_with(args, |key| env::var(key).ok())
}

fn resolve_command_port(
    env: &BTreeMap<String, String>,
    args: &[OsString],
) -> Result<ResolvedConveyPort, CommandOutput> {
    resolve_convey_port_with(
        |key| env.get(key).cloned(),
        diagnostic_locale_with(args, |key| env.get(key)),
    )
    .map_err(|message| CommandOutput::failure(format!("{message}\n"), i32::from(EXIT_CONFIG)))
}

pub fn run(public_argv0: &str, args: Vec<OsString>) -> ExitCode {
    run_with_stdin_provider(public_argv0, args, &RealStdinProvider)
}

fn run_with_stdin_provider(
    _public_argv0: &str,
    args: Vec<OsString>,
    stdin_provider: &dyn StdinProvider,
) -> ExitCode {
    let mut args = args;
    if args.first().is_some_and(|arg| is_verbose_flag(arg)) {
        args.remove(0);
    }
    match args.as_slice() {
        [] => render_output(help_output()),
        [flag] if flag == OsStr::new("--version") || flag == OsStr::new("-V") => {
            render_output(version_output())
        }
        [command]
            if command == OsStr::new("--help")
                || command == OsStr::new("-h")
                || command == OsStr::new("help") =>
        {
            render_output(help_output())
        }
        [command, rest @ ..] if command == OsStr::new("about") => run_about(rest),
        [command] if command == OsStr::new("root") => run_root(),
        [command, rest @ ..] if command == OsStr::new("status") => {
            run_top_level_native(&args, "status", rest, stdin_provider)
        }
        [command, rest @ ..] if command == OsStr::new("skills") => render_output(skills::run(rest)),
        [command, rest @ ..] if command == OsStr::new("call") => {
            run_call(&args, rest, stdin_provider)
        }
        [command, rest @ ..] if command == OsStr::new("import") => {
            run_top_level_native(&args, "import", rest, stdin_provider)
        }
        [command, rest @ ..] if command == OsStr::new("link") => {
            run_top_level_link(&args, rest, stdin_provider)
        }
        [command, rest @ ..] if command == OsStr::new("update") => {
            let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from("solstone"));
            let data_dir = solstone_core_update::owner_data_dir();
            let etc_dir = Path::new("/etc");
            let catalogue = solstone_core_update::RealPlatformCatalogue;
            let fetch = solstone_core_update::RealInstallerFetch;
            let runner = solstone_core_update::RealInstallerRunner;
            let probe = solstone_core_update::RealPackageProbe;
            render_output(run_with_update_seams_and_floor(
                rest,
                cfg!(target_os = "linux"),
                &exe,
                data_dir.as_deref(),
                etc_dir,
                &catalogue,
                &fetch,
                &runner,
                &probe,
                Some(env!("CARGO_PKG_VERSION")),
            ))
        }
        // Top-level `solstone mcp` forwards to `solstone journal mcp ...`,
        // defaulting `solstone mcp` and `solstone mcp --json` to `connect`.
        [command, rest @ ..] if command == OsStr::new("mcp") => {
            entry::run_journal(mcp_journal_args(rest))
        }
        // The journal family acts on this computer only; it never reaches a
        // connected journal, so it is entered before any access setup.
        [command, rest @ ..] if command == OsStr::new("journal") => {
            entry::run_journal(rest.to_vec())
        }
        [flag, ..] if flag.to_string_lossy().starts_with('-') => {
            render_output(usage_error_output(&args))
        }
        [command, ..] if is_journal_host_command(command) => {
            render_output(service_moved_output(command, &args))
        }
        _ => render_output(unsupported_output(&args)),
    }
}

fn mcp_journal_args(rest: &[OsString]) -> Vec<OsString> {
    let mut forwarded = Vec::with_capacity(rest.len() + 2);
    forwarded.push(OsString::from("mcp"));
    match rest {
        [] => forwarded.push(OsString::from("connect")),
        [flag] if flag == OsStr::new("--json") => {
            forwarded.push(OsString::from("connect"));
            forwarded.push(flag.clone());
        }
        _ => forwarded.extend(rest.iter().cloned()),
    }
    forwarded
}

fn about_arg_output(args: &[OsString]) -> Option<CommandOutput> {
    let usage = || {
        format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.about.usage.remote")
        )
    };
    if let [flag] = args
        && (flag == OsStr::new("-h") || flag == OsStr::new("--help"))
    {
        return Some(CommandOutput::success(usage()));
    }
    if !args.is_empty() {
        return Some(CommandOutput::failure(usage(), i32::from(EXIT_USAGE)));
    }
    None
}

fn run_about(args: &[OsString]) -> ExitCode {
    run_about_with_env_provider(args, &|| env::vars().collect::<BTreeMap<_, _>>())
}

fn run_about_with_env_provider(
    args: &[OsString],
    env_provider: &dyn Fn() -> BTreeMap<String, String>,
) -> ExitCode {
    if let Some(output) = about_arg_output(args) {
        return render_output(output);
    }
    let env = env_provider();
    run_about_with_runtime(args, &env, &|port| Box::new(port.transport()))
}

fn run_about_with_runtime(
    args: &[OsString],
    env: &BTreeMap<String, String>,
    transport_factory: &dyn Fn(ResolvedConveyPort) -> Box<dyn HttpTransport>,
) -> ExitCode {
    if let Some(output) = about_arg_output(args) {
        return render_output(output);
    }
    let port = match resolve_command_port(env, args) {
        Ok(port) => port,
        Err(output) => return render_output(output),
    };
    let transport = transport_factory(port);
    render_output(about_output(transport.as_ref()))
}

fn about_request(path: &str) -> solstone_core_sol_client::transport::ApiRequest {
    use solstone_core_sol_client::transport::{ApiRequest, HttpMethod, TimeoutPolicy};
    let locale = solstone_core_cli_copy::cli_locale();
    let headers = if locale == solstone_core_cli_copy::ENGLISH {
        Vec::new()
    } else {
        vec![("X-Solstone-Locale".to_owned(), locale.to_owned())]
    };
    ApiRequest {
        method: HttpMethod::Get,
        path: path.into(),
        params: Vec::new(),
        json: None,
        headers,
        policy: TimeoutPolicy::Api,
    }
}

fn about_output(transport: &dyn HttpTransport) -> CommandOutput {
    let response = transport.request(about_request("/api/system/about"));
    let failure = || {
        CommandOutput::failure(
            format!(
                "{}\n",
                solstone_core_cli_copy::text("journal.cli.about.resource.unavailable")
            ),
            i32::from(EXIT_TEMPFAIL),
        )
    };
    match response {
        Ok(response) if response.status == 200 => {
            match serde_json::from_slice::<solstone_core_about::About>(&response.body) {
                Ok(facts)
                    if facts.protocol_version == 1
                        && !facts.version.is_empty()
                        && facts.about
                            == solstone_core_about::render_line(
                                "journal",
                                &facts.version,
                                facts.build.as_deref(),
                                &facts.os,
                                &facts.os_version,
                                &facts.arch,
                            ) =>
                {
                    CommandOutput::success(format!("{}\n", facts.about))
                }
                _ => failure(),
            }
        }
        // An older journal has no about route. Never substitute another read on refusal.
        Ok(response) if response.status == 404 => {
            match transport.request(about_request("/api/system/status")) {
                Ok(status) if status.status == 200 => {
                    let value: serde_json::Value = match serde_json::from_slice(&status.body) {
                        Ok(value) => value,
                        Err(_) => return failure(),
                    };
                    match value["version"]["current"]
                        .as_str()
                        .filter(|version| !version.is_empty())
                    {
                        Some(version) => CommandOutput::success(format!(
                            "{}\n",
                            solstone_core_about::render_line("journal", version, None, "", "", "")
                        )),
                        None => failure(),
                    }
                }
                _ => failure(),
            }
        }
        Ok(response) => match solstone_core_sol_client::decode::decode_response(&response) {
            Err(error) => CommandOutput::failure(
                format!(
                    "{}\n",
                    solstone_core_sol_client_cli::display_client_error(&error)
                ),
                i32::from(EXIT_TEMPFAIL),
            ),
            Ok(_) => failure(),
        },
        Err(error) => CommandOutput::failure(
            format!(
                "{}\n",
                solstone_core_sol_client_cli::display_client_error(&error)
            ),
            i32::from(EXIT_TEMPFAIL),
        ),
    }
}

fn version_output() -> CommandOutput {
    CommandOutput::success(format!("solstone {}\n", env!("CARGO_PKG_VERSION")))
}

fn help_output() -> CommandOutput {
    CommandOutput {
        stdout: help::render_root_help_for(solstone_core_cli_copy::cli_locale()),
        stderr: String::new(),
        exit: 0,
    }
}

fn usage_error_output(args: &[OsString]) -> CommandOutput {
    CommandOutput::failure(
        format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                diagnostic_locale(args),
                "journal.cli.sol.usage",
                &[]
            )
        ),
        i32::from(EXIT_USAGE),
    )
}

fn unsupported_output(args: &[OsString]) -> CommandOutput {
    CommandOutput::failure(
        format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                diagnostic_locale(args),
                "journal.cli.sol.unsupported",
                &[]
            )
        ),
        i32::from(EXIT_USAGE),
    )
}

fn service_moved_output(command: &OsStr, args: &[OsString]) -> CommandOutput {
    let command = command.to_string_lossy();
    CommandOutput::failure(
        format!(
            "{}\n",
            solstone_core_cli_copy::display_for(
                diagnostic_locale(args),
                "journal.cli.sol.moved",
                [("command", &command)]
            )
        ),
        SERVICE_MOVED_EXIT,
    )
}

fn is_journal_host_command(command: &OsStr) -> bool {
    debug_assert_eq!(JOURNAL_HOST_COMMANDS.len(), JOURNAL_HOST_COMMAND_COUNT);
    command
        .to_str()
        .is_some_and(|value| JOURNAL_HOST_COMMANDS.binary_search(&value).is_ok())
}

fn is_verbose_flag(command: &OsStr) -> bool {
    command == OsStr::new("-v") || command == OsStr::new("--verbose")
}

#[derive(Debug)]
enum ProjectRootError {
    CurrentExe(std::io::Error),
    Unclassified(PathBuf),
}

impl ProjectRootError {
    fn message_detail(&self) -> solstone_core_cli_copy::MessageDetail {
        match self {
            Self::CurrentExe(error) => solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.sol.root.inspect",
                [("error", error)],
            ),
            Self::Unclassified(path) => solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.sol.root.package",
                [("path", &path.display())],
            ),
        }
    }
    fn render(&self, locale: &str) -> String {
        self.message_detail().render_for_output(Some(locale))
    }
}

impl std::fmt::Display for ProjectRootError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.render(solstone_core_cli_copy::ENGLISH))
    }
}

impl std::error::Error for ProjectRootError {}

fn run_root() -> ExitCode {
    match resolve_project_root() {
        Ok(root) => render_output(CommandOutput::success(format!("{}\n", root.display()))),
        Err(error) => {
            eprintln!("{}", error.render(solstone_core_cli_copy::cli_locale()));
            ExitCode::from(EXIT_CONFIG)
        }
    }
}

fn resolve_project_root() -> Result<PathBuf, ProjectRootError> {
    let executable = env::current_exe().map_err(ProjectRootError::CurrentExe)?;
    resolve_project_root_from_executable(&executable)
}

fn resolve_project_root_from_executable(executable: &Path) -> Result<PathBuf, ProjectRootError> {
    let Some(executable_dir) = executable.parent() else {
        return Err(ProjectRootError::Unclassified(executable.to_path_buf()));
    };
    solstone_core_journal::resolve_installation_root_from_executable_dir(executable_dir)
        .ok_or_else(|| ProjectRootError::Unclassified(executable.to_path_buf()))
}

fn run_call(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
) -> ExitCode {
    let Some(args) = os_strings_to_strings(command_args) else {
        return render_output(usage_error_output(command_args));
    };
    if let Some(output) =
        help::render_sol_call_help_for(solstone_core_cli_copy::cli_locale(), &args)
    {
        return render_output(output);
    }
    run_dispatched(all_args, command_args, stdin_provider)
}

fn run_top_level_native(
    all_args: &[OsString],
    command: &str,
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
) -> ExitCode {
    let Some(args) = os_strings_to_strings(command_args) else {
        return render_output(usage_error_output(command_args));
    };
    if let Some(output) =
        help::render_top_level_help_for(solstone_core_cli_copy::cli_locale(), command, &args)
    {
        return render_output(output);
    }
    run_dispatched(all_args, command_args, stdin_provider)
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_with_update_seams(
    args: &[OsString],
    os_linux: bool,
    executable: &Path,
    data_dir: Option<&Path>,
    etc_dir: &Path,
    catalogue: &dyn solstone_core_update::PlatformCatalogue,
    fetch: &dyn solstone_core_update::InstallerFetch,
    runner: &dyn solstone_core_update::InstallerRunner,
    probe: &dyn solstone_core_update::PackageProbe,
) -> CommandOutput {
    run_with_update_seams_and_floor(
        args, os_linux, executable, data_dir, etc_dir, catalogue, fetch, runner, probe, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_with_update_seams_and_floor(
    args: &[OsString],
    os_linux: bool,
    executable: &Path,
    data_dir: Option<&Path>,
    etc_dir: &Path,
    catalogue: &dyn solstone_core_update::PlatformCatalogue,
    fetch: &dyn solstone_core_update::InstallerFetch,
    runner: &dyn solstone_core_update::InstallerRunner,
    probe: &dyn solstone_core_update::PackageProbe,
    compiled_version: Option<&str>,
) -> CommandOutput {
    // Hidden internal verifiers invoked by delegated installers; dispatch before
    // top-level --help interception so they stay isolated from public CLI copy.
    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--verify-trust"))
    {
        let (exit, stdout, stderr) = solstone_core_update::auth::run_verify_trust_cli(args);
        return CommandOutput {
            stdout,
            stderr,
            exit,
        };
    }
    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--verify-target"))
    {
        let (exit, stdout, stderr) = solstone_core_update::auth::run_verify_target_cli(args);
        return CommandOutput {
            stdout,
            stderr,
            exit,
        };
    }
    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--commit-offer"))
    {
        let (exit, stdout, stderr) = solstone_core_update::auth::run_commit_offer_cli(args);
        return CommandOutput {
            stdout,
            stderr,
            exit,
        };
    }
    if args
        .first()
        .is_some_and(|arg| arg == OsStr::new("--verify-minisig"))
    {
        let (exit, stdout, stderr) = solstone_core_update::auth::run_verify_minisig_cli(args);
        return CommandOutput {
            stdout,
            stderr,
            exit,
        };
    }
    let locale = if args.iter().any(|arg| arg == "--json") {
        solstone_core_cli_copy::ENGLISH
    } else {
        solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH)
    };
    if args
        .iter()
        .any(|arg| arg == OsStr::new("--help") || arg == OsStr::new("-h"))
    {
        return CommandOutput::success(solstone_core_update::render_help_in(locale));
    }

    let update_args = match solstone_core_update::parse_args_in(locale, args) {
        Ok(args) => args,
        Err(err) => {
            return CommandOutput::failure(format!("{}\n", err.message), i32::from(EXIT_USAGE));
        }
    };

    if matches!(
        update_args.mode,
        solstone_core_update::CommandMode::AutomaticOn
            | solstone_core_update::CommandMode::AutomaticOff
            | solstone_core_update::CommandMode::AutomaticStatus
            | solstone_core_update::CommandMode::Unattended
    ) {
        return run_automatic_mode(
            locale,
            &update_args,
            os_linux,
            executable,
            data_dir,
            etc_dir,
            catalogue,
            probe,
            compiled_version,
        );
    }

    let result = if let Some(data_dir) = data_dir {
        solstone_core_update::perform_with_compiled_version(
            locale,
            catalogue,
            runner,
            fetch,
            probe,
            executable,
            data_dir,
            etc_dir,
            os_linux,
            &update_args,
            compiled_version,
        )
    } else {
        Err((
            solstone_core_update::UpdateReport::owner_context_unknown_in(locale),
            1,
        ))
    };

    let (report, exit_code) = match result {
        Ok(rep) => (rep, 0),
        Err((rep, code)) => (rep, code),
    };

    if update_args.json {
        let json_str = serde_json::to_string(&report).unwrap_or_default();
        CommandOutput {
            stdout: format!("{json_str}\n"),
            stderr: String::new(),
            exit: exit_code,
        }
    } else {
        let body = solstone_core_update::render_human_in(locale, &report);
        CommandOutput {
            stdout: body,
            stderr: String::new(),
            exit: exit_code,
        }
    }
}

/// `solstone update --automatic on|off|status` and `--unattended`.
#[allow(clippy::too_many_arguments)]
fn run_automatic_mode(
    locale: &str,
    update_args: &solstone_core_update::UpdateArgs,
    os_linux: bool,
    executable: &Path,
    data_dir: Option<&Path>,
    etc_dir: &Path,
    catalogue: &dyn solstone_core_update::PlatformCatalogue,
    probe: &dyn solstone_core_update::PackageProbe,
    compiled_version: Option<&str>,
) -> CommandOutput {
    use solstone_core_update::CommandMode;
    use solstone_core_update::automatic;

    let render = |value: serde_json::Value, human: String, exit: i32| CommandOutput {
        stdout: if update_args.json {
            format!("{value}\n")
        } else {
            format!("{human}\n")
        },
        stderr: String::new(),
        exit,
    };
    let refused = |code: &str, message: &str| {
        render(
            json!({"status": "refused", "code": code, "message": message}),
            message.to_owned(),
            1,
        )
    };
    let (Some(data_dir), Some(home)) = (data_dir, env::var_os("HOME").map(PathBuf::from)) else {
        return refused(
            "owner-context-unknown",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.home",
                &[],
            ),
        );
    };
    if !os_linux {
        return refused(
            "non-linux",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.linux",
                &[],
            ),
        );
    }
    let systemctl = automatic::RealSystemctl;
    let ownership = solstone_core_update::classify_ownership(executable, data_dir, etc_dir, probe);
    let positive = match &ownership {
        solstone_core_update::OwnershipResult::Positive(pos) => Some(pos),
        _ => None,
    };
    match update_args.mode {
        CommandMode::AutomaticOn => {
            let Some(pos) = positive.filter(|pos| automatic::eligible(pos)) else {
                let message = automatic::ineligible_message_in(
                    locale,
                    &ownership,
                    probe.has_repo_source(etc_dir),
                );
                return refused("not-eligible", &message);
            };
            match automatic::turn_on_in(locale, pos, data_dir, &home, &systemctl) {
                Ok(()) => render(
                    json!({"status": "on"}),
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.automatic.on",
                        &[],
                    ),
                    0,
                ),
                Err(refusal) => refused(refusal.code, &refusal.message),
            }
        }
        CommandMode::AutomaticOff => {
            match automatic::turn_off_in(locale, data_dir, &home, &systemctl) {
                Ok(()) => render(
                    json!({"status": "off"}),
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.automatic.off",
                        &[],
                    ),
                    0,
                ),
                Err(refusal) => refused(refusal.code, &refusal.message),
            }
        }
        CommandMode::AutomaticStatus => {
            let status = automatic::status(positive, data_dir);
            let human = positive
                .and_then(|pos| automatic::mixed_tree_message_in(locale, pos))
                .unwrap_or_else(|| automatic_status_line(locale, &status));
            render(json!(status), human, 0)
        }
        _ => {
            let now_unix = solstone_core_update::auth::current_now_unix();
            let floor = automatic::StoredAdvisoryFloor {
                journal: automatic_journal_path(&home),
                data_dir: data_dir.to_path_buf(),
                lane: positive.map(|p| p.lane.clone()).unwrap_or_default(),
                now_unix,
            };
            let outcome = automatic::UnattendedRun {
                catalogue,
                copy_fetch: &automatic::RealInstallerCopyFetch,
                runner: &solstone_core_update::UnattendedInstallerRunner,
                probe,
                meter: &automatic::NetworkManagerMeter,
                floor: &floor,
                executable,
                data_dir,
                etc_dir,
                now_unix,
            }
            .run_with_compiled_version(compiled_version);
            let human = automatic_run_line(locale, &outcome.result);
            render(json!(outcome), human, 0)
        }
    }
}

/// The journal folder, found the way the journal finds it.
fn automatic_journal_path(home: &Path) -> PathBuf {
    let env_journal = env::var_os("SOLSTONE_JOURNAL");
    let config = solstone_core_journal::read_config_journal(home)
        .ok()
        .flatten();
    solstone_core_journal::resolve_journal_path(
        env_journal.as_deref(),
        config.as_deref(),
        None,
        home,
    )
    .path
}

fn automatic_status_line(
    locale: &str,
    status: &solstone_core_update::automatic::AutomaticStatus,
) -> String {
    use solstone_core_update::automatic::Choice;
    let choice = match status.choice {
        Choice::On if status.paused => "paused",
        Choice::On => "on",
        Choice::Off => "off",
        Choice::Unasked => "unasked",
    };
    let date = status.last_check_unix.map(utc_date);
    let Some(result) = status.last_result.as_deref() else {
        return match date {
            Some(date) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.sol.update.automatic.status.checked",
                [("choice", &(choice)), ("date", &(date))],
            ),
            None => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.sol.update.automatic.status",
                [("choice", &(choice))],
            ),
        };
    };
    let id = match (status.choice, status.paused, date.is_some()) {
        (Choice::On, true, false) => "journal.cli.sol.update.automatic.status.paused.result",
        (Choice::On, true, true) => "journal.cli.sol.update.automatic.status.paused.result.checked",
        (Choice::On, false, false) => "journal.cli.sol.update.automatic.status.on.result",
        (Choice::On, false, true) => "journal.cli.sol.update.automatic.status.on.result.checked",
        (Choice::Off, _, false) => "journal.cli.sol.update.automatic.status.off.result",
        (Choice::Off, _, true) => "journal.cli.sol.update.automatic.status.off.result.checked",
        (Choice::Unasked, _, false) => "journal.cli.sol.update.automatic.status.unasked.result",
        (Choice::Unasked, _, true) => {
            "journal.cli.sol.update.automatic.status.unasked.result.checked"
        }
    };
    match date {
        Some(date) => solstone_core_cli_copy::display_for(
            locale,
            id,
            [("result", &result), ("code", &result), ("date", &date)],
        ),
        None => solstone_core_cli_copy::display_for(
            locale,
            id,
            [("result", &result), ("code", &result)],
        ),
    }
}

/// `YYYY-MM-DD` in UTC for a Unix time (days-from-civil, inverted).
fn utc_date(unix: u64) -> String {
    let days = i64::try_from(unix / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn automatic_run_line(locale: &str, result: &str) -> String {
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.sol.update.automatic.run",
        [("result", &(result)), ("code", &(result))],
    )
}

fn run_top_level_link(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
) -> ExitCode {
    run_top_level_link_with_env_provider(all_args, command_args, stdin_provider, &|| {
        env::vars().collect::<BTreeMap<_, _>>()
    })
}

fn run_top_level_link_with_env_provider(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
    env_provider: &dyn Fn() -> BTreeMap<String, String>,
) -> ExitCode {
    let args = match os_strings_to_strings(command_args) {
        Some(args) => args,
        None => return render_output(usage_error_output(command_args)),
    };
    if let Some(output) = help::render_link_help_for(solstone_core_cli_copy::cli_locale(), &args) {
        return render_output(output);
    }
    let env = env_provider();
    run_top_level_link_with_env(all_args, command_args, stdin_provider, &env)
}

fn run_top_level_link_with_env(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
    env: &BTreeMap<String, String>,
) -> ExitCode {
    run_top_level_link_with_runtime(
        all_args,
        command_args,
        stdin_provider,
        env,
        &|port| Box::new(port.transport()),
        link_join_pairing_seam(),
        link_serve_runner(),
    )
}

fn run_top_level_link_with_runtime(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
    env: &BTreeMap<String, String>,
    transport_factory: &dyn Fn(ResolvedConveyPort) -> Box<dyn HttpTransport>,
    link_pairing: &dyn LinkJoinPairingSeam,
    link_serve: &dyn LinkServeRunner,
) -> ExitCode {
    let args = match os_strings_to_strings(command_args) {
        Some(args) => args,
        None => return render_output(usage_error_output(command_args)),
    };
    if let Some(output) = help::render_link_help_for(solstone_core_cli_copy::cli_locale(), &args) {
        return render_output(output);
    }
    let dispatch_args = match os_strings_to_strings(all_args) {
        Some(args) => args,
        None => return render_output(usage_error_output(command_args)),
    };
    let port = match resolve_command_port(env, command_args) {
        Ok(port) => port,
        Err(output) => return render_output(output),
    };
    let transport = transport_factory(port);
    let body = ProviderBody(stdin_provider);
    let stdin = Stdin::Source(&body);
    let clock = SystemClock::default();
    let files = RealFileProvider;
    let link_probe = UreqLinkStatusProbe;
    let dispatch = dispatch_top_level_link_with_runtime_seams(
        &dispatch_args,
        TopLevelLinkRuntime {
            env,
            stdin,
            transport: transport.as_ref(),
            clock: &clock,
            files: &files,
            link_pairing,
            link_serve,
            link_status_probe: Some(&link_probe),
        },
    );
    match dispatch {
        LinkDispatch::Buffered(output) => render_output(output),
        LinkDispatch::Resident {
            handler,
            args: resident_args,
        } => {
            let context = CommandContext {
                args: &resident_args,
                env,
                stdin,
                transport: transport.as_ref(),
                clock: Some(&clock),
                files: Some(&files),
                build_identity: None,
                client_item_ids: None,
                notification_sink: None,
                link_pairing: Some(link_pairing),
                link_serve: Some(link_serve),
                link_status_probe: None,
            };
            run_resident_command(handler, context)
        }
    }
}

struct TopLevelLinkRuntime<'a> {
    env: &'a BTreeMap<String, String>,
    stdin: Stdin<'a>,
    transport: &'a dyn HttpTransport,
    clock: &'a dyn Clock,
    files: &'a dyn FileProvider,
    link_pairing: &'a dyn LinkJoinPairingSeam,
    link_serve: &'a dyn LinkServeRunner,
    link_status_probe: Option<&'a dyn LinkStatusProbe>,
}

fn dispatch_top_level_link_with_runtime_seams(
    args: &[String],
    runtime: TopLevelLinkRuntime<'_>,
) -> LinkDispatch {
    dispatch_sol_link_with_seams(
        args,
        runtime.env,
        runtime.stdin,
        LinkDispatchSeams {
            transport: runtime.transport,
            clock: Some(runtime.clock),
            files: Some(runtime.files),
            link_pairing: Some(runtime.link_pairing),
            link_serve: Some(runtime.link_serve),
            link_status_probe: runtime.link_status_probe,
        },
    )
}

fn run_dispatched(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
) -> ExitCode {
    let env = env::vars().collect::<BTreeMap<_, _>>();
    run_dispatched_with_env(all_args, command_args, stdin_provider, &env)
}

fn run_dispatched_with_env(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
    env: &BTreeMap<String, String>,
) -> ExitCode {
    run_dispatched_with_runtime(all_args, command_args, stdin_provider, env, &|port| {
        Box::new(port.transport())
    })
}

fn run_dispatched_with_runtime(
    all_args: &[OsString],
    command_args: &[OsString],
    stdin_provider: &dyn StdinProvider,
    env: &BTreeMap<String, String>,
    transport_factory: &dyn Fn(ResolvedConveyPort) -> Box<dyn HttpTransport>,
) -> ExitCode {
    let outcome = evaluate_args(all_args);
    if matches!(outcome, Outcome::Unsupported { .. }) {
        return render_output(unsupported_output(all_args));
    }
    let args = match os_strings_to_strings(command_args) {
        Some(args) => args,
        None => {
            return render_output(usage_error_output(command_args));
        }
    };
    let port = match resolve_command_port(env, command_args) {
        Ok(port) => port,
        Err(output) => return render_output(output),
    };
    let transport = transport_factory(port);
    let body = ProviderBody(stdin_provider);
    let stdin = Stdin::Source(&body);
    let files = RealFileProvider;
    let build_identity = RealBuildIdentityProvider;
    let client_item_ids = RealClientItemIdProvider;
    let output = match outcome {
        Outcome::Migrated { .. } | Outcome::MovedStub { .. } => {
            struct LiveStdoutSink;
            impl solstone_core_sol_client::command::StdoutFlushSink for LiveStdoutSink {
                fn flush_stdout(&self, chunk: &str) {
                    use std::io::Write as _;
                    let mut out = std::io::stdout();
                    let _ = out.write_all(chunk.as_bytes());
                    let _ = out.flush();
                }
            }
            let is_tty = std::io::IsTerminal::is_terminal(&std::io::stdout());
            dispatch_sol_call_streaming(
                &args,
                env,
                stdin,
                DispatchSeams {
                    transport: transport.as_ref(),
                    clock: None,
                    files: Some(&files),
                    build_identity: Some(&build_identity),
                    client_item_ids: Some(&client_item_ids),
                    notification_sink: None,
                },
                is_tty,
                std::rc::Rc::new(LiveStdoutSink),
            )
        }
        Outcome::Import { .. } => dispatch_sol_import_with_seams(
            &args,
            env,
            stdin,
            DispatchSeams {
                transport: transport.as_ref(),
                clock: None,
                files: Some(&files),
                build_identity: Some(&build_identity),
                client_item_ids: Some(&client_item_ids),
                notification_sink: None,
            },
        ),
        Outcome::Status { .. } => dispatch_sol_status_with_seams(
            &args,
            env,
            stdin,
            DispatchSeams {
                transport: transport.as_ref(),
                clock: None,
                files: Some(&files),
                build_identity: Some(&build_identity),
                client_item_ids: Some(&client_item_ids),
                notification_sink: None,
            },
        ),
        Outcome::Unsupported { .. } => unsupported_output(all_args),
    };
    render_output(output)
}

#[cfg(not(target_os = "ios"))]
static LINK_JOIN_PAIRING_SEAM: SplLinkJoinPairingSeam = SplLinkJoinPairingSeam;
#[cfg(not(target_os = "ios"))]
static LINK_SERVE_RUNNER: SplLinkServeRunner = SplLinkServeRunner;
#[cfg(target_os = "ios")]
static LINK_JOIN_PAIRING_SEAM: UnavailableLinkJoinPairingSeam = UnavailableLinkJoinPairingSeam;
#[cfg(target_os = "ios")]
static LINK_SERVE_RUNNER: UnavailableLinkServeRunner = UnavailableLinkServeRunner;

fn link_join_pairing_seam() -> &'static dyn LinkJoinPairingSeam {
    &LINK_JOIN_PAIRING_SEAM
}

fn link_serve_runner() -> &'static dyn LinkServeRunner {
    &LINK_SERVE_RUNNER
}

#[cfg(target_os = "ios")]
#[derive(Debug, Default)]
struct UnavailableLinkJoinPairingSeam;

#[cfg(target_os = "ios")]
impl LinkJoinPairingSeam for UnavailableLinkJoinPairingSeam {
    fn pair_direct(
        &self,
        _request: LinkJoinDirectRequest,
    ) -> Result<solstone_core_sol_client::seam::LinkJoinCredential, LinkJoinPairingError> {
        Err(LinkJoinPairingError::new(
            LinkJoinPairingErrorKind::RuntimeUnavailable,
        ))
    }

    fn pair_relay(
        &self,
        _request: LinkJoinRelayRequest,
    ) -> Result<solstone_core_sol_client::seam::LinkJoinCredential, LinkJoinPairingError> {
        Err(LinkJoinPairingError::new(
            LinkJoinPairingErrorKind::RuntimeUnavailable,
        ))
    }
}

#[cfg(target_os = "ios")]
#[derive(Debug, Default)]
struct UnavailableLinkServeRunner;

#[cfg(target_os = "ios")]
impl LinkServeRunner for UnavailableLinkServeRunner {
    fn start(
        &self,
        _request: solstone_core_sol_client::seam::LinkServeRequest,
    ) -> Result<Box<dyn solstone_core_sol_client::seam::LinkServeSession>, LinkServeError> {
        Err(LinkServeError::new(LinkServeErrorKind::RuntimeUnavailable))
    }
}

pub fn run_resident_command(handler: ResidentHandler, context: CommandContext<'_>) -> ExitCode {
    let shutdown = match RealShutdownSignal::install() {
        Ok(shutdown) => shutdown,
        Err(error) => {
            return render_output(CommandOutput::failure(
                format!(
                    "{}\n",
                    solstone_core_cli_copy::display(
                        "journal.cli.sol.resident.signal",
                        [("error", &error)]
                    )
                ),
                i32::from(EXIT_TEMPFAIL),
            ));
        }
    };

    let resident = match handler(context) {
        Ok(resident) => resident,
        Err(output) => return render_output(output),
    };

    print!("{}", resident.startup());
    if let Err(error) = io::stdout().flush() {
        return render_output(CommandOutput::failure(
            format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.sol.resident.startup",
                    [("error", &error)]
                )
            ),
            i32::from(EXIT_TEMPFAIL),
        ));
    }

    let output = resident.serve(&shutdown);
    render_output(output)
}

#[cfg(unix)]
struct RealShutdownSignal {
    signals: nix::sys::signal::SigSet,
}

#[cfg(unix)]
impl RealShutdownSignal {
    fn install() -> Result<Self, nix::errno::Errno> {
        use nix::sys::signal::{SigSet, Signal};

        let mut signals = SigSet::empty();
        signals.add(Signal::SIGINT);
        signals.add(Signal::SIGTERM);
        signals.thread_block()?;
        Ok(Self { signals })
    }
}

#[cfg(unix)]
impl ShutdownSignal for RealShutdownSignal {
    fn wait(&self) {
        self.signals
            .wait()
            .expect("sigwait on a blocked SIGINT/SIGTERM set cannot fail");
    }
}

#[cfg(windows)]
struct RealShutdownSignal {
    runtime: tokio::runtime::Runtime,
    signals: std::sync::Mutex<(
        tokio::signal::windows::CtrlC,
        tokio::signal::windows::CtrlBreak,
    )>,
}

#[cfg(windows)]
impl RealShutdownSignal {
    fn install() -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let signals = {
            let _entered = runtime.enter();
            (
                tokio::signal::windows::ctrl_c()?,
                tokio::signal::windows::ctrl_break()?,
            )
        };
        Ok(Self {
            runtime,
            signals: std::sync::Mutex::new(signals),
        })
    }
}

#[cfg(windows)]
impl ShutdownSignal for RealShutdownSignal {
    fn wait(&self) {
        let mut signals = self.signals.lock().expect("resident signal lock poisoned");
        let (ctrl_c, ctrl_break) = &mut *signals;
        self.runtime.block_on(async {
            tokio::select! {
                _ = ctrl_c.recv() => {},
                _ = ctrl_break.recv() => {},
            }
        });
    }
}

#[cfg(not(any(unix, windows)))]
struct RealShutdownSignal;

#[cfg(not(any(unix, windows)))]
impl RealShutdownSignal {
    fn install() -> Result<Self, String> {
        Err(solstone_core_cli_copy::text(
            "journal.cli.sol.resident.platform",
        ))
    }
}

#[cfg(not(any(unix, windows)))]
impl ShutdownSignal for RealShutdownSignal {
    fn wait(&self) {}
}

fn render_output(output: CommandOutput) -> ExitCode {
    print!("{}", output.stdout);
    eprint!("{}", output.stderr);
    let exit = u8::try_from(output.exit).unwrap_or(EXIT_TEMPFAIL);
    ExitCode::from(exit)
}

trait StdinProvider {
    fn read_if_piped(&self) -> IoResult<Option<String>>;
}

/// Reads the piped body through the provider only when a command asks for it.
struct ProviderBody<'a>(&'a dyn StdinProvider);

impl StdinSource for ProviderBody<'_> {
    fn read_body(&self) -> IoResult<String> {
        Ok(self.0.read_if_piped()?.unwrap_or_default())
    }
}

struct RealStdinProvider;

impl StdinProvider for RealStdinProvider {
    fn read_if_piped(&self) -> IoResult<Option<String>> {
        let mut stdin = std::io::stdin();
        if stdin.is_terminal() {
            return Ok(None);
        }
        let mut input = String::new();
        stdin.read_to_string(&mut input)?;
        Ok(Some(input))
    }
}

fn os_strings_to_strings(args: &[OsString]) -> Option<Vec<String>> {
    args.iter()
        .map(|arg| arg.to_str().map(str::to_string))
        .collect()
}

#[derive(Debug)]
struct SystemClock {
    started: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn monotonic(&self) -> Duration {
        self.started.elapsed()
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }
}

#[derive(Debug)]
struct RealFileProvider;

impl FileProvider for RealFileProvider {
    fn open_upload(
        &self,
        path: &Path,
    ) -> IoResult<Option<solstone_core_sol_client::transport::UploadSource>> {
        match fs::metadata(path) {
            Ok(metadata) if !metadata.is_file() => return Ok(None),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::NotADirectory
                        | io::ErrorKind::InvalidFilename
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error),
            Ok(_) => {}
        }
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // A regular file can be replaced by a FIFO between the check and open.
            options.custom_flags(nix::libc::O_NONBLOCK);
        }
        let file = options.open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        Ok(Some(
            solstone_core_sol_client::transport::UploadSource::new(file, metadata.len()),
        ))
    }

    fn read(&self, path: &Path) -> IoResult<Vec<u8>> {
        fs::read(path)
    }

    fn read_to_string(&self, path: &Path) -> IoResult<String> {
        fs::read_to_string(path)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn canonicalize(&self, path: &Path) -> IoResult<PathBuf> {
        fs::canonicalize(path)
    }
}

struct RealClientItemIdProvider;

impl ClientItemIdProvider for RealClientItemIdProvider {
    fn client_item_id(&self) -> String {
        let mut bytes = [0_u8; 16];
        let read = fs::File::open("/dev/urandom")
            .and_then(|mut file| file.read_exact(&mut bytes))
            .is_ok();
        if !read {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            bytes.copy_from_slice(&nanos.to_be_bytes());
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

#[derive(Debug)]
struct RealProcessSpawner;

impl ProcessSpawner for RealProcessSpawner {
    fn run(&self, program: &str, args: &[String]) -> IoResult<ProcessOutput> {
        let output = Command::new(program).args(args).output()?;
        Ok(ProcessOutput {
            status: output.status.code().unwrap_or(1),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}

#[derive(Debug)]
struct RealBuildIdentityProvider;

impl BuildIdentityProvider for RealBuildIdentityProvider {
    fn build_identity(&self, _journal: &Path) -> Option<serde_json::Value> {
        let spawner = RealProcessSpawner;
        let revision = spawner
            .run(
                "git",
                &[
                    "rev-parse".to_string(),
                    "--short".to_string(),
                    "HEAD".to_string(),
                ],
            )
            .ok()
            .filter(|output| output.status == 0)
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        Some(json!({
            "version": env!("CARGO_PKG_VERSION"),
            "revision": revision,
            "platform": {
                "system": env::consts::OS,
                "release": "",
                "machine": env::consts::ARCH,
                "python": "?"
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_time_reads_as_its_utc_day() {
        assert_eq!(utc_date(0), "1970-01-01");
        assert_eq!(utc_date(951_782_400), "2000-02-29");
        assert_eq!(utc_date(1_794_787_199), "2026-11-15");
        assert_eq!(utc_date(1_794_787_200), "2026-11-16");
    }

    const CLI_BOUNDARY_JSON: &str =
        include_str!("../../../fixtures/native-sol/cli-boundary-v1.json");

    fn cli_boundary_errors(value: &serde_json::Value) -> Vec<String> {
        let mut errors = Vec::new();
        let binary_count = value
            .get("binary_count")
            .and_then(serde_json::Value::as_u64);
        if binary_count != Some(1) {
            errors.push("binary_count must be one".to_owned());
        }
        let identities = value
            .get("identities")
            .and_then(serde_json::Value::as_object);
        let Some(identities) = identities else {
            errors.push("identities must be an object".to_owned());
            return errors;
        };
        let identity_names = identities
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>();
        if identity_names != string_values(&["journal", "solstone"]) {
            errors.push("identities must contain exactly journal and solstone".to_owned());
        }
        let Some(solstone) = identities.get("solstone") else {
            errors.push("solstone identity is missing".to_owned());
            return errors;
        };
        if solstone
            .get("journal_reach")
            .and_then(serde_json::Value::as_str)
            != Some("api-only")
        {
            errors.push("solstone journal reach must be api-only".to_owned());
        }
        // `solstone journal` enters the journal identity as a whole; it is
        // not one of solstone's own api-only commands.
        if solstone
            .get("journal_namespace")
            .and_then(serde_json::Value::as_str)
            != Some("journal")
        {
            errors.push("solstone journal namespace must be journal".to_owned());
        }
        let api = string_set(solstone, "api_commands", &mut errors);
        if api != string_values(&["call", "import", "status"]) {
            errors.push("solstone API command boundary drifted".to_owned());
        }
        let local = string_set(solstone, "invoking_device_commands", &mut errors);
        if local != string_values(&["link", "root", "skills"]) {
            errors.push("solstone invoking-device command boundary drifted".to_owned());
        }
        for duplicate in api.intersection(&local) {
            errors.push(format!("solstone command {duplicate} has two reaches"));
        }
        let forbidden_sol = string_set(solstone, "forbidden_direct_journal_commands", &mut errors);
        if forbidden_sol != string_values(&["--path", "check", "doctor", "notify", "path"]) {
            errors.push("solstone forbidden direct-journal command boundary drifted".to_owned());
        }
        let http_journal_calls = string_set(solstone, "http_paths", &mut errors);
        if http_journal_calls
            != string_values(&[
                "call journal agents",
                "call journal facet create",
                "call journal facet delete",
                "call journal facet mute",
                "call journal facet rename",
                "call journal facet show",
                "call journal facet unmute",
                "call journal facet update",
                "call journal facets",
                "call journal import",
                "call journal imports",
                "call journal read",
                "call journal retention config",
                "call journal retention list",
                "call journal search",
                "call journal storage-summary",
            ])
        {
            errors.push("solstone HTTP journal-call boundary drifted".to_owned());
        }
        let http_bindings = http_binding_map(solstone, &mut errors);
        let expected_http_bindings = binding_values(&[
            ("status", &["GET /app/network/api/status"]),
            ("call journal agents", &["GET /app/search/api/agents"]),
            (
                "call journal facet create",
                &["POST /app/settings/api/facet"],
            ),
            (
                "call journal facet delete",
                &["DELETE /app/settings/api/facet/{facet_name}"],
            ),
            (
                "call journal facet mute",
                &["PUT /app/settings/api/facet/{facet_name}"],
            ),
            (
                "call journal facet rename",
                &["POST /app/settings/api/facet/{facet_name}/rename"],
            ),
            (
                "call journal facet show",
                &["GET /app/settings/api/facet/{facet_name}"],
            ),
            (
                "call journal facet unmute",
                &["PUT /app/settings/api/facet/{facet_name}"],
            ),
            (
                "call journal facet update",
                &["PUT /app/settings/api/facet/{facet_name}"],
            ),
            ("call journal facets", &["GET /app/settings/api/facets"]),
            ("call journal import", &["GET /app/import/api/{timestamp}"]),
            ("call journal imports", &["GET /app/import/api/list"]),
            ("call journal read", &["GET /app/search/api/read"]),
            (
                "call journal retention config",
                &[
                    "GET /app/settings/api/storage",
                    "PUT /app/settings/api/storage",
                ],
            ),
            (
                "call journal retention list",
                &["POST /app/settings/api/storage/list"],
            ),
            ("call journal search", &["GET /app/search/api/search"]),
            (
                "call journal storage-summary",
                &["GET /app/settings/api/storage"],
            ),
        ]);
        if http_bindings != expected_http_bindings {
            errors.push("solstone HTTP method/route boundary drifted".to_owned());
        }
        let retired_sol = string_set(solstone, "retired_invocations", &mut errors);
        if retired_sol
            != string_values(&[
                "--path",
                "call journal export",
                "call journal facet doctor",
                "call journal facet merge",
                "call journal merge",
                "call journal news",
                "call journal news --write",
                "call journal retention purge",
                "check",
                "doctor",
                "notify",
                "path",
            ])
        {
            errors.push("retired solstone invocation census drifted".to_owned());
        }
        let Some(journal) = identities.get("journal") else {
            errors.push("journal identity is missing".to_owned());
            return errors;
        };
        if journal
            .get("journal_reach")
            .and_then(serde_json::Value::as_str)
            != Some("same-device")
        {
            errors.push("journal reach must be same-device".to_owned());
        }
        let may_use = string_set(journal, "may_use", &mut errors);
        if may_use != string_values(&["direct", "localhost-api", "service-process"]) {
            errors.push("journal allowed reach boundary drifted".to_owned());
        }
        let root = string_set(journal, "root_commands", &mut errors);
        if root
            != string_values(&[
                "--path", "check", "contract", "doctor", "indexer", "notify", "path", "root",
                "status",
            ])
        {
            errors.push("journal root command boundary drifted".to_owned());
        }
        let planned_local = string_set(journal, "planned_local_paths", &mut errors);
        if planned_local
            != string_values(&[
                "archive export",
                "archive merge",
                "facet doctor",
                "facet merge",
                "lock reset",
            ])
        {
            errors.push("journal planned local command boundary drifted".to_owned());
        }
        let service = string_set(journal, "service_commands", &mut errors);
        let expected = JOURNAL_HOST_COMMANDS
            .iter()
            .map(|command| (*command).to_owned())
            .collect::<std::collections::BTreeSet<_>>();
        if service != expected {
            errors.push("journal service command census drifted".to_owned());
        }
        let forbidden = string_set(journal, "forbidden_grammar", &mut errors);
        if !forbidden.contains("dotted-module") {
            errors.push("journal dotted-module grammar must be forbidden".to_owned());
        }
        let legacy = string_set(value, "legacy_exceptions", &mut errors);
        if legacy
            != string_values(&[
                "journal-dotted-module-dispatch",
                "journal-python-public-entrypoint",
            ])
        {
            errors.push("legacy exception census drifted".to_owned());
        }
        errors
    }

    fn string_values(values: &[&str]) -> std::collections::BTreeSet<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    fn binding_values(
        values: &[(&str, &[&str])],
    ) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
        values
            .iter()
            .map(|(path, bindings)| ((*path).to_owned(), string_values(bindings)))
            .collect()
    }

    fn http_binding_map(
        sol: &serde_json::Value,
        errors: &mut Vec<String>,
    ) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
        let Some(entries) = sol
            .get("http_bindings")
            .and_then(serde_json::Value::as_array)
        else {
            errors.push("http_bindings must be an array".to_owned());
            return std::collections::BTreeMap::new();
        };
        let mut output = std::collections::BTreeMap::new();
        for entry in entries {
            let Some(path) = entry.get("path").and_then(serde_json::Value::as_str) else {
                errors.push("http_bindings entry has no string path".to_owned());
                continue;
            };
            let Some(bindings) = entry.get("bindings").and_then(serde_json::Value::as_array) else {
                errors.push(format!("http_bindings {path} has no bindings array"));
                continue;
            };
            let mut projected = std::collections::BTreeSet::new();
            for binding in bindings {
                let method = binding.get("method").and_then(serde_json::Value::as_str);
                let route = binding.get("route").and_then(serde_json::Value::as_str);
                let (Some(method), Some(route)) = (method, route) else {
                    errors.push(format!("http_bindings {path} has a malformed binding"));
                    continue;
                };
                if !projected.insert(format!("{method} {route}")) {
                    errors.push(format!("http_bindings {path} contains a duplicate binding"));
                }
            }
            if projected.is_empty() {
                errors.push(format!("http_bindings {path} must not be empty"));
            }
            if output.insert(path.to_owned(), projected).is_some() {
                errors.push(format!("http_bindings contains duplicate path {path}"));
            }
        }
        output
    }

    fn string_set(
        value: &serde_json::Value,
        field: &str,
        errors: &mut Vec<String>,
    ) -> std::collections::BTreeSet<String> {
        let Some(items) = value.get(field).and_then(serde_json::Value::as_array) else {
            errors.push(format!("{field} must be an array"));
            return std::collections::BTreeSet::new();
        };
        let mut set = std::collections::BTreeSet::new();
        for item in items {
            let Some(item) = item.as_str() else {
                errors.push(format!("{field} contains a non-string"));
                continue;
            };
            if !set.insert(item.to_owned()) {
                errors.push(format!("{field} contains duplicate {item}"));
            }
        }
        set
    }

    #[test]
    fn cli_boundary_fixture_is_total_for_the_current_journal_host_census() {
        let value: serde_json::Value =
            serde_json::from_str(CLI_BOUNDARY_JSON).expect("parse CLI boundary fixture");
        assert_eq!(value["schema"], "solstone-cli-boundary-v1");
        assert_eq!(JOURNAL_HOST_COMMAND_COUNT, 41);
        assert_eq!(cli_boundary_errors(&value), Vec::<String>::new());
    }

    #[test]
    fn cli_boundary_fixture_rejects_two_reaches_and_a_missing_identity() {
        let mut value: serde_json::Value =
            serde_json::from_str(CLI_BOUNDARY_JSON).expect("parse CLI boundary fixture");
        value["identities"]["solstone"]["invoking_device_commands"] =
            serde_json::json!(["link", "status"]);
        value["identities"]["bridge"] = serde_json::json!({});
        let errors = cli_boundary_errors(&value);
        assert!(
            errors
                .iter()
                .any(|error| error == "solstone command status has two reaches")
        );
        assert!(
            errors
                .iter()
                .any(|error| error == "identities must contain exactly journal and solstone")
        );
    }

    use solstone_core_sol_client::convey_port::{DEFAULT_CONVEY_PORT, SOLSTONE_CONVEY_PORT_ENV};
    use solstone_core_sol_client::error::ClientError;
    use solstone_core_sol_client::link_credentials::StoreLoadOutcome;
    use solstone_core_sol_client::seam::{
        ExpectedLinkServeCall, ExpectedLinkServeSession, LinkServeBundle, LinkServeCarrierPolicy,
        LinkServeRequest, ScriptedHttpTransport, ScriptedLinkJoinPairingSeam,
        ScriptedLinkServeRunner,
    };

    struct PanicStdinProvider;

    impl StdinProvider for PanicStdinProvider {
        fn read_if_piped(&self) -> IoResult<Option<String>> {
            panic!("stdin must not be read for this route")
        }
    }

    struct FailingStdinProvider;

    impl StdinProvider for FailingStdinProvider {
        fn read_if_piped(&self) -> IoResult<Option<String>> {
            Err(io::Error::other("deliberate stdin failure"))
        }
    }

    /// Counts reads, and answers each with the body a caller piped.
    struct PipedStdinProvider {
        body: &'static str,
        reads: std::cell::Cell<usize>,
    }

    impl PipedStdinProvider {
        fn new(body: &'static str) -> Self {
            Self {
                body,
                reads: std::cell::Cell::new(0),
            }
        }
    }

    impl StdinProvider for PipedStdinProvider {
        fn read_if_piped(&self) -> IoResult<Option<String>> {
            self.reads.set(self.reads.get() + 1);
            Ok(Some(self.body.to_string()))
        }
    }

    /// A journal that is not there: every request is refused.
    struct RefusingTransport;

    impl HttpTransport for RefusingTransport {
        fn request(
            &self,
            _request: solstone_core_sol_client::transport::ApiRequest,
        ) -> Result<solstone_core_sol_client::transport::HttpResponse, ClientError> {
            Err(ClientError::unreachable(None))
        }

        fn upload(
            &self,
            _request: solstone_core_sol_client::transport::UploadRequest,
        ) -> Result<solstone_core_sol_client::transport::HttpResponse, ClientError> {
            Err(ClientError::unreachable(None))
        }

        fn open_sse(
            &self,
            _request: solstone_core_sol_client::transport::SseRequest,
        ) -> Result<solstone_core_sol_client::transport::SseStream, ClientError> {
            Err(ClientError::unreachable(None))
        }
    }

    struct EmptyStdinProvider;

    impl StdinProvider for EmptyStdinProvider {
        fn read_if_piped(&self) -> IoResult<Option<String>> {
            Ok(None)
        }
    }

    fn os_args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    fn temp_path(name: &str) -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix(&format!("solstone-core-sol-{name}-"))
            .tempdir()
            .expect("tempdir")
    }

    fn write_link_serve_bundle(config: &Path, label: &str) -> LinkServeBundle {
        // A P-256 self-signed CA whose journal id is the bundle's below.
        const CERT: &str = "-----BEGIN CERTIFICATE-----\nMIIBizCCATGgAwIBAgIUaAtxcLWxD/p1oqh/9Aocs3XqohIwCgYIKoZIzj0EAwIw\nGjEYMBYGA1UEAwwPam91cm5hbCB0ZXN0IENBMCAXDTI2MTEwMzIwMzA1N1oYDzIx\nMjYxMDEwMjAzMDU3WjAaMRgwFgYDVQQDDA9qb3VybmFsIHRlc3QgQ0EwWTATBgcq\nhkjOPQIBBggqhkjOPQMBBwNCAASjAUrtvHhXImO9uNkYvS23BVGgrfiDjKIIX6dy\n9ypRVytQTOr22rJTMz1Ho3UL3CCPgI3vE++74Td1ksv4VEtFo1MwUTAdBgNVHQ4E\nFgQUtHl+/hoa8sO3oNNBye16XSzrmIswHwYDVR0jBBgwFoAUtHl+/hoa8sO3oNNB\nye16XSzrmIswDwYDVR0TAQH/BAUwAwEB/zAKBggqhkjOPQQDAgNIADBFAiEAt5nD\nKg4ulCZR5pf3n3o6UrGnMyeC7zSwY9nxImwYzYwCIAIRhpaTkFcdo8xh+WZbnRf3\nKsepBLM5i/VJXfBt8/L/\n-----END CERTIFICATE-----\n";
        const JID: &str = "32eb4572-27d1-8392-baa2-6e4ea0b1c953";

        let bundle_dir = config.join("solstone-observer").join("spl").join(label);
        fs::create_dir_all(&bundle_dir).expect("create link serve bundle directory");
        fs::write(bundle_dir.join("private.pem"), "PRIVATE\n").expect("write private key");
        fs::write(bundle_dir.join("cert.pem"), CERT).expect("write client certificate");
        fs::write(bundle_dir.join("chain.pem"), CERT).expect("write certificate chain");
        fs::write(bundle_dir.join("home_attestation.jwt"), "attestation.jwt")
            .expect("write home attestation");
        fs::write(
            bundle_dir.join("peer.json"),
            format!(
                r#"{{"instance_id":"{JID}","home_label":"Home","paired_at":"2026-07-26T00:00:00Z","local_endpoints":[]}}"#
            ),
        )
        .expect("write peer metadata");

        LinkServeBundle {
            private_key_pem: "PRIVATE\n".to_string(),
            client_cert_pem: CERT.to_string(),
            ca_chain_pem: vec![CERT.to_string()],
            home_attestation: "attestation.jwt".to_string(),
            instance_id: JID.to_string(),
            home_label: "Home".to_string(),
            paired_at: "2026-07-26T00:00:00Z".to_string(),
            endpoints: vec![],
            local_endpoints: json!([]),
            relay_access: Some(StoreLoadOutcome::Absent),
        }
    }

    fn observed_wrapper_ports(env: &BTreeMap<String, String>) -> Vec<ResolvedConveyPort> {
        let ports = std::cell::RefCell::new(Vec::new());
        let factory = |port| {
            ports.borrow_mut().push(port);
            Box::new(RefusingTransport) as Box<dyn HttpTransport>
        };
        let pairing = ScriptedLinkJoinPairingSeam::new(vec![]);
        let runner = ScriptedLinkServeRunner::new(vec![]);

        assert_ne!(
            run_about_with_runtime(&[], env, &factory),
            ExitCode::SUCCESS
        );
        assert_ne!(
            run_dispatched_with_runtime(
                &os_args(&["status"]),
                &[],
                &PanicStdinProvider,
                env,
                &factory,
            ),
            ExitCode::SUCCESS
        );
        assert_ne!(
            run_top_level_link_with_runtime(
                &os_args(&["link", "join", "--code", "not-a-code"]),
                &os_args(&["join", "--code", "not-a-code"]),
                &PanicStdinProvider,
                env,
                &factory,
                &pairing,
                &runner,
            ),
            ExitCode::SUCCESS
        );
        pairing.assert_done();
        runner.assert_done();
        ports.into_inner()
    }

    #[test]
    fn resolve_convey_port_defaults_when_unset() {
        assert_eq!(
            resolve_command_port(&BTreeMap::new(), &[]),
            Ok(ResolvedConveyPort {
                port: DEFAULT_CONVEY_PORT,
                explicit: false,
            })
        );
    }

    #[test]
    fn production_wrappers_construct_the_default_convey_target() {
        let expected = ResolvedConveyPort {
            port: DEFAULT_CONVEY_PORT,
            explicit: false,
        };
        assert_eq!(
            observed_wrapper_ports(&BTreeMap::new()),
            vec![expected, expected, expected]
        );
    }

    #[test]
    fn production_wrappers_preserve_explicit_default_port() {
        let env = BTreeMap::from([(
            SOLSTONE_CONVEY_PORT_ENV.to_string(),
            DEFAULT_CONVEY_PORT.to_string(),
        )]);
        let expected = ResolvedConveyPort {
            port: DEFAULT_CONVEY_PORT,
            explicit: true,
        };
        assert_eq!(
            observed_wrapper_ports(&env),
            vec![expected, expected, expected]
        );
    }

    #[test]
    fn production_wrappers_construct_the_assigned_convey_target() {
        let env = BTreeMap::from([(SOLSTONE_CONVEY_PORT_ENV.to_string(), "6200".to_string())]);
        let expected = ResolvedConveyPort {
            port: 6200,
            explicit: true,
        };
        assert_eq!(
            observed_wrapper_ports(&env),
            vec![expected, expected, expected]
        );
    }

    #[test]
    fn link_help_returns_before_collecting_the_process_environment() {
        assert_eq!(
            run_top_level_link_with_env_provider(
                &os_args(&["link", "--help"]),
                &os_args(&["--help"]),
                &PanicStdinProvider,
                &|| panic!("link help must not collect the process environment"),
            ),
            ExitCode::SUCCESS
        );
    }

    #[test]
    fn about_help_and_extra_args_return_before_collecting_the_process_environment() {
        for (args, expected) in [
            (os_args(&["--help"]), ExitCode::SUCCESS),
            (os_args(&["-h"]), ExitCode::SUCCESS),
            (os_args(&["extra"]), ExitCode::from(EXIT_USAGE)),
            (os_args(&["--json"]), ExitCode::from(EXIT_USAGE)),
            (os_args(&["--jsonl"]), ExitCode::from(EXIT_USAGE)),
        ] {
            assert_eq!(
                run_about_with_env_provider(&args, &|| {
                    panic!("about help and usage errors must not collect the process environment")
                }),
                expected,
                "args={args:?}"
            );
        }
    }

    #[test]
    fn resolve_convey_port_accepts_decimal_range() {
        for (value, expected) in [("6200", 6200), ("5015", 5015), ("1", 1), ("65535", 65535)] {
            let env = BTreeMap::from([(SOLSTONE_CONVEY_PORT_ENV.to_string(), value.to_string())]);
            assert_eq!(
                resolve_command_port(&env, &[]),
                Ok(ResolvedConveyPort {
                    port: expected,
                    explicit: true,
                })
            );
        }
    }

    #[test]
    fn resolve_convey_port_rejects_invalid_explicit_values() {
        for value in ["", "0", "-1", "65536", "abc", "5015 "] {
            let env = BTreeMap::from([(SOLSTONE_CONVEY_PORT_ENV.to_string(), value.to_string())]);
            let output =
                resolve_command_port(&env, &[]).expect_err("invalid convey port must fail");
            assert_eq!(output.exit, i32::from(EXIT_CONFIG), "value={value:?}");
            assert!(output.stderr.ends_with('\n'), "value={value:?}");
            assert!(
                output.stderr.contains(SOLSTONE_CONVEY_PORT_ENV),
                "value={value:?}"
            );
            assert!(output.stderr.contains('1'), "value={value:?}");
            assert!(output.stderr.contains("65535"), "value={value:?}");
        }
    }

    #[test]
    fn resolve_command_port_localizes_human_errors_and_keeps_machine_modes_english() {
        let env = BTreeMap::from([
            (SOLSTONE_CONVEY_PORT_ENV.to_string(), "0".to_string()),
            ("SOLSTONE_LOCALE".to_string(), "es-419".to_string()),
        ]);
        let expected_spanish = format!(
            "{}\n",
            solstone_core_cli_copy::render_for("es-419", "journal.cli.client.port.invalid", &[])
        );
        let expected_english = format!(
            "{}\n",
            solstone_core_cli_copy::render_for(
                solstone_core_cli_copy::ENGLISH,
                "journal.cli.client.port.invalid",
                &[]
            )
        );
        assert_ne!(expected_spanish, expected_english);

        let human = resolve_command_port(&env, &[]).expect_err("invalid port must fail");
        assert_eq!(human.exit, i32::from(EXIT_CONFIG));
        assert_eq!(human.stderr, expected_spanish);

        for flag in ["--json", "--jsonl"] {
            let machine = resolve_command_port(&env, &os_args(&[flag]))
                .expect_err("invalid port must fail in machine mode");
            assert_eq!(machine.exit, i32::from(EXIT_CONFIG));
            assert_eq!(machine.stderr, expected_english, "flag={flag}");
        }
    }

    #[test]
    fn about_and_dispatched_and_link_reject_bad_convey_ports_before_runtime_work() {
        let stdin = PanicStdinProvider;
        let factory = |_port| -> Box<dyn HttpTransport> {
            panic!("invalid outbound port must fail before transport construction")
        };

        for value in ["", "0", "-1", "65536", "abc", "5015 "] {
            let env = BTreeMap::from([(SOLSTONE_CONVEY_PORT_ENV.to_string(), value.to_string())]);
            assert_eq!(
                run_about_with_runtime(&[], &env, &factory),
                ExitCode::from(EXIT_CONFIG),
                "about value={value:?}"
            );
            for (all_args, command_args) in [
                (os_args(&["status"]), vec![]),
                (os_args(&["import"]), vec![]),
                (
                    os_args(&["call", "journal", "search"]),
                    os_args(&["journal", "search"]),
                ),
            ] {
                assert_eq!(
                    run_dispatched_with_runtime(&all_args, &command_args, &stdin, &env, &factory),
                    ExitCode::from(EXIT_CONFIG),
                    "dispatched={all_args:?} value={value:?}"
                );
            }
            for (all_args, command_args) in [
                (
                    os_args(&["link", "join", "--code", "not-a-code"]),
                    os_args(&["join", "--code", "not-a-code"]),
                ),
                (
                    os_args(&["link", "serve", "--port", "0"]),
                    os_args(&["serve", "--port", "0"]),
                ),
            ] {
                let pairing = ScriptedLinkJoinPairingSeam::new(vec![]);
                let runner = ScriptedLinkServeRunner::new(vec![]);
                assert_eq!(
                    run_top_level_link_with_runtime(
                        &all_args,
                        &command_args,
                        &stdin,
                        &env,
                        &factory,
                        &pairing,
                        &runner,
                    ),
                    ExitCode::from(EXIT_CONFIG),
                    "link={all_args:?} value={value:?}"
                );
                pairing.assert_done();
                runner.assert_done();
            }
        }
    }

    #[test]
    fn help_usage_and_unsupported_commands_precede_invalid_convey_port() {
        let env = BTreeMap::from([(SOLSTONE_CONVEY_PORT_ENV.to_string(), "0".to_string())]);
        let factory = |_port| -> Box<dyn HttpTransport> {
            panic!("help, usage errors, and unsupported commands must precede transport")
        };

        for (args, expected) in [
            (os_args(&["--help"]), ExitCode::SUCCESS),
            (os_args(&["-h"]), ExitCode::SUCCESS),
            (os_args(&["extra"]), ExitCode::from(EXIT_USAGE)),
            (os_args(&["--json"]), ExitCode::from(EXIT_USAGE)),
            (os_args(&["--jsonl"]), ExitCode::from(EXIT_USAGE)),
        ] {
            assert_eq!(
                run_about_with_runtime(&args, &env, &factory),
                expected,
                "about args={args:?}"
            );
        }

        let pairing = ScriptedLinkJoinPairingSeam::new(vec![]);
        let runner = ScriptedLinkServeRunner::new(vec![]);
        assert_eq!(
            run_top_level_link_with_runtime(
                &os_args(&["link", "--help"]),
                &os_args(&["--help"]),
                &PanicStdinProvider,
                &env,
                &factory,
                &pairing,
                &runner,
            ),
            ExitCode::SUCCESS
        );
        pairing.assert_done();
        runner.assert_done();

        assert_eq!(
            run_dispatched_with_runtime(
                &os_args(&["call", "does-not-exist", "list"]),
                &os_args(&["does-not-exist", "list"]),
                &PanicStdinProvider,
                &env,
                &factory,
            ),
            ExitCode::from(EXIT_USAGE)
        );
    }

    #[test]
    fn link_serve_listener_port_is_independent_of_convey_port() {
        let root = temp_path("convey-port-link-serve");
        let config = root.path().join("config");
        let env = BTreeMap::from([
            (SOLSTONE_CONVEY_PORT_ENV.to_string(), "6200".to_string()),
            ("XDG_CONFIG_HOME".to_string(), config.display().to_string()),
        ]);
        let bundle = write_link_serve_bundle(&config, "laptop");
        let ports = std::cell::RefCell::new(Vec::new());
        let factory = |port| {
            ports.borrow_mut().push(port);
            Box::new(ScriptedHttpTransport::new(vec![])) as Box<dyn HttpTransport>
        };
        let pairing = ScriptedLinkJoinPairingSeam::new(vec![]);
        let runner = ScriptedLinkServeRunner::new(vec![ExpectedLinkServeCall {
            expected: LinkServeRequest {
                label: "laptop".to_string(),
                port: 0,
                access: solstone_core_sol_client::seam::LinkServeAccess::DEFAULT,
                policy: LinkServeCarrierPolicy::RelayPermitted,
                relay_origin: None,
                bundle,
                bundle_dir: config.join("solstone-observer").join("spl").join("laptop"),
            },
            result: Ok(ExpectedLinkServeSession {
                bound_port: 54321,
                serve_result: Ok(()),
            }),
        }]);
        let all_args = os_args(&["link", "serve", "--label", "laptop", "--port", "0"]);
        let command_args = os_args(&["serve", "--label", "laptop", "--port", "0"]);

        assert_eq!(
            run_top_level_link_with_runtime(
                &all_args,
                &command_args,
                &EmptyStdinProvider,
                &env,
                &factory,
                &pairing,
                &runner,
            ),
            ExitCode::SUCCESS
        );
        assert_eq!(
            ports.into_inner(),
            vec![ResolvedConveyPort {
                port: 6200,
                explicit: true,
            }]
        );
        pairing.assert_done();
        runner.assert_done();
    }

    #[test]
    fn version_output_matches_restored_native_contract() {
        let output = version_output();
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit, 0);
        assert_eq!(
            output.stdout,
            format!("solstone {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn buffered_usage_error_output_stays_byte_identical_without_resident_arm() {
        let output = usage_error_output(&[]);
        assert_eq!(output.stdout, "");
        assert_eq!(output.stderr, "Usage: solstone <command> [args...]\n");
        assert_eq!(output.exit, i32::from(EXIT_USAGE));
    }

    #[test]
    fn help_output_matches_restored_root_contract_shape() {
        let output = help_output();
        assert_eq!(output.exit, 0);
        assert_eq!(output.stderr, "");
        assert!(
            output
                .stdout
                .starts_with("solstone - your journal, from the command line\n\n")
        );
        assert!(
            output
                .stdout
                .contains("Usage: solstone <command> [args...]\n")
        );
        for cmd in [
            "about", "status", "call", "import", "mcp", "journal", "update", "skills", "link",
        ] {
            let line = output
                .stdout
                .lines()
                .find(|line| line.starts_with(&format!("  {cmd}  ")))
                .unwrap_or_else(|| {
                    panic!("missing described root command `{cmd}`:\n{}", output.stdout)
                });
            assert!(
                line.trim_start().len() > cmd.len() + 2,
                "root command `{cmd}` must include a one-line description: {line:?}"
            );
        }
        assert!(output.stdout.contains("This computer\n  mcp  "));
        assert!(output.stdout.contains("Apps (solstone call <app>):\n"));
        assert!(output.stdout.contains("  call journal\n"));
        assert!(!output.stdout.contains("Journal: "));
        assert!(!output.stdout.contains("Days: "));
    }

    #[test]
    fn call_help_lists_native_groups_and_journal_compat() {
        let output = help::render_call_root_help();
        assert!(output.contains("Usage: solstone call <app> <verb> [args...]"));
        assert!(output.contains("  activities\n"));
        assert!(output.contains("  journal\n"));
    }

    #[test]
    fn production_link_join_dispatch_supplies_pairing_seam() {
        let env = BTreeMap::new();
        let transport = ScriptedHttpTransport::new(vec![]);
        let clock = SystemClock::default();
        let files = RealFileProvider;
        let args = ["link", "join", "--code", "not-a-code"]
            .iter()
            .map(|value| (*value).to_string())
            .collect::<Vec<_>>();

        match dispatch_top_level_link_with_runtime_seams(
            &args,
            TopLevelLinkRuntime {
                env: &env,
                stdin: "".into(),
                transport: &transport,
                clock: &clock,
                files: &files,
                link_pairing: link_join_pairing_seam(),
                link_serve: link_serve_runner(),
                link_status_probe: None,
            },
        ) {
            LinkDispatch::Buffered(output) => {
                assert_eq!(output.stdout, "");
                assert_eq!(output.exit, 1);
                assert!(!output.stderr.contains("Link pairing seam is unavailable"));
                assert!(
                    output
                        .stderr
                        .contains("Pair code did not match an accepted form")
                );
            }
            LinkDispatch::Resident { .. } => panic!("link join must stay buffered"),
        }
        transport.assert_done();
    }

    #[test]
    fn project_root_resolution_returns_an_existing_directory() {
        assert!(
            resolve_project_root()
                .expect("project root should resolve")
                .is_dir()
        );
    }

    #[test]
    fn project_root_prefers_installed_package_layout_over_checkout_ancestor() {
        let root = temp_path("installed-root");
        let checkout = root.path().join("checkout");
        let bin = checkout.join(".venv").join("bin");
        let site_packages = checkout
            .join(".venv")
            .join("lib")
            .join("python3.13")
            .join("site-packages");
        fs::create_dir_all(checkout.join(".git")).expect("create .git");
        fs::write(checkout.join("pyproject.toml"), "[project]\n").expect("write pyproject");
        write_layout_share(&checkout.join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT));
        fs::create_dir_all(site_packages.join("solstone")).expect("create installed package");
        fs::write(site_packages.join("solstone").join("__init__.py"), "").expect("write init");
        fs::create_dir_all(&bin).expect("create bin");

        let resolved = resolve_project_root_from_executable(&bin.join("sol"))
            .expect("installed project root should resolve");
        assert_eq!(resolved, site_packages.canonicalize().unwrap());
    }

    #[test]
    fn project_root_uses_executable_checkout_ancestry_without_cwd_fallback() {
        let root = temp_path("checkout-root");
        let checkout = root.path().join("checkout");
        let bin = checkout.join("core").join("target").join("debug");
        fs::create_dir_all(checkout.join(".git")).expect("create .git");
        fs::write(checkout.join("pyproject.toml"), "[project]\n").expect("write pyproject");
        // A `solstone` package directory alone is no longer a checkout payload:
        // the payload lives under `core/payload` and is recognised by the same
        // three anchors the installed layout uses.
        fs::create_dir_all(checkout.join("solstone")).expect("create package dir");
        fs::create_dir_all(&bin).expect("create bin");
        assert!(
            resolve_project_root_from_executable(&bin.join("sol")).is_err(),
            "a package directory without the payload must not resolve"
        );

        let payload = checkout.join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT);
        write_layout_share(&payload);
        let resolved = resolve_project_root_from_executable(&bin.join("sol"))
            .expect("checkout should resolve");
        assert_eq!(resolved, payload);
    }

    #[test]
    fn project_root_errors_when_executable_artifact_is_unclassified() {
        let root = temp_path("unclassified-root");
        let bin = root.path().join("bin");
        fs::create_dir_all(&bin).expect("create bin");
        let error = resolve_project_root_from_executable(&bin.join("sol")).unwrap_err();
        assert!(error.to_string().contains(
            "native solstone project root resolution failed: could not locate source checkout or installed solstone package"
        ));
    }

    fn write_layout_share(share: &Path) {
        for relative in [
            solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
            solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
            solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
        ] {
            let path = share.join(relative);
            fs::create_dir_all(path.parent().expect("anchor parent")).expect("anchor dir");
            fs::write(&path, relative).expect("anchor");
        }
        fs::create_dir_all(share.join("solstone/talent")).expect("talent");
        fs::create_dir_all(share.join("solstone/apps")).expect("apps");
    }

    #[test]
    fn project_root_resolves_share_layout_and_fails_when_anchor_removed() {
        let root = temp_path("share-layout-root");
        let prefix = root.path().join("tree");
        let bin = prefix.join("bin");
        fs::create_dir_all(&bin).expect("bin");
        write_layout_share(&prefix.join("share"));
        let resolved = resolve_project_root_from_executable(&bin.join("sol"))
            .expect("share layout should resolve");
        assert_eq!(resolved, prefix.join("share"));
        fs::remove_file(
            prefix
                .join("share")
                .join(solstone_core_journal::LAYOUT_BUNDLE_ANCHOR),
        )
        .expect("remove bundle");
        assert!(resolve_project_root_from_executable(&bin.join("sol")).is_err());
    }

    #[test]
    fn service_host_command_moves_to_journal() {
        assert_eq!(
            service_moved_output(OsStr::new("think"), &[]),
            CommandOutput::failure(
                "'think' moved to 'solstone journal think'; run that instead.\n(commands that run the journal on this computer are under 'solstone journal'; see 'solstone journal --help'.)\n",
                SERVICE_MOVED_EXIT,
            )
        );
    }

    #[test]
    fn unknown_command_is_explicitly_unsupported() {
        assert_eq!(
            unsupported_output(&[]),
            CommandOutput::failure(
                "Unsupported native solstone command.\n",
                i32::from(EXIT_USAGE)
            )
        );
    }

    #[test]
    fn invalid_flag_prints_usage() {
        let output = usage_error_output(&[]);
        assert_eq!(output.stdout, "");
        assert_eq!(output.exit, i32::from(EXIT_USAGE));
        assert_eq!(output.stderr, "Usage: solstone <command> [args...]\n");
    }

    #[test]
    fn root_help_and_proof_routes_do_not_read_stdin() {
        let provider = PanicStdinProvider;
        for args in [
            vec![],
            os_args(&["-v"]),
            os_args(&["--help"]),
            os_args(&["-h"]),
            os_args(&["help"]),
            os_args(&["--version"]),
            os_args(&["-V"]),
            os_args(&["root"]),
            os_args(&["does-not-exist"]),
            os_args(&["think"]),
            os_args(&["call"]),
            os_args(&["call", "--help"]),
            os_args(&["call", "activities", "--help"]),
            os_args(&["call", "activities", "list", "--help"]),
            os_args(&["import", "--help"]),
        ] {
            let _ = run_with_stdin_provider("sol", args, &provider);
        }
    }

    #[test]
    fn routes_that_take_no_body_never_read_stdin() {
        // A caller that holds stdin open and never writes would block any read.
        let env = BTreeMap::new();
        let factory = |_port| Box::new(RefusingTransport) as Box<dyn HttpTransport>;
        for (all_args, command_args) in [
            (os_args(&["status"]), vec![]),
            (
                os_args(&["call", "journal", "search", "anything"]),
                os_args(&["journal", "search", "anything"]),
            ),
            (
                os_args(&[
                    "call",
                    "activities",
                    "create",
                    "--facet",
                    "work",
                    "--day",
                    "20261104",
                    "--title",
                    "t",
                    "--activity",
                    "meeting",
                ]),
                os_args(&[
                    "activities",
                    "create",
                    "--facet",
                    "work",
                    "--day",
                    "20261104",
                    "--title",
                    "t",
                    "--activity",
                    "meeting",
                ]),
            ),
        ] {
            let _ = run_dispatched_with_runtime(
                &all_args,
                &command_args,
                &PanicStdinProvider,
                &env,
                &factory,
            );
        }
    }

    #[test]
    fn a_command_that_takes_a_body_reads_its_pipe_once() {
        let env = BTreeMap::new();
        let factory = |_port| Box::new(RefusingTransport) as Box<dyn HttpTransport>;
        let all_args = os_args(&[
            "call",
            "activities",
            "create",
            "--facet",
            "work",
            "--day",
            "20261104",
        ]);
        let command_args = os_args(&[
            "activities",
            "create",
            "--facet",
            "work",
            "--day",
            "20261104",
        ]);

        // A JSON array is read and then refused as not an object, before any request.
        let piped = PipedStdinProvider::new("[]");
        assert_eq!(
            run_dispatched_with_runtime(&all_args, &command_args, &piped, &env, &factory),
            ExitCode::from(1)
        );
        assert_eq!(piped.reads.get(), 1);

        // A failed read still ends the command the way it always has.
        assert_eq!(
            run_dispatched_with_runtime(
                &all_args,
                &command_args,
                &FailingStdinProvider,
                &env,
                &factory,
            ),
            ExitCode::from(EXIT_TEMPFAIL)
        );
    }

    #[test]
    fn retired_invocations_are_nonzero_without_runtime_side_effects() {
        let provider = PanicStdinProvider;
        for args in [
            os_args(&["--path"]),
            os_args(&["path"]),
            os_args(&["doctor"]),
            os_args(&["check"]),
            os_args(&["call", "journal", "export"]),
            os_args(&["call", "journal", "facet", "doctor"]),
            os_args(&["call", "journal", "facet", "merge"]),
            os_args(&["call", "journal", "merge"]),
            os_args(&["call", "journal"]),
            os_args(&["call", "journal", "facet"]),
            os_args(&["notify", "hello"]),
        ] {
            let outcome = evaluate_args(&args);
            assert!(matches!(outcome, Outcome::Unsupported { .. }));
            assert_ne!(
                run_with_stdin_provider("sol", args, &provider),
                ExitCode::SUCCESS
            );
        }
    }

    #[test]
    fn moved_stub_dispatches_and_exits_two() {
        let args = vec![
            "navigate".to_string(),
            "--unknown".to_string(),
            "extra".to_string(),
        ];
        let env = BTreeMap::new();
        let transport = ScriptedHttpTransport::new(vec![]);
        let output = solstone_core_sol_client_cli::dispatch_sol_call_with_seams(
            &args,
            &env,
            "",
            DispatchSeams {
                transport: &transport,
                clock: None,
                files: None,
                build_identity: None,
                client_item_ids: None,
                notification_sink: None,
            },
        );

        assert_eq!(output.exit, 2);
        assert_eq!(
            output.stderr,
            "Moved to `solstone journal navigate` — run that instead.\n"
        );
        transport.assert_done();
    }

    #[test]
    fn call_journal_matches_only_exact_native_leaves() {
        let journal = os_args(&["call", "journal", "search"]);
        let journal_outcome = evaluate_args(&journal);
        assert!(matches!(journal_outcome, Outcome::Migrated { .. }));

        let http_leaf = os_args(&["call", "entities", "search"]);
        let http_outcome = evaluate_args(&http_leaf);
        assert!(matches!(http_outcome, Outcome::Migrated { .. }));

        let unknown = os_args(&["call", "not-real", "list"]);
        let unknown_outcome = evaluate_args(&unknown);
        assert!(matches!(unknown_outcome, Outcome::Unsupported { .. }));

        let partial = os_args(&["call", "journal", "sear"]);
        let partial_outcome = evaluate_args(&partial);
        assert!(matches!(partial_outcome, Outcome::Unsupported { .. }));
    }

    #[test]
    fn retired_contract_is_unsupported_not_compat() {
        assert!(matches!(
            evaluate_args(&os_args(&["contract"])),
            Outcome::Unsupported { .. }
        ));
    }
    #[test]
    fn about_reads_the_configured_journal_and_falls_back_only_on_404() {
        use solstone_core_sol_client::seam::{ExpectedHttpCall, ScriptedHttpTransport};
        use solstone_core_sol_client::transport::{HttpResponse, TimeoutPolicy};
        let response = |status, body: serde_json::Value| HttpResponse {
            status,
            headers: Vec::new(),
            body: serde_json::to_vec(&body).unwrap(),
            policy: TimeoutPolicy::Api,
        };
        let facts = solstone_core_about::About::from_facts(
            "1.2.3",
            None,
            "ubuntu".into(),
            "24.04".into(),
            "x86_64".into(),
        );
        let current = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: about_request("/api/system/about"),
            result: Ok(response(200, serde_json::to_value(&facts).unwrap())),
        }]);
        assert_eq!(
            about_output(&current).stdout,
            "journal 1.2.3 · ubuntu 24.04 · x86_64\n"
        );
        current.assert_done();
        let legacy = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: about_request("/api/system/about"),
                result: Ok(response(404, json!({}))),
            },
            ExpectedHttpCall::Request {
                expected: about_request("/api/system/status"),
                result: Ok(response(200, json!({"version":{"current":"1.2.2"}}))),
            },
        ]);
        assert_eq!(about_output(&legacy).stdout, "journal 1.2.2\n");
        legacy.assert_done();
        let unavailable = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: about_request("/api/system/about"),
            result: Err(solstone_core_sol_client::error::ClientError::timeout(None)),
        }]);
        assert_ne!(about_output(&unavailable).exit, 0);
        unavailable.assert_done();
        let mut malformed = serde_json::to_value(&facts).unwrap();
        malformed["about"] = json!("PRIVATE HOST PATH");
        let inconsistent = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: about_request("/api/system/about"),
            result: Ok(response(200, malformed)),
        }]);
        assert_ne!(about_output(&inconsistent).exit, 0);
        inconsistent.assert_done();
        for status in [200, 403, 503] {
            let refused = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: about_request("/api/system/about"),
                result: Ok(response(status, json!({}))),
            }]);
            assert_ne!(about_output(&refused).exit, 0);
            refused.assert_done();
        }
    }

    struct MockUpdateFetch {
        script_path: PathBuf,
        fetch_called: std::sync::Mutex<bool>,
    }

    const MOCK_INSTALLER_BYTES: &[u8] = b"#!/bin/sh\nexit 0\n";

    impl solstone_core_update::InstallerFetch for MockUpdateFetch {
        fn fetch(
            &self,
            _source: solstone_core_update::InstallerSource,
        ) -> std::io::Result<PathBuf> {
            *self.fetch_called.lock().unwrap() = true;
            if !self.script_path.exists() {
                let _ = fs::write(&self.script_path, MOCK_INSTALLER_BYTES);
            }
            Ok(self.script_path.clone())
        }
    }

    struct MockUpdateRunner {
        responses: std::sync::Mutex<Vec<solstone_core_update::InstallerOutput>>,
        recorded_args: std::sync::Mutex<Vec<Vec<OsString>>>,
    }

    impl solstone_core_update::InstallerRunner for MockUpdateRunner {
        fn run(
            &self,
            _program: &Path,
            args: &[OsString],
            _stdin: solstone_core_update::StdinMode,
        ) -> std::io::Result<solstone_core_update::InstallerOutput> {
            self.recorded_args.lock().unwrap().push(args.to_vec());
            let mut list = self.responses.lock().unwrap();
            if list.is_empty() {
                Ok(solstone_core_update::InstallerOutput {
                    success: true,
                    exit_code: Some(0),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                })
            } else {
                Ok(list.remove(0))
            }
        }
    }

    struct MockUpdateCatalogue;
    impl solstone_core_update::PlatformCatalogue for MockUpdateCatalogue {
        fn listing(
            &self,
            _lane: &str,
            _version: Option<&str>,
        ) -> Result<solstone_core_update::CatalogueListing, solstone_core_update::CatalogueRefusal>
        {
            let sha = solstone_core_update::auth::hex(&solstone_core_update::auth::sha256(
                MOCK_INSTALLER_BYTES,
            ));
            Ok(solstone_core_update::CatalogueListing {
                platform_version: "2.0.49-r1".to_owned(),
                journal_version: "2.0.49".to_owned(),
                desktop_version: None,
                installer: Some(solstone_core_update::InstallerCopy {
                    filename: "install.sh".to_owned(),
                    sha256: sha,
                    revision: 24,
                }),
                bootstrap: None,
                pq: Some(solstone_core_update::auth::VerifiedPqAuthorization {
                    trust_bytes: b"fixture-trust".to_vec(),
                    offer_bytes: b"fixture-offer".to_vec(),
                    offer_sha256: solstone_core_update::auth::hex(
                        &solstone_core_update::auth::sha256(b"fixture-offer"),
                    ),
                    offer_sequence: 1,
                    policy_generation: 1,
                    cached_trust_path: None,
                    cached_offer_path: None,
                    installer_length: Some(MOCK_INSTALLER_BYTES.len() as u64),
                    bootstrap_length: None,
                    advisory_sequence: Some(1),
                    advisory_path: Some(format!("security/advisories/{}.json", "a".repeat(64))),
                    advisory_linux_floor: None,
                    advisory_document: None,
                    advisory_signature: None,
                }),
            })
        }
    }

    struct MockUpdatePackageProbe(bool);
    impl solstone_core_update::PackageProbe for MockUpdatePackageProbe {
        fn payload_matches(&self, _executable: &Path, _version: &str) -> bool {
            true
        }
        fn owns_journal(&self, _executable: &Path) -> bool {
            self.0
        }
    }

    #[cfg(unix)]
    fn update_tree(root: &Path, role: &str) -> (PathBuf, PathBuf, PathBuf) {
        let prefix = root.join("local");
        let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let entry = format!("2.0.48-{}", &digest[..12]);
        let dir = prefix.join("versions").join(&entry);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin/solstone"), b"#!/bin/sh\n").unwrap();
        fs::write(dir.join(".archive-sha256"), digest).unwrap();
        let policy = if role == "cli" { "none" } else { "start" };
        fs::write(
            prefix.join("install-receipt"),
            format!("role={role}\nservice_policy={policy}\nsignature_verification=verified\n"),
        )
        .unwrap();
        fs::write(
            dir.join(".release"),
            "product=solstone-journal\nversion=2.0.48\nupgrade_epoch=epoch-1\nretention_window=3\nstate_reader_min=1.0.0\nstate_reader_max=2.0.48\n",
        )
        .unwrap();
        let current = prefix.join("current");
        std::os::unix::fs::symlink(format!("versions/{entry}"), &current).unwrap();

        let data = root.join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:{role}]\nrole={role}\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = root.join("etc");

        let exe = prefix.join("current/bin/solstone");
        (exe, data, etc)
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn automatic_commands_distinguish_a_saved_choice_from_a_mixed_install() {
        use solstone_core_update::automatic::{CHOICE_FILENAME, STATE_FILENAME};
        for role in ["journal", "cli"] {
            let temp = tempfile::tempdir().unwrap();
            let (exe, data, etc) = update_tree(temp.path(), role);
            fs::create_dir_all(etc.join("solstone")).unwrap();
            fs::write(etc.join("solstone/install.conf"),
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.48-r1\n\n[component:desktop]\nrole=desktop\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-linux\npackage_version=2.0.48-1\nservice_policy=skip-service\n").unwrap();
            let run = |args: &[&str]| {
                run_with_update_seams(
                    &args.iter().map(OsString::from).collect::<Vec<_>>(),
                    true,
                    &exe,
                    Some(&data),
                    &etc,
                    &MockUpdateCatalogue,
                    &MockUpdateFetch {
                        script_path: temp.path().join("install.sh"),
                        fetch_called: std::sync::Mutex::new(false),
                    },
                    &MockUpdateRunner {
                        responses: std::sync::Mutex::new(vec![]),
                        recorded_args: std::sync::Mutex::new(vec![]),
                    },
                    &MockUpdatePackageProbe(false),
                )
            };
            let choice = data.join(CHOICE_FILENAME);
            let refused = run(&["--automatic", "on", "--json"]);
            assert_eq!(refused.exit, 1);
            let body: serde_json::Value = serde_json::from_str(&refused.stdout).unwrap();
            assert_eq!(body["code"], "not-eligible");
            assert_eq!(
                body["message"],
                solstone_core_cli_copy::render_for(
                    "en-US",
                    "journal.cli.sol.update.automatic.mixed",
                    &[]
                )
            );
            assert!(!choice.exists());
            fs::write(&choice, "on\n").unwrap();
            let guidance = run(&["--automatic", "on"]);
            assert_eq!(guidance.exit, 1);
            assert_eq!(run(&["--automatic", "status"]).stdout, guidance.stdout);
            fs::write(
                data.join(STATE_FILENAME),
                r#"{"last_check_unix":123,"last_result":"not-eligible"}"#,
            )
            .unwrap();
            let after = run(&["--automatic", "status"]);
            assert_eq!(after.exit, 0);
            assert_eq!(after.stdout, guidance.stdout);
            let status = run(&["--automatic", "status", "--json"]);
            let body: serde_json::Value = serde_json::from_str(&status.stdout).unwrap();
            assert_eq!(body["choice"], "on");
            assert_eq!(body["eligible"], false);
            assert_eq!(body["last_result"], "not-eligible");
        }
    }

    #[cfg(unix)]
    #[test]
    fn update_public_dispatch_reports_available_check_without_side_effects() {
        let temp = tempfile::tempdir().unwrap();
        let (exe, data, etc) = update_tree(temp.path(), "journal");
        let receipt_path = data.join("install.conf");
        let ini = fs::read_to_string(&receipt_path).unwrap();
        let probe = MockUpdatePackageProbe(false);

        let catalogue = MockUpdateCatalogue;
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(vec![]),
            recorded_args: std::sync::Mutex::new(Vec::new()),
        };
        let fetch = MockUpdateFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: std::sync::Mutex::new(false),
        };

        let out = run_with_update_seams(
            &[OsString::from("--check")],
            true,
            &exe,
            Some(&data),
            &etc,
            &catalogue,
            &fetch,
            &runner,
            &probe,
        );

        assert_eq!(out.exit, 0);
        assert!(
            out.stdout.contains("2.0.48")
                && out.stdout.contains("2.0.49-r1")
                && out.stdout.contains("platform-tree")
                && out.stdout.contains("release")
        );
        assert_eq!(fs::read_to_string(&receipt_path).unwrap(), ini);
        assert!(!data.join("update-hold").exists());
        assert!(runner.recorded_args.lock().unwrap().is_empty());
        assert!(!*fetch.fetch_called.lock().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn update_public_dispatch_handles_package_consent_rejection() {
        let temp = tempfile::tempdir().unwrap();
        let (exe, data, etc) = update_tree(temp.path(), "journal");
        let probe = MockUpdatePackageProbe(false);

        let catalogue = MockUpdateCatalogue;
        let rejection_json = r#"{"status":"refusal","root_code":"unknown-argument","message":"unrecognized option --confirm-package-command"}"#;
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(vec![solstone_core_update::InstallerOutput {
                success: false,
                exit_code: Some(1),
                stdout: rejection_json.as_bytes().to_vec(),
                stderr: Vec::new(),
            }]),
            recorded_args: std::sync::Mutex::new(Vec::new()),
        };
        let fetch = MockUpdateFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: std::sync::Mutex::new(false),
        };

        let out = run_with_update_seams(
            &[],
            true,
            &exe,
            Some(&data),
            &etc,
            &catalogue,
            &fetch,
            &runner,
            &probe,
        );

        assert_ne!(out.exit, 0);
        assert!(
            out.stdout.contains("unknown-argument")
                && out.stdout.contains("confirm-package-command")
        );
    }

    #[test]
    fn update_public_dispatch_refuses_on_non_linux_targets() {
        let temp = tempfile::tempdir().unwrap();
        let exe = PathBuf::from("/bin/solstone");
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        let probe = MockUpdatePackageProbe(false);
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(Vec::new()),
            recorded_args: std::sync::Mutex::new(Vec::new()),
        };
        let catalogue = MockUpdateCatalogue;
        let fetch = MockUpdateFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: std::sync::Mutex::new(false),
        };

        let out = run_with_update_seams(
            &[],
            false,
            &exe,
            Some(&data),
            &etc,
            &catalogue,
            &fetch,
            &runner,
            &probe,
        );

        assert_eq!(out.exit, 1);
        assert!(out.stdout.contains("non-linux"));
        assert!(!*fetch.fetch_called.lock().unwrap());
        assert_eq!(runner.recorded_args.lock().unwrap().len(), 0);
    }

    #[test]
    fn update_help_renders_prose_on_all_platforms() {
        let temp = tempfile::tempdir().unwrap();
        let exe = PathBuf::from("/bin/solstone");
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        let probe = MockUpdatePackageProbe(false);
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(Vec::new()),
            recorded_args: std::sync::Mutex::new(Vec::new()),
        };
        let catalogue = MockUpdateCatalogue;
        let fetch = MockUpdateFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: std::sync::Mutex::new(false),
        };

        let out = run_with_update_seams(
            &[OsString::from("--help")],
            false,
            &exe,
            Some(&data),
            &etc,
            &catalogue,
            &fetch,
            &runner,
            &probe,
        );

        assert_eq!(out.exit, 0);
        assert!(
            out.stdout.contains("solstone update "),
            "expected usage line in help output: {}",
            out.stdout
        );
        for flag in [
            "--check",
            "--json",
            "--lane",
            "--version",
            "--hold",
            "--unhold",
            "--yes",
            "--automatic",
            "--help",
        ] {
            assert!(
                out.stdout.contains(flag),
                "missing {flag} in help output: {}",
                out.stdout
            );
        }
        assert!(!out.stdout.contains("--rollback"));
        assert!(!out.stdout.contains("--verify-target"));
        assert!(!out.stdout.contains("--verify-minisig"));
        assert!(!*fetch.fetch_called.lock().unwrap());
        assert_eq!(runner.recorded_args.lock().unwrap().len(), 0);
    }

    #[test]
    fn update_verify_target_dispatches_before_help_interception() {
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(vec![]),
            recorded_args: std::sync::Mutex::new(vec![]),
        };
        let fetch = MockUpdateFetch {
            script_path: PathBuf::from("unused"),
            fetch_called: std::sync::Mutex::new(false),
        };
        let out = run_with_update_seams(
            &[OsString::from("--verify-target"), OsString::from("--help")],
            true,
            Path::new("/usr/bin/solstone"),
            None,
            Path::new("/etc"),
            &MockUpdateCatalogue,
            &fetch,
            &runner,
            &MockUpdatePackageProbe(false),
        );
        assert_eq!(out.exit, 2);
        assert!(out.stderr.contains("--verify-target"));
        assert!(out.stdout.is_empty());

        let out_ms = run_with_update_seams(
            &[OsString::from("--verify-minisig"), OsString::from("--help")],
            true,
            Path::new("/usr/bin/solstone"),
            None,
            Path::new("/etc"),
            &MockUpdateCatalogue,
            &fetch,
            &runner,
            &MockUpdatePackageProbe(false),
        );
        assert_eq!(out_ms.exit, 2);
        assert!(out_ms.stderr.contains("--verify-minisig"));
        assert!(out_ms.stdout.is_empty());
    }
    #[test]
    fn update_without_an_owner_directory_refuses_before_fetch_or_mutation() {
        let runner = MockUpdateRunner {
            responses: std::sync::Mutex::new(vec![]),
            recorded_args: std::sync::Mutex::new(vec![]),
        };
        let catalogue = MockUpdateCatalogue;
        let fetch = MockUpdateFetch {
            script_path: PathBuf::from("unused"),
            fetch_called: std::sync::Mutex::new(false),
        };
        let args = ["--hold", "--json"].map(OsString::from);
        let out = run_with_update_seams(
            &args,
            true,
            Path::new("/usr/bin/solstone"),
            None,
            Path::new("/etc"),
            &catalogue,
            &fetch,
            &runner,
            &MockUpdatePackageProbe(true),
        );
        assert_ne!(out.exit, 0);
        let json: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
        assert_eq!(json["code"], "hold-unknown");
        assert_eq!(json["hold"], "unknown");
        assert!(!*fetch.fetch_called.lock().unwrap());
        assert!(runner.recorded_args.lock().unwrap().is_empty());
    }

    #[test]
    fn dispatch_sol_call_streaming_flushes_link_pair_before_polling_without_duplication() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        use serde_json::json;
        use solstone_core_sol_client::command::StdoutFlushSink;
        use solstone_core_sol_client::mark_text::{mark_from_jid, spoken_mark};
        use solstone_core_sol_client::seam::{Clock, ExpectedHttpCall};
        use solstone_core_sol_client::transport::{
            ApiRequest, HttpMethod, HttpResponse, TimeoutPolicy,
        };

        const JID: &str = "01234567-89ab-8cde-8f01-23456789abcd";
        const LINK: &str = "solstone://pair?n=stream1&fp=sha256:001122&h=192.168.1.9:7657";

        let spec = mark_from_jid(JID).expect("mark").to_render_spec();
        let spoken = spoken_mark(&spec);
        let events: Rc<RefCell<Vec<&'static str>>> = Rc::new(RefCell::new(Vec::new()));
        let flushed_text: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));

        struct Sink {
            events: Rc<RefCell<Vec<&'static str>>>,
            flushed: Rc<RefCell<String>>,
        }
        impl StdoutFlushSink for Sink {
            fn flush_stdout(&self, chunk: &str) {
                self.events.borrow_mut().push("flush");
                self.flushed.borrow_mut().push_str(chunk);
            }
        }
        struct FakeClock {
            now: RefCell<u64>,
            events: Rc<RefCell<Vec<&'static str>>>,
        }
        impl Clock for FakeClock {
            fn now(&self) -> SystemTime {
                UNIX_EPOCH + Duration::from_secs(*self.now.borrow())
            }
            fn monotonic(&self) -> Duration {
                Duration::from_secs(*self.now.borrow())
            }
            fn sleep(&self, d: Duration) {
                self.events.borrow_mut().push("sleep");
                *self.now.borrow_mut() += d.as_secs().max(1);
            }
        }

        let ok = |value: serde_json::Value| HttpResponse {
            status: 200,
            headers: vec![],
            body: value.to_string().into_bytes(),
            policy: TimeoutPolicy::Api,
        };
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/network/pair-start".to_owned(),
                    params: vec![],
                    json: Some(json!({"device_label": ""})),
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(ok(json!({
                    "nonce": "stream1",
                    "pair_link": LINK,
                    "ca_fingerprint": "001122"
                }))),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/network/api/identity".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(ok(json!({
                    "committed": true,
                    "availability": "ready",
                    "instance_id": JID,
                    "mark": spec
                }))),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/network/api/devices".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(ok(json!({"devices": []}))),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/network/api/devices".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(ok(json!({"devices": [{
                    "fingerprint": "sha256:dev1",
                    "device_label": "Laptop",
                    "paired_at": "2026-12-05T00:00:00Z"
                }]}))),
            },
        ]);
        let clock = FakeClock {
            now: RefCell::new(100),
            events: Rc::clone(&events),
        };
        let sink = Rc::new(Sink {
            events: Rc::clone(&events),
            flushed: Rc::clone(&flushed_text),
        });
        let args = vec![
            "link".to_owned(),
            "pair".to_owned(),
            "--timeout".to_owned(),
            "5".to_owned(),
        ];
        let env = BTreeMap::new();
        let out = dispatch_sol_call_streaming(
            &args,
            &env,
            "",
            DispatchSeams {
                transport: &transport,
                clock: Some(&clock),
                files: None,
                build_identity: None,
                client_item_ids: None,
                notification_sink: None,
            },
            false,
            sink,
        );
        assert_eq!(out.exit, 0);
        assert_eq!(&*events.borrow(), &["flush", "sleep"]);
        let flushed = flushed_text.borrow();
        assert_eq!(
            flushed.lines().next(),
            Some(format!("pair-link: {LINK}").as_str())
        );
        assert!(flushed.contains(&spoken), "{flushed}");
        assert!(!out.stdout.contains("pair-link:"), "{}", out.stdout);
        assert!(out.stdout.contains("Laptop"), "{}", out.stdout);
        transport.assert_done();
    }

    #[test]
    fn top_level_mcp_forwarding_defaults_bare_and_json_to_connect() {
        let os = |items: &[&str]| items.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(mcp_journal_args(&os(&[])), os(&["mcp", "connect"]));
        assert_eq!(
            mcp_journal_args(&os(&["--json"])),
            os(&["mcp", "connect", "--json"])
        );
        assert_eq!(
            mcp_journal_args(&os(&["connect", "--json"])),
            os(&["mcp", "connect", "--json"])
        );
        assert_eq!(mcp_journal_args(&os(&["status"])), os(&["mcp", "status"]));
        assert_eq!(mcp_journal_args(&os(&["--help"])), os(&["mcp", "--help"]));
        assert_eq!(
            mcp_journal_args(&os(&["token", "list"])),
            os(&["mcp", "token", "list"])
        );
    }
}
