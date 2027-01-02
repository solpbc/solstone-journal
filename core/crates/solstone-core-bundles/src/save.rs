// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Saving a listed bundle to a place.
//!
//! A piece only counts once the drive gave it back and what came out is what
//! was sealed. The bundle only leaves the workspace when that's true of every
//! piece, of its list and of its key. Until then, whatever is on the drive is
//! known by name, and can be carried on with or removed.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use age::stream::StreamWriter;
use sha2::digest::common::hazmat::{SerializableState, SerializedState};
use sha2::{Digest, Sha256};

use crate::batch::Printed;
use crate::check::is_an_answer;
use crate::disk::{self, Disks, PastCache, Step};
use crate::entry::{Entry, Problem, What};
use crate::insides::Lengths;
use crate::intake::Sources;
use crate::keys::Keys;
use crate::list::Source;
use crate::meter::{hex, sha256};
use crate::piece::{Member, Reader, Type, Writer};
use crate::place::{Drive, Place, Trouble};
use crate::saved::{
    Changed, Held, Key, Line, Log, Open, Part, Piece, Print, State, There, bytes, print, text,
};
use crate::seal::{self, Secret};
use crate::walk::{open, rfc3339};
use crate::workspace::{
    Done, Job, LEFT, Left, Lines, Named, Pause, Progress, Rest, Saving, WORKING, Wait, WorkError,
    Workspace, new_id, no_room, signed,
};

const MIB: u64 = 1 << 20;
const CHUNK: usize = 1 << 20;
/// The two empty blocks at the end of a tar.
const END: u64 = 1024;
/// How often everything is looked at again when something was wrong.
const ROUNDS: usize = 3;
/// How often at all. Moving something out of a piece and removing that piece
/// takes two of them.
const MOST_ROUNDS: usize = 4 * ROUNDS;

/// How things are cut up.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sizes {
    /// The most that goes into a piece.
    pub(crate) piece: u64,
    /// A file above this gets pieces of its own. Up to this, it's read into
    /// memory first, so that one that goes wrong costs nothing else.
    pub(crate) alone: u64,
    /// The most files in a piece.
    pub(crate) most: usize,
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            piece: 256 * MIB,
            alone: 16 * MIB,
            most: 10_000,
        }
    }
}

/// Why a save stops before its end.
#[derive(Debug)]
pub(crate) enum Halt {
    /// It rests like this, and can be carried on.
    Rest(Rest),
    Work(WorkError),
}

impl<E: Into<WorkError>> From<E> for Halt {
    fn from(error: E) -> Self {
        Self::Work(error.into())
    }
}

pub(crate) type Ran<T> = Result<T, Halt>;

/// Something at the top of a source, and where it goes in a piece.
pub(crate) struct Item {
    pub(crate) key: Key,
    pub(crate) path: Vec<u8>,
    pub(crate) entry: Entry,
    pub(crate) listed: Print,
    /// None when its name can't be made into a path here.
    pub(crate) file: Option<PathBuf>,
}

/// Works out where what's listed goes. Several files that were handed over
/// can have one name.
pub(crate) struct Names {
    source: Source,
    given: usize,
    /// What it's called there. A whole drive has no name of its own.
    top: Vec<u8>,
    seen: HashSet<String>,
    again: u64,
    folder: String,
}

impl Names {
    pub(crate) fn new(source: &Source) -> Self {
        Self {
            source: source.clone(),
            given: 0,
            top: Vec::new(),
            seen: HashSet::new(),
            again: 0,
            folder: "files".to_owned(),
        }
    }

    /// Only for what's at the top, and in the list's order.
    pub(crate) fn item(&mut self, entry: Entry) -> Item {
        let raw = entry.raw_path.as_deref().map(crate::saved::bytes);
        let own = raw.flatten().unwrap_or_else(|| entry.path.clone().into());
        let (file, own) = match &self.source {
            Source::Folder(folder) => (joined(folder, &own), own),
            Source::Files(files) => {
                let name = |at: usize| files.get(at).map(|file| name_of(file));
                if name(self.given).is_some_and(|name| name == own) {
                    self.given += 1;
                    let named = !own.is_empty() && !own.ends_with(b"/") && !own.ends_with(b"\\");
                    self.top = if named {
                        own.clone()
                    } else {
                        b"drive".to_vec()
                    };
                    // Many computers take `A.jpg` and `a.jpg` for one file.
                    let top = String::from_utf8_lossy(&self.top).to_lowercase();
                    if !self.seen.insert(top) {
                        self.again += 1;
                        self.folder = format!("again/{}", self.again);
                    } else {
                        self.folder = "files".to_owned();
                    }
                }
                let at = self.given.saturating_sub(1);
                let top = name(at).unwrap_or_default();
                let rest = own.strip_prefix(&top[..]).unwrap_or_default();
                let rest = rest.strip_prefix(b"/").unwrap_or(rest);
                let file = files.get(at).and_then(|file| joined(file, rest));
                let own = match rest {
                    b"" => self.top.clone(),
                    rest => [&self.top[..], b"/", rest].concat(),
                };
                (file, own)
            }
        };
        let path = [self.folder.as_bytes(), b"/", &own].concat();
        Item {
            key: Key::of(&path),
            path,
            listed: print(entry.sha256.as_ref()),
            entry,
            file,
        }
    }
}

/// What the last run named and why, if this is that list's id.
fn agreed(folder: &Path, id: &str) -> io::Result<HashMap<Key, Problem>> {
    let file = match File::open(folder.join(LEFT)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
        file => file?,
    };
    let (mut now, mut all) = (Sha256::new(), HashMap::new());
    for line in io::BufRead::lines(io::BufReader::new(file)) {
        let named: Named = serde_json::from_str(&line?)?;
        now.update(named.key.text());
        all.insert(named.key, named.why.unwrap_or(Problem::CouldNotRead));
    }
    match id == list_id(now) {
        true => Ok(all),
        false => Ok(HashMap::new()),
    }
}

/// Short enough to be typed.
fn list_id(all: Sha256) -> String {
    hex(&all.finalize())[..12].to_owned()
}

fn name_of(file: &Path) -> Vec<u8> {
    let name = file.file_name().unwrap_or(file.as_os_str());
    name.as_encoded_bytes().to_vec()
}

fn joined(folder: &Path, path: &[u8]) -> Option<PathBuf> {
    if path.is_empty() {
        return Some(folder.to_path_buf());
    }
    #[cfg(unix)]
    let path = std::os::unix::ffi::OsStrExt::from_bytes(path);
    #[cfg(unix)]
    let path: Option<&std::ffi::OsStr> = Some(path);
    #[cfg(not(unix))]
    let path = std::str::from_utf8(path).ok();
    path.map(|path| folder.join(path))
}

/// What's at the top of a finished list.
pub(crate) struct Items {
    lines: Lines,
    names: Names,
}

impl Items {
    pub(crate) fn open(folder: &Path, length: u64, source: &Source) -> io::Result<Self> {
        let mut lines = Lines::open(&folder.join("entries.jsonl"), 0)?;
        lines.end = length;
        Ok(Self {
            lines,
            names: Names::new(source),
        })
    }

    pub(crate) fn next(&mut self) -> io::Result<Option<Item>> {
        while let Some(entry) = self.lines.next()? {
            if entry.parent.is_none() {
                return Ok(Some(self.names.item(entry)));
            }
        }
        Ok(None)
    }
}

/// What a file is known by while it's read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Stamp {
    size: u64,
    modified: Option<std::time::SystemTime>,
}

impl Stamp {
    fn of(metadata: &Metadata) -> Self {
        Self {
            size: metadata.len(),
            modified: metadata.modified().ok(),
        }
    }

    fn date(&self) -> Option<String> {
        rfc3339(self.modified?)
    }

    fn moment(&self) -> (i64, u32) {
        let at = self
            .modified
            .and_then(|at| jiff::Timestamp::try_from(at).ok());
        at.map_or((0, 0), |at| {
            let billionths = at.as_nanosecond();
            let seconds = billionths.div_euclid(1_000_000_000);
            let over = billionths.rem_euclid(1_000_000_000);
            (seconds as i64, over as u32)
        })
    }
}

