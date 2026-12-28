// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The same source-derived prerequisites for discovery and daily-only execution.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{DaySegment, SegmentIdentity, SegmentProgress};

fn directory(journal: &Path, day: &str, segment: &DaySegment) -> PathBuf {
    match segment.stream_layout {
        solstone_core_journal_io::SegmentLayout::Direct => {
            journal.join("chronicle").join(day).join(&segment.key)
        }
        solstone_core_journal_io::SegmentLayout::Named => journal
            .join("chronicle")
            .join(day)
            .join(&segment.stream)
            .join(&segment.key),
    }
}

/// How far a segment's work has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentReadiness {
    /// Its thinking covers its input and its saved outputs are published.
    Ready,
    /// Its thinking covers its input; only the publication of its saved
    /// outputs is owed, which needs no model call.
    Unpublished,
    /// Its input is still being sensed or its thinking is not current.
    Owed,
}

#[derive(Debug)]
pub enum ReadinessError {
    Health(crate::HealthError),
    Retry(solstone_core_system::work_retry::ReadFailure),
    UnreadableProgress,
    Source(String),
}
impl From<String> for ReadinessError {
    fn from(detail: String) -> Self {
        Self::Source(detail)
    }
}
impl ReadinessError {
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Health(error) => error.render(locale),
            Self::Retry(error) => error.render(locale),
            Self::UnreadableProgress => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.think.health.progress.unreadable",
                &[],
            ),
            Self::Source(detail) => detail.clone(),
        }
    }
}

