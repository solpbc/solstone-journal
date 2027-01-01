// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::decode::{Decoder, unpacks};
use crate::entry::{Entry, Format, Kind, Opened, Problem, What};
use crate::kind::{self, HEAD};
use crate::limits::Limits;
use crate::locked::{Lock, Password, Unlocked};
use crate::meter::{Budget, Charged, Contents, Counted, Meter, Signal, drain, hex, unhex};
use crate::readat::{Bytes, Cursor, FileBytes, Stamp, part};
use crate::scratch::Scratch;
use crate::tarball::{self, Feed, Tar};
use crate::walk::{self, Found, Walk};
use crate::workspace::Wait;
use crate::zipfile::{self, Directory};

/// Where a bundle comes from.
#[derive(Debug, Clone)]
pub enum Source {
    /// Everything in a folder, or on a drive.
    Folder(PathBuf),
    /// Files that arrived together.
    Files(Vec<PathBuf>),
}

pub struct Options<'a> {
    pub limits: Limits,
    /// A folder for unpacking nested containers. It's left empty.
    pub scratch: PathBuf,
    /// Folders to leave out, when they turn up inside the source. Scratch is
    /// always left out.
    pub skip: Vec<PathBuf>,
    /// Set this to stop, from any thread.
    pub stop: Arc<AtomicBool>,
    /// Asked after every failed read, and at the end: is the drive the source
    /// is on still there? The computer can remember a folder after its drive
    /// has gone, so only the caller can really tell.
    pub still_there: &'a dyn Fn() -> bool,
    pub resume: Option<Resume>,
    /// What opens the source, when that's one locked zip. What's locked inside
    /// of it has a password of its own.
    pub password: Option<&'a Password>,
}

/// Where the list goes.
///
/// After a stop or a failure, drop every entry that came after the last
/// checkpoint. Resuming from it sends them again, with the same ids.
pub trait Sink {
    fn entry(&mut self, entry: &Entry) -> io::Result<()>;

    /// How many bytes of a file with this path are kept for [`Self::file`].
    fn wants(&self, _path: &str) -> u64 {
        0
    }

    /// Comes right before the entry of a file that something was wanted of.
    /// The bytes are the ones its SHA-256 is of. None when there are more.
    fn file(&mut self, _file: Insides<'_>) -> io::Result<()> {
        Ok(())
    }

    fn checkpoint(&mut self, checkpoint: &Checkpoint) -> io::Result<()>;
}

/// A file that was read to its end just now.
#[derive(Debug)]
pub struct Insides<'a> {
    pub entry: &'a Entry,
    /// The names of the containers it's in, outermost first.
    pub around: Vec<&'a str>,
    pub bytes: Option<Vec<u8>>,
}

/// How far a listing got.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    /// The top-level item this is about. It's done, unless `inside` is set.
    at: Vec<String>,
    seen: Seen,
    next_id: u64,
    summary: Summary,
    bundle_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    inside: Option<Inside>,
}

impl Checkpoint {
    /// The counts up to here.
    pub fn summary(&self) -> Summary {
        self.summary
    }
}

/// A top-level item as it was when the walk came to it. If it isn't the same
/// when a listing resumes, another drive may be in its place, or none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Seen {
    what: Option<What>,
    size: Option<u64>,
    modified: Option<String>,
}

/// A top-level container that was only partly gone through.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Inside {
    id: u64,
    sha256: [u8; 32],
    size: u64,
    modified: Option<String>,
    /// The SHA-256 of its first and last bytes. All of it would take as long
    /// to read again as it did the first time, so this is what tells it from
    /// another file with the same size and date.
    ends: [u8; 32],
    /// What it turned out to be.
    format: Format,
    /// How many of its members are done.
    members: u64,
    /// Nothing more can be read in it.
    ended: bool,
    budget: Budget,
    so_far: SoFar,
}

/// A checkpoint, and the containers that the entries before it went through.
pub struct Resume {
    pub checkpoint: Checkpoint,
    pub finished: Finished,
}

/// Containers that were gone through, so that a copy isn't opened again. The
/// list itself says which they are.
#[derive(Debug, Clone)]
pub struct Finished {
    by_contents: HashMap<[u8; 32], u64>,
    most: usize,
}

impl Finished {
    pub fn new(limits: &Limits) -> Self {
        Self {
            by_contents: HashMap::new(),
            most: limits.remembered,
        }
    }

    /// Takes in the next entry of the list. They all have to come, in order.
    pub fn add(&mut self, entry: &Entry) {
        if entry.parent.is_none() && entry.problem == Some(Problem::Changed) {
            // What was read in it may not go with the fingerprints it was
            // read by, at any depth.
            self.by_contents.retain(|_, id| *id < entry.id);
        }
        if entry.is_done()
            && self.by_contents.len() < self.most
            && let Some(sha256) = entry.sha256.as_deref().and_then(unhex)
            && let Some(format) = entry.format
        {
            let contents = contents_key(sha256, &entry.path, format);
            self.by_contents.entry(contents).or_insert(entry.id);
        }
    }
}

/// Two containers with the same key have the same files in them.
fn contents_key(sha256: [u8; 32], path: &str, format: Format) -> [u8; 32] {
    let read_as = kind::read_as(path, format);
    if read_as.is_empty() {
        return sha256;
    }
    let key = Sha256::new().chain_update(sha256).chain_update(read_as);
    key.finalize().into()
}

/// Counts for the whole list, the part before a resume included.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub entries: u64,
    pub files: u64,
    pub problems: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum ListError {
    #[error("the listing was stopped")]
    Stopped,
    /// Resume from the last checkpoint once it's back.
    #[error("the bundle's source is no longer there")]
    SourceGone,
    /// Start again: what's there isn't what was listed.
    #[error("the bundle's source changed since the last checkpoint")]
    SourceChanged,
    #[error("the list couldn't be saved")]
    Sink(#[source] io::Error),
}

type Step<T> = Result<T, ListError>;

/// Lists every file in `source`, at every depth.
pub fn list(source: &Source, options: Options<'_>, sink: &mut dyn Sink) -> Step<Summary> {
    let mut skip = options.skip;
    skip.push(options.scratch.clone());
    let walk = Walk::new(source, &skip).map_err(|_| ListError::SourceGone)?;
    let root = match source {
        Source::Folder(folder) => Some(folder.as_path()),
        Source::Files(_) => None,
    };
    let (resume, finished) = match options.resume {
        Some(resume) => (Some(resume.checkpoint), resume.finished),
        None => (None, Finished::new(&options.limits)),
    };
    let mut lister = Lister {
        meter: Meter::new(&options.limits, options.stop),
        scratch: Scratch::new(options.scratch, &options.limits),
        limits: options.limits,
        still_there: options.still_there,
        root,
        sink,
        next_id: 0,
        summary: Summary::default(),
        at: Vec::new(),
        seen: Seen::default(),
        finished,
        opening: Vec::new(),
        kept: None,
        password: options.password,
        is_behind_password: false,
    };
    let done = lister.run(walk, resume);
    debug_assert_eq!(lister.scratch.used(), 0);
    done
}

/// How many of a zip's files need a password.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Locks {
    pub files: u64,
    pub locked: u64,
    /// These are locked in a way that nothing here opens, whatever the password
    /// is.
    pub closed: u64,
}

