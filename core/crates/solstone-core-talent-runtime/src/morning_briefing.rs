// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Morning-briefing (daily summary) pre-hook and output metadata stamping.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::{Map, Value, json};
use solstone_core_facets::activity_people::{ActivityPeople, each_person};
use solstone_core_facets::{load_activity_records, read_facet_declaration};
use solstone_core_home::{HomeContext, readers::enabled_facet_names};

use crate::contract::{GateDecision, PrePostState};
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DigestActivity {
    pub facet: String,
    #[serde(default)]
    pub facet_title: String,
    pub day: String,
    pub id: String,
    #[serde(default)]
    pub activity_kind: String,
    #[serde(default)]
    pub stream: String,
    #[serde(default)]
    pub segments: Vec<String>,
    #[serde(default)]
    pub span: Option<(u32, u32)>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub details: Option<String>,
    /// Named attendees (`attendee` or `heard`), excluding hidden entities and
    /// placeholder speaker labels.
    pub participants: Vec<String>,
    /// Count of unnamed voices (`attendee` or `heard` entries matching the
    /// shared placeholder rule). Stored activity records stay unchanged.
    #[serde(default)]
    pub unnamed_voices: usize,
    /// Non-placeholder people tagged `mentioned` only (not present as attendee
    /// or heard). Shown as a guard only when mentioned in the activity's
    /// rendered summary text.
    #[serde(default)]
    pub mentioned: Vec<String>,
    /// What each person in `mentioned` was written down as, where the name they
    /// have now is another.
    #[serde(default)]
    pub mentioned_as: BTreeMap<String, Vec<String>>,
    pub story_body: Option<String>,
    /// What the owner's calendar had scheduled while the activity ran.
    #[serde(default)]
    pub scheduled: Vec<String>,
    /// The owner says a recording or video was playing.
    #[serde(default)]
    pub playback: bool,
    /// For only part of the activity's time.
    #[serde(default)]
    pub playback_part: bool,
    /// Same-stream enclosing activity when this activity's segments are a
    /// strict subset of a wider one.
    #[serde(default)]
    pub enclosed_by: Option<String>,
    /// Same-stream sibling when an earlier activity covers the exact same
    /// segments.
    #[serde(default)]
    pub same_moment_as: Option<String>,
}

impl DigestActivity {
    /// Whether `activity_summary(..., true)` renders `story_body`.
    /// Whole-activity playback with a title or description suppresses the
    /// story plot so a small model does not mistake show plots for real life.
    pub(crate) fn renders_story(&self) -> bool {
        self.story_body.is_some()
            && !(self.playback
                && !self.playback_part
                && (self.title.is_some() || self.description.is_some()))
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MorningBriefingPreState {
    pub values: Map<String, Value>,
    pub activities: Vec<DigestActivity>,
    #[serde(default)]
    pub initial_gaps: Vec<String>,
    /// Preparation gaps kept in the frozen packet for `"how this was written"`,
    /// never injected into model prompts or written into `morning_briefing.json`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_gap_reasons"
    )]
    pub(crate) gap_reasons: Option<Vec<Gap>>,
    /// Exact number of activities kept in the final fitted prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) read_activities: Option<usize>,
    /// Exact number of story-bearing activities whose stories were kept in the
    /// final fitted prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) read_stories: Option<usize>,
    /// The language the summary is written in, when it isn't English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) language: Option<String>,
    #[serde(default)]
    pub counts: Value,
    pub generated: String,
    pub model: String,
}

/// Config key carrying the prepared wall-clock generation timestamp so output
/// post-processing stamps `metadata` in code without putting it in the prompt.
pub(crate) const BRIEFING_GENERATED_KEY: &str = "_briefing_generated";

/// Legacy placeholder model name used in pre-change frozen packets.
const LEGACY_REQUEST_MODEL: &str = "solstone";
/// Maximum model-name length stamped into `metadata.model`.
const MODEL_CHARS: usize = 120;

pub fn gate(
    prepared: &PreparedTalent,
    _context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    let day = configured_day(prepared);
    if day.is_empty() {
        return Ok(GateDecision::Skip(solstone_core_cli_copy::render_for(
            prepared.skip_locale(),
            "journal.cli.talent.hook.day.missing",
            &[],
        )));
    }
    if solstone_core_time::parse_day(&day).is_none() {
        return Ok(GateDecision::Skip(solstone_core_cli_copy::display_for(
            prepared.skip_locale(),
            "journal.cli.reprocess.input.day",
            [("day", &(day))],
        )));
    }
    Ok(GateDecision::Proceed)
}

pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    let day = configured_day(prepared);
    let analysis_day =
        solstone_core_time::parse_day(&day).ok_or_else(|| RuntimeOutcome::Skipped {
            stage: "morning_briefing".into(),
            talent: prepared.name.clone(),
            reason: solstone_core_cli_copy::display_for(
                prepared.skip_locale(),
                "journal.cli.reprocess.input.day",
                [("day", &(day))],
            ),
        })?;
    let state = build_briefing_state_in(
        &day,
        analysis_day,
        configured_model(&prepared.config),
        context,
    );
    Ok(PrePostState::MorningBriefing(state))
}

pub fn apply_prompt_override(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::MorningBriefing(briefing_state) = state else {
        return Err(stage_error(
            "prompt_override",
            "morning_briefing",
            prepared,
            "missing morning briefing state",
        ));
    };

    let floor_budget = crate::daily_prepare::floor_budget(prepared);
    let schema_tokens = match prepared.config.get("json_schema") {
        Some(Value::String(s)) => solstone_core_tokens::count(s),
        Some(val) => solstone_core_tokens::count(&val.to_string()),
        None => 0,
    };

    let mut input = BriefingInput::new(&prepared.config, briefing_state);
    loop {
        input.write(&mut prepared.config, briefing_state, 0);
        let text_tokens: u32 = crate::model_text_parts(&prepared.config)
            .iter()
            .map(|part| solstone_core_tokens::count(part))
            .sum();
        if text_tokens + schema_tokens <= floor_budget {
            break;
        }
        if !input.cut(briefing_state) {
            return Err(stage_error(
                "prompt_override",
                "morning_briefing",
                prepared,
                solstone_core_cli_copy::render_for(
                    prepared.stage_locale(),
                    "journal.cli.talent.hook.budget",
                    &[],
                ),
            ));
        }
    }
    prepared.briefing = Some(input);
    Ok(())
}

/// How much of one activity the summary is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kept {
    Whole,
    WithoutStory,
    LeftOut,
}

/// What of the day the summary's request holds so far, and the request's text
/// from before the day was written into it. It stays beside the request until
/// that is frozen, so every cut writes the text again and nothing edits it.
#[derive(Clone, Debug)]
pub(crate) struct BriefingInput {
    template: Map<String, Value>,
    /// One for each of the day's activities, in chronological order.
    pub(crate) kept: Vec<Kept>,
    /// Preparation gaps kept on the frozen packet for `"how this was written"`.
    pub(crate) gaps: Vec<Gap>,
}

impl BriefingInput {
    fn new(config: &Map<String, Value>, briefing: &MorningBriefingPreState) -> Self {
        Self {
            template: crate::TEXT_FIELDS
                .into_iter()
                .filter_map(|field| Some((field.to_owned(), config.get(field)?.clone())))
                .collect(),
            kept: vec![Kept::Whole; briefing.activities.len()],
            gaps: Vec::new(),
        }
    }

    /// Make the next cut without starving the end of the day or the last facet.
    /// Drops stories first (enclosed same-stream subsets first, then shortest
    /// items without owner details, then items with owner details), and whole
    /// activities in the same priority order once every story is out.
    pub(crate) fn cut(&mut self, briefing: &MorningBriefingPreState) -> bool {
        let story_candidate = (0..self.kept.len())
            .filter(|&i| self.kept[i] == Kept::Whole && briefing.activities[i].renders_story())
            .min_by_key(|&i| {
                let act = &briefing.activities[i];
                let enclosed_rank = u8::from(act.enclosed_by.is_none());
                let details_rank = u8::from(act.details.is_some());
                let dur = act.span.map_or(0, |(s, e)| e.saturating_sub(s));
                let story_len = act.story_body.as_deref().map_or(0, str::len);
                (
                    enclosed_rank,
                    details_rank,
                    dur,
                    act.segments.len(),
                    story_len,
                    std::cmp::Reverse(i),
                )
            });
        if let Some(i) = story_candidate {
            self.kept[i] = Kept::WithoutStory;
            return true;
        }
        let activity_candidate = (0..self.kept.len())
            .filter(|&i| self.kept[i] != Kept::LeftOut)
            .min_by_key(|&i| {
                let act = &briefing.activities[i];
                let enclosed_rank = u8::from(act.enclosed_by.is_none());
                let details_rank = u8::from(act.details.is_some());
                let dur = act.span.map_or(0, |(s, e)| e.saturating_sub(s));
                (
                    enclosed_rank,
                    details_rank,
                    dur,
                    act.segments.len(),
                    std::cmp::Reverse(i),
                )
            });
        if let Some(i) = activity_candidate {
            self.kept[i] = Kept::LeftOut;
            return true;
        }
        false
    }

    /// Exact kept activity and kept story counts for `"how this was written"`.
    pub(crate) fn read_counts(&self, briefing: &MorningBriefingPreState) -> (usize, usize) {
        let activities = self
            .kept
            .iter()
            .filter(|kept| **kept != Kept::LeftOut)
            .count();
        let stories = briefing
            .activities
            .iter()
            .zip(&self.kept)
            .filter(|(act, kept)| **kept == Kept::Whole && act.renders_story())
            .count();
        (activities, stories)
    }

