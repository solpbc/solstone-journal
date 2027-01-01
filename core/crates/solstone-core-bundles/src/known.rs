// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal knows of its places without asking any drive.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::check::Progress;
use crate::entry::What;
use crate::place::{Checks, DriveKind, Hold, KeyList, LeftThere, Place, nearest};
use crate::read::{Content, Parts};
use crate::seal::print_of;
use crate::workspace::{Done, WorkError, Workspace};

/// A place, as the journal's own records have it.
#[derive(Debug, Clone, Serialize)]
pub struct KnownPlace {
    pub id: String,
    pub kind: DriveKind,
    pub added: String,
    pub seen: String,
    /// The owner turned it off.
    pub off: bool,
    /// When that was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_at: Option<String>,
    /// When the owner said that it's lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost: Option<String>,
    /// It was there when something was last done with it, and what it's on is
    /// still mounted.
    pub there: bool,
    /// A drive is plugged in where this one was, and the archive wasn't on it
    /// when it was last looked for.
    pub another: bool,
    pub checks: Checks,
    /// The check that's going on, or was cut off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<HowFar>,
    /// By bundle. Only the ones that the journal has.
    pub holds: BTreeMap<String, Held>,
    /// The top of the drive that it's on. Not for showing.
    #[serde(skip)]
    pub top: Option<PathBuf>,
    /// How many more it held that the journal doesn't have now.
    pub elsewhere: usize,
    /// No other drive can take its place, as
    /// [`choose_place`](Workspace::choose_place) has it.
    #[serde(skip)]
    pub in_use: bool,
    pub left: LeftThere,
    /// The bundles that had their password saved here, and it has to go.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub passwords_to_go: Vec<String>,
    /// None when the recovery key of now opens it, and no other does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<PlaceKey>,
}

impl KnownPlace {
    /// Nobody gets anything back from it with the recovery key of now alone.
    pub fn is_behind(&self) -> bool {
        let key = self.key.as_ref();
        key.is_some_and(|key| key.is != WhichKey::Both)
    }

    /// Nothing here can read or write there until this journal has that key.
    pub fn has_newer_key(&self) -> bool {
        let key = self.key.as_ref();
        key.is_some_and(|key| key.is == WhichKey::Newer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WhichKey {
    /// Only one from before the one of now.
    Earlier,
    /// The one of now opens all of it. An earlier one still opens what was there
    /// before.
    Both,
    /// One that this journal doesn't know. It's older than what the drive is for.
    Newer,
}

/// Which recovery keys open a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceKey {
    pub is: WhichKey,
    /// The earlier ones that can be needed. The one that opens everything comes
    /// first, and then the last one that was replaced. None is one that this
    /// journal doesn't remember.
    pub before: Vec<Option<String>>,
    /// A list for an earlier one can't be read, or it's damaged and a bundle has
    /// no key anywhere else. So that one may still be needed, whatever `is` says.
    #[serde(skip)]
    pub may_be_last: bool,
    /// Nothing more can be done there. What's left for an earlier one is
    /// damaged, and may still be all there is of something.
    #[serde(skip)]
    pub is_all: bool,
    /// A zip's password is saved there. Those are only ever sealed for one key,
    /// so once the one of now opens everything, no earlier one opens them.
    #[serde(skip)]
    pub passwords: bool,
    /// When the newer one came.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// The owner wants no earlier one to open it.
    pub is_ending: bool,
    /// Why it couldn't be moved on to the one of now, the last time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl PlaceKey {
    /// `now` is the print of what everything is sealed with, `earlier` has the
    /// ones before it with when each was replaced, in that order, `newer` is
    /// since when it has a newer one than this journal, and `going` is the
    /// bundles whose passwords are removed there.
    fn of(
        place: &Place,
        now: &str,
        earlier: &[(String, i64)],
        newer: Option<&String>,
        going: &[String],
    ) -> Option<Self> {
        let is = match newer {
            Some(_) => WhichKey::Newer,
            None if place.is_behind(now) => WhichKey::Earlier,
            None => WhichKey::Both,
        };
        // Not by the time, because a clock can be wrong.
        let at = |key: &str| earlier.iter().position(|(print, _)| print == key);
        let mut lists: Vec<_> = place.earlier(now).collect();
        lists.sort_by_key(|list| Reverse(at(&list.key)));
        // One that opens everything is enough, if its list is whole.
        let whole = || lists.iter().filter(|list| !list.hurt);
        let enough = whole().find(|list| list.key == place.opens);
        let enough = enough.or_else(|| whole().next()).map(|list| &list.key);
        let is_needed = |list: &&&KeyList| {
            // It was being moved on to that one when something went wrong. Some
            // of it can be sealed for that one by now, and only for that one.
            let is_later = || at(&list.key).is_none_or(|key| Some(key) > at(&place.opens));
            // What a damaged one has may be nowhere else.
            list.hurt || enough == Some(&list.key) || place.is_behind(now) && is_later()
        };
        let needed = lists.iter().filter(is_needed);
        let mut needed: Vec<_> = needed.map(|list| list.key.as_str()).collect();
        let all_known = place.read_with == now;
        if !all_known && place.lost.is_none() {
            // All of this can be from a backup, and the drive was moved on
            // since. Nobody knows until its lists are read again. For one that's
            // lost, that would be another key to keep with every change.
            let first = at(&place.read_with).max(at(&place.opens)).unwrap_or(0);
            needed.extend(earlier[first..].iter().map(|(print, _)| print.as_str()));
        }
        let is_first = |key: &str| enough.is_some_and(|enough| enough == key);
        needed.sort_by_key(|key| (!is_first(key), Reverse(at(key))));
        needed.dedup();
        let before = needed.into_iter().map(|key| {
            let (_, until) = earlier.get(at(key)?)?;
            Some(jiff::Timestamp::from_second(*until).ok()?.to_string())
        });
        let key = Self {
            is,
            before: before.collect(),
            may_be_last: !all_known || lists.iter().any(|list| list.stays || list.unread),
            is_all: is == WhichKey::Both && lists.iter().all(|list| list.stays),
            passwords: place.passwords.keys().any(|id| !going.contains(id)),
            since: newer.cloned(),
            is_ending: place.only.as_deref() == Some(now),
            code: place.not_renewed.clone(),
        };
        (is != WhichKey::Both || !key.before.is_empty()).then_some(key)
    }
}

/// What a place has of a bundle.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Held {
    /// Every piece was there, and whole, when it was last read.
    pub full: bool,
    /// When it was last read back. The oldest, when it's in several batches.
    pub checked: String,
    /// The sealed bytes that weren't there or couldn't be read.
    pub unreadable: u64,
    /// That was before the drive was lost and found again, or the archive
    /// wasn't on it since, so it says nothing until it's read once more.
    pub stale: bool,
}

/// In bytes, as they are on the drive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct HowFar {
    pub done: u64,
    pub of: u64,
}

