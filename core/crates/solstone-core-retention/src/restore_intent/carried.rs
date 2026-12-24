// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Leftovers a whole-journal restore finds in what it just copied.
//!
//! A backup reads a journal while its jobs run, so it can carry a job's working
//! folder, or the record of a file on its way back. In a restored journal nobody
//! is left to finish them, and every retry copies them again, so a restore that
//! refused them would never let its owner in.
//!
//! What the rest of the copy proves to be spare goes. An original goes back into
//! its recording. Everything else is kept whole under another name, where
//! nothing counts it. A source that can't be read proves nothing.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, BufRead as _};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::activity_obligations::{
    IntentRead, NativeObligation, observe_obligations,
};
use solstone_core_journal_io::durability::{SET_ASIDE_MARKER, set_aside_into};
use solstone_core_journal_io::entry::sync_dir;
#[cfg(unix)]
use solstone_core_journal_io::entry::sync_root;
use solstone_core_journal_io::journal_root::{JournalEntryKind, JournalRoot};
use solstone_core_journal_io::media::{
    InterruptedOriginal, InterruptedOriginalDecision, InterruptedRemovalResolution, MediaDigest,
    MediaDirectory, MediaEntry, REMOVAL_RECORD_LEAF, digest_reader, exclusive_local_activity,
    resolve_interrupted_removal, retire_unrecorded_stage_where,
};
use solstone_core_journal_io::paths::{PathOrDay, day_dirs, read_day_segments};
use solstone_core_removals::{Action, Entry, Event, Unit, history};
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};
use solstone_core_trash::{Item, State, claimed_paths, held_file, holding};

use super::abandoned::local::{Leaf, download_stage_location, finish_recorded_restore};
use super::abandoned::{local::remove_intent, platform_miss};
use super::{RESTORE_DOWNLOAD_LEAF, RestoreIntent, selected_name};
use crate::archive_approval::READBACK_DOWNLOAD_LEAF;
use crate::archive_catalog::{ArchiveWitness, JournalCatalog, read_complete_catalog};
use crate::door::settled_census;
use crate::layout::parse_segment_rel;

const OFFLOAD: &str = "health/offload";
const NOWHERE: &str = "no recording and nothing in the trash holds the same file";

/// What became of one leftover.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CarriedOutcome {
    /// Its original went back into its recording.
    PutBack,
    /// It held nothing but a spare copy, or nothing at all.
    Removed,
    /// Kept whole at `to`, relative to the journal.
    SetAside { to: PathBuf, why: &'static str },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CarriedLeftover {
    /// Where the copy put it, relative to the journal.
    pub relative: PathBuf,
    pub outcome: CarriedOutcome,
}

/// Settle every leftover a whole-journal restore copied from its backup.
///
/// Call only from a restore that hasn't let anyone into the journal yet, after
/// everything that removes files the backup doesn't hold: an original put back
/// is such a file. `repository` names the backup's repository, and is asked only
/// when something depends on it. Storage that is not exclusive-local is left
/// alone, as every other recovery leaves it.
pub fn settle_carried_leftovers(
    activity: &Arc<ActivityLease>,
    repository: &dyn Fn() -> Option<String>,
) -> io::Result<Vec<CarriedLeftover>> {
    if !exclusive_local_activity(activity)? {
        return platform_miss(None);
    }
    let mut settling = Settling {
        activity,
        journal: activity.journal_root().canonical_path(),
        repository,
        repository_id: OnceCell::new(),
        catalog: OnceCell::new(),
        trash: OnceCell::new(),
        deletions: OnceCell::new(),
        recorded_leaves: BTreeMap::new(),
        reasons: BTreeMap::new(),
        settled: Vec::new(),
    };
    // In this order: an original put back can be a restore record, and a record
    // says what its download is called.
    settling.removals()?;
    settling.records()?;
    settling.copies()?;
    settling.set_aside_the_rest()?;
    Ok(settling.settled)
}