    /// Write what is kept of the day into the request, and record preparation
    /// gaps on `self.gaps` for `"how this was written"` (never into prompt text).
    pub(crate) fn write(
        &mut self,
        config: &mut Map<String, Value>,
        briefing: &MorningBriefingPreState,
        places: u32,
    ) {
        self.gaps = briefing.gap_reasons.clone().unwrap_or_default();
        self.gaps.extend(omission_gaps(&self.kept));
        if places > 0 {
            self.gaps.push(Gap::Location { count: places });
        }
        let mut values = briefing.values.clone();
        values.insert(
            "activity_digest".into(),
            Value::String(render_digest_activities(&briefing.activities, &self.kept)),
        );
        config.extend(self.template.clone());
        apply_template_vars(config, &values);
        config.insert(
            BRIEFING_GENERATED_KEY.into(),
            Value::String(briefing.generated.clone()),
        );
    }
}

fn configured_model(config: &Map<String, Value>) -> &str {
    config
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
}

fn bounded_model(config: &Map<String, Value>) -> String {
    configured_model(config).chars().take(MODEL_CHARS).collect()
}

/// Stamp `metadata: {"generated", "model"}` onto a daily summary reply in code.
///
/// The model emits only `{"yesterday": [...]}` so it never echoes metadata back.
/// For in-flight pre-upgrade frozen packets that still carry `briefing_metadata`
/// with `"model": "solstone"` (and no `_briefing_generated`), falls back to the
/// legacy model-name replacement so recovery finishes cleanly.
pub(crate) fn stamp_metadata<'a>(reply: &'a str, prepared: &PreparedTalent) -> Cow<'a, str> {
    if let Some(generated) = prepared
        .config
        .get(BRIEFING_GENERATED_KEY)
        .and_then(Value::as_str)
    {
        let Ok(Value::Object(mut briefing)) = serde_json::from_str::<Value>(reply) else {
            return Cow::Borrowed(reply);
        };
        briefing.insert(
            "metadata".into(),
            json!({
                "generated": generated,
                "model": bounded_model(&prepared.config),
            }),
        );
        return Cow::Owned(Value::Object(briefing).to_string());
    }

    // Legacy compatibility for pre-upgrade frozen packets still in flight.
    let asked = prepared
        .config
        .get("briefing_metadata")
        .and_then(Value::as_str)
        .and_then(|metadata| serde_json::from_str::<Value>(metadata).ok());
    if asked.is_none_or(|metadata| metadata["model"] != LEGACY_REQUEST_MODEL) {
        return Cow::Borrowed(reply);
    }
    let Ok(mut briefing) = serde_json::from_str::<Value>(reply) else {
        return Cow::Borrowed(reply);
    };
    let Some(metadata) = briefing.get_mut("metadata").and_then(Value::as_object_mut) else {
        return Cow::Borrowed(reply);
    };
    metadata.insert(
        "model".into(),
        Value::String(bounded_model(&prepared.config)),
    );
    Cow::Owned(briefing.to_string())
}

fn configured_day(prepared: &PreparedTalent) -> String {
    prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn format_day_label(day: Date) -> String {
    day.strftime("%A, %B %-d, %Y").to_string()
}

#[cfg(test)]
fn build_packet(
    day: &str,
    analysis_day: Date,
    model: &str,
    context: &ExecutionContext,
) -> Result<Map<String, Value>, String> {
    let state = build_briefing_state_in(day, analysis_day, model, context);
    Ok(state.values)
}

fn build_briefing_state_in(
    day: &str,
    analysis_day: Date,
    model: &str,
    context: &ExecutionContext,
) -> MorningBriefingPreState {
    let mut gaps = Vec::new();
    let home = HomeContext::new(&context.journal, Timestamp::now());
    let facets = enabled_facet_names(&home)
        .into_iter()
        .map(|name| {
            let title = read_facet_declaration(&context.journal, &name)
                .ok()
                .flatten()
                .map(|declaration| declaration.title)
                .filter(|title| !title.trim().is_empty())
                .unwrap_or_else(|| name.clone());
            (name, title)
        })
        .collect::<Vec<_>>();
    if facets.is_empty() {
        gaps.push(Gap::Facets);
    }

    let digest_activities = load_digest_activities(&facets, day, context, &mut gaps);
    let generated = generated_stamp(&home);
    let language = solstone_core_journal_config::read_output_language(&context.journal);
    let whole = vec![Kept::Whole; digest_activities.len()];
    let day_label = format_day_label(analysis_day);
    let values = Map::from_iter([
        (
            "briefing_analysis_day".into(),
            Value::String(day.to_owned()),
        ),
        ("briefing_day_label".into(), Value::String(day_label)),
        (
            "activity_digest".into(),
            Value::String(render_digest_activities(&digest_activities, &whole)),
        ),
    ]);
    let read_activities = digest_activities.len();
    let read_stories = digest_activities
        .iter()
        .filter(|act| act.renders_story())
        .count();
    MorningBriefingPreState {
        values,
        activities: digest_activities,
        initial_gaps: Vec::new(),
        gap_reasons: Some(gaps),
        read_activities: Some(read_activities),
        read_stories: Some(read_stories),
        language: language.map(str::to_owned),
        counts: Value::Null,
        generated,
        model: model.to_owned(),
    }
}

fn load_digest_activities(
    facets: &[(String, String)],
    day: &str,
    context: &ExecutionContext,
    gaps: &mut Vec<Gap>,
) -> Vec<DigestActivity> {
    let mut activities = Vec::new();
    let calendar = solstone_core_facets::calendar_on_day(&context.journal, day);
    let people = ActivityPeople::load(&context.journal);
    let mut gone_segments = solstone_core_segment::GoneSegments::new(&context.journal, day);
    for (facet_idx, (facet, facet_title)) in facets.iter().enumerate() {
        match load_activity_records(&context.journal, facet, day, false) {
            Ok(records) => {
                let activity_path = context
                    .journal
                    .join("facets")
                    .join(facet)
                    .join("activities")
                    .join(format!("{day}.jsonl"));
                if activity_path.is_file()
                    && let Ok(content) = std::fs::read_to_string(&activity_path)
                {
                    let has_unreadable_line = content
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .any(|line| {
                            serde_json::from_str::<Value>(line)
                                .ok()
                                .and_then(|v| v.as_object().cloned())
                                .is_none()
                        });
                    if has_unreadable_line {
                        gaps.push(Gap::UnreadableLine {
                            facet: facet_title.clone(),
                        });
                    }
                }
                let mut has_unusable_id = false;
                // Thinking's reading of a Strava workout is body data: no
                // daily summary reads it, as its day's evidence doesn't count it.
                // A record naming a recording that went to the trash is being
                // made again from what remains: until it is, nothing of it.
                for record in records
                    .into_iter()
                    .filter(|record| !solstone_core_format::content::is_strava_reading(record))
                {
                    if gone_segments.record_names_gone_segment(&record) {
                        continue;
                    }
                    let id = match record
                        .get("id")
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty())
                    {
                        Some(id) => id.to_owned(),
                        None => {
                            has_unusable_id = true;
                            continue;
                        }
                    };
                    let title = record
                        .get("title")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let description = record
                        .get("description")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let partial = |field: &str| {
                        solstone_core_facets::stretch::correction_segments(&record, field).is_some()
                    };
                    let details = record
                        .get("details")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|details| {
                            if partial("details") {
                                format!("(about part of this activity) {details}")
                            } else {
                                details.to_owned()
                            }
                        });
                    let activity_kind = record
                        .get("activity")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let stream = gone_segments
                        .effective_activity_stream(&record)
                        .unwrap_or("")
                        .to_owned();
                    let segments = record
                        .get("segments")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>();
                    let span = solstone_core_facets::activity_span(&record);
                    let (participants, unnamed_voices, mentioned, mentioned_as) =
                        extract_participation(&record, facet, &people);
                    let story_body = record
                        .get("story")
                        .and_then(|s| s.get("body"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let scheduled = span
                        .map(|span| {
                            solstone_core_facets::calendar_beside(&calendar, day, span)
                                .iter()
                                .map(describe_scheduled)
                                .collect()
                        })
                        .unwrap_or_default();

                    activities.push((
                        facet_idx,
                        DigestActivity {
                            facet: facet.clone(),
                            facet_title: facet_title.clone(),
                            day: day.to_owned(),
                            id,
                            activity_kind,
                            stream,
                            segments,
                            span,
                            title,
                            description,
                            details,
                            participants,
                            unnamed_voices,
                            mentioned,
                            mentioned_as,
                            story_body,
                            scheduled,
                            playback: record.get("playback") == Some(&Value::Bool(true)),
                            playback_part: partial("playback"),
                            enclosed_by: None,
                            same_moment_as: None,
                        },
                    ));
                }
                if has_unusable_id {
                    gaps.push(Gap::MissingId {
                        facet: facet_title.clone(),
                    });
                }
            }
            Err(error) => {
                log::warn!("morning briefing: activities for {facet} {day} unreadable: {error}");
                gaps.push(Gap::UnreadableFile {
                    facet: facet_title.clone(),
                });
            }
        }
    }

    activities.sort_by(|(idx_a, act_a), (idx_b, act_b)| {
        let key_a = (
            act_a.span.is_none(),
            act_a.span.map_or(0, |(s, _)| s),
            act_a.span.map_or(0, |(_, e)| e),
            *idx_a,
            act_a.id.as_str(),
        );
        let key_b = (
            act_b.span.is_none(),
            act_b.span.map_or(0, |(s, _)| s),
            act_b.span.map_or(0, |(_, e)| e),
            *idx_b,
            act_b.id.as_str(),
        );
        key_a.cmp(&key_b)
    });

    let mut ordered: Vec<DigestActivity> = activities.into_iter().map(|(_, act)| act).collect();
    annotate_same_stream_overlaps(&mut ordered);
    ordered
}

/// Annotate same-stream overlapping activities across facets so strict-subset
/// slices carry their enclosing parent context (and inherit whole-activity
/// playback flags), and identical-segment slices share playback flags
/// symmetrically.
fn annotate_same_stream_overlaps(acts: &mut [DigestActivity]) {
    let mut by_stream: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, act) in acts.iter().enumerate() {
        if !act.stream.is_empty() && !act.segments.is_empty() {
            by_stream.entry(act.stream.clone()).or_default().push(idx);
        }
    }

    for idxs in by_stream.values() {
        if idxs.len() < 2 {
            continue;
        }
        let seg_sets: BTreeMap<usize, BTreeSet<String>> = idxs
            .iter()
            .map(|&i| (i, acts[i].segments.iter().cloned().collect()))
            .collect();

        // 1. Symmetric playback propagation across identical-segment copies.
        let mut exact_groups: BTreeMap<&BTreeSet<String>, Vec<usize>> = BTreeMap::new();
        for &i in idxs {
            exact_groups.entry(&seg_sets[&i]).or_default().push(i);
        }
        for group in exact_groups.values() {
            if group.len() < 2 {
                continue;
            }
            let any_whole = group
                .iter()
                .any(|&i| acts[i].playback && !acts[i].playback_part);
            let any_part = group
                .iter()
                .any(|&i| acts[i].playback && acts[i].playback_part);
            if any_whole {
                for &i in group {
                    acts[i].playback = true;
                    acts[i].playback_part = false;
                }
            } else if any_part {
                for &i in group {
                    if !acts[i].playback {
                        acts[i].playback = true;
                        acts[i].playback_part = true;
                    }
                }
            }
        }

        // 2. Compute strict-subset enclosing and same-moment notes before mutating.
        let mut updates: Vec<(usize, Option<String>, Option<String>, bool)> = Vec::new();
        for &i in idxs {
            let si = &seg_sets[&i];
            let parent = idxs
                .iter()
                .copied()
                .filter(|&j| j != i && si.len() < seg_sets[&j].len() && si.is_subset(&seg_sets[&j]))
                .max_by(|&a, &b| {
                    seg_sets[&a]
                        .len()
                        .cmp(&seg_sets[&b].len())
                        .then_with(|| b.cmp(&a))
                });
            if let Some(pj_idx) = parent {
                let pj = &acts[pj_idx];
                let pspan = pj
                    .span
                    .map(|(s, e)| format!("{}–{} ", format_hm_12(s), format_hm_12(e)))
                    .unwrap_or_default();
                let note = format!("within {pspan}{} on same stream", display_facet(pj));
                // Any whole-activity playback strict superset on the same
                // stream guarantees every segment in `i` is playback; partial
                // playback on a superset may cover a different part of its time.
                let inherit_whole_playback = idxs.iter().copied().any(|j| {
                    j != i
                        && si.len() < seg_sets[&j].len()
                        && si.is_subset(&seg_sets[&j])
                        && acts[j].playback
                        && !acts[j].playback_part
                });
                updates.push((i, Some(note), None, inherit_whole_playback));
            } else if let Some(&earlier_idx) = idxs.iter().find(|&&j| j < i && seg_sets[&j] == *si)
            {
                let pj = &acts[earlier_idx];
                let note = format!("same time and stream as {} above", display_facet(pj));
                updates.push((i, None, Some(note), false));
            }
        }

        for (i, enclosed_by, same_moment_as, inherit_whole_playback) in updates {
            if let Some(note) = enclosed_by {
                acts[i].enclosed_by = Some(note);
            }
            if let Some(note) = same_moment_as {
                acts[i].same_moment_as = Some(note);
            }
            if inherit_whole_playback {
                acts[i].playback = true;
                acts[i].playback_part = false;
            }
        }
    }
}

