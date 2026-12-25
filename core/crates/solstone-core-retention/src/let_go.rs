// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether an upload is of an original its owner has let go of.
//!
//! An offload records its upload before the owner answers the offer. When they
//! delete the original instead, nobody depends on that upload, and it must not
//! bring the file back. The same upload can be the only copy of a file, though,
//! so it counts as let go of only when everything here says so. Anything that
//! is missing, unreadable or unclear means that it doesn't.
//!
//! What shows it is the log of the recording that was uploaded: it says that
//! the upload is of it, and what an approval was about to depend on. A moved
//! recording takes its log along, another can come to its place, and an export
//! brings a copy of the log. So only the very folder that was uploaded may ever
//! depend on that upload.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::Value;
use solstone_core_callosum::{CallosumEnvelope, DurableEvent, append_durable_event};
use solstone_core_journal_io::media::{MediaDigest, MediaDirectory, MediaIdentity, digest_reader};
use solstone_core_journal_io::saved_place::SavedPlace;
use solstone_core_journal_io::{
    DirEntryKind, ExistingParentLockError, JournalRoot, list_dir_entries,
};
use solstone_core_removals::Unit;
use solstone_core_trash::{Item, State};

use crate::archive_catalog::{ArchiveWitness, RestoreDisposition, SegmentCatalog, catalog_day};
use crate::archive_proof::OffloadProof;
use crate::door::{SegmentHold, Unheld};
use crate::layout::segment_rel_with_layout;
use crate::mark_mutation::BoundMutationRefusal;
use crate::marks::MarkState;
use crate::original_deletion::{
    EVENTS_FILE, ORIGINAL_DELETED_EVENT, ORIGINAL_ERASED_EVENT, ORIGINAL_OFFLOADING_EVENT,
    ORIGINAL_RECOVERED_EVENT, ORIGINAL_UPLOADED_EVENT, RETENTION_TRACT, RawReleaseClass,
};
use crate::receipt::Target;

/// What the id of an upload starts with when the version that made it notes
/// uploads in their recording's log. An approval can tell by it an upload whose
/// line is missing, so that nothing may depend on it, from an older one that
/// never had a line.
pub const NOTED: &str = "noted-";

/// Whether bring-back and turn-off pass over what was let go of. On a phone
/// offload can't be turned on, and there both work as they always have: one
/// that skips beside one that doesn't would hold a turn-off up for good.
pub const PASSED_OVER: bool = !cfg!(any(target_os = "ios", target_os = "android"));

/// One deletion of an original that no recovery took back.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Deletion {
    item: Option<String>,
    at_ms: Option<i64>,
}

/// One file of one upload.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Upload {
    name: String,
    manifest_id: String,
    witness_id: String,
}

impl Upload {
    fn new(name: &str, manifest_id: &str, witness_id: &str) -> Self {
        Self {
            name: name.to_owned(),
            manifest_id: manifest_id.to_owned(),
            witness_id: witness_id.to_owned(),
        }
    }
    fn of(witness: &ArchiveWitness) -> Self {
        Self::new(
            &witness.file.name,
            &witness.manifest_id,
            &witness.witness_id,
        )
    }
}

/// What the erase of an original left of an upload of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Erased {
    items: BTreeSet<String>,
    /// An approval removed a file of that name since, and no line says for
    /// which upload. An older version may have done it for this one.
    removed_since: bool,
}

/// What a recording's log says of its originals and their uploads.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RecordingLog {
    whole: bool,
    deletions: BTreeMap<String, Vec<Deletion>>,
    /// Uploads that were made of this very folder, and the journal's number then.
    uploaded: BTreeMap<Upload, String>,
    /// Uploads an approval was about to depend on.
    offloading: BTreeSet<Upload>,
    /// Names whose next deletion an approval has announced.
    announced: BTreeSet<String>,
    /// Uploads of originals that were erased.
    erased: BTreeMap<Upload, Erased>,
}