/// Every leftover in the journal. Another program replacing a status file can
/// spoil a look, so one spoiled that way is taken again.
pub fn leftovers_here(root: &Arc<JournalRoot>) -> io::Result<Vec<NativeObligation>> {
    settled_census(|| observe_obligations(root))
        .map(|found| found.into_entries())
        .map_err(io::Error::other)
}

/// What the trash holds, read whole or not at all.
struct Trash {
    /// Waiting there, so their owner can still get them back.
    waiting: Vec<Item>,
    /// Every path any item claims, whatever its state.
    claimed: BTreeSet<String>,
}

enum Recording {
    Live,
    Gone,
    /// It can't be told, so nothing may depend on it.
    Unclear,
}

/// One folder holding a single file that may be a spare copy.
struct Copy {
    relative: PathBuf,
    entry: MediaEntry,
    leaf: std::ffi::OsString,
    digest: MediaDigest,
    spare: Spare,
}

/// What makes a [`Copy`] spare.
enum Spare {
    Yes,
    /// The same contents under one of these names, in a recording or waiting in
    /// the trash.
    IfHere(Vec<String>, &'static str),
    /// The same, or it is the beginning of a file with one of these names: the
    /// backup read it while it was being made.
    IfHereOrBegun(Vec<String>, &'static str),
}

impl Spare {
    fn names(&self) -> &[String] {
        match self {
            Self::Yes => &[],
            Self::IfHere(names, _) | Self::IfHereOrBegun(names, _) => names,
        }
    }
}

struct Settling<'a> {
    activity: &'a Arc<ActivityLease>,
    journal: &'a Path,
    repository: &'a dyn Fn() -> Option<String>,
    repository_id: OnceCell<Option<String>>,
    catalog: OnceCell<Option<JournalCatalog>>,
    trash: OnceCell<Option<Trash>>,
    deletions: OnceCell<Option<Vec<Entry>>>,
    /// The leaf each readable restore record gives its own download folder.
    recorded_leaves: BTreeMap<String, String>,
    /// Why something is still there, for the log.
    reasons: BTreeMap<PathBuf, &'static str>,
    settled: Vec<CarriedLeftover>,
}

impl Settling<'_> {
    fn look(&self) -> io::Result<Vec<NativeObligation>> {
        self.activity.revalidate().map_err(io::Error::other)?;
        leftovers_here(self.activity.journal_root())
    }

    fn folders(&self) -> io::Result<Vec<(PathBuf, MediaEntry)>> {
        Ok(self
            .look()?
            .into_iter()
            .filter_map(|found| match found {
                NativeObligation::Stage { relative, entry }
                    if entry.kind == JournalEntryKind::Directory =>
                {
                    Some((relative, entry))
                }
                _ => None,
            })
            .collect())
    }

    fn parent(&self, relative: &Path) -> io::Result<Arc<MediaDirectory>> {
        MediaDirectory::open(
            Arc::clone(self.activity.journal_root()),
            relative.parent().unwrap_or(Path::new("")),
        )
    }

    fn settle(&mut self, relative: PathBuf, outcome: CarriedOutcome) {
        log::info!(
            "restore: a leftover from the backup, {}: {outcome:?}",
            relative.display()
        );
        self.settled.push(CarriedLeftover { relative, outcome });
        after_each();
    }

    fn catalog(&self) -> Option<&JournalCatalog> {
        self.catalog
            .get_or_init(|| {
                read_complete_catalog(self.activity.journal_root())
                    .map_err(|error| log::warn!("restore: the offload record: {error}"))
                    .ok()
            })
            .as_ref()
    }

    fn trash(&self) -> Option<&Trash> {
        self.trash
            .get_or_init(|| {
                let read = || {
                    Ok::<_, solstone_core_trash::TrashError>(Trash {
                        waiting: holding(self.journal)?
                            .into_iter()
                            .filter(|item| item.state == State::Trashed)
                            .collect(),
                        claimed: claimed_paths(self.journal, "")?,
                    })
                };
                read()
                    .map_err(|error| log::warn!("restore: the trash: {error}"))
                    .ok()
            })
            .as_ref()
    }

