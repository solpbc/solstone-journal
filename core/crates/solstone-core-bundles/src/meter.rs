// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::{Cell, RefCell};
use std::io::{self, Read};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::limits::Limits;

const CHECK_EVERY: u64 = 1024 * 1024;

/// Why a read was refused by us rather than by the data.
///
/// A decompressor can wrap an error from the reader under it in a type of its
/// own, or drop it. So the reason is kept in the [`Meter`] and not in the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    /// The caller asked to stop.
    Stopped,
    /// A container has unpacked all it may.
    TooFar,
    /// Scratch is full, or the caller's limit for it is reached.
    NoRoom,
    /// The source couldn't be read.
    Unreadable,
}

/// What a container, or the bundle, may still read and unpack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Budget {
    pub(crate) bundle_bytes: u64,
    pub(crate) bytes: u64,
    pub(crate) entries: u64,
    pub(crate) spent: bool,
}

#[derive(Clone, Copy)]
struct Level {
    bytes: u64,
    entries: u64,
}

/// Counts what's read and unpacked, for every open container at once.
pub(crate) struct Meter {
    levels: RefCell<Vec<Level>>,
    bundle_bytes: Cell<u64>,
    /// The outermost container that has used up what it may.
    spent: Cell<Option<usize>>,
    decoder_memory: Cell<u64>,
    decoders: Cell<usize>,
    since_check: Cell<u64>,
    signal: Cell<Option<Signal>>,
    /// What a disk last said, when it was one that gave the reason.
    error: Cell<Option<io::Error>>,
    stop: Arc<AtomicBool>,
}

impl Meter {
    pub(crate) fn new(limits: &Limits, stop: Arc<AtomicBool>) -> Rc<Self> {
        Rc::new(Self {
            levels: RefCell::new(Vec::new()),
            bundle_bytes: Cell::new(limits.bundle_bytes),
            spent: Cell::new(None),
            decoder_memory: Cell::new(limits.all_decoder_memory),
            decoders: Cell::new(0),
            since_check: Cell::new(0),
            signal: Cell::new(None),
            error: Cell::new(None),
            stop,
        })
    }

    /// Starts counting for one more container of `size` bytes.
    pub(crate) fn enter(&self, limits: &Limits, size: u64) -> usize {
        let by_size = size.saturating_mul(limits.ratio);
        let mut levels = self.levels.borrow_mut();
        let (bytes, entries) = if levels.is_empty() {
            self.bundle_bytes
                .set(self.bundle_bytes.get().saturating_add(by_size));
            (limits.top_bytes, limits.top_entries)
        } else {
            (limits.nested_bytes, limits.nested_entries)
        };
        levels.push(Level {
            bytes: bytes.max(by_size),
            entries,
        });
        levels.len() - 1
    }

    /// Stops counting for the container at `level`, and says whether it was
    /// cut short, by its own budget or one around it.
    pub(crate) fn leave(&self, level: usize) -> bool {
        self.levels.borrow_mut().truncate(level);
        let cut = self.is_spent(level);
        if self.spent.get() == Some(level) {
            self.spent.set(None);
        }
        cut
    }

    /// Nothing more may be read in the container at `level`.
    pub(crate) fn is_spent(&self, level: usize) -> bool {
        self.spent.get().is_some_and(|spent| spent <= level)
    }

    /// Counts one more line of the list. False when there's no room for it.
    pub(crate) fn entry(&self) -> bool {
        let mut levels = self.levels.borrow_mut();
        if let Some(level) = levels.iter().position(|level| level.entries == 0) {
            self.spend(level);
            return false;
        }
        for level in levels.iter_mut() {
            level.entries -= 1;
        }
        true
    }

    fn spend(&self, level: usize) {
        let outermost = self.spent.get().map_or(level, |spent| spent.min(level));
        self.spent.set(Some(outermost));
    }

    /// What the one open container has left, to carry on from later.
    pub(crate) fn budget(&self) -> Budget {
        let level = self.levels.borrow().first().copied();
        Budget {
            bundle_bytes: self.bundle_bytes.get(),
            bytes: level.map_or(0, |level| level.bytes),
            entries: level.map_or(0, |level| level.entries),
            spent: self.spent.get().is_some(),
        }
    }

    pub(crate) fn restore(&self, budget: Budget) {
        self.bundle_bytes.set(budget.bundle_bytes);
        self.spent.set(budget.spent.then_some(0));
        if let Some(level) = self.levels.borrow_mut().first_mut() {
            level.bytes = budget.bytes;
            level.entries = budget.entries;
        }
    }

    /// Until the next [`Meter::restore`], only the open containers' own
    /// budgets count.
    pub(crate) fn bundle_is_free(&self) {
        self.bundle_bytes.set(u64::MAX);
    }

    pub(crate) fn raise(&self, signal: Signal) -> io::Error {
        self.signal.set(Some(signal));
        // That was about something else.
        self.error.set(None);
        io::Error::other("reading was cut short")
    }

    /// The same, for an error of a disk.
    pub(crate) fn failed(&self, signal: Signal, error: io::Error) -> io::Error {
        let raised = self.raise(signal);
        self.error.set(Some(error));
        raised
    }

    pub(crate) fn take_signal(&self) -> Option<Signal> {
        self.signal.take()
    }

