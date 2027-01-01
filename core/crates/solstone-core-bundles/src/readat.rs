// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::fs::File;
use std::io::{self, Read};
use std::rc::Rc;
use std::time::SystemTime;

use crate::disk::asking;
use crate::meter::{Meter, Signal};

/// Bytes that can be read at any position: a file, memory, or a part of either.
pub(crate) trait ReadAt {
    /// Reads up to `buf.len()` bytes. Zero means the end.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>;
    fn len(&self) -> u64;
}

pub(crate) type Bytes = Rc<dyn ReadAt>;

pub(crate) struct FileBytes {
    file: File,
    len: Cell<u64>,
}

/// What shows that a file changed while it was being read.
pub(crate) type Stamp = (u64, Option<SystemTime>);

impl FileBytes {
    pub(crate) fn new(file: File, len: u64) -> Self {
        let len = Cell::new(len);
        Self { file, len }
    }

    pub(crate) fn stamp(&self) -> io::Result<Stamp> {
        let metadata = self.file.metadata()?;
        Ok((metadata.len(), metadata.modified().ok()))
    }

    /// Takes the file as it is now, after it changed.
    pub(crate) fn refresh(&self) -> io::Result<Stamp> {
        let stamp = self.stamp()?;
        self.len.set(stamp.0);
        Ok(stamp)
    }
}

impl ReadAt for FileBytes {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let want = clamp(buf.len(), self.len.get().saturating_sub(offset));
        if want == 0 {
            return Ok(0);
        }
        let _asking = asking();
        #[cfg(unix)]
        {
            std::os::unix::fs::FileExt::read_at(&self.file, &mut buf[..want], offset)
        }
        #[cfg(windows)]
        {
            std::os::windows::fs::FileExt::seek_read(&self.file, &mut buf[..want], offset)
        }
    }

    fn len(&self) -> u64 {
        self.len.get()
    }
}

impl ReadAt for Vec<u8> {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let Some(from) = usize::try_from(offset).ok().and_then(|at| self.get(at..)) else {
            return Ok(0);
        };
        let n = from.len().min(buf.len());
        buf[..n].copy_from_slice(&from[..n]);
        Ok(n)
    }

    fn len(&self) -> u64 {
        Vec::len(self) as u64
    }
}

/// A run of bytes inside something else.
struct Part {
    whole: Bytes,
    start: u64,
    len: u64,
}

impl ReadAt for Part {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let want = clamp(buf.len(), self.len.saturating_sub(offset));
        if want == 0 {
            return Ok(0);
        }
        self.whole.read_at(&mut buf[..want], self.start + offset)
    }

    fn len(&self) -> u64 {
        self.len
    }
}

fn clamp(want: usize, left: u64) -> usize {
    usize::try_from(left).map_or(want, |left| left.min(want))
}

/// `len` bytes from `start`, or as many of them as there are. A claimed length
/// that runs past the end is caught when the contents come up short.
pub(crate) fn part(whole: &Bytes, start: u64, len: u64) -> Bytes {
    let start = start.min(whole.len());
    Rc::new(Part {
        whole: Rc::clone(whole),
        start,
        len: len.min(whole.len() - start),
    })
}

/// Reads on from a position. This is where a source that can't be read is noticed.
pub(crate) struct Cursor {
    bytes: Bytes,
    at: u64,
    meter: Rc<Meter>,
}

impl Cursor {
    pub(crate) fn new(bytes: &Bytes, at: u64, meter: &Rc<Meter>) -> Self {
        Self {
            bytes: Rc::clone(bytes),
            at,
            meter: Rc::clone(meter),
        }
    }
}

impl Read for Cursor {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = match self.bytes.read_at(buf, self.at) {
            Ok(n) => n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
            Err(error) => return Err(self.meter.failed(Signal::Unreadable, error)),
        };
        self.at = self.at.saturating_add(n as u64);
        self.meter.tick(n as u64)?;
        Ok(n)
    }
}

/// Fills `buf` from `at`, or fails with `UnexpectedEof`.
pub(crate) fn read_exact_at(
    bytes: &Bytes,
    buf: &mut [u8],
    at: u64,
    meter: &Rc<Meter>,
) -> io::Result<()> {
    Cursor::new(bytes, at, meter).read_exact(buf)
}
