// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;
use solstone_core_indexer_query::{AdmittedCategory, CalendarVersion};

use super::{
    MAX_DAY_BYTES, MAX_FACET_BYTES, MAX_OPAQUE_REFERENCE_BYTES, ToolError, normalize_day,
    optional_string_within_limit,
};

pub(crate) const MAX_QUERY_BYTES: usize = 4_096;
pub(crate) const MAX_LIMIT: usize = 100;

/// How relevance-ordered search deduplicates multiple hits from the same chronicle segment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum SearchDedup {
    /// Collapse multiple hits from one chronicle segment into one result slot (default).
    #[default]
    Segment,
    /// Return every matching line/hit without collapsing within a segment.
    None,
    /// Keep the best-ranked admitted hit of each day (after segment collapse);
    /// undated hits keep segment collapse and never group together.
    Day,
}

impl SearchDedup {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Segment => "segment",
            Self::None => "none",
            Self::Day => "day",
        }
    }

    pub(crate) const fn collapse_segments(self) -> bool {
        matches!(self, Self::Segment | Self::Day)
    }
}

/// Closed, validated agent search arguments.
pub(crate) struct ValidatedSearch {
    pub(crate) week_terms: Option<String>,
    pub(crate) query: String,
    pub(crate) limit: usize,
    pub(crate) cursor: Option<String>,
    pub(crate) day: Option<String>,
    pub(crate) day_from: Option<String>,
    pub(crate) day_to: Option<String>,
    pub(crate) category: Option<AdmittedCategory>,
    pub(crate) content_kinds: Option<BTreeSet<AdmittedCategory>>,
    pub(crate) person: Option<String>,
    pub(crate) place: Option<String>,
    pub(crate) activity: Option<String>,
    pub(crate) speaker: Option<String>,
    pub(crate) calendar_version: Option<CalendarVersion>,
    pub(crate) calendar_changed_to: Option<String>,
    pub(crate) dedup: SearchDedup,
    pub(crate) facet_id: Option<String>,
    pub(crate) summary: bool,
    pub(crate) compact: bool,
}

impl ValidatedSearch {
    // Resolve once before choosing between indexed, shared and place reads.
    // The index parses the original query, but explicit dates take priority
    // and also bind its cursor. Other readers need the remaining words.
    pub(crate) fn resolve_week(&mut self, journal: &std::path::Path, today: jiff::civil::Date) {
        let temporal =
            solstone_core_indexer_query::extract_temporal_references(&self.query, today, || {
                solstone_core_journal_config::owner_week_start(journal)
            });
        if temporal.relative_week {
            if self.day.is_none() && self.day_from.is_none() && self.day_to.is_none() {
                self.day_from = temporal.day_from;
                self.day_to = temporal.day_to;
            }
            self.week_terms = Some(temporal.remaining_text);
        }
    }

