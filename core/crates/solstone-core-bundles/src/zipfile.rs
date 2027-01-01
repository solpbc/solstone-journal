// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A zip's own list of what's in it, read one entry at a time.
//!
//! The `zip` crate keeps one entry when two have the same name, and holds the
//! whole list in memory. A bundle's list has to name every file, and a zip can
//! hold millions, so the structure is read here.
//!
//! A zip can also hold files that its own list doesn't name, after it was
//! damaged, added to or joined with another. So what the list does explain is
//! kept track of, and the rest is searched for the start of a file.

use std::collections::BTreeMap;
use std::io::{self, BufReader, Read};
use std::ops::Bound;
use std::rc::Rc;

use crate::entry::What;
use crate::locked::Lock;
use crate::meter::{Charged, Meter};
use crate::readat::{Bytes, Cursor, part, read_exact_at};

const END: u32 = 0x0605_4b50;
const END_64: u32 = 0x0606_4b50;
const END_64_LOCATOR: u32 = 0x0706_4b50;
const ENTRY: u32 = 0x0201_4b50;
const CONTENTS: u32 = 0x0403_4b50;
const SIGNED: u32 = 0x0505_4b50;

const END_LEN: usize = 22;
const FOUR_GIB: u64 = 1 << 32;
/// What the bits of a file's flags mean.
const LOCKED: u16 = 1;
const SIZES_FOLLOW: u16 = 1 << 3;
/// With a certificate, or with a cipher that only one program has.
const LOCKED_ANOTHER_WAY: u16 = 1 << 6;
/// So is the list of names, and a file's own header says nothing of it.
const LIST_LOCKED: u16 = 1 << 13;
/// Stands where the way it's packed would.
const AES: u16 = 99;
/// What's in front of each file's name, at least.
const HEADER_LEN: usize = 30;

pub(crate) struct Directory {
    bytes: Bytes,
    meter: Rc<Meter>,
    from: BufReader<Cursor>,
    /// Bytes there are for the directory, up to the end record.
    left: u64,
    /// Bytes of it still to come, by what the end record says.
    left_said: u64,
    /// The zip has something in it that its own list doesn't explain.
    hides: bool,
    /// Where the directory starts, and what comes before that.
    start: u64,
    explained: Explained,
    /// Other places that should have no files in them.
    others: Vec<(u64, u64)>,
    /// What was found where another entry could have been.
    after_last: u32,
    /// What to add to a position the zip gives, when something was put in front of it.
    shift: u64,
    /// Some programs write a zip over 4 GiB with positions that start again
    /// from zero. Entries are in order there, so each drop is one more 4 GiB.
    wraps: bool,
    turns: u64,
    last_position: u64,
    entries: u64,
    entries_said: u64,
    count_is_whole: bool,
}

pub(crate) struct Member {
    pub(crate) path: String,
    /// The name's own bytes, when `path` isn't just those.
    pub(crate) raw_path: Option<Vec<u8>>,
    pub(crate) what: What,
    pub(crate) lock: Option<Lock>,
    pub(crate) method: u16,
    /// None when the zip leaves it out.
    pub(crate) crc32: Option<u32>,
    pub(crate) stored: u64,
    pub(crate) size: u64,
    pub(crate) modified: Option<String>,
    header_at: u64,
    raw_name: Vec<u8>,
}

/// What a zip says about a file that's locked with AES.
struct Aes {
    /// Newer programs leave the CRC out, because it tells something about what's
    /// in the file.
    has_crc: bool,
    strength: u8,
    method: u16,
}

/// A member's contents.
pub(crate) struct Found {
    pub(crate) start: u64,
    /// The header in front of them gives the same sizes as the list, or none.
    pub(crate) as_listed: bool,
}

fn damaged() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    bytes
        .get(at..at + 2)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from(u16_at(bytes, at)) | (u32::from(u16_at(bytes, at + 2)) << 16)
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from(u32_at(bytes, at)) | (u64::from(u32_at(bytes, at + 4)) << 32)
}

/// Where the directory is, as the end record tells it.
struct End {
    /// Where the record itself is. The directory ends at or before it.
    at: u64,
    entries: u64,
    size: u64,
    position: u64,
    zip64: bool,
    /// What's behind it isn't its comment, or isn't all of it.
    odd_behind: bool,
    /// Its comment, and what's between the two end records of a big zip.
    others: Vec<(u64, u64)>,
}

