// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `bundles/.workspace/`: where a bundle is worked on until a place has it.
//!
//! The source is never touched, so anything here may be made again. Whatever
//! is missing, short or doesn't add up means the list starts again from
//! nothing. What must never happen is a list that's called finished and isn't
//! whole.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::sync_file;
use solstone_core_journal_io::lease::{
    FileLease, LeaseOptions, LeaseProbe, acquire_file_lease, probe_file_lease,
};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, JsonWriteOptions, atomic_replace, remove_contained_tree,
    write_json,
};

use crate::disk::{self, Disks, ThisComputer};
use crate::drives::Looks;
use crate::entry::{Entry, Kind, Problem, What};
use crate::insides::{self, Lengths};
use crate::intake::{Intake, Refused, Whereabouts, drives, given, look};
use crate::join::Coming;
use crate::keys::Keys;
use crate::limits::Limits;
use crate::list::{Checkpoint, Finished, Insides, ListError, Options, Resume, Sink, Source, list};
use crate::meter::hex;
use crate::next::{Facts, OnWay, Records};
use crate::place::{Drive, NotBound, Place, Recovery, Trouble, list_of};
use crate::save::Sizes;
use crate::saved::{self, Key};
use crate::seal::{Secret, Tries};

const VERSION: u32 = 1;
const FOLDER: &str = "bundles/.workspace";
const REMOVING: &str = ".removing_";
/// The lease of whoever waits for the other one.
const WANTED: &str = "wanted";
/// Says which one is being worked on.
pub(crate) const WORKING: &str = "working";
/// What the owner calls their bundles and places.
const OWNERS_WORDS: &str = "bundles/owner.json";
/// When a drive was last known to say nothing.
const QUIET: &str = "quiet.json";
const STILL_QUIET: jiff::SignedDuration = jiff::SignedDuration::from_secs(10);
/// Which files of each bundle can be imported.
const PARTS: &str = "indexer/bundle-parts";
/// Names what the last save ended for want of.
pub(crate) const LEFT: &str = "left";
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
    /// Its list has to be whole first.
    #[error("not_listed")]
    NotListed,
    #[error("no_such_file")]
    NoSuchFile,
    /// It's in the list, and was never read to its end or saved.
    #[error("not_readable")]
    NotReadable,
    /// It's in a zip with a password, and that isn't here.
    #[error("needs_password")]
    NeedsPassword,
    /// What's there now isn't what's in the list.
    #[error("file_changed")]
    FileChanged,
    #[error("source_gone")]
    SourceGone,
    /// It takes this many bytes, for a while.
    #[error("no_room")]
    NoRoom(u64),
    #[error("already_saved")]
    AlreadySaved,
    /// It doesn't wait for a password.
    #[error("not_waiting")]
    NotWaiting,
    /// This place has some of its pieces.
    #[error("saving_elsewhere")]
    SavingElsewhere(String),
    #[error("no_such_place")]
    NoSuchPlace,
    #[error("place_not_there")]
    PlaceNotThere,
    #[error("place_on_journal_disk")]
    PlaceOnJournalDisk,
    #[error("place_on_source_disk")]
    PlaceOnSourceDisk,
    /// It's another one than the owner saw.
    #[error("drive_changed")]
    DriveChanged,
    /// Which disk it's on can't be told, and then the answer is no.
    #[error("place_disk_unknown")]
    PlaceDiskUnknown,
    /// Something is there that isn't ours, and none of it opens.
    #[error("place_not_ours")]
    PlaceNotOurs,
    /// Another drive is where it was, or it was wiped.
    #[error("place_is_another")]
    PlaceIsAnother,
    /// Another one has something saved on it, and this can't take its place.
    #[error("place_in_use")]
    PlaceInUse,
    /// The owner said that it's lost.
    #[error("place_lost")]
    PlaceLost,
    #[error("place_gone")]
    PlaceGone,
    #[error("place_full")]
    PlaceFull,
    #[error("place_failing")]
    PlaceFailing,
    /// It can't be asked what it really has. The computer would answer for it.
    #[error("place_cant_be_checked")]
    PlaceUnproven,
    #[error("recovery_key_not_confirmed")]
    KeyNotConfirmed,
    #[error("recovery_key_changing")]
    KeyChanging,
    /// There's another recovery key by now, and the drive still waits for it.
    #[error("new_key")]
    NewKey,
    /// The drive's is newer than this journal.
    #[error("newer_key")]
    NewerKey { since: String },
    /// Another journal uses the drive since this one did.
    #[error("taken_over")]
    TakenOver,
    /// What's on the drive only opens with its own recovery key, and that has to
    /// be typed in.
    #[error("needs_key")]
    NeedsKey,
    /// The journal's list of keys was sealed with another one.
    #[error("keys_need_another_recovery_key")]
    KeysNeedAnotherKey,
    #[error("workspace_failed")]
    Workspace(#[source] io::Error),
}

impl WorkError {
    /// The drive that's asked for isn't there, or not as this journal knows it.
    /// Another can only come with something being mounted.
    pub(crate) fn is_away(&self) -> bool {
        matches!(
            self,
            Self::PlaceGone | Self::PlaceIsAnother | Self::NewerKey { .. } | Self::TakenOver
        )
    }
}

impl From<io::Error> for WorkError {
    fn from(error: io::Error) -> Self {
        Self::Workspace(error)
    }
}

pub(crate) type Done<T> = Result<T, WorkError>;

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

impl Wait {
    /// It isn't over until something else is handed over.
    fn is_for_its_owner(&self) -> bool {
        matches!(
            self,
            Self::Locked
                | Self::UnknownLock
                | Self::LockedWithOthers { .. }
                | Self::MissingPart { .. }
        )
    }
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
    /// It's a zip that needs its password.
    Locked,
    /// It's one that nothing here opens, whatever its password is.
    UnknownLock,
    /// These zips of several things are locked, by where they are in them. Each
    /// has a password of its own, so its owner brings them in one by one.
    LockedWithOthers {
        at: Vec<usize>,
    },
    /// These can't be read, so nobody can tell whether they're locked.
    UnreadZips {
        names: Vec<String>,
    },
    MissingPart {
        names: Vec<String>,
    },
    SourceGone,
    /// What's there now isn't what was being listed.
    SourceChanged,
    PlaceGone,
    /// This many bytes have to be freed on it.
    PlaceFull {
        free_up: u64,
    },
    /// It takes things, and doesn't give them back.
    PlaceFailing,
    /// None of its files could be read.
    NothingSaved,
    /// Everything else is there. `Saving::left` says how many they are, and
    /// it's for the owner to say whether to go on without them.
    CouldNotRead,
    /// These didn't open when the bundle was listed, so nothing says what's in
    /// them. Trying again doesn't change that, and listing it again does.
    FoldersClosed,
    /// Something else went wrong, and this is its code.
    Failed {
        code: String,
    },
}

impl Rest {
    pub(crate) fn failed(error: &WorkError) -> Self {
        let code = error.to_string();
        Self::Waiting(Wait::Failed { code })
    }
}

/// What there was when something ended, to tell whether trying again can go
/// any differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Since {
    /// See [`Workspace::mounts`].
    pub mounts: u64,
    /// The bytes that were left for the workspace.
    pub room: i64,
}

