// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A recording in the trash: one segment directory, agent memories included.
//!
//! The trash (`solstone-core-trash`) moves the files; this is the recording's
//! side of it. Its hold is the door's own for a whole segment (admission,
//! location lock, segment lock), so a recording moves only when nothing else is
//! part-way through the journal. Its references:
//!
//! - **Where it was**: a tombstone, the one every reader already treats as a
//!   removed recording (a stream's chain, backup teardown, memory reads, import
//!   pages). Recovery sets the tombstone aside, and a recording that arrives
//!   again replaces it.
//! - **Its place in its stream**, when it comes back where the stream ends and
//!   something newer had taken that place.
//! - **The search index**, told about every file that left or came back.
//! - **The day's stream marker**, which queues the day's follow-up processing
//!   (location rebuilds from what remains).
//! - **What was made from it**, through the [`MadeFrom`] the kind was built
//!   with. For an agent's memory that is only the names found in it.

use std::path::Path;

use solstone_core_removals::{Action, Surface, Unit};
use solstone_core_segment::ReturnedTail;
use solstone_core_trash::{Change, Hold, Item, Kind, TrashError};

use crate::door::{SegmentBatch, SegmentHold, Unheld};
use crate::made_from::MadeFrom;
use crate::notify::IndexNotify;
use crate::receipt::{RemovedPath, Target};

/// The trash's kind for recordings.
pub struct Recordings<'a> {
    index: &'a dyn IndexNotify,
    made: &'a dyn MadeFrom,
    batch: Option<SegmentBatch>,
}

impl<'a> Recordings<'a> {
    pub fn new(index: &'a dyn IndexNotify, made: &'a dyn MadeFrom) -> Self {
        Self {
            index,
            made,
            batch: None,
        }
    }

    /// Share the activity lease for one bounded set of recording moves.
    pub fn begin_batch(&mut self, journal: &Path) -> Result<(), Unheld> {
        self.batch = Some(SegmentBatch::acquire(journal)?);
        Ok(())
    }

    /// Same exclusion as a single recording, with the segment locks in path
    /// order. The caller holds the source for all targets.
    pub fn hold_batch(&self, journal: &Path, targets: &[Target]) -> Result<SegmentHold, Unheld> {
        self.batch
            .as_ref()
            .ok_or_else(|| Unheld::Failed("missing activity lease".into()))?
            .hold(journal, targets)
    }

    /// Move one recording to the trash, as the owner's `action` from `surface`.
    pub fn trash(
        &self,
        journal: &Path,
        target: &Target,
        unit: Unit,
        action: Action,
        surface: Surface,
    ) -> Result<Item, TrashError> {
        let path = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
        solstone_core_trash::detach(journal, self, unit, action, surface, vec![path])
    }
}

/// Give the recording that a recover of `item` has just put back at `target` its
/// place in its stream, when it replaced the last one there. Until then nothing
/// can be added to that stream. For a whole recording folder the item holds,
/// never for the folder of a single file. A try that finds the item already
/// being cleaned up leaves it: an earlier one got past this.
pub fn put_back_in_stream(journal: &Path, item: &Item, target: &Target) -> Result<(), String> {
    let path = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
    let Some(aside) = solstone_core_trash::set_aside_file(journal, &item.id, &path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(());
    };
    let placed = solstone_core_segment::place_returned_tail(
        journal,
        &target.day,
        &target.stream,
        &target.dir,
        &item.id,
        &aside,
    )
    .map_err(|error| format!("{path} has no place in its stream: {error}"))?;
    if let ReturnedTail::Left(reason) = placed {
        log::warn!(
            "{path} is back where its stream ends, and its marker doesn't fit there: {reason}"
        );
    }
    Ok(())
}

/// The recording an item holds, from where it was.
fn target_of(item: &Item) -> Option<Target> {
    let path = item.paths.first()?;
    let (day, stream, dir) = crate::layout::parse_segment_rel(path)?;
    Some(Target { day, stream, dir })
}

impl Hold for SegmentHold {
    fn check(&self) -> Result<(), String> {
        SegmentHold::check(self)
    }

    fn moving(&self, path: &str) -> Result<(), String> {
        self.check_path(path)
    }
}

pub const DAYLIO_WRITE_LOCK: &str = "config/daylio-imports.lock";
pub const DAYLIO_PENDING_WRITE: &str = "config/daylio-imports/operation.json";
pub const SOURCE_IMPORTING: &str =
    "an import or a delete of this kind is running; try again when it's done";