impl End {
    /// The end record is last, followed only by a comment of up to 64 KiB.
    fn find(bytes: &Bytes, meter: &Rc<Meter>) -> io::Result<Self> {
        let tail = (END_LEN as u64 + u64::from(u16::MAX)).min(bytes.len());
        let start = bytes.len() - tail;
        let mut last = vec![0; usize::try_from(tail).map_err(|_| damaged())?];
        read_exact_at(bytes, &mut last, start, meter)?;
        let mut fallback = None;
        for at in (0..=last.len().checked_sub(END_LEN).ok_or_else(damaged)?).rev() {
            if u32_at(&last, at) != END {
                continue;
            }
            let after = last.len() - at - END_LEN;
            if usize::from(u16_at(&last, at + 20)) == after {
                fallback = Some(at);
                break;
            }
            // Something was added after the zip, or its comment was cut.
            fallback.get_or_insert(at);
        }
        let at = fallback.ok_or_else(damaged)?;
        let mut end = Self::read(bytes, &last[at..], start + at as u64, meter)?;
        let comment_at = at + END_LEN;
        let comment_end = comment_at + usize::from(u16_at(&last, at + 20));
        end.odd_behind = last.get(comment_end..).is_none_or(|behind| {
            let filled = |with: u8| behind.iter().all(|byte| *byte == with);
            let fits = is_filler(behind.len() as u64, bytes.len());
            behind.len() >= HEADER_LEN && !(fits && (filled(0) || filled(0x1a)))
        });
        end.others.push((start + comment_at as u64, bytes.len()));
        Ok(end)
    }

    fn read(bytes: &Bytes, record: &[u8], at: u64, meter: &Rc<Meter>) -> io::Result<Self> {
        if let Some(end) = Self::read_64(bytes, at, meter)? {
            return Ok(end);
        }
        // Another disk's number means this is the last part of a split zip.
        if u16_at(record, 4) != 0 || u16_at(record, 6) != 0 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        Ok(Self {
            at,
            entries: u64::from(u16_at(record, 10)),
            size: u64::from(u32_at(record, 12)),
            position: u64::from(u32_at(record, 16)),
            zip64: false,
            odd_behind: false,
            others: Vec::new(),
        })
    }

    fn read_64(bytes: &Bytes, end: u64, meter: &Rc<Meter>) -> io::Result<Option<Self>> {
        const LOCATOR_LEN: u64 = 20;
        const RECORD_LEN: u64 = 56;
        let Some(locator_at) = end.checked_sub(LOCATOR_LEN) else {
            return Ok(None);
        };
        let mut locator = [0; LOCATOR_LEN as usize];
        read_exact_at(bytes, &mut locator, locator_at, meter)?;
        if u32_at(&locator, 0) != END_64_LOCATOR {
            return Ok(None);
        }
        if u32_at(&locator, 4) != 0 || u32_at(&locator, 16) > 1 {
            return Err(io::ErrorKind::Unsupported.into());
        }
        // Right before the locator is where it is when something was put in
        // front of the zip and the position it gives is off.
        let places = [
            Some(u64_at(&locator, 8)),
            locator_at.checked_sub(RECORD_LEN),
        ];
        for at in places.into_iter().flatten() {
            let mut record = [0; RECORD_LEN as usize];
            if at
                .checked_add(RECORD_LEN)
                .is_none_or(|end| end > locator_at)
            {
                continue;
            }
            read_exact_at(bytes, &mut record, at, meter)?;
            if u32_at(&record, 0) == END_64 {
                return Ok(Some(Self {
                    at,
                    entries: u64_at(&record, 32),
                    size: u64_at(&record, 40),
                    position: u64_at(&record, 48),
                    zip64: true,
                    odd_behind: false,
                    others: vec![(at + RECORD_LEN, locator_at)],
                }));
            }
        }
        Err(damaged())
    }
}