impl Locks {
    /// What one on its own waits for. One locked file is enough.
    pub(crate) fn wait(self) -> Option<Wait> {
        match self {
            Self { closed: 1.., .. } => Some(Wait::UnknownLock),
            Self { locked: 1.., .. } => Some(Wait::Locked),
            _ => None,
        }
    }
}

/// Looks for locked files in a zip, from its own list alone. An error means
/// it can't be opened as a zip at all, or [not read](is_about_contents).
pub fn locks(zip: &Path) -> io::Result<Locks> {
    let (file, metadata) = walk::open(zip)?;
    let bytes: Bytes = Rc::new(FileBytes::new(file, metadata.len()));
    let meter = Meter::new(&Limits::with_scratch(0), Arc::default());
    // A book or an app can be a zip underneath. Nobody opens those as one.
    let mut head = Vec::new();
    let start = Cursor::new(&bytes, 0, &meter);
    start.take(HEAD).read_to_end(&mut head)?;
    if kind::format(&head, &zip.to_string_lossy()) != Some(Format::Zip) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut locks = Locks::default();
    let mut directory = match Directory::open(&bytes, &meter) {
        // Its list of names is locked too.
        Err(_) if zipfile::starts_closed(&bytes, &meter)? => {
            (locks.files, locks.closed) = (1, 1);
            return Ok(locks);
        }
        directory => directory?,
    };
    loop {
        match directory.next() {
            Ok(Some(member)) if member.what == What::Folder => {}
            Ok(Some(member)) => {
                locks.files += 1;
                locks.locked += u64::from(member.lock.is_some_and(Lock::can_open));
                locks.closed += u64::from(member.lock.is_some_and(|lock| !lock.can_open()));
            }
            Err(error) if locks.files == 0 || !is_about_contents(&error) => return Err(error),
            // What it did name still counts.
            Ok(None) | Err(_) => return Ok(locks),
        }
    }
}

/// Whether a password opens any of a zip's files, and then how it's written
/// down in this one. An error means that nobody can tell, because the zip can't
/// be read.
pub fn is_password(
    zip: &Path,
    password: &Password,
    stop: Arc<AtomicBool>,
) -> io::Result<Option<Password>> {
    /// Files in one zip can have different ones.
    const FEW: usize = 8;
    let (file, metadata) = walk::open(zip)?;
    let bytes: Bytes = Rc::new(FileBytes::new(file, metadata.len()));
    let limits = Limits::with_scratch(0);
    let meter = Meter::new(&limits, stop);
    let mut directory = Directory::open(&bytes, &meter)?;
    // The quickest ones to read come first. What's nearly empty proves little,
    // and with the old lock an empty file proves nothing.
    let proves = |member: &zipfile::Member| match member.lock {
        Some(Lock::Aes { .. }) => 0,
        _ if !unpacks(member.method) => 3,
        _ if member.size >= 4 => 0,
        _ if member.size > 0 => 1,
        _ => 2,
    };
    let can_show = |member: &zipfile::Member| {
        let fits = |lock: Lock| lock.can_open() && member.stored >= lock.takes();
        member.what != What::Folder && member.lock.is_some_and(fits)
    };
    let order = |member: &zipfile::Member| (proves(member), member.stored);
    let mut few: Vec<zipfile::Member> = Vec::with_capacity(FEW + 1);
    loop {
        match directory.next() {
            Ok(Some(member)) if can_show(&member) => {
                let at = few.partition_point(|other| order(other) <= order(&member));
                few.insert(at, member);
                few.truncate(FEW);
            }
            Ok(Some(_)) => {}
            Err(error) if few.is_empty() || !is_about_contents(&error) => return Err(error),
            Ok(None) | Err(_) => break,
        }
    }
    if let Some(best) = few.first().map(proves) {
        few.retain(|member| proves(member) == best);
    }
    for password in password.ways() {
        for member in &few {
            let opened = directory.contents_of(member).and_then(|found| {
                let packed = part(&bytes, found.start, member.stored);
                shows(&packed, member, &password, &limits, &meter)
            });
            if let Ok(true) = opened {
                return Ok(Some(password));
            }
            let is_cut_off = matches!(
                meter.take_signal(),
                Some(Signal::Stopped | Signal::Unreadable)
            );
            if is_cut_off || meter.stopped() {
                return Err(opened.err().unwrap_or(io::ErrorKind::Other.into()));
            }
            // Otherwise it's another password, or the file is damaged.
        }
    }
    Ok(None)
}

/// Whether an error says something of what's in a file. Any other one is about
/// the disk, and says nothing of it.
pub(crate) fn is_about_contents(error: &io::Error) -> bool {
    use io::ErrorKind::{InvalidData, InvalidInput, OutOfMemory, UnexpectedEof, Unsupported};
    let about = [
        InvalidData,
        InvalidInput,
        OutOfMemory,
        UnexpectedEof,
        Unsupported,
    ];
    about.contains(&error.kind())
}