    /// The whole deletion record, or `None` when any entry of it can't be read.
    fn deletions(&self) -> Option<&Vec<Entry>> {
        self.deletions
            .get_or_init(|| {
                history(self.journal, usize::MAX)
                    .map_err(|error| log::warn!("restore: the deletion record: {error}"))
                    .ok()
                    .filter(|record| record.total == record.entries.len())
                    .map(|record| record.entries)
            })
            .as_ref()
    }

    fn repository_id(&self) -> Option<&str> {
        self.repository_id
            .get_or_init(|| (self.repository)())
            .as_deref()
    }

    /// An upload that can still be brought back from this very backup. One that
    /// went to an earlier destination can't be.
    fn offered(&self, matches: impl Fn(&ArchiveWitness) -> bool) -> bool {
        self.active(&matches)
            && self.repository_id().is_some_and(|repository| {
                self.active(|upload| {
                    matches(upload) && upload.repository_id.as_deref() == Some(repository)
                })
            })
    }

    fn active(&self, matches: impl Fn(&ArchiveWitness) -> bool) -> bool {
        self.catalog().is_some_and(|catalog| {
            segments(catalog)
                .flat_map(|segment| &segment.active)
                .any(matches)
        })
    }

    // --- originals an approval had moved ---------------------------------

    fn removals(&mut self) -> io::Result<()> {
        for (relative, entry) in self.folders()? {
            let Ok(parent) = self.parent(&relative) else {
                continue;
            };
            let resolved = resolve_interrupted_removal(
                self.activity,
                &parent,
                &entry.name,
                entry.identity,
                |original| self.decide(&relative, &original),
            );
            match resolved {
                // Not a removal's.
                Ok(None) => {}
                Ok(Some(InterruptedRemovalResolution::Returned)) => {
                    self.settle(relative, CarriedOutcome::PutBack);
                }
                Ok(Some(
                    InterruptedRemovalResolution::Discarded
                    | InterruptedRemovalResolution::Finished,
                )) => self.settle(relative, CarriedOutcome::Removed),
                Err(error) => {
                    log::warn!("restore: {}: {error}", relative.display());
                    self.reasons
                        .insert(relative, "its original has no proven place to go");
                }
            }
        }
        Ok(())
    }

    fn decide(
        &self,
        stage: &Path,
        original: &InterruptedOriginal<'_>,
    ) -> io::Result<InterruptedOriginalDecision> {
        let record = original.record;
        let folder = stage.parent().unwrap_or(Path::new("")).join(&record.source);
        let file = folder.join(&record.name);
        if holds(&self.journal.join(&file), original.contents) {
            return Ok(InterruptedOriginalDecision::Remove);
        }
        // Anything but a recording is a restore record on its way out.
        let Some((folder_rel, file_rel)) = slashed(&folder).zip(slashed(&file)) else {
            return Err(io::Error::other("its place can't be named"));
        };
        let Some((day, stream, dir)) = parse_segment_rel(&folder_rel) else {
            return if self.journal.join(&folder).is_dir() {
                Ok(InterruptedOriginalDecision::PutBack)
            } else {
                Err(io::Error::other("its folder isn't here"))
            };
        };
        let recording = recording(&self.journal.join(&folder));
        let place = Place {
            day: &day,
            stream: &stream,
            dir: &dir,
            name: &record.name,
            folder: &folder_rel,
            file: &file_rel,
        };
        if self.waits_in_trash(&file_rel, original.contents)
            || self.erased_for_good(&self.journal.join(stage), &place, &recording)
        {
            return Ok(InterruptedOriginalDecision::Remove);
        }
        match recording {
            // The name must be free and the contents its record's, or the
            // original stays where it is.
            Recording::Live => Ok(InterruptedOriginalDecision::PutBack),
            Recording::Gone => Err(io::Error::other("its recording isn't here")),
            Recording::Unclear => Err(io::Error::other("its recording can't be read")),
        }
    }

