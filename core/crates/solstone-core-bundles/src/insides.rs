// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What's found in a file while a bundle is listed: its text, or when and
//! where a photo was taken and a preview. A few threads do the reading, and
//! what they find comes back in the order it was handed over.
//!
//! The files can come from anyone. A reader that panics, takes too long or
//! ends the whole process costs that file its text, and never the bundle.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::sync_file;

use crate::entry::Kind;
use crate::list::Insides;
use crate::meter::unhex;
use crate::{camera, kind, pdf, photo, secret, text};

const MIB: u64 = 1 << 20;
/// The biggest file that's read for its text, and for a photo.
const TEXT: u64 = 32 * MIB;
const PDF: u64 = 64 * MIB;
const PHOTO: u64 = 64 * MIB;
/// The files that wait or are being read, and what pictures and PDFs unpack to.
const WAITING: u64 = 128 * MIB;
const PIXELS: u64 = 512 * MIB;
/// How long the listing waits for one file. Only waiting counts, so a computer
/// that was asleep for a night costs nothing.
const LONGEST: Duration = Duration::from_secs(60);
/// How many readers can be stuck before the listing pauses, and how many files
/// can have ended the process before no other one of the bundle is read.
const STUCK: usize = 4;
const ENDED: usize = 4;
/// How many files can be on their way at once. It bounds what's found and
/// can't be written yet, because the one before it isn't done.
const ON_THEIR_WAY: u64 = 64;
/// Some formats nest, and their readers go as deep.
const STACK: usize = 16 << 20;
const NAME: &str = "bundle-insides";

/// What was found in one file, as it's written down.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// The entry's.
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// There was more of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub text_cut: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_text: Option<Why>,
    /// RFC 3339. Without an offset when the photo doesn't say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<String>,
    /// Latitude and longitude.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Where its preview starts in `previews`, and how long that is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<(u64, u64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_preview: Option<Why>,
}

/// Why a file has no text or no preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// It looks like stored secrets.
    HeldBack,
    /// There's no text in it.
    Empty,
    TooBig,
    Locked,
    /// It couldn't be made sense of.
    Damaged,
    NotText,
    /// There's nothing here that reads its kind.
    NoReader,
    TookTooLong,
    /// The whole process ended while it was read, twice.
    EndedUs,
    /// Because of others in the bundle.
    NotTried,
}

/// What a file is read for, from its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum For {
    Text,
    Pdf,
    Photo,
    /// It's a document or a photo, and nothing here reads it.
    Nothing,
}

fn reads(path: &str) -> Option<For> {
    if text::is_read(path) {
        Some(For::Text)
    } else if pdf::is_read(path) {
        Some(For::Pdf)
    } else if photo::is_read(path) {
        Some(For::Photo)
    } else {
        matches!(kind::kind(path), Kind::Document | Kind::Mail | Kind::Photo)
            .then_some(For::Nothing)
    }
}

/// How many bytes of a file with this name are worth keeping.
pub(crate) fn wants(path: &str) -> u64 {
    match reads(path) {
        Some(_) if secret::by_name(path) => 1,
        Some(For::Text) => TEXT,
        Some(For::Pdf) => PDF,
        Some(For::Photo) => PHOTO,
        // Enough to be told that it was there.
        Some(For::Nothing) => 1,
        None => 0,
    }
}

/// One file, on its way to a reader.
pub(crate) struct Task {
    pub(crate) id: u64,
    /// The start of its SHA-256.
    pub(crate) is: u64,
    pub(crate) path: String,
    /// It's in something whose name says that it holds secrets.
    pub(crate) in_secret: bool,
    pub(crate) bytes: Option<Arc<Vec<u8>>>,
}

impl Task {
    pub(crate) fn new(file: Insides<'_>) -> Self {
        let is = file.entry.sha256.as_deref().and_then(unhex);
        let is = is.and_then(|is| is.first_chunk().copied());
        Self {
            id: file.entry.id,
            is: is.map_or(0, u64::from_le_bytes),
            in_secret: file.around.iter().any(|path| secret::is_full_of_them(path)),
            path: file.entry.path.clone(),
            bytes: file.bytes.map(Arc::new),
        }
    }

    fn none(&self, why: Why) -> Done {
        let mut found = Found {
            id: self.id,
            ..Found::default()
        };
        let is_photo = match reads(&self.path) {
            Some(For::Text | For::Pdf) => false,
            Some(For::Photo) => true,
            _ => kind::kind(&self.path) == Kind::Photo,
        };
        if is_photo {
            found.no_preview = Some(why);
        } else {
            found.no_text = Some(why);
        }
        (found, None)
    }

    fn length(&self) -> u64 {
        self.bytes.as_ref().map_or(0, |bytes| bytes.len() as u64)
    }

    /// What's known without reading it.
    fn at_once(&self) -> Option<Done> {
        if self.in_secret || secret::by_name(&self.path) {
            return Some(self.none(Why::HeldBack));
        }
        match (reads(&self.path)?, &self.bytes) {
            (For::Nothing, _) => Some(self.none(Why::NoReader)),
            (_, None) => Some(self.none(Why::TooBig)),
            _ => None,
        }
    }
}

/// What was found, and a preview that has no place yet.
pub(crate) type Done = (Found, Option<Vec<u8>>);

struct Busy {
    turn: u64,
    /// Nothing else is read next to it.
    alone: bool,
    /// How long the listing has waited for it.
    waited: Duration,
    /// It hasn't begun, because pictures take too much memory right now.
    has_no_room: bool,
    pixels: u64,
    bytes: u64,
    nothing: Done,
}