    pub(crate) fn take_error(&self) -> Option<io::Error> {
        self.error.take()
    }

    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub(crate) fn tick(&self, n: u64) -> io::Result<()> {
        let since = self.since_check.get().saturating_add(n);
        if since < CHECK_EVERY {
            self.since_check.set(since);
            return Ok(());
        }
        self.since_check.set(0);
        if self.stopped() {
            return Err(self.raise(Signal::Stopped));
        }
        Ok(())
    }

    fn charge(&self, n: u64) -> io::Result<()> {
        let mut levels = self.levels.borrow_mut();
        if levels.is_empty() {
            return self.tick(n);
        }
        if self.bundle_bytes.get() < n {
            self.spend(0);
        }
        if let Some(level) = levels.iter().position(|level| level.bytes < n) {
            self.spend(level);
        }
        self.bundle_bytes
            .set(self.bundle_bytes.get().saturating_sub(n));
        for level in levels.iter_mut() {
            level.bytes = level.bytes.saturating_sub(n);
        }
        if self.spent.get().is_some() {
            return Err(self.raise(Signal::TooFar));
        }
        self.tick(n)
    }

    /// Sets memory aside for one decoder that needs a lot of it.
    pub(crate) fn decoder_memory(self: &Rc<Self>, limits: &Limits) -> io::Result<Memory> {
        let size = if self.decoders.get() == 0 {
            limits.decoder_memory
        } else {
            limits.inner_decoder_memory
        };
        let left = self
            .decoder_memory
            .get()
            .checked_sub(size)
            .ok_or(io::ErrorKind::OutOfMemory)?;
        self.decoder_memory.set(left);
        self.decoders.set(self.decoders.get() + 1);
        Ok(Memory {
            size,
            meter: Rc::clone(self),
        })
    }
}

pub(crate) struct Memory {
    pub(crate) size: u64,
    meter: Rc<Meter>,
}

impl Drop for Memory {
    fn drop(&mut self) {
        let meter = &self.meter;
        meter
            .decoder_memory
            .set(meter.decoder_memory.get().saturating_add(self.size));
        meter.decoders.set(meter.decoders.get().saturating_sub(1));
    }
}

/// Charges what passes through to every open container.
pub(crate) struct Charged<R> {
    inner: R,
    meter: Rc<Meter>,
}

impl<R> Charged<R> {
    pub(crate) fn get_ref(&self) -> &R {
        &self.inner
    }

    pub(crate) fn new(inner: R, meter: &Rc<Meter>) -> Self {
        Self {
            inner,
            meter: Rc::clone(meter),
        }
    }
}

impl<R: Read> Read for Charged<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.meter.charge(n as u64)?;
        Ok(n)
    }
}

/// Fingerprints and counts what passes through.
pub(crate) struct Counted<R> {
    inner: R,
    sha256: Sha256,
    crc32: crc32fast::Hasher,
    size: u64,
}

/// What reading an item to its end showed.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Contents {
    pub(crate) sha256: [u8; 32],
    pub(crate) crc32: u32,
    pub(crate) size: u64,
}

impl<R> Counted<R> {
    pub(crate) fn new(inner: R) -> Self {
        Self {
            inner,
            sha256: Sha256::new(),
            crc32: crc32fast::Hasher::new(),
            size: 0,
        }
    }

    pub(crate) fn finish(self) -> Contents {
        Contents {
            sha256: self.sha256.finalize().into(),
            crc32: self.crc32.finalize(),
            size: self.size,
        }
    }
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.sha256.update(&buf[..n]);
        self.crc32.update(&buf[..n]);
        self.size = self.size.saturating_add(n as u64);
        Ok(n)
    }
}

/// Reads to the end in pieces big enough to keep up with a fast drive.
pub(crate) fn drain(from: &mut dyn Read) -> io::Result<()> {
    let mut chunk = vec![0; 128 * 1024];
    loop {
        match from.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

pub(crate) fn unhex(text: &str) -> Option<[u8; 32]> {
    let mut bytes = [0; 32];
    let (pairs, []) = text.as_bytes().as_chunks::<2>() else {
        return None;
    };
    if pairs.len() != bytes.len() {
        return None;
    }
    for (byte, pair) in bytes.iter_mut().zip(pairs) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(bytes)
}

pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .map(|digit| char::from(DIGITS[usize::from(digit)]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stop_is_seen_in_the_middle_of_a_file() {
        let stop = Arc::new(AtomicBool::new(false));
        let meter = Meter::new(&Limits::with_scratch(0), Arc::clone(&stop));
        meter.tick(CHECK_EVERY).unwrap();
        stop.store(true, Ordering::Relaxed);
        meter.tick(CHECK_EVERY - 1).unwrap();
        meter.tick(1).unwrap_err();
        assert_eq!(meter.take_signal(), Some(Signal::Stopped));
    }

    #[test]
    fn hex_and_back() {
        let bytes: Vec<u8> = (0..32).map(|n| n * 8 + 3).collect();
        assert_eq!(unhex(&hex(&bytes)).unwrap().to_vec(), bytes);
        for wrong in ["", "00", "é", &"0".repeat(63), &"g".repeat(64)] {
            assert_eq!(unhex(wrong), None);
        }
    }
}