/// The top of the drive that a place's folder is on.
fn top_of<'a>(folder: &'a Path, inside: &Path) -> Option<&'a Path> {
    folder.ancestors().nth(inside.components().count())
}

/// A path in a bundle's folder on a drive without what we put before it.
fn own_name(path: &str) -> String {
    let own = match path.strip_prefix("again/") {
        Some(numbered) => numbered.split_once('/').map(|(_, own)| own),
        None => path.strip_prefix("files/"),
    };
    own.unwrap_or(path).to_owned()
}

impl Workspace<'_> {
    /// The places that are on record, without asking any drive.
    pub fn known_places(&self) -> Done<Vec<KnownPlace>> {
        let mounts = self.mounts()?;
        let volumes = self.disks.mounts();
        let now = self.secret_if_any()?.map(|secret| secret.print());
        let earlier = self.recovery.earlier()?.into_iter();
        let earlier = earlier.map(|one| (print_of(&one.secret), one.until));
        let earlier: Vec<_> = earlier.collect();
        let changes = self.changes()?;
        // One that never took anything isn't a place yet.
        let places = self.places_on_record()?.into_iter();
        let known = places.filter(|place| place.ready).map(|place| {
            let (folder, inside) = (place.folder.path(), place.inside.path());
            let top = top_of(&folder, &inside);
            let is_mounted = top.is_some_and(|top| volumes.iter().any(|volume| volume == top));
            let was_there = place.gone_at != Some(mounts);
            let going = self.passwords_to_remove(&place);
            // Until the journal has that key itself, as when its own settings are
            // put back. A drive that isn't used is never asked again.
            let newer = place.newer.as_ref();
            let newer = newer.filter(|since| !changes.contains(since));
            let key = now.as_ref();
            let key = key.and_then(|now| PlaceKey::of(&place, now, &earlier, newer, &going));
            // Plugged in again, it's still no use to this journal.
            let is_newer = key.as_ref().is_some_and(|key| key.is == WhichKey::Newer);
            let shown = self.shown(&place, is_mounted && was_there && !is_newer);
            Ok(KnownPlace {
                id: shown.id,
                kind: shown.kind,
                added: shown.added,
                top: top.map(Path::to_path_buf),
                seen: shown.seen,
                off: place.off,
                off_at: place.off_at.clone(),
                lost: place.lost.clone(),
                there: shown.there,
                another: is_mounted && !was_there && place.another,
                checks: place.checks.clone(),
                check: place.check.as_ref().map(|at| self.how_much(&place, at)),
                holds: self.held(&place)?,
                elsewhere: shown.elsewhere,
                in_use: place.is_in_use(),
                passwords_to_go: going,
                left: shown.left,
                key,
            })
        });
        known.collect()
    }

    /// The place that's on the same volume as something, if one is that's used.
    /// No drive is asked for this. Where a lost one was, another drive can be by
    /// now, and [`Workspace::has_a_lost_place`] tells.
    pub fn place_around(&self, path: &Path) -> Done<Option<String>> {
        let volumes = self.disks.mounts();
        let on = nearest(&volumes, path);
        let mut places = self.places_on_record()?.into_iter();
        let place = places.find(|place| {
            // While it's away, its folder would be on whatever is under it.
            let (folder, inside) = (place.folder.path(), place.inside.path());
            let top = top_of(&folder, &inside);
            let is_used = place.ready && !place.off && place.lost.is_none();
            is_used && top.is_some() && top == on.map(PathBuf::as_path)
        });
        Ok(place.map(|place| place.id))
    }

    fn held(&self, place: &Place) -> Done<BTreeMap<String, Held>> {
        let mut held = BTreeMap::new();
        for (bundle, batches) in &place.holds {
            if !self.is_finished(bundle) {
                continue;
            }
            let mut all = Held {
                full: true,
                checked: String::new(),
                unreadable: 0,
                stale: false,
            };
            for (number, hold) in batches {
                all.full &= hold.full;
                if all.checked.is_empty() || hold.checked < all.checked {
                    all.checked.clone_from(&hold.checked);
                }
                all.unreadable += self.unreadable(bundle, *number, hold)?;
                all.stale |= hold.stale;
            }
            held.insert(bundle.clone(), all);
        }
        Ok(held)
    }

    fn unreadable(&self, bundle: &str, number: u32, hold: &Hold) -> Done<u64> {
        if hold.bad.is_empty() || hold.stale {
            return Ok(0);
        }
        let pieces = match self.pieces_of(bundle, number) {
            Err(WorkError::Damaged) => return Ok(0),
            pieces => pieces?,
        };
        let mut bytes = 0;
        for piece in pieces {
            let piece = piece?;
            bytes += match hold.bad.contains(&piece.name) {
                true => piece.length,
                false => 0,
            };
        }
        Ok(bytes)
    }

    /// The files of a bundle that are in pieces this place couldn't give back,
    /// by where they are in what was brought in, sorted.
    pub fn unreadable_files(&self, bundle: &str, place: &str) -> Done<Vec<String>> {
        let place = self.place(place)?;
        let batches = place.holds.get(bundle).ok_or(WorkError::NoSuchBundle)?;
        let mut files = Vec::new();
        for (number, hold) in batches
            .iter()
            .filter(|(_, hold)| !hold.bad.is_empty() && !hold.stale)
        {
            for piece in self.pieces_of(bundle, *number)? {
                let piece = piece?;
                if hold.bad.contains(&piece.name) && !piece.list {
                    let files_in = piece.holds.into_iter();
                    let files_in = files_in.filter(|held| held.what != What::Folder);
                    files.extend(files_in.map(|held| held.path));
                }
            }
        }
        // A large one is in several.
        files.sort_unstable();
        files.dedup();
        let mut files: Vec<_> = files.iter().map(|path| own_name(path)).collect();
        files.sort_unstable();
        Ok(files)
    }

    /// What the owner went on without, from the `after`th on. None of it is on
    /// any place.
    pub fn went_without(&self, bundle: &str, after: usize, limit: usize) -> Done<Vec<Content>> {
        let parts = Parts::of(&self.journal)?.parts.into_iter();
        let mut left = Vec::new();
        let mut before = 0;
        for part in parts.filter(|part| part.bundle == bundle) {
            let mut contents = part.contents()?;
            while let Some(content) = contents.following()? {
                if !content.not_saved {
                    continue;
                }
                before += 1;
                if before > after {
                    left.push(content);
                }
                if left.len() == limit {
                    return Ok(left);
                }
            }
        }
        Ok(left)
    }

    fn how_much(&self, place: &Place, at: &Progress) -> HowFar {
        let mut far = HowFar::default();
        for (bundle, batches) in &place.holds {
            for number in batches.keys() {
                let Ok(pieces) = self.pieces_of(bundle, *number) else {
                    continue;
                };
                let read = at.pieces_read(bundle, *number);
                for (n, piece) in pieces.map_while(Result::ok).enumerate() {
                    far.of += piece.length;
                    far.done += if n < read { piece.length } else { 0 };
                }
            }
        }
        far
    }
}
