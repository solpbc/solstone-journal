// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::process::ExitCode;

mod facet_copy;
#[cfg(not(target_os = "ios"))]
mod facet_names;
pub mod help;
mod host;
mod init;
mod layout;
mod local_ops;
pub mod manifest;
mod notify;
mod notify_handler;
#[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
mod pds;
#[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
pub use pds::owner::Atmosphere;
#[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
mod pds_policy;
mod processes;
mod recovery;
mod runner;

#[cfg(test)]
mod test_support;

pub use runner::{NativeExecutableError, sibling_native_in_dir};

fn terminal_language() -> &'static str {
    solstone_core_cli_copy::terminal_locale().unwrap_or(solstone_core_cli_copy::ENGLISH)
}

fn process_language(args: &[OsString]) -> &'static str {
    if args
        .iter()
        .take_while(|arg| arg.as_os_str() != "--")
        .any(|arg| {
            matches!(
                arg.to_str(),
                Some("--json" | "--jsonl" | "--raw" | "--windows-service")
            ) || arg.to_string_lossy().starts_with("--installation-")
        })
    {
        solstone_core_cli_copy::ENGLISH
    } else {
        terminal_language()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalCommand {
    Help,
    Version,
    Known {
        token: &'static str,
        rest: Vec<OsString>,
        verbose: bool,
    },
    Local {
        token: &'static str,
        rest: Vec<OsString>,
        verbose: bool,
    },
    HiddenNative {
        argv: Vec<OsString>,
    },
    DottedModule,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Help(String),
    Version(String),
    Rejected,
    LocalSuccess {
        stdout: String,
        stderr: String,
    },
    LocalFailure {
        stdout: String,
        stderr: String,
        exit: u8,
    },
    ProcessLaunched,
    ProcessFailure {
        stderr: String,
        exit: u8,
    },
}

pub trait ProcessSpawner {
    fn spawn(&self, program: &OsStr, args: &[OsString]) -> std::io::Result<()>;
}

pub struct RealProcessSpawner {
    #[cfg(windows)]
    admitted: Option<solstone_core_system::process::AdmittedWindowsLaunch>,
    #[cfg(windows)]
    installed: Option<solstone_core_system::process::InstalledTaskLaunchRequest>,
}

impl ProcessSpawner for RealProcessSpawner {
    fn spawn(&self, program: &OsStr, args: &[OsString]) -> std::io::Result<()> {
        runner::exec_process(
            program,
            args,
            #[cfg(windows)]
            self.admitted.as_ref(),
            #[cfg(windows)]
            self.installed.as_ref(),
        )
    }
}

#[cfg(windows)]
pub use solstone_core_system::owner_path::{
    add_commands_to_owner_path, remove_commands_from_owner_path,
};

/// Put back the resident that a Velopack update or reinstall took down.
///
/// 🔴 Velopack stops every process under the install root to apply an update,
/// and a Setup run over an installed build does the same; nothing started the
/// resident again, so it stayed down until the owner ran `solstone journal
/// service start`. Velopack runs this hook from the *new* build, inside a bounded hook
/// window, and then sweeps the install root once more: a child started from
/// the root is killed with it (measured on Windows 11, `Update.exe apply`). So
/// the hook starts Windows PowerShell, which lives outside the root, to wait
/// until nothing runs from the root any more and only then run the hidden
/// `service __resume-after-update` step. That step decides: a service the
/// owner stopped stays stopped. The task's recovery trigger is the backstop.
#[cfg(windows)]
pub fn resume_service_after_update() {
    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    // The canonical entry lives in <root>\current\bin. Resume through
    // solstone.exe.
    let Some(root) = executable.ancestors().nth(3) else {
        return;
    };
    let solstone = executable.with_file_name("solstone.exe");
    let (Some(solstone), Some(root)) = (solstone.to_str(), root.to_str()) else {
        return;
    };
    let system_root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    // The updater reads this hook's output to its end. A child that inherited
    // the same pipes would hold them open, and the updater would wait out its
    // hook timeout on a process it never started.
    solstone_core_system::process::stop_standard_handle_inheritance();
    let _ = resume_waiter_command(root, solstone, std::path::Path::new(&system_root)).spawn();
}

/// The Windows PowerShell process that waits out the updater's sweep.
///
/// It runs from the Windows directory. Velopack starts the hook in
/// `<root>\current`, and a child left there would hold that folder as its
/// working directory for as long as it waits. The force-stop at the start of
/// the next Setup never reaches it, because its image is in System32, and a
/// folder that is some process's working directory cannot be renamed, so that
/// Setup fails with "Access is denied".
#[cfg(windows)]
fn resume_waiter_command(
    root: &str,
    solstone: &str,
    system_root: &std::path::Path,
) -> std::process::Command {
    use std::os::windows::process::CommandExt;

    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let powershell = system_root
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let mut command = std::process::Command::new(powershell);
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &resume_after_update_script(root, solstone),
        ])
        .current_dir(system_root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        // A console with no window: the step and its own Task Scheduler
        // worker inherit it instead of opening one in front of the owner.
        .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    // Launch-only variables are admitted once, by the process they were
    // minted for; an inherited one makes the new process refuse to start.
    for name in solstone_core_system::process::launch_only_environment_names() {
        command.env_remove(name);
    }
    command
}

