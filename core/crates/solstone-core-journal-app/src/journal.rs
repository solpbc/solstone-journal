// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The app drives the journal through the same `solstone journal` command an owner
//! types, from the same install. Each call is its own process with no
//! console window, so the app holds no Task Scheduler state of its own.

use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::setup_events::{SetupProgress, parse_line};
use crate::status::ServiceStatus;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// `<root>\current\bin`, where this program and `solstone.exe` both live.
pub fn bin_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

pub fn solstone_exe() -> PathBuf {
    bin_dir().join("solstone.exe")
}

fn child_locale<'a>(args: &[&str], app_locale: &'a str) -> Option<&'a str> {
    match args {
        ["setup-copy", ..] => Some(app_locale),
        [
            "service",
            "start" | "stop" | "restart" | "__sign-in" | "__switch",
            ..,
        ] => crate::i18n::non_english_locale_for(app_locale),
        ["install-models", rest @ ..] if !rest.contains(&"--check") => {
            crate::i18n::non_english_locale_for(app_locale)
        }
        _ => None,
    }
}

fn command(args: &[&str]) -> Command {
    let mut command = Command::new(solstone_exe());
    command
        .arg("journal")
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    let locale = child_locale(args, crate::i18n::locale()).unwrap_or(crate::i18n::ENGLISH);
    command.env("SOLSTONE_LOCALE", locale);
    command
}

/// Run `solstone journal <args>` to the end. `Err` carries the command's own last
/// line of explanation, which is written for the owner.
pub fn run(args: &[&str]) -> Result<String, String> {
    let output = command(args)
        .output()
        .map_err(|error| crate::i18n::strings("error.cli.run", &[("error", &error.to_string())]))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        return Ok(stdout);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = stderr
        .lines()
        .rev()
        .chain(stdout.lines().rev())
        .map(|line| {
            line.trim()
                .trim_start_matches("solstone journal: ")
                .trim_start_matches("journal: ")
        })
        .find(|line| !line.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| crate::i18n::text("error.cli.no.reason"));
    Err(reason)
}

pub fn status() -> Result<ServiceStatus, String> {
    ServiceStatus::parse(&run(&["service", "__app-status"])?)
}

fn pin_reset_command(current_root: Option<&str>, expected_root: &str) -> Option<Command> {
    let root = current_root.filter(|root| !root.is_empty() && *root == expected_root)?;
    let mut cmd = command(&["lock", "reset"]);
    cmd.env("SOLSTONE_JOURNAL", root)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Some(cmd)
}

pub fn reset_dashboard_pin(expected_root: &str) -> Result<(), String> {
    let failed = || crate::i18n::text("lock.failed");
    let current = status().map_err(|_| failed())?;
    let status = pin_reset_command(current.journal.as_deref(), expected_root)
        .ok_or_else(failed)?
        .status()
        .map_err(|_| failed())?;
    if status.success() {
        Ok(())
    } else {
        Err(failed())
    }
}

pub fn start() -> Result<(), String> {
    run(&["service", "start"]).map(drop)
}

pub fn stop() -> Result<(), String> {
    run(&["service", "stop"]).map(drop)
}

pub fn stop_for_update() -> Result<(), String> {
    run(&["service", "__stop-for-update"]).map(drop)
}

pub fn restore_update_intent() -> Result<(), String> {
    run(&["service", "__restore-update-intent"]).map(drop)
}

pub fn restart() -> Result<(), String> {
    run(&["service", "restart"]).map(drop)
}

/// Download the models setup could not, as `solstone journal install-models` does.
pub fn install_models() -> Result<(), String> {
    run(&["install-models"]).map(drop)
}

/// Whether the models are all in place, however they got there: setup, the
/// app's own button, or `solstone journal install-models` typed in a terminal.
pub fn models_ready() -> Result<(), String> {
    run(&["install-models", "--check"]).map(drop)
}

/// Read setup copy without requiring a journal, as `solstone journal setup-copy --json` does.
pub fn setup_copy() -> Result<serde_json::Value, String> {
    let text = run(&["setup-copy", "--json"])?;
    serde_json::from_str(&text)
        .map_err(|error| crate::i18n::strings("error.setup.copy", &[("error", &error.to_string())]))
}

pub fn set_starts_at_sign_in(on: bool) -> Result<(), String> {
    run(&["service", "__sign-in", if on { "on" } else { "off" }]).map(drop)
}

