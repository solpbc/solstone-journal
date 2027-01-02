// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Every bundle there is, from the moment somebody asked for one.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solstone_core_bundles::{
    Ask, Bundle, Counts, DriveKind, Ended, Handed, Held, Kind, KnownPlace, Left, Looks, Out, Pause,
    Problem, Rest, Saved, Saving, Tone, Wait, WhichKey, WorkError, Years, stars, tone, usual,
};
use solstone_core_bundles_journal::{Bundles, Parts};
use solstone_core_bundles_search::is_in_name;
use solstone_core_import_web::importer_name;
use solstone_core_journal_config::{TimeZone, owner_zone};
use solstone_core_window_catalog::packaged_locale;

use crate::Archive;
use crate::answer::{Answer, Asked, Named, No, code_of, read};
use crate::bring::file_name;
use crate::key::Key;
use crate::owner::Owner;

const PAGE: usize = 200;
const LONGEST_PAGE: usize = 1000;

/// Everything on record, as it is right now.
pub(crate) struct Records {
    pub(crate) asks: Vec<Ask>,
    pub(crate) on_way: Vec<Bundle>,
    pub(crate) saved: Vec<Saved>,
    pub(crate) no_record: Vec<String>,
    pub(crate) ended: BTreeMap<String, Ended>,
    /// The ones that are used.
    pub(crate) places: Vec<KnownPlace>,
    /// The ones that are lost or dead. They count for nothing.
    pub(crate) lost: Vec<KnownPlace>,
    /// All the others that are on record: the ones that are off, and lost ones
    /// with nothing on them.
    pub(crate) unused: Vec<KnownPlace>,
    /// What's being taken out, oldest first.
    pub(crate) outs: Vec<Out>,
    pub(crate) owner: Owner,
    pub(crate) key: Key,
    pub(crate) now: Timestamp,
    /// See [`Archive::twins`].
    pub(crate) twins: Vec<String>,
    /// A drive hasn't answered the work in the background for a while.
    pub(crate) quiet: bool,
    pub(crate) zone: TimeZone,
}

/// What a place has of a bundle that could be brought back from it.
pub(crate) fn whole<'a>(place: &'a KnownPlace, id: &str) -> Option<&'a Held> {
    let held = place.holds.get(id);
    let held = held.filter(|held| held.full && !held.stale)?;
    (!is_locked(place, id)).then_some(held)
}

/// Why the recovery key of now doesn't open a place.
pub(crate) fn reason_of_key(place: &KnownPlace) -> &'static str {
    match place.key.as_ref().map(|key| key.is) {
        Some(WhichKey::Newer) => "newer_key",
        _ => "earlier_key",
    }
}

/// Why nothing goes to a place or comes from it, also when it's plugged in.
pub(crate) fn why_closed(place: &KnownPlace) -> Option<&'static str> {
    match place.has_newer_key() {
        true => Some("newer_key"),
        // One that's half taken back is still the other journal's.
        false => place.is_out_of_reach().then_some("taken_over"),
    }
}

/// The owner's recovery key didn't open what's there of it.
pub(crate) fn is_locked(place: &KnownPlace, id: &str) -> bool {
    place.checks.no_key.iter().any(|no| no == id)
}

/// Where something was brought in from, and the volume that each was on.
#[derive(Clone, Copy)]
struct From<'a> {
    paths: &'a [PathBuf],
    volumes: &'a [Option<String>],
    is_drive: bool,
}

impl From<'_> {
    fn is(&self, other: &From<'_>, has_twin: bool) -> bool {
        // A drive can be somewhere else the next time. With two that say the
        // same of themselves, it's the one that's in the same place.
        if !has_twin && self.drive().is_some() && self.drive() == other.drive() {
            return true;
        }
        let (one, other) = (self.sorted(), other.sorted());
        // One that doesn't say what it is can be the same.
        let is_same = |((path, volume), (of, was)): (&(_, Option<&str>), &(_, Option<&str>))| {
            path == of && volume.zip(*was).is_none_or(|(volume, was)| volume == was)
        };
        one.len() == other.len() && one.iter().zip(&other).all(is_same)
    }

    /// What a whole drive calls itself.
    fn drive(&self) -> Option<&str> {
        let volume = self.volumes.first().filter(|_| self.is_drive)?;
        volume.as_deref()
    }

    fn sorted(&self) -> Vec<(&PathBuf, Option<&str>)> {
        let volumes = self.volumes.iter().map(Option::as_deref);
        let mut all: Vec<_> = self
            .paths
            .iter()
            .zip(volumes.chain(std::iter::repeat(None)))
            .collect();
        all.sort();
        all
    }
}

impl Records {
    pub(crate) fn of(archive: &Archive) -> Answer<Self> {
        let workspace = archive.workspace();
        // In the order that a bundle goes through these, so that none is missed
        // on its way from one to the next.
        let asks: Vec<_> = workspace
            .asks()?
            .into_iter()
            .map(|asked| asked.ask)
            .collect();
        let mut on_way = workspace.list()?;
        let saved = workspace.saved_bundles()?;
        let is_saved = |id: &String| {
            saved.saved.iter().any(|saved| saved.id == *id) || saved.no_record.contains(id)
        };
        on_way.retain(|bundle| !is_saved(&bundle.id));
        let mut known = workspace.known_places()?;
        for place in &mut known {
            let is_it =
                |ask: &Ask| matches!(ask, Ask::TryPlaceAgain { place: of } if *of == place.id);
            if !asks.iter().any(is_it) {
                continue;
            }
            if let Some(key) = &mut place.key {
                key.code = None;
            }
            if let Some(coming) = &mut place.coming {
                (coming.rest, coming.since) = (Rest::Paused(Pause::Stopped), None);
            }
        }
        let (places, lost, unused) = used_and_lost(known, &asks);
        for bundle in &mut on_way {
            // That begins again on another one.
            let is_lost = |saving: &mut Saving| lost.iter().any(|place| place.id == saving.place);
            drop(bundle.saving.take_if(is_lost));
        }
        let (now, zone) = (Timestamp::now(), owner_zone(&archive.journal));
        Ok(Self {
            asks,
            on_way,
            saved: saved.saved,
            no_record: saved.no_record,
            ended: workspace.all_ended()?,
            places,
            lost,
            unused,
            outs: workspace.outs()?,
            owner: Owner::of(&workspace)?,
            key: Key::of(archive, now, &zone)?,
            now,
            twins: archive.twins(),
            quiet: workspace.waits_for_a_drive(),
            zone,
        })
    }

    /// The owner's own day that a time is on.
    pub(crate) fn day(&self, at: &str) -> Option<String> {
        at.parse().ok().map(|at| self.day_of(at))
    }

    pub(crate) fn day_of(&self, at: Timestamp) -> String {
        day(at, &self.zone)
    }

    /// The journal has it for good.
    pub(crate) fn is_saved(&self, id: &str) -> bool {
        self.saved.iter().any(|saved| saved.id == id) || self.no_record.iter().any(|no| no == id)
    }

