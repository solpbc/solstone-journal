// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What has come out of a bundle so far: a file that's only ever added to.
//! Whatever isn't in it is done again.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::sync_file;

use crate::piece::Moment;
use crate::saved::{bytes, lines, to_add};

/// Why something didn't come out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotOut {
    Damaged,
    /// The owner went on without it when the bundle was saved.
    NotSaved,
    /// The owner didn't wait for the drive any more.
    PlaceGone,
    /// They didn't wait for something else.
    EndedEarly,
    /// The bundle was removed before that.
    InTrash,
    /// The disk has no files this large.
    TooLargeThere,
    CannotWriteThere,
    NoLinksThere,
}

/// Which piece, and which of the things in it.
pub(crate) type At = (u32, u32);

/// What only the piece itself says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Read {
    pub(crate) held: u32,
    pub(crate) modified: Moment,
    pub(crate) mode: u32,
    /// Where a link leads, in hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Line {
    /// Everything in this piece up to here was seen to, and what came out is
    /// safe.
    Piece {
        at: u32,
        to: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        not: Vec<(u32, NotOut)>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        read: Vec<Read>,
        /// A drive that's away now can still have these.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        open: Vec<u32>,
    },
    /// These won't come out.
    Not(Vec<(At, NotOut)>),
    /// These aren't there any more, or aren't right.
    Again(Vec<At>),
    /// Something else has its name there. In hex, because not every one is text.
    Name { path: String, name: String },
    /// The same for a file in parts, and then none of it is there.
    GivenUp { number: u64, why: NotOut },
}

/// The file itself.
pub(crate) struct Log {
    file: File,
}

impl Log {
    pub(crate) fn open(path: &Path) -> io::Result<(Self, State)> {
        let file = to_add(path)?;
        let mut state = State::default();
        for line in lines(path)? {
            state.take(&line?)?;
        }
        Ok((Self { file }, state))
    }

    /// When this is done, the line is safe.
    pub(crate) fn add(&mut self, line: &Line, state: &mut State) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(line)?;
        bytes.push(b'\n');
        self.file.write_all(&bytes)?;
        sync_file(&self.file)?;
        state.take(line)
    }
}

/// How it is with one of the things in a bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stand {
    Undone,
    Out,
    Not(NotOut),
}

/// Where it is.
#[derive(Debug, Default)]
pub(crate) struct State {
    to: HashMap<u32, u32>,
    again: HashSet<At>,
    not: HashMap<At, NotOut>,
    pub(crate) read: HashMap<At, Read>,
    pub(crate) given_up: HashMap<u64, NotOut>,
    /// What was called something else, in order.
    pub(crate) names: Vec<(Vec<u8>, Vec<u8>)>,
}

impl State {
    fn take(&mut self, line: &Line) -> io::Result<()> {
        match line {
            Line::Piece {
                at,
                to,
                not,
                read,
                open,
            } => {
                self.again.retain(|(piece, held)| piece != at || held >= to);
                self.again.extend(open.iter().map(|held| (*at, *held)));
                let so_far = self.to.entry(*at).or_default();
                *so_far = (*so_far).max(*to);
                for (held, why) in not {
                    self.not.insert((*at, *held), *why);
                }
                for read in read {
                    self.read.insert((*at, read.held), read.clone());
                }
            }
            Line::Not(all) => self.not.extend(all.iter().copied()),
            Line::Again(all) => {
                for at in all {
                    self.not.remove(at);
                    self.again.insert(*at);
                }
            }
            Line::Name { path, name } => {
                let damaged = || io::Error::from(io::ErrorKind::InvalidData);
                let path = bytes(path).ok_or_else(damaged)?;
                let name = bytes(name).ok_or_else(damaged)?;
                self.names.push((path, name));
            }
            Line::GivenUp { number, why } => drop(self.given_up.insert(*number, *why)),
        }
        Ok(())
    }

    pub(crate) fn of(&self, at: At) -> Stand {
        let is_out = || self.to.get(&at.0).is_some_and(|to| at.1 < *to);
        match self.not.get(&at) {
            Some(why) => Stand::Not(*why),
            None if is_out() && !self.again.contains(&at) => Stand::Out,
            None => Stand::Undone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_on_record_is_out_until_its_taken_back() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("log");
        let piece = |at, to, not: &[(u32, NotOut)]| Line::Piece {
            at,
            to,
            not: not.to_vec(),
            read: Vec::new(),
            open: Vec::new(),
        };
        let (mut log, mut state) = Log::open(&path).unwrap();
        let mut add = |line: &Line| {
            log.add(line, &mut state).unwrap();
            // Whoever opens it next knows the same.
            let again = Log::open(&path).unwrap().1;
            for at in (0..3).flat_map(|piece| (0..5).map(move |held| (piece, held))) {
                assert_eq!(state.of(at), again.of(at));
            }
            [0, 1, 2, 3].map(|held| state.of((1, held)))
        };
        use Stand::{Not, Out, Undone};
        let damaged = Not(NotOut::Damaged);
        // The drive went in the middle.
        let not = [(0, NotOut::Damaged)];
        let now = add(&piece(1, 2, &not));
        assert_eq!(now, [damaged, Out, Undone, Undone]);
        let now = add(&Line::Again(vec![(1, 0), (1, 1)]));
        assert_eq!(now, [Undone; 4]);
        let now = add(&piece(1, 1, &[]));
        assert_eq!(now, [Out, Undone, Undone, Undone]);
        let now = add(&piece(1, 4, &[]));
        assert_eq!(now, [Out; 4]);
        let now = add(&Line::Again(vec![(1, 2)]));
        assert_eq!(now, [Out, Out, Undone, Out]);
        let now = add(&Line::Not(vec![((1, 2), NotOut::EndedEarly)]));
        assert_eq!(now, [Out, Out, Not(NotOut::EndedEarly), Out]);
        // What's whole counts, whatever came before it.
        let now = add(&Line::Piece {
            at: 1,
            to: 2,
            not: Vec::new(),
            read: Vec::new(),
            open: vec![0],
        });
        assert_eq!(now, [Undone, Out, Not(NotOut::EndedEarly), Out]);
    }

    /// A crash can cut the last line in two.
    #[test]
    fn half_a_line_says_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("log");
        let (mut log, mut state) = Log::open(&path).unwrap();
        let why = NotOut::TooLargeThere;
        let line = Line::GivenUp { number: 7, why };
        log.add(&line, &mut state).unwrap();
        let whole = std::fs::read(&path).unwrap();
        let half = [&whole[..], &whole[..whole.len() / 2]].concat();
        std::fs::write(&path, half).unwrap();
        let (_, state) = Log::open(&path).unwrap();
        assert_eq!(state.given_up, [(7, why)].into());
        assert_eq!(std::fs::read(&path).unwrap(), whole);
    }
}
