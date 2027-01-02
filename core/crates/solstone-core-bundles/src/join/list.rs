// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The list that a finished bundle has of itself on its drive, put together
//! from its parts. Whoever had the bundle's key can have written it, so it only
//! counts when all of it is what a save could have written.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::batch::{About, Batch, FIRST, Print, Printed};
use crate::entry::What;
use crate::insides::{Found, LONGEST_PREVIEW};
use crate::meter::hex;
use crate::out::within;
use crate::piece::{Member, Moment, Type, filled};
use crate::read::Content;
use crate::recover::private_options;
use crate::saved::{Held, Key, Piece, text};
use crate::workspace::{WorkError, create_private, is_id, write_private_json};

/// The longest record that's read into memory.
const LONGEST: u64 = 16 << 20;
/// The longest line. What was found in a file is in one.
const LONGEST_LINE: u64 = 256 << 20;
/// No list gives out numbers as high as this.
const HIGHEST: u64 = 1 << 40;
/// Nothing is inside of more than this, one in the other. No save goes as deep.
const DEEPEST: usize = 64;
/// No piece is as long as this.
const LONGEST_PIECE: u64 = 1 << 40;
/// The most parts that a list is in.
pub(super) const MOST_PARTS: usize = 10_000;
const CHUNK: usize = 1 << 20;

const ABOUT: &str = "bundle.json";
const BATCH: &str = "batch.json";
/// In the order that they're in there.
const KINDS: [&str; 4] = ["contents", "pieces", "insides", "previews"];

fn no_sense() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

/// It was read, and no save wrote that.
fn makes_no_sense(error: &io::Error) -> bool {
    use io::ErrorKind::{InvalidData, InvalidInput, UnexpectedEof};
    matches!(error.kind(), InvalidData | InvalidInput | UnexpectedEof)
}

/// `<kind>-<number>-of-<all>`
fn part(name: &str) -> Option<(&str, u32, u32)> {
    let (kind, rest) = name.split_once('-')?;
    let (number, all) = rest.split_once("-of-")?;
    let (number, all): (u32, u32) = (number.parse().ok()?, all.parse().ok()?);
    let is_ours = name == part_name(kind, number, all) && KINDS.contains(&kind);
    (is_ours && (1..=all).contains(&number)).then_some((kind, number, all))
}

fn part_name(kind: &str, number: u32, all: u32) -> String {
    format!("{kind}-{number:05}-of-{all:05}")
}

/// What a thing in a piece is called in its bundle's list. None when it isn't
/// of a list, or not of one that this knows.
pub(super) fn in_list<'m>(member: &'m Member, bundle: &str) -> Option<&'m str> {
    let path = member.path.strip_prefix(bundle.as_bytes())?;
    let name = path.strip_prefix(format!("/list/{FIRST}/").as_bytes())?;
    let name = std::str::from_utf8(name).ok()?;
    let is_ours = [ABOUT, BATCH].contains(&name) || part(name).is_some();
    (is_ours && member.is == Type::File).then_some(name)
}

/// The parts that turned up so far, in a folder of their own.
pub(super) struct Parts {
    folder: PathBuf,
    /// Their prints, by name.
    all: BTreeMap<String, String>,
    /// Two of them have one name and differ, so nobody knows which it is. Or
    /// there are too many.
    differ: bool,
    pieces: Vec<Piece>,
    /// When it was saved, going by the date of `batch.json`.
    saved: Moment,
}

