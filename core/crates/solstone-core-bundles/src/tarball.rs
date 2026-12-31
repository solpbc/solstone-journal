// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{self, Read};
use std::rc::Rc;

use tar::Header;

use crate::entry::What;
use crate::limits::{MAX_NAME, MAX_PAX};
use crate::meter::{Meter, drain};
use crate::readat::{Bytes, Cursor, part, read_exact_at};

const BLOCK: u64 = 512;

/// The tar itself: bytes that can be read anywhere, or a stream that can't.
pub(crate) enum Feed<'a> {
    Bytes(Bytes),
    Stream(&'a mut dyn Read),
}

pub(crate) struct Tar<'a> {
    feed: Feed<'a>,
    meter: Rc<Meter>,
    /// Where the next header is.
    at: u64,
    /// Bytes of the current member's contents still to pass, padding included.
    left: u64,
    /// There were blanks where a file's header could have been.
    pub(crate) gap: bool,
}

pub(crate) struct Member {
    pub(crate) raw_path: Vec<u8>,
    pub(crate) what: What,
    pub(crate) size: u64,
    /// The space its contents take in the tar.
    pub(crate) stored: u64,
    pub(crate) modified: Option<i64>,
    pub(crate) link: Option<Vec<u8>>,
    /// Holes were left out of it, which this crate can't put back.
    pub(crate) sparse: bool,
    /// Its name or link was too long to take in.
    pub(crate) damaged: bool,
    pub(crate) offset: u64,
}

/// What came before a member and describes it.
#[derive(Default)]
struct Described {
    path: Option<Vec<u8>>,
    link: Option<Vec<u8>>,
    size: Option<u64>,
    modified: Option<i64>,
    sparse: bool,
    sparse_path: Option<Vec<u8>>,
    sparse_size: Option<u64>,
    damaged: bool,
}

fn damaged() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// Whether these are the first bytes of a tar: a header whose checksum fits.
pub(crate) fn is_header(head: &[u8]) -> bool {
    head.first().is_some_and(|first| *first != 0)
        && <&[u8; 512]>::try_from(head).is_ok_and(checksum_fits)
}

fn checksum_fits(block: &[u8; 512]) -> bool {
    let Ok(said) = Header::from_byte_slice(block).cksum() else {
        return false;
    };
    let bytes = block.iter().enumerate();
    let bytes = bytes.map(|(at, byte)| {
        if (148..156).contains(&at) {
            b' '
        } else {
            *byte
        }
    });
    let (mut plain, mut signed) = (0u32, 0i32);
    for byte in bytes {
        plain += u32::from(byte);
        // Some old programs added the bytes up as signed numbers.
        signed += i32::from(byte.cast_signed());
    }
    said == plain || i64::from(said) == i64::from(signed)
}

impl<'a> Tar<'a> {
    pub(crate) fn new(feed: Feed<'a>, meter: &Rc<Meter>) -> Self {
        Self {
            feed,
            meter: Rc::clone(meter),
            at: 0,
            left: 0,
            gap: false,
        }
    }

    /// The next member, or None at the end. A tar that stops without its end
    /// mark is missing something, which is an error.
    pub(crate) fn next(&mut self) -> io::Result<Option<Member>> {
        let mut described: Option<Described> = None;
        loop {
            self.pass()?;
            let mut block = [0; 512];
            self.read(&mut block)?;
            let mut blanks = 0u64;
            // The end mark is two blank blocks, and more may follow. What
            // comes after them can be another tar that was joined on. It can
            // also be what's left after a hole, and nothing tells which.
            while block == [0; 512] {
                blanks += 1;
                if !self.read_more(&mut block)? {
                    self.gap |= !is_padding(blanks, self.at);
                    return match described {
                        Some(_) => Err(damaged()),
                        None => Ok(None),
                    };
                }
            }
            if blanks > 0 {
                self.gap = true;
                // It was about what's gone.
                described = None;
            }
            if !checksum_fits(&block) {
                return Err(damaged());
            }
            let header = Header::from_byte_slice(&block);
            let kind = header.entry_type().as_byte();
            let size = match (header.entry_size(), kind) {
                (Ok(size), _) => size,
                // These have no contents, and some programs leave it blank.
                (Err(_), b'1'..=b'6' | b'V') => 0,
                (Err(_), _) => return Err(damaged()),
            };
            match kind {
                // Solaris wrote an X for the same thing as an x.
                kind @ (b'L' | b'K' | b'x' | b'X') => {
                    let described = described.get_or_insert_default();
                    match kind {
                        b'L' => described.path = self.name(size, &mut described.damaged)?,
                        b'K' => described.link = self.name(size, &mut described.damaged)?,
                        _ => self.pax(size, described)?,
                    }
                }
                // Settings for every member after it.
                b'g' => {
                    self.gap |= size > MAX_PAX;
                    self.expect(size)?;
                }
                // A volume's name, with nothing in it.
                b'V' => {
                    self.gap |= size > 0;
                    self.expect(size)?;
                }
                kind => {
                    let described = described.unwrap_or_default();
                    return self.member(header, kind, size, described).map(Some);
                }
            }
        }
    }

