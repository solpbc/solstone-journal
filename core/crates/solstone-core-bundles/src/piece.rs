// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's inside a piece: an ordinary tar, so that any program that reads tars
//! gets the files out.

use std::io::{self, Read, Write};

const BLOCK: usize = 512;
/// More than this fits nowhere but in a record of its own.
const NAME: usize = 100;
/// The longest record that's read back. Ours hold a path, a link and a date.
const RECORD: u64 = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Type {
    File,
    Folder,
    Link,
}

/// Seconds since 1970, and what's over in billionths.
pub(crate) type Moment = (i64, u32);

/// One thing in a piece. Its names are bytes, because not every one is text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Member {
    pub(crate) path: Vec<u8>,
    pub(crate) is: Type,
    pub(crate) size: u64,
    pub(crate) mode: u32,
    pub(crate) modified: Moment,
    /// Where a link leads.
    pub(crate) link: Vec<u8>,
}

impl Member {
    /// Its header, with what doesn't fit in one ahead of it.
    fn header(&self) -> io::Result<Vec<u8>> {
        let mut path = self.path.clone();
        if self.is == Type::Folder {
            path.push(b'/');
        }
        let mut records = Vec::new();
        if path.len() > NAME {
            record(&mut records, "path", &path);
        }
        if self.link.len() > NAME {
            record(&mut records, "linkpath", &self.link);
        }
        let (seconds, billionths) = self.modified;
        if seconds < 0 || billionths > 0 {
            // Counted back from the second after it, when it's before 1970.
            let date = match (seconds, billionths) {
                (seconds, 0) => format!("{seconds}"),
                (0.., over) => format!("{seconds}.{over:09}"),
                (-1, over) => format!("-0.{:09}", 1_000_000_000 - over),
                (seconds, over) => format!("{}.{:09}", seconds + 1, 1_000_000_000 - over),
            };
            record(&mut records, "mtime", date.as_bytes());
        }
        let mut header = Vec::new();
        if !records.is_empty() {
            let size = records.len() as u64;
            header.extend(block(b"more", b'x', size, 0o600, 0, b"")?);
            header.extend(&records);
            header.resize(header.len().next_multiple_of(BLOCK), 0);
        }
        let kind = match self.is {
            Type::File => b'0',
            Type::Folder => b'5',
            Type::Link => b'2',
        };
        let seconds = seconds.max(0).unsigned_abs();
        let (size, mode) = (self.size, self.mode & 0o7777);
        header.extend(block(&path, kind, size, mode, seconds, &self.link)?);
        Ok(header)
    }

    /// The space it takes in a piece.
    pub(crate) fn takes(&self) -> io::Result<u64> {
        Ok(self.header()?.len() as u64 + filled(self.size))
    }
}

/// With its last block filled up.
pub(crate) fn filled(size: u64) -> u64 {
    size.next_multiple_of(BLOCK as u64)
}

/// `length key=value`, where the length counts itself.
fn record(records: &mut Vec<u8>, key: &str, value: &[u8]) {
    let rest = key.len() + value.len() + 3;
    let mut length = rest + 1;
    while rest + length.to_string().len() > length {
        length += 1;
    }
    records.extend(format!("{length} {key}=").as_bytes());
    records.extend(value);
    records.push(b'\n');
}

fn block(
    path: &[u8],
    kind: u8,
    size: u64,
    mode: u32,
    seconds: u64,
    link: &[u8],
) -> io::Result<[u8; BLOCK]> {
    let mut header = tar::Header::new_ustar();
    let raw = header.as_ustar_mut().ok_or(io::ErrorKind::Other)?;
    let path = &path[..path.len().min(NAME)];
    let link = &link[..link.len().min(NAME)];
    raw.name[..path.len()].copy_from_slice(path);
    raw.linkname[..link.len()].copy_from_slice(link);
    raw.typeflag = [kind];
    header.set_size(size);
    header.set_mode(mode);
    header.set_mtime(seconds);
    header.set_uid(0);
    header.set_gid(0);
    header.set_cksum();
    Ok(*header.as_bytes())
}

/// Writes one member after another.
pub(crate) struct Writer<W> {
    to: W,
    at: u64,
}

impl<W: Write> Writer<W> {
    pub(crate) fn new(to: W) -> Self {
        Self { to, at: 0 }
    }

    /// How much is in it.
    pub(crate) fn len(&self) -> u64 {
        self.at
    }

    /// Gives the place of its first byte. All of its contents have to follow.
    pub(crate) fn begin(&mut self, member: &Member) -> io::Result<u64> {
        self.write_all(&member.header()?)?;
        Ok(self.at)
    }

    /// Fills up the last block of a member of this size.
    pub(crate) fn end(&mut self, size: u64) -> io::Result<()> {
        let left = filled(size) - size;
        self.write_all(&[0; BLOCK][..left as usize])
    }