/// Every item moving now that can change the Daylio ledger: whole imports and single recordings.
fn daylio_moving(journal: &Path) -> Result<Vec<Item>, String> {
    let mut items = solstone_core_trash::moving(journal).map_err(|error| error.to_string())?;
    items.retain(|item| {
        matches!(&item.unit, Unit::Import { source, .. } if source == "daylio")
            || item.paths.iter().any(|path| {
                crate::layout::parse_segment_rel(path)
                    .is_some_and(|(_, stream, _)| stream == "import.daylio")
            })
    });
    Ok(items)
}

/// Whether anything of Daylio's is on its way into the trash or back.
pub fn daylio_trash_moving(journal: &Path) -> Result<bool, String> {
    Ok(!daylio_moving(journal)?.is_empty())
}

/// Whether anything of Daylio's may be part way into the trash or back. Asked under its import
/// lock, the answer holds until that is let go: nothing of it moves without the lock.
pub fn daylio_trash_begun(journal: &Path) -> Result<bool, String> {
    Ok(daylio_moving(journal)?
        .iter()
        .any(|item| solstone_core_trash::begun(journal, item)))
}

/// Hold Daylio's import lock while `item` moves. A new move waits for every other one. One already
/// on record waits only for one that has begun: several can be recorded at once, and would
/// otherwise wait for each other for good. A move begins only under this lock and only when no
/// other has, so at most one is ever part way, and that one can go on.
pub fn hold_daylio_removal(
    journal: &Path,
    item: &Item,
) -> Result<solstone_core_journal_io::FileLock, String> {
    use solstone_core_journal_io::{LockOptions, hold_lock};
    let lock = hold_lock(
        journal.join(DAYLIO_WRITE_LOCK),
        LockOptions {
            timeout: std::time::Duration::from_secs(2),
            ..LockOptions::default()
        },
    )
    .map_err(|_| SOURCE_IMPORTING.to_owned())?;
    let (own, others): (Vec<Item>, Vec<Item>) = daylio_moving(journal)?
        .into_iter()
        .partition(|other| other.id == item.id);
    let recorded = !own.is_empty();
    if journal
        .join(DAYLIO_PENDING_WRITE)
        .try_exists()
        .map_err(|e| e.to_string())?
        || others
            .iter()
            .any(|other| !recorded || solstone_core_trash::begun(journal, other))
    {
        return Err(SOURCE_IMPORTING.to_owned());
    }
    Ok(lock)
}

/// The lock an Apple Journal import holds for its whole run.
pub const APPLE_JOURNAL_IMPORT_LOCK: &str = "config/apple-journal-imports.lock";
/// The lock a Day One import holds for its whole run.
pub const DAY_ONE_IMPORT_LOCK: &str = "config/day-one-imports.lock";

