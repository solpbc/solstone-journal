// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-time hydration of lightweight Experience internal refs and decoupled
//! share-time detail policy projection.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::{
    EntityIdentityMap, hidden_participation_ids_for_live,
    live_journal_entities_with_malformed_check, live_merge_successor_in, read_identity_map,
};
use solstone_core_entity_matching::normalize_resolution_query;
use solstone_core_format::content::activity_field_own;
use solstone_core_format::content::experiences::{
    ActivityRef, ExperienceMoment, ExperienceRecord, ShareDetailPolicy,
};
use solstone_core_format::reaction_display;
use solstone_core_format::stored_markdown::imported_image_description_is_unavailable;
use solstone_core_segment::{GoneSegments, live_segment_dir};

use crate::store::experiences::{activity_row_bounds_secs, format_hm, format_iso_day};
use crate::{
    leave_out_removed, list_declared_facet_names, load_activity_records_readable,
    read_facet_declaration,
};

/// Hydrated corroborated person attached to an Experience.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedPerson {
    pub entity_id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(rename = "type")]
    pub entity_type: String,
}

/// Segment evidence link attached to a hydrated constituent activity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedSegmentEvidence {
    pub day: String,
    pub stream: String,
    pub segment: String,
    /// The devices whose live recording this is, when the activity names none.
    #[serde(skip)]
    found_in: Vec<String>,
    pub transcript_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    /// What the segment says: its own one-line summary from its Sense
    /// output, when it has one that can be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

impl HydratedSegmentEvidence {
    /// Every device this segment may have been recorded on: the activity's
    /// own, or those found when it names none.
    pub fn recorded_on(&self) -> &[String] {
        if self.found_in.is_empty() {
            std::slice::from_ref(&self.stream)
        } else {
            &self.found_in
        }
    }

    /// The one device whose photo and words can stand for this segment.
    fn source(&self) -> &str {
        one_device(&self.found_in, &self.stream)
    }
}

fn one_device<'a>(found_in: &'a [String], stream: &'a str) -> &'a str {
    match found_in {
        [only] => only,
        _ => stream,
    }
}

/// Hydrated constituent activity view resolved live from facet JSONL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedActivity {
    #[serde(rename = "ref")]
    pub ref_item: ActivityRef,
    pub facet: String,
    #[serde(default)]
    pub stream: String,
    pub activity: String,
    pub title: String,
    /// Whether the owner wrote the title for this activity.
    #[serde(skip)]
    pub title_own: bool,
    pub description: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_min: u32,
    pub seg_count: usize,
    #[serde(default)]
    pub segments: Vec<String>,
    #[serde(default)]
    pub segment_evidence: Vec<HydratedSegmentEvidence>,
    pub has_story: bool,
    pub hidden: bool,
    pub missing: bool,
}

/// Hydrated media item resolved live from chronicle segments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedMedia {
    pub media_ref: String,
    pub day: String,
    pub stream: String,
    pub segment: String,
    /// `"photo"` or `"screenshot"`.
    pub kind: String,
    pub caption: String,
    pub live: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_url: Option<String>,
}

/// Nearby activity candidate offered to the owner editor for structural add
/// (including optional sibling-facet candidates for explicit cross-facet add).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NearbyCandidateActivity {
    #[serde(rename = "ref")]
    pub ref_item: ActivityRef,
    pub facet: String,
    pub activity: String,
    pub title: String,
    pub description: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_min: u32,
    pub seg_count: usize,
    pub is_cross_facet: bool,
}

/// Stored Experience record combined with live hydrated people, activities, and media.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedExperience {
    #[serde(flatten)]
    pub experience: ExperienceRecord,
    pub hydrated: HydratedRefs,
    /// All live photo/screenshot media co-present across this Experience's attached
    /// activities (including media not yet selected in any moment), for the
    /// per-moment media picker.
    #[serde(default)]
    pub available_media: Vec<HydratedMedia>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nearby_candidates: Option<Vec<NearbyCandidateActivity>>,
}

/// Live resolved internal references attached to a hydrated Experience.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedRefs {
    pub people: Vec<HydratedPerson>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<HydratedPerson>,
    /// Activities that support a name, for the owner's leave-out controls.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub name_sources: BTreeMap<String, Vec<ActivityRef>>,
    pub activities: Vec<HydratedActivity>,
    pub media: Vec<HydratedMedia>,
}

/// Projected moment shape emitted by [`project_experience_for_share`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareProjectedMoment {
    pub id: String,
    pub started_at: String,
    pub ended_at: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_refs: Vec<ActivityRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub segment_refs: Vec<String>,
}

/// Pure share-time projection over a hydrated Experience under a [`ShareDetailPolicy`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareProjectedExperience {
    pub policy: String,
    pub tier: String,
    pub id: String,
    pub primary_facet: String,
    pub anchor_day: String,
    pub started_at: String,
    pub ended_at: String,
    pub title: String,
    pub summary: String,
    pub people: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<String>,
    pub locations: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moments: Option<Vec<ShareProjectedMoment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<HydratedMedia>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activities: Option<Vec<HydratedActivity>>,
}

/// Hydrate a stored Experience record live against current journal state.
///
/// - Respects `hidden_participation_entity_ids` (dropping trashed/blocked/principal/non-Person IDs)
///   and remaps merged entities to their live survivor.
/// - Hydrates constituent activities from each `ActivityRef`'s effective facet and day.
/// - Hydrates `media_refs` against live chronicle segment directories (`live_segment_dir`).
/// - Optionally collects nearby candidate activities (`Some(false)` for primary facet only,
///   `Some(true)` to include sibling unmuted facets for explicit cross-facet add).
pub fn hydrate_experience(
    journal_root: &Path,
    experience: ExperienceRecord,
    include_nearby: Option<bool>,
) -> HydratedExperience {
    let context = ExperienceHydrationContext::load(journal_root);
    hydrate_experience_with(journal_root, experience, include_nearby, &context)
}

/// `people` by the ids an Experience names them by now: whoever was merged into
/// another is named as them.
pub fn merge_survivors(journal_root: &Path, people: &BTreeSet<String>) -> BTreeSet<String> {
    let map = (!people.is_empty()).then(|| read_identity_map(journal_root).ok());
    let Some(map) = map.flatten() else {
        return people.clone();
    };
    let now = |id: &String| live_merge_successor_in(journal_root, &map, id);
    people
        .iter()
        .map(|id| now(id).unwrap_or_else(|| id.clone()))
        .collect()
}

/// The journal's entity state an Experience hydration reads: hidden ids, live
/// names and types, and the identity map merges are followed through. Each load
/// reads every entity, so a caller hydrating many Experiences loads it once.
pub struct ExperienceHydrationContext {
    hidden_ids: BTreeSet<String>,
    entities_by_id: BTreeMap<String, HydratedPerson>,
    subjects: HashMap<String, String>,
    identity_map: Option<EntityIdentityMap>,
}

impl ExperienceHydrationContext {
    /// Read the journal's entity state as it is now.
    pub fn load(journal_root: &Path) -> Self {
        // One listing of the journal's entities serves both the hidden set and
        // the names, as each read it before.
        let (live, malformed) = live_journal_entities_with_malformed_check(journal_root)
            .unwrap_or_else(|_| (Vec::new(), true));
        // Count every claim before filtering. A blocked namesake cannot turn
        // an ambiguous mention into a unique match.
        let mut subjects = HashMap::new();
        if !malformed {
            for (_, e) in &live {
                let aliases = e.value["aka"].as_array().into_iter().flatten();
                for label in std::iter::once(&e.value["name"])
                    .chain(aliases)
                    .filter_map(Value::as_str)
                {
                    let key = normalize_resolution_query(label);
                    if key.is_empty() {
                        continue;
                    }
                    let id = subjects.entry(key).or_insert_with(|| e.id.clone());
                    if *id != e.id {
                        id.clear();
                    }
                }
            }
        }
        let hidden_ids = hidden_participation_ids_for_live(journal_root, &live);
        let entities_by_id = live
            .into_iter()
            .map(|(_, e)| e)
            .filter(|e| !e.is_blocked() && !e.is_principal())
            .map(|e| {
                let name = e
                    .value
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                let etype = e.entity_type().unwrap_or("Person").to_owned();
                let aliases = e
                    .value
                    .get("aka")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|alias| !alias.is_empty())
                    .map(str::to_owned)
                    .collect();
                (
                    e.id.clone(),
                    HydratedPerson {
                        name,
                        aliases,
                        entity_type: etype,
                        entity_id: e.id,
                    },
                )
            })
            .collect();
        Self {
            hidden_ids,
            subjects,
            entities_by_id,
            identity_map: read_identity_map(journal_root).ok(),
        }
    }

    /// `hidden_participation_entity_ids` as read by [`Self::load`].
    #[must_use]
    pub fn hidden_ids(&self) -> &BTreeSet<String> {
        &self.hidden_ids
    }
}

#[cfg(test)]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct HydrationStats {
    day_loads: usize,
    effective_stream_calls: usize,
    removed_checks: usize,
    live_segment_dir_calls: usize,
    media_disk_lookups: usize,
    merge_lookups: usize,
}

#[derive(Default)]
struct HydrationBatchCache<'a> {
    /// Cached `load_activity_records_readable(..., include_hidden = true)` rows per `(facet, day)`.
    /// Never shared with `nearby_candidate_activities`, which needs `include_hidden = false`.
    day_cache: BTreeMap<(String, String), Vec<Map<String, Value>>>,
    recordings: solstone_core_segment::activity::ActivityRecordings,
    gone_by_day: HashMap<String, GoneSegments<'a>>,
    media_cache: HashMap<String, Option<HydratedMedia>>,
    merge_cache: HashMap<String, String>,
    hidden_names: HashMap<String, Option<HiddenKeys>>,
    #[cfg(test)]
    stats: HydrationStats,
}