/// Extract named attendees, unnamed-voice count, and mentioned-only people
/// from an activity's `participation` array, as the model may see them:
/// [`ActivityPeople`] says what each is called now and leaves out whoever the
/// owner hid.
///
/// Calls [`solstone_core_entity::is_placeholder_name_or_slug`] (which delegates
/// to [`solstone_core_entity::is_placeholder_name`]) so unnamed voices are
/// counted rather than listed as people, without altering what is stored.
fn extract_participation(
    record: &Map<String, Value>,
    facet: &str,
    people: &ActivityPeople,
) -> (
    Vec<String>,
    usize,
    Vec<String>,
    BTreeMap<String, Vec<String>>,
) {
    let mut unnamed_voices = 0usize;
    let mut named = Vec::new();
    let mut present = Vec::new();
    let participation = record.get("participation").and_then(Value::as_array);
    for entry in participation
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
    {
        let was_there = match entry.get("role").and_then(Value::as_str) {
            Some("attendee" | "heard") => true,
            Some("mentioned") => false,
            _ => continue,
        };
        let entity_id = entry.get("entity_id");
        let written = string_or(entry.get("name").or(entity_id), "");
        let written = written.trim();
        let entity_id = entity_id.and_then(Value::as_str);
        let Some(person) = (!written.is_empty())
            .then(|| people.for_agents(Some(facet), written, entity_id))
            .flatten()
        else {
            continue;
        };
        if solstone_core_entity::is_placeholder_name_or_slug(&person.name) {
            unnamed_voices += usize::from(was_there);
        } else {
            named.push((written.to_owned(), person));
            present.push(was_there);
        }
    }

    let (there, spoken_of): (Vec<_>, Vec<_>) = each_person(named)
        .into_iter()
        .partition(|each| each.entries.iter().any(|entry| present[*entry]));
    // Two people of one name read as one here: nothing in a prompt tells them
    // apart.
    let mut keys = BTreeSet::new();
    let mut first = |name: &str| keys.insert(name.to_lowercase());
    let participants = there
        .into_iter()
        .map(|each| each.person.name)
        .filter(|name| first(name))
        .collect();
    let mut mentioned = Vec::new();
    let mut mentioned_as = BTreeMap::new();
    for each in spoken_of {
        let name = each.person.name;
        if first(&name) {
            if each.written != [name.as_str()] {
                mentioned_as.insert(name.clone(), each.written);
            }
            mentioned.push(name);
        }
    }
    (participants, unnamed_voices, mentioned, mentioned_as)
}

/// One scheduled event as a digest line: its title, its time and the known
/// people invited.
fn describe_scheduled(event: &Value) -> String {
    let mut text = string_or(event.get("title"), "untitled event");
    if let (Some(start), Some(end)) = (
        event.get("start").and_then(Value::as_str),
        event.get("end").and_then(Value::as_str),
    ) {
        text.push_str(&format!(", {start}–{end}"));
    }
    let people = event
        .get("people")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    if !people.is_empty() {
        text.push_str(&format!(", invited: {}", people.join(", ")));
    }
    text
}

fn display_facet(act: &DigestActivity) -> &str {
    if act.facet_title.is_empty() {
        &act.facet
    } else {
        &act.facet_title
    }
}

fn format_hm_12(sec: u32) -> String {
    let h24 = (sec / 3600) % 24;
    let m = (sec % 3600) / 60;
    let ampm = if h24 < 12 { "am" } else { "pm" };
    let h12 = match h24 % 12 {
        0 => 12,
        h => h,
    };
    format!("{h12}:{m:02}{ampm}")
}

fn format_duration_compact(secs: u32) -> String {
    let mins = ((f64::from(secs)) / 60.0).round().max(1.0) as u32;
    if mins < 60 {
        format!("{mins} min")
    } else {
        let h = mins / 60;
        let m = mins % 60;
        if m > 0 {
            format!("{h}h {m}m")
        } else {
            format!("{h}h")
        }
    }
}

/// Take up to `count` sentences from `body`.
///
/// ASCII `.`, `!`, `?` only terminate a sentence when followed by whitespace or
/// end-of-string so dotted filenames, versions, and URLs (`morning_briefing.rs`,
/// `2.0.126`, `solstone.app`) never truncate mid-token. CJK sentence-enders
/// (`。`, `！`, `？`) terminate immediately, and non-blank line breaks count as
/// sentence breaks.
fn first_sentences(body: &str, count: usize) -> String {
    let b = body.trim();
    if b.is_empty() || count == 0 {
        return String::new();
    }
    let mut found = 0usize;
    let mut saw_content = false;
    for (i, c) in b.char_indices() {
        if matches!(c, '\r' | '\n') {
            if saw_content {
                found += 1;
                saw_content = false;
                if found >= count {
                    return b[..i].trim().to_owned();
                }
            }
        } else if matches!(c, '.' | '!' | '?') {
            let rest = &b[i + c.len_utf8()..];
            if rest.is_empty() || rest.chars().next().is_some_and(char::is_whitespace) {
                found += 1;
                saw_content = false;
                if found >= count {
                    return b[..i + c.len_utf8()].trim().to_owned();
                }
            } else {
                saw_content = true;
            }
        } else if matches!(c, '。' | '！' | '？') {
            found += 1;
            saw_content = false;
            if found >= count {
                return b[..i + c.len_utf8()].trim().to_owned();
            }
        } else if !c.is_whitespace() {
            saw_content = true;
        }
    }
    b.to_owned()
}

/// Whether a prose span is an indexed/explicit placeholder speaker label
/// (e.g. `Speaker 2`, `SPEAKER_01`, `Unknown speaker`), never bare English
/// nouns like `"speaker"`, `"unknown"`, `"participant"`, or `"colleague"`.
fn is_prose_speaker_placeholder(span: &str) -> bool {
    if !solstone_core_entity::is_placeholder_name_or_slug(span) {
        return false;
    }
    let lower = span.to_ascii_lowercase();
    lower.chars().any(|c| c.is_ascii_digit())
        || matches!(lower.as_str(), "unknown speaker" | "unknown_speaker")
        || (lower.starts_with("speaker ") && lower.len() == "speaker a".len())
        || (lower.starts_with("colleague ") && lower.len() == "colleague a".len())
}

fn strip_token_edges(s: &str) -> (&str, &str, &str) {
    let lead = s.find(|c: char| c.is_alphanumeric()).unwrap_or(s.len());
    let rest = &s[lead..];
    let tail_end = rest.rfind(|c: char| c.is_alphanumeric()).map_or(0, |idx| {
        idx + rest[idx..].chars().next().map_or(0, char::len_utf8)
    });
    let core = &rest[..tail_end];
    let suffix = &rest[tail_end..];
    (&s[..lead], core, suffix)
}

fn split_possessive(core: &str) -> (&str, &str) {
    if let Some(b) = core
        .strip_suffix("'s")
        .or_else(|| core.strip_suffix("\u{2019}s"))
    {
        (b, &core[b.len()..])
    } else {
        (core, "")
    }
}

