// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;
use std::io::{self, BufRead, BufReader, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use bzip2::bufread::BzDecoder;
use flate2::bufread::GzDecoder;
use lzma_rust2::{LzmaReader, XzReader, lzma_get_memory_usage_by_props};
use ruzstd::decoding::errors::{FrameDecoderError, ReadFrameHeaderError};
use ruzstd::decoding::{BlockDecodingStrategy, FrameDecoder};

use crate::entry::Format;
use crate::limits::Limits;
use crate::meter::{Charged, Memory, Meter};
use crate::zipfile::is_filler;

const BUFFER: usize = 64 * 1024;
/// The size of something that no block was filled up for: it fits none.
const UNFILLED: u64 = 1;

/// A decompressor, which is other people's code reading a stranger's bytes.
///
/// A panic in it becomes an error on the item it was reading, and it's never
/// called again. That doesn't hold for bzip2: its decoder is reached through a
/// C interface, where a panic ends the process.
///
/// What goes in and what comes out are both charged, so neither a small file
/// that unpacks to a huge one nor a huge one that unpacks to nothing gets past
/// the limits.
pub(crate) struct Decoder<'a> {
    inner: Option<Box<dyn Read + 'a>>,
    meter: Rc<Meter>,
    used: Rc<Cell<u64>>,
    _memory: Option<Memory>,
}

fn guard<T>(run: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|_| Err(io::ErrorKind::InvalidData.into()))
}

impl Read for Decoder<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut inner = self.inner.take().ok_or(io::ErrorKind::InvalidData)?;
        let read = guard(|| {
            let read = inner.read(buf);
            Ok((read, inner))
        });
        let (read, inner) = read?;
        match &read {
            Ok(_) => self.inner = Some(inner),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => self.inner = Some(inner),
            Err(_) => {}
        }
        read
    }
}

