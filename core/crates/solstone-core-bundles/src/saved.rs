// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a save has done so far: a file that's only ever added to, one line
//! for each thing that can't be taken as done until it's written down.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use solstone_core_journal_io::atomic::sync_file;

use crate::entry::{Problem, What};
use crate::meter::{sha256, unhex};
use crate::workspace::{Done, write_private};

/// A sealed piece, and what's in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Piece {
    pub(crate) name: String,
    pub(crate) length: u64,
    pub(crate) sha256: String,
    /// It has a batch's own list, and none of its files.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) list: bool,
    /// It was there without a list that says what's in it, so all it has to be
    /// from then on is what it was when it was read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) as_found: bool,
    pub(crate) holds: Vec<Held>,
}

/// One thing in a piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Held {
    /// Where it goes in its bundle's folder.
    pub(crate) path: String,
    /// The same as bytes in hex, when they aren't UTF-8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) raw_path: Option<String>,
    pub(crate) what: What,
    pub(crate) size: u64,
    /// Its first byte's position in the unsealed piece.
    pub(crate) at: u64,
    /// Where its header begins, when that isn't right after the one before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sha256: Option<String>,
    /// Set when it isn't what was listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) changed: Option<Changed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) part: Option<Part>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Changed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) modified: Option<String>,
}

/// Which part of a file that takes more than one piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Part {
    /// The folder its parts are in.
    pub(crate) number: u64,
    pub(crate) start: u64,
    /// The size of the whole file.
    pub(crate) of: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) modified: Option<String>,
    /// The SHA-256 of the whole file, with its last part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) whole: Option<String>,
}

impl Part {
    pub(crate) fn folder(&self) -> String {
        format!("parts/{}", self.number)
    }

    /// In order by name, and it says how much there has to be of it.
    pub(crate) fn name(&self) -> String {
        format!("{:015}-of-{:015}", self.start, self.of)
    }
}

impl Held {
    pub(crate) fn path(&self) -> Vec<u8> {
        let raw = self.raw_path.as_deref().and_then(bytes);
        raw.unwrap_or_else(|| self.path.clone().into_bytes())
    }

    /// The SHA-256 of all of the file, once all of it is there.
    pub(crate) fn whole(&self) -> Option<&String> {
        match &self.part {
            Some(part) => part.whole.as_ref(),
            None => self.sha256.as_ref(),
        }
    }
}

/// From hex, however long it is.
pub(crate) fn bytes(hex: &str) -> Option<Vec<u8>> {
    let digits = hex.as_bytes().chunks(2);
    let pair = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    digits.map(pair).collect()
}