    fn is_known(&self, id: &str) -> bool {
        self.is_saved(id) || self.on_way.iter().any(|bundle| bundle.id == id)
    }

    /// It's a bundle, or about to be one.
    pub(crate) fn is_there(&self, id: &str) -> bool {
        self.is_known(id) || self.queued().any(|handed| handed.id == id)
    }

    /// What was asked to be brought in, and isn't a bundle yet.
    pub(crate) fn queued(&self) -> impl Iterator<Item = &Handed> {
        self.asks.iter().filter_map(|ask| match ask {
            Ask::TakeOn(handed) if !self.is_known(&handed.id) => Some(handed),
            _ => None,
        })
    }

    /// Whether the owner wants it gone already.
    pub(crate) fn is_going(&self, id: &str) -> bool {
        self.asks.iter().any(|ask| match ask {
            Ask::Stop { bundle } | Ask::Remove { bundle, .. } => bundle == id,
            Ask::TakeOn(handed) => handed.replaces.as_deref() == Some(id),
            _ => false,
        })
    }

    /// Everything there is, newest first, by where it came from.
    fn all_from(&self) -> impl Iterator<Item = (&str, From<'_>)> {
        let queued = self.queued().map(|handed| {
            let own = self.owner.bundles.get(&handed.id);
            let from = From {
                paths: &handed.paths,
                volumes: &handed.volumes,
                is_drive: own.is_some_and(|own| own.from == Some(Looks::Drive)),
            };
            (handed.id.as_str(), from)
        });
        let on_way = self.on_way.iter().map(|bundle| {
            let from = From {
                paths: &bundle.paths,
                volumes: &bundle.volumes,
                is_drive: bundle.from == Looks::Drive,
            };
            (bundle.id.as_str(), from)
        });
        let saved = self.saved.iter().map(|saved| {
            let from = From {
                paths: &saved.paths,
                volumes: &saved.volumes,
                is_drive: saved.from == Looks::Drive,
            };
            (saved.id.as_str(), from)
        });
        let queued = queued.collect::<Vec<_>>().into_iter().rev();
        let all = queued.chain(on_way.rev()).chain(saved.rev());
        all.filter(|(id, _)| !self.is_going(id))
    }

    /// The newest bundle that came from a whole drive.
    pub(crate) fn brought_from(&self, drive: &Path, volume: Option<String>) -> Option<String> {
        self.same_as(&[drive.into()], &[volume], Looks::Drive, |_| true)
    }

    /// The newest one from just there that's good enough. One that was only on
    /// a lost drive has to be brought in again, and so has a damaged one.
    pub(crate) fn same_as(
        &self,
        paths: &[PathBuf],
        volumes: &[Option<String>],
        looks: Looks,
        is_one: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let is_one = |id: &str| is_one(id) && !self.is_to_come_again(id);
        let mut all = self.made_from(paths, volumes, looks).into_iter();
        all.find(|id| is_one(id)).map(str::to_owned)
    }

    /// The ones from just there that were lost with their drive or are damaged,
    /// and nothing was brought in for yet.
    pub(crate) fn to_come_again_from(
        &self,
        paths: &[PathBuf],
        volumes: &[Option<String>],
        looks: Looks,
    ) -> Vec<String> {
        let all = self.made_from(paths, volumes, looks).into_iter();
        let all = all.filter(|id| self.is_to_come_again(id) && self.brought_again(id).is_none());
        all.map(str::to_owned).collect()
    }

    /// Whether it's still on its way in, or came in after this one was handed
    /// over. What was there before can be another file by now.
    pub(crate) fn came_since(&self, id: &str, bundle: &Bundle) -> bool {
        let at = |time: &str| time.parse::<Timestamp>().ok();
        let saved = self.saved.iter().find(|saved| saved.id == id);
        saved.is_none_or(|saved| at(&saved.saved) >= at(&bundle.added))
    }

    /// Everything that came from just there, newest first. Only when nothing
    /// did, it's what came from that drive when it was somewhere else. Any of
    /// those can be from another one that says the same of itself.
    pub(crate) fn made_from(
        &self,
        paths: &[PathBuf],
        volumes: &[Option<String>],
        looks: Looks,
    ) -> Vec<&str> {
        let is_drive = looks == Looks::Drive;
        let this = From {
            paths,
            volumes,
            is_drive,
        };
        let drive = this.drive();
        let is_twin = |drive| self.twins.iter().any(|twin| twin == drive);
        let all = |only_there: bool| -> Vec<&str> {
            let all = self.all_from();
            all.filter_map(|(id, from)| from.is(&this, only_there).then_some(id))
                .collect()
        };
        let there = all(true);
        match there.is_empty() && !drive.is_some_and(is_twin) {
            true => all(false),
            false => there,
        }
    }

    /// The lost drive that it was on, when it's on no other one.
    pub(crate) fn lost_with(&self, id: &str) -> Option<&KnownPlace> {
        let has_it = |place: &&KnownPlace| place.holds.contains_key(id);
        if !self.is_saved(id) || self.places.iter().any(|place| has_it(&place)) {
            return None;
        }
        self.lost.iter().rfind(has_it)
    }

    pub(crate) fn is_lost(&self, id: &str) -> bool {
        self.lost_with(id).is_some()
    }

    /// The last time it was read back, some of it was damaged on every place
    /// that has it. What's there of a lost one nobody knows, and the same goes
    /// for one that couldn't be read because its key or its record is damaged.
    pub(crate) fn is_damaged(&self, id: &str) -> bool {
        let mut held = self.places.iter().filter_map(|place| {
            let held = place.holds.get(id)?;
            Some(!held.full && !held.stale && held.unreadable > 0 && !is_locked(place, id))
        });
        let has_record = self.saved.iter().any(|saved| saved.id == id);
        has_record && held.next().is_some_and(|first| first && held.all(|is| is))
    }

    /// It came from a drive that had no whole list of it, and not one whole file.
    fn has_no_file(&self, id: &str) -> bool {
        let mut saved = self.saved.iter().filter(|saved| saved.id == id);
        saved.any(|saved| saved.no_list.is_some() && saved.files == 0)
    }

    /// Whether another one can stand in for it, when it's brought in again.
    pub(crate) fn is_to_come_again(&self, id: &str) -> bool {
        self.is_lost(id) || self.is_damaged(id) || self.has_no_file(id)
    }

    /// The bundle that was brought in instead of a lost or a damaged one, and
    /// whether a place has all of it by now.
    pub(crate) fn brought_again(&self, id: &str) -> Option<(&str, bool)> {
        let own = self.owner.bundles.iter();
        let all = own.filter(|(new, own)| {
            let is_for_it = own.instead_of.iter().any(|of| of == id);
            is_for_it && self.is_there(new) && !self.is_going(new) && !self.is_to_come_again(new)
        });
        let all = all.map(|(new, _)| (new.as_str(), self.is_whole(new)));
        all.max_by_key(|(_, is_whole)| *is_whole)
    }

    fn is_whole(&self, id: &str) -> bool {
        let mut places = self.places.iter();
        self.is_saved(id) && places.any(|place| whole(place, id).is_some())
    }

