// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a restored journal's record says was brought back, and its backup
//! doesn't hold.
//!
//! A backup reads the recordings first and the record later, so a file that came
//! back in between is in the record and nowhere else. The uploaded copy is still
//! in the storage. The record lists it again, with the line an upload leaves,
//! which every version reads.
//!
//! Its owner is then offered the copy, so anything that can't be read, or could
//! mean they let go of the file, leaves it out.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::atomic::atomic_replace;
use solstone_core_journal_io::media::exclusive_local_activity;
use solstone_core_journal_io::{AtomicWriteOptions, JournalRoot};
use solstone_core_removals::{Entry, Event as Removal, Unit, history};
use solstone_core_trash::claimed_paths;

use super::{BroughtBack, Line, lines_of, place, same_file};
use crate::archive_catalog::codec::{Event, fold_lines, valid_day};
use crate::archive_catalog::{DayCatalog, FormerCopy, JournalCatalog};
use crate::archive_proof::ArchiveFileProof;
use crate::mark_mutation::withdraw_restored_witness;
use crate::original_deletion::{RawReleaseClass, whole_original_deletions};
use crate::restore_intent::{
    Recording, erased_from_backups, lost_a_line, recording, replaced_by_a_recover, within,
};

const RECORD: &str = "health/offload";
/// The ZIP a journal was merged from. Recordings from it stay without it.
const MERGED_ZIP: &str = "journal_archive_zip";

/// What a restore knows of the backup it copied from.
pub struct CopiedBackup {
    /// When it was begun, in Unix seconds.
    pub began: i64,
    /// The full id of everything its storage lists, uploads and backups.
    pub listed: BTreeSet<String>,
}

/// Whether [`list_again`] would have anything to look into. Reads only.
pub fn some_may_be_missing(root: &Arc<JournalRoot>) -> bool {
    whole_days(root.canonical_path()).is_ok_and(|record| !here(root, &record).missing().is_empty())
}

/// List each copy that was brought back while the backup ran, and is nowhere
/// now, as in the backup again, and say how many. Call with a freshly acquired
/// lease, once the journal's recordings are in place.
pub fn list_again(activity: &Arc<ActivityLease>, backup: &CopiedBackup) -> io::Result<usize> {
    let root = activity.journal_root();
    if !exclusive_local_activity(activity)? {
        return Err(io::Error::other(
            "this storage can be written from elsewhere",
        ));
    }
    let record = whole_days(root.canonical_path())?;
    let files = here(root, &record);
    let look = Look {
        journal: root.canonical_path(),
        files: &files,
        backup,
        last_runs: last_runs(root.canonical_path(), &record, backup.began),
        trash: OnceCell::new(),
        removals: OnceCell::new(),
    };
    let mut again = BTreeMap::<_, BTreeMap<_, Vec<_>>>::new();
    for copy in files.missing() {
        let (day, stream, segment, name, ..) = copy.content();
        let Some(former) = former(&copy) else {
            continue;
        };
        match look.left_out(&copy, former) {
            Some(why) => log::info!(
                "restore: {day}/{stream}/{segment}/{name} was brought back and isn't here, \
                 and isn't offered again: {why}"
            ),
            None => again
                .entry(day)
                .or_default()
                .entry(&copy.witness.manifest_id)
                .or_default()
                .push((copy, former.uploaded)),
        }
    }
    activity.revalidate().map_err(io::Error::other)?;
    let mut listed = 0_usize;
    for (day, uploads) in &again {
        let copies = uploads.values().map(Vec::len).sum::<usize>();
        let added = withdraw_offers(root, uploads.values().flatten())
            .and_then(|()| add_lines(root.canonical_path(), day, uploads.values()));
        match added {
            Ok(()) => {
                log::info!(
                    "restore: {day}: {copies} brought back while the backup ran, in the backup only"
                );
                listed = listed.saturating_add(copies);
            }
            Err(error) => log::warn!("restore: {day}'s offload record wasn't changed: {error}"),
        }
    }
    Ok(listed)
}