/// Hydrate a list of Experiences from one read of the journal's entity state
/// (none for an empty list), each exactly as [`hydrate_experience`] would.
pub fn hydrate_experiences(
    journal_root: &Path,
    experiences: Vec<ExperienceRecord>,
) -> Vec<HydratedExperience> {
    if experiences.is_empty() {
        return Vec::new();
    }
    let context = ExperienceHydrationContext::load(journal_root);
    let mut cache = HydrationBatchCache::default();
    hydrate_experiences_with_cache(journal_root, experiences, &context, &mut cache)
}

fn hydrate_experiences_with_cache<'a>(
    journal_root: &'a Path,
    experiences: Vec<ExperienceRecord>,
    context: &ExperienceHydrationContext,
    cache: &mut HydrationBatchCache<'a>,
) -> Vec<HydratedExperience> {
    experiences
        .into_iter()
        .map(|experience| hydrate_experience_cached(journal_root, experience, None, context, cache))
        .collect()
}

/// [`hydrate_experience`] against entity state already read with
/// [`ExperienceHydrationContext::load`].
pub fn hydrate_experience_with(
    journal_root: &Path,
    experience: ExperienceRecord,
    include_nearby: Option<bool>,
    context: &ExperienceHydrationContext,
) -> HydratedExperience {
    let mut cache = HydrationBatchCache::default();
    hydrate_experience_cached(
        journal_root,
        experience,
        include_nearby,
        context,
        &mut cache,
    )
}

pub fn is_speaker_or_unknown_name(name: &str) -> bool {
    let low = name.trim().to_lowercase();
    if low.is_empty()
        || low.starts_with("unidentified")
        || low.starts_with("unknown")
        || low == "your agent"
    {
        return true;
    }
    if let Some(rest) = low.strip_prefix("speaker") {
        let rest = rest.trim();
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
    }
    false
}

/// The same evidence must qualify at composition and when attributing a
/// name to activities in a share. The activity fields are already lowercase.
pub fn corroborates_participation(
    raw_name: &str,
    role: &str,
    src: &str,
    act_type: &str,
    stream: &str,
    story_text: &str,
) -> bool {
    if is_speaker_or_unknown_name(raw_name) {
        return false;
    }
    if !matches!(role, "attendee" | "corresponded" | "heard") {
        return false;
    }
    if src == "screen" {
        if !matches!(act_type, "meeting" | "social" | "call" | "conversation") {
            return false;
        }
        if stream.contains("tmux") || stream == "desk" {
            return false;
        }
        let low_name = raw_name.to_lowercase();
        let last_tok = low_name.split_whitespace().last().unwrap_or("");
        if !story_text.contains(&low_name)
            && (last_tok.is_empty() || !story_text.contains(last_tok))
            && !stream.contains("mobile")
        {
            return false;
        }
    }
    true
}

fn mentions(text: &str, label: &str) -> bool {
    text.match_indices(label).any(|(start, _)| {
        !text[..start]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
            && !text[start + label.len()..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric)
    })
}

fn hydrate_experience_cached<'a>(
    journal_root: &'a Path,
    experience: ExperienceRecord,
    include_nearby: Option<bool>,
    context: &ExperienceHydrationContext,
    cache: &mut HydrationBatchCache<'a>,
) -> HydratedExperience {
    let hidden_ids = &context.hidden_ids;
    let entities_by_id = &context.entities_by_id;

    let resolve = |raw_eid: &str, cache: &mut HashMap<String, String>| match cache.get(raw_eid) {
        Some(cached) => cached.clone(),
        None => {
            let resolved = context
                .identity_map
                .as_ref()
                .and_then(|map| live_merge_successor_in(journal_root, map, raw_eid))
                .unwrap_or_else(|| raw_eid.to_owned());
            cache.insert(raw_eid.to_owned(), resolved.clone());
            resolved
        }
    };
    let mut seen_people = BTreeSet::new();
    let mut people = Vec::new();
    for raw_eid in &experience.entity_refs {
        #[cfg(test)]
        if !cache.merge_cache.contains_key(raw_eid) && context.identity_map.is_some() {
            cache.stats.merge_lookups += 1;
        }
        let resolved_id = resolve(raw_eid, &mut cache.merge_cache);
        if hidden_ids.contains(&resolved_id) || hidden_ids.contains(raw_eid) {
            continue;
        }
        if !seen_people.insert(resolved_id.clone()) {
            continue;
        }
        let mut person = entities_by_id
            .get(&resolved_id)
            .cloned()
            .unwrap_or_else(|| HydratedPerson {
                entity_id: resolved_id.clone(),
                name: String::new(),
                aliases: Vec::new(),
                entity_type: "Person".to_owned(),
            });
        if !person.entity_type.eq_ignore_ascii_case("Person") {
            continue;
        }
        if person.name.is_empty() {
            person.name = resolved_id;
        }
        people.push(person);
    }

    let mut about = BTreeMap::new();
    let mut name_sources: BTreeMap<String, Vec<ActivityRef>> = BTreeMap::new();
    let mut activities = Vec::with_capacity(experience.activities.len());
    for act_ref in &experience.activities {
        let facet = act_ref
            .effective_facet(&experience.primary_facet)
            .to_owned();
        let day_key = (facet.clone(), act_ref.day.clone());
        if !cache.day_cache.contains_key(&day_key) {
            #[cfg(test)]
            {
                cache.stats.day_loads += 1;
            }
            let mut loaded =
                load_activity_records_readable(journal_root, &facet, &act_ref.day, true)
                    .unwrap_or_default();
            loaded
                .iter_mut()
                .for_each(reaction_display::project_as_written);
            cache.day_cache.insert(day_key.clone(), loaded);
        }
        let rows = &cache.day_cache[&day_key];
        let mut found: Option<(&Map<String, Value>, String)> = None;
        for row in rows {
            let row_id = row.get("id").and_then(Value::as_str).unwrap_or("");
            if row_id != act_ref.id {
                continue;
            }
            let gone = cache
                .gone_by_day
                .entry(act_ref.day.clone())
                .or_insert_with(|| GoneSegments::for_owned_day(journal_root, act_ref.day.clone()));
            if act_ref.stream.is_empty() {
                #[cfg(test)]
                {
                    cache.stats.removed_checks += 1;
                }
                if gone.record_names_removed_segment(row) {
                    continue;
                }
                #[cfg(test)]
                {
                    cache.stats.effective_stream_calls += 1;
                }
                let stream = gone
                    .effective_activity_stream(row)
                    .unwrap_or(&act_ref.stream)
                    .to_owned();
                found = Some((row, stream));
                break;
            }
            #[cfg(test)]
            {
                cache.stats.effective_stream_calls += 1;
            }
            let row_stream = gone.effective_activity_stream(row);
            if row_stream.unwrap_or("") != act_ref.stream {
                continue;
            }
            #[cfg(test)]
            {
                cache.stats.removed_checks += 1;
            }
            if gone.record_names_removed_segment(row) {
                continue;
            }
            let stream = row_stream.unwrap_or(&act_ref.stream).to_owned();
            found = Some((row, stream));
            break;
        }
        match found {
            Some((row, resolved_stream)) => {
                let activity = hydrate_activity_row_with(
                    journal_root,
                    act_ref,
                    &facet,
                    row,
                    resolved_stream,
                    &mut cache.recordings,
                    #[cfg(test)]
                    &mut cache.stats,
                );
                let story = row
                    .get("story")
                    .and_then(|v| v["body"].as_str())
                    .unwrap_or_default();
                if let Some(parts) = row.get("participation").and_then(Value::as_array) {
                    let text = format!("{story} {}", activity.description).to_lowercase();
                    let kind = row
                        .get("activity")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_lowercase();
                    let stream = activity.stream.to_lowercase();
                    for part in parts {
                        let field = |k: &str| part[k].as_str().unwrap_or_default();
                        let raw = field("entity_id").trim();
                        if raw.is_empty() || hidden_ids.contains(raw) {
                            continue;
                        }
                        let id = resolve(raw, &mut cache.merge_cache);
                        if !seen_people.contains(&id)
                            || !entities_by_id
                                .get(&id)
                                .is_some_and(|p| p.entity_type.eq_ignore_ascii_case("person"))
                        {
                            continue;
                        }
                        // A person only a hidden activity names still has an entry, with
                        // nothing in it. One with no entry passes for a name from before
                        // these were kept, and is shared.
                        let sources = name_sources.entry(id).or_default();
                        if !activity.hidden
                            && corroborates_participation(
                                field("name").trim(),
                                &field("role").to_lowercase(),
                                &field("source").to_lowercase(),
                                &kind,
                                &stream,
                                &text,
                            )
                            && sources.last() != Some(act_ref)
                        {
                            sources.push(act_ref.clone());
                        }
                    }
                }
                if !activity.hidden
                    && !context.subjects.is_empty()
                    && let Some(labels) = row.get("active_entities").and_then(Value::as_array)
                    && !labels.is_empty()
                    && let Some(hidden) = cache
                        .hidden_names
                        .entry(facet.clone())
                        .or_insert_with(|| facet_hidden_keys(journal_root, &facet).ok())
                {
                    let fields = [
                        activity.title.as_str(),
                        activity.description.as_str(),
                        story,
                    ]
                    .map(normalize_resolution_query);
                    // The list of names has everyone who took part too, with no
                    // types, so one of theirs there isn't a place.
                    let took_part: BTreeSet<String> = row
                        .get("participation")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(|part| part["name"].as_str())
                        .map(normalize_resolution_query)
                        .collect();
                    for label in labels.iter().filter_map(Value::as_str) {
                        let key = normalize_resolution_query(label);
                        let Some(id) = context.subjects.get(&key).filter(|id| !id.is_empty())
                        else {
                            continue;
                        };
                        let Some(subject) = entities_by_id.get(id) else {
                            continue;
                        };
                        if subject.entity_type.eq_ignore_ascii_case("person")
                            || (took_part.contains(&key)
                                && solstone_core_entity::entity_type_is_place(Some(
                                    &subject.entity_type,
                                )))
                            || subject.name.is_empty()
                            || hidden.is_hidden_as_written(label, Some(&subject.entity_type))
                            || hidden
                                .is_hidden_as_written(&subject.name, Some(&subject.entity_type))
                            || !fields.iter().any(|text| mentions(text, &key))
                        {
                            continue;
                        }
                        about.entry(id.clone()).or_insert_with(|| subject.clone());
                        let sources = name_sources.entry(id.clone()).or_default();
                        if sources.last() != Some(act_ref) {
                            sources.push(act_ref.clone());
                        }
                    }
                }
                activities.push(activity);
            }
            None => {
                activities.push(HydratedActivity {
                    ref_item: act_ref.clone(),
                    facet,
                    stream: act_ref.stream.clone(),
                    activity: String::new(),
                    title: String::new(),
                    title_own: false,
                    description: String::new(),
                    started_at: String::new(),
                    ended_at: String::new(),
                    duration_min: 0,
                    seg_count: 0,
                    segments: Vec::new(),
                    segment_evidence: Vec::new(),
                    has_story: false,
                    hidden: false,
                    missing: true,
                });
            }
        }
    }

    let mut seen_media = BTreeSet::new();
    let mut media = Vec::new();
    for moment in &experience.moments {
        for mref in &moment.media_refs {
            if !seen_media.insert(mref.clone()) {
                continue;
            }
            if let Some(item) = hydrate_media_ref_cached(journal_root, mref, cache) {
                media.push(item);
            }
        }
    }

    // Collect full co-present live photo/screenshot pool across all attached activities
    // plus any live moment media_refs (for the Level 1 per-moment photo picker).
    let mut available_media = Vec::new();
    let mut seen_avail = BTreeSet::new();
    for act in &activities {
        for seg in &act.segment_evidence {
            if seg.photo_url.is_some() {
                let mref = format!("{}/{}/{}", seg.day, seg.source(), seg.segment);
                if seen_avail.insert(mref.clone())
                    && let Some(item) = hydrate_media_ref_cached(journal_root, &mref, cache)
                    && item.live
                {
                    available_media.push(item);
                }
            }
        }
    }
    for item in &media {
        if item.live && seen_avail.insert(item.media_ref.clone()) {
            available_media.push(item.clone());
        }
    }

    let nearby_candidates = include_nearby.map(|include_cross_facet| {
        nearby_candidate_activities(journal_root, &experience, include_cross_facet)
    });

    HydratedExperience {
        experience,
        hydrated: HydratedRefs {
            people,
            about: about.into_values().collect(),
            name_sources,
            activities,
            media,
        },
        available_media,
        nearby_candidates,
    }
}

