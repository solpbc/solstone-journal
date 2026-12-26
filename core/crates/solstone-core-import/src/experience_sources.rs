// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which recordings a kept Experience was made from, and what became of them.
//!
//! The trash keeps a copy of each Experience a deleted recording was part of.
//! That copy can hold words from other recordings, and one of those can be
//! deleted, or erased for good, while the copy waits. So the copy says which
//! recordings it was made from, and when it comes back each of them is looked
//! up where it was.
//!
//! Only the marker a removal leaves is proof that a recording is gone. A place
//! that is empty, a marker that can't be read, a recording the copy can't name
//! and a time two recordings share all say nothing, and the words stay.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_facets::{
    ActivityRef, ExperienceLosses, ExperienceRecord, STREAMLESS_REF_STREAM,
};
use solstone_core_format::segment::segment_key;
use solstone_core_journal_io::DEFAULT_STREAM;
use solstone_core_retention::layout::{parse_segment_rel, segment_rel};
use solstone_core_retention::receipt::Target;
use solstone_core_retention::tombstone::TOMBSTONE_NAME;
use solstone_core_segment::{
    NamedSegmentState, OwnerDeletionState, classify_named_segment_state,
    is_activity_producing_named_stream, owner_deletion_state, stream_segment_dir,
};
use solstone_core_trash::State;

use crate::email_delete::EMAIL_STREAM;

/// The recordings one Experience was made from, as the trash keeps them beside
/// its copy. Recordings are chronicle-relative, as detections name them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Sources {
    facet: String,
    anchor_day: String,
    id: String,
    /// What each activity it links was over.
    over: Vec<Over>,
    /// Recordings earlier deletes had taken out of it, and that weren't back:
    /// it no longer links them, and its words can still be theirs.
    left: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Over {
    activity: ActivityRef,
    recordings: BTreeSet<String>,
    /// Whether that is every recording it was over: one that couldn't be told
    /// from another isn't listed.
    complete: bool,
}

/// What emails deleted since the copy was kept had given an Experience in it. The segment
/// of one can still be there, with another email in it, so nothing else tells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LostSince {
    facet: String,
    anchor_day: String,
    id: String,
    refs: BTreeSet<String>,
    activities_gone: BTreeSet<ActivityRef>,
    activities_narrowed: BTreeSet<ActivityRef>,
}

impl LostSince {
    pub(crate) fn new(record: &ExperienceRecord, lost: ExperienceLosses) -> Self {
        let (facet, anchor_day, id) = key_of(record);
        Self {
            facet,
            anchor_day,
            id,
            refs: lost.refs,
            activities_gone: lost.activities_gone,
            activities_narrowed: lost.activities_narrowed,
        }
    }
}

/// An Experience's place: its facet, anchor day and id.
type Key = (String, String, String);

fn key_of(record: &ExperienceRecord) -> Key {
    (
        record.primary_facet.clone(),
        record.anchor_day.clone(),
        record.id.clone(),
    )
}

/// Where a recording is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// In the journal.
    Here,
    /// Removed, and not on its way back.
    Gone,
    /// Removed, and its item is being recovered.
    Returning,
    /// Nothing says where it went.
    Unknown,
}

type Recording = (String, String, String);

fn recording(name: &str) -> Option<Recording> {
    parse_segment_rel(&format!("chronicle/{name}"))
}

fn name_of(day: &str, stream: &str, dir: &str) -> String {
    let rel = segment_rel(day, stream, dir);
    rel.strip_prefix("chronicle/").unwrap_or(&rel).to_owned()
}

fn key(dir: &str) -> String {
    segment_key(dir).unwrap_or_else(|| dir.to_owned())
}

fn is_a_file(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|kind| kind.is_file())
}

/// Items found recovering. One only goes on to be recovered, so what is found
/// once holds for the whole of an owner's act.
#[derive(Debug, Default)]
pub(crate) struct Recovering(RefCell<BTreeSet<String>>);

impl Recovering {
    fn holds(&self, journal: &Path, item: &str) -> bool {
        if self.0.borrow().contains(item) {
            return true;
        }
        let found = matches!(
            solstone_core_trash::item(journal, item),
            Ok(Some(found)) if found.state == State::Attaching
        );
        if found {
            self.0.borrow_mut().insert(item.to_owned());
        }
        found
    }
}

