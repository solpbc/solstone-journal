// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! `bundles/<id>/`: a bundle that's been saved, and how it gets there.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::atomic::sync_file;

use crate::disk::{self, Step};
use crate::drives::Looks;
use crate::entry::{Entry, Kind, Problem, What};
use crate::insides::{self, Found, Lengths, Why};
use crate::meter::{hex, sha256};
use crate::password;
use crate::piece::{Member, Moment, Type};
use crate::place::{Hold, VERSION};
use crate::read::Content;
use crate::save::{Halt, Hashed, Names, Ran, Ready, Save};
use crate::saved::{Held, Key, Piece, text};
use crate::seal::Secret;
use crate::workspace::{
    Counts, Done, Lines, StoredPath, WorkError, Workspace, create_private, is_folder, is_for_now,
    is_id, isnt_there, no_room, read_json, signed, write_private, write_private_json,
};

/// There's only one for now. Later ones add to a bundle and change nothing.
pub(crate) const FIRST: u32 = 1;

/// `bundle.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct About {
    version: u32,
    id: String,
    name: String,
    pub(crate) added: String,
    left_out_journal: bool,
    as_is: Vec<String>,
    #[serde(default)]
    from: Looks,
    /// What it was made from, to say that it's here already. Not for showing.
    #[serde(default)]
    source: Vec<StoredPath>,
    /// The volume that each of them was on.
    #[serde(default)]
    volumes: Vec<Option<String>>,
}

/// `batches/<number>/batch.json`. It never changes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Batch {
    pub(crate) version: u32,
    number: u32,
    saved: String,
    /// The source's own files that were saved.
    files: u64,
    bytes: u64,
    /// The ones that aren't what they were when they were listed.
    changed: u64,
    not_saved: u64,
    /// Everything in it, at every depth.
    counts: Counts,
    /// Why files gave nothing, and how many.
    nothing: Nothing,
    /// How many of its owner's files are from each year.
    #[serde(default)]
    years: Years,
    /// Some files that have a preview, from all over the list.
    shown: Vec<u64>,
    pub(crate) contents: Print,
    pieces: Print,
    pub(crate) insides: Print,
    pub(crate) previews: Print,
    /// The pieces that have this list.
    pub(crate) lists: Vec<Piece>,
    /// It was made from what its pieces had, because the drive had no whole list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) no_list: Option<NoList>,
}

impl Batch {
    /// Nothing of it came back but what it's called.
    pub(crate) fn is_only_a_name(&self) -> bool {
        self.no_list.is_some() && self.counts.entries == 0
    }
}

/// Nobody knows what else such a bundle had.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoList {
    /// The pieces that couldn't be gone through to their end.
    pub broken_pieces: u64,
}

/// What a bundle's list has of its `batch.json`, while that's put together.
const LISTED: &str = "listed.json";
/// When the list that's there was made.
const DATED: &str = "dated.json";

impl About {
    /// From what the list on a drive has of it. None when no save of this bundle
    /// wrote that.
    pub(crate) fn listed(there: &[u8], id: &str) -> Option<Self> {
        let about: Self = serde_json::from_slice(there).ok()?;
        let is_its = about.version == VERSION && about.id == id;
        let is_dated = about.added.parse::<jiff::Timestamp>().is_ok();
        (is_its && is_dated).then_some(about)
    }

