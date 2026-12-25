// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Morning-briefing pre-hook.

use std::borrow::Cow;

use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::{Map, Value, json};
use solstone_core_facets::{load_activity_records, read_facet_declaration};
use solstone_core_home::{
    HomeContext,
    briefing::BriefingDates,
    readers::{enabled_facet_names, read_latest},
};
use solstone_core_window_catalog::{self as copy, ENGLISH};

use crate::contract::{GateDecision, PrePostState};
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DigestActivity {
    pub facet: String,
    pub day: String,
    pub id: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub target_date: Option<String>,
    pub duration: Option<Value>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub details: Option<String>,
    /// Who attended. People an activity only mentions are left out, so the
    /// briefing is never told they were there.
    pub participants: Vec<String>,
    pub entities: Vec<String>,
    pub source_limitation: bool,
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
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MorningBriefingPreState {
    pub values: Map<String, Value>,
    pub activities: Vec<DigestActivity>,
    pub initial_gaps: Vec<String>,
    /// Authoritative preparation reasons. The English in the prompt and in
    /// older frozen packets remains readable without this additive field.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_gap_reasons"
    )]
    pub(crate) gap_reasons: Option<Vec<Gap>>,
    /// The language the briefing is written in, when it isn't English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) language: Option<String>,

    pub counts: Value,
    pub generated: String,
    pub model: String,
}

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
        prepared.skip_locale(),
        &day,
        analysis_day,
        configured_model(&prepared.config),
        context,
    )
    .map_err(|error| RuntimeOutcome::Skipped {
        stage: "morning_briefing".into(),
        talent: prepared.name.clone(),
        reason: solstone_core_cli_copy::display_for(
            prepared.skip_locale(),
            "journal.cli.talent.hook.briefing.failed",
            [("error", &(error))],
        ),
    })?;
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

/// How much of one activity the briefing is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kept {
    Whole,
    WithoutStory,
    LeftOut,
}

/// What of the day the briefing's request holds so far, and the request's text
/// from before the day was written into it. It stays beside the request until
/// that is frozen, so every cut writes the text again and nothing edits it.
#[derive(Clone, Debug)]
pub(crate) struct BriefingInput {
    template: Map<String, Value>,
    /// One for each of the day's activities, in their order.
    pub(crate) kept: Vec<Kept>,
    /// What the request says is missing, as last written.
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

    /// Make the next cut: the last story still in, or the last activity once
    /// every story is out. False when nothing is left to cut.
    pub(crate) fn cut(&mut self, briefing: &MorningBriefingPreState) -> bool {
        let mut last_first = (0..self.kept.len()).rev();
        if let Some(i) = last_first
            .clone()
            .find(|&i| self.kept[i] == Kept::Whole && briefing.activities[i].story_body.is_some())
        {
            self.kept[i] = Kept::WithoutStory;
        } else if let Some(i) = last_first.find(|&i| self.kept[i] != Kept::LeftOut) {
            self.kept[i] = Kept::LeftOut;
        } else {
            return false;
        }
        true
    }

    /// Write what is kept of the day into the request, which says that
    /// `places` of the day's location entries are left out.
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
        let metadata = Value::String(render_metadata(
            &briefing.generated,
            &briefing.counts,
            briefing.language(),
            &self.gaps,
        ));
        let mut values = briefing.values.clone();
        values.insert(
            "activity_digest".into(),
            Value::String(render_digest_activities(&briefing.activities, &self.kept)),
        );
        values.insert("briefing_metadata".into(), metadata.clone());
        config.extend(self.template.clone());
        apply_template_vars(config, &values);
        config.insert("briefing_metadata".into(), metadata);
    }
}

/// What every briefing's request calls its model. The configured name would
/// make the request longer for some backends than others, and near the limit a
/// longer request loses a story.
const REQUEST_MODEL: &str = "solstone";
/// The longest model name the briefing's schema allows.
const MODEL_CHARS: usize = 120;

fn configured_model(config: &Map<String, Value>) -> &str {
    config
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
}

/// The briefing's reply, naming the model its request was prepared for in
/// place of [`REQUEST_MODEL`]. A request frozen with the real name in it
/// doesn't carry that word, and its reply stands as it came.
pub(crate) fn name_model<'a>(reply: &'a str, prepared: &PreparedTalent) -> Cow<'a, str> {
    let asked = prepared
        .config
        .get("briefing_metadata")
        .and_then(Value::as_str)
        .and_then(|metadata| serde_json::from_str::<Value>(metadata).ok());
    if asked.is_none_or(|metadata| metadata["model"] != REQUEST_MODEL) {
        return Cow::Borrowed(reply);
    }
    let Ok(mut briefing) = serde_json::from_str::<Value>(reply) else {
        return Cow::Borrowed(reply);
    };
    let Some(metadata) = briefing.get_mut("metadata").and_then(Value::as_object_mut) else {
        return Cow::Borrowed(reply);
    };
    let name = configured_model(&prepared.config)
        .chars()
        .take(MODEL_CHARS)
        .collect();
    metadata.insert("model".into(), Value::String(name));
    Cow::Owned(briefing.to_string())
}