/// Whether what comes out with this password is surely the file. Of a large one
/// only the start is unpacked.
fn shows(
    packed: &Bytes,
    member: &zipfile::Member,
    password: &Password,
    limits: &Limits,
    meter: &Rc<Meter>,
) -> io::Result<bool> {
    const LARGE: u64 = 16 << 20;
    const START: u64 = 1 << 20;
    let Some(lock) = member.lock else {
        return Ok(false);
    };
    let from = Cursor::new(packed, 0, meter);
    let Some(mut opened) = Unlocked::open(lock, password, from, member.stored)? else {
        return Ok(false);
    };
    if matches!(lock, Lock::Aes { .. }) && member.stored <= LARGE {
        // That's proof however it's packed.
        return opened.proves_whole();
    }
    if !unpacks(member.method) {
        // All there is to go by then is what the lock itself says.
        return Ok(true);
    }
    let is_large = member.stored.max(member.size) > LARGE;
    let most = if is_large { START } else { member.size };
    let contents = Decoder::zip_entry(member.method, &mut opened, member.size, limits, meter);
    let contents = match contents {
        // How it's packed made sense, and it only takes too much memory.
        Err(error) if error.kind() == io::ErrorKind::OutOfMemory => return Ok(true),
        contents => contents?,
    };
    let (mut contents, mut crc32) = (contents.take(most), crc32fast::Hasher::new());
    let (mut length, mut buf) = (0, vec![0; 64 * 1024]);
    loop {
        match contents.read(&mut buf) {
            Ok(0) => break,
            Ok(read) => {
                crc32.update(&buf[..read]);
                length += read as u64;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted && !meter.stopped() => {}
            Err(error) if error.kind() == io::ErrorKind::OutOfMemory => return Ok(true),
            Err(error) => return Err(error),
        }
    }
    let is_long_enough = length == most.min(member.size);
    if is_large || !is_long_enough {
        return Ok(is_long_enough);
    }
    Ok(member.crc32 == Some(crc32.finalize()))
}

/// What's known about an item before it's read.
struct Item {
    id: u64,
    parent: Option<u64>,
    /// How many containers it's inside.
    depth: usize,
    path: String,
    raw_path: Option<String>,
    what: What,
    size: Option<u64>,
    stored: Option<u64>,
    modified: Option<String>,
    offset: Option<u64>,
    link: Option<String>,
}

/// What a zip says its entry's contents should be.
#[derive(Clone, Copy, Default)]
struct Expected {
    size: Option<u64>,
    crc32: Option<u32>,
}

impl Expected {
    fn of(member: &zipfile::Member) -> Self {
        Self {
            size: Some(member.size),
            crc32: member.crc32,
        }
    }
}

/// What's come out of a container.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
struct SoFar {
    files: u64,
    locked: u64,
    problem: Option<Problem>,
    cut: bool,
}

/// Remembers what goes through it, up to a point.
struct Keeping<'r> {
    from: &'r mut dyn Read,
    /// None once it was more than that, or when none of it is wanted.
    bytes: Option<Vec<u8>>,
    most: u64,
}

impl Keeping<'_> {
    fn kept(self, item: &Item, whole: bool) -> Option<(u64, Option<Vec<u8>>)> {
        (self.most > 0 && whole).then_some((item.id, self.bytes))
    }
}

impl Read for Keeping<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.from.read(buf)?;
        if let Some(bytes) = &mut self.bytes {
            if (bytes.len() + n) as u64 > self.most {
                self.bytes = None;
            } else {
                bytes.extend_from_slice(&buf[..n]);
            }
        }
        Ok(n)
    }
}

/// A container that's being gone through.
struct Open<'a> {
    item: &'a Item,
    level: usize,
    so_far: SoFar,
    format: Format,
    /// Members already listed before a resume, and what to go back to.
    skip: Option<(u64, Budget)>,
    members: u64,
    ended: bool,
    /// What a checkpoint needs to know, for a container at the top: its
    /// SHA-256, its size and its ends.
    top: Option<([u8; 32], u64, [u8; 32])>,
}

struct Lister<'a> {
    limits: Limits,
    meter: Rc<Meter>,
    scratch: Scratch,
    still_there: &'a dyn Fn() -> bool,
    root: Option<&'a Path>,
    sink: &'a mut dyn Sink,
    next_id: u64,
    summary: Summary,
    /// The top-level item being listed.
    at: Vec<String>,
    seen: Seen,
    finished: Finished,
    /// Containers open right now, outermost first, with their names.
    opening: Vec<([u8; 32], u64, String)>,
    /// What was read last, when the sink wants it, and whose it is.
    kept: Option<(u64, Option<Vec<u8>>)>,
    password: Option<&'a Password>,
    /// It's going through something that only the password opens.
    is_behind_password: bool,
}