    /// For one whose list doesn't say it any more.
    pub(crate) fn found(id: &str, name: String, added: String) -> Self {
        Self {
            version: VERSION,
            id: id.to_owned(),
            name,
            added,
            left_out_journal: false,
            as_is: Vec::new(),
            from: Looks::default(),
            source: Vec::new(),
            volumes: Vec::new(),
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The same bundle, called that. Without a name, the one it has stays, as far
    /// as it's fit for a screen.
    pub(crate) fn called(mut self, name: Option<String>) -> Self {
        if let Some(name) = name {
            self.name = name;
        }
        let fit = self.name.chars().filter(|one| !one.is_control());
        self.name = fit.take(1000).collect();
        if self.name.trim().is_empty() {
            self.name.clone_from(&self.id);
        }
        self
    }
}

impl Batch {
    /// What the list on a drive has of it. Which pieces that list is in is only
    /// known after it. When it was saved is the date of this file there, because
    /// one that's sealed already has to be the same again.
    fn listed(&self) -> io::Result<serde_json::Value> {
        let mut listed = serde_json::to_value(self)?;
        if let Some(listed) = listed.as_object_mut() {
            listed.remove("saved");
            listed.remove("lists");
        }
        Ok(listed)
    }

    /// The other way round. None when no save wrote that.
    pub(crate) fn from_list(there: &[u8], saved: Moment, lists: Vec<Piece>) -> Option<Self> {
        let mut listed: serde_json::Map<_, _> = serde_json::from_slice(there).ok()?;
        let saved = jiff::Timestamp::new(saved.0, i32::try_from(saved.1).ok()?).ok()?;
        listed.insert("saved".to_owned(), saved.to_string().into());
        listed.insert("lists".to_owned(), Vec::<u64>::new().into());
        let batch: Self = serde_json::from_value(listed.into()).ok()?;
        let is_one = batch.version == VERSION && batch.number == FIRST;
        is_one.then_some(Self {
            lists,
            // Only the journal that did it says that.
            no_list: None,
            ..batch
        })
    }

    pub(crate) fn saved(&self) -> &str {
        &self.saved
    }

    /// What its four files have to be: `contents`, `pieces`, `insides` and
    /// `previews`.
    pub(crate) fn prints(&self) -> [&Print; 4] {
        [&self.contents, &self.pieces, &self.insides, &self.previews]
    }

    /// Whether it says what those files do: how many files the pieces have and
    /// how big they are, how long the list is, and in which of them something
    /// was found, in order. What's only for showing has to be possible.
    pub(crate) fn says(&self, files: (u64, u64), lines: u64, found: &[u64]) -> bool {
        let (counts, nothing) = (&self.counts, &self.nothing);
        let (files_of, problems) = (counts.files.values(), counts.problems.values());
        let why = nothing.no_text.values().chain(nothing.no_preview.values());
        let more = [counts.entries, counts.own, counts.closed];
        let more = more.iter().chain([&self.changed, &self.not_saved]);
        let mut all = more
            .chain(files_of)
            .chain(problems)
            .chain(why)
            .chain(self.years.0.values());
        (self.files, self.bytes) == files
            && all.all(|many| *many <= lines)
            && self.shown.len() <= SHOWN
            && self.shown.iter().all(|id| found.binary_search(id).is_ok())
    }
}

/// How many files have no text or no preview, by reason.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nothing {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub no_text: BTreeMap<Why, u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub no_preview: BTreeMap<Why, u64>,
}

impl Nothing {
    fn add(&mut self, found: &Found) {
        for (why, counts) in [
            (found.no_text, &mut self.no_text),
            (found.no_preview, &mut self.no_preview),
        ] {
            if let Some(why) = why {
                *counts.entry(why).or_default() += 1;
            }
        }
    }
}

/// The years that somebody's files are from, and how many of them are. A photo
/// counts for the day it was taken, and anything else for when it was changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Years(pub BTreeMap<i16, u64>);

/// What a clock says that nobody ever set, and what a zip without dates does.
/// In some time zones it's the day before.
const NEVER_SET: [&str; 5] = [
    "1969-12-31",
    "1970-01-01",
    "1979-11-30",
    "1979-12-31",
    "1980-01-01",
];

impl Years {
    /// Programs bring files with dates of their own, so those don't count.
    fn add(&mut self, entry: &Entry, taken: Option<&str>, this_year: i16) {
        let is_theirs = !matches!(entry.kind, Kind::Bundle | Kind::Other);
        if entry.what != What::File || !is_theirs {
            return;
        }
        let when = [taken, entry.modified.as_deref()].into_iter().flatten();
        let mut years = when.filter_map(|when| {
            let day = when.get(..10).filter(|day| !NEVER_SET.contains(day))?;
            let year = day.split_once('-')?.0.parse().ok()?;
            (1800..=this_year).contains(&year).then_some(year)
        });
        if let Some(year) = years.next() {
            *self.0.entry(year).or_default() += 1;
        }
    }
}

/// What a file of the batch has to be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Print {
    pub(crate) length: u64,
    pub(crate) sha256: String,
}

/// A saved bundle, for showing.
#[derive(Debug, Clone, Serialize)]
pub struct Saved {
    pub id: String,
    pub name: String,
    pub added: String,
    pub saved: String,
    pub files: u64,
    pub bytes: u64,
    pub changed: u64,
    /// Files, links and folders that the owner went on without.
    pub not_saved: u64,
    pub left_out_journal: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub as_is: Vec<String>,
    pub counts: Counts,
    pub nothing: Nothing,
    pub years: Years,
    /// A few files with a preview, for showing.
    pub shown: Vec<u64>,
    pub from: Looks,
    /// What it was made from, and the volume that each was on. Not for showing.
    #[serde(skip)]
    pub paths: Vec<PathBuf>,
    #[serde(skip)]
    pub volumes: Vec<Option<String>>,
    /// The places that have all of it, as far as anyone knows.
    pub places: Vec<String>,
    /// It came from a drive that had no whole list of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_list: Option<NoList>,
    /// Its owner wanted to have the zip's password here too.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub has_password: bool,
}