    /// The first place that the recovery key of now doesn't open yet.
    pub(crate) fn behind(&self) -> Option<&KnownPlace> {
        self.places.iter().find(|place| place.is_behind())
    }

    /// The colors of a copy, by when it was read back.
    pub(crate) fn tone(&self, place: &KnownPlace, held: &Held) -> Tone {
        match held.stale {
            true => Tone::Red,
            false => tone(self.owner.kind(place), &held.checked, self.now),
        }
    }

    /// Whether nothing of it is on a drive yet, so that it's one and the same
    /// wish when somebody asks again.
    pub(crate) fn is_only_read(&self, id: &str) -> bool {
        self.queued().any(|handed| handed.id == id)
            || self
                .on_way
                .iter()
                .any(|bundle| bundle.id == id && state(bundle) == Stand::Reading)
    }

    /// How many bytes and files the copies of a bundle are worth in stars.
    pub(crate) fn copies(&self, id: &str) -> impl Iterator<Item = (&KnownPlace, DriveKind, Tone)> {
        // Stars say that the recovery key the owner has now is enough.
        let places = self.places.iter().filter(|place| !place.is_behind());
        places.filter_map(move |place| {
            let held = whole(place, id)?;
            let kind = self.owner.kind(place);
            Some((place, kind, tone(kind, &held.checked, self.now)))
        })
    }

    pub(crate) fn stars(&self, id: &str) -> u8 {
        match self.key.counts() {
            true => stars(self.copies(id).map(|(_, kind, tone)| (kind, tone))),
            false => 0,
        }
    }

    /// What a bundle waits for, unless the owner has done something about it.
    pub(crate) fn waits(&self, bundle: &Bundle) -> Option<Waits> {
        let is_on = |ask: &Ask| match ask {
            Ask::GoOn { bundle: on, .. } | Ask::Unlock { bundle: on, .. } => *on == bundle.id,
            _ => false,
        };
        if self.asks.iter().any(is_on) {
            return None;
        }
        let for_key = |why: &'static str, place: &KnownPlace| Waits {
            why,
            place: Some(place.id.clone()),
            ..Waits::default()
        };
        // A save that was tried says that the place isn't there. Nothing here
        // can do anything about it, and plugging it in doesn't either.
        if let Some(saving) = &bundle.saving
            && matches!(saving.rest, Rest::Waiting(Wait::PlaceGone))
            && let Some(place) = self.places.iter().find(|place| place.id == saving.place)
            && let Some(why) = why_closed(place)
        {
            return Some(for_key(why, place));
        }
        waits(bundle).or_else(|| {
            let place = self.waits_for_key(bundle)?;
            Some(for_key(why_closed(place).unwrap_or("new_key"), place))
        })
    }

    /// The place that a bundle would be saved to, if the recovery key of now
    /// opened it and no other journal used it.
    fn waits_for_key(&self, bundle: &Bundle) -> Option<&KnownPlace> {
        if state(bundle) != Stand::Saving {
            return None;
        }
        let goes_to = |place: &&KnownPlace| match &bundle.saving {
            Some(saving) => saving.place == place.id,
            None => true,
        };
        let mut places = self.places.iter().filter(goes_to);
        let is_closed = |place: &KnownPlace| place.is_behind() || place.is_out_of_reach();
        let first = places.next()?;
        (is_closed(first) && places.all(is_closed)).then_some(first)
    }
}

/// The places that are used, and the ones that are lost or dead. That counts
/// from when the owner said it, and the work in the background can still wait
/// for that drive. None at all when nothing is turned on. And all the others.
fn used_and_lost(
    mut all: Vec<KnownPlace>,
    asks: &[Ask],
) -> (Vec<KnownPlace>, Vec<KnownPlace>, Vec<KnownPlace>) {
    for ask in asks {
        if let Ask::Lost { place, at } = ask
            && let Some(place) = all.iter_mut().find(|known| known.id == *place)
        {
            place.lost.get_or_insert_with(|| at.clone());
            place.check = None;
        }
    }
    if all.iter().all(|place| place.off) {
        return (Vec::new(), Vec::new(), all);
    }
    let (mut used, mut lost, mut unused) = (Vec::new(), Vec::new(), Vec::new());
    for place in all {
        match (&place.lost, place.off) {
            (Some(_), _) => lost.push(place),
            (None, false) => used.push(place),
            (None, true) => unused.push(place),
        }
    }
    // With nothing on it, it only matters until there's another.
    let is_over = |place: &mut KnownPlace| place.holds.is_empty() && !used.is_empty();
    unused.extend(lost.extract_if(.., is_over));
    (used, lost, unused)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Stand {
    Queued,
    Refused,
    Reading,
    Saving,
    InArchive,
    /// It was only on a drive that's lost.
    Lost,
    Damaged,
}

fn state(bundle: &Bundle) -> Stand {
    match bundle.rest {
        Rest::Damaged => Stand::Damaged,
        Rest::Listed => Stand::Saving,
        Rest::Paused(_) | Rest::Waiting(_) => Stand::Reading,
    }
}

/// What a bundle waits for, and what the owner can do about it. Stopping it is
/// always possible.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Waits {
    pub(crate) why: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) code: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    names: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) free_up: Option<u64>,
    /// `journal`, or the place that's too full.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) on: Option<String>,
    /// The place to plug in.
    #[serde(skip)]
    pub(crate) place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) left: Option<Left>,
    can: Vec<&'static str>,
}

fn waits(bundle: &Bundle) -> Option<Waits> {
    const AGAIN: &str = "try_again";
    const WITHOUT: &str = "finish_without";
    const OVER: &str = "start_over";
    let (rest, saving) = match (&bundle.rest, &bundle.saving) {
        (Rest::Listed, Some(saving)) => (&saving.rest, Some(saving)),
        (rest, _) => (rest, None),
    };
    let wait = match rest {
        Rest::Waiting(wait) => wait,
        Rest::Paused(Pause::NoRoom { free_up }) => {
            return Some(Waits {
                why: "make_room",
                free_up: Some(*free_up),
                on: Some("journal".to_owned()),
                can: vec![AGAIN],
                ..Waits::default()
            });
        }
        Rest::Paused(Pause::Stopped) | Rest::Listed => return None,
        // All that's left is to stop it.
        Rest::Damaged => {
            return Some(Waits {
                why: "failed",
                code: Some("damaged".to_owned()),
                ..Waits::default()
            });
        }
    };
    let left = saving.and_then(|saving| saving.left.clone());
    let has_id = left.as_ref().is_some_and(|left| left.id.is_some());
    let mut waits = Waits {
        left,
        ..Waits::default()
    };
    (waits.why, waits.can) = match wait {
        Wait::Locked => ("password", vec!["stop"]),
        Wait::UnknownLock => ("unknown_lock", vec!["stop"]),
        Wait::LockedWithOthers { at } => {
            let paths = at.iter().filter_map(|&at| bundle.paths.get(at));
            waits.names = paths.map(|path| last(path)).collect();
            ("locked_with_others", vec!["apart"])
        }
        Wait::UnreadZips { names } => {
            waits.names.clone_from(names);
            ("unread_zips", vec![AGAIN])
        }
        Wait::MissingPart { names } => {
            waits.names.clone_from(names);
            ("missing_part", vec!["add_part", "go_on_without"])
        }
        Wait::SourceGone if saving.is_none() => ("plug_in_source", vec![AGAIN, OVER]),
        Wait::SourceGone if has_id => ("plug_in_source", vec![AGAIN, WITHOUT]),
        Wait::SourceGone => ("plug_in_source", vec![AGAIN]),
        Wait::SourceChanged => ("source_changed", vec![AGAIN, OVER]),
        Wait::PlaceGone => {
            waits.place = saving.map(|saving| saving.place.clone());
            ("plug_in_place", vec![AGAIN])
        }
        Wait::PlaceFailing => ("place_failing", vec![AGAIN]),
        Wait::PlaceFull { free_up } => {
            waits.free_up = Some(*free_up);
            waits.on = saving.map(|saving| saving.place.clone());
            ("make_room", vec![AGAIN])
        }
        Wait::NothingSaved => ("nothing_saved", vec![AGAIN]),
        Wait::CouldNotRead => ("unread_files", vec![AGAIN, WITHOUT]),
        Wait::FoldersClosed => ("closed_folders", vec![WITHOUT, OVER]),
        Wait::Failed { code } => {
            waits.code = Some(code_of(code).to_owned());
            match saving {
                Some(_) => ("failed", vec![AGAIN]),
                None => ("failed", vec![AGAIN, OVER]),
            }
        }
    };
    Some(waits)
}

