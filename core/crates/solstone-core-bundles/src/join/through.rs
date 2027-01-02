// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundles on a drive without a whole list: one that was still being saved when
//! its computer died, or whose list is damaged. Each of their pieces is read to
//! its end, and what it has is written down before the next. The list is made
//! from that, and after it such a bundle is like any other.
//!
//! What isn't whole is never handed out. It gets a line in the list that says
//! it's missing, so nothing is left out in silence.

use std::collections::hash_map::Entry as Slot;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::list::pass;
use super::look::is_in;
use crate::batch::Gathered;
use crate::disk::Step;
use crate::entry::{Entry, Kind, Problem, What};
use crate::kind;
use crate::meter::hex;
use crate::out::{MOST_BAD, Open, within};
use crate::piece::{Member, Moment, Reader, Type, filled};
use crate::place::{Drive, Trouble};
use crate::save::{go_on_from, so_far};
use crate::saved::{Held, Key, Part, Piece, text};
use crate::seal;
use crate::walk;
use crate::workspace::{Done, is_for_now, write_private_json};

/// The longest path that's read for a split file.
const LONGEST: u64 = 1 << 16;
/// The longest `bundle.json` that's looked at.
const LONGEST_ABOUT: u64 = 1 << 20;
/// No save puts as many things into a piece, nor paths as long as this together.
const MOST_THINGS: usize = 1 << 17;
const MOST_PATHS: usize = 128 << 20;
/// No save gives `again` or a split file a number as high as this.
const HIGHEST: u64 = 1 << 40;

/// What a piece has, in `<name>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Through {
    length: u64,
    /// Of the sealed file. None when the drive doesn't give all of it.
    sha256: Option<String>,
    /// When it was read.
    pub(super) read: String,
    /// The date that the file has on the drive.
    pub(super) modified: Option<String>,
    /// It has a part of the bundle's own list.
    is_list: bool,
    /// It couldn't be gone through to its end, so nobody knows what else there
    /// was.
    is_broken: bool,
    has: Vec<Has>,
}

/// One thing in it.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Has {
    held: Held,
    modified: Moment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_damaged: bool,
    /// For a part of a split file: how far the fingerprint of the whole file is
    /// with it, when everything before it was there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    so_far: Option<String>,
}

/// A split file. No save uses a number again, and when two files that somebody
/// else wrote have the same one, the rest can still tell them apart.
type Whole = (u64, u64, Moment, Vec<u8>);

/// How far the split files of a bundle are, by where the next part starts.
pub(super) type SoFar = HashMap<(Whole, u64), String>;

impl Has {
    fn whole(&self) -> Option<Whole> {
        let part = self.held.part.as_ref()?;
        Some((part.number, part.of, self.modified, self.held.path()))
    }
}

impl Through {
    pub(super) fn is_bad(&self) -> bool {
        self.sha256.is_none()
    }

    /// Has the parts after this one go on from here.
    pub(super) fn adds_to(&self, far: &mut SoFar) {
        for has in &self.has {
            let (Some(whole), Some(part)) = (has.whole(), &has.held.part) else {
                continue;
            };
            if let Some(at) = &has.so_far {
                far.insert((whole, part.start + has.held.size), at.clone());
            }
        }
    }

    /// A line for it, with those of its things that the journal counts on.
    fn piece(&self, name: &str, mut holds: Vec<Held>) -> Piece {
        let mut after = 0;
        for held in &mut holds {
            held.from = held.from.filter(|from| *from != after);
            after = held.at + filled(held.size);
        }
        Piece {
            name: name.to_owned(),
            length: self.length,
            sha256: self.sha256.clone().unwrap_or_default(),
            list: self.is_list,
            as_found: true,
            holds,
        }
    }
}

/// Reads one piece, past whatever is damaged in it.
pub(super) struct Reading<'a> {
    pub(super) drive: &'a Drive<'a>,
    pub(super) bundle: &'a str,
    pub(super) keys: &'a [seal::Key],
    pub(super) stop: &'a AtomicBool,
}

/// Something in a piece that's a part of a split file.
struct Beside {
    number: u64,
    from: u64,
    path: Vec<u8>,
}