/// Where recordings are, as one step of a delete or a recover finds them. Each
/// stream's folders are listed once, by time key: a record names a recording by
/// its key, and its folder's name can carry more than that. So can a file beside
/// it, such as its lock, which is no recording.
pub(crate) struct Places<'a> {
    journal: &'a Path,
    /// The item being recovered, if one is: what of it isn't back isn't coming.
    own: Option<&'a str>,
    recovering: &'a Recovering,
    folders: RefCell<BTreeMap<(String, String), Rc<Folders>>>,
    streams: RefCell<BTreeMap<String, Rc<Vec<String>>>>,
    live: RefCell<BTreeMap<Recording, bool>>,
    /// Markers that are there and can't be read.
    damaged: RefCell<BTreeSet<String>>,
}

#[derive(Default)]
struct Folders {
    by_key: BTreeMap<String, Vec<String>>,
    unreadable: bool,
}

impl<'a> Places<'a> {
    pub(crate) fn new(journal: &'a Path, own: Option<&'a str>, recovering: &'a Recovering) -> Self {
        Self {
            journal,
            own,
            recovering,
            folders: RefCell::default(),
            streams: RefCell::default(),
            live: RefCell::default(),
            damaged: RefCell::default(),
        }
    }

    fn folders(&self, day: &str, stream: &str) -> Rc<Folders> {
        let at = (day.to_owned(), stream.to_owned());
        if let Some(found) = self.folders.borrow().get(&at) {
            return Rc::clone(found);
        }
        let mut found = Folders::default();
        // The parent of any segment of the stream, wherever the day keeps it.
        let any = stream_segment_dir(self.journal, day, stream, "000000_0");
        match any.parent().map(std::fs::read_dir) {
            Some(Ok(entries)) => {
                for entry in entries {
                    let Ok(entry) = entry else {
                        found.unreadable = true;
                        continue;
                    };
                    let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                        continue;
                    };
                    if is_a_file(&entry) {
                        continue;
                    }
                    if let Some(key) = segment_key(&name) {
                        found.by_key.entry(key).or_default().push(name);
                    }
                }
            }
            Some(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
            _ => found.unreadable = true,
        }
        let found = Rc::new(found);
        self.folders.borrow_mut().insert(at, Rc::clone(&found));
        found
    }

