// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner is asked before a turn-off deletes a backup. The record says
//! what offload uploaded, and it can be short of a line without showing it, so
//! what is in the backup is held against it. An upload it doesn't name, and a
//! copy it no longer checks whose file isn't here, may be the only one there is.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use solstone_core_backup::teardown_configuration::TeardownConfiguration;
use solstone_core_backup_runtime::teardown::owned::{
    BackupLook, LISTING_TIMEOUT, LookRefusal, Snapshot, SnapshotKind, StoredFiles, Take,
    TeardownOperation,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::paths::{Segment, SegmentLayout};
use solstone_core_retention::archive_catalog::{ArchiveWitness, SegmentCatalog};
use solstone_core_retention::original_deletion::{RawReleaseClass, original_deletions};
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};

use super::{Amount, Observed, TeardownQuestion, TeardownRunRefusal, read_coverage};
use crate::restore::owned::discover;

/// How long telling uploads apart by their stored pieces may take. Past it, the
/// owner is asked about every upload the record doesn't name, and every named one
/// that can't be told from those by its size.
const COMPARING: Duration = Duration::from_secs(5 * 60);

/// What a turn-off rests on. Its reader checks it again before each step.
#[derive(Default)]
pub(super) struct Basis {
    /// The backup was seen to hold nothing offload put there.
    pub only_backups: bool,
    copies: Option<Copies>,
}

#[derive(Default)]
struct Copies {
    /// Copies that may be missing here: the owner said yes to them, or the
    /// backup doesn't hold them either.
    settled: BTreeSet<String>,
    /// Copies whose files are why the owner wasn't asked.
    relied_on: BTreeSet<String>,
}

impl Basis {
    pub(super) fn still_holds(&self, root: &Arc<JournalRoot>, observed: &Observed) -> bool {
        let Some(copies) = &self.copies else {
            return true;
        };
        let journal = Journal::new(root, observed);
        journal
            .missing()
            .iter()
            .all(|line| copies.settled.contains(line.id()))
            && journal
                .lines()
                .filter(|line| copies.relied_on.contains(line.id()) && journal.holds(line))
                .count()
                == copies.relied_on.len()
    }
}

/// Look at the backup once and decide what a turn-off may delete. `Err` is the
/// question, or why the storage couldn't be asked. A record that refuses by
/// itself is left to the reader, and then the storage is never asked.
pub(super) fn decide(
    operation: &mut TeardownOperation,
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    version: &str,
    answer: Option<&str>,
) -> Result<Basis, TeardownRunRefusal> {
    let Ok(observed) = read_coverage(root, configuration, None, true) else {
        return Ok(Basis::default());
    };
    let short = super::record_incomplete(root, &observed.catalog, configuration);
    let never_offloaded = observed.catalog.days.is_empty() && !short;
    let hosted = configuration.binding().is_some();
    let limit = short.then_some(LISTING_TIMEOUT);
    let look = match operation.look(configuration, version, limit) {
        Ok(look) => look,
        // It has nothing of this journal's to delete any more.
        Err(LookRefusal::TakenOver) => return Ok(Basis::default()),
        Err(LookRefusal::Unreached(_)) if short => return Ok(Basis::default()),
        Err(LookRefusal::Unreached(_)) if never_offloaded && hosted => {
            operation.may_take(Take::Everything);
            return Ok(Basis::default());
        }
        Err(LookRefusal::Unreached(refusal)) => return Err(TeardownRunRefusal::Remote(refusal)),
    };
    operation.may_take(Take::These(look.names.clone()));
    if short {
        return Ok(Basis {
            only_backups: operation.holds_only_backups(&look, hosted),
            copies: None,
        });
    }
    let journal = Journal::new(root, &observed);
    let missing = journal.missing();
    let ask = |question: TeardownQuestion| {
        Err(TeardownRunRefusal::Question(Box::new(TeardownQuestion {
            changed: answer.is_some(),
            ..question
        })))
    };
    // A yes to the widest question is a yes to any that could follow from
    // reading more, so an answer doesn't depend on how far this got last time.
    let unchecked = question(Some(&look.names), &[], &missing);
    let yes_to_all = Basis {
        only_backups: false,
        copies: Some(Copies {
            settled: missing.iter().map(|line| line.id().to_owned()).collect(),
            ..Copies::default()
        }),
    };
    if answer == Some(&unchecked.code) {
        return Ok(yes_to_all);
    }
    let Some(snapshots) = operation.snapshots(&look) else {
        if never_offloaded && hosted {
            return Ok(Basis::default());
        }
        return ask(unchecked);
    };
    let record = Record::new(&journal);
    let uploads = snapshots
        .iter()
        .filter(|one| one.kind != SnapshotKind::Journal)
        .collect::<Vec<_>>();
    let (named, unnamed): (Vec<&Snapshot>, Vec<&Snapshot>) =
        uploads.into_iter().partition(|upload| record.names(upload));
    // A copy the backup doesn't hold is lost whether or not it's deleted, and one
    // in an upload that is asked about whole is asked about there.
    let held: BTreeSet<&str> = named
        .iter()
        .flat_map(|upload| record.lines_naming(upload))
        .map(|line| line.id())
        .collect();
    let missing: Vec<_> = missing
        .into_iter()
        .filter(|line| held.contains(line.id()))
        .collect();
    let whole_here: Vec<_> = named
        .into_iter()
        .filter(|upload| {
            let mut lines = record.lines_naming(upload).into_iter();
            lines.all(|line| {
                journal.holds(&line) && !missing.iter().any(|missing| missing.id() == line.id())
            })
        })
        .collect();
    let doubtful = whole_here
        .iter()
        .filter(|named| unnamed.iter().any(|upload| alike(upload, named)));
    let widest: Vec<_> = unnamed.iter().chain(doubtful).copied().collect();
    let widest = question(None, &widest, &missing);
    if unnamed.is_empty() && missing.is_empty() || answer == Some(&widest.code) {
        return Ok(yes_to_all);
    }
    let Some((same, replaced)) = compare(operation, &look, &unnamed, &whole_here) else {
        return ask(widest);
    };
    let left: Vec<_> = unnamed
        .into_iter()
        .filter(|upload| !same.contains_key(&upload.id))
        .chain(replaced.into_values())
        .collect();
    let narrowed = question(None, &left, &missing);
    if (!left.is_empty() || !missing.is_empty()) && answer != Some(&narrowed.code) {
        return ask(narrowed);
    }
    let relied_on = same
        .values()
        .flat_map(|named| record.lines_naming(named))
        .map(|line| line.id().to_owned())
        .collect();
    Ok(Basis {
        only_backups: false,
        copies: yes_to_all.copies.map(|copies| Copies {
            relied_on,
            ..copies
        }),
    })
}

