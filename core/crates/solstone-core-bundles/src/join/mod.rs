// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundles that a drive has and the journal doesn't, because another journal
//! saved them, or this one after the backup that it was restored from. They come
//! into the journal like ones that it saved itself, and nothing on the drive
//! changes for that. Only half a piece, of a save that was cut off, gets the
//! name that it would have had.
//!
//! Every piece there says itself whose it is. What a list says of it isn't
//! taken for that, because whoever had the bundle's key can have written it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::batch::{About, FIRST};
use crate::disk::{self, Step};
use crate::password;
use crate::place::{Drive, Hold, Place, Trouble};
use crate::seal::Secret;
use crate::workspace::{
    Done, Pause, Rest, Since, Wait, WorkError, Workspace, create_private, is_id, no_room, signed,
    write_private, write_private_json,
};

mod list;
mod look;
mod through;

use list::{Listed, Parts};
pub(crate) use look::is_in;
use look::{Look, Looked, Seen};
use through::{Reading, SoFar, Was};

/// The folder in the workspace for what's coming in, by place.
const JOIN: &str = "join";
/// In there, what the pieces have of bundles without a whole list.
const READ: &str = "read";
const ABOUT: &str = "bundle.json";
/// What's left free beside what comes in.
const SPARE: u64 = 64 << 20;
/// How often a bundle's pieces are gone through in one go, when something has
/// to be read once more.
const TRIES: u32 = 4;

/// How far that is, for a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coming {
    /// Why it isn't going on, the last time that it ended.
    pub rest: Rest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Since>,
    /// How many pieces were looked at, and how many there are.
    #[serde(default)]
    pub done: u64,
    #[serde(default)]
    pub of: u64,
}

impl Coming {
    /// Every piece was looked at, whatever still has to wait.
    pub(crate) fn is_all_looked_at(&self) -> bool {
        self.of > 0 && self.done == self.of
    }
}

impl Default for Coming {
    fn default() -> Self {
        Self {
            rest: Rest::Paused(Pause::Stopped),
            since: None,
            done: 0,
            of: 0,
        }
    }
}

/// What the journal has of a bundle that's on a drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Has {
    All,
    InTrash,
    /// It had it there, and its owner wants nothing of it any more.
    Erased,
    /// It's on its way in or out, and whoever does that knows more.
    OnWay,
    Nothing,
}

/// One that came all the way, or won't.
#[derive(Debug, PartialEq, Eq)]
enum Went {
    In,
    /// No save wrote that list.
    NoList,
    NoRoom,
    Stopped,
}

/// How long the pieces are that a bundle's list is in.
#[derive(Debug, Default, Clone, Copy)]
struct Length {
    all: u64,
    longest: u64,
}

impl Length {
    fn and(self, piece: u64) -> Self {
        Self {
            all: self.all.saturating_add(piece),
            longest: self.longest.max(piece),
        }
    }
}

