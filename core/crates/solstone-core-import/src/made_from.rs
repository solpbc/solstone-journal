// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal made from recordings that go to the trash or come back.
//!
//! When a recording leaves, the activities over it are re-made at once from
//! the recordings still in the journal, with no model ([`rederive`]); one
//! with nothing left goes. A copy of each, as it was, is kept with the trash
//! item, so recovering the recording gives them back their segments. Then the
//! journal is asked to make the day again ([`record_for_trash`]): the
//! activities' talents, the day's briefing however old it is, and the week's
//! page, on the owner's own processing. While that ask is pending the index
//! writer keeps the day's briefing and the week's page out of search, and an
//! activity row naming a recording that isn't in the journal is never in it.
//!
//! Search is told through queued hints inside the trash's hold, and brought
//! up to date by [`MadeFromIt::refresh_search`] once the hold is released.
//!
//! [`rederive`]: solstone_core_system::activity_state::rederive_with
//! [`record_for_trash`]: solstone_core_system::owner_ask::record_for_trash

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_retention::made_from::MadeFrom;
use solstone_core_retention::receipt::Target;
use solstone_core_segment::photo_receipt::PhotoReceiptStore;
use solstone_core_system::activity_state::{Rederived, rederive_with_facet};
use solstone_core_system::owner_ask::{self, AskedActivity, AskedExperience};
use solstone_core_trash::{Change, Item};

use crate::email_delete::EmailDeleteError;
use crate::experience_sources::{
    Earlier, LostSince, Places, Recovering, Sources, capture, losses, read_sources,
};

/// What the trash keeps with an item: the activities over its recordings as
/// they were when they left.
const KEPT: &str = "made-from.json";

/// What the trash keeps of the voices drawn from its recordings.
const KEPT_VOICE: &str = "voice.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    version: u32,
    records: Vec<KeptRecord>,
}

/// What the trash keeps of the detections naming its recordings, in its own
/// file: a detach an older build started kept `made-from.json` without them.
const KEPT_DETECTIONS: &str = "detections.json";

/// What the trash keeps of facet Experiences touched by removed recordings.
const KEPT_EXPERIENCES: &str = "experiences.json";

/// What each was made from is read on its own ([`read_sources`]): an earlier
/// release kept none, and damage there must never cost the copies beside it.
#[derive(Debug, Default, Serialize, Deserialize)]
struct KeptExperiences {
    version: u32,
    records: Vec<solstone_core_facets::ExperienceRecord>,
    #[serde(default, skip_deserializing, skip_serializing_if = "Vec::is_empty")]
    sources: Vec<Sources>,
}

/// The kept copies in `bytes` with a note of what `taken` says was deleted of each since, or
/// `None` when it took nothing. The copies stay as they were kept.
fn note_lost_since(
    bytes: &[u8],
    taken: impl FnOnce(
        &[solstone_core_facets::ExperienceRecord],
    ) -> Vec<Option<solstone_core_facets::ExperienceLosses>>,
) -> Option<Vec<u8>> {
    let records = serde_json::from_slice::<KeptExperiences>(bytes)
        .ok()?
        .records;
    let lost: Vec<Value> = taken(&records)
        .into_iter()
        .zip(&records)
        .filter_map(|(lost, record)| serde_json::to_value(LostSince::new(record, lost?)).ok())
        .collect();
    if lost.is_empty() {
        return None;
    }
    let mut kept: Map<String, Value> = serde_json::from_slice(bytes).ok()?;
    let notes = kept
        .entry("lost_since")
        .or_insert_with(|| Value::Array(Vec::new()));
    // One that can't be read stays, and counts as all of them.
    let had = notes.as_array_mut()?;
    if lost.iter().all(|lost| had.contains(lost)) {
        return None;
    }
    had.extend(lost);
    serde_json::to_vec(&kept).ok()
}

#[derive(Debug, Serialize, Deserialize)]
struct KeptDetections {
    day: String,
    facet: String,
    rows: Vec<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct KeptRecord {
    day: String,
    facet: String,
    record: Map<String, Value>,
}

/// What search was told, and what it says now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchNow {
    /// Nothing made from the recordings needed it.
    Untouched,
    /// Brought up to date before the owner's change returned.
    Now,
    /// Queued for the index writer's next drain: it was busy, or failed.
    Queued,
}

/// The journal's [`MadeFrom`].
#[derive(Default)]
pub struct MadeFromIt {
    // Only replayable, whole-day work may wait until the end of a group.
    // Hints for individual derived mutations still go out as they happen.
    erased_media: RefCell<Option<Vec<(String, String, String)>>>,
    grouped: RefCell<Option<Vec<owner_ask::TrashAsk>>>,
    /// Journal-relative paths whose search entries changed.
    touched: RefCell<BTreeSet<String>>,
    /// Facets whose activities on a day couldn't be re-made, by day.
    skipped: RefCell<BTreeSet<String>>,
    /// What the items in the trash took from each Experience.
    earlier: RefCell<Earlier>,
    /// Items found on their way back.
    recovering: Recovering,
    /// Which days each Experience file names, for every recording of the change.
    experience_days: RefCell<solstone_core_facets::ExperienceDays>,
}

impl MadeFromIt {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bring search up to date for what this change touched. Call it once the
    /// trash call has returned, so no hold of the trash's is held while the
    /// index writer is waited for.
    pub fn refresh_search(&self, journal: &Path) -> SearchNow {
        let paths = std::mem::take(&mut *self.touched.borrow_mut())
            .into_iter()
            .collect::<Vec<_>>();
        if paths.is_empty() {
            return SearchNow::Untouched;
        }
        match solstone_core_indexer_store::todo::refresh_now(
            journal,
            &paths,
            solstone_core_indexer_store::todo::REFRESH_NOW_WAIT,
        ) {
            Ok(_) => SearchNow::Now,
            Err(error) => {
                log::warn!(
                    "trash: search for what was made from a recording is queued, not done now: {error}"
                );
                SearchNow::Queued
            }
        }
    }

    /// Activities on a day that couldn't be re-made (`<day>/<facet>`), for the
    /// change's own report. Their rows stay out of search while they name a
    /// recording that's gone.
    pub fn skipped(&self) -> Vec<String> {
        self.skipped.borrow().iter().cloned().collect()
    }

    fn touch(&self, journal: &Path, path: String) {
        if let Err(error) =
            solstone_core_indexer_store::todo::enqueue_path(journal, &journal.join(&path))
        {
            log::warn!("trash: search update for {path} could not be queued: {error}");
        }
        self.touched.borrow_mut().insert(path);
    }

    pub(crate) fn group_media(&self) {
        *self.erased_media.borrow_mut() = Some(Vec::new());
    }

    pub(crate) fn flush_media(&self, journal: &Path) {
        if let Some(coords) = self.erased_media.take()
            && let Err(error) = self.scrub_media(journal, &coords)
        {
            log::warn!("trash: media scrub: {error}");
        }
    }

    fn scrub_media(
        &self,
        journal: &Path,
        coords: &[(String, String, String)],
    ) -> Result<(), String> {
        for path in solstone_core_facets::scrub_erased_media_coords(journal, coords)? {
            self.touch(journal, path);
        }
        Ok(())
    }

    pub(crate) fn start_group(&self) {
        *self.grouped.borrow_mut() = Some(Vec::new());
    }

    pub(crate) fn finish_group(&self, journal: &Path) {
        let Some(entries) = self.grouped.take() else {
            return;
        };
        if entries.is_empty() {
            return;
        }
        let result = owner_ask::record_trash_days(journal, &entries);
        for day in entries.iter().map(|e| &e.day).collect::<BTreeSet<_>>() {
            if let Err(error) = &result {
                log::warn!("trash: {day}: {error}");
                self.skipped.borrow_mut().insert(format!("{day}/ask"));
            } else {
                owner_ask::wake(journal, day);
            }
            self.touch_day(journal, day);
        }
    }

    fn touch_day(&self, journal: &Path, day: &str) {
        self.touch(
            journal,
            format!("chronicle/{day}/talents/morning_briefing.json"),
        );
        self.touch(journal, format!("chronicle/{day}/talents/pulse.jsonl"));
        // Reconcile even missing paths: the old page can still be indexed.
        if let Some(day) = solstone_core_time::parse_day(day) {
            for start in solstone_core_time::covering_week_starts(day) {
                let key = solstone_core_time::day_key(start);
                self.touch(journal, format!("reflections/weekly/{key}.md"));
            }
        }
    }
}

/// The segments, by day, as `(stream, key)`: a record names segments by key,
/// and a folder's name can carry more than its key.
fn by_day(segments: &[Target]) -> BTreeMap<String, BTreeSet<(String, String)>> {
    let mut days = BTreeMap::<String, BTreeSet<(String, String)>>::new();
    for target in segments {
        let key = solstone_core_format::segment::segment_key(&target.dir)
            .unwrap_or_else(|| target.dir.clone());
        days.entry(target.day.clone())
            .or_default()
            .insert((target.stream.clone(), key));
    }
    days
}

