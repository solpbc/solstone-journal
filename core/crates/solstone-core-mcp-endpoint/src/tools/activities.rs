// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::Arc;

use jiff::Span;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::activity_people::{NamedPerson, each_person};
use solstone_core_format::segment::segment_start_and_length;
use solstone_core_indexer_query::{AdmittedCategory, ConnectionScope};
use solstone_core_transcripts::{MAX_TRANSCRIPT_PAGE_BYTES, MAX_TRANSCRIPT_PAGE_ITEMS};

use super::{
    MAX_DAY_BYTES, MAX_FACET_BYTES, MAX_OPAQUE_REFERENCE_BYTES, ToolError,
    optional_string_within_limit, search::MAX_LIMIT,
};
use crate::dispatch::{
    DispatchError, DispatchPrincipal, Prepared, available_facets, codec, entity_name, fold_literal,
    read_scoped_entities, read_scoped_entities_resolved,
};
use crate::people_view::ActivityEntityExclusions;
use crate::permissions::ConnectionReadSnapshot;
use crate::references::{
    ActivityAddress, ActivityListCursor, ActivityReference, ProjectedActivityCursor, ReferenceKind,
    ReferenceTarget, is_framed_entity_token,
};
use crate::segment_links::{
    LinkSubject, LiveTranscriptPages, activity_segment_candidates, issue_segment_links,
};
use solstone_core_segment::activity_images::{ImageSegmentKind, is_real_photo_record};

pub(crate) const MAX_ACTIVITY_FILTER_ITEMS: usize = 20;
pub(crate) const MAX_ACTIVITY_TYPE_BYTES: usize = 128;
pub(crate) const MAX_GROUP_BY_GROUPS: usize = 500;

pub(crate) const PROJECTED_LIMIT: usize = 1_000;
const PROJECTED_PAGE_BYTES: usize = 192 * 1024;
pub(crate) const ACTIVITY_FIELDS: &[&str] = &[
    "day",
    "start",
    "local_start",
    "end",
    "title",
    "facet",
    "kind",
    "source",
    "participants",
    "heard",
    "place_words",
    "entities",
    "topics",
    "description",
    "link",
];

/// Resolved participation roles on an activity, matching the buckets returned by
/// `list_activities` (`attendee` maps to `participants`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ActivityRole {
    Attendee,
    Heard,
    Corresponded,
    InPhoto,
    Mentioned,
    OnScreen,
}

impl ActivityRole {
    pub(crate) const ALL: &'static [Self] = &[
        Self::Attendee,
        Self::Heard,
        Self::Corresponded,
        Self::InPhoto,
        Self::Mentioned,
        Self::OnScreen,
    ];

    /// Spoken or attended presence: the default when grouping by `person`
    /// without an explicit `roles` filter.
    pub(crate) const DEFAULT_PERSON_GROUP: &'static [Self] = &[Self::Attendee, Self::Heard];

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Attendee => "attendee",
            Self::Heard => "heard",
            Self::Corresponded => "corresponded",
            Self::InPhoto => "in_photo",
            Self::Mentioned => "mentioned",
            Self::OnScreen => "on_screen",
        }
    }

    const fn from_rank(rank: u8) -> Self {
        match rank {
            5 => Self::Attendee,
            4 => Self::Heard,
            3 => Self::Corresponded,
            2 => Self::InPhoto,
            0 => Self::OnScreen,
            _ => Self::Mentioned,
        }
    }
}

/// Dimensions accepted by `list_activities`'s `group_by` server-side rollup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GroupByDimension {
    Month,
    Day,
    Hour,
    Facet,
    Activity,
    Person,
}

impl GroupByDimension {
    pub(crate) const ALL: &'static [Self] = &[
        Self::Month,
        Self::Day,
        Self::Hour,
        Self::Facet,
        Self::Activity,
        Self::Person,
    ];

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Day => "day",
            Self::Hour => "hour",
            Self::Facet => "facet",
            Self::Activity => "activity",
            Self::Person => "person",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedListActivities {
    pub(crate) day: Option<String>,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) facet: Option<String>,
    pub(crate) entity: Option<String>,
    pub(crate) person: Option<String>,
    pub(crate) roles: Option<Vec<ActivityRole>>,
    pub(crate) activity: Vec<String>,
    pub(crate) group_by: Option<Vec<GroupByDimension>>,
    pub(crate) compact: bool,
    pub(crate) fields: Vec<String>,
    pub(crate) limit: usize,
    pub(crate) cursor: Option<String>,
}

