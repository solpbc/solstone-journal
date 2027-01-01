// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `__bundles`, for working on a bundle by hand. It's hidden, it answers in
//! JSON, and it isn't there at all until the journal has the feature.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde_json::{Value, json};
use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::flag;
use solstone_core_backup::parse_recovery_key;

use crate::disk::ThisComputer;
use crate::entry::Entry;
use crate::place::{DriveKind, JournalKey};
use crate::recover::{RecoverError, Recovered, recover};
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
    /// Saves a listed bundle to a place.
    Save {
        id: String,
        place: String,
        /// Go on without what the list with this id names.
        without: Option<String>,
    },
    /// Names what a save is waiting for.
    Left {
        id: String,
        after: usize,
        limit: usize,
    },
    /// Every bundle that was saved.
    Saved,
    /// Copies one file of a bundle into a new one.
    Take {
        id: String,
        file: u64,
        to: PathBuf,
    },
    AddPlace {
        folder: PathBuf,
        kind: DriveKind,
    },
    Places,
    Check(String),
    /// Takes the recovery key from standard input.
    Recover {
        from: PathBuf,
        to: PathBuf,
    },
}

/// Runs the command and gives its exit code.
pub fn run_command(args: &[OsString], journal: &Path) -> u8 {
    let Some(command) = parse(args) else {
        answer(&json!({"error": {"code": "usage"}}));
        return USAGE;
    };
    let stop = match stop_when_asked() {
        Ok(stop) => stop,
        Err(error) => return failed(&error.into()),
    };
    if let Command::Recover { from, to } = command {
        return match recover_from(&from, &to, &stop) {
            Ok(back) => {
                answer(&json!({"recovered": back}));
                0
            }
            Err(error) => failed_with(
                &error,
                match &error {
                    RecoverError::Failed(error) => Some(error),
                    _ => None,
                },
            ),
        };
    }
    let (room, key) = (JournalDisk(journal.into()), JournalKey(journal.into()));
    let workspace = Workspace::new(journal, &room, stop).with_places(&ThisComputer, &key);
    match run(command, &workspace) {
        Ok(done) => {
            answer(&done);
            0
        }
        Err(error) => failed(&error),
    }
}

/// Is true from the first signal on that asks the program to end. The next one
/// doesn't wait, in case a drive has stopped answering.
pub fn stop_when_asked() -> io::Result<Arc<AtomicBool>> {
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        flag::register_conditional_shutdown(signal, INTERRUPTED, Arc::clone(&stop))?;
        flag::register(signal, Arc::clone(&stop))?;
    }
    Ok(stop)
}

/// Whatever else the computer does comes before this from now on.
pub fn give_way() {
    #[cfg(unix)]
    let _ = rustix::process::nice(19);
}

fn recover_from(from: &Path, to: &Path, stop: &AtomicBool) -> Result<Recovered, RecoverError> {
    let mut key = String::new();
    io::stdin().take(1 << 10).read_to_string(&mut key)?;
    let key = parse_recovery_key(&key).map_err(|_| RecoverError::WrongKey)?;
    recover(from, to, &key, stop)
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
        Command::Left { id, after, limit } => json!({"left": workspace.left(&id, after, limit)?}),
        Command::Save { id, place, without } => {
            match without {
                Some(left) => workspace.save_without(&id, &place, &left)?,
                None => workspace.save_to(&id, &place)?,
            }
            let saved = workspace.saved_bundles()?.saved;
            match saved.into_iter().find(|bundle| bundle.id == id) {
                Some(saved) => json!({"saved": saved}),
                None => json!({"bundle": workspace.show(&id)?}),
            }
        }
        Command::Saved => json!(workspace.saved_bundles()?),
        Command::Take { id, file, to } => json!({"taken": take(workspace, &id, file, &to)?}),
        Command::AddPlace { folder, kind } => {
            json!({"place": workspace.add_place(&folder, kind)?})
        }
        Command::Places => json!({"places": workspace.places()?}),
        Command::Check(place) => json!({"checked": workspace.check_place(&place)?}),
        // It has no journal, and was taken care of already.
        Command::Recover { .. } => json!({}),
    })
}

/// Never over a file that's there. Half a copy doesn't stay.
fn take(workspace: &Workspace<'_>, id: &str, file: u64, to: &Path) -> Result<Entry, WorkError> {
    let copy = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(to)?;
    let taken = workspace.take(id, file, &copy);
    drop(copy);
    if taken.is_err() {
        fs::remove_file(to)?;
    }
    taken
}

