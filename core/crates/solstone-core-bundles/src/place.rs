// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A place that keeps sealed bundles: one drive.
//!
//! What counts is the journal's own record. What a drive says about itself is
//! a hint, and everything on it can have been written by anyone.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_backup::{
    RecoveryKeyRefusal, bind_recovery_key_to_bundles, journal_recovery_key,
};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};

use crate::disk::{self, Disks, PastCache, Step};
use crate::keys::{self, Keys};
use crate::meter::{hex, sha256};
use crate::seal::{self, Key, Secret};
use crate::walk::open;
use crate::workspace::{
    Done, StoredPath, WorkError, Workspace, create_private, is_id, new_id, read_json,
    write_private_json,
};

pub(crate) const VERSION: u32 = 1;
pub(crate) const PLACES: &str = "bundles/places";
/// The same list of keys that every place has.
pub(crate) const OWN_KEYS: &str = "bundles/keys.age";
/// Our folder on a drive.
const FOLDER: &str = "solstone-archive";
const WHAT: &str = "solstone archive";
const README: &str = include_str!("README.txt");
/// The most lists of keys that are tried. Opening one takes a moment each.
const MOST_LISTS: usize = 8;
/// The most files that are looked at to find them.
const MOST_NAMES: usize = 1000;

/// What the journal's settings have to do with it.
pub trait Recovery {
    /// The journal's recovery key.
    fn key(&self) -> io::Result<Option<String>>;
    /// Writes down that bundles need this key from now on, and gives it. An
    /// error when it isn't confirmed, or is being changed.
    fn bind(&self) -> Result<String, NotBound>;
}

#[derive(Debug)]
pub enum NotBound {
    /// There's none, or the owner hasn't confirmed it.
    NotConfirmed,
    Changing,
    Failed(io::Error),
}

/// The journal's own settings.
pub struct JournalKey(pub PathBuf);

impl Recovery for JournalKey {
    fn key(&self) -> io::Result<Option<String>> {
        // Its own words can have the path.
        journal_recovery_key(&self.0).map_err(|_| io::ErrorKind::InvalidData.into())
    }

    fn bind(&self) -> Result<String, NotBound> {
        match bind_recovery_key_to_bundles(&self.0) {
            Ok(Ok(key)) => Ok(key),
            Ok(Err(RecoveryKeyRefusal::NotConfirmed)) => Err(NotBound::NotConfirmed),
            Ok(Err(RecoveryKeyRefusal::Changing)) => Err(NotBound::Changing),
            Err(_) => Err(NotBound::Failed(io::ErrorKind::InvalidData.into())),
        }
    }
}

/// What the owner says a drive is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveKind {
    External,
    Internal,
}

/// What stopped something that needs a drive.
#[derive(Debug)]
pub(crate) enum Trouble {
    /// The drive said no. Why isn't known until it's asked if it's there.
    Drive(io::Error),
    Work(WorkError),
}

impl<E: Into<WorkError>> From<E> for Trouble {
    fn from(error: E) -> Self {
        Self::Work(error.into())
    }
}

/// `bundles/places/<id>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Place {
    pub(crate) version: u32,
    pub(crate) id: String,
    pub(crate) kind: DriveKind,
    pub(crate) added: String,
    pub(crate) seen: String,
    /// Where it was then, and where that is from the top of the drive.
    pub(crate) folder: StoredPath,
    pub(crate) inside: StoredPath,
    /// Everything it needs was on it once.
    pub(crate) ready: bool,
    /// The lists of keys that are ours, also ones that never got there.
    pub(crate) lists: Vec<KeyList>,
    /// By bundle, then batch. One that isn't in the journal means nothing.
    pub(crate) holds: BTreeMap<String, BTreeMap<u32, Hold>>,
    /// By bundle, the names of pieces that are left of one that was stopped.
    pub(crate) to_remove: BTreeMap<String, Vec<String>>,
    /// The same for bundles that were removed from the journal. These go once
    /// its Trash has erased the bundle.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) when_erased: BTreeMap<String, Vec<String>>,
    /// How far a check got.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) check: Option<crate::check::Progress>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KeyList {
    pub(crate) name: String,
    pub(crate) sha256: String,
}

