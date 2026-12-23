// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Filesystem portions of a per-day scan.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use serde_json::Value;
use solstone_core_journal_io::{PathOrDay, iter_segments};
use solstone_core_processing_record::{MediaKind, media_kind};

use crate::{
    DayScanRequest, activities::accumulate_activities, error::JournalStatsError,
    fold::fold_segments, model::DayScan,
};

pub(crate) fn compute_day<S, H, W>(
    request: &DayScanRequest<'_, S, H, W>,
    day_dir: &Path,
    coverage_pass: &solstone_core_system::daily_coverage::DailyCoveragePass,
    disk_sample: Option<(jiff::Timestamp, u64)>,
) -> Result<DayScan, JournalStatsError>
where
    S: solstone_core_system_health::SegmentSource,
    H: solstone_core_system_health::HealthLogSource,
{
    let mut scan = DayScan::default();
    let paths = segment_files(day_dir)?;
    let transcript = count_transcripts(&paths)?;
    scan.stats.transcript_sessions = transcript.sessions;
    scan.stats.transcript_segments = transcript.segments;
    scan.stats.transcript_duration = transcript.duration;

    let percept = count_screens(&paths)?;
    scan.stats.percept_sessions = percept.sessions;
    scan.stats.percept_frames = percept.frames;
    scan.stats.percept_duration = percept.duration;

    scan.stats.pending_segments = pending_segments(request.journal_root, request.day)?;
    let fold = fold_segments(
        request.segment_source,
        request.health_source,
        request.journal_root,
        request.day,
        request.now,
    );
    scan.stats.transcript_ranges = fold.transcript_ranges;
    scan.stats.percept_ranges = fold.percept_ranges;
    scan.stats.browser_segments = fold.browser_segments;
    scan.stats.segments_pending_think = fold.segments_pending_think;
    scan.stats.segment_fold_failed = fold.segment_fold_failed;

    let activities = accumulate_activities(request.journal_root, request.day)?;
    scan.agent_data = activities.agent_data;
    scan.facet_data = activities.facet_data;
    scan.heatmap_data = activities.heatmap_data;
    let (measured_at, bytes) = match disk_sample {
        Some(sample) => sample,
        None => (request.now, day_bytes(day_dir)?),
    };
    scan.disk_measured_at = Some(measured_at);
    scan.stats.day_bytes = bytes;
    let mut coverage = coverage_pass
        .read_day(request.journal_root, request.day)
        .map_err(JournalStatsError::Validation)?;
    coverage.as_of_ms = request.now.as_millisecond();
    scan.stats.outputs_processed = coverage
        .units
        .iter()
        .filter(|u| {
            u.state.is_current()
                && (u.earlier_version.is_some()
                    || solstone_core_journal_io::load_daily_unit_record(
                        request.journal_root,
                        &u.identity,
                    )
                    .ok()
                    .flatten()
                    .is_some_and(|record| {
                        record.is_reusable_for(&u.evidence_revision, &u.contract_digest)
                    }))
        })
        .count() as u64;
    // What the owner is still owed, not merely what is not current: history
    // that predates evidence certification is neither owed nor coming.
    scan.stats.outputs_pending = coverage.units.iter().filter(|u| u.state.is_owed()).count() as u64;
    scan.daily_coverage = Some(coverage);
    Ok(scan)
}

#[derive(Default)]
struct TranscriptCounts {
    sessions: u64,
    segments: u64,
    duration: f64,
}

pub(crate) fn count_day_transcripts(day_dir: &Path) -> Result<(u64, f64), JournalStatsError> {
    let mut files = Vec::new();
    for path in segment_files(day_dir)? {
        if path.extension().is_none_or(|ext| ext != "jsonl") {
            continue;
        }
        let relative = solstone_core_journal_io::journal_relative_path(day_dir, &path)
            .ok_or_else(|| JournalStatsError::io(&path, std::io::ErrorKind::InvalidInput.into()))?;
        let resolved = solstone_core_journal_io::contained_path(day_dir, &relative)?;
        let metadata =
            fs::symlink_metadata(&path).map_err(|error| JournalStatsError::io(&path, error))?;
        if !metadata.is_file() {
            return Err(JournalStatsError::io(
                &path,
                std::io::ErrorKind::InvalidData.into(),
            ));
        }
        files.push(resolved);
    }
    let counts = count_transcripts_with(&files, |path| {
        let size = fs::symlink_metadata(path)
            .map_err(|e| JournalStatsError::io(path, e))?
            .len();
        let bytes = solstone_core_journal_io::read_regular_file_capped(path, size)?;
        String::from_utf8(bytes).map(Some).map_err(|e| {
            JournalStatsError::io(
                path,
                std::io::Error::new(std::io::ErrorKind::InvalidData, e),
            )
        })
    })?;
    Ok((counts.segments, counts.duration))
}

