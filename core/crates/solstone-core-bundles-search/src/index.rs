// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `indexer/bundles/`: a search file for each saved batch, made from the batch
//! and nothing else.
//!
//! A search file is made beside its place, moved there once it's done, and
//! never changed after that. So nothing here needs a lock, and two processes
//! can make the same one.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, Row, params};
use serde::Serialize;
use solstone_core_bundles::{Content, Format, Kind, Part, Parts, Room, What};

use crate::SearchError;
use crate::folders::{self, Folders};
use crate::words::keys;

/// Another number makes every search file anew.
const VERSION: u32 = 3;
/// How many are open at a time, at most.
const OPEN: usize = 8;
/// A half-made one that nobody wrote to for this long is nobody's.
const ABANDONED: Duration = Duration::from_secs(24 * 60 * 60);
const PAGE: u64 = 4096;
/// SQLite's memory while it makes one, in KiB.
const CACHE: u32 = 64 << 10;

const SCHEMA: &str = "
    CREATE TABLE about (batch TEXT NOT NULL);
    CREATE TABLE file (
        id INTEGER PRIMARY KEY,
        parent INTEGER,
        line INTEGER NOT NULL,
        found INTEGER,
        space INTEGER NOT NULL,
        at_most INTEGER NOT NULL,
        sha256 BLOB,
        folder INTEGER
    );
    CREATE VIRTUAL TABLE words USING fts5 (
        name, folders, text, tags,
        content = '', columnsize = 0, tokenize = 'ascii'
    );
";

/// Why a saved bundle isn't searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "reason")]
pub enum Why {
    /// What the journal has of it is damaged.
    NoRecord,
    /// The journal's disk is too full for its search file.
    NoRoom { free_up: u64 },
    /// Its search file can't be made or opened right now.
    NotNow,
    /// Somebody else makes it, and then it can be searched.
    GettingReady,
}

/// A bundle that isn't searched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotSearched {
    pub bundle: String,
    #[serde(flatten)]
    pub why: Why,
}

pub struct Search<'a> {
    pub(crate) journal: PathBuf,
    room: &'a (dyn Room + Sync),
    stop: &'a AtomicBool,
    makes: bool,
}

/// What there is to search.
#[derive(Default)]
pub(crate) struct Ready {
    pub(crate) parts: Vec<Part>,
    pub(crate) not: Vec<NotSearched>,
}

impl Ready {
    pub(crate) fn without(&mut self, bad: Vec<(usize, Why)>) {
        let mut why: HashMap<usize, Why> = bad.into_iter().collect();
        let mut n = 0;
        self.parts.retain(|part| {
            n += 1;
            let Some(why) = why.remove(&(n - 1)) else {
                return true;
            };
            // One that was just removed isn't missing.
            if part.is_there() {
                self.not.push(NotSearched {
                    bundle: part.bundle.clone(),
                    why,
                });
            }
            false
        });
    }
}

impl<'a> Search<'a> {
    pub fn new(journal: &Path, room: &'a (dyn Room + Sync), stop: &'a AtomicBool) -> Self {
        Self {
            journal: journal.into(),
            room,
            stop,
            makes: true,
        }
    }

    /// Searches what's there, and leaves it to others to make what isn't.
    pub fn only_ready(self) -> Self {
        Self {
            makes: false,
            ..self
        }
    }

    fn folder(&self) -> PathBuf {
        folder(&self.journal)
    }

    fn file(&self, part: &Part, end: &str) -> PathBuf {
        self.folder()
            .join(format!("{}-{}.{end}", part.bundle, part.number))
    }

    /// Makes the search files that are missing, and removes the ones that
    /// nobody needs.
    pub(crate) fn ready(&self) -> Result<Ready, SearchError> {
        let there = names(&self.folder())?;
        let Parts { parts, no_record } = Parts::of(&self.journal)?;
        let mut ready = Ready::default();
        for bundle in no_record {
            let why = Why::NoRecord;
            ready.not.push(NotSearched { bundle, why });
        }
        self.tidy(&there)?;
        let there: HashSet<_> = there.into_iter().collect();
        let mut bad = Vec::new();
        for (n, part) in parts.iter().enumerate() {
            if there.contains(&format!("{}-{}.sqlite", part.bundle, part.number)) {
                continue;
            }
            if let Err(why) = self.make(part)? {
                bad.push((n, why));
            }
        }
        ready.parts = parts;
        ready.without(bad);
        Ok(ready)
    }