/// How far a listed bundle is on its way to a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saving {
    pub place: String,
    /// It's being worked on right now. Never written down.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub now: bool,
    #[serde(flatten)]
    pub rest: Rest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Since>,
    pub done: Progress,
    /// What it waits for, when it couldn't be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Left>,
    /// The id of a list of those that the owner said to go on without. It
    /// counts until the run it was said for is over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreed: Option<String>,
}

/// The source's own files, and not what's packed inside them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub files: u64,
    pub bytes: u64,
    /// Files, links and folders that the owner went on without.
    pub not_saved: u64,
}

/// What a save ended for want of. [`Workspace::left`] names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Left {
    /// For [`Workspace::save_without`]. Another list has another one, and
    /// there's none when nothing would be left without these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Files, links and folders.
    pub count: u64,
    /// How many of them are there, and kept changing.
    #[serde(default)]
    pub changed: u64,
}

/// One of them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Named {
    /// As it's listed. Several of what was handed over can have the same one.
    pub path: String,
    /// The original name's bytes in hex, when they aren't UTF-8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_path: Option<String>,
    /// Where it is on this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub what: What,
    /// None when what it's in isn't there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<Problem>,
    pub(crate) key: Key,
}

/// `job.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Job {
    version: u32,
    pub(crate) name: String,
    pub(crate) added: String,
    pub(crate) source: Vec<StoredPath>,
    is_folder: bool,
    #[serde(default)]
    pub(crate) from: Looks,
    /// The folders in it that were a drive of their own.
    pub(crate) drives: Vec<StoredPath>,
    /// The journal was inside the source, and isn't in the list.
    pub(crate) left_out_journal: bool,
    /// The owner went ahead although these were missing.
    pub(crate) as_is: Vec<String>,
    pub(crate) rest: Rest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) since: Option<Since>,
    /// How long a finished list is.
    pub(crate) length: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saving: Option<Saving>,
    /// The bundle that this one is instead of. That one is cleared next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) replaces: Option<String>,
    /// The volume that each of `source` was on, as it calls itself.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) volumes: Vec<Option<String>>,
    /// Whether the password is to be saved with it. None when there was no need
    /// for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) saves_password: Option<bool>,
}

/// What's handed over, for [`Workspace::take_on`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handed {
    /// From [`new_id`].
    pub id: String,
    #[serde(with = "stored")]
    pub paths: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Without the parts that are missing.
    #[serde(default)]
    pub as_is: bool,
    /// A bundle that isn't saved yet, and that this one is instead of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// The volume that each of `paths` is on, as [`Disks::volume`] said when the
    /// owner saw it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub volumes: Vec<Option<String>>,
}

/// Paths in a record, as they are.
pub(crate) mod stored {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S: Serializer>(paths: &[PathBuf], to: S) -> Result<S::Ok, S::Error> {
        to.collect_seq(paths.iter().map(StoredPath::from))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<PathBuf>, D::Error> {
        let paths = Vec::<StoredPath>::deserialize(from)?;
        Ok(paths.iter().map(StoredPath::path).collect())
    }

    pub mod one {
        use super::*;

        pub fn serialize<S: Serializer>(path: &PathBuf, to: S) -> Result<S::Ok, S::Error> {
            StoredPath::from(path).serialize(to)
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<PathBuf, D::Error> {
            Ok(StoredPath::deserialize(from)?.path())
        }
    }
}

/// A path as it is. Not every one is text.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum StoredPath {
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
    pub(crate) fn path(&self) -> PathBuf {
        match self {
            Self::Text(text) => text.into(),
            Self::Raw(raw) => raw.into(),
        }
    }
}

impl Job {
    pub(crate) fn source(&self) -> Option<Source> {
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
    #[serde(default)]
    pub own: u64,
    /// Folders that didn't open, and aren't the system's.
    #[serde(default)]
    pub closed: u64,
    pub entries: u64,
    pub files: BTreeMap<Kind, u64>,
    pub problems: BTreeMap<Problem, u64>,
}

impl Counts {
    pub(crate) fn add(&mut self, entry: &Entry) {
        self.entries += 1;
        if entry.what == What::File {
            *self.files.entry(entry.kind).or_default() += 1;
            if entry.parent.is_none() {
                self.own += 1;
                self.bytes = self.bytes.saturating_add(entry.size.unwrap_or(0));
            }
        }
        if let Some(problem) = entry.problem {
            let is_closed = entry.what == What::Folder && problem != Problem::SystemsOwn;
            self.closed += u64::from(is_closed);
            // For its owner, a zip with a password is locked once, and not again
            // for each file in it.
            let is_in_one = entry.parent.is_some() && entry.format.is_none();
            if problem != Problem::Locked || !is_in_one {
                *self.problems.entry(problem).or_default() += 1;
            }
        }
    }
}

/// `mark.json`: how much of `entries.jsonl`, `insides` and `previews` counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Mark {
    version: u32,
    /// The length the entries had at this checkpoint.
    length: u64,
    insides: Lengths,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saving: Option<Saving>,
    pub from: Looks,
    /// What was handed over. Not for showing.
    #[serde(skip)]
    pub paths: Vec<PathBuf>,
    /// The volume that each of those was on.
    #[serde(skip)]
    pub volumes: Vec<Option<String>>,
    /// The one that this is instead of.
    #[serde(skip)]
    pub replaces: Option<String>,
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

/// A journal without a recovery key.
struct NoKey;

impl Recovery for NoKey {
    fn key(&self) -> io::Result<Option<String>> {
        Ok(None)
    }

    fn typed_at(&self) -> io::Result<Option<i64>> {
        Ok(None)
    }

    fn bind(&self) -> Result<String, NotBound> {
        Err(NotBound::NotConfirmed)
    }
}

pub struct Workspace<'a> {
    pub(crate) journal: PathBuf,
    pub(crate) folder: PathBuf,
    pub(crate) room: &'a dyn Room,
    /// Set this to stop, from any thread.
    pub(crate) stop: Arc<AtomicBool>,
    /// Set this to stop where nothing has to be done twice.
    pub(crate) soon: Arc<AtomicBool>,
    /// How many files are read at once.
    at_once: usize,
    pub(crate) every: Duration,
    pub(crate) disks: &'a dyn Disks,
    pub(crate) recovery: &'a dyn Recovery,
    pub(crate) sizes: Sizes,
    /// With the journal's own secrets, for [`Workspace::for_a_question`].
    pub(crate) tried: Option<Tries>,
}

impl<'a> Workspace<'a> {
    pub fn new(journal: &Path, room: &'a dyn Room, stop: Arc<AtomicBool>) -> Self {
        #[cfg(windows)]
        solstone_core_journal_io::windows_asks_nobody();
        Self {
            journal: journal.to_path_buf(),
            folder: journal.join(FOLDER),
            room,
            stop,
            soon: Arc::default(),
            at_once: 4,
            every: Duration::from_secs(5),
            disks: &ThisComputer,
            recovery: &NoKey,
            sizes: Sizes::default(),
            tried: None,
        }
    }

    /// What it needs to save anything.
    pub fn with_places(self, disks: &'a dyn Disks, recovery: &'a dyn Recovery) -> Self {
        Self {
            disks,
            recovery,
            ..self
        }
    }

    /// For something that somebody waits for. Each key is tried only once on each
    /// list, and what it opens is known until this is gone. That's why what goes
    /// on for longer doesn't use it.
    pub fn for_a_question(self) -> Self {
        Self {
            tried: Some(Tries::default()),
            ..self
        }
    }

