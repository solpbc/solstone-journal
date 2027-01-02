// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Every kind of thing the trash holds, in one list, so every caller that
//! recovers or sweeps knows them all: a kind left out here leaves its items
//! stuck in the trash.

use std::path::Path;

use jiff::Timestamp;
use solstone_core_facets::entity_trash::Entities;
use solstone_core_facets::facet_trash::{FacetDrops, Facets};
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_retention::original_trash::Originals;
use solstone_core_retention::quarantined_ingest_trash::QuarantinedIngest;
use solstone_core_retention::recording_trash::Recordings;
use solstone_core_speaker_resolve::speakers_trash::Speakers;
use solstone_core_trash::{Kind, Swept};

use crate::bundle_trash::Bundles;
use crate::import_trash::Imports;
use crate::made_from::{MadeFromIt, SearchNow};
use crate::merged_zip_trash::MergedZips;
use crate::segment_trash::ImportSegments;

/// What came of an erase the owner asked for.
/// An item that is no longer in the trash when its erase comes was erased
/// with one it needed or that held it: what erase asked for. One that waits for
/// its recording to be free is on its way out: nothing recovers it any more,
/// and the trash's next sweep finishes it.
pub fn erased(
    root: &Path,
    id: &str,
    result: Result<(), solstone_core_trash::TrashError>,
) -> Result<(), solstone_core_trash::TrashError> {
    use solstone_core_trash::TrashError;
    match result {
        Err(TrashError::NotInTrash) => Ok(()),
        Err(TrashError::Io(reason))
            if reason == solstone_core_retention::let_go::RECORDING_BUSY
                && solstone_core_trash::item(root, id)
                    .ok()
                    .flatten()
                    .is_some_and(|item| item.state == solstone_core_trash::State::Erasing) =>
        {
            Ok(())
        }
        result => result,
    }
}

/// Run `act` with every kind of thing the trash holds, then bring search up
/// to date for what was made from any recording it moved.
pub fn with_kinds<T>(journal: &Path, act: impl FnOnce(&[&dyn Kind]) -> T) -> T {
    with_kinds_search(journal, act).0
}

/// [`with_kinds`], also saying whether search is up to date for what was made
/// from the recordings it moved, or queued.
pub fn with_kinds_search<T>(journal: &Path, act: impl FnOnce(&[&dyn Kind]) -> T) -> (T, SearchNow) {
    with_kinds_as(journal, false, act)
}

/// Only segment units are admitted here. Drop their activity lease before
/// refreshing search, as with ordinary single moves.
pub(crate) fn with_segment_batch<T>(
    journal: &Path,
    act: impl FnOnce(&ImportSegments<'_>, &MadeFromIt) -> T,
) -> Result<T, solstone_core_retention::door::Unheld> {
    let made = MadeFromIt::new();
    let index = RetentionIndex::new(journal);
    let mut segments = ImportSegments::new(&index, &made);
    segments.begin_batch(journal)?;
    let result = act(&segments, &made);
    drop(segments);
    let _ = made.refresh_search(journal);
    Ok(result)
}

/// Only group whole Bluesky likes. A failed preparation leaves the
/// same individual Erasing receipt for the ordinary sweep.
pub fn erase_likes(
    journal: &Path,
    batch: &solstone_core_trash::EraseBatch<'_>,
    ids: &[String],
) -> Option<Vec<Result<(), solstone_core_trash::TrashError>>> {
    let made = MadeFromIt::new();
    made.group_media();
    let results = with_made(journal, &made, false, |kinds| {
        batch.try_segments(
            kinds,
            ids,
            |item| {
                let solstone_core_removals::Unit::Segment {
                    day,
                    stream,
                    segment,
                } = &item.unit
                else {
                    return false;
                };
                item.id.starts_with("likes-")
                    && stream.starts_with(crate::bluesky::landing::PREFIX)
                    && item.paths
                        == [solstone_core_retention::layout::segment_rel(
                            day, stream, segment,
                        )]
            },
            || made.flush_media(journal),
        )
    });
    let _ = made.refresh_search(journal);
    results
}

fn with_kinds_as<T>(
    journal: &Path,
    timer: bool,
    act: impl FnOnce(&[&dyn Kind]) -> T,
) -> (T, SearchNow) {
    let made = MadeFromIt::new();
    let result = with_made(journal, &made, timer, act);
    // The trash's holds are released: search may wait for its writer now.
    (result, made.refresh_search(journal))
}

fn with_made<T>(
    journal: &Path,
    made: &MadeFromIt,
    timer: bool,
    act: impl FnOnce(&[&dyn Kind]) -> T,
) -> T {
    let index = RetentionIndex::new(journal);
    let segments = ImportSegments::new(&index, made);
    let recordings = Recordings::new(&index, made);
    let imports = Imports::new(&index, made).on_timer(timer);
    let speakers = Speakers::new(&index);
    let facets = Facets::new(&index);
    let drops = FacetDrops::new(&index);
    let entities = Entities::new(&index)
        .with_on_detached(&solstone_core_speaker_resolve::cleanup_entity_references_on_detach);
    // A segment an import made is the import's kind first: what it needs.
    act(&[
        &segments,
        &recordings,
        &Originals,
        &QuarantinedIngest,
        &MergedZips,
        &Bundles,
        &imports,
        &speakers,
        &facets,
        &drops,
        &entities,
    ])
}

/// Finish what a stop interrupted and erase what is due, for every kind.
///
/// Erasing an archive leaves its rows in the shared claims database, and those
/// go here too: a run neither in the journal nor in the trash is gone for good.
pub fn sweep(journal: &Path, now: Timestamp) -> Swept {
    let (mut swept, _) = with_kinds_as(journal, true, |kinds| {
        solstone_core_trash::sweep(journal, kinds, now)
    });
    // Read afresh for each run it asks about; a trash that can't be read never
    // lets an archive's claims go.
    let held = |id: &str| {
        solstone_core_trash::held_paths(journal).map_or(true, |paths| {
            paths.iter().any(|path| *path == format!("imports/{id}"))
        })
    };
    if let Err(error) = crate::audio_archive::claims::forget_gone_runs(journal, &held) {
        swept.failed.push(format!("archive claims: {error}"));
    }
    swept
}
