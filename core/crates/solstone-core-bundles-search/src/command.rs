// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `__bundles`, with the commands that find things. All others are in the
//! crate that keeps the bundles.

use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_bundles::{JournalDisk, Kind, answer, stop_when_asked};

use crate::{Open, Query, Search, SearchError};

const FAILED: u8 = 1;
const USAGE: u8 = 64;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Find(Query),
    /// What bundles share, or what one of them has twice.
    Copies {
        id: Option<String>,
        after: u64,
        limit: u64,
    },
    /// Everything about one file.
    Inside {
        id: String,
        entry: u64,
    },
    /// One folder or container, or the top.
    Folder {
        id: String,
        open: Option<Open>,
        after: u64,
        limit: u64,
    },
    /// Writes a file's preview.
    Preview {
        id: String,
        entry: u64,
        to: PathBuf,
    },
}

/// Runs the command and gives its exit code.
pub fn run_command(args: &[OsString], journal: &Path) -> u8 {
    let ours = ["find", "copies", "inside", "folder", "preview"];
    let command = args.first().and_then(|command| command.to_str());
    if !command.is_some_and(|command| ours.contains(&command)) {
        return solstone_core_bundles::run_command(args, journal);
    }
    let Some(command) = parse(args) else {
        answer(&json!({"error": {"code": "usage"}}));
        return USAGE;
    };
    let done = stop_when_asked()
        .map_err(SearchError::from)
        .and_then(|stop| {
            let room = JournalDisk(journal.into());
            run(command, &Search::new(journal, &room, &stop))
        });
    match done {
        Ok(done) => {
            answer(&done);
            0
        }
        Err(error) => {
            let mut said = json!({"code": error.to_string()});
            match &error {
                // What kind of error it is, and never where.
                SearchError::Failed(error) => said["reason"] = json!(error.kind().to_string()),
                SearchError::NotSearched(why) => said["why"] = json!(why),
                _ => {}
            }
            answer(&json!({"error": said}));
            FAILED
        }
    }
}

fn run(command: Command, search: &Search<'_>) -> Result<Value, SearchError> {
    Ok(match command {
        Command::Find(query) => json!(search.find(&query)?),
        Command::Copies {
            id: Some(id),
            after,
            limit,
        } => json!(search.copies(&id, after, limit)?),
        Command::Copies { after, limit, .. } => json!(search.shared(None, after, limit)?),
        Command::Inside { id, entry } => json!(search.about(&id, entry)?),
        Command::Folder {
            id,
            open,
            after,
            limit,
        } => json!(search.inside(&id, open, after, limit)?),
        Command::Preview { id, entry, to } => {
            let preview = search.preview(&id, entry)?;
            write_new(&to, &preview)?;
            json!({"preview": {"bytes": preview.len()}})
        }
    })
}

/// Never over a file that's there.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(bytes)
}

fn parse(args: &[OsString]) -> Option<Command> {
    let (command, args) = args.split_first()?;
    let mut args = args.iter();
    let command = command.to_str()?;
    let number = |arg: &OsString| arg.to_str()?.parse().ok();
    let limit = |arg: &OsString| number(arg).filter(|limit| (1..=1000).contains(limit));
    match command {
        "find" => {
            let mut query = Query {
                words: args.next()?.to_str()?.to_owned(),
                limit: 100,
                ..Query::default()
            };
            while let Some(option) = args.next() {
                match option.to_str()? {
                    "--not-saved" => query.not_saved = true,
                    "--bundle" => query.bundle = Some(args.next()?.to_str()?.to_owned()),
                    "--kind" => {
                        let kind: Kind =
                            serde_json::from_value(json!(args.next()?.to_str()?)).ok()?;
                        query.kind = Some(kind);
                    }
                    "--after" => query.after = number(args.next()?)?,
                    "--limit" => query.limit = limit(args.next()?)?,
                    _ => return None,
                }
            }
            Some(Command::Find(query))
        }
        "copies" => {
            let (mut id, mut after, mut most) = (None, 0, 100);
            while let Some(option) = args.next() {
                match option.to_str()? {
                    "--after" => after = number(args.next()?)?,
                    "--limit" => most = limit(args.next()?)?,
                    one if id.is_none() && !one.starts_with('-') => id = Some(one.to_owned()),
                    _ => return None,
                }
            }
            Some(Command::Copies {
                id,
                after,
                limit: most,
            })
        }
        "folder" => {
            let id = args.next()?.to_str()?.to_owned();
            let (mut open, mut after, mut most) = (None, 0, 100);
            while let Some(option) = args.next() {
                match option.to_str()? {
                    "--after" => after = number(args.next()?)?,
                    "--limit" => most = limit(args.next()?)?,
                    one if open.is_none() => open = Some(one.parse().ok()?),
                    _ => return None,
                }
            }
            Some(Command::Folder {
                id,
                open,
                after,
                limit: most,
            })
        }
        "inside" | "preview" => {
            let (id, entry) = (args.next()?.to_str()?.to_owned(), number(args.next()?)?);
            let done = match command {
                "inside" => Command::Inside { id, entry },
                _ => Command::Preview {
                    id,
                    entry,
                    to: args.next()?.into(),
                },
            };
            args.next().is_none().then_some(done)
        }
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
        let find = |words: &str| Query {
            words: words.to_owned(),
            limit: 100,
            ..Query::default()
        };
        let id = || "a1".to_owned();
        for (line, command) in [
            ("find one", Command::Find(find("one"))),
            // Whatever comes first is words.
            ("find --kind", Command::Find(find("--kind"))),
            (
                "find one --bundle a1 --kind photo --not-saved --after 5 --limit 9",
                Command::Find(Query {
                    bundle: Some(id()),
                    kind: Some(Kind::Photo),
                    not_saved: true,
                    after: 5,
                    limit: 9,
                    ..find("one")
                }),
            ),
            (
                "copies",
                Command::Copies {
                    id: None,
                    after: 0,
                    limit: 100,
                },
            ),
            (
                "copies --limit 9 a1 --after 5",
                Command::Copies {
                    id: Some(id()),
                    after: 5,
                    limit: 9,
                },
            ),
            (
                "folder a1",
                Command::Folder {
                    id: id(),
                    open: None,
                    after: 0,
                    limit: 100,
                },
            ),
            (
                "folder a1 1-7 --after 5 --limit 9",
                Command::Folder {
                    id: id(),
                    open: "1-7".parse().ok(),
                    after: 5,
                    limit: 9,
                },
            ),
            ("inside a1 7", Command::Inside { id: id(), entry: 7 }),
            (
                "preview a1 7 to.jpg",
                Command::Preview {
                    id: id(),
                    entry: 7,
                    to: "to.jpg".into(),
                },
            ),
        ] {
            assert_eq!(ask(line), Some(command), "{line}");
        }
        for line in [
            "",
            "find",
            "find one two",
            "find one --kind",
            "find one --kind tape",
            "find one --limit 0",
            "find one --limit 1001",
            "copies a1 a2",
            "copies --quickly",
            "folder",
            "folder a1 7",
            "folder a1 1-7 1-8",
            "inside a1",
            "inside a1 b",
            "inside a1 7 8",
            "preview a1 7",
            "preview a1 7 to.jpg more",
        ] {
            assert_eq!(ask(line), None, "{line}");
        }
    }
}