    /// Set this to end as soon as nothing is lost by it, from any thread.
    pub fn ending_with(self, soon: Arc<AtomicBool>) -> Self {
        Self { soon, ..self }
    }

    /// Reads no more than this many files at the same time.
    pub fn reading_at_once(self, at_once: usize) -> Self {
        Self { at_once, ..self }
    }

    /// For tests: a piece of 256 MiB takes a while to fill.
    #[doc(hidden)]
    pub fn in_pieces_of(self, piece: u64, alone: u64, most: usize) -> Self {
        let sizes = Sizes { piece, alone, most };
        Self { sizes, ..self }
    }

    /// How often a list is made safe while it grows. At zero, whenever it can be.
    pub fn saving_every(self, every: Duration) -> Self {
        Self { every, ..self }
    }

    /// Takes a source on, and works on it as far as that goes.
    pub fn add(&self, paths: &[PathBuf], name: Option<String>, as_is: bool) -> Done<Bundle> {
        let intake = self.look_at(paths)?;
        let id = new_id()?;
        let lease = self.lease()?;
        let volumes = self.volumes_of(given(&intake.source));
        let job = self.write_job(&id, intake, volumes, name, as_is, None)?;
        if job.rest == Rest::Paused(Pause::Stopped) {
            self.work(&lease, &id, job)?;
        }
        drop(lease);
        self.show(&id)
    }

    /// Takes a source on, and leaves the work for [`Workspace::resume`]. When
    /// there's a bundle with that id, this was asked before, and nothing
    /// changes. What it replaces is still there after this, and nothing at all
    /// happens to that when the new one can't be taken on.
    pub fn take_on(&self, handed: Handed) -> Done<()> {
        let id = &handed.id;
        if !is_id(id) {
            return Err(WorkError::NoSuchBundle);
        }
        let is_there = || self.is_finished(id) || self.known(id).is_ok();
        if is_there() {
            return Ok(());
        }
        let intake = self.look_at(&handed.paths)?;
        let volumes = self.volumes_of(&handed.paths);
        let mut saw = volumes.iter().zip(&handed.volumes);
        if saw.any(|(now, saw)| saw.is_some() && saw != now) {
            return Err(WorkError::DriveChanged);
        }
        // What's written down is what was there just now.
        let volumes = match given(&intake.source) == handed.paths {
            true => volumes,
            false => self.volumes_of(given(&intake.source)),
        };
        let _lease = self.lease()?;
        if is_there() {
            return Ok(());
        }
        let replaces = handed.replaces;
        if replaces.as_ref().is_some_and(|old| self.is_finished(old)) {
            return Err(WorkError::AlreadySaved);
        }
        self.write_job(id, intake, volumes, handed.name, handed.as_is, replaces)?;
        Ok(())
    }

    /// An error when another volume is there than the owner saw.
    pub(crate) fn is_the_volume(&self, path: &Path, saw: &str) -> Done<()> {
        match self.disks.volume(path).as_deref() == Some(saw) {
            true => Ok(()),
            false => Err(WorkError::DriveChanged),
        }
    }

    /// The volume that each of these is on. Files that are side by side share
    /// one, and asking takes a moment.
    pub(crate) fn volumes_of(&self, paths: &[PathBuf]) -> Vec<Option<String>> {
        let mut known: BTreeMap<&Path, Option<String>> = BTreeMap::new();
        let mut all = Vec::new();
        for path in paths {
            let on = match path.is_file() {
                true => path.parent().unwrap_or(path),
                false => path,
            };
            let volume = known.entry(on).or_insert_with(|| self.disks.volume(on));
            all.push(volume.clone());
        }
        all
    }

    /// What isn't on the volume it was handed over on. Two cards from one
    /// camera can be mounted in the same place. One that never said what it is
    /// is taken for the same.
    pub(crate) fn on_another_volume(&self, job: &Job) -> Vec<PathBuf> {
        let all = job.source.iter().map(StoredPath::path).zip(&job.volumes);
        let (paths, were): (Vec<_>, Vec<_>) = all.filter(|(_, was)| was.is_some()).unzip();
        let mut now = self.volumes_of(&paths);
        let is_silent = |(path, now): (&PathBuf, &Option<String>)| now.is_none() && path.exists();
        if paths.iter().zip(&now).any(is_silent) {
            // One that was only just plugged in says it a moment later.
            self.disks.settle();
            now = self.volumes_of(&paths);
        }
        let all = paths.into_iter().zip(were.into_iter().zip(&now));
        let others = all.filter(|(_, (was, now))| *was != *now);
        others.map(|(path, _)| path).collect()
    }

    /// The owner says to try again, or to go on without what's in the list
    /// with this id. Nothing is done yet. It changes nothing when something
    /// else has to be handed over first, or when that's another list by now.
    pub fn go_on(&self, id: &str, without: Option<&str>) -> Done<()> {
        self.known(id)?;
        let _lease = self.lease()?;
        let mut job = self.job(id)?;
        match (&job.rest, &mut job.saving) {
            (Rest::Listed, Some(saving)) => {
                let list = saving.left.as_ref().and_then(|left| left.id.as_deref());
                if without.is_some() && without != list {
                    return Ok(());
                }
                saving.agreed = without.map(str::to_owned).or(saving.agreed.take());
                saving.rest = Rest::Paused(Pause::Stopped);
            }
            (Rest::Listed, _) => return Ok(()),
            (Rest::Waiting(wait), _) if wait.is_for_its_owner() => return Ok(()),
            _ => job.rest = Rest::Paused(Pause::Stopped),
        }
        self.write(id, "job.json", &job)
    }

    pub(crate) fn look_at(&self, paths: &[PathBuf]) -> Done<Intake> {
        look(paths, &self.journal).map_err(|refused| match refused {
            Refused::NotThere => WorkError::SourceNotThere,
            Refused::InsideJournal => WorkError::SourceInJournal,
        })
    }

    /// It isn't a bundle until its job is written down. What a crash leaves
    /// before that is cleared up like one that was being removed.
    fn write_job(
        &self,
        id: &str,
        intake: Intake,
        volumes: Vec<Option<String>>,
        name: Option<String>,
        as_is: bool,
        replaces: Option<String>,
    ) -> Done<Job> {
        let (paths, is_folder) = match &intake.source {
            Source::Folder(folder) => (std::slice::from_ref(folder), true),
            Source::Files(files) => (&files[..], false),
        };
        let name = name.unwrap_or_else(|| self.name_of(&paths[0]));
        let rest = if !as_is && !intake.missing.is_empty() {
            let names = intake.missing.clone();
            Rest::Waiting(Wait::MissingPart { names })
        } else {
            // Its owner is asked for passwords now, and not when its turn comes.
            // One that can't be read has until then.
            match intake.source.locked() {
                None | Some(Wait::UnreadZips { .. }) => Rest::Paused(Pause::Stopped),
                Some(wait) => Rest::Waiting(wait),
            }
        };
        let job = Job {
            version: VERSION,
            name,
            added: jiff::Timestamp::now().to_string(),
            source: paths.iter().map(StoredPath::from).collect(),
            is_folder,
            from: intake.looks(),
            drives: drives(&intake.source)
                .iter()
                .map(StoredPath::from)
                .collect(),
            left_out_journal: intake.leaves_out_journal,
            as_is: if as_is { intake.missing } else { Vec::new() },
            rest,
            since: None,
            length: 0,
            saving: None,
            replaces,
            volumes,
            saves_password: None,
        };
        let coming = format!("{REMOVING}{id}");
        create_private(&self.folder.join(&coming))?;
        self.write(&coming, "job.json", &job)?;
        fs::rename(self.folder.join(&coming), self.folder.join(id))?;
        disk::sync_folder(&self.folder)?;
        Ok(job)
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
            Rest::Waiting(ref wait) if wait.is_for_its_owner() => {}
            _ => self.work(&lease, id, job)?,
        }
        drop(lease);
        self.show(id)
    }