struct State {
    tasks: VecDeque<(u64, Task)>,
    done: HashMap<u64, Done>,
    busy: BTreeMap<usize, Busy>,
    /// The threads that nobody waits for any more, and what their pictures
    /// still take. A thread can't be ended.
    stuck: BTreeMap<usize, u64>,
    /// Bytes of files that wait or are being read.
    waiting: u64,
    pixels: u64,
    began: usize,
    /// The threads that take what's next. The stuck ones don't.
    working: usize,
    over: bool,
    trouble: Trouble,
}

impl State {
    /// The next one, if it can be read now.
    fn next(&mut self) -> Option<(u64, Task)> {
        let (_, task) = self.tasks.front()?;
        let alone = self.trouble.is_suspect(task.is);
        if alone && !self.busy.is_empty() || self.busy.values().any(|busy| busy.alone) {
            return None;
        }
        self.tasks.pop_front()
    }
}

struct Shared {
    state: Mutex<State>,
    /// There's something to do, or room to do it.
    more: Condvar,
    /// Something is done.
    done: Condvar,
    threads: usize,
    longest: Duration,
    read: fn(&Shared, usize, &Task) -> Done,
    stop: Arc<AtomicBool>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        // Nothing panics while it holds this.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The threads that read, for one listing.
struct Readers {
    shared: Arc<Shared>,
    /// The turn of the next one that's handed over, and of the next that's
    /// taken back.
    next: u64,
    first: u64,
    /// So many were stuck at once that it didn't go on.
    are_stuck: bool,
}

impl Readers {
    fn new(
        folder: &Path,
        threads: usize,
        longest: Duration,
        read: fn(&Shared, usize, &Task) -> Done,
        stop: Arc<AtomicBool>,
    ) -> io::Result<Self> {
        stay_silent();
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                tasks: VecDeque::new(),
                done: HashMap::new(),
                busy: BTreeMap::new(),
                stuck: BTreeMap::new(),
                waiting: 0,
                pixels: 0,
                began: 0,
                working: 0,
                over: false,
                trouble: Trouble::open(folder)?,
            }),
            more: Condvar::new(),
            done: Condvar::new(),
            threads,
            longest,
            read,
            stop,
        });
        let readers = Self {
            shared,
            next: 0,
            first: 0,
            are_stuck: false,
        };
        for _ in 0..threads {
            begin(&readers.shared)?;
        }
        Ok(readers)
    }

    /// Whether there's room for this one now. What's done has to be taken back
    /// until there is.
    fn has_room_for(&self, task: &Task) -> bool {
        let on_their_way = self.next - self.first;
        on_their_way == 0
            || on_their_way < ON_THEIR_WAY && self.shared.state().waiting + task.length() <= WAITING
    }

    fn hand_over(&mut self, task: Task) {
        let turn = self.next;
        self.next += 1;
        let mut state = self.shared.state();
        let at_once = task.at_once().or_else(|| {
            let why = state.trouble.with(task.is)?;
            Some(task.none(why))
        });
        match at_once {
            Some(done) => drop(state.done.insert(turn, done)),
            None => {
                state.waiting += task.length();
                state.tasks.push_back((turn, task));
                self.shared.more.notify_all();
            }
        }
    }

    /// The next one in order. None when there's none, or when it isn't done
    /// and that's not worth waiting for.
    fn take_back(&mut self, wait: bool) -> io::Result<Option<Done>> {
        if self.first == self.next {
            return Ok(None);
        }
        let shared = Arc::clone(&self.shared);
        let mut state = shared.state();
        loop {
            if let Some(done) = state.done.remove(&self.first) {
                self.first += 1;
                return Ok(Some(done));
            }
            if !wait {
                return Ok(None);
            }
            if state.stuck.len() >= STUCK {
                self.are_stuck = true;
                return Err(io::Error::other("too many readers are stuck"));
            }
            if shared.stop.load(Ordering::Relaxed) {
                return Err(io::Error::other("stopped"));
            }
            if state.working < shared.threads {
                // One was left behind, and may have ended since.
                drop(state);
                begin(&shared)?;
                state = shared.state();
                continue;
            }
            let since = Instant::now();
            let soon = Duration::from_millis(250).min(shared.longest);
            let waited = shared.done.wait_timeout(state, soon);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
            let waited = since.elapsed().min(soon);
            for busy in state.busy.values_mut().filter(|busy| !busy.has_no_room) {
                busy.waited += waited;
            }
            shared.leave_behind(&mut state)?;
        }
    }
}

impl Shared {
    /// Goes on without the ones that take too long.
    fn leave_behind(&self, state: &mut State) -> io::Result<()> {
        let is_late = |busy: &Busy| busy.waited > self.longest;
        let late = state.busy.iter().filter(|(_, busy)| is_late(busy));
        let late: Vec<_> = late.map(|(thread, _)| *thread).collect();
        for thread in &late {
            if let Some(busy) = state.busy.remove(thread) {
                state.trouble.is_slow(*thread)?;
                state.stuck.insert(*thread, busy.pixels);
                state.working -= 1;
                state.waiting -= busy.bytes;
                state.done.insert(busy.turn, busy.nothing);
            }
        }
        if !late.is_empty() {
            self.more.notify_all();
        }
        Ok(())
    }
}

impl Drop for Readers {
    fn drop(&mut self) {
        let mut state = self.shared.state();
        state.over = true;
        state.tasks.clear();
        state.trouble.is_over();
        self.shared.more.notify_all();
    }
}