/// The metadata the briefing is asked to copy into its reply.
fn render_metadata(generated: &str, counts: &Value, language: &str, gaps: &[Gap]) -> String {
    let metadata = json!({
        "generated": generated,
        "model": REQUEST_MODEL,
        "sources": counts,
        "gaps": gap_labels(gaps),
        "coverage_preamble": coverage_preamble(language, gaps),
    });
    format!("{metadata:#}")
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

#[cfg(test)]
fn build_packet(
    day: &str,
    analysis_day: Date,
    model: &str,
    context: &ExecutionContext,
) -> Result<Map<String, Value>, String> {
    let state = build_briefing_state_in(
        solstone_core_cli_copy::ENGLISH,
        day,
        analysis_day,
        model,
        context,
    )?;
    Ok(state.values)
}

fn build_briefing_state_in(
    locale: &str,
    day: &str,
    analysis_day: Date,
    model: &str,
    context: &ExecutionContext,
) -> Result<MorningBriefingPreState, String> {
    let dates = BriefingDates::for_analysis(analysis_day).ok_or_else(|| {
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.hook.briefing.date.overflow",
            &[],
        )
    })?;
    let presentation_day = solstone_core_time::day_key(dates.presentation);
    let mut gaps = Vec::new();
    let home = HomeContext::new(&context.journal, Timestamp::now());
    let facets = enabled_facet_names(&home)
        .into_iter()
        .map(|name| {
            let title = read_facet_declaration(&context.journal, &name)
                .ok()
                .flatten()
                .map_or_else(|| name.clone(), |declaration| declaration.title);
            (name, title)
        })
        .collect::<Vec<_>>();
    if facets.is_empty() {
        gaps.push(Gap::Facets);
    }

    let digest_activities = load_digest_activities(&facets, day, context, &mut gaps);

    let pulse = read_pulse(&home, day, &mut gaps);
    let counts = json!({"segments": 0});
    let generated = generated_stamp(&home);
    let language = solstone_core_journal_config::read_output_language(&context.journal);
    let metadata = render_metadata(&generated, &counts, language.unwrap_or(ENGLISH), &gaps);
    let whole = vec![Kept::Whole; digest_activities.len()];
    let values = Map::from_iter([
        (
            "briefing_analysis_day".into(),
            Value::String(day.to_owned()),
        ),
        (
            "briefing_presentation_day".into(),
            Value::String(presentation_day),
        ),
        ("briefing_metadata".into(), Value::String(metadata)),
        (
            "active_facets".into(),
            Value::String(render_facets(&facets)),
        ),
        (
            "activity_digest".into(),
            Value::String(render_digest_activities(&digest_activities, &whole)),
        ),
        (
            "pulse_surface".into(),
            Value::String(if pulse.is_empty() {
                "(missing)".into()
            } else {
                pulse
            }),
        ),
    ]);
    Ok(MorningBriefingPreState {
        values,
        activities: digest_activities,
        initial_gaps: gap_labels(&gaps),
        gap_reasons: Some(gaps),
        language: language.map(str::to_owned),
        counts,
        generated,
        model: model.to_owned(),
    })
}

