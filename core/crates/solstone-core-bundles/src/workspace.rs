// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `bundles/.workspace/`: where a bundle is worked on until a place has it.
//!
//! The source is never touched, so anything here may be made again. Whatever
//! is missing, short or doesn't add up means the list starts again from
//! nothing. What must never happen is a list that's called finished and isn't
//! whole.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::sync_file;
use solstone_core_journal_io::lease::{
    FileLease, LeaseOptions, LeaseProbe, acquire_file_lease, probe_file_lease,
};
use solstone_core_journal_io::{JsonWriteOptions, remove_contained_tree, write_json};

use crate::entry::{Entry, Kind, Problem, What};
use crate::intake::{Refused, Whereabouts, drives, look};
use crate::limits::Limits;
use crate::list::{Checkpoint, Finished, ListError, Options, Resume, Sink, Source, list};
use crate::meter::hex;

const VERSION: u32 = 1;
const FOLDER: &str = "bundles/.workspace";
const REMOVING: &str = ".removing_";
const MIB: u64 = 1024 * 1024;
/// What a run wants before it starts, above the space the journal keeps.
const ROOM_TO_START: u64 = 64 * MIB;

/// Something the owner can be told, by its code.
#[derive(Debug, thiserror::Error)]
pub enum WorkError {
    /// Another bundle is being worked on.
    #[error("busy")]
    Busy,
    #[error("no_such_bundle")]
    NoSuchBundle,
    #[error("source_not_there")]
    SourceNotThere,
    #[error("source_in_journal")]
    SourceInJournal,
    #[error("already_listed")]
    AlreadyListed,
    #[error("damaged")]
    Damaged,
    #[error("workspace_failed")]
    Workspace(#[source] io::Error),
}

impl From<io::Error> for WorkError {
    fn from(error: io::Error) -> Self {
        Self::Workspace(error)
    }
}

type Done<T> = Result<T, WorkError>;

/// How a bundle rests while nothing works on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "reason", rename_all = "snake_case")]
pub enum Rest {
    Paused(Pause),
    Waiting(Wait),
    /// The list is whole.
    Listed,
    /// `job.json` can't be read. Never written down, and only `stop` helps.
    Damaged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pause {
    /// It was stopped, or never got to an end of its own.
    Stopped,
    /// This many bytes have to be freed first.
    NoRoom { free_up: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wait {
    Locked,
    MissingPart {
        names: Vec<String>,
    },
    SourceGone,
    /// What's there now isn't what was being listed.
    SourceChanged,
}

/// `job.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Job {
    version: u32,
    name: String,
    added: String,
    source: Vec<StoredPath>,
    is_folder: bool,
    /// The folders in it that were a drive of their own.
    drives: Vec<StoredPath>,
    /// The journal was inside the source, and isn't in the list.
    left_out_journal: bool,
    /// The owner went ahead although these were missing.
    as_is: Vec<String>,
    rest: Rest,
    /// How long a finished list is.
    length: u64,
}

/// A path as it is. Not every one is text.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum StoredPath {
    Text(String),
    Raw(OsString),
}

impl From<&PathBuf> for StoredPath {
    fn from(path: &PathBuf) -> Self {
        match path.to_str() {
            Some(text) => Self::Text(text.to_owned()),
            None => Self::Raw(path.clone().into_os_string()),
        }
    }
}

impl StoredPath {
    fn path(&self) -> PathBuf {
        match self {
            Self::Text(text) => text.into(),
            Self::Raw(raw) => raw.into(),
        }
    }
}

impl Job {
    fn source(&self) -> Option<Source> {
        let mut paths = self.source.iter().map(StoredPath::path);
        if self.is_folder {
            return paths.next().map(Source::Folder);
        }
        Some(Source::Files(paths.collect()))
    }
}

/// What a list holds so far.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// The source's own files, once each, and not what's unpacked from them.
    pub bytes: u64,
    pub entries: u64,
    pub files: BTreeMap<Kind, u64>,
    pub problems: BTreeMap<Problem, u64>,
}

impl Counts {
    fn add(&mut self, entry: &Entry) {
        self.entries += 1;
        if entry.what == What::File {
            *self.files.entry(entry.kind).or_default() += 1;
            if entry.parent.is_none() {
                self.bytes = self.bytes.saturating_add(entry.size.unwrap_or(0));
            }
        }
        if let Some(problem) = entry.problem {
            *self.problems.entry(problem).or_default() += 1;
        }
    }
}

/// `mark.json`: how much of `entries.jsonl` counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Mark {
    version: u32,
    /// The length the entries had at this checkpoint.
    length: u64,
    counts: Counts,
    checkpoint: Checkpoint,
}