/// Starts one more thread.
fn begin(shared: &Arc<Shared>) -> io::Result<()> {
    let shared = Arc::clone(shared);
    let thread = {
        let mut state = shared.state();
        state.began += 1;
        state.working += 1;
        state.began - 1
    };
    let begun = std::thread::Builder::new()
        .name(NAME.to_owned())
        .stack_size(STACK);
    begun.spawn(move || work(&shared, thread)).map(drop)
}

fn work(shared: &Shared, thread: usize) {
    loop {
        let mut state = shared.state();
        let (turn, task) = loop {
            if state.over {
                return;
            }
            if let Some(next) = state.next() {
                break next;
            }
            let more = shared.more.wait(state);
            state = more.unwrap_or_else(PoisonError::into_inner);
        };
        let busy = Busy {
            turn,
            alone: state.trouble.is_suspect(task.is),
            waited: Duration::ZERO,
            has_no_room: false,
            pixels: 0,
            bytes: task.length(),
            nothing: task.none(Why::TookTooLong),
        };
        state.busy.insert(thread, busy);
        state.trouble.is_read(thread, task.is);
        drop(state);
        let read = catch_unwind(AssertUnwindSafe(|| (shared.read)(shared, thread, &task)));
        let done = read.unwrap_or_else(|_| task.none(Why::Damaged));
        let mut state = shared.state();
        state.trouble.is_done(thread);
        let left_behind = state.stuck.remove(&thread);
        let busy = state.busy.remove(&thread);
        state.pixels -= left_behind
            .or(busy.as_ref().map(|busy| busy.pixels))
            .unwrap_or(0);
        if let Some(busy) = &busy {
            state.waiting -= busy.bytes;
            state.done.insert(turn, done);
        }
        shared.more.notify_all();
        shared.done.notify_all();
        if left_behind.is_some() {
            // Another one has its place.
            return;
        }
    }
}

fn read(shared: &Shared, thread: usize, task: &Task) -> Done {
    let bytes = task.bytes.clone().unwrap_or_default();
    let text = match reads(&task.path) {
        Some(For::Photo) => return read_photo(shared, thread, task, &bytes),
        Some(For::Pdf) => pdf::read(bytes, |takes| shared.has_room(thread, takes)),
        _ => text::read(&task.path, &bytes),
    };
    match text {
        Ok(text) if text.text.is_empty() => task.none(Why::Empty),
        Ok(text) => {
            let found = Found {
                id: task.id,
                text: Some(text.text),
                text_cut: text.cut,
                ..Found::default()
            };
            (found, None)
        }
        Err(why) => task.none(why),
    }
}

fn read_photo(shared: &Shared, thread: usize, task: &Task, bytes: &[u8]) -> Done {
    let facts = camera::facts(bytes);
    let mut found = Found {
        id: task.id,
        taken: facts.taken,
        at: facts.at,
        ..Found::default()
    };
    let preview = photo::Picture::open(bytes).and_then(|picture| {
        (found.width, found.height) = (Some(picture.width), Some(picture.height));
        shared.has_room(thread, picture.takes)?;
        picture.preview().ok_or(Why::Damaged)
    });
    match preview {
        Ok(preview) => (found, Some(preview)),
        Err(why) => {
            found.no_preview = Some(why);
            (found, None)
        }
    }
}

impl Shared {
    /// Waits until there's room to unpack a picture, unless there won't be.
    fn has_room(&self, thread: usize, takes: u64) -> Result<(), Why> {
        if takes > PIXELS {
            return Err(Why::TooBig);
        }
        let mut state = self.state();
        while state.pixels + takes > PIXELS {
            let stuck: u64 = state.stuck.values().sum();
            if stuck + takes > PIXELS || state.over {
                return Err(Why::NotTried);
            }
            if let Some(busy) = state.busy.get_mut(&thread) {
                busy.has_no_room = true;
            }
            let more = self.more.wait(state);
            state = more.unwrap_or_else(PoisonError::into_inner);
        }
        // Without a place there, it was left behind, and nobody wants it.
        let busy = state.busy.get_mut(&thread).ok_or(Why::TookTooLong)?;
        (busy.has_no_room, busy.pixels) = (false, takes);
        state.pixels += takes;
        Ok(())
    }
}

/// What a reader panics with can have a piece of the file in it. Nobody gets
/// to see that. The one for Office files works on threads of its own that have
/// no name, so those only say where it happened.
fn stay_silent() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let others = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            // Nobody may be there to read it, and panicking here ends it all.
            let _ = match (std::thread::current().name(), panic.location()) {
                (Some(NAME), _) => Ok(()),
                (None, Some(place)) => writeln!(io::stderr(), "a thread panicked at {place}"),
                (None, None) => writeln!(io::stderr(), "a thread panicked"),
                _ => {
                    others(panic);
                    Ok(())
                }
            };
        }));
    });
}