    /// The day's streams that activities are made from.
    fn activity_streams(&self, day: &str) -> Rc<Vec<String>> {
        if let Some(found) = self.streams.borrow().get(day) {
            return Rc::clone(found);
        }
        let mut found: Vec<String> = std::fs::read_dir(self.journal.join("chronicle").join(day))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| !is_a_file(entry))
            .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
            .filter(|name| segment_key(name).is_none())
            .filter(|name| is_activity_producing_named_stream(self.journal, name))
            .collect();
        found.sort();
        let found = Rc::new(found);
        self.streams
            .borrow_mut()
            .insert(day.to_owned(), Rc::clone(&found));
        found
    }

    /// Whether a live folder of the stream has this time. A failed read counts
    /// as one, so nothing is taken for gone on it.
    fn live_at(&self, day: &str, stream: &str, key: &str) -> bool {
        let at = (day.to_owned(), stream.to_owned(), key.to_owned());
        if let Some(found) = self.live.borrow().get(&at) {
            return *found;
        }
        let folders = self.folders(day, stream);
        let found = folders.unreadable
            || folders.by_key.get(key).into_iter().flatten().any(|dir| {
                let dir = stream_segment_dir(self.journal, day, stream, dir);
                dir.is_dir()
                    && !matches!(
                        owner_deletion_state(&dir),
                        Ok(state) if state != OwnerDeletionState::Live
                    )
            });
        self.live.borrow_mut().insert(at, found);
        found
    }

    /// What the marker in one folder says.
    fn marked(&self, day: &str, stream: &str, dir: &str) -> Place {
        let marker = stream_segment_dir(self.journal, day, stream, dir).join(TOMBSTONE_NAME);
        let kind = match std::fs::symlink_metadata(&marker) {
            Ok(found) => found.file_type(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Place::Unknown,
            Err(_) => return self.damaged(day, stream, dir),
        };
        let body = kind
            .is_file()
            .then(|| std::fs::read(&marker).ok())
            .flatten()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let Some(body) = body.filter(|body| {
            body.get("deleted_at")
                .and_then(Value::as_str)
                .is_some_and(|at| solstone_core_time::parse_rfc3339(at).is_ok())
        }) else {
            return self.damaged(day, stream, dir);
        };
        match body.get("cid").and_then(Value::as_str) {
            Some(item) if self.own != Some(item) && self.recovering.holds(self.journal, item) => {
                Place::Returning
            }
            _ => Place::Gone,
        }
    }

    fn damaged(&self, day: &str, stream: &str, dir: &str) -> Place {
        self.damaged.borrow_mut().insert(name_of(day, stream, dir));
        Place::Unknown
    }

    /// Where the recording that had exactly this folder is.
    fn of(&self, (day, stream, dir): &Recording) -> Place {
        if self.live_at(day, stream, &key(dir)) {
            return Place::Here;
        }
        self.marked(day, stream, dir)
    }

    /// The day, streams and time of what a moment cites as `day/stream/key`. The
    /// composer names the `audio` stream for an activity that names none, so
    /// that can be any, and the day's own folder too.
    fn named(&self, name: &str) -> Option<(String, Vec<String>, String)> {
        let mut parts = name.split('/');
        let (Some(day), Some(stream), Some(dir), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return None;
        };
        let streams = if stream == STREAMLESS_REF_STREAM {
            let mut any = self.activity_streams(day).as_ref().clone();
            any.push(DEFAULT_STREAM.to_owned());
            any
        } else {
            vec![stream.to_owned()]
        };
        Some((day.to_owned(), streams, key(dir)))
    }

    /// Where what a moment cites is. Its name gives only a time, and is any
    /// recording of that time, so none may still be here.
    fn cited(&self, name: &str) -> Place {
        let Some((day, streams, key)) = self.named(name) else {
            return Place::Unknown;
        };
        let mut found = Place::Unknown;
        for stream in &streams {
            if self.live_at(&day, stream, &key) {
                return Place::Here;
            }
            let folders = self.folders(&day, stream);
            for dir in folders.by_key.get(&key).into_iter().flatten() {
                match self.marked(&day, stream, dir) {
                    Place::Returning => found = Place::Returning,
                    Place::Gone if found == Place::Unknown => found = Place::Gone,
                    _ => {}
                }
            }
        }
        found
    }

    /// Whether what a moment cites is surely in the journal: every recording its
    /// name can mean is, and no stream has two of that time.
    fn is_back(&self, name: &str) -> bool {
        let Some((day, streams, key)) = self.named(name) else {
            return false;
        };
        let mut found = false;
        for stream in &streams {
            let folders = self.folders(&day, stream);
            match folders.by_key.get(&key).map(Vec::as_slice) {
                _ if folders.unreadable => return false,
                None => {}
                Some([_]) if self.live_at(&day, stream, &key) => found = true,
                Some(_) => return false,
            }
        }
        found
    }

    /// Whether a recording an activity row names is gone.
    pub(crate) fn row_lost_one(&self, day: &str, row: &Map<String, Value>) -> bool {
        let stream = solstone_core_segment::effective_activity_stream(self.journal, day, row)
            .unwrap_or(STREAMLESS_REF_STREAM);
        row.get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|key| self.cited(&format!("{day}/{stream}/{key}")) == Place::Gone)
    }

    /// The places whose marker is there and can't be read, so what was recorded
    /// there was kept.
    pub(crate) fn damaged_markers(&self) -> Vec<String> {
        self.damaged.borrow().iter().cloned().collect()
    }

    /// The recordings one activity row is over, by name, and whether that is
    /// all of them. `taken` is what is being deleted now.
    fn over(
        &self,
        day: &str,
        row: &Map<String, Value>,
        taken: &BTreeSet<Recording>,
    ) -> (BTreeSet<String>, bool) {
        let mut names = BTreeSet::new();
        let body = solstone_core_format::content::is_body_record(row)
            || solstone_core_format::content::is_strava_reading(row);
        let keys: Vec<&str> = row
            .get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if body || keys.is_empty() {
            return (names, false);
        }
        let named = solstone_core_segment::effective_activity_stream(self.journal, day, row);
        let mut complete = true;
        for wanted in keys {
            let mut candidates = BTreeSet::<Recording>::new();
            let mut unsure = false;
            let mut look = |stream: &str| {
                let folders = self.folders(day, stream);
                unsure |= folders.unreadable;
                for dir in folders.by_key.get(wanted).into_iter().flatten() {
                    // A streamless row was made from an activity's recording,
                    // never from another kind that shares its time.
                    let counts = named.is_some()
                        || match classify_named_segment_state(self.journal, day, stream, dir) {
                            Ok(NamedSegmentState::Live | NamedSegmentState::Removed) => true,
                            Ok(NamedSegmentState::Excluded | NamedSegmentState::Absent) => false,
                            Err(_) => {
                                unsure = true;
                                false
                            }
                        };
                    if counts {
                        candidates.insert((day.to_owned(), stream.to_owned(), dir.clone()));
                    }
                }
            };
            match named {
                Some(stream) => look(stream),
                None => {
                    for stream in self.activity_streams(day).iter() {
                        look(stream);
                    }
                }
            }
            candidates.extend(
                taken
                    .iter()
                    .filter(|(on, stream, dir)| {
                        on == day
                            && key(dir) == wanted
                            && named.map_or_else(
                                || is_activity_producing_named_stream(self.journal, stream),
                                |named| named == stream,
                            )
                    })
                    .cloned(),
            );
            let mut candidates = candidates.into_iter();
            match (candidates.next(), candidates.next(), unsure) {
                (Some((day, stream, dir)), None, false) => {
                    names.insert(name_of(&day, &stream, &dir));
                }
                _ => complete = false,
            }
        }
        (names, complete)
    }

    /// As [`Self::over`], for an activity of `stream` whose row can't be read: whatever
    /// it was over is among the recordings that were here, and what is being deleted now.
    fn any_of(
        &self,
        day: &str,
        stream: &str,
        taken: &BTreeSet<Recording>,
    ) -> (BTreeSet<String>, bool) {
        let streams = if stream.is_empty() {
            let mut any = self.activity_streams(day).as_ref().clone();
            any.push(DEFAULT_STREAM.to_owned());
            any
        } else {
            vec![stream.to_owned()]
        };
        let mut names = BTreeSet::new();
        let mut complete = true;
        for stream in &streams {
            let folders = self.folders(day, stream);
            complete &= !folders.unreadable;
            for (key, dirs) in &folders.by_key {
                if self.live_at(day, stream, key) {
                    names.extend(dirs.iter().map(|dir| name_of(day, stream, dir)));
                }
            }
        }
        let taken = taken
            .iter()
            .filter(|(on, of, _)| on == day && streams.contains(of));
        names.extend(taken.map(|(day, stream, dir)| name_of(day, stream, dir)));
        (names, complete)
    }
}