#[derive(Debug, Serialize)]
struct Group {
    kind: Kind,
    files: u64,
}

/// A bundle in the list.
#[derive(Debug, Serialize)]
pub(crate) struct Row {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<Looks>,
    #[serde(skip_serializing_if = "Option::is_none")]
    service: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) added: String,
    state: Stand,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    needs_you: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stars: Option<u8>,
    bytes: u64,
    files: u64,
    groups: Vec<Group>,
    #[serde(skip_serializing_if = "has_no_years")]
    years: Years,
    problems: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    not_saved: Option<u64>,
    /// Its drive had no whole list of it, so nobody knows what else there was.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    no_list: bool,
    /// The parts of a numbered export that weren't there.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    without_parts: Vec<String>,
    /// For bringing a lost one in again: what it came from, and the new one once
    /// there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    again: Option<String>,
    /// The lost place that it was on.
    #[serde(skip_serializing_if = "Option::is_none")]
    place: Option<String>,
}

fn has_no_years(years: &Years) -> bool {
    years.0.is_empty()
}

/// The day that a time is on there.
pub(crate) fn day(at: Timestamp, zone: &TimeZone) -> String {
    zone.to_datetime(at).date().to_string()
}

/// What a file can have that its owner would call a problem.
fn problems(counts: &Counts) -> BTreeMap<Problem, u64> {
    let all = counts.problems.iter();
    // The same thing opened once is enough, and a system's own is nobody's.
    let real = all.filter(|(why, _)| !matches!(why, Problem::AlreadyOpened | Problem::SystemsOwn));
    real.map(|(why, count)| (*why, *count)).collect()
}

fn groups(counts: &Counts) -> Vec<Group> {
    let all = counts.files.iter();
    let mut groups: Vec<_> = all
        .map(|(kind, files)| Group {
            kind: *kind,
            files: *files,
        })
        .collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.files));
    groups
}

impl Row {
    fn new(id: &str, name: String, state: Stand) -> Self {
        Self {
            id: id.to_owned(),
            name,
            from: None,
            service: None,
            added: String::new(),
            state,
            percent: None,
            needs_you: None,
            stars: None,
            bytes: 0,
            files: 0,
            groups: Vec::new(),
            years: Years::default(),
            problems: 0,
            not_saved: None,
            no_list: false,
            without_parts: Vec::new(),
            source: None,
            again: None,
            place: None,
        }
    }

    fn counting(mut self, counts: &Counts) -> Self {
        self.files = counts.files.values().sum();
        self.groups = groups(counts);
        self.problems = problems(counts).values().sum();
        self.bytes = counts.bytes;
        self
    }
}

/// The importer that takes all of it, if one does.
fn service(parts: Option<&Parts>, own: u64) -> Option<String> {
    let parts = &parts?.parts;
    let first = &parts.first()?.importer;
    let is_all = parts.len() as u64 == own && parts.iter().all(|part| part.around.is_empty());
    (is_all && parts.iter().all(|part| part.importer == *first)).then(|| first.clone())
}

/// Rounded down, so that it's only all when it's all.
fn percent(done: u64, of: u64) -> Option<u64> {
    let percent = u128::from(done) * 100 / u128::from(of).max(1);
    (of > 0).then(|| u64::try_from(percent.min(100)).unwrap_or(100))
}

pub(crate) fn kept_parts(archive: &Archive, id: &str) -> Option<Parts> {
    archive.workspace().kept_parts(id).ok().flatten()
}

impl Records {
    fn on_way_row(&self, archive: &Archive, bundle: &Bundle) -> Row {
        let name = self.owner.bundle_name(&bundle.id, &bundle.name);
        let row = Row::new(&bundle.id, name, state(bundle)).counting(&bundle.counts);
        let saving = bundle.saving.as_ref();
        let parts = kept_parts(archive, &bundle.id);
        Row {
            from: Some(bundle.from),
            service: service(parts.as_ref(), bundle.counts.own),
            added: bundle.added.clone(),
            percent: saving.and_then(|saving| percent(saving.done.bytes, bundle.counts.bytes)),
            needs_you: self.waits(bundle).map(|waits| waits.why),
            without_parts: bundle.as_is.clone(),
            ..row
        }
    }

    fn saved_row(&self, archive: &Archive, saved: &Saved) -> Row {
        let name = self.owner.bundle_name(&saved.id, &saved.name);
        let lost = self.lost_with(&saved.id);
        let is_lost = lost.is_some();
        let state = if is_lost {
            Stand::Lost
        } else {
            Stand::InArchive
        };
        let row = Row::new(&saved.id, name, state).counting(&saved.counts);
        let parts = kept_parts(archive, &saved.id);
        let source = saved.paths.first().filter(|_| is_lost);
        let again = self.brought_again(&saved.id);
        let again = again.filter(|_| self.is_to_come_again(&saved.id));
        Row {
            from: Some(saved.from),
            service: service(parts.as_ref(), saved.files),
            added: saved.added.clone(),
            stars: Some(self.stars(&saved.id)),
            bytes: saved.bytes,
            years: saved.years.clone(),
            not_saved: Some(saved.not_saved),
            no_list: saved.no_list.is_some(),
            without_parts: saved.as_is.clone(),
            source: source.map(|path| last(path)),
            again: again.map(|(new, _)| new.to_owned()),
            place: lost.map(|place| place.id.clone()),
            ..row
        }
    }

