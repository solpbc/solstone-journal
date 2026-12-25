// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Copies the offload record says were brought back or replaced, held against
//! the recordings that are here.
//!
//! The record can say so while the file is nowhere. Then the uploaded copy may
//! be the only one, so a turn-off asks its owner before it deletes the backup.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::media::MediaDirectory;
use solstone_core_journal_io::paths::{
    PathOrDay, Segment, SegmentLayout, check_record_identities, iter_segments,
};
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};

use crate::archive_catalog::{ArchiveWitness, JournalCatalog, SegmentCatalog};
use crate::original_deletion::{RawReleaseClass, original_deletions};

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_os = "android"
))]
mod relist;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_os = "android"
))]
pub use relist::{CopiedBackup, ListedAgain, Untold, list_again, some_may_be_missing};

/// Every segment of one day, refusing unrepresentable or duplicate identities.
pub fn discover(root: &Arc<JournalRoot>, day: &str) -> Result<Vec<Segment>, String> {
    let directory = MediaDirectory::open(Arc::clone(root), &Path::new("chronicle").join(day))
        .map_err(|error| error.to_string())?;
    let segments = iter_segments(root.canonical_path(), PathOrDay::Day(day))
        .map_err(|error| error.to_string())?;
    check_record_identities(&segments).map_err(|error| error.to_string())?;
    directory.revalidate().map_err(|error| error.to_string())?;
    root.revalidate_canonical_binding()
        .map_err(|error| error.to_string())?;
    Ok(segments)
}

/// One file that a line of the record names.
#[derive(Clone, Copy)]
pub struct Line<'a> {
    pub segment: &'a SegmentCatalog,
    pub witness: &'a ArchiveWitness,
}

impl<'a> Line<'a> {
    pub fn id(&self) -> &'a str {
        &self.witness.witness_id
    }

    /// The recording's file and what was in it, however many lines name it.
    pub fn content(&self) -> (&'a str, &'a str, &'a str, &'a str, u64, &'a str) {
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

/// The size of a line's file here, given the folder it belongs in.
type Size<'a> = dyn Fn(&Line<'a>, SegmentLayout, &str) -> Option<u64> + 'a;

/// The record, and the recordings that are here now.
pub struct BroughtBack<'a> {
    root: &'a Arc<JournalRoot>,
    catalog: &'a JournalCatalog,
    size: Box<Size<'a>>,
    /// Lines whose file is known not to be here, by witness.
    not_here: BTreeSet<String>,
    days: RefCell<BTreeMap<&'a str, Vec<Segment>>>,
}

impl<'a> BroughtBack<'a> {
    pub fn new(
        root: &'a Arc<JournalRoot>,
        catalog: &'a JournalCatalog,
        size: impl Fn(&Line<'a>, SegmentLayout, &str) -> Option<u64> + 'a,
    ) -> Self {
        Self {
            root,
            catalog,
            size: Box::new(size),
            not_here: BTreeSet::new(),
            days: RefCell::default(),
        }
    }

    /// With lines whose file isn't here and isn't missed: the backup doesn't have
    /// it either, or its owner let go of it.
    #[must_use]
    pub fn without(self, not_here: BTreeSet<String>) -> Self {
        Self { not_here, ..self }
    }

    fn segments(&self) -> impl Iterator<Item = &'a SegmentCatalog> + use<'a> {
        self.catalog.days.iter().flat_map(|day| &day.segments)
    }

    pub fn lines(&self) -> impl Iterator<Item = Line<'a>> + use<'a> {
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

    /// The folder of the recording a line's file is part of, whether or not it's here.
    fn recording(&self, line: &Line<'a>) -> Option<PathBuf> {
        let (layout, folder) = self.folder(line)?;
        Some(place(self.root, line, layout, &folder))
    }

    /// Whether the file is here at the size the line gives.
    pub fn holds(&self, line: &Line<'a>) -> bool {
        self.folder(line).is_some_and(|(layout, folder)| {
            (self.size)(line, layout, &folder) == Some(line.witness.file.bytes)
        })
    }

    /// Whether the owner, a setting or an import removed the recording here after
    /// `left`, in Unix seconds. Offload removes one because the backup has it.
    /// The log here speaks of the original that was here, so it answers for a copy
    /// only if that one `came_back`.
    fn removed_since(&self, line: &Line<'a>, left: u64, came_back: bool) -> bool {
        let Some(path) = self.recording(line) else {
            return false;
        };
        if matches!(owner_deletion_state(&path), Ok(OwnerDeletionState::Deleted)) {
            return true;
        }
        if !came_back {
            return false;
        }
        original_deletions(&path)
            .get(&line.witness.file.name)
            .filter(|note| note.class != RawReleaseClass::Offload)
            .and_then(|note| u64::try_from(note.at_ms? / 1000).ok())
            .is_some_and(|at| at > left)
    }

    /// Copies that left the record's list of what is only in the backup, because
    /// they were brought back or replaced, and whose recording isn't here now.
    /// A copy listed again after it came back has a line for each time, and is
    /// one copy.
    pub fn missing(&self) -> Vec<Line<'a>> {
        let former = self.segments().flat_map(|segment| {
            segment.former.iter().map(move |copy| Line {
                segment,
                witness: &copy.witness,
            })
        });
        let mut stored = BTreeMap::new();
        for copy in former.filter(|copy| !self.answers_for(copy)) {
            stored.insert((copy.content(), &copy.witness.snapshot_id), copy);
        }
        stored.into_values().collect()
    }

    fn answers_for(&self, copy: &Line<'a>) -> bool {
        let segment = copy.segment;
        let newest = lines_of(segment)
            .filter(|line| same_file(line.witness, copy.witness))
            .last()
            .unwrap_or(*copy);
        // It says nothing of an older upload then, and neither does the log here:
        // both can be of another recording that came to this place since.
        if self.not_here.contains(newest.id()) {
            return false;
        }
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
        let former = |line: &Line<'a>| {
            let mut former = segment.former.iter();
            former.find(|former| former.witness.witness_id == line.id())
        };
        let left = former(line).map_or(u64::MAX, |former| former.left);
        let came_back = former(copy).is_some_and(|former| former.came_back);
        can_tell && self.holds(line) || self.removed_since(line, left, came_back)
    }
}

fn place(root: &JournalRoot, line: &Line<'_>, layout: SegmentLayout, folder: &str) -> PathBuf {
    let mut path = root.canonical_path().join("chronicle");
    path.push(&line.segment.day);
    if layout == SegmentLayout::Named {
        path.push(&line.segment.stream);
    }
    path.push(folder);
    path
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