/// A bundle in the workspace, for showing.
#[derive(Debug, Clone, Serialize)]
pub struct Bundle {
    pub id: String,
    pub name: String,
    pub added: String,
    /// Work on it is going on right now.
    pub reading: bool,
    #[serde(flatten)]
    pub rest: Rest,
    pub left_out_journal: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub as_is: Vec<String>,
    pub counts: Counts,
}

/// Part of a list.
#[derive(Debug, Clone, Serialize)]
pub struct Page {
    pub entries: Vec<Entry>,
    /// Where the next page starts. None at the end of what's listed so far.
    pub next: Option<u64>,
}

/// How much the workspace may use.
pub trait Room {
    /// The bytes above what the journal keeps free, or below it.
    fn spare(&self) -> io::Result<i64>;
}

/// The journal's own disk, less the floor it keeps for new memories.
pub struct JournalDisk(pub PathBuf);

impl Room for JournalDisk {
    fn spare(&self) -> io::Result<i64> {
        use solstone_core_journal_io::disk_space::{
            read_journal_disk_space, staging_disk_floor_bytes,
        };
        let space = read_journal_disk_space(&self.0)?;
        let floor = staging_disk_floor_bytes(space.total_bytes);
        let signed = |bytes| i64::try_from(bytes).unwrap_or(i64::MAX);
        Ok(signed(space.free_bytes).saturating_sub(signed(floor)))
    }
}

pub struct Workspace<'a> {
    journal: PathBuf,
    folder: PathBuf,
    room: &'a dyn Room,
    /// Set this to stop, from any thread.
    stop: Arc<AtomicBool>,
    every: Duration,
}

impl<'a> Workspace<'a> {
    pub fn new(journal: &Path, room: &'a dyn Room, stop: Arc<AtomicBool>) -> Self {
        Self {
            journal: journal.to_path_buf(),
            folder: journal.join(FOLDER),
            room,
            stop,
            every: Duration::from_secs(5),
        }
    }

    /// How often a list is made safe while it grows. At zero, whenever it can be.
    pub fn saving_every(self, every: Duration) -> Self {
        Self { every, ..self }
    }

    /// Takes a source on, and works on it as far as that goes.
    pub fn add(&self, paths: &[PathBuf], name: Option<String>, as_is: bool) -> Done<Bundle> {
        let intake = look(paths, &self.journal).map_err(|refused| match refused {
            Refused::NotThere => WorkError::SourceNotThere,
            Refused::InsideJournal => WorkError::SourceInJournal,
        })?;
        let lease = self.lease()?;
        let (paths, is_folder) = match &intake.source {
            Source::Folder(folder) => (std::slice::from_ref(folder), true),
            Source::Files(files) => (&files[..], false),
        };
        let name = name.unwrap_or_else(|| {
            let name = paths[0].file_name().unwrap_or(paths[0].as_os_str());
            name.to_string_lossy().into_owned()
        });
        let missing = !as_is && !intake.missing.is_empty();
        let rest = if intake.locked {
            Rest::Waiting(Wait::Locked)
        } else if missing {
            let names = intake.missing.clone();
            Rest::Waiting(Wait::MissingPart { names })
        } else {
            Rest::Paused(Pause::Stopped)
        };
        let goes_ahead = rest == Rest::Paused(Pause::Stopped);
        let job = Job {
            version: VERSION,
            name,
            added: jiff::Timestamp::now().to_string(),
            source: paths.iter().map(StoredPath::from).collect(),
            is_folder,
            drives: drives(&intake.source)
                .iter()
                .map(StoredPath::from)
                .collect(),
            left_out_journal: intake.leaves_out_journal,
            as_is: if as_is { intake.missing } else { Vec::new() },
            rest,
            length: 0,
        };
        // It isn't a bundle until its job is written down. What a crash leaves
        // before that is cleared up like one that was being removed.
        let id = new_id()?;
        let coming = format!("{REMOVING}{id}");
        create_private(&self.folder.join(&coming))?;
        self.save(&coming, "job.json", &job)?;
        fs::rename(self.folder.join(&coming), self.folder.join(&id))?;
        if goes_ahead {
            self.work(&lease, &id, job)?;
        }
        drop(lease);
        self.show(&id)
    }