fn failed(error: &WorkError) -> u8 {
    failed_with(
        error,
        match error {
            WorkError::Workspace(error) => Some(error),
            _ => None,
        },
    )
}

fn failed_with(error: &(dyn std::error::Error + 'static), why: Option<&io::Error>) -> u8 {
    let mut said = json!({"code": error.to_string()});
    if let Some(error) = why {
        // What kind of error it is, and never where.
        said["reason"] = json!(error.kind().to_string());
    }
    match error.downcast_ref() {
        Some(WorkError::SavingElsewhere(place)) => said["place"] = json!(place),
        Some(WorkError::NoRoom(needs)) => said["needs"] = json!(needs),
        _ => {}
    }
    answer(&json!({"error": said}));
    FAILED
}

/// Prints an answer.
pub fn answer(answer: &Value) {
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
        "save" => {
            let (id, place) = (id()?, id()?);
            let without = match args.next().map(|arg| arg.to_str()) {
                None => None,
                Some(Some("--without")) => Some(args.next()?.to_str()?.to_owned()),
                Some(_) => return None,
            };
            Command::Save { id, place, without }
        }
        "left" => {
            let (id, mut after, mut limit) = (id()?, 0, 100);
            while let Some(option) = args.next() {
                let number = args.next()?.to_str()?;
                match option.to_str()? {
                    "--after" => after = number.parse().ok()?,
                    "--limit" => limit = number.parse().ok().filter(|n| (1..=1000).contains(n))?,
                    _ => return None,
                }
            }
            return Some(Command::Left { id, after, limit });
        }
        "saved" => Command::Saved,
        "take" => {
            let (id, file) = (id()?, id()?.parse().ok()?);
            let to = args.next()?.into();
            Command::Take { id, file, to }
        }
        "check" => Command::Check(id()?),
        "place" => match id()?.as_str() {
            "list" => Command::Places,
            "add" => {
                let folder = args.next()?.into();
                let kind = match (args.next().map(|arg| arg.to_str()), args.next()) {
                    (None, _) => DriveKind::External,
                    (Some(Some("--kind")), Some(kind)) => match kind.to_str()? {
                        "external" => DriveKind::External,
                        "internal" => DriveKind::Internal,
                        _ => return None,
                    },
                    _ => return None,
                };
                Command::AddPlace { folder, kind }
            }
            _ => return None,
        },
        "recover" => {
            let from = args.next()?.into();
            let to = args.next().filter(|arg| *arg == "--to").and(args.next())?;
            Command::Recover {
                from,
                to: to.into(),
            }
        }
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
        let place = |kind| Command::AddPlace {
            folder: "one".into(),
            kind,
        };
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
            (
                "save a1 b2",
                Command::Save {
                    id: id(),
                    place: "b2".to_owned(),
                    without: None,
                },
            ),
            (
                "save a1 b2 --without c3",
                Command::Save {
                    id: id(),
                    place: "b2".to_owned(),
                    without: Some("c3".to_owned()),
                },
            ),
            (
                "left a1 --after 5",
                Command::Left {
                    id: id(),
                    after: 5,
                    limit: 100,
                },
            ),
            ("saved", Command::Saved),
            (
                "take a1 7 one",
                Command::Take {
                    id: id(),
                    file: 7,
                    to: "one".into(),
                },
            ),
            ("check a1", Command::Check(id())),
            ("place list", Command::Places),
            ("place add one", place(DriveKind::External)),
            ("place add one --kind external", place(DriveKind::External)),
            ("place add one --kind internal", place(DriveKind::Internal)),
            (
                "recover one --to two",
                Command::Recover {
                    from: "one".into(),
                    to: "two".into(),
                },
            ),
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
            "save a1",
            "save a1 b2 c3",
            "save a1 b2 --without",
            "save a1 b2 --without c3 more",
            "left",
            "left a1 --limit 0",
            "saved a1",
            "take a1 7",
            "take a1 x one",
            "take a1 7 one two",
            "check",
            "place",
            "place a1",
            "place list a1",
            "place add",
            "place add one two",
            "place add one --kind",
            "place add one --kind tape",
            "place add one --kind internal more",
            "recover one",
            "recover one two",
            "recover one --to",
            "recover one --to two three",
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