    pub(crate) fn terms(&self) -> &str {
        self.week_terms.as_deref().unwrap_or(&self.query)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchParams {
    #[serde(default)]
    query: String,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    day: Option<String>,
    #[serde(default, alias = "from")]
    day_from: Option<String>,
    #[serde(default, alias = "to")]
    day_to: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    kind: Option<ContentKinds>,
    #[serde(default)]
    person: Option<String>,
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    activity: Option<String>,
    #[serde(default)]
    speaker: Option<String>,
    #[serde(default)]
    calendar_version: Option<String>,
    #[serde(default)]
    calendar_changed_to: Option<String>,
    #[serde(default)]
    dedup: Option<String>,
    #[serde(default)]
    facet: Option<String>,
    #[serde(default)]
    summary: bool,
    #[serde(default)]
    compact: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ContentKinds {
    One(String),
    Several(Vec<String>),
}

impl ContentKinds {
    fn validate(self) -> Result<BTreeSet<AdmittedCategory>, ToolError> {
        let words = match self {
            Self::One(word) => vec![word],
            Self::Several(words) => words,
        };
        if words.is_empty() || words.len() > solstone_core_format::content::kinds::KINDS.len() {
            return Err(ToolError::InvalidInput);
        }
        words
            .iter()
            .map(|word| {
                AdmittedCategory::from_stored_word(word)
                    .filter(|category| category.kind_spec().option_of().is_none())
                    .ok_or(ToolError::InvalidInput)
            })
            .collect()
    }
}

const fn default_limit() -> usize {
    10
}

pub(crate) fn validate(params: Option<&Value>) -> Result<ValidatedSearch, ToolError> {
    let params = params.cloned().ok_or(ToolError::InvalidInput)?;
    let params =
        serde_json::from_value::<SearchParams>(params).map_err(|_| ToolError::InvalidInput)?;
    // Without keywords, require a date or a find filter.
    let day_bounded = params.day.is_some() || params.day_from.is_some() || params.day_to.is_some();
    let has_calendar_filter =
        params.calendar_version.is_some() || params.calendar_changed_to.is_some();
    if params.summary && (params.limit.is_some() || params.cursor.is_some() || params.compact) {
        return Err(ToolError::InvalidInput);
    }
    let limit = params.limit.unwrap_or_else(default_limit);
    if (params.query.trim().is_empty()
        && !day_bounded
        && params.kind.is_none()
        && params.category.is_none()
        && params.person.is_none()
        && params.place.is_none()
        && params.activity.is_none()
        && params.speaker.is_none()
        && !has_calendar_filter)
        || params.query.len() > MAX_QUERY_BYTES
        || !(1..=MAX_LIMIT).contains(&limit)
        || params
            .cursor
            .as_ref()
            .is_some_and(|cursor| cursor.is_empty() || cursor.len() > MAX_OPAQUE_REFERENCE_BYTES)
        || !optional_string_within_limit(&params.day, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.day_from, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.day_to, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.calendar_changed_to, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.facet, MAX_FACET_BYTES)
        || !optional_string_within_limit(&params.speaker, MAX_OPAQUE_REFERENCE_BYTES)
        || params
            .speaker
            .as_deref()
            .is_some_and(|word| word.trim().is_empty())
        || [&params.person, &params.place, &params.activity]
            .iter()
            .any(|word| {
                !optional_string_within_limit(word, MAX_FACET_BYTES)
                    || word.as_deref().is_some_and(|word| word.trim().is_empty())
            })
        || (params.category.is_some() && params.kind.is_some())
    {
        return Err(ToolError::InvalidInput);
    }
    let category = params
        .category
        .as_deref()
        .map(|word| AdmittedCategory::from_stored_word(word).ok_or(ToolError::InvalidInput))
        .transpose()?;
    let content_kinds = params.kind.map(ContentKinds::validate).transpose()?;
    let calendar_version = match params.calendar_version.as_deref() {
        None => None,
        Some("latest") => Some(CalendarVersion::Latest),
        Some("recorded") => Some(CalendarVersion::Recorded),
        Some(_) => return Err(ToolError::InvalidInput),
    };
    let calendar_changed_to = normalize_day(params.calendar_changed_to)?;
    let dedup = match params.dedup.as_deref() {
        None | Some("segment") => SearchDedup::Segment,
        Some("none") => SearchDedup::None,
        Some("day") => SearchDedup::Day,
        Some(_) => return Err(ToolError::InvalidInput),
    };
    if params.speaker.is_some()
        && (category.is_some_and(|cat| cat != AdmittedCategory::Transcripts)
            || content_kinds
                .as_ref()
                .is_some_and(|kinds| kinds.iter().any(|k| *k != AdmittedCategory::Transcripts))
            || params.person.is_some()
            || params.place.is_some()
            || params.activity.is_some()
            || has_calendar_filter)
    {
        return Err(ToolError::InvalidInput);
    }
    if has_calendar_filter
        && (category.is_some_and(|cat| cat != AdmittedCategory::Calendar)
            || content_kinds
                .as_ref()
                .is_some_and(|kinds| kinds.iter().any(|k| *k != AdmittedCategory::Calendar))
            || params.person.is_some()
            || params.place.is_some()
            || params.activity.is_some()
            || params.speaker.is_some())
    {
        return Err(ToolError::InvalidInput);
    }
    #[cfg(feature = "social-memory-dev")]
    {
        let shared_only = category == Some(AdmittedCategory::Shared)
            || content_kinds
                .as_ref()
                .is_some_and(|kinds| kinds.len() == 1 && kinds.contains(&AdmittedCategory::Shared));
        if shared_only
            && (params.facet.is_some()
                || params.person.is_some()
                || params.place.is_some()
                || params.activity.is_some()
                || params.speaker.is_some()
                || has_calendar_filter
                || params.summary)
        {
            return Err(ToolError::InvalidInput);
        }
    }
    let day = normalize_day(params.day)?;
    let day_from = normalize_day(params.day_from)?;
    let day_to = normalize_day(params.day_to)?;
    Ok(ValidatedSearch {
        week_terms: None,
        query: params.query,
        limit,
        cursor: params.cursor,
        day,
        day_from,
        day_to,
        category,
        content_kinds,
        person: params.person,
        place: params.place,
        activity: params.activity,
        speaker: params.speaker,
        calendar_version,
        calendar_changed_to,
        dedup,
        facet_id: params.facet,
        summary: params.summary,
        compact: params.compact,
    })
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use serde_json::json;

    use super::validate;

    #[test]
    fn a_search_without_words_needs_a_day_bound() {
        for listed in [
            json!({"day": "20261005"}),
            json!({"query": "", "day": "2026-10-05"}),
            json!({"query": "  ", "day_from": "20261001", "day_to": "20261005"}),
            json!({"day_from": "20261001"}),
            json!({"day_to": "20261005"}),
        ] {
            let validated = validate(Some(&listed)).expect("a day-bounded listing is accepted");
            assert!(validated.query.trim().is_empty(), "{listed}");
        }
        for refused in [
            json!({}),
            json!({"query": ""}),
            json!({"query": "   "}),
            json!({"limit": 5}),
        ] {
            assert!(validate(Some(&refused)).is_err(), "{refused}");
        }
        assert!(validate(Some(&json!({"query": "launch"}))).is_ok());
    }

    #[test]
    fn calendar_version_and_calendar_changed_to_validation() {
        use solstone_core_indexer_query::CalendarVersion;

        let latest = validate(Some(&json!({"calendar_version": "latest"})))
            .expect("calendar_version alone allows blank query");
        assert_eq!(latest.calendar_version, Some(CalendarVersion::Latest));
        assert_eq!(latest.calendar_changed_to, None);

        let recorded = validate(Some(&json!({
            "kind": ["calendar"],
            "calendar_version": "recorded",
            "calendar_changed_to": "2026-10-19"
        })))
        .expect("calendar_version + calendar_changed_to with kind calendar");
        assert_eq!(recorded.calendar_version, Some(CalendarVersion::Recorded));
        assert_eq!(recorded.calendar_changed_to.as_deref(), Some("20261019"));

        let compact_day = validate(Some(&json!({
            "category": "calendar",
            "calendar_changed_to": "20261019"
        })))
        .expect("calendar_changed_to compact YYYYMMDD with category calendar");
        assert_eq!(compact_day.calendar_version, None);
        assert_eq!(compact_day.calendar_changed_to.as_deref(), Some("20261019"));

        for refused in [
            json!({"calendar_version": "all"}),
            json!({"calendar_version": ""}),
            json!({"calendar_changed_to": "2026-02-30"}),
            json!({"calendar_changed_to": "tuesday"}),
            json!({"calendar_version": "latest", "kind": "transcripts"}),
            json!({"calendar_version": "latest", "kind": ["calendar", "notes"]}),
            json!({"calendar_changed_to": "20261019", "category": "notes"}),
            json!({"calendar_version": "latest", "person": "Ada"}),
            json!({"calendar_version": "latest", "place": "Cafe"}),
            json!({"calendar_version": "latest", "activity": "meeting"}),
            json!({"calendar_version": "latest", "speaker": "owner"}),
            json!({"calendar_changed_to": "20261019", "speaker": "owner"}),
        ] {
            assert!(validate(Some(&refused)).is_err(), "{refused}");
        }
    }

    #[test]
    fn dedup_accepts_segment_none_and_day() {
        use super::SearchDedup;

        for (word, dedup) in [
            (None, SearchDedup::Segment),
            (Some("segment"), SearchDedup::Segment),
            (Some("none"), SearchDedup::None),
            (Some("day"), SearchDedup::Day),
        ] {
            let mut params = json!({"query": "tooth"});
            if let Some(word) = word {
                params["dedup"] = json!(word);
            }
            let validated = validate(Some(&params)).expect("a known dedup is accepted");
            assert_eq!(validated.dedup, dedup, "{params}");
        }
        assert!(validate(Some(&json!({"query": "tooth", "dedup": "week"}))).is_err());
        assert!(validate(Some(&json!({"query": "tooth", "dedup": "Day"}))).is_err());
        let with_summary = validate(Some(
            &json!({"query": "tooth", "dedup": "day", "summary": true}),
        ))
        .expect("day dedup composes with summary");
        assert!(with_summary.summary);
        let with_speaker = validate(Some(
            &json!({"query": "tooth", "dedup": "day", "speaker": "owner"}),
        ))
        .expect("day dedup composes with speaker");
        assert_eq!(with_speaker.dedup, SearchDedup::Day);
    }

    #[test]
    fn summary_and_compact_validation() {
        let sum = validate(Some(&json!({"query": "coffee", "summary": true})))
            .expect("summary with query");
        assert!(sum.summary);
        assert!(!sum.compact);

        let sum_browse = validate(Some(&json!({"kind": ["photos"], "summary": true})))
            .expect("summary with kind filter");
        assert!(sum_browse.summary);

        let compact = validate(Some(
            &json!({"kind": ["photos"], "compact": true, "limit": 50}),
        ))
        .expect("compact with limit");
        assert!(compact.compact);
        assert!(!compact.summary);
        assert_eq!(compact.limit, 50);

        for refused in [
            json!({"summary": true}),
            json!({"query": "coffee", "summary": true, "limit": 10}),
            json!({"query": "coffee", "summary": true, "cursor": "tok"}),
            json!({"query": "coffee", "summary": true, "compact": true}),
        ] {
            assert!(validate(Some(&refused)).is_err(), "{refused}");
        }
    }
}