/// How a place has a batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Hold {
    /// Every piece was there, and whole, when it was last read.
    pub(crate) full: bool,
    pub(crate) checked: String,
    /// The ones that weren't.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) bad: Vec<String>,
}

/// `label.json` on the drive.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Label {
    what: String,
    version: u32,
    /// Made while the format could still change.
    trial: bool,
    id: String,
    /// When the recovery key last changed that opens this.
    key_since: String,
}

/// A place, for showing.
#[derive(Debug, Clone, Serialize)]
pub struct ShownPlace {
    pub id: String,
    pub kind: DriveKind,
    pub added: String,
    pub seen: String,
    /// It's plugged in right now.
    pub there: bool,
    /// How many bundles it holds in full, and how many it doesn't any more.
    pub holds: usize,
    pub lacks: usize,
    /// How many more it held that the journal doesn't have now. The Trash can
    /// have them, or something went wrong. Nothing on the drive changes.
    pub elsewhere: usize,
    /// What's on it of bundles that are gone, until it's used again.
    pub left: LeftThere,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LeftThere {
    pub bundles: usize,
    pub pieces: usize,
}

/// Our folder on a drive.
pub(crate) struct Drive<'a> {
    root: PathBuf,
    /// Getting something back is worth it from a copy too, on anything.
    plain: bool,
    /// What the label says, to tell whether the drive is still there.
    label: Vec<u8>,
    pub(crate) disks: &'a dyn Disks,
}

impl<'a> Drive<'a> {
    fn new(around: &Path, disks: &'a dyn Disks) -> Self {
        Self {
            root: around.join(FOLDER),
            plain: false,
            label: Vec::new(),
            disks,
        }
    }

    /// Only for reading, wherever it is. `folder` can be ours, or around it.
    pub(crate) fn to_read(folder: &Path, disks: &'a dyn Disks) -> Self {
        let mut drive = Self::new(folder, disks);
        if !drive.root.is_dir() {
            drive.root = folder.to_path_buf();
        }
        Self {
            plain: true,
            ..drive
        }
    }

    pub(crate) fn around(&self) -> &Path {
        self.root.parent().unwrap_or(&self.root)
    }

    /// Makes everything on it safe that isn't yet.
    fn flush(&self) -> io::Result<()> {
        disk::flush(self.around())
    }

    /// A folder of ours. Links on the way there aren't followed.
    pub(crate) fn folder(&self, inside: &[&str]) -> io::Result<PathBuf> {
        let mut folder = self.root.clone();
        for name in std::iter::once(None).chain(inside.iter().map(Some)) {
            folder.extend(name);
            if !fs::symlink_metadata(&folder)?.is_dir() {
                return Err(io::ErrorKind::NotADirectory.into());
            }
        }
        Ok(folder)
    }

    /// Only setting up makes our folder itself. Anything else can find that the
    /// drive is gone and what's there is the empty folder it was mounted on.
    fn make_folder(&self, inside: &[&str]) -> io::Result<PathBuf> {
        for end in inside.len().min(1)..=inside.len() {
            let folder = match end {
                0 => self.root.clone(),
                end => self.folder(&inside[..end - 1])?.join(inside[end - 1]),
            };
            match DirBuilder::new().create(&folder) {
                Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
                Err(_) => {}
                Ok(()) => {
                    disk::let_anyone_in(&folder);
                    folder.parent().map_or(Ok(()), disk::sync_folder)?;
                }
            }
        }
        self.folder(inside)
    }