impl Saved {
    /// Nothing of it came back but what it's called.
    #[must_use]
    pub fn is_only_a_name(&self) -> bool {
        self.no_list.is_some() && self.counts.entries == 0
    }
}

/// Every bundle the journal has for good.
#[derive(Debug, Default, Serialize)]
pub struct SavedBundles {
    pub saved: Vec<Saved>,
    /// The ones whose record in the journal is damaged.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_record: Vec<String>,
}

impl Workspace<'_> {
    pub fn saved_bundles(&self) -> Done<SavedBundles> {
        let places = self.places_on_record()?;
        let mut bundles = SavedBundles::default();
        let folder = self.journal.join("bundles");
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(bundles),
            Err(error) => return Err(error.into()),
        };
        for entry in entries {
            let name = entry?.file_name();
            let Some(id) = name.to_str().filter(|id| is_id(id)) else {
                continue;
            };
            let about: Option<About> = read_json(&folder.join(id).join("bundle.json"));
            let (Some(about), Ok(batch)) = (about, self.batch(id, FIRST)) else {
                // One that went to the Trash in the meantime isn't damaged.
                if !isnt_there(&folder.join(id)) {
                    bundles.no_record.push(id.to_owned());
                }
                continue;
            };
            let used = places.iter().filter(|place| place.lost.is_none());
            let has_all = used.filter(|place| {
                let hold = place.holds.get(id).and_then(|batches| batches.get(&FIRST));
                hold.is_some_and(|hold| hold.full && !hold.stale)
            });
            bundles.saved.push(Saved {
                id: id.to_owned(),
                name: about.name,
                added: about.added,
                saved: batch.saved,
                files: batch.files,
                bytes: batch.bytes,
                changed: batch.changed,
                not_saved: batch.not_saved,
                left_out_journal: about.left_out_journal,
                as_is: about.as_is,
                counts: batch.counts,
                nothing: batch.nothing,
                years: batch.years,
                shown: batch.shown,
                from: about.from,
                paths: about.source.iter().map(StoredPath::path).collect(),
                volumes: about.volumes,
                places: has_all.map(|place| place.id.clone()).collect(),
                no_list: batch.no_list,
                has_password: self.has_a_password(&places, id),
            });
        }
        let when = |a: &Saved, b: &Saved| (&a.added, &a.id).cmp(&(&b.added, &b.id));
        bundles.saved.sort_by(when);
        bundles.no_record.sort_unstable();
        Ok(bundles)
    }

    pub(crate) fn batch_folder(&self, bundle: &str, number: u32) -> PathBuf {
        let batches = self.journal.join("bundles").join(bundle).join("batches");
        batches.join(number.to_string())
    }

    pub(crate) fn batch(&self, bundle: &str, number: u32) -> Done<Batch> {
        let batch = self.batch_folder(bundle, number).join("batch.json");
        let batch: Batch = read_json(&batch).ok_or(WorkError::Damaged)?;
        match batch.version == VERSION {
            true => Ok(batch),
            false => Err(WorkError::Damaged),
        }
    }

    /// Whether the journal has this batch. A place's record can be ahead.
    pub(crate) fn has_batch(&self, bundle: &str, number: u32) -> bool {
        is_id(bundle) && is_folder(&self.batch_folder(bundle, number))
    }

    /// The names of its pieces, as many as can still be read of a damaged
    /// record. The rest are ones that nobody knows then.
    pub(crate) fn names_in(&self, bundle: &str, number: u32) -> Done<Vec<String>> {
        // That one can't be read now isn't the same as that it's damaged.
        let open = |name: &str| match File::open(self.batch_folder(bundle, number).join(name)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            file => file.map(|file| Some(BufReader::new(file))),
        };
        let mut names = Vec::new();
        if let Some(mut file) = open("batch.json")? {
            let mut record = Vec::new();
            file.read_to_end(&mut record)?;
            let record: Result<Batch, _> = serde_json::from_slice(&record);
            let lists = record.into_iter().flat_map(|record| record.lists);
            names.extend(lists.map(|piece| piece.name));
        }
        if let Some(file) = open("pieces")? {
            for line in file.split(b'\n') {
                let piece: Result<Piece, _> = serde_json::from_slice(&line?);
                names.extend(piece.map(|piece| piece.name));
            }
        }
        names.retain(|name| is_id(name));
        Ok(names)
    }

    /// The names of all its pieces. An error when that can't be told for each.
    pub(crate) fn pieces_on_record(&self, bundle: &str) -> Done<HashSet<String>> {
        let mut names = HashSet::new();
        let batches = self.journal.join("bundles").join(bundle).join("batches");
        for batch in fs::read_dir(batches)? {
            let number = batch?.file_name();
            let number = number.to_str().and_then(|name| name.parse().ok());
            let number = number.ok_or(WorkError::Damaged)?;
            for piece in self.pieces_of(bundle, number)? {
                names.insert(piece?.name);
            }
        }
        match names.is_empty() {
            true => Err(WorkError::Damaged),
            false => Ok(names),
        }
    }

    /// Where the pieces with its files are written down. A line that went
    /// missing there would be a piece that nobody looks for.
    pub(crate) fn open_pieces(&self, bundle: &str, number: u32) -> Done<File> {
        self.open_whole(bundle, number, "pieces", |batch| &batch.pieces)
    }

    /// Opens one of its records, when it's all there.
    pub(crate) fn open_whole(
        &self,
        bundle: &str,
        number: u32,
        name: &str,
        print: fn(&Batch) -> &Print,
    ) -> Done<File> {
        let hurt = |error: io::Error| match is_for_now(&error) {
            true => error.into(),
            false => WorkError::Damaged,
        };
        let file = self.batch_folder(bundle, number).join(name);
        let mut file = File::open(file).map_err(hurt)?;
        let mut said = Hashed::new(io::sink());
        io::copy(&mut file, &mut said).map_err(hurt)?;
        let (length, sha256) = (said.length, hex(&said.sha256.finalize()));
        if (Print { length, sha256 }) != *print(&self.batch(bundle, number)?) {
            return Err(WorkError::Damaged);
        }
        file.rewind()?;
        Ok(file)
    }
}