    pub(crate) fn finish(mut self) -> io::Result<W> {
        self.write_all(&[0; 2 * BLOCK])?;
        Ok(self.to)
    }
}

impl<W: Write> Write for Writer<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.to.write(bytes)?;
        self.at += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.to.flush()
    }
}

/// Reads what [`Writer`] writes, and calls everything else damaged. What it's
/// given can have been made by anyone.
pub(crate) struct Reader<R> {
    from: R,
    at: u64,
    /// What's left of the last member's contents, and of its last block.
    left: u64,
    fill: u64,
}

fn damaged() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

impl<R: Read> Reader<R> {
    pub(crate) fn new(from: R) -> Self {
        let (at, left, fill) = (0, 0, 0);
        Self {
            from,
            at,
            left,
            fill,
        }
    }

    /// The place of the last member's next byte.
    pub(crate) fn at(&self) -> u64 {
        self.at
    }

    /// The next one, past whatever wasn't read of the last. None at the end,
    /// which is only the end when nothing follows it.
    pub(crate) fn next(&mut self) -> io::Result<Option<Member>> {
        io::copy(&mut *self, &mut io::sink())?;
        if self.left > 0 {
            return Err(damaged());
        }
        let fill = std::mem::take(&mut self.fill);
        self.take(&mut [0; BLOCK][..fill as usize])?;
        let mut block = [0; BLOCK];
        self.take(&mut block)?;
        if block == [0; BLOCK] {
            self.take(&mut block)?;
            let after = self.from.read(&mut [0])?;
            return match block == [0; BLOCK] && after == 0 {
                true => Ok(None),
                false => Err(damaged()),
            };
        }
        let mut header = header(&block)?;
        let mut records = Vec::new();
        if header.as_ustar().is_some_and(|raw| raw.typeflag == *b"x") {
            let size = header.entry_size()?;
            if size > RECORD {
                return Err(damaged());
            }
            records.resize(filled(size) as usize, 0);
            self.take(&mut records)?;
            records.truncate(size as usize);
            self.take(&mut block)?;
            header = self::header(&block)?;
        }
        let raw = header.as_ustar().ok_or_else(damaged)?;
        let mut member = Member {
            path: until_zero(&raw.name),
            is: match raw.typeflag {
                [b'0'] => Type::File,
                [b'5'] => Type::Folder,
                [b'2'] => Type::Link,
                _ => return Err(damaged()),
            },
            size: header.entry_size()?,
            mode: header.mode()?,
            modified: (i64::try_from(header.mtime()?).map_err(|_| damaged())?, 0),
            link: until_zero(&raw.linkname),
        };
        let mut rest = &records[..];
        while !rest.is_empty() {
            let (key, value, after) = split(rest).ok_or_else(damaged)?;
            rest = after;
            match key {
                b"path" => member.path = value.to_vec(),
                b"linkpath" => member.link = value.to_vec(),
                b"mtime" => member.modified = moment(value).ok_or_else(damaged)?,
                _ => return Err(damaged()),
            }
        }
        if member.is == Type::Folder && member.path.pop() != Some(b'/')
            || member.is != Type::File && member.size > 0
        {
            return Err(damaged());
        }
        self.left = member.size;
        self.fill = filled(member.size) - member.size;
        Ok(Some(member))
    }

    fn take(&mut self, bytes: &mut [u8]) -> io::Result<()> {
        self.from.read_exact(bytes)?;
        self.at += bytes.len() as u64;
        Ok(())
    }
}

/// The contents of the last member.
impl<R: Read> Read for Reader<R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let most = usize::try_from(self.left).unwrap_or(usize::MAX);
        let most = most.min(bytes.len());
        if most == 0 {
            // Asked for nothing, a sealed stream can drop all that it has ready.
            return Ok(0);
        }
        let n = self.from.read(&mut bytes[..most])?;
        self.left -= n as u64;
        self.at += n as u64;
        Ok(n)
    }
}

fn header(block: &[u8; BLOCK]) -> io::Result<tar::Header> {
    let header = tar::Header::from_byte_slice(block);
    let mut again = header.clone();
    again.set_cksum();
    // Ours are written one way only.
    match again.as_bytes() == block && header.as_ustar().is_some() {
        true => Ok(header.clone()),
        false => Err(damaged()),
    }
}

fn until_zero(bytes: &[u8]) -> Vec<u8> {
    let end = bytes.iter().position(|byte| *byte == 0);
    bytes[..end.unwrap_or(bytes.len())].to_vec()
}

fn split(records: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let space = records.iter().take(8).position(|byte| *byte == b' ')?;
    let length: usize = std::str::from_utf8(&records[..space]).ok()?.parse().ok()?;
    let line = records.get(space + 1..length)?.strip_suffix(b"\n")?;
    let equals = line.iter().position(|byte| *byte == b'=')?;
    Some((&line[..equals], &line[equals + 1..], &records[length..]))
}