fn mode(metadata: &Metadata) -> u32 {
    #[cfg(unix)]
    return std::os::unix::fs::MetadataExt::mode(metadata) & 0o777;
    #[cfg(not(unix))]
    match (metadata.is_dir(), metadata.permissions().readonly()) {
        (true, _) => 0o755,
        (false, true) => 0o444,
        (false, false) => 0o644,
    }
}

/// Something small that's ready to go into a piece.
pub(crate) struct Ready {
    pub(crate) member: Member,
    pub(crate) held: Held,
    pub(crate) contents: Vec<u8>,
}

enum Taken {
    Here(Box<Ready>),
    /// It gets pieces of its own.
    Alone,
    Not(Problem),
}

/// Counts what goes through, and takes its SHA-256.
pub(crate) struct Hashed<T> {
    of: T,
    pub(crate) sha256: Sha256,
    pub(crate) length: u64,
}

impl<T> Hashed<T> {
    pub(crate) fn new(of: T) -> Self {
        Self {
            of,
            sha256: Sha256::new(),
            length: 0,
        }
    }
}

impl<W: Write> Write for Hashed<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.of.write(bytes)?;
        self.sha256.update(&bytes[..n]);
        self.length += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.of.flush()
    }
}

impl<R: Read> Read for Hashed<R> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let n = self.of.read(bytes)?;
        self.sha256.update(&bytes[..n]);
        self.length += n as u64;
        Ok(n)
    }
}

/// A piece that's being sealed in the workspace.
pub(crate) struct Sealing {
    tar: Writer<StreamWriter<Hashed<BufWriter<File>>>>,
    list: bool,
    holds: Vec<Held>,
}

impl Sealing {
    pub(crate) fn add(&mut self, bundle: &str, mut ready: Ready) -> io::Result<()> {
        within(bundle, &mut ready.member);
        ready.held.at = self.tar.begin(&ready.member)?;
        self.tar.write_all(&ready.contents)?;
        self.tar.end(ready.member.size)?;
        self.holds.push(ready.held);
        Ok(())
    }
}

/// Everything in a piece is in its bundle's folder, so that two of them never
/// meet when a whole drive is unpacked.
fn within(bundle: &str, member: &mut Member) {
    member.path = [bundle.as_bytes(), b"/", &member.path].concat();
}

/// One run of a save.
pub(crate) struct Save<'w, 'a> {
    pub(crate) workspace: &'w Workspace<'a>,
    pub(crate) id: String,
    pub(crate) folder: PathBuf,
    pub(crate) job: Job,
    pub(crate) source: Source,
    sources: Sources,
    pub(crate) place: Place,
    pub(crate) drive: Drive<'a>,
    /// The first one seals. More than one is there when a list of keys was
    /// lost for a while, and any of them can be a piece's own.
    keys: Vec<seal::Key>,
    /// What everything is sealed with from now on.
    seals: seal::Key,
    secret: Secret,
    pub(crate) log: Log,
    pub(crate) state: State,
    /// Everything has to be read again before it counts.
    pub(crate) all_again: bool,
    /// Nothing that counts was read back before this.
    pub(crate) since: String,
    /// The piece that's on its way to the drive.
    putting: Option<String>,
    /// What isn't there of the source, as far as this run has seen.
    away: Vec<PathBuf>,
    /// What was tried and couldn't be saved.
    missed: HashMap<Key, Problem>,
    /// What was handed over that something in the next piece comes from, and
    /// isn't what it was when it was listed.
    changed_in: BTreeSet<PathBuf>,
    /// What it ended for want of.
    left: Option<Left>,
    /// Pieces that aren't right. They stay until what's in them is somewhere
    /// else on the drive, since each can be the only one there is and read
    /// well again the next time.
    wrong: HashSet<String>,
    /// What was in those. Only the same takes its place, unless the owner
    /// takes it as it is now.
    was: HashMap<Key, There>,
    /// Something on the drive only worked the second time.
    pub(crate) stumbled: bool,
    said: Instant,
}