/// One file that a line of the record names.
#[derive(Clone, Copy)]
struct Line<'a> {
    segment: &'a SegmentCatalog,
    witness: &'a ArchiveWitness,
}

impl<'a> Line<'a> {
    fn id(&self) -> &'a str {
        &self.witness.witness_id
    }

    /// The recording's file and what was in it, however many lines name it.
    fn content(&self) -> (&'a str, &'a str, &'a str, &'a str, u64, &'a str) {
        let file = &self.witness.file;
        (
            &self.segment.day,
            &self.segment.stream,
            &self.segment.segment,
            &file.name,
            file.bytes,
            &file.sha256,
        )
    }
}

/// The record, and the recordings that are here now.
struct Journal<'a> {
    root: &'a Arc<JournalRoot>,
    observed: &'a Observed,
    sizes: BTreeMap<(&'a str, &'a str, SegmentLayout, &'a str, &'a str), u64>,
    days: RefCell<BTreeMap<&'a str, Vec<Segment>>>,
}

impl<'a> Journal<'a> {
    fn new(root: &'a Arc<JournalRoot>, observed: &'a Observed) -> Self {
        let sizes = observed.local.files.iter().map(|file| {
            let key = &file.key;
            (
                (
                    key.day.as_str(),
                    key.stream.as_str(),
                    key.layout,
                    key.segment_dir.as_str(),
                    key.name.as_str(),
                ),
                file.bytes,
            )
        });
        Self {
            root,
            observed,
            sizes: sizes.collect(),
            days: RefCell::default(),
        }
    }

    fn segments(&self) -> impl Iterator<Item = &'a SegmentCatalog> + use<'a> {
        let days = &self.observed.catalog.days;
        days.iter().flat_map(|day| &day.segments)
    }

    fn lines(&self) -> impl Iterator<Item = Line<'a>> + use<'a> {
        self.segments().flat_map(lines_of)
    }

    /// Where a line's file belongs. An older line gives no folder, and then none is
    /// known on a day with two for one recording.
    fn folder(&self, line: &Line<'a>) -> Option<(SegmentLayout, String)> {
        if let (Some(layout), Some(folder)) = (line.witness.layout, &line.witness.segment_dir) {
            return Some((layout, folder.clone()));
        }
        let mut days = self.days.borrow_mut();
        days.entry(&line.segment.day)
            .or_insert_with(|| discover(self.root, &line.segment.day).unwrap_or_default())
            .iter()
            .filter_map(|segment| segment.locator_identity().ok())
            .find(|found| found.stream == line.segment.stream && found.key == line.segment.segment)
            .map(|found| (found.layout, found.name.to_owned()))
    }