/// The recordings, by day, as a detection names them: chronicle-relative.
fn origins_by_day(segments: &[Target]) -> BTreeMap<String, BTreeSet<String>> {
    let mut days = BTreeMap::<String, BTreeSet<String>>::new();
    for target in segments {
        let rel =
            solstone_core_retention::layout::segment_rel(&target.day, &target.stream, &target.dir);
        let origin = rel.strip_prefix("chronicle/").unwrap_or(&rel).to_owned();
        days.entry(target.day.clone()).or_default().insert(origin);
    }
    days
}

/// The recordings as a voiceprint row names them.
fn voice_recordings(
    days: &BTreeMap<String, BTreeSet<(String, String)>>,
) -> BTreeSet<solstone_core_entity::VoiceprintRecording> {
    days.iter()
        .flat_map(|(day, segments)| {
            segments
                .iter()
                .map(|(stream, key)| (day.clone(), stream.clone(), key.clone()))
        })
        .collect()
}

/// Keys of detached named-stream segments eligible to match streamless
/// non-`_default` activity records, grouped by day. File-level imports taken
/// from a shared segment are skipped via `parse_segment_rel(item.paths)`.
/// Whole-segment deletions in activity-producing streams are excluded only when
/// we can prove *this* trashed `item.id` (or its absent-path `.removing_` dir)
/// is a non-activity directory, so concurrent re-arrivals still clear stale
/// derived outputs and edit history. I/O errors fail fast before keep-once
/// `made-from.json` is written.
fn streamless_keys_by_day(
    journal: &Path,
    item: &Item,
    segments: &[Target],
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    use solstone_core_segment::{
        NamedSegmentState, classify_named_segment_state, is_activity_producing_named_stream,
        stream_segment_dir, tombstone_matches_cid,
    };

    let whole_segments: BTreeSet<(String, String, String)> = item
        .paths
        .iter()
        .filter_map(|path| solstone_core_retention::layout::parse_segment_rel(path))
        .collect();
    let has_item_paths = !item.paths.is_empty();
    let mut days = BTreeMap::<String, BTreeSet<String>>::new();

    for target in segments {
        let coord = (
            target.day.clone(),
            target.stream.clone(),
            target.dir.clone(),
        );
        let is_whole = whole_segments.contains(&coord);
        if has_item_paths && !is_whole {
            continue;
        }
        if !is_activity_producing_named_stream(journal, &target.stream) {
            continue;
        }
        let state = classify_named_segment_state(journal, &target.day, &target.stream, &target.dir)
            .map_err(|error| {
                format!(
                    "could not inspect {}/{}/{}: {error}",
                    target.day, target.stream, target.dir
                )
            })?;
        let admit = if is_whole {
            match state {
                NamedSegmentState::Excluded => {
                    let path =
                        stream_segment_dir(journal, &target.day, &target.stream, &target.dir);
                    let ours = tombstone_matches_cid(&path, &item.id);
                    let staged_only = match std::fs::symlink_metadata(&path) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
                        Err(error) => {
                            return Err(format!(
                                "could not inspect {}/{}/{}: {error}",
                                target.day, target.stream, target.dir
                            ));
                        }
                        Ok(_) => false,
                    };
                    !(ours || staged_only)
                }
                NamedSegmentState::Removed
                | NamedSegmentState::Live
                | NamedSegmentState::Absent => true,
            }
        } else {
            state == NamedSegmentState::Removed
        };
        if admit {
            let key = solstone_core_format::segment::segment_key(&target.dir)
                .unwrap_or_else(|| target.dir.clone());
            days.entry(target.day.clone()).or_default().insert(key);
        }
    }
    Ok(days)
}

/// Whether a record was made over one of `segments` (or, for a streamless
/// non-`_default` non-body record, over one of `streamless_keys`).
fn over(
    journal: &Path,
    day: &str,
    record: &Map<String, Value>,
    segments: &BTreeSet<(String, String)>,
    streamless_keys: Option<&BTreeSet<String>>,
) -> bool {
    if solstone_core_format::content::is_body_record(record)
        || solstone_core_format::content::is_strava_reading(record)
    {
        return false;
    }
    if let Some(stream) = solstone_core_segment::effective_activity_stream(journal, day, record) {
        return record
            .get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .any(|key| segments.contains(&(stream.to_owned(), key.to_owned())));
    }
    let Some(keys) = streamless_keys else {
        return false;
    };
    record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|key| keys.contains(key))
}

fn record_id(record: &Map<String, Value>) -> &str {
    record.get("id").and_then(Value::as_str).unwrap_or_default()
}

