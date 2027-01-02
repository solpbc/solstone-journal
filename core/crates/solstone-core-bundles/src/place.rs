// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A place that keeps sealed bundles: one drive.
//!
//! What counts is the journal's own record. What a drive says about itself is
//! a hint, and everything on it can have been written by anyone.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, DirBuilder};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_backup::{
    EarlierSecret, RecoveryKeyRefusal, bind_recovery_key_to_bundles, earlier_bundle_secrets,
    journal_recovery_key, recovery_key_is_confirmed, recovery_key_test,
};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};

use crate::by_hand::by_hand;
use crate::called;
use crate::check::is_an_answer;
use crate::disk::{self, Disks, PastCache, Step};
use crate::drives::keeps_what_it_says;
use crate::keys::{self, Keys};
use crate::known::{PlaceKey, Prints};
use crate::meter::{hex, sha256};
use crate::next::OnRecord;
use crate::password;
use crate::saved;
use crate::seal::{self, Secret};
use crate::walk::open;
use crate::workspace::{
    Done, Job, StoredPath, WorkError, Workspace, create_private, is_id, isnt_there, new_id,
    read_if_there, read_json, write_private_json,
};

pub(crate) const VERSION: u32 = 1;
pub(crate) const PLACES: &str = "bundles/places";
/// The same list of keys that every place has.
pub(crate) const OWN_KEYS: &str = "bundles/keys.age";
/// Our folder on a drive.
pub(crate) const FOLDER: &str = "solstone-archive";
const WHAT: &str = "solstone archive";
/// Where the passwords are that an owner wanted to have here.
const PASSWORDS: &str = "passwords";
/// What the bundles here are called by now.
const NAMES: &str = "names.age";
/// The most lists of keys that are tried. Opening one takes a moment each. Every
/// recovery key that can still be needed has two.
const MOST_LISTS: usize = 32;
/// The most files that are looked at to find them.
const MOST_NAMES: usize = 1000;

/// What the journal's settings have to do with it.
pub trait Recovery {
    /// The journal's recovery key.
    fn key(&self) -> io::Result<Option<String>>;
    /// What's left of the ones before it, in the order they were replaced in.
    fn earlier(&self) -> io::Result<Vec<EarlierSecret>> {
        Ok(Vec::new())
    }
    /// Whether the owner said that they have it.
    fn is_confirmed(&self) -> io::Result<bool> {
        Ok(self.key()?.is_some())
    }
    /// Whether they typed it in. Nothing on a drive is changed for it before
    /// that.
    fn is_typed_in(&self) -> io::Result<bool>;
    /// Writes down that bundles need this key from now on, and gives it. An
    /// error when it isn't confirmed.
    fn bind(&self) -> Result<String, NotBound>;
}

#[derive(Debug)]
pub enum NotBound {
    /// There's none, or the owner hasn't confirmed it.
    NotConfirmed,
    Failed(io::Error),
}

/// The journal's own settings.
pub struct JournalKey(pub PathBuf);

impl Recovery for JournalKey {
    fn key(&self) -> io::Result<Option<String>> {
        // Its own words can have the path.
        journal_recovery_key(&self.0).map_err(|_| io::ErrorKind::InvalidData.into())
    }

    fn earlier(&self) -> io::Result<Vec<EarlierSecret>> {
        earlier_bundle_secrets(&self.0).map_err(|_| io::ErrorKind::InvalidData.into())
    }

    fn is_confirmed(&self) -> io::Result<bool> {
        recovery_key_is_confirmed(&self.0).map_err(|_| io::ErrorKind::InvalidData.into())
    }

    fn is_typed_in(&self) -> io::Result<bool> {
        let test = recovery_key_test(&self.0).map_err(|_| io::ErrorKind::InvalidData)?;
        Ok(test.is_some())
    }

    fn bind(&self) -> Result<String, NotBound> {
        match bind_recovery_key_to_bundles(&self.0) {
            Ok(Ok(key)) => Ok(key),
            Ok(Err(RecoveryKeyRefusal::NotConfirmed)) => Err(NotBound::NotConfirmed),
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

/// Has the last [`Trying`].
const TRYING: &str = "trying.json";
/// The places that this copy of the journal looked at. No backup has it, so a
/// restored journal looks at each of its drives once. What its records say can
/// be older than the drive.
const LOOKED_AT: &str = "looked_at.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Trying {
    number: u64,
    #[serde(flatten)]
    tried: Tried,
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
    /// The print of the recovery key that opens everything there, passwords too.
    #[serde(default)]
    pub(crate) opens: String,
    /// The print of the one that was everybody's when there was last no list there
    /// that this doesn't know.
    #[serde(default)]
    pub(crate) read_with: String,
    /// What its label says since when that's its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) key_since: Option<String>,
    /// Since when there's a newer key there than this journal has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) newer: Option<String>,
    #[serde(
        default,
        rename = "not_renewed_for",
        skip_serializing_if = "Option::is_none"
    )]
    pub(crate) not_renewed: Option<NotRenewed>,
    /// By bundle, then batch. One that isn't in the journal means nothing.
    pub(crate) holds: BTreeMap<String, BTreeMap<u32, Hold>>,
    /// By bundle, the names of pieces that are left of one that was stopped.
    pub(crate) to_remove: BTreeMap<String, Vec<String>>,
    /// The same for bundles that were removed from the journal. These go once
    /// its Trash has erased the bundle.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) when_erased: BTreeMap<String, Vec<String>>,
    /// The bundles that have their password saved here, or may have, and whether
    /// it has to go.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) passwords: BTreeMap<String, bool>,
    /// What the journal called each bundle when it last wrote that down there, as
    /// a print.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) named: BTreeMap<String, String>,
    /// How far a check got.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) check: Option<crate::check::Progress>,
    #[serde(default)]
    pub(crate) checks: Checks,
    /// It couldn't be used when there had been this many [`Workspace::mounts`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) gone_at: Option<u64>,
    /// A drive was there then, and the archive wasn't on it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) another: bool,
    /// The owner turned it off. Nothing is done with it until it's added again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) off: bool,
    /// When that was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) off_at: Option<String>,
    /// When the owner said that the drive is lost or dead. It counts for nothing
    /// until it's added again. What was on it stays on record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) lost: Option<String>,
}

impl Place {
    /// Something was saved on it that's still there, as far as anybody knows.
    fn has_any(&self) -> bool {
        !self.holds.is_empty() || !self.when_erased.is_empty()
    }

    pub(crate) fn is_in_use(&self) -> bool {
        self.lost.is_none() && self.has_any()
    }

    /// What's sealed for it waits until the recovery key of now opens it.
    pub(crate) fn is_behind(&self, now: &str) -> bool {
        self.opens != now
    }

    /// The prints of earlier keys that still open something there.
    pub(crate) fn earlier<'a>(&'a self, now: &'a str) -> impl Iterator<Item = &'a KeyList> {
        self.lists.iter().filter(move |list| list.key != now)
    }