    /// Whether the file is here at the size the line gives.
    fn holds(&self, line: &Line<'a>) -> bool {
        let file = &line.witness.file;
        self.folder(line).is_some_and(|(layout, folder)| {
            let (day, stream) = (&line.segment.day, &line.segment.stream);
            let key = (
                day.as_str(),
                stream.as_str(),
                layout,
                folder.as_str(),
                file.name.as_str(),
            );
            self.sizes.get(&key) == Some(&file.bytes)
        })
    }

    /// Whether the owner, a setting or an import removed the recording here after
    /// `left`, in Unix seconds. Offload removes one because the backup has it.
    fn removed_since(&self, line: &Line<'a>, left: u64) -> bool {
        let Some((layout, folder)) = self.folder(line) else {
            return false;
        };
        let mut path: PathBuf = self.root.canonical_path().join("chronicle");
        path.push(&line.segment.day);
        if layout == SegmentLayout::Named {
            path.push(&line.segment.stream);
        }
        path.push(folder);
        if matches!(owner_deletion_state(&path), Ok(OwnerDeletionState::Deleted)) {
            return true;
        }
        original_deletions(&path)
            .get(&line.witness.file.name)
            .filter(|note| note.class != RawReleaseClass::Offload)
            .and_then(|note| u64::try_from(note.at_ms? / 1000).ok())
            .is_some_and(|at| at > left)
    }

    /// Copies that left the record's list of what is only in the backup, because
    /// they were brought back or replaced, and whose recording isn't here now.
    fn missing(&self) -> Vec<Line<'a>> {
        let former = self.segments().flat_map(|segment| {
            segment.former.iter().map(move |copy| Line {
                segment,
                witness: &copy.witness,
            })
        });
        former.filter(|copy| !self.answers_for(copy)).collect()
    }

    fn answers_for(&self, copy: &Line<'a>) -> bool {
        let segment = copy.segment;
        let newest = lines_of(segment)
            .filter(|line| same_file(line.witness, copy.witness))
            .last()
            .unwrap_or(*copy);
        let (newest_file, file) = (&newest.witness.file, &copy.witness.file);
        // Only the size of what is here is known. A later upload of the same size
        // with something else in it leaves nothing to tell the two apart by.
        let (line, can_tell) = if newest_file.bytes != file.bytes {
            (copy, true)
        } else if newest_file.sha256 == file.sha256 {
            (&newest, true)
        } else {
            (copy, false)
        };
        if segment.active.contains(line.witness) {
            // The reader has already looked for this one.
            return true;
        }
        let left = segment
            .former
            .iter()
            .find(|former| former.witness.witness_id == line.id())
            .map_or(u64::MAX, |former| former.left);
        can_tell && self.holds(line) || self.removed_since(line, left)
    }
}

/// Every file of a segment's uploads, oldest first.
fn lines_of(segment: &SegmentCatalog) -> impl Iterator<Item = Line<'_>> {
    let witnesses = segment.history.iter().flat_map(|upload| &upload.files);
    witnesses.map(move |witness| Line { segment, witness })
}

/// Whether two uploads of one segment are of the same file. An older line, which
/// gives no folder, may be of any.
fn same_file(a: &ArchiveWitness, b: &ArchiveWitness) -> bool {
    a.file.name == b.file.name
        && (a.layout.is_none()
            || b.layout.is_none()
            || (a.layout, &a.segment_dir) == (b.layout, &b.segment_dir))
}

/// The record's lines by the upload they name.
struct Record<'a> {
    lines: BTreeMap<&'a str, Vec<Line<'a>>>,
    /// Older lines give the first characters of an id.
    lengths: BTreeSet<usize>,
}

impl<'a> Record<'a> {
    fn new(journal: &Journal<'a>) -> Self {
        let mut lines = BTreeMap::<_, Vec<_>>::new();
        for line in journal.lines() {
            let id = line.witness.snapshot_id.as_str();
            if id.len() >= 8 {
                lines.entry(id).or_default().push(line);
            }
        }
        Self {
            lengths: lines.keys().map(|id| id.len()).collect(),
            lines,
        }
    }

    fn lines_naming(&self, upload: &Snapshot) -> Vec<Line<'a>> {
        // An erase that took something out of an upload gave it a new id.
        let ids = [Some(&upload.id), upload.original.as_ref()];
        ids.into_iter()
            .flatten()
            .flat_map(|id| self.lengths.iter().filter_map(|length| id.get(..*length)))
            .filter_map(|id| self.lines.get(id))
            .flatten()
            .copied()
            .collect()
    }

    /// Whether the record says what all of an upload is.
    fn names(&self, upload: &Snapshot) -> bool {
        let lines = self.lines_naming(upload);
        let files: BTreeSet<_> = lines.iter().map(Line::content).collect();
        let mut names: Vec<&str> = files.iter().map(|file| file.3).collect();
        let all_named = upload.paths.iter().all(|path| {
            let name = path.rsplit(['/', '\\']).next();
            let at = names.iter().position(|named| Some(*named) == name);
            at.map(|at| names.swap_remove(at)).is_some()
        });
        // With a file erased, only the names of what it held are left.
        let whole = upload.files == Some(upload.paths.len() as u64);
        let bytes: u64 = files.iter().map(|file| file.4).sum();
        !upload.paths.is_empty()
            && all_named
            && (!whole || upload.bytes.is_none_or(|stored| stored == bytes))
    }
}