fn is_horizontal_ws(ws: &str) -> bool {
    !ws.is_empty() && !ws.contains('\n') && !ws.contains('\r')
}

/// Replace standalone placeholder speaker labels (such as `Speaker 2` or
/// `SPEAKER_01`) inside rendered digest prose with `"someone"` using the shared
/// entity placeholder rule, without mutating stored records.
fn scrub_placeholder_speakers(text: &str) -> String {
    let mut chars = text.char_indices().peekable();
    let mut leading_end = 0;
    while let Some(&(idx, ch)) = chars.peek() {
        if !ch.is_whitespace() {
            leading_end = idx;
            break;
        }
        chars.next();
        leading_end = text.len();
    }
    let leading_ws = &text[..leading_end];
    let mut tokens: Vec<(&str, &str)> = Vec::new();
    while let Some(&(word_start, _)) = chars.peek() {
        let mut word_end = text.len();
        while let Some(&(idx, ch)) = chars.peek() {
            if ch.is_whitespace() {
                word_end = idx;
                break;
            }
            chars.next();
        }
        let ws_start = word_end;
        let mut ws_end = text.len();
        while let Some(&(idx, ch)) = chars.peek() {
            if !ch.is_whitespace() {
                ws_end = idx;
                break;
            }
            chars.next();
        }
        tokens.push((&text[word_start..word_end], &text[ws_start..ws_end]));
    }

    let mut out = String::with_capacity(text.len());
    out.push_str(leading_ws);
    let mut i = 0;
    while i < tokens.len() {
        let (word1, ws1) = tokens[i];
        // Check 2-token placeholder spans separated by horizontal whitespace
        // (e.g. "Speaker 2", "Speaker  2", "Speaker 2's", "Unknown speaker,").
        if i + 1 < tokens.len() && is_horizontal_ws(ws1) {
            let (word2, ws2) = tokens[i + 1];
            let (lead1, core1, suf1) = strip_token_edges(word1);
            let (lead2, core2, suf2) = strip_token_edges(word2);
            let (base2, poss2) = split_possessive(core2);
            if suf1.is_empty() && lead2.is_empty() && !core1.is_empty() && !base2.is_empty() {
                let pair = format!("{core1} {base2}");
                if is_prose_speaker_placeholder(&pair) {
                    out.push_str(lead1);
                    out.push_str("someone");
                    out.push_str(poss2);
                    out.push_str(suf2);
                    out.push_str(ws2);
                    i += 2;
                    continue;
                }
            }
        }

        // Check single-token placeholder spans (e.g. "SPEAKER_01", "Speaker3's").
        let (lead, core, suf) = strip_token_edges(word1);
        let (base, possessive) = split_possessive(core);
        if !base.is_empty() && is_prose_speaker_placeholder(base) {
            out.push_str(lead);
            out.push_str("someone");
            out.push_str(possessive);
            out.push_str(suf);
        } else {
            out.push_str(word1);
        }
        out.push_str(ws1);
        i += 1;
    }
    out
}

fn activity_summary(act: &DigestActivity, include_story: bool) -> String {
    // Whole-activity playback: show only the concise title rather than a
    // multi-sentence show/podcast plot that a small model can mistake for life.
    let raw = if act.playback && !act.playback_part {
        if let Some(ref title) = act.title {
            title.clone()
        } else if let Some(ref desc) = act.description {
            first_sentences(desc, 1)
        } else if include_story && let Some(ref body) = act.story_body {
            first_sentences(body, 1)
        } else {
            "Untitled activity".to_owned()
        }
    } else if include_story && let Some(ref body) = act.story_body {
        // Language-agnostic actor and overlap protection: in ai_conversation,
        // terminal, or enclosed same-stream slices, keep only sentence 1.
        let limit = if matches!(act.activity_kind.as_str(), "ai_conversation" | "terminal")
            || act.enclosed_by.is_some()
        {
            1
        } else {
            2
        };
        let compact = first_sentences(body, limit);
        if !compact.is_empty() {
            compact
        } else {
            fallback_summary(act)
        }
    } else {
        fallback_summary(act)
    };
    scrub_placeholder_speakers(&raw)
}

fn fallback_summary(act: &DigestActivity) -> String {
    match (&act.title, &act.description) {
        (Some(title), Some(desc)) if desc != title => format!("{title} {desc}"),
        (Some(title), _) => title.clone(),
        (None, Some(desc)) => desc.clone(),
        (None, None) => "Untitled activity".to_owned(),
    }
}

fn contains_whole_word(haystack_lower: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return false;
    }
    haystack_lower.match_indices(needle_lower).any(|(idx, _)| {
        let before = haystack_lower[..idx].chars().next_back();
        let after = haystack_lower[idx + needle_lower.len()..].chars().next();
        before.is_none_or(|c| !c.is_alphanumeric()) && after.is_none_or(|c| !c.is_alphanumeric())
    })
}

fn mentioned_in_summary(name: &str, summary_lower: &str) -> bool {
    let full = name.trim().to_lowercase();
    if contains_whole_word(summary_lower, &full) {
        return true;
    }
    // For two-word personal names (e.g. "Sarah Chen"), also catch a first-name
    // mention ("Sarah") on whole-word boundaries, skipping short/generic prefixes.
    let tokens: Vec<&str> = full
        .split_whitespace()
        .map(|tok| tok.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|tok| !tok.is_empty())
        .collect();
    if tokens.len() == 2 {
        let first = tokens[0];
        if first.chars().count() >= 3
            && !matches!(
                first,
                "the" | "mr" | "ms" | "mrs" | "dr" | "new" | "san" | "los" | "las" | "st"
            )
            && contains_whole_word(summary_lower, first)
        {
            return true;
        }
    }
    false
}

fn render_digest_activity(act: &DigestActivity, include_story: bool) -> String {
    let summary = activity_summary(act, include_story);
    let summary_lower = summary.to_lowercase();
    let facet = display_facet(act);
    let header = match act.span {
        Some((start, end)) => format!(
            "{}–{} ({}, {facet})",
            format_hm_12(start),
            format_hm_12(end),
            format_duration_compact(end.saturating_sub(start)),
        ),
        None => facet.to_owned(),
    };

    let mut tags = Vec::new();
    if !act.participants.is_empty() || act.unnamed_voices > 0 {
        let unnamed = match act.unnamed_voices {
            0 => None,
            1 => Some("1 unnamed voice".to_owned()),
            n => Some(format!("{n} unnamed voices")),
        };
        match (act.participants.is_empty(), unnamed) {
            (false, Some(uv)) => {
                tags.push(format!("present: {} + {uv}", act.participants.join(", ")))
            }
            (false, None) => tags.push(format!("present: {}", act.participants.join(", "))),
            (true, Some(uv)) => tags.push(format!("present: {uv}")),
            (true, None) => {}
        }
    }

    // The summary has the name they went by when it was written.
    let mentioned_in_text: Vec<&str> = act
        .mentioned
        .iter()
        .filter(|name| {
            let written = act.mentioned_as.get(*name).into_iter().flatten();
            std::iter::once(*name)
                .chain(written)
                .any(|name| mentioned_in_summary(name, &summary_lower))
        })
        .map(String::as_str)
        .collect();
    if !mentioned_in_text.is_empty() {
        tags.push(format!(
            "mentioned only, not confirmed present: {}",
            mentioned_in_text.join(", ")
        ));
    }

    if act.playback {
        let part = if act.playback_part {
            "part of it was "
        } else {
            ""
        };
        tags.push(format!(
            "{part}recording/video you watched or listened to; no one in it was with you"
        ));
    }

    for scheduled in &act.scheduled {
        tags.push(format!(
            "on your calendar then (scheduled, not who attended): {scheduled}"
        ));
    }

    if let Some(ref enclosed) = act.enclosed_by {
        tags.push(enclosed.clone());
    } else if let Some(ref same) = act.same_moment_as {
        tags.push(same.clone());
    }

    let tag_str = if tags.is_empty() {
        String::new()
    } else {
        format!(" [{}]", tags.join(" | "))
    };
    let mut entry = format!("- {header}{tag_str}: {summary}");
    if let Some(ref det) = act.details {
        entry.push_str(&format!(
            "\n  what you told the journal about it (what actually happened): {}",
            crate::prompt_context::as_you(det)
        ));
    }
    entry
}

fn day_period(span: Option<(u32, u32)>) -> Option<&'static str> {
    let (start, _) = span?;
    let h = (start / 3600) % 24;
    Some(if h < 12 {
        "Morning"
    } else if h < 17 {
        "Afternoon"
    } else {
        "Evening"
    })
}

fn render_digest_activities(activities: &[DigestActivity], kept: &[Kept]) -> String {
    let visible: Vec<(&DigestActivity, Kept)> = activities
        .iter()
        .zip(kept)
        .filter(|(_, k)| **k != Kept::LeftOut)
        .map(|(a, k)| (a, *k))
        .collect();
    if visible.is_empty() {
        return "(none)".to_string();
    }
    let periods: BTreeSet<&'static str> = visible
        .iter()
        .filter_map(|(a, _)| day_period(a.span))
        .collect();
    if periods.len() < 2 {
        return visible
            .into_iter()
            .map(|(activity, k)| render_digest_activity(activity, k == Kept::Whole))
            .collect::<Vec<_>>()
            .join("\n");
    }
    let mut lines = Vec::with_capacity(visible.len() + 4);
    let mut current_heading: Option<&'static str> = None;
    for (activity, k) in visible {
        let heading = day_period(activity.span).unwrap_or("Other");
        if current_heading != Some(heading) {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push(format!("### {heading}"));
            current_heading = Some(heading);
        }
        lines.push(render_digest_activity(activity, k == Kept::Whole));
    }
    lines.join("\n")
}