/// What the items in the trash say they took from each Experience. Kept for the
/// whole of an owner's act, so a stretch of many recordings reads each item
/// once, not once for every recording.
#[derive(Debug, Default)]
pub(crate) struct Earlier {
    read: BTreeSet<String>,
    taken: BTreeMap<Key, Taken>,
}

#[derive(Debug, Default)]
struct Taken {
    /// Every recording an item says the Experience was made from.
    recordings: BTreeSet<String>,
    /// Its revision as this act last kept it. The cut then made it one more, so
    /// while it is still that, nothing else has cut it since.
    kept_at: Option<u64>,
}

impl Earlier {
    /// Read the items that came since the last look.
    fn refresh(&mut self, journal: &Path, own: &str, kept_as: &str) {
        let ids = match solstone_core_trash::ids(journal) {
            Ok(ids) => ids,
            Err(error) => {
                log::warn!("trash: earlier deletes weren't read: {error}");
                return;
            }
        };
        for id in ids {
            if id == own || !self.read.insert(id.clone()) {
                continue;
            }
            // One that keeps no Experience, or doesn't say, tells nothing.
            if let Ok(Some(bytes)) = solstone_core_trash::kept(journal, &id, kept_as) {
                for sources in read_sources(&bytes).sources.into_values() {
                    self.note(&sources);
                }
            }
        }
    }

