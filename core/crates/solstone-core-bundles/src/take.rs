// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Takes a file out of a bundle again, however deep it's in there. What comes
//! out is what the list has, byte for byte, or nothing.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use sha2::Digest;
use solstone_core_journal_io::lease::{FileLease, LeaseOptions, acquire_file_lease};

use crate::batch::FIRST;
use crate::decode::Decoder;
use crate::disk::Step;
use crate::entry::{Entry, Format, What};
use crate::intake::Whereabouts;
use crate::keys::Keys;
use crate::limits::Limits;
use crate::meter::{Meter, Signal, hex};
use crate::place::Drive;
use crate::read::Content;
use crate::readat::{Bytes, Cursor, FileBytes, part};
use crate::save::{Hashed, Names};
use crate::saved::{self, Piece};
use crate::scratch::Scratch;
use crate::seal::{self, Secret};
use crate::tarball::{Feed, Tar};
use crate::walk;
use crate::workspace::{
    Done, Rest, StoredPath, WorkError, Workspace, create_private, is_folder, signed,
};
use crate::zipfile::Directory;

const TAKEN: &str = "taken";
/// What stays free on the journal's disk, beyond what it keeps for itself.
const SPARE: u64 = 1 << 30;

/// A file in a bundle's list, with everything around it.
#[derive(Debug, Clone)]
pub struct Sought {
    bundle: String,
    /// From the outside in. The last one is the file itself.
    chain: Vec<Entry>,
    /// Where the outermost one is in the source. None once it's saved.
    source: Option<PathBuf>,
}

impl Sought {
    pub fn file(&self) -> Option<&Entry> {
        self.chain.last()
    }

    /// The names of what it's in, outermost first.
    pub fn around(&self) -> Vec<&str> {
        let around = self
            .chain
            .split_last()
            .map_or(&[][..], |(_, around)| around);
        around.iter().map(|entry| entry.path.as_str()).collect()
    }

    /// The file itself, when it's just lying there.
    pub fn in_place(&self) -> Option<&Path> {
        let source = self.source.as_deref();
        source.filter(|_| self.chain.len() == 1)
    }
}

/// Where files go that are only taken out to be looked at, or on their way into
/// an import. One user at a time, and it's emptied before and after.
pub struct Taken<'w> {
    workspace: &'w Workspace<'w>,
    _lease: FileLease,
}

impl Taken<'_> {
    pub fn path(&self, name: &str) -> PathBuf {
        self.workspace.folder.join(TAKEN).join(name)
    }

    /// Makes an empty file there. One with that name is made empty again.
    pub fn file(&self, name: &str) -> io::Result<(PathBuf, File)> {
        let path = self.path(name);
        let mut options = File::options();
        options.read(true).write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        Ok((path.clone(), options.open(path)?))
    }
}

impl Drop for Taken<'_> {
    fn drop(&mut self) {
        // Whoever comes next does it again.
        let _ = self.workspace.remove_taken();
    }
}