impl Parts {
    /// In an empty folder.
    pub(super) fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            all: BTreeMap::new(),
            differ: false,
            pieces: Vec::new(),
            saved: (0, 0),
        }
    }

    /// Where a part is written to, before anybody knows that it's whole.
    pub(super) fn coming(&self) -> io::Result<File> {
        let mut options = private_options();
        options.create(true).truncate(true);
        options.open(self.folder.join("coming"))
    }

    /// That's the one with this name.
    pub(super) fn came(&mut self, name: &str, member: &Member, print: String) -> io::Result<()> {
        match self.all.get(name) {
            None if self.all.len() == MOST_PARTS => self.differ = true,
            None => {
                fs::rename(self.folder.join("coming"), self.folder.join(name))?;
                self.all.insert(name.to_owned(), print);
                if name == BATCH {
                    self.saved = member.modified;
                }
            }
            Some(there) => self.differ |= *there != print,
        }
        Ok(())
    }

    /// A piece was read to its end, and all that's in it came.
    pub(super) fn has(&mut self, piece: Piece) {
        // One with nothing that wasn't there already isn't needed.
        let known = self.pieces.iter().flat_map(|piece| &piece.holds);
        let known: HashSet<_> = known.map(|held| &held.path).collect();
        if piece.holds.iter().any(|held| !known.contains(&held.path)) {
            self.pieces.push(piece);
        }
    }

    /// The files that are all of it, in order.
    fn all_of(&self, kind: &str) -> Option<Vec<String>> {
        let mut own = self.all.keys().filter_map(|name| part(name));
        let all = own.find(|(is, ..)| *is == kind)?.2;
        let names = (1..=all).map(|number| part_name(kind, number, all));
        let names: Vec<_> = names.take(self.all.len() + 1).collect();
        let is_there = names.iter().all(|name| self.all.contains_key(name));
        let own = self.all.keys().filter_map(|name| part(name));
        let is_one = own.filter(|(is, ..)| *is == kind).count() == names.len();
        (is_there && is_one).then_some(names)
    }

    /// Whether there's nothing more to come.
    pub(super) fn is_all_there(&self) -> bool {
        !self.differ
            && [ABOUT, BATCH]
                .iter()
                .all(|name| self.all.contains_key(*name))
            && KINDS.iter().all(|kind| self.all_of(kind).is_some())
            && self.are_in_pieces()
    }

    /// Whether every part is from a piece that was read to its end.
    fn are_in_pieces(&self) -> bool {
        let held = self.pieces.iter().flat_map(|piece| &piece.holds);
        let held: HashSet<_> = held
            .filter_map(|held| held.path.rsplit('/').next())
            .collect();
        self.all.keys().all(|name| held.contains(name.as_str()))
    }

    /// Lays all of it out in `done`, like a save does. None when no save wrote
    /// that. It ends with `Interrupted` when it's stopped.
    pub(super) fn lay_out(
        mut self,
        bundle: &str,
        done: &Path,
        stop: &AtomicBool,
    ) -> io::Result<Option<Listed>> {
        match self.try_to(bundle, done, stop) {
            Ok(listed) => Ok(Some(listed)),
            Err(error) if makes_no_sense(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn try_to(&mut self, bundle: &str, done: &Path, stop: &AtomicBool) -> io::Result<Listed> {
        if !self.is_all_there() {
            return Err(no_sense());
        }
        let first = |piece: &Piece| {
            let name = piece.holds.first().map(|held| held.path.clone());
            let name = name.as_deref().and_then(|name| name.rsplit('/').next());
            let (kind, number) = match name.and_then(part) {
                Some((kind, number, _)) => (KINDS.iter().position(|is| *is == kind), number),
                None => (None, u32::from(name == Some(BATCH))),
            };
            (kind, number)
        };
        self.pieces.sort_by_key(first);
        let about = About::listed(&small(&self.folder.join(ABOUT))?, bundle);
        let about = about.ok_or_else(no_sense)?;
        let listed = small(&self.folder.join(BATCH))?;
        let batch = Batch::from_list(&listed, self.saved, std::mem::take(&mut self.pieces));
        let batch = batch.ok_or_else(no_sense)?;
        let folder = done.join("batches").join(FIRST.to_string());
        create_private(&folder)?;
        for (kind, print) in KINDS.iter().zip(batch.prints()) {
            self.put_together(kind, print, &folder.join(kind), stop)?;
        }
        let [contents, pieces, insides, _] = KINDS.map(|kind| folder.join(kind));
        let ids = ids_in(&contents, stop)?;
        let previews = batch.prints()[3].length;
        let found = found_in(&insides, &ids, previews, stop)?;
        let mut made = Made::default();
        each_line(&pieces, stop, &mut |line| {
            let piece: Piece = serde_json::from_slice(line)?;
            let is_fine = made.takes(&piece);
            is_fine.then_some(()).ok_or_else(no_sense)
        })?;
        let lists = batch.lists.iter().map(|piece| piece.name.clone());
        let lists: Vec<_> = lists.collect();
        let is_its = made.is_all()
            && batch.says(made.files(), ids.len() as u64, &found)
            && lists.iter().all(|name| !made.names.contains(name));
        if !is_its {
            return Err(no_sense());
        }
        write_private_json(&folder.join(BATCH), &batch).map_err(|error| match error {
            WorkError::Workspace(error) => error,
            error => io::Error::other(error.to_string()),
        })?;
        Ok(Listed {
            about,
            saved: batch.saved().to_owned(),
        })
    }

    /// Makes one file of its parts, which go. Then that has to be what the list
    /// says it is.
    fn put_together(
        &self,
        kind: &str,
        print: &Print,
        to: &Path,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let mut file = Printed::create(to)?;
        for name in self.all_of(kind).ok_or_else(no_sense)? {
            let from = self.folder.join(name);
            pass(&mut File::open(&from)?, None, stop, |bytes| {
                file.write_all(bytes)
            })?;
            fs::remove_file(from)?;
        }
        match file.finish()? == *print {
            true => Ok(()),
            false => Err(no_sense()),
        }
    }
}

/// A list that's laid out.
pub(super) struct Listed {
    pub(super) about: About,
    pub(super) saved: String,
}

fn small(path: &Path) -> io::Result<Vec<u8>> {
    match fs::metadata(path)?.len() <= LONGEST {
        true => fs::read(path),
        false => Err(no_sense()),
    }
}

/// Reads that much, or all there is, hands it on, and gives its print.
pub(super) fn pass(
    from: &mut dyn Read,
    size: Option<u64>,
    stop: &AtomicBool,
    mut take: impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<String> {
    let (mut sha256, mut left) = (Sha256::new(), size.unwrap_or(u64::MAX));
    let mut chunk = vec![0; usize::try_from(left).unwrap_or(CHUNK).min(CHUNK)];
    while left > 0 {
        if stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let most = usize::try_from(left).unwrap_or(CHUNK).min(chunk.len());
        let read = from.read(&mut chunk[..most])?;
        if read == 0 {
            match size {
                None => break,
                Some(_) => return Err(io::ErrorKind::UnexpectedEof.into()),
            }
        }
        take(&chunk[..read])?;
        sha256.update(&chunk[..read]);
        left -= read as u64;
    }
    Ok(hex(&sha256.finalize()))
}

fn each_line(
    path: &Path,
    stop: &AtomicBool,
    take: &mut dyn FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = BufReader::with_capacity(CHUNK, File::open(path)?);
    let mut line = Vec::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        line.clear();
        let read = (&mut file)
            .take(LONGEST_LINE)
            .read_until(b'\n', &mut line)?;
        match line.strip_suffix(b"\n") {
            _ if read == 0 => return Ok(()),
            Some(line) => take(line)?,
            None => return Err(no_sense()),
        }
    }
}

/// The number of each line of `contents`, in order. Everything inside of
/// something has to be in something that's there, and that has a lower number,
/// so nobody who goes outward from it ever goes in a circle, or far.
fn ids_in(contents: &Path, stop: &AtomicBool) -> io::Result<Vec<u64>> {
    let mut all = Vec::new();
    each_line(contents, stop, &mut |line| {
        let entry = serde_json::from_slice::<Content>(line)?.entry;
        if entry.id >= HIGHEST || entry.parent.is_some_and(|parent| parent >= entry.id) {
            return Err(no_sense());
        }
        all.push((entry.id, entry.parent));
        Ok(())
    })?;
    all.sort_unstable();
    let mut deep: Vec<usize> = Vec::with_capacity(all.len());
    for (_, parent) in &all {
        let around = parent.map(|parent| {
            let at = all.binary_search_by_key(&parent, |(id, _)| *id).ok()?;
            deep.get(at).copied()
        });
        let is = around.map_or(Some(0), |around| Some(around? + 1));
        deep.push(is.filter(|deep| *deep <= DEEPEST).ok_or_else(no_sense)?);
    }
    match all.windows(2).all(|two| two[0].0 < two[1].0) {
        true => Ok(all.into_iter().map(|(id, _)| id).collect()),
        false => Err(no_sense()),
    }
}

/// The numbers of what something was found in, in order. The previews have to
/// be one after the other.
fn found_in(insides: &Path, ids: &[u64], previews: u64, stop: &AtomicBool) -> io::Result<Vec<u64>> {
    let (mut all, mut to) = (Vec::new(), 0_u64);
    each_line(insides, stop, &mut |line| {
        let found: Found = serde_json::from_slice(line)?;
        if let Some((at, length)) = found.preview {
            if at != to || length > LONGEST_PREVIEW {
                return Err(no_sense());
            }
            to = at.checked_add(length).ok_or_else(no_sense)?;
        }
        all.push(found.id);
        Ok(())
    })?;
    all.sort_unstable();
    let is_fine = to == previews
        && all.windows(2).all(|two| two[0] < two[1])
        && all.iter().all(|id| ids.binary_search(id).is_ok());
    match is_fine {
        true => Ok(all),
        false => Err(no_sense()),
    }
}

/// What the pieces had so far, to tell whether the next one can be right.
#[derive(Default)]
struct Made {
    names: HashSet<String>,
    paths: HashMap<Key, There>,
    splits: HashMap<u64, Split>,
}

struct There {
    /// Of the split file, or zero.
    number: u64,
    size: u64,
    is_file: bool,
}

struct Split {
    path: Key,
    of: u64,
    /// Where each part starts, and how long it is.
    parts: BTreeMap<u64, u64>,
}

impl Made {
    fn takes(&mut self, piece: &Piece) -> bool {
        let is_one = is_id(&piece.name)
            && !piece.list
            // Only a journal says that of a piece, and never on a drive.
            && !piece.as_found
            && piece.length <= LONGEST_PIECE
            && self.names.insert(piece.name.clone());
        let mut from = 0;
        is_one
            && piece.holds.iter().all(|held| {
                let Some(end) = end_of(held).filter(|_| held.at >= from) else {
                    return false;
                };
                from = end;
                let is_alone = held.part.is_none() || piece.holds.len() == 1;
                is_alone && end <= piece.length && self.holds(held)
            })
    }

    fn holds(&mut self, held: &Held) -> bool {
        if held.from.is_some() {
            return false;
        }
        let is_ours = match held.what {
            What::File => true,
            What::Folder | What::Link => held.size == 0 && held.part.is_none(),
            What::HardLink | What::Special => false,
        };
        let path = held.path();
        if !is_ours || !is_path(&path) || text(&path) != (held.path.clone(), held.raw_path.clone())
        {
            return false;
        }
        let key = Key::of(&path);
        let there = There {
            number: held.part.as_ref().map_or(0, |part| part.number),
            size: held.part.as_ref().map_or(held.size, |part| part.of),
            is_file: held.what == What::File,
        };
        // A save counts one that's there twice once, and so does this.
        let (number, before) = (there.number, self.paths.insert(key, there));
        let is_its = before.is_none_or(|before| before.number == number);
        let Some(part) = &held.part else {
            return is_its;
        };
        let ends = part.start.checked_add(held.size);
        let is_part = part.number > 0 && ends.is_some_and(|end| end <= part.of);
        let split = self.splits.entry(part.number).or_insert_with(|| Split {
            path: key,
            of: part.of,
            parts: BTreeMap::new(),
        });
        // All the parts of one file say the same of it, and no other has it.
        let is_same = (split.path, split.of) == (key, part.of);
        let is_new = split.parts.insert(part.start, held.size).is_none();
        is_part && is_same && is_new && is_its
    }

    /// How many files there are, and how big they are together.
    fn files(&self) -> (u64, u64) {
        let files = self.paths.values().filter(|there| there.is_file);
        files.fold((0, 0), |(files, bytes): (u64, u64), there| {
            (files + 1, bytes.saturating_add(there.size))
        })
    }

    /// Whether every split file has all of its parts. One with a hole would come
    /// out like a whole one.
    fn is_all(&self) -> bool {
        self.splits.values().all(|split| {
            let mut to = 0;
            let mut parts = split.parts.iter();
            parts.all(|(start, size)| *start == std::mem::replace(&mut to, start + size))
                && to == split.of
        })
    }
}

/// Where the next one can begin.
fn end_of(held: &Held) -> Option<u64> {
    let end = held.at.checked_add(held.size)?;
    end.checked_next_multiple_of(filled(1))
}

/// Everything a save writes is below the folder that it was handed over as.
fn is_path(path: &[u8]) -> bool {
    let mut parts = path.split(|byte| *byte == b'/');
    within(path).is_some()
        && !path.contains(&0)
        && parts.all(|part| !matches!(part, b"" | b"." | b".."))
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;

    use super::*;
    use crate::saved::Part;

    fn held(path: &str, at: u64, size: u64) -> Held {
        Held {
            path: path.to_owned(),
            raw_path: None,
            what: What::File,
            size,
            at,
            from: None,
            sha256: None,
            changed: None,
            part: None,
        }
    }

    fn piece(name: &str, holds: Vec<Held>) -> Piece {
        Piece {
            name: name.repeat(32),
            length: 1 << 20,
            sha256: String::new(),
            as_found: false,
            list: false,
            holds,
        }
    }

    /// How many files and bytes there are, when it's fine.
    fn made(pieces: &[Piece]) -> Option<(u64, u64)> {
        let mut made = Made::default();
        let is_fine = pieces.iter().all(|piece| made.takes(piece)) && made.is_all();
        is_fine.then(|| made.files())
    }

    #[test]
    fn pieces_that_lie() {
        let split = |number, start, size, of| Held {
            part: Some(Part {
                number,
                start,
                of,
                modified: None,
                whole: None,
            }),
            ..held("files/film", 512, size)
        };
        let folder = |size| Held {
            what: What::Folder,
            ..held("files/a", 512, size)
        };
        let good = [
            (
                vec![piece(
                    "1",
                    vec![held("files/a", 512, 600), held("again/7/b", 2048, 0)],
                )],
                (2, 600),
            ),
            (
                vec![piece("1", vec![folder(0), held("files/b", 1024, 1)])],
                (1, 1),
            ),
            (
                vec![
                    piece("1", vec![split(1, 0, 600, 1000)]),
                    piece("2", vec![split(1, 600, 400, 1000)]),
                ],
                (1, 1000),
            ),
            // The first part was saved again later.
            (
                vec![
                    piece("1", vec![split(1, 600, 400, 1000)]),
                    piece("2", vec![split(1, 0, 600, 1000)]),
                    piece("3", vec![held("files/a", 512, 2)]),
                ],
                (2, 1002),
            ),
            (
                vec![
                    piece("1", vec![held("files/a", 512, 1)]),
                    piece("2", vec![held("files/a", 512, 2)]),
                ],
                (1, 2),
            ),
            (vec![piece("1", Vec::new())], (0, 0)),
            (Vec::new(), (0, 0)),
        ];
        for (pieces, all) in good {
            assert_eq!(made(&pieces), Some(all), "{pieces:?}");
        }
        let one = |held: Held| vec![piece("1", vec![held])];
        let bad = [
            // Not names of ours.
            vec![piece("x", Vec::new())],
            vec![piece("1", Vec::new()), piece("1", Vec::new())],
            vec![Piece {
                length: u64::MAX,
                ..piece("1", Vec::new())
            }],
            vec![Piece {
                list: true,
                ..piece("1", Vec::new())
            }],
            vec![Piece {
                as_found: true,
                ..piece("1", Vec::new())
            }],
            one(Held {
                from: Some(0),
                ..held("files/a", 512, 1)
            }),
            // Two files with one path, or one with two sizes.
            vec![
                piece("1", vec![held("files/film", 512, 1)]),
                piece("2", vec![split(1, 0, 1, 2)]),
            ],
            vec![
                piece("1", vec![split(1, 0, 1, 2)]),
                piece("2", vec![split(2, 1, 1, 2)]),
            ],
            vec![
                piece("1", vec![split(1, 0, 1, 2)]),
                piece("2", vec![split(1, 1, 1, 3)]),
            ],
            // Not one after the other, or not in there.
            vec![piece(
                "1",
                vec![held("files/a", 512, 600), held("files/b", 1100, 1)],
            )],
            one(held("files/a", 512, 1 << 20)),
            one(held("files/a", u64::MAX - 5, 3)),
            one(held("files/a", 512, u64::MAX)),
            // A file with a hole, or without its end, or with a part twice.
            one(split(1, 0, 600, 1000)),
            vec![
                piece("1", vec![split(1, 0, 600, 1000)]),
                piece("2", vec![split(1, 700, 300, 1000)]),
            ],
            vec![
                piece("1", vec![split(1, 0, 600, 1000)]),
                piece("2", vec![split(1, 0, 600, 1000)]),
                piece("3", vec![split(1, 600, 400, 1000)]),
            ],
            // Parts that are no parts.
            one(split(1, 5, 600, 604)),
            one(split(1, u64::MAX, 600, u64::MAX)),
            one(split(0, 0, 2, 2)),
            vec![piece(
                "1",
                vec![split(1, 0, 2, 2), held("files/b", 1024, 1)],
            )],
            one(folder(1)),
            one(Held {
                what: What::Special,
                ..held("files/a", 512, 0)
            }),
            // Nothing is ever there.
            one(held("files", 512, 1)),
            one(held("files/", 512, 1)),
            one(held("/files/a", 512, 1)),
            one(held("files/../../a", 512, 1)),
            one(held("files/a/.", 512, 1)),
            one(held("files//a", 512, 1)),
            one(held("files/a\0b", 512, 1)),
            one(held("list/1/a", 512, 1)),
            // It says one thing to people, and another to us.
            one(Held {
                raw_path: Some(hex(b"files/b")),
                ..held("files/a", 512, 1)
            }),
        ];
        for pieces in bad {
            assert_eq!(made(&pieces), None, "{pieces:?}");
        }
        let raw = Held {
            raw_path: Some(hex(b"files/\xff")),
            ..held("files/\u{fffd}", 512, 1)
        };
        assert_eq!(made(&one(raw)), Some((1, 1)));
    }

    #[test]
    fn a_list_needs_all_of_its_parts() {
        let folder = tempfile::tempdir().unwrap();
        let mut parts = Parts::new(folder.path().to_owned());
        let member = |modified| Member {
            path: Vec::new(),
            is: Type::File,
            size: 1,
            mode: 0o600,
            modified,
            link: Vec::new(),
        };
        let mut got = |name: &str, print: &str| {
            parts.coming().unwrap().write_all(print.as_bytes()).unwrap();
            let member = member((i64::from(name == BATCH), 5));
            parts.came(name, &member, print.to_owned()).unwrap();
            let is_cut_off = parts.is_all_there();
            parts.has(piece(
                "1",
                vec![held(&format!("0123/list/1/{name}"), 512, 1)],
            ));
            (is_cut_off, parts.is_all_there(), parts.saved)
        };
        for name in [
            "contents-00001-of-00001",
            "pieces-00002-of-00002",
            "insides-00001-of-00001",
            "previews-00001-of-00001",
            ABOUT,
        ] {
            assert_eq!(got(name, "a"), (false, false, (0, 0)), "{name}");
        }
        assert_eq!(got(BATCH, "a"), (false, false, (1, 5)));
        // Not before the piece that it's in was read to its end.
        assert_eq!(got("pieces-00001-of-00002", "a"), (false, true, (1, 5)));
        // The same once more changes nothing, and another one everything.
        assert_eq!(got("pieces-00001-of-00002", "a"), (true, true, (1, 5)));
        assert!(!got("pieces-00001-of-00001", "a").1);

        for (name, is) in [
            ("list/1/pieces-00001-of-00001", true),
            ("list/1/bundle.json", true),
            ("list/1/pieces-1-of-1", false),
            ("list/1/pieces-00000-of-00001", false),
            ("list/1/pieces-00002-of-00001", false),
            ("list/1/others-00001-of-00001", false),
            ("list/1/../bundle.json", false),
            ("list/2/bundle.json", false),
            ("files/bundle.json", false),
        ] {
            let path = format!("0123/{name}").into_bytes();
            let member = Member {
                path,
                ..member((0, 0))
            };
            assert_eq!(in_list(&member, "0123").is_some(), is, "{name}");
            assert_eq!(in_list(&member, "0124"), None);
        }
    }

    #[test]
    fn lines_that_lie() {
        let folder = tempfile::tempdir().unwrap();
        let (file, stop) = (folder.path().join("lines"), AtomicBool::new(false));
        let line = |id: u64, parent: Option<u64>| {
            let parent = parent.map(|parent| format!(r#""parent":{parent},"#));
            let parent = parent.unwrap_or_default();
            format!(r#"{{"id":{id},{parent}"path":"../a","what":"file","kind":"other"}}"#) + "\n"
        };
        let ids = |lines: &[String]| {
            fs::write(&file, lines.concat()).unwrap();
            ids_in(&file, &stop)
        };
        // What's in something comes before it.
        let good = [line(0, None), line(2, Some(1)), line(1, None)];
        assert_eq!(ids(&good).unwrap(), [0, 1, 2]);
        assert!(ids(&[]).unwrap().is_empty());
        let deep: Vec<_> = (0..65).map(|id: u64| line(id, id.checked_sub(1))).collect();
        assert_eq!(ids(&deep).unwrap().len(), 65);
        for bad in [
            vec![line(0, None), line(0, None)],
            vec![line(0, None), line(2, Some(1))],
            vec![line(1, Some(1))],
            vec![line(1, Some(2)), line(2, Some(1))],
            vec![line(HIGHEST, None)],
            (0..66).map(|id: u64| line(id, id.checked_sub(1))).collect(),
            vec![line(0, None), "{}\n".to_owned()],
            vec![line(0, None).trim_end().to_owned()],
        ] {
            assert!(makes_no_sense(&ids(&bad).unwrap_err()), "{bad:?}");
        }
        let found = |lines: &str, previews| {
            fs::write(&file, lines).unwrap();
            found_in(&file, &[0, 1, 2], previews, &stop)
        };
        let good = "{\"id\":2,\"preview\":[0,5]}\n{\"id\":1}\n{\"id\":0,\"preview\":[5,1]}\n";
        assert_eq!(found(good, 6).unwrap(), [0, 1, 2]);
        for (bad, previews) in [
            (good, 7),
            ("{\"id\":3}\n", 0),
            ("{\"id\":1}\n{\"id\":1}\n", 0),
            ("{\"id\":1,\"preview\":[1,5]}\n", 6),
            ("{\"id\":1,\"preview\":[0,1048577]}\n", 1_048_577),
            (
                "{\"id\":0,\"preview\":[0,1]}\n{\"id\":1,\"preview\":[1,18446744073709551615]}\n",
                0,
            ),
        ] {
            assert!(makes_no_sense(&found(bad, previews).unwrap_err()), "{bad}");
        }
        stop.store(true, Ordering::Relaxed);
        let stopped = ids_in(&file, &stop).unwrap_err();
        assert_eq!(stopped.kind(), io::ErrorKind::Interrupted);
    }
}