    fn queued_row(&self, handed: &Handed) -> Row {
        let own = self.owner.bundles.get(&handed.id);
        let name = self.owner.bundle_name(&handed.id, "");
        Row {
            from: own.and_then(|own| own.from),
            added: own.and_then(|own| own.asked.clone()).unwrap_or_default(),
            ..Row::new(&handed.id, name, Stand::Queued)
        }
    }

    /// The ones that couldn't be taken on, and nobody has seen that yet.
    fn refused(&self) -> impl Iterator<Item = (&String, &Ended)> {
        self.ended.iter().filter(|(id, ended)| {
            let is_asked = self.queued().any(|handed| handed.id == **id);
            ended.ask == "take_on" && ended.instead.is_none() && !self.is_known(id) && !is_asked
        })
    }

    fn refused_row(&self, id: &str, ended: &Ended) -> Row {
        let own = self.owner.bundles.get(id);
        Row {
            from: own.and_then(|own| own.from),
            added: ended.at.clone(),
            ..Row::new(id, self.owner.bundle_name(id, ""), Stand::Refused)
        }
    }

    /// Oldest first. One that another is about to be instead of isn't there.
    pub(crate) fn rows(&self, archive: &Archive) -> Vec<Row> {
        let asked = self.asks.iter().filter_map(|ask| match ask {
            Ask::TakeOn(handed) => handed.replaces.as_deref(),
            _ => None,
        });
        let replaced: HashSet<_> = asked.collect();
        let saved = self
            .saved
            .iter()
            .map(|saved| self.saved_row(archive, saved));
        let on_way = self
            .on_way
            .iter()
            .map(|bundle| self.on_way_row(archive, bundle));
        let refused = self
            .refused()
            .map(|(id, ended)| self.refused_row(id, ended));
        let mut rows: Vec<_> = saved.chain(on_way).chain(refused).collect();
        rows.sort_by(|a, b| (&a.added, &a.id).cmp(&(&b.added, &b.id)));
        rows.extend(self.queued().map(|handed| self.queued_row(handed)));
        rows.retain(|row| !replaced.contains(row.id.as_str()));
        rows
    }
}

/// Which part of a list somebody wants.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub(crate) struct Page {
    #[serde(default)]
    pub(crate) after: usize,
    limit: Option<usize>,
}

impl Page {
    pub(crate) fn new(after: usize, limit: Option<usize>) -> Self {
        Self { after, limit }
    }

    pub(crate) fn limit(self) -> usize {
        self.limit.unwrap_or(PAGE).clamp(1, LONGEST_PAGE)
    }

    /// This part, and where the next one starts.
    pub(crate) fn of<T>(self, all: Vec<T>) -> (Vec<T>, Option<usize>) {
        let end = self.after.saturating_add(self.limit());
        let next = (end < all.len()).then_some(end);
        let part = all.into_iter().skip(self.after).take(self.limit());
        (part.collect(), next)
    }

    /// The same for the files right in a folder, with the folders in it.
    fn in_folder(self, all: &[String], folder: Option<&str>) -> Value {
        let (folders, files) = in_folder(all, folder.unwrap_or_default());
        let (files, next) = self.of(files);
        let folders = folders.into_iter();
        let folders = folders.map(|(folder, files)| json!({"in": folder, "files": files}));
        let folders: Vec<_> = folders.collect();
        with_next(json!({"folders": folders, "files": files}), next)
    }
}

pub(crate) fn with_next(mut out: Value, next: Option<usize>) -> Value {
    if let Some(next) = next {
        out["next"] = next.into();
    }
    out
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct Which {
    state: Option<String>,
    from: Option<Looks>,
    service: Option<String>,
    needs_you: Option<String>,
    under_five: Option<String>,
    q: Option<String>,
    sort: Option<String>,
    after: Option<usize>,
    limit: Option<usize>,
}

impl Which {
    fn has(&self, row: &Row, states: Option<&[Stand]>) -> bool {
        let is_set = |said: &Option<String>| said.as_deref() == Some("1");
        states.is_none_or(|states| states.contains(&row.state))
            && (self.from.is_none() || row.from == self.from)
            && (self.service.is_none() || row.service == self.service)
            && (!is_set(&self.needs_you) || row.needs_you.is_some())
            && (!is_set(&self.under_five) || row.is_under_five())
            && is_in_name(self.q.as_deref().unwrap_or_default(), &row.name)
    }

    fn states(&self) -> Answer<Option<Vec<Stand>>> {
        let said = self.state.as_deref().map(|states| {
            let state = |state: &str| serde_json::from_value(state.into()).map_err(|_| No::wrong());
            states.split(',').map(state).collect()
        });
        said.transpose()
    }
}

impl Row {
    fn is_under_five(&self) -> bool {
        self.stars.is_some_and(|stars| stars < 5)
    }
}

pub(crate) async fn all(
    State(archive): State<Arc<Archive>>,
    Asked(which): Asked<Which>,
    headers: HeaderMap,
) -> Response {
    let locale = locale(&headers);
    read(archive, move |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let mut rows = records.rows(archive);
        rows.reverse();
        let counts = counts(&rows, locale);
        let states = which.states()?;
        rows.retain(|row| which.has(row, states.as_deref()));
        match which.sort.as_deref() {
            None | Some("added") => {}
            Some("name") => rows.sort_by_cached_key(|row| row.name.to_lowercase()),
            Some("size") => rows.sort_by_key(|row| std::cmp::Reverse(row.bytes)),
            // Those that say nothing about that come last.
            Some("years") => rows.sort_by_key(|row| {
                let first = row.years.0.keys().next().copied();
                (first.is_none(), first)
            }),
            Some(_) => return Err(No::wrong()),
        }
        let found = rows.len();
        let page = Page::new(which.after.unwrap_or(0), which.limit);
        let (rows, next) = page.of(rows);
        let no_record: Vec<_> = records
            .no_record
            .iter()
            .map(|id| records.without_a_record(id))
            .collect();
        let mut out = json!({
            "bundles": rows, "found": found, "counts": counts, "no_record": no_record,
        });
        let unlisted = records
            .still_unlisted()
            .filter(|place| place.reading.is_some() && !place.unlisted.is_empty());
        let unlisted = unlisted.map(|place| {
            let name = records.owner.place_name(place);
            json!({"place": place.id, "name": name, "count": place.unlisted.len()})
        });
        let unlisted: Vec<_> = unlisted.collect();
        if !unlisted.is_empty() {
            out["unlisted"] = unlisted.into();
        }
        Ok(with_next(out, next))
    })
    .await
}

/// The language that a page is in.
const LOCALE: &str = "x-solstone-locale";

pub(crate) fn locale(headers: &HeaderMap) -> &'static str {
    let said = headers.get(LOCALE).and_then(|said| said.to_str().ok());
    packaged_locale(said)
}

/// What the import page calls them.
pub(crate) fn importer_names<'a>(
    locale: &str,
    importers: impl Iterator<Item = &'a String>,
) -> BTreeMap<&'a String, String> {
    let named = |id: &'a String| Some((id, importer_name(locale, id)?));
    importers.filter_map(named).collect()
}