    /// The bundles that have no search file, and could have one with this much
    /// room.
    pub fn missing(&self, room: i64) -> Result<Vec<String>, SearchError> {
        let there: HashSet<_> = names(&self.folder())?.into_iter().collect();
        let mut missing = Vec::new();
        for part in Parts::of(&self.journal)?.parts {
            let name = format!("{}-{}", part.bundle, part.number);
            let unread = fs::read_to_string(self.file(&part, "unread")).ok();
            let is_damaged = unread.is_some() && unread == part.looks();
            if !there.contains(&format!("{name}.sqlite")) && !is_damaged && room >= wants(&part) {
                missing.push(part.bundle);
            }
        }
        missing.dedup();
        Ok(missing)
    }

    /// Makes what a bundle needs to be searched.
    pub fn prepare(&self, bundle: &str) -> Result<Vec<NotSearched>, SearchError> {
        let there: HashSet<_> = names(&self.folder())?.into_iter().collect();
        let mut not = Vec::new();
        for part in Parts::of(&self.journal)?.parts {
            let name = format!("{}-{}.sqlite", part.bundle, part.number);
            if part.bundle != bundle || there.contains(&name) {
                continue;
            }
            if let Err(why) = self.make(&part)? {
                let bundle = part.bundle;
                not.push(NotSearched { bundle, why });
            }
        }
        Ok(not)
    }

    /// Removes what belongs to no batch, and half-made ones that were left.
    fn tidy(&self, names: &[String]) -> io::Result<()> {
        for name in names {
            let Some((batch, end)) = name.split_once('.') else {
                continue;
            };
            let Some((bundle, number)) = batch.split_once('-') else {
                continue;
            };
            let path = self.folder().join(name);
            let abandoned = || {
                let written = fs::metadata(&path).and_then(|metadata| metadata.modified());
                let age = written.ok().and_then(|written| written.elapsed().ok());
                end.ends_with("new") && age.is_some_and(|age| age > ABANDONED)
            };
            let batches = self.journal.join("bundles").join(bundle).join("batches");
            if abandoned() || !batches.join(number).exists() {
                remove(&path)?;
            }
        }
        Ok(())
    }