    /// Why an earlier key may still be needed there, when that was tried for the
    /// one of now.
    pub(crate) fn why_not_renewed(&self, now: &str) -> Option<&String> {
        let why = self.not_renewed.as_ref().filter(|why| why.key == now);
        why.map(|why| &why.code)
    }

    /// Why there's still something for an earlier key after all that can be done,
    /// or why nobody knows.
    fn why_not_over(&self, now: &str) -> Option<WorkError> {
        let is_unread = self.earlier(now).any(|list| list.unread);
        if is_unread || self.read_with != now {
            return Some(WorkError::PlaceFailing);
        }
        let is_hurt = self.earlier(now).any(|list| list.hurt);
        is_hurt.then_some(WorkError::Damaged)
    }
}

/// Why an earlier recovery key may still be needed, the last time a place was
/// moved on to this one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NotRenewed {
    /// The print of the one that was to open it. With the next one it's all new.
    key: String,
    code: String,
}

/// What's known about reading all of a place again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checks {
    /// It's to be done, or it was cut off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wanted: bool,
    /// When the last one got to the end of everything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whole: Option<String>,
    /// When one ended before that, and for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// What for. None when the owner stopped it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// What the last whole one found that isn't about one bundle's pieces.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_key: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_record: Vec<String>,
    #[serde(default)]
    pub unknown: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KeyList {
    pub(crate) name: String,
    pub(crate) sha256: String,
    /// The print of the secret that opens it.
    #[serde(default)]
    pub(crate) key: String,
    /// It doesn't open any more.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) hurt: bool,
    /// Nor does it go when it's its turn, because it may be all that's left of a
    /// key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) stays: bool,
    /// It couldn't be read the last time, so nobody knows what it has.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) unread: bool,
}

impl KeyList {
    fn new(name: &str, bytes: &[u8], key: &str) -> Self {
        Self {
            name: name.to_owned(),
            sha256: hex(&sha256(bytes)),
            key: key.to_owned(),
            hurt: false,
            stays: false,
            unread: false,
        }
    }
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
    /// The drive was lost and found again after that, or the archive wasn't on
    /// it, so it says nothing until it's read once more.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) stale: bool,
}

impl Hold {
    /// Nobody can tell what of it is there, until it's read once more. What was
    /// missing the last time says nothing about that.
    pub(crate) fn isnt_known(&mut self) {
        (self.full, self.bad, self.stale) = (false, Vec::new(), true);
    }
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

impl Label {
    fn bytes(&self) -> io::Result<Vec<u8>> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}

/// Whether one time is later than another. Not when one of them isn't one.
fn is_later(one: &str, other: &str) -> bool {
    let at = |time: &str| time.parse::<jiff::Timestamp>().ok();
    matches!((at(one), at(other)), (Some(one), Some(other)) if one > other)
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

/// How it went to write something to a drive and get it back. What hasn't come
/// yet is none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tried {
    pub wrote: Option<bool>,
    pub read_back: Option<bool>,
    pub matched: Option<bool>,
}

/// Our folder on a drive.
pub(crate) struct Drive<'a> {
    root: PathBuf,
    /// Getting something back is worth it from a copy too, on anything.
    plain: bool,
    /// What the label says, to tell whether the drive is still there.
    label: Vec<u8>,
    /// How trying it out went.
    tried: Tried,
    pub(crate) disks: &'a dyn Disks,
}