impl RecordingLog {
    /// Read the log in `folder`, relative to the journal. No log says nothing,
    /// and says it whole.
    #[must_use]
    pub fn read(root: &Arc<JournalRoot>, folder: &str) -> Self {
        let mut log = Self::default();
        let here = MediaDirectory::open(Arc::clone(root), Path::new(folder));
        let here = here.ok().map(|here| here.identity());
        let folder = &root.canonical_path().join(folder);
        let Ok(entries) = list_dir_entries(folder) else {
            return log;
        };
        let events = entries
            .iter()
            .find(|entry| entry.name.as_os_str() == std::ffi::OsStr::new(EVENTS_FILE));
        let Some(events) = events else {
            log.whole = true;
            return log;
        };
        if events.kind != DirEntryKind::File {
            return log;
        }
        let Ok(bytes) = fs::read(folder.join(EVENTS_FILE)) else {
            return log;
        };
        // A line cut short may still read, so the last one has to end.
        log.whole = bytes.last().is_none_or(|last| *last == b'\n');
        for row in bytes.split(|byte| *byte == b'\n') {
            log.whole &= log.take(row, root, here).is_some();
        }
        log
    }

    /// Take one row into account. `None` when it can't be read, or is about
    /// an original or its upload and doesn't say which.
    fn take(&mut self, row: &[u8], root: &JournalRoot, here: Option<MediaIdentity>) -> Option<()> {
        let row = std::str::from_utf8(row).ok()?.trim();
        if row.is_empty() {
            return Some(());
        }
        let row: Value = serde_json::from_str(row).ok()?;
        let row = row.as_object()?;
        let field = |name| row.get(name).and_then(Value::as_str);
        if field("tract") != Some(RETENTION_TRACT) {
            return Some(());
        }
        let item = field("item").map(str::to_owned);
        match field("event") {
            Some(ORIGINAL_DELETED_EVENT) => {
                let class = RawReleaseClass::from_tag(field("class")?)?;
                let name = field("name")?;
                // An approval's own row has one of these, and no other's does.
                let approved = matches!(class, RawReleaseClass::Offload | RawReleaseClass::Policy);
                if !self.announced.remove(name) && approved {
                    let erased = self.erased.iter_mut();
                    for (_, erased) in erased.filter(|(upload, _)| upload.name == name) {
                        erased.removed_since = true;
                    }
                }
                let at_ms = row.get("ts").and_then(Value::as_i64);
                let deletions = self.deletions.entry(name.to_owned()).or_default();
                deletions.push(Deletion { item, at_ms });
            }
            Some(ORIGINAL_RECOVERED_EVENT) => {
                let name = field("name")?;
                // Only its own deletion: one without an item stays counted.
                if let (Some(item), Some(deletions)) = (item, self.deletions.get_mut(name)) {
                    deletions.retain(|deletion| deletion.item.as_ref() != Some(&item));
                }
            }
            Some(ORIGINAL_UPLOADED_EVENT) => {
                let (manifest_id, number) = (field("manifest_id")?, field("journal_id")?);
                let saved = serde_json::from_value(row.get("folder")?.clone()).ok()?;
                // A copy of this log says nothing of the folder it's in. The
                // disk can have another number since a restart.
                let is_here = here.is_some_and(|here| {
                    SavedPlace::with_folders(root, number, &[(saved, here)]).is_some()
                });
                for file in row.get("files")?.as_array()? {
                    let of = |name| file.get(name).and_then(Value::as_str);
                    let upload = Upload::new(of("name")?, manifest_id, of("witness_id")?);
                    if is_here {
                        self.uploaded.insert(upload, number.to_owned());
                    }
                }
            }
            Some(ORIGINAL_OFFLOADING_EVENT) => {
                let name = field("name")?;
                self.announced.insert(name.to_owned());
                let (manifest_id, witness_id) = (field("manifest_id")?, field("witness_id")?);
                self.offloading
                    .insert(Upload::new(name, manifest_id, witness_id));
            }
            Some(ORIGINAL_ERASED_EVENT) => {
                let (name, item) = (field("name")?, item?);
                for upload in row.get("uploads")?.as_array()? {
                    let id = |name| upload.get(name).and_then(Value::as_str);
                    let upload = Upload::new(name, id("manifest_id")?, id("witness_id")?);
                    let erased = self.erased.entry(upload).or_default();
                    erased.items.insert(item.clone());
                }
            }
            _ => {}
        }
        Some(())
    }