    /// Does something with each search file, some at the same time. A damaged
    /// one is made again.
    pub(crate) fn each<T: Send>(
        &self,
        parts: &[Part],
        act: impl Fn(usize, &Part, &Connection) -> Result<T, Trouble> + Sync,
    ) -> Result<Vec<Result<T, Why>>, SearchError> {
        let next = AtomicUsize::new(0);
        let done = Mutex::new(Vec::with_capacity(parts.len()));
        let work = || -> Result<(), SearchError> {
            loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(part) = parts.get(n) else {
                    return Ok(());
                };
                self.go_on()?;
                let result = self.with(part, &|part, db| act(n, part, db))?;
                done.lock().expect("nothing panics here").push((n, result));
            }
        };
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let threads = cores.min(OPEN).min(parts.len());
        if threads < 2 {
            work()?;
        } else {
            std::thread::scope(|scope| {
                let all: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
                all.into_iter()
                    .try_for_each(|one| one.join().expect("nothing panics here"))
            })?;
        }
        let mut done = done.into_inner().expect("nothing panics here");
        done.sort_unstable_by_key(|(n, _)| *n);
        Ok(done.into_iter().map(|(_, result)| result).collect())
    }

    pub(crate) fn with<T>(
        &self,
        part: &Part,
        act: &impl Fn(&Part, &Connection) -> Result<T, Trouble>,
    ) -> Result<Result<T, Why>, SearchError> {
        for again in [false, true] {
            if again {
                if !self.makes {
                    // Nobody makes a damaged one again while it's there.
                    remove(&self.file(part, "sqlite"))?;
                }
                if let Err(why) = self.make(part)? {
                    return Ok(Err(why));
                }
            }
            let done = open(&self.file(part, "sqlite"), part).and_then(|open| act(part, &open));
            match done {
                Ok(done) => return Ok(Ok(done)),
                Err(Trouble::Stopped) => return Err(SearchError::Stopped),
                // It's the batch, so a new search file changes nothing.
                Err(Trouble::Batch(_)) => return Ok(Err(Why::NoRecord)),
                Err(Trouble::Search(_)) => {}
            }
        }
        Ok(Err(Why::NotNow))
    }

    pub(crate) fn go_on(&self) -> Result<(), SearchError> {
        match self.stop.load(Ordering::Relaxed) {
            true => Err(SearchError::Stopped),
            false => Ok(()),
        }
    }

    fn make(&self, part: &Part) -> Result<Result<(), Why>, SearchError> {
        self.go_on()?;
        // One that couldn't be read isn't read again until it's another.
        let unread = self.file(part, "unread");
        let Some(looks) = part.looks() else {
            return Ok(Err(Why::NoRecord));
        };
        if fs::read_to_string(&unread).is_ok_and(|then| then == looks) {
            return Ok(Err(Why::NoRecord));
        }
        let wanted = wants(part);
        let spare = self.room.spare()?;
        if spare < wanted {
            let free_up = wanted.saturating_sub(spare).unsigned_abs();
            return Ok(Err(Why::NoRoom { free_up }));
        }
        if !self.makes {
            return Ok(Err(Why::GettingReady));
        }
        create_private(&self.folder())?;
        let mut name = [0; 8];
        getrandom::fill(&mut name).map_err(|error| io::Error::other(error.to_string()))?;
        let new = self.file(part, &format!("{:016x}.new", u64::from_le_bytes(name)));
        let made = self.write(part, &new);
        let moved = match made {
            Ok(()) => fs::rename(&new, self.file(part, "sqlite")),
            Err(trouble) => {
                remove(&new)?;
                return match trouble {
                    Trouble::Stopped => Err(SearchError::Stopped),
                    Trouble::Batch(error) => {
                        use io::ErrorKind::{InvalidData, UnexpectedEof};
                        if matches!(error.kind(), InvalidData | UnexpectedEof) {
                            write_private(&unread, looks.as_bytes())?;
                        }
                        Ok(Err(Why::NoRecord))
                    }
                    Trouble::Search(error) if is_full(&error) => {
                        let free_up = part.length();
                        Ok(Err(Why::NoRoom { free_up }))
                    }
                    Trouble::Search(_) => Ok(Err(Why::NotNow)),
                };
            }
        };
        if moved.is_err() {
            // Windows doesn't replace one that somebody has open. When that's
            // a good one, it's as good as this one.
            remove(&new)?;
        } else {
            sync_folder(&self.folder())?;
            remove(&unread)?;
        }
        if !part.is_there() {
            // Its bundle was removed in the meantime, and its words go too.
            remove(&self.file(part, "sqlite"))?;
        }
        Ok(Ok(()))
    }

    /// Names can take more room than anyone asked for before.
    fn may_go_on(&self) -> Result<(), Trouble> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(Trouble::Stopped);
        }
        match self.room.spare().map_err(full)? {
            ..0 => Err(full(io::ErrorKind::StorageFull.into())),
            _ => Ok(()),
        }
    }

    fn write(&self, part: &Part, to: &Path) -> Result<(), Trouble> {
        // Both files are read twice: once to see that they're whole and where
        // each line is, and then in the order of their numbers.
        let places = part.places(self.stop).map_err(|error| match error.kind() {
            io::ErrorKind::Interrupted => Trouble::Stopped,
            _ => Trouble::Batch(error),
        })?;
        write_private(to, b"").map_err(full)?;
        let mut db = Connection::open(to)?;
        db.execute_batch(&format!(
            "PRAGMA page_size = {PAGE}; PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF; PRAGMA temp_store = MEMORY;
             PRAGMA cache_size = -{CACHE}; PRAGMA locking_mode = EXCLUSIVE;"
        ))?;
        let all = db.transaction()?;
        all.execute_batch(SCHEMA)?;
        all.execute_batch(folders::SCHEMA)?;
        all.execute("INSERT INTO about VALUES (?)", [about(part)])?;
        {
            let mut file = all.prepare("INSERT INTO file VALUES (?, ?, ?, ?, ?, ?, ?, ?)")?;
            let mut words = all.prepare(
                "INSERT INTO words (rowid, name, folders, text, tags) VALUES (?, ?, ?, ?, ?)",
            )?;
            let mut folders = Folders::new(&all)?;
            let mut contents = part.contents()?;
            let mut insides = part.found()?;
            let mut found = places.found.iter().peekable();
            // Which containers nobody knows the packed sizes in.
            let mut packed = HashMap::new();
            for (n, (id, line)) in places.contents.iter().enumerate() {
                if n.is_multiple_of(256) {
                    self.may_go_on()?;
                }
                let content = contents.at(*line)?;
                let entry = &content.entry;
                let inside = found.next_if(|(of, _)| of == id).map(|(_, at)| *at);
                let text = inside.map(|at| insides.at(at)).transpose()?;
                let text = text.and_then(|found| found.text).unwrap_or_default();
                let around = entry
                    .parent
                    .is_some_and(|id| packed.get(&id) == Some(&true));
                if let Some(format) = entry.format {
                    packed.insert(*id, around || is_packed(format));
                }
                let size = entry.size.unwrap_or(0);
                let space = entry.stored.unwrap_or(size);
                let at_most = around || entry.parent.is_some() && entry.stored.is_none();
                file.execute(params![
                    signed(*id),
                    entry.parent.map(signed),
                    signed(*line),
                    inside.map(signed),
                    signed(space),
                    at_most,
                    same(&content),
                    folders.of(&content, *line)?,
                ])?;
                let (around, name) = split(&entry.path);
                let kind = (entry.what == What::File).then_some(entry.kind);
                let tags = tags(kind, content.not_saved);
                words.execute(params![
                    signed(*id),
                    keys(name),
                    keys(around),
                    keys(&text),
                    tags
                ])?;
            }
            folders.finish(&all, || self.may_go_on())?;
        }
        all.execute("INSERT INTO words (words) VALUES ('optimize')", [])?;
        all.execute(
            "CREATE INDEX same ON file (sha256) WHERE sha256 IS NOT NULL",
            [],
        )?;
        all.commit()?;
        db.close().map_err(|(_, error)| error)?;
        let file = OpenOptions::new().write(true).open(to).map_err(full)?;
        file.sync_all().map_err(full)
    }
}