/// The waiter the post-update hook hands to Windows PowerShell. Paths travel
/// as single-quoted literals (a quote doubled), which PowerShell never
/// expands, and a Windows path cannot contain a double quote.
///
/// Velopack relaunches the journal app from the root right after an update,
/// so an app process started after this waiter is not the sweep it waits
/// out; counting it would hold the resident back for the whole deadline.
/// Everything older, this hook's own process included, still counts.
#[cfg(any(windows, test))]
fn resume_after_update_script(root: &str, solstone: &str) -> String {
    let literal = |value: &str| format!("'{}'", value.replace('\'', "''"));
    format!(
        "$root={}; $solstone={}; $app={}; $self=[Diagnostics.Process]::GetCurrentProcess().StartTime; \
         $deadline=[DateTime]::UtcNow.AddMinutes(2); \
         do {{ Start-Sleep -Seconds 2; $busy=@(Get-CimInstance Win32_Process | Where-Object {{ $_.ExecutablePath -and $_.ExecutablePath.StartsWith($root + '\\', [StringComparison]::OrdinalIgnoreCase) -and \
         -not ([IO.Path]::GetFileName($_.ExecutablePath) -ieq $app -and $_.CreationDate -gt $self) }}).Count }} \
         while ($busy -gt 0 -and [DateTime]::UtcNow -lt $deadline); \
         & $solstone journal service __resume-after-update; exit $LASTEXITCODE",
        literal(root),
        literal(solstone),
        literal(JOURNAL_APP_EXECUTABLE)
    )
}

/// The Windows journal app's executable, which Velopack starts after an update.
#[cfg(any(windows, test))]
const JOURNAL_APP_EXECUTABLE: &str = "journal-app.exe";

/// Run the same-device journal command surface as its own process identity.
#[must_use]
pub fn run(args: Vec<OsString>) -> ExitCode {
    #[cfg(unix)]
    solstone_core_system::storage_privacy::set_private_umask();
    // Admission belongs to process entry, including local commands that never
    // exec a native sibling. Exec preserves this PID and its acknowledged identity.
    #[cfg(unix)]
    if std::env::var_os(solstone_core_system::lifecycle::HOSTED_GENERATION_ENV).is_some()
        || std::env::var_os(solstone_core_system::lifecycle::HOSTED_LAUNCH_ID_ENV).is_some()
    {
        let result = std::env::var_os("SOLSTONE_JOURNAL")
            .ok_or_else(|| std::io::Error::other("hosted child is missing SOLSTONE_JOURNAL"))
            .and_then(|journal| {
                solstone_core_system::lifecycle::acknowledge_hosted_child_admission(
                    std::path::Path::new(&journal),
                )
                .map_err(std::io::Error::other)
            });
        if let Err(error) = result {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.journal.process.admission",
                    [("detail", &error)]
                )
            );
            return ExitCode::from(70);
        }
    }
    #[cfg(windows)]
    let admitted = match solstone_core_system::process::receive_windows_launch() {
        Ok(admitted) => admitted,
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::MessageDetail::from(error)
                    .context("journal.cli.journal.process.admission")
                    .render(process_language(&args))
            );
            return ExitCode::from(70);
        }
    };
    #[cfg(windows)]
    let installed = match runner::installed_task_request(&args, admitted.as_ref()) {
        Ok(installed) => installed,
        Err(error) => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.journal.process.admission",
                    [("detail", &error)]
                )
            );
            return ExitCode::from(70);
        }
    };
    let spawner = RealProcessSpawner {
        #[cfg(windows)]
        admitted,
        #[cfg(windows)]
        installed,
    };
    match dispatch(evaluate_args(&args), &spawner) {
        Outcome::Help(text) | Outcome::Version(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Outcome::LocalSuccess { stdout, stderr } => {
            print!("{stdout}");
            eprint!("{stderr}");
            ExitCode::SUCCESS
        }
        Outcome::LocalFailure {
            stdout,
            stderr,
            exit,
        } => {
            print!("{stdout}");
            eprint!("{stderr}");
            ExitCode::from(exit)
        }
        // On Unix a real process launch replaces this process and never returns.
        Outcome::ProcessLaunched => ExitCode::SUCCESS,
        Outcome::ProcessFailure { stderr, exit } => {
            eprint!("{stderr}");
            ExitCode::from(exit)
        }
        Outcome::Rejected => {
            eprintln!(
                "{}",
                solstone_core_cli_copy::render_for(
                    process_language(&args),
                    "journal.cli.journal.help.usage",
                    &[]
                )
            );
            ExitCode::from(64)
        }
    }
}

#[must_use]
pub fn evaluate_args(args: &[OsString]) -> JournalCommand {
    let mut offset = 0;
    let mut verbose = false;
    if args
        .first()
        .is_some_and(|first| first == OsStr::new("-v") || first == OsStr::new("--verbose"))
    {
        verbose = true;
        offset = 1;
    }
    let Some(first) = args.get(offset) else {
        return JournalCommand::Help;
    };
    let rest = &args[offset + 1..];
    if first == OsStr::new("--help") || first == OsStr::new("-h") || first == OsStr::new("help") {
        return if rest.is_empty() {
            JournalCommand::Help
        } else {
            JournalCommand::Unknown
        };
    }
    if first == OsStr::new("--version") || first == OsStr::new("-V") {
        return if rest.is_empty() {
            JournalCommand::Version
        } else {
            JournalCommand::Unknown
        };
    }
    let Some(value) = first.to_str() else {
        return JournalCommand::Unknown;
    };
    // `__social` reaches social memory's command, which native binaries built
    // with `social-memory-dev` carry (shipped journals included); other
    // builds refuse it as unknown. `__bundles` works on bundles, in a journal
    // that has them. Any other journal refuses it as unknown too.
    if matches!(
        value,
        "__journal-route-inspect" | "__journal-route-repair" | "__social" | "__bundles"
    ) {
        return JournalCommand::HiddenNative {
            argv: std::iter::once(first.clone())
                .chain(rest.iter().cloned())
                .collect(),
        };
    }
    if let Some(token) = manifest::known_token(value) {
        if matches!(
            manifest::primitive_for(token),
            Some(
                manifest::Primitive::Path | manifest::Primitive::Status | manifest::Primitive::Root
            )
        ) && !rest.is_empty()
            && !(rest.len() == 1 && (rest[0] == "--help" || rest[0] == "-h"))
        {
            return JournalCommand::Unknown;
        }
        return JournalCommand::Known {
            token,
            rest: rest.to_vec(),
            verbose,
        };
    }
    if value == "recovery" {
        return match rest.first().and_then(|leaf| leaf.to_str()) {
            None | Some("--help" | "-h") => JournalCommand::Local {
                token: "recovery help",
                rest: rest.to_vec(),
                verbose,
            },
            Some(leaf) => {
                manifest::local_for(value, leaf).map_or(JournalCommand::Unknown, |token| {
                    JournalCommand::Local {
                        token,
                        rest: rest[1..].to_vec(),
                        verbose,
                    }
                })
            }
        };
    }
    if matches!(value, "archive" | "facet" | "lock") {
        let Some(leaf) = rest.first().and_then(|leaf| leaf.to_str()) else {
            return JournalCommand::Unknown;
        };
        return manifest::local_for(value, leaf).map_or(JournalCommand::Unknown, |token| {
            JournalCommand::Local {
                token,
                rest: rest[1..].to_vec(),
                verbose,
            }
        });
    }
    if value.contains('.') {
        JournalCommand::DottedModule
    } else {
        JournalCommand::Unknown
    }
}