/// A path as text, and as hex when it isn't.
pub(crate) fn text(path: &[u8]) -> (String, Option<String>) {
    let text = String::from_utf8_lossy(path).into_owned();
    let raw = std::str::from_utf8(path).is_err();
    (text, raw.then(|| crate::meter::hex(path)))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Line {
    /// From now on this can be on the drive.
    Piece(Piece),
    /// It was read back, and it's all there.
    Sure(String),
    /// It isn't on the drive any more.
    Back(String),
    /// How far the fingerprint of a split file is with this part of it, for
    /// going on with the next one.
    SoFar { piece: String, at: String },
    /// This couldn't be saved.
    Not {
        path: String,
        raw_path: Option<String>,
        why: Problem,
    },
    /// The owner takes this as it is now, whatever a bad piece has of it.
    Now {
        path: String,
        raw_path: Option<String>,
    },
    /// Something failed, so everything has to be read again.
    Again,
    /// The same for a drive that was lost. Nothing that was read before counts.
    Found,
    /// This one was, after that.
    Looked(String),
    /// A run began, and when. If the one before it didn't rest, it was cut
    /// off, and what it wrote last can have hurt anything on the drive.
    Begun(String),
    /// It ended in order: the drive was there, and had taken everything in.
    Rested,
    /// It began anew, and its split files had numbers up to this before.
    Numbers(u64),
}

/// The file itself.
pub(crate) struct Log {
    path: PathBuf,
    file: File,
}

/// Opens a file of lines for adding to it.
pub(crate) fn to_add(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    // A crash can leave half a line.
    let length = file.metadata()?.len();
    let mut end = length;
    let mut bytes = Vec::new();
    while end > 0 {
        let start = end.saturating_sub(1 << 16);
        file.seek(SeekFrom::Start(start))?;
        bytes.clear();
        (&mut file).take(end - start).read_to_end(&mut bytes)?;
        if let Some(at) = bytes.iter().rposition(|byte| *byte == b'\n') {
            end = start + at as u64 + 1;
            break;
        }
        end = start;
    }
    if end < length {
        // On Windows, one that's open for adding to it can't be cut.
        OpenOptions::new().write(true).open(path)?.set_len(end)?;
    }
    Ok(file)
}

impl Log {
    pub(crate) fn open(path: PathBuf) -> io::Result<Self> {
        let file = to_add(&path)?;
        Ok(Self { path, file })
    }

    /// When this is done, the line is safe.
    pub(crate) fn add(&mut self, line: &Line) -> io::Result<()> {
        self.note(line)?;
        self.keep()
    }

    /// The same for one of many. `keep` makes all of them safe.
    pub(crate) fn note(&mut self, line: &Line) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(line)?;
        bytes.push(b'\n');
        self.file.write_all(&bytes)
    }

    pub(crate) fn keep(&mut self) -> io::Result<()> {
        sync_file(&self.file)
    }

    /// Where it is when a run begins, and says that it does.
    pub(crate) fn begin(&mut self) -> io::Result<State> {
        let now = jiff::Timestamp::now().to_string();
        let mut state = State::read(&self.path, &HashSet::new(), false, true)?;
        if state.since.is_none() {
            state.since = Some(now.clone());
        }
        self.add(&Line::Begun(now))?;
        Ok(state)
    }

    /// Where it is, as if these pieces weren't there.
    pub(crate) fn state(&self, without: &HashSet<String>) -> io::Result<State> {
        State::read(&self.path, without, false, false)
    }

    /// Where it would be if all that was never read back were fine.
    pub(crate) fn at_best(&self) -> io::Result<State> {
        State::read(&self.path, &HashSet::new(), true, false)
    }

    /// The pieces that are there, in the order they were made.
    pub(crate) fn pieces(
        &self,
        state: &State,
    ) -> io::Result<impl Iterator<Item = io::Result<Piece>> + use<>> {
        self.named(
            state
                .pieces
                .values()
                .map(|live| live.name.clone())
                .collect(),
        )
    }

    /// The same for the ones with these names.
    pub(crate) fn named(
        &self,
        names: HashSet<String>,
    ) -> io::Result<impl Iterator<Item = io::Result<Piece>> + use<>> {
        Ok(lines(&self.path)?.filter_map(move |line| match line {
            Ok(Line::Piece(piece)) if names.contains(&piece.name) => Some(Ok(piece)),
            Ok(_) => None,
            Err(error) => Some(Err(error)),
        }))
    }
}

/// The lines of a file, each on its own.
pub(crate) fn lines<T: DeserializeOwned>(
    path: &Path,
) -> io::Result<impl Iterator<Item = io::Result<T>> + use<T>> {
    let mut from = BufReader::with_capacity(1 << 20, File::open(path)?);
    let (mut line, mut failed) = (Vec::new(), false);
    Ok(std::iter::from_fn(move || {
        line.clear();
        match from.read_until(b'\n', &mut line) {
            Ok(0) => None,
            // Asking again would only get the same.
            _ if failed => None,
            Ok(_) => Some(serde_json::from_slice(&line).map_err(io::Error::from)),
            Err(error) => {
                failed = true;
                Some(Err(error))
            }
        }
    }))
}

/// How much of a save is done for good. A piece that was only begun or taken
/// back isn't. The last number is how many were read again that don't have to be
/// the next time: a run that's cut off the same way each time, while it writes,
/// leaves none.
pub(crate) fn done(path: &Path) -> io::Result<(usize, usize, usize)> {
    let (mut sure, mut rest) = (HashSet::new(), HashSet::new());
    let (mut state, mut runs) = (State::default(), Runs::default());
    for line in lines(path)? {
        let line = line?;
        runs.sees(&line, &mut state);
        match line {
            Line::Sure(name) => drop(sure.insert(name)),
            Line::Back(name) => drop(sure.remove(&name)),
            Line::Not { path, raw_path, .. } | Line::Now { path, raw_path } => {
                rest.insert(key(path, raw_path.as_ref()));
            }
            _ => {}
        }
    }
    runs.end(&mut state);
    Ok((sure.len(), rest.len(), state.looked.len()))
}