/// The days whose record can be read whole. Each has its own file, so one that
/// can't be read stops only itself.
fn whole_days(journal: &Path) -> io::Result<JournalCatalog> {
    let mut record = JournalCatalog::default();
    let files = match fs::read_dir(journal.join(RECORD)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(record),
        files => files?,
    };
    for file in files {
        let file = file?;
        let name = file.file_name();
        let day = name.to_str().and_then(|name| name.strip_suffix(".jsonl"));
        let Some(day) = day.filter(|day| valid_day(day)) else {
            continue;
        };
        match fs::read(file.path()).map(|bytes| fold_lines(day, &bytes)) {
            Ok(day) if !day.degraded() => record.days.push(day),
            _ => log::warn!("restore: {day}'s offload record can't be read whole"),
        }
    }
    Ok(record)
}

/// The record beside the recordings that are here now.
fn here<'a>(root: &'a Arc<JournalRoot>, record: &'a JournalCatalog) -> BroughtBack<'a> {
    BroughtBack::new(root, record, |line, layout, folder| {
        let name = &line.witness.file.name;
        let file = place(root, line, layout, folder).join(name);
        let found = fs::symlink_metadata(file).ok()?;
        found.is_file().then_some(found.len())
    })
}

/// For each day whose record ends in a bring-back's line, written after the backup
/// began, when that run began. Lines are only ever added at the end, so the file's
/// time is its last line's, and the backup holds both as they were read.
fn last_runs<'a>(journal: &Path, record: &'a JournalCatalog, began: i64) -> BTreeMap<&'a str, u64> {
    let last_run = |day: &DayCatalog| {
        let file = journal.join(RECORD).join(format!("{}.jsonl", day.day));
        let written = fs::metadata(&file).and_then(|file| file.modified()).ok()?;
        if jiff::Timestamp::try_from(written).ok()?.as_second() < began {
            return None;
        }
        let lines = fs::read(file).ok()?;
        let last = lines
            .trim_ascii_end()
            .rsplit(|byte| *byte == b'\n')
            .next()?;
        match serde_json::from_slice(last).ok()? {
            Event::Restore { time, .. }
            | Event::RestoreV2 { time, .. }
            | Event::RestoreBindingV1 { time, .. }
            | Event::LegacyRestoreV1 { time, .. } => Some(time),
            Event::Archive { .. } | Event::ArchiveV2 { .. } => None,
        }
    };
    let days = record.days.iter();
    days.filter_map(|day| Some((day.day.as_str(), last_run(day)?)))
        .collect()
}

/// Whether no later upload took a copy's place.
fn is_newest(copy: &Line<'_>) -> bool {
    lines_of(copy.segment)
        .filter(|line| same_file(line.witness, copy.witness))
        .last()
        .is_some_and(|newest| newest.id() == copy.id())
}

fn former<'a>(copy: &Line<'a>) -> Option<&'a FormerCopy> {
    let mut former = copy.segment.former.iter();
    former.find(|former| former.witness.witness_id == copy.id())
}

/// What tells whether the owner let go of a file, each read once.
struct Look<'l, 'a> {
    journal: &'l Path,
    files: &'l BroughtBack<'a>,
    backup: &'l CopiedBackup,
    last_runs: BTreeMap<&'a str, u64>,
    /// Every path the trash claims, in whatever state.
    trash: OnceCell<Option<BTreeSet<String>>>,
    removals: OnceCell<Option<Vec<Entry>>>,
}