impl Workspace<'_> {
    /// Saves a listed bundle to a place, or carries on with that.
    ///
    /// No file is given up by itself. When some can't be read, or a drive is
    /// away, it waits, and [`Workspace::left`] names them. Only the owner knows
    /// whether that will get better.
    pub fn save_to(&self, id: &str, place: &str) -> Done<()> {
        self.save_with(id, place, None)
    }

    /// The same, and it goes on without what [`Workspace::left`] names when
    /// this is that list's id. They aren't tried again, and the bundle names
    /// them for good. If anything else is missing by then, it waits again.
    pub fn save_without(&self, id: &str, place: &str, left: &str) -> Done<()> {
        self.save_with(id, place, Some(left))
    }

    fn save_with(&self, id: &str, place: &str, without: Option<&str>) -> Done<()> {
        if self.is_finished(id) {
            // What's left in the workspace goes with the lease.
            let _lease = self.lease()?;
            return Err(WorkError::AlreadySaved);
        }
        self.known(id)?;
        let _lease = self.lease()?;
        let mut job = self.job(id)?;
        if job.rest != Rest::Listed {
            return Err(WorkError::NotListed);
        }
        let other = job.saving.as_ref().map(|saving| &saving.place);
        let other = other.filter(|other| *other != place).cloned();
        if let Some(other) = &other
            && self.place(other).is_ok_and(|other| other.lost.is_some())
        {
            // Picking another one was cut off before it got to this.
            self.used_place(place)?;
            self.begins_anew(id, &mut job)?;
        }
        if let Some(saving) = job.saving.as_ref().filter(|saving| saving.place != place) {
            let pieces = self.folder.join(id).join("pieces");
            if !crate::saved::names(&pieces)?.is_empty() {
                return Err(WorkError::SavingElsewhere(saving.place.clone()));
            }
        }
        let mut place = self.used_place(place)?;
        let before = job.saving.take();
        let (done, agreed) = before.map(|saving| (saving.done, saving.agreed)).unzip();
        // Whatever happens from here, this is how it's found if it's cut off.
        job.saving = Some(Saving {
            place: place.id.clone(),
            now: false,
            rest: Rest::Paused(Pause::Stopped),
            since: None,
            done: done.unwrap_or_default(),
            left: None,
            agreed: without.map(str::to_owned).or(agreed.flatten()),
        });
        self.write(id, "job.json", &job)?;
        fs::write(self.folder.join(WORKING), id)?;
        let (rest, done) = match self.saved(id, &job, &mut place) {
            Ok(()) => (None, Ok(())),
            Err(Halt::Rest(rest)) => (Some(rest), Ok(())),
            Err(Halt::Work(WorkError::PlaceGone)) => (Some(Rest::Waiting(Wait::PlaceGone)), Ok(())),
            Err(Halt::Work(WorkError::PlaceFailing)) => {
                (Some(Rest::Waiting(Wait::PlaceFailing)), Ok(()))
            }
            // It goes on by itself, once its place is for that key.
            Err(Halt::Work(WorkError::NewKey)) => (Some(Rest::Paused(Pause::Stopped)), Ok(())),
            // The right one can still be somewhere else.
            Err(Halt::Work(
                error @ (WorkError::PlaceIsAnother
                | WorkError::NewerKey { .. }
                | WorkError::TakenOver),
            )) => match self.couldnt_use(&place.id, &error) {
                Ok(()) => (Some(Rest::Waiting(Wait::PlaceGone)), Err(error)),
                Err(error) => (Some(Rest::failed(&error)), Err(error)),
            },
            Err(Halt::Work(error)) => (Some(Rest::failed(&error)), Err(error)),
        };
        // With the last step done, it's the journal's, whatever came after.
        if let Some(rest) = rest.filter(|_| !self.is_finished(id)) {
            // It says how far it got since.
            let mut job = self.job(id)?;
            if let Some(saving) = &mut job.saving {
                if rest != Rest::Paused(Pause::Stopped) {
                    // That run is over, and so is what was said for it.
                    saving.agreed = None;
                }
                saving.since = self.since();
                saving.rest = rest;
            }
            self.write(id, "job.json", &job)?;
        }
        self.works_on_nothing()?;
        done
    }

    fn saved(&self, id: &str, job: &Job, place: &mut Place) -> Ran<()> {
        let source = job.source().ok_or(WorkError::Damaged)?;
        let drives: Vec<_> = job.drives.iter().map(|drive| drive.path()).collect();
        let sources = Sources::of(&source, &drives, &self.on_another_volume(job));
        let secret = self.secret()?;
        let mut drive = self.find(place, &secret)?;
        self.not_on_the_source(&drive, &sources, &source, &drives)?;
        let folder = self.folder.join(id);
        let yes = job
            .saving
            .as_ref()
            .and_then(|saving| saving.agreed.as_ref());
        let without = yes.map(|yes| agreed(&folder, yes));
        let without = without.transpose()?.unwrap_or_default();
        let mut log = Log::open(folder.join("pieces"))?;
        let mut state = log.begin().map_err(|_| WorkError::Damaged)?;
        for (key, why) in &without {
            if *why != Problem::Changed {
                state.leave_out(*key, *why);
            }
        }
        self.opens_something(&drive, &secret)?;
        // Its names belong to this save again, unless it began anew since.
        let all = place.to_remove.remove(id).unwrap_or_default();
        let old = self.unused_of(id, &all);
        if !old.is_empty() {
            place.to_remove.insert(id.to_owned(), old);
        }
        let keys = match self.made_ready(&mut drive, place, &secret, Some(id)) {
            Err(WorkError::PlaceFull) => {
                let needs = needs(&folder, job, &source, &state, self.sizes)?;
                let full = full(self.disks, &drive, needs)?;
                // If it can't, the next run reads everything again.
                let _ = rest(&drive, &mut log);
                return Err(full);
            }
            keys => keys?,
        };
        self.look_over(&drive, place)?;
        let seals = keys.to_seal(id, &secret).ok_or(WorkError::Damaged)?;
        let keys = keys.of(id);
        let mut save = Save {
            workspace: self,
            id: id.to_owned(),
            folder,
            job: job.clone(),
            source,
            sources,
            place: place.clone(),
            drive,
            keys,
            seals,
            secret: secret.clone(),
            away: Vec::new(),
            missed: HashMap::new(),
            changed_in: BTreeSet::new(),
            left: None,
            wrong: HashSet::new(),
            was: HashMap::new(),
            stumbled: false,
            putting: None,
            all_again: state.again,
            since: state.since.take().unwrap_or_default(),
            log,
            state,
            said: Instant::now(),
        };
        let done = save.run(&secret, &without);
        if let Err(Halt::Rest(_)) = &done {
            // If it can't, the next run reads everything again.
            let _ = save.rest();
        }
        // Even when it stopped, how far it got is worth saying.
        save.say(true)?;
        done
    }

    /// Everything that's on a drive before the first piece.
    pub(crate) fn made_ready(
        &self,
        drive: &mut Drive<'_>,
        place: &mut Place,
        secret: &Secret,
        bundle: Option<&str>,
    ) -> Done<Keys> {
        let set_up = drive.set_up(place, &self.journal, false);
        let set_up = set_up.map_err(Trouble::Drive);
        set_up.map_err(|trouble| drive.why(trouble))?;
        // A full drive may have no room for the keys until that's gone.
        self.remove_left(drive, place)?;
        if place.coming.is_none() && place.reading.is_none() {
            // It was cut off right before that.
            self.forget_coming(&place.id)?;
        }
        let keys = self.keep_keys(drive, place, secret, bundle);
        keys.map_err(|trouble| drive.why(trouble))
    }

    fn not_on_the_source(
        &self,
        drive: &Drive<'_>,
        sources: &Sources,
        source: &Source,
        also: &[PathBuf],
    ) -> Done<()> {
        // What isn't there isn't read either.
        let away = sources.away();
        let there = |path: &&PathBuf| !away.contains(path);
        for path in crate::intake::given(source).iter().filter(there) {
            match self.disks.share(drive.around(), path) {
                Some(false) => {}
                Some(true) => return Err(WorkError::PlaceOnSourceDisk),
                None => return Err(WorkError::PlaceDiskUnknown),
            }
        }
        // A network drive somewhere inside is no reason to refuse.
        let share = |path: &PathBuf| self.disks.share(drive.around(), path) == Some(true);
        match also.iter().any(share) {
            true => Err(WorkError::PlaceOnSourceDisk),
            false => Ok(()),
        }
    }

    /// Every key there is, here and on the drive. None when the ones there are
    /// need another recovery key.
    fn all_keys(&self, drive: &Drive<'_>) -> Done<Option<Keys>> {
        let secret = self.secret()?;
        let there = drive.keys(&secret).map_err(Trouble::Drive);
        let there = there.map_err(|trouble| drive.why(trouble))?;
        let mut keys = match self.own_keys(&secret) {
            Err(WorkError::KeysNeedAnotherKey) if there.is_none() => return Ok(None),
            Err(WorkError::KeysNeedAnotherKey) => Keys::default(),
            own => own?.unwrap_or_default(),
        };
        keys.extend(&there.unwrap_or_default());
        Ok(Some(keys))
    }

    /// Removes what's left on a drive of bundles that were stopped, and of ones
    /// that the journal's Trash has erased. That a bundle can't be found is no
    /// reason for it: that can be a bad disk or half a backup. The names of what
    /// has to wait stay on record.
    pub(crate) fn remove_left(&self, drive: &Drive<'_>, place: &mut Place) -> Done<()> {
        let remove = |names: &[String]| -> Done<()> {
            for name in names {
                let removed = drive.remove_piece(name).map_err(Trouble::Drive);
                removed.map_err(|trouble| drive.why(trouble))?;
            }
            Ok(())
        };
        for id in place.to_remove.keys().cloned().collect::<Vec<_>>() {
            let Some(used) = self.used_by(&id) else {
                continue;
            };
            let names = place.to_remove[&id].iter().cloned();
            let (mut names, unused): (Vec<_>, Vec<_>) = names.partition(|name| used.contains(name));
            remove(&unused)?;
            let is_finished = self.is_finished(&id);
            if is_finished {
                // What the journal has isn't left of anything.
                names.clear();
            }
            if !names.is_empty() {
                place.to_remove.insert(id, names);
                continue;
            }
            place.to_remove.remove(&id);
            if !is_finished {
                // It can have been cut off right before the journal got it.
                place.holds.remove(&id);
            }
        }
        let erased = place.when_erased.keys().filter(|id| self.is_erased(id));
        let erased: Vec<_> = erased.cloned().collect();
        // Without any keys, it waits.
        if !erased.is_empty()
            && let Some(keys) = self.all_keys(drive)?
        {
            for id in erased {
                // What's on record of it can be from a list that somebody made
                // up, and say that another bundle's are its own.
                let (own, others) = keys.apart(&id);
                let mut names = place.when_erased[&id].clone();
                names.retain(|name| !drive.is_of_another(name, &id, &own, &others));
                remove(&names)?;
                place.when_erased.remove(&id);
                place.holds.remove(&id);
            }
        }
        self.remove_passwords(drive, place)?;
        self.save_place(place)
    }
}

/// The space that everything which isn't there yet takes on the drive, with
/// its list. It's never less than that. What has to be sealed again counts too.
fn needs(
    folder: &Path,
    job: &Job,
    source: &Source,
    state: &State,
    sizes: Sizes,
) -> io::Result<u64> {
    // A header, one for its date, and what's left of its last block.
    let around = |path: usize| 4 * 512 + 2 * path as u64;
    let (mut items, mut bytes) = (Items::open(folder, job.length, source)?, 0);
    let mixed = state.mixed();
    while let Some(item) = items.next()? {
        if !state.is_done(item.key) || state.is_in(item.key, &mixed) {
            // The parts of a split file that are there either stay or make
            // room for others.
            let there = state.open.get(&item.key).map_or(0, |open| open.there);
            let size = item.entry.size.unwrap_or(0);
            bytes += size.saturating_sub(there) + around(item.path.len());
        }
    }
    let lists = state.pieces.values().filter(|live| live.list);
    let list = 3 * job.length + Lengths::of(folder).sum();
    let list = list.saturating_sub(lists.map(|live| live.length).sum());
    let sealed = |bytes: u64| bytes + bytes / 1000;
    let pieces = (bytes + list) / (sizes.piece / 2) + 2;
    Ok(sealed(bytes + list) + pieces * 16 * 1024)
}