impl Reading<'_> {
    fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// None when that's damaged. An error when it says nothing of the piece.
    fn is_it_damaged<T>(&self, error: io::Error) -> Done<Option<T>> {
        if self.is_stopped() {
            return Ok(None);
        }
        if is_for_now(&error) {
            return Err(error.into());
        }
        match self.drive.still_there() {
            true => Ok(None),
            false => Err(self.drive.why(Trouble::Drive(error))),
        }
    }

    /// The print of the sealed file. Reading it once more right after this
    /// takes next to no time.
    fn sealed(&self, name: &str) -> io::Result<(u64, String)> {
        let path = self.drive.piece(name)?;
        self.drive.disks.step(Step::Read, &path)?;
        let (mut file, metadata) = walk::open(&path)?;
        let print = pass(&mut file, Some(metadata.len()), self.stop, |_| Ok(()))?;
        Ok((metadata.len(), print))
    }

    /// Does that, and once more when it fails.
    fn twice<T>(
        &self,
        name: &str,
        open: &mut Open,
        act: impl Fn(&mut Open) -> io::Result<T>,
    ) -> Done<Option<T>> {
        let first = match act(open) {
            Ok(got) => return Ok(Some(got)),
            Err(error) => error,
        };
        if self.is_stopped() {
            return Ok(None);
        }
        // The drive can have been away for a moment, and then nothing more comes
        // of what was opened before.
        if open.has_failed()
            && let Ok(new) = Open::new(self.drive, name, self.keys)
        {
            *open = new;
        }
        match act(open) {
            Ok(got) => Ok(Some(got)),
            Err(_) => self.is_it_damaged(open.take_now().unwrap_or(first)),
        }
    }

    /// Everything that a piece has. `about` gets the bundle's own record when
    /// it's in there. None when it was stopped.
    pub(super) fn read(
        &self,
        name: &str,
        length: u64,
        is_list: bool,
        far: &SoFar,
        about: &mut dyn FnMut(Vec<u8>) -> Done<()>,
    ) -> Done<Option<Through>> {
        // When the drive isn't there any more, what comes next finds that out.
        let modified = self.drive.piece(name).and_then(fs::metadata);
        let modified = modified.and_then(|metadata| metadata.modified());
        let sealed = match self.sealed(name).or_else(|_| self.sealed(name)) {
            Ok(sealed) => Some(sealed),
            Err(error) => self.is_it_damaged(error)?,
        };
        let mut read = Through {
            length: sealed.as_ref().map_or(length, |(length, _)| *length),
            sha256: sealed.map(|(_, print)| print),
            read: jiff::Timestamp::now().to_string(),
            modified: modified.ok().and_then(walk::rfc3339),
            is_list,
            is_broken: false,
            has: Vec::new(),
        };
        let open = || Open::new(self.drive, name, self.keys);
        match open().or_else(|_| open()) {
            Ok(mut open) => {
                let is_all = self.go_through(name, &mut open, &mut read, far, about)?;
                read.is_broken = !is_all;
            }
            Err(error) => {
                self.is_it_damaged::<()>(error)?;
                read.is_broken = true;
            }
        }
        Ok((!self.is_stopped()).then_some(read))
    }

    /// Whether that got to the end.
    fn go_through(
        &self,
        name: &str,
        open: &mut Open,
        read: &mut Through,
        far: &SoFar,
        about: &mut dyn FnMut(Vec<u8>) -> Done<()>,
    ) -> Done<bool> {
        let (mut at, mut bad, mut paths) = (0, 0, 0);
        let mut beside: Option<Beside> = None;
        // Whatever is in a piece that no save would write counts for nothing.
        let no_sense = |read: &mut Through| {
            read.has.clear();
            Ok(false)
        };
        while !self.is_stopped() && bad < MOST_BAD {
            let from = at;
            let header = self.twice(name, open, |open| {
                open.go_to(from)?;
                let mut reader = Reader::new(&mut *open);
                let member = reader.next()?;
                Ok(member.map(|member| (member, from + reader.at())))
            })?;
            let (member, contents) = match header {
                Some(Some(next)) => next,
                // A path without its part isn't all there was.
                Some(None) => return Ok(beside.is_none()),
                // Without it, nobody knows where the next one is.
                None => return Ok(false),
            };
            let end = contents.checked_add(member.size);
            let end = end.and_then(|end| end.checked_next_multiple_of(filled(1)));
            let Some(end) = end.filter(|_| is_in(&member.path, self.bundle)) else {
                return Ok(false);
            };
            at = end;
            let path = &member.path[self.bundle.len() + 1..];
            paths += path.len() + member.link.len();
            if read.has.len() >= MOST_THINGS || paths > MOST_PATHS {
                return no_sense(read);
            }
            // A part of a split file is alone in its piece, and right after its
            // path. So is the bundle's own list.
            let is_list = path.starts_with(b"list/");
            let is_alone = read.has.is_empty() && !read.is_list;
            let has_part = read.has.last().is_some_and(|has| has.held.part.is_some());
            let is_part = path.starts_with(b"parts/");
            if is_list != read.is_list
                || has_part
                || is_part && !is_alone
                || beside.is_some() && (!is_part || number_of(path).is_some())
            {
                return no_sense(read);
            }
            let small = |open: &mut Open, most: u64| {
                open.go_to(contents)?;
                let mut bytes = Vec::new();
                Read::take(open, member.size.min(most)).read_to_end(&mut bytes)?;
                match bytes.len() as u64 == member.size {
                    true => Ok(bytes),
                    false => Err(io::ErrorKind::InvalidData.into()),
                }
            };
            if is_list {
                if path == b"list/1/bundle.json"
                    && let Some(there) =
                        self.twice(name, open, |open| small(open, LONGEST_ABOUT))?
                {
                    about(there)?;
                }
                continue;
            }
            if let Some(number) = number_of(path) {
                let there = self.twice(name, open, |open| small(open, LONGEST))?;
                let Some(path) = there.filter(|path| within(path).is_some()) else {
                    return Ok(false);
                };
                beside = Some(Beside { number, from, path });
                continue;
            }
            let Some(mut has) = has(&member, path, from, contents, beside.take()) else {
                return Ok(false);
            };
            if member.is == Type::File {
                let before = self.before(&has, far);
                let got = self.twice(name, open, |open| {
                    let mut all = before.clone();
                    open.go_to(contents)?;
                    let print = pass(open, Some(member.size), self.stop, |bytes| {
                        if let Some(all) = &mut all {
                            all.update(bytes);
                        }
                        Ok(())
                    })?;
                    Ok((print, all.as_ref().map(so_far)))
                })?;
                match got {
                    Some((print, all)) => (has.held.sha256, has.so_far) = (Some(print), all),
                    None => {
                        has.is_damaged = true;
                        bad += 1;
                    }
                }
            }
            read.has.push(has);
        }
        Ok(false)
    }

    /// How far the fingerprint of a split file is before this part. None for
    /// what isn't one, or when something before it wasn't there.
    fn before(&self, has: &Has, far: &SoFar) -> Option<Sha256> {
        let (whole, part) = (has.whole()?, has.held.part.as_ref()?);
        match part.start {
            0 => Some(Sha256::new()),
            start => go_on_from(far.get(&(whole, start))?),
        }
    }

    /// Which part of which file a piece begins with, so that the parts are read
    /// in order. What isn't one, or is damaged, comes first.
    pub(super) fn order(&self, name: &str) -> Done<Option<(u64, u64, Moment, u64)>> {
        let open = || Open::new(self.drive, name, self.keys);
        let mut open = match open().or_else(|_| open()) {
            Ok(open) => open,
            Err(error) => return self.is_it_damaged(error),
        };
        let begins = self.twice(name, &mut open, |open| {
            open.go_to(0)?;
            let mut reader = Reader::new(&mut *open);
            let own = |member: &Member| {
                let own = member.path.get(self.bundle.len() + 1..);
                own.map(<[u8]>::to_vec)
            };
            let first = reader.next()?.and_then(|first| own(&first));
            if first.is_none_or(|first| number_of(&first).is_none()) {
                return Ok(None);
            }
            let part = reader.next()?;
            Ok(part.and_then(|part| {
                let (number, start, of) = numbers(&own(&part)?)?;
                Some((number, of, part.modified, start))
            }))
        })?;
        Ok(begins.flatten())
    }
}