fn segments_of(record: &Map<String, Value>) -> Vec<String> {
    record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// The operation an ask is filed under: the owner act's, so a set or a
/// stretch asks once per day.
fn operation(item: &Item, change: Change) -> String {
    match change {
        Change::Detached => item.operation.clone().unwrap_or_else(|| item.id.clone()),
        Change::Attached => format!(
            "recover:{}",
            item.pending
                .as_ref()
                .and_then(|pending| pending.operation.clone())
                .unwrap_or_else(|| item.id.clone())
        ),
    }
}

impl MadeFromIt {
    /// Every activity over the segments, in every facet, as it is now.
    fn records_over(
        &self,
        journal: &Path,
        days: &BTreeMap<String, BTreeSet<(String, String)>>,
        streamless_days: Option<&BTreeMap<String, BTreeSet<String>>>,
    ) -> Result<Vec<KeptRecord>, String> {
        let facets = solstone_core_facets::list_declared_facet_names(journal)
            .map_err(|error| error.to_string())?;
        let mut kept = Vec::new();
        for (day, segments) in days {
            let streamless_keys = streamless_days.and_then(|map| map.get(day));
            for facet in &facets {
                // A line that can't be read costs only itself. What it was over isn't
                // known, so the day is still one that couldn't all be re-made.
                let read = match solstone_core_facets::read_activity_day(journal, facet, day) {
                    Ok(read) => read,
                    Err(error) => {
                        log::warn!("trash: activities of {facet} on {day} not read: {error}");
                        Default::default()
                    }
                };
                if !read.whole {
                    self.skipped.borrow_mut().insert(format!("{day}/{facet}"));
                }
                for record in read
                    .rows
                    .into_iter()
                    .filter(|record| over(journal, day, record, segments, streamless_keys))
                {
                    kept.push(KeptRecord {
                        day: day.clone(),
                        facet: facet.clone(),
                        record,
                    });
                }
            }
        }
        Ok(kept)
    }

    /// Re-make, in place, the records of one facet and day listed in `ids`
    /// (or, for a recover, given back as `returned`), and return the ones
    /// still there for the ask.
    fn remake(
        &self,
        journal: &Path,
        day: &str,
        facet: &str,
        ids: &BTreeSet<String>,
        returned: &[Map<String, Value>],
    ) -> Vec<String> {
        let mut gone = Vec::new();
        let remade = solstone_core_facets::remake_activity_day(journal, facet, day, |rows| {
            let mut next = Vec::with_capacity(rows.len() + returned.len());
            let mut kept = Vec::new();
            let mut changed = false;
            let mut seen = BTreeSet::new();
            let force = !returned.is_empty();
            for row in rows {
                let id = record_id(row).to_owned();
                seen.insert(id.clone());
                if !ids.contains(&id) {
                    next.push(row.clone());
                    continue;
                }
                // A recover: what's on disk wins, and gains the segments the
                // kept copy had.
                let mut merged = row.clone();
                if let Some(back) = returned.iter().find(|back| record_id(back) == id) {
                    let existing = segments_of(row);
                    let mut all = existing.clone();
                    all.extend(segments_of(back));
                    all.sort();
                    all.dedup();
                    if all.len() != existing.len() || all.iter().any(|key| !existing.contains(key))
                    {
                        merged.insert("segments".into(), Value::from(all));
                    }
                }
                match rederive_with_facet(journal, day, Some(facet), &merged, force) {
                    Rederived::Unchanged => {
                        if merged != *row {
                            changed = true;
                            next.push(merged);
                        } else {
                            next.push(row.clone());
                        }
                        kept.push(id);
                    }
                    Rederived::Changed(record) => {
                        changed = true;
                        next.push(record);
                        kept.push(id);
                    }
                    Rederived::Removed => {
                        changed = true;
                        gone.push(id);
                    }
                }
            }
            for back in returned {
                let id = record_id(back).to_owned();
                if seen.contains(&id) {
                    continue;
                }
                match rederive_with_facet(journal, day, Some(facet), back, true) {
                    Rederived::Changed(record) => {
                        changed = true;
                        next.push(record);
                        kept.push(id);
                    }
                    Rederived::Unchanged => {
                        changed = true;
                        next.push(back.clone());
                        kept.push(id);
                    }
                    Rederived::Removed => {}
                }
            }
            (changed.then_some(next), kept)
        });
        let kept = match remade {
            Ok(Some(kept)) => kept,
            Ok(None) if returned.is_empty() => Vec::new(),
            Ok(None) => {
                // The facet's day file is gone; a recover writes it again.
                self.skipped.borrow_mut().insert(format!("{day}/{facet}"));
                Vec::new()
            }
            Err(error) => {
                log::warn!("trash: activities of {facet} on {day} not re-made: {error}");
                self.skipped.borrow_mut().insert(format!("{day}/{facet}"));
                return Vec::new();
            }
        };
        let folder = format!("facets/{facet}/activities/{day}");
        for id in &gone {
            let outputs = journal.join(&folder).join(id);
            if let Err(error) = std::fs::remove_dir_all(&outputs)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                log::warn!("trash: outputs of {id} not removed: {error}");
            }
            self.touch(journal, format!("{folder}/{id}"));
        }
        for id in &kept {
            // What its talents wrote from every segment goes with them; they
            // write it again.
            let outputs = journal.join(&folder).join(id);
            if outputs.is_dir()
                && let Err(error) = std::fs::remove_dir_all(&outputs)
            {
                log::warn!("trash: outputs of {id} not removed: {error}");
            }
            self.touch(journal, format!("{folder}/{id}"));
        }
        self.touch(journal, format!("{folder}.jsonl"));
        kept
    }

    /// Every facet's detections naming the recordings, as they are.
    fn detections_over(
        &self,
        journal: &Path,
        origins: &BTreeMap<String, BTreeSet<String>>,
    ) -> Result<Vec<KeptDetections>, String> {
        // Every facet folder search reads, declared or not.
        let facets = solstone_core_facets::list_facet_directories(journal)
            .map_err(|error| error.to_string())?;
        let mut kept = Vec::new();
        for (day, gone) in origins {
            for facet in &facets {
                let rows = solstone_core_facets::detections_naming(journal, facet, day, gone)
                    .map_err(|error| format!("detections of {facet} on {day}: {error}"))?;
                if !rows.is_empty() {
                    kept.push(KeptDetections {
                        day: day.clone(),
                        facet: facet.clone(),
                        rows,
                    });
                }
            }
        }
        Ok(kept)
    }

    /// The names found in the recordings leave with them: kept once with the
    /// item, then each facet's day of detections drops them, and search reads
    /// the day again.
    fn take_detections(
        &self,
        journal: &Path,
        item: &Item,
        origins: &BTreeMap<String, BTreeSet<String>>,
    ) -> Result<(), String> {
        if solstone_core_trash::kept(journal, &item.id, KEPT_DETECTIONS)
            .map_err(|error| error.to_string())?
            .is_none()
        {
            let found = self.detections_over(journal, origins)?;
            let bytes = serde_json::to_vec(&found).map_err(|error| error.to_string())?;
            solstone_core_trash::keep(journal, &item.id, KEPT_DETECTIONS, &bytes)
                .map_err(|error| format!("what it found wasn't kept: {error}"))?;
        }
        let facets = solstone_core_facets::list_facet_directories(journal)
            .map_err(|error| error.to_string())?;
        // Each facet's day on its own: one that can't be changed is named,
        // and the rest still are.
        let mut failed = Vec::new();
        for (day, gone) in origins {
            for facet in &facets {
                match solstone_core_facets::narrow_detections(journal, facet, day, gone) {
                    Ok(before) if !before.is_empty() => {
                        self.touch(journal, format!("facets/{facet}/entities/{day}.jsonl"));
                    }
                    Ok(_) => {}
                    Err(error) => failed.push(format!("{day}/{facet}: {error}")),
                }
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(failed.join(", "))
        }
    }

    /// The voices drawn from the recordings leave every voiceprint, kept once
    /// with the item first, so a stop part way keeps the first copy.
    fn take_voices(
        &self,
        journal: &Path,
        item: &Item,
        recordings: &BTreeSet<solstone_core_entity::VoiceprintRecording>,
    ) -> Result<(), String> {
        if solstone_core_trash::kept(journal, &item.id, KEPT_VOICE)
            .map_err(|error| error.to_string())?
            .is_none()
        {
            let rows = solstone_core_entity::recording_voiceprints(journal, recordings)
                .map_err(|error| format!("its voices weren't read: {error}"))?;
            let bytes = serde_json::to_vec(&rows).map_err(|error| error.to_string())?;
            solstone_core_trash::keep(journal, &item.id, KEPT_VOICE, &bytes)
                .map_err(|error| format!("its voices weren't kept: {error}"))?;
        }
        solstone_core_entity::take_recording_voiceprints(journal, recordings)
            .map(|_| ())
            .map_err(|error| format!("its voices weren't taken out: {error}"))
    }

    /// What it found goes back, to the facets still here.
    fn put_back_detections(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let Some(bytes) = solstone_core_trash::kept(journal, &item.id, KEPT_DETECTIONS)
            .map_err(|error| error.to_string())?
        else {
            return Ok(());
        };
        let kept: Vec<KeptDetections> = serde_json::from_slice(&bytes)
            .map_err(|error| format!("what it found is unreadable: {error}"))?;
        // The facets taking read; one gone since has nowhere to take its names.
        let facets = solstone_core_facets::list_facet_directories(journal)
            .map_err(|error| error.to_string())?;
        let mut failed = Vec::new();
        for found in kept.iter().filter(|found| facets.contains(&found.facet)) {
            match solstone_core_facets::restore_detections(
                journal,
                &found.facet,
                &found.day,
                &found.rows,
            ) {
                Ok(()) => self.touch(
                    journal,
                    format!("facets/{}/entities/{}.jsonl", found.facet, found.day),
                ),
                Err(error) => failed.push(format!("{}/{}: {error}", found.day, found.facet)),
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(failed.join(", "))
        }
    }

    /// The voices kept with the item go back to the people still here.
    fn put_back_voices(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let Some(bytes) = solstone_core_trash::kept(journal, &item.id, KEPT_VOICE)
            .map_err(|error| error.to_string())?
        else {
            return Ok(());
        };
        let rows: Vec<solstone_core_entity::TakenVoiceprint> = serde_json::from_slice(&bytes)
            .map_err(|error| format!("its kept voices are unreadable: {error}"))?;
        let (_, homeless) = solstone_core_entity::put_back_recording_voiceprints(journal, &rows)
            .map_err(|error| format!("its voices weren't put back: {error}"))?;
        if homeless > 0 {
            // A person deleted or merged away since: their voice from it goes
            // with the item.
            self.skipped
                .borrow_mut()
                .insert(format!("voices/{homeless}"));
        }
        Ok(())
    }

    /// The Experiences a delete cut, as they were, kept once with the item: a
    /// re-run after a stop finds them already cut, and keeps the first copy.
    fn keep_experiences(
        &self,
        journal: &Path,
        item: &Item,
        segments: &[Target],
        records: Vec<solstone_core_facets::ExperienceRecord>,
    ) -> Result<(), String> {
        if solstone_core_trash::kept(journal, &item.id, KEPT_EXPERIENCES)
            .is_ok_and(|kept| kept.is_some())
        {
            return Ok(());
        }
        // The deleted recordings' own activities are re-made by now: the copy
        // kept before that says what they were over.
        let before: Kept = solstone_core_trash::kept(journal, &item.id, KEPT)
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let live = RefCell::new(BTreeMap::new());
        let row = |day: &str, facet: &str, id: &str| {
            if let Some(kept) = before.records.iter().find(|kept| {
                kept.day == day && kept.facet == facet && record_id(&kept.record) == id
            }) {
                return Some(kept.record.clone());
            }
            let mut live = live.borrow_mut();
            let read = live
                .entry((day.to_owned(), facet.to_owned()))
                .or_insert_with(|| {
                    solstone_core_facets::read_activity_day(journal, facet, day).unwrap_or_default()
                });
            let found = read.rows.iter().find(|row| record_id(row) == id).cloned();
            found.or_else(|| read.whole.then(Map::new))
        };
        let sources = capture(
            journal,
            &item.id,
            KEPT_EXPERIENCES,
            segments,
            &records,
            &row,
            &mut self.earlier.borrow_mut(),
        );
        let bytes = serde_json::to_vec(&KeptExperiences {
            version: 1,
            records,
            sources,
        })
        .map_err(|error| error.to_string())?;
        solstone_core_trash::keep(journal, &item.id, KEPT_EXPERIENCES, &bytes)
            .map_err(|error| error.to_string())
    }

    fn ask(
        &self,
        journal: &Path,
        day: &str,
        operation: &str,
        item: &str,
        activities: &[AskedActivity],
    ) -> Result<(), String> {
        owner_ask::record_for_trash(
            journal,
            day,
            operation,
            item,
            activities,
            jiff::Timestamp::now().as_millisecond(),
        )
        .map_err(|error| format!("the day was not asked to be made again: {error}"))?;
        owner_ask::wake(journal, day);
        Ok(())
    }

    /// Immediately clean up everything derived from email segments deleted or
    /// edited in place during mailbox-deletion sync (no trash snapshots).
    ///
    /// - `removed_whole`: email segments whose entire directory was removed.
    /// - `edited_live`: surviving email segments whose transcript was edited
    ///   (a shared 5-minute segment lost a turn, or a surviving reply lost its
    ///   deleted `reply_to` parent) and whose `talents/sense.json` was removed.
    ///
    /// Call after releasing all segment holds so [`Self::refresh_search`] can
    /// synchronously update the search index without deadlocking.
    pub fn purge_email_segments(
        &self,
        journal: &Path,
        operation: &str,
        removed_whole: &[Target],
        edited_live: &[Target],
        extra_reindex_rel: &[String],
    ) -> Result<SearchNow, EmailDeleteError> {
        for rel in extra_reindex_rel {
            self.touch(journal, rel.clone());
        }
        let all_segments: Vec<Target> = removed_whole
            .iter()
            .chain(edited_live.iter())
            .cloned()
            .collect();
        if all_segments.is_empty() {
            return Ok(self.refresh_search(journal));
        }

        let all_days = by_day(&all_segments);
        let edited_days = by_day(edited_live);
        let all_origins = origins_by_day(&all_segments);
        let facet_dirs = solstone_core_facets::list_facet_directories(journal)
            .map_err(|error| error.to_string())?;
        let now = jiff::Timestamp::now();
        let now_iso = solstone_core_time::utc_z(now, solstone_core_time::Precision::Secs);

        for target in &all_segments {
            let seg_rel = solstone_core_retention::layout::segment_rel(
                &target.day,
                &target.stream,
                &target.dir,
            );
            self.touch(journal, seg_rel);
        }

        // Re-derive or retire activities over removed/edited segments.
        let mut by_place = BTreeMap::<(String, String), BTreeSet<String>>::new();
        for record in self.records_over(journal, &all_days, None)? {
            by_place
                .entry((record.day, record.facet))
                .or_default()
                .insert(record_id(&record.record).to_owned());
        }

        let seg_triples: Vec<(String, String, String)> = all_segments
            .iter()
            .map(|target| {
                let seg_key = solstone_core_format::segment::segment_key(&target.dir)
                    .unwrap_or_else(|| target.dir.clone());
                (target.day.clone(), target.stream.clone(), seg_key)
            })
            .collect();
        let touched_activities: Vec<(String, String, String)> = by_place
            .iter()
            .flat_map(|((day, facet), ids)| {
                ids.iter()
                    .map(move |id| (day.clone(), facet.clone(), id.clone()))
            })
            .collect();
        // Copies the trash keeps would bring its words back. They are told before the
        // activities are made again, which is all that says it was in them: when that can't
        // be done, the next sync does all of this again.
        let tell_copies = |removed: &[(String, String, String, String)]| {
            solstone_core_trash::change_kept(journal, KEPT_EXPERIENCES, |kept| {
                note_lost_since(kept, |records| {
                    solstone_core_facets::taken_from_kept_experiences(
                        journal,
                        records,
                        &seg_triples,
                        removed,
                        &touched_activities,
                    )
                })
            })
            .map_err(|error| {
                let why = format!("copies in the trash weren't all told: {error}");
                match error {
                    solstone_core_trash::TrashError::Held(_) => EmailDeleteError::Busy(why),
                    _ => EmailDeleteError::Failed(why),
                }
            })
        };
        tell_copies(&[])?;
        self.experience_days.borrow_mut().read_ahead(journal);
        let mut done = Ok(());
        let mut removed_activities: Vec<(String, String, String, String)> = Vec::new();
        for day in all_days.keys() {
            // Once its activities are made again nothing says what the email was in, so the
            // Experiences are cut under the same hold, or neither is. A day at a time: nobody
            // else can change a person or a facet meanwhile, and they don't wait for long.
            let hold = match solstone_core_facets::hold_facet_trust_lock(journal) {
                Ok(hold) => hold,
                Err(error) => {
                    done = Err(EmailDeleteError::Busy(format!("facets are busy: {error}")));
                    break;
                }
            };
            for (facet, origins) in facet_dirs
                .iter()
                .filter_map(|facet| Some((facet, all_origins.get(day)?)))
            {
                match solstone_core_facets::narrow_detections(journal, facet, day, origins) {
                    Ok(before) if !before.is_empty() => {
                        self.touch(journal, format!("facets/{facet}/entities/{day}.jsonl"));
                    }
                    Ok(_) => {}
                    Err(error) => {
                        log::warn!(
                            "email delete: detections of {facet} on {day} not narrowed: {error}"
                        );
                        self.skipped.borrow_mut().insert(format!("{day}/{facet}"));
                    }
                }
            }
            let mut asked = Vec::new();
            let mut removed_today = Vec::new();
            let edited_today = edited_days.get(day).cloned().unwrap_or_default();
            let mut as_they_were = Vec::new();
            let mut waits = None;
            for ((_, facet), ids) in by_place.iter().filter(|((on, _), _)| on == day) {
                let read = solstone_core_facets::read_activity_day(journal, facet, day);
                let remade = self.remake_for_email_purge(journal, day, facet, ids, &edited_today);
                let (kept, gone) = match remade {
                    Ok(remade) => remade,
                    Err(unsaved) => {
                        waits = Some(unsaved);
                        break;
                    }
                };
                as_they_were.extend(read.ok().map(|read| (facet, read.rows)));
                for (stream, id) in gone {
                    removed_today.push((day.clone(), facet.clone(), stream, id));
                }
                for activity in kept {
                    asked.push(AskedActivity {
                        facet: facet.clone(),
                        activity,
                    });
                }
            }
            let of_today = |of: &&(String, String, String)| of.0 == *day;
            let cascade = match waits {
                // An activity still says it, so its Experiences wait with it.
                Some((unsaved, why)) => Ok(solstone_core_facets::ExperienceCascadeResult {
                    failed: vec![why],
                    unsaved: Some(unsaved),
                    ..Default::default()
                }),
                None => solstone_core_facets::cascade_experiences_for_removed_segments(
                    journal,
                    &seg_triples
                        .iter()
                        .filter(of_today)
                        .cloned()
                        .collect::<Vec<_>>(),
                    &removed_today,
                    &touched_activities
                        .iter()
                        .filter(of_today)
                        .cloned()
                        .collect::<Vec<_>>(),
                    solstone_core_facets::CutBy::ForGood(operation),
                    &mut self.experience_days.borrow_mut(),
                    &now_iso,
                ),
            };
            // Its activities say what the email was in, so they go back for the next sync,
            // which does this day again.
            if cascade
                .as_ref()
                .map_or(true, |cascade| cascade.unsaved.is_some())
            {
                removed_today.clear();
                for (facet, rows) in as_they_were {
                    if let Err(error) =
                        solstone_core_facets::remake_activity_day(journal, facet, day, |_| {
                            (Some(rows), ())
                        })
                    {
                        log::warn!(
                            "email delete: activities of {facet} on {day} weren't put back: {error}"
                        );
                    }
                }
            }
            drop(hold);
            removed_activities.extend(removed_today);

            if let Err(error) = self.ask(journal, day, operation, operation, &asked) {
                log::warn!("email delete: {day}: {error}");
                self.skipped.borrow_mut().insert(format!("{day}/ask"));
            }
            self.touch_day(journal, day);
            match cascade {
                Ok(cascade) => {
                    if !cascade.failed.is_empty() {
                        let why = cascade.failed.join(", ");
                        log::warn!("email delete: {day}: experiences not all cut: {why}");
                        self.skipped.borrow_mut().insert("experiences".to_owned());
                        // Only trying again helps. Damage would hold up every sync after this.
                        let why = format!("experiences weren't all cut: {why}");
                        match cascade.unsaved {
                            Some(solstone_core_facets::Unsaved::Busy) => {
                                done = Err(EmailDeleteError::Busy(why));
                            }
                            Some(solstone_core_facets::Unsaved::Failed) => {
                                done = Err(EmailDeleteError::Failed(why));
                            }
                            None => {}
                        }
                    }
                    let experiences_changed = !cascade.changed_files.is_empty();
                    for path in cascade.changed_files {
                        self.touch(journal, path);
                    }
                    let mut by_day = BTreeMap::<String, Vec<AskedExperience>>::new();
                    for (facet, anchor_day, experience_id) in cascade.recompose {
                        by_day
                            .entry(anchor_day.clone())
                            .or_default()
                            .push(AskedExperience {
                                facet,
                                anchor_day,
                                experience_id,
                            });
                    }
                    let cause = format!("{}{operation}", owner_ask::TRASH_CAUSE);
                    // Each day's ask is a new one: the one before can have been answered.
                    let now_ms = jiff::Timestamp::now().as_millisecond();
                    for (day, exps) in by_day {
                        if let Err(error) = owner_ask::record_experiences(
                            journal,
                            &day,
                            &exps,
                            Some(&cause),
                            now_ms,
                        ) {
                            log::warn!("email delete: experience ask failed for {day}: {error}");
                        }
                    }
                    if experiences_changed {
                        solstone_core_facets::wake_experience_shares(journal);
                    }
                }
                Err(error) => {
                    log::warn!("email delete: experiences cascade failed: {error}");
                    self.skipped.borrow_mut().insert("experiences".to_owned());
                    done = Err(EmailDeleteError::Failed(format!(
                        "experiences weren't cut: {error}"
                    )));
                }
            }
        }
        // Again, for what went to the trash meanwhile, and now that it's known what is left.
        if let Err(error) = tell_copies(&removed_activities) {
            done = Err(error);
        }

        let search = self.refresh_search(journal);
        done.map(|()| search)
    }

    /// Re-derive activities on `(day, facet)` for immediate email deletion,
    /// handling both completely removed segments and edited-in-place segments
    /// whose `sense.json` was invalidated.
    ///
    /// Returns `(kept_activity_ids, removed_(stream, activity_id))`, or why the day
    /// couldn't be saved for now, with nothing of it changed.
    fn remake_for_email_purge(
        &self,
        journal: &Path,
        day: &str,
        facet: &str,
        ids: &BTreeSet<String>,
        edited_for_day: &BTreeSet<(String, String)>,
    ) -> Result<RemadeDay, (solstone_core_facets::Unsaved, String)> {
        // Whatever a row says it was before, it said before this.
        let ever = jiff::Timestamp::MAX;
        let mut gone: Vec<(String, String)> = Vec::new();
        let remade = solstone_core_facets::remake_activity_day(journal, facet, day, |rows| {
            let mut next = Vec::with_capacity(rows.len());
            let mut kept = Vec::new();
            let mut changed = false;

            for row in rows {
                let id = record_id(row).to_owned();
                if !ids.contains(&id) {
                    next.push(row.clone());
                    continue;
                }
                let stream = solstone_core_segment::effective_activity_stream(journal, day, row)
                    .unwrap_or("import.email")
                    .to_owned();
                let segs = segments_of(row);
                let touches_edited = segs
                    .iter()
                    .any(|key| edited_for_day.contains(&(stream.clone(), key.clone())));

                if !touches_edited || row.get("source").and_then(Value::as_str) == Some("user") {
                    match rederive_with_facet(journal, day, Some(facet), row, false) {
                        Rederived::Unchanged => {
                            let mut updated = row.clone();
                            if drop_old_words(&mut updated, ever) {
                                changed = true;
                            }
                            next.push(updated);
                            kept.push(id);
                        }
                        Rederived::Changed(mut record) => {
                            let _ = drop_old_words(&mut record, ever);
                            changed = true;
                            next.push(record);
                            kept.push(id);
                        }
                        Rederived::Removed => {
                            changed = true;
                            gone.push((stream, id));
                        }
                    }
                    continue;
                }

                // System activity spanning one or more edited live segments whose
                // `sense.json` was invalidated: probe only the untouched live
                // segments so stale `description`/`active_entities` from deleted
                // email text can never linger.
                let surviving_live: Vec<String> = segs
                    .iter()
                    .filter(|key| solstone_core_segment::segment_live(journal, day, &stream, key))
                    .cloned()
                    .collect();
                let untouched_live: Vec<String> = surviving_live
                    .iter()
                    .filter(|key| !edited_for_day.contains(&(stream.clone(), (*key).clone())))
                    .cloned()
                    .collect();

                if untouched_live.is_empty() {
                    changed = true;
                    gone.push((stream, id));
                    continue;
                }

                let mut probe = row.clone();
                probe.insert("segments".into(), Value::from(untouched_live));
                match rederive_with_facet(journal, day, Some(facet), &probe, true) {
                    Rederived::Changed(mut rebuilt) => {
                        rebuilt.insert("segments".into(), Value::from(surviving_live));
                        let _ = drop_old_words(&mut rebuilt, ever);
                        changed = true;
                        next.push(rebuilt);
                        kept.push(id);
                    }
                    Rederived::Unchanged => {
                        let mut updated = row.clone();
                        updated.insert("segments".into(), Value::from(surviving_live));
                        let _ = drop_old_words(&mut updated, ever);
                        changed = true;
                        next.push(updated);
                        kept.push(id);
                    }
                    Rederived::Removed => {
                        changed = true;
                        gone.push((stream, id));
                    }
                }
            }
            (changed.then_some(next), kept)
        });

        let kept = match remade {
            Ok(Some(kept)) => kept,
            Ok(None) => Vec::new(),
            Err(error) => {
                log::warn!("email delete: activities of {facet} on {day} not re-made: {error}");
                self.skipped.borrow_mut().insert(format!("{day}/{facet}"));
                return match error.unsaved() {
                    Some(unsaved) => Err((unsaved, format!("activities of {facet}: {error}"))),
                    None => Ok((Vec::new(), Vec::new())),
                };
            }
        };

        let folder = format!("facets/{facet}/activities/{day}");
        for (_, id) in &gone {
            let outputs = journal.join(&folder).join(id);
            if let Err(error) = std::fs::remove_dir_all(&outputs)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                log::warn!("email delete: outputs of {id} not removed: {error}");
            }
            self.touch(journal, format!("{folder}/{id}"));
        }
        for id in &kept {
            let outputs = journal.join(&folder).join(id);
            if outputs.is_dir()
                && let Err(error) = std::fs::remove_dir_all(&outputs)
            {
                log::warn!("email delete: outputs of {id} not removed: {error}");
            }
            self.touch(journal, format!("{folder}/{id}"));
        }
        self.touch(journal, format!("{folder}.jsonl"));
        Ok((kept, gone))
    }
}

/// The activities of a day that stay, and the stream and id of each one that goes.
type RemadeDay = (Vec<String>, Vec<(String, String)>);

/// Drop, from every edit made before `before`, the values it records the
/// fields held just before: they can hold what a model wrote from a recording
/// now erased. What the edit set stays, so the correction stays; its undo
/// then says it can't be undone. Whether anything changed.
fn drop_old_words(record: &mut Map<String, Value>, before: jiff::Timestamp) -> bool {
    // The owner's own record holds no model words.
    if record.get("source").and_then(Value::as_str) == Some("user") {
        return false;
    }
    let Some(Value::Array(edits)) = record.get_mut("edits") else {
        return false;
    };
    let mut changed = false;
    for edit in edits.iter_mut().filter_map(Value::as_object_mut) {
        // Only an edit known to be after the delete keeps them; a time that
        // can't be read counts as before, the safe side for an erase.
        let earlier = !edit
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(|at| solstone_core_time::parse_rfc3339(at).ok())
            .is_some_and(|at| at.timestamp() > before);
        if earlier && edit.remove(solstone_core_facets::EDIT_BEFORE).is_some() {
            changed = true;
        }
    }
    changed
}

/// A copy the trash kept, with nothing in it when there is none or it can't be read,
/// which `failed` is told.
fn read_copy<T: Default + serde::de::DeserializeOwned>(
    name: &str,
    bytes: Option<Vec<u8>>,
    failed: &mut Vec<String>,
) -> T {
    bytes
        .map(|bytes| serde_json::from_slice(&bytes))
        .transpose()
        .unwrap_or_else(|error| {
            failed.push(format!("{name} can't be read: {error}"));
            None
        })
        .unwrap_or_default()
}

impl MadeFrom for MadeFromIt {
    fn before_delete(&self, journal: &Path) {
        self.experience_days.borrow_mut().read_ahead(journal);
    }

    fn recordings_erased(
        &self,
        journal: &Path,
        item: &Item,
        segments: &[Target],
    ) -> Result<(), String> {
        // Permanently scrub erased still coordinates from activity `media` and
        // `media_corrections` BEFORE the `KEPT` early return, because a photo or
        // screenshot may have no standalone activity snapshot yet still be linked
        // across streams (including distant `material_reviewed` / `upload_fallback` links).
        let mut failed = Vec::new();
        let erased_coords: Vec<(String, String, String)> = segments
            .iter()
            .map(|t| (t.day.clone(), t.stream.clone(), t.dir.clone()))
            .collect();
        if let Some(group) = self.erased_media.borrow_mut().as_mut() {
            group.extend(erased_coords);
        } else if let Err(error) = self.scrub_media(journal, &erased_coords) {
            failed.push(format!("media scrub: {error}"));
        }
        let receipt_store =
            solstone_core_segment::photo_receipt::JournalPhotoReceiptStore::new(journal);
        for target in segments {
            let coord = solstone_core_segment::photo_receipt::PhotoSegmentCoordinate {
                day: target.day.clone(),
                stream: target.stream.clone(),
                segment: target.dir.clone(),
            };
            let rel = solstone_core_retention::layout::segment_rel(
                &target.day,
                &target.stream,
                &target.dir,
            );
            let held = solstone_core_trash::held_file(journal, &item.id, &rel)
                .map_err(|e| e.to_string())?;
            if !photo_receipts_possible(journal, &coord, Some(&held))? {
                continue;
            }
            if let Err(error) = receipt_store.mark_owner_suppressed(
                &solstone_core_segment::photo_receipt::PhotoSuppressionTarget::Segment(coord),
            ) {
                failed.push(format!("photo receipt suppression: {error}"));
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(failed.join(", "))
        }
    }

    fn forget_recordings(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let Some(before) = item.trashed_at() else {
            return Ok(());
        };
        let mut failed = Vec::new();
        let mut copy = |name| match solstone_core_trash::kept(journal, &item.id, name) {
            Ok(bytes) => bytes,
            Err(error) => {
                failed.push(format!("{name}: {error}"));
                None
            }
        };
        let (activities, experiences) = (copy(KEPT), copy(KEPT_EXPERIENCES));
        if activities.is_none() && experiences.is_none() && failed.is_empty() {
            return Ok(());
        }
        // These copies are all that says where to look, and they go with the item. So what
        // can't be saved yet keeps the item, and what can't be read doesn't: a damaged file
        // would keep it for ever.
        let busy = || Err(solstone_core_retention::let_go::RECORDING_BUSY.to_owned());
        let mut unsaved = Vec::new();
        let _hold = match solstone_core_facets::hold_facet_trust_lock(journal) {
            Ok(hold) => hold,
            Err(solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_journal_io::LockError::Timeout(_),
            )) => return busy(),
            Err(error) => return Err(format!("its history can't be changed yet: {error}")),
        };
        let kept: Kept = read_copy(KEPT, activities, &mut failed);
        let mut by_place = BTreeMap::<(String, String), BTreeSet<String>>::new();
        for record in &kept.records {
            by_place
                .entry((record.day.clone(), record.facet.clone()))
                .or_default()
                .insert(record_id(&record.record).to_owned());
        }
        for ((day, facet), ids) in by_place {
            let result = solstone_core_facets::remake_activity_day(journal, &facet, &day, |rows| {
                let mut next = rows.to_vec();
                let mut changed = false;
                for row in next.iter_mut().filter(|row| ids.contains(record_id(row))) {
                    changed |= drop_old_words(row, before);
                }
                (changed.then_some(next), changed)
            });
            match result {
                Ok(Some(true)) => {
                    self.touch(journal, format!("facets/{facet}/activities/{day}.jsonl"))
                }
                Ok(_) => {}
                Err(error) => match error.unsaved() {
                    Some(solstone_core_facets::Unsaved::Busy) => return busy(),
                    Some(solstone_core_facets::Unsaved::Failed) => {
                        unsaved.push(format!("{day}/{facet}: {error}"));
                    }
                    None => failed.push(format!("{day}/{facet}: {error}")),
                },
            }
        }
        let kept: KeptExperiences = read_copy(KEPT_EXPERIENCES, experiences, &mut failed);
        let (changed, stay) = solstone_core_facets::scrub_experience_edit_befores(
            journal,
            &kept.records,
            &solstone_core_time::utc_z(before, solstone_core_time::Precision::Secs),
        );
        for path in changed {
            self.touch(journal, path);
        }
        for (place, error) in stay {
            match error.unsaved() {
                Some(solstone_core_facets::Unsaved::Busy) => return busy(),
                Some(solstone_core_facets::Unsaved::Failed) => {
                    unsaved.push(format!("{place}: {error}"));
                }
                None => failed.push(format!("{place}: {error}")),
            }
        }
        if !failed.is_empty() {
            log::warn!(
                "trash item {}: old words in what was made from it stay: {}",
                item.id,
                failed.join(", ")
            );
        }
        if unsaved.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "its history can't be changed yet: {}",
                unsaved.join(", ")
            ))
        }
    }

    fn recordings_changed(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        segments: &[Target],
    ) -> Result<(), String> {
        match change {
            Change::Detached => {
                crate::folder_erasure::remember(journal, item, segments)?;
                for target in segments {
                    let rel = solstone_core_retention::layout::segment_rel(
                        &target.day,
                        &target.stream,
                        &target.dir,
                    );
                    let held = solstone_core_trash::held_file(journal, &item.id, &rel).ok();
                    let coord = solstone_core_segment::photo_receipt::PhotoSegmentCoordinate {
                        day: target.day.clone(),
                        stream: target.stream.clone(),
                        segment: target.dir.clone(),
                    };
                    suppress_segment_photo_receipts(journal, &coord, held.as_deref())?;
                }
            }
            Change::Attached => {
                crate::folder_erasure::recover(journal, item)?;
                let receipt_store =
                    solstone_core_segment::photo_receipt::JournalPhotoReceiptStore::new(journal);
                for target in segments {
                    let rel = solstone_core_retention::layout::segment_rel(
                        &target.day,
                        &target.stream,
                        &target.dir,
                    );
                    let live_dir = journal.join(&rel);
                    if matches!(
                        solstone_core_segment::owner_deletion_state(&live_dir),
                        Ok(solstone_core_segment::OwnerDeletionState::Live)
                    ) {
                        let coord = solstone_core_segment::photo_receipt::PhotoSegmentCoordinate {
                            day: target.day.clone(),
                            stream: target.stream.clone(),
                            segment: target.dir.clone(),
                        };
                        if !photo_receipts_possible(journal, &coord, Some(&live_dir))? {
                            continue;
                        }
                        receipt_store
                            .clear_owner_suppressed_for_recovered_segment(&coord)
                            .map_err(|error| error.to_string())?;
                    }
                }
            }
        }
        // An agent's memory: the names found in it leave with it and come
        // back on recover, as any recording's do. Nothing else made from it
        // is re-made, and its dialog says summaries stay.
        if matches!(item.unit, solstone_core_removals::Unit::Memory { .. }) {
            let result = match change {
                Change::Detached => self.take_detections(journal, item, &origins_by_day(segments)),
                Change::Attached => self.put_back_detections(journal, item),
            };
            if let Err(error) = result {
                log::warn!("trash: what a memory found stays: {error}");
                self.skipped.borrow_mut().insert("detections".to_owned());
            }
            return Ok(());
        }
        // Nothing this handles is made from body data: a briefing never
        // reads it, and its records are read from the windows themselves.
        let segments = segments
            .iter()
            .filter(|target| !crate::body_trash::is_body_stream(&target.stream))
            .cloned()
            .collect::<Vec<_>>();
        let days = by_day(&segments);
        if days.is_empty() {
            return Ok(());
        }
        let now_ms = jiff::Timestamp::now().as_millisecond();
        for target in &segments {
            let is_still_stream = matches!(
                target.stream.as_str(),
                "photos" | "import.image" | solstone_core_format::screenshots::SCREENSHOTS_SOURCE
            )
                || solstone_core_format::screenshots::is_screenshots_stream_name(&target.stream)
                || solstone_core_segment::is_screenshots_stream(journal, &target.stream);
            for affected_day in solstone_core_segment::visual_still::affected_days_for_segment(
                &target.day,
                &target.dir,
            ) {
                if !is_still_stream
                    && !solstone_core_segment::visual_still::window_has_ready_visual_still(
                        journal,
                        &affected_day,
                    )
                {
                    continue;
                }
                let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                    journal,
                    &affected_day,
                    now_ms,
                    false,
                    "recording_changed",
                );
            }
        }
        let origins = origins_by_day(&segments);
        let voices = voice_recordings(&days);
        // Voice discovery's groups point into the voices that moved: they're
        // found again from what's there, as after a wipe.
        if let Err(error) = solstone_core_speaker_resolve::discovery_scan::clear_discovery_cache(
            journal,
            &|| Ok(()),
        ) {
            log::warn!("trash: voice groups weren't cleared: {error}");
        }
        // The recording's own entries leave (or come back) with the same
        // refresh, not only when the queued drain reaches them.
        for target in &segments {
            let segment = solstone_core_retention::layout::segment_rel(
                &target.day,
                &target.stream,
                &target.dir,
            );
            self.touch(journal, segment);
        }
        let operation = operation(item, change);
        let places = Places::new(journal, Some(&item.id), &self.recovering);
        let mut by_place =
            BTreeMap::<(String, String), (BTreeSet<String>, Vec<Map<String, Value>>)>::new();
        match change {
            Change::Detached => {
                let streamless_days = streamless_keys_by_day(journal, item, &segments)?;
                // Kept once: a re-run after a stop keeps the first copy, taken
                // before anything was re-made.
                if solstone_core_trash::kept(journal, &item.id, KEPT)
                    .map_err(|error| error.to_string())?
                    .is_none()
                {
                    let records = self.records_over(journal, &days, Some(&streamless_days))?;
                    let bytes = serde_json::to_vec(&Kept {
                        version: 1,
                        records,
                    })
                    .map_err(|error| error.to_string())?;
                    solstone_core_trash::keep(journal, &item.id, KEPT, &bytes)
                        .map_err(|error| format!("what was made from it wasn't kept: {error}"))?;
                }
                // Reported, never a failed change, as the ask: a damaged store
                // would otherwise hold every delete part-way in. Nothing is
                // taken that wasn't kept first.
                if let Err(error) = self.take_detections(journal, item, &origins) {
                    log::warn!("trash: what its recordings found stays: {error}");
                    self.skipped.borrow_mut().insert("detections".to_owned());
                }
                if let Err(error) = self.take_voices(journal, item, &voices) {
                    log::warn!("trash: the voices drawn from its recordings stay: {error}");
                    self.skipped.borrow_mut().insert("voices".to_owned());
                }
                for record in self.records_over(journal, &days, Some(&streamless_days))? {
                    by_place
                        .entry((record.day, record.facet))
                        .or_default()
                        .0
                        .insert(record_id(&record.record).to_owned());
                }
            }
            Change::Attached => {
                if let Err(error) = self.put_back_voices(journal, item) {
                    log::warn!("trash: the voices kept with it weren't put back: {error}");
                    self.skipped.borrow_mut().insert("voices".to_owned());
                }
                if let Err(error) = self.put_back_detections(journal, item) {
                    log::warn!("trash: what it found wasn't put back: {error}");
                    self.skipped.borrow_mut().insert("detections".to_owned());
                }
                let kept = solstone_core_trash::kept(journal, &item.id, KEPT)
                    .map_err(|error| error.to_string())?;
                if let Some(bytes) = kept {
                    let kept: Kept = serde_json::from_slice(&bytes)
                        .map_err(|error| format!("what was kept is unreadable: {error}"))?;
                    for mut record in kept.records {
                        // The row was over every recording it names when it was
                        // kept, so each of its old values can be from any.
                        if places.row_lost_one(&record.day, &record.record) {
                            drop_old_words(&mut record.record, jiff::Timestamp::MAX);
                        }
                        let place = by_place.entry((record.day, record.facet)).or_default();
                        place.0.insert(record_id(&record.record).to_owned());
                        place.1.push(record.record);
                    }
                }
            }
        }
        let mut asked = BTreeMap::<String, Vec<AskedActivity>>::new();
        for ((day, facet), (ids, returned)) in &by_place {
            for activity in self.remake(journal, day, facet, ids, returned) {
                asked.entry(day.clone()).or_default().push(AskedActivity {
                    facet: facet.clone(),
                    activity,
                });
            }
        }
        for day in days.keys() {
            let activities = asked.remove(day).unwrap_or_default();
            // Reported, never a failed change: a damaged store would otherwise
            // hold every delete part-way in.
            if activities.is_empty()
                && let Some(group) = self.grouped.borrow_mut().as_mut()
            {
                group.push(owner_ask::TrashAsk {
                    day: day.clone(),
                    operation: operation.clone(),
                    item: item.id.clone(),
                    now_ms: jiff::Timestamp::now().as_millisecond(),
                });
                continue;
            }
            if let Err(error) = self.ask(journal, day, &operation, &item.id, &activities) {
                log::warn!("trash: {day}: {error}");
                self.skipped.borrow_mut().insert(format!("{day}/ask"));
            }
            self.touch_day(journal, day);
        }
        // Cascade trash detach/attach onto derived facet Experiences and enqueue
        // experience_compose via OwnerAsk for any surviving Experience whose span changed.
        match change {
            Change::Detached => {
                let removed_segments: Vec<(String, String, String)> = segments
                    .iter()
                    .map(|target| {
                        let seg_key = solstone_core_format::segment::segment_key(&target.dir)
                            .unwrap_or_else(|| target.dir.clone());
                        (target.day.clone(), target.stream.clone(), seg_key)
                    })
                    .collect();
                let now_iso = solstone_core_time::utc_z(
                    jiff::Timestamp::now(),
                    solstone_core_time::Precision::Secs,
                );
                // Every row over the removed span, from the copy kept before
                // anything was re-made: a re-run after a stop finds those rows
                // already narrowed, so `records_over` alone would miss them.
                let mut touched: BTreeSet<(String, String, String)> = by_place
                    .iter()
                    .flat_map(|((day, facet), (ids, _))| {
                        ids.iter()
                            .map(move |id| (day.clone(), facet.clone(), id.clone()))
                    })
                    .collect();
                if let Ok(Some(bytes)) = solstone_core_trash::kept(journal, &item.id, KEPT)
                    && let Ok(kept) = serde_json::from_slice::<Kept>(&bytes)
                {
                    touched.extend(kept.records.iter().map(|record| {
                        (
                            record.day.clone(),
                            record.facet.clone(),
                            record_id(&record.record).to_owned(),
                        )
                    }));
                }
                let touched: Vec<(String, String, String)> = touched.into_iter().collect();
                match solstone_core_facets::cascade_experiences_for_removed_segments(
                    journal,
                    &removed_segments,
                    &[],
                    &touched,
                    solstone_core_facets::CutBy::Trash(&item.id),
                    &mut self.experience_days.borrow_mut(),
                    &now_iso,
                ) {
                    Ok(cascade) => {
                        if !cascade.failed.is_empty() {
                            log::warn!(
                                "trash item {}: experiences not all cut: {}",
                                item.id,
                                cascade.failed.join(", ")
                            );
                            self.skipped.borrow_mut().insert("experiences".to_owned());
                        }
                        if !cascade.snapshots.is_empty()
                            && let Err(error) =
                                self.keep_experiences(journal, item, &segments, cascade.snapshots)
                        {
                            log::warn!("trash: experiences snapshot wasn't kept: {error}");
                        }
                        let experiences_changed = !cascade.changed_files.is_empty();
                        for path in cascade.changed_files {
                            self.touch(journal, path);
                        }
                        let mut by_day = BTreeMap::<String, Vec<AskedExperience>>::new();
                        for (facet, anchor_day, experience_id) in cascade.recompose {
                            by_day
                                .entry(anchor_day.clone())
                                .or_default()
                                .push(AskedExperience {
                                    facet,
                                    anchor_day,
                                    experience_id,
                                });
                        }
                        let cause = format!("{}{operation}", owner_ask::TRASH_CAUSE);
                        let now_ms = jiff::Timestamp::now().as_millisecond();
                        for (day, exps) in by_day {
                            if let Err(error) = owner_ask::record_experiences(
                                journal,
                                &day,
                                &exps,
                                Some(&cause),
                                now_ms,
                            ) {
                                log::warn!("trash: experience ask failed for {day}: {error}");
                            }
                        }
                        if experiences_changed {
                            solstone_core_facets::wake_experience_shares(journal);
                        }
                    }
                    Err(error) => {
                        log::warn!("trash: experiences cascade failed: {error}");
                        self.skipped.borrow_mut().insert("experiences".to_owned());
                    }
                }
            }
            Change::Attached => {
                if let Ok(Some(bytes)) =
                    solstone_core_trash::kept(journal, &item.id, KEPT_EXPERIENCES)
                    && let Ok(kept_exps) = serde_json::from_slice::<KeptExperiences>(&bytes)
                {
                    let sources = read_sources(&bytes);
                    if sources.damaged {
                        log::warn!(
                            "trash item {}: what its experiences were made from can't all be read",
                            item.id
                        );
                        self.skipped.borrow_mut().insert("experiences".to_owned());
                    }
                    // Looked up before the Experiences are held: it reads folders.
                    let copies = losses(&places, kept_exps.records, &sources);
                    let returning = by_place
                        .iter()
                        .flat_map(|((day, facet), (ids, _))| {
                            ids.iter()
                                .map(|id| (day.clone(), facet.clone(), id.clone()))
                        })
                        .collect();
                    match solstone_core_facets::restore_experiences_snapshot(
                        journal,
                        &copies,
                        &returning,
                        &item.id,
                        &solstone_core_time::utc_z(
                            jiff::Timestamp::now(),
                            solstone_core_time::Precision::Secs,
                        ),
                    ) {
                        Ok((recompose, changed_files)) => {
                            for path in changed_files {
                                self.touch(journal, path);
                            }
                            let mut by_day = BTreeMap::<String, Vec<AskedExperience>>::new();
                            for (facet, anchor_day, experience_id) in recompose {
                                by_day.entry(anchor_day.clone()).or_default().push(
                                    AskedExperience {
                                        facet,
                                        anchor_day,
                                        experience_id,
                                    },
                                );
                            }
                            let cause = format!("{}{operation}", owner_ask::TRASH_CAUSE);
                            let now_ms = jiff::Timestamp::now().as_millisecond();
                            for (day, exps) in by_day {
                                if let Err(error) = owner_ask::record_experiences(
                                    journal,
                                    &day,
                                    &exps,
                                    Some(&cause),
                                    now_ms,
                                ) {
                                    log::warn!(
                                        "trash: experience restore ask failed for {day}: {error}"
                                    );
                                }
                            }
                        }
                        Err(error) => {
                            log::warn!("trash: experiences weren't restored: {error}");
                            self.skipped.borrow_mut().insert("experiences".to_owned());
                        }
                    }
                }
            }
        }
        for place in places.damaged_markers() {
            log::warn!("trash: whether {place} was deleted can't be read; what it said stays");
            self.skipped.borrow_mut().insert(place);
        }
        Ok(())
    }
}