/// Says that a run ended in order, once the drive has taken everything in.
fn rest(drive: &Drive<'_>, log: &mut Log) -> io::Result<()> {
    drive.flush()?;
    match drive.still_there() {
        true => log.add(&Line::Rested),
        false => Err(io::ErrorKind::NotFound.into()),
    }
}

fn full(disks: &dyn Disks, drive: &Drive<'_>, needs: u64) -> Ran<Halt> {
    let free = disks.free(drive.around());
    let free = free.map_err(|error| drive.why(Trouble::Drive(error)))?;
    let free_up = needs.saturating_sub(free).max(1);
    Ok(Halt::Rest(Rest::Waiting(Wait::PlaceFull { free_up })))
}

impl Save<'_, '_> {
    fn run(&mut self, secret: &Secret, without: &HashMap<Key, Problem>) -> Ran<()> {
        self.sort_out()?;
        if !without.is_empty() {
            self.leave_out(without, true)?;
        }
        // What was in these isn't in the list, and saving wouldn't change that.
        // So it's asked first, while starting over costs the least.
        self.ask(Wait::FoldersClosed, |save, item| {
            let problem = item.entry.problem;
            let closed = problem.is_some_and(|problem| problem != Problem::SystemsOwn);
            item.entry.what == What::Folder && closed && !save.is_done(item)
        })?;
        let mut bad = 0;
        for _ in 0..MOST_ROUNDS {
            self.it_fits()?;
            self.seal_all()?;
            if self.state.files().0 == 0 {
                // Whatever is in a bad piece is all there is.
                return Err(Halt::Rest(Rest::Waiting(Wait::NothingSaved)));
            }
            let wrong = self.wrong.clone();
            if self.make_way(&wrong)? && self.look()? && self.each_once()? {
                return self.finish(secret);
            }
            bad += usize::from(!self.wrong.is_empty());
            if bad == ROUNDS {
                break;
            }
        }
        // The next run looks at everything first, and not at one more each time.
        self.again()?;
        Err(WorkError::PlaceFailing.into())
    }

    /// A save that's cut off can leave a piece that was never read back. It can
    /// be half there, or have the only good copy of something. So it's read now.
    /// One that reads badly is put aside like any other.
    fn sort_out(&mut self) -> Ran<()> {
        let coming = std::mem::take(&mut self.state.coming);
        if coming.is_empty() {
            return Ok(());
        }
        self.again()?;
        let mut bad = Vec::new();
        for piece in self.log.named(coming)? {
            let piece = piece?;
            if self.is_good(&piece, None)? {
                // It can have been cut off while it was written a second time.
                self.on_drive(|save| save.drive.remove_half(&piece.name))?;
                self.log.add(&Line::Sure(piece.name))?;
            } else {
                match self.drive.length(&piece.name) {
                    Err(error) if is_an_answer(&error) => self.take_back(&piece.name)?,
                    _ => bad.push(piece),
                }
            }
        }
        // Each of these can be all it takes for something to be there. So this
        // goes by what there would be with all of them. A split file that isn't
        // even all there then was never saved, and a list is made again.
        self.state = self.log.at_best()?;
        let open = self.state.open.values().flat_map(|open| &open.pieces);
        let open: HashSet<_> = open.cloned().collect();
        let mut aside = HashSet::new();
        for piece in bad {
            if piece.list || open.contains(&piece.name) {
                self.take_back(&piece.name)?;
            } else {
                aside.insert(piece.name);
            }
        }
        self.put_aside(aside, &HashSet::new())
    }

    /// Removes pieces from the drive, once everything that the bundle has of
    /// what's in them was read again, wherever that is. Each of these can be the
    /// only good one, and the last look at the others can be from an earlier
    /// run. When something isn't good, they all stay, and it's false.
    fn make_way(&mut self, going: &HashSet<String>) -> Ran<bool> {
        if going.is_empty() {
            return Ok(true);
        }
        let mut keys = HashSet::new();
        for piece in self.log.named(going.clone())? {
            keys.extend(piece?.holds.iter().map(|held| Key::of(&held.path())));
        }
        let mut bad = HashSet::new();
        for piece in self.log.named(self.state.behind(&keys))? {
            let piece = piece?;
            if !self.looks_good(&piece, None)? {
                bad.insert(piece.name);
            }
        }
        if !bad.is_empty() {
            self.put_aside(bad, &HashSet::new())?;
            return Ok(false);
        }
        for name in going {
            self.take_back(name)?;
        }
        self.wrong.clear();
        Ok(true)
    }

    fn stopped(&self) -> Ran<()> {
        match self.workspace.stop.load(Ordering::Relaxed) {
            true => Err(Halt::Rest(Rest::Paused(Pause::Stopped))),
            false => Ok(()),
        }
    }

    /// The same when it was asked to end soon. This is only for between two
    /// pieces, so nothing is lost.
    fn stopped_soon(&self) -> Ran<()> {
        match self.workspace.soon.load(Ordering::Relaxed) {
            true => Err(Halt::Rest(Rest::Paused(Pause::Stopped))),
            false => self.stopped(),
        }
    }

    /// Leaves the drive in order. Half a piece on it would be read the next
    /// time, and everything else with it.
    fn rest(&mut self) -> Ran<()> {
        disk::remove(&self.folder.join("piece.age"))?;
        if let Some(name) = self.putting.take() {
            self.take_back(&name)?;
        }
        Ok(rest(&self.drive, &mut self.log)?)
    }

    /// Something went wrong while the drive was written to.
    fn again(&mut self) -> Ran<()> {
        self.all_again = true;
        self.state.looked.clear();
        self.state.sure.clear();
        Ok(self.log.add(&Line::Again)?)
    }

    /// Does something that needs the drive, twice if it has to.
    pub(crate) fn on_drive<T>(&mut self, act: impl Fn(&Self) -> io::Result<T>) -> Ran<T> {
        let mut first = true;
        loop {
            let error = match act(self) {
                Ok(done) => return Ok(done),
                Err(error) => error,
            };
            if error.kind() == io::ErrorKind::Other {
                // That's what being stopped looks like.
                self.stopped()?;
            }
            let why = self.drive.why(Trouble::Drive(error));
            // First, because the drive said so, whoever wants to end this.
            self.again()?;
            self.stopped()?;
            match why {
                WorkError::PlaceFailing if first => self.stumbled = true,
                WorkError::PlaceFull => return Err(self.full()?),
                why => return Err(why.into()),
            }
            first = false;
        }
    }

    /// Removes a piece from the drive, and then from the record. Only
    /// `make_way` knows when that's fine for one with something in it that was
    /// all there.
    pub(crate) fn take_back(&mut self, name: &str) -> Ran<()> {
        self.on_drive(|save| save.drive.remove_piece(name))?;
        Ok(self.log.add(&Line::Back(name.to_owned()))?)
    }

    pub(crate) fn items(&self) -> io::Result<Items> {
        Items::open(&self.folder, self.job.length, &self.source)
    }

    fn needs(&self) -> io::Result<u64> {
        let sizes = self.workspace.sizes;
        needs(&self.folder, &self.job, &self.source, &self.state, sizes)
    }

    fn full(&self) -> Ran<Halt> {
        full(self.workspace.disks, &self.drive, self.needs()?)
    }

    fn it_fits(&self) -> Ran<()> {
        let free = self.workspace.disks.free(self.drive.around());
        let free = free.map_err(|error| self.drive.why(Trouble::Drive(error)))?;
        match self.needs()? > free {
            true => Err(self.full()?),
            false => Ok(()),
        }
    }