    fn note(&mut self, sources: &Sources) -> &mut Taken {
        let at = (
            sources.facet.clone(),
            sources.anchor_day.clone(),
            sources.id.clone(),
        );
        let taken = self.taken.entry(at).or_default();
        taken.recordings.extend(
            sources
                .over
                .iter()
                .flat_map(|over| &over.recordings)
                .chain(&sources.left)
                .cloned(),
        );
        taken
    }

    fn current(&self, record: &ExperienceRecord) -> bool {
        self.taken
            .get(&key_of(record))
            .and_then(|taken| taken.kept_at?.checked_add(1))
            == Some(record.revision)
    }
}

/// An activity's row, by its facet, day and id: empty when the day has none, and
/// `None` when it can't be read.
type RowOf<'a> = dyn Fn(&str, &str, &str) -> Option<Map<String, Value>> + 'a;

/// What each kept Experience was made from, for the item that keeps it.
/// `rows` gives an activity as it was before the delete re-made it.
pub(crate) fn capture(
    journal: &Path,
    item: &str,
    kept_as: &str,
    taken: &[Target],
    records: &[ExperienceRecord],
    rows: &RowOf<'_>,
    earlier: &mut Earlier,
) -> Vec<Sources> {
    let recovering = Recovering::default();
    let places = Places::new(journal, None, &recovering);
    let taken: BTreeSet<Recording> = taken
        .iter()
        .map(|target| {
            (
                target.day.clone(),
                target.stream.clone(),
                target.dir.clone(),
            )
        })
        .collect();
    let own: BTreeSet<String> = taken
        .iter()
        .map(|(day, stream, dir)| name_of(day, stream, dir))
        .collect();
    if !records.iter().all(|record| earlier.current(record)) {
        earlier.refresh(journal, item, kept_as);
    }
    let mut made = Vec::with_capacity(records.len());
    for record in records {
        let over: Vec<Over> = record
            .activities
            .iter()
            .map(|activity| {
                let facet = activity.effective_facet(&record.primary_facet);
                let (recordings, complete) = rows(&activity.day, facet, &activity.id).map_or_else(
                    || places.any_of(&activity.day, &activity.stream, &taken),
                    |row| places.over(&activity.day, &row, &taken),
                );
                Over {
                    activity: activity.clone(),
                    recordings,
                    complete,
                }
            })
            .collect();
        let at = key_of(record);
        let left = earlier
            .taken
            .get(&at)
            .into_iter()
            .flat_map(|taken| &taken.recordings)
            .filter(|name| !own.contains(*name))
            .filter(|name| !over.iter().any(|over| over.recordings.contains(*name)))
            .filter(|name| {
                recording(name)
                    .is_some_and(|(day, stream, dir)| !places.live_at(&day, &stream, &key(&dir)))
            })
            .cloned()
            .collect();
        let sources = Sources {
            facet: at.0.clone(),
            anchor_day: at.1.clone(),
            id: at.2.clone(),
            over,
            left,
        };
        earlier.note(&sources).kept_at = Some(record.revision);
        made.push(sources);
    }
    earlier.read.insert(item.to_owned());
    made
}

#[derive(Default)]
pub(crate) struct ReadSources {
    sources: BTreeMap<Key, Sources>,
    lost_since: Vec<LostSince>,
    /// A note of what emails deleted since had given is there and can't be read.
    lost_unread: bool,
    /// Some of it is there and can't be read.
    pub(crate) damaged: bool,
}

/// What a kept file says its Experiences were made from. An item an earlier
/// release kept doesn't say, and what can't be read says nothing.
pub(crate) fn read_sources(bytes: &[u8]) -> ReadSources {
    #[derive(Deserialize)]
    struct Field {
        #[serde(default)]
        sources: Value,
        #[serde(default)]
        lost_since: Value,
    }
    let mut read = ReadSources::default();
    let Ok(field) = serde_json::from_slice::<Field>(bytes) else {
        read.damaged = true;
        return read;
    };
    match serde_json::from_value::<Option<Vec<LostSince>>>(field.lost_since) {
        Ok(lost) => read.lost_since = lost.unwrap_or_default(),
        Err(_) => (read.lost_unread, read.damaged) = (true, true),
    }
    let listed = match field.sources {
        Value::Null => return read,
        Value::Array(listed) => listed,
        _ => {
            read.damaged = true;
            return read;
        }
    };
    for one in listed {
        match serde_json::from_value::<Sources>(one) {
            Ok(sources) => {
                let at = (
                    sources.facet.clone(),
                    sources.anchor_day.clone(),
                    sources.id.clone(),
                );
                read.sources.insert(at, sources);
            }
            Err(_) => read.damaged = true,
        }
    }
    read
}