    /// The same contents wait in the trash under `file`, so the owner can get
    /// them back from there.
    fn waits_in_trash(&self, file: &str, contents: &MediaDigest) -> bool {
        self.trash().is_some_and(|trash| {
            trash
                .waiting
                .iter()
                .filter(|item| item.paths.iter().any(|held| within(file, held)))
                .any(|item| {
                    held_file(self.journal, &item.id, file).is_ok_and(|path| holds(&path, contents))
                })
        })
    }

    /// Whether the owner erased this original after its folder was made. This is
    /// the one proof that removes something found nowhere else, so whatever
    /// can't be read or could mean something else answers no.
    fn erased_for_good(&self, stage: &Path, place: &Place<'_>, recording: &Recording) -> bool {
        let (Some(trash), Some(deletions)) = (self.trash(), self.deletions()) else {
            return false;
        };
        let gone = matches!(recording, Recording::Gone);
        if trash
            .claimed
            .iter()
            .any(|held| within(place.file, held) || (gone && within(held, place.folder)))
        {
            return false;
        }
        // Written once, before the original moved, and a restore keeps its time.
        let Some(since) = modified_ms(&stage.join(REMOVAL_RECORD_LEAF)) else {
            return false;
        };
        let mut events = Vec::new();
        for entry in deletions {
            let concerns = match &entry.unit {
                Unit::Segment {
                    day,
                    stream,
                    segment,
                } => gone && place.is_in(day, stream, segment),
                Unit::Original {
                    day,
                    stream,
                    segment,
                    file,
                } => place.is_in(day, stream, segment) && file == place.name,
                Unit::Originals {
                    day,
                    stream,
                    segment,
                    files,
                } => {
                    place.is_in(day, stream, segment) && files.iter().any(|file| file == place.name)
                }
                _ => false,
            };
            if !concerns || about_something_else(entry) {
                continue;
            }
            let Ok(at) = entry.at.parse::<jiff::Timestamp>() else {
                return false;
            };
            if at.as_millisecond() >= since {
                events.push((at.as_millisecond(), entry.event));
            }
        }
        events.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let mut events = events.into_iter().map(|(_, event)| event);
        match events.next() {
            Some(Event::Removed) => true,
            // An older trash item erased later says nothing about an original
            // that came after it. One trashed since, and erased, is this one.
            Some(Event::Erased) => {
                events.find(|event| *event != Event::Erased) == Some(Event::Trashed)
            }
            _ => false,
        }
    }

    // --- records of a file on its way back --------------------------------

    fn records(&mut self) -> io::Result<()> {
        for found in self.look()? {
            let NativeObligation::Intent {
                relative,
                entry,
                contents,
            } = found
            else {
                continue;
            };
            match self.end_record(&entry, &contents) {
                Ok(()) => self.settle(relative, CarriedOutcome::Removed),
                Err(reason) => {
                    self.reasons.insert(relative, reason);
                }
            }
        }
        Ok(())
    }