fn folder_photo_source(journal: &Path, stream: &str, dir: &Path) -> Result<bool, String> {
    use solstone_core_format::folder::{FOLDER_ACTIVITY_FILE, is_folder_source_name};
    Ok(is_folder_source_name(stream)
        || stream
            .split_once("_folder_")
            .is_some_and(|(_, hash)| is_folder_source_name(&format!("folder_{hash}")))
        || solstone_core_segment::is_folder_stream(journal, stream)
        || dir
            .join("talents")
            .join(FOLDER_ACTIVITY_FILE)
            .try_exists()
            .map_err(|e| e.to_string())?)
}

fn photo_receipts_possible(
    journal: &Path,
    coord: &solstone_core_segment::photo_receipt::PhotoSegmentCoordinate,
    dir: Option<&Path>,
) -> Result<bool, String> {
    use solstone_core_format::content::{IMAGE_META_FILENAME, PHOTO_OBSERVATION_FILENAME};
    let Some(dir) = dir else { return Ok(true) };
    if matches!(coord.stream.as_str(), "photos" | "import.image")
        || folder_photo_source(journal, &coord.stream, dir)?
    {
        return Ok(true);
    }
    // Skip legacy discovery only for a known recording with no photo
    // artifacts. A missing or incomplete folder still needs the full check.
    let files = match std::fs::read_dir(dir) {
        Ok(files) => files,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(e.to_string()),
    };
    let mut audio = false;
    for file in files {
        let file = file.map_err(|e| e.to_string())?;
        let name = file.file_name();
        let Some(name) = name.to_str() else {
            return Ok(true);
        };
        if matches!(name, IMAGE_META_FILENAME | PHOTO_OBSERVATION_FILENAME)
            || name.starts_with("photo_")
            || name.starts_with("original.")
            || solstone_core_segment::photo_observation::is_retained_original_filename(name)
            || name.starts_with("library_photo")
        {
            return Ok(true);
        }
        if name.ends_with(".flac") && file.file_type().map_err(|e| e.to_string())?.is_file() {
            audio = true;
        }
    }
    if !audio {
        return Ok(true);
    }
    solstone_core_segment::photo_receipt::JournalPhotoReceiptStore::new(journal)
        .has_segment_index(coord)
        .map_err(|error| error.to_string())
}