/// When the summary was prepared, as a wall time on the journal's clock; home
/// shows its hour and minute as written.
fn generated_stamp(home: &HomeContext) -> String {
    home.now_local().strftime("%Y-%m-%dT%H:%M:%S").to_string()
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Gap {
    Facets,
    UnreadableLine { facet: String },
    MissingId { facet: String },
    UnreadableFile { facet: String },
    Activities { count: usize },
    Stories { count: usize },
    Location { count: u32 },
}

fn read_gap_reasons<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<Gap>>, D::Error> {
    use serde::Deserialize;
    // Thawing an existing frozen packet uses its stored prompt. Skip retired
    // gap variants (such as `"pulse"`) while preserving surviving ones.
    let value = Value::deserialize(deserializer)?;
    let Value::Array(items) = value else {
        return Ok(None);
    };
    let parsed = items
        .into_iter()
        .filter_map(|item| serde_json::from_value::<Gap>(item).ok())
        .collect();
    Ok(Some(parsed))
}

fn omission_gaps(kept: &[Kept]) -> Vec<Gap> {
    let count = |wanted| kept.iter().filter(|kept| **kept == wanted).count();
    let (omitted, stories) = (count(Kept::LeftOut), count(Kept::WithoutStory));
    let mut gaps = Vec::new();
    if omitted > 0 {
        gaps.push(Gap::Activities { count: omitted });
    }
    if stories > 0 {
        gaps.push(Gap::Stories { count: stories });
    }
    gaps
}

fn string_or(value: Option<&Value>, fallback: &str) -> String {
    value.and_then(Value::as_str).unwrap_or(fallback).to_owned()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    fn sample_activity(id: &str) -> DigestActivity {
        DigestActivity {
            facet: "work".into(),
            facet_title: "Work".into(),
            day: "20261019".into(),
            id: id.into(),
            activity_kind: String::new(),
            stream: String::new(),
            segments: vec![],
            span: None,
            title: Some("Activity".into()),
            description: None,
            details: None,
            participants: vec![],
            unnamed_voices: 0,
            mentioned: vec![],
            mentioned_as: BTreeMap::new(),
            story_body: None,
            scheduled: vec![],
            playback: false,
            playback_part: false,
            enclosed_by: None,
            same_moment_as: None,
        }
    }

    #[test]
    fn stamp_metadata_stamps_generated_and_model_in_code() {
        let config = json!({
            "output": "json",
            "model": "local/qwen3.5-4b",
            "_briefing_generated": "2026-10-20T07:12:00",
        });
        let briefing = PreparedTalent::new(
            "morning_briefing".to_owned(),
            config.as_object().unwrap().clone(),
        );
        let stamped = crate::partial_input::output(r#"{"yesterday":["Met Alice."]}"#, &briefing);
        let parsed: Value = serde_json::from_str(&stamped).unwrap();
        assert_eq!(parsed["yesterday"], json!(["Met Alice."]));
        assert_eq!(parsed["metadata"]["generated"], "2026-10-20T07:12:00");
        assert_eq!(parsed["metadata"]["model"], "local/qwen3.5-4b");

        // Non-object replies pass through unchanged.
        for reply in ["not json", "[1, 2]"] {
            assert_eq!(crate::partial_input::output(reply, &briefing), reply);
        }
    }

    #[test]
    fn legacy_briefing_model_replacement_stays_compatible() {
        let metadata = json!({"model": LEGACY_REQUEST_MODEL}).to_string();
        let config = json!({"output":"json","model":"real","briefing_metadata":metadata});
        let briefing = PreparedTalent::new(
            "morning_briefing".to_owned(),
            config.as_object().unwrap().clone(),
        );
        let reply = r#"{"metadata": {"model": "solstone"}}"#;
        assert_eq!(
            crate::partial_input::output(reply, &briefing),
            r#"{"metadata":{"model":"real"}}"#
        );
        let config = json!({"output":"json","model":"real"});
        let other = PreparedTalent::new("sense".to_owned(), config.as_object().unwrap().clone());
        assert_eq!(crate::partial_input::output(reply, &other), reply);
    }

    #[test]
    fn generated_reads_the_journals_clock_not_this_computers() {
        let instant = "2026-09-30T12:00:00Z".parse::<Timestamp>().unwrap();
        let host_day = instant
            .to_zoned_datetime(solstone_core_journal_config::host_zone())
            .date();
        let (zone, expected) = [
            ("Pacific/Kiritimati", "2026-10-01T02:00:00"),
            ("Etc/GMT+12", "2026-09-30T00:00:00"),
        ]
        .into_iter()
        .map(|(name, expected)| (solstone_core_time::zone(name).unwrap(), expected))
        .find(|(zone, _)| instant.to_zoned_datetime(zone.clone()).date() != host_day)
        .expect("UTC+14 and UTC-12 never share a date");
        let home = HomeContext::with_zone("journal", instant, zone);
        assert_eq!(generated_stamp(&home), expected);
    }

    #[test]
    fn packet_reads_the_analysis_day_and_never_a_retained_plan() {
        let root = tempfile::TempDir::new().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let observed = json!({"id":"seen","title":"observed work"}).to_string();
        for (day, title) in [
            ("20261231", "analysis plan"),
            ("20270101", "presentation plan"),
            ("20270102", "forward plan"),
        ] {
            let plan = json!({"id":day,"source":"anticipated","title":title}).to_string();
            let rows = if day == "20261231" {
                format!("{observed}\n{plan}\n")
            } else {
                format!("{plan}\n")
            };
            fs::write(facet.join(format!("activities/{day}.jsonl")), rows).unwrap();
        }
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let values = build_packet(
            "20261231",
            jiff::civil::date(2026, 12, 31),
            "test",
            &context,
        )
        .unwrap();
        assert_eq!(values["briefing_analysis_day"], "20261231");
        assert_eq!(values["briefing_day_label"], "Thursday, December 31, 2026");
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("observed work"), "{digest}");
        let text = serde_json::to_string(&values).unwrap();
        assert!(!text.contains(" plan"), "{text}");
        assert!(values.get("briefing_presentation_day").is_none());
        assert!(values.get("briefing_metadata").is_none());
        assert!(values.get("pulse_surface").is_none());
        assert!(values.get("active_facets").is_none());
    }

    #[test]
    fn packet_holds_no_reading_of_a_strava_workout() {
        let root = tempfile::TempDir::new().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let rows = [
            json!({"id":"meeting_090000_300","title":"Design review","stream":"default"}),
            json!({"id":"exercise_070000_300","title":"Riverside tempo run",
                "description":"A run along the river.","stream":"import.strava"}),
            json!({"id":"exercise_080000_300","title":"Phone walk","stream":"phone"}),
        ]
        .map(|row| format!("{row}\n"))
        .concat();
        fs::write(facet.join("activities/20261019.jsonl"), rows).unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let values = build_packet(
            "20261019",
            jiff::civil::date(2026, 10, 19),
            "test",
            &context,
        )
        .unwrap();
        let text = serde_json::to_string(&values).unwrap();
        assert!(text.contains("Design review"), "{text}");
        assert!(text.contains("Phone walk"), "{text}");
        assert!(!text.contains("Riverside"), "{text}");
        assert!(!text.contains("along the river"), "{text}");
        let owner = load_activity_records(root.path(), "work", "20261019", false).unwrap();
        assert!(owner.iter().any(|r| r["id"] == "exercise_070000_300"));
    }

    #[test]
    fn gate_keeps_reference_day_reasons() {
        let prepared = PreparedTalent::new("morning_briefing".into(), Map::new());
        let context = ExecutionContext {
            journal: Default::default(),
        };
        assert_eq!(
            gate(&prepared, &context).unwrap(),
            GateDecision::Skip("missing day".into())
        );
    }

    #[test]
    fn populated_day_omits_codes_uris_entities_pulse_and_retired_fields() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        fs::create_dir_all(root.path().join("chronicle/20261019/talents")).unwrap();
        fs::write(
            root.path().join("chronicle/20261019/talents/pulse.jsonl"),
            r#"{"full_details":"Reverse chronological pulse secret","needs_you":["Urgent pulse todo"]}"#,
        )
        .unwrap();
        let record = json!({
            "id": "social_090530_300",
            "activity": "social",
            "title": "Quarterly Review",
            "description": "Review Q3 results",
            "details": "I walked through the numbers.",
            "target_date": "20261019",
            "segments": ["090530_300", "091030_300"],
            "participation": [
                {"name": "Alice", "role": "attendee"},
                {"name": "Perry Evans", "role": "mentioned"},
            ],
            "active_entities": ["AcmeHandle123", "RedditUser99"],
            "story": {
                "body": "You met with Alice to review Q3 results. Perry was mentioned as following up later. Third sentence stays out.",
                "partial_input": {"reason": "cut"},
            },
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values1 = build_packet("20261019", date, "test", &context).unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        assert_eq!(values1, values2);

        let digest = values1["activity_digest"].as_str().unwrap();
        assert!(digest.contains("9:05am–9:15am (10 min, Work)"), "{digest}");
        assert!(digest.contains("present: Alice"), "{digest}");
        assert!(
            digest.contains("mentioned only, not confirmed present: Perry Evans"),
            "{digest}"
        );
        assert!(
            digest.contains("You met with Alice to review Q3 results. Perry was mentioned as following up later."),
            "{digest}"
        );
        assert!(!digest.contains("Third sentence stays out"), "{digest}");
        assert!(
            digest.contains("what you told the journal about it (what actually happened): You walked through the numbers."),
            "{digest}"
        );
        for forbidden in [
            "social_090530_300",
            "sol://",
            "AcmeHandle123",
            "RedditUser99",
            "partial_input",
            "Reverse chronological pulse secret",
            "Urgent pulse todo",
            "coverage_preamble",
            "needs_attention",
        ] {
            assert!(!digest.contains(forbidden), "{forbidden} leaked: {digest}");
        }
    }

    #[test]
    fn chronological_sorting_orders_across_facets_by_segment_span() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("facets/work");
        fs::create_dir_all(work.join("activities")).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let personal = root.path().join("facets/personal");
        fs::create_dir_all(personal.join("activities")).unwrap();
        fs::write(personal.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();

        fs::write(
            work.join("activities/20261019.jsonl"),
            [
                json!({"id": "act_afternoon", "title": "Afternoon standup", "segments": ["140000_600"]}),
                json!({"id": "act_unplaced", "title": "Unplaced task"}),
                json!({"id": "act_morning", "title": "Morning coding", "segments": ["090000_600"]}),
            ]
            .map(|r| format!("{r}\n"))
            .concat(),
        )
        .unwrap();
        fs::write(
            personal.join("activities/20261019.jsonl"),
            [
                json!({"id": "act_lunch", "title": "Lunch walk", "segments": ["120000_1800"]}),
                json!({"id": "act_early", "title": "Early coffee", "segments": ["073000_900"]}),
            ]
            .map(|r| format!("{r}\n"))
            .concat(),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let values = build_packet(
            "20261019",
            jiff::civil::date(2026, 10, 19),
            "test",
            &context,
        )
        .unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        let positions: Vec<usize> = [
            "Early coffee",
            "Morning coding",
            "Lunch walk",
            "Afternoon standup",
            "Unplaced task",
        ]
        .iter()
        .map(|label| {
            digest
                .find(label)
                .unwrap_or_else(|| panic!("missing {label}: {digest}"))
        })
        .collect();
        assert!(
            positions.windows(2).all(|w| w[0] < w[1]),
            "activities must sort chronologically across facets: {digest}"
        );
    }

    #[test]
    fn sentence_truncation_handles_agent_kinds_dotted_tokens_and_cjk() {
        let mut terminal = sample_activity("t1");
        terminal.activity_kind = "terminal".into();
        terminal.story_body = Some(
            "You fixed morning_briefing.rs in 2.0.126 and verified solstone.app. Your agent then ran cargo test and pushed.".into(),
        );
        assert_eq!(
            activity_summary(&terminal, true),
            "You fixed morning_briefing.rs in 2.0.126 and verified solstone.app."
        );

        let mut ai = sample_activity("ai1");
        ai.activity_kind = "ai_conversation".into();
        ai.story_body = Some("You asked your agent to audit v1.2 logs. It opened 14 files.".into());
        assert_eq!(
            activity_summary(&ai, true),
            "You asked your agent to audit v1.2 logs."
        );

        let mut social = sample_activity("s1");
        social.activity_kind = "social".into();
        social.story_body = Some(
            "You met Mina for lunch. You talked about summer travel. Later you walked home.".into(),
        );
        assert_eq!(
            activity_summary(&social, true),
            "You met Mina for lunch. You talked about summer travel."
        );

        let mut cjk = sample_activity("j1");
        cjk.activity_kind = "social".into();
        cjk.story_body =
            Some("友達と昼食を食べました。旅行の計画を話しました。その後買い物をしました。".into());
        assert_eq!(
            activity_summary(&cjk, true),
            "友達と昼食を食べました。旅行の計画を話しました。"
        );
    }

    #[test]
    fn placeholder_speakers_become_unnamed_voice_counts_without_mutating_disk() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let path = facet.join("activities/20261019.jsonl");
        let original = format!(
            "{}\n",
            json!({
                "id": "m1",
                "title": "Team sync",
                "segments": ["090000_600"],
                "participation": [
                    {"name": "Alice", "role": "attendee"},
                    {"name": "Speaker 2", "role": "attendee"},
                    {"name": "SPEAKER_01", "role": "attendee"},
                    {"entity_id": "speaker_3", "role": "heard"},
                    {"name": "Unknown speaker", "role": "heard"},
                ],
            })
        );
        fs::write(&path, &original).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let state = build_briefing_state_in(
            "20261019",
            jiff::civil::date(2026, 10, 19),
            "test",
            &context,
        );
        assert_eq!(state.activities.len(), 1);
        assert_eq!(state.activities[0].participants, vec!["Alice"]);
        assert_eq!(state.activities[0].unnamed_voices, 4);
        let digest = state.values["activity_digest"].as_str().unwrap();
        assert!(
            digest.contains("present: Alice + 4 unnamed voices"),
            "{digest}"
        );
        for placeholder in ["Speaker 2", "SPEAKER_01", "speaker_3", "Unknown speaker"] {
            assert!(
                !digest.contains(placeholder),
                "{placeholder} leaked: {digest}"
            );
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    /// A visible Ada and Sam, a hidden Bob and another hidden Sam in no facet,
    /// and one activity at work that names them in every way a record does.
    fn journal_naming_people() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let write = |path: &str, body: String| {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        for (id, name, aka, blocked) in [
            ("ada", "Ada Lark", json!(["Addie"]), false),
            ("sam", "Sam Rivera", json!([]), false),
            ("bob_finch", "Bob Finch", json!(["Finchy"]), true),
            ("other_sam", "Sam Rivera", json!([]), true),
        ] {
            let entity =
                json!({"id": id, "name": name, "type": "Person", "aka": aka, "blocked": blocked});
            write(&format!("entities/{id}/entity.json"), entity.to_string());
        }
        let merged =
            json!({"ids": {"rob": {"state": "merged", "successor": "bob_finch", "dir": "rob"}}});
        write("entities/retired.json", merged.to_string());
        write(
            "facets/work/facet.json",
            json!({"title": "Work"}).to_string(),
        );
        let quill = json!({"names": [{"name": "Quill", "hidden_at": "2026-01-02T03:04:05Z"}]});
        write("facets/work/hidden-names.json", quill.to_string());
        let activity = json!({
            "id": "m1", "title": "Team sync", "segments": ["090000_600"],
            "story": {"body": "You planned the launch and talked about Bea's draft."},
            "participation": [
                {"name": "Ada L.", "entity_id": "ada", "role": "attendee"},
                {"name": "Speaker 2", "entity_id": "ada", "role": "heard"},
                {"name": "Ada L.", "role": "mentioned"},
                {"name": "Speaker 3", "role": "heard"},
                {"entity_id": "speaker_4", "role": "heard"},
                {"name": "Sam Rivera", "role": "attendee"},
                {"name": "Bob Finch", "role": "attendee"},
                {"name": "Finchy", "role": "attendee"},
                {"entity_id": "bob_finch", "role": "heard"},
                {"name": "bob_finch", "role": "heard"},
                {"name": "Robbie", "entity_id": "rob", "role": "attendee"},
                {"name": "Quill", "role": "heard"},
            ],
        });
        write(
            "facets/work/activities/20261019.jsonl",
            format!("{activity}\n"),
        );
        root
    }

    fn digest(root: &Path) -> String {
        let context = ExecutionContext {
            journal: root.to_owned(),
        };
        let on = jiff::civil::date(2026, 10, 19);
        let state = build_briefing_state_in("20261019", on, "test", &context);
        state.values["activity_digest"].as_str().unwrap().to_owned()
    }

    #[test]
    fn the_model_reads_the_names_people_have_now_and_nobody_hidden() {
        let root = journal_naming_people();
        let digest = digest(root.path());
        assert!(
            digest.contains("present: Ada Lark, Sam Rivera + 2 unnamed voices"),
            "{digest}"
        );
        assert!(!digest.contains("mentioned only"), "{digest}");
        for hidden in [
            "Bob Finch",
            "Finchy",
            "bob_finch",
            "Robbie",
            "Quill",
            "Ada L.",
        ] {
            assert!(!digest.contains(hidden), "{hidden}: {digest}");
        }
    }

    #[test]
    fn someone_mentioned_under_the_name_written_down_is_named_as_they_are_now() {
        let root = journal_naming_people();
        let bea = json!({"id": "bea", "name": "Beatrice Moss", "type": "Person"});
        fs::create_dir_all(root.path().join("entities/bea")).unwrap();
        fs::write(
            root.path().join("entities/bea/entity.json"),
            bea.to_string(),
        )
        .unwrap();
        let path = root.path().join("facets/work/activities/20261019.jsonl");
        let mut activity: Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        activity["participation"] =
            json!([{"name": "Bea Moss", "entity_id": "bea", "role": "mentioned"}]);
        fs::write(&path, format!("{activity}\n")).unwrap();
        let digest = digest(root.path());
        assert!(
            digest.contains("mentioned only, not confirmed present: Beatrice Moss"),
            "{digest}"
        );
    }

    #[test]
    fn the_model_gets_no_names_while_nobody_can_say_who_is_hidden() {
        let root = journal_naming_people();
        // One facet's hidden names can't be read: whoever is linked still shows.
        fs::write(root.path().join("facets/work/hidden-names.json"), "{").unwrap();
        let some = digest(root.path());
        assert!(
            some.contains("present: Ada Lark + 2 unnamed voices"),
            "{some}"
        );
        assert!(!some.contains("Sam Rivera"), "{some}");
        // None of the entities can be read.
        fs::remove_dir_all(root.path().join("entities")).unwrap();
        fs::write(root.path().join("entities"), "not a folder").unwrap();
        let none = digest(root.path());
        assert!(none.contains("present: 3 unnamed voices"), "{none}");
        assert!(!none.contains("Ada"), "{none}");
    }

    #[test]
    fn mentioned_only_guard_uses_word_boundaries_and_excludes_attendees() {
        let mut act = sample_activity("m1");
        act.participants = vec!["Jamie".into()];
        act.mentioned = vec!["Al".into(), "Sarah Chen".into(), "Absent Person".into()];
        act.story_body =
            Some("You checked terminal logs with Jamie and also asked about Sarah's draft.".into());
        let rendered = render_digest_activity(&act, true);
        assert!(
            rendered.contains("mentioned only, not confirmed present: Sarah Chen"),
            "{rendered}"
        );
        assert!(
            !rendered.contains("mentioned only, not confirmed present: Al"),
            "{rendered}"
        );
        assert!(!rendered.contains("Absent Person"), "{rendered}");

        // Attendee who is also listed as mentioned stays only in present.
        let record = json!({
            "participation": [
                {"name": "Ada Lovelace", "role": "attendee"},
                {"name": "Ada Lovelace", "role": "mentioned"},
                {"name": "Perry Evans", "role": "mentioned"},
            ],
        });
        let root = tempfile::tempdir().unwrap();
        let people = ActivityPeople::load(root.path());
        let (participants, unnamed, mentioned, _) =
            extract_participation(record.as_object().unwrap(), "work", &people);
        assert_eq!(participants, vec!["Ada Lovelace"]);
        assert_eq!(unnamed, 0);
        assert_eq!(mentioned, vec!["Perry Evans"]);
    }

    #[test]
    fn same_stream_overlaps_cover_default_stream_playback_and_partial_playback_safety() {
        let root = tempfile::tempdir().unwrap();
        let day = "20261019";
        // Create default-stream segment directories so streamless records resolve to DEFAULT_STREAM.
        for seg in [
            "180000_300",
            "180500_300",
            "190000_300",
            "190500_300",
            "200000_300",
        ] {
            fs::create_dir_all(root.path().join(format!("chronicle/{day}/{seg}"))).unwrap();
        }
        let personal = root.path().join("facets/personal");
        let work = root.path().join("facets/work");
        fs::create_dir_all(personal.join("activities")).unwrap();
        fs::create_dir_all(work.join("activities")).unwrap();
        fs::write(personal.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        fs::write(
            personal.join(format!("activities/{day}.jsonl")),
            [
                // Whole-playback parent on streamless default stream.
                json!({
                    "id": "p_movie",
                    "title": "Watched spy thriller",
                    "segments": ["180000_300", "180500_300"],
                    "playback": true,
                    "story": {"body": "You listened to an espionage show."},
                }),
                // Partial-playback parent on streamless default stream.
                json!({
                    "id": "p_mixed",
                    "title": "Dinner with background clip",
                    "segments": ["190000_300", "190500_300"],
                    "playback": true,
                    "edits": [{
                        "actor": "owner:local",
                        "fields": ["playback"],
                        "stretch": {"id": "st1", "segments": ["190000_300"]},
                    }],
                    "story": {"body": "You ate dinner while a short clip played."},
                }),
                // Identical-segment sibling where work holds playback=true.
                json!({
                    "id": "p_same",
                    "title": "Listening to a podcast",
                    "segments": ["200000_300"],
                }),
            ]
            .map(|r| format!("{r}\n"))
            .concat(),
        )
        .unwrap();
        fs::write(
            work.join(format!("activities/{day}.jsonl")),
            [
                json!({
                    "id": "w_spy_slice",
                    "title": "Spy plot detail",
                    "segments": ["180500_300"],
                }),
                json!({
                    "id": "w_mixed_slice",
                    "title": "Real dinner chat",
                    "segments": ["190500_300"],
                }),
                json!({
                    "id": "w_same",
                    "title": "Tech podcast",
                    "segments": ["200000_300"],
                    "playback": true,
                }),
            ]
            .map(|r| format!("{r}\n"))
            .concat(),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let state = build_briefing_state_in(day, jiff::civil::date(2026, 10, 19), "test", &context);
        let by_id = |id: &str| state.activities.iter().find(|a| a.id == id).unwrap();

        let spy = by_id("w_spy_slice");
        assert!(
            spy.playback && !spy.playback_part,
            "inherits whole playback from enclosing parent"
        );
        assert!(
            spy.enclosed_by
                .as_deref()
                .is_some_and(|s| s.contains("within 6:00pm–6:10pm Personal on same stream")),
            "{:?}",
            spy.enclosed_by
        );

        let mixed = by_id("w_mixed_slice");
        assert!(
            !mixed.playback,
            "partial playback on enclosing parent must NOT force whole playback onto subset"
        );
        assert!(mixed.enclosed_by.is_some());

        // Identical segments propagate playback symmetrically even when the later item carried it.
        assert!(by_id("p_same").playback && !by_id("p_same").playback_part);
        assert!(by_id("w_same").same_moment_as.is_some());
    }

    #[test]
    fn digest_scrubs_speaker_placeholders_suppresses_whole_playback_plots_and_groups_day_periods() {
        assert_eq!(
            scrub_placeholder_speakers(
                "You met Speaker 2 and SPEAKER_01's friend, plus an unknown speaker about a Bluetooth speaker and an unknown bug."
            ),
            "You met someone and someone's friend, plus an someone about a Bluetooth speaker and an unknown bug."
        );
        assert_eq!(
            scrub_placeholder_speakers("Speaker 2's home lab had a colleague nearby."),
            "someone's home lab had a colleague nearby."
        );
        // Placeholders adjacent to newlines, tabs, or repeated spaces must also scrub.
        assert_eq!(
            scrub_placeholder_speakers("You met on a call.\n\nSpeaker 2 shared slides."),
            "You met on a call.\n\nsomeone shared slides."
        );
        assert_eq!(
            scrub_placeholder_speakers("You met on a call.\nSPEAKER_01 shared slides."),
            "You met on a call.\nsomeone shared slides."
        );
        assert_eq!(
            scrub_placeholder_speakers("You met Speaker 2\nThey left."),
            "You met someone\nThey left."
        );
        assert_eq!(
            scrub_placeholder_speakers("Speaker  2\tand\tSpeaker3 spoke."),
            "someone\tand\tsomeone spoke."
        );
        assert_eq!(
            scrub_placeholder_speakers("Talked about a Speaker\n2 minutes later."),
            "Talked about a Speaker\n2 minutes later."
        );

        let mut morning = sample_activity("a1");
        morning.span = Some((9 * 3600, 9 * 3600 + 1800));
        morning.story_body = Some("You talked with Speaker 2 about travel.".into());

        let mut evening_show = sample_activity("a2");
        evening_show.span = Some((20 * 3600, 21 * 3600));
        evening_show.title = Some("Watched evening drama".into());
        evening_show.playback = true;
        evening_show.story_body =
            Some("You watched a show where Dr. Frost investigated a hospital conspiracy.".into());

        assert!(morning.renders_story());
        assert!(!evening_show.renders_story());

        let rendered = render_digest_activities(
            &[morning.clone(), evening_show.clone()],
            &[Kept::Whole, Kept::Whole],
        );
        assert!(rendered.contains("### Morning"), "{rendered}");
        assert!(rendered.contains("### Evening"), "{rendered}");
        assert!(
            rendered.contains("You talked with someone about travel."),
            "{rendered}"
        );
        assert!(!rendered.contains("Speaker 2"), "{rendered}");
        assert!(rendered.contains("Watched evening drama"), "{rendered}");
        assert!(!rendered.contains("Dr. Frost"), "{rendered}");

        // Suppressed whole-playback stories are excluded from read_counts and cut().
        let playback_state = MorningBriefingPreState {
            values: Map::new(),
            activities: vec![morning, evening_show],
            initial_gaps: vec![],
            gap_reasons: Some(vec![]),
            read_activities: Some(2),
            read_stories: Some(1),
            language: None,
            counts: Value::Null,
            generated: "2026-10-20T07:00:00".into(),
            model: "local/qwen3.5-4b".into(),
        };
        let mut input = BriefingInput::new(&Map::new(), &playback_state);
        assert_eq!(input.read_counts(&playback_state), (2, 1));
        assert!(input.cut(&playback_state));
        assert_eq!(input.kept, vec![Kept::WithoutStory, Kept::Whole]);
        assert_eq!(input.read_counts(&playback_state), (2, 0));
        // Next cut drops a whole activity rather than wasting a WithoutStory step
        // on the suppressed playback story.
        assert!(input.cut(&playback_state));
        assert!(input.kept.contains(&Kept::LeftOut));
    }

    #[test]
    fn nested_three_level_overlap_inherits_whole_activity_playback_from_middle_superset() {
        let mut outer = sample_activity("outer");
        outer.facet = "work".into();
        outer.facet_title = "Work".into();
        outer.stream = "watch".into();
        outer.segments = vec!["s1".into(), "s2".into(), "s3".into()];

        let mut mid_playback = sample_activity("mid_playback");
        mid_playback.facet = "personal".into();
        mid_playback.facet_title = "Personal".into();
        mid_playback.stream = "watch".into();
        mid_playback.segments = vec!["s1".into(), "s2".into()];
        mid_playback.playback = true;

        let mut inner = sample_activity("inner");
        inner.facet = "other".into();
        inner.facet_title = "Other".into();
        inner.stream = "watch".into();
        inner.segments = vec!["s1".into()];

        let mut acts = vec![outer, mid_playback, inner];
        annotate_same_stream_overlaps(&mut acts);
        let inner_after = acts.iter().find(|a| a.id == "inner").unwrap();
        assert!(inner_after.enclosed_by.is_some());
        assert!(
            inner_after.playback && !inner_after.playback_part,
            "inner subset must inherit whole-activity playback from middle superset"
        );
    }

    #[test]
    fn smart_cutting_drops_enclosed_and_short_items_before_starving_later_facets() {
        let mut enclosed_short = sample_activity("enclosed");
        enclosed_short.facet = "a_first".into();
        enclosed_short.facet_title = "First".into();
        enclosed_short.span = Some((3600, 3900));
        enclosed_short.enclosed_by = Some("within 1:00am–2:00am Parent".into());
        enclosed_short.story_body = Some("Short enclosed story.".into());

        let mut major_late = sample_activity("major_late");
        major_late.facet = "z_last".into();
        major_late.facet_title = "Last".into();
        major_late.span = Some((36000, 43200));
        major_late.story_body = Some("Two hour important session.".into());

        let state = MorningBriefingPreState {
            values: Map::new(),
            activities: vec![enclosed_short, major_late],
            initial_gaps: vec![],
            gap_reasons: Some(vec![]),
            read_activities: Some(2),
            read_stories: Some(2),
            language: None,
            counts: Value::Null,
            generated: "2026-10-20T07:00:00".into(),
            model: "test".into(),
        };
        let mut input = BriefingInput::new(&Map::new(), &state);
        assert!(input.cut(&state));
        assert_eq!(input.kept, [Kept::WithoutStory, Kept::Whole]);
        assert!(input.cut(&state));
        assert_eq!(input.kept, [Kept::WithoutStory, Kept::WithoutStory]);
        assert!(input.cut(&state));
        assert_eq!(input.kept, [Kept::LeftOut, Kept::WithoutStory]);
        assert_eq!(input.read_counts(&state), (1, 0));
    }

    #[test]
    fn a_day_with_hundreds_of_activities_fits_the_floor() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let records = (0..200)
            .map(|i| {
                json!({
                    "id": format!("20261019_activity_{i:04}"),
                    "title": format!("Activity {i}, a long activity title"),
                    "segments": [format!("{:02}{:02}00_60", (i / 60) % 24, i % 60)],
                })
                .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(facet.join("activities/20261019.jsonl"), records).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        // Every cut counts the text again, so the schema takes up most of the floor.
        let most_of_the_floor = " word".repeat(25_000);
        let mut prepared = PreparedTalent::new(
            "morning_briefing".into(),
            Map::from_iter([
                ("day".into(), json!("20261019")),
                ("max_output_tokens".into(), json!(2560)),
                (
                    "json_schema".into(),
                    json!({"type": "object", "description": most_of_the_floor}),
                ),
                ("prompt".into(), json!("Prompt with $activity_digest")),
            ]),
        );
        let state = build(&mut prepared, &context).unwrap();
        apply_prompt_override(&mut prepared, &state).unwrap();

        let input = prepared.briefing.as_ref().unwrap();
        assert!(
            input
                .gaps
                .iter()
                .any(|gap| matches!(gap, Gap::Activities { count } if *count >= 10)),
            "expected omitted activities gap: {:?}",
            input.gaps
        );
    }

    #[test]
    fn test_oversize_story_clipping() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let huge_story = " word".repeat(35000);
        let record1 = json!({
            "id": "act_huge",
            "title": "First Huge Activity",
            "segments": ["090000_300"],
            "story": {"body": huge_story},
        });
        let record2 = json!({
            "id": "act_small",
            "title": "Second Activity",
            "segments": ["100000_3600"],
            "story": {"body": "short story content"},
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record1}\n{record2}\n"),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let mut prepared = PreparedTalent::new(
            "morning_briefing".into(),
            Map::from_iter([
                ("day".into(), json!("20261019")),
                ("max_output_tokens".into(), json!(1024)),
                ("json_schema".into(), json!({"type": "object"})),
                ("prompt".into(), json!("Prompt with $activity_digest")),
                ("_daily_location_text".into(), json!("Denver, Colorado")),
            ]),
        );
        let state = build(&mut prepared, &context).unwrap();
        apply_prompt_override(&mut prepared, &state).unwrap();

        let prompt = prepared.config["prompt"].as_str().unwrap();
        let schema_str = serde_json::to_string(&prepared.config["json_schema"]).unwrap();
        let budget = solstone_core_local::generate::compute_input_budget(
            1024,
            solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
        );
        let total_tokens: u32 = crate::model_text_parts(&prepared.config)
            .iter()
            .map(|part| solstone_core_tokens::count(part))
            .sum::<u32>()
            + solstone_core_tokens::count(&schema_str);
        assert!(total_tokens <= budget);
        assert!(!prompt.contains(&huge_story[..100]));
        assert!(prompt.contains("short story content"), "{prompt}");
    }

    #[test]
    fn test_non_digest_remainder_cannot_fit_returns_budget_error() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let huge_instruction = " x".repeat(50_000);
        let mut prepared = PreparedTalent::new(
            "morning_briefing".into(),
            Map::from_iter([
                ("day".into(), json!("20261019")),
                ("max_output_tokens".into(), json!(1024)),
                ("json_schema".into(), json!({"type": "object"})),
                ("user_instruction".into(), json!(huge_instruction)),
                ("prompt".into(), json!("Short prompt")),
            ]),
        );
        let state = build(&mut prepared, &context).unwrap();
        let result = apply_prompt_override(&mut prepared, &state);
        assert!(result.is_err());
        assert!(result.unwrap_err().detail.contains("floor input budget"));
    }

    #[test]
    fn an_activity_carries_the_meeting_it_ran_during_as_scheduled_not_attended() {
        let mut act = sample_activity("act");
        act.title = Some("Talked through the mocks".into());
        act.scheduled = vec![describe_scheduled(&json!({
            "title": "design review", "start": "10:00", "end": "11:00",
            "people": ["Alex Rivera", "Dana Ortiz"],
        }))];
        let rendered = render_digest_activity(&act, false);
        for part in ["scheduled", "10:00", "11:00", "Alex Rivera", "Dana Ortiz"] {
            assert!(rendered.contains(part), "{rendered}");
        }
        assert!(!rendered.contains("present:"), "{rendered}");
    }

    #[test]
    fn trashed_entity_is_hidden_in_morning_briefing_and_restored_on_untrash() {
        let root = tempfile::tempdir().unwrap();
        let entities = root.path().join("entities");
        std::fs::create_dir_all(entities.join("ada")).unwrap();
        std::fs::write(
            entities.join("ada/entity.json"),
            r#"{"id":"ada","name":"Ada Lovelace","type":"Person"}"#,
        )
        .unwrap();
        std::fs::write(
            entities.join("retired.json"),
            r#"{"ids":{"trashed_p":{"state":"deleted","dir":"trashed_p","name":"Trashed Person"}}}"#,
        )
        .unwrap();
        let record = json!({
            "participation": [
                {"name": "Ada Lovelace", "entity_id": "ada", "role": "attendee"},
                {"name": "Trashed Person", "entity_id": "trashed_p", "role": "attendee"},
                {"name": "Anne", "entity_id": "anne", "role": "heard"},
            ],
        });
        let people = ActivityPeople::load(root.path());
        assert_eq!(
            extract_participation(record.as_object().unwrap(), "work", &people).0,
            vec!["Ada Lovelace", "Anne"]
        );

        std::fs::create_dir_all(entities.join("trashed_p")).unwrap();
        std::fs::write(
            entities.join("trashed_p/entity.json"),
            r#"{"id":"trashed_p","name":"Trashed Person","type":"Person"}"#,
        )
        .unwrap();
        let restored = ActivityPeople::load(root.path());
        assert_eq!(
            extract_participation(record.as_object().unwrap(), "work", &restored).0,
            vec!["Ada Lovelace", "Trashed Person", "Anne"]
        );
    }

    #[test]
    fn malformed_and_missing_id_jsonl_records_gaps_in_state_without_leaking_to_prompt() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("facets/work");
        fs::create_dir_all(work.join("activities")).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        fs::write(
            work.join("activities/20261019.jsonl"),
            format!(
                "{}\nnot-json\n{}\n",
                json!({"id": "act_valid", "title": "Valid Plan"}),
                json!({"title": "missing id row"}),
            ),
        )
        .unwrap();

        let personal = root.path().join("facets/personal");
        fs::create_dir_all(personal.join("activities")).unwrap();
        fs::write(personal.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
        fs::write(personal.join("activities/20261019.jsonl"), [0xff, 0xff]).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let state = build_briefing_state_in(
            "20261019",
            jiff::civil::date(2026, 10, 19),
            "test",
            &context,
        );
        let digest = state.values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("Valid Plan"), "{digest}");
        assert!(!digest.contains("missing id row"), "{digest}");
        let gaps = state.gap_reasons.unwrap();
        assert!(gaps.contains(&Gap::UnreadableLine {
            facet: "Work".into()
        }));
        assert!(gaps.contains(&Gap::MissingId {
            facet: "Work".into()
        }));
        assert!(gaps.contains(&Gap::UnreadableFile {
            facet: "Personal".into()
        }));
    }

    #[test]
    fn test_news_file_independence() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::create_dir_all(facet.join("news")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let record = json!({
            "id": "act_1",
            "title": "Initial Title",
            "story": {"body": "Initial Story Body"}
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();
        fs::write(facet.join("news/20261019.md"), "Initial News File Content").unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values1 = build_packet("20261019", date, "test", &context).unwrap();
        fs::write(
            facet.join("news/20261019.md"),
            "Completely Different News Content",
        )
        .unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        assert_eq!(values1, values2);
        assert!(
            !values1["activity_digest"]
                .as_str()
                .unwrap()
                .contains("News")
        );
    }

    #[test]
    fn the_owners_word_and_a_recording_reach_the_summary_as_theirs() {
        let make = |details: Option<&str>, playback: bool, playback_part: bool| {
            let mut act = sample_activity("act");
            act.title = Some("Run-through".into());
            act.details = details.map(str::to_owned);
            act.playback = playback;
            act.playback_part = playback_part;
            act
        };
        let told = render_digest_activity(&make(Some("I gave the overview."), false, false), false);
        assert!(told.contains(
            "what you told the journal about it (what actually happened): You gave the overview."
        ));
        let whole = render_digest_activity(&make(None, true, false), false);
        assert!(
            whole.contains("recording/video you watched or listened to; no one in it was with you")
        );
        let part = render_digest_activity(&make(None, true, true), false);
        assert!(part.contains(
            "part of it was recording/video you watched or listened to; no one in it was with you"
        ));
        assert!(!render_digest_activity(&make(None, false, false), false).contains("recording"));
    }

    #[test]
    fn morning_briefing_omits_streamless_named_stream_tombstoned_activity_and_keeps_live_sibling() {
        let root = tempfile::tempdir().unwrap();
        let day = "20261019";
        fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{day}/phone/090000_300")),
        )
        .unwrap();
        fs::create_dir_all(
            root.path()
                .join(format!("chronicle/{day}/phone/090500_300")),
        )
        .unwrap();
        fs::write(
            root.path()
                .join(format!("chronicle/{day}/phone/090500_300/tombstone.json")),
            b"{}",
        )
        .unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let kept = json!({
            "id": "act_kept",
            "title": "Surviving Streamless Title",
            "segments": ["090000_300"],
            "story": {"body": "Surviving story body"}
        });
        let gone = json!({
            "id": "act_gone",
            "title": "Deleted Streamless Secret",
            "segments": ["090000_300", "090500_300"],
            "story": {"body": "Deleted secret body"}
        });
        fs::write(
            facet.join(format!("activities/{day}.jsonl")),
            format!("{kept}\n{gone}\n"),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let values = build_packet(day, jiff::civil::date(2026, 10, 19), "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("Surviving story body"), "{digest}");
        assert!(!digest.contains("Deleted Streamless Secret"), "{digest}");
        assert!(!digest.contains("Deleted secret body"), "{digest}");
    }
}
