// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `__bundles`, with the commands that reach into the journal. All others are
//! in the crates below.

use std::ffi::OsString;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_bundles::{
    JournalDisk, JournalKey, ThisComputer, WorkError, Workspace, answer, give_way, stop_when_asked,
};

use crate::{Bundles, Done, JournalError, Tools, work};

const FAILED: u8 = 1;
const USAGE: u8 = 64;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    /// Which files can be imported.
    Parts(String),
    /// Moves a saved one to the journal's Trash.
    Remove(String),
    Import {
        id: String,
        file: u64,
    },
}

/// Runs the command and gives its exit code.
pub fn run_command(args: &[OsString], journal: &Path) -> u8 {
    let command = args.first().and_then(|command| command.to_str());
    if command == Some("work") && args.len() == 1 {
        return in_the_background(journal);
    }
    if !command.is_some_and(|command| ["parts", "import", "remove"].contains(&command)) {
        return solstone_core_bundles_search::run_command(args, journal);
    }
    let Some(command) = parse(args) else {
        answer(&json!({"error": {"code": "usage"}}));
        return USAGE;
    };
    let done = stop_when_asked()
        .map_err(JournalError::from)
        .and_then(|stop| {
            let (room, key) = (JournalDisk(journal.into()), JournalKey(journal.into()));
            let workspace = Workspace::new(journal, &room, stop).with_places(&ThisComputer, &key);
            run(command, &Bundles::new(journal, &workspace))
        });
    match done {
        Ok(done) => {
            answer(&done);
            0
        }
        Err(error) => {
            answer(&json!({"error": said(&error)}));
            FAILED
        }
    }
}

fn run(command: Command, bundles: &Bundles<'_>) -> Done<Value> {
    Ok(match command {
        Command::Parts(id) => {
            let parts = bundles.parts(&id)?;
            let imports = bundles.imports()?;
            let mut said = json!(parts);
            let all = said["parts"].as_array_mut().into_iter().flatten();
            for (part, line) in parts.parts.iter().zip(all) {
                let import = imports.iter().find(|import| {
                    let from = import.from.as_ref();
                    from.is_some_and(|(from, file)| *from == id && *file == part.file)
                        || import.sha256.as_deref() == Some(&part.sha256)
                });
                if let Some(import) = import {
                    line["import"] = json!(import.id);
                }
            }
            said
        }
        Command::Remove(id) => {
            let item = bundles.remove(&id)?;
            json!({"removed": {"id": id, "item": item.id, "erase_at": item.erase_at}})
        }
        Command::Import { id, file } => {
            let staged = bundles.import(&id, file)?;
            json!({"import": {"id": staged.import_id, "new": staged.new}})
        }
    })
}

/// Does all there is to do. It answers nothing, and only its exit code says whether something went wrong
/// that isn't on any record.
fn in_the_background(journal: &Path) -> u8 {
    // What something panics with can have a piece of a file in it.
    std::panic::set_hook(Box::new(|_| {}));
    give_way();
    let (room, key) = (JournalDisk(journal.into()), JournalKey(journal.into()));
    let tools = Tools {
        room: &room,
        disks: &ThisComputer,
        recovery: &key,
    };
    let done = stop_when_asked().map_err(JournalError::from);
    match done.and_then(|asked| work(journal, &tools, asked)) {
        Ok(()) => 0,
        Err(_) => FAILED,
    }
}

fn said(error: &JournalError) -> Value {
    let mut said = json!({"code": error.to_string()});
    match error {
        // What kind of error it is, and never where.
        JournalError::Work(WorkError::Workspace(error)) => {
            said["reason"] = json!(error.kind().to_string());
        }
        JournalError::Work(WorkError::NoRoom(needs)) => said["needs"] = json!(needs),
        JournalError::NotStaged {
            import: Some(import),
            ..
        } => said["import"] = json!(import),
        _ => {}
    }
    said
}

fn parse(args: &[OsString]) -> Option<Command> {
    let args: Vec<_> = args.iter().map(|arg| arg.to_str()).collect();
    match args[..] {
        [Some("parts"), Some(id)] => Some(Command::Parts(id.to_owned())),
        [Some("remove"), Some(id)] => Some(Command::Remove(id.to_owned())),
        [Some("import"), Some(id), Some(file)] => Some(Command::Import {
            id: id.to_owned(),
            file: file.parse().ok()?,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_be_asked_for() {
        let ask = |line: &str| {
            let args: Vec<_> = line.split(' ').map(OsString::from).collect();
            parse(&args)
        };
        assert_eq!(ask("parts a1"), Some(Command::Parts("a1".into())));
        assert_eq!(ask("remove a1"), Some(Command::Remove("a1".into())));
        let (id, file) = ("a1".to_owned(), 7);
        assert_eq!(ask("import a1 7"), Some(Command::Import { id, file }));
        for line in [
            "parts",
            "parts a1 7",
            "remove",
            "remove a1 7",
            "import a1",
            "import a1 x",
            "import a1 -7",
            "import a1 7 8",
        ] {
            assert_eq!(ask(line), None, "{line}");
        }
    }
}