    /// Seals everything that isn't there yet. What can't be is tried once more
    /// after everything else.
    fn seal_all(&mut self) -> Ran<()> {
        self.seal_rest()?;
        if !self.missed.is_empty() {
            self.workspace.disks.settle();
            self.seal_rest()?;
        }
        let is_some = self.state.files().0 > 0;
        if is_some {
            // These don't hold still, and the owner said to go on.
            let given_up = |key: &Key, why: &mut Problem| {
                *why == Problem::Changed && self.state.now.contains(key)
            };
            let given_up: HashMap<_, _> = self.missed.extract_if(given_up).collect();
            if !given_up.is_empty() {
                self.leave_out(&given_up, false)?;
            }
        }
        if self.missed.is_empty() && self.away.is_empty() {
            return Ok(());
        }
        // One that has changed can still be taken as it is now.
        let can_be = self.missed.values().any(|why| *why == Problem::Changed);
        let wait = match is_some || can_be {
            true => Wait::CouldNotRead,
            false => Wait::NothingSaved,
        };
        self.ask(wait, |save, item| !save.is_done(item))
    }

    /// Names all of this, and ends the run, unless there's none of it.
    fn ask(&mut self, wait: Wait, left: impl Fn(&Self, &Item) -> bool) -> Ran<()> {
        let coming = self.folder.join("left.part");
        disk::remove(&coming)?;
        let (mut names, mut id, mut count) = (Printed::create(&coming)?, Sha256::new(), 0);
        let (mut away, mut changed) = (false, 0);
        let mut items = self.items()?;
        while let Some(item) = items.next()? {
            self.stopped()?;
            if !left(self, &item) {
                continue;
            }
            let is_away = self.is_away(&item);
            away |= is_away;
            count += 1;
            id.update(item.key.text());
            let why = self.missed.get(&item.key).copied();
            changed += u64::from(!is_away && why == Some(Problem::Changed));
            let named = Named {
                file: item.file.map(|file| file.to_string_lossy().into_owned()),
                path: item.entry.path,
                raw_path: item.entry.raw_path,
                what: item.entry.what,
                why: (!is_away).then_some(why.unwrap_or(Problem::CouldNotRead)),
                key: item.key,
            };
            let mut line = serde_json::to_vec(&named).map_err(io::Error::from)?;
            line.push(b'\n');
            names.write_all(&line)?;
        }
        if count == 0 {
            return Ok(());
        }
        names.finish()?;
        fs::rename(&coming, self.folder.join(LEFT))?;
        // Without all of it there would be nothing left.
        let id = (wait != Wait::NothingSaved).then(|| list_id(id));
        self.left = Some(Left { id, count, changed });
        Err(Halt::Rest(Rest::Waiting(match wait {
            Wait::CouldNotRead | Wait::NothingSaved if away => Wait::SourceGone,
            wait => wait,
        })))
    }

    /// The bundle goes on without these, and says so. One that has changed is
    /// taken as it is now, unless that was tried.
    fn leave_out(&mut self, these: &HashMap<Key, Problem>, try_changed: bool) -> Ran<()> {
        let mut items = self.items()?;
        while let Some(item) = items.next()? {
            let Some(why) = these.get(&item.key).copied() else {
                continue;
            };
            self.stopped()?;
            let (path, raw_path) = text(&item.path);
            let line = match why {
                Problem::Changed if try_changed => Line::Now { path, raw_path },
                why => {
                    // It doesn't take any room from the others.
                    self.drop_open(item.key)?;
                    Line::Not {
                        path,
                        raw_path,
                        why,
                    }
                }
            };
            self.log.note(&line)?;
        }
        self.log.keep()?;
        self.state = self.log.state(&self.wrong)?;
        Ok(())
    }

    fn is_done(&self, item: &Item) -> bool {
        self.state.is_done(item.key) || matches!(item.entry.what, What::Special | What::HardLink)
    }

    fn is_away(&self, item: &Item) -> bool {
        let file = item.file.as_ref();
        file.is_some_and(|file| self.away.iter().any(|path| file.starts_with(path)))
    }

    fn seal_rest(&mut self) -> Ran<()> {
        self.missed.clear();
        self.away = self.sources.away();
        let mut items = self.items()?;
        let mut next = items.next()?;
        while next.is_some() {
            let mut sealing: Option<Sealing> = None;
            while let Some(item) = &next {
                self.stopped()?;
                if self.is_done(item) || self.is_away(item) {
                    next = items.next()?;
                    continue;
                }
                match self.take(item)? {
                    Taken::Here(ready) => {
                        // Parts from when it was bigger would end up over it.
                        self.drop_open(item.key)?;
                        if let Some(sealing) = &sealing
                            && !self.has_room(sealing, &ready)?
                        {
                            break;
                        }
                        if sealing.is_none() {
                            sealing = Some(self.begin(false)?);
                        }
                        if let Some(sealing) = &mut sealing {
                            sealing.add(&self.id, *ready)?;
                        }
                    }
                    Taken::Alone if sealing.is_some() => break,
                    Taken::Alone => {
                        if let Some(why) = self.alone(item)? {
                            self.missed(item, why);
                        }
                    }
                    Taken::Not(why) => self.missed(item, why),
                }
                next = items.next()?;
            }
            if let Some(sealing) = sealing {
                self.put(sealing)?;
                self.stopped_soon()?;
            }
        }
        Ok(())
    }

    pub(crate) fn has_room(&self, sealing: &Sealing, ready: &Ready) -> io::Result<bool> {
        // Its bundle's folder can bring its path over what fits in a header.
        let takes = ready.member.takes()? + 2 * 512 + END;
        let sizes = self.workspace.sizes;
        Ok(sealing.tar.len() + takes <= sizes.piece && sealing.holds.len() < sizes.most)
    }

    /// It couldn't be saved this time.
    fn missed(&mut self, item: &Item, why: Problem) {
        let file = item.file.as_ref();
        if let Some(path) = file.and_then(|file| self.sources.away_with(file)) {
            // Nothing else in it is tried.
            self.away.push(path);
        } else {
            self.missed.insert(item.key, why);
        }
    }

    /// Says so when this isn't what was listed.
    fn changed(&mut self, item: &Item, sha256: &str, stamp: &Stamp) -> Option<Changed> {
        if item.entry.sha256.as_deref() == Some(sha256) {
            return None;
        }
        let file = item.file.iter();
        self.changed_in
            .extend(file.flat_map(|file| self.sources.around(file)));
        Some(Changed {
            modified: stamp.date(),
        })
    }

    fn open_source(&self, file: &Path) -> io::Result<(File, Metadata)> {
        self.workspace.disks.step(Step::Source, file)?;
        open(file)
    }

    /// Reads something, if it's small.
    fn take(&mut self, item: &Item) -> Ran<Taken> {
        let (path, raw_path) = text(&item.path);
        let mut ready = Ready {
            member: Member {
                path: item.path.clone(),
                is: Type::File,
                size: 0,
                mode: 0o755,
                modified: (0, 0),
                link: Vec::new(),
            },
            held: Held {
                path,
                raw_path,
                what: item.entry.what,
                size: 0,
                at: 0,
                from: None,
                sha256: None,
                changed: None,
                part: None,
            },
            contents: Vec::new(),
        };
        let Some(file) = &item.file else {
            return Ok(Taken::Not(Problem::CouldNotRead));
        };
        if item.entry.what != What::File {
            let metadata = fs::symlink_metadata(file).ok();
            if metadata.is_none() && self.sources.away_with(file).is_some() {
                return Ok(Taken::Not(Problem::CouldNotRead));
            }
            if let Some(metadata) = &metadata {
                ready.member.modified = Stamp::of(metadata).moment();
                // Without this, nothing could be put back into it.
                ready.member.mode = mode(metadata) | 0o700;
            }
            ready.member.is = Type::Folder;
            if item.entry.what == What::Link {
                let link = self.workspace.disks.step(Step::Source, file);
                let Ok(link) = link.and_then(|()| fs::read_link(file)) else {
                    return Ok(Taken::Not(Problem::CouldNotRead));
                };
                ready.member.is = Type::Link;
                ready.member.link = link.as_os_str().as_encoded_bytes().to_vec();
            }
            return Ok(Taken::Here(Box::new(ready)));
        }
        let Ok((from, metadata)) = self.open_source(file) else {
            return Ok(Taken::Not(Problem::CouldNotRead));
        };
        let stamp = Stamp::of(&metadata);
        if stamp.size > self.workspace.sizes.alone {
            return Ok(Taken::Alone);
        }
        let mut contents = Vec::new();
        let read = (&from).take(stamp.size + 1).read_to_end(&mut contents);
        if read.is_err() {
            return Ok(Taken::Not(Problem::CouldNotRead));
        }
        let after = from.metadata().map(|metadata| Stamp::of(&metadata));
        if contents.len() as u64 != stamp.size || after.ok().as_ref() != Some(&stamp) {
            return Ok(Taken::Not(Problem::Changed));
        }
        let sha256 = hex(&sha256(&contents));
        if !self.is_as_it_was(item, &sha256) {
            return Ok(Taken::Not(Problem::Changed));
        }
        ready.member.size = stamp.size;
        ready.member.mode = mode(&metadata);
        ready.member.modified = stamp.moment();
        ready.held.size = stamp.size;
        ready.held.changed = self.changed(item, &sha256, &stamp);
        ready.held.sha256 = Some(sha256);
        ready.contents = contents;
        Ok(Taken::Here(Box::new(ready)))
    }