/// The number of a split file, when that's where its path is.
fn number_of(path: &[u8]) -> Option<u64> {
    let number = path.strip_prefix(b"parts/")?.strip_suffix(b"/path")?;
    let number = std::str::from_utf8(number).ok()?.parse().ok();
    number.filter(|number| *number < HIGHEST)
}

/// The number, the start and the size of the whole file.
fn numbers(path: &[u8]) -> Option<(u64, u64, u64)> {
    let path = std::str::from_utf8(path.strip_prefix(b"parts/")?).ok()?;
    let (number, part) = path.split_once('/')?;
    let (start, of) = part.split_once("-of-")?;
    Some((number.parse().ok()?, start.parse().ok()?, of.parse().ok()?))
}

/// None for what no save wrote.
fn has(member: &Member, path: &[u8], from: u64, at: u64, beside: Option<Beside>) -> Option<Has> {
    let (mut own, mut from, mut part) = (path.to_vec(), from, None);
    if path.starts_with(b"parts/") {
        let (number, start, of) = numbers(path)?;
        let beside = beside.filter(|beside| beside.number == number)?;
        let is_in_it = start.checked_add(member.size)? <= of;
        (is_in_it && member.is == Type::File).then_some(())?;
        (own, from) = (beside.path, beside.from);
        part = Some(Part {
            number,
            start,
            of,
            modified: None,
            whole: None,
        });
    }
    within(&own)?;
    let parts = own.split(|byte| *byte == b'/');
    let is_fine = !own.contains(&0)
        && parts
            .clone()
            .all(|part| !matches!(part, b"" | b"." | b".."));
    is_fine.then_some(())?;
    let (path, raw_path) = text(&own);
    Some(Has {
        held: Held {
            path,
            raw_path,
            what: match member.is {
                Type::File => What::File,
                Type::Folder => What::Folder,
                Type::Link => What::Link,
            },
            size: member.size,
            at,
            from: Some(from),
            sha256: None,
            changed: None,
            part,
        },
        modified: member.modified,
        link: (member.is == Type::Link).then(|| text(&member.link).0),
        is_damaged: false,
        so_far: None,
    })
}

