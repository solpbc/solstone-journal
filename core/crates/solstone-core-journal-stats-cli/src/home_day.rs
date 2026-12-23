// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{PathOrDay, contained_path, day_path, iter_segments};

use crate::{JournalStatsError, activities, cache, scan};

/// Independent hints for the two source families Home displays.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct HomeDayRevision {
    transcript: Option<u64>,
    facets: Option<u64>,
}

pub(crate) fn home_day_revision(
    root: &Path,
    day: &str,
) -> Result<HomeDayRevision, JournalStatsError> {
    let facets = activities::facet_names(root)?
        .into_iter()
        .map(|name| root.join("facets").join(name))
        .collect::<Vec<_>>();
    home_day_revision_with_facets(root, day, &facets)
}

pub(crate) fn home_day_revision_with_facets(
    root: &Path,
    day: &str,
    facet_dirs: &[PathBuf],
) -> Result<HomeDayRevision, JournalStatsError> {
    let dir = day_path(root, day, false)?;
    let mut transcript = Vec::new();
    cache::stat_one(&dir, &dir.join("health/stream.updated"), &mut transcript)?;
    for segment in iter_segments(root, PathOrDay::Directory(&dir))? {
        cache::stat_one(&dir, segment.path(), &mut transcript)?;
    }
    transcript.sort_unstable();
    let mut facets = Vec::new();
    for facet in facet_dirs {
        cache::stat_one(
            root,
            &facet.join("activities").join(format!("{day}.jsonl")),
            &mut facets,
        )?;
    }
    fn signature(entries: &[(String, u64, u128, i128)]) -> Option<u64> {
        if entries.is_empty() {
            return None;
        }
        let mut digest = DefaultHasher::new();
        // Home counts a day itself until the background recount reaches it.
        crate::model::COUNTING_VERSION.hash(&mut digest);
        entries.hash(&mut digest);
        Some(digest.finish())
    }
    Ok(HomeDayRevision {
        transcript: signature(&transcript),
        facets: signature(&facets),
    })
}

/// The two day statistics consumed by Home. Both are optional in imported summaries.
#[derive(Default, Deserialize)]
pub struct HomeTranscriptObservation {
    pub transcript_segments: Option<i64>,
    pub transcript_duration: Option<f64>,
}

/// A projection of one day without the report's coverage, heatmap, or agent sections.
#[derive(Default, Deserialize)]
pub struct HomeDayObservation {
    #[serde(default)]
    pub stats: HomeTranscriptObservation,
    #[serde(default)]
    pub facet_data: Value,
    home_revision: Option<HomeDayRevision>,
    schema_version: Option<u32>,
}