/// Holds `source`'s import lock while its entries move, taken before any segment is held, as
/// its import does. `None` for a source whose imports take none of these.
pub fn hold_entry_import(
    journal: &Path,
    source: &str,
) -> Result<Option<solstone_core_journal_io::FileLock>, String> {
    use solstone_core_journal_io::{LockError, LockOptions, hold_lock};
    let lock = match source {
        "apple_journal" => APPLE_JOURNAL_IMPORT_LOCK,
        "day_one" => DAY_ONE_IMPORT_LOCK,
        _ => return Ok(None),
    };
    match hold_lock(
        journal.join(lock),
        LockOptions {
            // Long enough for another delete to pass, and short because each entry of a
            // stretch asks while an import may run for hours.
            timeout: std::time::Duration::from_millis(200),
            ..LockOptions::default()
        },
    ) {
        Ok(lock) => Ok(Some(lock)),
        Err(LockError::Timeout(_)) => Err(SOURCE_IMPORTING.to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

struct RecordingHold {
    _source: Option<solstone_core_journal_io::FileLock>,
    segment: SegmentHold,
    _entity: solstone_core_entity::EntityTrustLock,
}
impl Hold for RecordingHold {
    fn check(&self) -> Result<(), String> {
        self.segment.check()
    }
}

impl Kind for Recordings<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Segment { .. } | Unit::Memory { .. })
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        if item.state == solstone_core_trash::State::Detaching {
            self.made.before_delete(journal);
        }
        let target = target_of(item)
            .ok_or_else(|| "this isn't a recording your journal can place".to_owned())?;
        let source = match target.stream.strip_prefix("import.") {
            Some("daylio") => Some(hold_daylio_removal(journal, item)?),
            // Only a delete waits for the import. A recover goes ahead, as before.
            Some(source) if item.state == solstone_core_trash::State::Detaching => {
                hold_entry_import(journal, source)?
            }
            _ => None,
        };
        let segment = match &self.batch {
            Some(batch) => batch.hold(journal, std::slice::from_ref(&target)).map_err(
                |reason| match reason {
                    Unheld::Busy(_) => "busy",
                    Unheld::Failed(_) => "storage",
                },
            )?,
            None => SegmentHold::acquire(journal, &target)?,
        };
        let entity = solstone_core_entity::faceprints::hold_source_removal(journal)?;
        Ok(Box::new(RecordingHold {
            _source: source,
            segment,
            _entity: entity,
        }))
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        if RECORD_STORES.iter().any(|store| store.has(path)) {
            return journal.join(path).is_file();
        }
        // A live segment: there, and not only the tombstone a removal left or
        // a removal of it part-way through. Unreadable counts as there, so it
        // is never taken for gone.
        if crate::layout::parse_segment_rel(path).is_none() {
            return false;
        }
        let place = journal.join(path);
        if !place.is_dir() {
            return false;
        }
        !matches!(
            solstone_core_segment::owner_deletion_state(&place),
            Ok(state) if state != solstone_core_segment::OwnerDeletionState::Live
        )
    }

    fn companions(&self, journal: &Path, item: &Item) -> Result<Vec<String>, String> {
        record_companions(journal, &item.paths)
    }

    fn prepare_erase(&self, journal: &Path, item: &Item) -> Result<(), String> {
        if matches!(item.unit, Unit::Segment { .. }) {
            self.made.forget_recordings(journal, item)?;
        }
        crate::restore_intent::erase_set_aside(journal, item)
    }

    fn erasing(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let Some(target) = target_of(item) else {
            return Ok(());
        };
        crate::door::clear_beside_tombstone(journal, &target, &item.id)?;
        if matches!(item.unit, Unit::Segment { .. }) {
            self.made
                .recordings_erased(journal, item, std::slice::from_ref(&target))?;
        }
        Ok(())
    }

    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        let target = target_of(item)
            .ok_or_else(|| "this isn't a recording your journal can place".to_owned())?;
        if change == Change::Detached {
            recording_left(journal, &target, files.to_vec(), item)?;
        } else {
            put_back_in_stream(journal, item, &target)?;
        }
        match change {
            Change::Detached => {
                let removed: Vec<RemovedPath> =
                    files.iter().cloned().map(RemovedPath::confirmed).collect();
                self.index.paths_removed(&removed).map(|_| ())
            }
            Change::Attached => self.index.paths_returned(files),
        }
        .map_err(|error| format!("search was not updated: {}", error.reason))?;
        queue_days(journal, std::slice::from_ref(&target))?;
        self.made
            .recordings_changed(journal, item, change, std::slice::from_ref(&target))
    }
}

/// What a whole recording that just left with `item` leaves behind: no face found in it, and a
/// tombstone where it was, naming `files`, the ones it held. Only for a recording that left whole:
/// one that stays, and lost a file or is only named by the item, gets neither.
pub fn recording_left(
    journal: &Path,
    target: &Target,
    files: Vec<String>,
    item: &Item,
) -> Result<(), String> {
    let place = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
    solstone_core_entity::faceprints::remove_segment_rows(journal, &place)?;
    crate::door::place_tombstone(journal, target, files, &item.trashed_at, &item.id)
        .map_err(|error| format!("no tombstone was left: {error}"))
}

/// Queue the follow-up of each day `targets` are on, once a day: they left, came back, or changed.
/// A list of connections comes and goes without changing what its day holds to think about, so it
/// leaves a finished day finished.
pub fn queue_days(journal: &Path, targets: &[Target]) -> Result<(), String> {
    let days: std::collections::BTreeSet<&str> = targets
        .iter()
        .filter(|target| {
            let place = crate::layout::segment_rel(&target.day, &target.stream, &target.dir);
            !solstone_core_segment::is_connections_dir(&journal.join(place))
        })
        .map(|target| target.day.as_str())
        .collect();
    for day in days {
        solstone_core_journal_io::bump_stream_marker(journal, day)
            .map_err(|error| format!("the day was not queued for follow-up: {error}"))?;
    }
    Ok(())
}