/// What's known of files that did more than give nothing. A file is known by
/// the start of its SHA-256, so it's the same one under any name.
struct Trouble {
    folder: PathBuf,
    /// Which ones are being read right now. When the process ends in the middle
    /// of that, the next run finds them here.
    reading: Option<File>,
    now: BTreeMap<usize, u64>,
    known: Known,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Known {
    /// They were being read when the process ended. Now each is read alone, so
    /// that the next time says which one it was.
    suspects: BTreeSet<u64>,
    ended_us: BTreeSet<u64>,
    slow: BTreeSet<u64>,
}

impl Trouble {
    fn open(folder: &Path) -> io::Result<Self> {
        let path = folder.join("reading");
        let known = folder.join("trouble.json");
        let mut known: Known = crate::workspace::read_json(&known).unwrap_or_default();
        let was = fs::read(&path).unwrap_or_default();
        let was = was.chunks_exact(8).filter_map(|is| is.try_into().ok());
        // Two threads can be at the same one, under two names.
        let was: BTreeSet<_> = was.map(u64::from_le_bytes).filter(|is| *is != 0).collect();
        // One that never came to an end was still there, next to the others.
        let was_alone = was.is_disjoint(&known.slow);
        for is in &was {
            if was_alone && known.suspects.remove(is) {
                known.ended_us.insert(*is);
            } else {
                known.suspects.insert(*is);
            }
        }
        let mut trouble = Self {
            folder: folder.to_owned(),
            reading: None,
            now: BTreeMap::new(),
            known,
        };
        if !was.is_empty() {
            trouble.keep()?;
        }
        let mut options = OpenOptions::new();
        options.create(true).truncate(true).write(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        trouble.reading = Some(options.open(path)?);
        Ok(trouble)
    }

    fn keep(&self) -> io::Result<()> {
        let kept =
            crate::workspace::write_private_json(&self.folder.join("trouble.json"), &self.known);
        kept.map_err(|error| io::Error::other(error.to_string()))
    }

    fn is_suspect(&self, is: u64) -> bool {
        self.known.suspects.contains(&is)
    }

    /// Why this one isn't read, if that's so.
    fn with(&self, is: u64) -> Option<Why> {
        if self.known.ended_us.contains(&is) {
            Some(Why::EndedUs)
        } else if self.known.slow.contains(&is) {
            Some(Why::TookTooLong)
        } else {
            (self.known.ended_us.len() >= ENDED).then_some(Why::NotTried)
        }
    }

    fn is_slow(&mut self, thread: usize) -> io::Result<()> {
        // It stays among those that are being read, since it still is.
        self.known.slow.extend(self.now.get(&thread));
        self.keep()
    }

    fn is_read(&mut self, thread: usize, is: u64) {
        self.now.insert(thread, is);
        self.write(thread, is);
    }

    fn is_done(&mut self, thread: usize) {
        self.now.remove(&thread);
        self.write(thread, 0);
    }

    /// It ends in an orderly way. Whatever is being read isn't to blame.
    fn is_over(&mut self) {
        if let Some(file) = self.reading.take() {
            let _ = file.set_len(0);
        }
    }

    /// Without this, a crash only takes longer to be understood.
    fn write(&self, thread: usize, is: u64) {
        let Some(file) = &self.reading else { return };
        let (at, is) = (thread as u64 * 8, is.to_le_bytes());
        #[cfg(unix)]
        let _ = std::os::unix::fs::FileExt::write_all_at(file, &is, at);
        #[cfg(windows)]
        let _ = std::os::windows::fs::FileExt::seek_write(file, &is, at);
    }
}

/// Writes down what's found, in order. A mark is ready once everything before
/// it is written.
pub(crate) struct Writer<M> {
    readers: Readers,
    insides: io::BufWriter<File>,
    previews: io::BufWriter<File>,
    lengths: Lengths,
    written: u64,
    marks: VecDeque<(u64, M)>,
    ready: Option<(Lengths, M)>,
    /// Something couldn't be written. Nothing may come after that.
    is_cut_off: bool,
}

/// How long the two files are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Lengths {
    pub(crate) insides: u64,
    pub(crate) previews: u64,
}

impl Lengths {
    pub(crate) fn sum(self) -> u64 {
        self.insides + self.previews
    }

    /// How long they are in this folder. The ones that aren't there are empty.
    pub(crate) fn of(folder: &Path) -> Self {
        let [insides, previews] =
            paths(folder).map(|path| fs::metadata(path).map_or(0, |metadata| metadata.len()));
        Self { insides, previews }
    }
}

pub(crate) fn paths(folder: &Path) -> [PathBuf; 2] {
    ["insides", "previews"].map(|name| folder.join(name))
}

impl<M> Writer<M> {
    /// Goes on where both files were this long.
    /// It reads this many at once at most.
    pub(crate) fn open(
        folder: &Path,
        lengths: Lengths,
        most: usize,
        stop: Arc<AtomicBool>,
    ) -> io::Result<Self> {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let threads = (cores / 2).clamp(1, most);
        let readers = Readers::new(folder, threads, LONGEST, read, stop)?;
        Self::with(folder, lengths, readers)
    }