/// Whether two uploads may hold the same, or two versions of one recording, by
/// what the listing says.
fn alike(upload: &Snapshot, named: &Snapshot) -> bool {
    upload.kind == SnapshotKind::Upload
        && upload.folder().is_some()
        && named.folder().is_some()
        && upload.files.is_some()
        && upload.bytes.is_some()
        && (upload.files, upload.bytes) == (named.files, named.bytes)
}

type ById<'a> = BTreeMap<String, &'a Snapshot>;

/// Of `unnamed`, the uploads that hold just what one of `here` holds, by the
/// stored pieces their files are made of. And those of `here` that differ from an
/// unnamed one only in the pieces: a file's size is all that's known of what is
/// here, so what's here may be the other one, and these no longer count as here.
/// `None` if that couldn't be finished.
///
/// Whole uploads are compared, so with several files in one, another version of
/// only one of them isn't seen. The unnamed upload is asked about all the same,
/// and the count can be one short.
fn compare<'a>(
    operation: &TeardownOperation,
    look: &BackupLook,
    unnamed: &[&Snapshot],
    here: &[&'a Snapshot],
) -> Option<(ById<'a>, ById<'a>)> {
    let until = Instant::now() + COMPARING;
    let mut read = BTreeMap::<String, StoredFiles>::new();
    let mut stored = |upload: &Snapshot| {
        if let Some(files) = read.get(&upload.id) {
            return Some(files.clone());
        }
        let limit = until.checked_duration_since(Instant::now())?;
        let files = operation.stored_files(look, upload, limit)?;
        read.insert(upload.id.clone(), files.clone());
        Some(files)
    };
    let sizes = |files: &StoredFiles| -> Vec<(String, u64)> {
        let sizes = files.iter().map(|(name, (size, _))| (name.clone(), *size));
        sizes.collect()
    };
    let (mut same, mut replaced) = (ById::new(), ById::new());
    for upload in unnamed {
        let mut versions = ById::new();
        for named in here.iter().filter(|named| alike(upload, named)) {
            let (files, named_files) = (stored(upload)?, stored(named)?);
            if files == named_files {
                same.insert(upload.id.clone(), *named);
                versions.clear();
                break;
            }
            if sizes(&files) == sizes(&named_files) {
                versions.insert(named.id.clone(), *named);
            }
        }
        replaced.append(&mut versions);
    }
    same.retain(|_, named| !replaced.contains_key(&named.id));
    Some((same, replaced))
}

/// What the owner is asked about `uploads` and `missing`, or, given the `names`
/// in a backup that couldn't be looked into, about all of it.
fn question(
    names: Option<&BTreeSet<String>>,
    uploads: &[&Snapshot],
    missing: &[Line<'_>],
) -> TeardownQuestion {
    let mut parts: Vec<(&str, &str)> = uploads
        .iter()
        .map(|upload| ("upload", upload.id.as_str()))
        .chain(missing.iter().map(|line| ("copy", line.id())))
        .chain(
            names
                .into_iter()
                .flatten()
                .map(|name| ("name", name.as_str())),
        )
        .collect();
    parts.sort_unstable();
    let mut digest = Sha256::new();
    digest.update(if names.is_none() {
        "looked"
    } else {
        "not looked"
    });
    for (kind, id) in parts {
        digest.update(format!("\0{kind}\0{id}"));
    }
    let mut copies = Amount::default();
    let mut others = Amount::default();
    for upload in uploads {
        let (amount, count) = match upload.kind {
            SnapshotKind::Upload => (
                &mut copies,
                upload.files.unwrap_or(upload.paths.len() as u64),
            ),
            _ => (&mut others, 1),
        };
        amount.add(count, upload.bytes, upload.made);
    }
    for line in missing {
        let mut former = line.segment.former.iter();
        let uploaded = former
            .find(|copy| copy.witness.witness_id == line.id())
            .and_then(|copy| i64::try_from(copy.uploaded).ok());
        copies.add(1, Some(line.witness.file.bytes), uploaded);
    }
    TeardownQuestion {
        code: format!("{:x}", digest.finalize())[..16].to_owned(),
        changed: false,
        looked: names.is_none(),
        copies,
        others,
    }
}