impl Workspace<'_> {
    pub fn taken(&self) -> Done<Taken<'_>> {
        self.not_through_a_link()?;
        create_private(&self.folder)?;
        let lease = self.taking()?.ok_or(WorkError::Busy)?;
        self.remove_taken()?;
        create_private(&self.folder.join(TAKEN))?;
        Ok(Taken {
            workspace: self,
            _lease: lease,
        })
    }

    fn taking(&self) -> Done<Option<FileLease>> {
        acquire_file_lease(self.folder.join("taking"), LeaseOptions::default())
            .map_err(|error| io::Error::other(error.to_string()).into())
    }

    fn remove_taken(&self) -> Done<()> {
        match is_folder(&self.folder.join(TAKEN)) {
            true => self.remove(&self.folder.join(TAKEN)),
            false => Ok(()),
        }
    }

    /// Removes what a crash left there, unless someone's using it.
    pub(crate) fn clear_taken(&self) -> Done<()> {
        if is_folder(&self.folder.join(TAKEN))
            && let Some(_lease) = self.taking()?
        {
            self.remove_taken()?;
        }
        Ok(())
    }

    /// Whether what's looked for is where it was, when it's just lying there.
    pub fn is_in_place(&self, sought: &Sought) -> Done<()> {
        match sought.in_place() {
            Some(path) => self.open_source(&sought.bundle, path).map(drop),
            None => Err(WorkError::SourceGone),
        }
    }

    /// Goes through a finished list, one line after the other.
    pub fn each(&self, bundle: &str, see: &mut dyn FnMut(&Content)) -> Done<()> {
        let (list, _) = self.list_of(bundle)?;
        for content in contents(&list)? {
            self.goes_on()?;
            see(&content?);
        }
        Ok(())
    }

    /// The files of some saved bundles that another one has nowhere, however
    /// deep. One whose record is damaged isn't in there, because nobody can tell.
    pub fn not_in(&self, bundles: &[String], other: &str) -> Done<HashMap<String, Vec<String>>> {
        let print = |content: &Content| {
            let is = content.entry.sha256.as_ref()?;
            (!content.not_saved).then(|| saved::print(Some(is)))
        };
        let own = |content: &Content| print(content).filter(|_| content.entry.parent.is_none());
        // All of them in one go, because the other one can be as large as all
        // of these.
        let (mut lacking, mut missing) = (HashSet::new(), HashMap::new());
        let whole = bundles
            .iter()
            .filter_map(|bundle| match self.is_whole(bundle) {
                Ok(()) => Some(Ok(bundle)),
                Err(WorkError::Damaged) => None,
                Err(error) => Some(Err(error)),
            });
        let mut bundles = whole.peekable();
        if bundles.peek().is_none() {
            return Ok(missing);
        }
        // Before the rest of them is read for nothing.
        self.is_whole(other)?;
        for bundle in bundles {
            let bundle = bundle?;
            self.each(bundle, &mut |content| lacking.extend(own(content)))?;
            missing.insert(bundle.clone(), Vec::new());
        }
        self.each(other, &mut |content| {
            if let Some(is) = print(content) {
                lacking.remove(&is);
            }
        })?;
        for (bundle, files) in &mut missing {
            self.each(bundle, &mut |content| {
                if own(content).is_some_and(|is| lacking.contains(&is)) {
                    files.push(content.entry.path.clone());
                }
            })?;
        }
        Ok(missing)
    }

    /// That nothing of a saved bundle's list went missing.
    fn is_whole(&self, bundle: &str) -> Done<()> {
        let list = self.open_whole(bundle, FIRST, "contents", |batch| &batch.contents);
        list.map(drop)
    }

    /// Finds files in a finished list, by their numbers. What isn't a file, or
    /// was never read to its end, isn't found.
    pub fn seek(&self, bundle: &str, files: &HashSet<u64>) -> Done<HashMap<u64, Sought>> {
        let (list, mut names) = self.list_of(bundle)?;
        let (mut wanted, mut found) = (files.clone(), HashMap::new());
        let mut lie = HashMap::new();
        // What's around a file comes after it.
        for content in contents(&list)? {
            self.goes_on()?;
            let Content { entry, not_saved } = content?;
            let (id, is_top) = (entry.id, entry.parent.is_none());
            let is_wanted = wanted.remove(&id);
            // Where one lies can take all the ones before it.
            let item = names.as_mut().filter(|_| is_top);
            let entry = match item.map(|names| names.item(entry.clone())) {
                Some(item) if is_wanted => {
                    lie.insert(id, item.file);
                    entry
                }
                _ => entry,
            };
            let is_there = entry.what == What::File && entry.sha256.is_some() && !not_saved;
            if is_wanted && is_there {
                wanted.extend(entry.parent);
                found.insert(id, entry);
            }
        }
        let sought = |id: &u64| {
            let mut chain = vec![found.get(id)?.clone()];
            while let Some(parent) = chain.last()?.parent {
                chain.push(found.get(&parent)?.clone());
            }
            let source = match (&names, lie.get(&chain.last()?.id)) {
                (Some(_), at) => Some(at?.clone()?),
                (None, _) => None,
            };
            chain.reverse();
            let bundle = bundle.to_owned();
            Some((
                *id,
                Sought {
                    bundle,
                    chain,
                    source,
                },
            ))
        };
        Ok(files.iter().filter_map(sought).collect())
    }

    /// Writes a file of a finished list into this one, which is made empty
    /// first. After an error, what's in there is of no use.
    pub fn take(&self, bundle: &str, file: u64, to: &File) -> Done<Entry> {
        let mut is_file = false;
        self.each(bundle, &mut |content| {
            is_file |= content.entry.id == file && content.entry.what == What::File;
        })?;
        if !is_file {
            return Err(WorkError::NoSuchFile);
        }
        let sought = self.seek(bundle, &[file].into())?;
        let mut done = Err(WorkError::NotReadable);
        let open = &mut |_: &Entry| to.try_clone();
        let taken = &mut |entry: &Entry, file: Done<File>| done = file.map(|_| entry.clone());
        self.take_all(bundle, sought.into_values(), open, taken)?;
        done
    }

    /// The same for many, wherever they are. Whatever is around them is only
    /// read once. `open` gives an empty file for each, and can be asked again
    /// for the same one, and `taken` gets it back when it's right, or why it
    /// isn't there. Only what stops all of it is an error here.
    pub fn take_all(
        &self,
        bundle: &str,
        files: impl IntoIterator<Item = Sought>,
        open: &mut dyn FnMut(&Entry) -> io::Result<File>,
        taken: &mut dyn FnMut(&Entry, Done<File>),
    ) -> Done<()> {
        create_private(&self.folder)?;
        let mut sources = HashMap::new();
        let mut outermost = Vec::new();
        // In the order they're read in. When a stream has two with one name,
        // the first that comes is the first that's looked for.
        let mut files: Vec<_> = files.into_iter().collect();
        files.sort_by_key(|file| file.file().map(|entry| entry.id));
        for file in files {
            if let Some(outer) = file.chain.first() {
                sources.insert(outer.id, file.source);
            }
            Wanted::add(&mut outermost, file.chain);
        }
        for wanted in outermost {
            self.goes_on()?;
            let source = sources.remove(&wanted.entry.id).flatten();
            let mut way = Way {
                workspace: self,
                meter: Meter::new(&Limits::with_scratch(0), Arc::clone(&self.stop)),
                limits: Limits::with_scratch(0),
                scratch: Scratch::new(self.folder.clone(), &Limits::with_scratch(0)),
                open,
                taken,
                got: HashSet::new(),
            };
            if let Err(error) = way.begin(bundle, &wanted, source.as_deref()) {
                self.goes_on()?;
                way.give_up(&wanted, &|| match &error {
                    WorkError::NoRoom(needs) => WorkError::NoRoom(*needs),
                    WorkError::PlaceGone => WorkError::PlaceGone,
                    WorkError::PlaceIsAnother => WorkError::PlaceIsAnother,
                    WorkError::SourceGone => WorkError::SourceGone,
                    WorkError::KeyNotConfirmed => WorkError::KeyNotConfirmed,
                    WorkError::KeysNeedAnotherKey => WorkError::KeysNeedAnotherKey,
                    WorkError::Damaged => WorkError::Damaged,
                    WorkError::Workspace(error) => WorkError::Workspace(error.kind().into()),
                    // Either it reads as something else now, or it doesn't read.
                    _ => WorkError::FileChanged,
                });
            }
        }
        Ok(())
    }

    /// Whether this much can be written, and still leave the journal its own.
    fn has_room_for(&self, bytes: u64) -> Done<u64> {
        let needs = bytes.saturating_add(SPARE);
        let spare = self.room.spare()?;
        match spare >= signed(needs) {
            true => Ok(spare.unsigned_abs() - needs),
            false => Err(WorkError::NoRoom(needs)),
        }
    }

    /// Where the lines are, and how to tell what's where in the source as long
    /// as that has it.
    fn list_of(&self, bundle: &str) -> Done<(PathBuf, Option<Names>)> {
        if self.has_batch(bundle, FIRST) {
            let list = self.batch_folder(bundle, FIRST).join("contents");
            return Ok((list, None));
        }
        self.known(bundle)?;
        let job = self.job(bundle)?;
        if job.rest != Rest::Listed {
            return Err(WorkError::NotListed);
        }
        let source = job.source().ok_or(WorkError::Damaged)?;
        let list = self.folder.join(bundle).join("entries.jsonl");
        Ok((list, Some(Names::new(&source))))
    }

    fn goes_on(&self) -> Done<()> {
        match self.stop.load(Ordering::Relaxed) {
            true => Err(stopped().into()),
            false => Ok(()),
        }
    }

    fn open_source(&self, bundle: &str, file: &Path) -> Done<File> {
        let job = self.job(bundle)?;
        let source = job.source().ok_or(WorkError::Damaged)?;
        let drives: Vec<_> = job.drives.iter().map(StoredPath::path).collect();
        let is_there = || Whereabouts::of(&source, &drives).is_ok_and(|at| at.still_there());
        match walk::open(file) {
            Ok((file, _)) if is_there() => Ok(file),
            _ if !is_there() => Err(WorkError::SourceGone),
            _ => Err(WorkError::FileChanged),
        }
    }

    /// Reads a file that was at the top of a source from whatever place has it.
    fn read_from_a_place(&self, bundle: &str, file: &Entry, to: &mut File) -> Done<()> {
        // By its fingerprint, since two files can have had the same name.
        let (mut splits, mut has) = (HashMap::<u64, Vec<(Piece, usize)>>::new(), None);
        for piece in self.pieces_of(bundle, FIRST)? {
            let piece = piece?;
            let is_it = |held: &crate::saved::Held| {
                held.what == What::File && held.whole() == file.sha256.as_ref()
            };
            if let Some(split) = piece.holds.first().and_then(|held| held.part.as_ref()) {
                let number = split.number;
                has = has.or(is_it(&piece.holds[0]).then_some(Ok(number)));
                splits.entry(number).or_default().push((piece, 0));
            } else if has.is_none()
                && let Some(at) = piece.holds.iter().position(is_it)
            {
                has = Some(Err((piece, at)));
            }
        }
        let mut parts = match has {
            Some(Ok(number)) => splits.remove(&number).unwrap_or_default(),
            Some(Err(one)) => vec![one],
            None => return Err(WorkError::Damaged),
        };
        parts.sort_by_key(|(piece, at)| {
            let part = piece.holds[*at].part.as_ref();
            part.map_or(0, |part| part.start)
        });
        let key = self.recovery.key()?.ok_or(WorkError::KeyNotConfirmed)?;
        let secret = Secret::new(&key);
        let mut places = self.places_on_record()?;
        places.retain(|place| place.holds.contains_key(bundle));
        // One that's known to lack something can still have this, and so can one
        // that was lost.
        let is_full = |hold: &crate::place::Hold| hold.full;
        places.sort_by_key(|place| {
            let is_full = place.holds[bundle].values().all(is_full);
            (place.lost.is_some(), !is_full)
        });
        let mut why = WorkError::PlaceGone;
        for mut place in places {
            let drive = match self.find(&mut place, &secret) {
                Ok(drive) => drive,
                Err(WorkError::PlaceGone) => continue,
                Err(error) => {
                    self.couldnt_read(&place, &error)?;
                    why = error;
                    continue;
                }
            };
            let keys = match self.own_keys(&secret)? {
                Some(keys) if keys.has(bundle) => keys,
                _ => drive.keys(&secret)?.unwrap_or_default(),
            };
            for _ in 0..2 {
                self.goes_on()?;
                let mut to = Hashed::new(empty(to)?);
                let read = parts
                    .iter()
                    .try_for_each(|(piece, at)| drive.pour(bundle, piece, *at, &keys, &mut to));
                if read.is_ok() && Some(&hex(&to.sha256.finalize())) == file.sha256.as_ref() {
                    return Ok(());
                }
                why = match drive.still_there() {
                    true => WorkError::FileChanged,
                    false => WorkError::PlaceGone,
                };
            }
        }
        Err(why)
    }
}