    /// Clears a bundle from the workspace, and its pieces from its place.
    pub fn stop(&self, id: &str) -> Done<()> {
        // What's wrong with a place's record is said before anything goes.
        self.places_on_record()?;
        self.clear(id)?;
        for place in self.places_on_record()? {
            if place.lost.is_none() && self.has_left(&place) {
                // Whatever can't be removed now is when the drive's next used.
                let _ = self.tidy_place(&place.id);
            }
        }
        Ok(())
    }

    /// Clears a bundle from the workspace. What its place has of it is only
    /// written down, for [`Workspace::tidy_place`].
    pub fn clear(&self, id: &str) -> Done<()> {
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
        if self.is_finished(id) {
            return Err(WorkError::AlreadySaved);
        }
        // What it was instead of would come back without it, so that goes first.
        let mut all = vec![id.to_owned()];
        while let Some(old) = self.job(&all[0]).ok().and_then(|job| job.replaces)
            && self.known(&old).is_ok()
            && !self.is_finished(&old)
            && !all.contains(&old)
        {
            all.insert(0, old);
        }
        for id in &all {
            // Its pieces are on record before anything goes that knows about
            // them.
            self.leaves_pieces(id)?;
            self.password_goes(id)?;
            let going = self.folder.join(format!("{REMOVING}{id}"));
            fs::rename(self.folder.join(id), &going)?;
            self.forget_parts(id)?;
            self.remove(&going)?;
        }
        Ok(())
    }

    /// Removes what's left on a place of bundles that are gone, and writes down
    /// there what the others are called by now.
    pub fn tidy_place(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        let is_for_names = !self.has_left(&place) && self.was_looked_at(id);
        let tidied = self.tidy(&mut place);
        if let Err(why) = &tidied
            && why.is_away()
        {
            // Nobody has to read a whole drive again because something got
            // another name while another drive had its spot.
            let is_another = matches!(why, WorkError::PlaceIsAnother) && !place.another;
            let why = match is_for_names && is_another {
                true => &WorkError::PlaceGone,
                false => why,
            };
            self.couldnt_use(id, why)?;
        }
        // Only now is what it said on record.
        if matches!(
            tidied,
            Ok(true) | Err(WorkError::NewerKey { .. } | WorkError::TakenOver)
        ) {
            self.note_look(id)?;
        }
        tidied.map(drop)
    }

    /// Whether there's anything on a place that can be removed.
    pub(crate) fn has_left(&self, place: &Place) -> bool {
        let is_unused =
            |(id, names): (&String, &Vec<String>)| !self.unused_of(id, names).is_empty();
        let mut erased = place.when_erased.keys().filter(|id| self.is_erased(id));
        place.to_remove.iter().any(is_unused)
            || erased.next().is_some()
            || !self.passwords_to_remove(place).is_empty()
    }

    /// Which of the pieces that are left of a bundle nothing needs any more. It
    /// can have begun anew since, and be on its way or saved, and then it has
    /// others now.
    pub(crate) fn unused_of(&self, id: &str, names: &[String]) -> Vec<String> {
        // One that may still be needed for all anybody knows stays.
        let used = self.used_by(id);
        let unused = used.map(|used| names.iter().filter(move |name| !used.contains(*name)));
        unused.into_iter().flatten().cloned().collect()
    }

    /// The pieces that a bundle needs. None when that can't be told.
    pub(crate) fn used_by(&self, id: &str) -> Option<HashSet<String>> {
        if self.is_nowhere(id) {
            return Some(HashSet::new());
        }
        if self.is_finished(id) {
            return self.pieces_on_record(id).ok();
        }
        let is_on_way = isnt_there(&self.journal.join("bundles").join(id));
        let on_way = self.folder.join(id);
        let is_on_way = is_on_way && is_folder(&on_way);
        is_on_way.then(|| saved::used(&on_way.join("pieces")).ok())?
    }

    /// Keeps what was found out about a bundle for as long as that's there. It
    /// has to be something that can be found out again. False when it isn't
    /// kept: the workspace is busy, or the bundle was saved in the meantime,
    /// so its list can be another one.
    pub fn keep_parts(&self, id: &str, was_saved: bool, parts: &impl Serialize) -> Done<bool> {
        let _lease = match self.lease() {
            Err(WorkError::Busy) => return Ok(false),
            lease => lease?,
        };
        if self.is_finished(id) != was_saved {
            return Ok(false);
        }
        if !was_saved {
            self.known(id)?;
        }
        create_private(&self.journal.join(PARTS))?;
        write_private_json(&self.parts_of(id), parts)?;
        Ok(true)
    }

    /// What was kept. None when there's nothing, or nothing that can be read.
    pub fn kept_parts<T: DeserializeOwned>(&self, id: &str) -> Done<Option<T>> {
        if !self.is_finished(id) {
            self.known(id)?;
        }
        let kept = fs::read(self.parts_of(id)).ok();
        Ok(kept.and_then(|kept| serde_json::from_slice(&kept).ok()))
    }