impl<'a> Drive<'a> {
    fn new(around: &Path, disks: &'a dyn Disks) -> Self {
        Self {
            root: around.join(FOLDER),
            plain: false,
            label: Vec::new(),
            tried: Tried::default(),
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
    pub(crate) fn flush(&self) -> io::Result<()> {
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
    pub(crate) fn set_up(&mut self, place: &Place, journal: &Path) -> io::Result<()> {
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
                let bytes = label.bytes()?;
                let wrote = self.write(&folder.join("label.json"), &bytes);
                self.tried.wrote = Some(wrote.is_ok());
                wrote?;
                bytes
            }
        };
        // Whether this drive can be asked what it really has.
        let back = self.read(&folder.join("label.json"), 1 << 16);
        self.tried = Tried {
            wrote: Some(true),
            read_back: Some(back.is_ok()),
            matched: back.as_ref().ok().map(|back| *back == self.label),
        };
        if back.as_ref().is_ok_and(|back| *back != self.label) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if let Err(error) = back {
            if is_new {
                disk::remove(&folder.join("label.json"))?;
                disk::remove_folder(&folder)?;
            }
            return Err(error);
        }
        // One that's there stays, whoever wrote it. Ours has the steps for what
        // was saved then. One that nobody can read is as good as none, and so is
        // one with nothing in it, which a power cut can leave.
        let readme = folder.join("README.txt");
        let is_missing = match self.read(&readme, 1 << 20) {
            Ok(text) => text.iter().all(|byte| *byte == 0),
            Err(error) => error.kind() != io::ErrorKind::InvalidData,
        };
        if is_missing {
            self.write(&readme, by_hand(journal).as_bytes())?;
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

    fn password_file(&self, bundle: &str) -> io::Result<PathBuf> {
        if !is_id(bundle) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let folder = self.folder(&[PASSWORDS])?;
        Ok(folder.join(bundle).with_extension("age"))
    }

    /// What's there of a bundle's password. None when there's nothing.
    pub(crate) fn password(&self, bundle: &str) -> io::Result<Option<Vec<u8>>> {
        let read = self
            .password_file(bundle)
            .and_then(|file| self.read(&file, password::LONGEST));
        match read {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            // It isn't whole, whatever it is.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(Some(Vec::new())),
            read => read.map(Some),
        }
    }

    /// The bundles that have one here.
    pub(crate) fn passwords(&self) -> io::Result<Vec<String>> {
        let files = list_of(self.folder(&[PASSWORDS]))?;
        let ids = files
            .iter()
            .filter_map(|file| file.to_str()?.strip_suffix(".age"));
        Ok(ids.filter(|id| is_id(id)).map(str::to_owned).collect())
    }

    pub(crate) fn put_password(&self, bundle: &str, sealed: &[u8]) -> io::Result<()> {
        // Another drive can be in its place by now.
        if !self.still_there() {
            return Err(io::ErrorKind::NotFound.into());
        }
        if self
            .password(bundle)
            .is_ok_and(|there| there.as_deref() == Some(sealed))
        {
            return Ok(());
        }
        self.make_folder(&[PASSWORDS])?;
        self.put(&self.password_file(bundle)?, sealed, password::LONGEST)
    }

    /// Writes a small file, and asks the drive whether it has it.
    fn put(&self, file: &Path, sealed: &[u8], most: u64) -> io::Result<()> {
        self.write(file, sealed)?;
        self.flush()?;
        if self.read(file, most)? != sealed {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // A file as small as this can be remembered with its name.
        self.is_it()
    }

    /// It's fine when there's nothing, as long as that's what the drive says.
    pub(crate) fn remove_password(&self, bundle: &str) -> io::Result<()> {
        let mut was_there = false;
        match self.password_file(bundle) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            file => {
                let file = file?;
                self.disks.step(Step::Remove, &file)?;
                was_there |= disk::remove(&disk::coming(&file))?;
                was_there |= disk::remove(&file)?;
                if let Some(folder) = file.parent() {
                    disk::sync_folder(folder)?;
                    remove_empty(folder)?;
                }
            }
        }
        match was_there || self.still_there() {
            true => Ok(()),
            false => Err(io::ErrorKind::NotFound.into()),
        }
    }

    /// What's there of the names, in whatever state. None when there's nothing.
    pub(crate) fn names(&self) -> io::Result<Option<Vec<u8>>> {
        let file = self.folder(&[])?.join(NAMES);
        match self.read(&file, called::LONGEST) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let is_half = fs::symlink_metadata(disk::coming(&file)).is_ok();
                Ok(is_half.then(Vec::new))
            }
            // It isn't whole, whatever it is.
            Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(Some(Vec::new())),
            read => read.map(Some),
        }
    }

    pub(crate) fn put_names(&self, sealed: &[u8]) -> io::Result<()> {
        // Another drive can be in its place by now.
        self.is_it()?;
        self.put(&self.folder(&[])?.join(NAMES), sealed, called::LONGEST)
    }

    pub(crate) fn remove_names(&self) -> io::Result<()> {
        // The other one has a file with this name too.
        self.is_it()?;
        let folder = self.folder(&[])?;
        let file = folder.join(NAMES);
        self.disks.step(Step::Remove, &file)?;
        disk::remove(&disk::coming(&file))?;
        disk::remove(&file)?;
        disk::sync_folder(&folder)?;
        self.flush()?;
        self.is_it()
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

    /// An error when it isn't there any more, or another one is.
    pub(crate) fn is_it(&self) -> io::Result<()> {
        match self.still_there() {
            true => Ok(()),
            false => Err(io::ErrorKind::NotFound.into()),
        }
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
        // When its key changed can be written there while somebody reads it.
        let id = |label: &[u8]| Some(serde_json::from_slice::<Label>(label).ok()?.id);
        let is_ours = |label: Vec<u8>| label == self.label || id(&label) == id(&self.label);
        label.is_ok_and(is_ours) && !no_answer
    }

    /// Since when its recovery key is what it is, going by its label. That's
    /// written there when it's from before `changed`.
    fn dated(&mut self, changed: Option<&str>) -> io::Result<Option<String>> {
        let Some((_, mut label)) = self.read_label() else {
            return Ok(None);
        };
        // Another one can be in its place by now, and its label stays as it is.
        self.is_it()?;
        if let Some(changed) = changed.filter(|changed| is_later(changed, &label.key_since)) {
            label.key_since = changed.to_owned();
            self.label = label.bytes()?;
            self.write(&self.folder(&[])?.join("label.json"), &self.label)?;
            self.flush()?;
        }
        Ok(Some(label.key_since))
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

    /// Removes everything that setting it up put there, and our folder with it.
    /// Whatever else is in it stays, and so does the folder then. Nothing goes
    /// while there's a piece, or a list with a key that isn't kept elsewhere.
    fn remove_ours(&self, secret: &Secret, is_kept: impl Fn(Keys) -> bool) -> io::Result<()> {
        let folder = self.folder(&[])?;
        let lists = self.read_lists(&[])?;
        let is_kept = |found: &Found| found.open(secret).is_some_and(&is_kept);
        let is_empty = self.pieces()?.is_empty() && self.passwords()?.is_empty();
        if !is_empty || !lists.iter().all(is_kept) {
            return Ok(());
        }
        self.is_it()?;
        // The label goes last. Without it nobody could tell whose the rest is.
        for list in lists {
            let list = self.folder(&["keys"])?.join(list.name);
            disk::remove(&list.with_extension("age"))?;
        }
        for name in list_of(self.folder(&["pieces"]))? {
            remove_empty(&folder.join("pieces").join(name))?;
        }
        for name in ["keys", "pieces", PASSWORDS] {
            remove_empty(&folder.join(name))?;
        }
        // There's nothing here any more that the names could be of.
        for name in [NAMES, "README.txt", "label.json"] {
            let file = folder.join(name);
            disk::remove(&disk::coming(&file))?;
            disk::remove(&file)?;
        }
        remove_empty(&folder)?;
        disk::sync_folder(self.around())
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
        Ok(self.lists_there(first)?.0)
    }

    /// The same, and whether nothing there can be another one that can't be read.
    fn lists_there(&self, first: &[KeyList]) -> io::Result<(Vec<Found>, bool)> {
        let mut all_known = true;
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
                let read = open(&path).and_then(|mut file| file.0.read_exact(&mut start));
                if let Err(error) = read {
                    // Something that short isn't one.
                    all_known &= error.kind() == io::ErrorKind::UnexpectedEof;
                    return None;
                }
                if start != seal::LIST {
                    return None;
                }
            }
            let bytes = self.read(&path, keys::LONGEST).ok();
            all_known &= bytes.is_some() || is_known(&name);
            Some(Found { name, bytes })
        });
        let lists = lists.take(MOST_LISTS.max(first.len() + 2)).collect();
        Ok((lists, all_known))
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
        Some(self.opened(secret)?.0)
    }

    /// The same, and the print of what opened it.
    fn opened(&self, secret: &Secret) -> Option<(Keys, String)> {
        Keys::opened(secret, self.bytes.as_deref()?)
    }
}

/// The journal's own list of keys.
enum Own {
    /// With the print of what opens it.
    Open(Keys, String),
    /// Damaged, or for another recovery key.
    Closed,
    Missing,
}

/// A folder with something in it stays.
fn remove_empty(folder: &Path) -> io::Result<()> {
    use io::ErrorKind::{DirectoryNotEmpty, NotADirectory, NotFound};
    match disk::patiently(|| fs::remove_dir(folder)) {
        Err(error) if !matches!(error.kind(), DirectoryNotEmpty | NotADirectory | NotFound) => {
            Err(error)
        }
        _ => Ok(()),
    }
}