    /// Everything but the keys. Whatever is there and as it should be stays.
    pub(crate) fn set_up(&mut self, place: &Place) -> io::Result<()> {
        let is_new = !place.ready && self.folder(&[]).is_err();
        let folder = match place.ready {
            // It was there when it was found. Made again, it would be on
            // whatever is there without the drive.
            true => self.folder(&[]).map_err(|_| io::ErrorKind::NotConnected)?,
            false => self.make_folder(&[])?,
        };
        let label = self.read_label().filter(|(_, label)| label.id == place.id);
        self.label = match label {
            Some((bytes, _)) => bytes,
            None => {
                let label = Label {
                    what: WHAT.to_owned(),
                    version: VERSION,
                    trial: true,
                    id: place.id.clone(),
                    key_since: jiff::Timestamp::now().to_string(),
                };
                let mut bytes = serde_json::to_vec_pretty(&label)?;
                bytes.push(b'\n');
                self.write(&folder.join("label.json"), &bytes)?;
                bytes
            }
        };
        // Whether this drive can be asked what it really has.
        let back = self.read(&folder.join("label.json"), 1 << 16);
        if back.as_ref().is_ok_and(|back| *back != self.label) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if let Err(error) = back {
            if is_new {
                disk::remove(&folder.join("label.json"))?;
                fs::remove_dir(&folder)?;
            }
            return Err(error);
        }
        // One that's there stays. Its steps are for what was saved then.
        let readme = folder.join("README.txt");
        let there = self.read(&readme, 1 << 20);
        if !there.is_ok_and(|text| text.starts_with(b"this folder is a solstone archive")) {
            self.write(&readme, README.as_bytes())?;
        }
        Ok(())
    }

    /// Why something didn't work, once the drive was asked.
    pub(crate) fn why(&self, trouble: Trouble) -> WorkError {
        let error = match trouble {
            Trouble::Work(error) => return error,
            Trouble::Drive(error) => error,
        };
        match error.kind() {
            // It says no to reading past the cache.
            io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported => WorkError::PlaceUnproven,
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => WorkError::PlaceFull,
            io::ErrorKind::NotConnected => WorkError::PlaceGone,
            _ if !self.still_there() => WorkError::PlaceGone,
            _ => WorkError::PlaceFailing,
        }
    }

    /// Every key on it that this secret opens. None when it opens no list.
    pub(crate) fn keys(&self, secret: &Secret) -> io::Result<Option<Keys>> {
        let mut keys = None;
        for opened in self
            .read_lists(&[])?
            .iter()
            .filter_map(|list| list.open(secret))
        {
            keys.get_or_insert_with(Keys::default).extend(&opened);
        }
        Ok(keys)
    }

    fn key_list(&self, name: &str) -> io::Result<PathBuf> {
        Ok(self.folder(&["keys"])?.join(name).with_extension("age"))
    }

    pub(crate) fn piece(&self, name: &str) -> io::Result<PathBuf> {
        let start = name.get(..2).filter(|_| is_id(name));
        let start = start.ok_or(io::ErrorKind::InvalidInput)?;
        let folder = self.folder(&["pieces", start])?;
        Ok(folder.join(name).with_extension("age"))
    }

    pub(crate) fn put_piece(&self, name: &str, contents: impl Read) -> io::Result<()> {
        let start = name.get(..2).ok_or(io::ErrorKind::InvalidInput)?;
        // Another drive can be in its place by now.
        if !self.still_there() {
            return Err(io::ErrorKind::NotFound.into());
        }
        self.make_folder(&["pieces", start])?;
        let path = self.piece(name)?;
        self.disks.step(Step::Write, &path)?;
        disk::write(&path, contents)?;
        self.flush()?;
        self.disks.step(Step::Written, &path)
    }