    /// Carries on with a bundle.
    pub fn resume(&self, id: &str) -> Done<Bundle> {
        self.known(id)?;
        let lease = self.lease()?;
        let job = self.job(id)?;
        match job.rest {
            Rest::Listed => return Err(WorkError::AlreadyListed),
            Rest::Damaged => return Err(WorkError::Damaged),
            // Neither is over until something else is handed over.
            Rest::Waiting(Wait::Locked | Wait::MissingPart { .. }) => {}
            _ => self.work(&lease, id, job)?,
        }
        drop(lease);
        self.show(id)
    }

    /// Clears a bundle from the workspace.
    pub fn stop(&self, id: &str) -> Done<()> {
        let going = self.folder.join(format!("{REMOVING}{id}"));
        let half_done = is_id(id) && is_folder(&going);
        if !half_done {
            self.known(id)?;
        }
        let _lease = self.lease()?;
        if half_done {
            // Getting the lease cleared it up.
            return Ok(());
        }
        fs::rename(self.folder.join(id), &going)?;
        self.remove(&going)
    }

    pub fn list(&self) -> Done<Vec<Bundle>> {
        let mut bundles = Vec::new();
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(bundles),
            Err(error) => return Err(error.into()),
        };
        for entry in entries {
            let name = entry?.file_name();
            let Some(id) = name.to_str().filter(|id| is_id(id)) else {
                continue;
            };
            match self.show(id) {
                Ok(bundle) => bundles.push(bundle),
                // It went in the meantime.
                Err(WorkError::NoSuchBundle) => {}
                Err(error) => return Err(error),
            }
        }
        bundles.sort_by(|a, b| (&a.added, &a.id).cmp(&(&b.added, &b.id)));
        Ok(bundles)
    }

    pub fn show(&self, id: &str) -> Done<Bundle> {
        self.known(id)?;
        // Asked before its job, which says how it ended before this does.
        let working = self.working_on().as_deref() == Some(id);
        let mut bundle = Bundle {
            id: id.to_owned(),
            name: String::new(),
            added: String::new(),
            reading: false,
            rest: Rest::Damaged,
            left_out_journal: false,
            as_is: Vec::new(),
            counts: Counts::default(),
        };
        match self.job(id) {
            Ok(job) => {
                bundle.name = job.name;
                bundle.added = job.added;
                bundle.reading = working && job.rest == Rest::Paused(Pause::Stopped);
                bundle.rest = job.rest;
                bundle.left_out_journal = job.left_out_journal;
                bundle.as_is = job.as_is;
            }
            Err(WorkError::Damaged) => {}
            Err(error) => return Err(error),
        }
        // After its job, so that a finished one has all its counts.
        if let Some(mark) = self.mark(id) {
            bundle.counts = mark.counts;
        }
        Ok(bundle)
    }

    /// Up to `limit` entries of one container, or of the top, from `after` on.
    pub fn files(&self, id: &str, inside: Option<u64>, after: u64, limit: usize) -> Done<Page> {
        self.known(id)?;
        let mut page = Page {
            entries: Vec::new(),
            next: None,
        };
        let Some(mark) = self.mark(id) else {
            return Ok(page);
        };
        let mut lines = Lines::open(&self.folder.join(id).join("entries.jsonl"), after)?;
        lines.end = mark.length;
        while let Some(entry) = lines.next()? {
            if entry.parent != inside {
                continue;
            }
            if page.entries.len() == limit {
                page.next = Some(lines.before);
                break;
            }
            page.entries.push(entry);
        }
        Ok(page)
    }

    fn known(&self, id: &str) -> Done<()> {
        if is_id(id) && is_folder(&self.folder.join(id)) {
            Ok(())
        } else {
            Err(WorkError::NoSuchBundle)
        }
    }

    /// One bundle at a time. Whoever gets the lease clears up what a crash
    /// left half removed.
    fn lease(&self) -> Done<FileLease> {
        // Through a link, this would write outside the journal.
        for folder in [&self.journal.join("bundles"), &self.folder] {
            if fs::symlink_metadata(folder).is_ok_and(|metadata| !metadata.is_dir()) {
                return Err(io::Error::from(io::ErrorKind::NotADirectory).into());
            }
        }
        create_private(&self.folder)?;
        // Whoever asks if someone's working holds it for a moment, so it's
        // tried more than once.
        let lease = acquire_file_lease(self.folder.join("lease"), LeaseOptions::default())
            .map_err(|error| io::Error::other(error.to_string()))?
            .ok_or(WorkError::Busy)?;
        self.works_on_nothing()?;
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            let name = entry.file_name();
            let id = name.to_str().and_then(|name| name.strip_prefix(REMOVING));
            if id.is_some_and(is_id) {
                self.remove(&entry.path())?;
            }
        }
        Ok(lease)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "system-internal: the workspace only holds what can be made again"
    )]
    fn remove(&self, path: &Path) -> Done<()> {
        let removed = remove_contained_tree(&self.journal, path);
        removed.map_err(|error| io::Error::other(error.to_string()).into())
    }

    fn works_on_nothing(&self) -> io::Result<()> {
        match fs::remove_file(self.folder.join("working")) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn working_on(&self) -> Option<String> {
        let lease = File::open(self.folder.join("lease")).ok()?;
        if probe_file_lease(&lease) != LeaseProbe::Active {
            return None;
        }
        fs::read_to_string(self.folder.join("working")).ok()
    }

    fn save(&self, id: &str, name: &str, value: &impl Serialize) -> Done<()> {
        let options = JsonWriteOptions {
            mode: Some(0o600),
            indent: None,
            sort_keys: false,
        };
        write_json(self.folder.join(id).join(name), value, options)
            .map_err(|error| io::Error::other(error.to_string()).into())
    }

    fn job(&self, id: &str) -> Done<Job> {
        let mut job: Job =
            read_json(&self.folder.join(id).join("job.json")).ok_or(WorkError::Damaged)?;
        if job.version != VERSION {
            return Err(WorkError::Damaged);
        }
        // Part of the list went missing since. It can be made again.
        if job.rest == Rest::Listed && !self.is_all_there(id, job.length) {
            job.rest = Rest::Paused(Pause::Stopped);
        }
        Ok(job)
    }

    /// Whether a finished list still has its length, and a mark that says so.
    /// Something without a single file in it never gets one.
    fn is_all_there(&self, id: &str, length: u64) -> bool {
        let entries = fs::metadata(self.folder.join(id).join("entries.jsonl"));
        let marked = self.mark(id).map_or(0, |mark| mark.length);
        marked == length && entries.is_ok_and(|entries| entries.len() == length)
    }

    fn mark(&self, id: &str) -> Option<Mark> {
        let mark: Mark = read_json(&self.folder.join(id).join("mark.json"))?;
        (mark.version == VERSION).then_some(mark)
    }

    /// Lists as much as it can, and writes down how that ended.
    fn work(&self, _lease: &FileLease, id: &str, mut job: Job) -> Done<()> {
        // Whatever happens from here, this is how it's found if it's cut off.
        job.rest = Rest::Paused(Pause::Stopped);
        self.save(id, "job.json", &job)?;
        fs::write(self.folder.join("working"), id)?;
        let done = self.read(id, &job).and_then(|rest| {
            job.rest = rest;
            job.length = self.mark(id).map_or(0, |mark| mark.length);
            self.save(id, "job.json", &job)
        });
        self.works_on_nothing()?;
        done
    }

    fn read(&self, id: &str, job: &Job) -> Done<Rest> {
        let spare = self.room.spare()?;
        if spare < signed(ROOM_TO_START) {
            return Ok(no_room(spare));
        }
        let source = job.source().ok_or(WorkError::Damaged)?;
        let drives: Vec<_> = job.drives.iter().map(StoredPath::path).collect();
        let Ok(whereabouts) = Whereabouts::of(&source, &drives) else {
            return Ok(Rest::Waiting(Wait::SourceGone));
        };
        let folder = self.folder.join(id);
        let scratch = folder.join("scratch");
        if scratch.exists() {
            self.remove(&scratch)?;
        }
        create_private(&scratch)?;
        // The list needs some of the room too.
        let limits = Limits::with_scratch(spare.unsigned_abs() / 4 * 3);
        let (mut keeper, resume) = self.carry_on(id, &limits)?;
        let options = Options {
            limits,
            scratch: scratch.clone(),
            skip: vec![self.journal.clone()],
            stop: Arc::clone(&self.stop),
            still_there: &|| whereabouts.still_there(),
            resume,
        };
        let listed = list(&source, options, &mut keeper);
        let short = keeper.short;
        // An entry after the last checkpoint is listed again another time.
        let kept = keeper.settle();
        self.remove(&scratch)?;
        let rest = match listed {
            Ok(_) => Rest::Listed,
            Err(ListError::Stopped) => Rest::Paused(Pause::Stopped),
            Err(ListError::SourceGone) => Rest::Waiting(Wait::SourceGone),
            Err(ListError::SourceChanged) => Rest::Waiting(Wait::SourceChanged),
            Err(ListError::Sink(_)) if short.is_some() => no_room(short.unwrap_or(0)),
            Err(ListError::Sink(error)) => return Err(error.into()),
        };
        kept?;
        Ok(rest)
    }

    /// The list so far, cut back to its mark. When it doesn't add up, an
    /// empty one.
    fn carry_on(&self, id: &str, limits: &Limits) -> Done<(Keeper<'_>, Option<Resume>)> {
        let folder = self.folder.join(id);
        let path = folder.join("entries.jsonl");
        let so_far = self.mark(id).and_then(|mark| {
            let finished = finished(&path, &mark, limits).ok()??;
            Some((mark, finished))
        });
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).write(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut entries = options.open(&path)?;
        let length = so_far.as_ref().map_or(0, |(mark, _)| mark.length);
        if so_far.is_none() {
            // An old mark must not outlive the entries it's about.
            match fs::remove_file(folder.join("mark.json")) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
        entries.set_len(length)?;
        entries.seek(SeekFrom::Start(length))?;
        let (mark, finished) = so_far.unzip();
        let resume = mark.as_ref().zip(finished).map(|(mark, finished)| Resume {
            checkpoint: mark.checkpoint.clone(),
            finished,
        });
        let keeper = Keeper {
            workspace: self,
            id: id.to_owned(),
            entries: BufWriter::with_capacity(MIB as usize, entries),
            length,
            counts: mark.map(|mark| mark.counts).unwrap_or_default(),
            unsaved: None,
            saved_at: Instant::now(),
            saved_entries: 0,
            room_at: length,
            short: None,
        };
        Ok((keeper, resume))
    }
}

/// Goes through the entries up to the mark. None when they aren't what the
/// mark says.
fn finished(path: &Path, mark: &Mark, limits: &Limits) -> io::Result<Option<Finished>> {
    let mut lines = Lines::open(path, 0)?;
    lines.end = mark.length;
    let (mut counts, mut finished) = (Counts::default(), Finished::new(limits));
    while let Some(entry) = lines.next()? {
        counts.add(&entry);
        finished.add(&entry);
    }
    Ok((counts == mark.counts).then_some(finished))
}

/// Entries, one line each.
struct Lines {
    from: BufReader<File>,
    line: Vec<u8>,
    /// Where the last line began, and where the next one does.
    before: u64,
    at: u64,
    end: u64,
}

impl Lines {
    fn open(path: &Path, at: u64) -> io::Result<Self> {
        let mut from = File::open(path)?;
        // A line starts after another, or at the beginning.
        let mut newline = *b"\n";
        if at > 0 {
            from.seek(SeekFrom::Start(at - 1))?;
            from.read_exact(&mut newline)?;
        }
        if newline != *b"\n" {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Self {
            from: BufReader::with_capacity(MIB as usize, from),
            line: Vec::new(),
            before: at,
            at,
            end: 0,
        })
    }

    fn next(&mut self) -> io::Result<Option<Entry>> {
        if self.at >= self.end {
            return Ok(None);
        }
        self.line.clear();
        let mut line = (&mut self.from).take(self.end - self.at);
        let read = line.read_until(b'\n', &mut self.line)?;
        self.before = self.at;
        self.at += read as u64;
        let Some(line) = self.line.strip_suffix(b"\n") else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        Ok(Some(serde_json::from_slice(line)?))
    }
}

/// Writes the list down as it comes.
struct Keeper<'a> {
    workspace: &'a Workspace<'a>,
    id: String,
    entries: BufWriter<File>,
    length: u64,
    counts: Counts,
    /// The last checkpoint, when `mark.json` doesn't have it yet.
    unsaved: Option<Mark>,
    saved_at: Instant,
    saved_entries: u64,
    room_at: u64,
    /// There's no room for more, by this much.
    short: Option<i64>,
}

