// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::rc::Rc;

use crate::limits::Limits;
use crate::meter::{Meter, Signal};
use crate::readat::{Bytes, FileBytes, ReadAt};

/// Where a nested container that can't be read in place is unpacked.
///
/// The files have no lasting name: the system picks one, and drops the file
/// with its last handle. So nothing in a bundle can choose where it lands, and
/// nothing is left behind, even when the journal is killed.
pub(crate) struct Scratch {
    folder: PathBuf,
    limit: u64,
    in_memory: u64,
    used: Rc<Cell<u64>>,
}

/// Space that's given back when it's dropped.
struct Taken {
    size: u64,
    used: Rc<Cell<u64>>,
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.used.set(self.used.get().saturating_sub(self.size));
    }
}

struct ScratchFile {
    file: FileBytes,
    _taken: Taken,
}

impl ReadAt for ScratchFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        self.file.read_at(buf, offset)
    }

    fn len(&self) -> u64 {
        self.file.len()
    }
}

impl Scratch {
    pub(crate) fn new(folder: PathBuf, limits: &Limits) -> Self {
        Self {
            folder,
            limit: limits.scratch,
            in_memory: limits.in_memory,
            used: Rc::new(Cell::new(0)),
        }
    }

    pub(crate) fn used(&self) -> u64 {
        self.used.get()
    }

    /// Reads `from` to its end and returns something that can be read anywhere.
    pub(crate) fn hold(&self, from: &mut dyn Read, meter: &Meter) -> io::Result<Bytes> {
        let mut head = Vec::new();
        from.take(self.in_memory).read_to_end(&mut head)?;
        if (head.len() as u64) < self.in_memory {
            return Ok(Rc::new(head));
        }
        let no_room = |error| meter.failed(Signal::NoRoom, error);
        let mut taken = Taken {
            size: 0,
            used: Rc::clone(&self.used),
        };
        let mut file = tempfile::tempfile_in(&self.folder).map_err(no_room)?;
        let mut chunk = head;
        loop {
            let n = chunk.len() as u64;
            if self.used.get().saturating_add(n) > self.limit {
                return Err(meter.raise(Signal::NoRoom));
            }
            self.used.set(self.used.get() + n);
            taken.size += n;
            file.write_all(&chunk).map_err(no_room)?;
            chunk.resize(256 * 1024, 0);
            let n = loop {
                match from.read(&mut chunk) {
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    read => break read?,
                }
            };
            if n == 0 {
                break;
            }
            chunk.truncate(n);
        }
        Ok(Rc::new(ScratchFile {
            file: FileBytes::new(file, taken.size),
            _taken: taken,
        }))
    }
}
