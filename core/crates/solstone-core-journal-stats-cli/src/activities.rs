// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Facet activity aggregation and the per-day heatmap.

use std::{collections::BTreeMap, fs, path::Path};

use serde_json::Value;
use solstone_core_format::segment::activity_segment_bounds as segment_bounds;

use crate::{
    error::JournalStatsError,
    model::{ActivityTotals, HeatmapData},
};

pub(crate) struct ActivityAccumulation {
    pub(crate) agent_data: BTreeMap<String, ActivityTotals>,
    pub(crate) facet_data: BTreeMap<String, ActivityTotals>,
    pub(crate) heatmap_data: HeatmapData,
}

/// The day's activities under one name, with the clock time each covers.
#[derive(Default)]
struct Covered {
    count: u64,
    ranges: Vec<(u64, u64)>,
}

impl Covered {
    fn add(&mut self, ranges: &[(u64, u64)]) {
        self.count += 1;
        self.ranges.extend_from_slice(ranges);
    }

    /// Whole minutes of the clock covered, with a one-minute minimum.
    fn totals(self) -> ActivityTotals {
        let seconds: u64 = merge_ranges(self.ranges)
            .iter()
            .map(|(start, end)| end - start)
            .sum();
        ActivityTotals {
            count: self.count,
            minutes: (seconds / 60).max(1) as f64,
        }
    }
}

/// Totals for one day. Time counts once however many activities, facets or
/// devices cover it, so an hour never holds more than an hour.
pub(crate) fn accumulate_activities(
    journal_root: &Path,
    day: &str,
) -> Result<ActivityAccumulation, JournalStatsError> {
    let weekday: u8 = solstone_core_time::parse_day(day)
        .ok_or_else(|| JournalStatsError::InvalidDay(day.to_owned()))?
        .weekday()
        .to_monday_zero_offset()
        .try_into()
        .unwrap_or(0);
    let mut agents = BTreeMap::<String, Covered>::new();
    let mut facets = BTreeMap::<String, Covered>::new();
    let mut active = Vec::new();

    for facet in facet_names(journal_root)? {
        let Some(contents) = solstone_core_facets::read_activity_file(
            journal_root,
            &facet,
            &format!("{day}.jsonl"),
        )?
        else {
            continue;
        };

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
            if record.get("hidden").and_then(Value::as_bool) == Some(true) {
                continue;
            }

            let activity = record
                .get("activity")
                .and_then(Value::as_str)
                .filter(|activity| !activity.is_empty())
                .unwrap_or("unknown")
                .to_owned();
            let segments: Vec<&str> = record
                .get("segments")
                .and_then(Value::as_array)
                .map(|segments| segments.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            // A body record has no segments; say so rather than lean on it.
            if segments.is_empty() || solstone_core_format::content::is_body_record(record) {
                continue;
            }

            let ranges: Vec<(u64, u64)> = segments.into_iter().filter_map(segment_bounds).collect();
            agents.entry(activity).or_default().add(&ranges);
            facets.entry(facet.clone()).or_default().add(&ranges);
            active.extend(ranges);
        }
    }

    let mut hours = BTreeMap::new();
    for (start, end) in merge_ranges(active) {
        add_heatmap_range(&mut hours, start, end);
    }
    let totals = |covered: BTreeMap<String, Covered>| {
        covered
            .into_iter()
            .map(|(name, covered)| (name, covered.totals()))
            .collect()
    };
    Ok(ActivityAccumulation {
        agent_data: totals(agents),
        facet_data: totals(facets),
        heatmap_data: HeatmapData { weekday, hours },
    })
}

/// The same clock time as ranges that don't overlap.
fn merge_ranges(mut ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    ranges.sort_unstable();
    let mut merged = Vec::<(u64, u64)>::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    merged
}

pub(crate) fn facet_names(journal_root: &Path) -> Result<Vec<String>, JournalStatsError> {
    let facets = journal_root.join("facets");
    if !facets.is_dir() {
        return Ok(Vec::new());
    }

    let mut names = Vec::new();
    for entry in read_dir(&facets)? {
        if entry
            .file_type()
            .map_err(|source| JournalStatsError::io(entry.path(), source))?
            .is_dir()
            && let Some(name) = entry.file_name().to_str()
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

fn add_heatmap_range(hours: &mut BTreeMap<u8, f64>, start: u64, end: u64) {
    let mut current = start;
    while current < end {
        let hour: u8 = (current / 3_600).try_into().unwrap_or(u8::MAX);
        if hour >= 24 {
            break;
        }
        let next = ((u64::from(hour) + 1) * 3_600).min(end);
        *hours.entry(hour).or_default() += (next - current) as f64 / 60.0;
        current = next;
    }
}

fn read_dir(path: &Path) -> Result<Vec<fs::DirEntry>, JournalStatsError> {
    fs::read_dir(path)
        .map_err(|source| JournalStatsError::io(path, source))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|source| JournalStatsError::io(path, source))
}