/// A piece that was read, by name, and where that's written down.
pub(super) struct Was {
    name: String,
    file: PathBuf,
}

impl Was {
    pub(super) fn new(name: &str, folder: &Path) -> Self {
        Self {
            name: name.to_owned(),
            file: folder.join(format!("{name}.json")),
        }
    }

    pub(super) fn write(&self, read: &Through) -> Done<()> {
        write_private_json(&self.file, read)
    }

    /// None when that has to be read once more.
    pub(super) fn through(&self) -> Option<Through> {
        serde_json::from_slice(&fs::read(&self.file).ok()?).ok()
    }
}

/// What came of all the pieces of a bundle.
pub(super) struct Made {
    /// What the top of it is called. None when nothing says what was in it.
    pub(super) top: Option<String>,
    /// The oldest and the newest date of its pieces.
    pub(super) dates: Option<(String, String)>,
    /// Since when all of it was read.
    pub(super) read: String,
    /// The pieces that the drive doesn't give.
    pub(super) bad: Vec<String>,
}

/// Every path, and what there is of it. Equal ones are one, and when they
/// differ, all stay, and the later ones get another path.
#[derive(Default)]
struct Paths {
    /// What's the first for each path.
    first: HashMap<Key, Key>,
    /// What else there was for it.
    more: HashSet<(Key, Key)>,
    /// What's whole or named, by what it looked like.
    known: HashSet<Key>,
    /// The highest number that any path has for that.
    again: u64,
}

/// What a file looked like before anybody read it.
fn looks(path: &[u8], size: u64, modified: Moment) -> Key {
    Key::of(&[format!("{size} {modified:?} ").as_bytes(), path].concat())
}

impl Paths {
    /// The path that something whole gets. None when the same is there already.
    fn get(&mut self, path: &[u8], is: Key, looks: Key) -> Option<Vec<u8>> {
        self.known.insert(looks);
        let at = Key::of(path);
        match self.first.entry(at) {
            Slot::Vacant(first) => {
                first.insert(is);
                return Some(path.to_owned());
            }
            Slot::Occupied(first) if *first.get() == is => return None,
            Slot::Occupied(_) => {}
        }
        if !self.more.insert((at, is)) {
            return None;
        }
        self.again += 1;
        let number = format!("again/{}/", self.again);
        Some([number.as_bytes(), within(path)?].concat())
    }