fn counts(rows: &[Row], locale: &str) -> Value {
    let (mut from, mut service, mut state) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let named = |value: Value| value.as_str().unwrap_or_default().to_owned();
    for row in rows {
        *state.entry(named(json!(row.state))).or_insert(0_u64) += 1;
        if let Some(looks) = row.from {
            *from.entry(named(json!(looks))).or_insert(0_u64) += 1;
        }
        if let Some(name) = &row.service {
            *service.entry(name.clone()).or_insert(0_u64) += 1;
        }
    }
    let services = importer_names(locale, service.keys());
    json!({
        "all": rows.len(), "from": from, "service": service, "services": services, "state": state,
        "needs_you": rows.iter().filter(|row| row.needs_you.is_some()).count(),
        "under_five": rows.iter().filter(|row| row.is_under_five()).count(),
    })
}

pub(crate) async fn one(State(archive): State<Arc<Archive>>, Named(id): Named<String>) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        Records::of(archive)?.one(archive, &id)
    })
    .await
}

impl Records {
    /// Why there's no such bundle, with the one to show instead.
    pub(crate) fn no_such(&self, id: &str) -> No {
        let no = No::missing("no_such_bundle");
        let tried = self.ended.get(id).and_then(|ended| ended.instead.clone());
        let mut on_way = self.on_way.iter();
        let by = on_way.find(|new| new.replaces.as_deref() == Some(id));
        match tried.or_else(|| by.map(|new| new.id.clone())) {
            Some(instead) => no.and("instead", instead),
            None => no,
        }
    }

    /// The journal's own record of it is damaged. All that's left to say is what
    /// the owner calls it, if they ever gave it a name.
    fn without_a_record(&self, id: &str) -> Value {
        let name = self.owner.bundle_name(id, "");
        let mut shown = json!({"id": id, "name": name, "state": Stand::Damaged});
        if let Some(place) = self.lost_with(id) {
            shown["lost"] = true.into();
            shown["place"] = place.id.clone().into();
        }
        shown
    }

    fn one(&self, archive: &Archive, id: &str) -> Answer<Value> {
        let (row, more) = if let Some(saved) = self.saved.iter().find(|saved| saved.id == id) {
            (
                self.saved_row(archive, saved),
                self.about_saved(archive, saved)?,
            )
        } else if let Some(bundle) = self.on_way.iter().find(|bundle| bundle.id == id) {
            (self.on_way_row(archive, bundle), self.about_on_way(bundle))
        } else if let Some(handed) = self.queued().find(|handed| handed.id == id) {
            (self.queued_row(handed), Map::new())
        } else if let Some((_, ended)) = self.refused().find(|(of, _)| *of == id) {
            (self.refused_row(id, ended), Map::new())
        } else if self.no_record.iter().any(|no| no == id) {
            return Ok(self.without_a_record(id));
        } else {
            return Err(self.no_such(id));
        };
        let mut out = json!(row);
        let all = out.as_object_mut().expect("a row has fields");
        all.extend(more);
        let is_kept = |ask: &Ask| matches!(ask, Ask::Stop { bundle } if bundle == id);
        if self.asks.iter().any(is_kept) {
            all.insert("stopping".into(), true.into());
        }
        if self
            .asks
            .iter()
            .any(|ask| matches!(ask, Ask::Remove { bundle, .. } if bundle == id))
        {
            all.insert("removing".into(), true.into());
        }
        if let Some(Ended {
            ask,
            at,
            code: Some(code),
            file,
            ..
        }) = self.ended.get(id)
        {
            let mut last = json!({"ask": ask, "code": code_of(code), "at": at});
            if let Some(file) = file {
                last["file"] = (*file).into();
                let parts = kept_parts(archive, id);
                let parts = parts.iter().flat_map(|parts| &parts.parts);
                if let Some(part) = parts.into_iter().find(|part| part.file == *file) {
                    last["name"] = file_name(&part.path).into();
                }
            }
            all.insert("last".into(), last);
        }
        Ok(out)
    }

    fn about_on_way(&self, bundle: &Bundle) -> Map<String, Value> {
        let mut out = about(&bundle.counts, bundle.left_out_journal, &bundle.as_is);
        let keep = json!({"is": "keep", "why": "not_saved"});
        out.insert("original".into(), keep);
        let waits = self.waits(bundle);
        let is_busy = bundle.reading || bundle.saving.as_ref().is_some_and(|saving| saving.now);
        if self.quiet && is_busy {
            out.insert("quiet".into(), true.into());
        }
        let of = json!({"files": bundle.counts.own, "bytes": bundle.counts.bytes});
        if state(bundle) == Stand::Reading {
            // How much there is can't be known before all of it was seen.
            let mut reading = json!({"done": of});
            if let Some(waits) = waits {
                reading["waits"] = json!(waits);
            }
            out.insert("reading".into(), reading);
            return out;
        }
        let Some(saving) = &bundle.saving else {
            if let Some(waits) = waits {
                let done = json!({"files": 0, "bytes": 0});
                let saving = json!({
                    "place": waits.place, "done": done, "of": of, "waits": waits,
                });
                out.insert("saving".into(), saving);
            }
            return out;
        };
        let done = json!({"files": saving.done.files, "bytes": saving.done.bytes});
        let places = self.places.iter().map(|place| {
            let mut shown = self.named_place(place);
            let is_it = place.id == saving.place;
            match &waits {
                Some(waits) if is_it => {
                    shown["state"] = "waiting".into();
                    shown["why"] = waits.why.into();
                }
                _ => shown["state"] = "saving".into(),
            }
            if is_it {
                (shown["done"], shown["of"]) = (done.clone(), of.clone());
            }
            shown
        });
        out.insert("places".into(), places.collect());
        let mut saving = json!({"place": saving.place, "done": done, "of": of});
        if let Some(waits) = waits {
            saving["waits"] = json!(waits);
        }
        out.insert("saving".into(), saving);
        out
    }

    pub(crate) fn named_place(&self, place: &KnownPlace) -> Value {
        json!({"place": place.id, "name": self.owner.place_name(place), "there": place.there})
    }