#[must_use]
pub fn dispatch(command: JournalCommand, spawner: &dyn ProcessSpawner) -> Outcome {
    match command {
        JournalCommand::Help => Outcome::Help(help::render_help_for(terminal_language())),
        JournalCommand::Version => Outcome::Version(help::version_line()),
        JournalCommand::Known {
            token,
            rest,
            verbose,
        } => match manifest::primitive_for(token) {
            Some(manifest::Primitive::Path) => {
                if host::is_help_only(&rest) {
                    Outcome::LocalSuccess {
                        stdout: format!(
                            "{}\n",
                            solstone_core_cli_copy::render_for(
                                crate::terminal_language(),
                                "journal.cli.journal.help.path",
                                &[]
                            )
                        ),
                        stderr: String::new(),
                    }
                } else {
                    host::path()
                }
            }
            Some(manifest::Primitive::Status) => {
                if host::is_help_only(&rest) {
                    Outcome::LocalSuccess {
                        stdout: format!(
                            "{}\n",
                            solstone_core_cli_copy::render_for(
                                crate::terminal_language(),
                                "journal.cli.journal.help.status",
                                &[]
                            )
                        ),
                        stderr: String::new(),
                    }
                } else {
                    host::status()
                }
            }
            Some(manifest::Primitive::Root) => {
                if host::is_help_only(&rest) {
                    Outcome::LocalSuccess {
                        stdout: format!(
                            "{}\n",
                            solstone_core_cli_copy::render_for(
                                crate::terminal_language(),
                                "journal.cli.journal.help.root",
                                &[]
                            )
                        ),
                        stderr: String::new(),
                    }
                } else {
                    host::root()
                }
            }
            Some(manifest::Primitive::Init) => init::run(&rest),
            Some(manifest::Primitive::Notify) => notify::notify(&rest),
            Some(manifest::Primitive::Indexer) => local_ops::dispatch("indexer", &rest),
            Some(manifest::Primitive::About) => {
                let usage = || {
                    format!(
                        "{}\n",
                        solstone_core_cli_copy::render_for(
                            process_language(&rest),
                            "journal.cli.about.usage.journal",
                            &[]
                        )
                    )
                };
                if host::is_help_only(&rest) {
                    Outcome::LocalSuccess {
                        stdout: usage(),
                        stderr: String::new(),
                    }
                } else if rest.is_empty() {
                    Outcome::LocalSuccess {
                        stdout: format!(
                            "{}\n",
                            solstone_core_about::host_about_in(
                                env!("CARGO_PKG_VERSION"),
                                Some(solstone_core_cli_copy::cli_locale())
                            )
                            .about
                        ),
                        stderr: String::new(),
                    }
                } else {
                    Outcome::LocalFailure {
                        stdout: String::new(),
                        stderr: usage(),
                        exit: 64,
                    }
                }
            }
            #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
            Some(manifest::Primitive::Pds) => pds::dispatch(&rest),
            Some(manifest::Primitive::SetupCopy) => run_setup_copy(&rest),
            None => dispatch_process(token, &rest, verbose, spawner),
        },
        JournalCommand::Local { token, rest, .. } => local_ops::dispatch(token, &rest),
        JournalCommand::HiddenNative { argv } if argv[0] == "__bundles" && !has_bundles() => {
            Outcome::Rejected
        }
        JournalCommand::HiddenNative { argv } => dispatch_hidden_native(&argv, spawner),
        JournalCommand::DottedModule | JournalCommand::Unknown => Outcome::Rejected,
    }
}

fn has_bundles() -> bool {
    solstone_core_journal::resolve_current_journal()
        .is_ok_and(|journal| solstone_core_journal_config::bundles_released(&journal.path))
}

fn dispatch_hidden_native(owner_argv: &[OsString], spawner: &dyn ProcessSpawner) -> Outcome {
    let executable = match runner::sibling_native_for_current_executable("solstone-core") {
        Ok(executable) => executable,
        Err(error) => {
            return Outcome::ProcessFailure {
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        solstone_core_cli_copy::ENGLISH,
                        "journal.cli.journal.process.launch",
                        [("error", &error)]
                    )
                ),
                exit: 70,
            };
        }
    };
    match spawner.spawn(executable.as_os_str(), owner_argv) {
        Ok(()) => Outcome::ProcessLaunched,
        Err(error) => Outcome::ProcessFailure {
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    solstone_core_cli_copy::ENGLISH,
                    "journal.cli.journal.process.launch",
                    [("error", &error)]
                )
            ),
            exit: 70,
        },
    }
}