impl Drive<'_> {
    /// Writes one of the things in a piece.
    fn pour(
        &self,
        bundle: &str,
        piece: &Piece,
        at: usize,
        keys: &Keys,
        to: &mut dyn Write,
    ) -> io::Result<()> {
        let wrong = || io::Error::from(io::ErrorKind::InvalidData);
        let path = self.piece(&piece.name)?;
        self.disks.step(Step::Read, &path)?;
        let (file, _) = walk::open(&path)?;
        let sealed = BufReader::with_capacity(1 << 20, file);
        let mut opened = seal::open_with(&keys.of(bundle), sealed)?;
        let held = piece.holds.get(at).ok_or_else(wrong)?;
        let before = io::copy(&mut Read::take(&mut opened, held.at), &mut io::sink())?;
        let there = io::copy(&mut Read::take(&mut opened, held.size), to)?;
        match (before, there) == (held.at, held.size) {
            true => Ok(()),
            false => Err(wrong()),
        }
    }
}

/// Something that's looked for, with what's looked for in it.
struct Wanted {
    entry: Entry,
    itself: bool,
    inside: Vec<Self>,
}

impl Wanted {
    fn add(among: &mut Vec<Self>, chain: Vec<Entry>) {
        let mut among = among;
        let mut chain = chain.into_iter().peekable();
        while let Some(entry) = chain.next() {
            let known = among.iter().position(|wanted| wanted.entry.id == entry.id);
            let at = known.unwrap_or(among.len());
            if known.is_none() {
                among.push(Self {
                    entry,
                    itself: false,
                    inside: Vec::new(),
                });
            }
            among[at].itself |= chain.peek().is_none();
            among = &mut among[at].inside;
        }
    }