    fn about_saved(&self, archive: &Archive, saved: &Saved) -> Answer<Map<String, Value>> {
        let mut out = about(&saved.counts, saved.left_out_journal, &saved.as_is);
        let workspace = archive.workspace();
        out.insert("original".into(), self.original(saved));
        out.insert("shown".into(), json!(saved.shown));
        if let Some(password) = self.password_of(archive, &saved.id) {
            out.insert("password".into(), password);
        }
        out.insert("no_text".into(), json!(saved.nothing.no_text));
        out.insert("no_preview".into(), json!(saved.nothing.no_preview));
        let mut places = Vec::new();
        for place in &self.places {
            let mut shown = self.named_place(place);
            let Some(held) = place.holds.get(&saved.id) else {
                // Nothing can bring a lost one there.
                if !self.is_lost(&saved.id) {
                    shown["state"] = "waiting".into();
                    places.push(shown);
                }
                continue;
            };
            shown["state"] = "saved".into();
            shown["since"] = saved.saved.clone().into();
            shown["tone"] = json!(self.tone(place, held));
            if let Some(key) = place.key.as_ref().filter(|_| place.is_behind()) {
                shown["key"] = json!(key.is);
            }
            if !held.stale {
                shown["checked"] = self.day(&held.checked).into();
            }
            if !held.full && !held.stale {
                let unreadable = match workspace.unreadable_files(&saved.id, &place.id) {
                    Ok(files) => files.len(),
                    Err(_) => 0,
                };
                shown["unreadable"] = unreadable.into();
            }
            places.push(shown);
        }
        for place in self.lost.iter() {
            if place.holds.contains_key(&saved.id) {
                let mut shown = self.named_place(place);
                shown["state"] = "lost".into();
                shown["since"] = place.lost.clone().into();
                places.push(shown);
            }
        }
        out.insert("places".into(), places.into());
        if let Some(parts) = kept_parts(archive, &saved.id) {
            let imports = Bundles::new(archive.journal.clone(), &workspace).imports()?;
            let is_in = |part: &&solstone_core_bundles_journal::Part| {
                let from = Some((saved.id.clone(), part.file));
                imports.iter().any(|import| import.from == from)
            };
            let imported = parts.parts.iter().filter(is_in).count();
            out.insert(
                "parts".into(),
                json!({"count": parts.parts.len(), "imported": imported}),
            );
        }
        Ok(out)
    }

    /// Whether the original can go. It can only be let go of with five stars.
    pub(crate) fn original(&self, saved: &Saved) -> Value {
        let is_hurt = |why: &Problem| {
            matches!(
                why,
                Problem::Damaged | Problem::CouldNotRead | Problem::Changed
            )
        };
        // Without its list, nobody knows what else there was.
        let is_missing = saved.no_list.is_some()
            || saved.not_saved > 0
            || saved.counts.closed > 0
            || saved.counts.problems.keys().any(is_hurt);
        let mut copies = self.copies(&saved.id).peekable();
        let holds_it = |place: &&KnownPlace| place.holds.contains_key(&saved.id);
        let behind = self.behind().filter(holds_it);
        let why = if self.is_lost(&saved.id) {
            "only_on_lost"
        } else if is_missing {
            "files_missing"
        } else if !self.key.counts() {
            "key_untested"
        } else if self.key.is_to_be_done_again {
            "key_again"
        } else if let Some(place) = behind.filter(|_| copies.peek().is_none()) {
            reason_of_key(place)
        } else if copies.peek().is_none()
            && self.places.iter().any(|on| on.taken_over && holds_it(&on))
        {
            "taken_over"
        } else if copies.peek().is_none() || copies.any(|(_, _, tone)| tone == Tone::Red) {
            "not_checked"
        } else if self.stars(&saved.id) < 5 {
            "only_place"
        } else {
            return json!({"is": "let_go"});
        };
        json!({"is": "keep", "why": why})
    }
}

fn about(counts: &Counts, left_out_journal: bool, as_is: &[String]) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("problems".into(), json!(problems(counts)));
    out.insert("closed_folders".into(), counts.closed.into());
    out.insert("left_out_journal".into(), left_out_journal.into());
    out.insert("without_parts".into(), json!(as_is));
    out
}

/// What a save couldn't read, or what a saved bundle was finished without.
pub(crate) async fn left(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(page): Asked<Page>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let workspace = archive.workspace();
        // One more than that says whether there's more.
        let limit = page.limit() + 1;
        let mut left: Vec<Value> = if workspace.is_finished(&id) {
            let left = workspace.went_without(&id, page.after, limit)?.into_iter();
            left.map(|left| json!({"name": left.entry.path, "what": left.entry.what}))
                .collect()
        } else {
            let left = match workspace.left(&id, page.after, limit) {
                Err(solstone_core_bundles::WorkError::NoSuchBundle) => {
                    return Err(Records::of(archive)?.no_such(&id));
                }
                left => left?.into_iter(),
            };
            let named = left.map(|left| {
                let mut out = json!({"name": left.path, "what": left.what});
                if let Some(file) = left.file {
                    out["file"] = file.into();
                }
                if let Some(why) = left.why {
                    out["why"] = json!(why);
                }
                out
            });
            named.collect()
        };
        let next = (left.len() == limit).then_some(page.after + page.limit());
        left.truncate(page.limit());
        Ok(with_next(json!({"left": left}), next))
    })
    .await
}

#[derive(Debug, Deserialize)]
pub(crate) struct On {
    place: String,
    r#in: Option<String>,
    #[serde(default)]
    after: usize,
    limit: Option<usize>,
}

/// The files that a place couldn't give back, folder by folder.
pub(crate) async fn unreadable(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(on): Asked<On>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let files = archive.workspace().unreadable_files(&id, &on.place)?;
        let page = Page::new(on.after, on.limit);
        Ok(page.in_folder(&files, on.r#in.as_deref()))
    })
    .await
}

#[derive(Debug, Deserialize)]
pub(crate) struct In {
    r#in: Option<String>,
    #[serde(default)]
    after: usize,
    limit: Option<usize>,
}

/// The files of a lost or damaged bundle that the one instead of it hasn't got.
pub(crate) async fn not_in_it(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(asked): Asked<In>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let again = records.brought_again(&id);
        let again = again.filter(|(_, is_whole)| *is_whole && records.is_to_come_again(&id));
        let (again, _) = again.ok_or_else(|| No::now("not_lost"))?;
        let files = archive.lacking(&records, &id, again)?;
        let files = files.ok_or(WorkError::Damaged)?;
        let page = Page::new(asked.after, asked.limit);
        Ok(page.in_folder(&files, asked.r#in.as_deref()))
    })
    .await
}

impl Archive {
    /// The files of such a one that the one instead of it has nowhere. None
    /// when the record of either is damaged, or when its drive had no whole list
    /// of it, because nobody can tell then.
    pub(crate) fn lacking(
        &self,
        records: &Records,
        id: &str,
        other: &str,
    ) -> Answer<Option<Arc<Vec<String>>>> {
        /// This many names are kept.
        const MOST: usize = 500_000;
        let mut saved = records.saved.iter().filter(|saved| saved.id == id);
        if saved.any(|saved| saved.no_list.is_some()) {
            return Ok(None);
        }
        let both = (id.to_owned(), other.to_owned());
        // Whoever comes while it's worked out has it right after.
        let known = self.lacking.lock();
        let mut known = known.unwrap_or_else(PoisonError::into_inner);
        if let Some(files) = known.get(&both) {
            return Ok(Some(Arc::clone(files)));
        }
        // With all the others that it's instead of, it takes hardly longer.
        let own = records.owner.bundles.get(other).into_iter();
        let all = own.flat_map(|own| own.instead_of.iter());
        let is_new = |of: &&String| !known.contains_key(&((*of).clone(), other.to_owned()));
        let all = all.filter(|of| records.is_to_come_again(of)).filter(is_new);
        let all: Vec<_> = all.cloned().collect();
        let found = match self.workspace().not_in(&all, other) {
            Err(WorkError::Damaged) => return Ok(None),
            found => found?,
        };
        if known.values().map(|files| files.len()).sum::<usize>() > MOST {
            known.clear();
        }
        for (of, files) in found {
            known.insert((of, other.to_owned()), Arc::new(files));
        }
        Ok(known.get(&both).cloned())
    }
}

