// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;
use solstone_core_window_catalog::{ENGLISH, strings};

use super::{JsonObject, ProducedChunks, display_value, json_truthy, recorded_chunk_for_locale};

#[allow(dead_code)]
pub(super) fn render(rel: &str, records: &[JsonObject]) -> ProducedChunks {
    render_for_locale(rel, records, ENGLISH)
}

pub(super) fn render_for_locale(rel: &str, records: &[JsonObject], locale: &str) -> ProducedChunks {
    let live_records: Vec<_> = records
        .iter()
        .filter(|record| !json_truthy(record.get("retired")))
        .collect();
    ProducedChunks {
        chunks: live_records
            .iter()
            .copied()
            .map(|record| render_record(record, locale))
            .collect(),
        agent_override: Some("observation".to_string()),
        header: Some(observation_header(rel, live_records.len())),
        error: None,
        warnings: Vec::new(),
    }
}

fn observation_header(rel: &str, count: usize) -> String {
    let slug = rel
        .rsplit_once('/')
        .and_then(|(parent, _)| parent.rsplit('/').next())
        .unwrap_or("unknown");
    let entity = slug
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ");
    format!("# Observations: {entity}\n\n{count} observations")
}

fn render_record(record: &JsonObject, locale: &str) -> super::IndexChunk {
    let content = record.get("content").map(display_value).unwrap_or_default();
    let markdown = if let Some(source_day) = record
        .get("source_day")
        .filter(|value| json_truthy(Some(value)))
    {
        let day = display_value(source_day);
        strings(
            locale,
            "journal.window.content.observation.observed",
            [("content", content.as_str()), ("day", day.as_str())],
        )
    } else {
        format!("- {content}")
    };
    recorded_chunk_for_locale(
        markdown,
        record
            .get("observed_at")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        record,
        locale,
    )
}

/// Extract and normalize (`YYYYMMDD`) the trailing `(observed: <day>)` suffix
/// produced by English observation indexing (`render_record`).
///
/// Works on either a complete rendered observation entry or a trailing slice
/// long enough to include the `(observed: <day>)` marker. Returns `None` for
/// undated notes or non-calendar date text.
#[must_use]
pub fn parse_indexed_observation_day(raw: &str) -> Option<String> {
    let trimmed = raw.trim_end();
    let without_close = trimmed.strip_suffix(')')?;
    let (prefix, day_part) = without_close.rsplit_once("(observed:")?;
    if !prefix.is_empty() && !prefix.ends_with(char::is_whitespace) {
        return None;
    }
    parse_observation_day(day_part.trim())
}

fn parse_observation_day(raw: &str) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    let date = match raw.len() {
        8 => solstone_core_time::parse_day(raw),
        10 => jiff::civil::Date::strptime("%Y-%m-%d", raw).ok(),
        _ => None,
    }?;
    Some(solstone_core_time::day_key(date))
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};
    use solstone_core_window_catalog::ENGLISH;

    use super::{parse_indexed_observation_day, render_for_locale};

    #[test]
    fn parses_compact_and_dashed_days_from_rendered_and_trailing_notes() {
        assert_eq!(
            parse_indexed_observation_day("- Met at cafe (observed: 20260409)").as_deref(),
            Some("20260409")
        );
        assert_eq!(
            parse_indexed_observation_day("- Met at cafe (observed: 2026-04-09)  \n").as_deref(),
            Some("20260409")
        );
        // Empty observation text still renders `-  (observed: <day>)`.
        assert_eq!(
            parse_indexed_observation_day("-  (observed: 20260409)").as_deref(),
            Some("20260409")
        );
        // Trailing slice from an oversized entry still parses cleanly.
        assert_eq!(
            parse_indexed_observation_day("aaaaaaaaa (observed: 2026-04-09)").as_deref(),
            Some("20260409")
        );
        assert_eq!(
            parse_indexed_observation_day("(observed: 20260409)").as_deref(),
            Some("20260409")
        );
    }

    #[test]
    fn rejects_undated_malformed_or_fused_observation_markers() {
        for sample in [
            "- Works at Acme",
            "- Mentions foo(observed: 20260409)",
            "- Note (observed: 20260409) with trailing words",
            "- Bad calendar day (observed: 20260230)",
            "- Bad calendar day (observed: 2026-13-01)",
            "- Non-day text (observed: yesterday)",
            "- Missing close (observed: 20260409",
            "- Fullwidth digits (observed: ２０２６０４０９)",
        ] {
            assert_eq!(parse_indexed_observation_day(sample), None, "{sample}");
        }
    }

    #[test]
    fn round_trips_rendered_english_observation_chunks() {
        let records: Vec<Map<String, Value>> = vec![
            json!({"content": "Prefers tea", "source_day": "20260705"})
                .as_object()
                .unwrap()
                .clone(),
            json!({"content": "Lives in Denver", "source_day": "2026-07-06"})
                .as_object()
                .unwrap()
                .clone(),
            json!({"content": "No date recorded"})
                .as_object()
                .unwrap()
                .clone(),
        ];
        let produced = render_for_locale(
            "facets/work/entities/alice/observations.jsonl",
            &records,
            ENGLISH,
        );
        assert_eq!(produced.chunks.len(), 3);
        assert_eq!(
            parse_indexed_observation_day(&produced.chunks[0].content).as_deref(),
            Some("20260705")
        );
        assert_eq!(
            parse_indexed_observation_day(&produced.chunks[1].content).as_deref(),
            Some("20260706")
        );
        assert_eq!(
            parse_indexed_observation_day(&produced.chunks[2].content),
            None
        );
    }
}