pub fn segment_readiness(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<SegmentReadiness, String> {
    segment_readiness_typed(journal, day, segment, progress)
        .map_err(|e| e.render(solstone_core_cli_copy::ENGLISH))
}

fn segment_readiness_typed(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<SegmentReadiness, ReadinessError> {
    if segment.stream == "mcp.agent" {
        return Ok(SegmentReadiness::Ready);
    }
    if !crate::segment_requires_processing(&segment.clone().into()) {
        return Ok(SegmentReadiness::Ready);
    }
    let directory = directory(journal, day, segment);
    let newest = crate::newest_segment_input_ms(&directory).map_err(ReadinessError::Health)?;
    if segment
        .data_state
        .0
        .get("transaction")
        .is_some_and(|state| state != "analyzed")
        || !crate::segment_fully_sensed(&segment.data_state)
        || !crate::segment_thinking_is_current(
            crate::lookup_segment_progress(progress, &segment.stream, &segment.key),
            newest,
        )
    {
        return Ok(SegmentReadiness::Owed);
    }
    Ok(
        if solstone_core_system::segment_publication::is_current(journal, &directory, newest)? {
            SegmentReadiness::Ready
        } else {
            SegmentReadiness::Unpublished
        },
    )
}

/// Whether a segment's thinking already covers its input while its saved
/// outputs are not yet published, whatever its media's state. A segment
/// repair publishes them even when Sense has nothing left to process there.
pub fn segment_publication_behind(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<bool, String> {
    let directory = directory(journal, day, segment);
    let newest = crate::newest_segment_input_ms(&directory)
        .map_err(|error| error.render(solstone_core_cli_copy::ENGLISH))?;
    Ok(crate::segment_thinking_is_current(
        crate::lookup_segment_progress(progress, &segment.stream, &segment.key),
        newest,
    ) && !solstone_core_system::segment_publication::is_current(journal, &directory, newest)?)
}

pub fn segment_work_ready(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<bool, String> {
    Ok(segment_readiness(journal, day, segment, progress)? == SegmentReadiness::Ready)
}

/// A day whose set-aside recordings are at most 1/20 of its recorded time is
/// effectively complete, so its daily work runs without them. When the held
/// work later finishes, its outputs change the day's evidence, and the day's
/// outputs are made again.
pub const SET_ASIDE_CLOSE_SHARE: u64 = 20;

/// How much of a day's recorded time a segment is, or `None` for one that
/// recorded nothing: an agent's reads, and a watched folder's activity with
/// nothing beside it to process.
pub fn segment_recorded_seconds(segment: &DaySegment) -> Option<u64> {
    let recorded = segment.stream != "mcp.agent"
        && (crate::segment_requires_processing(&segment.clone().into())
            || !segment.data_state.0.contains_key("folder_activity"));
    recorded.then(|| segment_seconds(&segment.key))
}

/// A segment's recorded length from its `HHMMSS_LEN` key, at least one second
/// so that no recording weighs nothing.
fn segment_seconds(key: &str) -> u64 {
    key.rsplit_once('_')
        .and_then(|(_, length)| length.parse::<u64>().ok())
        .unwrap_or(0)
        .max(1)
}

/// Whether every step a sensed segment's thinking still waits on is set
/// aside: held after repeated failures, with no cause to retry on its current
/// input. Read-only; discovery records the holds. Anything unreadable, or any
/// step that is not held, is ordinary work.
pub fn segment_thinking_set_aside(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<bool, String> {
    segment_thinking_set_aside_typed(journal, day, segment, progress)
        .map_err(|e| e.render(solstone_core_cli_copy::ENGLISH))
}

fn segment_thinking_set_aside_typed(
    journal: &Path,
    day: &str,
    segment: &DaySegment,
    progress: &BTreeMap<SegmentIdentity, SegmentProgress>,
) -> Result<bool, ReadinessError> {
    use solstone_core_system::work_retry::{self, Unit};
    if !crate::segment_fully_sensed(&segment.data_state) {
        return Ok(false);
    }
    let thought = crate::lookup_segment_progress(progress, &segment.stream, &segment.key);
    let pending = crate::segment_pending_talents(thought);
    if pending.is_empty()
        || pending.iter().any(|name| {
            name == "facet_routing" || crate::SEGMENT_FLOOR_TALENTS.contains(&name.as_str())
        })
    {
        return Ok(false);
    }
    let newest = crate::newest_segment_input_ms(&directory(journal, day, segment))
        .map_err(ReadinessError::Health)?;
    let read_current = thought
        .and_then(|progress| progress.sense_input_ms)
        .is_some_and(|read| newest.is_none_or(|newest| newest < read));
    if !pending.contains("sense") && !read_current {
        return Ok(false);
    }
    let direct = matches!(
        segment.stream_layout,
        solstone_core_journal_io::SegmentLayout::Direct
    );
    for name in pending {
        let unit = Unit::Segment {
            day: day.into(),
            stream: segment.stream.clone(),
            segment: segment.key.clone(),
            talent: name,
            direct,
        };
        let Some(record) = work_retry::read_typed(journal, &unit.id()?)
            .map_err(ReadinessError::Retry)?
            .filter(|record| record.held)
        else {
            return Ok(false);
        };
        let Ok(input) = work_retry::input::current(journal, &unit) else {
            return Ok(false);
        };
        if record
            .permission(&input, work_retry::DECLARED_FIXES)
            .is_some()
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What a day was written up without: how many of these segments hold a recording waiting for its
/// language, and that language's own name. `None` for a day that lacks no words this way.
pub fn waiting_speech<'a>(
    journal: &Path,
    segments: impl IntoIterator<Item = (PathBuf, &'a BTreeMap<String, String>)>,
) -> Option<serde_json::Value> {
    let waiting = segments
        .into_iter()
        .filter(|(_, states)| {
            // A Glow's voice notes report under the Glow itself.
            ["audio", "glow"].into_iter().any(|kind| {
                states.get(kind).map(String::as_str)
                    == Some(crate::DataState::WaitingForLanguage.as_str())
            })
        })
        .map(|(directory, _)| directory)
        .collect::<Vec<_>>();
    let tag = waiting.iter().find_map(|directory| {
        std::fs::read_dir(directory)
            .ok()?
            .flatten()
            .find_map(|entry| {
                solstone_core_system::speech_routing::language_waited_for(journal, &entry.path())
            })
    })?;
    let language =
        solstone_core_journal_config::speech_language::speech_language_autonym(tag).unwrap_or(tag);
    Some(serde_json::json!({"entries": waiting.len(), "language": language, "tag": tag}))
}

/// [`waiting_speech`] for a day nothing has scanned yet.
pub fn day_waiting_speech(journal: &Path, day: &str) -> Option<serde_json::Value> {
    // Every journal has the folder once it has transcribed something. A choice saved in it is
    // what a waiting recording has.
    if !solstone_core_system::speech_routing::any_intent_saved(journal) {
        return None;
    }
    let (_, _, segments) = crate::scan_day(
        &crate::FilesystemSegmentSource,
        journal,
        day,
        jiff::Timestamp::now(),
    )
    .ok()?;
    waiting_speech(
        journal,
        segments
            .iter()
            .map(|segment| (directory(journal, day, segment), &segment.data_state.0)),
    )
}

/// The directories of a day's thought segments whose saved outputs are not
/// yet published, or `None` while any of its segments still owes thinking,
/// apart from a set-aside gap within `SET_ASIDE_CLOSE_SHARE`. Daily work
/// publishes these itself rather than waiting for them.
pub fn day_unpublished_segments(journal: &Path, day: &str) -> Result<Option<Vec<PathBuf>>, String> {
    day_unpublished_segments_typed(journal, day)
        .map_err(|e| e.render(solstone_core_cli_copy::ENGLISH))
}

pub fn day_unpublished_segments_typed(
    journal: &Path,
    day: &str,
) -> Result<Option<Vec<PathBuf>>, ReadinessError> {
    let (_, _, segments) = crate::scan_day(
        &crate::FilesystemSegmentSource,
        journal,
        day,
        jiff::Timestamp::now(),
    )
    .map_err(ReadinessError::Health)?;
    let progress =
        crate::read_segment_progress(&crate::FilesystemHealthLogSource::new(journal), day)
            .map_err(ReadinessError::Health)?;
    if progress.malformed_line_count != 0 {
        return Err(ReadinessError::UnreadableProgress);
    }
    let mut unpublished = Vec::new();
    let mut recorded_seconds = 0_u64;
    let mut set_aside_seconds = 0_u64;
    let mut has_unpublished_still = false;
    for segment in segments {
        if segment.stream == solstone_core_segment::PHOTOS_SOURCE
            && solstone_core_segment::photo_observation::library_photo_is_private(&directory(
                journal, day, &segment,
            ))
            && segment.data_state.0.len() == 1
            && segment.data_state.0.contains_key("image")
        {
            has_unpublished_still = true;
            continue;
        }
        let seconds = segment_recorded_seconds(&segment).unwrap_or(0);
        recorded_seconds += seconds;
        match segment_readiness_typed(journal, day, &segment, &progress.value)? {
            SegmentReadiness::Ready => {}
            SegmentReadiness::Unpublished => unpublished.push(directory(journal, day, &segment)),
            SegmentReadiness::Owed
                if segment_thinking_set_aside_typed(journal, day, &segment, &progress.value)? =>
            {
                set_aside_seconds += seconds;
            }
            SegmentReadiness::Owed => return Ok(None),
        }
    }
    if (has_unpublished_still && recorded_seconds == 0)
        || set_aside_seconds * SET_ASIDE_CLOSE_SHARE > recorded_seconds
    {
        return Ok(None);
    }
    Ok(Some(unpublished))
}

pub fn day_segments_ready(journal: &Path, day: &str) -> Result<bool, String> {
    day_segments_ready_typed(journal, day).map_err(|e| e.render(solstone_core_cli_copy::ENGLISH))
}
pub fn day_segments_ready_typed(journal: &Path, day: &str) -> Result<bool, ReadinessError> {
    Ok(day_unpublished_segments_typed(journal, day)?
        .is_some_and(|unpublished| unpublished.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_was_recorded_adds_to_a_days_recorded_time() {
        let seconds = |stream: &str, key: &str, holds: &[(&str, &str)]| {
            segment_recorded_seconds(&DaySegment {
                key: key.into(),
                stream: stream.into(),
                stream_layout: solstone_core_journal_io::SegmentLayout::Named,
                start: String::new(),
                end: String::new(),
                types: Vec::new(),
                data_state: crate::DataStateMap(
                    holds
                        .iter()
                        .map(|(kind, state)| ((*kind).to_owned(), (*state).to_owned()))
                        .collect(),
                ),
                modality_input_mtime_ms: BTreeMap::new(),
            })
        };
        let folder = ("folder_activity", "analyzed");
        for (stream, key, holds, expected) in [
            (
                "mcp.agent",
                "090000_300",
                &[("markdown", "analyzed")][..],
                None,
            ),
            ("laptop_folder", "090000_300", &[folder], None),
            // No scan reports these two together: a page beside folder activity
            // is reported as the page alone.
            (
                "laptop",
                "090000_300",
                &[folder, ("browser", "analyzed")],
                None,
            ),
            // Anything still to be heard or seen is recorded time, folder or not.
            (
                "laptop",
                "090000_300",
                &[folder, ("audio", "pending")],
                Some(300),
            ),
            (
                "laptop",
                "090000_300",
                &[folder, ("screen", "analyzed")],
                Some(300),
            ),
            (
                "laptop",
                "090000_300",
                &[("browser", "analyzed")],
                Some(300),
            ),
            ("laptop", "090000_300", &[], Some(300)),
            ("laptop", "090000_0", &[("audio", "analyzed")], Some(1)),
        ] {
            assert_eq!(seconds(stream, key, holds), expected, "{stream} {holds:?}");
        }
    }
}