    fn member(
        &mut self,
        header: &Header,
        kind: u8,
        size: u64,
        described: Described,
    ) -> io::Result<Member> {
        let raw_path = described
            .sparse_path
            .or(described.path)
            .unwrap_or_else(|| header.path_bytes().into_owned());
        let what = match kind {
            b'1' => What::HardLink,
            b'2' => What::Link,
            b'3' | b'4' | b'6' => What::Special,
            b'5' | b'D' => What::Folder,
            // Old programs wrote a folder as a file with nothing in it.
            _ if raw_path.ends_with(b"/") && described.size.unwrap_or(size) == 0 => What::Folder,
            _ => What::File,
        };
        // Only files, and the folders of an incremental backup, have contents.
        // The size field of the others can say anything.
        let stored = match kind {
            b'1'..=b'6' => 0,
            _ => described.size.unwrap_or(size),
        };
        let old_sparse = kind == b'S';
        let mut full_size = described.sparse_size.unwrap_or(stored);
        if let Some(gnu) = header.as_gnu().filter(|_| old_sparse) {
            full_size = gnu.real_size().map_err(|_| damaged())?;
            let mut more = gnu.is_extended();
            while more {
                let mut block = [0; 512];
                self.read(&mut block)?;
                more = block[504] == 1;
            }
        }
        let offset = self.at;
        self.expect(stored)?;
        let link = matches!(what, What::Link | What::HardLink).then(|| {
            let link = header.link_name_bytes();
            described
                .link
                .unwrap_or_else(|| link.map(|link| link.into_owned()).unwrap_or_default())
        });
        Ok(Member {
            raw_path,
            what,
            size: full_size,
            stored,
            modified: described
                .modified
                .or_else(|| header.mtime().ok()?.try_into().ok()),
            link,
            sparse: old_sparse || described.sparse,
            // An M is the end of a file that began on another volume.
            damaged: described.damaged || kind == b'M',
            offset,
        })
    }

    /// The current member's contents, when they can be read in place.
    pub(crate) fn in_place(&self, member: &Member) -> Option<Bytes> {
        match &self.feed {
            Feed::Bytes(bytes) => Some(part(bytes, member.offset, member.stored)),
            Feed::Stream(_) => None,
        }
    }

    /// The current member's contents as a stream. What's left unread is passed
    /// over by [`Tar::pass`].
    pub(crate) fn contents(&mut self, member: &Member) -> Contents<'_, 'a> {
        Contents {
            left: member.stored,
            tar: self,
        }
    }

    /// Moves to the next header. If the tar ends before it, reading that says so.
    pub(crate) fn pass(&mut self) -> io::Result<()> {
        let left = std::mem::take(&mut self.left);
        if let Feed::Stream(from) = &mut self.feed {
            drain(&mut from.take(left))?;
        }
        self.at = self.at.checked_add(left).ok_or_else(damaged)?;
        Ok(())
    }