/// More split files than one save has.
const FAR_PAST: u64 = 1 << 24;

/// Has a save begin from nothing. What it put on a drive before can still be
/// there, and only the numbers say which parts of a split file belong together.
/// So none of them is ever used again.
pub(crate) fn begins_anew(path: &Path) -> Done<()> {
    let (mut state, mut is_whole) = (State::default(), true);
    match lines(path) {
        Ok(lines) => {
            for line in lines {
                match line {
                    Ok(Line::Piece(piece)) => state.count(&piece),
                    Ok(Line::Numbers(last)) => state.last = state.last.max(last),
                    Ok(_) => {}
                    Err(_) => is_whole = false,
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    if !is_whole {
        // What can't be read can have had higher ones.
        state.last += FAR_PAST;
    }
    if state.last == 0 {
        crate::disk::remove(path)?;
        return Ok(());
    }
    let mut line = serde_json::to_vec(&Line::Numbers(state.last)).map_err(io::Error::from)?;
    line.push(b'\n');
    write_private(path, &line)
}

/// The names of the pieces that a save goes on with. An error when that can't
/// be told for each of them.
pub(crate) fn used(path: &Path) -> io::Result<HashSet<String>> {
    let mut names = HashSet::new();
    let lines = match lines(path) {
        // It has begun anew, and made none yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(names),
        lines => lines?,
    };
    for line in lines {
        match line? {
            Line::Piece(piece) => drop(names.insert(piece.name)),
            Line::Back(name) => drop(names.remove(&name)),
            _ => {}
        }
    }
    Ok(names)
}

/// The names a save may have left on the drive, from as much of its file as
/// can be read.
pub(crate) fn names(path: &Path) -> io::Result<Vec<String>> {
    let mut names = BTreeSet::new();
    match lines(path) {
        Ok(lines) => {
            for line in lines {
                match line {
                    Ok(Line::Piece(piece)) => drop(names.insert(piece.name)),
                    Ok(Line::Back(name)) => drop(names.remove(&name)),
                    _ => {}
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    Ok(names.into_iter().collect())
}

/// A path, short enough to keep a million of them in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Key(u128);

impl Key {
    pub(crate) fn of(path: &[u8]) -> Self {
        Self(short(&sha256(path)))
    }

    pub(crate) fn text(self) -> String {
        format!("{:032x}", self.0)
    }
}

impl Serialize for Key {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.text())
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        let key = u128::from_str_radix(&text, 16);
        key.map(Self).map_err(serde::de::Error::custom)
    }
}

/// A fingerprint, for the same reason. Zero stands for none.
pub(crate) type Print = u128;

fn short(sha256: &[u8; 32]) -> u128 {
    let (start, _) = sha256.split_at(16);
    start
        .iter()
        .fold(0, |all, byte| all << 8 | u128::from(*byte))
}

pub(crate) fn print(sha256: Option<&String>) -> Print {
    let sha256 = sha256.and_then(|sha256| unhex(sha256));
    sha256.map_or(0, |sha256| short(&sha256))
}

/// A piece that's on the drive.
#[derive(Debug, Clone)]
pub(crate) struct Live {
    pub(crate) name: String,
    pub(crate) length: u64,
    pub(crate) list: bool,
    /// How many different things are in it.
    holds: usize,
    /// The number of the split file it has a part of, or zero.
    pub(crate) number: u64,
}

/// Something that's on the drive, all of it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct There {
    pub(crate) is: Print,
    pub(crate) size: u64,
    pub(crate) is_file: bool,
    /// The piece it's in, or the last of them.
    at: u32,
}

/// A split file that isn't all there yet.
#[derive(Debug, Clone, Default)]
pub(crate) struct Open {
    pub(crate) number: u64,
    pub(crate) of: u64,
    pub(crate) modified: Option<String>,
    /// How much of it is there, without a gap.
    pub(crate) to: u64,
    /// How much of the drive its parts take.
    pub(crate) there: u64,
    /// One of its pieces is gone, so the others have to go too.
    pub(crate) broken: bool,
    pub(crate) pieces: Vec<String>,
    /// How far its fingerprint is with all of these, if that was written down.
    pub(crate) so_far: Option<String>,
}

/// What all the lines come to.
#[derive(Debug, Default)]
pub(crate) struct State {
    pub(crate) pieces: BTreeMap<u32, Live>,
    pub(crate) there: HashMap<Key, There>,
    pub(crate) open: HashMap<Key, Open>,
    pub(crate) not: HashMap<Key, Problem>,
    /// Taken as they are now.
    pub(crate) now: HashSet<Key>,
    /// Named, and never read back.
    pub(crate) coming: HashSet<String>,
    /// These were read again since that was last needed.
    pub(crate) looked: HashSet<String>,
    /// These were read back right after they were written, since then.
    pub(crate) sure: HashSet<String>,
    pub(crate) again: bool,
    /// Nothing that counts was read before this.
    pub(crate) since: Option<String>,
    /// The highest number a split file had.
    pub(crate) last: u64,
    next: u32,
}

fn key(path: String, raw_path: Option<&String>) -> Key {
    let raw = raw_path.and_then(|raw| bytes(raw));
    Key::of(&raw.unwrap_or_else(|| path.into_bytes()))
}

/// Goes through the runs there were, to tell what has to be read again.
#[derive(Default)]
struct Runs {
    /// There's something since the last one rested.
    is_open: bool,
    /// What was read before the last thing that was written. A run that's cut
    /// off while it writes can hurt these too.
    before: HashSet<String>,
}

impl Runs {
    /// The next line, before it's gone by.
    fn sees(&mut self, line: &Line, state: &mut State) {
        if matches!(line, Line::Numbers(_)) {
            return;
        }
        match line {
            Line::Begun(_) => self.end(state),
            Line::Rested => self.is_open = false,
            _ => {}
        }
        self.is_open |= !matches!(line, Line::Rested);
        match line {
            Line::Piece(_) | Line::Back(_) => self.writes(state),
            Line::Again | Line::Found => {
                self.before.clear();
                state.looked.clear();
                state.sure.clear();
                state.again = true;
                if matches!(line, Line::Found) {
                    state.since = None;
                }
            }
            Line::Looked(name) => drop(state.looked.insert(name.clone())),
            _ => {}
        }
    }

    fn writes(&mut self, state: &mut State) {
        self.before.extend(state.looked.drain());
    }

    fn end(&mut self, state: &mut State) {
        if std::mem::take(&mut self.is_open) {
            self.before.clear();
            state.sure.clear();
            state.again = true;
            if state.looked.is_empty() {
                state.since = None;
            }
        }
        state.looked.extend(self.before.drain());
    }
}

impl State {
    /// With `is_over`, nobody is at it any more.
    fn read(
        path: &Path,
        without: &HashSet<String>,
        at_best: bool,
        is_over: bool,
    ) -> io::Result<Self> {
        let (mut state, mut back) = (Self::default(), without.clone());
        let mut runs = Runs::default();
        for line in lines(path)? {
            let line = line?;
            runs.sees(&line, &mut state);
            match line {
                Line::Piece(piece) => drop(state.coming.insert(piece.name)),
                Line::Sure(name) => {
                    state.coming.remove(&name);
                    state.sure.insert(name);
                }
                Line::Back(name) => {
                    state.coming.remove(&name);
                    state.sure.remove(&name);
                    back.insert(name);
                }
                Line::Begun(at) => drop(state.since.get_or_insert(at)),
                _ => {}
            }
        }
        runs.is_open &= is_over;
        runs.end(&mut state);
        if !at_best {
            back.extend(state.coming.iter().cloned());
        }
        for line in lines(path)? {
            match line? {
                Line::Piece(piece) if !back.contains(&piece.name) => state.add(&piece),
                // Its number isn't used again.
                Line::Piece(piece) => state.count(&piece),
                Line::Numbers(last) => state.last = state.last.max(last),
                Line::SoFar { piece, at } => {
                    let mut open = state.open.values_mut();
                    let open = open.find(|open| open.pieces.last() == Some(&piece));
                    if let Some(open) = open {
                        open.so_far = Some(at);
                    }
                }
                Line::Not {
                    path,
                    raw_path,
                    why,
                } => state.leave_out(key(path, raw_path.as_ref()), why),
                Line::Now { path, raw_path } => {
                    state.now.insert(key(path, raw_path.as_ref()));
                }
                _ => {}
            }
        }
        Ok(state)
    }

    /// What's there is there, whatever was said before.
    pub(crate) fn leave_out(&mut self, key: Key, why: Problem) {
        if !self.there.contains_key(&key) {
            self.not.insert(key, why);
        }
    }

    /// How much of what's in each piece is what the bundle has. All of it, or
    /// none, for the parts of a split file.
    fn used(&self) -> impl Iterator<Item = (u32, &Live, usize)> {
        let mut used: HashMap<u32, usize> = HashMap::new();
        for there in self.there.values() {
            *used.entry(there.at).or_default() += 1;
        }
        let last_parts = used.keys().filter_map(|at| self.pieces.get(at));
        let split: HashSet<u64> = last_parts.map(|live| live.number).collect();
        let files = self.pieces.iter().filter(|(_, live)| !live.list);
        files.map(move |(at, live)| {
            let used = match live.number {
                0 => used.get(at).copied().unwrap_or(0),
                number if split.contains(&number) => live.holds,
                _ => 0,
            };
            (*at, live, used)
        })
    }

    /// The pieces that nothing in the bundle comes from. Those are parts of a
    /// file that was saved anew or left out, and what was replaced already
    /// when a save was cut off.
    pub(crate) fn spare(&self) -> HashSet<String> {
        let spare = self.used().filter(|(_, _, used)| *used == 0);
        spare.map(|(_, live, _)| live.name.clone()).collect()
    }

    /// The ones that also have something else than what the bundle has of it.
    /// A piece that couldn't be read, and then could again, is one.
    pub(crate) fn mixed(&self) -> HashSet<u32> {
        let mixed = self
            .used()
            .filter(|(_, live, used)| (1..live.holds).contains(used));
        mixed.map(|(at, ..)| at).collect()
    }

    /// The pieces that the bundle has these from.
    pub(crate) fn behind(&self, keys: &HashSet<Key>) -> HashSet<String> {
        let there = keys.iter().filter_map(|key| self.there.get(key));
        let at: HashSet<u32> = there.map(|there| there.at).collect();
        let last_parts = at.iter().filter_map(|at| self.pieces.get(at));
        let split: HashSet<u64> = last_parts.map(|live| live.number).collect();
        let behind = self.pieces.iter().filter(|(piece, live)| {
            at.contains(piece) || live.number > 0 && split.contains(&live.number)
        });
        behind.map(|(_, live)| live.name.clone()).collect()
    }

    /// Whether what the bundle has of something is in one of these.
    pub(crate) fn is_in(&self, key: Key, pieces: &HashSet<u32>) -> bool {
        let there = self.there.get(&key);
        there.is_some_and(|there| pieces.contains(&there.at))
    }

    fn count(&mut self, piece: &Piece) {
        let numbers = piece.holds.iter().filter_map(|held| held.part.as_ref());
        let highest = numbers.map(|part| part.number).max();
        self.last = self.last.max(highest.unwrap_or(0));
    }

    pub(crate) fn add(&mut self, piece: &Piece) {
        self.count(piece);
        let at = self.next;
        self.next += 1;
        let mut live = Live {
            name: piece.name.clone(),
            length: piece.length,
            list: piece.list,
            holds: piece.holds.len(),
            number: 0,
        };
        for held in piece.holds.iter().filter(|_| !piece.list) {
            let key = Key::of(&held.path());
            if let Some(part) = &held.part {
                live.number = part.number;
                let open = self.open.entry(key).or_default();
                if open.number != part.number {
                    *open = Open {
                        number: part.number,
                        of: part.of,
                        modified: part.modified.clone(),
                        ..Open::default()
                    };
                }
                open.broken |= open.to != part.start;
                open.to = part.start + held.size;
                open.there += held.size;
                open.pieces.push(piece.name.clone());
                open.so_far = None;
                if part.whole.is_none() || open.broken {
                    continue;
                }
                self.open.remove(&key);
            }
            let there = There {
                is: print(held.whole()),
                size: held.part.as_ref().map_or(held.size, |part| part.of),
                is_file: held.what == What::File,
                at,
            };
            self.not.remove(&key);
            if self.there.insert(key, there).is_some_and(|it| it.at == at) {
                live.holds -= 1;
            }
        }
        self.pieces.insert(at, live);
    }

    /// Whether there's nothing left to do for something in the list.
    pub(crate) fn is_done(&self, key: Key) -> bool {
        self.there.contains_key(&key) || self.not.contains_key(&key)
    }

    /// How many files there are, and how big they are together.
    pub(crate) fn files(&self) -> (u64, u64) {
        let files = self.there.values().filter(|at| at.is_file);
        files.fold((0, 0), |(files, bytes), at| (files + 1, bytes + at.size))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// A folder opens, and never gives a line.
    #[cfg(unix)]
    #[test]
    fn a_file_that_cant_be_read_has_an_end() {
        let folder = tempfile::tempdir().unwrap();
        assert!(names(folder.path()).unwrap().is_empty());
        assert_eq!(lines::<Line>(folder.path()).unwrap().count(), 1);
    }

    /// A piece can be on the drive from its line on. It only counts once it was
    /// read back.
    #[test]
    fn only_what_was_read_back_counts() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("pieces");
        let mut log = Log::open(path.clone()).unwrap();
        let held = |name: &str| Held {
            path: name.to_owned(),
            raw_path: None,
            what: What::File,
            size: 5,
            at: 0,
            from: None,
            sha256: None,
            changed: None,
            part: None,
        };
        let state = |log: &Log| {
            let state = log.state(&HashSet::new()).unwrap();
            (state.files(), state.coming.len())
        };
        for (n, name) in ["one", "two", "three"].into_iter().enumerate() {
            let n = n as u64;
            assert_eq!(state(&log), ((n, 5 * n), 0));
            let piece = Piece {
                name: name.to_owned(),
                length: 100,
                sha256: String::new(),
                as_found: false,
                list: false,
                holds: vec![held(name)],
            };
            log.add(&Line::Piece(piece)).unwrap();
            assert_eq!(state(&log), ((n, 5 * n), 1));
            log.add(&Line::Sure(name.to_owned())).unwrap();
        }
        // The process ended in the middle of a line.
        let whole = fs::read(&path).unwrap();
        fs::write(&path, [&whole[..], b"{\"back\":\"on"].concat()).unwrap();
        let mut log = Log::open(path.clone()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), whole);
        log.add(&Line::Back("two".to_owned())).unwrap();
        assert_eq!(state(&log), ((2, 10), 0));
    }

    /// Parts from before it began anew can still be on a drive.
    #[test]
    fn no_number_is_used_again() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("pieces");
        let last = |path: &Path| {
            let log = Log::open(path.to_owned()).unwrap();
            log.state(&HashSet::new()).unwrap().last
        };
        let add = |name: &str, number: Option<u64>| {
            let held = number.map(|number| Held {
                path: "files/film.mov".to_owned(),
                raw_path: None,
                what: What::File,
                size: 5,
                at: 0,
                from: None,
                sha256: None,
                changed: None,
                part: Some(Part {
                    number,
                    start: 0,
                    of: 50,
                    modified: None,
                    whole: None,
                }),
            });
            let piece = Piece {
                name: name.to_owned(),
                length: 100,
                sha256: String::new(),
                as_found: false,
                list: false,
                holds: held.into_iter().collect(),
            };
            let mut log = Log::open(path.clone()).unwrap();
            log.add(&Line::Piece(piece)).unwrap();
        };
        begins_anew(&path).unwrap();
        assert!(!path.exists());
        add("one", None);
        begins_anew(&path).unwrap();
        assert!(!path.exists());
        add("two", Some(3));
        add("three", Some(2));
        // That one didn't even stay.
        let mut log = Log::open(path.clone()).unwrap();
        log.add(&Line::Back("two".to_owned())).unwrap();
        drop(log);
        for _ in 0..2 {
            begins_anew(&path).unwrap();
            assert!(names(&path).unwrap().is_empty() && used(&path).unwrap().is_empty());
            assert_eq!(done(&path).unwrap(), (0, 0, 0));
            assert_eq!(last(&path), 3);
        }
        let mut log = Log::open(path.clone()).unwrap();
        let state = log.begin().unwrap();
        drop(log);
        assert!(!state.again && state.last == 3);
        add("four", Some(4));
        begins_anew(&path).unwrap();
        assert_eq!(last(&path), 4);
        // Nobody knows which one this had.
        add("five", Some(5));
        let there = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, there.replace("film.mov", "film.\0mov")).unwrap();
        begins_anew(&path).unwrap();
        assert!(last(&path) > 1000);
    }
}