/// Pure share-time projection over a hydrated Experience.
#[must_use]
pub fn project_experience_for_share(
    hydrated: &HydratedExperience,
    policy: ShareDetailPolicy,
) -> ShareProjectedExperience {
    let exp = &hydrated.experience;
    let people = hydrated
        .hydrated
        .people
        .iter()
        .map(|person| person.name.clone())
        .collect::<Vec<_>>();
    let live_media_refs: BTreeSet<&str> = hydrated
        .hydrated
        .media
        .iter()
        .filter(|item| item.live)
        .map(|item| item.media_ref.as_str())
        .collect();

    let (moments, media, activities) = match policy {
        ShareDetailPolicy::OverviewOnly => (None, None, None),
        ShareDetailPolicy::OverviewMomentsMedia => {
            let projected_moments = exp
                .moments
                .iter()
                .map(|m| project_moment(m, false, &live_media_refs))
                .collect();
            let live_media = hydrated
                .hydrated
                .media
                .iter()
                .filter(|item| item.live)
                .cloned()
                .collect();
            (Some(projected_moments), Some(live_media), None)
        }
        ShareDetailPolicy::FullHydratedDetail => {
            let projected_moments = exp
                .moments
                .iter()
                .map(|m| project_moment(m, true, &live_media_refs))
                .collect();
            let live_media = hydrated
                .hydrated
                .media
                .iter()
                .filter(|item| item.live)
                .cloned()
                .collect();
            let live_activities = hydrated
                .hydrated
                .activities
                .iter()
                .filter(|act| !act.missing && !act.hidden)
                .cloned()
                .collect();
            (
                Some(projected_moments),
                Some(live_media),
                Some(live_activities),
            )
        }
    };

    ShareProjectedExperience {
        policy: policy.policy_name().to_owned(),
        tier: policy.tier_token().to_owned(),
        id: exp.id.clone(),
        primary_facet: exp.primary_facet.clone(),
        anchor_day: exp.anchor_day.clone(),
        started_at: exp.started_at.clone(),
        ended_at: exp.ended_at.clone(),
        title: exp.title.clone(),
        summary: exp.summary.clone(),
        people,
        about: hydrated
            .hydrated
            .about
            .iter()
            .map(|p| p.name.clone())
            .collect(),
        locations: exp.locations.clone(),
        moments,
        media,
        activities,
    }
}

fn project_moment(
    moment: &ExperienceMoment,
    include_full_refs: bool,
    live_media_refs: &BTreeSet<&str>,
) -> ShareProjectedMoment {
    let media_refs = moment
        .media_refs
        .iter()
        .filter(|mref| live_media_refs.contains(mref.as_str()))
        .cloned()
        .collect();
    if include_full_refs {
        ShareProjectedMoment {
            id: moment.id.clone(),
            started_at: moment.started_at.clone(),
            ended_at: moment.ended_at.clone(),
            summary: moment.summary.clone(),
            media_refs,
            activity_refs: moment.activity_refs.clone(),
            segment_refs: moment.segment_refs.clone(),
        }
    } else {
        ShareProjectedMoment {
            id: moment.id.clone(),
            started_at: moment.started_at.clone(),
            ended_at: moment.ended_at.clone(),
            summary: moment.summary.clone(),
            media_refs,
            activity_refs: Vec::new(),
            segment_refs: Vec::new(),
        }
    }
}