impl<'a> Decoder<'a> {
    fn new(
        from: impl Read + 'a,
        memory: Option<Memory>,
        meter: &Rc<Meter>,
        make: impl FnOnce(Input<'a>, u64) -> io::Result<Box<dyn Read + 'a>>,
    ) -> io::Result<Charged<Self>> {
        let from: Box<dyn Read + 'a> = Box::new(Charged::new(from, meter));
        let used = Rc::new(Cell::new(0));
        let from = Input {
            from: BufReader::with_capacity(BUFFER, from),
            used: Rc::clone(&used),
        };
        let size = memory.as_ref().map_or(0, |memory| memory.size);
        let inner = guard(|| make(from, size))?;
        let decoder = Self {
            inner: Some(inner),
            meter: Rc::clone(meter),
            used,
            _memory: memory,
        };
        let meter = Rc::clone(&decoder.meter);
        Ok(Charged::new(decoder, &meter))
    }

    /// How much of what it was given it has needed so far.
    pub(crate) fn used(&self) -> u64 {
        self.used.get()
    }

    /// Unpacks a file of `whole` bytes that's one compressed stream, or
    /// several joined together.
    pub(crate) fn stream(
        format: Format,
        from: impl Read + 'a,
        whole: u64,
        limits: &Limits,
        meter: &Rc<Meter>,
    ) -> io::Result<Charged<Self>> {
        let memory = match format {
            Format::Xz | Format::Zstd => Some(meter.decoder_memory(limits)?),
            _ => None,
        };
        Self::new(from, memory, meter, |from, memory| {
            Ok(match format {
                Format::Gzip => Box::new(Streams::<_, GzDecoder<_>>::new(from, whole)),
                Format::Bzip2 => Box::new(Streams::<_, BzDecoder<_>>::new(from, whole)),
                Format::Xz => Box::new(XzReader::new_mem_limit(from, true, kib(memory))),
                Format::Zstd => Box::new(ZstdFrames::new(from, memory, whole)),
                _ => return Err(io::ErrorKind::Unsupported.into()),
            })
        })
    }

    /// Unpacks one zip entry, packed in a way that [`unpacks`] knows. `size` is
    /// what the zip says it unpacks to.
    pub(crate) fn zip_entry(
        method: u16,
        from: impl Read + 'a,
        size: u64,
        limits: &Limits,
        meter: &Rc<Meter>,
    ) -> io::Result<Charged<Self>> {
        let memory = match method {
            14 | 20 | 93 | 95 => Some(meter.decoder_memory(limits)?),
            _ => None,
        };
        Self::new(from, memory, meter, |mut from, memory| {
            Ok(match method {
                0 => Box::new(from),
                8 => Box::new(flate2::bufread::DeflateDecoder::new(from)),
                9 => Box::new(deflate64::Deflate64Decoder::with_buffer(from)),
                12 => Box::new(BzDecoder::new(from)),
                14 => {
                    // Two bytes of version, two of length, then the settings.
                    let mut head = [0; 9];
                    from.read_exact(&mut head)?;
                    let [_, _, 5, 0, props, dict @ ..] = head else {
                        return Err(io::ErrorKind::InvalidData.into());
                    };
                    let dict = u32::from_le_bytes(dict);
                    if lzma_get_memory_usage_by_props(dict, props)? > kib(memory) {
                        return Err(io::ErrorKind::OutOfMemory.into());
                    }
                    Box::new(LzmaReader::new_with_props(from, size, props, dict, None)?)
                }
                20 | 93 => Box::new(ZstdFrames::new(from, memory, UNFILLED)),
                95 => Box::new(XzReader::new_mem_limit(from, true, kib(memory))),
                _ => return Err(io::ErrorKind::Unsupported.into()),
            })
        })
    }
}

/// Whether a zip entry that's packed in this way can be unpacked.
pub(crate) fn unpacks(method: u16) -> bool {
    matches!(method, 0 | 8 | 9 | 12 | 14 | 20 | 93 | 95)
}

/// What a decompressor is given, counting what it takes.
struct Input<'a> {
    from: BufReader<Box<dyn Read + 'a>>,
    used: Rc<Cell<u64>>,
}

impl Read for Input<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.fill_buf()?.read(buf)?;
        self.consume(n);
        Ok(n)
    }
}

impl BufRead for Input<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.from.fill_buf()
    }

    fn consume(&mut self, n: usize) {
        self.from.consume(n);
        self.used.set(self.used.get().saturating_add(n as u64));
    }
}

/// Whether another stream begins here. Zeros at the end only fill up the last
/// block, when they fit one.
fn another(from: &mut impl BufRead, whole: u64) -> io::Result<bool> {
    let mut zeros = 0;
    loop {
        let buf = match from.fill_buf() {
            Ok(buf) => buf,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if buf.is_empty() {
            return if zeros == 0 || is_filler(zeros, whole) {
                Ok(false)
            } else {
                Err(io::ErrorKind::InvalidData.into())
            };
        }
        if buf.iter().any(|byte| *byte != 0) {
            return if zeros == 0 && buf[0] != 0 {
                Ok(true)
            } else {
                Err(io::ErrorKind::InvalidData.into())
            };
        }
        let n = buf.len();
        zeros += n as u64;
        from.consume(n);
    }
}

/// A decompressor for one stream, which gives back what it reads from.
trait OneStream<R>: Read {
    fn begin(from: R) -> Self;
    fn end(self) -> R;
}

impl<R: BufRead> OneStream<R> for GzDecoder<R> {
    fn begin(from: R) -> Self {
        Self::new(from)
    }

    fn end(self) -> R {
        self.into_inner()
    }
}

impl<R: BufRead> OneStream<R> for BzDecoder<R> {
    fn begin(from: R) -> Self {
        Self::new(from)
    }

    fn end(self) -> R {
        self.into_inner()
    }
}

struct Streams<R, D> {
    current: Option<D>,
    whole: u64,
    from: std::marker::PhantomData<R>,
}

impl<R, D: OneStream<R>> Streams<R, D> {
    fn new(from: R, whole: u64) -> Self {
        Self {
            current: Some(D::begin(from)),
            whole,
            from: std::marker::PhantomData,
        }
    }
}

impl<R: BufRead, D: OneStream<R>> Read for Streams<R, D> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        while let Some(current) = &mut self.current {
            let n = current.read(buf)?;
            if n > 0 {
                return Ok(n);
            }
            let from = self.current.take().map(D::end);
            if let Some(mut from) = from
                && another(&mut from, self.whole)?
            {
                self.current = Some(D::begin(from));
            }
        }
        Ok(0)
    }
}

