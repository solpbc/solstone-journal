// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::{Map, Value};
use solstone_core_format::segment::is_date_key;

use crate::entity_search::ts_to_day;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathMetadata {
    pub day: String,
    pub facet: String,
    pub agent: String,
}

pub fn extract_path_metadata(rel_path: &str) -> PathMetadata {
    let normalized = rel_path.replace('\\', "/");
    let parts: Vec<&str> = normalized.split('/').collect();
    let filename = parts.last().copied().unwrap_or("");
    let basename = basename(filename);
    let is_markdown = filename.ends_with(".md");

    let mut day = String::new();
    let mut facet = String::new();
    let mut agent = String::new();

    if parts.first().is_some_and(|part| is_date_key(part)) {
        day = parts[0].to_string();
    }

    if let Some(talents_idx) = parts.iter().position(|part| *part == "talents")
        && talents_idx + 2 < parts.len()
    {
        facet = parts[talents_idx + 1].to_string();
    }

    if parts.first() == Some(&"facets") && parts.len() >= 3 {
        facet = parts[1].to_string();
        if parts.len() >= 4 && is_date_key(&basename) {
            day = basename.clone();
        } else if parts.len() >= 5 && parts[2] == "activities" && is_date_key(parts[3]) {
            day = parts[3].to_string();
        }
    }

    if parts.first() == Some(&"reflections")
        && parts.len() >= 3
        && parts.get(1) == Some(&"weekly")
        && is_date_key(&basename)
    {
        day = basename.clone();
    }

    if parts.first() == Some(&"imports") && parts.len() >= 2 {
        let import_id = parts[1];
        day = match import_id.split_once('_') {
            Some((prefix, _suffix)) => prefix.to_string(),
            None => import_id.chars().take(8).collect(),
        };
    }

    if parts.first() == Some(&"config")
        && parts.len() >= 3
        && parts.get(1) == Some(&"actions")
        && is_date_key(&basename)
    {
        day = basename.clone();
    }

    if is_markdown {
        if parts.first() == Some(&"reflections")
            && parts.len() >= 3
            && parts.get(1) == Some(&"weekly")
        {
            agent = "reflection".to_string();
        } else if parts.first() == Some(&"imports") {
            agent = "import".to_string();
        } else if parts.first() == Some(&"apps") && parts.len() >= 4 {
            agent = format!("{}:{basename}", parts[1]);
        } else {
            agent = basename;
        }
    }

    PathMetadata { day, facet, agent }
}

/// The day a note on a person or thing belongs to, as its own page dates it:
/// the day it names, else the day it was written in the owner's timezone.
/// Empty when it has neither. A day still to come is passed over, because
/// search would leave the note out until then. `zone` is asked for only when
/// the day depends on it.
pub fn observation_day<E>(
    note: &Map<String, Value>,
    now: Timestamp,
    zone: impl FnOnce() -> Result<TimeZone, E>,
) -> Result<String, E> {
    let named = note
        .get("source_day")
        .and_then(Value::as_str)
        .and_then(|day| {
            solstone_core_time::parse_day(day).or_else(|| Date::strptime("%Y-%m-%d", day).ok())
        })
        .map(solstone_core_time::day_key)
        .filter(|day| is_date_key(day));
    let day_in = |zone: &TimeZone| solstone_core_time::day_key(zone.to_datetime(now).date());
    // A day before today in UTC has come everywhere.
    if let Some(day) = &named
        && *day < day_in(&TimeZone::UTC)
    {
        return Ok(day.clone());
    }
    let written = note.get("observed_at").unwrap_or(&Value::Null);
    if named.is_none() && ts_to_day(written, &TimeZone::UTC).is_empty() {
        return Ok(String::new());
    }
    let zone = zone()?;
    let today = day_in(&zone);
    Ok(named
        .filter(|day| *day <= today)
        .or_else(|| Some(ts_to_day(written, &zone)).filter(|day| *day <= today))
        .unwrap_or_default())
}