impl Workspace<'_> {
    /// Takes in what's on a drive and not in the journal. `trashed` are the
    /// bundles that are in the journal's Trash.
    pub fn take_in(&self, id: &str, trashed: &HashSet<String>) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        if place.coming.is_none() {
            return Ok(());
        }
        let taken = self.taken_in(&mut place, trashed);
        self.over_with(id, taken, Self::stops_coming)
    }

    /// Reads the bundles on a drive that have no whole list, and makes one.
    pub fn read_rest(&self, id: &str, trashed: &HashSet<String>) -> Done<()> {
        let _lease = self.lease()?;
        let mut place = self.used_place(id)?;
        if place.coming.is_some() || place.reading.is_none() {
            return Ok(());
        }
        let read = self.rest_read(&mut place, trashed);
        self.over_with(id, read, Self::stops_reading)
    }

    /// Writes down why that isn't going on, when it isn't over.
    fn over_with(
        &self,
        id: &str,
        ended: Done<Option<Rest>>,
        stops: impl Fn(&Self, &str, Rest) -> Done<()>,
    ) -> Done<()> {
        let (rest, done) = match ended {
            Ok(None) => return Ok(()),
            Ok(Some(rest)) => (rest, Ok(())),
            Err(why) if why.is_away() => {
                self.couldnt_use(id, &why)?;
                (Rest::Waiting(Wait::PlaceGone), Err(why))
            }
            Err(WorkError::PlaceFailing) => (
                Rest::Waiting(Wait::PlaceFailing),
                Err(WorkError::PlaceFailing),
            ),
            // It goes on by itself, once the drive is for that key.
            Err(WorkError::NewKey) => (Rest::Paused(Pause::Stopped), Err(WorkError::NewKey)),
            Err(error) => (Rest::failed(&error), Err(error)),
        };
        stops(self, id, rest)?;
        done
    }

    /// The same as [`Self::stops_coming`] for the ones without a whole list.
    pub(crate) fn stops_reading(&self, id: &str, rest: Rest) -> Done<()> {
        let mut place = self.place(id)?;
        let since = self.since();
        let Some(reading) = &mut place.reading else {
            return Ok(());
        };
        (reading.rest, reading.since) = (rest, since);
        self.save_place(&place)
    }

    /// Writes down why nothing more comes in from a place for now.
    pub(crate) fn stops_coming(&self, id: &str, rest: Rest) -> Done<()> {
        let mut place = self.place(id)?;
        let since = self.since();
        let Some(coming) = &mut place.coming else {
            return Ok(());
        };
        (coming.rest, coming.since) = (rest, since);
        self.save_place(&place)
    }

    /// What's put together for a place, and nothing needs when that's done.
    pub(crate) fn forget_coming(&self, id: &str) -> Done<()> {
        let folder = self.folder.join(JOIN).join(id);
        match is_id(id) && fs::symlink_metadata(&folder).is_ok() {
            true => self.remove(&folder),
            false => Ok(()),
        }
    }

    fn has_of(&self, place: &Place, trashed: &HashSet<String>, id: &str) -> Has {
        if self.is_finished(id) {
            Has::All
        } else if trashed.contains(id) {
            Has::InTrash
        } else if self.is_erased(id) {
            Has::Erased
        } else if !self.is_nowhere(id) || place.to_remove.contains_key(id) {
            Has::OnWay
        } else {
            Has::Nothing
        }
    }

    /// None when that's all there is.
    fn taken_in(&self, place: &mut Place, trashed: &HashSet<String>) -> Done<Option<Rest>> {
        let secret = self.secret()?;
        let mut drive = self.find(place, &secret)?;
        let keys = self.made_ready(&mut drive, place, &secret, None)?;
        let mut all = pieces_on(&drive)?;
        // The lists are among the small ones, so nearly everything is there soon.
        all.sort_unstable();
        let folder = self.folder.join(JOIN).join(&place.id);
        create_private(&folder)?;
        let bundles: BTreeSet<_> = keys.bundles().filter(|id| is_id(id)).collect();
        for bundle in &bundles {
            // Half of one, from before.
            let parts = folder.join(bundle);
            if fs::symlink_metadata(&parts).is_ok() {
                self.remove(&parts)?;
            }
        }
        let mut looked = Looked::open(&folder)?;
        let look = Look::new(self, &drive, &keys);
        let mut coming = Incoming {
            workspace: self,
            drive: &drive,
            secret: &secret,
            names: self.names_on(&drive, &secret)?,
            folder: folder.clone(),
            parts: HashMap::new(),
            over: HashSet::new(),
            lengths: HashMap::new(),
            no_room: HashSet::new(),
            new: false,
        };
        let mut said = Instant::now();
        // It doesn't go back when this begins again.
        let before = place.coming.as_ref().map_or(0, |coming| coming.done);
        let far = |place: &mut Place, done: usize| {
            let coming = place.coming.get_or_insert_default();
            coming.of = all.len() as u64;
            coming.done = before.max(done as u64).min(coming.of);
            self.save_place(place)
        };
        if let Some(coming) = &mut place.coming {
            // What stopped it the last time is over.
            (coming.rest, coming.since) = (Rest::Paused(Pause::Stopped), None);
        }
        far(place, 0)?;
        let mut by_bundle: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut unknown = 0;
        for (done, (length, name)) in all.iter().enumerate() {
            if self.stop.load(Ordering::Relaxed) || self.soon.load(Ordering::Relaxed) {
                far(place, done)?;
                return Ok(Some(Rest::Paused(Pause::Stopped)));
            }
            if said.elapsed() >= self.every {
                said = Instant::now();
                far(place, done)?;
            }
            let seen = looked.seen(&look, name)?;
            let bundle = match &seen {
                Seen::Nobody => {
                    unknown += 1;
                    continue;
                }
                Seen::Files(bundle) | Seen::List(bundle) => bundle,
            };
            let names = by_bundle.entry(bundle.clone()).or_default();
            names.push(name.clone());
            if names.len() == 1 && self.is_erased(bundle) && !place.when_erased.contains_key(bundle)
            {
                // It's another journal's, and it can come in like the others.
                self.isnt_erased(bundle)?;
            }
            let is_list = matches!(seen, Seen::List(_));
            if is_list {
                let all = coming.lengths.entry(bundle.clone()).or_default();
                *all = all.and(*length);
            }
            let is_wanted = is_list
                && !coming.over.contains(bundle)
                && self.has_of(place, trashed, bundle) == Has::Nothing;
            if is_wanted {
                match coming.list(&look, place, bundle, name, *length)? {
                    Some(Went::Stopped) => {
                        far(place, done)?;
                        return Ok(Some(Rest::Paused(Pause::Stopped)));
                    }
                    Some(_) => drop(coming.over.insert(bundle.clone())),
                    None => {}
                }
            }
        }
        far(place, all.len())?;
        if let Some(needs) = coming.needs() {
            // The others are in, and this looks again once there's room.
            return Ok(Some(no_room(self.room.spare()?, needs)));
        }
        let is_new = coming.new;
        // Nobody can say what's missing from a drive that isn't there any more.
        drive
            .is_it()
            .map_err(|error| drive.why(Trouble::Drive(error)))?;
        let passwords = drive.passwords().or_else(|_| drive.passwords());
        let passwords = passwords.map_err(|error| drive.why(Trouble::Drive(error)))?;
        // A save was cut off in the middle of these. The ones whose bundle has
        // its list were written again under another name, or aren't needed.
        let halves = drive.halves().or_else(|_| drive.halves());
        for name in halves.map_err(|error| drive.why(Trouble::Drive(error)))? {
            let (Seen::Files(bundle) | Seen::List(bundle)) = look.half(&name)? else {
                continue;
            };
            if self.has_of(place, trashed, &bundle) == Has::Nothing {
                let kept = drive.keep_half(&name);
                if kept.map_err(|error| drive.why(Trouble::Drive(error)))? {
                    by_bundle.entry(bundle).or_default().push(name);
                }
            }
        }
        place.unlisted.clear();
        for bundle in bundles {
            let pieces = by_bundle.remove(bundle).unwrap_or_default();
            let has = self.has_of(place, trashed, bundle);
            if has == Has::Nothing {
                // With none, only its key is left, and that's not one that's
                // missing.
                place
                    .unlisted
                    .insert(bundle.to_owned(), pieces.len() as u64);
                continue;
            }
            if pieces.is_empty() || has == Has::OnWay {
                continue;
            }
            place.checks.wanted |= !place.holds.contains_key(bundle);
            holds_unread(place, bundle);
            let has_password = passwords.iter().any(|id| id == bundle);
            let own = self.journal.join("bundles").join(bundle);
            if has_password && (has != Has::All || own.join(password::FILE).exists()) {
                place.passwords.entry(bundle.to_owned()).or_insert(false);
            }
            if has != Has::All {
                // They wait for the Trash, or go the next time.
                let goes = place.when_erased.entry(bundle.to_owned()).or_default();
                let names: BTreeSet<_> = goes.drain(..).chain(pieces).collect();
                goes.extend(names);
            }
        }
        place.unknown_pieces = unknown;
        place.checks.wanted |= is_new;
        place.coming = None;
        let is_any_left = place.unlisted.values().any(|pieces| *pieces > 0);
        // What's known of each piece is needed for that.
        place.reading = is_any_left.then(Coming::default);
        self.save_place(place)?;
        if !is_any_left {
            self.forget_coming(&place.id)?;
        }
        Ok(None)
    }

    /// None when there's nothing left to read.
    fn rest_read(&self, place: &mut Place, trashed: &HashSet<String>) -> Done<Option<Rest>> {
        let stopped = || Ok(Some(Rest::Paused(Pause::Stopped)));
        let is_to_stop = || self.stop.load(Ordering::Relaxed) || self.soon.load(Ordering::Relaxed);
        let secret = self.secret()?;
        let mut drive = self.find(place, &secret)?;
        let keys = self.made_ready(&mut drive, place, &secret, None)?;
        let folder = self.folder.join(JOIN).join(&place.id);
        create_private(&folder)?;
        let mut looked = Looked::open(&folder)?;
        let look = Look::new(self, &drive, &keys);
        let mut by_bundle: BTreeMap<String, Vec<(u64, String, bool)>> = BTreeMap::new();
        for (length, name) in pieces_on(&drive)? {
            if is_to_stop() {
                return stopped();
            }
            let (bundle, is_list) = match looked.seen(&look, &name)? {
                Seen::Nobody => continue,
                Seen::Files(bundle) => (bundle, false),
                Seen::List(bundle) => (bundle, true),
            };
            if place.unlisted.get(&bundle).is_some_and(|all| *all > 0) {
                let pieces = by_bundle.entry(bundle).or_default();
                pieces.push((length, name, is_list));
            }
        }
        let is_known = |id: &String| self.has_of(place, trashed, id) != Has::Nothing;
        if by_bundle.keys().any(is_known) {
            // It came from somewhere else since, and then this drive has it like
            // any other.
            place.coming = Some(Coming::default());
            self.save_place(place)?;
            return Ok(None);
        }
        let names = self.names_on(&drive, &secret)?;
        let of = |pieces: &[(u64, String, bool)]| pieces.iter().map(|(length, ..)| length).sum();
        let mut bundles: Vec<(u64, _, _)> = by_bundle
            .into_iter()
            .map(|(id, pieces)| (of(&pieces), id, pieces))
            .collect();
        bundles.sort_unstable();
        // The ones that came in before it was cut off count as done.
        let left: u64 = bundles.iter().map(|(length, ..)| length).sum();
        let all = place.reading.as_ref().map_or(left, |far| far.of.max(left));
        let mut far = Coming {
            done: all - left,
            of: all,
            ..Coming::default()
        };
        let say = |place: &mut Place, far: &Coming| {
            place.reading = Some(far.clone());
            self.save_place(place)
        };
        let mut said = Instant::now();
        for (length, bundle, pieces) in bundles {
            let own = folder.join(READ).join(&bundle);
            create_private(&own)?;
            let keys = keys.of(&bundle);
            let reading = Reading {
                drive: &drive,
                bundle: &bundle,
                keys: &keys,
                stop: &self.stop,
            };
            let all: Vec<_> = pieces
                .iter()
                .map(|(_, name, _)| Was::new(name, &own))
                .collect();
            let (before, done, mut tries) = (far.done, folder.join("done"), 0);
            let made = loop {
                let (mut so_far, mut left) = (SoFar::new(), Vec::new());
                far.done = before;
                for (at, (was, (length, name, _))) in all.iter().zip(&pieces).enumerate() {
                    if is_to_stop() {
                        return stopped();
                    }
                    match was.through() {
                        None => left.push((reading.order(name)?, at)),
                        Some(read) => {
                            read.adds_to(&mut so_far);
                            far.done += length;
                        }
                    }
                }
                left.sort_unstable();
                say(place, &far)?;
                for (_, at) in left {
                    let (length, name, is_list) = &pieces[at];
                    if is_to_stop() {
                        say(place, &far)?;
                        return stopped();
                    }
                    let spare = self.room.spare()?;
                    if spare < signed(SPARE) {
                        say(place, &far)?;
                        return Ok(Some(no_room(spare, SPARE)));
                    }
                    let mut about = |there: Vec<u8>| write_private(&own.join(ABOUT), &there);
                    let read = reading.read(name, *length, *is_list, &so_far, &mut about)?;
                    let Some(read) = read else {
                        say(place, &far)?;
                        return stopped();
                    };
                    read.adds_to(&mut so_far);
                    all[at].write(&read)?;
                    far.done += length;
                    if said.elapsed() >= self.every {
                        said = Instant::now();
                        say(place, &far)?;
                    }
                }
                far.done = before + length;
                if fs::symlink_metadata(&done).is_ok() {
                    self.remove(&done)?;
                }
                let batch = done.join("batches").join(FIRST.to_string());
                create_private(&batch)?;
                tries += 1;
                match through::make(&batch, &all, &self.stop)? {
                    Some(made) => break made,
                    // Something has to be read once more.
                    None if is_to_stop() => return stopped(),
                    None if tries < TRIES => {}
                    None => return Ok(Some(Rest::Waiting(Wait::PlaceFailing))),
                }
            };
            let name = names.get(&bundle).cloned();
            let about = fs::read(own.join(ABOUT)).ok();
            let about = about.and_then(|there| About::listed(&there, &bundle));
            let about = about.or_else(|| {
                let top = made.top.or_else(|| name.clone())?;
                let oldest = made.dates.map(|(oldest, _)| oldest);
                // A clock can have been ahead.
                let added =
                    oldest.map_or_else(|| made.read.clone(), |at| at.min(made.read.clone()));
                Some(About::found(&bundle, top, added))
            });
            let Some(about) = about else {
                // Nothing says what was in it, and it stays one that has no list.
                continue;
            };
            let hold = Hold {
                full: made.bad.is_empty(),
                checked: made.read,
                bad: made.bad,
                stale: false,
            };
            let about = about.called(name);
            self.goes_in(&drive, &secret, place, &done, (&bundle, &about), hold)?;
            if names.contains_key(&bundle) {
                place.called.insert(bundle.clone());
            }
            place.unlisted.remove(&bundle);
            say(place, &far)?;
            self.remove(&own)?;
        }
        place.reading = None;
        self.save_place(place)?;
        self.forget_coming(&place.id)?;
        Ok(None)
    }

    /// Its list is laid out in `done`. It gets the rest of what a saved bundle
    /// has, and goes to the journal's others in one step.
    fn goes_in(
        &self,
        drive: &Drive<'_>,
        secret: &Secret,
        place: &mut Place,
        done: &Path,
        (bundle, about): (&str, &About),
        hold: Hold,
    ) -> Done<()> {
        write_private_json(&done.join(ABOUT), about)?;
        let there = drive.password(bundle);
        let there = match there.or_else(|_| drive.password(bundle)) {
            Err(error) if !drive.still_there() => {
                return Err(drive.why(Trouble::Drive(error)));
            }
            there => there.ok().flatten(),
        };
        if let Some(sealed) = password::renewed(secret, [&there, &None])? {
            write_private(&done.join(password::FILE), &sealed)?;
            place.passwords.insert(bundle.to_owned(), false);
        }
        let batches = done.join("batches");
        for folder in [&batches.join(FIRST.to_string()), &batches, done] {
            disk::sync_folder(folder)?;
        }
        place
            .holds
            .insert(bundle.to_owned(), BTreeMap::from([(FIRST, hold)]));
        self.save_place(place)?;
        self.forget_parts(bundle)?;
        self.disks.step(Step::Recorded, done)?;
        let bundles = self.journal.join("bundles");
        fs::rename(done, bundles.join(bundle))?;
        disk::sync_folder(&bundles)?;
        Ok(self.disks.step(Step::Moved, &bundles)?)
    }

    /// What the bundles on a drive were called last. Nothing depends on it.
    fn names_on(&self, drive: &Drive<'_>, secret: &Secret) -> Done<BTreeMap<String, String>> {
        let sealed = match drive.names().or_else(|_| drive.names()) {
            Err(error) if !drive.still_there() => return Err(drive.why(Trouble::Drive(error))),
            sealed => sealed.ok().flatten(),
        };
        let names = sealed.and_then(|sealed| crate::called::names_in(secret, &sealed));
        Ok(names.map(|(names, _)| names).unwrap_or_default())
    }
}