/// Every source that keeps a private record of each note or entry it brought in. A record names
/// the segment its note was placed in, and leaves and comes back with that segment.
const RECORD_STORES: [RecordStore; 5] = [
    RecordStore {
        stream: "import.evernote",
        folder: "evernote-imports",
        layout: Layout::Notebooks,
    },
    RecordStore {
        stream: "import.apple_notes",
        folder: "apple-notes-imports",
        layout: Layout::Notes,
    },
    RecordStore {
        stream: "import.apple_journal",
        folder: "apple-journal-imports",
        layout: Layout::Entries,
    },
    RecordStore {
        stream: "import.day_one",
        folder: "day-one-imports",
        layout: Layout::Entries,
    },
    RecordStore {
        stream: "import.daylio",
        folder: "daylio-imports",
        layout: Layout::Entries,
    },
];

struct RecordStore {
    stream: &'static str,
    /// Its folder under `config`.
    folder: &'static str,
    layout: Layout,
}

/// Where a store keeps its records.
enum Layout {
    /// In `notes`, in a folder for each notebook.
    Notebooks,
    /// In `notes`.
    Notes,
    /// In `entries`, beside files that belong to the source and never to a segment.
    Entries,
}

/// The records that go with the whole segments in `paths`, sorted. A segment losing only some of
/// its files isn't one of those, so its records stay. Each path comes from its store's listing,
/// never from a field in the record.
pub fn record_companions(journal: &Path, paths: &[String]) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for store in &RECORD_STORES {
        let segments: Segments = paths
            .iter()
            .filter_map(|path| crate::layout::parse_segment_rel(path))
            .filter(|(_, stream, _)| stream == store.stream)
            .map(|(day, _, segment)| (day, segment))
            .collect();
        // Only a store with something to give is read, so damage in one holds up no other source.
        if !segments.is_empty() {
            found.extend(store.records_of(journal, &segments)?);
        }
    }
    found.sort();
    Ok(found)
}

/// Segments of one stream, by day and name.
type Segments = std::collections::BTreeSet<(String, String)>;

impl RecordStore {
    /// Whether `path` is a place in this store.
    fn has(&self, path: &str) -> bool {
        let folder = self.folder;
        let place = match self.layout {
            Layout::Notebooks | Layout::Notes => format!("config/{folder}/"),
            Layout::Entries => format!("config/{folder}/entries/"),
        };
        path.starts_with(&place)
    }

    fn records_of(&self, journal: &Path, segments: &Segments) -> Result<Vec<String>, String> {
        let folder = self.folder;
        let mut found = Vec::new();
        match self.layout {
            Layout::Notebooks => {
                let store = journal.join(format!("config/{folder}"));
                for notebook in listing(&store)?.into_iter().flatten() {
                    let notebook = notebook.map_err(|error| error.to_string())?;
                    let kind = notebook.file_type().map_err(|error| error.to_string())?;
                    if !kind.is_dir() {
                        continue;
                    }
                    let names = records_in(&notebook.path().join("notes"), "note", segments)?;
                    if names.is_empty() {
                        continue;
                    }
                    let notebook = notebook.file_name();
                    let notebook = notebook.to_str().ok_or("invalid notebook filename")?;
                    let place = format!("config/{folder}/{notebook}/notes");
                    found.extend(names.iter().map(|name| format!("{place}/{name}")));
                }
            }
            Layout::Notes => {
                let place = format!("config/{folder}/notes");
                let names = records_in(&journal.join(&place), "note", segments)?;
                found.extend(names.iter().map(|name| format!("{place}/{name}")));
            }
            Layout::Entries => {
                let place = format!("config/{folder}/entries");
                let entries = journal.join("config").join(folder).join("entries");
                let names = records_in(&entries, "entry", segments)?;
                found.extend(names.iter().map(|name| format!("{place}/{name}")));
            }
        }
        Ok(found)
    }
}

/// What's in a folder; nothing when it isn't there.
fn listing(dir: &Path) -> Result<Option<std::fs::ReadDir>, String> {
    match std::fs::read_dir(dir) {
        Ok(entries) => Ok(Some(entries)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", dir.display())),
    }
}

/// The names of the records in `dir` placed in one of `segments`. A record that can't be read
/// could be one of them, so it stops the removal. `what` is a record's word in that error.
fn records_in(dir: &Path, what: &str, segments: &Segments) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for entry in listing(dir)?.into_iter().flatten() {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let record: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let field = |name: &str| record.get(name).and_then(serde_json::Value::as_str);
        let (Some(day), Some(segment)) = (field("day"), field("segment")) else {
            return Err(format!("{}: missing {what} placement", path.display()));
        };
        if segments.contains(&(day.to_owned(), segment.to_owned())) {
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or_else(|| format!("invalid {what} filename"))?;
            found.push(name.to_owned());
        }
    }
    Ok(found)
}