fn basename(filename: &str) -> String {
    if let Some(value) = filename.strip_suffix(".md") {
        return value.to_string();
    }
    match filename.rsplit_once('.') {
        Some((stem, _extension)) => stem.to_string(),
        None => filename.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn meta(rel: &str) -> (String, String, String) {
        let got = extract_path_metadata(rel);
        (got.day, got.facet, got.agent)
    }

    #[test]
    fn metadata_matrix_matches_python_shapes() {
        let cases = [
            ("20240101/talents/flow.md", "20240101", "", "flow"),
            (
                "20240101/default/123456_300/talents/audio.md",
                "20240101",
                "",
                "audio",
            ),
            (
                "20240101/default/123456_300/talents/work/brief.md",
                "20240101",
                "work",
                "brief",
            ),
            (
                "facets/work/activities/20260214/coding_093000_300/session_review.md",
                "20260214",
                "work",
                "session_review",
            ),
            (
                "reflections/weekly/20260308.md",
                "20260308",
                "",
                "reflection",
            ),
            (
                "imports/20260101_120000/summary.md",
                "20260101",
                "",
                "import",
            ),
            (
                "20260101/import.ics/090000_300/imported.md",
                "20260101",
                "",
                "imported",
            ),
            (
                "20260101/import.ics/090000_300/event_transcript.md",
                "20260101",
                "",
                "event_transcript",
            ),
            ("config/actions/20240101.jsonl", "20240101", "", ""),
            ("facets/work/events/20240101.jsonl", "20240101", "work", ""),
            (
                "facets/work/activities/20240101.jsonl",
                "20240101",
                "work",
                "",
            ),
            (
                "facets/work/entities/alice/observations.jsonl",
                "",
                "work",
                "",
            ),
            ("facets/work/logs/20240101.jsonl", "20240101", "work", ""),
        ];
        for (rel, day, facet, agent) in cases {
            assert_eq!(
                meta(rel),
                (day.to_string(), facet.to_string(), agent.to_string()),
                "{rel}"
            );
        }
    }

    #[test]
    fn a_notes_day_is_the_one_it_names_else_the_owners_day_it_was_written() {
        let day = |note: Value, now: &str| {
            observation_day(
                note.as_object().expect("note"),
                now.parse().expect("time"),
                || Ok::<_, ()>(solstone_core_time::zone("Asia/Tokyo").expect("known zone")),
            )
            .expect("zone reads")
        };
        let now = "2026-03-10T16:00:00Z";
        // Already the 11th in Tokyo, so the 11th has come and the 12th hasn't.
        let written = "2026-03-08T16:00:00Z";
        for (named, expected) in [
            ("20260304", "20260304"),
            ("2026-03-04", "20260304"),
            ("20260311", "20260311"),
            ("20260312", "20260309"),
            ("20260230", "20260309"),
            ("-2026-03-04", "20260309"),
        ] {
            assert_eq!(
                day(json!({"source_day": named, "observed_at": written}), now),
                expected,
                "{named}"
            );
        }
        // Written by a clock that ran ahead.
        assert_eq!(day(json!({"observed_at": "2026-04-01T00:00:00Z"}), now), "");
        assert_eq!(day(json!({"source_day": 20260304}), now), "");
    }

    #[test]
    fn a_notes_day_asks_for_the_owners_timezone_only_when_it_depends_on_it() {
        let day = |note: Value| {
            observation_day(
                note.as_object().expect("note"),
                "2026-03-10T16:00:00Z".parse().expect("time"),
                || Err("settings can't be read"),
            )
        };
        assert_eq!(
            day(json!({"source_day": "20260309", "observed_at": 1})),
            Ok("20260309".to_owned())
        );
        assert_eq!(day(json!({"observed_at": "soon"})), Ok(String::new()));
        assert!(day(json!({"source_day": "20260310"})).is_err());
        assert!(day(json!({"observed_at": "2026-03-08T16:00:00Z"})).is_err());
    }
}