/// Find nearby live activities on the Experience's days that are not yet included.
/// When `include_cross_facet` is true, also searches sibling unmuted facets for explicit cross-facet add.
pub fn nearby_candidate_activities(
    journal_root: &Path,
    experience: &ExperienceRecord,
    include_cross_facet: bool,
) -> Vec<NearbyCandidateActivity> {
    let mut days = BTreeSet::new();
    days.insert(experience.anchor_day.clone());
    for act in &experience.activities {
        days.insert(act.day.clone());
    }

    let existing_keys: BTreeSet<(String, String, String, String)> = experience
        .activities
        .iter()
        .map(|act| {
            (
                act.day.clone(),
                act.effective_facet(&experience.primary_facet).to_owned(),
                act.stream.clone(),
                act.id.clone(),
            )
        })
        .collect();

    let target_facets: Vec<String> = if include_cross_facet {
        list_declared_facet_names(journal_root)
            .unwrap_or_else(|_| vec![experience.primary_facet.clone()])
            .into_iter()
            .filter(|slug| {
                slug == &experience.primary_facet
                    || read_facet_declaration(journal_root, slug)
                        .ok()
                        .flatten()
                        .and_then(|decl| decl.muted)
                        != Some(true)
            })
            .collect()
    } else {
        vec![experience.primary_facet.clone()]
    };

    let mut out = Vec::new();
    let mut recordings = Default::default();
    let mut defaults = std::collections::BTreeMap::new();
    for facet in target_facets {
        let is_cross = facet != experience.primary_facet;
        for day in &days {
            let mut rows = load_activity_records_readable(journal_root, &facet, day, false)
                .unwrap_or_default();
            leave_out_removed(journal_root, day, &mut rows);
            rows.iter_mut()
                .for_each(reaction_display::project_as_written);
            for row in rows {
                let act_type = row.get("activity").and_then(Value::as_str).unwrap_or("");
                let source = row.get("source").and_then(Value::as_str).unwrap_or("");
                if matches!(act_type, "idle" | "gaming")
                    || matches!(source, "body" | "anticipated")
                    || solstone_core_format::content::is_strava_reading(&row)
                {
                    continue;
                }
                let id = row
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                if id.is_empty() {
                    continue;
                }
                let stream = defaults
                    .entry(day)
                    .or_insert_with(|| GoneSegments::new(journal_root, day))
                    .effective_activity_stream(&row)
                    .unwrap_or("")
                    .to_owned();
                // One that is in it without a stream named is in it all the same.
                let is_in = |named: &str| {
                    let key = (day.clone(), facet.clone(), named.to_owned(), id.clone());
                    existing_keys.contains(&key)
                };
                if is_in(&stream) || is_in("") {
                    continue;
                }
                let ref_item = ActivityRef {
                    day: day.clone(),
                    stream: stream.clone(),
                    id,
                    facet: is_cross.then(|| facet.clone()),
                };
                #[cfg(test)]
                let mut ignored_stats = HydrationStats::default();
                let hydrated = hydrate_activity_row_with(
                    journal_root,
                    &ref_item,
                    &facet,
                    &row,
                    stream,
                    &mut recordings,
                    #[cfg(test)]
                    &mut ignored_stats,
                );
                out.push(NearbyCandidateActivity {
                    ref_item,
                    facet: facet.clone(),
                    activity: hydrated.activity,
                    title: hydrated.title,
                    description: hydrated.description,
                    started_at: hydrated.started_at,
                    ended_at: hydrated.ended_at,
                    duration_min: hydrated.duration_min,
                    seg_count: hydrated.seg_count,
                    is_cross_facet: is_cross,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        a.started_at
            .cmp(&b.started_at)
            .then(a.is_cross_facet.cmp(&b.is_cross_facet))
            .then(a.ref_item.id.cmp(&b.ref_item.id))
    });
    out
}

fn transcript_segment_url(day: &str, stream: &str, segment: &str) -> String {
    if stream.is_empty() {
        format!("/app/memories/{day}#{segment}")
    } else {
        format!("/app/memories/{day}?stream={stream}#{segment}")
    }
}

#[cfg(test)]
fn find_segment_image_url(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Option<String> {
    let dir = live_segment_dir(journal_root, day, stream, segment)?;
    find_segment_image_url_in_dir(&dir, day, stream, segment)
}

fn find_segment_image_url_in_dir(
    dir: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Option<String> {
    if solstone_core_segment::photo_observation::private_library_photo_segment(dir) {
        return None;
    }
    find_segment_image_url_in_public_dir(dir, day, stream, segment)
}

fn find_segment_image_url_in_public_dir(
    dir: &Path,
    day: &str,
    stream: &str,
    segment: &str,
) -> Option<String> {
    const CANDIDATES: &[&str] = &[
        "original.jpg",
        "original.jpeg",
        "original.png",
        "original.webp",
        "original.heic",
        "original.screenshot.png",
        "original.screenshot.jpg",
        "image.jpg",
        "image.png",
    ];
    for name in CANDIDATES {
        if dir.join(name).is_file() {
            return if stream.is_empty() {
                Some(format!(
                    "/app/transcripts/api/serve_file/{day}/{segment}/{name}"
                ))
            } else {
                Some(format!(
                    "/app/transcripts/api/serve_file/{day}/{stream}/{segment}/{name}"
                ))
            };
        }
    }
    if stream.contains("image")
        || stream.contains("photo")
        || stream.contains("screenshot")
        || dir.join("image_transcript.md").is_file()
        || dir.join("screenshot_transcript.md").is_file()
    {
        return Some(transcript_segment_url(day, stream, segment));
    }
    None
}

/// A live segment's own one-line summary, from its Sense output. A segment
/// that is gone, or whose output is missing or unreadable, has none.
#[must_use]
pub fn segment_summary_in_dir(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("talents").join("sense.json")).ok()?;
    let json: Value = serde_json::from_str(&text).ok()?;
    let summary = json.get("activity_summary")?.as_str()?.trim();
    let shown = || reaction_display::as_written(summary).unwrap_or_else(|| summary.to_owned());
    (!summary.is_empty()).then(shown)
}

fn hydrate_activity_row_with(
    journal_root: &Path,
    act_ref: &ActivityRef,
    facet: &str,
    row: &Map<String, Value>,
    stream: String,
    recordings: &mut solstone_core_segment::activity::ActivityRecordings,
    #[cfg(test)] stats: &mut HydrationStats,
) -> HydratedActivity {
    let (started_at, ended_at, duration_min) = match activity_row_bounds_secs(row) {
        Some((s, e)) => (
            format!("{}T{}:00", format_iso_day(&act_ref.day), format_hm(s)),
            format!(
                "{}T{}:00",
                format_iso_day(&if e >= 86_400 {
                    crate::store::experiences::next_day_key(&act_ref.day)
                        .unwrap_or_else(|| act_ref.day.clone())
                } else {
                    act_ref.day.clone()
                }),
                format_hm(e)
            ),
            e.saturating_sub(s) / 60,
        ),
        None => (String::new(), String::new(), 0),
    };
    let story_body = row
        .get("story")
        .and_then(Value::as_object)
        .and_then(|s| s.get("body"))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let title = row
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .or_else(|| {
            row.get("description")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
        })
        .unwrap_or("")
        .to_owned();
    let description = row
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();
    let segments: Vec<String> = row
        .get("segments")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let seg_count = segments.len();
    let segment_evidence: Vec<HydratedSegmentEvidence> = segments
        .iter()
        .map(|seg| {
            #[cfg(test)]
            {
                stats.live_segment_dir_calls += 1;
            }
            // `stream` stays empty when the activity names none: who took part,
            // and what is deleted, follow it.
            let found_in = if stream.is_empty() {
                recordings.unnamed_live_streams(journal_root, &act_ref.day, row, seg)
            } else {
                Vec::new()
            };
            let source = one_device(&found_in, &stream);
            let live_dir = if source.is_empty() {
                None
            } else {
                live_segment_dir(journal_root, &act_ref.day, source, seg)
            };
            let photo_url = live_dir
                .as_deref()
                .and_then(|dir| find_segment_image_url_in_dir(dir, &act_ref.day, source, seg));
            let summary = live_dir.as_deref().and_then(segment_summary_in_dir);
            HydratedSegmentEvidence {
                day: act_ref.day.clone(),
                stream: stream.clone(),
                segment: seg.clone(),
                transcript_url: transcript_segment_url(&act_ref.day, source, seg),
                photo_url,
                summary,
                found_in,
            }
        })
        .collect();
    HydratedActivity {
        ref_item: act_ref.clone(),
        facet: facet.to_owned(),
        stream,
        activity: row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        title,
        title_own: activity_field_own(row, "title"),
        description,
        started_at,
        ended_at,
        duration_min,
        seg_count,
        segments,
        segment_evidence,
        has_story: !story_body.is_empty(),
        hidden: row.get("hidden").and_then(Value::as_bool).unwrap_or(false),
        missing: false,
    }
}

#[cfg(test)]
fn hydrate_media_ref(journal_root: &Path, media_ref: &str) -> Option<HydratedMedia> {
    let mut cache = HydrationBatchCache::default();
    hydrate_media_ref_cached(journal_root, media_ref, &mut cache)
}

fn hydrate_media_ref_cached(
    journal_root: &Path,
    media_ref: &str,
    cache: &mut HydrationBatchCache<'_>,
) -> Option<HydratedMedia> {
    if let Some(cached) = cache.media_cache.get(media_ref) {
        return cached.clone();
    }
    let computed = hydrate_media_ref_uncached(
        journal_root,
        media_ref,
        #[cfg(test)]
        &mut cache.stats,
    );
    cache
        .media_cache
        .insert(media_ref.to_owned(), computed.clone());
    computed
}

fn hydrate_media_ref_uncached(
    journal_root: &Path,
    media_ref: &str,
    #[cfg(test)] stats: &mut HydrationStats,
) -> Option<HydratedMedia> {
    let mut parts = media_ref.splitn(3, '/');
    let day = parts.next()?.to_owned();
    let stream = parts.next()?.to_owned();
    let segment = parts.next()?.to_owned();
    if day.len() != 8 || stream.is_empty() || segment.is_empty() {
        return None;
    }
    #[cfg(test)]
    {
        stats.media_disk_lookups += 1;
        stats.live_segment_dir_calls += 1;
    }
    let live_dir = live_segment_dir(journal_root, &day, &stream, &segment).filter(|dir| {
        !solstone_core_segment::photo_observation::private_library_photo_segment(dir)
    });
    let live = live_dir.is_some();
    let image_url = live_dir
        .as_deref()
        .and_then(|dir| find_segment_image_url_in_public_dir(dir, &day, &stream, &segment));
    let transcript_url = Some(transcript_segment_url(&day, &stream, &segment));
    let (kind, caption) = if let Some(dir) = live_dir {
        let is_screenshot = stream.contains("screenshot")
            || dir.join("screenshot_transcript.md").is_file()
            || dir.join("original.screenshot.png").is_file()
            || dir.join("original.screenshot.jpg").is_file();
        let kind = if is_screenshot {
            "screenshot".to_owned()
        } else {
            "photo".to_owned()
        };
        let transcript_file = if is_screenshot && dir.join("screenshot_transcript.md").is_file() {
            dir.join("screenshot_transcript.md")
        } else {
            dir.join("image_transcript.md")
        };
        let caption = std::fs::read_to_string(&transcript_file)
            .ok()
            .map(|text| {
                let unavailable = imported_image_description_is_unavailable(
                    journal_root,
                    &transcript_file,
                    &text,
                );
                extract_compact_image_caption(&text, unavailable)
            })
            .unwrap_or_default();
        (kind, caption)
    } else {
        let kind = if stream.contains("screenshot") {
            "screenshot".to_owned()
        } else {
            "photo".to_owned()
        };
        (kind, String::new())
    };
    Some(HydratedMedia {
        media_ref: media_ref.to_owned(),
        day,
        stream,
        segment,
        kind,
        caption,
        live,
        image_url,
        transcript_url,
    })
}

/// Extract clean image caption lines from an `image_transcript.md` or `screenshot_transcript.md`.
///
/// The quoted block holds the description and any words read off the image, each
/// under its own label. A description that couldn't be made says why in its
/// place, over as many lines as the reason has, and that describes nothing.
/// `unavailable` is what the transcript's receipt says about that, when it has one.
#[must_use]
pub fn extract_compact_image_caption(text: &str, unavailable: Option<bool>) -> String {
    let mut described = false;
    let mut quoted = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('>') {
            described = true;
            let cleaned = trimmed.trim_start_matches('>').trim();
            if !cleaned.is_empty()
                && !cleaned.starts_with("[image description")
                && !cleaned.starts_with("[visible text")
            {
                quoted.push(cleaned);
            }
        }
    }
    let joined = if described {
        quoted.join(" ")
    } else {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("---") && !line.starts_with('#'))
            .take(3)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let plain = solstone_core_format::markdown::plain_text_from_literal(&joined);
    let plain = plain.trim();
    if unavailable.unwrap_or_else(|| {
        described
            && (plain == "unavailable"
                || plain.starts_with("unavailable —")
                || plain.starts_with("unavailable -"))
    }) {
        return String::new();
    }
    plain
        .chars()
        .take(260)
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{append_activity_record, create_facet};
    use serde_json::json;

    fn experience_over(activity_id: &str) -> ExperienceRecord {
        serde_json::from_value(json!({
            "id": "exp_20260304_summary",
            "primary_facet": "personal",
            "anchor_day": "20260304",
            "started_at": "2026-03-04T18:00:00",
            "ended_at": "2026-03-04T18:30:00",
            "activities": [{"day": "20260304", "stream": "watch", "id": activity_id}],
        }))
        .expect("experience record")
    }

    fn write_segment(root: &Path, segment: &str, sense: Option<&str>) {
        let talents = root
            .join("chronicle")
            .join("20260304")
            .join("watch")
            .join(segment)
            .join("talents");
        std::fs::create_dir_all(&talents).expect("segment dir");
        if let Some(sense) = sense {
            std::fs::write(talents.join("sense.json"), sense).expect("sense output");
        }
    }

    #[test]
    fn unnamed_activity_evidence() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .unwrap();
        let row = json!({"id":"social_180000_600","activity":"social","segments":["180000_300","180500_300"]});
        let _ = append_activity_record(
            root,
            "personal",
            "20260304",
            row.as_object().unwrap().clone(),
        )
        .unwrap();
        write_segment(root, "180000_300", Some(r#"{"activity_summary":"Dinner"}"#));
        let day = root.join("chronicle/20260304");
        std::fs::write(day.join("watch/180000_300/original.jpg"), b"image").unwrap();
        let hydrate = || {
            let mut exp = experience_over("social_180000_600");
            exp.activities[0].stream.clear();
            hydrate_experience(root, exp, None)
        };
        let h = hydrate();
        let a = &h.hydrated.activities[0];
        assert!(a.stream.is_empty());
        assert_eq!(a.segment_evidence.len(), 2);
        let ev = &a.segment_evidence[0];
        assert!(ev.stream.is_empty());
        assert_eq!(ev.summary.as_deref(), Some("Dinner"));
        assert!(ev.transcript_url.contains("watch"));
        assert_eq!(
            ev.photo_url.as_deref(),
            Some("/app/transcripts/api/serve_file/20260304/watch/180000_300/original.jpg")
        );
        assert_eq!(h.available_media[0].media_ref, "20260304/watch/180000_300");
        std::fs::write(day.join("watch/180000_300/tombstone.json"), "{}").unwrap();
        let deleted = hydrate();
        assert!(deleted.available_media.is_empty());
        assert!(
            deleted.hydrated.activities[0]
                .segment_evidence
                .iter()
                .all(|s| s.summary.is_none() && s.photo_url.is_none())
        );
        std::fs::remove_file(day.join("watch/180000_300/tombstone.json")).unwrap();
        let other = day.join("desk/180000_300");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("audio.jsonl"), b"{}").unwrap();
        let h = hydrate();
        let ev = &h.hydrated.activities[0].segment_evidence[0];
        assert!(ev.summary.is_none() && ev.photo_url.is_none());
        assert!(h.available_media.is_empty());
    }

    #[test]
    fn a_segment_carries_its_own_summary_only_when_it_has_one() {
        let dir = tempfile::TempDir::new().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        let mut row = Map::new();
        row.insert("id".to_owned(), json!("social_180000_600"));
        row.insert("stream".to_owned(), json!("watch"));
        row.insert("activity".to_owned(), json!("social"));
        row.insert("description".to_owned(), json!("Dinner"));
        row.insert(
            "segments".to_owned(),
            json!([
                "180000_300",
                "180500_300",
                "181000_300",
                "181500_300",
                "182000_300"
            ]),
        );
        let _ = append_activity_record(root, "personal", "20260304", row).expect("activity");
        write_segment(
            root,
            "180000_300",
            Some(r#"{"activity_summary": "  You and Maya ordered dinner.  "}"#),
        );
        write_segment(root, "180500_300", None);
        write_segment(root, "181000_300", Some("not json"));
        write_segment(root, "181500_300", Some(r#"{"activity_summary": "   "}"#));

        let hydrated = hydrate_experience(root, experience_over("social_180000_600"), None);
        let summaries: Vec<Option<&str>> = hydrated.hydrated.activities[0]
            .segment_evidence
            .iter()
            .map(|evidence| evidence.summary.as_deref())
            .collect();
        assert_eq!(
            summaries,
            vec![Some("You and Maya ordered dinner."), None, None, None, None]
        );

        let wire = serde_json::to_value(&hydrated.hydrated.activities[0].segment_evidence)
            .expect("evidence serializes");
        assert_eq!(wire[0]["summary"], "You and Maya ordered dinner.");
        assert!(wire[1].get("summary").is_none());
    }

    /// An activity's names say nothing about what each one is. A friend called
    /// Austin who was there doesn't make the experience about the city.
    #[test]
    fn someone_who_took_part_doesnt_make_it_about_a_place_of_their_name() {
        for (participation, expected) in [
            (json!([]), vec!["Austin", "Rome"]),
            (
                json!([{"name": "Austin", "role": "attendee", "source": "voice"}]),
                vec!["Rome"],
            ),
        ] {
            let dir = tempfile::tempdir().expect("journal");
            let root = dir.path();
            create_facet(
                root, "personal", "Personal", "Personal", "#6366f1", "p", None,
            )
            .expect("facet");
            for (id, name) in [("austin__place", "Austin"), ("rome__place", "Rome")] {
                let folder = root.join("entities").join(id);
                std::fs::create_dir_all(&folder).expect("entity folder");
                std::fs::write(
                    folder.join("entity.json"),
                    json!({"id": id, "name": name, "type": "Place"}).to_string(),
                )
                .expect("entity");
            }
            let row = json!({
                "id": "social_180000_600",
                "stream": "watch",
                "activity": "social",
                "description": "Dinner with Austin, planning Rome",
                "segments": ["180000_300"],
                "active_entities": ["Austin", "Rome"],
                "participation": participation,
            });
            let row = row.as_object().expect("row").clone();
            let _ = append_activity_record(root, "personal", "20260304", row).expect("activity");
            let hydrated = hydrate_experience(root, experience_over("social_180000_600"), None);
            let mut about: Vec<_> = hydrated
                .hydrated
                .about
                .iter()
                .map(|subject| subject.name.as_str())
                .collect();
            about.sort_unstable();
            assert_eq!(about, expected);
            assert!(hydrated.hydrated.people.is_empty());
        }
    }

    #[test]
    fn compact_image_caption_shows_the_description_as_written() {
        let transcript = "# Three boats in the reeds\n\n**Type:** Image\n\n---\n\n> [image description — model-derived]\n> Three willow\\-bark boats\\, children\\'s hands at the frame\\'s edge\\. No faces\\. Tom &amp; Ann \\(left\\)\\!\n";
        assert_eq!(
            extract_compact_image_caption(transcript, None),
            "Three willow-bark boats, children's hands at the frame's edge. No faces. Tom & Ann (left)!"
        );
    }

    #[test]
    fn compact_image_caption_leaves_out_labels_and_the_reason_there_is_none() {
        let caption = |block: &str, unavailable| {
            extract_compact_image_caption(
                &format!(
                    "# A photo\n\n**Type:** Image\n\n---\n\n> [image description — model-derived]\n{block}"
                ),
                unavailable,
            )
        };
        assert_eq!(
            caption(
                "> A shop door\\.\n>\n> [visible text — model-derived]\n> Closed on Mondays\n",
                None
            ),
            "A shop door. Closed on Mondays"
        );
        let long = "> unavailable — provider error\n> \\{\n> \"code\"\\: 429\n>\n> \\}\n";
        for block in ["> unavailable — No active provider configured\n", long] {
            assert_eq!(caption(block, None), "");
            assert_eq!(caption(block, Some(true)), "");
        }
        assert_eq!(
            caption("> unavailable — printed on a sign\n", Some(false)),
            "unavailable — printed on a sign"
        );
    }

    #[test]
    fn a_photos_caption_follows_its_transcripts_receipt() {
        use solstone_core_format::stored_markdown::{Document, imported::Copy};

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let write = |segment: &str, finish: &dyn Fn(&mut Document)| {
            let dir = root.join("chronicle/20261201/import.image").join(segment);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("original.jpg"), b"fake-jpeg").unwrap();
            let mut doc = Document::plain("# Photo\n\n".into());
            doc.push_imported(Copy::ImageDescriptionHeader);
            doc.push_str("\n");
            finish(&mut doc);
            let path = dir.join("image_transcript.md");
            std::fs::write(&path, doc.as_bytes()).unwrap();
            doc.save_display_receipt_private(&path).unwrap();
        };
        write("090000_300", &|doc| {
            doc.push_str("> unavailable — printed on a sign\n");
        });
        write("091000_300", &|doc| {
            doc.push_imported(Copy::ImageDescriptionUnavailable {
                reason: "provider error".into(),
            });
            doc.push_str("\n> code 429\n");
        });
        let caption = |segment: &str| {
            hydrate_media_ref(root, &format!("20261201/import.image/{segment}"))
                .unwrap()
                .caption
        };
        assert_eq!(caption("090000_300"), "unavailable — printed on a sign");
        assert_eq!(caption("091000_300"), "");
    }

    #[test]
    fn private_library_photo_is_withheld_while_kept_and_legacy_resolve() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let make_photo = |seg: &str, marker: Option<(&str, &[u8])>| {
            let dir = root.join("chronicle/20261201/photos").join(seg);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("original.jpg"), b"fake-jpeg").unwrap();
            std::fs::write(
                dir.join("image_transcript.md"),
                "# Sunset\n\n> [image description]\n> Warm orange sky over hills.\n",
            )
            .unwrap();
            if let Some((name, bytes)) = marker {
                std::fs::write(dir.join(name), bytes).unwrap();
            }
        };

        make_photo(
            "100000_0",
            Some((
                solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                br#"{"status":"pending"}"#,
            )),
        );
        make_photo(
            "100100_0",
            Some((
                solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                br#"{"status":"left_out","reason":"noise"}"#,
            )),
        );
        make_photo(
            "100200_0",
            Some((solstone_core_format::content::LIBRARY_PHOTO_INPUT, b"{}")),
        );
        make_photo(
            "100300_0",
            Some((solstone_core_format::content::LIBRARY_PHOTO_READ, b"{}")),
        );
        make_photo(
            "100400_0",
            Some((
                solstone_core_format::content::LIBRARY_PHOTO_RESULT,
                br#"{"status":"kept"}"#,
            )),
        );
        make_photo("100500_0", None);

        for private_seg in ["100000_0", "100100_0", "100200_0", "100300_0"] {
            assert_eq!(
                find_segment_image_url(root, "20261201", "photos", private_seg),
                None,
                "private seg {private_seg} must return None image URL"
            );
            let hydrated =
                hydrate_media_ref(root, &format!("20261201/photos/{private_seg}")).unwrap();
            assert!(!hydrated.live, "private seg {private_seg} must not be live");
            assert_eq!(hydrated.image_url, None);
            assert!(hydrated.caption.is_empty());
        }

        for public_seg in ["100400_0", "100500_0"] {
            assert_eq!(
                find_segment_image_url(root, "20261201", "photos", public_seg).as_deref(),
                Some(
                    format!(
                        "/app/transcripts/api/serve_file/20261201/photos/{public_seg}/original.jpg"
                    )
                    .as_str()
                )
            );
            let hydrated =
                hydrate_media_ref(root, &format!("20261201/photos/{public_seg}")).unwrap();
            assert!(hydrated.live);
            assert!(hydrated.image_url.is_some());
            assert!(!hydrated.caption.is_empty());
        }
    }

    #[test]
    fn a_line_that_is_not_text_costs_only_itself() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        let activities = root.join("facets/personal/activities");
        std::fs::create_dir_all(&activities).expect("activities dir");
        let line = |id: &str, hidden: bool| {
            let row = json!({
                "id": id, "stream": "watch", "activity": "walk", "title": id,
                "segments": ["180000_300"], "hidden": hidden,
            });
            format!("{row}\n").into_bytes()
        };
        let day = [
            line("before", false),
            b"\xff\xfe not text\n".to_vec(),
            line("walk", false),
            line("hidden", true),
            line("after", false),
        ];
        std::fs::write(activities.join("20260304.jsonl"), day.concat()).expect("day");

        let hydrated = hydrate_experience(root, experience_over("walk"), Some(false));
        let found = &hydrated.hydrated.activities[0];
        assert!(!found.missing);
        assert_eq!(found.title, "walk");
        let nearby = hydrated.nearby_candidates.expect("nearby");
        let mut nearby: Vec<_> = nearby.iter().map(|near| near.title.as_str()).collect();
        nearby.sort_unstable();
        assert_eq!(nearby, ["after", "before"]);
    }

    /// While the journal named accounts by code it wrote that in the activity, in its
    /// story and on the recording, in the owner's language of the time.
    #[test]
    fn a_reaction_shows_no_account_code_and_stays_in_the_language_it_is_in() {
        for (locale, written) in [
            ("en-US", "ada.example liked a post by did:plc:abc234."),
            (
                "fr",
                "\u{2068}ada.example\u{2069} a aimé une publication de \u{2068}did:plc:abc234\u{2069}.",
            ),
        ] {
            let dir = tempfile::tempdir().expect("journal");
            let root = dir.path();
            create_facet(
                root, "personal", "Personal", "Personal", "#6366f1", "p", None,
            )
            .expect("facet");
            let stream = format!("import.bluesky.{}", "a".repeat(64));
            for (id, segment, edits) in [
                ("like", "180000_300", json!([])),
                (
                    "titled",
                    "190000_300",
                    json!([{"actor": "owner:web", "fields": ["title"]}]),
                ),
                ("nearby", "200000_300", json!([])),
            ] {
                let row = json!({
                    "id": id, "stream": stream, "activity": "social", "title": written,
                    "description": written, "segments": [segment], "edits": edits,
                });
                let row = row.as_object().expect("row").clone();
                let _ = append_activity_record(root, "personal", "20260304", row).expect("row");
                let day = root.join("chronicle").join("20260304");
                let talents = day.join(&stream).join(segment).join("talents");
                std::fs::create_dir_all(&talents).expect("recording");
                let sense = json!({"activity_summary": written}).to_string();
                std::fs::write(talents.join("sense.json"), sense).expect("sense");
            }
            let mut experience = experience_over("like");
            experience.activities[0].stream.clone_from(&stream);
            let titled = ActivityRef {
                id: "titled".to_owned(),
                ..experience.activities[0].clone()
            };
            experience.activities.push(titled);

            let hydrated = hydrate_experience(root, experience, Some(false));

            let shown = reaction_display::sentence(locale, "like", None).expect("a sentence");
            let [like, titled] = hydrated.hydrated.activities.as_slice() else {
                panic!("both activities");
            };
            assert_eq!([&like.title, &like.description], [&shown, &shown]);
            assert_eq!(
                [&titled.title, &titled.description],
                [written, shown.as_str()]
            );
            assert_eq!(like.segment_evidence[0].summary.as_deref(), Some(&*shown));
            let nearby = hydrated.nearby_candidates.expect("nearby activities");
            assert_eq!([&nearby[0].title, &nearby[0].description], [&shown, &shown]);
        }
    }

    /// A person known only from an activity the owner hid is still kept with nothing
    /// behind them. With no entry they'd pass for a name from before these were kept,
    /// which is shared.
    #[test]
    fn a_hidden_activity_is_no_reason_to_name_anyone() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        for (id, name) in [("ada", "Ada"), ("sam", "Sam")] {
            let folder = root.join("entities").join(id);
            std::fs::create_dir_all(&folder).expect("entity folder");
            let entity = json!({"id": id, "name": name, "type": "Person"}).to_string();
            std::fs::write(folder.join("entity.json"), entity).expect("entity");
        }
        let there = |id: &str, name: &str| json!({"entity_id": id, "name": name, "role": "attendee", "source": "audio"});
        for (id, segment, hidden, participation) in [
            (
                "out",
                "180000_300",
                true,
                json!([there("ada", "Ada"), there("sam", "Sam")]),
            ),
            ("supper", "190000_300", false, json!([there("ada", "Ada")])),
        ] {
            let row = json!({
                "id": id, "stream": "watch", "activity": "social", "title": id,
                "segments": [segment], "hidden": hidden, "participation": participation,
            });
            let row = row.as_object().expect("row").clone();
            let _ = append_activity_record(root, "personal", "20260304", row).expect("row");
        }
        let mut experience = experience_over("out");
        experience.entity_refs = vec!["ada".to_owned(), "sam".to_owned()];
        let supper = ActivityRef {
            id: "supper".to_owned(),
            ..experience.activities[0].clone()
        };
        experience.activities.push(supper.clone());

        let sources = hydrate_experience(root, experience, None)
            .hydrated
            .name_sources;

        let expected = [("ada".to_owned(), vec![supper]), ("sam".to_owned(), vec![])];
        assert_eq!(sources, BTreeMap::from(expected));
    }

    #[test]
    fn an_experience_is_about_a_project_whose_name_is_its_id() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        for entity in [
            json!({"id": "obsidian", "name": "obsidian", "type": "Project"}),
            json!({"id": "tern", "aka": ["tern"], "type": "Project"}),
        ] {
            let folder = root
                .join("entities")
                .join(entity["id"].as_str().expect("id"));
            std::fs::create_dir_all(&folder).expect("entity folder");
            std::fs::write(folder.join("entity.json"), entity.to_string()).expect("entity");
        }
        let row = json!({
            "id": "notes", "stream": "watch", "activity": "work", "segments": ["180000_300"],
            "description": "Set up obsidian and tern", "active_entities": ["obsidian", "tern"],
        });
        let row = row.as_object().expect("row").clone();
        let _ = append_activity_record(root, "personal", "20260304", row).expect("row");

        let about = hydrate_experience(root, experience_over("notes"), None)
            .hydrated
            .about;

        let about: Vec<_> = about.iter().map(|subject| subject.name.as_str()).collect();
        assert_eq!(about, ["obsidian"]);
    }

    #[test]
    fn an_activity_that_is_in_it_is_not_offered_again_whichever_way_its_stream_is_written() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        let activities = root.join("facets/personal/activities");
        std::fs::create_dir_all(&activities).expect("activities dir");
        // Two from the default stream, which a row leaves out.
        for segment in ["180000_300", "190000_300"] {
            std::fs::create_dir_all(root.join("chronicle/20260304").join(segment))
                .expect("segment");
        }
        let line = |id: &str, segment: &str| {
            let row = json!({"id": id, "activity": "walk", "title": id, "segments": [segment]});
            format!("{row}\n")
        };
        let removed = root.join("chronicle/20260304/183000_300");
        std::fs::create_dir_all(&removed).unwrap();
        std::fs::write(removed.join("tombstone.json"), "{}").unwrap();
        let day =
            line("walk", "180000_300") + &line("gone", "183000_300") + &line("other", "190000_300");
        std::fs::write(activities.join("20260304.jsonl"), day).expect("day");

        for (stream, offered) in [
            ("", vec!["other"]),
            ("_default", vec!["other"]),
            ("watch", vec!["walk", "other"]),
        ] {
            let mut experience = experience_over("walk");
            experience.activities[0].stream = stream.to_owned();
            let nearby = nearby_candidate_activities(root, &experience, false);
            let nearby: Vec<_> = nearby.iter().map(|near| near.title.as_str()).collect();
            assert_eq!(nearby, offered, "{stream:?}");
        }
    }

    /// A day with two walks and an activity an earlier version wrote about a
    /// Strava workout, which no workout's listing has taken in.
    fn day_with_an_earlier_strava_activity(root: &Path) {
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");
        let activities = root.join("facets/personal/activities");
        std::fs::create_dir_all(&activities).expect("activities dir");
        let line = |id: &str, stream: &str| {
            let row = json!({
                "id": id, "stream": stream, "activity": "walk", "title": id,
                "segments": ["180000_300"],
            });
            format!("{row}\n")
        };
        let day = line("walk", "watch") + &line("run", "import.strava") + &line("stroll", "watch");
        std::fs::write(activities.join("20260304.jsonl"), day).expect("day");
    }

    #[test]
    fn an_earlier_strava_activity_is_not_offered_to_an_experience() {
        let dir = tempfile::tempdir().expect("journal");
        day_with_an_earlier_strava_activity(dir.path());
        let nearby = nearby_candidate_activities(dir.path(), &experience_over("walk"), false);
        let nearby: Vec<_> = nearby.iter().map(|near| near.title.as_str()).collect();
        assert_eq!(nearby, ["stroll"]);
    }

    #[test]
    fn an_experience_that_holds_an_earlier_strava_activity_keeps_it() {
        let dir = tempfile::tempdir().expect("journal");
        day_with_an_earlier_strava_activity(dir.path());
        let mut holding = experience_over("run");
        holding.activities[0].stream = "import.strava".to_owned();
        let held = hydrate_experience(dir.path(), holding, None);
        assert_eq!(held.hydrated.activities.len(), 1);
        let found = &held.hydrated.activities[0];
        assert!(!found.missing);
        assert_eq!(found.title, "run");
    }

    #[test]
    fn batch_hydration_shares_caches_deduplicates_segment_and_stream_lookups_and_matches_single() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .expect("facet");

        // Write day activities JSONL directly so two rows share `id = "shared_act"` with distinct
        // streams: one named `"watch"` and one streamless (resolved to `"_default"` via segment
        // dir on disk), plus an unrelated non-matching row and a private library photo activity.
        let activities_dir = root.join("facets/personal/activities");
        std::fs::create_dir_all(&activities_dir).expect("activities dir");
        let jsonl = concat!(
            r#"{"id":"unrelated_row","activity":"work","description":"Unrelated","segments":["090000_300"]}"#,
            "\n",
            r#"{"id":"shared_act","activity":"walk","description":"Streamless default walk","segments":["100000_300"]}"#,
            "\n",
            r#"{"id":"shared_act","stream":"watch","activity":"walk","description":"Watch walk","segments":["110000_300"]}"#,
            "\n",
            r#"{"id":"photo_act","stream":"photos","activity":"moment","description":"Photo moment","segments":["120000_0","120500_0"]}"#,
            "\n",
        );
        std::fs::write(activities_dir.join("20260304.jsonl"), jsonl).expect("write day jsonl");

        // Streamless `_default` (direct layout) segment + `"watch"` segment + public photo + private library photo.
        let default_seg = root.join("chronicle/20260304/100000_300/talents");
        std::fs::create_dir_all(&default_seg).expect("default seg");
        std::fs::write(
            default_seg.join("sense.json"),
            r#"{"activity_summary":"Morning walk default"}"#,
        )
        .expect("default sense");

        let watch_seg = root.join("chronicle/20260304/watch/110000_300/talents");
        std::fs::create_dir_all(&watch_seg).expect("watch seg");
        std::fs::write(
            watch_seg.join("sense.json"),
            r#"{"activity_summary":"Watch walk summary"}"#,
        )
        .expect("watch sense");

        let pub_photo = root.join("chronicle/20260304/photos/120000_0");
        std::fs::create_dir_all(pub_photo.join("talents")).expect("pub photo");
        std::fs::write(pub_photo.join("original.jpg"), b"jpg").expect("pub jpg");
        std::fs::write(
            pub_photo.join("image_transcript.md"),
            "# Photo\n\n> Public photo caption.\n",
        )
        .expect("pub transcript");
        std::fs::write(
            pub_photo.join("talents/sense.json"),
            r#"{"activity_summary":"Public photo summary"}"#,
        )
        .expect("pub sense");

        let priv_photo = root.join("chronicle/20260304/photos/120500_0");
        std::fs::create_dir_all(priv_photo.join("talents")).expect("priv photo");
        std::fs::write(priv_photo.join("original.jpg"), b"jpg").expect("priv jpg");
        std::fs::write(
            priv_photo.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"pending"}"#,
        )
        .expect("priv marker");
        std::fs::write(
            priv_photo.join("talents/sense.json"),
            r#"{"activity_summary":"Private photo sense summary preserved"}"#,
        )
        .expect("priv sense");

        // Retired entity ref merged into live entity `e_live` so `identity_map` resolves it.
        let live_ent = root.join("entities/e_live");
        std::fs::create_dir_all(&live_ent).expect("live entity dir");
        std::fs::write(
            live_ent.join("entity.json"),
            r#"{"id":"e_live","name":"Maya","type":"Person"}"#,
        )
        .expect("live entity json");
        std::fs::write(
            root.join("entities/retired.json"),
            r#"{"ids":{"e_old":{"state":"merged","dir":"e_old","successor":"e_live"}}}"#,
        )
        .expect("retired json");

        let make_exp = |id: &str, acts: Value, moments: Value| -> ExperienceRecord {
            serde_json::from_value(json!({
                "id": id,
                "primary_facet": "personal",
                "anchor_day": "20260304",
                "started_at": "2026-03-04T10:00:00",
                "ended_at": "2026-03-04T12:30:00",
                "entity_refs": ["e_old"],
                "activities": acts,
                "moments": moments,
            }))
            .expect("experience")
        };

        let exp1 = make_exp(
            "exp_1",
            json!([
                {"day": "20260304", "stream": "watch", "id": "shared_act"},
                {"day": "20260304", "stream": "photos", "id": "photo_act"},
            ]),
            json!([{
                "id": "m1",
                "started_at": "2026-03-04T12:00:00",
                "ended_at": "2026-03-04T12:05:00",
                "summary": "Snap",
                "media_refs": ["20260304/photos/120000_0"]
            }]),
        );
        // exp2 uses empty stream `""` to test 0 lookup effective_stream_calls + 1 hydrate call,
        // and reuses the same moment media ref + retired entity ref.
        let exp2 = make_exp(
            "exp_2",
            json!([
                {"day": "20260304", "stream": "", "id": "shared_act"},
            ]),
            json!([{
                "id": "m2",
                "started_at": "2026-03-04T12:00:00",
                "ended_at": "2026-03-04T12:05:00",
                "summary": "Shared snap",
                "media_refs": ["20260304/photos/120000_0"]
            }]),
        );
        // exp3 negative twin: asks for `shared_act` under non-existent stream `"phone"`, must NOT
        // falsely match either `"_default"` or `"watch"` rows, and still reuses `day_cache` + `merge_cache`.
        let exp3 = make_exp(
            "exp_3",
            json!([
                {"day": "20260304", "stream": "phone", "id": "shared_act"},
            ]),
            json!([]),
        );

        let batch = vec![exp1.clone(), exp2.clone(), exp3.clone()];
        let single_expected: Vec<HydratedExperience> = batch
            .iter()
            .cloned()
            .map(|e| hydrate_experience(root, e, None))
            .collect();

        let context = ExperienceHydrationContext::load(root);
        let mut cache = HydrationBatchCache::default();
        let batch_actual = hydrate_experiences_with_cache(root, batch, &context, &mut cache);

        // (a) Exact equality to per-item `hydrate_experience`.
        assert_eq!(batch_actual, single_expected);
        // Retired entity `"e_old"` must resolve through `entities/retired.json` to `"e_live"` ("Maya")
        // across all 3 hydrated experiences.
        for exp in &batch_actual {
            assert_eq!(exp.hydrated.people.len(), 1);
            assert_eq!(exp.hydrated.people[0].entity_id, "e_live");
            assert_eq!(exp.hydrated.people[0].name, "Maya");
        }
        // Private library photo preserves sense summary while withholding photo_url.
        let photo_ev = &batch_actual[0].hydrated.activities[1].segment_evidence;
        assert!(photo_ev[0].photo_url.is_some());
        assert_eq!(photo_ev[0].summary.as_deref(), Some("Public photo summary"));
        assert_eq!(photo_ev[1].photo_url, None);
        assert_eq!(
            photo_ev[1].summary.as_deref(),
            Some("Private photo sense summary preserved")
        );
        // (d) Negative twin: exp3's mismatched stream `"phone"` did not match, while exp1 matched `"watch"`.
        assert_eq!(
            batch_actual[0].hydrated.activities[0].description,
            "Watch walk"
        );
        assert_eq!(batch_actual[1].hydrated.activities[0].stream, "_default");
        assert!(batch_actual[2].hydrated.activities[0].missing);

        // (b) `day_loads == 1` across all 3 Experiences sharing `(personal, 20260304)`.
        assert_eq!(cache.stats.day_loads, 1);
        // (c) `effective_stream_calls`:
        //   - exp1 `shared_act` (`stream="watch"`): checks row 1 (`_default` != watch) + row 2 (`watch` == watch) = 2 (0 on unrelated_row, 0 second call in hydrate_activity_row)
        //   - exp1 `photo_act` (`stream="photos"`): checks 1 matched row = 1 (0 second call in hydrate_activity_row)
        //   - exp2 `shared_act` (`stream=""`): 0 in lookup + 1 in hydrate_activity_row = 1
        //   - exp3 `shared_act` (`stream="phone"`): checks 2 matching-id rows, misses both = 2
        //   Total = 6 (vs. 4 rows × 4 lookups + 3 hydrates = 19 previously).
        assert_eq!(cache.stats.effective_stream_calls, 6);
        // (e) `live_segment_dir_calls`:
        //   - exp1: 1 (`110000_300`) + 2 (`120000_0`, `120500_0`) = 3 in hydrate_activity_row
        //   - exp2: 1 (`100000_300`) in hydrate_activity_row
        //   - media_cache miss once for `20260304/photos/120000_0`: +1
        //   Total = 5 (never 2× per segment or repeated across `available_media` / sibling experiences).
        assert_eq!(cache.stats.live_segment_dir_calls, 5);
        // (f) `media_disk_lookups == 1` across moment `media`, `available_media`, and exp2.
        assert_eq!(cache.stats.media_disk_lookups, 1);
        // (g) `merge_lookups == 1` across all 3 Experiences referencing `"e_old"`.
        assert_eq!(cache.stats.merge_lookups, 1);
    }

    #[test]
    fn lazy_per_day_removal_handles_duplicate_ids_streamless_rows_and_skips_unreferenced_rows() {
        let dir = tempfile::tempdir().expect("journal");
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .unwrap();
        create_facet(root, "work", "Work", "Work", "#0ea5e9", "w", None).unwrap();

        let day = "20260305";
        // Live and removed segments on `day`:
        // - watch/090000_300: live
        // - watch/090500_300: tombstoned
        // - phone/091000_300: live (used by a streamless named-stream row)
        // - phone/091500_300: tombstoned (used by a streamless named-stream row)
        // - other/092000_300: tombstoned (mismatched stream on duplicate id)
        for seg in ["watch/090000_300", "phone/091000_300"] {
            std::fs::create_dir_all(root.join(format!("chronicle/{day}/{seg}"))).unwrap();
        }
        for seg in ["watch/090500_300", "phone/091500_300", "other/092000_300"] {
            let p = root.join(format!("chronicle/{day}/{seg}"));
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join("tombstone.json"), "{}").unwrap();
        }

        // Day 2 (`20260306`): holds an unreferenced streamless canary row alongside a referenced
        // explicit-stream row to prove unreferenced rows never trigger removal checks.
        let day2 = "20260306";
        std::fs::create_dir_all(root.join(format!("chronicle/{day2}/watch/100000_300"))).unwrap();

        let write_rows = |facet: &str, d: &str, rows: &[Value]| {
            let p = root.join(format!("facets/{facet}/activities"));
            std::fs::create_dir_all(&p).unwrap();
            let body: String = rows.iter().map(|r| format!("{r}\n")).collect();
            std::fs::write(p.join(format!("{d}.jsonl")), body).unwrap();
        };

        write_rows(
            "personal",
            day,
            &[
                // Duplicate id "dup_any": row 1 removed, row 2 live (ref has stream = "").
                json!({"id": "dup_any", "stream": "watch", "activity": "walk", "title": "gone", "segments": ["090500_300"]}),
                json!({"id": "dup_any", "stream": "watch", "activity": "walk", "title": "alive", "segments": ["090000_300"]}),
                // Duplicate id "dup_watch": mismatched-stream removed, matching-stream removed, matching-stream live.
                json!({"id": "dup_watch", "stream": "other", "activity": "talk", "title": "other_gone", "segments": ["092000_300"]}),
                json!({"id": "dup_watch", "stream": "watch", "activity": "talk", "title": "watch_gone", "segments": ["090500_300"]}),
                json!({"id": "dup_watch", "stream": "watch", "activity": "talk", "title": "watch_alive", "segments": ["090000_300"]}),
                // Streamless named-stream rows (live and removed).
                json!({"id": "sl_live", "activity": "call", "title": "named_live", "segments": ["091000_300"]}),
                json!({"id": "sl_gone", "activity": "call", "title": "named_gone", "segments": ["091500_300"]}),
                // Unreferenced streamless noise rows.
                json!({"id": "unused_1", "activity": "chat", "title": "u1", "segments": ["091000_300"]}),
                json!({"id": "unused_2", "activity": "chat", "title": "u2", "segments": ["091500_300"]}),
            ],
        );
        write_rows(
            "work",
            day,
            &[
                json!({"id": "work_gone", "stream": "watch", "activity": "meet", "title": "wg", "segments": ["090500_300"]}),
            ],
        );
        write_rows(
            "personal",
            day2,
            &[
                json!({"id": "unreferenced_streamless", "activity": "walk", "title": "u", "segments": ["100000_300"]}),
                json!({"id": "explicit_only", "stream": "watch", "activity": "walk", "title": "ok", "segments": ["100000_300"]}),
            ],
        );

        let exp1: ExperienceRecord = serde_json::from_value(json!({
            "id": "exp_day1_personal",
            "primary_facet": "personal",
            "anchor_day": day,
            "started_at": "2026-03-05T09:00:00",
            "ended_at": "2026-03-05T10:00:00",
            "activities": [
                {"day": day, "stream": "", "id": "dup_any"},
                {"day": day, "stream": "watch", "id": "dup_watch"},
                {"day": day, "stream": "", "id": "sl_live"},
                {"day": day, "stream": "", "id": "sl_gone"},
            ],
        }))
        .unwrap();
        let exp2: ExperienceRecord = serde_json::from_value(json!({
            "id": "exp_day1_work",
            "primary_facet": "work",
            "anchor_day": day,
            "started_at": "2026-03-05T09:00:00",
            "ended_at": "2026-03-05T10:00:00",
            "activities": [{"day": day, "stream": "watch", "id": "work_gone"}],
        }))
        .unwrap();
        let exp3: ExperienceRecord = serde_json::from_value(json!({
            "id": "exp_day2_explicit",
            "primary_facet": "personal",
            "anchor_day": day2,
            "started_at": "2026-03-06T10:00:00",
            "ended_at": "2026-03-06T10:30:00",
            "activities": [{"day": day2, "stream": "watch", "id": "explicit_only"}],
        }))
        .unwrap();

        let exps = vec![exp1, exp2, exp3];
        let expected: Vec<HydratedExperience> = exps
            .iter()
            .cloned()
            .map(|e| hydrate_experience(root, e, None))
            .collect();

        let ctx = ExperienceHydrationContext::load(root);
        let mut cache = HydrationBatchCache::default();
        let actual = hydrate_experiences_with_cache(root, exps, &ctx, &mut cache);
        assert_eq!(actual, expected);

        // Functional checks on each ref:
        assert_eq!(actual[0].hydrated.activities[0].title, "alive");
        assert!(!actual[0].hydrated.activities[0].missing);
        assert_eq!(actual[0].hydrated.activities[1].title, "watch_alive");
        assert!(!actual[0].hydrated.activities[1].missing);
        assert_eq!(actual[0].hydrated.activities[2].title, "named_live");
        assert_eq!(actual[0].hydrated.activities[2].stream, "");
        assert!(!actual[0].hydrated.activities[2].missing);
        assert!(actual[0].hydrated.activities[3].missing);
        assert!(actual[1].hydrated.activities[0].missing);
        assert_eq!(actual[2].hydrated.activities[0].title, "ok");

        // Mechanism checks:
        // - `gone_by_day` created once per unique day (2 days, NOT 3 `(facet, day)` loads).
        assert_eq!(cache.gone_by_day.len(), 2);
        // - `removed_checks`:
        //   dup_any: 2 (removed + alive)
        //   dup_watch: 2 (watch_gone + watch_alive; mismatched "other" skipped BEFORE removed check!)
        //   sl_live: 1
        //   sl_gone: 1
        //   work_gone: 1
        //   explicit_only: 1 (unreferenced_streamless skipped -> 0 checks!)
        assert_eq!(cache.stats.removed_checks, 8);
    }
}