fn moment(date: &[u8]) -> Option<Moment> {
    let date = std::str::from_utf8(date).ok()?;
    let (whole, over) = date.split_once('.').unwrap_or((date, "0"));
    let seconds: i64 = whole.parse().ok()?;
    let digits = over.len();
    if digits > 9 || !over.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let over = over.parse::<u32>().ok()? * 10_u32.pow(9 - digits as u32);
    match over {
        0 => Some((seconds, 0)),
        _ if whole.starts_with('-') => Some((seconds.checked_sub(1)?, 1_000_000_000 - over)),
        _ => Some((seconds, over)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(path: &str, is: Type, size: u64) -> Member {
        Member {
            path: path.into(),
            is,
            size,
            mode: 0o644,
            modified: (1_562_243_696, 0),
            link: Vec::new(),
        }
    }

    fn many() -> Vec<(Member, Vec<u8>)> {
        let long = "n".repeat(300);
        let mut all = vec![
            (member("a.txt", Type::File, 1), b"a".to_vec()),
            (member("empty", Type::File, 0), Vec::new()),
            (member(&long, Type::File, 512), vec![7; 512]),
            (member("folder", Type::Folder, 0), Vec::new()),
            (member(&"f".repeat(100), Type::Folder, 0), Vec::new()),
            (member("link", Type::Link, 0), Vec::new()),
            (member("long link", Type::Link, 0), Vec::new()),
            (member("raw", Type::File, 1025), vec![9; 1025]),
        ];
        all[5].0.link = b"../a.txt".to_vec();
        all[6].0.link = long.into();
        all[7].0.path = vec![b'x', 0xff, 0xfe];
        for (at, modified) in [(0, 5), (-1, 0), (-1, 999_999_999), (-7, 250_000_000)]
            .into_iter()
            .enumerate()
        {
            all[at].0.modified = modified;
        }
        for length in 80..120 {
            let path = "é".repeat(length / 2);
            all.push((member(&path, Type::File, 0), Vec::new()));
        }
        all
    }

    fn written(members: &[(Member, Vec<u8>)]) -> Vec<u8> {
        let mut tar = Writer::new(Vec::new());
        for (member, contents) in members {
            let before = tar.len();
            let at = tar.begin(member).unwrap();
            tar.write_all(contents).unwrap();
            tar.end(member.size).unwrap();
            assert_eq!(at, tar.len() - filled(member.size));
            assert_eq!(member.takes().unwrap(), tar.len() - before);
        }
        tar.finish().unwrap()
    }

    fn read(tar: &[u8]) -> io::Result<Vec<(Member, Vec<u8>)>> {
        let (mut reader, mut members) = (Reader::new(tar), Vec::new());
        while let Some(member) = reader.next()? {
            let (at, mut contents) = (reader.at() as usize, Vec::new());
            reader.read_to_end(&mut contents)?;
            assert_eq!(contents, tar[at..at + contents.len()]);
            members.push((member, contents));
        }
        Ok(members)
    }

    #[test]
    fn everything_comes_back() {
        let all = many();
        assert_eq!(read(&written(&all)).unwrap(), all);
        assert!(read(&written(&[])).unwrap().is_empty());
    }

    /// The other reader in this crate was written for tars from anywhere.
    #[test]
    fn a_length_counts_itself() {
        for length in [1, 86, 87, 88, 89, 985, 986, 987, 988, 9_984, 9_985] {
            let mut records = Vec::new();
            record(&mut records, "path", &vec![b'n'; length]);
            let (key, value, rest) = split(&records).unwrap();
            assert_eq!((key, value.len(), rest), (&b"path"[..], length, &b""[..]));
            let said = records.iter().position(|byte| *byte == b' ').unwrap();
            let said = std::str::from_utf8(&records[..said]).unwrap();
            assert_eq!(said.parse(), Ok(records.len()));
        }
    }

    #[test]
    fn whatever_is_wrong_with_it_ends_in_an_error() {
        let all = many();
        let tar = written(&all[..7]);
        for length in (0..tar.len()).step_by(37) {
            assert!(read(&tar[..length]).is_err(), "{length}");
        }
        assert!(read(&[&tar[..], b"more"].concat()).is_err());
        for at in 0..tar.len() {
            let mut damaged = tar.clone();
            damaged[at] ^= 1;
            // A file's own contents are for its hash to tell.
            let Ok(members) = read(&damaged) else {
                continue;
            };
            let (was, is): (Vec<_>, Vec<_>) = all.iter().zip(&members).unzip();
            let same = was.iter().zip(&is).all(|(was, is)| was.0 == is.0);
            assert!(!same || was != is || tar[at] == 0, "{at}");
        }
    }

    #[test]
    fn a_record_of_any_length_isnt_kept() {
        let mut tar = block(b"more", b'x', 1 << 33, 0o600, 0, b"")
            .unwrap()
            .to_vec();
        tar.resize(1 << 21, b'1');
        assert!(read(&tar).is_err());
    }
}