/// Part of a list, small enough to go into a piece.
struct Cut {
    path: String,
    file: PathBuf,
    start: u64,
    size: u64,
}

impl Save<'_, '_> {
    /// Everything is on the drive. What's left is its list, and the move into
    /// the journal.
    pub(crate) fn finish(&mut self, secret: &Secret) -> Ran<()> {
        let (files, bytes) = self.state.files();
        // It's put together here, and moved in one step.
        let done = self.folder.join("done");
        if done.exists() {
            self.workspace.remove(&done)?;
        }
        let wanted = 4 * self.job.length + Lengths::of(&self.folder).sum() + (64 << 20);
        let spare = self.workspace.room.spare()?;
        if spare < signed(wanted) {
            return Err(Halt::Rest(no_room(spare, wanted)));
        }
        let batch = done.join("batches").join(FIRST.to_string());
        create_private(&batch)?;
        let about = About {
            version: VERSION,
            id: self.id.clone(),
            name: self.job.name.clone(),
            added: self.job.added.clone(),
            left_out_journal: self.job.left_out_journal,
            as_is: self.job.as_is.clone(),
            from: self.job.from,
            source: self.job.source.clone(),
            volumes: self.job.volumes.clone(),
        };
        write_private_json(&done.join("bundle.json"), &about)?;
        let (contents, insides, told) = self.write_contents(&batch)?;
        if told.saved != files {
            // Two in its list have one path, and only one of them is there.
            return Err(WorkError::Damaged.into());
        }
        let pieces = self.write_pieces(&batch.join("pieces"))?;
        let saved = jiff::Timestamp::now();
        let mut record = Batch {
            version: VERSION,
            number: FIRST,
            saved: saved.to_string(),
            files,
            bytes,
            changed: told.changed,
            not_saved: told.not_saved,
            counts: told.counts,
            nothing: told.nothing,
            years: told.years,
            shown: told.few.pick(),
            contents,
            pieces,
            insides: insides.0,
            previews: insides.1,
            lists: Vec::new(),
            no_list: None,
        };
        let listed = done.join(LISTED);
        write_private_json(&listed, &record.listed()?)?;
        let mut cuts = Vec::new();
        for (name, file) in [
            ("bundle.json", done.join("bundle.json")),
            ("batch.json", listed.clone()),
            ("contents", batch.join("contents")),
            ("pieces", batch.join("pieces")),
            ("insides", batch.join("insides")),
            ("previews", batch.join("previews")),
        ] {
            cuts.extend(self.cut(name, file)?);
        }
        self.stumbled = false;
        (record.lists, record.saved) = self.seal_list(&cuts, saved)?;
        disk::remove(&listed)?;
        if self.stumbled {
            // Whatever that was can have hurt what was fine before.
            let mut good = self.look()?;
            for piece in &record.lists {
                good = good && self.is_good(piece, None)?;
            }
            if !good {
                return Err(WorkError::PlaceFailing.into());
            }
        }
        self.save_password(&done, secret)?;
        write_private_json(&batch.join("batch.json"), &record)?;
        for folder in [&batch, &done.join("batches"), &done] {
            disk::sync_folder(folder)?;
        }
        // Without its key, none of it would open.
        let keys = self
            .workspace
            .keep_keys(&mut self.drive, &mut self.place, secret, None);
        let keys = keys.map_err(|trouble| self.drive.why(trouble))?;
        if keys.of(&self.id).is_empty() || !self.drive.still_there() {
            return Err(WorkError::PlaceGone.into());
        }
        let hold = Hold {
            full: true,
            checked: self.since.clone(),
            bad: Vec::new(),
            stale: false,
        };
        let batches = self.place.holds.entry(self.id.clone()).or_default();
        batches.insert(FIRST, hold);
        self.workspace.save_place(&self.place)?;
        if record.changed + record.not_saved > 0 {
            // What was found out about its files was about others.
            self.workspace.forget_parts(&self.id)?;
        }
        let disks = self.workspace.disks;
        disks.step(Step::Recorded, &done)?;
        let bundles = self.workspace.journal.join("bundles");
        fs::rename(&done, bundles.join(&self.id))?;
        disk::sync_folder(&bundles)?;
        disks.step(Step::Moved, &bundles)?;
        self.workspace.remove(&self.folder)?;
        // Only now. What's stopped before this has no name to leave there.
        let (drive, place) = (&self.drive, &mut self.place);
        self.workspace.keep_names(drive, place, secret);
        Ok(())
    }