    fn each<'w>(&'w self, see: &mut dyn FnMut(&'w Entry)) {
        if self.itself {
            see(&self.entry);
        }
        self.inside.iter().for_each(|wanted| wanted.each(see));
    }
}

/// Bytes that can be read anywhere, or only once.
enum Inner<'r> {
    Lies(Bytes),
    Comes(&'r mut dyn Read),
}

/// The way in, from one container to the next.
struct Way<'w> {
    workspace: &'w Workspace<'w>,
    meter: Rc<Meter>,
    limits: Limits,
    scratch: Scratch,
    open: &'w mut dyn FnMut(&Entry) -> io::Result<File>,
    taken: &'w mut dyn FnMut(&Entry, Done<File>),
    /// What was handed over, or won't be.
    got: HashSet<u64>,
}

impl Way<'_> {
    /// Gets hold of the outermost file, and goes in from there.
    fn begin(&mut self, bundle: &str, wanted: &Wanted, source: Option<&Path>) -> Done<()> {
        let size = wanted.entry.size.unwrap_or(0);
        let outside = match source {
            Some(source) => self.workspace.open_source(bundle, source)?,
            None => {
                self.workspace.has_room_for(size)?;
                let mut to = match wanted.inside.is_empty() {
                    true => (self.open)(&wanted.entry)?,
                    false => tempfile::tempfile_in(&self.workspace.folder)?,
                };
                self.workspace
                    .read_from_a_place(bundle, &wanted.entry, &mut to)?;
                if wanted.inside.is_empty() {
                    self.hand_over(&wanted.entry, Ok(to));
                    return Ok(());
                }
                to
            }
        };
        let left = self.workspace.has_room_for(0)?;
        self.limits = Limits::with_scratch(left / 4 * 3 + SPARE / 2);
        self.meter = Meter::new(&self.limits, Arc::clone(&self.workspace.stop));
        self.scratch = Scratch::new(self.workspace.folder.clone(), &self.limits);
        let length = outside.metadata()?.len();
        let bytes: Bytes = Rc::new(FileBytes::new(outside, length));
        let gone_in = self.member(Inner::Lies(bytes), wanted);
        if self.meter.stopped() {
            return Err(stopped().into());
        }
        self.tried(gone_in, wanted)?;
        self.give_up(wanted, &|| WorkError::FileChanged);
        Ok(())
    }

    fn hand_over(&mut self, entry: &Entry, file: Done<File>) {
        if self.got.insert(entry.id) {
            (self.taken)(entry, file);
        }
    }

    /// Says why, for everything in here that didn't turn up.
    fn give_up(&mut self, wanted: &Wanted, why: &dyn Fn() -> WorkError) {
        let mut left = Vec::new();
        wanted.each(&mut |entry| left.push(entry));
        for entry in left {
            self.hand_over(entry, Err(why()));
        }
    }

    fn is_done(&self, wanted: &Wanted) -> bool {
        let mut done = true;
        wanted.each(&mut |entry| done &= self.got.contains(&entry.id));
        done
    }

    /// Something with the right name. Whether it's the right one shows in the
    /// fingerprints of what comes out.
    fn member(&mut self, inner: Inner<'_>, wanted: &Wanted) -> io::Result<()> {
        let size = wanted.entry.size.unwrap_or(0);
        if wanted.inside.is_empty() {
            return match inner {
                Inner::Lies(bytes) => {
                    let mut from = Cursor::new(&bytes, 0, &self.meter);
                    self.write(&mut from, &wanted.entry)
                }
                Inner::Comes(from) => self.write(from, &wanted.entry),
            };
        }
        let bytes = match inner {
            Inner::Lies(bytes) => bytes,
            Inner::Comes(from) => {
                let from = &mut from.take(size.saturating_add(1));
                self.scratch.hold(from, &self.meter)?
            }
        };
        if bytes.len() != size {
            return Ok(());
        }
        if wanted.itself {
            let mut from = Cursor::new(&bytes, 0, &self.meter);
            self.write(&mut from, &wanted.entry)?;
        }
        let level = self.meter.enter(&self.limits, size);
        let gone_in = match wanted.entry.format {
            Some(Format::Zip) => self.zip(&bytes, &wanted.inside),
            Some(Format::Tar) => {
                let mut tar = Tar::new(Feed::Bytes(bytes), &self.meter);
                self.tar(&mut tar, &wanted.inside)
            }
            Some(Format::Other) | None => Ok(()),
            Some(format) => self.compressed(&bytes, format, wanted),
        };
        self.meter.leave(level);
        gone_in
    }

    fn write(&mut self, from: &mut dyn Read, entry: &Entry) -> io::Result<()> {
        if self.got.contains(&entry.id) {
            return Ok(());
        }
        let size = entry.size.unwrap_or(0);
        if let Err(error) = self.workspace.has_room_for(size) {
            self.hand_over(entry, Err(error));
            return Ok(());
        }
        let mut file = (self.open)(entry)?;
        let mut to = Hashed::new(empty(&mut file)?);
        // One byte more is enough to know that it isn't it.
        io::copy(&mut from.take(size.saturating_add(1)), &mut to)?;
        let is = Some(hex(&to.sha256.finalize()));
        if to.length == size && is == entry.sha256 {
            self.hand_over(entry, Ok(file));
        }
        Ok(())
    }

    /// Goes on after one that couldn't be read, unless nothing can be.
    fn tried(&mut self, tried: io::Result<()>, wanted: &Wanted) -> io::Result<()> {
        let Err(error) = tried else {
            return Ok(());
        };
        let signal = self.meter.take_signal();
        if self.meter.stopped() {
            return Err(error);
        }
        if signal == Some(Signal::NoRoom) {
            let size = wanted.entry.size.unwrap_or(0);
            self.give_up(wanted, &|| WorkError::NoRoom(size.saturating_add(SPARE)));
        }
        Ok(())
    }

    fn zip(&mut self, bytes: &Bytes, inside: &[Wanted]) -> io::Result<()> {
        let names = Named::of(inside);
        let mut directory = Directory::open(bytes, &self.meter)?;
        while let Some(member) = directory.next()? {
            if member.what != What::File || member.locked {
                continue;
            }
            for wanted in names.like(&member.path, member.raw_path.as_deref()) {
                if self.is_done(wanted) {
                    continue;
                }
                let tried = directory.contents_of(&member).and_then(|found| {
                    let packed = part(bytes, found.start, member.stored);
                    if member.method == 0 {
                        return self.member(Inner::Lies(packed), wanted);
                    }
                    let from = Cursor::new(&packed, 0, &self.meter);
                    let (method, size) = (member.method, member.size);
                    let limits = self.limits.clone();
                    let mut from = Decoder::zip_entry(method, from, size, &limits, &self.meter)?;
                    self.member(Inner::Comes(&mut from), wanted)
                });
                self.tried(tried, wanted)?;
            }
            if inside.iter().all(|wanted| self.is_done(wanted)) {
                break;
            }
        }
        Ok(())
    }

    fn tar(&mut self, tar: &mut Tar<'_>, inside: &[Wanted]) -> io::Result<()> {
        let names = Named::of(inside);
        while let Some(member) = tar.next()? {
            let path = String::from_utf8_lossy(&member.raw_path);
            let odd = std::str::from_utf8(&member.raw_path).is_err();
            let raw = odd.then_some(member.raw_path.as_slice());
            let is_file = member.what == What::File && !member.sparse;
            // What comes out of a stream comes once.
            let mut like = names.like(&path, raw).filter(|_| is_file);
            if let Some(wanted) = like.find(|wanted| !self.is_done(wanted)) {
                let tried = match tar.in_place(&member) {
                    Some(bytes) => self.member(Inner::Lies(bytes), wanted),
                    None => self.member(Inner::Comes(&mut tar.contents(&member)), wanted),
                };
                self.tried(tried, wanted)?;
            }
            if inside.iter().all(|wanted| self.is_done(wanted)) {
                break;
            }
            tar.pass()?;
        }
        Ok(())
    }

    /// One compressed stream: a tar, or a single file.
    fn compressed(&mut self, bytes: &Bytes, format: Format, wanted: &Wanted) -> io::Result<()> {
        let (packed, is_tar) = match format {
            Format::TarGzip => (Format::Gzip, true),
            Format::TarBzip2 => (Format::Bzip2, true),
            Format::TarXz => (Format::Xz, true),
            Format::TarZstd => (Format::Zstd, true),
            format => (format, false),
        };
        let from = Cursor::new(bytes, 0, &self.meter);
        let limits = self.limits.clone();
        let mut stream = Decoder::stream(packed, from, bytes.len(), &limits, &self.meter)?;
        if is_tar {
            let mut tar = Tar::new(Feed::Stream(&mut stream), &self.meter);
            return self.tar(&mut tar, &wanted.inside);
        }
        // There's only the one.
        match wanted.inside.first() {
            Some(inside) => self.member(Inner::Comes(&mut stream), inside),
            None => Ok(()),
        }
    }
}

/// What's looked for in one container, by name. Some have the same.
struct Named<'w>(HashMap<&'w str, Vec<&'w Wanted>>);

impl<'w> Named<'w> {
    fn of(inside: &'w [Wanted]) -> Self {
        let mut names = HashMap::<_, Vec<_>>::new();
        for wanted in inside {
            names.entry(&*wanted.entry.path).or_default().push(wanted);
        }
        Self(names)
    }

    fn like(&self, path: &str, raw: Option<&[u8]>) -> impl Iterator<Item = &'w Wanted> {
        let raw = raw.map(hex);
        let like = self.0.get(path).into_iter().flatten().copied();
        like.filter(move |wanted| wanted.entry.raw_path == raw)
    }
}

fn empty(file: &mut File) -> io::Result<&mut File> {
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    Ok(file)
}

fn stopped() -> io::Error {
    io::ErrorKind::Interrupted.into()
}

fn contents(list: &Path) -> io::Result<impl Iterator<Item = io::Result<Content>>> {
    let list = BufReader::with_capacity(1 << 20, File::open(list)?);
    let content = |line: io::Result<Vec<u8>>| Ok(serde_json::from_slice(&line?)?);
    Ok(list.split(b'\n').map(content))
}