/// A place has a bundle, and nobody read all of it yet.
fn holds_unread(place: &mut Place, bundle: &str) {
    let batches = place.holds.entry(bundle.to_owned()).or_default();
    batches.entry(FIRST).or_insert_with(|| unread(None));
}

fn unread(saved: Option<&str>) -> Hold {
    let now = || jiff::Timestamp::now().to_string();
    Hold {
        full: false,
        checked: saved.map_or_else(now, str::to_owned),
        bad: Vec::new(),
        stale: true,
    }
}

/// Every piece there is, with its length.
fn pieces_on(drive: &Drive<'_>) -> Done<Vec<(u64, String)>> {
    let all = drive.sized_pieces().or_else(|_| drive.sized_pieces());
    all.map_err(|error| drive.why(Trouble::Drive(error)))
}

/// The bundles that are coming in.
struct Incoming<'a> {
    workspace: &'a Workspace<'a>,
    drive: &'a Drive<'a>,
    secret: &'a Secret,
    names: BTreeMap<String, String>,
    folder: PathBuf,
    parts: HashMap<String, Parts>,
    /// The ones that came, or that nothing more can be done for this time.
    over: HashSet<String>,
    lengths: HashMap<String, Length>,
    /// The ones that there was no room for.
    no_room: HashSet<String>,
    new: bool,
}