    /// Its file is in its recording, or can still be brought back. Otherwise
    /// this record may be the last trace of it.
    fn end_record(
        &mut self,
        entry: &MediaEntry,
        contents: &IntentRead,
    ) -> Result<(), &'static str> {
        const UNREADABLE: &str = "it can't be read as a restore record";
        let IntentRead::Complete {
            operation_id,
            bytes,
        } = contents
        else {
            return Err(UNREADABLE);
        };
        let intent = RestoreIntent::decode(Ok(bytes)).map_err(|_| UNREADABLE)?;
        if intent.event.operation_id != *operation_id {
            return Err(UNREADABLE);
        }
        self.recorded_leaves.insert(
            intent.stage.stage_name.clone(),
            intent.stage.leaf_name.clone(),
        );
        if self.catalog().is_none() {
            return Err("the offload record can't be read");
        }
        let file = self
            .journal
            .join(intent.locator.relative_segment())
            .join(selected_name(&intent));
        // The offload record can already say this file came back. Then nobody
        // will finish taking it out of the offer that names it.
        let finished = holds(&file, &intent.expected_digest())
            && finish_recorded_restore(self.activity.journal_root(), &intent).is_ok();
        if !finished && !self.offered(|upload| upload.witness_id == intent.witness.witness_id) {
            return Err("its file isn't here, and this backup isn't known to hold it");
        }
        remove_intent(self.activity, entry, operation_id, bytes)
            .map_err(|_| "it couldn't be removed")
    }

    // --- downloads, and copies made for an upload -------------------------

    fn copies(&mut self) -> io::Result<()> {
        let mut copies = Vec::new();
        for (relative, entry) in self.folders()? {
            let Ok(parent) = self.parent(&relative) else {
                continue;
            };
            let Ok(Some(files)) = parent
                .open_child(&entry.name)
                .and_then(|folder| folder.map_or(Ok(None), |folder| folder.entries(1)))
            else {
                // Said already, when it holds an original an approval had moved.
                self.reasons
                    .entry(relative)
                    .or_insert("it doesn't hold a single file");
                continue;
            };
            let Some(file) = files.first() else {
                self.retire(relative, &entry, &|_| false);
                continue;
            };
            match self.copy(&relative, &entry, &parent, file) {
                Ok(copy) => copies.push(copy),
                Err(reason) => {
                    self.reasons.entry(relative).or_insert(reason);
                }
            }
        }
        let here = self.found_in_recordings(&copies);
        let mut begun = Vec::new();
        for copy in copies {
            let held = |name: &String| {
                here.contains(&(name.clone(), copy.digest.sha256.clone()))
                    || self.any_waits_in_trash(name, |path| holds(path, &copy.digest))
            };
            match copy.spare {
                Spare::Yes => self.retire_copy(&copy),
                ref spare if spare.names().iter().any(held) => self.retire_copy(&copy),
                Spare::IfHere(_, reason) => {
                    self.reasons.insert(copy.relative, reason);
                }
                Spare::IfHereOrBegun(..) => begun.push(copy),
            }
        }
        for (copy, found) in self.found_begun(begun) {
            match copy.spare {
                Spare::IfHereOrBegun(_, reason) if !found => {
                    self.reasons.insert(copy.relative, reason);
                }
                _ => self.retire_copy(&copy),
            }
        }
        Ok(())
    }

    fn retire_copy(&mut self, copy: &Copy) {
        self.retire(copy.relative.clone(), &copy.entry, &|leaf| {
            leaf == copy.leaf
        });
    }

    fn retire(&mut self, relative: PathBuf, entry: &MediaEntry, accept: &dyn Fn(&OsStr) -> bool) {
        let retired = self.parent(&relative).and_then(|parent| {
            retire_unrecorded_stage_where(
                self.activity,
                &parent,
                &entry.name,
                entry.identity,
                accept,
            )
        });
        match retired {
            Ok(_) => self.settle(relative, CarriedOutcome::Removed),
            Err(error) => {
                log::warn!("restore: {}: {error}", relative.display());
                self.reasons.insert(relative, "it couldn't be removed");
            }
        }
    }

    fn copy(
        &self,
        relative: &Path,
        entry: &MediaEntry,
        parent: &Arc<MediaDirectory>,
        file: &MediaEntry,
    ) -> Result<Copy, &'static str> {
        const UNREADABLE: &str = "its file can't be read";
        const UNKNOWN: &str = "nothing says what it was";
        let leaf = file.name.to_str().ok_or(UNKNOWN)?;
        let recorded = entry
            .name
            .to_str()
            .and_then(|name| self.recorded_leaves.get(name));
        let download = recorded.is_some_and(|recorded| recorded == leaf)
            || match download_stage_location(relative) {
                Some((_, Leaf::Download(_))) => leaf == RESTORE_DOWNLOAD_LEAF,
                Some((_, Leaf::RootCopy)) => leaf == READBACK_DOWNLOAD_LEAF,
                None => false,
            };
        let upload = matches!(download_stage_location(relative), Some((_, Leaf::RootCopy)))
            && super::abandoned::local::root_copy(&file.name);
        if file.kind != JournalEntryKind::RegularFile || !(download || upload) {
            return Err(UNKNOWN);
        }
        let digest = parent
            .open_child(&entry.name)
            .ok()
            .flatten()
            .and_then(|folder| folder.observe_file(&file.name).ok().flatten())
            .ok_or(UNREADABLE)?
            .digest;
        let spare = if download {
            self.spare_download(relative, &digest)?
        } else {
            self.spare_upload(leaf, &digest)
        };
        Ok(Copy {
            relative: relative.to_owned(),
            entry: entry.clone(),
            leaf: file.name.clone(),
            digest,
            spare,
        })
    }

    /// A download is spare while its upload can be brought back again, or when
    /// it never finished. A whole one whose upload no longer counts may be all
    /// that is left of a file the offload record calls local.
    fn spare_download(&self, relative: &Path, digest: &MediaDigest) -> Result<Spare, &'static str> {
        let same = |upload: &ArchiveWitness| {
            upload.file.bytes == digest.size && upload.file.sha256 == digest.sha256
        };
        if self.offered(same) {
            return Ok(Spare::Yes);
        }
        let catalog = self.catalog().ok_or("the offload record can't be read")?;
        let day = day_of(relative);
        // A bring-back starts from what the record says of that day. If it says
        // nothing, or lost a line, the backup came without what names this, and
        // it may be a whole file.
        if let Some(day) = day {
            if !catalog
                .days
                .iter()
                .any(|known| known.day == day && !known.segments.is_empty())
            {
                return Err("the offload record has nothing for its day");
            }
            if self.lost_a_line(day) {
                return Err("the offload record of its day lost a line");
            }
        }
        let names = |matches: &dyn Fn(&ArchiveWitness) -> bool| -> Vec<String> {
            segments(catalog)
                .flat_map(|segment| &segment.history)
                .flat_map(|manifest| &manifest.files)
                .filter(|upload| matches(upload))
                .map(|upload| upload.file.name.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        };
        let whole = names(&same);
        Ok(if !whole.is_empty() {
            Spare::IfHere(whole, "it's a whole file that isn't in its recording")
        } else if day.is_some() {
            Spare::Yes
        } else {
            // Nothing says which day this one is from, so nothing says that its
            // record is here. Its original normally still is.
            Spare::IfHereOrBegun(names(&|upload| upload.file.bytes > digest.size), NOWHERE)
        })
    }

    /// Whether a line of a day's offload record was cut off and set aside. It
    /// may have named the only copy of a file.
    fn lost_a_line(&self, day: &str) -> bool {
        let cut = format!("{day}{SET_ASIDE_MARKER}");
        fs::read_dir(self.journal.join(OFFLOAD)).map_or(true, |mut files| {
            files.any(|file| {
                file.map_or(true, |file| {
                    file.file_name().to_string_lossy().starts_with(&cut)
                })
            })
        })
    }

    /// A copy made for an upload is spare when that upload counts in this very
    /// backup. Its original normally never moved.
    fn spare_upload(&self, name: &str, digest: &MediaDigest) -> Spare {
        let uploaded = |upload: &ArchiveWitness| {
            upload.file.name == name
                && upload.file.bytes == digest.size
                && upload.file.sha256 == digest.sha256
        };
        if self.offered(uploaded) {
            return Spare::Yes;
        }
        Spare::IfHereOrBegun(vec![name.to_owned()], NOWHERE)
    }

    /// Which wanted files a live recording holds, as name and digest. One pass
    /// for all of them, and only a file of the right name and size is read.
    fn found_in_recordings(&self, copies: &[Copy]) -> BTreeSet<(String, String)> {
        let mut wanted: BTreeMap<&str, BTreeSet<u64>> = BTreeMap::new();
        for copy in copies {
            for name in copy.spare.names() {
                wanted.entry(name).or_default().insert(copy.digest.size);
            }
        }
        let mut found = BTreeSet::new();
        if wanted.is_empty() {
            return found;
        }
        self.each_live_recording(|folder| {
            for (name, sizes) in &wanted {
                let path = folder.join(name);
                if let Some(digest) = digest_of(&path, |size| sizes.contains(&size)) {
                    found.insert(((*name).to_owned(), digest.sha256));
                }
            }
        });
        found
    }

    /// Whether each copy is the beginning of a file with one of its names, in a
    /// live recording or waiting in the trash.
    fn found_begun(&self, copies: Vec<Copy>) -> Vec<(Copy, bool)> {
        let mut copies: Vec<_> = copies
            .into_iter()
            .map(|copy| {
                let file = self.journal.join(&copy.relative).join(&copy.leaf);
                let found = copy
                    .spare
                    .names()
                    .iter()
                    .any(|name| self.any_waits_in_trash(name, |path| begins(path, &file)));
                (copy, file, found)
            })
            .collect();
        if copies.iter().any(|(_, _, found)| !found) {
            self.each_live_recording(|folder| {
                for (copy, file, found) in &mut copies {
                    *found = *found
                        || copy
                            .spare
                            .names()
                            .iter()
                            .any(|name| begins(&folder.join(name), file));
                }
            });
        }
        copies
            .into_iter()
            .map(|(copy, _, found)| (copy, found))
            .collect()
    }

    fn each_live_recording(&self, mut visit: impl FnMut(&Path)) {
        for day in day_dirs(self.journal).unwrap_or_default().values() {
            let Ok(day) = read_day_segments(self.journal, PathOrDay::Directory(day), |_| true)
            else {
                continue;
            };
            for segment in day.segments {
                if matches!(recording(segment.path()), Recording::Live) {
                    visit(segment.path());
                }
            }
        }
    }

    /// Whether a file of this name that answers `same` waits in the trash, in
    /// whatever recording it came from.
    fn any_waits_in_trash(&self, name: &str, same: impl Fn(&Path) -> bool) -> bool {
        self.trash().is_some_and(|trash| {
            trash.waiting.iter().any(|item| {
                item.paths.iter().any(|held| {
                    let file = if held.rsplit('/').next() == Some(name) {
                        held.clone()
                    } else {
                        format!("{held}/{name}")
                    };
                    held_file(self.journal, &item.id, &file).is_ok_and(|path| same(&path))
                })
            })
        })
    }

    // --- everything else ---------------------------------------------------

    fn set_aside_the_rest(&mut self) -> io::Result<()> {
        let left = self.look()?;
        if left.is_empty() {
            return Ok(());
        }
        let offload = self.journal.join(OFFLOAD);
        fs::create_dir_all(&offload)?;
        let mut parents = BTreeSet::new();
        for found in left {
            let (NativeObligation::Stage { relative, .. }
            | NativeObligation::Intent { relative, .. }) = found;
            let moved =
                set_aside_into(&self.journal.join(&relative), &offload, &kept_as(&relative))?;
            let to = moved
                .strip_prefix(self.journal)
                .map_err(io::Error::other)?
                .to_owned();
            let why = self
                .reasons
                .get(&relative)
                .copied()
                .unwrap_or("nothing says what it was");
            log::warn!(
                "restore: a leftover from the backup, {}, is kept as {}: {why}",
                relative.display(),
                to.display()
            );
            parents.insert(relative.parent().and_then(slashed).unwrap_or_default());
            self.settled.push(CarriedLeftover {
                relative,
                outcome: CarriedOutcome::SetAside { to, why },
            });
            after_each();
        }
        // The new names first, so a power cut can't lose both.
        sync_dir(self.journal, OFFLOAD).map_err(io::Error::other)?;
        for parent in parents {
            // Windows has no flush for a folder's own entries.
            #[cfg(unix)]
            if parent.is_empty() {
                sync_root(self.journal).map_err(io::Error::other)?;
            }
            if !parent.is_empty() {
                sync_dir(self.journal, &parent).map_err(io::Error::other)?;
            }
        }
        Ok(())
    }
}