    /// When its owner wants to have the password in the archive too. It's only
    /// left out when nobody can read it any more.
    fn save_password(&mut self, done: &Path, secret: &Secret) -> Ran<()> {
        if self.job.saves_password != Some(true) {
            return Ok(());
        }
        let sealed = match fs::read(self.folder.join(password::FILE)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            sealed => sealed?,
        };
        let Some(sealed) = password::renewed(secret, [&Some(sealed), &None])? else {
            return Ok(());
        };
        self.workspace.has_password(&mut self.place, &self.id)?;
        self.on_drive(|save| save.drive.put_password(&save.id, &sealed))?;
        Ok(write_private(&done.join(password::FILE), &sealed)?)
    }

    /// The list as it is now that everything was read once more, with what was
    /// found in the files that are still what they were.
    fn write_contents(&self, batch: &Path) -> Ran<(Print, (Print, Print), Told)> {
        let mut now = HashMap::new();
        for piece in self.log.pieces(&self.state)? {
            for held in piece?.holds {
                if held.changed.is_some() {
                    now.insert(Key::of(&held.path()), held);
                }
            }
        }
        // What was in a file that changed or isn't there says nothing any more.
        let (mut stale, mut open) = (Vec::new(), None);
        let mut items = self.items()?;
        while let Some(item) = items.next()? {
            if let Some(from) = open.take() {
                stale.push(from..item.entry.id);
            }
            let there = self.state.there.get(&item.key);
            if !there.is_some_and(|at| at.is == item.listed) {
                open = Some(item.entry.id);
            }
        }
        stale.extend(open.map(|from| from..u64::MAX));
        let mut told = Told::default();
        let today = jiff::Timestamp::now().to_string();
        let this_year = today.get(..4).and_then(|year| year.parse().ok());
        let this_year = this_year.unwrap_or(i16::MAX);
        let mut file = Printed::create(&batch.join("contents"))?;
        let mut insides = Insides::open(&self.folder, batch)?;
        let mut lines = Lines::open(&self.folder.join("entries.jsonl"), 0)?;
        lines.end = self.job.length;
        let mut names = Names::new(&self.source);
        let is_stale = |id: u64| {
            let at = stale.partition_point(|range| range.end <= id);
            stale.get(at).is_some_and(|range| range.contains(&id))
        };
        while let Some(mut entry) = lines.next()? {
            let found = insides.of(entry.id)?;
            if entry.same_as.is_some_and(is_stale) {
                // What's in it was only listed there, so nothing says it now.
                (entry.same_as, entry.problem, entry.cut) = (None, None, true);
            }
            let content = if entry.parent.is_some() {
                if is_stale(entry.id) {
                    continue;
                }
                Content {
                    entry,
                    not_saved: false,
                }
            } else {
                let item = names.item(entry);
                self.content(item.key, item.entry, item.listed, &now, &mut told)
            };
            told.counts.add(&content.entry);
            let is_what_was_read = content.entry.problem != Some(Problem::Changed);
            if !content.not_saved {
                let found = found.as_ref().filter(|_| is_what_was_read);
                let taken = found.and_then(|found| found.taken.as_deref());
                told.years.add(&content.entry, taken, this_year);
            }
            if let Some(found) = found.filter(|_| is_what_was_read && !content.not_saved) {
                told.nothing.add(&found);
                if found.preview.is_some() {
                    told.few.add(found.id);
                }
                insides.keep(found)?;
            }
            let mut line = serde_json::to_vec(&content).map_err(io::Error::from)?;
            line.push(b'\n');
            file.write_all(&line)?;
        }
        Ok((file.finish()?, insides.finish()?, told))
    }