    /// Whether there's no whole one that looked the same, and it isn't named
    /// yet. Something else with its path can be another version of it.
    fn is_lost(&mut self, looks: Key) -> bool {
        self.known.insert(looks)
    }

    fn knows(&mut self, path: &[u8]) {
        let number = path.strip_prefix(b"again/").and_then(|rest| {
            let number = rest.split(|byte| *byte == b'/').next()?;
            std::str::from_utf8(number).ok()?.parse().ok()
        });
        let number = number.filter(|number| *number < HIGHEST);
        self.again = self.again.max(number.unwrap_or(0));
    }
}

/// The same for two that are the same, whatever they're called.
fn print_of(has: &Has, whole: Option<&str>) -> Key {
    let held = &has.held;
    let is = whole.or(held.sha256.as_deref());
    let is = is.or(has.link.as_deref()).unwrap_or_default();
    Key::of(format!("{:?} {is}", held.what).as_bytes())
}

/// The parts of a split file, each with the piece that it's in.
type Parts = BTreeMap<u64, Vec<(String, Has)>>;

/// The ones that go from its start to its end. None when one of them is missing
/// or damaged, or when there are two that differ, because nobody could tell
/// which of them goes with the others.
fn all_of(size: u64, parts: &Parts) -> Option<Vec<&(String, Has)>> {
    let (mut to, mut all) = (0, Vec::new());
    while to < size {
        let is_whole = |(_, has): &&(String, Has)| {
            // An empty one would never end this.
            !has.is_damaged && has.held.size > 0
        };
        let mut whole = parts.get(&to)?.iter().filter(is_whole);
        let part = whole.next()?;
        let of = |(_, has): &(String, Has)| (has.held.size, has.held.sha256.clone());
        if whole.any(|other| of(other) != of(part)) {
            return None;
        }
        to += part.1.held.size;
        all.push(part);
    }
    (to == size).then_some(all)
}

fn entry(path: &[u8], has: &Has, size: u64, whole: Option<String>) -> Entry {
    let (path, raw_path) = text(within(path).unwrap_or(path));
    let (seconds, billionths) = has.modified;
    let modified = i32::try_from(billionths).ok();
    let modified = modified.and_then(|over| jiff::Timestamp::new(seconds, over).ok());
    Entry {
        id: 0,
        parent: None,
        kind: match has.held.what {
            What::File => kind::kind(&path),
            _ => Kind::Other,
        },
        path,
        raw_path,
        what: has.held.what,
        size: (has.held.what == What::File).then_some(size),
        stored: None,
        modified: modified.map(|at| at.to_string()),
        sha256: whole,
        offset: None,
        link: has.link.clone(),
        format: None,
        opened: None,
        same_as: None,
        problem: None,
        cut: false,
        behind_password: false,
    }
}

fn lost(path: &[u8], has: &Has, size: u64) -> Entry {
    Entry {
        problem: Some(Problem::Damaged),
        ..entry(path, has, size, None)
    }
}