/// Whether the first file in it is locked in a way that nothing here opens.
/// That's all there is to tell it by when its list of names is locked too.
pub(crate) fn starts_closed(bytes: &Bytes, meter: &Rc<Meter>) -> io::Result<bool> {
    let mut header = [0; 8];
    if bytes.len() < header.len() as u64 {
        return Ok(false);
    }
    read_exact_at(bytes, &mut header, 0, meter)?;
    let flags = u16_at(&header, 6);
    let is_closed = flags & (LOCKED_ANOTHER_WAY | LIST_LOCKED) != 0;
    Ok(u32_at(&header, 0) == CONTENTS && flags & LOCKED != 0 && is_closed)
}

impl Directory {
    pub(crate) fn open(bytes: &Bytes, meter: &Rc<Meter>) -> io::Result<Self> {
        let end = End::find(bytes, meter)?;
        let starts_at = |at: u64| -> io::Result<bool> {
            if end.size == 0 {
                return Ok(at <= end.at);
            }
            if at.checked_add(end.size).is_none_or(|last| last > end.at) {
                return Ok(false);
            }
            let mut signature = [0; 4];
            read_exact_at(bytes, &mut signature, at, meter)?;
            Ok(u32_at(&signature, 0) == ENTRY)
        };
        // Whether the first entry there leads to a file.
        let leads = |at: u64| -> io::Result<bool> {
            let mut entry = [0; 46];
            if at + entry.len() as u64 > end.at {
                return Ok(false);
            }
            read_exact_at(bytes, &mut entry, at, meter)?;
            let shift = (at - end.position) % FOUR_GIB;
            let header_at = u64::from(u32_at(&entry, 42)) + shift;
            let mut signature = [0; 4];
            if header_at + 4 > bytes.len() {
                return Ok(false);
            }
            read_exact_at(bytes, &mut signature, header_at, meter)?;
            Ok(u32_at(&signature, 0) == CONTENTS)
        };
        // Right before the end record is where it is when something was put in
        // front of the zip. If that was another zip, the position can lead to
        // that one's directory.
        let before_end = end.at.checked_sub(end.size).ok_or_else(damaged)?;
        let mut places = Vec::new();
        for at in [before_end, end.position] {
            if at >= end.position && starts_at(at)? {
                places.push(at);
            }
        }
        let mut start = *places.first().ok_or_else(damaged)?;
        for at in places {
            if leads(at)? {
                start = at;
                break;
            }
        }
        let shift = start - end.position;
        let wraps = !end.zip64 && shift > 0 && shift.is_multiple_of(FOUR_GIB);
        Ok(Self {
            bytes: Rc::clone(bytes),
            meter: Rc::clone(meter),
            from: BufReader::with_capacity(64 * 1024, Cursor::new(bytes, start, meter)),
            left: end.at - start,
            left_said: end.size,
            hides: end.odd_behind || (end.size == 0 && end.at > 0),
            start,
            explained: Explained::default(),
            others: end.others,
            after_last: 0,
            shift: if wraps { 0 } else { shift },
            wraps,
            turns: 0,
            last_position: 0,
            entries: 0,
            entries_said: end.entries,
            count_is_whole: end.zip64,
        })
    }

    /// The next entry, or None at the end of the directory.
    pub(crate) fn next(&mut self) -> io::Result<Option<Member>> {
        const FIXED: usize = 46;
        let mut fixed = [0; FIXED];
        let (signature, rest) = fixed.split_at_mut(4);
        if self.left > 0 {
            self.take(signature)?;
        }
        // An entry past where the directory should end is still a file.
        if u32_at(signature, 0) != ENTRY {
            self.after_last = u32_at(signature, 0);
            return Ok(None);
        }
        self.take(rest)?;
        let mut name = vec![0; usize::from(u16_at(&fixed, 28))];
        let mut extra = vec![0; usize::from(u16_at(&fixed, 30))];
        let mut comment = vec![0; usize::from(u16_at(&fixed, 32))];
        self.take(&mut name)?;
        self.take(&mut extra)?;
        self.take(&mut comment)?;
        let read = (FIXED + name.len() + extra.len() + comment.len()) as u64;
        self.hides |= read > self.left_said || holds_file(&extra) || holds_file(&comment);
        self.left_said = self.left_said.saturating_sub(read);
        self.entries += 1;
        Ok(Some(self.member(&fixed, name, &extra)))
    }