    /// Whether the file `name` of this recording may come to depend on this
    /// upload: it was made of it, and no erase let go of it since. An upload
    /// from before such lines were written may, as it always could: nothing
    /// ever lets go of one.
    #[must_use]
    pub fn may_serve(&self, name: &str, manifest_id: &str, witness_id: &str) -> bool {
        let upload = Upload::new(name, manifest_id, witness_id);
        !manifest_id.starts_with(NOTED)
            || self.uploaded.contains_key(&upload) && !self.erased.contains_key(&upload)
    }

    /// The items whose erase let go of this upload, when nothing has come to
    /// depend on it since.
    fn erased_with(&self, upload: &Upload) -> Option<&BTreeSet<String>> {
        let erased = self.erased.get(upload)?;
        (self.whole
            && self.uploaded.contains_key(upload)
            && !erased.removed_since
            && !self.depended_on(upload))
        .then_some(&erased.items)
    }

    /// Whether an approval was about to depend on it. One of its ids is enough,
    /// unless the line is plainly of another file that was uploaded with it.
    fn depended_on(&self, upload: &Upload) -> bool {
        self.offloading.iter().any(|line| {
            line.witness_id == upload.witness_id
                || line.manifest_id == upload.manifest_id && line.name == upload.name
        })
    }

    /// Whether the one deletion of `name` that still counts is `item`'s own.
    fn only_deletion_is(&self, name: &str, item: &Item) -> bool {
        let Some([deletion]) = self.deletions.get(name).map(Vec::as_slice) else {
            return false;
        };
        match &deletion.item {
            Some(id) => *id == item.id,
            // The door's own row names no item. It has the time of the act
            // that linked the file here, to the millisecond.
            None => {
                item.linked
                    && deletion.at_ms.is_some()
                    && deletion.at_ms == item.operation.as_deref().and_then(operation_ms)
            }
        }
    }
}

/// When the act behind an operation began, from the time its id starts with.
fn operation_ms(operation: &str) -> Option<i64> {
    let (time, _) = operation.split_once('-')?;
    let (seconds, millis) = time.strip_suffix('Z')?.split_at_checked(15)?;
    let at = jiff::civil::DateTime::strptime("%Y%m%dT%H%M%S", seconds).ok()?;
    let at = jiff::tz::Offset::UTC.to_timestamp(at).ok()?;
    let millis = (millis.len() == 3).then(|| millis.parse::<i64>().ok())??;
    at.as_millisecond().checked_add(millis)
}

/// Held files that were read, by item and path. What the trash holds doesn't
/// change, so whoever asks many times keeps one of these.
#[derive(Default)]
pub struct Digests(RefCell<BTreeMap<(String, String), Option<MediaDigest>>>);

/// What the trash and the list of removals say, read once for many uploads.
pub struct Evidence<'a> {
    root: &'a Arc<JournalRoot>,
    journal: &'a Path,
    /// All that the trash holds. `None` when it can't all be read.
    items: Option<Vec<Item>>,
    /// Uploads that a failed removal names. `None` when the list can't be read.
    failed: Option<BTreeSet<String>>,
    digests: &'a Digests,
}

impl<'a> Evidence<'a> {
    #[must_use]
    pub fn read(root: &'a Arc<JournalRoot>, digests: &'a Digests) -> Self {
        let journal = root.canonical_path();
        let failed = crate::marks::load(journal).ok().map(|register| {
            let failed = register
                .marks
                .into_values()
                .filter(|mark| matches!(mark.state, MarkState::Failed(_)));
            failed
                .filter_map(|mark| mark.offload.map(|offer| offer.proof.manifest_id))
                .collect()
        });
        Self {
            root,
            journal,
            items: solstone_core_trash::every_item(journal).ok(),
            failed,
            digests,
        }
    }

    /// Whether this upload is of an original its owner let go of, from the
    /// item that holds it or from the line its erase left.
    #[must_use]
    pub fn let_go(&self, segment: &SegmentCatalog, witness: &ArchiveWitness) -> bool {
        // Asked first, since it needs nothing read: no other upload is ever
        // shown to be let go of, so no line names one.
        if !witness.manifest_id.starts_with(NOTED) {
            return false;
        }
        let Some(folder) = folder_of(segment, witness) else {
            return false;
        };
        let Some(items) = self.items_beside(&folder) else {
            return false;
        };
        let log = RecordingLog::read(self.root, &folder);
        if log.erased_with(&Upload::of(witness)).is_some() {
            return true;
        }
        let path = format!("{folder}/{}", witness.file.name);
        items
            .iter()
            .filter(|item| matches!(item.unit, Unit::Originals { .. }))
            .any(|item| self.item_shows(&log, segment, witness, item, &path))
    }