    /// What a bad piece has of it, if only the same can take its place.
    fn was(&self, item: &Item) -> Option<&There> {
        let was = self.was.get(&item.key);
        was.filter(|_| !self.state.now.contains(&item.key))
    }

    fn is_as_it_was(&self, item: &Item, sha256: &String) -> bool {
        let was = self.was(item);
        was.is_none_or(|was| was.is == print(Some(sha256)))
    }

    /// The parts of it that are there are of no use. Whoever asks for this has
    /// what takes their place, or knows that nothing can.
    fn drop_open(&mut self, key: Key) -> Ran<()> {
        if let Some(open) = self.state.open.remove(&key) {
            for name in open.pieces {
                self.take_back(&name)?;
            }
            self.state = self.log.state(&self.wrong)?;
        }
        Ok(())
    }

    /// Saves a file in pieces of its own, or says why it can't.
    fn alone(&mut self, item: &Item) -> Ran<Option<Problem>> {
        let from = item.file.as_ref();
        let Some((mut from, metadata)) = from.and_then(|file| self.open_source(file).ok()) else {
            return Ok(Some(Problem::CouldNotRead));
        };
        let stamp = Stamp::of(&metadata);
        let was = self.was(item);
        if was.is_some_and(|was| was.size != stamp.size) {
            return Ok(Some(Problem::Changed));
        }
        let same = |from: &File| {
            let now = from.metadata().map(|metadata| Stamp::of(&metadata));
            now.is_ok_and(|now| now == stamp)
        };
        let bundle = self.id.clone();
        let member = |path: Vec<u8>, size| {
            let mut member = Member {
                path,
                is: Type::File,
                size,
                mode: mode(&metadata),
                modified: stamp.moment(),
                link: Vec::new(),
            };
            within(&bundle, &mut member);
            member
        };
        let whole = member(item.path.clone(), stamp.size);
        let piece = self.workspace.sizes.piece;
        let (path, raw_path) = text(&item.path);
        let held = Held {
            path,
            raw_path,
            what: What::File,
            size: stamp.size,
            at: 0,
            from: None,
            sha256: None,
            changed: None,
            part: None,
        };
        let open = self.state.open.get(&item.key).cloned();
        let same_file =
            |open: &Open| !open.broken && open.of == stamp.size && open.modified == stamp.date();
        let there = match open.filter(same_file) {
            Some(open) => {
                // After a run that ended in order, nothing has to be read twice.
                let is_known = |piece: &String| {
                    self.state.sure.contains(piece) || self.state.looked.contains(piece)
                };
                let is_known = !self.all_again || open.pieces.iter().all(is_known);
                let so_far = open.so_far.as_deref().filter(|_| is_known);
                let all = match so_far.and_then(go_on_from) {
                    Some(all) => Some(all),
                    None => self.read_parts(&open.pieces)?,
                };
                all.map(|all| (open.number, open.to, all))
            }
            None => None,
        };
        if there.is_none() && self.state.open.contains_key(&item.key) {
            // What's good of it stays until the source gives something again.
            let file = item.file.as_deref().unwrap_or(Path::new(""));
            let step = self.workspace.disks.step(Step::Source, file);
            let first = step.and_then(|()| disk::from_drive(file)?.read(&mut [0]));
            if !matches!(first, Ok(1)) {
                return Ok(Some(Problem::CouldNotRead));
            }
            self.drop_open(item.key)?;
        }
        if there.is_none() && whole.takes()? + END <= piece {
            let mut sealing = self.begin(false)?;
            let at = sealing.tar.begin(&whole)?;
            let mut sha256 = Sha256::new();
            if let Some(why) = self.pour(&mut from, &mut sealing, stamp.size, &mut [&mut sha256])? {
                return Ok(Some(why));
            }
            if !same(&from) {
                return Ok(Some(Problem::Changed));
            }
            sealing.tar.end(stamp.size)?;
            let sha256 = hex(&sha256.finalize());
            if !self.is_as_it_was(item, &sha256) {
                return Ok(Some(Problem::Changed));
            }
            sealing.holds.push(Held {
                at,
                changed: self.changed(item, &sha256, &stamp),
                sha256: Some(sha256),
                ..held
            });
            self.put(sealing)?;
            return Ok(None);
        }
        let (number, mut start, mut all) =
            there.unwrap_or_else(|| (self.state.last + 1, 0, Sha256::new()));
        let mut part = Part {
            number,
            start,
            of: stamp.size,
            modified: stamp.date(),
            whole: None,
        };
        let beside = member(
            format!("{}/path", part.folder()).into(),
            item.path.len() as u64,
        );
        let own = member(format!("{}/{}", part.folder(), part.name()).into(), 0);
        let room = piece.saturating_sub(beside.takes()? + own.takes()? + 512 + END);
        from.seek(SeekFrom::Start(start))?;
        while start < stamp.size {
            part.start = start;
            let size = room.min(stamp.size - start);
            let mut sealing = self.begin(false)?;
            sealing.tar.begin(&beside)?;
            sealing.tar.write_all(&item.path)?;
            sealing.tar.end(beside.size)?;
            let own = member(format!("{}/{}", part.folder(), part.name()).into(), size);
            let at = sealing.tar.begin(&own)?;
            let mut sha256 = Sha256::new();
            if let Some(why) =
                self.pour(&mut from, &mut sealing, size, &mut [&mut sha256, &mut all])?
            {
                return Ok(Some(why));
            }
            sealing.tar.end(size)?;
            if !same(&from) {
                return Ok(Some(Problem::Changed));
            }
            start += size;
            let mut held = Held {
                at,
                size,
                sha256: Some(hex(&sha256.finalize())),
                part: Some(part.clone()),
                ..held.clone()
            };
            if let Some(part) = held.part.as_mut().filter(|_| start == stamp.size) {
                let sha256 = hex(&all.clone().finalize());
                if !self.is_as_it_was(item, &sha256) {
                    // Whatever these are parts of, the next try has to start
                    // with something else.
                    self.drop_open(item.key)?;
                    return Ok(Some(Problem::Changed));
                }
                held.changed = self.changed(item, &sha256, &stamp);
                part.whole = Some(sha256);
            }
            sealing.holds.push(held);
            self.put(sealing)?;
            let open = self.state.open.get(&item.key);
            if let Some(piece) = open.and_then(|open| open.pieces.last()) {
                let (piece, at) = (piece.clone(), so_far(&all));
                self.log.note(&Line::SoFar { piece, at })?;
            }
            self.stopped_soon()?;
        }
        Ok(None)
    }

    /// Takes `size` bytes of a file into a piece, or says what's wrong with it.
    fn pour(
        &self,
        from: &mut File,
        to: &mut Sealing,
        size: u64,
        hashes: &mut [&mut Sha256],
    ) -> Ran<Option<Problem>> {
        let (mut left, mut chunk) = (size, vec![0; CHUNK]);
        while left > 0 {
            self.stopped()?;
            let most = usize::try_from(left).unwrap_or(CHUNK).min(CHUNK);
            let n = match from.read(&mut chunk[..most]) {
                Ok(0) => return Ok(Some(Problem::Changed)),
                Ok(n) => n,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Ok(Some(Problem::CouldNotRead)),
            };
            for hash in hashes.iter_mut() {
                hash.update(&chunk[..n]);
            }
            to.tar.write_all(&chunk[..n])?;
            left -= n as u64;
        }
        Ok(None)
    }