impl<'a> Look<'_, 'a> {
    /// Why a copy that isn't here can't be offered again, if anything says so.
    fn left_out(&self, copy: &Line<'a>, former: &FormerCopy) -> Option<&'static str> {
        let file = &copy.witness.file;
        // One that was here before the backup began would be in it. The record
        // only says when a run began, and that can be long before its files came.
        if seconds(former.left) < self.backup.began
            && self.last_runs.get(copy.segment.day.as_str()) != Some(&former.left)
        {
            return Some("it came back before the backup began");
        }
        if !self.listed(&copy.witness.snapshot_id) {
            return Some("the storage no longer lists its upload");
        }
        // It may have been about this very file.
        if lost_a_line(self.journal, &copy.segment.day) {
            return Some("the record of its day lost a line");
        }
        if !is_newest(copy) {
            return Some("a later upload took its place");
        }
        if copy.segment.former.iter().any(|other| {
            same_file(&other.witness, copy.witness)
                && other.witness.file.sha256 != file.sha256
                && other.left >= former.left
        }) {
            return Some("the record doesn't say which version came last");
        }
        let Some(folder) = self.files.recording(copy) else {
            return Some("its recording can't be told");
        };
        if !matches!(recording(&folder), Recording::Live) {
            return Some("its recording isn't here");
        }
        // Bringing back never replaces a file, so a copy listed over one could
        // never leave the list.
        if fs::symlink_metadata(folder.join(&file.name))
            .map_or_else(|error| error.kind() != io::ErrorKind::NotFound, |_| true)
        {
            return Some("something else has its name");
        }
        let Some(notes) = whole_original_deletions(&folder) else {
            return Some("its recording's notes can't be read");
        };
        if notes.get(&file.name).is_some_and(|note| {
            note.class != RawReleaseClass::Offload
                && note
                    .at_ms
                    .is_none_or(|at| at / 1000 >= seconds(former.left))
        }) {
            return Some("it was removed");
        }
        let (Ok(place), Some(name)) = (folder.strip_prefix(self.journal), folder.file_name())
        else {
            return Some("its recording can't be told");
        };
        let name = name.to_string_lossy();
        self.let_go(copy, &slashed(&place.join(&file.name)), &name, former)
    }

    /// The folder was read before the trash and the deletion record were, so
    /// what happened since is only in these.
    fn let_go(
        &self,
        copy: &Line<'a>,
        place: &str,
        folder: &str,
        former: &FormerCopy,
    ) -> Option<&'static str> {
        let trash = self.trash.get_or_init(|| {
            claimed_paths(self.journal, "")
                .map_err(|error| log::warn!("restore: the trash: {error}"))
                .ok()
        });
        let Some(trash) = trash else {
            return Some("the trash can't be read");
        };
        if trash.iter().any(|held| within(place, held)) {
            return Some("the trash has it");
        }
        let removals = self.removals.get_or_init(|| {
            history(self.journal, usize::MAX)
                .map_err(|error| log::warn!("restore: the deletion record: {error}"))
                .ok()
                .filter(|record| record.total == record.entries.len())
                .map(|record| record.entries)
        });
        let Some(removals) = removals else {
            return Some("the deletion record can't be read");
        };
        let let_go = removals.iter().any(|entry| {
            // An import's entry doesn't name its recordings, and this may be one.
            let import = matches!(&entry.unit, Unit::Import { source, .. } if source != MERGED_ZIP);
            // One erased from the backups isn't in this upload, unless the
            // upload came later.
            let since = if erased_from_backups(entry) && !import {
                former.uploaded
            } else if entry.event == Removal::Recovered || replaced_by_a_recover(entry) {
                return false;
            } else {
                former.left
            };
            (import || names(&entry.unit, copy, folder))
                && entry
                    .at
                    .parse::<jiff::Timestamp>()
                    .map_or(true, |at| at.as_second() >= seconds(since))
        });
        let_go.then_some("it was removed")
    }

    /// Whether the storage still has an upload as it was made. An erase that took
    /// something out of one gave it a new id, and one to an earlier destination
    /// isn't there. An older line gives only the first characters of an id.
    fn listed(&self, id: &str) -> bool {
        let mut found = self.backup.listed.range(id.to_owned()..);
        found.next().is_some_and(|upload| upload.starts_with(id))
            && found.next().is_none_or(|upload| !upload.starts_with(id))
    }
}

/// Whether what was removed is a line's file, or the recording it's part of. An
/// entry names a recording by its folder, and an older line has only its key.
fn names(removed: &Unit, copy: &Line<'_>, folder: &str) -> bool {
    let (of, whole, file) = match removed {
        Unit::Segment {
            day,
            stream,
            segment,
        } => ((day, stream, segment), true, false),
        Unit::Original {
            day,
            stream,
            segment,
            file,
        } => (
            (day, stream, segment),
            false,
            *file == copy.witness.file.name,
        ),
        Unit::Originals {
            day,
            stream,
            segment,
            files,
        } => (
            (day, stream, segment),
            false,
            files.contains(&copy.witness.file.name),
        ),
        _ => return false,
    };
    let (day, stream, segment) = of;
    let recording = copy.segment;
    (whole || file) && *day == recording.day && *stream == recording.stream && segment == folder
}

fn seconds(time: u64) -> i64 {
    i64::try_from(time).unwrap_or(i64::MAX)
}

fn slashed(path: &Path) -> String {
    let parts = path.iter().map(|part| part.to_string_lossy());
    parts.collect::<Vec<_>>().join("/")
}