    fn content(
        &self,
        key: Key,
        entry: Entry,
        listed: crate::saved::Print,
        now: &HashMap<Key, Held>,
        told: &mut Told,
    ) -> Content {
        let is_file = entry.what == What::File;
        let Some(at) = self.state.there.get(&key) else {
            told.not_saved += u64::from(self.state.not.contains_key(&key));
            let why = self.state.not.get(&key).copied();
            let problem = why.or(entry.problem);
            return Content {
                entry: Entry {
                    problem,
                    ..without_insides(entry)
                },
                not_saved: true,
            };
        };
        told.saved += u64::from(is_file);
        if !is_file || at.is == listed {
            return Content {
                entry,
                not_saved: false,
            };
        }
        told.changed += 1;
        let held = now.get(&key);
        let entry = Entry {
            size: Some(at.size),
            sha256: held.and_then(|held| held.whole().cloned()),
            modified: held.and_then(|held| held.changed.as_ref()?.modified.clone()),
            problem: Some(Problem::Changed),
            ..without_insides(entry)
        };
        Content {
            entry,
            not_saved: false,
        }
    }

    fn write_pieces(&self, path: &Path) -> Ran<Print> {
        let mut file = Printed::create(path)?;
        for piece in self.log.pieces(&self.state)? {
            let piece = piece?;
            if !piece.list {
                let mut line = serde_json::to_vec(&piece).map_err(io::Error::from)?;
                line.push(b'\n');
                file.write_all(&line)?;
            }
        }
        Ok(file.finish()?)
    }

    fn cut(&self, name: &str, file: PathBuf) -> io::Result<Vec<Cut>> {
        let most = self.workspace.sizes.alone.max(1);
        let length = fs::metadata(&file)?.len();
        let is_small = name.ends_with(".json");
        let most = if is_small { length.max(1) } else { most };
        let all = length.div_ceil(most).max(1);
        let cuts = (0..all).map(|n| Cut {
            path: match is_small {
                true => format!("list/{FIRST}/{name}"),
                false => format!("list/{FIRST}/{name}-{:05}-of-{all:05}", n + 1),
            },
            file: file.clone(),
            start: n * most,
            size: most.min(length - n * most),
        });
        Ok(cuts.collect())
    }

    /// Seals the batch's list like everything else. When a run before this
    /// one did that already, it stays, with the date from then. That's in there
    /// too, so it comes back with what there is.
    fn seal_list(&mut self, cuts: &[Cut], now: jiff::Timestamp) -> Ran<(Vec<Piece>, String)> {
        let dated = self.folder.join(DATED);
        let before: Option<jiff::Timestamp> = read_json(&dated);
        let mut wanted = Vec::new();
        for cut in cuts {
            wanted.push((cut.path.clone(), Some(hex(&sha256(&cut.read()?)))));
        }
        let there = self.lists()?;
        let holds = there.iter().flat_map(|piece| &piece.holds);
        let mut same = holds
            .map(|held| (held.path.clone(), held.sha256.clone()))
            .eq(wanted.iter().cloned());
        same &= before.is_some();
        if same && self.all_again {
            for piece in &there {
                same &= self.is_good(piece, None)?;
            }
        }
        if !same {
            for piece in there {
                self.take_back(&piece.name)?;
            }
            self.state = self.log.state(&HashSet::new())?;
            write_private_json(&dated, &now)?;
            let when = (now.as_second(), now.subsec_nanosecond().unsigned_abs());
            let mut sealing = None;
            for (cut, (_, sha256)) in cuts.iter().zip(wanted) {
                let ready = cut.ready(sha256, when)?;
                sealing = match sealing {
                    Some(sealing) if !self.has_room(&sealing, &ready)? => {
                        self.put(sealing)?;
                        None
                    }
                    sealing => sealing,
                };
                let mut open = match sealing.take() {
                    Some(sealing) => sealing,
                    None => self.begin(true)?,
                };
                open.add(&self.id, ready)?;
                sealing = Some(open);
            }
            if let Some(sealing) = sealing {
                self.put(sealing)?;
            }
        }
        let when = before.filter(|_| same).unwrap_or(now);
        Ok((self.lists()?, when.to_string()))
    }

    fn lists(&self) -> io::Result<Vec<Piece>> {
        let pieces = self.log.pieces(&self.state)?;
        pieces
            .filter(|piece| piece.as_ref().map_or(true, |piece| piece.list))
            .collect()
    }
}