/// Where a stop between two leftovers would fall.
fn after_each() {
    #[cfg(all(test, feature = "full-tests"))]
    tests::stop_here();
}

/// Where an original belongs.
struct Place<'a> {
    day: &'a str,
    stream: &'a str,
    dir: &'a str,
    name: &'a str,
    folder: &'a str,
    file: &'a str,
}

impl Place<'_> {
    fn is_in(&self, day: &str, stream: &str, dir: &str) -> bool {
        self.day == day && self.stream == stream && self.dir == dir
    }
}

/// An entry that names the original without saying its owner let it go: erasing
/// it from the backups, which is recorded whenever that finishes, or what a
/// recover replaced.
fn about_something_else(entry: &Entry) -> bool {
    match entry.action {
        Action::BackupErase
        | Action::BackupEraseShared
        | Action::BackupEraseStays
        | Action::BackupErasePartly => true,
        Action::Recover => entry.event == Event::Erased,
        _ => false,
    }
}

fn segments(
    catalog: &JournalCatalog,
) -> impl Iterator<Item = &crate::archive_catalog::SegmentCatalog> {
    catalog.days.iter().flat_map(|day| &day.segments)
}

fn recording(folder: &Path) -> Recording {
    match (fs::symlink_metadata(folder), owner_deletion_state(folder)) {
        (_, Ok(OwnerDeletionState::Deleted | OwnerDeletionState::Staged)) => Recording::Gone,
        (Ok(found), Ok(OwnerDeletionState::Live)) if found.is_dir() => Recording::Live,
        (Err(error), Ok(OwnerDeletionState::Live)) if error.kind() == io::ErrorKind::NotFound => {
            Recording::Gone
        }
        _ => Recording::Unclear,
    }
}