/// The folders right in this one with how many there are at any depth, and the
/// files right in it. All of them by their whole path.
fn in_folder(all: &[String], folder: &str) -> (BTreeMap<String, u64>, Vec<String>) {
    let (mut folders, mut files) = (BTreeMap::new(), Vec::new());
    for path in all {
        let inside = match folder {
            "" => Some(path.as_str()),
            folder => path
                .strip_prefix(folder)
                .and_then(|rest| rest.strip_prefix('/')),
        };
        let Some(inside) = inside else { continue };
        match inside.split_once('/') {
            Some((name, _)) => {
                let end = path.len() - inside.len() + name.len();
                *folders.entry(path[..end].to_owned()).or_insert(0) += 1;
            }
            None => files.push(path.clone()),
        }
    }
    (folders, files)
}

/// The last part of a path.
pub(crate) fn last(path: &Path) -> String {
    let whole = usual(path);
    let name = path.file_name().unwrap_or(whole.as_os_str());
    name.to_string_lossy().into_owned()
}

/// A drive among others. On Windows it has a letter too, and that's how people
/// tell two with one name apart.
pub(crate) fn in_list(name: &str, drive: &Path) -> String {
    let top = usual(drive);
    let letter = top.to_str().and_then(|top| top.strip_suffix(r":\"));
    match letter.filter(|letter| cfg!(windows) && !name.starts_with(&format!("{letter}:"))) {
        Some(letter) => format!("{name} ({letter}:)"),
        None => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_folder_lacks() {
        let all = ["a.txt", "b/c/d.txt", "b/e.txt", "bb/f.txt"].map(str::to_owned);
        let (folders, files) = in_folder(&all, "");
        let expected = [("b".to_owned(), 2), ("bb".to_owned(), 1)];
        assert_eq!(folders, BTreeMap::from(expected));
        assert_eq!(files, ["a.txt"]);
        let (folders, files) = in_folder(&all, "b");
        assert_eq!(folders, BTreeMap::from([("b/c".to_owned(), 1)]));
        assert_eq!(files, ["b/e.txt"]);
    }

    #[test]
    fn a_part_of_a_list() {
        let page = |after, limit| Page {
            after,
            limit: Some(limit),
        };
        let all = || vec![1, 2, 3, 4, 5];
        assert_eq!(page(0, 2).of(all()), (vec![1, 2], Some(2)));
        assert_eq!(page(3, 2).of(all()), (vec![4, 5], None));
        assert_eq!(page(9, 2).of(all()), (vec![], None));
        // Nobody gets nothing forever.
        assert_eq!(page(0, 0).of(all()), (vec![1], Some(1)));
    }

    #[test]
    fn all_is_only_all() {
        assert_eq!(percent(0, 0), None);
        assert_eq!(percent(999, 1000), Some(99));
        assert_eq!(percent(1000, 1000), Some(100));
        assert_eq!(percent(u64::MAX, u64::MAX), Some(100));
    }

    #[test]
    fn the_same_source() {
        let (one, other) = ([PathBuf::from("/a")], [PathBuf::from("/b")]);
        let (none, x, y) = ([None], [Some("x".to_owned())], [Some("y".to_owned())]);
        fn from<'a>(
            paths: &'a [PathBuf],
            volumes: &'a [Option<String>],
            is_drive: bool,
        ) -> From<'a> {
            From {
                paths,
                volumes,
                is_drive,
            }
        }
        assert!(from(&one, &none, false).is(&from(&one, &none, false), false));
        assert!(from(&one, &x, false).is(&from(&one, &none, false), false));
        // Another stick is in the same place now.
        assert!(!from(&one, &x, true).is(&from(&one, &y, true), false));
        // The same one is somewhere else now.
        assert!(from(&one, &x, true).is(&from(&other, &x, true), false));
        assert!(!from(&one, &x, true).is(&from(&other, &x, false), false));
        assert!(!from(&one, &none, true).is(&from(&other, &none, true), false));
        // With two that say the same, it's only the one that's where it was.
        assert!(!from(&one, &x, true).is(&from(&other, &x, true), true));
        assert!(from(&one, &x, true).is(&from(&one, &x, true), true));
        let (ab, ba) = (
            ["/a", "/b"].map(PathBuf::from),
            ["/b", "/a"].map(PathBuf::from),
        );
        assert!(from(&ab, &[], false).is(&from(&ba, &[], false), false));
        assert!(!from(&ab, &[], false).is(&from(&one, &[], false), false));
        // Each of them has to be on the one it was on.
        let on = |a: &str, b: &str| [Some(a.to_owned()), Some(b.to_owned())];
        assert!(from(&ab, &on("x", "y"), false).is(&from(&ba, &on("y", "x"), false), false));
        assert!(!from(&ab, &on("x", "y"), false).is(&from(&ab, &on("x", "z"), false), false));
    }

    /// Two cards from one camera. Each was brought in, and then the drive that
    /// both bundles were on is fine.
    #[test]
    fn two_that_say_the_same() {
        let from = |id: &str, top: &str| Saved {
            from: Looks::Drive,
            paths: vec![top.into()],
            volumes: vec![Some("a card".into())],
            ..crate::strip::tests::bundle(id, 100)
        };
        let mut all = crate::strip::tests::records(&[], Vec::new());
        all.saved = vec![from("one", "/one"), from("two", "/two")];
        let from = |all: &Records, top: &str| {
            let card = Some("a card".to_owned());
            all.brought_from(Path::new(top), card)
        };
        // Alone, each is still the one that was there, and anywhere else it can
        // be either.
        for there in [Vec::new(), vec!["a card".to_owned()]] {
            all.twins = there;
            assert_eq!(from(&all, "/one").as_deref(), Some("one"));
            assert_eq!(from(&all, "/two").as_deref(), Some("two"));
            let is_known = all.twins.is_empty();
            let other = from(&all, "/other");
            assert_eq!(other.as_deref(), is_known.then_some("two"));
        }
        // A damaged one isn't the other card's. That one has nothing to do with
        // what's brought in for it.
        all.twins.clear();
        let kind = solstone_core_bundles::DriveKind::External;
        let mut place = crate::strip::tests::drive("p", kind, 1, &["one", "two"]);
        let again = |all: &Records, top: &str| {
            let card = [Some("a card".to_owned())];
            all.to_come_again_from(&[top.into()], &card, Looks::Drive)
        };
        for damaged in [&["two"][..], &["one", "two"]] {
            for id in damaged {
                let held = place.holds.get_mut(*id).unwrap();
                (held.full, held.unreadable) = (false, 10);
            }
            all.places = vec![place.clone()];
            assert_eq!(from(&all, "/two"), None);
            assert_eq!(again(&all, "/two"), ["two"]);
            let is_one = damaged.contains(&"one");
            assert_eq!(from(&all, "/one").is_none(), is_one);
            assert_eq!(again(&all, "/one").len(), usize::from(is_one));
        }
    }
}