impl Cut {
    fn read(&self) -> io::Result<Vec<u8>> {
        let mut file = File::open(&self.file)?;
        file.seek(SeekFrom::Start(self.start))?;
        let mut bytes = Vec::new();
        file.take(self.size).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn ready(&self, sha256: Option<String>, when: Moment) -> io::Result<Ready> {
        let (path, raw_path) = text(self.path.as_bytes());
        Ok(Ready {
            member: Member {
                path: self.path.clone().into(),
                is: Type::File,
                size: self.size,
                mode: 0o600,
                modified: when,
                link: Vec::new(),
            },
            held: Held {
                path,
                raw_path,
                what: What::File,
                size: self.size,
                at: 0,
                from: None,
                sha256,
                changed: None,
                part: None,
            },
            contents: self.read()?,
        })
    }
}

/// What a finished list comes to.
#[derive(Default)]
struct Told {
    counts: Counts,
    saved: u64,
    nothing: Nothing,
    years: Years,
    few: Few,
    changed: u64,
    not_saved: u64,
}

/// How many previews stand for a bundle.
const SHOWN: usize = 6;

/// A few of however many there are, evenly spread.
#[derive(Default)]
struct Few {
    kept: Vec<u64>,
    seen: usize,
    /// Every how many of them is kept.
    every: usize,
}

impl Few {
    fn add(&mut self, id: u64) {
        self.every = self.every.max(1);
        if self.kept.len() == 4 * SHOWN {
            let mut n = 0;
            self.kept.retain(|_| {
                n += 1;
                n % 2 == 1
            });
            self.every *= 2;
        }
        if self.seen.is_multiple_of(self.every) {
            self.kept.push(id);
        }
        self.seen += 1;
    }

    fn pick(&self) -> Vec<u64> {
        let all = self.kept.len();
        let some = all.min(SHOWN);
        (0..some).map(|n| self.kept[n * all / some]).collect()
    }
}

/// What was found, on its way from the workspace into a batch.
struct Insides {
    lines: io::Lines<BufReader<File>>,
    next: Option<Found>,
    previews: BufReader<File>,
    at: u64,
    to: (Printed, Printed),
}

impl Insides {
    fn open(from: &Path, batch: &Path) -> io::Result<Self> {
        let [insides, previews] = insides::paths(from);
        let to = insides::paths(batch);
        Ok(Self {
            lines: BufReader::with_capacity(1 << 20, File::open(insides)?).lines(),
            next: None,
            previews: BufReader::with_capacity(1 << 20, File::open(previews)?),
            at: 0,
            to: (Printed::create(&to[0])?, Printed::create(&to[1])?),
        })
    }

    /// Both lists have their files in the same order.
    fn of(&mut self, id: u64) -> io::Result<Option<Found>> {
        if self.next.is_none()
            && let Some(line) = self.lines.next()
        {
            self.next = Some(serde_json::from_str(&line?)?);
        }
        Ok(self.next.take_if(|found| found.id == id))
    }