/// The day a folder is in, when it is under one.
fn day_of(relative: &Path) -> Option<&str> {
    relative
        .strip_prefix("chronicle")
        .ok()?
        .components()
        .next()?
        .as_os_str()
        .to_str()
}

/// What a leftover is called once it is set aside: its own name without the
/// leading dot, after the day and stream it was in. A removal record names its
/// recording but not those.
fn kept_as(relative: &Path) -> String {
    let name = |part: &OsStr| part.to_string_lossy().trim_start_matches('.').to_owned();
    relative
        .strip_prefix("chronicle")
        .ok()
        .or_else(|| relative.file_name().map(Path::new))
        .unwrap_or(relative)
        .iter()
        .map(name)
        .collect::<Vec<_>>()
        .join(".")
}

/// Whether `path` is `held` or something in it.
fn within(path: &str, held: &str) -> bool {
    path.strip_prefix(held)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn slashed(relative: &Path) -> Option<String> {
    relative
        .components()
        .map(|part| match part {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
}

fn digest_of(path: &Path, size: impl Fn(u64) -> bool) -> Option<MediaDigest> {
    let found = fs::symlink_metadata(path).ok()?;
    if !found.is_file() || !size(found.len()) {
        return None;
    }
    digest_reader(&mut fs::File::open(path).ok()?).ok()
}

fn holds(path: &Path, contents: &MediaDigest) -> bool {
    digest_of(path, |size| size == contents.size).is_some_and(|digest| digest == *contents)
}

/// Whether `whole` starts with all of `part`. Two files that differ are told
/// apart at the first block that does.
fn begins(whole: &Path, part: &Path) -> bool {
    let open = |path: &Path| -> io::Result<fs::File> {
        if fs::symlink_metadata(path)?.is_file() {
            fs::File::open(path)
        } else {
            Err(io::Error::other("not a file"))
        }
    };
    let same = || -> io::Result<bool> {
        let mut whole = io::BufReader::new(open(whole)?);
        let mut part = io::BufReader::new(open(part)?);
        loop {
            let ours = part.fill_buf()?;
            if ours.is_empty() {
                return Ok(true);
            }
            let theirs = whole.fill_buf()?;
            let read = ours.len().min(theirs.len());
            if read == 0 || ours.iter().zip(theirs).any(|(ours, theirs)| ours != theirs) {
                return Ok(false);
            }
            part.consume(read);
            whole.consume(read);
        }
    };
    same().unwrap_or(false)
}

fn modified_ms(path: &Path) -> Option<i64> {
    let since = fs::symlink_metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?;
    i64::try_from(since.as_millis()).ok()
}

#[cfg(all(test, feature = "full-tests"))]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::disallowed_methods,
    reason = "native fixture assertions"
)]
mod tests;