impl Incoming<'_> {
    /// Copies what a piece has of a bundle's list, and has the bundle come in
    /// when that was the last of it. None when there's more to come.
    fn list(
        &mut self,
        look: &Look<'_>,
        place: &mut Place,
        bundle: &str,
        name: &str,
        length: u64,
    ) -> Done<Option<Went>> {
        let folder = self.folder.join(bundle);
        // One copy of it, beside the ones there are. They're put together one by
        // one, and each only goes after that.
        let longest = self.lengths.get(bundle).map_or(length, |all| all.longest);
        if !self.has_room(length.saturating_add(longest))? {
            return self.ends(&folder, bundle, Went::NoRoom);
        }
        let parts = match self.parts.entry(bundle.to_owned()) {
            std::collections::hash_map::Entry::Occupied(parts) => parts.into_mut(),
            std::collections::hash_map::Entry::Vacant(none) => {
                let parts = folder.join("parts");
                create_private(&parts)?;
                none.insert(Parts::new(parts))
            }
        };
        if !look.copy(name, bundle, parts)? {
            return Ok(Some(Went::Stopped));
        }
        if !parts.is_all_there() {
            return Ok(None);
        }
        let went = self.comes(place, &folder, bundle)?;
        self.ends(&folder, bundle, went)
    }

    fn has_room(&self, more: u64) -> io::Result<bool> {
        Ok(self.workspace.room.spare()? >= signed(more.saturating_add(SPARE)))
    }

    /// The least that one of them needs and there's no room for, once every
    /// piece was looked at.
    fn needs(&self) -> Option<u64> {
        let lengths = self.no_room.iter().filter_map(|id| self.lengths.get(id));
        let needs = lengths.map(|length| length.and(length.longest).all);
        needs.min().map(|needs| needs.saturating_add(SPARE))
    }

    /// Nothing more of it is needed here.
    fn ends(&mut self, folder: &Path, bundle: &str, went: Went) -> Done<Option<Went>> {
        self.parts.remove(bundle);
        match went {
            Went::NoRoom => drop(self.no_room.insert(bundle.to_owned())),
            Went::In => self.new = true,
            Went::NoList | Went::Stopped => {}
        }
        if fs::symlink_metadata(folder).is_ok() {
            self.workspace.remove(folder)?;
        }
        Ok(Some(went))
    }

    /// Everything there is of its list is here. It's laid out beside the
    /// journal's bundles, and goes there in one step.
    fn comes(&mut self, place: &mut Place, folder: &Path, bundle: &str) -> Done<Went> {
        let Some(parts) = self.parts.remove(bundle) else {
            return Ok(Went::NoList);
        };
        let (workspace, done) = (self.workspace, folder.join("done"));
        let listed = match parts.lay_out(bundle, &done, &workspace.stop) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Ok(Went::Stopped),
            listed => listed?,
        };
        let Some(Listed { about, saved }) = listed else {
            return Ok(Went::NoList);
        };
        let about = about.called(self.names.get(bundle).cloned());
        if self.names.contains_key(bundle) {
            place.called.insert(bundle.to_owned());
        }
        let hold = unread(Some(&saved));
        workspace.goes_in(
            self.drive,
            self.secret,
            place,
            &done,
            (bundle, &about),
            hold,
        )?;
        Ok(Went::In)
    }
}