fn kib(memory: u64) -> u32 {
    u32::try_from(memory / 1024).unwrap_or(u32::MAX - 1)
}

/// `ruzstd` reads one frame at a time. A file can hold several, and frames
/// meant to be skipped.
struct ZstdFrames<R> {
    from: R,
    decoder: FrameDecoder,
    in_frame: bool,
    /// Bytes that came out of the frame so far.
    size: u64,
    any: bool,
    whole: u64,
}

impl<R: BufRead> ZstdFrames<R> {
    fn new(from: R, memory: u64, whole: u64) -> Self {
        let mut decoder = FrameDecoder::new();
        // The window is most of what a decoder holds.
        decoder.set_max_window_size(memory / 2);
        Self {
            from,
            decoder,
            in_frame: false,
            size: 0,
            any: false,
            whole,
        }
    }
}

impl<R: BufRead> Read for ZstdFrames<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            if self.in_frame {
                while self.decoder.can_collect() == 0 && !self.decoder.is_finished() {
                    self.decoder
                        .decode_blocks(&mut self.from, BlockDecodingStrategy::UptoBlocks(1))
                        .map_err(io::Error::other)?;
                }
                let n = self.decoder.read(buf)?;
                if n > 0 {
                    self.size += n as u64;
                    return Ok(n);
                }
                // Zero is also what a frame says when it doesn't know.
                let said = self.decoder.content_size();
                if said != 0 && said != self.size {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                if let (Some(said), Some(found)) = (
                    self.decoder.get_checksum_from_data(),
                    self.decoder.get_calculated_checksum(),
                ) && said != found
                {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                self.in_frame = false;
            }
            if !another(&mut self.from, self.whole)? {
                return if self.any {
                    Ok(0)
                } else {
                    Err(io::ErrorKind::UnexpectedEof.into())
                };
            }
            self.any = true;
            match self.decoder.reset(&mut self.from) {
                Ok(()) => {
                    self.in_frame = true;
                    self.size = 0;
                }
                Err(FrameDecoderError::ReadFrameHeaderError(ReadFrameHeaderError::SkipFrame {
                    length,
                    ..
                })) => {
                    let length = u64::from(length);
                    let skipped = io::copy(&mut (&mut self.from).take(length), &mut io::sink())?;
                    if skipped < length {
                        return Err(io::ErrorKind::UnexpectedEof.into());
                    }
                }
                Err(FrameDecoderError::WindowSizeTooBig { .. }) => {
                    return Err(io::ErrorKind::OutOfMemory.into());
                }
                Err(error) => return Err(io::Error::other(error)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    struct Panics;

    impl Read for Panics {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            panic!("a decompressor with a mistake in it")
        }
    }

    #[test]
    fn a_panic_is_an_error_on_the_item() {
        let meter = Meter::new(&Limits::with_scratch(0), Arc::default());
        let make = |_, _| Ok(Box::new(Panics) as Box<dyn Read>);
        let mut decoder = Decoder::new(io::empty(), None, &meter, make).unwrap();
        for _ in 0..2 {
            let error = decoder.read(&mut [0; 8]).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
    }
}