impl Lister<'_> {
    fn run(&mut self, walk: Walk, resume: Option<Checkpoint>) -> Step<Summary> {
        let mut resume = resume;
        if let Some(from) = &resume {
            self.next_id = from.next_id;
            self.summary = from.summary;
            self.meter.restore(Budget {
                bundle_bytes: from.bundle_bytes,
                bytes: 0,
                entries: 0,
                spent: false,
            });
        }
        for found in walk {
            if self.meter.stopped() {
                return Err(ListError::Stopped);
            }
            let seen = Seen {
                what: found.what,
                size: found.size,
                modified: found.modified.clone(),
            };
            let mut inside = None;
            if let Some(from) = resume.take_if(|from| from.at <= found.at) {
                if found.what.is_none() {
                    self.unreadable()?;
                }
                if from.at != found.at || from.seen != seen {
                    return Err(ListError::SourceChanged);
                }
                inside = from.inside;
                if inside.is_none() {
                    continue;
                }
            }
            if resume.is_some() {
                // It was listed before.
                continue;
            }
            self.at.clone_from(&found.at);
            self.seen = seen;
            self.top(found, inside)?;
            self.checkpoint(None)?;
        }
        // A folder whose drive has gone can look like one that's empty.
        self.unreadable()?;
        if resume.is_some() {
            return Err(ListError::SourceChanged);
        }
        Ok(self.summary)
    }

    fn checkpoint(&mut self, inside: Option<Inside>) -> Step<()> {
        let checkpoint = Checkpoint {
            at: self.at.clone(),
            seen: self.seen.clone(),
            next_id: self.next_id,
            summary: self.summary,
            bundle_bytes: self.meter.budget().bundle_bytes,
            inside,
        };
        self.sink.checkpoint(&checkpoint).map_err(ListError::Sink)
    }

    fn id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// A failed read is the item's problem only while the source is there.
    fn unreadable(&self) -> Step<Problem> {
        let root = self
            .root
            .is_none_or(|root| std::fs::symlink_metadata(root).is_ok());
        if root && (self.still_there)() {
            Ok(Problem::CouldNotRead)
        } else {
            Err(ListError::SourceGone)
        }
    }

    fn problem(&self, error: &io::Error) -> Step<Problem> {
        if self.meter.stopped() {
            return Err(ListError::Stopped);
        }
        match self.meter.take_signal() {
            Some(Signal::Stopped) => Err(ListError::Stopped),
            Some(Signal::Unreadable) => self.unreadable(),
            Some(Signal::TooFar) => Ok(Problem::ExpandsTooFar),
            Some(Signal::NoRoom) => Ok(Problem::NoRoom),
            None => Ok(match error.kind() {
                io::ErrorKind::Unsupported => Problem::UnknownFormat,
                io::ErrorKind::OutOfMemory => Problem::CouldNotRead,
                _ => Problem::Damaged,
            }),
        }
    }

    /// One item of the source itself.
    fn top(&mut self, found: Found, inside: Option<Inside>) -> Step<()> {
        let mut item = Item {
            id: match &inside {
                Some(inside) => inside.id,
                None => self.id(),
            },
            parent: None,
            depth: 0,
            what: found.what.unwrap_or(What::File),
            path: found.path,
            raw_path: found.raw_path,
            size: found.size,
            stored: None,
            modified: found.modified,
            offset: None,
            link: found.link,
        };
        if found.empty {
            // Its drive can be back by the time the list ends.
            self.unreadable()?;
        }
        if found.what.is_none() || found.unreadable {
            let mut problem = self.unreadable()?;
            if inside.is_some() {
                return Err(ListError::SourceChanged);
            }
            if found.systems_own {
                problem = Problem::SystemsOwn;
            }
            return self.emit(item.entry().with(problem));
        }
        if item.what != What::File {
            if inside.is_some() {
                return Err(ListError::SourceChanged);
            }
            return self.emit(item.entry());
        }
        let opened = walk::open(&found.file).and_then(|(file, _)| {
            let bytes = FileBytes::new(file, 0);
            Ok((bytes.refresh()?, Rc::new(bytes)))
        });
        let (stamp, file) = match opened {
            Ok(opened) => opened,
            Err(_) => {
                let problem = self.unreadable()?;
                if inside.is_some() {
                    return Err(ListError::SourceChanged);
                }
                return self.emit(item.entry().with(problem));
            }
        };
        // It may have changed since the folder was read.
        item.size = Some(stamp.0);
        item.modified = stamp.1.and_then(walk::rfc3339);
        self.top_file(item, file, stamp, inside)
    }

    fn top_file(
        &mut self,
        mut item: Item,
        file: Rc<FileBytes>,
        mut stamp: Stamp,
        inside: Option<Inside>,
    ) -> Step<()> {
        if let Some(inside) = inside {
            if inside.size != stamp.0 || inside.modified != item.modified {
                return Err(ListError::SourceChanged);
            }
            let bytes: Bytes = Rc::clone(&file) as Bytes;
            let Ok(Some(format)) = self.sniff(&bytes, &item.path)? else {
                return Err(ListError::SourceChanged);
            };
            let sha256 = inside.sha256;
            let (mut entry, _) = self.container(&item, &bytes, sha256, format, Some(inside))?;
            if self.changed(&file, stamp)? {
                entry = entry.with(Problem::Changed);
            }
            return self.emit(entry);
        }
        let bytes: Bytes = Rc::clone(&file) as Bytes;
        let mut read = self.contents(&item, &mut Cursor::new(&bytes, 0, &self.meter))?;
        if self.changed(&file, stamp)? {
            // Once more, as it is now.
            stamp = match file.refresh() {
                Ok(now) => now,
                Err(_) => return self.emit(item.entry().with(self.unreadable()?)),
            };
            item.size = Some(stamp.0);
            item.modified = stamp.1.and_then(walk::rfc3339);
            read = self.contents(&item, &mut Cursor::new(&bytes, 0, &self.meter))?;
            if self.changed(&file, stamp)? {
                return self.emit(item.entry().with(Problem::Changed));
            }
        }
        let entry = match read {
            Ok(contents) => self.known(&item, &bytes, contents, None)?.0,
            Err(problem) => item.entry().with(problem),
        };
        let changed = self.changed(&file, stamp)?;
        self.emit(if changed {
            entry.with(Problem::Changed)
        } else {
            entry
        })
    }

    /// Whether a file isn't what it was when `stamp` was taken.
    fn changed(&self, file: &FileBytes, stamp: Stamp) -> Step<bool> {
        match file.stamp() {
            Ok(now) => Ok(now != stamp),
            Err(_) => self.unreadable().map(|_| true),
        }
    }

    fn emit(&mut self, mut entry: Entry) -> Step<()> {
        entry.behind_password |= self.is_behind_password;
        self.summary.entries += 1;
        self.summary.files += u64::from(entry.what == What::File);
        self.summary.problems += u64::from(entry.problem.is_some());
        self.finished.add(&entry);
        let is_one = entry.format.is_none() && entry.sha256.is_some();
        if let Some((_, bytes)) = self.kept.take_if(|(id, _)| *id == entry.id)
            && is_one
            && entry.problem != Some(Problem::Changed)
        {
            let around = self.opening.iter().map(|(_, _, name)| name.as_str());
            let around = around.collect();
            let file = Insides {
                entry: &entry,
                around,
                bytes,
            };
            self.sink.file(file).map_err(ListError::Sink)?;
        }
        self.sink.entry(&entry).map_err(ListError::Sink)
    }

    /// Reads an item to its end.
    fn contents(&mut self, item: &Item, from: &mut dyn Read) -> Step<Result<Contents, Problem>> {
        let mut from = self.keeping(item, from);
        let mut counted = Counted::new(&mut from);
        self.meter.take_signal();
        let read = drain(&mut counted);
        let contents = self.outcome(read, counted.finish())?;
        self.kept = from.kept(item, contents.is_ok());
        Ok(contents)
    }

    fn keeping<'r>(&mut self, item: &Item, from: &'r mut dyn Read) -> Keeping<'r> {
        self.kept = None;
        let most = self.sink.wants(&item.path);
        Keeping {
            from,
            bytes: (most > 0).then(Vec::new),
            most,
        }
    }

    /// A decompressor can take our refusal for the end of its input, so a
    /// refusal counts even when it reported none.
    fn outcome(
        &mut self,
        read: io::Result<()>,
        contents: Contents,
    ) -> Step<Result<Contents, Problem>> {
        let read = match self.meter.take_signal() {
            Some(signal) => Err(self.meter.raise(signal)),
            None => read,
        };
        match read {
            Ok(()) => Ok(Ok(contents)),
            Err(error) => Ok(Err(self.problem(&error)?)),
        }
    }

    /// What kind of container it is, if it's one.
    fn sniff(&mut self, bytes: &Bytes, path: &str) -> Step<Result<Option<Format>, Problem>> {
        let mut head = Vec::new();
        let read = Cursor::new(bytes, 0, &self.meter)
            .take(kind::HEAD)
            .read_to_end(&mut head);
        match read {
            Ok(_) => Ok(Ok(kind::format(&head, path))),
            Err(error) => self.problem(&error).map(Err),
        }
    }

    /// An item whose bytes can be read anywhere, and have been read once.
    /// Returns its line, and whether something inside it was cut.
    fn known(
        &mut self,
        item: &Item,
        bytes: &Bytes,
        contents: Contents,
        problem: Option<Problem>,
    ) -> Step<(Entry, bool)> {
        let (mut entry, cut) = match self.sniff(bytes, &item.path)? {
            Ok(Some(format)) => self.container(item, bytes, contents.sha256, format, None)?,
            Ok(None) => (item.entry(), false),
            // It was read once, and can't be now. It may well be a container.
            Err(problem) => (item.entry().with(problem), true),
        };
        entry.size = Some(contents.size);
        entry.sha256 = Some(hex(&contents.sha256));
        entry.problem = entry.problem.or(problem);
        Ok((entry, cut))
    }

    /// A container, once its SHA-256 is known.
    fn container(
        &mut self,
        item: &Item,
        bytes: &Bytes,
        sha256: [u8; 32],
        format: Format,
        resume: Option<Inside>,
    ) -> Step<(Entry, bool)> {
        let mut entry = item.entry();
        entry.kind = Kind::Bundle;
        entry.sha256 = Some(hex(&sha256));
        entry.format = Some(format);
        entry.opened = Some(Opened::KeptNotOpened);
        if format == Format::Other {
            return Ok((entry.with(Problem::UnknownFormat), false));
        }
        let key = contents_key(sha256, &item.path, format);
        let around = self.opening.iter().find(|(open, ..)| *open == key);
        let around = around.map(|(_, id, _)| *id);
        if let Some(same) = around.or(self.finished.by_contents.get(&key).copied()) {
            entry.same_as = Some(same);
            return Ok((entry.with(Problem::AlreadyOpened), false));
        }
        if item.depth > self.limits.depth {
            entry.cut = true;
            return Ok((entry.with(Problem::TooDeep), true));
        }

        let mut top = None;
        if item.depth == 0 {
            let Ok(ends) = self.ends(bytes) else {
                entry.cut = true;
                return Ok((entry.with(self.unreadable()?), true));
            };
            if resume.as_ref().is_some_and(|inside| inside.ends != ends) {
                return Err(ListError::SourceChanged);
            }
            top = Some((sha256, bytes.len(), ends));
        }
        let level = self.meter.enter(&self.limits, bytes.len());
        self.opening.push((key, item.id, item.path.clone()));
        let mut open = Open {
            item,
            level,
            so_far: SoFar::default(),
            format,
            skip: None,
            members: 0,
            ended: false,
            top,
        };
        if let Some(inside) = resume {
            open.so_far = inside.so_far;
            if inside.ended || inside.budget.spent {
                open.format = inside.format;
                open.ended = true;
                self.meter.restore(inside.budget);
            } else {
                // Going back over what's done costs the bundle nothing.
                self.meter.bundle_is_free();
                open.skip = Some((inside.members, inside.budget));
            }
        }
        if !open.ended {
            match format {
                Format::Zip => self.zip(&mut open, bytes)?,
                Format::Tar => {
                    let mut tar = Tar::new(Feed::Bytes(Rc::clone(bytes)), &self.meter);
                    self.tar(&mut open, &mut tar)?;
                }
                _ => self.compressed(&mut open, bytes)?,
            }
        }
        if open.skip.is_some() {
            // It ended before the place it had got to last time.
            return Err(ListError::SourceChanged);
        }
        let so_far = open.so_far;
        self.opening.pop();
        let spent = self.meter.leave(level);
        let cut = so_far.cut || spent || so_far.problem.is_some_and(Problem::can_pass);

        entry.format = Some(open.format);
        entry.cut = cut;
        entry.opened = Some(if so_far.files == 0 && so_far.problem.is_some() {
            Opened::KeptNotOpened
        } else if so_far.files > 0 && so_far.files == so_far.locked {
            Opened::ListedOnly
        } else {
            Opened::Opened
        });
        entry.problem = if spent {
            Some(Problem::ExpandsTooFar)
        } else {
            let locked = (so_far.locked > 0).then_some(Problem::Locked);
            so_far.problem.or(locked)
        };
        Ok((entry, cut))
    }

    fn ends(&self, bytes: &Bytes) -> io::Result<[u8; 32]> {
        const END: u64 = 64 * 1024;
        let mut both = Vec::new();
        for start in [0, bytes.len().saturating_sub(END)] {
            let from = Cursor::new(bytes, start, &self.meter);
            from.take(END).read_to_end(&mut both)?;
        }
        Ok(Sha256::digest(&both).into())
    }

    /// Whether the next member was already listed before a resume. When the
    /// last of those has been passed, the budget goes back to what it was.
    fn was_listed(&mut self, open: &mut Open<'_>) -> bool {
        match open.skip {
            Some((members, _)) if open.members < members => true,
            Some((_, budget)) => {
                self.meter.restore(budget);
                open.skip = None;
                false
            }
            None => false,
        }
    }

    /// One member is done, with everything inside it.
    fn member_done(&mut self, open: &mut Open<'_>, entry: Entry, cut: bool) -> Step<()> {
        open.members += 1;
        open.so_far.cut |= cut;
        if entry.what == What::File {
            open.so_far.files += 1;
            open.so_far.locked +=
                u64::from(entry.problem == Some(Problem::Locked) && entry.format.is_none());
        }
        self.emit(entry)?;
        if self.meter.stopped() {
            return Err(ListError::Stopped);
        }
        let Some((sha256, size, ends)) = open.top else {
            return Ok(());
        };
        self.checkpoint(Some(Inside {
            id: open.item.id,
            sha256,
            size,
            modified: open.item.modified.clone(),
            ends,
            format: open.format,
            members: open.members,
            ended: open.ended,
            budget: self.meter.budget(),
            so_far: open.so_far,
        }))
    }

    fn inside(&mut self, open: &Open<'_>, path: String, raw_path: Option<&[u8]>) -> Item {
        Item {
            id: self.id(),
            parent: Some(open.item.id),
            depth: open.item.depth + 1,
            path,
            raw_path: raw_path.map(hex),
            what: What::File,
            size: None,
            stored: None,
            modified: None,
            offset: None,
            link: None,
        }
    }

    fn zip(&mut self, open: &mut Open<'_>, bytes: &Bytes) -> Step<()> {
        let mut directory = match Directory::open(bytes, &self.meter) {
            Ok(directory) => directory,
            Err(error) => {
                let mut problem = self.problem(&error)?;
                if problem == Problem::Damaged {
                    match zipfile::starts_closed(bytes, &self.meter) {
                        // Its list of names is locked too.
                        Ok(true) => problem = Problem::UnknownFormat,
                        Ok(false) => {}
                        Err(error) => problem = self.problem(&error)?,
                    }
                }
                open.so_far.problem = Some(problem);
                return Ok(());
            }
        };
        while !self.meter.is_spent(open.level) {
            let listed = self.was_listed(open);
            let member = match directory.next() {
                Ok(Some(member)) => member,
                Ok(None) => {
                    open.so_far.problem = match directory.is_whole() {
                        Ok(true) => None,
                        Ok(false) => Some(Problem::Damaged),
                        Err(error) => Some(self.problem(&error)?),
                    };
                    break;
                }
                Err(error) => {
                    open.so_far.problem = Some(self.problem(&error)?);
                    break;
                }
            };
            if listed {
                // It still explains a part of the zip.
                if let Err(error) = directory.contents_of(&member) {
                    self.problem(&error)?;
                }
                open.members += 1;
                continue;
            }
            if !self.meter.entry() {
                break;
            }
            let mut item = self.inside(open, member.path.clone(), member.raw_path.as_deref());
            item.what = member.what;
            item.modified.clone_from(&member.modified);
            if member.what != What::Folder {
                item.stored = Some(member.stored);
                item.size = Some(member.size);
            }
            let (entry, cut) = self.zip_member(item, &member, &mut directory, bytes)?;
            self.member_done(open, entry, cut)?;
        }
        Ok(())
    }

    fn zip_member(
        &mut self,
        item: Item,
        member: &zipfile::Member,
        directory: &mut Directory,
        bytes: &Bytes,
    ) -> Step<(Entry, bool)> {
        self.meter.take_signal();
        let found = match directory.contents_of(member) {
            Ok(found) => found,
            Err(error) => return self.unread(&item, &error),
        };
        let (mut entry, cut) = self.zip_contents(item, member, directory, bytes, found.start)?;
        if !found.as_listed {
            entry.problem = entry.problem.or(Some(Problem::Damaged));
        }
        Ok((entry, cut))
    }

    fn zip_contents(
        &mut self,
        mut item: Item,
        member: &zipfile::Member,
        directory: &Directory,
        bytes: &Bytes,
        start: u64,
    ) -> Step<(Entry, bool)> {
        if member.what == What::Folder {
            return Ok((item.entry(), false));
        }
        let packed = part(bytes, start, member.stored);
        if let Some(lock) = member.lock {
            return self.locked(&item, member, lock, directory, &packed, start);
        }
        if member.method == 0 && member.what == What::File {
            item.offset = Some(start);
            return self.in_place(&item, &packed, Expected::of(member));
        }
        let from = Cursor::new(&packed, 0, &self.meter);
        self.unpacked(&item, member, directory, from, start)
    }

    /// A file that needs a password.
    fn locked(
        &mut self,
        item: &Item,
        member: &zipfile::Member,
        lock: Lock,
        directory: &Directory,
        packed: &Bytes,
        start: u64,
    ) -> Step<(Entry, bool)> {
        if !lock.can_open() {
            return Ok((item.entry().with(Problem::UnknownFormat), false));
        }
        let from = Cursor::new(packed, 0, &self.meter);
        let password = self.password.filter(|_| item.depth == 1);
        let opened = password.map(|password| Unlocked::open(lock, password, from, member.stored));
        let mut opened = match opened.transpose() {
            Ok(Some(Some(opened))) => opened,
            Ok(_) => return Ok((item.entry().with(Problem::Locked), false)),
            Err(error) => return self.unread(item, &error),
        };
        let at = start.saturating_add(lock.head());
        self.is_behind_password = true;
        let unpacked = self.unpacked(item, member, directory, &mut opened, at);
        self.is_behind_password = false;
        let (mut entry, cut) = unpacked?;
        entry.behind_password = true;
        if entry.problem.is_none() {
            match opened.proves_whole() {
                Ok(true) => {}
                Ok(false) => entry = entry.with(Problem::Damaged),
                Err(error) => return self.unread(item, &error),
            }
        }
        Ok((entry, cut))
    }

    /// A file's bytes, as they're packed, from `start` on in the zip.
    fn unpacked(
        &mut self,
        item: &Item,
        member: &zipfile::Member,
        directory: &Directory,
        from: impl Read,
        start: u64,
    ) -> Step<(Entry, bool)> {
        let decoder =
            Decoder::zip_entry(member.method, from, member.size, &self.limits, &self.meter);
        // One byte more than it promised is enough to know it lied.
        let mut contents = match decoder {
            Ok(decoder) => decoder.take(member.size.saturating_add(1)),
            Err(error) => return self.unread(item, &error),
        };
        let (mut entry, mut cut) = if member.what == What::Link {
            let mut target = Vec::new();
            let mut start = (&mut contents).take(zipfile::MAX_LINK);
            if let Err(error) = start.read_to_end(&mut target) {
                return self.unread(item, &error);
            }
            let mut entry = item.entry();
            if member
                .crc32
                .is_none_or(|crc32| crc32fast::hash(&target) == crc32)
            {
                entry.link = Some(String::from_utf8_lossy(&target).into_owned());
            } else {
                entry = entry.with(Problem::Damaged);
            }
            (entry, false)
        } else {
            self.streamed(item, &mut contents, Expected::of(member))?
        };
        // It said it takes more space than it needed. That can be another file.
        let stored = member.stored - member.lock.map_or(0, Lock::takes);
        let used = contents.get_ref().get_ref().used().min(stored);
        if entry.problem.is_none() {
            let end = start.saturating_add(stored);
            entry.problem = match directory.has_files(start + used, end) {
                Ok(true) => Some(Problem::Damaged),
                Ok(false) => None,
                Err(error) => {
                    let problem = self.problem(&error)?;
                    cut |= problem.can_pass();
                    Some(problem)
                }
            };
        }
        Ok((entry, cut))
    }

    /// A member that couldn't be read at all.
    fn unread(&mut self, item: &Item, error: &io::Error) -> Step<(Entry, bool)> {
        let problem = self.problem(error)?;
        Ok((item.entry().with(problem), problem.can_pass()))
    }

    fn tar(&mut self, open: &mut Open<'_>, tar: &mut Tar<'_>) -> Step<()> {
        while !self.meter.is_spent(open.level) {
            let listed = self.was_listed(open);
            let member = match tar.next() {
                Ok(member) => member,
                Err(error) => {
                    open.so_far.problem = Some(self.problem(&error)?);
                    break;
                }
            };
            if tar.gap {
                open.so_far.problem = Some(Problem::Damaged);
            }
            let Some(member) = member else { break };
            if listed {
                // The last run read its contents, so this one can pass them.
                if let Err(error) = tar.pass() {
                    self.problem(&error)?;
                    return Err(ListError::SourceChanged);
                }
                open.members += 1;
                continue;
            }
            if !self.meter.entry() {
                break;
            }
            let path = String::from_utf8_lossy(&member.raw_path).into_owned();
            let odd = std::str::from_utf8(&member.raw_path).is_err();
            let raw_path = odd.then_some(member.raw_path.as_slice());
            let mut item = self.inside(open, path, raw_path);
            item.what = member.what;
            item.modified = member
                .modified
                .and_then(|at| Some(jiff::Timestamp::from_second(at).ok()?.to_string()));
            item.link = member
                .link
                .as_ref()
                .map(|link| String::from_utf8_lossy(link).into_owned());
            let (entry, cut) = self.tar_member(item, &member, tar)?;
            if let Err(error) = tar.pass() {
                // Without its end there's no way to the next one.
                open.so_far.problem = Some(self.problem(&error)?);
                open.ended = true;
                self.member_done(open, entry, cut)?;
                break;
            }
            self.member_done(open, entry, cut)?;
        }
        Ok(())
    }

    fn tar_member(
        &mut self,
        mut item: Item,
        member: &tarball::Member,
        tar: &mut Tar<'_>,
    ) -> Step<(Entry, bool)> {
        let damaged = member.damaged.then_some(Problem::Damaged);
        if member.what != What::File {
            let mut entry = item.entry();
            entry.problem = damaged;
            return Ok((entry, false));
        }
        item.size = Some(member.size);
        item.stored = Some(member.stored);
        if member.sparse {
            return Ok((item.entry().with(Problem::CouldNotRead), false));
        }
        let expected = Expected {
            size: Some(member.size),
            crc32: None,
        };
        let (mut entry, cut) = match tar.in_place(member) {
            Some(contents) => {
                item.offset = Some(member.offset);
                self.in_place(&item, &contents, expected)?
            }
            None => self.streamed(&item, &mut tar.contents(member), expected)?,
        };
        entry.problem = entry.problem.or(damaged);
        Ok((entry, cut))
    }

    /// One compressed stream: a tar, or a single file.
    fn compressed(&mut self, open: &mut Open<'_>, bytes: &Bytes) -> Step<()> {
        let format = open.format;
        let (name, named_tar) = kind::unpacked_name(&open.item.path);
        self.meter.take_signal();
        let from = Cursor::new(bytes, 0, &self.meter);
        let whole = bytes.len();
        let mut decoder = match Decoder::stream(format, from, whole, &self.limits, &self.meter) {
            Ok(decoder) => decoder,
            Err(error) => {
                open.so_far.problem = Some(self.problem(&error)?);
                return Ok(());
            }
        };
        let mut head = Vec::new();
        let read = (&mut decoder).take(kind::HEAD).read_to_end(&mut head);
        let began = head.len() as u64 == kind::HEAD;
        // Something else that's known isn't a tar, whatever its name says.
        let named_tar = named_tar && kind::format(&head, "").is_none();
        if began && (tarball::is_header(&head) || named_tar) {
            open.format = match format {
                Format::Gzip => Format::TarGzip,
                Format::Bzip2 => Format::TarBzip2,
                Format::Xz => Format::TarXz,
                _ => Format::TarZstd,
            };
            let mut stream = head.as_slice().chain(decoder);
            let mut tar = Tar::new(Feed::Stream(&mut stream), &self.meter);
            return self.tar(open, &mut tar);
        }
        if self.was_listed(open) {
            open.members += 1;
            self.was_listed(open);
            return Ok(());
        }
        if !self.meter.entry() {
            return Ok(());
        }
        let item = self.inside(open, name, None);
        let (entry, cut) = match read {
            Ok(_) => {
                let mut stream = head.as_slice().chain(decoder);
                self.streamed(&item, &mut stream, Expected::default())?
            }
            Err(error) => self.unread(&item, &error)?,
        };
        if entry.problem == Some(Problem::Damaged) && entry.sha256.is_none() {
            open.so_far.problem = Some(Problem::Damaged);
        }
        self.member_done(open, entry, cut)
    }

    /// A member that's stored as it is, so it can be read where it lies.
    fn in_place(&mut self, item: &Item, bytes: &Bytes, expected: Expected) -> Step<(Entry, bool)> {
        let mut from = Charged::new(Cursor::new(bytes, 0, &self.meter), &self.meter);
        match self.contents(item, &mut from)? {
            Ok(contents) => self.known(item, bytes, contents, expected.check(contents)),
            Err(problem) => Ok((item.entry().with(problem), problem.can_pass())),
        }
    }

    /// A member that comes out of a decompressor. A container has to be held
    /// somewhere before it can be opened.
    fn streamed(
        &mut self,
        item: &Item,
        from: &mut dyn Read,
        expected: Expected,
    ) -> Step<(Entry, bool)> {
        self.meter.take_signal();
        let mut keeping = self.keeping(item, from);
        let mut from = Counted::new(&mut keeping);
        let mut head = Vec::new();
        let read = (&mut from).take(kind::HEAD).read_to_end(&mut head);
        let format = kind::format(&head, &item.path);
        let openable = format.is_some_and(|format| format != Format::Other);
        let mut held = None;
        let mut no_room = false;
        let read = match read {
            Ok(_) if openable && item.depth <= self.limits.depth => {
                let mut all = head.as_slice().chain(&mut from);
                match self.scratch.hold(&mut all, &self.meter) {
                    Ok(bytes) => {
                        held = Some(bytes);
                        Ok(())
                    }
                    Err(error) => match self.meter.take_signal() {
                        // It still gets its size and fingerprint.
                        Some(Signal::NoRoom) => {
                            no_room = true;
                            drain(&mut from)
                        }
                        Some(signal) => Err(self.meter.raise(signal)),
                        None => Err(error),
                    },
                }
            }
            Ok(_) => drain(&mut from),
            Err(error) => Err(error),
        };
        let contents = match self.outcome(read, from.finish())? {
            Ok(contents) => contents,
            Err(problem) => return Ok((item.entry().with(problem), problem.can_pass())),
        };
        self.kept = keeping.kept(item, true);
        let problem = expected.check(contents);
        if let Some(bytes) = held {
            return self.known(item, &bytes, contents, problem);
        }
        let mut entry = item.entry();
        let mut cut = false;
        if let Some(format) = format {
            // Not held, so not opened: this crate can't, or mustn't, or there's no room.
            let none: Bytes = Rc::new(Vec::new());
            entry.kind = Kind::Bundle;
            entry.format = Some(format);
            entry.opened = Some(Opened::KeptNotOpened);
            if no_room {
                entry = entry.with(Problem::NoRoom);
                cut = true;
                entry.cut = true;
            } else {
                (entry, cut) = self.container(item, &none, contents.sha256, format, None)?;
            }
        }
        entry.size = Some(contents.size);
        entry.sha256 = Some(hex(&contents.sha256));
        entry.problem = entry.problem.or(problem);
        Ok((entry, cut))
    }
}