    fn keep(&mut self, mut found: Found) -> io::Result<()> {
        if let Some((at, length)) = found.preview {
            let skip = at.checked_sub(self.at).ok_or(io::ErrorKind::InvalidData)?;
            self.previews.seek_relative(signed(skip))?;
            let mut preview = Vec::new();
            (&mut self.previews)
                .take(length)
                .read_to_end(&mut preview)?;
            if preview.len() as u64 != length {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            self.at = at + length;
            found.preview = Some((self.to.1.length, length));
            self.to.1.write_all(&preview)?;
        }
        let mut line = serde_json::to_vec(&found)?;
        line.push(b'\n');
        self.to.0.write_all(&line)
    }

    fn finish(self) -> io::Result<(Print, Print)> {
        if self.next.is_some() {
            // It's of a file that isn't in the list, or not in that order.
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok((self.to.0.finish()?, self.to.1.finish()?))
    }
}

/// A container that isn't what was listed. What it holds isn't known.
fn without_insides(entry: Entry) -> Entry {
    Entry {
        format: None,
        opened: None,
        same_as: None,
        cut: false,
        ..entry
    }
}

/// The list of a bundle while it's made from what its pieces have.
pub(crate) struct Gathered {
    folder: PathBuf,
    contents: Printed,
    pieces: Printed,
    told: Told,
    bytes: u64,
    this_year: i16,
    next: u64,
}

impl Gathered {
    /// In an empty folder, which gets what a save leaves in there.
    pub(crate) fn begin(folder: &Path) -> io::Result<Self> {
        let today = jiff::Timestamp::now().to_string();
        let this_year = today.get(..4).and_then(|year| year.parse().ok());
        Ok(Self {
            folder: folder.to_owned(),
            contents: Printed::create(&folder.join("contents"))?,
            pieces: Printed::create(&folder.join("pieces"))?,
            told: Told::default(),
            bytes: 0,
            this_year: this_year.unwrap_or(i16::MAX),
            next: 0,
        })
    }

    pub(crate) fn entry(&mut self, entry: Entry, not_saved: bool) -> io::Result<()> {
        let id = self.next;
        self.next += 1;
        let entry = Entry { id, ..entry };
        self.told.counts.add(&entry);
        match not_saved {
            true => self.told.not_saved += 1,
            false => self.told.years.add(&entry, None, self.this_year),
        }
        line(&mut self.contents, &Content { entry, not_saved })
    }

    /// One more file is whole.
    pub(crate) fn has_file(&mut self, size: u64) {
        self.told.saved += 1;
        self.bytes = self.bytes.saturating_add(size);
    }

    pub(crate) fn piece(&mut self, piece: &Piece) -> io::Result<()> {
        line(&mut self.pieces, piece)
    }

    pub(crate) fn finish(self, saved: String, lists: Vec<Piece>, broken_pieces: u64) -> Done<()> {
        let empty = |name: &str| Printed::create(&self.folder.join(name))?.finish();
        let batch = Batch {
            version: VERSION,
            number: FIRST,
            saved,
            files: self.told.saved,
            bytes: self.bytes,
            changed: 0,
            not_saved: self.told.not_saved,
            insides: empty("insides")?,
            previews: empty("previews")?,
            counts: self.told.counts,
            nothing: self.told.nothing,
            years: self.told.years,
            shown: Vec::new(),
            contents: self.contents.finish()?,
            pieces: self.pieces.finish()?,
            lists,
            no_list: Some(NoList { broken_pieces }),
        };
        write_private_json(&self.folder.join("batch.json"), &batch)
    }
}

fn line(to: &mut Printed, of: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(of)?;
    line.push(b'\n');
    to.write_all(&line)
}

/// Writes a file, and says what it has to be from then on.
pub(crate) struct Printed {
    file: BufWriter<File>,
    sha256: Sha256,
    length: u64,
}

impl Printed {
    pub(crate) fn create(path: &Path) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        Ok(Self {
            file: BufWriter::with_capacity(1 << 20, options.open(path)?),
            sha256: Sha256::new(),
            length: 0,
        })
    }

    pub(crate) fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file.write_all(bytes)?;
        self.sha256.update(bytes);
        self.length += bytes.len() as u64;
        Ok(())
    }

    pub(crate) fn finish(self) -> io::Result<Print> {
        let file = self.file.into_inner().map_err(|error| error.into_error())?;
        sync_file(&file)?;
        Ok(Print {
            length: self.length,
            sha256: hex(&self.sha256.finalize()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_years_files_are_from() {
        let mut years = Years::default();
        for (kind, modified, taken, counts) in [
            (
                "photo",
                Some("2020-01-01T10:00:00Z"),
                Some("2009-07-04T12:00:00"),
                true,
            ),
            ("photo", Some("2009-01-01T10:00:00Z"), None, true),
            // The camera's clock was never set, so it's the file's own date.
            (
                "photo",
                Some("2011-01-01T10:00:00Z"),
                Some("1980-01-01T00:00:12"),
                true,
            ),
            ("document", Some("1987-05-01T10:00:00"), None, true),
            ("document", Some("1980-01-01T00:00:00"), None, false),
            ("document", Some("1970-01-01T00:00:00Z"), None, false),
            ("document", Some("2031-01-01T00:00:00Z"), None, false),
            ("document", Some("who knows"), None, false),
            ("document", Some("ä"), None, false),
            ("document", None, None, false),
            ("other", Some("1995-01-01T10:00:00Z"), None, false),
            ("bundle", Some("1995-01-01T10:00:00Z"), None, false),
        ] {
            let entry = serde_json::json!({
                "id": 0, "path": "a", "what": "file", "kind": kind, "modified": modified,
            });
            let before: u64 = years.0.values().sum();
            years.add(&serde_json::from_value(entry).unwrap(), taken, 2026);
            let after: u64 = years.0.values().sum();
            assert_eq!(after > before, counts, "{kind} {modified:?} {taken:?}");
        }
        assert_eq!(years.0, BTreeMap::from([(1987, 1), (2009, 2), (2011, 1)]));
    }

    #[test]
    fn a_few_from_all_over() {
        for all in [0, 1, 5, 6, 7, 23, 24, 25, 49, 1000, 100_000] {
            let mut few = Few::default();
            (0..all).for_each(|id| few.add(id));
            let picked = few.pick();
            assert_eq!(picked.len() as u64, all.min(6));
            assert!(picked.is_sorted_by(|a, b| a < b), "{picked:?}");
            // The first one is, and the last one isn't far from the end.
            assert_eq!(picked.first(), (all > 0).then_some(&0));
            assert!(
                picked.last().is_none_or(|last| *last >= all / 2),
                "{all}: {picked:?}"
            );
        }
    }
}