pub(crate) fn check_photo_claims(journal: &Path, item: &Item, erase: bool) -> Result<(), String> {
    let mut others = None;
    for rel in &item.paths {
        let parts: Vec<_> = rel.split('/').collect();
        if !matches!(parts.as_slice(), ["chronicle", _, "import.image", _]) {
            continue;
        }
        if others.is_none() {
            others = Some(
                solstone_core_trash::claimed_paths(journal, &item.id).map_err(|e| e.to_string())?,
            );
        }
        if others.as_ref().is_some_and(|paths| paths.contains(rel)) {
            return Err("another item holds this photo".into());
        }
        let dir = journal.join(rel);
        match std::fs::read(dir.join("tombstone.json")) {
            Ok(bytes) => {
                let marker: serde_json::Value =
                    serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                if marker["cid"].as_str() != Some(item.id.as_str()) {
                    return Err("the photo removal record has changed".into());
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
        // Recovery can overwrite a newer arrival. Erasing a held copy
        // cannot scrub the links of that arrival.
        if erase
            && dir.try_exists().map_err(|e| e.to_string())?
            && solstone_core_segment::owner_deletion_state(&dir).map_err(|e| e.to_string())?
                != solstone_core_segment::OwnerDeletionState::Deleted
        {
            return Err("a newer photo occupies this recording's place".to_owned());
        }
    }
    Ok(())
}

/// Mark durable photo receipts for `coord` as owner-suppressed, falling back
/// to extracting legacy pre-upgrade aliases or verified original bytes from
/// `held_dir` when no receipt was indexed yet.
pub(crate) fn suppress_segment_photo_receipts(
    journal: &Path,
    coord: &solstone_core_segment::photo_receipt::PhotoSegmentCoordinate,
    held_dir: Option<&Path>,
) -> Result<(), String> {
    use solstone_core_segment::photo_receipt::{
        JournalPhotoReceiptStore, PhotoReceiptStore, PhotoSuppressionTarget, ReceiptAliasKey,
    };

    if !photo_receipts_possible(journal, coord, held_dir)? {
        return Ok(());
    }
    let store = JournalPhotoReceiptStore::new(journal);
    let updated = store
        .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord.clone()))
        .map_err(|error| error.to_string())?;
    if updated > 0 {
        return Ok(());
    }
    let Some(dir) = held_dir.filter(|path| path.is_dir()) else {
        return Ok(());
    };

    let mut aliases = Vec::new();
    let mut asset_id: Option<String> = None;
    let mut cloud_id: Option<String> = None;
    let mut is_non_default_collection = false;

    let obs = solstone_core_segment::photo_observation::read_photo_observation(dir);
    if let Some(ref obs) = obs
        && let Some(aid) = obs
            .source
            .asset_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        asset_id = Some(aid.to_owned());
    }
    if let Ok(bytes) = std::fs::read(dir.join(solstone_core_format::content::IMAGE_META_FILENAME))
        && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&bytes)
    {
        if val
            .get("collection_hash")
            .and_then(serde_json::Value::as_str)
            .is_some()
        {
            is_non_default_collection = true;
        }
        if asset_id.is_none() && !is_non_default_collection {
            asset_id = val
                .get("asset_id")
                .or_else(|| val.get("source_asset_id"))
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
        }
        cloud_id = val
            .get("cloud_id")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
    }

    if !is_non_default_collection && let Some(aid) = asset_id {
        aliases.push(ReceiptAliasKey::LegacyLibraryAsset { local_id: aid });
    }
    if let Some(cid) = cloud_id {
        aliases.push(ReceiptAliasKey::AppleCloud { cloud_id: cid });
    }

    let verified_originals = legacy_verified_originals_in_dir(journal, coord, dir, obs.as_ref())?;
    if aliases.is_empty() && verified_originals.is_empty() {
        return Ok(());
    }
    let now = solstone_core_time::utc_rfc3339(jiff::Timestamp::now());
    if verified_originals.is_empty() {
        store
            .suppress_legacy_segment_identities(coord, &aliases, None, &now)
            .map(|_| ())
            .map_err(|error| error.to_string())?;
    } else {
        for (idx, orig) in verified_originals.iter().enumerate() {
            let alias_slice: &[ReceiptAliasKey] = if idx == 0 { &aliases } else { &[] };
            store
                .suppress_legacy_segment_identities(coord, alias_slice, Some(orig), &now)
                .map(|_| ())
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn legacy_verified_originals_in_dir(
    journal: &Path,
    coord: &solstone_core_segment::photo_receipt::PhotoSegmentCoordinate,
    dir: &Path,
    obs: Option<&solstone_core_segment::photo_observation::PhotoObservation>,
) -> Result<Vec<solstone_core_segment::photo_receipt::OriginalDigest>, String> {
    use sha2::{Digest, Sha256};
    use solstone_core_segment::photo_observation::{
        find_photo_original_name, is_retained_original_filename, is_safe_photo_selector,
    };
    use solstone_core_segment::photo_receipt::{OriginalDigest, OriginalDigestTrust};

    let mut candidate_names = Vec::new();
    if let Some(sel) = obs
        .and_then(|o| o.source.retained_original_selector.as_deref())
        .filter(|s| is_safe_photo_selector(s) && is_retained_original_filename(s))
        && dir.join(sel).is_file()
    {
        candidate_names.push(sel.to_owned());
    } else {
        let mut found_retained = None;
        for entry in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            if let Some(name) = entry.file_name().to_str()
                && is_retained_original_filename(name)
                && entry.path().is_file()
            {
                found_retained = Some(name.to_owned());
                break;
            }
        }
        if let Some(retained) = found_retained {
            candidate_names.push(retained);
        } else if coord.stream == "import.image" {
            if let Some(name) = find_photo_original_name(dir).filter(|name| {
                !name.starts_with("original.screenshot.") && name != "image_source.json"
            }) {
                candidate_names.push(name);
            }
        } else if folder_photo_source(journal, &coord.stream, dir)? {
            let mut folder_photos: Vec<String> = Vec::new();
            for entry in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
                let entry = entry.map_err(|error| error.to_string())?;
                if let Some(name) = entry.file_name().to_str() {
                    let lower = name.to_ascii_lowercase();
                    let is_photo_ext = lower.rsplit_once('.').is_some_and(|(_, ext)| {
                        matches!(
                            ext,
                            "jpg" | "jpeg" | "png" | "webp" | "gif" | "heic" | "heif"
                        )
                    });
                    if lower.starts_with("photo_") && is_photo_ext && entry.path().is_file() {
                        folder_photos.push(name.to_owned());
                    }
                }
            }
            folder_photos.sort();
            candidate_names.extend(folder_photos);
        }
    }

    let mut digests = Vec::with_capacity(candidate_names.len());
    for filename in candidate_names {
        let bytes = std::fs::read(dir.join(&filename)).map_err(|error| error.to_string())?;
        let sha256 = format!("{:x}", Sha256::digest(&bytes));
        digests.push(OriginalDigest {
            sha256,
            bytes: Some(bytes.len() as u64),
            trust: OriginalDigestTrust::JournalVerifiedOriginal,
        });
    }
    Ok(digests)
}

#[cfg(test)]
#[path = "made_from_tests.rs"]
mod tests;