    fn expect(&mut self, size: u64) -> io::Result<()> {
        self.left = size.checked_next_multiple_of(BLOCK).ok_or_else(damaged)?;
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8]) -> io::Result<()> {
        match &mut self.feed {
            Feed::Bytes(bytes) => read_exact_at(bytes, buf, self.at, &self.meter)?,
            Feed::Stream(from) => from.read_exact(buf)?,
        }
        let read = buf.len() as u64;
        self.at = self.at.checked_add(read).ok_or_else(damaged)?;
        self.left = self.left.saturating_sub(read);
        Ok(())
    }

    /// The next block after a blank one. False at the end of the tar, where a
    /// last block that isn't whole is filled up with zeros.
    fn read_more(&mut self, block: &mut [u8; 512]) -> io::Result<bool> {
        let mut read = 0;
        while read < block.len() {
            let rest = &mut block[read..];
            let n = match &mut self.feed {
                Feed::Bytes(bytes) => Cursor::new(bytes, self.at, &self.meter).read(rest),
                Feed::Stream(from) => from.read(rest),
            };
            match n {
                Ok(0) => break,
                Ok(n) => {
                    read += n;
                    self.at = self.at.checked_add(n as u64).ok_or_else(damaged)?;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        block[read..].fill(0);
        Ok(read > 0)
    }

    /// Takes in a record that describes the next member, if it's not too big.
    fn record(&mut self, size: u64, most: u64) -> io::Result<Option<Vec<u8>>> {
        self.expect(size)?;
        if size > most {
            return Ok(None);
        }
        let mut record = vec![0; usize::try_from(size).map_err(|_| damaged())?];
        self.read(&mut record)?;
        Ok(Some(record))
    }

    fn name(&mut self, size: u64, damaged: &mut bool) -> io::Result<Option<Vec<u8>>> {
        let name = self.record(size, MAX_NAME)?.and_then(|mut name| {
            if name.last() == Some(&0) {
                name.pop();
            }
            is_name(&name).then_some(name)
        });
        *damaged |= name.is_none();
        Ok(name)
    }

    fn pax(&mut self, size: u64, described: &mut Described) -> io::Result<()> {
        let Some(records) = self.record(size, MAX_PAX)? else {
            described.damaged = true;
            return Ok(());
        };
        let mut rest = records.as_slice();
        while !rest.is_empty() {
            let Some((key, value, after)) = pax_record(rest) else {
                // Some programs fill up the last block with zeros. A block of
                // nothing else is one that was lost.
                let at = records.len() - rest.len();
                let fills_up = records.len() <= at.next_multiple_of(BLOCK as usize);
                described.damaged |= !fills_up || rest.iter().any(|byte| *byte != 0);
                break;
            };
            rest = after;
            let number = || std::str::from_utf8(value).ok()?.parse::<u64>().ok();
            let name = match key {
                b"path" => Some(&mut described.path),
                b"linkpath" => Some(&mut described.link),
                b"GNU.sparse.name" => Some(&mut described.sparse_path),
                _ => None,
            };
            if let Some(name) = name {
                if value.len() as u64 > MAX_NAME || !is_name(value) {
                    described.damaged = true;
                } else {
                    *name = Some(value.to_vec());
                }
            }
            match key {
                b"size" => described.size = Some(number().ok_or_else(damaged)?),
                b"mtime" => described.modified = whole_seconds(value),
                b"GNU.sparse.realsize" | b"GNU.sparse.size" => {
                    described.sparse_size = number();
                }
                _ => {}
            }
            described.sparse |= key.starts_with(b"GNU.sparse.");
        }
        Ok(())
    }
}

/// Whether these are only the blanks that a program leaves at the end of a
/// tar: the end mark, and then up to a whole record. A record is 10 KiB unless
/// someone asked for another size.
fn is_padding(blanks: u64, length: u64) -> bool {
    let fits = |record: u64| blanks * BLOCK < record + 2 * BLOCK;
    let larger = (15..=20).map(|power| 1 << power);
    fits(10 * 1024)
        || larger
            .into_iter()
            .any(|record| fits(record) && length.is_multiple_of(record))
}

/// One `length key=value` line, and what follows it.
fn pax_record(records: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let space = records.iter().take(12).position(|byte| *byte == b' ')?;
    let length: usize = std::str::from_utf8(&records[..space]).ok()?.parse().ok()?;
    let line = records.get(space + 1..length)?.strip_suffix(b"\n")?;
    let equals = line.iter().position(|byte| *byte == b'=')?;
    Some((&line[..equals], &line[equals + 1..], &records[length..]))
}

/// Where part of a name was lost, there are zeros now.
fn is_name(name: &[u8]) -> bool {
    !name.is_empty() && !name.contains(&0)
}

fn whole_seconds(value: &[u8]) -> Option<i64> {
    let value = std::str::from_utf8(value).ok()?;
    let (seconds, _) = value.split_once('.').unwrap_or((value, ""));
    seconds.parse().ok()
}

pub(crate) struct Contents<'t, 'a> {
    tar: &'t mut Tar<'a>,
    left: u64,
}

impl Read for Contents<'_, '_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Feed::Stream(from) = &mut self.tar.feed else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        let n = from.take(self.left).read(buf)?;
        self.left -= n as u64;
        self.tar.left = self.tar.left.saturating_sub(n as u64);
        self.tar.at = self.tar.at.saturating_add(n as u64);
        Ok(n)
    }
}