    fn with(folder: &Path, lengths: Lengths, readers: Readers) -> io::Result<Self> {
        let [insides, previews] = paths(folder);
        let open = |path, length| -> io::Result<_> {
            let mut options = OpenOptions::new();
            options.create(true).truncate(false).write(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut file = options.open(path)?;
            file.set_len(length)?;
            file.seek(SeekFrom::Start(length))?;
            Ok(io::BufWriter::with_capacity(MIB as usize, file))
        };
        Ok(Self {
            readers,
            insides: open(insides, lengths.insides)?,
            previews: open(previews, lengths.previews)?,
            lengths,
            written: 0,
            marks: VecDeque::new(),
            ready: None,
            is_cut_off: false,
        })
    }

    pub(crate) fn lengths(&self) -> Lengths {
        self.lengths
    }

    pub(crate) fn are_stuck(&self) -> bool {
        self.readers.are_stuck
    }

    pub(crate) fn add(&mut self, task: Task) -> io::Result<()> {
        while !self.readers.has_room_for(&task) {
            self.next(true)?;
        }
        self.readers.hand_over(task);
        self.catch_up()
    }

    /// Writes what's done by now.
    pub(crate) fn catch_up(&mut self) -> io::Result<()> {
        while self.next(false)? {}
        Ok(())
    }

    /// Waits for all of it.
    pub(crate) fn finish(&mut self) -> io::Result<()> {
        while self.next(true)? {}
        Ok(())
    }

    /// This is about everything that was added so far.
    pub(crate) fn mark(&mut self, mark: M) {
        let all = self.readers.next;
        if self.written == all {
            self.ready = Some((self.lengths, mark));
        } else if let Some(last) = self.marks.back_mut().filter(|last| last.0 == all) {
            last.1 = mark;
        } else {
            self.marks.push_back((all, mark));
        }
    }

    /// The newest mark that's ready, once. What it's about is on the disk.
    pub(crate) fn ready(&mut self) -> io::Result<Option<(Lengths, M)>> {
        let Some(ready) = self.ready.take() else {
            return Ok(None);
        };
        let was_cut_off = std::mem::replace(&mut self.is_cut_off, true);
        for file in [&mut self.insides, &mut self.previews] {
            file.flush()?;
            sync_file(file.get_ref())?;
        }
        self.is_cut_off = was_cut_off;
        Ok(Some(ready))
    }

    /// Writes the next one, if there is one.
    fn next(&mut self, wait: bool) -> io::Result<bool> {
        if self.is_cut_off {
            return Err(io::Error::other("an earlier one couldn't be written"));
        }
        let Some((mut found, preview)) = self.readers.take_back(wait)? else {
            return Ok(false);
        };
        self.is_cut_off = true;
        if let Some(preview) = preview {
            self.previews.write_all(&preview)?;
            let length = preview.len() as u64;
            found.preview = Some((self.lengths.previews, length));
            self.lengths.previews += length;
        }
        self.lengths.insides += write_line(&mut self.insides, &found)?;
        self.is_cut_off = false;
        self.written += 1;
        if let Some((_, mark)) = self.marks.pop_front_if(|mark| mark.0 == self.written) {
            self.ready = Some((self.lengths, mark));
        }
        Ok(true)
    }
}

pub(crate) fn write_line(to: &mut impl Write, found: &Found) -> io::Result<u64> {
    let mut line = serde_json::to_vec(found)?;
    line.push(b'\n');
    to.write_all(&line)?;
    Ok(line.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::sha256;

    fn task(id: u64, path: &str) -> Task {
        let is = sha256(path.as_bytes());
        Task {
            id,
            is: u64::from_le_bytes(*is.first_chunk().unwrap()),
            path: path.to_owned(),
            in_secret: false,
            bytes: Some(Arc::new(path.into())),
        }
    }

    /// Does what the file's name says.
    fn act(shared: &Shared, thread: usize, task: &Task) -> Done {
        let picture = |takes| match shared.has_room(thread, takes) {
            Ok(()) => {
                let pixels = shared.state().pixels;
                assert!(pixels <= PIXELS, "{pixels}");
                std::thread::sleep(Duration::from_millis(5));
                (task.none(Why::Empty).0, Some(vec![1; 10]))
            }
            Err(why) => task.none(why),
        };
        match task
            .path
            .split(|c: char| !c.is_alphabetic())
            .next()
            .unwrap()
        {
            "slow" => std::thread::sleep(Duration::from_millis(40)),
            "late" => std::thread::sleep(Duration::from_millis(500)),
            "stuck" => {
                if task.path.contains("large") {
                    shared.has_room(thread, 400 * MIB).unwrap();
                }
                std::thread::sleep(Duration::from_secs(3));
            }
            "alone" => {
                let busy = shared.state().busy.len();
                assert_eq!(busy, 1);
                std::thread::sleep(Duration::from_millis(20));
                assert_eq!(shared.state().busy.len(), 1);
            }
            "large" => return picture(200 * MIB),
            "small" => return picture(100 * MIB),
            "panic" => panic!("in the file: {}", task.path),
            "within" => {
                let within = std::thread::spawn(|| panic!("in the file: within"));
                std::panic::resume_unwind(within.join().unwrap_err());
            }
            _ => {}
        }
        let found = Found {
            id: task.id,
            text: Some(task.path.clone()),
            ..Found::default()
        };
        (found, task.id.is_multiple_of(3).then(|| vec![0; 100]))
    }

    fn readers(folder: &Path, threads: usize, longest: Duration) -> Readers {
        Readers::new(folder, threads, longest, act, Arc::default()).unwrap()
    }

    fn writer(folder: &Path) -> Writer<u64> {
        let readers = readers(folder, 4, Duration::from_millis(400));
        Writer::with(folder, Lengths::of(folder), readers).unwrap()
    }

    /// What's written, once it's all there.
    fn lines(folder: &Path, mut writer: Writer<u64>) -> Vec<Found> {
        writer.finish().unwrap();
        writer.mark(0);
        writer.ready().unwrap().unwrap();
        written(folder)
    }

    fn written(folder: &Path) -> Vec<Found> {
        let lines = fs::read_to_string(folder.join("insides")).unwrap();
        let lines = lines.lines().map(serde_json::from_str);
        lines.collect::<Result<_, _>>().unwrap()
    }

    #[test]
    fn they_come_back_in_order() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer = writer(folder.path());
        let mut ready = Vec::new();
        for n in 0..400 {
            let path = if n % 7 == 0 {
                format!("slow {n}")
            } else {
                format!("a {n}")
            };
            writer.add(task(n, &path)).unwrap();
            assert!(writer.readers.next - writer.readers.first <= ON_THEIR_WAY);
            writer.mark(n);
            ready.extend(writer.ready().unwrap());
        }
        writer.finish().unwrap();
        ready.extend(writer.ready().unwrap());
        assert_eq!(ready.last().unwrap().1, 399);
        let found = written(folder.path());
        assert!(found.iter().map(|found| found.id).eq(0..400));
        // Up to a mark, there's everything that was added before it.
        let all = fs::read(folder.path().join("insides")).unwrap();
        for (lengths, last) in ready {
            let there = &all[..usize::try_from(lengths.insides).unwrap()];
            let mut lines = there.split_inclusive(|byte| *byte == b'\n');
            let line: Found = serde_json::from_slice(lines.next_back().unwrap()).unwrap();
            assert_eq!(line.id, last);
            assert_eq!(lengths.previews, (last / 3 + 1) * 100);
        }
        let previews = found.iter().filter_map(|found| found.preview);
        assert!(previews.eq((0..134).map(|n| (n * 100, 100))));
    }

    #[test]
    fn a_mark_waits_for_what_was_before_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer = writer(folder.path());
        writer.mark(1);
        assert_eq!(writer.ready().unwrap(), Some((Lengths::default(), 1)));
        assert_eq!(writer.ready().unwrap(), None);
        writer.add(task(1, "slow")).unwrap();
        writer.mark(2);
        assert_eq!(writer.ready().unwrap(), None);
        writer.mark(3);
        writer.add(task(2, "slow, too")).unwrap();
        writer.mark(4);
        assert!(writer.next(true).unwrap());
        assert_eq!(writer.ready().unwrap().unwrap().1, 3);
        writer.finish().unwrap();
        assert_eq!(writer.ready().unwrap().unwrap().1, 4);
    }