impl ValidatedListActivities {
    fn role_tokens(&self) -> Vec<String> {
        self.roles
            .as_ref()
            .map(|roles| roles.iter().map(|role| role.as_str().to_owned()).collect())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedGetActivitySources {
    pub(crate) reference: String,
    pub(crate) cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ActivityTypeFilterInput {
    One(String),
    Several(Vec<String>),
}

impl ActivityTypeFilterInput {
    fn validate(self) -> Result<Vec<String>, ToolError> {
        let raw = match self {
            Self::One(word) => vec![word],
            Self::Several(words) => words,
        };
        if raw.is_empty() || raw.len() > MAX_ACTIVITY_FILTER_ITEMS {
            return Err(ToolError::InvalidInput);
        }
        let mut normalized = BTreeSet::new();
        for word in raw {
            if word.len() > MAX_ACTIVITY_TYPE_BYTES {
                return Err(ToolError::InvalidInput);
            }
            let norm = normalize_activity_type(&word);
            if norm.is_empty() {
                return Err(ToolError::InvalidInput);
            }
            normalized.insert(norm);
        }
        Ok(normalized.into_iter().collect())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListParams {
    #[serde(default)]
    day: Option<String>,
    // `from` and `to` are the names this tool took first; they stay accepted.
    #[serde(default, alias = "from")]
    day_from: Option<String>,
    #[serde(default, alias = "to")]
    day_to: Option<String>,
    #[serde(default)]
    facet: Option<String>,
    #[serde(default)]
    entity: Option<String>,
    #[serde(default)]
    person: Option<String>,
    #[serde(default)]
    roles: Option<Vec<ActivityRole>>,
    #[serde(default)]
    activity: Option<ActivityTypeFilterInput>,
    #[serde(default)]
    group_by: Option<Vec<GroupByDimension>>,
    #[serde(default)]
    compact: bool,
    fields: Option<Vec<String>>,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GetSourcesParams {
    reference: String,
    #[serde(default)]
    cursor: Option<String>,
}

const fn default_limit() -> usize {
    10
}

fn normalize_activity_type(value: &str) -> String {
    value.trim().replace('_', " ").to_lowercase()
}

fn validate_optional_trimmed(
    value: Option<String>,
    max_bytes: usize,
) -> Result<Option<String>, ToolError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    if raw.len() > max_bytes {
        return Err(ToolError::InvalidInput);
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ToolError::InvalidInput);
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn validate_list(
    params: Option<&Value>,
    owner_zone: &solstone_core_journal_config::TimeZone,
) -> Result<ValidatedListActivities, ToolError> {
    let params = params.cloned().unwrap_or_else(|| serde_json::json!({}));
    let params =
        serde_json::from_value::<ListParams>(params).map_err(|_| ToolError::InvalidInput)?;

    if !optional_string_within_limit(&params.day, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.day_from, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.day_to, MAX_DAY_BYTES)
        || !optional_string_within_limit(&params.facet, MAX_FACET_BYTES)
        || !optional_string_within_limit(&params.cursor, MAX_OPAQUE_REFERENCE_BYTES)
    {
        return Err(ToolError::InvalidInput);
    }

    let entity = validate_optional_trimmed(params.entity, MAX_OPAQUE_REFERENCE_BYTES)?;
    let person = validate_optional_trimmed(params.person, MAX_OPAQUE_REFERENCE_BYTES)?;
    let activity = params
        .activity
        .map(ActivityTypeFilterInput::validate)
        .transpose()?
        .unwrap_or_default();

    let group_by = if let Some(dims) = params.group_by {
        if dims.is_empty() || dims.len() > GroupByDimension::ALL.len() {
            return Err(ToolError::InvalidInput);
        }
        let mut seen = BTreeSet::new();
        for dim in &dims {
            if !seen.insert(*dim) {
                return Err(ToolError::InvalidInput);
            }
        }
        if params.limit.is_some() || params.cursor.is_some() || params.compact {
            return Err(ToolError::InvalidInput);
        }
        Some(dims)
    } else {
        None
    };

    if params.fields.as_ref().is_some_and(Vec::is_empty) {
        return Err(ToolError::InvalidInput);
    }
    let mut fields = params.fields.unwrap_or_default();
    if !fields.is_empty() {
        fields.sort_unstable();
        if params.compact
            || group_by.is_some()
            || fields.len() > ACTIVITY_FIELDS.len()
            || fields
                .iter()
                .any(|key| !ACTIVITY_FIELDS.contains(&key.as_str()))
            || fields.windows(2).any(|pair| pair[0] == pair[1])
        {
            return Err(ToolError::InvalidInput);
        }
    }
    let (default, max) = if fields.is_empty() {
        (default_limit(), MAX_LIMIT)
    } else {
        (PROJECTED_LIMIT, PROJECTED_LIMIT)
    };
    let limit = params.limit.unwrap_or(default);
    if !(1..=max).contains(&limit) {
        return Err(ToolError::InvalidInput);
    }

    let roles = if let Some(roles) = params.roles {
        if roles.is_empty() || roles.len() > ActivityRole::ALL.len() {
            return Err(ToolError::InvalidInput);
        }
        let groups_by_person = group_by
            .as_ref()
            .is_some_and(|dims| dims.contains(&GroupByDimension::Person));
        if person.is_none() && entity.is_none() && !groups_by_person {
            return Err(ToolError::InvalidInput);
        }
        let deduped: BTreeSet<ActivityRole> = roles.into_iter().collect();
        Some(deduped.into_iter().collect())
    } else {
        None
    };

    if params.day.is_some() && (params.day_from.is_some() || params.day_to.is_some()) {
        return Err(ToolError::ActivityDayArguments);
    }

    let normalized_day = super::normalize_day(params.day)?;
    let normalized_from = super::normalize_day(params.day_from)?;
    let normalized_to = super::normalize_day(params.day_to)?;

    let (from, to) = if let Some(day) = normalized_day.clone() {
        (day.clone(), day)
    } else {
        match (normalized_from, normalized_to) {
            (None, None) => {
                let today = jiff::Timestamp::now()
                    .to_zoned_datetime(owner_zone.clone())
                    .strftime("%Y%m%d")
                    .to_string();
                (today.clone(), today)
            }
            (Some(f), None) => (f.clone(), f),
            (None, Some(t)) => (t.clone(), t),
            (Some(f), Some(t)) => (f, t),
        }
    };

    if to < from {
        return Err(ToolError::ActivityDayArguments);
    }

    Ok(ValidatedListActivities {
        day: normalized_day,
        from,
        to,
        facet: params.facet,
        entity,
        person,
        roles,
        activity,
        group_by,
        compact: params.compact,
        fields,
        limit,
        cursor: params.cursor,
    })
}

pub(crate) fn validate_get_sources(
    params: Option<&Value>,
) -> Result<ValidatedGetActivitySources, ToolError> {
    let params = match params {
        None | Some(Value::Null) => return Err(ToolError::InvalidInput),
        Some(val) => val,
    };
    let params = serde_json::from_value::<GetSourcesParams>(params.clone())
        .map_err(|_| ToolError::InvalidInput)?;

    if params.reference.is_empty() || params.reference.len() > MAX_OPAQUE_REFERENCE_BYTES {
        return Err(ToolError::InvalidInput);
    }
    if !optional_string_within_limit(&params.cursor, MAX_OPAQUE_REFERENCE_BYTES) {
        return Err(ToolError::InvalidInput);
    }

    Ok(ValidatedGetActivitySources {
        reference: params.reference,
        cursor: params.cursor,
    })
}

pub(crate) fn activity_title(record: &Map<String, Value>) -> String {
    for key in ["title", "description", "activity", "id"] {
        if let Some(val) = record.get(key).and_then(Value::as_str) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                if matches!(key, "activity" | "id") {
                    return trimmed
                        .replace('_', " ")
                        .split_whitespace()
                        .map(|part| {
                            let mut chars = part.chars();
                            chars
                                .next()
                                .map(|first| {
                                    first.to_uppercase().collect::<String>() + chars.as_str()
                                })
                                .unwrap_or_default()
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                } else {
                    return trimmed.to_string();
                }
            }
        }
    }
    "untitled activity".to_string()
}

fn parse_time_string_to_seconds(s: &str) -> Option<u32> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 2 {
        let h = parts[0].parse::<u32>().ok()?;
        let m = parts[1].parse::<u32>().ok()?;
        if h < 24 && m < 60 {
            return Some(h * 3600 + m * 60);
        }
    } else if parts.len() == 3 {
        let h = parts[0].parse::<u32>().ok()?;
        let m = parts[1].parse::<u32>().ok()?;
        let sec = parts[2].parse::<u32>().ok()?;
        if h < 24 && m < 60 && sec < 60 {
            return Some(h * 3600 + m * 60 + sec);
        }
    }
    None
}

pub(crate) fn activity_times_and_duration(
    record: &Map<String, Value>,
) -> (Option<String>, Option<String>, Option<u64>) {
    if let Some(segments) = record.get("segments").and_then(Value::as_array)
        && !segments.is_empty()
    {
        let spans: Vec<(u64, u64)> = (segments.iter())
            .filter_map(|segment| segment_start_and_length(segment.as_str()?))
            .collect();
        // Only a time of day is given, so an end past midnight starts again at 0.
        let clock = |at: u64| format!("{:02}:{:02}:{:02}", at / 3600 % 24, at % 3600 / 60, at % 60);
        let start = spans.first().map(|(start, _)| clock(*start));
        let end = (spans.iter())
            .map(|(start, length)| start.saturating_add(*length))
            .max()
            .map(clock);
        let duration = (!spans.is_empty()).then(|| spans.iter().map(|(_, length)| length).sum());
        return (start, end, duration);
    }

    let start = record
        .get("start")
        .and_then(Value::as_str)
        .map(str::to_string);
    let end = record
        .get("end")
        .and_then(Value::as_str)
        .map(str::to_string);
    let duration = match (&start, &end) {
        (Some(s), Some(e)) => {
            if let (Some(sec_s), Some(sec_e)) = (
                parse_time_string_to_seconds(s),
                parse_time_string_to_seconds(e),
            ) {
                if sec_e >= sec_s {
                    Some((sec_e - sec_s) as u64)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    };
    (start, end, duration)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ActivityPeople {
    pub participants: Vec<String>,
    pub heard: Vec<String>,
    pub corresponded: Vec<String>,
    pub in_photo: Vec<String>,
    pub mentioned: Vec<String>,
    pub on_screen: Vec<String>,
    /// Voices heard that the journal has no name for.
    pub unnamed_voices: usize,
}

/// How strongly a role places someone in an activity; a name recorded under
/// two roles is listed under the stronger.
fn role_rank(role: &str, photo_record: bool) -> u8 {
    match role {
        "attendee" => 5,
        "heard" => 4,
        "corresponded" => 3,
        "visible" if photo_record => 2,
        "visible" => 0,
        _ => 1,
    }
}

/// Classifies an activity's participants into participants, heard, in_photo,
/// mentioned, and on-screen names.
#[cfg(test)]
pub(crate) fn activity_people(record: &Map<String, Value>) -> ActivityPeople {
    activity_people_across(std::iter::once(record))
}

/// The people of one moment, read from every facet's copy of it. Each name is
/// listed once, under the strongest role any copy gives it, in the order the
/// copies first name it. A voice with no name is counted, never listed.
#[cfg(test)]
pub(crate) fn activity_people_across<'a>(
    records: impl Iterator<Item = &'a Map<String, Value>>,
) -> ActivityPeople {
    activity_people_in_context(records, None, None, None, None)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedParticipant {
    /// What they are called now.
    pub(crate) name: String,
    /// The names the records have for them.
    pub(crate) written: Vec<String>,
    pub(crate) entity_ids: Vec<String>,
    pub(crate) role: ActivityRole,
}

impl ResolvedParticipant {
    /// Every name that says it's them, the one they have now first.
    fn names(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.name).chain(&self.written)
    }
}

/// An activity's record with the facet it's from, when the caller has it. A
/// facet can hide a name the others show.
pub(crate) struct FacetRecord<'a> {
    facet_dir: Option<&'a str>,
    record: &'a Map<String, Value>,
}

impl<'a> From<&'a Map<String, Value>> for FacetRecord<'a> {
    fn from(record: &'a Map<String, Value>) -> Self {
        Self {
            facet_dir: None,
            record,
        }
    }
}

impl<'a> From<(&'a str, &'a Map<String, Value>)> for FacetRecord<'a> {
    fn from((facet_dir, record): (&'a str, &'a Map<String, Value>)) -> Self {
        Self {
            facet_dir: Some(facet_dir),
            record,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ResolvedMomentPeople {
    pub(crate) participants: Vec<ResolvedParticipant>,
    pub(crate) unnamed_voices: usize,
}

impl ResolvedMomentPeople {
    fn to_activity_people(&self) -> ActivityPeople {
        let mut people = ActivityPeople {
            unnamed_voices: self.unnamed_voices,
            ..ActivityPeople::default()
        };
        let push_unique = |bucket: &mut Vec<String>, name: &str| {
            if !bucket.iter().any(|known| known.eq_ignore_ascii_case(name)) {
                bucket.push(name.to_owned());
            }
        };
        for participant in &self.participants {
            match participant.role {
                ActivityRole::Attendee => push_unique(&mut people.participants, &participant.name),
                ActivityRole::Heard => push_unique(&mut people.heard, &participant.name),
                ActivityRole::Corresponded => {
                    push_unique(&mut people.corresponded, &participant.name)
                }
                ActivityRole::InPhoto => push_unique(&mut people.in_photo, &participant.name),
                ActivityRole::Mentioned => push_unique(&mut people.mentioned, &participant.name),
                ActivityRole::OnScreen => push_unique(&mut people.on_screen, &participant.name),
            }
        }
        people
    }
}

/// The people of one moment, from every facet's copy of it, each once. With
/// `owner`, they are called what they are called now, and whoever the owner hid
/// is left out: by what the copy's facet hides when the caller says which that
/// is, and by what any facet hides when it doesn't.
pub(crate) fn resolve_activity_participants<'a>(
    records: impl Iterator<Item = impl Into<FacetRecord<'a>>>,
    journal_root: Option<&Path>,
    day: Option<&str>,
    mut photo_cache: Option<&mut BTreeMap<(String, String), ImageSegmentKind>>,
    owner: Option<&crate::people_view::OwnerIdentity>,
) -> ResolvedMomentPeople {
    let mut local_cache = BTreeMap::new();
    let mut named = Vec::new();
    let mut ranks = Vec::new();
    let mut unnamed_voices = 0usize;
    for record in records {
        let FacetRecord { facet_dir, record } = record.into();
        let Some(entries) = record.get("participation").and_then(Value::as_array) else {
            continue;
        };
        let mut photo_record: Option<bool> = None;
        let mut voices = 0usize;
        for entry in entries.iter().filter_map(Value::as_object) {
            let Some(name) = entry.get("name").and_then(Value::as_str) else {
                continue;
            };
            let written = name.trim();
            if written.is_empty() {
                continue;
            }
            let role = entry
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let explicit_id = entry
                .get("entity_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let person = match owner {
                Some(owner) => match owner.sees(facet_dir, written, explicit_id) {
                    Some(person) => person,
                    None => continue,
                },
                None => NamedPerson {
                    entity_id: explicit_id.map(str::to_owned),
                    name: written.to_owned(),
                },
            };
            if solstone_core_entity::is_placeholder_name(&person.name) {
                // Counted only where it was heard: an attendee or a heard voice.
                if role_rank(role, false) >= 4 {
                    voices += 1;
                }
                continue;
            }
            let is_photo = if role == "visible" {
                *photo_record.get_or_insert_with(|| match (journal_root, day) {
                    (Some(root), Some(day_key)) => {
                        let cache = photo_cache.as_deref_mut().unwrap_or(&mut local_cache);
                        is_real_photo_record(root, day_key, record, cache)
                    }
                    _ => false,
                })
            } else {
                false
            };
            named.push((written.to_owned(), person));
            ranks.push(role_rank(role, is_photo));
        }
        // Copies hear the same recording, so the most any one copy counted.
        unnamed_voices = unnamed_voices.max(voices);
    }
    let participants = each_person(named)
        .into_iter()
        .map(|each| {
            let rank = each.entries.iter().map(|entry| ranks[*entry]).max();
            ResolvedParticipant {
                name: each.person.name,
                written: each.written,
                entity_ids: each.person.entity_id.into_iter().collect(),
                role: ActivityRole::from_rank(rank.unwrap_or_default()),
            }
        })
        .collect();
    ResolvedMomentPeople {
        participants,
        unnamed_voices,
    }
}

/// Like `activity_people_across`, resolving real photo provenance when
/// `journal_root` and `day` are given (so `visible` on an `import.image`
/// photo splits into `in_photo` while screen captures and imported screenshots
/// remain `on_screen`) and, with `owner`, reading each name as
/// [`resolve_activity_participants`] does.
pub(crate) fn activity_people_in_context<'a>(
    records: impl Iterator<Item = impl Into<FacetRecord<'a>>>,
    journal_root: Option<&Path>,
    day: Option<&str>,
    photo_cache: Option<&mut BTreeMap<(String, String), ImageSegmentKind>>,
    owner: Option<&crate::people_view::OwnerIdentity>,
) -> ActivityPeople {
    resolve_activity_participants(records, journal_root, day, photo_cache, owner)
        .to_activity_people()
}

/// A folded moment's record and its copies, each with its facet's directory.
pub(crate) fn facet_records<'a>(
    facet_dir: &'a str,
    record: &'a Map<String, Value>,
    copies: &'a [(String, Map<String, Value>)],
) -> impl Iterator<Item = (&'a str, &'a Map<String, Value>)> {
    let copies = copies.iter().map(|(dir, copy)| (dir.as_str(), copy));
    std::iter::once((facet_dir, record)).chain(copies)
}

/// What kind of activity the journal recorded: meeting, writing and so on,
/// in its own word.
pub(crate) fn activity_kind(record: &Map<String, Value>) -> Option<String> {
    let kind = record.get("activity").and_then(Value::as_str)?.trim();
    (!kind.is_empty()).then(|| kind.replace('_', " "))
}

pub(crate) fn activity_entities(record: &Map<String, Value>) -> Vec<String> {
    record
        .get("active_entities")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|e| !e.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Per-request cached resolver for activity entity names.
///
/// When an activity record explicitly carries `"active_entities"` as a JSON
/// array (including `[]`), those trimmed non-empty strings are returned, but
/// for any the owner hid. Only when `"active_entities"` is absent or `null` does
/// the resolver inspect in-scope, live segments' `talents/sense.json` through
/// [`crate::may_see::segment_sense_entities_within`], filtering out the journal
/// owner, blocked live entities, and retired entity slugs.
pub(crate) struct ActivityEntityResolver<'a> {
    journal_root: &'a Path,
    snapshot: &'a ConnectionReadSnapshot,
    facets_boundary: Option<solstone_core_indexer_query::ConnectionBoundary>,
    journal_handle: Option<Option<solstone_core_journal_io::JournalRoot>>,
    declarations: Option<Option<solstone_core_indexer_store::classification::FacetDeclarationSet>>,
    exclusions: OnceCell<Arc<ActivityEntityExclusions>>,
    day_segments: BTreeMap<String, Vec<solstone_core_journal_io::paths::Segment>>,
    sense_cache: BTreeMap<(String, String, String), Vec<String>>,
}

impl<'a> ActivityEntityResolver<'a> {
    pub(crate) fn new(journal_root: &'a Path, snapshot: &'a ConnectionReadSnapshot) -> Self {
        let facets_boundary = snapshot
            .categories
            .contains(&AdmittedCategory::Facets)
            .then(|| crate::dispatch::boundary(snapshot, Some(AdmittedCategory::Facets), None));
        Self {
            journal_root,
            snapshot,
            facets_boundary,
            journal_handle: None,
            declarations: None,
            exclusions: OnceCell::new(),
            day_segments: BTreeMap::new(),
            sense_cache: BTreeMap::new(),
        }
    }

    /// Use what `owner` was read with, if it was, instead of reading every
    /// entity again.
    pub(crate) fn sharing(self, owner: Option<&crate::people_view::OwnerIdentity>) -> Self {
        Self {
            exclusions: owner.map_or_else(OnceCell::new, |owner| owner.exclusions().into()),
            ..self
        }
    }

    /// A chronological aggregate never needs another day's segments.
    pub(crate) fn finish_day(&mut self) {
        self.day_segments.clear();
        self.sense_cache.clear();
    }

    fn exclusions(&self) -> &ActivityEntityExclusions {
        self.exclusions
            .get_or_init(|| Arc::new(ActivityEntityExclusions::load(self.journal_root)))
    }

    /// Resolve entity names for one activity record, deduplicated case-insensitively
    /// while preserving first-seen spelling and order.
    pub(crate) fn resolve_record(
        &mut self,
        facet_dir: &str,
        day: &str,
        record: &Map<String, Value>,
    ) -> Vec<String> {
        self.resolve_record_matching(facet_dir, day, record, |name| Some(name.to_owned()))
    }

    /// Keep the first spelling even if it is filtered out. Restricting
    /// mentions to a page saves checking unrelated names against every
    /// exclusion. Nothing is returned until the facet check succeeds.
    pub(crate) fn resolve_record_matching<T>(
        &mut self,
        facet_dir: &str,
        day: &str,
        record: &Map<String, Value>,
        select: impl Fn(&str) -> Option<T>,
    ) -> Vec<T> {
        if record
            .get("active_entities")
            .is_some_and(|value| !value.is_null())
        {
            let mut deduped = Vec::new();
            let mut seen = BTreeSet::new();
            for entity in activity_entities(record) {
                let folded = fold_literal(&entity);
                if !folded.is_empty()
                    && seen.insert(folded)
                    && let Some(value) = select(&entity)
                    && !self.exclusions().hides(facet_dir, &entity)
                {
                    deduped.push(value);
                }
            }
            return deduped;
        }
        if !self.snapshot.categories.contains(&AdmittedCategory::Facets) {
            return Vec::new();
        }
        let has_segments = record
            .get("segments")
            .and_then(Value::as_array)
            .is_some_and(|segs| !segs.is_empty());
        if !has_segments {
            return Vec::new();
        }
        let Some(facets_boundary) = self.facets_boundary.clone() else {
            return Vec::new();
        };

        let rel_path = format!("facets/{facet_dir}/activities/{day}.jsonl");
        let candidates = crate::segment_links::activity_segment_candidates_cached(
            self.journal_root,
            &rel_path,
            record,
            &mut self.day_segments,
        );
        if candidates.is_empty() {
            return Vec::new();
        }

        if self.journal_handle.is_none() {
            self.journal_handle =
                Some(solstone_core_journal_io::JournalRoot::open(self.journal_root).ok());
        }
        if self.declarations.is_none() {
            self.declarations = Some(
                solstone_core_indexer_store::classification::FacetDeclarationSet::from_journal(
                    self.journal_root,
                )
                .ok(),
            );
        }
        let (Some(Some(root)), Some(Some(declarations))) =
            (self.journal_handle.as_ref(), self.declarations.as_ref())
        else {
            return Vec::new();
        };
        let exclusions = self
            .exclusions
            .get_or_init(|| Arc::new(ActivityEntityExclusions::load(self.journal_root)));

        let mut resolved = Vec::new();
        let mut seen = BTreeSet::new();
        for segment in candidates {
            let Ok(identity) = segment.record_identity() else {
                continue;
            };
            let cache_key = (
                day.to_owned(),
                identity.stream.to_owned(),
                identity.name.to_owned(),
            );
            let names = self.sense_cache.entry(cache_key).or_insert_with(|| {
                crate::may_see::segment_sense_entities_within(
                    self.journal_root,
                    root,
                    &facets_boundary,
                    declarations,
                    day,
                    identity.stream,
                    identity.name,
                    &segment,
                )
                .into_iter()
                .filter(|name| !exclusions.excludes(name))
                .collect()
            });
            for name in names.iter() {
                let folded = fold_literal(name);
                // One segment can be read for several facets, each with its
                // own hidden names.
                if !folded.is_empty()
                    && seen.insert(folded)
                    && let Some(value) = select(name)
                    && !exclusions.hides(facet_dir, name)
                {
                    resolved.push(value);
                }
            }
        }
        resolved
    }

    /// Resolve and merge entity names across a folded moment's primary record
    /// and allowed sibling copies, deduplicated case-insensitively while
    /// preserving first-seen spelling and order.
    pub(crate) fn resolve_moment<'b>(
        &mut self,
        day: &str,
        copies: impl IntoIterator<Item = (&'b str, &'b Map<String, Value>)>,
    ) -> Vec<String> {
        let mut merged = Vec::new();
        let mut seen = BTreeSet::new();
        for (facet_dir, record) in copies {
            for entity in self.resolve_record(facet_dir, day, record) {
                let folded = fold_literal(&entity);
                if !folded.is_empty() && seen.insert(folded) {
                    merged.push(entity);
                }
            }
        }
        merged
    }
}

/// One item a beside line can name: its span as instants, and the line.
type BesideLine = ((i64, i64), Value);

/// A face's span on its first account's instants.
fn face_span(face: &Value) -> Option<(i64, i64)> {
    let first = face.get("accounts")?.get(0)?;
    let time = |field: &str| {
        solstone_core_format::content::body_records::parse_source_time(first.get(field)?.as_str()?)
            .map(|time| time.timestamp().as_second())
    };
    let (start, end) = (time("start")?, time("end")?);
    (end > start).then_some((start, end))
}

/// What a beside line says of a body face: its kind, the owner's title or the
/// source's label, and its times. No reading values.
fn body_line(face: &Value) -> Value {
    let first = face.get("accounts").and_then(|accounts| accounts.get(0));
    json!({
        "kind": face.get("activity").cloned().unwrap_or(Value::Null),
        "title": face
            .get("title")
            .cloned()
            .or_else(|| first.and_then(|first| first.get("label")).cloned())
            .unwrap_or(Value::Null),
        "start": first.and_then(|first| first.get("start")).cloned().unwrap_or(Value::Null),
        "end": first.and_then(|first| first.get("end")).cloned().unwrap_or(Value::Null),
    })
}

/// Body faces this connection reads that can sit beside a capture activity on
/// `day`: those shown under it and under the day before, for a night.
fn body_lines_near(
    journal_root: &Path,
    body: &mut [(String, solstone_core_location::body_records::Groups)],
    day: &str,
    targets: &mut Vec<String>,
) -> Vec<BesideLine> {
    let previous = solstone_core_time::parse_day(day)
        .and_then(|date| date.yesterday().ok())
        .map(solstone_core_time::day_key);
    let mut lines = Vec::new();
    for on in std::iter::once(day.to_owned()).chain(previous) {
        for (_, groups) in body.iter_mut() {
            for group in groups.on(&on).to_vec() {
                let face = groups.compose(journal_root, &group);
                if !solstone_core_location::body_records::face_still_there(&face) {
                    continue;
                }
                crate::body_source::name_windows(targets, crate::body_source::face_windows(&face));
                let value = solstone_core_location::body_records::face_json(&face);
                if let Some(span) = face_span(&value) {
                    lines.push((span, body_line(&value)));
                }
            }
        }
    }
    lines
}

/// How many days of body groups `list_activities` reads at a time.
const BODY_STRETCH_DAYS: i64 = 31;

/// Capture activities this connection reads that can sit beside a body item
/// shown under `day`: those on it and on the next day, for a night. Beside
/// lines: title and type.
fn capture_lines_on(
    journal_root: &Path,
    facets: &[(String, String, String)],
    day: &str,
) -> Vec<BesideLine> {
    let mut lines = Vec::new();
    let next = solstone_core_location::body_records::next_day(day);
    for on in std::iter::once(day.to_owned()).chain(next) {
        lines.extend(capture_lines_of(journal_root, facets, &on));
    }
    lines
}

fn capture_lines_of(
    journal_root: &Path,
    facets: &[(String, String, String)],
    day: &str,
) -> Vec<BesideLine> {
    let mut lines = Vec::new();
    for (_, facet_dir, _) in facets {
        for record in
            solstone_core_facets::load_activity_records(journal_root, facet_dir, day, false)
                .unwrap_or_default()
        {
            if let Some(span) =
                solstone_core_location::body_records::capture_instants(journal_root, day, &record)
            {
                lines.push((
                    span,
                    json!({"title": activity_title(&record), "activity": record.get("activity").cloned().unwrap_or(Value::Null)}),
                ));
            }
        }
    }
    lines
}

/// A body face as `list_activities` gives it: the owner's title when they set
/// one, else the first account's label, its kind, and every account with its
/// own composed line. Nothing is summed or chosen.
pub(crate) fn body_activity(
    face: &Value,
    facet_title: &str,
    day: &str,
    reference: String,
    zone: &str,
) -> Value {
    let accounts = face
        .get("accounts")
        .cloned()
        .unwrap_or(Value::Array(Vec::new()));
    let first = accounts.get(0).cloned().unwrap_or(Value::Null);
    let title = face
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            first
                .get("label")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let mut activity = json!({
        "title": title,
        "facet": facet_title,
        "day": day,
        "content_kind": "body",
        "source": "body",
        "kind": face.get("activity").cloned().unwrap_or(Value::Null),
        "start": first.get("start").cloned().unwrap_or(Value::Null),
        "end": first.get("end").cloned().unwrap_or(Value::Null),
        "accounts": accounts,
        "reference": reference,
        "zone": zone,
    });
    for field in ["description", "details"] {
        if let Some(value) = face.get(field) {
            activity[field] = value.clone();
        }
    }
    activity
}

pub(crate) fn sort_activity_key(
    file_day: &str,
    facet_id: &str,
    record: &Map<String, Value>,
) -> (String, String, i64, String) {
    let created_at = record
        .get("created_at")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let id_val = record
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    (
        file_day.to_string(),
        facet_id.to_string(),
        created_at,
        id_val,
    )
}

pub(crate) fn is_path_or_segment_pointer(val: &Value) -> bool {
    match val {
        Value::Object(_) => true,
        Value::String(s) => {
            s.contains('/')
                || s.contains('\\')
                || s.contains(':')
                || s.ends_with(".md")
                || s.ends_with(".json")
                || s.ends_with(".jsonl")
        }
        _ => false,
    }
}

#[cfg(test)]
pub(crate) fn clean_activity_record_for_wire(record: Map<String, Value>) -> Map<String, Value> {
    clean_activity_record_for_wire_with_owner(record, None)
}

pub(crate) fn clean_activity_record_for_wire_with_owner(
    mut record: Map<String, Value>,
    owner: Option<&crate::people_view::OwnerIdentity>,
) -> Map<String, Value> {
    solstone_core_format::content::strip_visual_origins(&mut record);
    record.remove("stream");
    // Bookkeeping keys an earlier build saved beside the words.
    solstone_core_transcripts::derived_speech::strip_bookkeeping(&mut record);
    // Raw activity media links and per-image owner overrides never go out
    // unhydrated; `crate::activity_media::project_activity_media` emits only
    // live-resolved, kind- and scope-granted resource handles separately.
    solstone_core_facets::strip_raw_activity_media(&mut record);
    // The talent's list before the journal judged it: it can name the owner
    // and call someone an attendee the journal found no proof of.
    record.remove("participation_said");
    if let Some(owner) = owner {
        name_people_as_now(&mut record, owner);
    }
    if let Some(src) = record.get("source")
        && is_path_or_segment_pointer(src)
    {
        record.remove("source");
    }
    // What the owner retracted, or wrote over, never reaches their agent: an
    // edit goes out without the values it recorded, and a removed one not at all.
    if let Some(Value::Array(edits)) = record.get_mut("edits") {
        edits.retain(|edit| {
            !edit
                .as_object()
                .is_some_and(solstone_core_facets::edit_removed)
        });
        for edit in edits.iter_mut().filter_map(Value::as_object_mut) {
            edit.remove(solstone_core_facets::EDIT_SET);
            edit.remove(solstone_core_facets::EDIT_BEFORE);
            edit.remove(solstone_core_facets::EDIT_LINES);
            edit.remove(solstone_core_facets::EDIT_SPEAKER);
        }
    }
    record
}

/// Name the people of a record going out as they are now, and take out whoever
/// and whatever the owner hid, or may have. The caller has only the record, so
/// what any facet hides is left out.
fn name_people_as_now(record: &mut Map<String, Value>, owner: &crate::people_view::OwnerIdentity) {
    // An entry's name and id, `entity_id` beside `name` and so on.
    let end = |obj: &Map<String, Value>, name: &str, id: &str| {
        let text = |field: &str| obj.get(field).and_then(Value::as_str).map(str::trim);
        let id = text(id).filter(|id| !id.is_empty()).map(str::to_owned);
        (text(name).unwrap_or_default().to_owned(), id)
    };
    let call = |obj: &mut Map<String, Value>, name: &str, id: &str, person: NamedPerson| {
        obj.insert(name.to_owned(), Value::String(person.name));
        match person.entity_id {
            Some(entity_id) => obj.insert(id.to_owned(), Value::String(entity_id)),
            None => obj.remove(id),
        };
    };
    if let Some(Value::Array(participation)) = record.get_mut("participation") {
        participation.retain_mut(|entry| {
            let Some(obj) = entry.as_object_mut() else {
                return true;
            };
            let (written, entity_id) = end(obj, "name", "entity_id");
            let Some(person) = owner.sees(None, &written, entity_id.as_deref()) else {
                return false;
            };
            call(obj, "name", "entity_id", person);
            true
        });
    }
    const TIE: [(&str, &str); 2] = [("from", "from_entity_id"), ("to", "to_entity_id")];
    // Records written before October 2026 also say who took something on, and
    // for whom.
    const TOOK_ON: [(&str, &str); 2] = [
        ("owner", "owner_entity_id"),
        ("counterparty", "counterparty_entity_id"),
    ];
    for (list, ends) in [
        ("relations", TIE),
        ("commitments", TOOK_ON),
        ("closures", TOOK_ON),
        ("decisions", TOOK_ON),
    ] {
        let Some(Value::Array(entries)) = record.get_mut(list) else {
            continue;
        };
        entries.retain_mut(|entry| {
            let Some(obj) = entry.as_object_mut() else {
                return true;
            };
            for (name, id) in ends {
                let (written, entity_id) = end(obj, name, id);
                // Only a relation can be to a place, so only there does a visible
                // one of that name say that it isn't of someone hidden.
                if owner.hides(None, &written, entity_id.as_deref())
                    || (list != "relations"
                        && owner.hides_person(None, &written, entity_id.as_deref()))
                {
                    return false;
                }
                // The owner, a company or a place stands as it was written.
                if let Some(entity_id) = entity_id
                    && let Some(person) = owner.sees(None, &written, Some(&entity_id))
                    && person.entity_id.is_some()
                {
                    call(obj, name, id, person);
                }
            }
            true
        });
    }
    if let Some(Value::Array(entities)) = record.get_mut("active_entities") {
        entities.retain(|entity| {
            entity
                .as_str()
                .is_none_or(|name| !owner.hides(None, name, None))
        });
    }
}

pub(crate) enum EntityFilter {
    Token {
        entity_id: String,
        folded_name: String,
    },
    /// Words a record's names contain, or the ids and canonical folded names
    /// of reachable entities that the words name (or alias on `whole_journal`)
    /// exactly.
    Literal {
        target: String,
        entity_ids: HashSet<String>,
        folded_names: HashSet<String>,
    },
}

pub(crate) fn resolve_literal_entity_filter(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facets_to_search: &[(String, String, String)],
    raw: &str,
    for_person: bool,
    identities: &mut Option<solstone_core_facets::EntityIdentityMap>,
) -> Result<EntityFilter, DispatchError> {
    let target = fold_literal(raw);
    let mut entity_ids = HashSet::new();
    let mut folded_names = HashSet::new();
    // A record can name an entity by its id (merges before 2.0.82 wrote the
    // survivor's id where its name belonged) or by canonical display name.
    // Words that are a reachable entity's name find those records too when the
    // connection reads entities. On `whole_journal` connections with entities
    // granted, global aliases (`aka`) also match non-principal entities; on
    // facet-scoped connections, `aka` stays excluded.
    if snapshot.categories.contains(&AdmittedCategory::Entities) {
        let allow_aka = crate::dispatch::allows_global_aka(snapshot);
        for (_, facet_dir, _) in facets_to_search {
            if identities.is_none() {
                // Reads every entity in the journal once across all facets.
                *identities = Some(
                    solstone_core_facets::read_identity_map(journal_root)
                        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?,
                );
            }
            let identity_map = identities.as_ref().expect("read above");
            for item in read_scoped_entities_resolved(journal_root, facet_dir, identity_map)? {
                let is_principal = solstone_core_entity::identity_is_principal(&item.identity);
                let canonical = fold_literal(&entity_name(&item.identity));
                // Asked for a person, a place is no one, whatever its names.
                if for_person && crate::dispatch::is_place(&item.identity) {
                    continue;
                }
                let name_matched = (!for_person || !is_principal) && canonical == target;
                let aka_matched = allow_aka
                    && !is_principal
                    && crate::dispatch::entity_aka_matches_exact(&item.identity, &target);
                if name_matched || aka_matched {
                    entity_ids.insert(item.entity_id);
                    if !canonical.is_empty() {
                        folded_names.insert(canonical);
                    }
                }
            }
        }
    }
    Ok(EntityFilter::Literal {
        target,
        entity_ids,
        folded_names,
    })
}

fn resolve_entity_filter(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    facets_to_search: &[(String, String, String)],
    raw: &str,
    for_person: bool,
    identities: &mut Option<solstone_core_facets::EntityIdentityMap>,
) -> Result<EntityFilter, DispatchError> {
    if is_framed_entity_token(raw) {
        if !snapshot.categories.contains(&AdmittedCategory::Entities) {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
        let ReferenceTarget::Entity(entity_ref) = codec()
            .resolve(
                raw,
                ReferenceKind::Entity,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
        else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        let Some((_, facet_dir, _)) = facets_to_search
            .iter()
            .find(|(id, _, _)| id == &entity_ref.facet_id)
        else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        let item = read_scoped_entities(journal_root, facet_dir)?
            .into_iter()
            .find(|item| item.entity_id == entity_ref.entity_id)
            .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
        let name = entity_name(&item.identity);
        Ok(EntityFilter::Token {
            entity_id: entity_ref.entity_id,
            folded_name: fold_literal(&name),
        })
    } else if let Some((entity_id, facet_dir)) =
        crate::names::parse_entity(raw).and_then(|(entity_id, facet)| {
            facets_to_search
                .iter()
                .find(|(id, _, _)| id == &facet)
                .or_else(|| facets_to_search.iter().find(|(_, dir, _)| dir == &facet))
                .map(|(_, dir, _)| (entity_id, dir.clone()))
        })
    {
        // An entity's name in a facet this list reaches: the entity this
        // connection's own list shows there, or not found. Anything else
        // written with an `@` is read as the words it is.
        if !snapshot.categories.contains(&AdmittedCategory::Entities) {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
        let item = read_scoped_entities(journal_root, &facet_dir)?
            .into_iter()
            .find(|item| item.entity_id == entity_id)
            .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
        Ok(EntityFilter::Token {
            entity_id,
            folded_name: fold_literal(&entity_name(&item.identity)),
        })
    } else {
        resolve_literal_entity_filter(
            journal_root,
            snapshot,
            facets_to_search,
            raw,
            for_person,
            identities,
        )
    }
}

/// By id, by the entity's own name as a record wrote it, or by the words asked
/// for, in any name. What someone linked is called now doesn't make them a place
/// that has the same name.
pub(crate) fn participant_matches_filter(
    participant: &ResolvedParticipant,
    filter: &EntityFilter,
) -> bool {
    match filter {
        EntityFilter::Token {
            entity_id,
            folded_name,
        } => {
            participant.entity_ids.iter().any(|id| id == entity_id)
                || (participant.written.iter())
                    .any(|name| name == entity_id || fold_literal(name) == *folded_name)
        }
        EntityFilter::Literal {
            target,
            entity_ids,
            folded_names,
        } => {
            participant
                .entity_ids
                .iter()
                .any(|id| entity_ids.contains(id))
                || (participant.written.iter()).any(|name| {
                    entity_ids.contains(name) || folded_names.contains(&fold_literal(name))
                })
                || (participant.names()).any(|name| fold_literal(name).contains(target.as_str()))
        }
    }
}

fn entity_names_match_filter(entities: &[String], filter: &EntityFilter) -> bool {
    entities.iter().any(|entity| match filter {
        EntityFilter::Token {
            entity_id,
            folded_name,
        } => entity == entity_id || fold_literal(entity) == *folded_name,
        EntityFilter::Literal {
            target,
            entity_ids,
            folded_names,
        } => {
            let folded = fold_literal(entity);
            entity_ids.contains(entity)
                || folded_names.contains(&folded)
                || folded.contains(target.as_str())
        }
    })
}

fn record_matches_activity_filter(record: &Map<String, Value>, wanted: &[String]) -> bool {
    if wanted.is_empty() {
        return true;
    }
    activity_kind(record)
        .map(|kind| normalize_activity_type(&kind))
        .is_some_and(|kind| wanted.iter().any(|target| target == &kind))
}

fn effective_rollup_roles(request: &ValidatedListActivities) -> Option<&[ActivityRole]> {
    if let Some(ref roles) = request.roles {
        Some(roles.as_slice())
    } else if request
        .group_by
        .as_ref()
        .is_some_and(|dims| dims.contains(&GroupByDimension::Person))
    {
        Some(ActivityRole::DEFAULT_PERSON_GROUP)
    } else {
        None
    }
}

const NO_ACTIVITIES_NOTE: &str = "no activities. this connection can see none that match. this is a complete answer, not an error.";

fn count_distinct_activity_days<'a>(days: impl IntoIterator<Item = &'a str>) -> usize {
    let mut distinct = BTreeSet::new();
    for day in days {
        if solstone_core_journal_io::is_day_key(day) {
            distinct.insert(day);
        }
    }
    distinct.len()
}

fn activities_list_response_value(
    activities: Vec<Value>,
    days_returned: usize,
    next_cursor: Option<String>,
    body_withheld: bool,
) -> Value {
    let returned = activities.len();
    let has_more = next_cursor.is_some();
    let mut response = Map::new();
    response.insert("returned".to_owned(), json!(returned));
    response.insert("days_returned".to_owned(), json!(days_returned));
    response.insert("has_more".to_owned(), Value::Bool(has_more));
    if has_more {
        response.insert("truncated".to_owned(), Value::Bool(true));
    }
    if let Some(next_cursor) = next_cursor {
        response.insert("next_cursor".to_owned(), json!(next_cursor));
    }
    response.insert("activities".to_owned(), Value::Array(activities));
    if body_withheld {
        response.insert(
            "body_note".to_owned(),
            json!(crate::body_source::BODY_NOT_GRANTED),
        );
    }
    Value::Object(response)
}

fn empty_activities_response_value(request: &ValidatedListActivities) -> Value {
    if let Some(ref dims) = request.group_by {
        let mut response = json!({
            "group_by": dims.iter().map(|d| d.as_str()).collect::<Vec<_>>(),
            "groups": [],
            "groups_count": 0,
            "total": {
                "count": 0,
                "timed_count": 0,
                "start_time_count": 0,
                "duration_sec": 0,
            },
        });
        if let Some(roles) = effective_rollup_roles(request) {
            response["roles"] = json!(roles.iter().map(|r| r.as_str()).collect::<Vec<_>>());
        }
        response
    } else {
        activities_list_response_value(Vec::new(), 0, None, false)
    }
}

fn empty_activities_response(request: &ValidatedListActivities) -> Prepared {
    Prepared::new(empty_activities_response_value(request), 0, Vec::new())
        .when_empty(NO_ACTIVITIES_NOTE)
}

/// Local start hour (`0..=23`) for `group_by: ["hour"]`, sorting timed hours
/// `0..=23` before untimed (`None`, serialized as `null`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HourKey(Option<u8>);

impl Ord for HourKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.0, other.0) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    }
}

impl PartialOrd for HourKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn start_hour_from_str(
    raw: &str,
    owner_zone: &solstone_core_journal_config::TimeZone,
) -> Option<u8> {
    local_start_seconds(raw, owner_zone).map(|seconds| (seconds / 3600) as u8)
}

fn local_start_seconds(
    raw: &str,
    owner_zone: &solstone_core_journal_config::TimeZone,
) -> Option<u32> {
    let trimmed = raw.trim();
    if let Some(seconds) = parse_time_string_to_seconds(trimmed) {
        return Some(seconds);
    }
    let parsed = solstone_core_format::content::body_records::parse_source_time(trimmed)?;
    let local = parsed.timestamp().to_zoned_datetime(owner_zone.clone());
    Some(local.hour() as u32 * 3600 + local.minute() as u32 * 60 + local.second() as u32)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum GroupKeyPart {
    Month(String),
    Day(String),
    Hour(HourKey),
    Facet {
        title_folded: String,
        id: String,
        title: String,
    },
    Activity(Option<String>),
    Person(String),
}

#[derive(Default)]
struct GroupBucket {
    count: usize,
    timed_count: usize,
    start_time_count: usize,
    duration_sec: u64,
    days: BTreeSet<String>,
    person_display: Option<String>,
    last_day_items: Vec<usize>,
}

fn day_to_month(day: &str) -> String {
    match (day.get(0..4), day.get(4..6)) {
        (Some(year), Some(month)) => format!("{year}-{month}"),
        _ => day.to_owned(),
    }
}

/// Select only values from the authorized full row, then measure the exact
/// literal JSON an agent receives (strings can grow when made inert).
fn project_activity(
    mut row: Value,
    fields: &[String],
    zone: &solstone_core_journal_config::TimeZone,
) -> Value {
    let mut selected = Map::new();
    for field in fields {
        let value = match field.as_str() {
            "local_start" => row["start"]
                .as_str()
                .and_then(|s| local_start_seconds(s, zone))
                .map(|s| {
                    json!(format!(
                        "{:02}:{:02}:{:02}",
                        s / 3600,
                        (s / 60) % 60,
                        s % 60
                    ))
                }),
            "description" => row["description"].as_str().map(Value::from),
            "place_words" => row.pointer("/place/words").cloned(),
            _ => row.get(field).cloned(),
        };
        if let Some(value) = value {
            selected.insert(field.clone(), value);
        }
    }
    row = Value::Object(selected);
    crate::dispatch::literal_journal_values(&mut row, &[]);
    row
}

pub(crate) fn execute_list(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedListActivities,
) -> Result<Prepared, DispatchError> {
    let available = available_facets(journal_root, snapshot)?;
    let all_facets: Vec<(String, String, String)> = available
        .into_iter()
        .map(|(id, dir, decl)| {
            let title = decl.as_ref().map_or_else(
                || dir.clone(),
                |v| {
                    if v.title.is_empty() {
                        dir.clone()
                    } else {
                        v.title.clone()
                    }
                },
            );
            (id, dir, title)
        })
        .collect();

    let facets_to_search: Vec<(String, String, String)> =
        if let Some(ref facet_filter) = request.facet {
            let matching: Vec<_> = all_facets
                .into_iter()
                .filter(|(id, dir, _)| id == facet_filter || dir == facet_filter)
                .collect();
            if matching.is_empty() {
                return Ok(empty_activities_response(&request));
            }
            matching
        } else {
            all_facets
        };

    let mut filter_identities = None;
    let entity_filter: Option<EntityFilter> = match request.entity.as_deref() {
        Some(raw) => Some(resolve_entity_filter(
            journal_root,
            principal,
            snapshot,
            &facets_to_search,
            raw,
            false,
            &mut filter_identities,
        )?),
        None => None,
    };
    let person_filter: Option<EntityFilter> = match request.person.as_deref() {
        Some(raw) => Some(resolve_entity_filter(
            journal_root,
            principal,
            snapshot,
            &facets_to_search,
            raw,
            true,
            &mut filter_identities,
        )?),
        None => None,
    };
    let has_person_or_entity = entity_filter.is_some() || person_filter.is_some();

    // Keep the opaque continuation bounded even for a maximum-length set of filters.
    let query_hash = (!request.fields.is_empty()).then(|| {
        let filters = json!([
            request.day,
            request.from,
            request.to,
            request.facet,
            request.entity,
            request.person,
            request.role_tokens(),
            request.activity,
            request.fields
        ]);
        crate::activity_admit::hex_encode(&Sha256::digest(filters.to_string().as_bytes()))
    });
    let mut cursor_bound = None;
    let mut projection_bound = None;
    if let Some(token) = &request.cursor {
        let target = codec()
            .resolve(
                token,
                ReferenceKind::ActivityList,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?;
        match target {
            ReferenceTarget::ActivityList(c)
                if query_hash.is_none()
                    && c.day == request.day
                    && c.from.as_deref() == Some(&request.from)
                    && c.to.as_deref() == Some(&request.to)
                    && c.facet == request.facet
                    && c.entity == request.entity
                    && c.person == request.person
                    && c.roles == request.role_tokens()
                    && c.activity == request.activity
                    && c.compact == request.compact =>
            {
                cursor_bound = Some((c.last_day, c.last_facet, c.last_created_at, c.last_id));
            }
            ReferenceTarget::ProjectedActivityList(c)
                if query_hash.as_ref() == Some(&c.query_hash) =>
            {
                projection_bound = Some(c);
            }
            _ => return Err(DispatchError::Tool(ToolError::ReferenceNotFound)),
        }
    }

    struct CollectedItem {
        sort_key: (String, String, i64, String),
        record: Map<String, Value>,
        facet_id: String,
        facet_dir: String,
        facet_title: String,
        day: String,
        file_digest: String,
        rec_identity: String,
        /// A body record's group as this connection reads it, and the
        /// stretch it was read in; composed once the item is on the page.
        group: Option<(usize, solstone_core_location::body_records::Group)>,
        /// The other facets holding a copy of this moment, by title, and
        /// those copies' facet directories and records.
        also_in: Vec<String>,
        copies: Vec<(String, Map<String, Value>)>,
        /// Cached resolved participants across primary + copies, computed once
        /// when person/role filtering, `group_by: ["person"]`, or full row
        /// serialization needs it.
        resolved_people: Option<ResolvedMomentPeople>,
        /// Cached resolved entities across primary + copies, computed once
        /// when `entity` filtering or full row serialization needs it.
        resolved_entities: Option<Vec<String>>,
    }

    impl CollectedItem {
        fn anchor_hash(&self) -> String {
            let anchor = json!([self.sort_key, self.rec_identity, self.file_digest]);
            crate::activity_admit::hex_encode(&Sha256::digest(anchor.to_string().as_bytes()))
        }
    }

    let mut collected = Vec::new();
    let mut targets = Vec::new();
    let gate = crate::body_source::window_gate(journal_root, snapshot);
    // Each facet's body groups this connection reads, grouped once: from the
    // day before the first day this page can show (a night beside it) to the
    // range's last. Nothing anchored before a cursor's day can be on its page.
    let first_shown = projection_bound
        .as_ref()
        .map(|bound| &bound.day)
        .or_else(|| cursor_bound.as_ref().map(|(day, ..)| day))
        .unwrap_or(&request.from);
    let before_from = solstone_core_time::parse_day(first_shown)
        .and_then(|date| date.yesterday().ok())
        .map_or_else(|| first_shown.clone(), solstone_core_time::day_key);
    // Body rows as read, by facet, day and id, until their groups are read.
    let mut body_rows: BTreeMap<(String, String, String), CollectedItem> = BTreeMap::new();
    // A body record or Strava line this connection would list with the body
    // permission, so the answer says it needs it.
    let mut body_withheld = false;

    for (facet_id, facet_dir, facet_title) in &facets_to_search {
        let stems = solstone_core_facets::list_activity_day_stems(journal_root, facet_dir)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        for day in stems {
            if day < request.from || day > request.to {
                continue;
            }
            targets.push(format!("facets/{facet_dir}/activities/{day}.jsonl"));
            let bytes = crate::activity_admit::activity_day_bytes(journal_root, facet_dir, &day)
                .map_err(DispatchError::Tool)?
                .ok_or(DispatchError::Tool(ToolError::FileUnreadable))?;
            let normalized = solstone_core_facets::parse_activity_records_strict(&bytes)
                .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
            let file_digest = crate::activity_admit::hex_encode(&Sha256::digest(&bytes));
            let Ok(text) = String::from_utf8(bytes) else {
                return Err(DispatchError::Tool(ToolError::FileUnreadable));
            };
            let mut raw_rows = Vec::new();
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let Ok(Value::Object(record)) = serde_json::from_str::<Value>(trimmed) else {
                    return Err(DispatchError::Tool(ToolError::FileUnreadable));
                };
                raw_rows.push((record, trimmed.to_owned()));
            }
            if raw_rows.len() != normalized.len() {
                return Err(DispatchError::Tool(ToolError::FileUnreadable));
            }
            // The same test every read of one of these records makes again.
            let judged = crate::may_see::ActivityDay::new(
                journal_root,
                snapshot,
                facet_dir,
                &day,
                &normalized,
            );
            for (record, trimmed) in raw_rows {
                // Identity stays the raw line, not the normalized object.
                match judged.shows(&record) {
                    crate::may_see::Shown::Yes => {}
                    crate::may_see::Shown::No => continue,
                    // A body record or Strava line this connection would list
                    // with the body permission, so the answer says it needs it.
                    crate::may_see::Shown::NeedsBody => {
                        body_withheld = body_withheld
                            || (!has_person_or_entity
                                && record_matches_activity_filter(&record, &request.activity));
                        continue;
                    }
                }
                if solstone_core_facets::is_body_record(&record) {
                    // A body record shows as its face, only for windows this
                    // connection reads; it names no entity or person, so those
                    // filters leave it out.
                    if !has_person_or_entity
                        && record_matches_activity_filter(&record, &request.activity)
                        && let Some(id) = record.get("id").and_then(Value::as_str)
                    {
                        body_rows.insert(
                            (facet_dir.clone(), day.clone(), id.to_owned()),
                            CollectedItem {
                                sort_key: sort_activity_key(&day, facet_id, &record),
                                rec_identity: crate::activity_admit::compute_record_identity(
                                    &record, &trimmed,
                                ),
                                record,
                                facet_id: facet_id.clone(),
                                facet_dir: facet_dir.clone(),
                                facet_title: facet_title.clone(),
                                day: day.clone(),
                                file_digest: file_digest.clone(),
                                group: None,
                                also_in: Vec::new(),
                                copies: Vec::new(),
                                resolved_people: None,
                                resolved_entities: None,
                            },
                        );
                    }
                    continue;
                }
                let rec_identity =
                    crate::activity_admit::compute_record_identity(&record, &trimmed);
                let sort_key = sort_activity_key(&day, facet_id, &record);
                collected.push(CollectedItem {
                    sort_key,
                    record,
                    facet_id: facet_id.clone(),
                    facet_dir: facet_dir.clone(),
                    facet_title: facet_title.clone(),
                    day: day.clone(),
                    file_digest: file_digest.clone(),
                    rec_identity,
                    group: None,
                    also_in: Vec::new(),
                    copies: Vec::new(),
                    resolved_people: None,
                    resolved_entities: None,
                });
            }
        }
    }

    let needs_owner_now = has_person_or_entity
        || request
            .group_by
            .as_ref()
            .is_some_and(|dims| dims.contains(&GroupByDimension::Person))
        || (request.group_by.is_none() && !request.compact);
    let owner = needs_owner_now.then(|| crate::people_view::OwnerIdentity::load(journal_root));
    let mut photo_cache: BTreeMap<(String, String), ImageSegmentKind> = BTreeMap::new();
    let mut entity_resolver =
        ActivityEntityResolver::new(journal_root, snapshot).sharing(owner.as_ref());

    // A moment recorded in several facets is listed once, from the facet it
    // belongs to most, with the others named beside it. Activity-type and
    // role-aware person/entity filters run on the folded moment so multi-facet
    // role promotion matches the rendered row and rollup identically.
    collected.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
    let mut collected: Vec<CollectedItem> = solstone_core_facets::merge_moment_copies(
        collected,
        |item| item.day.as_str(),
        |item| &item.record,
    )
    .into_iter()
    .filter_map(|moment| {
        let mut primary = moment.primary;
        for copy in moment.copies {
            primary.also_in.push(copy.facet_title);
            primary.copies.push((copy.facet_dir, copy.record));
        }
        if !record_matches_activity_filter(&primary.record, &request.activity) {
            return None;
        }
        if has_person_or_entity {
            let resolved = resolve_activity_participants(
                facet_records(&primary.facet_dir, &primary.record, &primary.copies),
                Some(journal_root),
                Some(&primary.day),
                Some(&mut photo_cache),
                owner.as_ref(),
            );
            if let Some(ref pf) = person_filter {
                let person_ok = resolved.participants.iter().any(|participant| {
                    participant_matches_filter(participant, pf)
                        && request
                            .roles
                            .as_ref()
                            .is_none_or(|allowed| allowed.contains(&participant.role))
                });
                if !person_ok {
                    return None;
                }
            }
            if let Some(ref ef) = entity_filter {
                let entity_ok = if person_filter.is_none()
                    && let Some(ref allowed) = request.roles
                {
                    resolved.participants.iter().any(|participant| {
                        participant_matches_filter(participant, ef)
                            && allowed.contains(&participant.role)
                    })
                } else {
                    let entities = entity_resolver.resolve_moment(
                        &primary.day,
                        std::iter::once((primary.facet_dir.as_str(), &primary.record))
                            .chain(primary.copies.iter().map(|(dir, rec)| (dir.as_str(), rec))),
                    );
                    let matched = entity_names_match_filter(&entities, ef)
                        || resolved
                            .participants
                            .iter()
                            .any(|participant| participant_matches_filter(participant, ef));
                    primary.resolved_entities = Some(entities);
                    matched
                };
                if !entity_ok {
                    return None;
                }
            }
            primary.resolved_people = Some(resolved);
        }
        Some(primary)
    })
    .collect();

    // Body groups, read a stretch of days at a time from the day before the
    // first this page can show, until the page and the item after it are
    // settled: everything sorts by day first, so nothing on a later day can
    // come before them. Each stretch groups as its days do alone.
    // Compact and group_by modes emit no beside lines, so they skip stretches
    // altogether when no body rows matched.
    let mut body: Vec<(String, solstone_core_location::body_records::Groups)> = Vec::new();
    let need_body_groups =
        !body_rows.is_empty() || (request.group_by.is_none() && !request.compact);
    if need_body_groups
        && let (Some(mut from), Some(last)) = (
            solstone_core_time::parse_day(&before_from),
            solstone_core_time::parse_day(&request.to),
        )
    {
        while from <= last {
            // A stretch reaching past the last representable day ends at `last`.
            let to = from
                .checked_add(Span::new().days(BODY_STRETCH_DAYS - 1))
                .map_or(last, |to| to.min(last));
            let (from_day, to_day) = (
                solstone_core_time::day_key(from),
                solstone_core_time::day_key(to),
            );
            for (_, facet_dir, _) in &facets_to_search {
                let groups = match solstone_core_location::body_records::body_groups_range(
                    journal_root,
                    facet_dir,
                    &from_day,
                    &to_day,
                    Some(&gate),
                    false,
                ) {
                    Ok(groups) => groups,
                    // A body record shows only as its face, so a list that would
                    // hold one can't go on without it; beside lines alone can.
                    Err(_)
                        if !body_rows.is_empty()
                            || (!has_person_or_entity && request.activity.is_empty()) =>
                    {
                        return Err(DispatchError::Tool(ToolError::FileUnreadable));
                    }
                    Err(_) => solstone_core_location::body_records::Groups::default(),
                };
                let mut on = from;
                while on <= to {
                    let day = solstone_core_time::day_key(on);
                    for group in groups.on(&day) {
                        if let Some(mut item) = body_rows.remove(&(
                            facet_dir.clone(),
                            day.clone(),
                            group.anchor_id.clone(),
                        )) {
                            item.group = Some((body.len(), group.clone()));
                            collected.push(item);
                        }
                    }
                    let Ok(next) = on.tomorrow() else {
                        break;
                    };
                    on = next;
                }
                body.push((facet_dir.clone(), groups));
            }
            if request.group_by.is_none() {
                let settled = collected
                    .iter()
                    .filter(|item| item.day <= to_day && item.day >= *first_shown)
                    .filter(|item| {
                        cursor_bound
                            .as_ref()
                            .is_none_or(|cursor_key| &item.sort_key > cursor_key)
                    })
                    .count();
                if settled.saturating_sub(projection_bound.as_ref().map_or(0, |c| c.consumed))
                    > request.limit
                {
                    break;
                }
            }
            let Ok(next) = to.tomorrow() else {
                break;
            };
            from = next;
        }
    }

    collected.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));

    if let Some(ref dims) = request.group_by {
        let person_roles = effective_rollup_roles(&request);
        let group_roles = person_roles.unwrap_or(ActivityRole::DEFAULT_PERSON_GROUP);
        let groups_by_person = dims.contains(&GroupByDimension::Person);
        let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
        let mut buckets: BTreeMap<Vec<GroupKeyPart>, GroupBucket> = BTreeMap::new();
        let mut total_count = 0usize;
        let mut total_timed_count = 0usize;
        let mut total_start_time_count = 0usize;
        let mut total_duration_sec = 0u64;

        for (index, item) in collected.iter_mut().enumerate() {
            let (duration_opt, kind_opt, hour_opt) = if let Some((stretch, group)) = &item.group {
                let face = body[*stretch].1.compose(journal_root, group);
                crate::body_source::name_windows(
                    &mut targets,
                    crate::body_source::face_windows(&face),
                );
                let face_val = solstone_core_location::body_records::face_json(&face);
                let dur = face_span(&face_val)
                    .and_then(|(start, end)| end.checked_sub(start))
                    .and_then(|diff| u64::try_from(diff).ok());
                let kind = face_val
                    .get("activity")
                    .and_then(Value::as_str)
                    .map(|k| k.trim().replace('_', " "))
                    .filter(|k| !k.is_empty());
                let hour = face_val
                    .get("accounts")
                    .and_then(|accounts| accounts.get(0))
                    .and_then(|first| first.get("start"))
                    .and_then(Value::as_str)
                    .and_then(|start| start_hour_from_str(start, &owner_zone));
                (dur, kind, hour)
            } else {
                let (start_opt, _, dur) = activity_times_and_duration(&item.record);
                let hour = start_opt
                    .as_deref()
                    .and_then(|start| start_hour_from_str(start, &owner_zone));
                (dur, activity_kind(&item.record), hour)
            };
            let is_timed = duration_opt.is_some_and(|d| d > 0);
            let dur_sec = duration_opt.unwrap_or(0);
            total_count += 1;
            total_start_time_count += usize::from(hour_opt.is_some());
            if is_timed {
                total_timed_count += 1;
            }
            total_duration_sec = total_duration_sec.saturating_add(dur_sec);

            let mut person_entries: Vec<(String, String)> = Vec::new();
            if groups_by_person {
                if item.group.is_none() {
                    let resolved = item.resolved_people.get_or_insert_with(|| {
                        resolve_activity_participants(
                            facet_records(&item.facet_dir, &item.record, &item.copies),
                            Some(journal_root),
                            Some(&item.day),
                            Some(&mut photo_cache),
                            owner.as_ref(),
                        )
                    });
                    let mut seen_folded = BTreeSet::new();
                    for participant in &resolved.participants {
                        if !group_roles.contains(&participant.role) {
                            continue;
                        }
                        let folded = fold_literal(&participant.name);
                        if seen_folded.insert(folded.clone()) {
                            person_entries.push((folded, participant.name.clone()));
                        }
                    }
                }
                if person_entries.is_empty() {
                    continue;
                }
            }

            let add_to_bucket =
                |key: Vec<GroupKeyPart>,
                 person_display: Option<String>,
                 buckets: &mut BTreeMap<Vec<GroupKeyPart>, GroupBucket>| {
                    let bucket = buckets.entry(key).or_default();
                    bucket.count += 1;
                    bucket.start_time_count += usize::from(hour_opt.is_some());
                    if is_timed {
                        bucket.timed_count += 1;
                    }
                    bucket.duration_sec = bucket.duration_sec.saturating_add(dur_sec);
                    if groups_by_person {
                        if bucket.days.last() != Some(&item.day) {
                            bucket.last_day_items.clear();
                        }
                        bucket.last_day_items.push(index);
                    }
                    bucket.days.insert(item.day.clone());
                    if bucket.person_display.is_none() {
                        bucket.person_display = person_display;
                    }
                };

            let build_key = |person_folded: Option<&str>| -> Vec<GroupKeyPart> {
                dims.iter()
                    .map(|dim| match dim {
                        GroupByDimension::Month => GroupKeyPart::Month(day_to_month(&item.day)),
                        GroupByDimension::Day => GroupKeyPart::Day(item.day.clone()),
                        GroupByDimension::Hour => GroupKeyPart::Hour(HourKey(hour_opt)),
                        GroupByDimension::Facet => GroupKeyPart::Facet {
                            title_folded: fold_literal(&item.facet_title),
                            id: item.facet_id.clone(),
                            title: item.facet_title.clone(),
                        },
                        GroupByDimension::Activity => GroupKeyPart::Activity(kind_opt.clone()),
                        GroupByDimension::Person => {
                            GroupKeyPart::Person(person_folded.unwrap_or_default().to_owned())
                        }
                    })
                    .collect()
            };

            if groups_by_person {
                for (folded, display) in person_entries {
                    add_to_bucket(build_key(Some(&folded)), Some(display), &mut buckets);
                }
            } else {
                add_to_bucket(build_key(None), None, &mut buckets);
            }
        }

        let groups_total = buckets.len();
        let truncated = groups_total > MAX_GROUP_BY_GROUPS;
        let groups: Vec<Value> = buckets
            .into_iter()
            .take(MAX_GROUP_BY_GROUPS)
            .map(|(key, bucket)| {
                let mut row = Map::new();
                for part in key {
                    match part {
                        GroupKeyPart::Month(month) => {
                            row.insert("month".to_owned(), json!(month));
                        }
                        GroupKeyPart::Day(day) => {
                            row.insert("day".to_owned(), json!(day));
                        }
                        GroupKeyPart::Hour(hour) => {
                            row.insert("hour".to_owned(), json!(hour.0));
                        }
                        GroupKeyPart::Facet { id, title, .. } => {
                            row.insert("facet".to_owned(), json!(title));
                            row.insert("facet_id".to_owned(), json!(id));
                        }
                        GroupKeyPart::Activity(kind) => {
                            row.insert("activity".to_owned(), json!(kind));
                        }
                        GroupKeyPart::Person(folded) => {
                            let label = bucket.person_display.as_deref().unwrap_or(&folded);
                            row.insert("person".to_owned(), json!(label));
                        }
                    }
                }
                row.insert("count".to_owned(), json!(bucket.count));
                row.insert(
                    "start_time_count".to_owned(),
                    json!(bucket.start_time_count),
                );
                row.insert("timed_count".to_owned(), json!(bucket.timed_count));
                row.insert("duration_sec".to_owned(), json!(bucket.duration_sec));
                row.insert("days".to_owned(), json!(bucket.days.len()));
                if let Some(first_day) = bucket.days.first() {
                    row.insert("first_day".to_owned(), json!(first_day));
                }
                if let Some(last_day) = bucket.days.last() {
                    row.insert("last_day".to_owned(), json!(last_day));
                }
                let mut row = Value::Object(row);
                for index in bucket.last_day_items.into_iter().rev() {
                    let item = &collected[index];
                    crate::journal_links::activity(
                        journal_root,
                        &mut row,
                        &item.facet_dir,
                        &item.day,
                        &item.rec_identity,
                    );
                    if row.get("link").is_some() {
                        break;
                    }
                }
                row
            })
            .collect();

        let count = groups.len();
        let mut response_val = json!({
            "group_by": dims.iter().map(|d| d.as_str()).collect::<Vec<_>>(),
            "groups": groups,
            "groups_count": count,
            "total": {
                "count": total_count,
                "timed_count": total_timed_count,
                "start_time_count": total_start_time_count,
                "duration_sec": total_duration_sec,
            },
        });
        if let Some(roles) = person_roles {
            response_val["roles"] = json!(roles.iter().map(|r| r.as_str()).collect::<Vec<_>>());
        }
        if truncated {
            response_val["truncated"] = Value::Bool(true);
            response_val["groups_total"] = json!(groups_total);
        }
        if body_withheld {
            response_val["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
            return Ok(Prepared::new(response_val, count, targets)
                .when_empty(crate::body_source::BODY_NOT_GRANTED));
        }
        let empty_note = if total_count > 0 {
            "no people matched those roles in these activities. this is a complete answer, not an error."
        } else {
            NO_ACTIVITIES_NOTE
        };
        return Ok(Prepared::new(response_val, count, targets).when_empty(empty_note));
    }

    // Legacy records can share a sort key. Resume by position within the last
    // day and confirm the record at that position still belongs to this page.
    let mut skip = 0;
    if let Some(bound) = &projection_bound {
        let day_start = collected.partition_point(|item| item.day < bound.day);
        skip = day_start.saturating_add(bound.consumed);
        let anchor = collected.get(day_start..skip).and_then(|rows| rows.last());
        if !anchor.is_some_and(|row| row.day == bound.day && row.anchor_hash() == bound.anchor_hash)
        {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
    }
    let items_iter = collected.into_iter().skip(skip);
    let unskipped: Vec<CollectedItem> = if let Some(ref cursor_key) = cursor_bound {
        items_iter
            .filter(|item| &item.sort_key > cursor_key)
            .collect()
    } else {
        items_iter.collect()
    };

    let mut has_more = unskipped.len() > request.limit;
    let page: Vec<CollectedItem> = unskipped.into_iter().take(request.limit).collect();

    let sources = crate::dispatch::source_labels(journal_root);
    let mut activities = Vec::new();

    if request.compact {
        for item in &page {
            let reference = crate::dispatch::activity_reference(
                principal,
                snapshot,
                ActivityReference {
                    facet_id: item.facet_id.clone(),
                    facet_dir: item.facet_dir.clone(),
                    day: item.day.clone(),
                    record_identity: item.rec_identity.clone(),
                    file_digest: item.file_digest.clone(),
                    unit_index: None,
                    source_binding: None,
                },
            )?;
            if let Some((stretch, group)) = &item.group {
                let face = body[*stretch].1.compose(journal_root, group);
                crate::body_source::name_windows(
                    &mut targets,
                    crate::body_source::face_windows(&face),
                );
                let face_val = solstone_core_location::body_records::face_json(&face);
                let accounts = face_val.get("accounts").and_then(Value::as_array);
                let first = accounts.and_then(|arr| arr.first());
                let title = face_val
                    .get("title")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .or_else(|| {
                        first
                            .and_then(|f| f.get("label"))
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .unwrap_or_default();
                let duration = face_span(&face_val)
                    .and_then(|(start, end)| end.checked_sub(start))
                    .and_then(|diff| u64::try_from(diff).ok());
                let mut activity = json!({
                    "title": title,
                    "facet": item.facet_title,
                    "day": item.day,
                    "content_kind": "body",
                    "source": "body",
                    "kind": face_val.get("activity").cloned().unwrap_or(Value::Null),
                    "start": first.and_then(|f| f.get("start")).cloned().unwrap_or(Value::Null),
                    "end": first.and_then(|f| f.get("end")).cloned().unwrap_or(Value::Null),
                    "duration": duration,
                    "reference": reference,
                });
                crate::journal_links::activity(
                    journal_root,
                    &mut activity,
                    &item.facet_dir,
                    &item.day,
                    &item.rec_identity,
                );
                activities.push(activity);
                continue;
            }
            let (start, _, duration) = activity_times_and_duration(&item.record);
            let title = activity_title(&item.record);
            let mut activity = json!({
                "title": title,
                "facet": item.facet_title,
                "day": item.day,
                "start": start,
                "duration": duration,
                "reference": reference,
            });
            crate::journal_links::activity(
                journal_root,
                &mut activity,
                &item.facet_dir,
                &item.day,
                &item.rec_identity,
            );
            if let Some(kind) = activity_kind(&item.record) {
                activity["kind"] = json!(kind);
            }
            if let Some(stream) = item.record.get("stream").and_then(Value::as_str) {
                activity["source"] = json!(crate::dispatch::source_label(&sources, stream));
            }
            if !item.also_in.is_empty() {
                activity["also_in"] = json!(item.also_in);
            }
            if sources_out_of_reach(
                journal_root,
                snapshot,
                &item.facet_dir,
                &item.day,
                &item.record,
            ) {
                activity["sources_unreadable"] = json!(true);
            }
            activities.push(activity);
        }
    } else {
        let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
        let now = jiff::Timestamp::now().to_zoned_datetime(owner_zone.clone());
        let zone_str =
            solstone_core_journal_config::zone_label(Some(&owner_zone), now.offset().seconds());

        let projected = !request.fields.is_empty();
        let wants_field = |field: &str| request.fields.iter().any(|f| f == field);
        let project_entities =
            wants_field("entities") && snapshot.categories.contains(&AdmittedCategory::Entities);
        let mut array_bytes = 2; // '[' and ']'
        let mut append = |row| -> Result<bool, DispatchError> {
            if projected {
                let row = project_activity(row, &request.fields, &owner_zone);
                let bytes = serde_json::to_vec(&row)
                    .expect("a JSON value serializes")
                    .len()
                    + usize::from(!activities.is_empty());
                if array_bytes + bytes > PROJECTED_PAGE_BYTES {
                    if activities.is_empty() {
                        return Err(DispatchError::Tool(ToolError::ActivityProjectionTooLarge));
                    }
                    return Ok(false);
                }
                array_bytes += bytes;
                activities.push(row);
            } else {
                activities.push(row);
            }
            Ok(true)
        };

        // The calendar and day location belong to no facet.
        let whole_journal = matches!(snapshot.scope, ConnectionScope::WholeJournal);
        let sees_calendar =
            whole_journal && snapshot.categories.contains(&AdmittedCategory::Calendar);
        let places_precision = snapshot
            .places_precision()
            .filter(|_| !projected || request.fields.iter().any(|f| f == "place_words"));
        let mut calendars = BTreeMap::new();
        let mut locations = BTreeMap::new();
        let mut media_cache = solstone_core_facets::ActivityMediaCache::new();

        // Beside lines between body faces and capture activities, both ways, only
        // between items this connection reads. Worked out when read; never stored.
        let mut body_near: BTreeMap<String, Vec<BesideLine>> = BTreeMap::new();
        let mut capture_on: BTreeMap<String, Vec<BesideLine>> = BTreeMap::new();
        for item in &page {
            let reference = if projected {
                String::new()
            } else {
                crate::dispatch::activity_reference(
                    principal,
                    snapshot,
                    ActivityReference {
                        facet_id: item.facet_id.clone(),
                        facet_dir: item.facet_dir.clone(),
                        day: item.day.clone(),
                        record_identity: item.rec_identity.clone(),
                        file_digest: item.file_digest.clone(),
                        unit_index: None,
                        source_binding: None,
                    },
                )?
            };

            let face = item.group.as_ref().map(|(stretch, group)| {
                let face = body[*stretch].1.compose(journal_root, group);
                crate::body_source::name_windows(
                    &mut targets,
                    crate::body_source::face_windows(&face),
                );
                (
                    solstone_core_location::body_records::face_json(&face),
                    solstone_core_location::body_records::face_still_there(&face),
                )
            });
            if let Some((face, there)) = &face {
                let mut activity =
                    body_activity(face, &item.facet_title, &item.day, reference, &zone_str);
                crate::journal_links::activity(
                    journal_root,
                    &mut activity,
                    &item.facet_dir,
                    &item.day,
                    &item.rec_identity,
                );
                if let Some(span) = face_span(face) {
                    let captures = capture_on.entry(item.day.clone()).or_insert_with(|| {
                        capture_lines_on(journal_root, &facets_to_search, &item.day)
                    });
                    // A record with nothing still there sits beside nothing, either way.
                    let beside = captures
                        .iter()
                        .filter(|_| *there)
                        .filter(|(other, _)| {
                            solstone_core_location::body_records::half_cover(span, *other)
                        })
                        .map(|(_, line)| line.clone())
                        .collect::<Vec<_>>();
                    if !beside.is_empty() {
                        activity["beside"] = Value::Array(beside);
                    }
                    // Where a device was at its middle, as that device timed it.
                    if let Some(precision) = places_precision
                        && let Some(beside) = solstone_core_location::place_at(
                            journal_root,
                            span.0 + (span.1 - span.0) / 2,
                            &mut locations,
                        )
                    {
                        activity["place"] =
                            crate::places_view::beside_place_json(&beside, precision);
                    }
                }
                if !append(activity)? {
                    has_more = true;
                    break;
                }
                continue;
            }
            let (start, end, duration) = activity_times_and_duration(&item.record);
            let people = match &item.resolved_people {
                Some(resolved) => resolved.to_activity_people(),
                None => activity_people_in_context(
                    facet_records(&item.facet_dir, &item.record, &item.copies),
                    Some(journal_root),
                    Some(&item.day),
                    Some(&mut photo_cache),
                    owner.as_ref(),
                ),
            };
            let title = activity_title(&item.record);

            let activity_content_kind =
                if solstone_core_format::content::is_strava_reading(&item.record) {
                    "body"
                } else {
                    "facets"
                };
            let mut activity = json!({
                "title": title,
                "facet": item.facet_title,
                "day": item.day,
                "content_kind": activity_content_kind,
                "start": start,
                "end": end,
                "duration": duration,
                "participants": people.participants,
                "heard": people.heard,
                "in_photo": people.in_photo,
                "mentioned": people.mentioned,
                "on_screen": people.on_screen,
                "reference": reference,
                "zone": zone_str,
            });
            if !projected || project_entities {
                let entities = match &item.resolved_entities {
                    Some(resolved) => resolved.clone(),
                    None => entity_resolver.resolve_moment(
                        &item.day,
                        std::iter::once((item.facet_dir.as_str(), &item.record))
                            .chain(item.copies.iter().map(|(dir, rec)| (dir.as_str(), rec))),
                    ),
                };
                activity["entities"] = json!(entities);
            }
            if wants_field("description")
                && let Some(description) = item.record.get("description").and_then(Value::as_str)
            {
                activity["description"] = json!(description);
            }
            if wants_field("topics")
                && let Some(topics) = item
                    .record
                    .get("story")
                    .and_then(|story| story.get("topics"))
                    .and_then(Value::as_array)
            {
                activity["topics"] =
                    json!(topics.iter().filter_map(Value::as_str).collect::<Vec<_>>());
            }
            if !people.corresponded.is_empty() {
                activity["corresponded"] = json!(people.corresponded);
            }
            crate::journal_links::activity(
                journal_root,
                &mut activity,
                &item.facet_dir,
                &item.day,
                &item.rec_identity,
            );
            if let Some(kind) = activity_kind(&item.record) {
                activity["kind"] = json!(kind);
            }
            if let Some(stream) = item.record.get("stream").and_then(Value::as_str) {
                activity["source"] = json!(crate::dispatch::source_label(&sources, stream));
            }
            if people.unnamed_voices > 0 {
                activity["unnamed_voices"] = json!(people.unnamed_voices);
            }
            if !item.also_in.is_empty() {
                activity["also_in"] = json!(item.also_in);
            }
            if sources_out_of_reach(
                journal_root,
                snapshot,
                &item.facet_dir,
                &item.day,
                &item.record,
            ) {
                activity["sources_unreadable"] = json!(true);
            }
            if let Some(span) = solstone_core_facets::activity_span(&item.record) {
                if !projected && sees_calendar {
                    let calendar = calendars.entry(item.day.clone()).or_insert_with(|| {
                        solstone_core_facets::calendar_on_day(journal_root, &item.day)
                    });
                    let mut scheduled =
                        solstone_core_facets::calendar_beside(calendar, &item.day, span);
                    // Naming the people on an invite takes the people grant too.
                    if !snapshot.categories.contains(&AdmittedCategory::Entities) {
                        for event in &mut scheduled {
                            if let Some(event) = event.as_object_mut() {
                                event.remove("people");
                            }
                        }
                    }
                    if !scheduled.is_empty() {
                        activity["scheduled"] = Value::Array(scheduled);
                    }
                }
                if let Some(precision) = places_precision {
                    let location = locations.entry(item.day.clone()).or_insert_with(|| {
                        solstone_core_location::DayBeside::read(journal_root, &item.day)
                    });
                    let stream = item.record.get("stream").and_then(Value::as_str);
                    if let Some(beside) = location.beside(span, stream) {
                        activity["place"] =
                            crate::places_view::beside_place_json(&beside, precision);
                    }
                }
            }
            // A capture's span is worked out only when a body face could sit
            // beside it.
            let faces = body_near.entry(item.day.clone()).or_insert_with(|| {
                body_lines_near(journal_root, &mut body, &item.day, &mut targets)
            });
            if !faces.is_empty()
                && let Some(span) = solstone_core_location::body_records::capture_instants(
                    journal_root,
                    &item.day,
                    &item.record,
                )
            {
                let beside = faces
                    .iter()
                    .filter(|(other, _)| {
                        solstone_core_location::body_records::half_cover(span, *other)
                    })
                    .map(|(_, line)| line.clone())
                    .collect::<Vec<_>>();
                if !beside.is_empty() {
                    activity["beside"] = Value::Array(beside);
                }
            }
            if !projected {
                let projected_media = crate::activity_media::project_activity_media(
                    journal_root,
                    principal,
                    snapshot,
                    &item.record,
                    &mut media_cache,
                );
                if !projected_media.is_empty() {
                    activity["media"] = Value::Array(projected_media);
                }
            }
            if !append(activity)? {
                has_more = true;
                break;
            }
        }
    }

    let next_cursor = if has_more {
        if let Some(last) = page
            .get(..activities.len())
            .and_then(|returned| returned.last())
        {
            let target = if let Some(query_hash) = query_hash {
                let returned = &page[..activities.len()];
                let same_day = returned.len() - returned.partition_point(|r| r.day < last.day);
                let already_read = projection_bound
                    .as_ref()
                    .filter(|c| c.day == last.day)
                    .map_or(0, |c| c.consumed);
                ReferenceTarget::ProjectedActivityList(ProjectedActivityCursor {
                    query_hash,
                    day: last.day.clone(),
                    consumed: already_read + same_day,
                    anchor_hash: last.anchor_hash(),
                })
            } else {
                ReferenceTarget::ActivityList(ActivityListCursor {
                    day: request.day.clone(),
                    from: Some(request.from.clone()),
                    to: Some(request.to.clone()),
                    facet: request.facet.clone(),
                    entity: request.entity.clone(),
                    person: request.person.clone(),
                    roles: request.role_tokens(),
                    activity: request.activity.clone(),
                    compact: request.compact,
                    last_day: last.sort_key.0.clone(),
                    last_facet: last.sort_key.1.clone(),
                    last_created_at: last.sort_key.2,
                    last_id: last.sort_key.3.clone(),
                })
            };
            Some(
                codec()
                    .mint(principal.connection, snapshot.generation, target)
                    .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?,
            )
        } else {
            None
        }
    } else {
        None
    };

    let count = activities.len();
    let days_returned = count_distinct_activity_days(
        page.get(..count)
            .into_iter()
            .flatten()
            .map(|item| item.day.as_str()),
    );
    let response_val =
        activities_list_response_value(activities, days_returned, next_cursor, body_withheld);
    let empty_note = if body_withheld {
        crate::body_source::BODY_NOT_GRANTED
    } else {
        NO_ACTIVITIES_NOTE
    };
    let prepared = Prepared::new(response_val, count, targets).when_empty(empty_note);
    Ok(if request.fields.is_empty() {
        prepared.served_as_is(&["resource_uri"])
    } else {
        prepared.served_as_is(&["activities"])
    })
}

/// An activity whose every segment sits outside a facet-limited connection's
/// facets says so on its row, so an agent doesn't ask get_activity_sources
/// for what it can never read. The same scope test that read makes.
fn sources_out_of_reach(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facet_dir: &str,
    day: &str,
    record: &Map<String, Value>,
) -> bool {
    if matches!(snapshot.scope, ConnectionScope::WholeJournal) {
        return false;
    }
    let rel_path = format!("facets/{facet_dir}/activities/{day}.jsonl");
    let segments = activity_segment_candidates(journal_root, &rel_path, record);
    crate::may_see::segments_all_out_of_scope(journal_root, snapshot, day, &segments)
}

pub(crate) fn execute_get_sources(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedGetActivitySources,
) -> Result<Prepared, DispatchError> {
    // An activity's name, or a sealed reference from an earlier release.
    let address: ActivityAddress = if crate::names::is_name(&request.reference) {
        crate::names::parse_activity(&request.reference)
            .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?
    } else {
        let ReferenceTarget::Activity(activity_ref) = codec()
            .resolve(
                &request.reference,
                ReferenceKind::Activity,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
        else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        activity_ref.into()
    };
    sources_of(
        journal_root,
        principal,
        snapshot,
        &address,
        request.cursor.as_deref(),
    )
}

/// The verbatim sources of one activity, when this connection's own list
/// shows that activity now.
pub(crate) fn sources_of(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    address: &ActivityAddress,
    cursor: Option<&str>,
) -> Result<Prepared, DispatchError> {
    // Hidden, superseded, out of scope and gone all read as not found.
    let seen = crate::may_see::activity_at(
        journal_root,
        snapshot,
        &address.facet,
        &address.day,
        &address.record_identity,
        address.file_digest.as_deref(),
    )
    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
    let place = seen.place;
    let file_digest = seen.file_digest;
    let rel_path = place.rel_path.clone();
    let record = match seen.record {
        // A body record's sources are its accounts, composed for this connection.
        crate::may_see::SeenRecord::Body(body) => {
            let face = crate::dispatch::body_face_for(
                journal_root,
                snapshot,
                &place.facet_dir,
                &place.day,
                &body,
            )?;
            // A hidden group is not found, as a missing one isn't: hidden by the
            // owner's hide of a member or of the day it shows under.
            if face.hidden {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            let item = solstone_core_location::body_records::face_json(&face);
            let mut units = item
                .get("accounts")
                .cloned()
                .unwrap_or(Value::Array(Vec::new()));
            if let Some(items) = units.as_array_mut() {
                for unit in items {
                    if let Some(obj) = unit.as_object_mut() {
                        obj.insert("content_kind".to_owned(), json!("body"));
                    }
                }
            }
            let mut targets = vec![rel_path];
            crate::body_source::name_windows(&mut targets, crate::body_source::face_windows(&face));
            return Ok(Prepared::new(json!({ "units": units }), 1, targets));
        }
        crate::may_see::SeenRecord::Activity(record) => record,
    };

    let segments = record.get("segments").and_then(Value::as_array);
    let Some(segment_vals) = segments else {
        return Ok(Prepared::new(json!({ "units": [] }), 0, vec![rel_path])
            .when_empty(crate::dispatch::ACTIVITY_SOURCES_EMPTY));
    };
    if segment_vals.is_empty() {
        return Ok(Prepared::new(json!({ "units": [] }), 0, vec![rel_path])
            .when_empty(crate::dispatch::ACTIVITY_SOURCES_EMPTY));
    }

    let activity_kind = record.get("activity").and_then(Value::as_str).unwrap_or("");

    // Each segment is read as what it holds, under the source categories this
    // connection may read.
    if crate::dispatch::activity_source_boundary(snapshot, None).is_none() {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    let may_read_screen_text = snapshot.categories.contains(&AdmittedCategory::ScreenText);
    let hides = crate::body_source::BodyHides::read(journal_root);
    let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
    let mut screen_link_sources = None;
    let mut owner_links = crate::journal_links::Recordings::default();
    let mut admitted_transcripts = Vec::new();
    let mut any_unreadable = false;
    // A segment this connection may not read stays out of reach on every
    // retry, so it is never reported as a file that failed to read.
    let mut any_out_of_reach = false;
    let mut segment_link_map = std::collections::BTreeMap::new();
    let candidates = activity_segment_candidates(journal_root, &rel_path, &record);
    let mut ordered = Vec::new();
    for seg_val in segment_vals {
        let Some(key) = seg_val.as_str() else {
            any_unreadable = true;
            continue;
        };
        let matched: Vec<_> = candidates
            .iter()
            .filter(|segment| segment.name().to_str() == Some(key) || segment.key() == key)
            .cloned()
            .collect();
        if matched.is_empty() {
            any_unreadable = true;
            continue;
        }
        ordered.extend(matched);
    }

    // The same voice gate the activity's Story reads names who spoke.
    // Source units are the activity's own source, word for word: no possible
    // name is inserted into them. Links to a segment still bind the version
    // this connection's `get_transcript` reads, possible names included.
    let mut checker = LiveTranscriptPages::new(
        crate::possible_names::ConnectionPossibleNames::new(journal_root, snapshot),
        snapshot,
    );
    for segment in ordered {
        let Ok(identity) = segment.record_identity() else {
            any_unreadable = true;
            continue;
        };
        let stream = identity.stream;
        let seg_key = identity.name;
        // The same as one that isn't there.
        if crate::may_see::is_shut(&segment) {
            any_unreadable = true;
            continue;
        }
        // Scope first, before anything of the segment is opened.
        match crate::may_see::activity_segment_scope(
            journal_root,
            snapshot,
            &place.day,
            stream,
            seg_key,
        ) {
            Some(true) => {}
            Some(false) => {
                any_out_of_reach = true;
                continue;
            }
            None => {
                any_unreadable = true;
                continue;
            }
        }
        // A workout tile holds no transcript: nothing of it is a source.
        if solstone_core_segment::is_body_only_segment(&segment)
            && !crate::may_see::is_body_window(&segment)
        {
            continue;
        }
        // The same test a read of this segment alone makes.
        let Some(left_out) = crate::may_see::activity_segment_shown(
            journal_root,
            snapshot,
            &hides,
            None,
            &place.day,
            stream,
            seg_key,
            &segment,
        ) else {
            any_out_of_reach = true;
            continue;
        };

        #[cfg(feature = "test-hooks")]
        crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::Before);
        let allowed_before = crate::source_release::check_segment_transcript_release(
            journal_root,
            &place.day,
            stream,
            seg_key,
        );
        if !allowed_before {
            #[cfg(feature = "test-hooks")]
            crate::source_freeze_barrier::checkpoint(
                crate::source_freeze_barrier::FreezePoint::After,
            );
            any_unreadable = true;
            continue;
        }

        let mut segment_lines = Vec::new();
        let mut page_cursor = None;
        let mut read_failed = false;
        let mut segment_untimed = false;
        let mut segment_version = None;

        loop {
            match crate::body_source::read_body_aware_page(
                &segment,
                page_cursor.as_ref(),
                if solstone_core_transcripts::needs_speaker_lookup(segment.path()) {
                    checker.speakers(journal_root)
                } else {
                    None
                },
                None,
                &left_out,
                &snapshot.categories,
                snapshot.places_precision(),
            ) {
                Ok(page) => {
                    segment_untimed = page.untimed;
                    segment_version = Some(page.version.fingerprint());
                    for (entry, content_kind) in page.entries_with_content_kind() {
                        segment_lines.push(SourcedLine {
                            part: entry.turn_part.clone(),
                            channel: entry.channel,
                            content_kind,
                            text: entry.text.clone(),
                        });
                    }
                    if page.next.is_some() {
                        page_cursor = page.next;
                    } else {
                        break;
                    }
                }
                Err(solstone_core_transcripts::SegmentTranscriptReadError::NoPermittedFiles) => {
                    // A withheld sibling contributes no unit or read failure.
                    segment_lines.clear();
                    break;
                }
                Err(_) => {
                    read_failed = true;
                    break;
                }
            }
        }

        let mut screen_text = None;
        if !read_failed && may_read_screen_text {
            match read_segment_screen_text(journal_root, &place.day, stream, seg_key) {
                Ok(found) => screen_text = found,
                Err(()) => read_failed = true,
            }
        }

        let allowed_after = crate::source_release::check_segment_transcript_release(
            journal_root,
            &place.day,
            stream,
            seg_key,
        ) && (screen_text.is_none()
            || crate::source_release::check_indexed_source_release(
                journal_root,
                &format!(
                    "chronicle/{}/{}/{}/talents/screen_text.md",
                    place.day, stream, seg_key
                ),
            ));
        #[cfg(feature = "test-hooks")]
        crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::After);

        if !allowed_after || read_failed {
            any_unreadable = true;
            continue;
        }

        if segment_lines.is_empty() && screen_text.is_none() {
            continue;
        }
        if segment_lines.is_empty() {
            // Recorded screen text is always tied to its segment clock.
            segment_untimed = false;
        }
        if let Some((_, st_fingerprint)) = &screen_text {
            segment_version = Some(match segment_version {
                Some(page_ver) => {
                    let mut hasher = Sha256::new();
                    hasher.update(page_ver.to_le_bytes());
                    hasher.update(st_fingerprint.to_le_bytes());
                    let digest = hasher.finalize();
                    u64::from_le_bytes(digest[..8].try_into().expect("sha256 has 32 bytes"))
                }
                None => *st_fingerprint,
            });
        }

        let timestamp = if segment_untimed {
            None
        } else {
            match format_segment_timestamp(&place.day, seg_key) {
                Some(timestamp) => Some(timestamp),
                None => {
                    any_unreadable = true;
                    continue;
                }
            }
        };
        let Some(version) = segment_version else {
            any_unreadable = true;
            continue;
        };

        let mut channels = group_segment_channels(&segment_lines);
        if let Some((text, _)) = screen_text {
            channels.push(AdmittedChannel {
                channel: "Screen Text",
                content_kind: Some(AdmittedCategory::ScreenText.as_str()),
                text,
                served_literal: true,
            });
        }
        let mut dummy_record = record.clone();
        dummy_record.insert("segments".to_string(), json!([seg_key]));
        // This candidate's identity, so a streamless record's other matches
        // do not take the link.
        dummy_record.insert("stream".to_string(), json!(stream));
        let mut single_subject = [LinkSubject {
            path: &rel_path,
            idx: 0,
            text: "",
            segments: Vec::new(),
            more_segments: false,
            activity_record: Some(&dummy_record),
        }];
        let mut response_checks = 0;
        issue_segment_links(
            journal_root,
            principal,
            snapshot,
            &mut single_subject,
            48,
            48,
            &mut response_checks,
            &mut checker,
        );
        if let Some(link) = single_subject[0].segments.first().cloned() {
            segment_link_map.insert(admitted_transcripts.len(), link);
        } else if !segment_untimed
            && let Some(clock) = solstone_core_transcripts::segment_clock(seg_key)
        {
            let labels = screen_link_sources
                .get_or_insert_with(|| crate::dispatch::source_labels(journal_root));
            let mut link_val = json!({
                "time": clock.label,
                "source": crate::dispatch::source_label(labels, stream),
            });
            owner_links.attach(journal_root, &mut link_val, &place.day, stream, seg_key);
            if let Some(zone) = crate::dispatch::differing_capture_zone(
                journal_root,
                &owner_zone,
                &place.day,
                seg_key,
                &segment,
            ) {
                link_val["capture_zone"] = zone;
            }
            segment_link_map.insert(admitted_transcripts.len(), link_val);
        }
        admitted_transcripts.push(AdmittedTranscript {
            version,
            timestamp,
            channels,
            untimed: segment_untimed,
        });
    }

    if admitted_transcripts.is_empty() {
        if any_unreadable {
            return Err(DispatchError::Tool(ToolError::FileUnreadable));
        } else if any_out_of_reach {
            let target = format!(
                "facet:{}/day:{}/activity:{}",
                place.facet_id, place.day, address.record_identity
            );
            return Ok(
                Prepared::new(json!({ "units": [], "unreadable": true }), 0, vec![target])
                    .when_empty(crate::dispatch::ACTIVITY_SOURCES_OUT_OF_REACH),
            );
        } else {
            let target = format!(
                "facet:{}/day:{}/activity:{}",
                place.facet_id, place.day, address.record_identity
            );
            return Ok(Prepared::new(json!({ "units": [] }), 0, vec![target])
                .when_empty(crate::dispatch::ACTIVITY_SOURCES_EMPTY));
        }
    }

    let mut all_units = Vec::new();
    for (index, admitted) in admitted_transcripts.iter().enumerate() {
        for channel in &admitted.channels {
            let channel_activity_kind = if channel.served_literal {
                Cow::Owned(solstone_core_format::markdown::literal_markup(
                    activity_kind,
                ))
            } else {
                Cow::Borrowed(activity_kind)
            };
            let source_channel = [
                solstone_core_talent_runtime::source_passages::SourceChannel {
                    channel: channel.channel,
                    text: &channel.text,
                },
            ];
            for (_, mut unit) in
                solstone_core_talent_runtime::source_passages::source_units_from_channels(
                    &channel_activity_kind,
                    admitted.timestamp.as_deref(),
                    &source_channel,
                )
            {
                // The rendered text keeps the native projection, including a
                // synthetic [00:00:00] on an untimed chat line. The page flag is
                // the qualifier that clock is not a captured time.
                unit.untimed = admitted.untimed;
                // Recorded screen text is already written literal on disk; escape
                // all other channels once here so `served_as_is(&["text"])` never
                // double-escapes screen text.
                if !channel.served_literal {
                    unit.text = solstone_core_format::markdown::literal_markup(&unit.text);
                }
                all_units.push((index, channel.content_kind, unit));
            }
        }
    }
    let source_binding = admitted_source_binding(&admitted_transcripts);

    let start_unit = if let Some(cursor_token) = cursor {
        let ReferenceTarget::Activity(c) = codec()
            .resolve(
                cursor_token,
                ReferenceKind::Activity,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
        else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        // A cursor keeps its pins: the same activity, in a day file and with
        // sources that haven't changed since the page before.
        if c.facet_id != place.facet_id
            || c.day != place.day
            || c.record_identity != address.record_identity
            || c.file_digest != file_digest
            || c.source_binding.as_deref() != Some(source_binding.as_str())
        {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
        c.unit_index.unwrap_or(0)
    } else if address.unit_index.is_some()
        && address.source_binding.as_deref() != Some(source_binding.as_str())
    {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    } else {
        address.unit_index.unwrap_or(0)
    };

    let mut page_units = Vec::new();
    let mut page_bytes = 0usize;
    let mut next_unit_index = None;

    for (idx, (segment_index, content_kind, unit)) in all_units.iter().enumerate().skip(start_unit)
    {
        let unit_bytes = unit.text.len();
        if !page_units.is_empty()
            && (page_units.len() >= MAX_TRANSCRIPT_PAGE_ITEMS
                || page_bytes + unit_bytes > MAX_TRANSCRIPT_PAGE_BYTES)
        {
            next_unit_index = Some(idx);
            break;
        }

        let source_link = segment_link_map.get(segment_index).cloned();

        let mut unit_json = json!({
            "text": unit.text,
            "kind": unit.kind.as_str(),
        });
        if let Some(kind) = content_kind {
            unit_json["content_kind"] = json!(kind);
        } else {
            unit_json["conversation_state"] = json!("unresolved");
        }
        if let Some(ref ts) = unit.timestamp {
            unit_json["timestamp"] = json!(ts);
        }
        if unit.untimed {
            unit_json["untimed"] = json!(true);
        }
        if let Some(link) = source_link {
            unit_json["source_link"] = link;
        }
        page_units.push(unit_json);
        page_bytes += unit_bytes;
    }

    let next_cursor = if let Some(next_idx) = next_unit_index {
        Some(
            codec()
                .mint(
                    principal.connection,
                    snapshot.generation,
                    ReferenceTarget::Activity(ActivityReference {
                        facet_id: place.facet_id.clone(),
                        facet_dir: place.facet_dir.clone(),
                        day: place.day.clone(),
                        record_identity: address.record_identity.clone(),
                        file_digest: file_digest.clone(),
                        unit_index: Some(next_idx),
                        source_binding: Some(source_binding.clone()),
                    }),
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?,
        )
    } else {
        None
    };

    let count = page_units.len();
    let mut response_val = json!({ "units": page_units });
    if any_unreadable || any_out_of_reach {
        response_val["unreadable"] = Value::Bool(true);
    }
    if let Some(next_cursor) = next_cursor {
        response_val["next_cursor"] = json!(next_cursor);
    }

    let target = format!(
        "facet:{}/day:{}/activity:{}",
        place.facet_id, place.day, address.record_identity
    );
    Ok(Prepared::new(response_val, count, vec![target])
        .served_as_is(&["text"])
        .when_empty(crate::dispatch::ACTIVITY_SOURCES_EMPTY))
}

/// Read one segment's `talents/screen_text.md` through retained native
/// directory handles under the activity source byte ceiling. Missing
/// `talents/` or `screen_text.md`, or empty/whitespace content, returns
/// `Ok(None)`; symlinks, non-regular files, invalid UTF-8, I/O errors, or
/// oversized files fail closed with `Err(())`.
fn read_segment_screen_text(
    journal_root: &Path,
    day: &str,
    stream: &str,
    seg_key: &str,
) -> Result<Option<(String, u64)>, ()> {
    let root = solstone_core_journal_io::JournalRoot::open(journal_root).map_err(|_| ())?;
    let rel = crate::source_release::segment_rel_dir(day, stream, seg_key)
        .join("talents")
        .join("screen_text.md");
    let maximum = usize::try_from(crate::activity_admit::ACTIVITY_SOURCE_BUDGET).map_err(|_| ())?;
    let Some(observation) =
        solstone_core_journal_io::read_relative_file_bounded(&root, &rel, maximum)
            .map_err(|_| ())?
    else {
        return Ok(None);
    };
    let text = String::from_utf8(observation.bytes).map_err(|_| ())?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    let digest = Sha256::digest(text.as_bytes());
    let fingerprint = u64::from_le_bytes(digest[..8].try_into().expect("sha256 has 32 bytes"));
    Ok(Some((text, fingerprint)))
}

struct SourcedLine {
    part: Option<solstone_core_transcripts::TurnPart>,
    channel: &'static str,
    content_kind: Option<&'static str>,
    text: String,
}

struct AdmittedChannel {
    channel: &'static str,
    content_kind: Option<&'static str>,
    text: String,
    served_literal: bool,
}

struct AdmittedTranscript {
    version: u64,
    timestamp: Option<String>,
    channels: Vec<AdmittedChannel>,
    untimed: bool,
}

fn admitted_source_binding(admitted: &[AdmittedTranscript]) -> String {
    let mut hasher = Sha256::new();
    for source in admitted {
        hasher.update(source.version.to_le_bytes());
        hasher.update([u8::from(source.untimed)]);
        if let Some(ref timestamp) = source.timestamp {
            hasher.update((timestamp.len() as u64).to_le_bytes());
            hasher.update(timestamp.as_bytes());
        } else {
            hasher.update(u64::MAX.to_le_bytes());
        }
        hasher.update((source.channels.len() as u64).to_le_bytes());
        for channel in &source.channels {
            hasher.update((channel.channel.len() as u64).to_le_bytes());
            hasher.update(channel.channel.as_bytes());
            let kind = channel.content_kind.unwrap_or_default();
            hasher.update((kind.len() as u64).to_le_bytes());
            hasher.update(kind.as_bytes());
            hasher.update((channel.text.len() as u64).to_le_bytes());
            hasher.update(channel.text.as_bytes());
        }
    }
    crate::activity_admit::hex_encode(&hasher.finalize())
}

/// One segment's admitted lines, grouped by the channel and registry content
/// kind the page reader assigned to each file. Carrying these boundaries
/// directly keeps lines of journal text from being re-parsed as channel or
/// segment headings.
fn group_segment_channels(lines: &[SourcedLine]) -> Vec<AdmittedChannel> {
    let mut channels = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let channel = lines[index].channel;
        let content_kind = lines[index].content_kind;
        let mut text = String::new();
        let start = index;
        let mut notice = None;
        while index < lines.len()
            && lines[index].channel == channel
            && lines[index].content_kind == content_kind
        {
            let line = &lines[index];
            let part = line.part.as_ref();
            let continuation = index > start
                && part.is_some_and(|p| {
                    p.byte_offset > 0
                        && lines[index - 1].part.as_ref().is_some_and(|previous| {
                            !previous.complete && previous.turn_id == p.turn_id
                        })
                });
            if index > start && !continuation {
                text.push('\n');
            }
            text.push_str(&line.text);
            if let Some(part) = part {
                if part.byte_offset == 0 {
                    notice = part.source_notice.as_deref();
                }
                if part.complete
                    && let Some(suffix) = notice.take()
                {
                    text.push('\n');
                    text.push_str(suffix);
                }
            }
            index += 1;
        }
        channels.push(AdmittedChannel {
            channel,
            content_kind,
            text,
            served_literal: false,
        });
    }
    channels
}

fn format_segment_timestamp(day: &str, seg_key: &str) -> Option<String> {
    let times = solstone_core_format::segment::segment_parse(seg_key)?;
    let length = seg_key.split_once('_')?.1.parse::<i64>().ok()?;
    let date = solstone_core_time::parse_day(day)
        .or_else(|| jiff::civil::Date::strptime("%Y-%m-%d", day).ok())?;
    let start = date.to_datetime(
        jiff::civil::Time::new(
            i8::try_from(times.hour).ok()?,
            i8::try_from(times.minute).ok()?,
            i8::try_from(times.second).ok()?,
            0,
        )
        .ok()?,
    );
    // Only the end's time of day is shown, so it wraps past midnight.
    let end = start
        .time()
        .wrapping_add(jiff::SignedDuration::from_secs(length));
    Some(format!(
        "{} - {}",
        start.strftime("%Y-%m-%d %H:%M:%S"),
        end.strftime("%H:%M:%S")
    ))
}

#[cfg(all(test, not(feature = "full-tests")))]
#[path = "activity_people_tests.rs"]
mod people_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_activity_past_midnight_ends_when_it_did() {
        let times = |segments: &[&str]| {
            let record = json!({"segments": segments});
            activity_times_and_duration(record.as_object().expect("record"))
        };
        let told = |start: &str, end: &str, seconds| {
            (Some(start.to_owned()), Some(end.to_owned()), Some(seconds))
        };
        assert_eq!(
            times(&["235312_300", "235812_302"]),
            told("23:53:12", "00:03:14", 602)
        );
        assert_eq!(times(&["235500_300"]), told("23:55:00", "00:00:00", 300));
        assert_eq!(times(&["092000_303"]), told("09:20:00", "09:25:03", 303));
    }

    #[test]
    fn activity_channels_join_one_turn_verbatim_and_keep_its_source_notice() {
        let line = |text: &str, id: &str, offset, complete, cap: Option<&str>| SourcedLine {
            channel: "Imported Messages",
            content_kind: Some("messages"),
            text: text.into(),
            part: Some(solstone_core_transcripts::TurnPart {
                turn_id: id.into(),
                byte_offset: offset,
                complete,
                source_notice: cap.map(str::to_owned),
            }),
        };
        let lines = [
            line("booksh", "a", 0, false, Some("partial input")),
            line("elf", "a", 6, true, None),
            line("next", "b", 0, true, None),
        ];
        assert_eq!(
            group_segment_channels(&lines)[0].text,
            "bookshelf\npartial input\nnext"
        );
    }

    #[test]
    fn an_agent_never_reads_what_the_owner_retracted_or_wrote_over() {
        let record = |edits: Value| {
            serde_json::json!({"id":"a","description":"kept","edits":edits})
                .as_object()
                .unwrap()
                .clone()
        };
        let cleaned = clean_activity_record_for_wire(record(serde_json::json!([
            {"timestamp":"t1","actor":"owner:update","fields":["description"],"set":{"description":"retracted"},"before":{"description":"old"},"removed":"t3"},
            {"timestamp":"t2","actor":"owner:update","fields":["description"],"set":{"description":"kept"},"before":{"description":"old"}},
            {"timestamp":"t4","actor":"owner:lines","fields":[],"note":"","lines":[{"stream":"mic","segment":"120000_300","source":"audio","sentence_id":1,"set_at":"s","prior":null}],"speaker":{"kind":"unknown"}},
        ])));
        assert_eq!(
            Value::Object(cleaned),
            Value::Object(record(serde_json::json!([
                {"timestamp":"t2","actor":"owner:update","fields":["description"]},
                {"timestamp":"t4","actor":"owner:lines","fields":[],"note":""},
            ])))
        );
        let plain = record(serde_json::json!([
            {"timestamp":"t0","actor":"cli:create","fields":["title"],"note":"created"},
        ]));
        assert_eq!(clean_activity_record_for_wire(plain.clone()), plain);
    }

    #[test]
    fn bookkeeping_an_earlier_build_saved_never_reaches_an_agent() {
        let cleaned = clean_activity_record_for_wire(
            json!({"id":"a","title":"Call with Ada","_speech_inputs":{"title":"v"},
                "participation":[{"name":"Ada","role":"attendee","_speech_inputs":"v"}]})
            .as_object()
            .unwrap()
            .clone(),
        );
        assert_eq!(
            Value::Object(cleaned),
            json!({"id":"a","title":"Call with Ada","participation":[{"name":"Ada","role":"attendee"}]})
        );
    }

    #[test]
    fn visual_origins_leave_agent_fields_and_screen_group_alone() {
        let raw = json!({"id":"a","stream":"phone","segments":["120000_60"],
            "_visual_input":{"kind":"glow","stream":"phone","segments":["120000_60"]},
            "participation":[{"name":"Mira","role":"visible","source":"screen","_visual_origin":"camera"}]});
        let row = raw.as_object().unwrap();
        assert_eq!(activity_people(row).on_screen, vec!["Mira"]);
        assert_eq!(
            Value::Object(clean_activity_record_for_wire(row.clone())),
            json!({"id":"a","segments":["120000_60"],"participation":[{"name":"Mira","role":"visible","source":"screen"}]})
        );
    }

    #[test]
    fn activity_heard_and_role_classification() {
        let record = json!({
            "participation": [
                {"name": "Alice", "role": "attendee"},
                {"name": "Bob", "role": "heard"},
                {"name": "Carol", "role": "mentioned"},
                {"name": "Dave", "role": "visible"},
                {"name": "Eve", "role": "organizer"},
                {"name": "Frank"},
            ]
        });
        let people = activity_people(record.as_object().unwrap());
        assert_eq!(people.participants, vec!["Alice"]);
        assert_eq!(people.heard, vec!["Bob"]);
        assert!(people.in_photo.is_empty());
        assert_eq!(people.mentioned, vec!["Carol", "Eve", "Frank"]);
        assert_eq!(people.on_screen, vec!["Dave"]);
    }

    #[test]
    fn real_photos_split_into_in_photo_while_screenshots_and_decoys_stay_on_screen() {
        let dir = tempfile::Builder::new()
            .prefix("solstone-photo-visible-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();

        // Owner identity with an alias to verify entity_id precedence.
        let owner_dir = root.join("entities/owner");
        std::fs::create_dir_all(&owner_dir).unwrap();
        std::fs::write(
            owner_dir.join("entity.json"),
            json!({
                "id": "owner_id",
                "name": "William Shakespeare",
                "type": "Person",
                "aka": ["Will"],
                "is_principal": true
            })
            .to_string(),
        )
        .unwrap();

        // Real photo segment: image_transcript.md only.
        let photo_seg = root.join("chronicle/20250501/import.image/120000_0");
        std::fs::create_dir_all(&photo_seg).unwrap();
        std::fs::write(photo_seg.join("image_transcript.md"), "Garden photo").unwrap();

        // Imported screenshot segment: screenshot_transcript.md only.
        let shot_seg = root.join("chronicle/20250501/import.image/130000_0");
        std::fs::create_dir_all(&shot_seg).unwrap();
        std::fs::write(shot_seg.join("screenshot_transcript.md"), "Desktop UI").unwrap();

        // Ambiguous segment carrying both fails closed to on_screen.
        let both_seg = root.join("chronicle/20250501/import.image/140000_0");
        std::fs::create_dir_all(&both_seg).unwrap();
        std::fs::write(both_seg.join("image_transcript.md"), "Photo").unwrap();
        std::fs::write(both_seg.join("screenshot_transcript.md"), "Shot").unwrap();

        let mut cache = BTreeMap::new();
        let owner = crate::people_view::OwnerIdentity::load(root);

        let photo_rec = json!({
            "id": "moment_01",
            "stream": "import.image",
            "segments": ["120000_0"],
            "participation": [
                {"name": "Anne", "entity_id": "anne", "role": "visible"},
                {"name": "William Shakespeare", "entity_id": "owner_id", "role": "visible"},
                {"name": "Will", "entity_id": "other_will", "role": "visible"},
                {"name": "Will", "role": "visible"},
                {"name": "Carol", "role": "mentioned"},
            ]
        });
        let p_photo = activity_people_in_context(
            std::iter::once(photo_rec.as_object().unwrap()),
            Some(root),
            Some("20250501"),
            Some(&mut cache),
            Some(&owner),
        );
        assert_eq!(p_photo.in_photo, vec!["Anne", "Will"]);
        assert!(p_photo.on_screen.is_empty());
        assert_eq!(p_photo.mentioned, vec!["Carol"]);

        let shot_rec = json!({
            "id": "photo_999",
            "stream": "import.image",
            "segments": ["130000_0"],
            "participation": [{"name": "Screen User", "role": "visible"}]
        });
        let p_shot = activity_people_in_context(
            std::iter::once(shot_rec.as_object().unwrap()),
            Some(root),
            Some("20250501"),
            Some(&mut cache),
            None,
        );
        assert!(p_shot.in_photo.is_empty());
        assert_eq!(p_shot.on_screen, vec!["Screen User"]);

        let both_rec = json!({
            "id": "photo_both",
            "stream": "import.image",
            "segments": ["140000_0"],
            "participation": [{"name": "Ambiguous", "role": "visible"}]
        });
        let p_both = activity_people_in_context(
            std::iter::once(both_rec.as_object().unwrap()),
            Some(root),
            Some("20250501"),
            Some(&mut cache),
            None,
        );
        assert!(p_both.in_photo.is_empty());
        assert_eq!(p_both.on_screen, vec!["Ambiguous"]);

        // Non-photo stream with a synthetic "photo_" id must remain on_screen.
        let decoy_rec = json!({
            "id": "photo_decoy_01",
            "stream": "desk",
            "segments": ["120000_0"],
            "participation": [{"name": "Desk Face", "role": "visible"}]
        });
        let p_decoy = activity_people_in_context(
            std::iter::once(decoy_rec.as_object().unwrap()),
            Some(root),
            Some("20250501"),
            Some(&mut cache),
            None,
        );
        assert!(p_decoy.in_photo.is_empty());
        assert_eq!(p_decoy.on_screen, vec!["Desk Face"]);

        // Attendee outranks in_photo across merged copies.
        let attendee_copy = json!({
            "id": "moment_01_b",
            "stream": "talk",
            "segments": ["120000_0"],
            "participation": [{"name": "Anne", "role": "attendee"}]
        });
        let p_merged = activity_people_in_context(
            [
                photo_rec.as_object().unwrap(),
                attendee_copy.as_object().unwrap(),
            ]
            .into_iter(),
            Some(root),
            Some("20250501"),
            Some(&mut cache),
            Some(&owner),
        );
        assert_eq!(p_merged.participants, vec!["Anne"]);
        assert_eq!(p_merged.in_photo, vec!["Will"]);
    }

    #[test]
    fn validate_list_accepts_and_rejects_role_activity_group_by_and_compact_combinations() {
        let zone = solstone_core_time::zone("UTC").expect("UTC parses");

        let ok_roles = validate_list(
            Some(&json!({
                "day_from": "2025-01-01",
                "day_to": "2025-12-31",
                "person": "Ada Lovelace",
                "roles": ["heard", "attendee", "heard"],
                "activity": ["Reading", "deep_work"],
                "compact": true,
                "limit": 100
            })),
            &zone,
        )
        .expect("valid native filters");
        assert_eq!(ok_roles.person.as_deref(), Some("Ada Lovelace"));
        assert_eq!(
            ok_roles.roles,
            Some(vec![ActivityRole::Attendee, ActivityRole::Heard])
        );
        assert_eq!(
            ok_roles.activity,
            vec!["deep work".to_owned(), "reading".to_owned()]
        );
        assert!(ok_roles.compact);
        assert_eq!(ok_roles.limit, 100);

        let ok_rollup = validate_list(
            Some(&json!({
                "day_from": "20250101",
                "day_to": "20251231",
                "group_by": ["month", "facet"]
            })),
            &zone,
        )
        .expect("valid group_by");
        assert_eq!(
            ok_rollup.group_by,
            Some(vec![GroupByDimension::Month, GroupByDimension::Facet])
        );

        let ok_person_rollup = validate_list(
            Some(&json!({
                "day_from": "20250101",
                "day_to": "20251231",
                "group_by": ["person"],
                "roles": ["in_photo"]
            })),
            &zone,
        )
        .expect("roles allowed with group_by person");
        assert_eq!(ok_person_rollup.roles, Some(vec![ActivityRole::InPhoto]));

        for bad in [
            json!({"day": "20250101", "roles": ["attendee"]}),
            json!({"day": "20250101", "person": "Ada", "roles": []}),
            json!({"day": "20250101", "person": "   "}),
            json!({"day": "20250101", "activity": ""}),
            json!({"day": "20250101", "activity": []}),
            json!({"fields": []}),
            json!({"fields": ["title", "title"]}),
            json!({"fields": ["coordinates"]}),
            json!({"fields": ["title"], "compact": true}),
            json!({"fields": ["start"], "group_by": ["day"]}),
            json!({"fields": ["start"], "limit": 1001}),
            json!({"limit": 101}),
            json!({"day": "20250101", "group_by": []}),
            json!({"day": "20250101", "group_by": ["month", "month"]}),
            json!({"day": "20250101", "group_by": ["hour", "hour"]}),
            json!({"day": "20250101", "group_by": ["month"], "limit": 10}),
            json!({"day": "20250101", "group_by": ["hour"], "limit": 10}),
            json!({"day": "20250101", "group_by": ["month"], "cursor": "abc"}),
            json!({"day": "20250101", "group_by": ["month"], "compact": true}),
            json!({"day": "20250101", "group_by": ["month"], "roles": ["attendee"]}),
            json!({"day": "20250101", "kind": "photos"}),
            json!({"day": "20250101", "place": "London"}),
        ] {
            assert_eq!(
                validate_list(Some(&bad), &zone),
                Err(ToolError::InvalidInput),
                "{bad}"
            );
        }
    }

    #[test]
    fn group_by_always_emits_groups_count_for_empty_normal_and_truncated_results() {
        use crate::dispatch::run_mcp_probe;
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        use std::fs;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-groups-count-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let facet_id = "123e4567-e89b-42d3-a456-426614174000";
        let facet_dir = root.join("facets/work");
        fs::create_dir_all(facet_dir.join("activities")).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            json!({"id": facet_id, "title": "Work", "description": "work"}).to_string(),
        )
        .unwrap();
        let connection = "bearer:groups-count";
        PermissionStore::open(root)
            .set_permission(
                connection,
                ReadPermission {
                    categories: vec!["facets".to_owned(), "entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // 1. Empty result still emits groups_count: 0.
        let empty = run_mcp_probe(
            root,
            connection,
            "list_activities",
            &json!({"day_from": "20250101", "day_to": "20250105", "group_by": ["person"]}),
        )
        .unwrap();
        assert_eq!(empty["groups"], json!([]));
        assert_eq!(empty["groups_count"], json!(0));
        assert!(empty.get("returned").is_none());
        assert!(empty.get("days_returned").is_none());
        assert!(empty.get("has_more").is_none());
        assert!(empty.get("truncated").is_none());
        assert!(empty.get("groups_total").is_none());

        // 2. Non-truncated result emits exact groups_count matching groups.len().
        let day_lines = [
            json!({
                "id": "a1",
                "title": "Coffee",
                "activity_type": "social",
                "start": "09:00:00",
                "end": "09:30:00",
                "created_at": 1,
                "participation": [
                    {"entity_id": "p1", "name": "Alice", "role": "attendee"},
                    {"entity_id": "p2", "name": "Bob", "role": "heard"}
                ]
            }),
            json!({
                "id": "a2",
                "title": "Design",
                "activity_type": "writing",
                "start": "10:00:00",
                "end": "11:00:00",
                "created_at": 2,
                "participation": [
                    {"entity_id": "p3", "name": "Clara", "role": "attendee"}
                ]
            }),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        fs::write(
            facet_dir.join("activities/20250102.jsonl"),
            format!("{day_lines}\n"),
        )
        .unwrap();

        let small = run_mcp_probe(
            root,
            connection,
            "list_activities",
            &json!({"day_from": "20250101", "day_to": "20250105", "group_by": ["person"]}),
        )
        .unwrap();
        assert_eq!(small["groups"].as_array().unwrap().len(), 3);
        assert_eq!(small["groups_count"], json!(3));
        assert_eq!(small["total"]["count"], json!(2));
        assert!(small.get("returned").is_none());
        assert!(small.get("days_returned").is_none());
        assert!(small.get("has_more").is_none());
        assert!(small.get("truncated").is_none());
        assert!(small.get("groups_total").is_none());

        // 3. Truncated result (> 500 groups) emits groups_count: 500 alongside truncated & groups_total.
        let mut many_lines = Vec::new();
        for idx in 0..505_u32 {
            many_lines.push(
                json!({
                    "id": format!("m{idx}"),
                    "title": format!("Sync {idx}"),
                    "activity_type": "meeting",
                    "start": "12:00:00",
                    "end": "12:15:00",
                    "created_at": i64::from(idx) + 10,
                    "participation": [
                        {"entity_id": format!("person_{idx:04}"), "name": format!("Person {idx:04}"), "role": "attendee"}
                    ]
                })
                .to_string(),
            );
        }
        fs::write(
            facet_dir.join("activities/20250103.jsonl"),
            format!("{}\n", many_lines.join("\n")),
        )
        .unwrap();

        let truncated = run_mcp_probe(
            root,
            connection,
            "list_activities",
            &json!({"day_from": "20250101", "day_to": "20250105", "group_by": ["person"]}),
        )
        .unwrap();
        assert_eq!(truncated["groups"].as_array().unwrap().len(), 500);
        assert_eq!(truncated["groups_count"], json!(500));
        assert!(truncated.get("returned").is_none());
        assert!(truncated.get("days_returned").is_none());
        assert!(truncated.get("has_more").is_none());
        assert_eq!(truncated["truncated"], json!(true));
        assert_eq!(truncated["groups_total"], json!(508));
        assert_eq!(truncated["total"]["count"], json!(507));
    }

    #[test]
    fn group_by_hour_buckets_local_start_hours_and_untimed_honestly() {
        use crate::dispatch::run_mcp_probe;
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        use std::fs;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-group-hour-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({"identity": {"timezone": "America/Los_Angeles"}}).to_string(),
        )
        .unwrap();

        let facet_a = "123e4567-e89b-42d3-a456-426614174000";
        let facet_b = "123e4567-e89b-42d3-a456-426614174001";
        for (folder, id, title) in [("work", facet_a, "Work"), ("personal", facet_b, "Personal")] {
            let fdir = root.join("facets").join(folder);
            fs::create_dir_all(fdir.join("activities")).unwrap();
            fs::write(
                fdir.join("facet.json"),
                json!({"id": id, "title": title, "description": title}).to_string(),
            )
            .unwrap();
        }

        // Day 20250704 (PDT = UTC-7):
        // - a1: segment 00:15:00 (midnight hour 0, distinct from untimed null!)
        // - a2: segment 06:30:00 (hour 6, 1800s)
        // - a3: RFC 3339 UTC 13:45:00Z -> 06:45:00 PDT (hour 6)
        // - a4: untimed (no segments, no start -> hour null, NOT hour 0)
        // - a5: hidden activity at hour 14 (must be excluded)
        let work_lines = [
            json!({
                "id": "a1",
                "title": "Late night reading",
                "activity": "reading",
                "segments": ["001500_600"],
                "created_at": 1,
                "participation": [{"entity_id": "p1", "name": "Alice", "role": "attendee"}]
            }),
            json!({
                "id": "a2",
                "title": "Early standup",
                "activity": "meeting",
                "segments": ["063000_1800"],
                "created_at": 2,
                "participation": [{"entity_id": "p1", "name": "Alice", "role": "attendee"}]
            }),
            json!({
                "id": "a3",
                "title": "Coffee chat",
                "description": "A conversation about the orchard",
                "story": {"topics": ["orchard", "fruit"]},
                "active_entities": ["Garden"],
                "activity": "meeting",
                "start": "2025-07-04T13:45:00Z",
                "created_at": 3
            }),
            json!({
                "id": "a4",
                "title": "Untimed reflection",
                "activity": "writing",
                "created_at": 4
            }),
            json!({
                "id": "a5",
                "title": "Hidden afternoon task",
                "activity": "writing",
                "start": "14:00:00",
                "end": "14:30:00",
                "hidden": true,
                "created_at": 5
            }),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        fs::write(
            root.join("facets/work/activities/20250704.jsonl"),
            format!("{work_lines}\n"),
        )
        .unwrap();

        let personal_lines = [json!({
            "id": "b1",
            "title": "Evening walk",
            "activity": "walking",
            "start": "21:10:00",
            "end": "21:40:00",
            "created_at": 6
        })]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        fs::write(
            root.join("facets/personal/activities/20250704.jsonl"),
            format!("{personal_lines}\n"),
        )
        .unwrap();

        let conn = "bearer:hour-rollup";
        PermissionStore::open(root)
            .set_permission(
                conn,
                ReadPermission {
                    categories: vec!["facets".to_owned(), "entities".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // 1. Single dimension: group_by: ["hour"] -> sorted 0, 6, 21, null (last).
        let by_hour = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "group_by": ["hour"]}),
        )
        .unwrap();
        assert_eq!(by_hour["group_by"], json!(["hour"]));
        let groups = by_hour["groups"].as_array().unwrap();
        let hours: Vec<Value> = groups.iter().map(|g| g["hour"].clone()).collect();
        assert_eq!(hours, vec![json!(0), json!(6), json!(21), Value::Null]);
        assert_eq!(groups[0]["count"], json!(1));
        assert_eq!(groups[0]["duration_sec"], json!(600));
        assert_eq!(groups[1]["count"], json!(2));
        assert_eq!(groups[1]["timed_count"], json!(1));
        assert_eq!(groups[1]["duration_sec"], json!(1800));
        assert_eq!(groups[2]["count"], json!(1));
        assert_eq!(groups[2]["duration_sec"], json!(1800));
        assert_eq!(groups[3]["count"], json!(1));
        assert_eq!(groups[3]["timed_count"], json!(0));
        assert_eq!(by_hour["total"]["count"], json!(5));
        assert_eq!(by_hour["total"]["start_time_count"], 4);
        assert_eq!(groups[1]["start_time_count"], 2);
        assert_eq!(groups[3]["start_time_count"], 0);

        let projected = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "facet":"work", "fields":["title", "local_start", "topics", "description", "entities"]}),
        )
        .unwrap();
        assert_eq!(
            projected["activities"][2],
            json!({"title":"Coffee chat","local_start":"06:45:00","topics":["orchard","fruit"],
                   "description":"A conversation about the orchard","entities":["Garden"]})
        );
        assert_eq!(
            projected["activities"][3],
            json!({"title":"Untimed reflection","entities":[]})
        );

        // 2. Composable multi-axis: ["activity", "hour"] and ["person", "hour"].
        let act_hour = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "group_by": ["activity", "hour"]}),
        )
        .unwrap();
        let act_groups = act_hour["groups"].as_array().unwrap();
        assert!(
            act_groups
                .iter()
                .any(|g| { g["activity"] == "meeting" && g["hour"] == 6 && g["count"] == 2 })
        );
        assert!(
            act_groups
                .iter()
                .any(|g| { g["activity"] == "writing" && g["hour"].is_null() && g["count"] == 1 })
        );

        let person_hour = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "group_by": ["person", "hour"]}),
        )
        .unwrap();
        let p_groups = person_hour["groups"].as_array().unwrap();
        assert_eq!(p_groups.len(), 2);
        assert_eq!(p_groups[0]["person"], json!("Alice"));
        assert_eq!(p_groups[0]["hour"], json!(0));
        assert_eq!(p_groups[1]["person"], json!("Alice"));
        assert_eq!(p_groups[1]["hour"], json!(6));

        let ordinary = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day":"20250704","person":"Alice","compact":true}),
        )
        .unwrap();
        let alice = ordinary["activities"].as_array().unwrap();
        assert_eq!(alice.len(), 2);
        for (group, activity) in p_groups.iter().zip(alice) {
            assert!(activity["link"].is_string());
            assert_eq!(group["link"], activity["link"]);
        }
        // 3. Omitting "hour" stays unchanged (no "hour" key in groups).
        let no_hour = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "group_by": ["facet"]}),
        )
        .unwrap();
        assert_eq!(no_hour["total"]["start_time_count"], 4);
        for g in no_hour["groups"].as_array().unwrap() {
            assert!(g.get("hour").is_none(), "unexpected hour key: {g}");
        }

        // 4. Facet-scoped connection excludes Personal facet's hour 21 activity.
        PermissionStore::open(root)
            .set_permission(
                conn,
                ReadPermission {
                    categories: vec!["facets".to_owned(), "entities".to_owned()],
                    scope: ReadScope::Facets {
                        ids: vec![facet_a.to_owned()],
                    },
                },
            )
            .unwrap();
        let scoped = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day": "20250704", "group_by": ["hour"]}),
        )
        .unwrap();
        let scoped_hours: Vec<Value> = scoped["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["hour"].clone())
            .collect();
        assert_eq!(scoped_hours, vec![json!(0), json!(6), Value::Null]);
        let unsealable = json!({"id":"not a link","title":"Breakfast","activity":"meeting","created_at":9,
            "start":"06:58:00","participation":[{"entity_id":"p1","name":"Alice","role":"attendee"}]});
        fs::write(
            root.join("facets/work/activities/20250704.jsonl"),
            format!("{work_lines}\n{unsealable}\n"),
        )
        .unwrap();
        let mixed = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"day":"20250704","group_by":["person","hour"]}),
        )
        .unwrap();
        assert_eq!(mixed["groups"][1]["count"], 2);
        assert_eq!(mixed["groups"][1]["link"], alice[1]["link"]);
    }

    #[test]
    fn activity_entity_resolver_handles_precedence_fallback_exclusions_and_folding() {
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let facet_a = "11111111-1111-4111-8111-111111111111";
        let facet_b = "22222222-2222-4222-8222-222222222222";
        for (dir_name, id, title) in [("alpha", facet_a, "Alpha"), ("beta", facet_b, "Beta")] {
            let fdir = root.join("facets").join(dir_name);
            fs::create_dir_all(fdir.join("activities")).unwrap();
            fs::write(
                fdir.join("facet.json"),
                json!({"id": id, "title": title, "description": ""}).to_string(),
            )
            .unwrap();
        }
        // Entities: principal owner, live Work, unambiguous blocked entity,
        // live Person sharing name with a blocked entity, and retired slug.
        let write_entity = |dir_name: &str, body: Value| {
            let edir = root.join("entities").join(dir_name);
            fs::create_dir_all(&edir).unwrap();
            fs::write(edir.join("entity.json"), body.to_string()).unwrap();
        };
        write_entity(
            "owner_self",
            json!({"id": "owner_self", "name": "Morgan Owner", "aka": ["Mo"], "type": "Person", "is_principal": true}),
        );
        write_entity(
            "north_bridge",
            json!({"id": "north_bridge", "name": "North Bridge", "type": "Work"}),
        );
        write_entity(
            "blocked_only",
            json!({"id": "blocked_only", "name": "Blocked Only", "type": "Project", "blocked": true}),
        );
        write_entity(
            "sam_live",
            json!({"id": "sam_live", "name": "Sam", "type": "Person"}),
        );
        write_entity(
            "sam_blocked",
            json!({"id": "sam_blocked", "name": "Sam", "type": "Person", "blocked": true}),
        );
        fs::write(
            root.join("entities/retired.json"),
            json!({
                "ids": {
                    "trashed_slug": {"state": "deleted", "dir": "trashed_slug", "at": "2026-01-01T00:00:00Z"}
                }
            })
            .to_string(),
        )
        .unwrap();

        let day = "20260309";
        let write_seg = |seg: &str, facets_json: &str, sense_bytes: &[u8]| {
            let sdir = root
                .join("chronicle")
                .join(day)
                .join("desk")
                .join(seg)
                .join("talents");
            fs::create_dir_all(&sdir).unwrap();
            fs::write(sdir.join("facets.json"), facets_json).unwrap();
            fs::write(sdir.join("sense.json"), sense_bytes).unwrap();
        };
        write_seg(
            "090000_300",
            "[{\"facet\":\"alpha\"}]",
            json!({
                "entities": [
                    {"name": "Morgan Owner"},
                    {"name": "Mo"},
                    {"name": "North Bridge"},
                    {"name": "north bridge"},
                    {"name": "Blocked Only"},
                    {"name": "Sam"},
                    {"name": "trashed_slug"},
                    {"name": "South Span"}
                ]
            })
            .to_string()
            .as_bytes(),
        );
        write_seg(
            "090500_300",
            "[{\"facet\":\"alpha\"},{\"facet\":\"beta\"}]",
            json!({"entities": [{"name": "Shared Scope"}]})
                .to_string()
                .as_bytes(),
        );
        // Tombstoned segment fails closed.
        write_seg(
            "091000_300",
            "[{\"facet\":\"alpha\"}]",
            json!({"entities": [{"name": "Deleted Entity"}]})
                .to_string()
                .as_bytes(),
        );
        fs::write(
            root.join("chronicle/20260309/desk/091000_300/tombstone.json"),
            "{}",
        )
        .unwrap();
        // Oversized (> 1 MiB) and malformed sense.json fail closed without breaking siblings.
        write_seg(
            "091500_300",
            "[{\"facet\":\"alpha\"}]",
            vec![b' '; crate::may_see::MAX_SENSE_JSON_BYTES + 16].as_slice(),
        );
        write_seg("092000_300", "[{\"facet\":\"alpha\"}]", b"{bad json");

        let conn = "bearer:entity-fallback-unit";
        let set_scope = |scope: ReadScope| {
            PermissionStore::open(root)
                .set_permission(
                    conn,
                    ReadPermission {
                        categories: vec!["facets".to_owned(), "entities".to_owned()],
                        scope,
                    },
                )
                .unwrap();
            match crate::permissions::evaluate_connection_read(root, conn) {
                crate::permissions::PermissionDecision::Snapshot(s) => s,
                other => panic!("expected snapshot, got {other:?}"),
            }
        };

        let missing_rec = json!({
            "id": "a1",
            "stream": "desk",
            "segments": ["090000_300", "090500_300", "091000_300", "091500_300", "092000_300"]
        })
        .as_object()
        .unwrap()
        .clone();
        let null_rec = json!({
            "id": "a2",
            "stream": "desk",
            "active_entities": null,
            "segments": ["090000_300"]
        })
        .as_object()
        .unwrap()
        .clone();
        let empty_explicit = json!({
            "id": "a3",
            "stream": "desk",
            "active_entities": [],
            "segments": ["090000_300"]
        })
        .as_object()
        .unwrap()
        .clone();
        let manual_explicit = json!({
            "id": "a4",
            "stream": "desk",
            "active_entities": ["Manual Tag", "manual tag"],
            "segments": ["090000_300"]
        })
        .as_object()
        .unwrap()
        .clone();

        // WholeJournal: reads alpha + [alpha, beta], excludes tombstoned/oversized/malformed/owner/blocked/retired.
        let whole_snap = set_scope(ReadScope::WholeJournal);
        let mut whole = ActivityEntityResolver::new(root, &whole_snap);
        assert_eq!(
            whole.resolve_record("alpha", day, &missing_rec),
            vec!["North Bridge", "Sam", "South Span", "Shared Scope"]
        );
        assert_eq!(
            whole.resolve_record("alpha", day, &null_rec),
            vec!["North Bridge", "Sam", "South Span"]
        );
        assert!(
            whole
                .resolve_record("alpha", day, &empty_explicit)
                .is_empty()
        );
        assert_eq!(
            whole.resolve_record("alpha", day, &manual_explicit),
            vec!["Manual Tag"]
        );
        // Copy folding merges explicit + fallback across copies with case-insensitive dedup.
        assert_eq!(
            whole.resolve_moment(day, [("alpha", &manual_explicit), ("beta", &null_rec)]),
            vec!["Manual Tag", "North Bridge", "Sam", "South Span"]
        );

        // ChosenFacets { alpha }: rejects [alpha, beta] segment while reading [alpha]-only segment.
        let scoped_snap = set_scope(ReadScope::Facets {
            ids: vec![facet_a.to_owned()],
        });
        let mut scoped = ActivityEntityResolver::new(root, &scoped_snap);
        assert_eq!(
            scoped.resolve_record("alpha", day, &missing_rec),
            vec!["North Bridge", "Sam", "South Span"]
        );
    }

    #[test]
    fn count_distinct_activity_days_deduplicates_valid_day_keys_only() {
        assert_eq!(count_distinct_activity_days(std::iter::empty()), 0);
        assert_eq!(
            count_distinct_activity_days(["20260308", "20260308", "20260309", "bad", "2026-03-10"]),
            2
        );
    }

    #[test]
    fn activities_list_response_emits_header_first_pagination_metadata() {
        let partial = activities_list_response_value(
            vec![json!({"title": "A"}), json!({"title": "B"})],
            2,
            Some("tok_next".to_owned()),
            false,
        );
        assert_eq!(partial["returned"], 2);
        assert_eq!(partial["days_returned"], 2);
        assert_eq!(partial["has_more"], true);
        assert_eq!(partial["truncated"], true);
        assert_eq!(partial["next_cursor"], "tok_next");
        assert!(partial.get("body_note").is_none());

        let wire = serde_json::to_string(&partial).unwrap();
        let pos_returned = wire.find("\"returned\":").unwrap();
        let pos_days = wire.find("\"days_returned\":").unwrap();
        let pos_has_more = wire.find("\"has_more\":").unwrap();
        let pos_truncated = wire.find("\"truncated\":").unwrap();
        let pos_cursor = wire.find("\"next_cursor\":").unwrap();
        let pos_activities = wire.find("\"activities\":").unwrap();
        assert!(pos_returned < pos_days);
        assert!(pos_days < pos_has_more);
        assert!(pos_has_more < pos_truncated);
        assert!(pos_truncated < pos_cursor);
        assert!(pos_cursor < pos_activities);

        let final_page = activities_list_response_value(vec![json!({"title": "C"})], 1, None, true);
        assert_eq!(final_page["returned"], 1);
        assert_eq!(final_page["days_returned"], 1);
        assert_eq!(final_page["has_more"], false);
        assert!(final_page.get("truncated").is_none());
        assert!(final_page.get("next_cursor").is_none());
        assert_eq!(
            final_page["body_note"],
            crate::body_source::BODY_NOT_GRANTED
        );

        let zone = solstone_core_time::zone("UTC").expect("UTC parses");
        let list_req = validate_list(Some(&json!({"day": "20260308"})), &zone).unwrap();
        let empty_list = empty_activities_response_value(&list_req);
        assert_eq!(empty_list["returned"], 0);
        assert_eq!(empty_list["days_returned"], 0);
        assert_eq!(empty_list["has_more"], false);
        assert!(empty_list.get("truncated").is_none());
        assert!(empty_list.get("next_cursor").is_none());
        assert_eq!(empty_list["activities"], json!([]));

        let group_req = validate_list(
            Some(&json!({"day": "20260308", "group_by": ["month"]})),
            &zone,
        )
        .unwrap();
        let empty_group = empty_activities_response_value(&group_req);
        assert!(empty_group.get("returned").is_none());
        assert!(empty_group.get("days_returned").is_none());
        assert!(empty_group.get("has_more").is_none());
        assert!(empty_group.get("truncated").is_none());
    }

    #[test]
    fn list_activities_execute_list_emits_header_first_pagination_metadata() {
        use crate::dispatch::run_mcp_probe;
        use crate::permissions::{PermissionStore, ReadPermission, ReadScope};
        use std::fs;

        let dir = tempfile::Builder::new()
            .prefix("solstone-mcp-list-pagination-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let root = dir.path();
        let facet_id = "123e4567-e89b-42d3-a456-426614174000";
        let facet_dir = root.join("facets/work");
        fs::create_dir_all(facet_dir.join("activities")).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            json!({"id": facet_id, "title": "Work", "description": "work"}).to_string(),
        )
        .unwrap();
        let conn = "bearer:list-pagination-unit";
        PermissionStore::open(root)
            .set_permission(
                conn,
                ReadPermission {
                    categories: vec!["facets".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // Empty range and unmatched facet early return.
        for args in [
            json!({"from": "20260301", "to": "20260302"}),
            json!({"from": "20260301", "to": "20260302", "facet": "missing"}),
        ] {
            let empty = run_mcp_probe(root, conn, "list_activities", &args).unwrap();
            assert_eq!(empty["returned"], 0);
            assert_eq!(empty["days_returned"], 0);
            assert_eq!(empty["has_more"], false);
            assert!(empty.get("truncated").is_none());
            assert!(empty.get("next_cursor").is_none());
            assert_eq!(empty["activities"], json!([]));
        }

        // Same-day multiplicity across 2 days (2 rows on 20260308 + 1 on 20260309).
        fs::write(
            facet_dir.join("activities/20260308.jsonl"),
            format!(
                "{}\n{}\n",
                json!({"id": "a1", "title": "One", "created_at": 10}),
                json!({"id": "a2", "title": "Two", "created_at": 20}),
            ),
        )
        .unwrap();
        fs::write(
            facet_dir.join("activities/20260309.jsonl"),
            format!(
                "{}\n",
                json!({"id": "b1", "title": "Three", "created_at": 10})
            ),
        )
        .unwrap();

        for compact in [false, true] {
            let exact = run_mcp_probe(
                root,
                conn,
                "list_activities",
                &json!({"from": "20260308", "to": "20260309", "limit": 3, "compact": compact}),
            )
            .unwrap();
            assert_eq!(exact["returned"], 3);
            assert_eq!(exact["days_returned"], 2);
            assert_eq!(exact["has_more"], false);
            assert!(exact.get("truncated").is_none());
            assert!(exact.get("next_cursor").is_none());

            let p1 = run_mcp_probe(
                root,
                conn,
                "list_activities",
                &json!({"from": "20260308", "to": "20260309", "limit": 2, "compact": compact}),
            )
            .unwrap();
            assert_eq!(p1["returned"], 2);
            assert_eq!(p1["days_returned"], 1);
            assert_eq!(p1["has_more"], true);
            assert_eq!(p1["truncated"], true);
            let wire = serde_json::to_string(&p1).unwrap();
            assert!(wire.find("\"returned\":").unwrap() < wire.find("\"activities\":").unwrap());
            assert!(wire.find("\"truncated\":").unwrap() < wire.find("\"activities\":").unwrap());
            assert!(wire.find("\"next_cursor\":").unwrap() < wire.find("\"activities\":").unwrap());

            let p2 = run_mcp_probe(
                root,
                conn,
                "list_activities",
                &json!({
                    "from": "20260308",
                    "to": "20260309",
                    "limit": 2,
                    "compact": compact,
                    "cursor": p1["next_cursor"],
                }),
            )
            .unwrap();
            assert_eq!(p2["returned"], 1);
            assert_eq!(p2["days_returned"], 1);
            assert_eq!(p2["has_more"], false);
            assert!(p2.get("truncated").is_none());
            assert!(p2.get("next_cursor").is_none());
        }

        // Fields byte-cap slice isolation across 3 distinct days with "day" omitted:
        // 5 + 5 + 3 = 13 rows (<= limit 1000), ~22 KiB escaped "<" each, so page 1 cuts
        // inside 20260312 (days_returned: 2 < 3) and leaves 20260313 strictly on page 2.
        for (day, count) in [("20260311", 5), ("20260312", 5), ("20260313", 3)] {
            let mut lines = String::new();
            for i in 0..count {
                let title = format!("{day}-{i} {}", "<".repeat(5_500));
                let row = json!({"id": format!("u_{day}_{i}"), "title": title, "created_at": (i + 1) * 10});
                lines.push_str(&row.to_string());
                lines.push('\n');
            }
            fs::write(facet_dir.join(format!("activities/{day}.jsonl")), lines).unwrap();
        }
        let byte_p1 = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({"from": "20260311", "to": "20260313", "fields": ["title"], "limit": 1000}),
        )
        .unwrap();
        let p1_len = byte_p1["activities"].as_array().unwrap().len();
        assert!(p1_len > 5 && p1_len < 10, "unexpected page 1 len {p1_len}");
        assert_eq!(byte_p1["returned"], p1_len);
        assert_eq!(byte_p1["days_returned"], 2);
        assert_eq!(byte_p1["has_more"], true);
        assert_eq!(byte_p1["truncated"], true);
        assert!(byte_p1["activities"][0].get("day").is_none());
        let byte_wire = serde_json::to_string(&byte_p1).unwrap();
        assert!(
            byte_wire.find("\"next_cursor\":").unwrap()
                < byte_wire.find("\"activities\":").unwrap()
        );

        let byte_p2 = run_mcp_probe(
            root,
            conn,
            "list_activities",
            &json!({
                "from": "20260311",
                "to": "20260313",
                "fields": ["title"],
                "limit": 1000,
                "cursor": byte_p1["next_cursor"],
            }),
        )
        .unwrap();
        let p2_len = byte_p2["activities"].as_array().unwrap().len();
        assert_eq!(p1_len + p2_len, 13);
        assert_eq!(byte_p2["returned"], p2_len);
        assert_eq!(byte_p2["days_returned"], 2);
        assert_eq!(byte_p2["has_more"], false);
        assert!(byte_p2.get("truncated").is_none());
        assert!(byte_p2.get("next_cursor").is_none());
    }
}
