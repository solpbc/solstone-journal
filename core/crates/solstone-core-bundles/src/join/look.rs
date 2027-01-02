// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whose the pieces on a drive are.

use std::cell::Cell;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use age::secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;

use super::list::{MOST_PARTS, Parts, in_list, pass};
use crate::batch::FIRST;
use crate::disk::{PastCache, Step};
use crate::entry::What;
use crate::keys::Keys;
use crate::piece::Reader;
use crate::place::{Drive, Trouble};
use crate::save::Hashed;
use crate::saved::{Held, Piece};
use crate::seal::{self, Key};
use crate::walk::open;
use crate::workspace::{Done, Workspace, is_for_now, is_id};

/// Enough for the start of nearly every piece.
const START: usize = 128 << 10;
const CHUNK: usize = 1 << 20;

/// Which bundle a piece is of, as it says itself, sealed with that one's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Seen {
    Files(String),
    /// It has a part of the bundle's own list.
    List(String),
    /// No key opens it, or it isn't what it should be.
    Nobody,
}

/// What was found out so far, so that it isn't read again. It's only ever a
/// help, so a line that makes no sense is left out.
pub(super) struct Looked {
    file: File,
    all: HashMap<String, Seen>,
}

#[derive(Serialize, Deserialize)]
struct Line {
    name: String,
    seen: Seen,
}

impl Looked {
    pub(super) fn open(folder: &Path) -> io::Result<Self> {
        let path = folder.join("looked");
        let before = match fs::read(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            before => before?,
        };
        let lines = before.split(|byte| *byte == b'\n');
        let lines = lines.filter_map(|line| serde_json::from_slice::<Line>(line).ok());
        let all = lines.map(|line| (line.name, line.seen)).collect();
        let mut options = OpenOptions::new();
        options.append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path)?;
        // The last one can have been cut off.
        file.write_all(b"\n")?;
        Ok(Self { file, all })
    }

    /// What's known of a piece, or what it says itself.
    pub(super) fn seen(&mut self, look: &Look<'_>, name: &str) -> Done<Seen> {
        if let Some(seen) = self.all.get(name) {
            return Ok(seen.clone());
        }
        let (seen, is_sure) = look.at(name)?;
        if is_sure {
            self.add(name, &seen)?;
        }
        Ok(seen)
    }

    fn add(&mut self, name: &str, seen: &Seen) -> io::Result<()> {
        let line = Line {
            name: name.to_owned(),
            seen: seen.clone(),
        };
        let mut line = serde_json::to_vec(&line)?;
        line.push(b'\n');
        self.file.write_all(&line)
    }
}

/// Whether that's where the things of a bundle are.
pub(crate) fn is_in(path: &[u8], bundle: &str) -> bool {
    let inside = path.strip_prefix(bundle.as_bytes());
    inside.is_some_and(|inside| inside.starts_with(b"/"))
}

/// Opens pieces with every key there is.
pub(super) struct Look<'a> {
    workspace: &'a Workspace<'a>,
    drive: &'a Drive<'a>,
    keys: Vec<(String, Key)>,
    /// The one that opened the last. It's often the same again.
    last: Cell<usize>,
}

/// What went wrong with a copy.
enum Bad {
    /// It can't be read, or makes no sense.
    Piece,
    Own(io::Error),
    Stopped,
}

impl<'a> Look<'a> {
    pub(super) fn new(workspace: &'a Workspace<'a>, drive: &'a Drive<'a>, keys: &Keys) -> Self {
        let mut keys = keys.each();
        keys.retain(|(bundle, _)| is_id(bundle));
        Self {
            workspace,
            drive,
            keys,
            last: Cell::new(0),
        }
    }

    /// Whose a piece is, and whether that's sure. It isn't when the piece can't
    /// be read. An error when the drive is gone.
    pub(super) fn at(&self, name: &str) -> Done<(Seen, bool)> {
        self.is_of(&|| self.drive.piece(name))
    }

    /// The same for one that was never written to its end.
    pub(super) fn half(&self, name: &str) -> Done<Seen> {
        let path = || Ok(crate::disk::coming(&self.drive.piece(name)?));
        Ok(self.is_of(&path)?.0)
    }

    fn is_of(&self, path: &dyn Fn() -> io::Result<PathBuf>) -> Done<(Seen, bool)> {
        for _ in 0..2 {
            match path().and_then(|path| self.first(&path)) {
                Ok(seen) => return Ok((seen, true)),
                Err(error) if makes_no_sense(&error) => return Ok((Seen::Nobody, true)),
                Err(error) if is_for_now(&error) => return Err(error.into()),
                Err(error) if !self.drive.still_there() => {
                    return Err(self.drive.why(Trouble::Drive(error)));
                }
                Err(_) => {}
            }
        }
        Ok((Seen::Nobody, false))
    }