impl Keeper<'_> {
    const EVERY_ENTRIES: u64 = 100_000;

    /// Entries first, and only then the mark that counts them.
    fn save(&mut self) -> Done<()> {
        let Some(mark) = self.unsaved.take() else {
            return Ok(());
        };
        self.entries.flush()?;
        sync_file(self.entries.get_ref())?;
        self.workspace.save(&self.id, "mark.json", &mark)?;
        self.saved_at = Instant::now();
        self.saved_entries = mark.counts.entries;
        Ok(())
    }

    fn check_room(&mut self) -> io::Result<()> {
        self.room_at = self.length;
        let spare = self.workspace.room.spare()?;
        if spare < 0 {
            self.short = Some(spare);
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    }

    fn settle(mut self) -> Done<()> {
        self.save()
    }
}

impl Sink for Keeper<'_> {
    fn entry(&mut self, entry: &Entry) -> io::Result<()> {
        let mut line = serde_json::to_vec(entry)?;
        line.push(b'\n');
        self.entries.write_all(&line)?;
        self.length += line.len() as u64;
        self.counts.add(entry);
        if self.length - self.room_at >= 64 * MIB {
            self.check_room()?;
        }
        Ok(())
    }

    fn checkpoint(&mut self, checkpoint: &Checkpoint) -> io::Result<()> {
        self.unsaved = Some(Mark {
            version: VERSION,
            length: self.length,
            counts: self.counts.clone(),
            checkpoint: checkpoint.clone(),
        });
        if self.saved_at.elapsed() < self.workspace.every
            && self.counts.entries - self.saved_entries < Self::EVERY_ENTRIES
        {
            return Ok(());
        }
        self.save().map_err(|error| match error {
            WorkError::Workspace(error) => error,
            other => io::Error::other(other),
        })?;
        self.check_room()
    }
}

fn no_room(spare: i64) -> Rest {
    let free_up = signed(ROOM_TO_START).saturating_sub(spare).unsigned_abs();
    Rest::Paused(Pause::NoRoom { free_up })
}

fn signed(bytes: u64) -> i64 {
    i64::try_from(bytes).unwrap_or(i64::MAX)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn new_id() -> io::Result<String> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(hex(&id))
}

fn is_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A folder only the owner can look into.
fn create_private(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}