/// Take copies out of any offer to let go of the file here. There is no such file,
/// and an offer that names another line would refuse to bring this one back.
fn withdraw_offers<'a>(
    root: &JournalRoot,
    copies: impl Iterator<Item = &'a (Line<'a>, u64)>,
) -> io::Result<()> {
    for (copy, _) in copies {
        withdraw_restored_witness(root, copy.id()).map_err(|error| {
            io::Error::other(format!("an offer couldn't be changed: {error:?}"))
        })?;
    }
    Ok(())
}

/// Add a line for each upload to one day's record, all at once or not at all.
fn add_lines<'a>(
    journal: &Path,
    day: &str,
    uploads: impl Iterator<Item = &'a Vec<(Line<'a>, u64)>>,
) -> io::Result<()> {
    let file = journal.join(RECORD).join(format!("{day}.jsonl"));
    let mut bytes = fs::read(&file)?;
    let before = fold_lines(day, &bytes);
    let listed = |day: &DayCatalog| -> usize {
        let segments = day.segments.iter();
        segments.map(|segment| segment.active.len()).sum()
    };
    let mut expected = listed(&before);
    for copies in uploads {
        expected = expected.saturating_add(copies.len());
        bytes = with_line(day, bytes, copies)?;
    }
    if listed(&fold_lines(day, &bytes)) != expected {
        return Err(io::Error::other("it wouldn't list them"));
    }
    atomic_replace(&file, &bytes, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(io::Error::other)
}

/// The record with one more line: what `copies` were uploaded as, under new ids.
/// Its time stays the upload's, which is when status says offload last ran.
fn with_line(day: &str, record: Vec<u8>, copies: &[(Line<'_>, u64)]) -> io::Result<Vec<u8>> {
    let mut copies = copies.to_vec();
    copies.sort_by(|(a, _), (b, _)| a.witness.file.name.cmp(&b.witness.file.name));
    let Some(&(first, uploaded)) = copies.first() else {
        return Ok(record);
    };
    let (stream, segment) = (&first.segment.stream, &first.segment.segment);
    let witness = first.witness;
    let incomplete = || io::Error::other("an older line of it is incomplete");
    let event = |later: u64| -> io::Result<Event> {
        Ok(if let Some(repository_id) = &witness.repository_id {
            Event::ArchiveV2 {
                schema_version: 2,
                time: uploaded,
                day: day.to_owned(),
                stream: stream.clone(),
                segment: segment.clone(),
                segment_dir: witness.segment_dir.clone().ok_or_else(incomplete)?,
                layout: witness.layout.ok_or_else(incomplete)?,
                journal_id: witness.journal_id.clone().ok_or_else(incomplete)?,
                manifest_id: new_id()?,
                repository_id: repository_id.clone(),
                snapshot_id: witness.snapshot_id.clone(),
                files: copies
                    .iter()
                    .map(|(copy, _)| stored_file(copy).unwrap_or_else(|| Err(incomplete())))
                    .collect::<io::Result<_>>()?,
            }
        } else {
            Event::Archive {
                time: uploaded.saturating_add(later),
                day: day.to_owned(),
                stream: stream.clone(),
                segment: segment.clone(),
                snapshot_id: witness.snapshot_id.clone(),
                files: copies
                    .iter()
                    .map(|(copy, _)| copy.witness.file.clone())
                    .collect(),
            }
        })
    };
    // An older line has no id, and a reader passes over an exact repeat of one.
    for later in 0..60 {
        let mut longer = record.clone();
        serde_json::to_writer(&mut longer, &event(later)?)?;
        longer.push(b'\n');
        if !fold_lines(day, &longer).degraded() {
            return Ok(longer);
        }
    }
    Err(io::Error::other("it wouldn't read whole"))
}

fn stored_file(copy: &Line<'_>) -> Option<io::Result<ArchiveFileProof>> {
    let file = &copy.witness.file;
    let (archive_path, processing) = (
        copy.witness.archive_path.clone()?,
        copy.witness.processing.clone()?,
    );
    Some(new_id().map(|witness_id| ArchiveFileProof {
        witness_id,
        name: file.name.clone(),
        bytes: file.bytes,
        sha256: file.sha256.clone(),
        archive_path,
        processing,
    }))
}

fn new_id() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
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