    /// Whether the erase of `item`, which held `path`, let go of this upload.
    #[must_use]
    pub fn let_go_with(&self, witness: &ArchiveWitness, item: &str, path: &str) -> bool {
        let Some((folder, name)) = path.rsplit_once('/') else {
            return false;
        };
        witness.file.name == name
            && self.items_beside(folder).is_some()
            && RecordingLog::read(self.root, folder)
                .erased_with(&Upload::of(witness))
                .is_some_and(|items| items.contains(item))
    }

    /// What the trash holds, unless a whole recording from this place is there:
    /// it has a log of its own, which may say otherwise, and it can come back.
    fn items_beside(&self, folder: &str) -> Option<&[Item]> {
        let items = self.items.as_deref()?;
        let above = |held: &String| {
            folder
                .strip_prefix(held.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        (!items.iter().any(|item| item.paths.iter().any(above))).then_some(items)
    }

    /// The uploads of `path` that `item`, which holds it, shows to be let go
    /// of: `(manifest_id, witness_id)`, as the ledger has them.
    #[must_use]
    pub fn uploads_of(
        &self,
        segment: &SegmentCatalog,
        item: &Item,
        path: &str,
    ) -> Vec<(String, String)> {
        let mut found = BTreeSet::new();
        let Some((folder, name)) = path.rsplit_once('/') else {
            return Vec::new();
        };
        if self.items_beside(folder).is_none() {
            return Vec::new();
        }
        let log = RecordingLog::read(self.root, folder);
        for witness in segment.history.iter().flat_map(|upload| &upload.files) {
            if witness.file.name == name
                && folder_of(segment, witness).as_deref() == Some(folder)
                && self.item_shows(&log, segment, witness, item, path)
            {
                found.insert((witness.manifest_id.clone(), witness.witness_id.clone()));
            }
        }
        found.into_iter().collect()
    }

    fn item_shows(
        &self,
        log: &RecordingLog,
        segment: &SegmentCatalog,
        witness: &ArchiveWitness,
        item: &Item,
        path: &str,
    ) -> bool {
        let upload = Upload::of(witness);
        log.whole
            && item.paths.iter().any(|held| held == path)
            && matches!(item.state, State::Trashed | State::Erasing)
            // It was made of this very recording, in the journal its line in the
            // record says, and no approval was ever about to depend on it.
            && log.uploaded.get(&upload).is_some_and(|number| {
                witness.journal_id.as_ref() == Some(number)
            })
            && !log.depended_on(&upload)
            && !segment.degraded()
            && !came_back(segment, witness)
            && uploaded_before(segment, witness, item)
            && log.only_deletion_is(&witness.file.name, item)
            && self
                .failed
                .as_ref()
                .is_some_and(|failed| !failed.contains(&witness.manifest_id))
            && is_absent(&self.journal.join(path))
            && self.holds(item, path, witness)
    }

    /// Whether the trash has this very file. Its size is asked first, since a
    /// recording takes long to read.
    fn holds(&self, item: &Item, path: &str, witness: &ArchiveWitness) -> bool {
        let Ok(held) = solstone_core_trash::held_file(self.journal, &item.id, path) else {
            return false;
        };
        let bytes = witness.file.bytes;
        if !fs::symlink_metadata(&held).is_ok_and(|found| found.is_file() && found.len() == bytes) {
            return false;
        }
        let key = (item.id.clone(), path.to_owned());
        self.digests
            .0
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| digest_reader(&mut fs::File::open(&held).ok()?).ok())
            .as_ref()
            .is_some_and(|digest| digest.size == bytes && digest.sha256 == witness.file.sha256)
    }
}

/// Where the recording of an upload is, relative to the journal. An older line
/// doesn't say, and then none is known.
fn folder_of(segment: &SegmentCatalog, witness: &ArchiveWitness) -> Option<String> {
    witness.archive_path.as_ref()?;
    Some(segment_rel_with_layout(
        &segment.day,
        &segment.stream,
        witness.segment_dir.as_ref()?,
        witness.layout?,
    ))
}

/// Whether the record says that a file came back from this upload.
fn came_back(segment: &SegmentCatalog, witness: &ArchiveWitness) -> bool {
    segment
        .restores
        .iter()
        .flat_map(|restore| &restore.files)
        .any(|file| {
            file.witness_id == witness.witness_id
                && matches!(
                    file.disposition,
                    RestoreDisposition::Published | RestoreDisposition::AlreadyPresent
                )
        })
}

/// Whether the upload was made before the item went to the trash. The record
/// has whole seconds, so one in the same second isn't.
fn uploaded_before(segment: &SegmentCatalog, witness: &ArchiveWitness, item: &Item) -> bool {
    let trashed = item
        .trashed_at()
        .and_then(|at| u64::try_from(at.as_second()).ok());
    let uploaded = segment.uploaded.get(&witness.manifest_id);
    matches!((uploaded, trashed), (Some(uploaded), Some(trashed)) if *uploaded < trashed)
}

/// Say in the log of the recording it is of that `proof` was uploaded. For a
/// new upload that is on record for good, and for no other: whatever isn't
/// named there, nothing may depend on, and it's never shown to be let go of.
pub fn note_uploaded(root: &Arc<JournalRoot>, proof: &OffloadProof, ts: i64) -> Result<(), String> {
    let target = &proof.target;
    let folder = segment_rel_with_layout(&target.day, &target.stream, &target.dir, proof.layout);
    let here = MediaDirectory::open(Arc::clone(root), Path::new(&folder))
        .map_err(|error| error.to_string())?;
    let here = serde_json::to_value(here.identity()).map_err(|error| error.to_string())?;
    let files = proof
        .files
        .iter()
        .map(|file| serde_json::json!({ "name": file.name, "witness_id": file.witness_id }))
        .collect::<Vec<_>>();
    let mut extra = serde_json::Map::new();
    extra.insert(
        "manifest_id".to_owned(),
        Value::from(proof.manifest_id.as_str()),
    );
    extra.insert(
        "journal_id".to_owned(),
        Value::from(root.identity().observation_id()),
    );
    extra.insert("folder".to_owned(), here);
    extra.insert("files".to_owned(), Value::from(files));
    let event = CallosumEnvelope {
        tract: RETENTION_TRACT.to_owned(),
        event: ORIGINAL_UPLOADED_EVENT.to_owned(),
        ts: Some(ts),
        extra,
    };
    let live = root.canonical_path().join(folder);
    append_durable_event(&live, &DurableEvent::Callosum(event)).map_err(|error| error.to_string())
}

/// Nothing is there. A place that can't be read may hold something.
fn is_absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
}

