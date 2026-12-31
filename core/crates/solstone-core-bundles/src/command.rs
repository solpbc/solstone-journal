// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `__bundles`, for working on a bundle by hand. It's hidden, it answers in
//! JSON, and it isn't there at all until the journal has the feature.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde_json::{Value, json};
use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::flag;

use crate::workspace::{JournalDisk, WorkError, Workspace};

const FAILED: u8 = 1;
const USAGE: u8 = 64;
const INTERRUPTED: i32 = 130;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Add {
        paths: Vec<PathBuf>,
        name: Option<String>,
        as_is: bool,
    },
    Resume(String),
    List,
    Show(String),
    Files {
        id: String,
        inside: Option<u64>,
        after: u64,
        limit: usize,
    },
    Stop(String),
}

/// Runs the command and gives its exit code.
pub fn run_command(args: &[OsString], journal: &Path) -> u8 {
    let Some(command) = parse(args) else {
        answer(&json!({"error": {"code": "usage"}}));
        return USAGE;
    };
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        // The first one asks. The next one doesn't wait, in case a drive has
        // stopped answering.
        let asked = flag::register_conditional_shutdown(signal, INTERRUPTED, Arc::clone(&stop))
            .and_then(|_| flag::register(signal, Arc::clone(&stop)));
        if let Err(error) = asked {
            return failed(&error.into());
        }
    }
    let room = JournalDisk(journal.to_path_buf());
    match run(command, &Workspace::new(journal, &room, stop)) {
        Ok(done) => {
            answer(&done);
            0
        }
        Err(error) => failed(&error),
    }
}

fn run(command: Command, workspace: &Workspace<'_>) -> Result<Value, WorkError> {
    Ok(match command {
        Command::Add { paths, name, as_is } => {
            json!({"bundle": workspace.add(&paths, name, as_is)?})
        }
        Command::Resume(id) => json!({"bundle": workspace.resume(&id)?}),
        Command::List => json!({"bundles": workspace.list()?}),
        Command::Show(id) => json!({"bundle": workspace.show(&id)?}),
        Command::Files {
            id,
            inside,
            after,
            limit,
        } => json!(workspace.files(&id, inside, after, limit)?),
        Command::Stop(id) => {
            workspace.stop(&id)?;
            json!({"stopped": id})
        }
    })
}

fn failed(error: &WorkError) -> u8 {
    let mut said = json!({"code": error.to_string()});
    if let WorkError::Workspace(error) = error {
        // What kind of error it is, and never where.
        said["reason"] = json!(error.kind().to_string());
    }
    answer(&json!({"error": said}));
    FAILED
}

fn answer(answer: &Value) {
    // Nobody's listening any more when this fails.
    let _ = writeln!(io::stdout().lock(), "{answer}");
}

fn parse(args: &[OsString]) -> Option<Command> {
    let (command, args) = args.split_first()?;
    let mut args = args.iter();
    let mut id = || args.next()?.to_str().map(str::to_owned);
    let command = match command.to_str()? {
        "add" => return parse_add(args),
        "list" => Command::List,
        "resume" => Command::Resume(id()?),
        "show" => Command::Show(id()?),
        "stop" => Command::Stop(id()?),
        "files" => {
            let id = id()?;
            let (mut inside, mut after, mut limit) = (None, 0, 100);
            while let Some(option) = args.next() {
                let number = args.next()?.to_str()?;
                match option.to_str()? {
                    "--in" => inside = Some(number.parse().ok()?),
                    "--after" => after = number.parse().ok()?,
                    "--limit" => limit = number.parse().ok().filter(|n| (1..=1000).contains(n))?,
                    _ => return None,
                }
            }
            return Some(Command::Files {
                id,
                inside,
                after,
                limit,
            });
        }
        _ => return None,
    };
    args.next().is_none().then_some(command)
}

fn parse_add<'a>(mut args: impl Iterator<Item = &'a OsString>) -> Option<Command> {
    let (mut paths, mut name, mut as_is) = (Vec::new(), None, false);
    let mut only_paths = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--") if !only_paths => only_paths = true,
            Some("--name") if !only_paths => name = Some(args.next()?.to_str()?.to_owned()),
            Some("--as-is") if !only_paths => as_is = true,
            Some(option) if !only_paths && option.starts_with("--") => return None,
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    (!paths.is_empty()).then_some(Command::Add { paths, name, as_is })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_be_asked_for() {
        let ask = |line: &str| {
            let args: Vec<_> = line.split_whitespace().map(OsString::from).collect();
            parse(&args)
        };
        let add = |paths: &[&str], name: Option<&str>, as_is| Command::Add {
            paths: paths.iter().map(PathBuf::from).collect(),
            name: name.map(str::to_owned),
            as_is,
        };
        let files = |inside, after, limit| Command::Files {
            id: "a1".to_owned(),
            inside,
            after,
            limit,
        };
        let id = || "a1".to_owned();
        for (line, command) in [
            ("add one", add(&["one"], None, false)),
            (
                "add one --name mine two --as-is",
                add(&["one", "two"], Some("mine"), true),
            ),
            (
                "add -- --name --as-is",
                add(&["--name", "--as-is"], None, false),
            ),
            ("list", Command::List),
            ("resume a1", Command::Resume(id())),
            ("show a1", Command::Show(id())),
            ("stop a1", Command::Stop(id())),
            ("files a1", files(None, 0, 100)),
            (
                "files a1 --limit 5 --in 7 --after 90",
                files(Some(7), 90, 5),
            ),
        ] {
            assert_eq!(ask(line), Some(command), "{line}");
        }
        for line in [
            "",
            "add",
            "add --",
            "add one --name",
            "add one --quickly",
            "list a1",
            "resume",
            "show a1 a2",
            "stop",
            "files",
            "files a1 --in",
            "files a1 --in x",
            "files a1 --limit 0",
            "files a1 --limit 1001",
            "files a1 7",
            "help",
            "--help",
        ] {
            assert_eq!(ask(line), None, "{line}");
        }
    }

    #[test]
    fn an_error_says_what_kind_and_never_where() {
        let error = WorkError::Workspace(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "/drive/letters",
        ));
        assert_eq!(error.to_string(), "workspace_failed");
    }
}