    /// Also what's there of one that never got all the way. It's fine when
    /// there's nothing, as long as that's what the drive says.
    pub(crate) fn remove_piece(&self, name: &str) -> io::Result<()> {
        let mut was_there = false;
        match self.piece(name) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            piece => {
                let piece = piece?;
                self.disks.step(Step::Remove, &piece)?;
                was_there |= disk::remove(&disk::coming(&piece))?;
                was_there |= disk::remove(&piece)?;
                piece.parent().map_or(Ok(()), disk::sync_folder)?;
            }
        }
        match was_there || self.still_there() {
            true => Ok(()),
            false => Err(io::ErrorKind::NotFound.into()),
        }
    }

    /// What's there of a piece that was being written once more.
    pub(crate) fn remove_half(&self, name: &str) -> io::Result<()> {
        let piece = self.piece(name)?;
        match (disk::remove(&disk::coming(&piece))?, piece.parent()) {
            (true, Some(folder)) => disk::sync_folder(folder),
            _ => Ok(()),
        }
    }

    /// All of a small file.
    fn read(&self, path: &Path, most: u64) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let (file, length): (Box<dyn Read>, _) = if self.plain {
            let (file, metadata) = open(path)?;
            (Box::new(file), metadata.len())
        } else {
            let file = PastCache::open(path)?;
            let length = file.len();
            (Box::new(file), length)
        };
        if length <= most {
            file.take(most + 1).read_to_end(&mut bytes)?;
        }
        match length > most || bytes.len() as u64 != length {
            true => Err(io::ErrorKind::InvalidData.into()),
            false => Ok(bytes),
        }
    }

    fn write(&self, path: &Path, contents: &[u8]) -> io::Result<()> {
        self.disks.step(Step::Write, path)?;
        disk::write(path, contents)?;
        self.disks.step(Step::Written, path)
    }

    /// Asks the drive, and not the computer, which remembers.
    pub(crate) fn still_there(&self) -> bool {
        if self.label.is_empty() {
            // It has none yet, so this is all there is to go by.
            return self.around().is_dir();
        }
        let Ok(folder) = self.folder(&[]) else {
            return false;
        };
        let label = self.read(&folder.join("label.json"), 1 << 16);
        // Some file systems keep a file as small as the label with its name,
        // and then it's remembered too. This one is too long for that.
        let readme = self.read(&folder.join("README.txt"), 1 << 20);
        let no_answer = readme.is_err_and(|error| {
            use io::ErrorKind::{InvalidData, NotFound};
            !matches!(error.kind(), InvalidData | NotFound)
        });
        label.is_ok_and(|label| label == self.label) && !no_answer
    }

    /// There's nothing in it but what setting it up starts with, so there's
    /// nothing to lose. The label there may be torn.
    fn is_blank(&self) -> bool {
        const FIRST: [&str; 4] = ["label.json", "label.part", "README.txt", "README.part"];
        let Ok(names) = list_of(self.folder(&[])) else {
            return false;
        };
        // A computer can leave files of its own, and those have a dot.
        let is_first = |name: &str| FIRST.contains(&name) || name.starts_with('.');
        self.read_label().is_none() && names.iter().all(|name| name.to_str().is_some_and(is_first))
    }

    /// Every piece there is, by name.
    pub(crate) fn pieces(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for start in list_of(self.folder(&["pieces"]))? {
            let folder = start.to_str().map(|start| self.folder(&["pieces", start]));
            let Some(Ok(folder)) = folder else { continue };
            for file in list_of(Ok(folder))? {
                let name = file.to_str().and_then(|file| file.strip_suffix(".age"));
                names.extend(name.filter(|name| is_id(name)).map(str::to_owned));
            }
        }
        names.sort_unstable();
        Ok(names)
    }

    fn read_label(&self) -> Option<(Vec<u8>, Label)> {
        let label = self.folder(&[]).ok()?.join("label.json");
        let bytes = self.read(&label, 1 << 16).ok()?;
        let label: Label = serde_json::from_slice(&bytes).ok()?;
        (label.what == WHAT && is_id(&label.id)).then_some((bytes, label))
    }

    /// The lists of keys that are there, with the ones in `first` before any
    /// others.
    fn read_lists(&self, first: &[KeyList]) -> io::Result<Vec<Found>> {
        let mut names: Vec<_> = list_of(self.folder(&["keys"]))?
            .iter()
            .filter_map(|file| file.to_str()?.strip_suffix(".age"))
            .filter(|name| is_id(name))
            .map(str::to_owned)
            .collect();
        let is_known = |name: &String| first.iter().any(|list| list.name == *name);
        names.sort_unstable();
        names.sort_by_key(|name| !is_known(name));
        names.truncate(MOST_NAMES);
        let folder = self.folder(&["keys"]);
        let lists = names.into_iter().filter_map(|name| {
            let path = folder.as_ref().ok()?.join(&name).with_extension("age");
            // Whatever else lies in there doesn't keep ours from being tried,
            // and isn't read.
            if !is_known(&name) {
                let mut start = [0; seal::LIST.len()];
                open(&path).ok()?.0.read_exact(&mut start).ok()?;
                if start != seal::LIST {
                    return None;
                }
            }
            let bytes = self.read(&path, keys::LONGEST).ok();
            Some(Found { name, bytes })
        });
        Ok(lists.take(MOST_LISTS).collect())
    }

    /// Whether any list on it was sealed with this secret, however damaged.
    /// None when there's no list at all.
    pub(crate) fn has_list_for(&self, secret: &Secret) -> io::Result<Option<bool>> {
        let lists = self.read_lists(&[])?;
        let fits = |found: &Found| found.bytes.as_ref().is_some_and(|bytes| secret.fits(bytes));
        Ok((!lists.is_empty()).then(|| lists.iter().any(fits)))
    }
}