    /// Carries on the fingerprint of a file from the parts that were saved.
    /// The source may have got worse since. None when they aren't all there.
    fn read_parts(&mut self, names: &[String]) -> Ran<Option<Sha256>> {
        let mut all = Sha256::new();
        let pieces = self.log.pieces(&self.state)?;
        let parts = pieces.filter(|piece| {
            let named = |piece: &Piece| names.contains(&piece.name);
            piece.as_ref().map_or(true, named)
        });
        for piece in parts.collect::<io::Result<Vec<_>>>()? {
            if !self.looks_good(&piece, Some(&mut all))? {
                return Ok(None);
            }
        }
        Ok(Some(all))
    }

    /// Starts a piece in the workspace, if there's room for it.
    pub(crate) fn begin(&self, list: bool) -> Ran<Sealing> {
        // Somebody else may have that one by now.
        match self.workspace.is_still_the_key(&self.secret) {
            Err(WorkError::NewKey) => return Err(Halt::Rest(Rest::Paused(Pause::Stopped))),
            still => still?,
        }
        // What an earlier run left there isn't in the way of this one.
        let path = self.folder.join("piece.age");
        disk::remove(&path)?;
        let room = self.workspace.sizes.piece + self.workspace.sizes.piece / 64;
        let spare = self.workspace.room.spare()?;
        if spare < signed(room) {
            return Err(Halt::Rest(no_room(spare, room)));
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(path)?;
        let file = Hashed::new(BufWriter::with_capacity(CHUNK, file));
        Ok(Sealing {
            tar: Writer::new(self.seals.seal(file)?),
            list,
            holds: Vec::new(),
        })
    }

    /// Puts a sealed piece on the drive, and makes sure that it's there.
    pub(crate) fn put(&mut self, sealing: Sealing) -> Ran<()> {
        let changed_in = std::mem::take(&mut self.changed_in);
        if !changed_in.is_empty() {
            let others = self.workspace.on_another_volume(&self.job);
            if others.iter().any(|other| changed_in.contains(other)) {
                // It didn't change. It's from another card that's there now.
                return Err(Halt::Rest(Rest::Waiting(Wait::SourceGone)));
            }
        }
        let mut file = sealing.tar.finish()?.finish()?;
        file.flush()?;
        let path = self.folder.join("piece.age");
        let piece = Piece {
            name: new_id()?,
            length: file.length,
            sha256: hex(&file.sha256.finalize()),
            as_found: false,
            list: sealing.list,
            holds: sealing.holds,
        };
        drop(file.of);
        self.putting = Some(piece.name.clone());
        self.log.add(&Line::Piece(piece.clone()))?;
        let disks = self.workspace.disks;
        disks.step(Step::Named, &path)?;
        let on_drive = |save: &Self| {
            let sealed = File::open(&path)?;
            save.drive
                .put_piece(&piece.name, StopRead(sealed, save.workspace))?;
            // Its own error says no more than that it isn't right.
            save.read_back(&piece, None)
        };
        self.on_drive(on_drive)?;
        self.log.add(&Line::Sure(piece.name.clone()))?;
        self.state.sure.insert(piece.name.clone());
        self.putting = None;
        disks.step(Step::Confirmed, &path)?;
        self.state.add(&piece);
        fs::remove_file(&path)?;
        self.say(false)
    }

    /// Whether a piece is on the drive, whole, and holds what it's said to.
    pub(crate) fn is_good(&self, piece: &Piece, all: Option<&mut Sha256>) -> Ran<bool> {
        let stop = || self.workspace.stop.load(Ordering::Relaxed);
        let keys: Vec<_> = self.keys.iter().collect();
        let good = self.drive.is_good(&self.id, piece, &keys, all, &stop)?;
        self.stopped()?;
        Ok(good)
    }

    fn read_back(&self, piece: &Piece, all: Option<&mut Sha256>) -> io::Result<()> {
        let stop = || self.workspace.stop.load(Ordering::Relaxed);
        let keys: Vec<_> = self.keys.iter().collect();
        self.drive.read_back(&self.id, piece, &keys, all, &stop)
    }

    /// The same, and it's written down when it is.
    fn looks_good(&mut self, piece: &Piece, all: Option<&mut Sha256>) -> Ran<bool> {
        let good = self.is_good(piece, all)?;
        if good && self.state.looked.insert(piece.name.clone()) {
            self.log.add(&Line::Looked(piece.name.clone()))?;
        }
        Ok(good)
    }

    /// Looks at everything once more. Whatever isn't right is saved again.
    pub(crate) fn look(&mut self) -> Ran<bool> {
        let there = self.state.pieces.values().filter(|live| !live.list);
        let there: Vec<_> = there.cloned().collect();
        let (mut wrong, mut gone) = (HashSet::new(), HashSet::new());
        for live in &there {
            self.stopped()?;
            match self.drive.length(&live.name) {
                Ok(length) if length == live.length => {}
                // This says nothing of the piece, so it's read.
                Err(error) if !is_an_answer(&error) => self.again()?,
                length => {
                    wrong.insert(live.name.clone());
                    if length.is_err() {
                        gone.insert(live.name.clone());
                    }
                }
            }
        }
        if !wrong.is_empty() {
            if !self.drive.still_there() {
                return Err(WorkError::PlaceGone.into());
            }
            self.again()?;
        }
        if self.all_again {
            let pieces = self.log.pieces(&self.state)?;
            for piece in pieces {
                let piece = piece?;
                if piece.list
                    || wrong.contains(&piece.name)
                    || self.state.looked.contains(&piece.name)
                {
                    continue;
                }
                if !self.looks_good(&piece, None)? {
                    wrong.insert(piece.name);
                }
                self.say(false)?;
                self.stopped_soon()?;
            }
        }
        if !wrong.is_empty() {
            self.put_aside(wrong, &gone)?;
            return Ok(false);
        }
        Ok(true)
    }

    /// Makes sure that the drive has everything in the bundle once, and nothing
    /// else of it. By hand, nobody could tell an older one from the right one.
    /// It's only for when all of it was looked at. False when something had to
    /// be done.
    fn each_once(&mut self) -> Ran<bool> {
        let spare = self.state.spare();
        if !self.make_way(&spare)? {
            return Ok(false);
        }
        if !spare.is_empty() {
            self.state = self.log.state(&self.wrong)?;
        }
        let mixed = self.state.mixed();
        let name = |at| self.state.pieces.get(at).map(|live| live.name.clone());
        let mixed: HashSet<_> = mixed.iter().filter_map(name).collect();
        for piece in self.log.pieces(&self.state)? {
            let piece = piece?;
            if mixed.contains(&piece.name) && !self.move_out(&piece)? {
                self.put_aside([piece.name].into(), &HashSet::new())?;
                return Ok(false);
            }
        }
        Ok(spare.is_empty() && mixed.is_empty())
    }

    /// Seals what the bundle has in this piece again, without the rest of it.
    /// It comes from the drive, because the source may not have it any more.
    /// The piece itself goes once that was looked at. False when it can't be
    /// read.
    fn move_out(&mut self, piece: &Piece) -> Ran<bool> {
        let here = self.state.pieces.iter();
        let here = here.filter(|(_, live)| live.name == piece.name);
        let here: HashSet<u32> = here.map(|(at, _)| *at).collect();
        for _ in 0..2 {
            let (mut sealing, mut sealed) = (self.begin(false)?, Ok(()));
            let mut add = |ready: Ready| {
                if self.state.is_in(Key::of(&ready.held.path()), &here) {
                    sealed = sealing.add(&self.id, ready);
                }
                sealed.is_ok() && !self.workspace.stop.load(Ordering::Relaxed)
            };
            let keys: Vec<_> = self.keys.iter().collect();
            let read = self.drive.contents(piece, &keys, &mut add);
            sealed?;
            self.stopped()?;
            if read.is_ok() {
                self.put(sealing)?;
                return Ok(true);
            }
            if !self.drive.still_there() {
                return Err(WorkError::PlaceGone.into());
            }
        }
        Ok(false)
    }

    /// Goes on as if these weren't there, and the ones that were put aside
    /// already. What was in them is saved again, and only then are they removed.
    fn put_aside(&mut self, mut wrong: HashSet<String>, gone: &HashSet<String>) -> Ran<()> {
        wrong.extend(self.wrong.drain());
        let of_split = |names: &HashSet<String>| -> HashSet<u64> {
            let live = self.state.pieces.values();
            let live = live.filter(|live| names.contains(&live.name));
            live.map(|live| live.number).collect()
        };
        // A split file goes as one.
        let (mut split, lost) = (of_split(&wrong), of_split(gone));
        split.remove(&0);
        let live = self.state.pieces.values();
        let parts = live.filter(|live| split.contains(&live.number));
        wrong.extend(parts.map(|live| live.name.clone()));
        let before = std::mem::replace(&mut self.state, self.log.state(&wrong)?);
        self.was.clear();
        for piece in self.log.pieces(&before)? {
            let piece = piece?;
            let part = piece.holds.first().and_then(|held| held.part.as_ref());
            // What the drive doesn't have any more is saved as it is now.
            let is_gone = part.map_or(gone.contains(&piece.name), |part| {
                lost.contains(&part.number)
            });
            if is_gone || !wrong.contains(&piece.name) {
                continue;
            }
            for held in &piece.holds {
                let key = Key::of(&held.path());
                if let Some(was) = before.there.get(&key)
                    && !self.state.is_done(key)
                {
                    self.was.insert(key, *was);
                }
            }
        }
        self.wrong = wrong;
        Ok(())
    }

    /// Writes down how far it is, now and then.
    fn say(&mut self, now: bool) -> Ran<()> {
        if !now && self.said.elapsed() < self.workspace.every {
            return Ok(());
        }
        self.said = Instant::now();
        let (files, bytes) = self.state.files();
        let mut job = self.job.clone();
        if let Some(saving) = &mut job.saving {
            saving.done = Progress {
                files,
                bytes,
                not_saved: self.state.not.len() as u64,
            };
            saving.left.clone_from(&self.left);
        }
        if self.folder.is_dir() {
            self.workspace.write(&self.id, "job.json", &job)?;
        }
        Ok(())
    }
}

/// Stops in the middle of a copy when it's asked to.
struct StopRead<'a>(File, &'a Workspace<'a>);

impl Read for StopRead<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match self.1.stop.load(Ordering::Relaxed) {
            true => Err(io::ErrorKind::Other.into()),
            false => self.0.read(bytes),
        }
    }
}