fn count_transcripts(files: &[PathBuf]) -> Result<TranscriptCounts, JournalStatsError> {
    count_transcripts_with(files, |path| Ok(fs::read_to_string(path).ok()))
}

fn count_transcripts_with(
    files: &[PathBuf],
    read: impl Fn(&Path) -> Result<Option<String>, JournalStatsError>,
) -> Result<TranscriptCounts, JournalStatsError> {
    let paths = files.iter().filter(|path| {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return false;
        };
        name == "audio.jsonl"
            || has_nonempty_prefix(name, "_audio.jsonl")
            || has_nonempty_prefix(name, "_transcript.jsonl")
            || solstone_core_processing_record::is_transcribe_output(path)
    });

    let mut counts = TranscriptCounts::default();
    for path in paths {
        counts.sessions += 1;
        let Some(contents) = read(path)? else {
            continue;
        };
        let lines: Vec<&str> = contents
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let mut timestamps = Vec::new();
        for line in lines.into_iter().skip(1) {
            let Ok(record) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let Some(record) = record.as_object() else {
                continue;
            };
            counts.segments += 1;
            if let Some(timestamp) = record
                .get("start")
                .and_then(Value::as_str)
                .and_then(parse_timestamp)
            {
                timestamps.push(timestamp);
            }
        }
        counts.duration += clock_span(timestamps, recorded_seconds(path));
    }
    Ok(counts)
}

/// Seconds between the first and last clock time in one recording.
///
/// The clock starts over at midnight, so a recording that runs past it reads
/// as nearly a day long. Its folder says how long it ran: when that is less
/// than half a day and the times are further apart than that, the early ones
/// belong to the next day.
fn clock_span(mut times: Vec<f64>, recorded: Option<u64>) -> f64 {
    const DAY: f64 = 86_400.0;
    fn apart(times: &[f64]) -> f64 {
        let first = times.iter().copied().reduce(f64::min);
        let last = times.iter().copied().reduce(f64::max);
        first.zip(last).map_or(0.0, |(first, last)| last - first)
    }
    let read = apart(&times);
    if read <= DAY / 2.0 || recorded.is_none_or(|seconds| seconds as f64 >= DAY / 2.0) {
        return read;
    }
    for at in times.iter_mut().filter(|at| **at < DAY / 2.0) {
        *at += DAY;
    }
    apart(&times)
}

/// How long the folder a recording is filed in says it ran.
fn recorded_seconds(path: &Path) -> Option<u64> {
    let folder = path.parent()?.file_name()?.to_str()?;
    let key = solstone_core_format::segment::segment_key(folder)?;
    key.split_once('_')?.1.parse().ok()
}

#[derive(Default)]
struct ScreenCounts {
    sessions: u64,
    frames: u64,
    duration: f64,
}

fn count_screens(files: &[PathBuf]) -> Result<ScreenCounts, JournalStatsError> {
    let paths = files.iter().filter(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name == "screen.jsonl" || has_nonempty_prefix(name, "_screen.jsonl")
            })
    });

    let mut counts = ScreenCounts::default();
    for path in paths {
        counts.sessions += 1;
        let Ok(contents) = fs::read_to_string(path) else {
            continue;
        };
        let mut timestamps = Vec::new();
        for line in contents
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            let Ok(record) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let Some(record) = record.as_object() else {
                continue;
            };
            if record.contains_key("error") {
                continue;
            }
            if !record.contains_key("frame_id") {
                continue;
            }
            counts.frames += 1;
            if let Some(timestamp) = record.get("timestamp").and_then(Value::as_f64) {
                timestamps.push(timestamp);
            }
        }
        if let (Some(minimum), Some(maximum)) = (
            timestamps.iter().copied().reduce(f64::min),
            timestamps.iter().copied().reduce(f64::max),
        ) {
            counts.duration += maximum - minimum;
        }
    }
    Ok(counts)
}

fn pending_segments(journal_root: &Path, day: &str) -> Result<u64, JournalStatsError> {
    let mut pending = BTreeSet::<PathBuf>::new();
    for segment in iter_segments(journal_root, PathOrDay::Day(day))? {
        for entry in read_dir(segment.path())? {
            if !entry
                .file_type()
                .map_err(|source| JournalStatsError::io(entry.path(), source))?
                .is_file()
            {
                continue;
            }
            let extension = entry
                .path()
                .extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_ascii_lowercase);
            let is_media = matches!(
                extension.as_deref().and_then(media_kind),
                Some(MediaKind::Audio | MediaKind::Video)
            );
            if is_media && !entry.path().with_extension("jsonl").exists() {
                pending.insert(segment.path().to_path_buf());
            }
        }
    }
    Ok(pending.len().try_into().unwrap_or(u64::MAX))
}