    fn first(&self, path: &Path) -> io::Result<Seen> {
        if self.keys.is_empty() {
            return Ok(Seen::Nobody);
        }
        self.workspace.disks.step(Step::Read, path)?;
        let sealed = BufReader::with_capacity(START, open(path)?.0);
        let first = self.last.get().min(self.keys.len() - 1);
        let (before, after) = self.keys.split_at(first);
        let tried = Cell::new(0_usize);
        let keys = after.iter().chain(before).map(|(_, key)| {
            tried.set(tried.get() + 1);
            key
        });
        let opened = seal::open_with(keys, sealed)?;
        let at = (first + tried.get().max(1) - 1) % self.keys.len();
        self.last.set(at);
        // A save never writes one with nothing in it.
        let Some(member) = Reader::new(opened).next()? else {
            return Ok(Seen::Nobody);
        };
        let key = self.keys[at].1.text();
        let is_same = |other: &Key| other.text().expose_secret() == key.expose_secret();
        let is_of = |id: &String| is_in(&member.path, id);
        // Somebody can have written a list that gives one key to two bundles.
        let mut others = self.keys.iter().filter(|(_, other)| is_same(other));
        let bundle = match is_of(&self.keys[at].0) {
            true => Some(&self.keys[at].0),
            false => others.find_map(|(id, _)| is_of(id).then_some(id)),
        };
        Ok(match bundle {
            None => Seen::Nobody,
            Some(id) if in_list(&member, id).is_some() => Seen::List(id.clone()),
            Some(id) => Seen::Files(id.clone()),
        })
    }

    /// Adds what a piece has of a bundle's list to its parts. One that isn't
    /// whole adds nothing that counts. False when it was stopped, and an error
    /// when the drive is gone.
    pub(super) fn copy(&self, name: &str, bundle: &str, parts: &mut Parts) -> Done<bool> {
        for _ in 0..2 {
            match self.copied(name, bundle, parts) {
                Ok(()) => return Ok(true),
                Err(Bad::Stopped) => return Ok(false),
                Err(Bad::Own(error)) => return Err(error.into()),
                Err(Bad::Piece) => {
                    self.drive
                        .is_it()
                        .map_err(|error| self.drive.why(Trouble::Drive(error)))?;
                }
            }
        }
        Ok(true)
    }

    fn copied(&self, name: &str, bundle: &str, parts: &mut Parts) -> Result<(), Bad> {
        let stop = &self.workspace.stop;
        let bad = |_| match stop.load(Ordering::Relaxed) {
            true => Bad::Stopped,
            false => Bad::Piece,
        };
        let path = self.drive.piece(name).map_err(bad)?;
        self.workspace.disks.step(Step::Read, &path).map_err(bad)?;
        // A computer keeps what it wrote in memory, and would say yes to a drive
        // that lost it.
        let sealed = PastCache::open(&path).map_err(bad)?;
        let length = sealed.len();
        let mut sealed = BufReader::with_capacity(CHUNK, Hashed::new(sealed));
        let own = self.keys.iter().filter(|(of, _)| of == bundle);
        let opened = seal::open_with(own.map(|(_, key)| key), &mut sealed).map_err(bad)?;
        let mut tar = Reader::new(opened);
        let mut holds = Vec::new();
        while let Some(member) = tar.next().map_err(bad)? {
            let part = in_list(&member, bundle).filter(|_| holds.len() < MOST_PARTS);
            let part = part.ok_or(Bad::Piece)?;
            let (at, mut own) = (tar.at(), None);
            let mut file = parts.coming().map_err(Bad::Own)?;
            let print = pass(&mut tar, Some(member.size), stop, |bytes| {
                file.write_all(bytes).map_err(|error| {
                    own = Some(error);
                    io::ErrorKind::Other.into()
                })
            });
            let print = match (print, own) {
                (_, Some(error)) => return Err(Bad::Own(error)),
                (print, None) => print.map_err(bad)?,
            };
            drop(file);
            holds.push(Held {
                path: format!("list/{FIRST}/{part}"),
                raw_path: None,
                what: What::File,
                size: member.size,
                at,
                from: None,
                sha256: Some(print.clone()),
                changed: None,
                part: None,
            });
            parts.came(part, &member, print).map_err(Bad::Own)?;
        }
        drop(tar);
        let sealed = sealed.into_inner();
        if sealed.length != length {
            return Err(Bad::Piece);
        }
        parts.has(Piece {
            name: name.to_owned(),
            length,
            sha256: crate::meter::hex(&sealed.sha256.finalize()),
            as_found: false,
            list: true,
            holds,
        });
        Ok(())
    }
}

/// All of it was read, and no save wrote that.
fn makes_no_sense(error: &io::Error) -> bool {
    use io::ErrorKind::{InvalidData, UnexpectedEof};
    matches!(error.kind(), InvalidData | UnexpectedEof)
}