    /// Whether the list explains the whole zip, asked at its end. The end
    /// record alone can't say so: its count starts again from zero after
    /// 65,535 in most zips, and it knows nothing of what was put in front of
    /// it, behind it or between its files.
    pub(crate) fn is_whole(&mut self) -> io::Result<bool> {
        let counted = if self.count_is_whole {
            self.entries
        } else {
            self.entries % (1 << 16)
        };
        if self.hides || self.explained.too_many || counted != self.entries_said {
            return Ok(false);
        }
        // A directory can be signed. Nothing else belongs before its end.
        let mut length = [0; 2];
        if self.after_last == SIGNED {
            self.take(&mut length)?;
        } else if self.after_last != 0 {
            return Ok(false);
        }
        if self.left != u64::from(u16_at(&length, 0)) {
            return Ok(false);
        }
        let mut others = std::mem::take(&mut self.others);
        others.extend(self.explained.gaps(self.start));
        for (from, to) in others {
            if self.has_files(from, to)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether a file starts somewhere in there. Many entries can ask about the
    /// same stretch, so it's charged for each time.
    pub(crate) fn has_files(&self, from: u64, to: u64) -> io::Result<bool> {
        let length = to.saturating_sub(from);
        if length < HEADER_LEN as u64 {
            return Ok(false);
        }
        let from = Cursor::new(&part(&self.bytes, from, length), 0, &self.meter);
        let mut from = Charged::new(from, &self.meter);
        let size = usize::try_from(length).map_or(64 * 1024, |length| length.min(64 * 1024));
        let (mut buf, mut kept) = (vec![0; size], 0);
        loop {
            let read = match from.read(&mut buf[kept..]) {
                Ok(0) => return Ok(false),
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            let filled = kept + read;
            if holds_file(&buf[..filled]) {
                return Ok(true);
            }
            kept = filled.min(HEADER_LEN - 1);
            buf.copy_within(filled - kept..filled, 0);
        }
    }

    /// Where a member's contents start, which only the header in front of them
    /// tells. Without that header, what the list says about it explains nothing.
    pub(crate) fn contents_of(&mut self, member: &Member) -> io::Result<Found> {
        let mut header = vec![0; HEADER_LEN + member.raw_name.len()];
        let from = Cursor::new(&self.bytes, member.header_at, &self.meter);
        let filled = read_up_to(Charged::new(from, &self.meter), &mut header)?;
        header.truncate(filled);
        if header.len() < HEADER_LEN || u32_at(&header, 0) != CONTENTS {
            return Err(damaged());
        }
        let (name, extra) = (u16_at(&header, 26), u16_at(&header, 28));
        let extra_at = member.header_at + HEADER_LEN as u64 + u64::from(name);
        let start = extra_at + u64::from(extra);
        // A file under another name isn't the one that was listed.
        let slash = |byte: &u8| if *byte == b'\\' { b'/' } else { *byte };
        let same = header[HEADER_LEN..].iter().map(slash);
        let same = usize::from(name) == member.raw_name.len()
            && same.eq(member.raw_name.iter().map(slash));
        self.hides |= !same || self.has_files(extra_at, start)?;
        let end = start.saturating_add(member.stored);
        self.explained.add(member.header_at, end);
        // The sizes can come after the contents instead, or in a zip64 field.
        let sizes_follow = u16_at(&header, 6) & SIZES_FOLLOW != 0;
        let agrees = |at: usize, listed: u64| {
            let said = u64::from(u32_at(&header, at));
            said == 0 || said == u64::from(u32::MAX) || said == listed % FOUR_GIB
        };
        let as_listed = sizes_follow || (agrees(18, member.stored) && agrees(22, member.size));
        Ok(Found { start, as_listed })
    }

    fn take(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.left = self
            .left
            .checked_sub(buf.len() as u64)
            .ok_or_else(damaged)?;
        self.from.read_exact(buf)
    }

    fn member(&mut self, fixed: &[u8], raw: Vec<u8>, extra: &[u8]) -> Member {
        let made_on = fixed[5];
        let flags = u16_at(fixed, 8);
        let mut stored = u64::from(u32_at(fixed, 20));
        let mut size = u64::from(u32_at(fixed, 24));
        let mut position = u64::from(u32_at(fixed, 42));
        let mut modified = dos_time(u16_at(fixed, 14), u16_at(fixed, 12));
        let (mut unicode, mut aes) = (None, None);
        for (id, field) in Fields(extra) {
            match id {
                // Zip64: whichever of these didn't fit above, in this order.
                0x0001 => {
                    let mut at = 0;
                    for value in [&mut size, &mut stored, &mut position] {
                        if *value == u64::from(u32::MAX) {
                            // Without it, what comes out won't fit what was said.
                            if field.len() >= at + 8 {
                                *value = u64_at(field, at);
                            }
                            at += 8;
                        }
                    }
                }
                // How it's locked, and how it was packed before that.
                0x9901 if field.len() >= 7 && field[2..4] == *b"AE" => {
                    aes = Some(Aes {
                        has_crc: u16_at(field, 0) != 2,
                        strength: field[4],
                        method: u16_at(field, 5),
                    });
                }
                // Seconds since 1970, in UTC.
                0x5455 if field.len() >= 5 && field[0] & 1 == 1 => {
                    let seconds = i64::from(u32_at(field, 1).cast_signed());
                    if let Ok(at) = jiff::Timestamp::from_second(seconds) {
                        modified = Some(at.to_string());
                    }
                }
                // The name in UTF-8, if it still belongs to the name above.
                0x7075 if field.len() > 5 && u32_at(field, 1) == crc32fast::hash(&raw) => {
                    unicode = std::str::from_utf8(&field[5..]).ok().map(str::to_owned);
                }
                _ => {}
            }
        }
        if self.wraps {
            if position < self.last_position {
                self.turns += FOUR_GIB;
            }
            self.last_position = position;
            position = position.saturating_add(self.turns);
        }

        let plain = std::str::from_utf8(&raw).ok().map(str::to_owned);
        let raw_path = plain.is_none().then(|| raw.clone());
        let mut path = unicode.or(plain).unwrap_or_else(|| cp437(&raw));
        const DOS: u8 = 0;
        if made_on == DOS && !path.contains('/') {
            path = path.replace('\\', "/");
        }
        const UNIX: u8 = 3;
        const MAC: u8 = 19;
        let mode = u32_at(fixed, 38) >> 16;
        let is_link = matches!(made_on, UNIX | MAC) && mode & 0o170_000 == 0o120_000;
        let crc32 = u32_at(fixed, 16);
        let mut method = u16_at(fixed, 10);
        let lock = (flags & LOCKED != 0).then(|| match &aes {
            _ if flags & LOCKED_ANOTHER_WAY != 0 => Lock::Other,
            Some(aes) if method == AES => {
                method = aes.method;
                Lock::aes(aes.strength)
            }
            _ if method == AES => Lock::Other,
            // A program that writes as it goes doesn't know the CRC yet, so it
            // uses the time.
            _ if flags & SIZES_FOLLOW != 0 => Lock::Old {
                ends: [fixed[13], fixed[19]],
            },
            _ => Lock::Old {
                ends: [fixed[19]; 2],
            },
        });
        let is_aes = matches!(lock, Some(Lock::Aes { .. }));
        let has_crc = !is_aes || aes.is_none_or(|aes| aes.has_crc);
        // Some programs compress the nothing that's in a folder, or lock it.
        let is_empty = stored == 0 || (method == 8 && stored == 2) || lock.is_some();
        let what = if path.ends_with('/') && size == 0 && crc32 == 0 && is_empty {
            What::Folder
        } else if is_link {
            What::Link
        } else {
            What::File
        };
        Member {
            path,
            raw_path,
            what,
            lock,
            method,
            crc32: has_crc.then_some(crc32),
            stored,
            size,
            modified,
            header_at: position.saturating_add(self.shift),
            raw_name: raw,
        }
    }
}

/// Fills as much of `buf` as there is.
fn read_up_to(mut from: impl Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match from.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

/// Whether the start of a file is somewhere in there.
fn holds_file(bytes: &[u8]) -> bool {
    const NEWEST_VERSION: u8 = 63;
    bytes.windows(HEADER_LEN).any(|header| {
        header[0] == b'P'
            && u32_at(header, 0) == CONTENTS
            && header[4] <= NEWEST_VERSION
            && u16_at(header, 26) > 0
    })
}

/// The stretches of a zip that its list explains. Two of them are one when
/// what's between them is too short to be a file. After most files there's
/// nothing at all, or a few bytes that repeat their sizes.
#[derive(Default)]
struct Explained {
    pieces: BTreeMap<u64, u64>,
    /// They're so scattered that keeping track of them takes too much memory.
    too_many: bool,
}

impl Explained {
    const MOST: usize = 1 << 20;

    fn add(&mut self, mut start: u64, mut end: u64) {
        let touch = |end: u64, next: u64| next < end.saturating_add(HEADER_LEN as u64);
        if self.too_many {
            return;
        }
        if let Some((&before, &its_end)) = self.pieces.range(..=start).next_back()
            && touch(its_end, start)
        {
            start = before;
            end = end.max(its_end);
        }
        let after = |start| (Bound::Excluded(start), Bound::Unbounded);
        while let Some((&next, &its_end)) = self.pieces.range(after(start)).next()
            && touch(end, next)
        {
            end = end.max(its_end);
            self.pieces.remove(&next);
        }
        self.pieces.insert(start, end);
        if self.pieces.len() > Self::MOST {
            self.too_many = true;
            self.pieces.clear();
        }
    }

    /// What's left up to `end`.
    fn gaps(&self, end: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        let mut at = 0;
        let ends = self.pieces.iter().map(|(start, end)| (*start, *end));
        ends.chain([(end, end)]).map(move |(start, next)| {
            let gap = (at, start.min(end));
            at = next;
            gap
        })
    }
}

/// Tapes, floppies and old programs that sent files filled up their last
/// block. A stretch that doesn't fit any block was something else once.
pub(crate) fn is_filler(length: u64, whole: u64) -> bool {
    const TAPE: u64 = 10 * 1024;
    let mut blocks = (7..=20).map(|power| 1 << power).chain([TAPE]);
    blocks.any(|block| length < block && whole.is_multiple_of(block))
}

/// The extra fields of an entry: a number, a length and that many bytes each.
struct Fields<'a>(&'a [u8]);

impl<'a> Iterator for Fields<'a> {
    type Item = (u16, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let length = usize::from(u16_at(self.0, 2));
        let field = self.0.get(4..4 + length)?;
        let id = u16_at(self.0, 0);
        self.0 = &self.0[4 + length..];
        Some((id, field))
    }
}

/// A DOS date and time: local time, with no word on which zone.
fn dos_time(date: u16, time: u16) -> Option<String> {
    let bits = |from: u16, shift: u16, mask: u16| i8::try_from((from >> shift) & mask).ok();
    let year = 1980 + i16::try_from(date >> 9).ok()?;
    let at = jiff::civil::DateTime::new(
        year,
        bits(date, 5, 15)?,
        bits(date, 0, 31)?,
        bits(time, 11, 31)?,
        bits(time, 5, 63)?,
        bits(time, 0, 31)?.checked_mul(2)?,
        0,
    );
    Some(at.ok()?.to_string())
}

const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»\
    ░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀\
    αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// The same the other way round. None when it has others in it.
pub(crate) fn to_cp437(text: &str) -> Option<Vec<u8>> {
    let byte = |letter: char| {
        let high = || HIGH.chars().position(|high| high == letter);
        let high = || u8::try_from(high()? + 128).ok();
        u8::try_from(letter).ok().filter(u8::is_ascii).or_else(high)
    };
    text.chars().map(byte).collect()
}

/// The letters of the first PCs, which a zip name is in when nothing says otherwise.
fn cp437(name: &[u8]) -> String {
    let high: Vec<char> = HIGH.chars().collect();
    name.iter()
        .map(|byte| match byte.checked_sub(128) {
            None => char::from(*byte),
            Some(at) => high.get(usize::from(at)).copied().unwrap_or('\u{fffd}'),
        })
        .collect()
}

/// The target of a link is its contents, and longer than this isn't one.
pub(crate) const MAX_LINK: u64 = crate::limits::MAX_NAME;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::limits::Limits;
    use crate::readat::ReadAt;

    /// A huge file that's zeros except where something was put.
    struct Huge {
        len: u64,
        pieces: Vec<(u64, Vec<u8>)>,
    }

    impl ReadAt for Huge {
        fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
            let n = (self.len - offset).min(buf.len() as u64) as usize;
            for (at, byte) in (offset..).zip(&mut buf[..n]) {
                let mut pieces = self.pieces.iter();
                *byte = pieces
                    .find_map(|(start, piece)| {
                        piece.get(usize::try_from(at.checked_sub(*start)?).ok()?)
                    })
                    .copied()
                    .unwrap_or(0);
            }
            Ok(n)
        }

        fn len(&self) -> u64 {
            self.len
        }
    }

    #[test]
    fn stretches_that_touch_are_one() {
        let gaps = |pieces: &[(u64, u64)]| {
            let mut explained = Explained::default();
            for (start, end) in pieces {
                explained.add(*start, *end);
            }
            let gaps: Vec<_> = explained.gaps(1000).collect();
            (explained.pieces.len(), gaps)
        };
        // Sizes that are repeated after a file take up to 24 bytes.
        assert_eq!(
            gaps(&[(0, 100), (124, 1000)]),
            (1, vec![(0, 0), (1000, 1000)])
        );
        assert_eq!(
            gaps(&[(124, 1000), (0, 100)]),
            (1, vec![(0, 0), (1000, 1000)])
        );
        // From 30 bytes on, there's room for a file.
        let apart = (2, vec![(0, 0), (100, 130), (1000, 1000)]);
        assert_eq!(gaps(&[(0, 100), (130, 1000)]), apart);
        // One inside another doesn't make it shorter, whichever comes first.
        let one = (1, vec![(0, 0), (900, 1000)]);
        assert_eq!(gaps(&[(0, 900), (10, 20)]), one);
        assert_eq!(gaps(&[(10, 20), (0, 900)]), one);
        assert_eq!(gaps(&[(300, 310), (600, 610), (0, 900)]), one);
        assert_eq!(gaps(&[]), (0, vec![(0, 1000)]));
    }

    #[test]
    fn stretches_that_are_too_scattered() {
        let mut explained = Explained::default();
        for n in 0..Explained::MOST as u64 {
            explained.add(n * 100, n * 100 + 10);
        }
        assert!(!explained.too_many);
        explained.add(u64::MAX - 10, u64::MAX);
        assert!(explained.too_many && explained.pieces.is_empty());
        explained.add(0, 10);
        assert!(explained.pieces.is_empty());
    }

    /// A zip over 4 GiB written without zip64: every position, and the
    /// directory's own, starts again from zero.
    #[test]
    fn positions_that_start_again_from_zero() {
        let places = [0, 3 << 30, (5u64 << 30) + 7, (9u64 << 30) + 1];
        let mut pieces = Vec::new();
        let mut directory = Vec::new();
        for (index, at) in places.into_iter().enumerate() {
            let mut header = CONTENTS.to_le_bytes().to_vec();
            header.resize(26, 0);
            header.extend([1, 0, 0, 0, b'0' + index as u8]);
            pieces.push((at, header));
            let mut entry = vec![0; 46];
            entry[..4].copy_from_slice(&ENTRY.to_le_bytes());
            entry[28] = 1;
            entry[42..].copy_from_slice(&(at as u32).to_le_bytes());
            entry.push(b'0' + index as u8);
            directory.extend(entry);
        }
        let start = (9u64 << 30) + 4096;
        let mut end = END.to_le_bytes().to_vec();
        end.resize(10, 0);
        end.extend([4, 0]);
        end.extend((directory.len() as u32).to_le_bytes());
        end.extend((start as u32).to_le_bytes());
        end.extend([0; 2]);
        let end_at = start + directory.len() as u64;
        let len = end_at + end.len() as u64;
        pieces.push((start, directory));
        pieces.push((end_at, end));
        let bytes: Bytes = Rc::new(Huge { len, pieces });
        let meter = Meter::new(&Limits::with_scratch(0), Arc::default());

        let mut directory = Directory::open(&bytes, &meter).unwrap();
        for (index, at) in places.into_iter().enumerate() {
            let member = directory.next().unwrap().unwrap();
            assert_eq!(member.path, index.to_string());
            assert_eq!(directory.contents_of(&member).unwrap().start, at + 31);
        }
        assert!(directory.next().unwrap().is_none());
    }
}