pub fn switch_journal(target: &str) -> Result<(), String> {
    run(&["service", "__switch", target]).map(drop)
}

/// Setup's exit when the only step that failed was downloading the models:
/// everything else is in place and the journal is running.
const MODELS_ONLY_FAILED: i32 = 80;

/// `solstone journal setup` with the given argv, with
/// its progress handed to `progress` line by line. Setup registers the
/// journal with Windows and starts it, exactly as it does from a terminal.
/// `Ok(Some(reason))` means setup finished but the models did not download.
pub fn setup(
    args: &[String],
    mut progress: impl FnMut(SetupProgress),
) -> Result<Option<String>, String> {
    let mut cmd = Command::new(solstone_exe());
    cmd.env("SOLSTONE_LOCALE", crate::i18n::locale())
        .arg("journal")
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|error| {
        crate::i18n::strings("error.setup.start", &[("error", &error.to_string())])
    })?;
    let stderr = child.stderr.take();
    let stderr_reader = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut stderr) = stderr {
            let _ = std::io::Read::read_to_string(&mut stderr, &mut text);
        }
        text
    });
    let mut failure = None;
    let mut models_failure = None;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(event) = parse_line(&line) {
                if let SetupProgress::StepFailed { step, message } = &event {
                    if step == "install_models" {
                        models_failure = Some(message.clone());
                    } else {
                        failure = Some(message.clone());
                    }
                }
                progress(event);
            }
        }
    }
    let status = child.wait().map_err(|error| {
        crate::i18n::strings("error.setup.wait", &[("error", &error.to_string())])
    })?;
    let stderr = stderr_reader.join().unwrap_or_default();
    if status.success() {
        return Ok(None);
    }
    if status.code() == Some(MODELS_ONLY_FAILED) {
        return Ok(Some(models_failure.unwrap_or_default()));
    }
    Err(failure
        .filter(|message| !message.is_empty())
        .or_else(|| {
            stderr
                .lines()
                .rev()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| crate::i18n::text("error.setup.unfinished")))
}

/// Whether `folder` already holds a journal, so setup adopts it in place
/// rather than creating one. A journal keeps its settings under `config`,
/// the same test the Mac app applies to a journal it finds on disk.
pub fn holds_a_journal(folder: &Path) -> bool {
    folder.join("config").is_dir()
}

#[cfg(test)]
mod tests {
    use super::{child_locale, pin_reset_command, solstone_exe};

    #[test]
    fn reset_runs_only_the_sibling_cli_for_the_confirmed_journal() {
        use std::ffi::OsStr;

        let root = r"C:\fixture journal";
        assert!(pin_reset_command(None, root).is_none());
        assert!(pin_reset_command(Some(""), "").is_none());
        assert!(pin_reset_command(Some(root), r"C:\other").is_none());
        let cmd = pin_reset_command(Some(root), root).unwrap();
        assert_eq!(cmd.get_program(), solstone_exe().as_os_str());
        assert_eq!(
            cmd.get_args().collect::<Vec<_>>(),
            ["journal", "lock", "reset"]
        );
        assert!(
            cmd.get_envs()
                .any(|(name, value)| name == "SOLSTONE_JOURNAL" && value == Some(OsStr::new(root)))
        );
    }

    #[test]
    fn child_locale_tags_owner_stderr_commands_only_outside_english() {
        for args in [
            &["service", "start"][..],
            &["service", "stop"][..],
            &["service", "restart"][..],
            &["service", "__sign-in", "on"][..],
            &["service", "__sign-in", "off"][..],
            &["install-models"][..],
        ] {
            assert_eq!(child_locale(args, "en-XA"), Some("en-XA"), "{args:?}");
            assert_eq!(child_locale(args, "en-US"), None, "{args:?}");
        }
    }

    #[test]
    fn child_locale_keeps_machine_and_update_commands_neutral() {
        for args in [
            &["service", "__app-status"][..],
            &["service", "__stop-for-update"][..],
            &["service", "__restore-update-intent"][..],
            &["install-models", "--check"][..],
        ] {
            assert_eq!(child_locale(args, "en-XA"), None, "{args:?}");
            assert_eq!(child_locale(args, "en-US"), None, "{args:?}");
        }
        assert_eq!(
            child_locale(&["setup-copy", "--json"], "en-US"),
            Some("en-US")
        );
        assert_eq!(
            child_locale(&["setup-copy", "--json"], "en-XA"),
            Some("en-XA")
        );
    }
}
