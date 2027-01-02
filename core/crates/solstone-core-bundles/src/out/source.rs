// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reading the files in a piece one after the other, past whatever is damaged
//! in between.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};

use age::stream::StreamReader;

use crate::disk::Step;
use crate::entry::What;
use crate::piece::{Member, Reader, Type, filled};
use crate::place::Drive;
use crate::saved::{Held, Piece};
use crate::seal::{self, Key};
use crate::walk;
use crate::workspace::is_for_now;

/// One wrong byte costs as much as this, and no more.
const BLOCK: u64 = 64 << 10;
/// Reading this far is no slower than finding the place.
const NEAR: u64 = 64 << 10;
/// A drive that's dying takes half a minute for each. After this many, the rest
/// of the piece counts as damaged.
pub(crate) const MOST_BAD: u32 = 20;

/// An opened piece.
pub(crate) struct Open {
    stream: StreamReader<BufReader<File>>,
    at: u64,
    /// Where the last try to read anything failed.
    failed: Option<u64>,
    /// An error that says nothing of the piece.
    now: Option<io::Error>,
}

impl Open {
    pub(crate) fn new(drive: &Drive<'_>, name: &str, keys: &[Key]) -> io::Result<Self> {
        let path = drive.piece(name)?;
        drive.disks.step(Step::Read, &path)?;
        let (file, _) = walk::open(&path)?;
        let mut stream = seal::open_with(keys, BufReader::with_capacity(1 << 20, file))?;
        // After an error that comes before this, it would look for everything
        // one block too early.
        stream.seek(SeekFrom::Start(0))?;
        Ok(Self {
            stream,
            at: 0,
            failed: None,
            now: None,
        })
    }

    /// The last try to read anything failed.
    pub(crate) fn has_failed(&self) -> bool {
        self.failed.is_some()
    }

    /// What went wrong, when that says nothing of the piece.
    pub(crate) fn take_now(&mut self) -> Option<io::Error> {
        self.now.take()
    }

    pub(crate) fn go_to(&mut self, at: u64) -> io::Result<()> {
        let ahead = at.checked_sub(self.at);
        if let Some(ahead) = ahead.filter(|ahead| self.failed.is_none() && *ahead < NEAR) {
            let read = io::copy(&mut Read::take(&mut *self, ahead), &mut io::sink())?;
            return match read == ahead {
                true => Ok(()),
                false => Err(io::ErrorKind::UnexpectedEof.into()),
            };
        }
        // That reads the block it's in. For the first byte of one it would read
        // the end of the piece too, and that can be damaged.
        let sought = match at % BLOCK {
            0 => self.stream.seek(SeekFrom::Start(at + 1)),
            _ => Ok(at),
        };
        let sought = sought.and_then(|_| self.stream.seek(SeekFrom::Start(at)));
        (self.at, self.failed) = (at, None);
        match sought {
            Ok(_) => Ok(()),
            Err(error) => Err(self.fails(error)),
        }
    }

    /// Keeps what it says about the piece, or about the computer.
    fn fails(&mut self, error: io::Error) -> io::Error {
        self.failed = Some(self.at);
        if is_for_now(&error) {
            self.now = Some(error.kind().into());
        }
        error
    }
}

impl Read for Open {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if bytes.is_empty() {
            return Ok(0);
        }
        match self.stream.read(bytes) {
            Ok(read) => {
                self.at += read as u64;
                Ok(read)
            }
            Err(error) => Err(self.fails(error)),
        }
    }
}

/// What became of one of the things in a piece.
pub(crate) enum Got {
    Whole,
    Damaged,
    /// The drive isn't there any more, so nobody knows.
    Gone,
    /// It's about the computer right now, or somebody wants this to end.
    Now(io::Error),
}

/// A piece on a drive.
pub(crate) struct Source<'p> {
    drive: &'p Drive<'p>,
    piece: &'p Piece,
    keys: &'p [Key],
    /// None when it can't be opened at all.
    open: Option<Open>,
    bad: u32,
    /// Whatever starts before this is damaged.
    from: u64,
}

impl<'p> Source<'p> {
    pub(crate) fn new(
        drive: &'p Drive<'p>,
        piece: &'p Piece,
        keys: &'p [Key],
    ) -> Result<Self, Got> {
        let open = || Open::new(drive, &piece.name, keys);
        let open = match open().or_else(|_| open()) {
            Ok(open) => Some(open),
            Err(error) if is_for_now(&error) => return Err(Got::Now(error)),
            Err(_) if !drive.still_there() => return Err(Got::Gone),
            Err(_) => None,
        };
        Ok(Self {
            drive,
            piece,
            keys,
            open,
            bad: 0,
            from: 0,
        })
    }

    /// Where the header of one begins.
    fn start(&self, held: usize) -> u64 {
        if let Some(from) = self.piece.holds[held].from {
            return from;
        }
        let before = held.checked_sub(1).map(|before| &self.piece.holds[before]);
        before.map_or(0, |before| before.at + filled(before.size))
    }

    /// Hands what the piece has over to `take`, which says whether that was it.
    /// It's asked again when it wasn't. Any error is its own.
    pub(crate) fn give<E>(
        &mut self,
        held: usize,
        take: &mut dyn FnMut(&Member, &mut dyn Read) -> Result<bool, E>,
    ) -> Result<Got, E> {
        let start = self.start(held);
        let Some(open) = self.open.as_mut() else {
            return Ok(Got::Damaged);
        };
        if self.bad >= MOST_BAD || start < self.from {
            return Ok(Got::Damaged);
        }
        for is_again in [false, true] {
            // The drive can have been away for a moment, and then nothing more
            // comes of what was opened before.
            if is_again
                && open.failed.is_some()
                && let Ok(new) = Open::new(self.drive, &self.piece.name, self.keys)
            {
                *open = new;
            }
            open.now = None;
            if let Ok(member) = member(open, start, &self.piece.holds[held])
                && take(&member, open)?
            {
                return Ok(Got::Whole);
            }
            if let Some(error) = open.now.take() {
                return Ok(Got::Now(error));
            }
            if open.failed.is_some() && !self.drive.still_there() {
                return Ok(Got::Gone);
            }
        }
        if let Some(at) = open.failed {
            self.bad += 1;
            self.from = (at / BLOCK + 1) * BLOCK;
        }
        Ok(Got::Damaged)
    }
}

/// What the piece says of it, and then its contents are next.
fn member(open: &mut Open, start: u64, held: &Held) -> io::Result<Member> {
    let damaged = || io::Error::from(io::ErrorKind::InvalidData);
    let length = held.at.checked_sub(start).ok_or_else(damaged)?;
    open.go_to(start)?;
    let mut reader = Reader::new(Read::take(&mut *open, length));
    // The first part of a split file has something else before it.
    let member = loop {
        let member = reader.next()?.ok_or_else(damaged)?;
        if reader.at() == length {
            break member;
        }
    };
    let is = match held.what {
        What::File => Type::File,
        What::Folder => Type::Folder,
        What::Link => Type::Link,
        What::HardLink | What::Special => return Err(damaged()),
    };
    match member.is == is && member.size == held.size {
        true => Ok(member),
        false => Err(damaged()),
    }
}