/// Read exactly one day's contribution. A changed writer marker or segment directory
/// refreshes the transcript; a changed dated activity file refreshes the facet totals.
/// Reading never publishes a cache or evaluates historical evidence.
pub fn read_home_day(
    root: &Path,
    day: &str,
) -> Result<Option<HomeDayObservation>, JournalStatsError> {
    solstone_core_time::parse_day(day)
        .ok_or_else(|| JournalStatsError::InvalidDay(day.to_owned()))?;
    let dir = contained_path(root, &format!("chronicle/{day}"))?;
    let saved = cache::read_regular(&dir.join("stats.json"))
        .and_then(|bytes| serde_json::from_slice::<HomeDayObservation>(&bytes).ok());
    // Early standalone summaries may be the only surviving observation after import.
    // Unlike full day caches they do not declare a schema or promise complete sources.
    if saved
        .as_ref()
        .is_some_and(|s| s.home_revision.is_none() && s.schema_version.is_none())
    {
        return Ok(saved);
    }
    let current = home_day_revision(root, day)?;
    if saved.is_none() && current == HomeDayRevision::default() {
        return Ok(None);
    }
    let mut result = saved.unwrap_or_default();
    // With an unsigned legacy cache keep each archived component whose inputs
    // are absent. Once signed, deleting even the final input is a revision.
    let old = result.home_revision.unwrap_or_default();
    if old.transcript != current.transcript {
        let (rows, duration) = scan::count_day_transcripts(&dir)?;
        result.stats = HomeTranscriptObservation {
            transcript_segments: Some(i64::try_from(rows).unwrap_or(i64::MAX)),
            transcript_duration: Some(duration),
        };
    }
    if old.facets != current.facets {
        result.facet_data =
            serde_json::json!(activities::accumulate_activities(root, day)?.facet_data);
    }
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;

    const DAY: &str = "20260814";

    fn write(root: &Path, name: &str, bytes: &[u8]) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn home_reads_changed_day_sources_without_publishing_or_waiting_for_history() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let sidecar = "chronicle/20260814/stats.json";
        let direct = "chronicle/20260814/080000_60/audio.jsonl";
        let named = "chronicle/20260814/phone.audio/090000_60/note_transcript.jsonl";
        let facet = "facets/work/activities/20260814.jsonl";
        assert!(read_home_day(root, DAY).unwrap().is_none());
        write(root, direct, b"{}\n{\"start\":\"09:00:00\"}\n");
        write(
            root,
            named,
            b"{}\n{\"start\":\"10:00:00\"}\n{\"start\":\"10:00:04\"}\n",
        );
        write(
            root,
            facet,
            br#"{"activity":"plan","segments":["090000_60"]}"#,
        );
        let cold = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(cold.stats.transcript_segments, Some(3));
        assert_eq!(cold.stats.transcript_duration, Some(4.0));
        assert_eq!(cold.facet_data["work"]["count"], 1);
        assert!(!root.join(sidecar).exists());
        let cached = json!({
            "schema_version": crate::SCHEMA_VERSION,
            "home_revision": home_day_revision(root, DAY).unwrap(),
            "stats": {"transcript_segments": 3, "transcript_duration": 4.0},
            "facet_data": cold.facet_data,
        })
        .to_string();
        write(root, sidecar, cached.as_bytes());
        write(
            root,
            facet,
            br#"{"activity":"plan","segments":["090000_60"],"hidden":true}"#,
        );
        let changed_facet = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(changed_facet.facet_data, json!({}));
        assert_eq!(changed_facet.stats.transcript_segments, Some(3));

        write(root, direct, b"{}\n");
        write(root, "chronicle/20260814/health/stream.updated", b"1");
        let changed_transcript = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(changed_transcript.stats.transcript_segments, Some(2));
        assert_eq!(changed_transcript.stats.transcript_duration, Some(4.0));

        fs::remove_file(root.join(named)).unwrap();
        fs::remove_file(root.join(facet)).unwrap();
        write(root, "chronicle/20260814/health/stream.updated", b"22");
        let empty = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(empty.stats.transcript_segments, Some(0));
        assert_eq!(empty.stats.transcript_duration, Some(0.0));
        assert_eq!(empty.facet_data, json!({}));
        assert_eq!(fs::read_to_string(root.join(sidecar)).unwrap(), cached);
    }

    #[test]
    fn home_preserves_archived_legacy_components_and_keeps_unobserved_counts_unknown() {
        let temp = TempDir::new().unwrap();
        let root = temp.path();
        let sidecar = "chronicle/20260814/stats.json";
        let facet = "facets/work/activities/20260814.jsonl";
        write(root, sidecar, br#"{"schema_version":10,"stats":{"transcript_segments":7},"facet_data":{"archived":{"count":3}}}"#);
        let archive = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(archive.stats.transcript_segments, Some(7));
        assert_eq!(archive.facet_data["archived"]["count"], 3);
        write(
            root,
            facet,
            br#"{"activity":"plan","segments":["090000_60"]}"#,
        );
        let live_facet = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(live_facet.stats.transcript_segments, Some(7));
        assert_eq!(live_facet.facet_data["work"]["count"], 1);
        fs::remove_file(root.join(sidecar)).unwrap();
        let first_activity = read_home_day(root, DAY).unwrap().unwrap();
        assert_eq!(first_activity.stats.transcript_segments, None);
        assert_eq!(first_activity.facet_data["work"]["count"], 1);
        write(root, "chronicle/20260814/090000_60/audio.jsonl", &[0xff]);
        assert!(read_home_day(root, DAY).is_err());
    }
}