pub use help::JOURNAL_USAGE;

fn dispatch_process(
    token: &'static str,
    owner_argv: &[OsString],
    verbose: bool,
    spawner: &dyn ProcessSpawner,
) -> Outcome {
    dispatch_process_with_resolver(
        token,
        owner_argv,
        verbose,
        spawner,
        runner::sibling_native_for_current_executable,
    )
}

fn dispatch_process_with_resolver<F>(
    token: &'static str,
    owner_argv: &[OsString],
    _verbose: bool,
    spawner: &dyn ProcessSpawner,
    resolve: F,
) -> Outcome
where
    F: FnOnce(&str) -> Result<std::path::PathBuf, runner::NativeExecutableError>,
{
    let Some(native) = processes::native_process_spec_for(token) else {
        return Outcome::ProcessFailure {
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    process_language(owner_argv),
                    "journal.cli.journal.process.body",
                    [("token", &token)]
                )
            ),
            exit: 70,
        };
    };
    let executable = match resolve(native.binary) {
        Ok(executable) => executable,
        Err(error) => {
            let exit = match error {
                runner::NativeExecutableError::Missing { .. }
                | runner::NativeExecutableError::NonExecutable { .. } => 70,
                runner::NativeExecutableError::CurrentExe(_) => 70,
            };
            return Outcome::ProcessFailure {
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        process_language(owner_argv),
                        "journal.cli.journal.process.launch",
                        [("error", &error.render(process_language(owner_argv)))]
                    )
                ),
                exit,
            };
        }
    };
    dispatch_native_process(native, &executable, owner_argv, spawner)
}

fn dispatch_native_process(
    spec: &processes::NativeProcessSpec,
    executable: &std::path::Path,
    owner_argv: &[OsString],
    spawner: &dyn ProcessSpawner,
) -> Outcome {
    let args = runner::native_process_args(spec, owner_argv);
    match spawner.spawn(executable.as_os_str(), &args) {
        Ok(()) => Outcome::ProcessLaunched,
        Err(error) => Outcome::ProcessFailure {
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::display_for(
                    process_language(owner_argv),
                    "journal.cli.journal.process.launch",
                    [(
                        "error",
                        &runner::spawn_failure(&error, process_language(owner_argv))
                    )]
                )
            ),
            exit: 70,
        },
    }
}

pub const SETUP_COPY_USAGE: &str = "usage: solstone journal setup-copy [-h] [--json]\n";