/// What became of the recordings each kept Experience was made from, now that
/// the recovered item's own are back.
pub(crate) fn losses(
    places: &Places<'_>,
    records: Vec<ExperienceRecord>,
    read: &ReadSources,
) -> Vec<(ExperienceRecord, ExperienceLosses)> {
    let mut out = Vec::with_capacity(records.len());
    for record in records {
        let mut losses = ExperienceLosses::default();
        for cited in citations(&record) {
            if places.cited(cited) == Place::Gone {
                losses.refs.insert(cited.to_owned());
                losses.had_a_part = true;
            } else if places.is_back(cited) {
                losses.back.insert(cited.to_owned());
            }
        }
        if let Some(sources) = read.sources.get(&key_of(&record)) {
            losses.all_here = true;
            for over in &sources.over {
                let mut gone = 0_usize;
                for name in &over.recordings {
                    let place = place_named(places, name, &mut losses);
                    losses.all_here &= place == Place::Here;
                    gone += usize::from(place == Place::Gone);
                }
                losses.all_here &= over.complete;
                if gone == 0 {
                    continue;
                }
                losses.had_a_part = true;
                if over.complete && gone == over.recordings.len() {
                    losses.activities_gone.insert(over.activity.clone());
                } else {
                    losses.activities_narrowed.insert(over.activity.clone());
                }
            }
            losses.nothing_out = losses.all_here;
            let mut one_is_back = false;
            for name in &sources.left {
                let place = place_named(places, name, &mut losses);
                losses.taken_out_before |= place == Place::Gone;
                losses.nothing_out &= place == Place::Here;
                one_is_back |= place == Place::Here;
            }
            losses.earlier_is_back = Some(one_is_back);
        }
        let at = key_of(&record);
        if read.lost_unread {
            // It can be of any email in it.
            let emails = record.activities.iter();
            let emails = emails.filter(|act| act.stream == EMAIL_STREAM);
            losses.activities_narrowed.extend(emails.cloned());
            losses.had_a_part = true;
            losses.all_here = false;
            losses.nothing_out = false;
        }
        for lost in &read.lost_since {
            if (&lost.facet, &lost.anchor_day, &lost.id) != (&at.0, &at.1, &at.2) {
                continue;
            }
            losses.refs.extend(lost.refs.iter().cloned());
            losses.back.retain(|name| !lost.refs.contains(name));
            let (gone, narrowed) = (&lost.activities_gone, &lost.activities_narrowed);
            losses.activities_gone.extend(gone.iter().cloned());
            losses.activities_narrowed.extend(narrowed.iter().cloned());
            losses.had_a_part = true;
            losses.all_here = false;
            losses.nothing_out = false;
        }
        out.push((record, losses));
    }
    out
}

/// Where a recording the copy names is, noting how moments name one that's gone.
fn place_named(places: &Places<'_>, name: &str, losses: &mut ExperienceLosses) -> Place {
    let Some(found) = recording(name) else {
        return Place::Unknown;
    };
    let place = places.of(&found);
    if place == Place::Gone {
        let (day, stream, dir) = found;
        losses.refs.insert(format!("{day}/{stream}/{}", key(&dir)));
    }
    place
}

/// Everything the Experience cites, now and in its earlier versions.
fn citations(record: &ExperienceRecord) -> BTreeSet<&str> {
    let earlier = record
        .journal_additions
        .iter()
        .filter_map(|addition| addition.prior.as_ref())
        .flat_map(|prior| &prior.moments);
    record
        .moments
        .iter()
        .chain(earlier)
        .flat_map(|moment| moment.segment_refs.iter().chain(&moment.media_refs))
        .chain(
            record
                .journal_additions
                .iter()
                .flat_map(|addition| &addition.media_refs),
        )
        .map(String::as_str)
        .collect()
}
