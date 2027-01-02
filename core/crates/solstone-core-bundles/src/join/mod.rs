// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundles that a drive has and the journal doesn't, because another journal
//! saved them, or this one after the backup that it was restored from. They come
//! into the journal like ones that it saved itself, and nothing on the drive
//! changes for that.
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

use crate::batch::FIRST;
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

use list::{Listed, Parts};
pub(crate) use look::is_in;
use look::{Look, Looked, Seen};

/// The folder in the workspace for what's coming in, by place.
const JOIN: &str = "join";
/// What's left free beside what comes in.
const SPARE: u64 = 64 << 20;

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
        let (rest, done) = match taken {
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
        self.stops_coming(id, rest)?;
        done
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
        let all = drive.sized_pieces().or_else(|_| drive.sized_pieces());
        let mut all = all.map_err(|error| drive.why(Trouble::Drive(error)))?;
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
            let seen = match looked.of(name) {
                Some(seen) => seen.clone(),
                None => {
                    let (seen, is_sure) = look.at(name)?;
                    if is_sure {
                        looked.add(name, &seen)?;
                    }
                    seen
                }
            };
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
            holds_unread(place, bundle, None);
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
        self.save_place(place)?;
        self.forget_coming(&place.id)?;
        Ok(None)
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
fn holds_unread(place: &mut Place, bundle: &str, saved: Option<&str>) {
    let batches = place.holds.entry(bundle.to_owned()).or_default();
    batches.entry(FIRST).or_insert_with(|| {
        let now = || jiff::Timestamp::now().to_string();
        Hold {
            full: false,
            checked: saved.map_or_else(now, str::to_owned),
            bad: Vec::new(),
            stale: true,
        }
    });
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
        let called = self.names.get(bundle).cloned();
        let about = about.called(called);
        write_private_json(&done.join("bundle.json"), &about)?;
        let there = self.drive.password(bundle);
        let there = match there.or_else(|_| self.drive.password(bundle)) {
            Err(error) if !self.drive.still_there() => {
                return Err(self.drive.why(Trouble::Drive(error)));
            }
            there => there.ok().flatten(),
        };
        if let Some(sealed) = password::renewed(self.secret, [&there, &None])? {
            write_private(&done.join(password::FILE), &sealed)?;
            place.passwords.insert(bundle.to_owned(), false);
        }
        let batches = done.join("batches");
        for folder in [&batches.join(FIRST.to_string()), &batches, &done] {
            disk::sync_folder(folder)?;
        }
        if self.names.contains_key(bundle) {
            place.called.insert(bundle.to_owned());
        }
        place.holds.remove(bundle);
        holds_unread(place, bundle, Some(&saved));
        workspace.save_place(place)?;
        workspace.forget_parts(bundle)?;
        workspace.disks.step(Step::Recorded, &done)?;
        let bundles = workspace.journal.join("bundles");
        fs::rename(&done, bundles.join(bundle))?;
        disk::sync_folder(&bundles)?;
        workspace.disks.step(Step::Moved, &bundles)?;
        Ok(Went::In)
    }
}