/// A list of keys on the drive. No bytes when it can't be read.
struct Found {
    name: String,
    bytes: Option<Vec<u8>>,
}

impl Found {
    fn is(&self, list: &KeyList) -> bool {
        let same = |bytes: &Vec<u8>| hex(&sha256(bytes)) == list.sha256;
        self.name == list.name && self.bytes.as_ref().is_some_and(same)
    }

    fn open(&self, secret: &Secret) -> Option<Keys> {
        Keys::unlock(secret, self.bytes.as_deref()?)
    }
}

/// The names in a folder. None at all when it isn't there.
fn list_of(folder: io::Result<PathBuf>) -> io::Result<Vec<std::ffi::OsString>> {
    match folder.and_then(fs::read_dir) {
        Ok(names) => names.map(|entry| Ok(entry?.file_name())).collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Whose drive it is.
enum Whose<'a> {
    Ours(Drive<'a>),
    /// There's a drive, and it's another one, or it was wiped.
    Another,
    NotThere,
}

impl<'a> Workspace<'a> {
    /// Makes a folder on a drive a place for bundles, or finds it again.
    pub fn add_place(&self, folder: &Path, kind: DriveKind) -> Done<ShownPlace> {
        let folder = fs::canonicalize(folder).map_err(|_| WorkError::PlaceNotThere)?;
        if !folder.is_dir() {
            return Err(WorkError::PlaceNotThere);
        }
        let _lease = self.lease()?;
        self.on_its_own_disk(&folder)?;
        let key = self.recovery.key()?.ok_or(WorkError::KeyNotConfirmed)?;
        let secret = Secret::new(&key);
        self.own_keys(&secret)?;
        let mut drive = Drive::new(&folder, self.disks);
        let places = self.places_on_record()?;
        let known = places
            .iter()
            .find(|place| matches!(self.whose(place, &folder, &secret), Ok(Whose::Ours(_))));
        // One that was being set up when something went wrong.
        let known = known.or_else(|| {
            let mut unready = places.iter().filter(|place| !place.ready);
            unready.find(|place| place.folder.path() == folder && drive.is_blank())
        });
        let place = match known {
            Some(place) => Some(place.clone()),
            None if self.has_our_keys(&drive, &secret)? => None,
            // It isn't empty, and nothing on it is ours.
            None if !list_of(drive.folder(&[]))?.is_empty() => return Err(WorkError::PlaceNotOurs),
            None => None,
        };
        // Nothing was written until now, and this is the first.
        let bound = self.recovery.bind().map_err(|error| match error {
            NotBound::NotConfirmed => WorkError::KeyNotConfirmed,
            NotBound::Changing => WorkError::KeyChanging,
            NotBound::Failed(error) => error.into(),
        })?;
        if bound != key {
            return Err(WorkError::KeyChanging);
        }
        let now = jiff::Timestamp::now().to_string();
        let mut place = match place {
            Some(place) => Place { kind, ..place },
            None => {
                // The label can be a copy, so its id is only taken when no
                // other place has it.
                let label = drive.read_label().map(|(_, label)| label.id);
                let id = label.filter(|id| places.iter().all(|place| place.id != *id));
                Place {
                    version: VERSION,
                    id: id.map_or_else(new_id, Ok)?,
                    kind,
                    added: now.clone(),
                    seen: now,
                    folder: (&folder).into(),
                    inside: (&PathBuf::new()).into(),
                    ready: false,
                    lists: Vec::new(),
                    holds: BTreeMap::new(),
                    to_remove: BTreeMap::new(),
                    when_erased: BTreeMap::new(),
                    check: None,
                }
            }
        };
        place.folder = (&folder).into();
        place.inside = (&inside(&folder)).into();
        self.save_place(&place)?;
        let set_up = drive.set_up(&place).map_err(Trouble::Drive);
        let set_up = set_up.and_then(|()| self.keep_keys(&drive, &mut place, &secret, None));
        set_up.map_err(|trouble| drive.why(trouble))?;
        self.look_over(&drive, &mut place)?;
        place.ready = true;
        self.save_place(&place)?;
        // Whatever can't be removed now is when the drive's next used.
        let _ = self.remove_left(&drive, &mut place);
        Ok(self.shown(&place, true))
    }

    pub fn places(&self) -> Done<Vec<ShownPlace>> {
        let secret = self.recovery.key()?.as_deref().map(Secret::new);
        let places = self.places_on_record()?;
        let there = |place: &Place| {
            let secret = secret.as_ref();
            secret.is_some_and(|secret| self.find(&mut place.clone(), secret).is_ok())
        };
        Ok(places
            .iter()
            .map(|place| self.shown(place, there(place)))
            .collect())
    }

    /// The place with this id, as the journal has it.
    pub(crate) fn place(&self, id: &str) -> Done<Place> {
        let mut places = self.places_on_record()?.into_iter();
        places
            .find(|place| place.id == id)
            .ok_or(WorkError::NoSuchPlace)
    }

    pub(crate) fn places_on_record(&self) -> Done<Vec<Place>> {
        let folder = self.journal.join(PLACES);
        let mut places = Vec::new();
        for file in list_of(Ok(folder.clone()))? {
            let id = file.to_str().and_then(|file| file.strip_suffix(".json"));
            if id.is_some_and(is_id) {
                let place: Place = read_json(&folder.join(&file)).ok_or(WorkError::Damaged)?;
                if place.version != VERSION {
                    return Err(WorkError::Damaged);
                }
                places.push(place);
            }
        }
        places.sort_by(|a, b| (&a.added, &a.id).cmp(&(&b.added, &b.id)));
        Ok(places)
    }

    pub(crate) fn save_place(&self, place: &Place) -> Done<()> {
        let folder = self.journal.join(PLACES);
        create_private(&folder)?;
        write_private_json(&folder.join(&place.id).with_extension("json"), place)
    }

    /// Not on the journal's own disk, and not when that can't be told.
    fn on_its_own_disk(&self, folder: &Path) -> Done<()> {
        match self.disks.share(folder, &self.journal) {
            Some(false) => Ok(()),
            Some(true) => Err(WorkError::PlaceOnJournalDisk),
            None => Err(WorkError::PlaceDiskUnknown),
        }
    }

    /// Looks for a place's drive wherever it can be plugged in. What's found
    /// gets its label again if that's gone.
    pub(crate) fn find(&self, place: &mut Place, secret: &Secret) -> Done<Drive<'a>> {
        let (last, inside) = (place.folder.path(), place.inside.path());
        let mut folders = vec![last.clone()];
        let volumes = self.disks.volumes().into_iter();
        folders.extend(volumes.map(|top| top.join(&inside)).filter(|f| *f != last));
        let mut another = false;
        for folder in folders {
            match self.whose(place, &folder, secret)? {
                Whose::Ours(drive) => {
                    place.seen = jiff::Timestamp::now().to_string();
                    return Ok(drive);
                }
                Whose::Another => another |= folder == last,
                Whose::NotThere => {}
            }
        }
        Err(match another {
            true => WorkError::PlaceIsAnother,
            false => WorkError::PlaceGone,
        })
    }

    fn whose(&self, place: &Place, folder: &Path, secret: &Secret) -> Done<Whose<'a>> {
        // Without its drive, a folder like that can still be there.
        if !folder.is_dir() || self.disks.share(folder, &self.journal) != Some(false) {
            return Ok(Whose::NotThere);
        }
        let mut drive = Drive::new(folder, self.disks);
        let lists = drive.read_lists(&place.lists).unwrap_or_default();
        let label = drive.read_label();
        let labeled = label
            .as_ref()
            .is_some_and(|(_, label)| label.id == place.id);
        let recorded = |found: &Found| place.lists.iter().any(|list| found.name == list.name);
        // Nobody else can have made up a name of ours. Without any list, it's
        // the label's word, and nothing there can be lost.
        let ours = lists.iter().any(recorded)
            || labeled && (lists.is_empty() || lists.iter().any(|l| l.open(secret).is_some()));
        if !ours {
            return Ok(Whose::Another);
        }
        if let Some((bytes, _)) = label.filter(|_| labeled) {
            drive.label = bytes;
        }
        Ok(Whose::Ours(drive))
    }

    fn has_our_keys(&self, drive: &Drive<'_>, secret: &Secret) -> Done<bool> {
        let lists = drive.read_lists(&[])?;
        Ok(lists.iter().any(|found| found.open(secret).is_some()))
    }

    /// The keys the journal has. An error when they're for another recovery
    /// key, and then nothing is written anywhere.
    pub(crate) fn own_keys(&self, secret: &Secret) -> Done<Option<Keys>> {
        match fs::read(self.journal.join(OWN_KEYS)) {
            Ok(sealed) => {
                let keys = Keys::unlock(secret, &sealed);
                keys.map(Some).ok_or(WorkError::KeysNeedAnotherKey)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Whether there's a bundle that none of these keys is for.
    fn is_one_lost(&self, keys: &Keys) -> Done<bool> {
        let bundles = list_of(Ok(self.journal.join("bundles")))?;
        let mut ids = bundles.iter().filter_map(|name| name.to_str());
        // One in the Trash can come back.
        let places = self.places_on_record()?;
        let mut removed = places.iter().flat_map(|place| place.when_erased.keys());
        Ok(ids.any(|id| is_id(id) && !keys.has(id)) || removed.any(|id| !keys.has(id)))
    }

    /// Every key there is, on the drive and in the journal, with a new one for
    /// `bundle` if it has none yet. When this is done, both have all of them.
    pub(crate) fn keep_keys(
        &self,
        drive: &Drive<'_>,
        place: &mut Place,
        secret: &Secret,
        bundle: Option<&str>,
    ) -> Result<Keys, Trouble> {
        let in_journal = self.own_keys(secret)?;
        let there = drive.read_lists(&place.lists).map_err(Trouble::Drive)?;
        let opened: Vec<_> = there.iter().map(|found| found.open(secret)).collect();
        let mut keys = Keys::default();
        for some in in_journal.iter().chain(opened.iter().flatten()) {
            keys.extend(some);
        }
        if let Some(bundle) = bundle.filter(|bundle| !keys.has(bundle)) {
            keys.add(bundle, &Key::new().text());
        }
        // Whole, and still it doesn't open: it's for another recovery key.
        let recorded = |found: &Found| place.lists.iter().find(|list| list.name == found.name);
        let closed = there.iter().zip(&opened).any(|(found, opened)| {
            opened.is_none() && recorded(found).is_some_and(|list| found.is(list))
        });
        if closed {
            return Err(WorkError::KeysNeedAnotherKey.into());
        }
        // Two lists that hold every key are all it takes.
        let (mut lists, mut older, mut torn, mut whole) =
            (Vec::new(), Vec::new(), Vec::new(), None);
        for (found, opened) in there.iter().zip(&opened) {
            let bytes = found.bytes.as_ref();
            match (opened, bytes) {
                (Some(own), Some(bytes)) if own.holds(&keys) && lists.len() < 2 => {
                    let (name, sha256) = (found.name.clone(), hex(&sha256(bytes)));
                    lists.push(KeyList { name, sha256 });
                    whole = Some(bytes.clone());
                }
                (Some(_), _) => older.push(found.name.clone()),
                // One that nobody knows isn't ours, and one that can't be read
                // may have more than it seems.
                (None, Some(_)) if recorded(found).is_some() => torn.push(found.name.clone()),
                _ => {}
            }
        }
        // Damaged, and still all that's left of a key: somebody may get it out
        // by hand.
        if self.is_one_lost(&keys)? {
            torn.clear();
        }
        let remove = |names: &[String]| -> Result<(), Trouble> {
            for name in names {
                let path = drive.key_list(name).map_err(Trouble::Drive)?;
                let gone = self.disks.step(Step::Remove, &path);
                gone.and_then(|()| disk::remove(&path))
                    .map_err(Trouble::Drive)?;
            }
            Ok(())
        };
        // What's left of a try that went wrong goes first, or there'd be more
        // of them every time.
        remove(&torn)?;
        let new = lists.len();
        let sealed = match whole.filter(|_| new == 2) {
            Some(whole) => whole,
            None => keys.lock(secret).map_err(WorkError::from)?,
        };
        while lists.len() < 2 {
            let (name, sha256) = (new_id().map_err(WorkError::from)?, hex(&sha256(&sealed)));
            lists.push(KeyList { name, sha256 });
        }
        if new < 2 {
            // On record first. A torn list and a stranger's look the same.
            place.lists.extend(lists[new..].iter().cloned());
            self.save_place(place)?;
            drive.make_folder(&["keys"]).map_err(Trouble::Drive)?;
            for list in &lists[new..] {
                let path = drive.key_list(&list.name).map_err(Trouble::Drive)?;
                drive.write(&path, &sealed).map_err(Trouble::Drive)?;
            }
            drive.flush().map_err(Trouble::Drive)?;
            for list in &lists[new..] {
                let path = drive.key_list(&list.name).map_err(Trouble::Drive)?;
                let back = drive.read(&path, keys::LONGEST).map_err(Trouble::Drive)?;
                let whole = Keys::unlock(secret, &back).is_some_and(|back| back.holds(&keys));
                if back != sealed || !whole {
                    return Err(Trouble::Drive(io::ErrorKind::InvalidData.into()));
                }
            }
        }
        if !in_journal.is_some_and(|own| own.holds(&keys)) {
            let own = self.journal.join(OWN_KEYS);
            let step = self.disks.step(Step::OwnKeys, &own);
            step.map_err(WorkError::from)?;
            let options = AtomicWriteOptions { mode: Some(0o600) };
            let replaced = atomic_replace(&own, &sealed, options);
            replaced.map_err(|error| io::Error::other(error.to_string()))?;
        }
        remove(&older)?;
        if place.lists == lists {
            return Ok(keys);
        }
        place.lists = lists;
        self.save_place(place)?;
        Ok(keys)
    }

    fn shown(&self, place: &Place, there: bool) -> ShownPlace {
        let (mut holds, mut lacks, mut elsewhere) = (0, 0, 0);
        for (bundle, batches) in &place.holds {
            if self.is_finished(bundle) {
                match batches.values().all(|hold| hold.full) {
                    true => holds += 1,
                    false => lacks += 1,
                }
            } else if self.is_nowhere(bundle)
                && !self.is_erased(bundle)
                && !place.to_remove.contains_key(bundle)
            {
                elsewhere += 1;
            }
        }
        ShownPlace {
            id: place.id.clone(),
            kind: place.kind,
            added: place.added.clone(),
            seen: place.seen.clone(),
            there,
            holds,
            lacks,
            elsewhere,
            left: self.left_there(place),
        }
    }

    fn left_there(&self, place: &Place) -> LeftThere {
        let stopped = place.to_remove.iter();
        let stopped = stopped.filter(|(id, _)| self.is_nowhere(id));
        let erased = place.when_erased.iter();
        // The names are on record for every place, wherever the bundle was.
        let erased = erased.filter(|(id, _)| place.holds.contains_key(*id) && self.is_erased(id));
        let mut left = LeftThere::default();
        for (_, names) in stopped.chain(erased) {
            left.bundles += 1;
            left.pieces += names.len();
        }
        left
    }
}

/// Where a folder is from the top of its drive.
fn inside(folder: &Path) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let volume = |folder: &Path| fs::metadata(folder).map(|metadata| metadata.dev()).ok();
        let own = volume(folder);
        let top = folder.ancestors().take_while(|above| volume(above) == own);
        if let Some(Ok(inside)) = top.last().map(|top| folder.strip_prefix(top)) {
            return inside.to_path_buf();
        }
    }
    let _ = folder;
    PathBuf::new()
}