/// The names in a folder. None at all when it isn't there.
pub(crate) fn list_of(folder: io::Result<PathBuf>) -> io::Result<Vec<std::ffi::OsString>> {
    match folder.and_then(fs::read_dir) {
        Ok(names) => names.map(|entry| Ok(entry?.file_name())).collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Whose drive it is.
pub(crate) enum Whose<'a> {
    Ours(Drive<'a>),
    /// There's a drive, and it's another one, or it was wiped.
    Another,
    /// It's ours, and a newer journal changed its recovery key since this.
    Newer(String),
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
        let secret = self.secret()?;
        let mut drive = Drive::new(&folder, self.disks);
        self.opens_something(&drive, &secret)?;
        let places = self.places_on_record()?;
        self.has_no_newer_key(&places, &folder, &secret)?;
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
            NotBound::Failed(error) => error.into(),
        })?;
        if !secret.is_of(&bound) {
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
                    opens: String::new(),
                    read_with: String::new(),
                    key_since: None,
                    newer: None,
                    not_renewed: None,
                    holds: BTreeMap::new(),
                    to_remove: BTreeMap::new(),
                    when_erased: BTreeMap::new(),
                    passwords: BTreeMap::new(),
                    named: BTreeMap::new(),
                    check: None,
                    checks: Checks::default(),
                    gone_at: None,
                    another: false,
                    off: false,
                    off_at: None,
                    lost: None,
                }
            }
        };
        place.folder = (&folder).into();
        place.inside = (&self.inside(&folder)).into();
        (place.gone_at, place.newer) = (None, None);
        (place.off, place.off_at) = (false, None);
        self.save_place(&place)?;
        let set_up = drive.set_up(&place, &self.journal).map_err(Trouble::Drive);
        let mut trying: Trying = self.kept(TRYING)?;
        trying.tried = drive.tried;
        self.keep(TRYING, &trying)?;
        let set_up = set_up.and_then(|()| self.keep_keys(&mut drive, &mut place, &secret, None));
        set_up.map_err(|trouble| drive.why(trouble))?;
        self.look_over(&drive, &mut place)?;
        if place.lost.take().is_some() {
            self.nobody_knows(&mut place)?;
            place.checks.wanted = true;
        }
        place.ready = true;
        self.save_place(&place)?;
        // Without that, it's only looked at once more.
        let _ = self.note_look(&place.id);
        // Whatever can't be removed now is when the drive's next used.
        let _ = self.remove_left(&drive, &mut place);
        Ok(self.shown(&place, true))
    }

    /// It was lost and found again, or its archive wasn't on it. Everything there
    /// has to be read before it counts, and so has what a save had put there.
    fn nobody_knows(&self, place: &mut Place) -> Done<()> {
        for (id, _) in self.saves_to(&place.id)? {
            let log = self.folder.join(id).join("pieces");
            if log.exists() {
                saved::Log::open(log)?.add(&saved::Line::Found)?;
            }
        }
        for hold in place.holds.values_mut().flat_map(BTreeMap::values_mut) {
            hold.isnt_known();
        }
        // Neither does what was read or found before say anything.
        place.check = None;
        place.checks.whole = None;
        place.checks.no_key.clear();
        place.checks.no_record.clear();
        place.checks.unknown = 0;
        Ok(())
    }

    pub fn places(&self) -> Done<Vec<ShownPlace>> {
        let secret = self.secret_if_any()?;
        let places = self.places_on_record()?;
        let there = |place: &Place| {
            let secret = secret.as_ref().filter(|_| place.lost.is_none());
            secret.is_some_and(|secret| self.find(&mut place.clone(), secret).is_ok())
        };
        Ok(places
            .iter()
            .map(|place| self.shown(place, there(place)))
            .collect())
    }

    /// Makes a drive the only place there is, or goes on with it. One that has
    /// nothing saved on it gives way, and so does one that's lost. What a save
    /// had put there so far goes, and that save begins again. `saw` is the volume's name for itself from when
    /// the owner picked it, and `number` is for [`Workspace::tried`].
    pub fn choose_place(
        &self,
        folder: &Path,
        kind: DriveKind,
        saw: Option<&str>,
        number: u64,
    ) -> Done<ShownPlace> {
        let tried = Tried::default();
        self.keep(TRYING, &Trying { number, tried })?;
        let folder = fs::canonicalize(folder).map_err(|_| WorkError::PlaceNotThere)?;
        if let Some(saw) = saw {
            self.is_the_volume(&folder, saw)?;
        }
        let mut used = self.places_on_record()?;
        used.retain(Place::is_in_use);
        if !used.is_empty() {
            let secret = self.secret()?;
            self.has_no_newer_key(&used, &folder, &secret)?;
            let is_it = |place| matches!(self.whose(place, &folder, &secret), Ok(Whose::Ours(_)));
            if !used.iter().any(is_it) {
                return Err(WorkError::PlaceInUse);
            }
        }
        let chosen = self.add_place(&folder, kind)?;
        for place in self.places_on_record()? {
            if place.id != chosen.id && !place.is_in_use() {
                self.give_up_place(place)?;
            }
        }
        Ok(chosen)
    }

    /// How trying out the drive went in the try with this number, so far.
    pub fn tried(&self, number: u64) -> Tried {
        let trying: Trying = self.kept(TRYING).unwrap_or_default();
        match trying.number == number {
            true => trying.tried,
            false => Tried::default(),
        }
    }

    /// The saves that go to a place. One whose record is damaged can only be
    /// stopped. That one can't be read right now is an error.
    fn saves_to(&self, place: &str) -> Done<Vec<(String, Job)>> {
        let mut saves = Vec::new();
        for bundle in self.all()? {
            let record = self.folder.join(&bundle.id).join("job.json");
            let job = read_if_there(&record)?.and_then(|job| self.as_it_is(&bundle.id, job));
            let Some(job) = job else { continue };
            let to = job.saving.as_ref().map(|saving| saving.place.as_str());
            if to == Some(place) {
                saves.push((bundle.id, job));
            }
        }
        Ok(saves)
    }

    /// Has a save begin again from nothing. What it put on its place so far is
    /// on record as something to remove there. Cut off in between, it's still a
    /// save to that place, and this is done again.
    pub(crate) fn begins_anew(&self, id: &str, job: &mut Job) -> Done<()> {
        self.leaves_pieces(id)?;
        self.password_goes(id)?;
        disk::remove(&self.folder.join(id).join("pieces"))?;
        job.saving = None;
        self.write(id, "job.json", job)
    }

    /// Forgets a place with nothing saved on it. When its drive is there, our
    /// folder on it goes too. One that's lost is left as it is, and it's only
    /// forgotten when nothing of ours was on it.
    fn give_up_place(&self, mut place: Place) -> Done<()> {
        let _lease = self.lease()?;
        for (id, mut job) in self.saves_to(&place.id)? {
            self.begins_anew(&id, &mut job)?;
        }
        place = self.place(&place.id)?;
        if place.lost.is_none() {
            // It's a favor to the owner. The place goes either way.
            let _ = self.clear_drive(&mut place);
        } else if place.has_any() || !place.to_remove.is_empty() || !place.passwords.is_empty() {
            return Ok(());
        }
        let record = self.journal.join(PLACES).join(&place.id);
        disk::remove(&record.with_extension("json"))?;
        Ok(disk::sync_folder(&self.journal.join(PLACES))?)
    }

    fn clear_drive(&self, place: &mut Place) -> Done<()> {
        let secret = self.secret()?;
        let own = self.own_keys(&secret)?.unwrap_or_default();
        let drive = self.find(place, &secret)?;
        // Nothing was ever saved here, so all of these are from saves that go
        // somewhere else now.
        for name in place.to_remove.values().flatten() {
            drive.remove_piece(name)?;
        }
        place.to_remove.clear();
        self.tidy(place)?;
        let drive = self.find(place, &secret)?;
        // The key of something that was erased everywhere opens nothing, and the
        // journal may have left it out by now.
        let is_kept =
            |mut keys: Keys| self.leave_out_erased(&mut keys, place).is_ok() && own.holds(&keys);
        Ok(drive.remove_ours(&secret, is_kept)?)
    }

    /// From now on nothing is done with any place. What's on the drives stays,
    /// and [`Workspace::add_place`] goes on with one.
    pub fn turn_off(&self) -> Done<()> {
        let _lease = self.lease()?;
        // The same for all of them, because it's one step.
        let now = jiff::Timestamp::now().to_string();
        for mut place in self.places_on_record()? {
            if !place.off {
                place.off_at = Some(now.clone());
            }
            place.off = true;
            self.save_place(&place)?;
        }
        Ok(())
    }

    /// Its drive is lost or dead. That only changes what's on record, and the
    /// drive isn't touched.
    pub fn lose_place(&self, id: &str, at: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.place(id)?;
        place.lost.get_or_insert_with(|| at.to_owned());
        place.check = None;
        place.checks.wanted = false;
        self.save_place(&place)
    }

    /// As far as it says what's to be done.
    pub(crate) fn on_record(&self, place: &Place, prints: &Prints) -> OnRecord {
        let now = prints.now.as_deref();
        let is_lost = place.lost.is_some();
        // One that's lost isn't used either, and neither is one that never got
        // as far as taking anything.
        let off = place.off || is_lost || !place.ready;
        let there = || place.holds.iter().filter(|(id, _)| self.is_finished(id));
        OnRecord {
            id: place.id.clone(),
            off,
            turned_off: place.off,
            is_lost,
            has_left: !off && (self.has_left(place) || !self.was_looked_at(&place.id)),
            has_new_names: !off && self.has_new_names(place),
            holds_any: there().next().is_some(),
            holds_stale: there().any(|(_, of)| of.values().any(|hold| hold.stale)),
            added: place.added.clone(),
            checks: place.checks.clone(),
            gone_at: place.gone_at,
            is_behind: now.is_some_and(|now| place.is_behind(now)),
            needs_earlier: PlaceKey::of(place, prints, None).is_some(),
        }
    }

    pub(crate) fn was_looked_at(&self, id: &str) -> bool {
        let all: BTreeSet<String> = self.kept(LOOKED_AT).unwrap_or_default();
        all.contains(id)
    }

    /// It was there, whatever it had to say.
    pub(crate) fn note_look(&self, id: &str) -> Done<()> {
        let mut all: BTreeSet<String> = self.kept(LOOKED_AT).unwrap_or_default();
        match all.insert(id.to_owned()) {
            true => self.keep(LOOKED_AT, &all),
            false => Ok(()),
        }
    }

    /// Its owner did something about why it couldn't be moved on to the recovery
    /// key of now. A disk that's built in is never plugged in again.
    pub fn try_place_again(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        match place.not_renewed.take() {
            Some(_) => self.save_place(&place),
            None => Ok(()),
        }
    }

    /// Moves a place on to the recovery key of now.
    pub fn renew_place(&self, id: &str) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        // The one it was when this began, or the next one would wait for it.
        let now = self.prints()?.now;
        let renewed = self.renew(&mut place);
        match &renewed {
            Ok(()) => {}
            Err(why) if why.is_away() => self.couldnt_use(id, why)?,
            Err(why) => self.wasnt_renewed(id, now, why.to_string())?,
        }
        renewed
    }

    pub(crate) fn wasnt_renewed(&self, id: &str, now: Option<String>, code: String) -> Done<()> {
        let mut place = self.place(id)?;
        place.not_renewed = now.map(|key| NotRenewed { key, code });
        self.save_place(&place)
    }

    fn renew(&self, place: &mut Place) -> Done<()> {
        let secret = self.secret()?;
        let mut drive = self.find(place, &secret)?;
        self.opens_something(&drive, &secret)?;
        self.made_ready(&mut drive, place, &secret, None)?;
        self.keep_names(&drive, place, &secret);
        Ok(())
    }

    /// Writes down that it couldn't be used.
    pub(crate) fn couldnt_use(&self, id: &str, why: &WorkError) -> Done<()> {
        let mut place = self.place(id)?;
        place.gone_at = Some(self.mounts()?);
        // What's in the same spot says nothing of a drive that this copy of the
        // journal never saw there. After a restore that can be another computer.
        place.another = matches!(why, WorkError::PlaceIsAnother) && self.was_looked_at(id);
        match why {
            WorkError::NewerKey { since } => place.newer = Some(since.clone()),
            // That's as true as before when the drive isn't there.
            WorkError::PlaceGone => {}
            _ => place.newer = None,
        }
        if place.another {
            self.nobody_knows(&mut place)?;
        }
        self.save_place(&place)
    }

    /// The same for whoever only wanted to read something there, without the
    /// lease.
    pub(crate) fn couldnt_read(&self, place: &Place, why: &WorkError) -> Done<()> {
        let is_known = place.another || place.newer.is_some();
        let is_known = is_known && place.gone_at == Some(self.mounts()?);
        let is_news = why.is_away() && !matches!(why, WorkError::PlaceGone);
        if is_known || place.lost.is_some() || !is_news {
            return Ok(());
        }
        match self.lease() {
            Ok(_lease) => self.couldnt_use(&place.id, why),
            // Somebody works there, and the next one who looks says it.
            Err(WorkError::Busy) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// The place with this id, as the journal has it.
    pub(crate) fn place(&self, id: &str) -> Done<Place> {
        let mut places = self.places_on_record()?.into_iter();
        places
            .find(|place| place.id == id)
            .ok_or(WorkError::NoSuchPlace)
    }

    /// The same, for doing something with its drive.
    pub(crate) fn used_place(&self, id: &str) -> Done<Place> {
        let place = self.place(id)?;
        match place.lost {
            Some(_) => Err(WorkError::PlaceLost),
            None => Ok(place),
        }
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

    /// Where a folder is from the top of its drive.
    fn inside(&self, folder: &Path) -> PathBuf {
        let mounts = self.disks.mounts();
        let top = nearest(&mounts, folder).and_then(|top| folder.strip_prefix(top).ok());
        top.map_or_else(|| inside(folder), Path::to_path_buf)
    }

    /// Not on the journal's own disk, and not when that can't be told.
    fn on_its_own_disk(&self, folder: &Path) -> Done<()> {
        match self.disks.share(folder, &self.journal) {
            Some(true) => Err(WorkError::PlaceOnJournalDisk),
            Some(false) if keeps_what_it_says(folder) => Ok(()),
            _ => Err(WorkError::PlaceDiskUnknown),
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
                    (place.gone_at, place.newer) = (None, None);
                    return Ok(drive);
                }
                Whose::Another => another |= folder == last,
                Whose::Newer(since) => return Err(WorkError::NewerKey { since }),
                Whose::NotThere => {}
            }
        }
        Err(match another {
            true => WorkError::PlaceIsAnother,
            false => WorkError::PlaceGone,
        })
    }

    pub(crate) fn whose(&self, place: &Place, folder: &Path, secret: &Secret) -> Done<Whose<'a>> {
        // Without its drive, a folder like that can still be there.
        if !folder.is_dir() || self.disks.share(folder, &self.journal) != Some(false) {
            return Ok(Whose::NotThere);
        }
        let mut drive = Drive::new(folder, self.disks);
        let lists = drive.read_lists(&place.lists);
        let is_read = lists.as_ref().err().is_none_or(is_an_answer);
        let lists = lists.unwrap_or_default();
        let label = drive.read_label();
        let labeled = label
            .as_ref()
            .is_some_and(|(_, label)| label.id == place.id);
        let recorded = |found: &Found| place.lists.iter().any(|list| found.name == list.name);
        if let Some((_, label)) = label.as_ref().filter(|_| labeled) {
            // The label alone could have been written by anyone, and so could a
            // list that doesn't open.
            let known = place.key_since.as_deref();
            let is_later = known.is_some_and(|known| is_later(&label.key_since, known));
            let mut unknown = lists.iter().filter(|list| !recorded(list));
            // Without its record of the drive, a journal can still know the
            // change. Then a list that doesn't open is a damaged one.
            if is_later
                && unknown.any(|list| list.open(secret).is_none())
                && !self.changes()?.contains(&label.key_since)
            {
                return Ok(Whose::Newer(label.key_since.clone()));
            }
        }
        // Nobody else can have made up a name of ours. Without any list that can
        // be read, it's the label's word, and nothing there can be lost.
        let ours = lists.iter().any(recorded)
            || labeled
                && (lists.iter().all(|list| list.bytes.is_none())
                    || lists.iter().any(|list| list.open(secret).is_some()));
        if !ours {
            // A drive that can't be read says nothing about what's on it.
            return Ok(match is_read {
                true => Whose::Another,
                false => Whose::NotThere,
            });
        }
        if let Some((bytes, _)) = label.filter(|_| labeled) {
            drive.label = bytes;
        }
        Ok(Whose::Ours(drive))
    }

    /// An error when one of these is there, with a newer recovery key than ours.
    pub(crate) fn has_no_newer_key(
        &self,
        places: &[Place],
        folder: &Path,
        secret: &Secret,
    ) -> Done<()> {
        for place in places {
            if let Ok(Whose::Newer(since)) = self.whose(place, folder, secret) {
                return Err(WorkError::NewerKey { since });
            }
        }
        Ok(())
    }

    /// Whether a place could begin in this folder, or one of ours go on there.
    pub(crate) fn is_free(&self, folder: &Path, secret: &Secret) -> Done<bool> {
        let drive = Drive::new(folder, self.disks);
        let is_empty = list_of(drive.folder(&[]))?.is_empty() || drive.is_blank();
        Ok(is_empty || self.has_our_keys(&drive, secret)?)
    }

    /// Whether a list there opens. An error when there are others for a newer
    /// recovery key.
    fn has_our_keys(&self, drive: &Drive<'_>, secret: &Secret) -> Done<bool> {
        let lists = drive.read_lists(&[])?;
        let (open, closed): (Vec<_>, Vec<_>) =
            lists.iter().partition(|list| list.open(secret).is_some());
        // Each key has two that are the same. So two that don't open and are
        // the same aren't damaged.
        let mut closed = closed.iter().filter_map(|list| list.bytes.as_ref());
        let mut seen = BTreeSet::new();
        if !open.is_empty()
            && !closed.all(|list| seen.insert(list))
            && let Some((_, Label { key_since, .. })) = drive.read_label()
            && !self.changes()?.contains(&key_since)
        {
            return Err(WorkError::NewerKey { since: key_since });
        }
        Ok(!open.is_empty())
    }

    /// What opens everything that the journal has the keys of.
    pub(crate) fn secret(&self) -> Done<Secret> {
        self.secret_if_any()?.ok_or(WorkError::KeyNotConfirmed)
    }

    pub(crate) fn secret_if_any(&self) -> Done<Option<Secret>> {
        // In this order, or one that's replaced in between would be in neither.
        let key = self.recovery.key()?;
        let earlier = self.recovery.earlier()?;
        Ok(key.map(|key| Secret::new(&key).after(earlier)))
    }

    /// The keys the journal has. An error when they're for another recovery
    /// key, and then nothing is written anywhere.
    pub(crate) fn own_keys(&self, secret: &Secret) -> Done<Option<Keys>> {
        match self.own(secret)? {
            Own::Open(keys, _) => Ok(Some(keys)),
            Own::Missing => Ok(None),
            Own::Closed => Err(WorkError::KeysNeedAnotherKey),
        }
    }

    fn own(&self, secret: &Secret) -> Done<Own> {
        match fs::read(self.journal.join(OWN_KEYS)) {
            Ok(sealed) => {
                let opened = Keys::opened(secret, &sealed);
                Ok(opened.map_or(Own::Closed, |(keys, print)| Own::Open(keys, print)))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Own::Missing),
            Err(error) => Err(error.into()),
        }
    }

    /// An error when the journal's list doesn't open and the drive has none
    /// either that could take its place. Then nothing is written anywhere.
    pub(crate) fn opens_something(&self, drive: &Drive<'_>, secret: &Secret) -> Done<()> {
        match self.own_keys(secret) {
            Err(WorkError::KeysNeedAnotherKey) if self.has_our_keys(drive, secret)? => Ok(()),
            own => own.map(drop),
        }
    }

    /// Whether there's a bundle that none of these keys is for.
    fn is_one_lost(&self, keys: &Keys) -> Done<bool> {
        let is_lost = |id: &str| is_id(id) && !keys.has(id);
        let bundles = list_of(Ok(self.journal.join("bundles")))?;
        if bundles.iter().filter_map(|id| id.to_str()).any(is_lost) {
            return Ok(true);
        }
        // What's still being saved has pieces there too.
        for id in list_of(Ok(self.folder.clone()))? {
            if let Some(id) = id.to_str().filter(|id| is_lost(id)) {
                let pieces = self.folder.join(id).join("pieces");
                if !crate::saved::names(&pieces)?.is_empty() {
                    return Ok(true);
                }
            }
        }
        // Half a backup can have lost a bundle, and one in the Trash can come
        // back.
        let places = self.places_on_record()?;
        let mut there = places
            .iter()
            .flat_map(|place| place.holds.keys().chain(place.when_erased.keys()));
        Ok(there.any(|id| is_lost(id)))
    }

    /// Every key there is, on the drive and in the journal, with one for
    /// `bundle` that it can be sealed with. When this is done, both have all of
    /// them, and only the recovery key of now opens them. That waits until the
    /// owner has typed it in: until then, a drive that an earlier one opens stays
    /// as it is, and nothing new is sealed for it.
    pub(crate) fn keep_keys(
        &self,
        drive: &mut Drive<'_>,
        place: &mut Place,
        secret: &Secret,
        bundle: Option<&str>,
    ) -> Result<Keys, Trouble> {
        // In this order, or it could be about another one.
        let is_typed_in = self.recovery.is_typed_in()?;
        self.is_still_the_key(secret)?;
        let now = secret.print();
        let own = self.own(secret)?;
        let (there, all_known) = drive.lists_there(&place.lists).map_err(Trouble::Drive)?;
        let opened: Vec<_> = there.iter().map(|found| found.opened(secret)).collect();
        let recorded = |found: &Found| place.lists.iter().find(|list| list.name == found.name);
        // Whole, and still it doesn't open: it's for another recovery key.
        let is_closed = there.iter().zip(&opened).any(|(found, opened)| {
            opened.is_none() && recorded(found).is_some_and(|list| found.is(list))
        });
        let is_any_open = opened.iter().any(Option::is_some);
        if is_closed || matches!(own, Own::Closed) && !is_any_open {
            return Err(WorkError::KeysNeedAnotherKey.into());
        }
        let mut keys = Keys::default();
        if let Own::Open(own, _) = &own {
            keys.extend(own);
        }
        for (some, _) in opened.iter().flatten() {
            keys.extend(some);
        }
        // Each is on record with what opens it, before there are any others.
        let prints = self.prints()?;
        let (mut known, mut opens) = (place.lists.clone(), place.opens.clone());
        let mut is_one_back = false;
        for (found, opened) in there.iter().zip(&opened) {
            if let (Some((_, print)), Some(bytes)) = (opened, &found.bytes) {
                // A bundle had no key without it, and now all of it reads again.
                is_one_back |= recorded(found).is_some_and(|list| list.stays);
                known.retain(|list| list.name != found.name);
                known.push(KeyList::new(&found.name, bytes, print));
                // It's a copy from before, or it lost what was written last. The
                // passwords there can be for that one too.
                if prints.is_before(print, &opens) {
                    opens.clone_from(print);
                }
            }
        }
        let read_with = match all_known {
            true => now.clone(),
            false => place.read_with.clone(),
        };
        if known != place.lists || read_with != place.read_with || opens != place.opens {
            place.checks.wanted |= is_one_back;
            (place.lists, place.read_with, place.opens) = (known, read_with, opens);
            self.save_place(place)?;
        }
        let was_behind = place.is_behind(&now);
        if was_behind && place.earlier(&now).next().is_some() && !is_typed_in {
            if bundle.is_some() {
                return Err(WorkError::NewKey.into());
            }
            self.keep_own(&own, &keys, secret, None)?;
            return Ok(keys);
        }
        self.leave_out_erased(&mut keys, place)?;
        // Before one that lost its key gets another, and on record before that's
        // anywhere. After that, nobody could tell.
        self.marks_hurt(place, &there, &keys)?;
        if let Some(bundle) = bundle.filter(|bundle| keys.to_seal(bundle, secret).is_none()) {
            keys.make(bundle, secret);
        }
        // Two lists that hold every key are all it takes. Right after a change,
        // the ones that are gone for good are in neither.
        let is_right = |own: &Keys| own.holds(&keys) && (!was_behind || keys.holds(own));
        let goes = |list: &&KeyList| list.key == now || is_typed_in;
        let recorded = |found: &Found| place.lists.iter().find(|list| list.name == found.name);
        let (mut lists, mut older, mut torn, mut whole) =
            (Vec::new(), Vec::new(), Vec::new(), None);
        for (found, opened) in there.iter().zip(&opened) {
            match (opened, &found.bytes) {
                (Some((own, print)), Some(bytes))
                    if *print == now && is_right(own) && lists.len() < 2 =>
                {
                    lists.push(KeyList::new(&found.name, bytes, print));
                    whole = Some(bytes.clone());
                }
                // One that nobody knows isn't ours, and one that can't be read
                // may have more than it seems.
                (_, None) => {}
                (opened, Some(_)) => match recorded(found).filter(goes) {
                    None => {}
                    // Its bundle can have another key by now, and that's only for
                    // what came later.
                    Some(list) if opened.is_none() && list.stays => {}
                    Some(list) if opened.is_none() && list.key == now => {
                        torn.push(found.name.clone());
                    }
                    Some(_) => older.push(found.name.clone()),
                },
            }
        }
        // What's left of a try that went wrong goes first, or there'd be more
        // of them every time.
        self.remove_lists(drive, &torn)?;
        let new = lists.len();
        let sealed = match whole.filter(|_| new == 2) {
            Some(whole) => whole,
            None => keys.lock(secret).map_err(WorkError::from)?,
        };
        // A try that never got as far as the drive left names that are still free.
        let is_there = |name: &String| there.iter().any(|found| found.name == *name);
        let free = place.lists.iter().map(|list| &list.name);
        let mut free = free
            .filter(|name| !is_there(name))
            .cloned()
            .collect::<Vec<_>>();
        while lists.len() < 2 {
            let name = free.pop().map_or_else(new_id, Ok);
            lists.push(KeyList::new(&name.map_err(WorkError::from)?, &sealed, &now));
        }
        if new < 2 {
            // On record first. A torn list and a stranger's look the same.
            let is_new = |list: &KeyList| lists[new..].iter().any(|new| new.name == list.name);
            place.lists.retain(|list| !is_new(list));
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
                let whole = Keys::opened(secret, &back)
                    .is_some_and(|(back, print)| print == now && back.holds(&keys));
                if back != sealed || !whole {
                    return Err(Trouble::Drive(io::ErrorKind::InvalidData.into()));
                }
            }
        }
        self.keep_own(&own, &keys, secret, Some((&sealed, was_behind)))?;
        if was_behind {
            // There's one file for each, so the key before doesn't open them any
            // longer. It still opens every bundle.
            self.renew_passwords(drive, place, secret)?;
            let named = self.renew_names(drive, place, secret);
            named.map_err(Trouble::Drive)?;
            // From here on, the one before can't be all it takes.
            place.opens.clone_from(&now);
            self.save_place(place)?;
        }
        // While the one before still opens it. A journal from then has to see
        // that there's a newer one.
        self.dates_the_key(drive, place)?;
        self.remove_lists(drive, &older)?;
        for list in &place.lists {
            let is_new = lists.iter().any(|new| new.name == list.name);
            let is_gone = older.contains(&list.name) || torn.contains(&list.name);
            if !is_new && is_there(&list.name) && !is_gone {
                lists.push(list.clone());
            }
        }
        let is_kept = |old: &KeyList| lists.iter().any(|list| list.name == old.name);
        if !place.lists.iter().all(is_kept) {
            // Before the record says so. One that came back after the drive was
            // pulled out would open it, and nobody would know.
            drive.flush().map_err(Trouble::Drive)?;
            let synced = self.disks.step(Step::Synced, drive.around());
            synced.map_err(Trouble::Drive)?;
            if !drive.still_there() {
                return Err(WorkError::PlaceGone.into());
            }
        }
        let is_news = place.lists != lists;
        place.lists = lists;
        let why = place.why_not_over(&now).map(|why| NotRenewed {
            code: why.to_string(),
            key: now,
        });
        if is_news || place.not_renewed != why {
            place.not_renewed = why;
            self.save_place(place)?;
        }
        Ok(keys)
    }

    /// Writes down which of its lists can't be read, and which don't open any
    /// more. While a bundle has no key, each of those may be all that's left of
    /// it, and somebody may get it out by hand. One that can't be read now can
    /// turn out to be damaged when that bundle has another key already.
    fn marks_hurt(&self, place: &mut Place, there: &[Found], keys: &Keys) -> Done<()> {
        let is_one_lost = self.is_one_lost(keys)?;
        let before = place.lists.clone();
        // Two are written with the same in them, and one of those is enough.
        let has_whole = |list: &KeyList| {
            let same = before.iter().filter(|same| same.sha256 == list.sha256);
            let mut same = same.filter_map(|same| {
                let found = there.iter().find(|found| found.name == same.name);
                found.filter(|found| found.is(same))
            });
            same.next().is_some()
        };
        let mut is_one_left = false;
        for list in &mut place.lists {
            let found = there.iter().find(|found| found.name == list.name);
            list.unread = found.is_some_and(|found| found.bytes.is_none());
            if found.is_some_and(|found| !found.is(list)) {
                list.hurt = true;
                let stays = (list.stays || is_one_lost) && !has_whole(list);
                is_one_left |= stays && !list.stays;
                list.stays = stays;
            }
        }
        // Which bundle that is only shows when all of it is read.
        place.checks.wanted |= is_one_left;
        match place.lists == before {
            true => Ok(()),
            false => self.save_place(place),
        }
    }

    fn remove_lists(&self, drive: &Drive<'_>, names: &[String]) -> Result<(), Trouble> {
        for name in names {
            let path = drive.key_list(name).map_err(Trouble::Drive)?;
            let gone = self.disks.step(Step::Remove, &path);
            gone.and_then(|()| disk::remove(&path))
                .map_err(Trouble::Drive)?;
        }
        Ok(())
    }

    /// When the recovery key was replaced, as a label has it.
    pub(crate) fn changes(&self) -> Done<Vec<String>> {
        let earlier = self.recovery.earlier()?.into_iter();
        let at = earlier.filter_map(|one| jiff::Timestamp::from_second(one.until).ok());
        Ok(at.map(|at| at.to_string()).collect())
    }

    /// Has the label say since when its recovery key is the one it is.
    fn dates_the_key(&self, drive: &mut Drive<'_>, place: &mut Place) -> Done<()> {
        let changes = self.changes()?;
        let changed = changes.last().map(String::as_str);
        let dated = drive.dated(changed).map_err(Trouble::Drive);
        let dated = dated.map_err(|trouble| drive.why(trouble))?;
        if place.key_since != dated {
            place.key_since = dated;
            self.save_place(place)?;
        }
        Ok(())
    }

    /// Whether it's the one everything is sealed for now, and not one from when
    /// whoever asks began.
    pub(crate) fn is_still_the_key(&self, secret: &Secret) -> Done<()> {
        let key = self.recovery.key()?;
        match key.is_some_and(|key| secret.is_of(&key)) {
            true => Ok(()),
            false => Err(WorkError::NewKey),
        }
    }

    /// Has the journal's own list have these, and maybe no others. One that
    /// doesn't open is put aside: somebody may get a key out of it by hand.
    fn keep_own(
        &self,
        own: &Own,
        keys: &Keys,
        secret: &Secret,
        sealed: Option<(&[u8], bool)>,
    ) -> Done<()> {
        let path = self.journal.join(OWN_KEYS);
        let now = secret.print();
        let is_right = |own: &Keys, print: &String| match sealed {
            // Until there's another on the drive, this is as good.
            None => own.holds(keys),
            Some((_, exactly)) => *print == now && own.holds(keys) && (!exactly || keys.holds(own)),
        };
        match own {
            Own::Open(own, print) if is_right(own, print) => return Ok(()),
            Own::Open(..) | Own::Missing => {}
            Own::Closed => {
                let aside = |at: u32| path.with_file_name(format!("keys.unopened.{at}.age"));
                let aside = (1..).map(aside).find(|path| isnt_there(path));
                fs::rename(&path, aside.ok_or(WorkError::Damaged)?)?;
            }
        }
        self.disks.step(Step::OwnKeys, &path)?;
        let sealed = match sealed {
            Some((sealed, _)) => sealed,
            None => &keys.lock(secret)?,
        };
        let options = AtomicWriteOptions { mode: Some(0o600) };
        let replaced = atomic_replace(&path, sealed, options);
        Ok(replaced.map_err(|error| io::Error::other(error.to_string()))?)
    }

    /// Takes out the keys of bundles that the journal's Trash has erased, once
    /// no place has anything of them. A drive that's lost still has it.
    fn leave_out_erased(&self, keys: &mut Keys, place: &Place) -> Done<()> {
        // Nothing comes back from there. So when nobody has it after that, that
        // stays so.
        let erased: Vec<_> = keys
            .bundles()
            .filter(|id| self.is_erased(id))
            .map(str::to_owned)
            .collect();
        if erased.is_empty() {
            return Ok(());
        }
        let places = self.places_on_record()?;
        let has = |place: &Place, id: &String| {
            place.holds.contains_key(id)
                || place.to_remove.contains_key(id)
                || place.when_erased.contains_key(id)
        };
        let is_gone = |id: &String| !has(place, id) && !places.iter().any(|place| has(place, id));
        let gone: Vec<_> = erased.into_iter().filter(is_gone).collect();
        keys.leave_out(|bundle| gone.iter().any(|id| id == bundle));
        Ok(())
    }

    pub(crate) fn shown(&self, place: &Place, there: bool) -> ShownPlace {
        let (mut holds, mut lacks, mut elsewhere) = (0, 0, 0);
        for (bundle, batches) in &place.holds {
            if self.is_finished(bundle) {
                match batches.values().all(|hold| hold.full && !hold.stale) {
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

/// The one of these that a path is on.
pub(crate) fn nearest<'a>(mounts: &'a [PathBuf], path: &Path) -> Option<&'a PathBuf> {
    let around = mounts.iter().filter(|mount| path.starts_with(mount));
    around.max_by_key(|mount| mount.components().count())
}

/// The same for a folder that's on nothing we know of.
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