pub fn run_setup_copy(rest: &[OsString]) -> Outcome {
    if host::is_help_only(rest) {
        Outcome::LocalSuccess {
            stdout: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.help.setup.copy",
                    &[]
                )
            ),
            stderr: String::new(),
        }
    } else if rest.len() == 1 && rest[0] == "--json" {
        let facts = solstone_core_thinking_copy::current_setup_facts();
        let copy = solstone_core_thinking_copy::localized_setup_copy(
            &facts,
            solstone_core_window_catalog::cli_locale(),
        );
        let output = format!(
            "{}\n",
            serde_json::to_string_pretty(&copy).expect("setup copy serializes")
        );
        Outcome::LocalSuccess {
            stdout: output,
            stderr: String::new(),
        }
    } else {
        Outcome::LocalFailure {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    process_language(rest),
                    "journal.cli.journal.help.setup.copy",
                    &[]
                )
            ),
            exit: 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_post_update_waiter_carries_paths_as_literals_and_runs_the_hidden_step() {
        let script = resume_after_update_script(
            "C:\\Users\\O'Brien $x\\AppData\\Local\\Journal",
            "C:\\Users\\O'Brien $x\\AppData\\Local\\Journal\\current\\bin\\solstone.exe",
        );
        assert!(script.starts_with("$root='C:\\Users\\O''Brien $x\\AppData\\Local\\Journal'; "));
        assert!(script.contains(
            "$solstone='C:\\Users\\O''Brien $x\\AppData\\Local\\Journal\\current\\bin\\solstone.exe'; "
        ));
        assert!(script.contains("StartsWith($root + '\\', [StringComparison]::OrdinalIgnoreCase)"));
        assert!(
            script
                .ends_with("& $solstone journal service __resume-after-update; exit $LASTEXITCODE")
        );
        assert!(!script.contains('"'));
        // Windows PowerShell 5.1 reads a command line in the system code page.
        assert!(script.is_ascii());
    }

    #[test]
    fn the_post_update_waiter_does_not_wait_on_an_app_started_after_it() {
        let script = resume_after_update_script(
            "C:\\Users\\Owner\\AppData\\Local\\Journal",
            "C:\\Users\\Owner\\AppData\\Local\\Journal\\current\\bin\\solstone.exe",
        );
        // Only the app's executable, by file name, and only an instance newer
        // than the waiter itself, is left out of the busy count.
        assert!(script.contains(&format!("$app='{JOURNAL_APP_EXECUTABLE}'")));
        assert!(script.contains("$self=[Diagnostics.Process]::GetCurrentProcess().StartTime"));
        assert!(script.contains(
            "-not ([IO.Path]::GetFileName($_.ExecutablePath) -ieq $app -and $_.CreationDate -gt $self)"
        ));
        let self_at = script.find("$self=").unwrap();
        assert!(self_at < script.find("do {").unwrap());
        assert!(script.is_ascii());
    }

    #[cfg(windows)]
    #[test]
    fn the_post_update_waiter_runs_outside_the_install_root() {
        // A waiter whose working directory is inside the root keeps the next
        // Setup from renaming `<root>\current` for as long as it waits.
        let root = "C:\\Users\\Owner\\AppData\\Local\\SolstoneJournal";
        let command = resume_waiter_command(
            root,
            "C:\\Users\\Owner\\AppData\\Local\\SolstoneJournal\\current\\bin\\solstone.exe",
            Path::new("C:\\Windows"),
        );
        let directory = command
            .get_current_dir()
            .expect("the waiter sets its own directory");
        assert_eq!(directory, Path::new("C:\\Windows"));
        assert!(!directory.starts_with(root));
    }
    use crate::manifest::{
        JOURNAL_COMMAND_COUNT, JOURNAL_HOST_COMMAND_COUNT, JOURNAL_HOST_COMMANDS, LOCAL_PATHS,
        ROOT_COMMANDS, all_leaf_paths, process_command_tokens,
    };
    use crate::processes::{NATIVE_PROCESS_SPECS, native_process_spec_for};
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    #[cfg(windows)]
    use std::path::Path;
    use std::path::PathBuf;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    struct PanicSpawner;

    impl ProcessSpawner for PanicSpawner {
        fn spawn(&self, _program: &OsStr, _args: &[OsString]) -> std::io::Result<()> {
            panic!("non-process dispatch must not spawn")
        }
    }

    #[derive(Default)]
    struct RecordingSpawner {
        calls: RefCell<Vec<(OsString, Vec<OsString>)>>,
    }

    impl ProcessSpawner for RecordingSpawner {
        fn spawn(&self, program: &OsStr, args: &[OsString]) -> std::io::Result<()> {
            self.calls
                .borrow_mut()
                .push((program.to_os_string(), args.to_vec()));
            Ok(())
        }
    }

    #[test]
    fn evaluate_args_recognizes_processes_and_preserves_owner_argv() {
        for token in process_command_tokens() {
            assert_eq!(
                evaluate_args(&args(&[token, "opaque", "--help", "a.b"])),
                JournalCommand::Known {
                    token,
                    rest: args(&["opaque", "--help", "a.b"]),
                    verbose: false,
                },
                "{token}"
            );
        }
    }

    #[test]
    fn evaluate_args_classifies_root_grammar() {
        assert_eq!(evaluate_args(&[]), JournalCommand::Help);
        assert_eq!(evaluate_args(&args(&["-v"])), JournalCommand::Help);
        assert_eq!(evaluate_args(&args(&["--help"])), JournalCommand::Help);
        assert_eq!(
            evaluate_args(&args(&["facet", "doctor", "--fix"])),
            JournalCommand::Local {
                token: "facet doctor",
                rest: args(&["--fix"]),
                verbose: false,
            }
        );
        assert_eq!(evaluate_args(&args(&["help"])), JournalCommand::Help);
        assert_eq!(
            evaluate_args(&args(&["--version"])),
            JournalCommand::Version
        );
        assert_eq!(evaluate_args(&args(&["-V"])), JournalCommand::Version);
        assert_eq!(
            evaluate_args(&args(&["help", "extra"])),
            JournalCommand::Unknown
        );
        assert_eq!(
            evaluate_args(&args(&["--version", "extra"])),
            JournalCommand::Unknown
        );
        assert_eq!(
            evaluate_args(&args(&["--verbose", "think", "-v"])),
            JournalCommand::Known {
                token: "think",
                rest: args(&["-v"]),
                verbose: true,
            }
        );
        assert_eq!(
            evaluate_args(&args(&["archive", "export", "--help"])),
            JournalCommand::Local {
                token: "archive export",
                rest: args(&["--help"]),
                verbose: false,
            }
        );
        assert_eq!(
            evaluate_args(&args(&["archive", "unknown"])),
            JournalCommand::Unknown
        );
        assert_eq!(
            evaluate_args(&args(&["status", "extra"])),
            JournalCommand::Unknown
        );
        assert_eq!(
            evaluate_args(&args(&["status", "--help"])),
            JournalCommand::Known {
                token: "status",
                rest: args(&["--help"]),
                verbose: false,
            }
        );
        let dotted = evaluate_args(&args(&["solstone.think.supervisor"]));
        assert_eq!(dotted, JournalCommand::DottedModule);
        assert_eq!(dispatch(dotted, &PanicSpawner), Outcome::Rejected);
        for retired_or_unknown in [
            args(&["news"]),
            args(&["news", "write"]),
            args(&["unknown-command"]),
        ] {
            let parsed = evaluate_args(&retired_or_unknown);
            assert_eq!(parsed, JournalCommand::Unknown, "{retired_or_unknown:?}");
            assert_eq!(
                dispatch(parsed, &PanicSpawner),
                Outcome::Rejected,
                "{retired_or_unknown:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn evaluate_args_preserves_non_utf8_owner_argv() {
        use std::os::unix::ffi::OsStringExt;

        assert_eq!(
            evaluate_args(&[OsString::from("think"), OsString::from_vec(vec![0xff])]),
            JournalCommand::Known {
                token: "think",
                rest: vec![OsString::from_vec(vec![0xff])],
                verbose: false,
            }
        );
        assert_eq!(
            evaluate_args(&[OsString::from_vec(vec![0xff])]),
            JournalCommand::Unknown
        );
    }

    #[cfg(unix)]
    #[test]
    fn notify_rejects_non_utf8_owner_argv_without_spawning() {
        use std::os::unix::ffi::OsStringExt;

        let outcome = dispatch(
            evaluate_args(&[OsString::from("notify"), OsString::from_vec(vec![0xff])]),
            &PanicSpawner,
        );
        assert!(matches!(
            outcome,
            Outcome::LocalFailure {
                stdout,
                stderr,
                exit: 75,
            } if stdout.is_empty() && stderr.contains("not valid UTF-8")
        ));
    }

    #[test]
    fn manifest_leaf_paths_are_unique_and_all_counted() {
        let paths = all_leaf_paths();
        let unique = paths
            .iter()
            .map(|path| path.join("\u{0}"))
            .collect::<BTreeSet<_>>();
        let hosted = cfg!(all(feature = "journal-pds", not(target_os = "ios")));
        assert_eq!(JOURNAL_COMMAND_COUNT, 61 + usize::from(hosted));
        assert_eq!(unique.contains("pds"), hosted);
        assert_eq!(paths.len(), JOURNAL_COMMAND_COUNT);
        assert_eq!(unique.len(), JOURNAL_COMMAND_COUNT);
        assert_eq!(JOURNAL_HOST_COMMAND_COUNT, 41);
    }

    fn expected_native_launch(token: &str) -> (&'static str, Vec<OsString>) {
        match token {
            "brain" => (
                "solstone-core",
                args(&["\u{1f}solstone-journal-brain-owner-v1", "brain"]),
            ),
            "depict" => ("solstone-core-depict", vec![]),
            "describe" => ("solstone-core-describe", args(&["--describe"])),
            "spl" => ("solstone-core", args(&["spl", "service"])),
            other => ("solstone-core", args(&[other])),
        }
    }

    #[test]
    fn forwarded_process_dispatch_routes_every_verb_with_expected_binary_and_argv() {
        let spawner = RecordingSpawner::default();
        let owner_argv = args(&["opaque", "--help", "has space"]);
        for spec in NATIVE_PROCESS_SPECS {
            let mut raw = vec![OsString::from(spec.token)];
            raw.extend(owner_argv.iter().cloned());
            let JournalCommand::Known {
                token,
                rest,
                verbose,
            } = evaluate_args(&raw)
            else {
                panic!("expected JournalCommand::Known for {}", spec.token);
            };
            assert_eq!(token, spec.token);
            assert_eq!(rest, owner_argv);
            assert!(!verbose);
            let outcome =
                dispatch_process_with_resolver(token, &rest, verbose, &spawner, |binary| {
                    Ok(PathBuf::from(format!("/native/{binary}")))
                });
            assert_eq!(outcome, Outcome::ProcessLaunched, "{}", spec.token);
        }
        let calls = spawner.calls.borrow();
        assert_eq!(calls.len(), NATIVE_PROCESS_SPECS.len());
        for (spec, (program, argv)) in NATIVE_PROCESS_SPECS.iter().zip(calls.iter()) {
            let (expected_binary, expected_preset) = expected_native_launch(spec.token);
            assert_eq!(
                program,
                OsStr::new(&format!("/native/{expected_binary}")),
                "{}",
                spec.token
            );
            let expected = [expected_preset, owner_argv.clone()].concat();
            assert_eq!(*argv, expected, "{}", spec.token);
        }

        let describe_spawner = RecordingSpawner::default();
        for (raw_args, expected_argv) in [
            (
                args(&["describe", "screen.webm", "-j", "2"]),
                args(&["--describe", "screen.webm", "-j", "2"]),
            ),
            (
                args(&["describe", "--frames-only", "screen.webm"]),
                args(&["--frames-only", "screen.webm"]),
            ),
            (
                args(&["describe", "screen.webm", "--frames-only"]),
                args(&["screen.webm", "--frames-only"]),
            ),
        ] {
            let JournalCommand::Known {
                token,
                rest,
                verbose,
            } = evaluate_args(&raw_args)
            else {
                panic!("expected JournalCommand::Known for describe");
            };
            assert_eq!(
                dispatch_process_with_resolver(
                    token,
                    &rest,
                    verbose,
                    &describe_spawner,
                    |binary| Ok(PathBuf::from(format!("/native/{binary}")))
                ),
                Outcome::ProcessLaunched
            );
            let calls = describe_spawner.calls.borrow();
            let (program, argv) = calls.last().expect("recorded describe call");
            assert_eq!(program, OsStr::new("/native/solstone-core-describe"));
            assert_eq!(*argv, expected_argv);
        }
    }

    #[test]
    fn missing_and_non_executable_siblings_fail_closed_with_exit_70() {
        let missing = dispatch_process_with_resolver(
            "think",
            &args(&["--json"]),
            false,
            &PanicSpawner,
            |binary| {
                Err(NativeExecutableError::Missing {
                    path: PathBuf::from(format!("/missing/{binary}")),
                })
            },
        );
        match missing {
            Outcome::ProcessFailure { stderr, exit } => {
                assert_eq!(exit, 70);
                assert!(stderr.contains("native-helper-missing:"), "{stderr}");
                assert!(stderr.contains("/missing/solstone-core"), "{stderr}");
            }
            other => panic!("expected ProcessFailure for missing sibling, got {other:?}"),
        }

        let non_executable = dispatch_process_with_resolver(
            "depict",
            &args(&["--json"]),
            false,
            &PanicSpawner,
            |binary| {
                Err(NativeExecutableError::NonExecutable {
                    path: PathBuf::from(format!("/nonexec/{binary}")),
                })
            },
        );
        match non_executable {
            Outcome::ProcessFailure { stderr, exit } => {
                assert_eq!(exit, 70);
                assert!(stderr.contains("native-helper-not-executable:"), "{stderr}");
                assert!(stderr.contains("/nonexec/solstone-core-depict"), "{stderr}");
            }
            other => panic!("expected ProcessFailure for non-executable sibling, got {other:?}"),
        }

        let unknown = dispatch_process_with_resolver(
            "not-a-process",
            &args(&["--json"]),
            false,
            &PanicSpawner,
            |_| panic!("unknown process token must not resolve sibling"),
        );
        assert!(matches!(unknown, Outcome::ProcessFailure { exit: 70, .. }));
    }

    #[test]
    fn describe_native_preset_argv_composes_dispatcher_argv() {
        let spec = native_process_spec_for("describe").expect("describe native spec");
        let owner_argv = args(&["screen.webm", "-j", "2", "-d", "-v"]);
        assert_eq!(
            crate::runner::native_process_args(spec, &owner_argv),
            args(&["--describe", "screen.webm", "-j", "2", "-d", "-v"])
        );
        assert_eq!(
            crate::runner::native_process_args(spec, &args(&["--frames-only", "screen.webm"])),
            args(&["--frames-only", "screen.webm"])
        );
        assert_eq!(
            crate::runner::native_process_args(spec, &args(&["screen.webm", "--frames-only"])),
            args(&["screen.webm", "--frames-only"])
        );
    }

    #[test]
    fn native_process_specs_are_unique_disjoint_and_drive_help_order() {
        let tokens = NATIVE_PROCESS_SPECS
            .iter()
            .map(|spec| spec.token)
            .collect::<BTreeSet<_>>();
        assert_eq!(tokens.len(), NATIVE_PROCESS_SPECS.len());
        for spec in NATIVE_PROCESS_SPECS {
            assert_eq!(native_process_spec_for(spec.token), Some(spec));
        }

        let root_tokens = ROOT_COMMANDS.iter().copied().collect::<BTreeSet<_>>();
        assert!(
            root_tokens.is_disjoint(&tokens),
            "forwarded process tokens must be disjoint from ROOT_COMMANDS"
        );
        let local_groups = LOCAL_PATHS
            .iter()
            .map(|path| path.group)
            .collect::<BTreeSet<_>>();
        assert!(
            local_groups.is_disjoint(&tokens),
            "forwarded process tokens must be disjoint from LOCAL_PATHS groups"
        );

        let expected = JOURNAL_HOST_COMMANDS
            .iter()
            .copied()
            .chain(["check", "contract", "doctor"])
            .collect::<BTreeSet<_>>();
        assert_eq!(tokens, expected);

        let help_text = help::render_help();
        let common_section = help_text
            .split("common commands:\n")
            .nth(1)
            .and_then(|rest| rest.split("\n\nlocal and maintenance commands:\n").next())
            .expect("common commands section in journal --help");
        let common_tokens = common_section
            .lines()
            .map(|line| line.split_whitespace().next().expect("common token"))
            .collect::<Vec<_>>();
        let expected_common_processes = ["open", "mcp", "up", "down", "setup", "doctor"];
        assert_eq!(
            common_tokens,
            vec!["open", "mcp", "status", "up", "down", "setup", "doctor"]
        );

        let process_section = help_text
            .split("service and pipeline commands:\n")
            .nth(1)
            .and_then(|rest| rest.split("\n\noptions:\n").next())
            .expect("service and pipeline commands section in journal --help");
        let rendered_processes = process_section.lines().map(str::trim).collect::<Vec<_>>();
        let expected_processes = NATIVE_PROCESS_SPECS
            .iter()
            .map(|spec| spec.token)
            .filter(|token| !expected_common_processes.contains(token))
            .collect::<Vec<_>>();
        assert_eq!(rendered_processes, expected_processes);
    }

    #[test]
    fn native_process_specs_pin_five_storage_ops_rows_to_core_argv() {
        for (token, expected_argv) in [
            ("streams", "streams"),
            ("segment", "segment"),
            ("journal-stats", "journal-stats"),
            ("reprocess", "reprocess"),
            ("backfill-processing-records", "backfill-processing-records"),
        ] {
            let spec = native_process_spec_for(token).expect("storage operation must be native");
            assert_eq!(spec.binary, "solstone-core", "{token}");
            assert_eq!(spec.preset_argv, &[expected_argv], "{token}");
        }
    }

    #[test]
    fn non_process_categories_never_invoke_the_spawner() {
        let spawner = PanicSpawner;
        for token in ["--path", "path", "status", "root"] {
            assert!(matches!(
                dispatch(evaluate_args(&args(&[token])), &spawner),
                Outcome::LocalSuccess { .. } | Outcome::LocalFailure { .. }
            ));
        }
        assert!(matches!(
            dispatch(evaluate_args(&args(&["notify", "opaque"])), &spawner),
            Outcome::LocalSuccess { .. } | Outcome::LocalFailure { .. }
        ));
        for command in [
            JournalCommand::Help,
            JournalCommand::Version,
            JournalCommand::Unknown,
        ] {
            assert!(matches!(
                dispatch(command, &spawner),
                Outcome::Help(_) | Outcome::Version(_) | Outcome::Rejected
            ));
        }
        assert_eq!(
            dispatch(
                JournalCommand::Local {
                    token: "archive export",
                    rest: args(&["--help"]),
                    verbose: false,
                },
                &spawner,
            ),
            Outcome::LocalSuccess {
                stdout: "Usage: solstone journal archive export [--out PATH] [--without-processed-media] [--quiet] [--day YYYYMMDD | --from YYYYMMDD [--to YYYYMMDD] | --to YYYYMMDD]\n\ncreate a portable ZIP of your journal, including settings and credentials.\nprocessing logs, rebuildable search indexes, caches, lock files and temporary files are left out.\nwith --without-processed-media, processed audio and video (including imported audio) are left out while transcripts, summaries, photos, non-media imports, kept import originals and unprocessed or failed media stay in.\nwith a date filter, only the selected days are included (not settings, credentials, entities, facets, or imports).\n".to_owned(),
                stderr: String::new(),
            }
        );
    }

    #[test]
    fn render_help_projects_the_manifest() {
        let output = help::render_help();
        for path in all_leaf_paths() {
            let joined = path.join(" ");
            let exact = format!("  {joined}");
            let prefixed = format!("  {joined}  ");
            let count = output
                .lines()
                .filter(|line| *line == exact || line.starts_with(&prefixed))
                .count();
            assert_eq!(
                count, 1,
                "expected `{joined}` to appear exactly once in journal --help, found {count}:\n{output}"
            );
        }
        assert!(!output.contains("solstone.think."));
    }

    #[test]
    fn render_help_localizes_option_descriptions_and_preserves_column_16_alignment() {
        let en = help::render_help_for("en-US");
        assert!(
            en.lines()
                .any(|line| line == "  -V, --version show version"),
            "expected column-16 aligned -V line in en-US help:\n{en}"
        );
        assert!(
            en.lines()
                .any(|line| line == "  -v, --verbose enable verbose mode"),
            "expected column-16 aligned -v line in en-US help:\n{en}"
        );

        let id = help::render_help_for("id");
        let id_version = id
            .lines()
            .find(|line| line.starts_with("  -V, --version "))
            .unwrap_or_else(|| panic!("missing -V line in id help:\n{id}"));
        let id_verbose = id
            .lines()
            .find(|line| line.starts_with("  -v, --verbose "))
            .unwrap_or_else(|| panic!("missing -v line in id help:\n{id}"));
        let version_desc = &id_version["  -V, --version ".len()..];
        let verbose_desc = &id_verbose["  -v, --verbose ".len()..];
        assert!(
            !version_desc.is_empty() && version_desc != "show version",
            "{id_version}"
        );
        assert!(
            !verbose_desc.is_empty() && verbose_desc != "enable verbose mode",
            "{id_verbose}"
        );
    }

    #[test]
    fn version_line_matches_the_native_product_format() {
        assert_eq!(
            help::version_line(),
            format!("journal (solstone) {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn the_hidden_social_command_passes_through_to_the_native_binary() {
        assert_eq!(
            evaluate_args(&args(&["__social", "status"])),
            JournalCommand::HiddenNative {
                argv: args(&["__social", "status"]),
            }
        );
    }

    #[test]
    fn the_bundles_command_is_hidden() {
        let argv = args(&["__bundles", "list"]);
        let command = evaluate_args(&argv);
        assert_eq!(command, JournalCommand::HiddenNative { argv });
    }

    #[test]
    fn hidden_route_commands_preserve_their_closed_owner_argv() {
        assert_eq!(
            evaluate_args(&args(&["__journal-route-inspect"])),
            JournalCommand::HiddenNative {
                argv: args(&["__journal-route-inspect"]),
            }
        );
        assert_eq!(
            evaluate_args(&args(&["__journal-route-inspect", "extra"])),
            JournalCommand::HiddenNative {
                argv: args(&["__journal-route-inspect", "extra"]),
            }
        );
        assert_eq!(
            evaluate_args(&args(&[
                "__journal-route-repair",
                "--route-lock-owner",
                "0123456789abcdef0123456789abcdef",
            ])),
            JournalCommand::HiddenNative {
                argv: args(&[
                    "__journal-route-repair",
                    "--route-lock-owner",
                    "0123456789abcdef0123456789abcdef",
                ]),
            }
        );
    }

    #[test]
    fn indexer_classifications_drain_without_apply_returns_usage_and_creates_no_directory() {
        let outcome = local_ops::dispatch(
            "indexer",
            &[OsString::from("classifications"), OsString::from("--drain")],
        );
        match outcome {
            Outcome::LocalFailure { exit, stderr, .. } => {
                assert_eq!(exit, 64);
                assert!(stderr.contains("--drain requires --apply"));
            }
            other => panic!("expected LocalFailure with exit 64, got {other:?}"),
        }
    }

    #[test]
    fn setup_copy_dispatches_cleanly_without_journal_config() {
        let help = run_setup_copy(&[OsString::from("-h")]);
        match help {
            Outcome::LocalSuccess { stdout, stderr } => {
                assert_eq!(stdout, SETUP_COPY_USAGE);
                assert!(stderr.is_empty());
            }
            other => panic!("expected LocalSuccess for -h, got {other:?}"),
        }

        let help_long = run_setup_copy(&[OsString::from("--help")]);
        match help_long {
            Outcome::LocalSuccess { stdout, stderr } => {
                assert_eq!(stdout, SETUP_COPY_USAGE);
                assert!(stderr.is_empty());
            }
            other => panic!("expected LocalSuccess for --help, got {other:?}"),
        }

        let json = run_setup_copy(&[OsString::from("--json")]);
        match json {
            Outcome::LocalSuccess { stdout, stderr } => {
                assert!(stderr.is_empty());
                let expected = format!(
                    "{}\n",
                    serde_json::to_string_pretty(&solstone_core_thinking_copy::setup_copy(
                        &solstone_core_thinking_copy::current_setup_facts()
                    ))
                    .expect("setup copy serializes")
                );
                assert_eq!(stdout, expected);
            }
            other => panic!("expected LocalSuccess for --json, got {other:?}"),
        }

        let empty = run_setup_copy(&[]);
        match empty {
            Outcome::LocalFailure {
                stdout,
                stderr,
                exit,
            } => {
                assert!(stdout.is_empty());
                assert_eq!(stderr, SETUP_COPY_USAGE);
                assert_eq!(exit, 2);
            }
            other => panic!("expected LocalFailure with exit 2, got {other:?}"),
        }

        let unknown = run_setup_copy(&[OsString::from("--unknown")]);
        match unknown {
            Outcome::LocalFailure {
                stdout,
                stderr,
                exit,
            } => {
                assert!(stdout.is_empty());
                assert_eq!(stderr, SETUP_COPY_USAGE);
                assert_eq!(exit, 2);
            }
            other => panic!("expected LocalFailure with exit 2, got {other:?}"),
        }
    }
}