    #[test]
    fn one_that_panics_costs_only_itself() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer = writer(folder.path());
        for (n, path) in ["a", "panic", "b", "panic.jpg", "c"].iter().enumerate() {
            writer.add(task(n as u64, path)).unwrap();
        }
        let found = lines(folder.path(), writer);
        let texts = found.iter().map(|found| found.text.is_some());
        assert!(texts.eq([true, false, true, false, true]));
        assert_eq!(found[1].no_text, Some(Why::Damaged));
        assert_eq!(found[3].no_preview, Some(Why::Damaged));
    }

    #[test]
    fn too_many_that_take_too_long() {
        let folder = tempfile::tempdir().unwrap();
        let mut one = writer(folder.path());
        for (n, path) in ["stuck 0", "a", "stuck 2", "b", "stuck 4"]
            .iter()
            .enumerate()
        {
            one.add(task(n as u64, path)).unwrap();
        }
        one.finish().unwrap();
        assert!(!one.are_stuck());
        one.add(task(5, "stuck 5")).unwrap();
        one.add(task(6, "after")).unwrap();
        // It's taken back, and then nothing goes on.
        one.finish().unwrap_or_default();
        for n in 7..12 {
            if one.add(task(n, "slow")).is_err() || one.finish().is_err() {
                break;
            }
        }
        assert!(one.are_stuck());
        drop(one);
        // The next run knows them, and reads the others.
        let mut two = Writer::<u64>::with(
            folder.path(),
            Lengths::default(),
            readers(folder.path(), 4, Duration::from_millis(400)),
        )
        .unwrap();
        let since = Instant::now();
        for (n, path) in ["stuck 0", "a", "stuck 2", "stuck 4", "stuck 5", "z"]
            .iter()
            .enumerate()
        {
            two.add(task(n as u64, path)).unwrap();
        }
        let found = lines(folder.path(), two);
        assert!(since.elapsed() < Duration::from_millis(300));
        let slow = found
            .iter()
            .filter(|found| found.no_text == Some(Why::TookTooLong));
        assert!(slow.map(|found| found.id).eq([0, 2, 3, 4]));
        assert_eq!(found[5].text.as_deref(), Some("z"));
    }

    #[test]
    fn whoever_was_there_when_it_ended() {
        let folder = tempfile::tempdir().unwrap();
        let crash = |paths: &[&str]| {
            let slots = paths.iter().flat_map(|path| task(0, path).is.to_le_bytes());
            fs::write(folder.path().join("reading"), slots.collect::<Vec<_>>()).unwrap();
        };
        let why = |paths: &[&str]| -> Vec<Option<Why>> {
            let readers = readers(folder.path(), 4, LONGEST);
            let mut writer = Writer::with(folder.path(), Lengths::default(), readers).unwrap();
            for (n, path) in paths.iter().enumerate() {
                writer.add(task(n as u64, path)).unwrap();
            }
            let found = lines(folder.path(), writer);
            // An orderly end blames nobody.
            assert_eq!(fs::read(folder.path().join("reading")).unwrap(), b"");
            found.iter().map(|found| found.no_text).collect()
        };
        crash(&["alone 1", "alone 2", "alone 3"]);
        let all = ["slow", "alone 1", "a", "alone 2", "slow b", "alone 3"];
        for _ in 0..2 {
            assert_eq!(why(&all), [None; 6]);
        }
        crash(&["alone 2"]);
        let ended = Some(Why::EndedUs);
        assert_eq!(why(&all), [None, None, None, ended, None, None]);
        // The same file under another name is the same one.
        let mut same = task(0, "alone 2");
        same.path = "other.txt".to_owned();
        let readers = readers(folder.path(), 1, LONGEST);
        let mut writer = Writer::with(folder.path(), Lengths::default(), readers).unwrap();
        writer.add(same).unwrap();
        assert_eq!(lines(folder.path(), writer)[0].no_text, ended);
        // After four of them, nothing else is tried.
        for path in ["x", "y", "z"] {
            for _ in 0..2 {
                crash(&[path]);
                why(&[]);
            }
        }
        let not = Some(Why::NotTried);
        assert_eq!(why(&["x", "a", "alone 1"]), [ended, not, not]);
    }