fn day_bytes(path: &Path) -> Result<u64, JournalStatsError> {
    let mut bytes = 0;
    for entry in read_dir(path)? {
        let file_type = entry
            .file_type()
            .map_err(|source| JournalStatsError::io(entry.path(), source))?;
        if file_type.is_dir() {
            bytes += day_bytes(&entry.path())?;
        } else if file_type.is_file() {
            bytes += entry
                .metadata()
                .map_err(|source| JournalStatsError::io(entry.path(), source))?
                .len();
        }
    }
    Ok(bytes)
}

fn segment_files(day_dir: &Path) -> Result<Vec<PathBuf>, JournalStatsError> {
    let mut paths = Vec::new();
    for segment in iter_segments(day_dir, PathOrDay::Directory(day_dir))? {
        paths.extend(
            read_dir(segment.path())?
                .into_iter()
                .map(|entry| entry.path()),
        );
    }
    paths.sort();
    Ok(paths)
}

fn has_nonempty_prefix(name: &str, suffix: &str) -> bool {
    name.strip_suffix(suffix)
        .is_some_and(|prefix| !prefix.is_empty())
}

/// Seconds into the day, or nothing for a time that can't be read. Reading one
/// as midnight would stretch its recording to hours.
fn parse_timestamp(timestamp: &str) -> Option<f64> {
    let mut pieces = timestamp.split(':').map(str::parse::<f64>);
    let (hours, minutes, seconds) = (
        pieces.next()?.ok()?,
        pieces.next()?.ok()?,
        pieces.next()?.ok()?,
    );
    pieces
        .next()
        .is_none()
        .then_some(hours * 3_600.0 + minutes * 60.0 + seconds)
}

fn read_dir(path: &Path) -> Result<Vec<fs::DirEntry>, JournalStatsError> {
    fs::read_dir(path)
        .map_err(|source| JournalStatsError::io(path, source))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|source| JournalStatsError::io(path, source))
}

#[cfg(test)]
mod speech_tests {
    use super::*;

    #[test]
    fn transcript_counts_include_transcribe_headers_and_exclude_unrelated_jsonl() {
        let temp = tempfile::TempDir::new().unwrap();
        let segment = temp.path().join("phone.audio/120000_60");
        fs::create_dir_all(&segment).unwrap();
        let speech = segment.join("note-0.jsonl");
        fs::write(&speech, "{\"_solstone_processing\":{\"handler\":\"transcribe\"}}\n{\"text\":\"first\",\"start\":\"00:00:00\"}\n{\"text\":\"last\",\"start\":\"00:00:04\"}\n").unwrap();
        fs::write(segment.join("events.jsonl"), "{\"event\":\"accepted\"}\n").unwrap();
        let counts = count_transcripts(&segment_files(temp.path()).unwrap()).unwrap();
        assert_eq!(
            (counts.sessions, counts.segments, counts.duration),
            (1, 2, 4.0)
        );
        assert!(
            crate::cache::bounded_input_mtime(temp.path())
                .unwrap()
                .is_some()
        );
        fs::write(speech, "{\"event\":\"accepted\"}\n").unwrap();
        assert_eq!(
            count_transcripts(&segment_files(temp.path()).unwrap())
                .unwrap()
                .sessions,
            0
        );
        assert!(
            crate::cache::bounded_input_mtime(temp.path())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_recording_that_passes_midnight_counts_only_the_time_it_ran() {
        let duration = |folder: &str, starts: &[&str]| {
            let temp = tempfile::TempDir::new().unwrap();
            let segment = temp.path().join("phone.audio").join(folder);
            fs::create_dir_all(&segment).unwrap();
            let rows = starts
                .iter()
                .map(|start| format!("{{\"text\":\"line\",\"start\":\"{start}\"}}\n"))
                .collect::<String>();
            fs::write(segment.join("audio.jsonl"), format!("{{}}\n{rows}")).unwrap();
            count_transcripts(&segment_files(temp.path()).unwrap())
                .unwrap()
                .duration
        };
        // Lines can be written a little out of order around midnight.
        assert_eq!(
            duration(
                "235812_302",
                &["23:58:12", "00:00:01", "23:59:59", "00:03:10"]
            ),
            298.0
        );
        // The last line can round to the start of the next day.
        assert_eq!(duration("235500_300", &["23:55:10", "00:00:00"]), 290.0);
        // Every line can fall on one side of midnight.
        assert_eq!(duration("235812_302", &["00:00:10", "00:02:10"]), 120.0);
        // Imported lines count from the start of their own recording.
        assert_eq!(duration("235812_302", &["00:00:00", "00:04:00"]), 240.0);
        // A recording that really ran most of a day keeps its length.
        assert_eq!(
            duration("080000_54000", &["08:00:00", "22:30:00"]),
            52_200.0
        );
        // One time that can't be read is not midnight.
        assert_eq!(
            duration("140000_300", &["14:00:05", "?", "14:03:05"]),
            180.0
        );
    }
}