/// Makes the list of a bundle from everything that was read of it, in `folder`.
/// None when one of the pieces has to be read again, or when it's stopped.
pub(super) fn make(folder: &Path, all_read: &[Was], stop: &AtomicBool) -> Done<Option<Made>> {
    let mut made = Made {
        top: None,
        dates: None,
        read: jiff::Timestamp::now().to_string(),
        bad: Vec::new(),
    };
    let (mut paths, mut splits) = (Paths::default(), BTreeMap::<Whole, Parts>::new());
    let (mut broken, mut lists) = (0, Vec::new());
    for was in all_read {
        let Some(read) = was.through() else {
            crate::disk::remove(&was.file)?;
            return Ok(None);
        };
        broken += u64::from(read.is_broken);
        if read.is_bad() {
            made.bad.push(was.name.clone());
        }
        made.read = made.read.min(read.read.clone());
        if let Some(at) = &read.modified {
            let (from, to) = made.dates.get_or_insert_with(|| (at.clone(), at.clone()));
            *from = std::mem::take(from).min(at.clone());
            *to = std::mem::take(to).max(at.clone());
        }
        if read.is_list {
            lists.push(read.piece(&was.name, Vec::new()));
        }
        for has in read.has {
            paths.knows(&has.held.path());
            if let Some((whole, part)) = has.whole().zip(has.held.part.as_ref()) {
                let parts = splits.entry(whole).or_default();
                let start = part.start;
                let there = parts.entry(start).or_default();
                there.push((was.name.clone(), has));
            }
        }
    }
    // One that could only be read after the ones behind it has no fingerprint
    // of everything up to there, and neither do those.
    let mut is_out_of_order = false;
    for ((_, size, ..), parts) in &splits {
        let all = all_of(*size, parts).unwrap_or_default();
        for (name, _) in all.iter().filter(|(_, has)| has.so_far.is_none()) {
            for was in all_read.iter().filter(|was| was.name == *name) {
                crate::disk::remove(&was.file)?;
            }
            is_out_of_order = true;
        }
    }
    if is_out_of_order {
        return Ok(None);
    }
    let mut list = Gathered::begin(folder)?;
    // Each part is alone in its piece.
    let mut holds: HashMap<String, Held> = HashMap::new();
    let (mut halves, mut lost_top) = (Vec::new(), None);
    for (number, ((_, size, modified, path), parts)) in (1..).zip(&splits) {
        let Some(first) = parts.values().flatten().next() else {
            continue;
        };
        let whole = all_of(*size, parts).and_then(|all| {
            let print = go_on_from(all.last()?.1.so_far.as_deref()?)?;
            Some((all, hex(&print.finalize())))
        });
        let looks = looks(path, *size, *modified);
        let Some((all, print)) = whole else {
            halves.push((path, &first.1, *size, looks));
            continue;
        };
        made.top = made.top.take().or_else(|| top_of(path));
        let Some(path) = paths.get(path, print_of(&first.1, Some(&print)), looks) else {
            continue;
        };
        list.entry(entry(&path, &first.1, *size, Some(print.clone())), false)?;
        list.has_file(*size);
        for (at, (name, has)) in all.iter().enumerate() {
            let mut held = at_path(&has.held, &path);
            if let Some(part) = &mut held.part {
                part.number = number;
                part.whole = (at + 1 == all.len()).then(|| print.clone());
            }
            holds.insert(name.clone(), held);
        }
    }
    for was in all_read {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let Some(read) = was.through().filter(|read| !read.is_list) else {
            continue;
        };
        let mut own: Vec<_> = holds.remove(&was.name).into_iter().collect();
        for has in &read.has {
            if has.held.part.is_some() || has.is_damaged {
                continue;
            }
            let path = has.held.path();
            let looks = looks(&path, has.held.size, has.modified);
            let Some(path) = paths.get(&path, print_of(has, None), looks) else {
                continue;
            };
            let (size, print) = (has.held.size, has.held.sha256.clone());
            made.top = made.top.take().or_else(|| top_of(&path));
            list.entry(entry(&path, has, size, print), false)?;
            if has.held.what == What::File {
                list.has_file(size);
            }
            own.push(at_path(&has.held, &path));
        }
        list.piece(&read.piece(&was.name, own))?;
    }
    // Only now is it known what there's no whole one of.
    for (path, has, size, looks) in halves {
        if paths.is_lost(looks) {
            lost_top = lost_top.or_else(|| top_of(path));
            list.entry(lost(path, has, size), true)?;
        }
    }
    for was in all_read {
        let read = was.through().into_iter().flat_map(|read| read.has);
        for has in read.filter(|has| has.is_damaged && has.held.part.is_none()) {
            let path = has.held.path();
            if paths.is_lost(looks(&path, has.held.size, has.modified)) {
                lost_top = lost_top.or_else(|| top_of(&path));
                list.entry(lost(&path, &has, has.held.size), true)?;
            }
        }
    }
    made.top = made.top.or(lost_top);
    let saved = made.dates.as_ref().map(|(_, to)| to.clone());
    list.finish(saved.unwrap_or_else(|| made.read.clone()), lists, broken)?;
    Ok((!stop.load(Ordering::Relaxed)).then_some(made))
}

fn top_of(path: &[u8]) -> Option<String> {
    let top = within(path)?.split(|byte| *byte == b'/').next()?;
    Some(String::from_utf8_lossy(top).into_owned())
}

fn at_path(held: &Held, path: &[u8]) -> Held {
    let (path, raw_path) = text(path);
    Held {
        path,
        raw_path,
        ..held.clone()
    }
}