    /// Two threads were at the same file, under two names.
    #[test]
    fn one_crash_costs_nobody_anything() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("reading");
        let is = |path: &str| task(0, path).is.to_le_bytes();
        fs::write(&path, [is("twice"), is("twice")].concat()).unwrap();
        let mut again = Writer::<u64>::with(
            folder.path(),
            Lengths::default(),
            readers(folder.path(), 4, Duration::from_millis(400)),
        )
        .unwrap();
        for (n, path) in ["twice", "stuck"].iter().enumerate() {
            again.add(task(n as u64, path)).unwrap();
        }
        let found = lines(folder.path(), again);
        assert_eq!(found[0].text.as_deref(), Some("twice"));
        assert_eq!(found[1].no_text, Some(Why::TookTooLong));
        // It was still at that one when the process ended the next time.
        fs::write(&path, [is("twice"), is("stuck")].concat()).unwrap();
        let mut again = writer(folder.path());
        again.add(task(2, "twice")).unwrap();
        assert_eq!(lines(folder.path(), again)[2].no_text, None);
    }

    /// Those that were left behind end one by one, and nobody waits for them.
    #[test]
    fn the_last_reader_was_left_behind() {
        let folder = tempfile::tempdir().unwrap();
        let readers = readers(folder.path(), 1, Duration::from_millis(100));
        let stop = Arc::clone(&readers.shared.stop);
        let mut writer = Writer::with(folder.path(), Lengths::default(), readers).unwrap();
        for n in 0..4 {
            writer.add(task(n, &format!("late {n}"))).unwrap();
        }
        for _ in 0..4 {
            assert!(writer.next(true).unwrap());
        }
        std::thread::sleep(Duration::from_secs(1));
        // This would wait forever.
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(20));
            stop.store(true, Ordering::Relaxed);
        });
        writer.add(task(4, "after")).unwrap();
        let found = lines(folder.path(), writer);
        assert_eq!(found[4].text.as_deref(), Some("after"));
    }

    #[test]
    fn a_stop_waits_for_nobody() {
        let folder = tempfile::tempdir().unwrap();
        let readers = readers(folder.path(), 4, LONGEST);
        let stop = Arc::clone(&readers.shared.stop);
        let mut one = Writer::with(folder.path(), Lengths::default(), readers).unwrap();
        one.add(task(0, "a")).unwrap();
        one.mark(0);
        one.add(task(1, "stuck")).unwrap();
        one.mark(1);
        while one.written == 0 {
            one.next(true).unwrap();
        }
        stop.store(true, Ordering::Relaxed);
        let since = Instant::now();
        one.finish().unwrap_err();
        assert!(since.elapsed() < Duration::from_secs(1));
        // What was found before that is there, and nobody is to blame.
        assert_eq!(one.ready().unwrap().unwrap().1, 0);
        assert!(!one.are_stuck());
        drop(one);
        assert_eq!(fs::read(folder.path().join("reading")).unwrap(), b"");
        assert_eq!(written(folder.path()).len(), 1);
    }

    /// This starts itself again, to see all of what a process says.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_panic_shows_nothing_of_the_file() {
        const AGAIN: &str = "SOLSTONE_TEST_READER_PANICS";
        const ITSELF: &str = "insides::tests::a_panic_shows_nothing_of_the_file";
        if std::env::var_os(AGAIN).is_some() {
            let folder = tempfile::tempdir().unwrap();
            let mut writer = writer(folder.path());
            writer.add(task(0, "panic")).unwrap();
            writer.add(task(1, "within")).unwrap();
            let found = lines(folder.path(), writer);
            assert!(
                found
                    .iter()
                    .all(|found| found.no_text == Some(Why::Damaged))
            );
            return;
        }
        let again = || {
            let mut again = std::process::Command::new(std::env::current_exe().unwrap());
            again
                .args([ITSELF, "--exact", "--nocapture"])
                .env(AGAIN, "1");
            again
        };
        // It goes on when nothing can be said, too.
        #[cfg(target_os = "linux")]
        {
            let full = OpenOptions::new().write(true).open("/dev/full").unwrap();
            assert!(again().stderr(full).status().unwrap().success());
        }
        let again = again().output().unwrap();
        let said = String::from_utf8(again.stderr).unwrap();
        assert!(again.status.success(), "{said}");
        assert!(!said.contains("in the file"), "{said}");
        assert_eq!(said.matches("insides.rs").count(), 1, "{said}");
    }

    /// Once a write failed, there's room again. It's too late for this run.
    #[test]
    fn nothing_is_written_after_what_couldnt_be() {
        for fails_in in ["insides", "previews"] {
            let folder = tempfile::tempdir().unwrap();
            let readers = readers(folder.path(), 4, LONGEST);
            let mut one = Writer::with(folder.path(), Lengths::default(), readers).unwrap();
            one.add(task(0, "a")).unwrap();
            one.mark(0);
            while one.written == 0 {
                one.next(true).unwrap();
            }
            // The third has a preview.
            for n in 1..6 {
                one.add(task(n, "late")).unwrap();
                one.mark(n);
            }
            let cant = File::open(folder.path().join(fails_in)).unwrap();
            let cant = io::BufWriter::with_capacity(0, cant);
            let place = match fails_in {
                "insides" => &mut one.insides,
                _ => &mut one.previews,
            };
            let can = std::mem::replace(place, cant);
            let failed = (0..6).find_map(|_| one.next(true).err());
            assert_ne!(failed.unwrap().kind(), io::ErrorKind::Other);
            match fails_in {
                "insides" => one.insides = can,
                _ => one.previews = can,
            }
            one.catch_up().unwrap_err();
            one.add(task(6, "b")).unwrap_err();
            one.finish().unwrap_err();
            one.mark(6);
            let (lengths, mark) = one.ready().unwrap().unwrap();
            assert_eq!(one.ready().unwrap(), None);
            assert_eq!(lengths, Lengths::of(folder.path()), "{fails_in}");
            let last = written(folder.path()).last().unwrap().id;
            assert_eq!(mark, last, "{fails_in}");
        }
    }

    #[test]
    fn pictures_share_what_memory_there_is() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer = writer(folder.path());
        for n in 0..40 {
            let size = if n % 3 == 0 { "small" } else { "large" };
            writer.add(task(n, &format!("{size} {n}.jpg"))).unwrap();
        }
        writer.finish().unwrap();
        assert_eq!(writer.readers.shared.state().pixels, 0);
        // A stuck one keeps its part. What doesn't fit beside it is passed by.
        writer.add(task(100, "stuck, large.jpg")).unwrap();
        // The next one could take its part first.
        while writer.readers.shared.state().pixels == 0 {
            std::thread::yield_now();
        }
        writer.add(task(101, "large.jpg")).unwrap();
        writer.add(task(102, "small.jpg")).unwrap();
        let found = lines(folder.path(), writer);
        let why = |id| {
            found
                .iter()
                .find(|found| found.id == id)
                .unwrap()
                .no_preview
        };
        assert_eq!(why(100), Some(Why::TookTooLong));
        assert_eq!(why(101), Some(Why::NotTried));
        assert_eq!(why(102), Some(Why::Empty));
    }

    #[test]
    fn every_file_says_why_it_has_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let mut writer =
            Writer::<u64>::open(folder.path(), Lengths::default(), 4, Arc::default()).unwrap();
        let read = |path: &str| -> u64 { wants(path) };
        assert_eq!((read("a.mp3"), read("a"), read("a.pem")), (0, 0, 0));
        assert_eq!(
            (read("a.mobi"), read("a.dng"), read("My passwords.txt")),
            (1, 1, 1)
        );
        assert_eq!((read("a.txt"), read("a.jpg")), (TEXT, PHOTO));
        let of_pdf = if cfg!(windows) { 1 } else { PDF };
        assert_eq!((read("a.PDF"), read("._a.pdf")), (of_pdf, 0));
        let of_pdf = |why| if cfg!(windows) { Why::NoReader } else { why };
        let is = |path: &str, bytes: Option<&[u8]>| Task {
            bytes: bytes.map(|bytes| Arc::new(bytes.to_vec())),
            ..task(0, path)
        };
        let inside = Task {
            in_secret: true,
            ..task(0, "gmail.txt")
        };
        let cases = [
            (is("a.txt", Some(b"The ferry.")), None),
            (is("a.txt", Some(b" \n")), Some(Why::Empty)),
            (is("a.txt", Some(b"\0\x01")), Some(Why::NotText)),
            (is("a.txt", None), Some(Why::TooBig)),
            (is("a.docx", Some(b"PK")), Some(Why::Damaged)),
            (is("a.pdf", Some(b"%PDF-1.7")), Some(of_pdf(Why::Damaged))),
            (is("a.pdf", None), Some(of_pdf(Why::TooBig))),
            (is("a.mobi", None), Some(Why::NoReader)),
            (is("a.dng", None), Some(Why::NoReader)),
            (is("passwords.txt", None), Some(Why::HeldBack)),
            (is("recovery codes.png", None), Some(Why::HeldBack)),
            (
                is("a.json", Some(br#"{"password":"x"}"#)),
                Some(Why::HeldBack),
            ),
            (inside, Some(Why::HeldBack)),
            (is("a.jpg", Some(b"no")), Some(Why::Damaged)),
            (is("a.jpg", None), Some(Why::TooBig)),
            (
                is("a.heic", Some(b"\0\0\0\x18ftypheic")),
                Some(Why::NoReader),
            ),
        ];
        let mut wanted = Vec::new();
        for (task, why) in cases {
            wanted.push((task.path.clone(), why));
            writer.add(task).unwrap();
        }
        writer.finish().unwrap();
        writer.mark(0);
        writer.ready().unwrap();
        for ((path, why), found) in wanted.iter().zip(written(folder.path())) {
            assert_eq!(found.no_text.or(found.no_preview), *why, "{path}");
            let is_photo = kind::kind(path) == Kind::Photo;
            assert!(found.no_preview.is_none() || is_photo, "{path}");
            assert!(found.no_text.is_none() || !is_photo, "{path}");
        }
    }
}