/// What went wrong with one batch.
#[derive(Debug)]
pub(crate) enum Trouble {
    Stopped,
    /// With the batch itself.
    Batch(io::Error),
    /// With its search file.
    Search(rusqlite::Error),
}

impl From<io::Error> for Trouble {
    fn from(error: io::Error) -> Self {
        Self::Batch(error)
    }
}

impl From<rusqlite::Error> for Trouble {
    fn from(error: rusqlite::Error) -> Self {
        Self::Search(error)
    }
}

/// The search file couldn't be written.
fn full(error: io::Error) -> Trouble {
    Trouble::Search(match error.kind() {
        io::ErrorKind::StorageFull => rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_FULL),
            None,
        ),
        _ => rusqlite::Error::ToSqlConversionFailure(error.into()),
    })
}

fn is_full(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(rusqlite::ErrorCode::DiskFull)
}

/// Opens a search file that's whole, of this version, and of this batch.
fn open(path: &Path, part: &Part) -> Result<Connection, Trouble> {
    // It doesn't mind when less than a page is missing.
    let length = fs::metadata(path).map_err(full)?.len();
    if length == 0 || !length.is_multiple_of(PAGE) {
        return Err(rusqlite::Error::QueryReturnedNoRows.into());
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let db = Connection::open_with_flags(path, flags)?;
    let is: String = db.query_row("SELECT batch FROM about", [], |row| row.get(0))?;
    match is == about(part) {
        true => Ok(db),
        false => Err(rusqlite::Error::QueryReturnedNoRows.into()),
    }
}

fn about(part: &Part) -> String {
    format!("{VERSION} {}", part.is())
}

/// What a file has to have in common with its copies. Nothing when it can't be
/// one: it isn't a file, it's empty, or no place has it.
fn same(content: &Content) -> Option<Vec<u8>> {
    let entry = &content.entry;
    if entry.what != What::File || content.not_saved || entry.size == Some(0) {
        return None;
    }
    let sha256 = entry.sha256.as_deref()?;
    let byte = |at| u8::from_str_radix(sha256.get(at..at + 2)?, 16).ok();
    (0..sha256.len()).step_by(2).map(byte).collect()
}

fn is_packed(format: Format) -> bool {
    !matches!(format, Format::Zip | Format::Tar)
}

/// A path's folders, and the name at its end.
fn split(path: &str) -> (&str, &str) {
    let path = path.trim_end_matches('/');
    path.rsplit_once('/').unwrap_or(("", path))
}

/// What a file can be filtered by, as words of their own.
pub(crate) fn tags(kind: Option<Kind>, not_saved: bool) -> String {
    let kind = kind.map(|kind| match kind {
        Kind::Photo => "photo",
        Kind::Video => "video",
        Kind::Audio => "audio",
        Kind::Document => "document",
        Kind::Mail => "mail",
        Kind::Bundle => "bundle",
        Kind::Other => "other",
    });
    let not_saved = not_saved.then_some("unsaved");
    let tags: Vec<_> = kind.into_iter().chain(not_saved).collect();
    tags.join(" ")
}

/// SQLite only has signed numbers.
pub(crate) fn number(row: &Row<'_>, at: usize) -> rusqlite::Result<u64> {
    let number: i64 = row.get(at)?;
    u64::try_from(number).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(at, number))
}

/// The bytes that have to be free to make its search file.
fn wants(part: &Part) -> i64 {
    i64::try_from(2 * part.length()).unwrap_or(i64::MAX)
}

pub(crate) fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

fn folder(journal: &Path) -> PathBuf {
    journal.join("indexer").join("bundles")
}

fn names(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let name = |entry: io::Result<fs::DirEntry>| Ok(entry?.file_name().into_string().ok());
    entries
        .filter_map(|entry| name(entry).transpose())
        .collect()
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn create_private(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}

fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    io::Write::write_all(&mut options.open(path)?, bytes)
}

/// Windows has no such thing, and keeps the order by itself.
fn sync_folder(folder: &Path) -> io::Result<()> {
    if cfg!(unix) {
        File::open(folder)?.sync_all()?;
    }
    Ok(())
}