/// Refused for now: the recording an original belongs to is held by another
/// job. The erase stays owed, and the trash's next sweep finishes it.
pub const RECORDING_BUSY: &str = "its recording is busy with another job";

/// Why an erase leaves no line.
enum Unnoted {
    Busy,
    Because(String),
}

impl From<String> for Unnoted {
    fn from(reason: String) -> Self {
        Self::Because(reason)
    }
}

/// Before `item`'s originals are erased, say in their recording's log which
/// uploads of them nobody depends on: once the files are gone nothing can show
/// it again. An error is [`RECORDING_BUSY`], and the erase is tried again.
/// Whatever else is in the way would be there every time, so the erase goes on
/// and those uploads stay as they are.
pub fn note_erased(journal: &Path, item: &Item) -> Result<(), String> {
    match note(journal, item) {
        Ok(()) => Ok(()),
        Err(Unnoted::Busy) => Err(RECORDING_BUSY.to_owned()),
        Err(Unnoted::Because(reason)) => {
            log::warn!(
                "trash item {}: its uploads are kept as they are: {reason}",
                item.id
            );
            Ok(())
        }
    }
}

fn note(journal: &Path, item: &Item) -> Result<(), Unnoted> {
    let Unit::Originals {
        day,
        stream,
        segment: dir,
        ..
    } = &item.unit
    else {
        return Ok(());
    };
    // Its recording has been erased or is in the trash itself: nothing comes
    // back into it, and its own erase takes its uploads.
    let is_live = |folder: &Path| {
        folder.is_dir() && !solstone_core_segment::owner_deleted(folder).unwrap_or(true)
    };
    let folders = item.paths.iter().filter_map(|path| path.rsplit_once('/'));
    if !folders
        .into_iter()
        .any(|(folder, _)| is_live(&journal.join(folder)))
    {
        return Ok(());
    }
    // Every hold looks through the journal for leftovers, so it's taken only
    // for an original that some upload may be of.
    if !uploads(journal, day, stream, item)?.1 {
        return Ok(());
    }
    let target = Target {
        day: day.clone(),
        stream: stream.clone(),
        dir: dir.clone(),
    };
    let _hold =
        SegmentHold::acquire_unless_busy(journal, &target).map_err(|error| match error {
            Unheld::Busy(_) => Unnoted::Busy,
            Unheld::Failed(reason) => Unnoted::Because(reason),
        })?;
    let root = Arc::new(JournalRoot::open(journal).map_err(|error| error.to_string())?);
    let digests = Digests::default();
    let evidence = Evidence::read(&root, &digests);
    let (segments, _) = uploads(journal, day, stream, item)?;
    for path in &item.paths {
        let Some((folder, name)) = path.rsplit_once('/') else {
            continue;
        };
        let live = journal.join(folder);
        if !is_live(&live) {
            continue;
        }
        let log = RecordingLog::read(&root, folder);
        let gone = segments
            .iter()
            .flat_map(|segment| evidence.uploads_of(segment, item, path))
            // A try before this one may have said so already.
            .filter(|(manifest_id, witness_id)| {
                let upload = Upload::new(name, manifest_id, witness_id);
                !log.erased.contains_key(&upload)
            })
            .collect::<Vec<_>>();
        if gone.is_empty() {
            continue;
        }
        // No offer may still wait to depend on one of them.
        for (_, witness_id) in &gone {
            crate::mark_mutation::withdraw_restored_witness(&root, witness_id).map_err(
                |error| match error {
                    BoundMutationRefusal::Lock(ExistingParentLockError::Timeout(_)) => {
                        Unnoted::Busy
                    }
                    error => Unnoted::Because(format!("{error:?}")),
                },
            )?;
        }
        let uploads = gone
            .into_iter()
            .map(|(manifest_id, witness_id)| {
                serde_json::json!({ "manifest_id": manifest_id, "witness_id": witness_id })
            })
            .collect::<Vec<_>>();
        let mut extra = serde_json::Map::new();
        extra.insert("name".to_owned(), Value::from(name));
        extra.insert("item".to_owned(), Value::from(item.id.as_str()));
        extra.insert("uploads".to_owned(), Value::from(uploads));
        let event = CallosumEnvelope {
            tract: RETENTION_TRACT.to_owned(),
            event: ORIGINAL_ERASED_EVENT.to_owned(),
            // When the owner erased it, however often this is tried.
            ts: item
                .pending
                .as_ref()
                .and_then(|pending| solstone_core_time::parse_rfc3339(&pending.at).ok())
                .map(|at| at.timestamp().as_millisecond()),
            extra,
        };
        append_durable_event(&live, &DurableEvent::Callosum(event))
            .map_err(|error| format!("the recording's events weren't written: {error}"))?;
    }
    Ok(())
}

/// The recordings the ledger has uploads of at the item's place, and whether
/// any of those uploads could be shown to be let go of.
fn uploads(
    journal: &Path,
    day: &str,
    stream: &str,
    item: &Item,
) -> Result<(Vec<SegmentCatalog>, bool), Unnoted> {
    let catalog = catalog_day(journal, day)?;
    if catalog.degraded() {
        return Err(Unnoted::Because(
            "the record of uploads can't be read".into(),
        ));
    }
    let mut segments = catalog.segments;
    segments.retain(|segment| segment.stream == stream);
    let any = segments.iter().any(|segment| {
        segment
            .history
            .iter()
            .flat_map(|upload| &upload.files)
            .any(|witness| {
                witness.manifest_id.starts_with(NOTED)
                    && folder_of(segment, witness).is_some_and(|folder| {
                        item.paths
                            .contains(&format!("{folder}/{}", witness.file.name))
                    })
            })
    });
    Ok((segments, any))
}

#[cfg(test)]
mod tests;