fn load_digest_activities(
    facets: &[(String, String)],
    day: &str,
    context: &ExecutionContext,
    gaps: &mut Vec<Gap>,
) -> Vec<DigestActivity> {
    let mut activities = Vec::new();
    let calendar = solstone_core_facets::calendar_on_day(&context.journal, day);
    let hidden_entities = solstone_core_entity::hidden_participation_entity_ids(&context.journal);
    let mut gone_segments = solstone_core_segment::GoneSegments::new(&context.journal, day);
    for (facet_idx, (facet, title)) in facets.iter().enumerate() {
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
                            facet: title.clone(),
                        });
                    }
                }
                let mut has_unusable_id = false;
                // Thinking's reading of a Strava workout is body data: no
                // briefing reads it, as its day's evidence doesn't count it.
                // A record naming a recording that went to the trash is being
                // made again from what remains: until it is, nothing of it.
                for record in records
                    .into_iter()
                    .filter(|record| !solstone_core_format::content::is_strava_reading(record))
                    .filter(|record| !gone_segments.record_names_gone_segment(record))
                {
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
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let description = record
                        .get("description")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    // A correction made on another activity over only part of
                    // this one's time says so, here as where it is written.
                    let partial = |field: &str| {
                        solstone_core_facets::stretch::correction_segments(&record, field).is_some()
                    };
                    let details = record
                        .get("details")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(|details| {
                            if partial("details") {
                                format!("(about part of this activity) {details}")
                            } else {
                                details.to_owned()
                            }
                        });
                    let start = record
                        .get("start")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let end = record
                        .get("end")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let target_date = record
                        .get("target_date")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let duration = record.get("duration").cloned().filter(|v| !v.is_null());
                    let participants = attendee_names(&record, &hidden_entities);
                    let entities = record
                        .get("active_entities")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .filter(|v| !v.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>();
                    let story_body = record
                        .get("story")
                        .and_then(|s| s.get("body"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let source_limitation = record
                        .get("story")
                        .and_then(Value::as_object)
                        .is_some_and(|story| {
                            story
                                .get("body")
                                .and_then(Value::as_str)
                                .is_some_and(|b| !b.is_empty())
                                && story
                                    .get("partial_input")
                                    .and_then(Value::as_object)
                                    .is_some()
                        });

                    let scheduled = solstone_core_facets::activity_span(&record)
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
                            day: day.to_owned(),
                            id,
                            start,
                            end,
                            target_date,
                            duration,
                            title,
                            description,
                            details,
                            participants,
                            entities,
                            source_limitation,
                            story_body,
                            scheduled,
                            playback: record.get("playback") == Some(&Value::Bool(true)),
                            playback_part: partial("playback"),
                        },
                    ));
                }
                if has_unusable_id {
                    gaps.push(Gap::MissingId {
                        facet: title.clone(),
                    });
                }
            }
            Err(error) => {
                log::warn!("morning briefing: activities for {facet} {day} unreadable: {error}");
                gaps.push(Gap::UnreadableFile {
                    facet: title.clone(),
                });
            }
        }
    }
    activities.sort_by(|(idx_a, act_a), (idx_b, act_b)| {
        idx_a
            .cmp(idx_b)
            .then_with(|| match (&act_a.start, &act_b.start) {
                (Some(sa), Some(sb)) => sa.cmp(sb),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
            .then_with(|| act_a.id.cmp(&act_b.id))
    });
    activities.into_iter().map(|(_, act)| act).collect()
}

/// The names of an activity's attendees, excluding hidden/deleted/non-person entities.
fn attendee_names(
    record: &Map<String, Value>,
    hidden_entities: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    record
        .get("participation")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter(|entry| {
            matches!(
                entry.get("role").and_then(Value::as_str),
                Some("attendee" | "heard")
            )
        })
        .filter(|entry| {
            !entry
                .get("entity_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .is_some_and(|id| hidden_entities.contains(id))
        })
        .map(|entry| string_or(entry.get("name").or_else(|| entry.get("entity_id")), ""))
        .filter(|v| !v.is_empty())
        .collect()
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

/// A Story's first sentence when it opens on who acted, the owner ("You ...")
/// or the owner's agent ("Your agent ..."). An activity's title and description
/// leave the actor out, and the briefing copied them as the owner's own acts,
/// so this sentence heads the activity in their place. `None` for any other
/// opening, such as a transcript-style Story, which keeps the title.
fn story_opening(body: &str) -> Option<&str> {
    let body = body.trim_start();
    if !(body.starts_with("You ") || body.starts_with("Your ")) {
        return None;
    }
    let end = body
        .char_indices()
        .find(|&(i, c)| {
            c.is_control()
                || (matches!(c, '.' | '!' | '?')
                    && body[i + c.len_utf8()..]
                        .chars()
                        .next()
                        .is_none_or(char::is_whitespace))
        })
        .map_or(body.len(), |(i, c)| i + c.len_utf8());
    Some(body[..end].trim()).filter(|first| !first.is_empty())
}

fn render_digest_activity(act: &DigestActivity, include_story: bool) -> String {
    let mut lines = Vec::new();
    let story_lead = act
        .story_body
        .as_deref()
        .filter(|_| include_story)
        .and_then(story_opening);
    let title_line = match (story_lead, &act.title) {
        (Some(lead), _) => format!("### {lead}"),
        (None, Some(title)) => format!("### {title}"),
        (None, None) => "### Untitled activity".to_string(),
    };
    lines.push(title_line);
    lines.push(format!("- id: {}", act.id));
    lines.push(format!(
        "- source: sol://facets/{}/activities/{}#{}",
        act.facet, act.day, act.id
    ));
    if let Some(ref start) = act.start {
        lines.push(format!("- start: {start}"));
    }
    if let Some(ref end) = act.end {
        lines.push(format!("- end: {end}"));
    }
    if let Some(ref target_date) = act.target_date {
        lines.push(format!("- target_date: {target_date}"));
    }
    if let Some(ref dur) = act.duration {
        lines.push(format!("- duration: {dur}"));
    }
    if let Some(ref desc) = act.description
        && story_lead.is_none()
    {
        lines.push(format!("- description: {desc}"));
    }
    // The owner's own word on the activity outranks everything else here.
    if let Some(ref det) = act.details {
        lines.push(format!(
            "- what you told the journal about it, which is what happened: {}",
            crate::prompt_context::as_you(det)
        ));
    }
    if act.playback {
        let part = if act.playback_part {
            "part of it was "
        } else {
            ""
        };
        lines.push(format!(
            "- {part}a recording or video you watched or listened to; no one in it was with you"
        ));
    }
    if !act.participants.is_empty() {
        lines.push(format!("- participants: {}", act.participants.join(", ")));
    }
    for scheduled in &act.scheduled {
        lines.push(format!(
            "- on the owner's calendar then (scheduled, not who attended): {scheduled}"
        ));
    }
    if !act.entities.is_empty() {
        lines.push(format!("- entities: {}", act.entities.join(", ")));
    }
    if act.source_limitation {
        lines.push("source_limitation: partial_input".to_string());
    }
    if include_story && let Some(ref body) = act.story_body {
        lines.push(format!("Story:\n{body}"));
    }
    lines.join("\n")
}

fn render_digest_activities(activities: &[DigestActivity], kept: &[Kept]) -> String {
    let items = activities
        .iter()
        .zip(kept)
        .filter(|(_, kept)| **kept != Kept::LeftOut)
        .map(|(activity, kept)| render_digest_activity(activity, *kept == Kept::Whole))
        .collect::<Vec<_>>();
    if items.is_empty() {
        "(none)".to_string()
    } else {
        items.join("\n\n")
    }
}

/// When the briefing was prepared, as a wall time on the journal's clock; home
/// shows its hour and minute as written.
fn generated_stamp(home: &HomeContext) -> String {
    home.now_local().strftime("%Y-%m-%dT%H:%M:%S").to_string()
}

fn read_pulse(home: &HomeContext, day: &str, gaps: &mut Vec<Gap>) -> String {
    // A pulse is never made again: on a day that lost a recording to the
    // trash, or the day after it, it may still say what that recording held.
    let before = solstone_core_time::parse_day(day)
        .and_then(|date| date.yesterday().ok())
        .map(solstone_core_time::day_key);
    if solstone_core_segment::day_has_tombstone(&home.journal_root, day)
        || before.is_some_and(|before| {
            solstone_core_segment::day_has_tombstone(&home.journal_root, &before)
        })
    {
        gaps.push(Gap::Pulse);
        return String::new();
    }
    let Some(record) = read_latest(home, day, "pulse", 0) else {
        gaps.push(Gap::Pulse);
        return String::new();
    };
    let mut parts = Vec::new();
    if let Some(details) = record
        .get("full_details")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        parts.push(details.to_owned());
    }
    let needs = record
        .get("needs_you")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|value| value.to_string().trim_matches('"').trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    if !needs.is_empty() {
        parts.push(format!(
            "Needs you:\n{}",
            needs
                .iter()
                .map(|value| format!("- {value}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let value = parts.join("\n\n");
    if value.is_empty() {
        gaps.push(Gap::Pulse);
    }
    value
}

fn render_facets(facets: &[(String, String)]) -> String {
    if facets.is_empty() {
        "(none)".into()
    } else {
        facets
            .iter()
            .map(|(name, title)| format!("- {name}: {title}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Gap {
    Facets,
    Pulse,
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
    // Thawing an existing packet uses the frozen prompt. An unfamiliar
    // display field must never prevent the worker from running it.
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

impl MorningBriefingPreState {
    fn language(&self) -> &str {
        self.language.as_deref().unwrap_or(ENGLISH)
    }
}

impl Gap {
    /// The model's words for it, always in English.
    pub(crate) fn label(&self) -> String {
        self.label_in(ENGLISH)
    }

    fn label_in(&self, language: &str) -> String {
        match self {
            Self::Facets => copy::text(language, "journal.window.briefing.gap.facets"),
            Self::Pulse => copy::text(language, "journal.window.briefing.gap.pulse"),
            Self::UnreadableLine { facet } => copy::strings(
                language,
                "journal.window.briefing.gap.line",
                [("facet", facet)],
            ),
            Self::MissingId { facet } => copy::strings(
                language,
                "journal.window.briefing.gap.id",
                [("facet", facet)],
            ),
            Self::UnreadableFile { facet } => copy::strings(
                language,
                "journal.window.briefing.gap.file",
                [("facet", facet)],
            ),
            Self::Activities { count } => counted(
                language,
                "journal.window.briefing.gap.activities",
                *count as i64,
            ),
            Self::Stories { count } => counted(
                language,
                "journal.window.briefing.gap.stories",
                *count as i64,
            ),
            Self::Location { count } => counted(
                language,
                "journal.window.briefing.gap.location",
                i64::from(*count),
            ),
        }
    }
}

fn counted(language: &str, id: &str, count: i64) -> String {
    copy::render(language, id, &[("count", copy::Value::Cardinal(count))])
}

fn gap_labels(gaps: &[Gap]) -> Vec<String> {
    gaps.iter().map(Gap::label).collect()
}

/// Counts, not record ids: one gap per omitted record grows with the day, and a
/// day with hundreds of activities could never fit the floor even with all of
/// them left out.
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

/// The one gap line the owner reads, so it is in the briefing's own language.
pub(crate) fn coverage_preamble(language: &str, gaps: &[Gap]) -> String {
    let mut parts = Vec::new();
    let mut activities = 0;
    let mut stories = 0;
    for gap in gaps {
        match gap {
            Gap::Activities { count } => activities += count,
            Gap::Stories { count } => stories += count,
            Gap::Pulse => parts.push(copy::text(
                language,
                "journal.window.briefing.coverage.pulse",
            )),
            Gap::Location { count } => parts.push(counted(
                language,
                "journal.window.briefing.coverage.location",
                i64::from(*count),
            )),
            other => parts.push(other.label_in(language)),
        }
    }
    if activities > 0 {
        parts.push(counted(
            language,
            "journal.window.briefing.coverage.activities",
            activities as i64,
        ));
    }
    if stories > 0 {
        parts.push(counted(
            language,
            "journal.window.briefing.coverage.stories",
            stories as i64,
        ));
    }
    let Some(items) = parts.into_iter().reduce(|items, item| {
        copy::strings(
            language,
            "journal.window.briefing.coverage.list",
            [("items", &items), ("item", &item)],
        )
    }) else {
        return String::new();
    };
    copy::strings(
        language,
        "journal.window.briefing.coverage.note",
        [("items", &items)],
    )
}

fn string_or(value: Option<&Value>, fallback: &str) -> String {
    value.and_then(Value::as_str).unwrap_or(fallback).to_owned()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// Two builds can straddle a second, and `generated` is the wall clock: the
    /// packets must agree on everything else.
    fn without_generated(mut values: Map<String, Value>) -> Map<String, Value> {
        if let Some(Value::String(text)) = values.get("briefing_metadata") {
            let mut metadata: Value = serde_json::from_str(text).unwrap();
            metadata.as_object_mut().unwrap().remove("generated");
            values.insert("briefing_metadata".into(), metadata);
        }
        values
    }

    #[test]
    fn only_a_briefing_that_can_name_its_model_is_changed() {
        let metadata = json!({"model": REQUEST_MODEL}).to_string();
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
        for reply in [
            "not json",
            "[1, 2]",
            r#"{"yesterday": []}"#,
            r#"{"metadata": []}"#,
        ] {
            assert_eq!(crate::partial_input::output(reply, &briefing), reply);
        }
        let config = json!({"output":"json","model":"real"});
        let other = PreparedTalent::new("sense".to_owned(), config.as_object().unwrap().clone());
        assert_eq!(crate::partial_input::output(reply, &other), reply);
    }

    #[test]
    fn coverage_preamble_names_only_what_is_missing() {
        assert_eq!(coverage_preamble(ENGLISH, &[]), "");
        assert_eq!(
            coverage_preamble(ENGLISH, &[Gap::Pulse]),
            "Not in this briefing: the latest running summary."
        );
    }

    #[test]
    fn coverage_preamble_counts_omitted_records_without_their_ids() {
        let gaps = [
            Gap::Pulse,
            Gap::Stories { count: 1 },
            Gap::Activities { count: 1 },
            Gap::Stories { count: 1 },
            Gap::Location { count: 3 },
        ];
        assert_eq!(
            coverage_preamble(ENGLISH, &gaps),
            "Not in this briefing: the latest running summary; 3 location entries; \
             one activity; the stories of 2 activities."
        );
    }

    #[test]
    fn the_coverage_line_is_in_the_language_of_the_briefing() {
        let journal = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: journal.path().to_path_buf(),
        };
        let day = solstone_core_time::parse_day("20261224").unwrap();
        let stored = |language: Option<&str>| {
            std::fs::create_dir_all(journal.path().join("config")).unwrap();
            let config = json!({"identity": {"language": language}});
            std::fs::write(
                journal.path().join("config/journal.json"),
                config.to_string(),
            )
            .unwrap();
            let state = build_briefing_state_in(ENGLISH, "20261224", day, "m", &context).unwrap();
            let metadata = state.values["briefing_metadata"].as_str().unwrap();
            let metadata: Value = serde_json::from_str(metadata).unwrap();
            (state.language, metadata)
        };
        let (language, english) = stored(None);
        assert_eq!(language, None);
        let line = english["coverage_preamble"].as_str().unwrap();
        assert!(line.starts_with("Not in this briefing: "), "{line}");
        let (language, german) = stored(Some("de"));
        assert_eq!(language.as_deref(), Some("de"));
        let line = german["coverage_preamble"].as_str().unwrap();
        assert!(line.starts_with("Nicht in diesem Briefing: "), "{line}");
        assert!(!line.contains("active facets"), "{line}");
        // What the model is told stays in English.
        assert_eq!(german["gaps"], english["gaps"]);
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
        assert_eq!(values["briefing_presentation_day"], "20270101");
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("observed work"), "{digest}");
        let text = serde_json::to_string(&values).unwrap();
        assert!(!text.contains(" plan"), "{text}");
        assert!(values.get("anticipated_today").is_none());
        assert!(values.get("anticipated_forward").is_none());
    }

    /// Thinking's reading of a Strava workout is body data: the packet holds
    /// none of it, while the shared loader the owner's readers use still has it.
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

    // 1. Populated analysis day: title, description, times, participants, entities, story body,
    // and sol://facets/.../activities/{day}#{id} appear. A second build is identical.
    #[test]
    fn test_populated_day_digest() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let record = json!({
            "id": "act_1",
            "title": "Quarterly Review",
            "description": "Review Q3 results",
            "details": "Detailed financial breakdown",
            "start": "09:00",
            "end": "10:00",
            "target_date": "20261019",
            "duration": 60,
            "participation": [
                {"name": "Alice", "role": "attendee"},
                {"name": "Perry Evans", "role": "mentioned"},
            ],
            "active_entities": ["Acme Corp"],
            "story": {"body": "Alice presented the financial metrics."},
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
        assert_eq!(
            without_generated(values1.clone()),
            without_generated(values2.clone())
        );

        let digest = values1["activity_digest"].as_str().unwrap();
        assert!(digest.contains("Quarterly Review"));
        assert!(digest.contains("Review Q3 results"));
        assert!(digest.contains("Detailed financial breakdown"));
        assert!(digest.contains("09:00"));
        assert!(digest.contains("10:00"));
        assert!(digest.contains("20261019"));
        assert!(digest.contains("60"));
        assert!(digest.contains("- participants: Alice\n"));
        assert!(!digest.contains("Perry Evans"));
        assert!(digest.contains("Acme Corp"));
        assert!(digest.contains("Alice presented the financial metrics."));
        assert!(digest.contains("sol://facets/work/activities/20261019#act_1"));
    }

    // 2. Empty facets: stable across two builds, no omission gap, failed-facet wording absent.
    #[test]
    fn test_empty_facets_stable_no_gap() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(&facet).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values1 = build_packet("20261019", date, "test", &context).unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        assert_eq!(
            without_generated(values1.clone()),
            without_generated(values2.clone())
        );

        let metadata: Value =
            serde_json::from_str(values1["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps = metadata["gaps"].as_array().unwrap();
        for gap in gaps {
            let g = gap.as_str().unwrap();
            assert!(!g.contains("activities"));
            assert!(!g.contains("couldn't be read"));
        }
        assert_eq!(values1["activity_digest"], "(none)");
    }

    // 3. Two facets: order follows declaration order, then start, then id, including a missing start sorting last. Stable across two builds.
    #[test]
    fn test_two_facets_sorting_order() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("facets/work");
        fs::create_dir_all(work.join("activities")).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let personal = root.path().join("facets/personal");
        fs::create_dir_all(personal.join("activities")).unwrap();
        fs::write(personal.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();

        let work_records = [
            json!({"id": "act_c", "start": "14:00"}),
            json!({"id": "act_d"}),
            json!({"id": "act_b", "start": "09:00"}),
            json!({"id": "act_a"}),
        ];
        let mut work_jsonl = String::new();
        for r in &work_records {
            work_jsonl.push_str(&format!("{r}\n"));
        }
        fs::write(work.join("activities/20261019.jsonl"), work_jsonl).unwrap();

        let personal_records = [
            json!({"id": "act_p2", "start": "08:00"}),
            json!({"id": "act_p1", "start": "08:00"}),
        ];
        let mut personal_jsonl = String::new();
        for r in &personal_records {
            personal_jsonl.push_str(&format!("{r}\n"));
        }
        fs::write(personal.join("activities/20261019.jsonl"), personal_jsonl).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values1 = build_packet("20261019", date, "test", &context).unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        assert_eq!(
            without_generated(values1.clone()),
            without_generated(values2.clone())
        );

        let digest = values1["activity_digest"].as_str().unwrap();
        let pos_b = digest.find("act_b").unwrap();
        let pos_c = digest.find("act_c").unwrap();
        let pos_a = digest.find("act_a").unwrap();
        let pos_d = digest.find("act_d").unwrap();
        let pos_p1 = digest.find("act_p1").unwrap();
        let pos_p2 = digest.find("act_p2").unwrap();

        assert!(
            pos_p1 < pos_p2,
            "p1 ({pos_p1}) should precede p2 ({pos_p2})"
        );
        assert!(pos_p2 < pos_b, "p2 ({pos_p2}) should precede b ({pos_b})");
        assert!(pos_b < pos_c, "b ({pos_b}) should precede c ({pos_c})");
        assert!(pos_c < pos_a, "c ({pos_c}) should precede a ({pos_a})");
        assert!(pos_a < pos_d, "a ({pos_a}) should precede d ({pos_d})");
    }

    // 4. Oversize stories: measured prompt + schema fit compute_input_budget(max_output_tokens, LOCAL_MIN_CONTEXT_TOKENS).
    // A gap names an omitted id.
    // Story bodies are absent once dropped; no mid-string remnant of a dropped story.
    #[test]
    fn a_day_with_hundreds_of_activities_fits_the_floor() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        // Long titles and no stories overflow the floor from a few hundred records
        // while the fit, which re-measures the prompt per record it drops, drops few.
        let long_title = "a long activity title ".repeat(10);
        let records = (0..300)
            .map(|i| {
                json!({
                    "id": format!("20261019_activity_{i:04}"),
                    "title": format!("Activity {i} {long_title}"),
                    "start": "09:00",
                })
                .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(facet.join("activities/20261019.jsonl"), records).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let mut prepared = PreparedTalent::new(
            "morning_briefing".into(),
            Map::from_iter([
                ("day".into(), json!("20261019")),
                ("max_output_tokens".into(), json!(2560)),
                ("json_schema".into(), json!({"type": "object"})),
                (
                    "prompt".into(),
                    json!("Prompt with $activity_digest and $briefing_metadata"),
                ),
            ]),
        );
        let state = build(&mut prepared, &context).unwrap();
        apply_prompt_override(&mut prepared, &state).unwrap();

        let metadata: Value =
            serde_json::from_str(prepared.config["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps = metadata["gaps"].as_array().unwrap();
        let omitted = gaps
            .iter()
            .filter_map(Value::as_str)
            .find_map(|gap| gap.strip_prefix("activities omitted: "))
            .and_then(|count| count.trim_end_matches('.').parse::<usize>().ok())
            .unwrap_or_else(|| panic!("{gaps:?}"));
        assert!(omitted >= 10, "omits enough to show the count: {gaps:?}");
        assert!(
            gaps.len() < 10,
            "omissions are counted, not listed: {gaps:?}"
        );
    }

    #[test]
    fn test_oversize_story_clipping() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let huge_story = " a".repeat(50000);
        let record1 = json!({
            "id": "act_huge",
            "title": "First Huge Activity",
            "start": "09:00",
            "story": {"body": huge_story},
        });
        let record2 = json!({
            "id": "act_small",
            "title": "Second Activity",
            "start": "10:00",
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
                (
                    "prompt".into(),
                    json!("Prompt with $activity_digest and $briefing_metadata"),
                ),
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
        assert!(
            total_tokens <= budget,
            "tokens {total_tokens} must fit budget {budget}"
        );
        assert!(
            prompt.contains("activity stories omitted: ")
                || prompt.contains("activities omitted: ")
        );
        assert!(!prompt.contains(&huge_story));
        assert!(!prompt.contains(&huge_story[..100]));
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
        assert!(
            result.is_err(),
            "expected budget error when request cannot fit floor budget"
        );
        let err = result.unwrap_err();
        assert!(err.detail.contains("floor input budget"));
        assert_eq!(prepared.config["prompt"], json!("Short prompt"));
    }

    #[test]
    fn an_activity_carries_the_meeting_it_ran_during_as_scheduled_not_attended() {
        let act = DigestActivity {
            facet: "work".into(),
            day: "20261019".into(),
            id: "act".into(),
            start: None,
            end: None,
            target_date: None,
            duration: None,
            title: Some("Talked through the mocks".into()),
            description: None,
            details: None,
            participants: vec![],
            entities: vec![],
            source_limitation: false,
            story_body: None,
            scheduled: vec![describe_scheduled(&json!({
                "title": "design review", "start": "10:00", "end": "11:00",
                "people": ["Alex Rivera", "Dana Ortiz"],
            }))],
            playback: false,
            playback_part: false,
        };
        let rendered = render_digest_activity(&act, false);
        let line = rendered
            .lines()
            .find(|line| line.contains("design review"))
            .unwrap_or_else(|| panic!("{rendered}"));
        for part in ["scheduled", "10:00", "11:00", "Alex Rivera", "Dana Ortiz"] {
            assert!(line.contains(part), "{line}");
        }
        // Invitees are never offered as people who took part.
        assert!(!rendered.contains("participants"));
    }

    #[test]
    fn a_story_that_opens_on_who_acted_heads_the_activity_in_place_of_its_title() {
        let act = |story: &str| DigestActivity {
            facet: "work".into(),
            day: "20261019".into(),
            id: "act".into(),
            start: None,
            end: None,
            target_date: None,
            duration: None,
            title: Some("Fixed the build".into()),
            description: Some("Fixed the build".into()),
            details: None,
            participants: vec![],
            entities: vec![],
            source_limitation: false,
            story_body: Some(story.into()),
            scheduled: vec![],
            playback: false,
            playback_part: false,
        };

        let agent = act("Your agent fixed the build on v2.0.1. You reviewed it.");
        let rendered = render_digest_activity(&agent, true);
        assert!(
            rendered.starts_with("### Your agent fixed the build on v2.0.1.\n"),
            "{rendered}"
        );
        assert!(!rendered.contains("### Fixed the build"), "{rendered}");
        assert!(!rendered.contains("- description:"), "{rendered}");
        assert!(rendered.contains("You reviewed it."), "{rendered}");

        // A Story the budget dropped can't head the activity: the title stays.
        let dropped = render_digest_activity(&agent, false);
        assert!(dropped.starts_with("### Fixed the build\n"), "{dropped}");
        assert!(
            dropped.contains("- description: Fixed the build"),
            "{dropped}"
        );

        // A transcript-style Story doesn't say who acted, so the title stays.
        let transcript = render_digest_activity(&act("Alice said: \"ship it\"."), true);
        assert!(
            transcript.starts_with("### Fixed the build\n"),
            "{transcript}"
        );
        assert!(
            transcript.contains("- description: Fixed the build"),
            "{transcript}"
        );

        assert_eq!(
            story_opening("You asked your agent to merge.\nThen it did."),
            Some("You asked your agent to merge.")
        );
        assert_eq!(
            story_opening("You reviewed v2.0.1 notes"),
            Some("You reviewed v2.0.1 notes")
        );
        assert_eq!(story_opening("Yours truly"), None);
    }

    #[test]
    fn a_person_only_mentioned_is_never_offered_as_a_participant() {
        let record = json!({
            "participation": [
                {"name": "Ada Lovelace", "role": "attendee", "source": "voice"},
                {"name": "Perry Evans", "role": "mentioned", "source": "screen"},
                {"name": "Grace Hopper", "source": "screen"},
                {"name": "Alan Turing", "role": "heard", "source": "voice"},
                {"name": "Margaret Hamilton", "role": "visible", "source": "screen"},
                {"entity_id": "atlas", "role": "attendee"},
            ],
        });
        assert_eq!(
            attendee_names(
                record.as_object().unwrap(),
                &std::collections::BTreeSet::new()
            ),
            vec!["Ada Lovelace", "Alan Turing", "atlas"]
        );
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
        let hidden = solstone_core_entity::hidden_participation_entity_ids(root.path());
        assert_eq!(
            attendee_names(record.as_object().unwrap(), &hidden),
            vec!["Ada Lovelace", "Anne"]
        );

        // Restoring the entity immediately restores it in briefing participants.
        std::fs::create_dir_all(entities.join("trashed_p")).unwrap();
        std::fs::write(
            entities.join("trashed_p/entity.json"),
            r#"{"id":"trashed_p","name":"Trashed Person","type":"Person"}"#,
        )
        .unwrap();
        let restored = solstone_core_entity::hidden_participation_entity_ids(root.path());
        assert_eq!(
            attendee_names(record.as_object().unwrap(), &restored),
            vec!["Ada Lovelace", "Trashed Person", "Anne"]
        );
    }

    #[test]
    fn test_source_gaps_not_substring_deleted() {
        let huge_story = " a".repeat(25000);
        let act = DigestActivity {
            facet: "work".into(),
            day: "20261019".into(),
            id: "act".into(),
            start: Some("09:00".into()),
            end: None,
            target_date: None,
            duration: None,
            title: Some("Act Title".into()),
            description: None,
            details: None,
            participants: vec![],
            entities: vec![],
            source_limitation: false,
            story_body: Some(huge_story),
            scheduled: vec![],
            playback: false,
            playback_part: false,
        };
        let initial_gap = "activities from Work, which couldn't be read".to_string();
        let values = Map::from_iter([
            ("briefing_analysis_day".into(), json!("20261019")),
            ("briefing_presentation_day".into(), json!("20261020")),
            ("briefing_metadata".into(), json!("{}")),
            ("activity_digest".into(), json!("")),
            ("pulse_surface".into(), json!("")),
        ]);
        let state = PrePostState::MorningBriefing(MorningBriefingPreState {
            values,
            activities: vec![act],
            initial_gaps: vec![initial_gap.clone()],
            gap_reasons: Some(vec![Gap::UnreadableFile {
                facet: "Work".into(),
            }]),
            language: None,
            counts: json!({"segments": 0}),
            generated: "2026-10-20T07:00:00Z".into(),
            model: "test-model".into(),
        });
        let mut prepared = PreparedTalent::new(
            "morning_briefing".into(),
            Map::from_iter([
                ("day".into(), json!("20261019")),
                ("max_output_tokens".into(), json!(1024)),
                ("json_schema".into(), json!({"type": "object"})),
                (
                    "prompt".into(),
                    json!("Prompt with $activity_digest and $briefing_metadata"),
                ),
            ]),
        );
        apply_prompt_override(&mut prepared, &state).unwrap();
        let prompt = prepared.config["prompt"].as_str().unwrap();
        assert!(
            prompt.contains(&initial_gap),
            "exact source gap must still be present"
        );
        assert!(prompt.contains("act"), "omission must name act");
    }

    // 5. One valid facet and one malformed activity file: valid activity id is in the digest;
    // a gap names the failed facet; the gap does not say the day was empty or that there were no activities.
    #[test]
    fn test_one_valid_one_malformed_activity_file() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("facets/work");
        fs::create_dir_all(work.join("activities")).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        let record = json!({"id": "valid_act", "title": "Valid Plan"});
        fs::write(
            work.join("activities/20261019.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();

        let personal = root.path().join("facets/personal");
        fs::create_dir_all(personal.join("activities")).unwrap();
        fs::write(personal.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
        fs::write(personal.join("activities/20261019.jsonl"), [0xff, 0xff]).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("valid_act"));

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps = metadata["gaps"].as_array().unwrap();
        let gap_strs: Vec<&str> = gaps.iter().filter_map(Value::as_str).collect();
        assert!(
            gap_strs
                .iter()
                .any(|g| g.contains("Personal") && g.contains("couldn't be read"))
        );
        for g in &gap_strs {
            if g.contains("Personal") {
                assert!(!g.contains("empty"));
                assert!(!g.contains("no activities"));
            }
        }
    }

    #[test]
    fn test_mixed_jsonl_keeps_valid_records_and_reports_incomplete_gap() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let record1 = json!({"id": "act_valid_1", "title": "First Valid"});
        let record2 = json!({"id": "act_valid_2", "title": "Second Valid"});
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record1}\nnot-json\n{record2}\n"),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(
            digest.contains("act_valid_1"),
            "first valid activity must be in digest"
        );
        assert!(
            digest.contains("act_valid_2"),
            "second valid activity must be in digest"
        );

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps: Vec<&str> = metadata["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            gaps.iter()
                .any(|g| g.contains("Work") && g.contains("include a line that could not be read")),
            "incomplete gap must name the facet: {gaps:?}"
        );
    }

    #[test]
    fn test_valid_jsonl_twin_has_no_incomplete_gap() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let record1 = json!({"id": "act_valid_1", "title": "First Valid"});
        let record2 = json!({"id": "act_valid_2", "title": "Second Valid"});
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record1}\n{record2}\n"),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("act_valid_1"));
        assert!(digest.contains("act_valid_2"));

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps: Vec<&str> = metadata["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            !gaps
                .iter()
                .any(|g| g.contains("could not be read") || g.contains("couldn't be read")),
            "twin file with only valid rows must have no incomplete gap: {gaps:?}"
        );
        assert!(
            !gaps.iter().any(|g| g.contains("no activity id")),
            "twin file with only valid rows must have no missing activity id gap: {gaps:?}"
        );
    }

    #[test]
    fn test_mixed_jsonl_missing_activity_id_keeps_valid_records() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let row1 = json!({"id": "act_valid", "title": "Kept"});
        let row2 = json!({"title": "unreferenceable activity"});
        let row3 = json!({"id": 1, "title": "numeric"});
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{row1}\n{row2}\n{row3}\n"),
        )
        .unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(
            digest.contains("act_valid"),
            "valid activity must be in digest"
        );
        assert!(
            !digest.contains("unreferenceable activity"),
            "unreferenceable activity must not be in digest"
        );
        assert!(
            !digest.contains("numeric"),
            "numeric id activity must not be in digest"
        );

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps: Vec<&str> = metadata["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let expected_gap = "activities from Work include a record with no activity id";
        assert!(
            gaps.contains(&expected_gap),
            "expected gap '{expected_gap}' in {gaps:?}"
        );
        for g in &gaps {
            if g.contains("Work") {
                assert!(
                    !g.contains("empty"),
                    "gap must not describe an empty day: {g}"
                );
                assert!(
                    !g.contains("no activities"),
                    "gap must not say no activities: {g}"
                );
            }
        }
    }

    #[test]
    fn test_jsonl_only_missing_activity_id_reports_gap() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let row = json!({"title": "unreferenceable activity"});
        fs::write(facet.join("activities/20261019.jsonl"), format!("{row}\n")).unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert_eq!(digest, "(none)");

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps: Vec<&str> = metadata["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let expected_gap = "activities from Work include a record with no activity id";
        assert!(
            gaps.contains(&expected_gap),
            "expected gap '{expected_gap}' in {gaps:?}"
        );
        for g in &gaps {
            if g.contains("Work") {
                assert!(
                    !g.contains("empty"),
                    "gap must not describe an empty day: {g}"
                );
                assert!(
                    !g.contains("no activities"),
                    "gap must not say no activities: {g}"
                );
            }
        }
    }

    #[test]
    fn test_jsonl_only_not_json_reports_gap_not_empty_day() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        fs::write(facet.join("activities/20261019.jsonl"), "not-json\n").unwrap();

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet("20261019", date, "test", &context).unwrap();

        let metadata: Value =
            serde_json::from_str(values["briefing_metadata"].as_str().unwrap()).unwrap();
        let gaps: Vec<&str> = metadata["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(
            gaps.iter()
                .any(|g| g.contains("Work") && g.contains("include a line that could not be read")),
            "gap must be present: {gaps:?}"
        );
        for g in &gaps {
            if g.contains("Work") {
                assert!(
                    !g.contains("empty"),
                    "gap must not describe an empty day: {g}"
                );
                assert!(
                    !g.contains("no activities"),
                    "gap must not say no activities: {g}"
                );
            }
        }
    }

    // 6. partial_input object plus non-empty body: digest contains source_limitation: partial_input.
    // The complete-input twin does not contain partial_input.
    #[test]
    fn test_partial_input_limitation_predicate() {
        let root = tempfile::tempdir().unwrap();
        let facet = root.path().join("facets/work");
        fs::create_dir_all(facet.join("activities")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Work"}"#).unwrap();

        let record1 = json!({
            "id": "act_partial",
            "title": "Meeting",
            "story": {
                "body": "Meeting content was long.",
                "partial_input": {"reason": "cut"}
            }
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record1}\n"),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let date = jiff::civil::date(2026, 10, 19);
        let values1 = build_packet("20261019", date, "test", &context).unwrap();
        let digest1 = values1["activity_digest"].as_str().unwrap();
        assert!(digest1.contains("source_limitation: partial_input"));

        // Complete-input twin
        let record2 = json!({
            "id": "act_complete",
            "title": "Meeting",
            "story": {
                "body": "Meeting content was long."
            }
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record2}\n"),
        )
        .unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        let digest2 = values2["activity_digest"].as_str().unwrap();
        assert!(!digest2.contains("partial_input"));
    }

    // 7. Same activities, change only the news file: packet equal, and the news body is not in the packet.
    // Change only a title or story body: packet changes.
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

        // Change only the news file
        fs::write(
            facet.join("news/20261019.md"),
            "Completely Different News Content",
        )
        .unwrap();
        let values2 = build_packet("20261019", date, "test", &context).unwrap();
        assert_eq!(
            without_generated(values1.clone()),
            without_generated(values2.clone())
        );
        let digest = values1["activity_digest"].as_str().unwrap();
        assert!(!digest.contains("News"));

        // Change title
        let record_updated = json!({
            "id": "act_1",
            "title": "Changed Title",
            "story": {"body": "Initial Story Body"}
        });
        fs::write(
            facet.join("activities/20261019.jsonl"),
            format!("{record_updated}\n"),
        )
        .unwrap();
        let values3 = build_packet("20261019", date, "test", &context).unwrap();
        assert_ne!(values1, values3);
    }
    #[test]
    fn the_owners_word_and_a_recording_reach_the_briefing_as_theirs() {
        let act = |details: Option<&str>, playback: bool, playback_part: bool| DigestActivity {
            facet: "work".into(),
            day: "20261019".into(),
            id: "act".into(),
            start: None,
            end: None,
            target_date: None,
            duration: None,
            title: Some("Run-through".into()),
            description: None,
            details: details.map(str::to_owned),
            participants: vec![],
            entities: vec![],
            source_limitation: false,
            story_body: None,
            scheduled: vec![],
            playback,
            playback_part,
        };
        let told = render_digest_activity(&act(Some("I gave the overview."), false, false), false);
        assert!(told.contains(
            "- what you told the journal about it, which is what happened: You gave the overview."
        ));
        let whole = render_digest_activity(&act(None, true, false), false);
        assert!(whole.contains("\n- a recording or video you watched"));
        let part = render_digest_activity(&act(None, true, true), false);
        assert!(part.contains("\n- part of it was a recording or video you watched"));
        assert!(!render_digest_activity(&act(None, false, false), false).contains("recording"));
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
        let date = jiff::civil::date(2026, 10, 19);
        let values = build_packet(day, date, "test", &context).unwrap();
        let digest = values["activity_digest"].as_str().unwrap();
        assert!(digest.contains("Surviving Streamless Title"), "{digest}");
        assert!(!digest.contains("Deleted Streamless Secret"), "{digest}");
        assert!(!digest.contains("Deleted secret body"), "{digest}");
    }
}