impl Expected {
    fn check(self, contents: Contents) -> Option<Problem> {
        let size = self.size.is_none_or(|size| size == contents.size);
        let crc32 = self.crc32.is_none_or(|crc32| crc32 == contents.crc32);
        (!size || !crc32).then_some(Problem::Damaged)
    }
}

impl Item {
    fn entry(&self) -> Entry {
        Entry {
            id: self.id,
            parent: self.parent,
            path: self.path.clone(),
            raw_path: self.raw_path.clone(),
            what: self.what,
            size: self.size,
            stored: self.stored,
            modified: self.modified.clone(),
            kind: match self.what {
                What::File => kind::kind(&self.path),
                _ => Kind::Other,
            },
            sha256: None,
            offset: self.offset,
            link: self.link.clone(),
            format: None,
            opened: None,
            same_as: None,
            problem: None,
            cut: false,
            behind_password: false,
        }
    }
}

impl Problem {
    /// It may well be fine somewhere else, or another time.
    fn can_pass(self) -> bool {
        matches!(
            self,
            Self::ExpandsTooFar | Self::CouldNotRead | Self::NoRoom | Self::TooDeep
        )
    }
}

impl Entry {
    fn with(mut self, problem: Problem) -> Self {
        self.problem = Some(problem);
        self
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Write;

    use super::*;

    #[derive(Default)]
    struct Entries(Vec<Entry>);

    impl Sink for Entries {
        fn entry(&mut self, entry: &Entry) -> io::Result<()> {
            self.0.push(entry.clone());
            Ok(())
        }

        fn checkpoint(&mut self, _: &Checkpoint) -> io::Result<()> {
            Ok(())
        }
    }

    fn with_lister<T>(act: impl FnOnce(&mut Lister<'_>) -> T) -> (T, Vec<Entry>) {
        let folder = tempfile::tempdir().unwrap();
        let limits = Limits::with_scratch(0);
        let mut entries = Entries::default();
        let mut lister = Lister {
            meter: Meter::new(&limits, Arc::default()),
            scratch: Scratch::new(folder.path().to_path_buf(), &limits),
            limits,
            still_there: &|| true,
            root: None,
            sink: &mut entries,
            next_id: 1,
            summary: Summary::default(),
            at: Vec::new(),
            seen: Seen::default(),
            finished: Finished::new(&Limits::with_scratch(0)),
            opening: Vec::new(),
            kept: None,
            password: None,
            is_behind_password: false,
        };
        let done = act(&mut lister);
        (done, entries.0)
    }

    fn item(path: &str) -> Item {
        Item {
            id: 0,
            parent: None,
            depth: 0,
            path: path.to_owned(),
            raw_path: None,
            what: What::File,
            size: Some(4),
            stored: None,
            modified: None,
            offset: None,
            link: None,
        }
    }

    /// Something that was read once, on a disk that has failed since.
    struct Failed;

    impl crate::readat::ReadAt for Failed {
        fn read_at(&self, _: &mut [u8], _: u64) -> io::Result<usize> {
            Err(io::Error::other("a bad sector"))
        }

        fn len(&self) -> u64 {
            4
        }
    }

    #[test]
    fn what_cant_be_read_a_second_time_says_so() {
        let contents = Contents {
            sha256: [7; 32],
            crc32: 0,
            size: 4,
        };
        let bytes: Bytes = Rc::new(Failed);
        let (known, _) = with_lister(|lister| {
            lister
                .known(&item("a.zip"), &bytes, contents, None)
                .unwrap()
        });
        assert_eq!(known.0.problem, Some(Problem::CouldNotRead));
        assert!(known.1 && known.0.sha256.is_some());
        for depth in [0, 1] {
            let mut item = item("a.zip");
            item.depth = depth;
            let (opened, _) = with_lister(|lister| {
                lister
                    .container(&item, &bytes, [7; 32], Format::Zip, None)
                    .unwrap()
            });
            assert_eq!(opened.0.problem, Some(Problem::CouldNotRead));
            assert!(opened.1 && opened.0.cut && !opened.0.is_done());
        }
    }

    /// It can still change after the walk saw it and before it's opened.
    #[test]
    fn a_container_has_to_be_as_it_was_when_its_opened_again() {
        let mut file = tempfile::tempfile().unwrap();
        std::io::Write::write_all(&mut file, b"PK\x05\x06 and so on").unwrap();
        let bytes = Rc::new(FileBytes::new(file, 0));
        let stamp = bytes.refresh().unwrap();
        let inside = |size| Inside {
            id: 0,
            sha256: [7; 32],
            size,
            modified: None,
            ends: Sha256::digest(b"PK\x05\x06 and so onPK\x05\x06 and so on").into(),
            format: Format::Zip,
            members: 0,
            ended: true,
            budget: Budget {
                bundle_bytes: 0,
                bytes: 0,
                entries: 0,
                spent: false,
            },
            so_far: SoFar::default(),
        };
        for (size, same) in [(stamp.0, true), (stamp.0 + 1, false)] {
            let file = Rc::clone(&bytes);
            let inside = inside(size);
            let (done, _) =
                with_lister(|lister| lister.top_file(item("a.zip"), file, stamp, Some(inside)));
            assert_eq!(done.is_ok(), same);
        }
    }

    /// A zip can be written so that it contains itself.
    #[test]
    fn a_container_inside_itself_isnt_opened_again() {
        let bytes: Bytes = Rc::new(Vec::new());
        let (again, _) = with_lister(|lister| {
            lister.opening.push(([7; 32], 5, String::new()));
            lister
                .container(&item("a.zip"), &bytes, [7; 32], Format::Zip, None)
                .unwrap()
                .0
        });
        let expected = (Some(5), Some(Problem::AlreadyOpened));
        assert_eq!((again.same_as, again.problem), expected);
    }

    /// Lists one file, whose stamp was taken before `writes` more came in.
    fn after(writes: &[&[u8]]) -> Entry {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("note.txt");
        std::fs::write(&path, "note").unwrap();
        let (file, metadata) = walk::open(&path).unwrap();
        let file = Rc::new(FileBytes::new(file, metadata.len()));
        let stamp = file.stamp().unwrap();
        for write in writes {
            let mut file = File::options().append(true).open(&path).unwrap();
            file.write_all(write).unwrap();
        }
        let ((), mut entries) = with_lister(|lister| {
            lister
                .top_file(item("note.txt"), file, stamp, None)
                .unwrap()
        });
        entries.remove(0)
    }

    #[test]
    fn a_file_that_changed_is_read_again() {
        let still = after(&[]);
        assert_eq!((still.size, still.problem), (Some(4), None));
        let grown = after(&[b" and more"]);
        assert_eq!((grown.size, grown.problem), (Some(13), None));
        let mut read = Counted::new(b"note and more".as_slice());
        drain(&mut read).unwrap();
        assert_eq!(grown.sha256, Some(hex(&read.finish().sha256)));
        assert!(grown.modified.is_some());
    }
}