/// How far a fingerprint is, in words that [`go_on_from`] understands.
pub(crate) fn so_far(all: &Sha256) -> String {
    hex(&all.serialize())
}

pub(crate) fn go_on_from(so_far: &str) -> Option<Sha256> {
    let at = bytes(so_far)?;
    let at: &SerializedState<Sha256> = at.as_slice().try_into().ok()?;
    Sha256::deserialize(at).ok()
}

impl Drive<'_> {
    pub(crate) fn length(&self, name: &str) -> io::Result<u64> {
        let metadata = fs::symlink_metadata(self.piece(name)?)?;
        match metadata.is_file() {
            true => Ok(metadata.len()),
            false => Err(io::ErrorKind::InvalidInput.into()),
        }
    }

    /// Whether a piece is whole. An error when the drive is gone.
    pub(crate) fn is_good(
        &self,
        bundle: &str,
        piece: &Piece,
        keys: &[&seal::Key],
        mut all: Option<&mut Sha256>,
        stop: &dyn Fn() -> bool,
    ) -> Done<bool> {
        let before = all.as_deref().cloned();
        for _ in 0..2 {
            let read = self.read_back(bundle, piece, keys, all.as_deref_mut(), stop);
            if read.is_ok() || stop() {
                return Ok(read.is_ok());
            }
            if !self.still_there() {
                return Err(WorkError::PlaceGone);
            }
            if let (Some(all), Some(before)) = (all.as_deref_mut(), &before) {
                all.clone_from(before);
            }
        }
        Ok(false)
    }

    /// Hands over all that's in a piece of small things, one by one, as it was
    /// sealed. It ends early when that isn't wanted any more.
    fn contents(
        &self,
        piece: &Piece,
        keys: &[&seal::Key],
        take: &mut dyn FnMut(Ready) -> bool,
    ) -> io::Result<()> {
        let wrong = || io::Error::from(io::ErrorKind::InvalidData);
        let path = self.piece(&piece.name)?;
        self.disks.step(Step::Read, &path)?;
        let sealed = BufReader::with_capacity(CHUNK, PastCache::open(&path)?);
        let mut tar = Reader::new(seal::open_with(keys.iter().copied(), sealed)?);
        for held in &piece.holds {
            let mut member = tar.next()?.ok_or_else(wrong)?;
            member.path = held.path();
            let mut contents = Vec::new();
            Read::take(&mut tar, held.size).read_to_end(&mut contents)?;
            let is = Some(hex(&sha256(&contents)));
            if member.size != held.size || member.is == Type::File && held.sha256 != is {
                return Err(wrong());
            }
            let held = held.clone();
            if !take(Ready {
                member,
                held,
                contents,
            }) {
                break;
            }
        }
        Ok(())
    }

    /// Reads a piece from the drive itself, opens it, and compares all that's
    /// in it. `all` takes in the parts of a split file.
    fn read_back(
        &self,
        bundle: &str,
        piece: &Piece,
        keys: &[&seal::Key],
        mut all: Option<&mut Sha256>,
        stop: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        let wrong = || io::Error::from(io::ErrorKind::InvalidData);
        let path = self.piece(&piece.name)?;
        self.disks.step(Step::Read, &path)?;
        let sealed = PastCache::open(&path)?;
        if sealed.len() != piece.length {
            return Err(wrong());
        }
        if piece.as_found {
            // Some of what's in it can have been damaged already.
            let (mut sealed, mut chunk) = (Hashed::new(sealed), vec![0; CHUNK]);
            while !stop() && sealed.read(&mut chunk)? > 0 {}
            return match !stop() && hex(&sealed.sha256.finalize()) == piece.sha256 {
                true => Ok(()),
                false => Err(wrong()),
            };
        }
        let mut sealed = BufReader::with_capacity(CHUNK, Hashed::new(sealed));
        let opened = seal::open_with(keys.iter().copied(), &mut sealed)?;
        let mut tar = Reader::new(opened);
        let mut expect = |path: Vec<u8>, is: Type, size: u64, mut all: Option<&mut Sha256>| {
            let member = tar.next()?.ok_or_else(wrong)?;
            let path = [bundle.as_bytes(), b"/", &path].concat();
            if (&member.path, member.is, member.size) != (&path, is, size) {
                return Err(wrong());
            }
            let (at, mut own) = (tar.at(), Sha256::new());
            let mut chunk = vec![0; CHUNK.min(size as usize)];
            let mut left = size;
            while left > 0 {
                if stop() {
                    return Err(io::ErrorKind::Other.into());
                }
                let n = tar.read(&mut chunk)?;
                if n == 0 {
                    return Err(wrong());
                }
                left -= n as u64;
                own.update(&chunk[..n]);
                if let Some(all) = all.as_deref_mut() {
                    all.update(&chunk[..n]);
                }
            }
            Ok((at, hex(&own.finalize())))
        };
        for held in &piece.holds {
            let mut path = held.path();
            if let Some(part) = &held.part {
                // Its path is beside it.
                let beside = format!("{}/path", part.folder()).into();
                let (_, found) = expect(beside, Type::File, path.len() as u64, None)?;
                if found != hex(&sha256(&path)) {
                    return Err(wrong());
                }
                path = format!("{}/{}", part.folder(), part.name()).into();
            }
            let is = match held.what {
                What::Folder => Type::Folder,
                What::Link => Type::Link,
                _ => Type::File,
            };
            let (at, found) = expect(path, is, held.size, all.as_deref_mut())?;
            if at != held.at || is == Type::File && held.sha256.as_deref() != Some(&found[..]) {
                return Err(wrong());
            }
        }
        if tar.next()?.is_some() {
            return Err(wrong());
        }
        let sealed = sealed.into_inner();
        match hex(&sealed.sha256.finalize()) == piece.sha256 && sealed.length == piece.length {
            true => Ok(()),
            false => Err(wrong()),
        }
    }
}