    /// Also right before the list isn't what it was any more.
    pub(crate) fn forget_parts(&self, id: &str) -> io::Result<()> {
        match fs::remove_file(self.parts_of(id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn parts_of(&self, id: &str) -> PathBuf {
        self.journal.join(PARTS).join(id).with_extension("json")
    }

    /// Writes down which pieces of a bundle are left, with the places that can
    /// have them.
    pub(crate) fn leaves_pieces(&self, id: &str) -> Done<()> {
        let names = saved::names(&self.folder.join(id).join("pieces"))?;
        if names.is_empty() {
            return Ok(());
        }
        let mut places = self.places_on_record()?;
        if let Some(saving) = self.job(id).ok().and_then(|job| job.saving) {
            places.retain(|place| place.id == saving.place);
        }
        for place in &mut places {
            if !self.is_finished(id) {
                // It can have been cut off right before the journal got it.
                place.holds.remove(id);
            }
            // Some can be left of an earlier try.
            let left = place.to_remove.entry(id.to_owned()).or_default();
            let all: BTreeSet<_> = left.drain(..).chain(names.iter().cloned()).collect();
            left.extend(all);
            self.save_place(place)?;
        }
        Ok(())
    }

    /// False when it has to be looked at again.
    pub(crate) fn tidy(&self, place: &mut Place) -> Done<bool> {
        let secret = self.secret()?;
        let mut drive = self.find(place, &secret)?;
        let is_sure =
            self.was_looked_at(&place.id) || self.looks_for_new(&drive, place, &secret)?;
        // Without its label, there's no asking whether it's still there.
        let set_up = drive.set_up(place, &self.journal, false);
        let set_up = set_up.map_err(Trouble::Drive);
        set_up.map_err(|trouble| drive.why(trouble))?;
        self.remove_left(&drive, place)?;
        self.keep_names(&drive, place, &secret);
        Ok(is_sure)
    }

    /// Whether a drive has a bundle that this copy of the journal knows nothing
    /// of, which then comes in. False when a list there couldn't be read.
    fn looks_for_new(&self, drive: &Drive<'_>, place: &mut Place, secret: &Secret) -> Done<bool> {
        let there = drive.lists_there(&place.lists).map_err(Trouble::Drive);
        let (lists, is_all) = there.map_err(|trouble| drive.why(trouble))?;
        let mut keys = Keys::default();
        for list in &lists {
            keys.extend(&list.open(secret).unwrap_or_default());
        }
        if place.coming.is_none() && self.is_one_new(&keys, place) {
            place.coming = Some(Coming::default());
            self.save_place(place)?;
        }
        Ok(is_all && lists.iter().all(|list| list.bytes.is_some()))
    }

    /// Writes down which pieces a saved bundle has, on every place there is. It's
    /// for right before the bundle goes into the journal's Trash, which marks it
    /// in `bundles/erased/` when it's gone for good. Until then nothing on a
    /// drive changes.
    pub fn note_pieces(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        if !self.is_finished(id) {
            return Err(WorkError::NoSuchBundle);
        }
        let places = self.places_on_record()?;
        // On one that's used, pieces that nobody knows would stay forever.
        let is_used = |place: &Place| place.lost.is_none() && place.holds.contains_key(id);
        let is_anywhere = places.iter().any(is_used);
        let (mut names, mut is_damaged) = (BTreeSet::new(), false);
        let batches = self.journal.join("bundles").join(id).join("batches");
        if isnt_there(&batches) {
            if is_anywhere {
                return Err(WorkError::Damaged);
            }
            is_damaged = true;
        }
        for name in list_of(Ok(batches.clone()))? {
            let number = name.to_str().and_then(|name| name.parse().ok());
            let Some(number) = number else { continue };
            if is_anywhere && isnt_there(&batches.join(&name).join("pieces")) {
                return Err(WorkError::Damaged);
            }
            match self.names_in(id, number) {
                Err(WorkError::Workspace(error)) if !is_anywhere && !is_for_now(&error) => {
                    is_damaged = true;
                }
                known => names.extend(known?),
            }
            match self.open_pieces(id, number) {
                Err(WorkError::Damaged) => is_damaged = true,
                whole => drop(whole?),
            }
        }
        if is_damaged && !names.is_empty() {
            // Whatever's in a line now, it isn't for removing another's piece.
            for place in &places {
                let others = place.when_erased.iter().filter(|(of, _)| *of != id);
                others.flat_map(|(_, of)| of).for_each(|name| {
                    names.remove(name);
                });
                for (other, numbers) in place.holds.iter().filter(|(of, _)| *of != id) {
                    for number in numbers.keys() {
                        for name in self.names_in(other, *number)? {
                            names.remove(&name);
                        }
                    }
                }
            }
        }
        for mut place in places {
            // What an earlier save left there goes with the rest.
            let left = place.to_remove.remove(id).unwrap_or_default();
            // An earlier try can have read more of it.
            let noted = place.when_erased.entry(id.to_owned()).or_default();
            let all = noted.drain(..).chain(left).chain(names.iter().cloned());
            let all: BTreeSet<_> = all.collect();
            noted.extend(all);
            self.save_place(&place)?;
        }
        Ok(())
    }

    /// Whether the journal's Trash said that it's gone for good, and it is.
    pub fn is_erased(&self, id: &str) -> bool {
        let mark = self.journal.join("bundles/erased").join(id);
        is_id(id)
            && fs::symlink_metadata(mark).is_ok_and(|mark| mark.is_file())
            && isnt_there(&self.journal.join("bundles").join(id))
    }

    /// That it was erased doesn't count any more.
    pub(crate) fn isnt_erased(&self, id: &str) -> io::Result<()> {
        let marks = self.journal.join("bundles/erased");
        match is_id(id) && disk::remove(&marks.join(id))? {
            true => disk::sync_folder(&marks),
            false => Ok(()),
        }
    }

    /// Whether neither the journal nor the workspace has it.
    pub(crate) fn is_nowhere(&self, id: &str) -> bool {
        is_id(id)
            && isnt_there(&self.journal.join("bundles").join(id))
            && isnt_there(&self.folder.join(id))
    }

    /// Whether the journal has it for good.
    pub fn is_finished(&self, id: &str) -> bool {
        is_id(id) && is_folder(&self.journal.join("bundles").join(id))
    }

    /// The ones in the workspace, without any that another one is instead of.
    pub fn list(&self) -> Done<Vec<Bundle>> {
        let mut bundles = self.all()?;
        let replaced = bundles.iter().filter_map(|bundle| bundle.replaces.clone());
        let replaced: HashSet<_> = replaced.collect();
        bundles.retain(|bundle| !replaced.contains(&bundle.id));
        Ok(bundles)
    }

    pub(crate) fn all(&self) -> Done<Vec<Bundle>> {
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

    /// Everything on record that says what's to be done. What can be imported
    /// and searched is for others to add.
    pub fn records(&self) -> Done<Records> {
        let bundles = self.all()?.into_iter().map(|bundle| OnWay {
            since: self.job(&bundle.id).ok().and_then(|job| job.since),
            id: bundle.id,
            rest: bundle.rest,
            saving: bundle.saving,
            replaces: bundle.replaces,
        });
        let places = match self.places_on_record() {
            // Nothing is done with any until that's mended.
            Err(WorkError::Damaged) => Vec::new(),
            places => places?,
        };
        let prints = self.prints()?;
        let places = places.iter();
        let places = places.map(|place| self.on_record(place, &prints));
        Ok(Records {
            is_typed_in: self.recovery.is_typed_in()?,
            bundles: bundles.collect(),
            places: places.collect(),
            outs: self.on_way_out()?,
            ..Records::default()
        })
    }

    /// Counts up whenever a volume is mounted that wasn't the last time
    /// somebody asked. No drive is asked for this.
    pub fn mounts(&self) -> Done<u64> {
        let path = self.folder.join("mounted.json");
        let was: Option<Mounted> = read_json(&path);
        let is_first = was.is_none();
        let was = match was {
            Some(was) => was,
            None => self.before_any_mount(),
        };
        let volumes = self.disks.volumes().into_iter();
        let volumes: BTreeSet<_> = volumes
            .map(|volume| volume.to_string_lossy().into_owned())
            .collect();
        if !is_first && volumes == was.volumes || !is_folder(&self.folder) {
            return Ok(was.count);
        }
        let is_new = !volumes.is_subset(&was.volumes);
        let count = was.count + u64::from(is_new);
        write_private_json(&path, &Mounted { count, volumes })?;
        Ok(count)
    }

    /// What's on record of a drive that was away can be from another copy of this
    /// journal, which counted by itself. So this one begins above all of that.
    fn before_any_mount(&self) -> Mounted {
        // Nothing is done with any while they can't be read.
        let places = self.places_on_record().unwrap_or_default();
        let away = places.iter().filter_map(|place| place.gone_at).max();
        Mounted {
            count: away.map_or(0, |at| at.saturating_add(1)),
            volumes: BTreeSet::new(),
        }
    }

    /// What there is now. None when that can't be told, and then whatever
    /// waits is for the owner to start again.
    pub(crate) fn since(&self) -> Option<Since> {
        let (mounts, room) = (self.mounts().ok()?, self.room.spare().ok()?);
        Some(Since { mounts, room })
    }

    pub fn facts(&self) -> Done<Facts> {
        let (mounts, room) = (self.mounts()?, self.room.spare()?);
        Ok(Facts {
            now: jiff::Timestamp::now(),
            since: Since { mounts, room },
        })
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
            saving: None,
            from: Looks::default(),
            paths: Vec::new(),
            volumes: Vec::new(),
            replaces: None,
        };
        match self.job(id) {
            Ok(job) => {
                bundle.from = job.from;
                bundle.volumes = job.volumes;
                bundle.paths = job.source.iter().map(StoredPath::path).collect();
                bundle.replaces = job.replaces;
                bundle.name = job.name;
                bundle.added = job.added;
                let is_open = |rest: &Rest| working && *rest == Rest::Paused(Pause::Stopped);
                bundle.reading = is_open(&job.rest);
                bundle.saving = job.saving.map(|saving| Saving {
                    now: is_open(&saving.rest),
                    ..saving
                });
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

    /// What the last save ended for want of, from the `after`th on.
    pub fn left(&self, id: &str, after: usize, limit: usize) -> Done<Vec<Named>> {
        self.known(id)?;
        let file = match File::open(self.folder.join(id).join(LEFT)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            file => file?,
        };
        let lines = BufReader::new(file).lines().skip(after).take(limit);
        lines
            .map(|line| Ok(serde_json::from_str(&line?).map_err(io::Error::from)?))
            .collect()
    }

    pub(crate) fn known(&self, id: &str) -> Done<()> {
        if is_id(id) && is_folder(&self.folder.join(id)) {
            Ok(())
        } else {
            Err(WorkError::NoSuchBundle)
        }
    }

    /// Through a link, this would write outside the journal.
    pub(crate) fn not_through_a_link(&self) -> Done<()> {
        for folder in [&self.journal.join("bundles"), &self.folder] {
            if fs::symlink_metadata(folder).is_ok_and(|metadata| !metadata.is_dir()) {
                return Err(io::Error::from(io::ErrorKind::NotADirectory).into());
            }
        }
        Ok(())
    }

    /// A drive hasn't answered for a while. It's said again every few seconds
    /// for as long as that's so.
    pub fn is_waiting_for_a_drive(&self) -> Done<()> {
        self.keep(QUIET, &jiff::Timestamp::now().to_string())
    }

    /// Whether somebody said that just now.
    pub fn waits_for_a_drive(&self) -> bool {
        let said: String = self.kept(QUIET).unwrap_or_default();
        let said: Option<jiff::Timestamp> = said.parse().ok();
        said.is_some_and(|said| jiff::Timestamp::now().duration_since(said).abs() < STILL_QUIET)
    }

    /// For whoever does the background work. None when somebody does already.
    pub fn only_one_works(&self) -> Done<Option<FileLease>> {
        self.not_through_a_link()?;
        create_private(&self.folder)?;
        let lease = acquire_file_lease(self.folder.join("worker"), LeaseOptions::default());
        lease.map_err(|error| io::Error::other(error.to_string()).into())
    }

    /// Whether somebody waits for whoever holds the lease to let go of it. They
    /// hold another one for that long, so it ends with them.
    pub fn is_wanted(&self) -> bool {
        let wanted = self.folder.join(WANTED);
        let options = LeaseOptions {
            attempts: 1,
            ..LeaseOptions::default()
        };
        wanted.exists() && matches!(acquire_file_lease(wanted, options), Ok(None))
    }

    /// Small things that are on nobody's record. Whoever changes one does the
    /// background work, or has the lease. Nothing waits for one that can't be
    /// read any more: the next one takes its place.
    pub fn kept<T: DeserializeOwned + Default>(&self, name: &str) -> Done<T> {
        match read_if_there(&self.folder.join(name)) {
            Err(error) if is_for_now(&error) => Err(error.into()),
            kept => Ok(kept.ok().flatten().unwrap_or_default()),
        }
    }

    /// The same for something that's nowhere else, before it's changed. One that
    /// only can't be read right now isn't written over.
    pub fn kept_to_change<T: DeserializeOwned + Default>(&self, name: &str) -> Done<T> {
        Ok(read_if_there(&self.folder.join(name))?.unwrap_or_default())
    }

    pub fn keep(&self, name: &str, value: &impl Serialize) -> Done<()> {
        write_private_json(&self.folder.join(name), value)
    }

    /// What the owner calls things. Only whoever asks the owner writes it, and
    /// only they know what's in it.
    pub fn owners_words<T: DeserializeOwned + Default>(&self) -> Done<T> {
        Ok(read_if_there(&self.journal.join(OWNERS_WORDS))?.unwrap_or_default())
    }

    pub fn keep_owners_words(&self, words: &impl Serialize) -> Done<()> {
        self.not_through_a_link()?;
        create_private(&self.journal.join("bundles"))?;
        write_private_json(&self.journal.join(OWNERS_WORDS), words)
    }

    /// Whether the journal has a recovery key that its owner said they have.
    pub fn has_a_key(&self) -> Done<bool> {
        Ok(self.recovery.is_confirmed()?)
    }

    /// One bundle at a time. Whoever gets the lease clears up what a crash
    /// left half removed.
    pub(crate) fn lease(&self) -> Done<FileLease> {
        self.not_through_a_link()?;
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
            // Or of one that the journal got since.
            if id.is_some_and(is_id) || name.to_str().is_some_and(|id| self.is_finished(id)) {
                self.remove(&entry.path())?;
            }
        }
        self.clear_taken()?;
        Ok(lease)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "system-internal: the workspace only holds what can be made again"
    )]
    pub(crate) fn remove(&self, path: &Path) -> Done<()> {
        let removed = remove_contained_tree(&self.journal, path);
        removed.map_err(|error| io::Error::other(error.to_string()).into())
    }

    pub(crate) fn works_on_nothing(&self) -> io::Result<()> {
        match fs::remove_file(self.folder.join(WORKING)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub(crate) fn working_on(&self) -> Option<String> {
        let lease = File::open(self.folder.join("lease")).ok()?;
        if probe_file_lease(&lease) != LeaseProbe::Active {
            return None;
        }
        fs::read_to_string(self.folder.join(WORKING)).ok()
    }

    pub(crate) fn write(&self, id: &str, name: &str, value: &impl Serialize) -> Done<()> {
        write_private_json(&self.folder.join(id).join(name), value)
    }

    pub(crate) fn job(&self, id: &str) -> Done<Job> {
        let job = read_json(&self.folder.join(id).join("job.json"));
        job.and_then(|job| self.as_it_is(id, job))
            .ok_or(WorkError::Damaged)
    }

    /// None when it's from another version.
    pub(crate) fn as_it_is(&self, id: &str, mut job: Job) -> Option<Job> {
        if job.version != VERSION {
            return None;
        }
        // Part of the list went missing since. It can be made again.
        if job.rest == Rest::Listed && !self.is_all_there(id, job.length) {
            job.rest = Rest::Paused(Pause::Stopped);
        }
        Some(job)
    }

    /// Whether a finished list still has its length, and a mark that says so.
    /// Something without a single file in it never gets one.
    fn is_all_there(&self, id: &str, length: u64) -> bool {
        let folder = self.folder.join(id);
        let entries = fs::metadata(folder.join("entries.jsonl"));
        let mark = self.mark(id);
        let marked = mark.map_or((0, Lengths::default()), |mark| (mark.length, mark.insides));
        marked == (length, Lengths::of(&folder))
            && entries.is_ok_and(|entries| entries.len() == length)
    }

    fn mark(&self, id: &str) -> Option<Mark> {
        let mark: Mark = read_json(&self.folder.join(id).join("mark.json"))?;
        (mark.version == VERSION).then_some(mark)
    }

    /// Lists as much as it can, and writes down how that ended.
    fn work(&self, _lease: &FileLease, id: &str, mut job: Job) -> Done<()> {
        // Whatever happens from here, this is how it's found if it's cut off.
        job.rest = Rest::Paused(Pause::Stopped);
        self.write(id, "job.json", &job)?;
        fs::write(self.folder.join(WORKING), id)?;
        let read = self.patiently(|| self.read(id, &job));
        job.rest = match &read {
            Ok(rest) => rest.clone(),
            Err(error) => Rest::failed(error),
        };
        job.since = self.since();
        job.length = self.mark(id).map_or(0, |mark| mark.length);
        self.write(id, "job.json", &job)?;
        self.works_on_nothing()?;
        read.map(drop)
    }

    /// On Windows, a virus scanner or a backup can hold a file for a moment just
    /// because it's new, and nothing else gets it then. Every run goes on from
    /// what's on record, so it's tried again a few times.
    fn patiently<T>(&self, run: impl Fn() -> Done<T>) -> Done<T> {
        let waits: &[u64] = if cfg!(windows) {
            &[200, 1000, 3000]
        } else {
            &[]
        };
        for wait in waits {
            match run() {
                Err(WorkError::Workspace(_)) if !self.stop.load(Ordering::Relaxed) => {
                    std::thread::sleep(Duration::from_millis(*wait));
                }
                done => return done,
            }
        }
        run()
    }

    fn read(&self, id: &str, job: &Job) -> Done<Rest> {
        let spare = self.room.spare()?;
        if spare < signed(ROOM_TO_START) {
            return Ok(no_room(spare, ROOM_TO_START));
        }
        let source = job.source().ok_or(WorkError::Damaged)?;
        let drives: Vec<_> = job.drives.iter().map(StoredPath::path).collect();
        let Ok(whereabouts) = Whereabouts::of(&source, &drives) else {
            return Ok(Rest::Waiting(Wait::SourceGone));
        };
        if !self.on_another_volume(job).is_empty() {
            return Ok(Rest::Waiting(Wait::SourceGone));
        }
        let password = match (self.password_of(id), job.saves_password) {
            (Ok(None), Some(_)) | (Err(WorkError::NeedsPassword), _) => {
                return Ok(Rest::Waiting(Wait::Locked));
            }
            (password, _) => password?,
        };
        if password.is_none()
            && self.mark(id).is_none()
            && let Some(wait) = source.locked()
        {
            let is_there = whereabouts.still_there();
            return Ok(Rest::Waiting(if is_there {
                wait
            } else {
                Wait::SourceGone
            }));
        }
        let folder = self.folder.join(id);
        let scratch = folder.join("scratch");
        if scratch.exists() {
            self.remove(&scratch)?;
        }
        create_private(&scratch)?;
        // The list needs some of the room too.
        let limits = Limits::with_scratch(spare.unsigned_abs() / 4 * 3);
        let (mut keeper, resume) = self.carry_on(id, &source, &limits)?;
        let options = Options {
            limits,
            scratch: scratch.clone(),
            skip: vec![self.journal.clone()],
            stop: Arc::clone(&self.stop),
            still_there: &|| whereabouts.still_there(),
            resume,
            password: password.as_ref(),
        };
        let listed = list(&source, options, &mut keeper);
        // An entry after the last checkpoint is listed again another time.
        let kept = keeper.settle(listed.is_ok());
        // Files that took so long that nothing waits for them any more are left
        // out by the next run.
        let (short, is_over) = (keeper.short, keeper.is_over || keeper.insides.are_stuck());
        drop(keeper);
        self.remove(&scratch)?;
        if (kept.is_err() || listed.is_err()) && (is_over || self.stop.load(Ordering::Relaxed)) {
            return Ok(Rest::Paused(Pause::Stopped));
        }
        let rest = match listed {
            Ok(_) => Rest::Listed,
            Err(ListError::Stopped) => Rest::Paused(Pause::Stopped),
            Err(ListError::SourceGone) => Rest::Waiting(Wait::SourceGone),
            Err(ListError::SourceChanged) => Rest::Waiting(Wait::SourceChanged),
            Err(ListError::Sink(_)) if short.is_some() => {
                no_room(short.unwrap_or(0), ROOM_TO_START)
            }
            Err(ListError::Sink(error)) => return Err(error.into()),
        };
        kept?;
        Ok(rest)
    }

    /// The list so far, cut back to its mark. When it doesn't add up, an
    /// empty one.
    fn carry_on(
        &self,
        id: &str,
        source: &Source,
        limits: &Limits,
    ) -> Done<(Keeper<'_>, Option<Resume>)> {
        let folder = self.folder.join(id);
        let path = folder.join("entries.jsonl");
        let so_far = self.mark(id).and_then(|mark| {
            let there = Lengths::of(&folder);
            let is_there = |at: fn(Lengths) -> u64| at(there) >= at(mark.insides);
            if !is_there(|at| at.insides) || !is_there(|at| at.previews) {
                return None;
            }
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
        let lengths = mark.as_ref().map(|mark| mark.insides).unwrap_or_default();
        let resume = mark.as_ref().zip(finished).map(|(mark, finished)| Resume {
            checkpoint: mark.checkpoint.clone(),
            finished,
        });
        let keeper = Keeper {
            workspace: self,
            id: id.to_owned(),
            entries: BufWriter::with_capacity(MIB as usize, entries),
            length,
            insides: insides::Writer::open(&folder, lengths, self.at_once, Arc::clone(&self.stop))?,
            in_secret: InSecret::of(source),
            counts: mark.map(|mark| mark.counts).unwrap_or_default(),
            saved_at: Instant::now(),
            saved_entries: 0,
            room_at: length + lengths.sum(),
            short: None,
            is_over: false,
        };
        Ok((keeper, resume))
    }
}

/// What's in a folder whose name says that it holds secrets, or in one below
/// that. The names in the list only begin with what was given.
enum InSecret {
    All(bool),
    /// The ones with these names.
    Only(HashSet<String>),
}

impl InSecret {
    fn of(source: &Source) -> Self {
        let says_it = |folder: &Path| {
            let mut names = folder.iter().map(|name| name.to_string_lossy());
            names.any(|name| crate::secret::is_full_of_them(&name))
        };
        let files = match source {
            Source::Folder(folder) => return Self::All(says_it(folder)),
            Source::Files(files) => files.iter(),
        };
        let files = files.filter(|file| file.parent().is_some_and(says_it));
        let names = files.filter_map(|file| file.file_name());
        Self::Only(names.map(|name| name.to_string_lossy().into()).collect())
    }

    fn has(&self, file: &Insides<'_>) -> bool {
        let outermost = file.around.first().copied();
        let path = outermost.unwrap_or(&file.entry.path);
        match self {
            Self::All(all) => *all,
            Self::Only(names) => names.contains(path.split('/').next().unwrap_or(path)),
        }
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
pub(crate) struct Lines {
    from: BufReader<File>,
    line: Vec<u8>,
    /// Where the last line began, and where the next one does.
    before: u64,
    at: u64,
    pub(crate) end: u64,
}

impl Lines {
    pub(crate) fn open(path: &Path, at: u64) -> io::Result<Self> {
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

    pub(crate) fn next(&mut self) -> io::Result<Option<Entry>> {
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
    /// What's found in the files, and the checkpoints that `mark.json` doesn't
    /// have yet.
    insides: insides::Writer<Mark>,
    in_secret: InSecret,
    counts: Counts,
    saved_at: Instant,
    saved_entries: u64,
    room_at: u64,
    /// There's no room for more, by this much.
    short: Option<i64>,
    /// It was asked to end soon, and did.
    is_over: bool,
}

/// `mounted.json`
#[derive(Debug, Default, Serialize, Deserialize)]
struct Mounted {
    count: u64,
    volumes: BTreeSet<String>,
}

impl Keeper<'_> {
    const EVERY_ENTRIES: u64 = 100_000;

    /// Entries first, and only then the mark that counts them.
    /// False when there's nothing new to save yet.
    fn save(&mut self) -> Done<bool> {
        let Some((insides, mark)) = self.insides.ready()? else {
            return Ok(false);
        };
        let mark = Mark { insides, ..mark };
        self.entries.flush()?;
        sync_file(self.entries.get_ref())?;
        self.workspace.write(&self.id, "mark.json", &mark)?;
        self.saved_at = Instant::now();
        self.saved_entries = mark.counts.entries;
        Ok(true)
    }

    /// How much of the workspace it takes.
    fn takes(&self) -> u64 {
        self.length + self.insides.lengths().sum()
    }

    fn check_room(&mut self) -> io::Result<()> {
        self.room_at = self.takes();
        let spare = self.workspace.room.spare()?;
        if spare < 0 {
            self.short = Some(spare);
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    }

    /// Waits for the readers when that's all that's left to do.
    fn settle(&mut self, is_listed: bool) -> Done<()> {
        let finished = match is_listed || self.is_over {
            true => self.insides.finish(),
            false => self.insides.catch_up(),
        };
        self.save()?;
        Ok(finished?)
    }
}

impl Sink for Keeper<'_> {
    fn entry(&mut self, entry: &Entry) -> io::Result<()> {
        let mut line = serde_json::to_vec(entry)?;
        line.push(b'\n');
        self.entries.write_all(&line)?;
        self.length += line.len() as u64;
        self.counts.add(entry);
        if self.takes() - self.room_at >= 64 * MIB {
            self.check_room()?;
        }
        Ok(())
    }

    fn wants(&self, path: &str) -> u64 {
        insides::wants(path)
    }

    fn file(&mut self, file: Insides<'_>) -> io::Result<()> {
        let in_secret = self.in_secret.has(&file);
        let mut task = insides::Task::new(file);
        task.in_secret |= in_secret;
        self.insides.add(task)
    }

    fn checkpoint(&mut self, checkpoint: &Checkpoint) -> io::Result<()> {
        self.insides.mark(Mark {
            version: VERSION,
            length: self.length,
            insides: Lengths::default(),
            counts: self.counts.clone(),
            checkpoint: checkpoint.clone(),
        });
        self.insides.catch_up()?;
        if self.workspace.soon.load(Ordering::Relaxed) {
            // With all that was handed to the readers, nothing is done twice.
            self.is_over = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.saved_at.elapsed() < self.workspace.every
            && self.counts.entries - self.saved_entries < Self::EVERY_ENTRIES
        {
            return Ok(());
        }
        let saved = self.save().map_err(|error| match error {
            WorkError::Workspace(error) => error,
            other => io::Error::other(other),
        })?;
        match saved {
            true => self.check_room(),
            false => Ok(()),
        }
    }
}

pub(crate) fn no_room(spare: i64, wanted: u64) -> Rest {
    // Some can have come free in the meantime. Nothing goes on for no reason.
    let free_up = signed(wanted).saturating_sub(spare).max(1).unsigned_abs();
    Rest::Paused(Pause::NoRoom { free_up })
}

pub(crate) fn signed(bytes: u64) -> i64 {
    i64::try_from(bytes).unwrap_or(i64::MAX)
}

pub(crate) fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// None when it isn't there or makes no sense. That it can't be read right now
/// says neither, and whoever writes it next would lose what's in it.
pub(crate) fn read_if_there<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether this is about the computer right now, and not about the file.
pub(crate) fn is_for_now(error: &io::Error) -> bool {
    // Too many files are open, here or everywhere. Both systems number them so.
    let too_many = cfg!(unix) && matches!(error.raw_os_error(), Some(23 | 24));
    let kinds = [io::ErrorKind::OutOfMemory, io::ErrorKind::Interrupted];
    too_many || kinds.contains(&error.kind())
}

#[cfg(feature = "full-tests")]
type Act = Option<Box<dyn Fn(&Path)>>;

#[cfg(feature = "full-tests")]
thread_local! {
    static AT_RECORD: std::cell::RefCell<Act> = const { std::cell::RefCell::new(None) };
}

/// For tests: what happens on this thread before and after each record is
/// written.
#[cfg(feature = "full-tests")]
#[doc(hidden)]
pub fn at_each_record(act: Act) {
    AT_RECORD.set(act);
}

#[cfg(feature = "full-tests")]
fn at_record(path: &Path) {
    AT_RECORD.with_borrow(|act| act.iter().for_each(|act| act(path)));
}

#[cfg(not(feature = "full-tests"))]
fn at_record(_: &Path) {}

pub(crate) fn write_private_json(path: &Path, value: &impl Serialize) -> Done<()> {
    let options = JsonWriteOptions {
        mode: Some(0o600),
        indent: None,
        sort_keys: false,
    };
    at_record(path);
    let written = write_json(path, value, options);
    at_record(path);
    written.map_err(|error| {
        let kind = match &error {
            AtomicWriteError::Io { source, .. } => source.kind(),
            #[cfg(windows)]
            AtomicWriteError::PublicationUncertain { source, .. } => source.kind(),
        };
        io::Error::new(kind, error.to_string()).into()
    })
}

/// The same for bytes.
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> Done<()> {
    at_record(path);
    let written = atomic_replace(path, bytes, AtomicWriteOptions { mode: Some(0o600) });
    at_record(path);
    written.map_err(|error| io::Error::other(error.to_string()).into())
}

/// For a bundle or a place. Nobody else has the same.
pub fn new_id() -> io::Result<String> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(hex(&id))
}

/// That it can't be read says nothing.
pub(crate) fn isnt_there(path: &Path) -> bool {
    let missing = |error: io::Error| error.kind() == io::ErrorKind::NotFound;
    fs::symlink_metadata(path).err().is_some_and(missing)
}

pub(crate) fn is_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}

pub(crate) fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A folder only the owner can look into.
pub(crate) fn create_private(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}
