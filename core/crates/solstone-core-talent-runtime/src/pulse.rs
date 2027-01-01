// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cadence-pulse hook stages.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::Path;

use jiff::Timestamp;
use solstone_core_format::stored_markdown::Document;
use solstone_core_format::talent_display::Copy;
const ENGLISH: &str = "en-US";
use serde_json::{Map, Value, json};
use solstone_core_facets::{
    load_activity_records, load_current, load_imports, load_recent_entity_names,
};
use solstone_core_home::HomeContext;
use solstone_core_system_health::find_segment_dir;
use solstone_core_time::Precision;

use crate::contract::{CommitPlan, GateDecision, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};

mod owner_voice;
use owner_voice::OwnerVoice;

const MAX_UNITS: usize = 8;
const MAX_NEEDS: usize = 7;
const TITLE_MAX: usize = 80;
const SENTENCE_MAX: usize = 240;
const DETAILS_MAX: usize = 1800;
const NEED_MAX: usize = 240;
const SENSE_BYTES_MAX: usize = 64 * 1024;
/// The day's longest activities stand for the day; a busy one has dozens.
const MAX_DAY_ACTIVITIES: usize = 16;
const DAY_TEXT_MAX: usize = 240;
/// Devices overlap and finish at different speeds, so whatever ended this close
/// to the day's latest is still the most recent thing.
const RECENT_SECONDS: u64 = 30 * 60;

#[derive(Clone, Debug, PartialEq)]
pub struct PulseSummary {
    title: String,
    one_sentence: String,
    full_details: String,
    needs_you: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PulseWindowNote {
    segments: usize,
    activities: usize,
    input_segments: usize,
    input_activities: usize,
    /// Of the day's activities, how many the account was written from.
    day_activities: usize,
    /// How many the day held to write it from.
    day_total: usize,
    since_ms: Value,
    gaps: Vec<Copy>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PulsePreState {
    day: String,
    default: PulseSummary,
    window: PulseWindowNote,
    completed_since: String,
    day_so_far: String,
    as_of: String,
    awareness: String,
    recent_entities: String,
    gaps: String,
    voice: OwnerVoice,
}

pub fn gate(
    _prepared: &PreparedTalent,
    _context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    Ok(GateDecision::Proceed)
}

pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    // Preserve solstone/talent/pulse.py:284-333: a failed source packet skips generation.
    let skipped = |reason: String| RuntimeOutcome::Skipped {
        stage: "pulse".to_owned(),
        talent: prepared.name.clone(),
        reason,
    };
    let state = build_packet(prepared, context)
        .map_err(|detail| skipped(format!("pulse pre-hook failed: {detail}")))?;
    // Nothing new to say: the day's last account stands, with its own time.
    if state.window.segments == 0
        && state.window.activities == 0
        && has_written_account(&context.journal, &state.day)
    {
        return Err(skipped("no_new_activity".to_owned()));
    }
    Ok(PrePostState::Pulse(Box::new(state)))
}

/// Whether the day already holds an account a model wrote, rather than the
/// stand-in published when there was nothing to write from.
fn has_written_account(journal: &Path, day: &str) -> bool {
    let home = HomeContext::new(journal, Timestamp::now());
    solstone_core_home::readers::read_latest(&home, day, "pulse", 0).is_some_and(|record| {
        record.get("model").is_some_and(Value::is_string)
            && string_or(record.get("full_details"), "") != default_pulse().full_details
    })
}

/// Missing, deleted or hidden completion references are not activity evidence.
pub fn unavailable_before_generate(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::Pulse(state)
            if state.window.segments == 0
                && state.window.activities == 0
                && state.window.day_activities == 0 =>
        {
            Some("no_activity")
        }
        _ => None,
    }
}

/// Publish the established unavailable value without attributing it to a model.
/// This callback is paired only with the pre-generation zero-record selection.
pub fn unavailable_commit(
    reason: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let PrePostState::Pulse(pulse) = state else {
        return Err(stage_error(
            "unavailable_commit",
            "pulse",
            prepared,
            "missing pulse state",
        ));
    };
    if reason != "no_activity"
        || pulse.window.segments != 0
        || pulse.window.activities != 0
        || pulse.window.day_activities != 0
    {
        return Err(stage_error(
            "unavailable_commit",
            "pulse",
            prepared,
            "not an empty activity packet",
        ));
    }
    let mut without_model = prepared.clone();
    without_model.config.insert("model".to_owned(), Value::Null);
    let mut plan = commit(ParsedOutput::Text(String::new()), &without_model, state)?;
    if let CommitPlan::Write(WriteIntent::DayAccumulator { record, .. }) = &mut plan {
        record.remove("generated_at");
    }
    Ok(plan)
}

pub fn apply_prompt_override(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::Pulse(state) = state else {
        return Err(stage_error(
            "prompt_override",
            "pulse",
            prepared,
            "missing pulse state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([
            ("as_of".to_owned(), Value::String(state.as_of.clone())),
            (
                "completed_since".to_owned(),
                Value::String(state.completed_since.clone()),
            ),
            (
                "day_so_far".to_owned(),
                Value::String(state.day_so_far.clone()),
            ),
            (
                "awareness".to_owned(),
                Value::String(state.awareness.clone()),
            ),
            (
                "recent_entities".to_owned(),
                Value::String(state.recent_entities.clone()),
            ),
            ("gaps".to_owned(), Value::String(state.gaps.clone())),
        ]),
    );
    Ok(())
}

pub fn parse(
    output: &str,
    _prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    Ok(ParsedOutput::Text(output.to_owned()))
}

pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let PrePostState::Pulse(state) = state else {
        return Err(stage_error(
            "commit",
            "pulse",
            prepared,
            "missing pulse state",
        ));
    };
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "pulse",
            prepared,
            "expected text output",
        ));
    };
    // Twice told as somebody else's day: the last account stands, and a day
    // without one yet still has none.
    if refused(&output, state).is_some() {
        return Ok(CommitPlan::NoOutput);
    }
    let parsed = coerce_pulse(&output);
    let fallback = parsed.is_none();
    let summary = parsed.unwrap_or_else(|| state.default.clone());
    let day = state.day.clone();
    let mut record = summary_value(&summary).as_object().cloned().unwrap();
    record.insert(
        "model".to_owned(),
        prepared.config.get("model").cloned().unwrap_or(Value::Null),
    );
    record.insert(
        "generated_at".to_owned(),
        Value::String(solstone_core_time::utc_z(
            Timestamp::now(),
            Precision::Micros,
        )),
    );
    record.insert(
        "ts".to_owned(),
        Value::from(Timestamp::now().as_millisecond()),
    );
    record.insert("window".to_owned(), window_value(&state.window));
    // Which run these words came from. A run that finds nothing new keeps the
    // last account, so the newest run is often not the one that wrote it.
    if let Some(run) = prepared
        .config
        .get("use_id")
        .and_then(Value::as_str)
        .filter(|run| !run.is_empty())
    {
        record.insert("use_id".to_owned(), run.into());
    }
    let gaps: Vec<_> = state
        .window
        .gaps
        .iter()
        .map(|gap| {
            let mut document = Document::default();
            document.push_talent(gap.clone());
            document.talent_receipt()
        })
        .collect();
    let display = (fallback || !gaps.is_empty()).then(|| json!({"fallback":fallback,"gaps":gaps}));
    Ok(CommitPlan::Write(WriteIntent::DayAccumulator {
        day,
        agent: "pulse".to_owned(),
        record,
        display,
    }))
}

pub fn output_override(
    output: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<String, StageError> {
    let PrePostState::Pulse(state) = state else {
        return Err(stage_error(
            "output_override",
            "pulse",
            prepared,
            "missing pulse state",
        ));
    };
    if refused(output, state).is_some() {
        return Ok(String::new());
    }
    // Preserve solstone/talent/pulse.py:393-423: normalization is shared with the write.
    serde_json::to_string_pretty(&summary_value(&normalize_pulse(output, &state.default)))
        .map_err(|error| stage_error("output_override", "pulse", prepared, error.to_string()))
}

/// What an answer's opening says for the owner instead of "you", which keeps it
/// from being their account.
pub(crate) fn refused(output: &str, state: &PulsePreState) -> Option<String> {
    state.voice.slip(&coerce_pulse(output)?.full_details)
}

pub(crate) fn is_account(output: &str) -> bool {
    coerce_pulse(output).is_some()
}

/// What the model is told after a refused answer.
pub(crate) fn correction(said: &str) -> String {
    format!(
        "\n\nYour last answer was refused: its first sentence says \"{said}\" for the owner, who is the one reading it. Write the whole JSON object again. Say \"you\", in the language you are writing, wherever you mean the owner, never their name, \"he\" or \"she\". If \"{said}\" is somebody else, write their full name."
    )
}

/// A refused answer, kept in its run's log because it is stored nowhere else.
pub(crate) fn refusal_event(ordinal: u8, said: &str, answer: &str) -> Value {
    json!({"event": "account_refused", "ordinal": ordinal, "said": said, "answer": answer})
}

fn build_packet(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<PulsePreState, String> {
    let now = Timestamp::now();
    let home = HomeContext::new(&context.journal, now);
    let day = pulse_day(prepared, &home);
    let mut gaps = Vec::new();
    let default = default_pulse();
    let activities = day_activities(&home, &day);
    let (units, mut window) =
        completed_since(&prepared.config, context, &day, &activities, &mut gaps);
    let mut of_day = activity_ids(&activities);
    let (recent, earlier) = split_day(units, activities);
    let mut read = activity_ids(&recent);
    read.extend(activity_ids(&earlier));
    window.day_activities = read.len();
    of_day.extend(read);
    window.day_total = of_day.len();
    let of_kind = |activity: bool| {
        recent
            .iter()
            .filter(|unit| unit.activity.is_some() == activity)
            .map(|unit| unit.value.clone())
            .collect::<Vec<_>>()
    };
    let completed = json!({"since_ms": window.since_ms, "input_segments": window.input_segments, "input_activities": window.input_activities, "segments": of_kind(false), "activities": of_kind(true)});
    let day_so_far = earlier.into_iter().map(|unit| unit.value).collect();
    let mut people = people_in(&recent);
    let awareness = awareness_context(&context.journal, &mut gaps);
    let recent = match load_recent_entity_names(&context.journal, 12) {
        Ok(Some(names)) => names,
        Ok(None) => Vec::new(),
        Err(error) => {
            gaps.push(Copy::RecentEntities {
                error: error.to_string(),
            });
            Vec::new()
        }
    };
    people.extend_from_slice(&recent);
    window.gaps = gaps.clone();
    Ok(PulsePreState {
        day,
        default,
        window,
        completed_since: compact_json(completed),
        day_so_far: compact_json(Value::Array(day_so_far)),
        as_of: solstone_core_time::zoned_rfc3339(&home.now_local(), Precision::Secs, false),
        awareness: compact_json(awareness),
        recent_entities: compact_json(json!(recent)),
        gaps: if gaps.is_empty() {
            "(none)".to_owned()
        } else {
            gaps.iter()
                .map(|gap| format!("- {}", gap.render(ENGLISH)))
                .collect::<Vec<_>>()
                .join("\n")
        },
        voice: OwnerVoice::load(&context.journal, &people),
    })
}

/// The people the evidence names, and whoever it quotes.
fn people_in(units: &[Unit]) -> Vec<String> {
    let mut people = Vec::new();
    for unit in units {
        let evidence = &unit.value["supporting_evidence"];
        let listed = |key: &str| evidence[key].as_array().into_iter().flatten();
        let persons = listed("entities")
            .filter(|entity| solstone_core_entity::entity_type_is_person(entity["type"].as_str()));
        people.extend(persons.filter_map(|person| person["name"].as_str()));
        people.extend(listed("quotes").filter_map(|quote| quote["speaker"].as_str()));
    }
    people.into_iter().map(str::to_owned).collect()
}

/// The request's day, or else the journal's today. Decided once, when the
/// packet is built, so the pulse is written to the day it read.
fn pulse_day(prepared: &PreparedTalent, home: &HomeContext) -> String {
    prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .filter(|day| !day.is_empty())
        .map_or_else(|| home.today(), str::to_owned)
}

/// Something the day held: an activity, or a segment no activity covers yet.
#[derive(Clone, Debug)]
struct Unit {
    /// The activity's id. A segment has none.
    activity: Option<String>,
    segments: Vec<String>,
    /// When it ended, and how long it ran, in seconds.
    ended: u64,
    seconds: u64,
    value: Value,
}

/// When a segment ended, in seconds into its day, and how long it ran, from its
/// own name.
fn segment_span(segment: &str) -> Option<(u64, u64)> {
    let (began, length) = segment.split_once('_')?;
    let part = |range: std::ops::Range<usize>| began.get(range)?.parse::<u64>().ok();
    let began = part(0..2)? * 3600 + part(2..4)? * 60 + part(4..6)?;
    let length = length.split('_').next()?.parse::<u64>().unwrap_or(0);
    Some((began + length, length))
}

fn activity_ids(units: &[Unit]) -> BTreeSet<String> {
    units
        .iter()
        .filter_map(|unit| unit.activity.clone())
        .collect()
}

fn segment_names(record: &Map<String, Value>) -> Vec<String> {
    record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|segment| segment.as_str().map(str::to_owned))
        .collect()
}

/// A line of the day before what happened last: when it began and what it was.
fn day_line(began: &str, facet: Option<&Value>, text: &str) -> Value {
    json!({"began": began, "facet": facet, "activity": truncate(text, DAY_TEXT_MAX)})
}

/// The day's activities the owner can see.
fn day_activities(home: &HomeContext, day: &str) -> Vec<Unit> {
    solstone_core_home::readers::collect_activities(home, day, None)
        .into_iter()
        .filter_map(|record| {
            let record = record.as_object()?;
            if solstone_core_format::content::is_strava_reading(record) {
                return None;
            }
            let text = string_or(
                record.get("description"),
                &string_or(record.get("title"), ""),
            );
            if text.is_empty() {
                return None;
            }
            let time = string_or(record.get("display_time"), "");
            let began = time.get(11..16).unwrap_or_default();
            let segments = segment_names(record);
            let spans = || segments.iter().filter_map(|name| segment_span(name));
            Some(Unit {
                activity: Some(string_or(record.get("id"), "")),
                ended: spans().map(|(ended, _)| ended).max().unwrap_or_else(|| {
                    segment_span(&format!("{}00_0", began.replace(':', "")))
                        .map_or(0, |(ended, _)| ended)
                }),
                seconds: spans().map(|(_, seconds)| seconds).sum(),
                value: day_line(began, record.get("facet"), &text),
                segments,
            })
        })
        .collect()
}

/// What happened last, and the day before it in the order it happened. New to
/// the journal isn't the same as recent, because a device can hand over the
/// morning after the afternoon: what ended well before the day's latest goes
/// where it happened. A day with more than the prompt can carry keeps what took
/// the most time.
fn split_day(units: Vec<Unit>, mut day: Vec<Unit>) -> (Vec<Unit>, Vec<Unit>) {
    let latest = units.iter().chain(&day).map(|unit| unit.ended).max();
    let (mut recent, late): (Vec<_>, Vec<_>) = units
        .into_iter()
        .partition(|unit| Some(unit.ended + RECENT_SECONDS) >= latest);
    day.retain(|held| !recent.iter().any(|unit| unit.activity == held.activity));
    for unit in late {
        let [name] = unit.segments.as_slice() else {
            continue;
        };
        if unit.activity.is_some() || day.iter().any(|held| held.segments.contains(name)) {
            continue;
        }
        let began = unit.ended.saturating_sub(unit.seconds);
        let began = format!("{:02}:{:02}", began / 3600, began % 3600 / 60);
        let text = string_or(unit.value.get("activity"), "");
        day.push(Unit {
            value: day_line(&began, None, &text),
            ..unit
        });
    }
    if recent.is_empty()
        && let Some(last) = (0..day.len()).max_by_key(|&at| day[at].ended)
    {
        recent.push(day.swap_remove(last));
    }
    day.sort_by_key(|unit| std::cmp::Reverse(unit.seconds));
    day.truncate(MAX_DAY_ACTIVITIES);
    day.sort_by(|left, right| {
        left.value["began"]
            .as_str()
            .cmp(&right.value["began"].as_str())
    });
    (recent, day)
}

/// The day's newly processed segments and activities that can be read, the
/// latest first.
fn completed_since(
    config: &Map<String, Value>,
    context: &ExecutionContext,
    day: &str,
    day_activities: &[Unit],
    gaps: &mut Vec<Copy>,
) -> (Vec<Unit>, PulseWindowNote) {
    let window = config.get("cadence_window").and_then(Value::as_object);
    let mut listed = |kind: &str| {
        let units = window
            .and_then(|value| value.get(kind))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object);
        let mut of_day = Vec::new();
        for unit in units {
            match unit.get("day").and_then(Value::as_str) {
                // Another day's work is no news about this one.
                Some(other) if other != day => {}
                Some(_) => of_day.push(unit.clone()),
                None => gaps.push(Copy::MissingDay),
            }
        }
        of_day
    };
    let mut segment_units = listed("segments");
    segment_units.retain(|unit| {
        !unit
            .get("stream")
            .and_then(Value::as_str)
            .is_some_and(|name| name.starts_with("lunchmoney."))
    });
    let activity_units = listed("activities");
    let mut note = PulseWindowNote {
        segments: 0,
        activities: 0,
        input_segments: segment_units.len(),
        input_activities: activity_units.len(),
        day_activities: 0,
        day_total: 0,
        since_ms: window
            .and_then(|value| value.get("since_ms"))
            .cloned()
            .unwrap_or(Value::Null),
        gaps: Vec::new(),
    };
    // One that can't be placed in the day is looked at first, so what is wrong
    // with it is known.
    let mut units = segment_units
        .into_iter()
        .map(|unit| {
            let name = string_or(unit.get("segment"), "");
            (segment_span(&name).map(|(ended, _)| ended), false, unit)
        })
        .chain(activity_units.into_iter().map(|unit| {
            let id = string_or(unit.get("activity"), "");
            let held = day_activities
                .iter()
                .find(|held| held.activity.as_deref() == Some(&id));
            (held.map(|held| held.ended), true, unit)
        }))
        .collect::<Vec<_>>();
    units.sort_by_key(|(ended, ..)| std::cmp::Reverse(ended.unwrap_or(u64::MAX)));
    let mut read = Vec::new();
    for (ended, is_activity, unit) in units {
        if read.len() == MAX_UNITS {
            break;
        }
        let value = if is_activity {
            read_activity(day, &unit, context, gaps)
        } else {
            read_segment_activity(day, &unit, context, gaps)
        };
        let Some(value) = value else { continue };
        if is_activity {
            note.activities += 1;
        } else {
            note.segments += 1;
        }
        let segments = if is_activity {
            value.as_object().map(segment_names).unwrap_or_default()
        } else {
            vec![string_or(unit.get("segment"), "")]
        };
        let spans = || segments.iter().filter_map(|name| segment_span(name));
        read.push(Unit {
            activity: is_activity.then(|| string_or(unit.get("activity"), "")),
            ended: ended
                .or_else(|| spans().map(|(ended, _)| ended).max())
                .unwrap_or(0),
            seconds: spans().map(|(_, seconds)| seconds).sum(),
            segments,
            value,
        });
    }
    note.gaps = gaps.clone();
    (read, note)
}

fn read_segment_activity(
    day: &str,
    unit: &Map<String, Value>,
    context: &ExecutionContext,
    gaps: &mut Vec<Copy>,
) -> Option<Value> {
    let segment = string_or(unit.get("segment"), "");
    if segment.is_empty() {
        gaps.push(Copy::MissingSegmentId);
        return None;
    }
    let stream = unit
        .get("stream")
        .map(|value| string_or(Some(value), ""))
        .filter(|value| !value.is_empty());
    let Some(segment_dir) = find_segment_dir(&context.journal, day, &segment, stream.as_deref())
    else {
        gaps.push(Copy::MissingSegment { segment });
        return None;
    };
    if segment_dir.join("transaction_rows.jsonl").is_file() {
        return None;
    }
    let activity = match fs::read_to_string(segment_dir.join("talents/activity.md")) {
        Ok(text) if !text.trim().is_empty() => text.trim().to_owned(),
        _ => {
            gaps.push(Copy::MissingSegmentSummary { segment });
            return None;
        }
    };
    let evidence = read_sense_evidence(&segment_dir, &segment, gaps);
    Some(
        json!({"day": day, "segment": segment, "stream": stream, "ts": unit.get("ts").cloned().unwrap_or(Value::Null), "activity": activity, "supporting_evidence": evidence}),
    )
}

fn read_sense_evidence(segment_dir: &Path, segment: &str, gaps: &mut Vec<Copy>) -> Value {
    let read = || -> Result<Value, Copy> {
        let failure = |error: String| Copy::UnreadableSense {
            segment: segment.into(),
            error,
        };
        let file = fs::File::open(segment_dir.join("talents/sense.json"))
            .map_err(|error| failure(error.to_string()))?;
        let mut bytes = Vec::new();
        file.take((SENSE_BYTES_MAX + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| failure(error.to_string()))?;
        if bytes.len() > SENSE_BYTES_MAX {
            return Err(Copy::SenseLimit {
                segment: segment.into(),
            });
        }
        serde_json::from_slice(&bytes).map_err(|error| failure(error.to_string()))
    };
    let mut sense = match read() {
        Ok(Value::Object(sense)) => sense,
        Ok(_) => {
            gaps.push(Copy::InvalidSense {
                segment: segment.into(),
            });
            return Value::Null;
        }
        Err(error) => {
            gaps.push(error);
            return Value::Null;
        }
    };
    solstone_core_transcripts::ground_glow_quotes(segment_dir, &mut sense);
    let glow = segment_dir.join("glow.json").try_exists().unwrap_or(true);
    let mut quotes: Vec<_> = sense
        .get("quotes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|quote| {
            let text = bounded_evidence_text(quote.get("text")?, 240)?;
            Some(json!({"text": text, "speaker": quote.get("speaker").and_then(|value| bounded_evidence_text(value, 80))}))
        })
        .take(if glow {8} else {4})
        .collect();
    // Keep the four-quote text budget. Resample from the full selection
    // each time so a long preview never pushes out the closing words.
    if glow && quotes.len() > 4 {
        for limit in (4..=quotes.len()).rev() {
            let sample = solstone_core_transcripts::sample_glow_quotes(&quotes, limit);
            if sample
                .iter()
                .map(|q| q["text"].as_str().unwrap_or_default().chars().count())
                .sum::<usize>()
                <= 4 * 240
            {
                quotes = sample;
                break;
            }
        }
    }
    let entities: Vec<_> = sense
        .get("entities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entity| {
            let name = bounded_evidence_text(entity.get("name")?, 160)?;
            let context = bounded_evidence_text(entity.get("context")?, 320)?;
            let mut value = Map::from_iter([
                ("name".to_owned(), json!(name)),
                ("context".to_owned(), json!(context)),
            ]);
            for field in ["type", "source", "role"] {
                if let Some(text) = entity
                    .get(field)
                    .and_then(|value| bounded_evidence_text(value, 40))
                {
                    value.insert(field.to_owned(), json!(text));
                }
            }
            Some(Value::Object(value))
        })
        .take(6)
        .collect();
    json!({"quotes": quotes, "entities": entities})
}

fn bounded_evidence_text(value: &Value, limit: usize) -> Option<&str> {
    value
        .as_str()
        .filter(|text| !text.trim().is_empty() && text.chars().count() <= limit)
}

fn read_activity(
    day: &str,
    unit: &Map<String, Value>,
    context: &ExecutionContext,
    gaps: &mut Vec<Copy>,
) -> Option<Value> {
    let facet = string_or(unit.get("facet"), "");
    let activity = string_or(unit.get("activity"), "");
    if facet.is_empty() || activity.is_empty() {
        gaps.push(if activity.is_empty() {
            Copy::MissingActivity
        } else {
            Copy::MissingActivityId { activity }
        });
        return None;
    }
    let records = match load_activity_records(&context.journal, &facet, day, true) {
        Ok(records) => records,
        Err(error) => {
            gaps.push(Copy::UnreadableActivities {
                facet,
                error: error.to_string(),
            });
            return None;
        }
    };
    let Some(record) = records
        .into_iter()
        .find(|record| string_or(record.get("id"), "") == activity)
    else {
        gaps.push(Copy::ActivityNotFound { facet, activity });
        return None;
    };
    // Thinking's reading of a Strava workout is body data, which no talent reads.
    if solstone_core_format::content::is_strava_reading(&record) {
        return None;
    }
    // A hidden record is intentionally absent from the packet, not a missing source.
    if record.get("hidden").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    Some(
        json!({"day": day, "facet": facet, "activity": activity, "ts": unit.get("ts").cloned().unwrap_or(Value::Null), "title": string_or(record.get("title"), &activity.replace('_', " ")), "description": string_or(record.get("description"), ""), "details": string_or(record.get("details"), ""), "source": record.get("source").cloned().unwrap_or(Value::Null), "segments": record.get("segments").cloned().unwrap_or_else(|| json!([]))}),
    )
}

fn awareness_context(journal: &std::path::Path, gaps: &mut Vec<Copy>) -> Value {
    let current = load_current(journal).unwrap_or_else(|error| {
        gaps.push(Copy::CurrentAwareness {
            error: error.to_string(),
        });
        json!({})
    });
    let imports = load_imports(journal).unwrap_or_else(|error| {
        gaps.push(Copy::ImportAwareness {
            error: error.to_string(),
        });
        json!({})
    });
    json!({"current": current, "imports": imports})
}

fn default_pulse() -> PulseSummary {
    PulseSummary {
        title: Copy::PulseTitle.render(ENGLISH),
        one_sentence: Copy::PulseBody.render(ENGLISH),
        full_details: Copy::PulseBody.render(ENGLISH),
        needs_you: Vec::new(),
    }
}

fn normalize_pulse(raw: &str, default: &PulseSummary) -> PulseSummary {
    coerce_pulse(raw).unwrap_or_else(|| default.clone())
}

fn coerce_pulse(raw: &str) -> Option<PulseSummary> {
    let data = serde_json::from_str::<Value>(raw).ok().or_else(|| {
        let start = raw.find('{')?;
        let end = raw.rfind('}')?;
        (end > start)
            .then(|| serde_json::from_str(&raw[start..=end]).ok())
            .flatten()
    })?;
    let object = data.as_object()?;
    let title = object.get("title")?.as_str()?.trim();
    let one_sentence = object.get("one_sentence")?.as_str()?.trim();
    let full_details = object.get("full_details")?.as_str()?.trim();
    (!title.is_empty() && !one_sentence.is_empty() && !full_details.is_empty()).then(|| {
        PulseSummary {
            title: truncate(title, TITLE_MAX),
            one_sentence: truncate(one_sentence, SENTENCE_MAX),
            full_details: truncate(full_details, DETAILS_MAX),
            needs_you: coerce_needs(object.get("needs_you").unwrap_or(&Value::Null)),
        }
    })
}

fn coerce_needs(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter(|value| !value.is_null())
        .map(python_string)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .map(|value| truncate(&value, NEED_MAX))
        .take(MAX_NEEDS)
        .collect()
}
fn python_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Bool(value) => {
            if *value {
                "True".into()
            } else {
                "False".into()
            }
        }
        Value::Null => "None".into(),
        value => value.to_string(),
    }
}
fn string_or(value: Option<&Value>, fallback: &str) -> String {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}
fn truncate(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}
fn compact_json(value: Value) -> String {
    serde_json::to_string_pretty(&sort_value(value)).unwrap_or_else(|_| "null".to_owned())
}
fn sort_value(value: Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, value)| (key, sort_value(value)))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.into_iter().map(sort_value).collect()),
        value => value,
    }
}
fn summary_value(summary: &PulseSummary) -> Value {
    json!({"full_details": summary.full_details, "needs_you": summary.needs_you, "one_sentence": summary.one_sentence, "title": summary.title})
}
fn window_value(window: &PulseWindowNote) -> Value {
    json!({"segments": window.segments, "activities": window.activities, "input_segments": window.input_segments, "input_activities": window.input_activities, "day_activities": window.day_activities, "day_total": window.day_total, "since_ms": window.since_ms, "gaps": window.gaps.iter().map(|gap| gap.render(ENGLISH)).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_activity_is_omitted_without_a_missing_source_gap() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("facets/work/activities");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("20261003.jsonl"),
            json!({"id":"private","hidden":true,"details":"hidden details"}).to_string(),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let unit = json!({"facet":"work","activity":"private"});
        let mut gaps = Vec::new();
        assert!(
            read_activity("20261003", unit.as_object().unwrap(), &context, &mut gaps).is_none()
        );
        assert!(gaps.is_empty());
        let missing = json!({"facet":"work","activity":"missing"});
        assert!(
            read_activity(
                "20261003",
                missing.as_object().unwrap(),
                &context,
                &mut gaps
            )
            .is_none()
        );
        assert_eq!(gaps.len(), 1);
    }

    /// Thinking's reading of a Strava workout is body data, which the pulse
    /// never reads; another stream's record beside it still reaches it.
    #[test]
    fn a_strava_reading_is_omitted_without_a_missing_source_gap() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("facets/work/activities");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("20261003.jsonl"),
            [
                json!({"id":"exercise_070000_300","details":"A run along the river.","stream":"import.strava"}),
                json!({"id":"meeting_090000_300","details":"Design review","stream":"default"}),
            ]
            .map(|row| format!("{row}\n"))
            .concat(),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let mut gaps = Vec::new();
        let strava = json!({"facet":"work","activity":"exercise_070000_300"});
        assert!(
            read_activity("20261003", strava.as_object().unwrap(), &context, &mut gaps).is_none()
        );
        assert!(gaps.is_empty());
        let capture = json!({"facet":"work","activity":"meeting_090000_300"});
        let read = read_activity(
            "20261003",
            capture.as_object().unwrap(),
            &context,
            &mut gaps,
        )
        .unwrap()
        .to_string();
        assert!(read.contains("Design review"), "{read}");
        assert!(gaps.is_empty());
    }

    #[test]
    fn the_day_so_far_keeps_its_longest_activities_in_order() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("facets/work/activities")).unwrap();
        fs::write(
            root.path().join("facets/work/facet.json"),
            r#"{"title":"Work"}"#,
        )
        .unwrap();
        let mut rows: Vec<Value> = (0..20)
            .map(|hour| {
                json!({"id":format!("a{hour}"),"description":format!("activity {hour}"),"segments":[format!("{hour:02}0000_{}", if hour < 4 { 60 } else { 600 })]})
            })
            .collect();
        rows.push(
            json!({"id":"private","description":"private","hidden":true,"segments":["210000_900"]}),
        );
        rows.push(json!({"id":"run","description":"run","stream":"import.strava","segments":["220000_900"]}));
        fs::write(
            root.path().join("facets/work/activities/20261003.jsonl"),
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();
        let home = HomeContext::new(root.path(), Timestamp::now());
        let (recent, earlier) = split_day(Vec::new(), day_activities(&home, "20261003"));
        assert_eq!(texts(&recent), ["activity 19"]);
        let mut earlier = texts(&earlier);
        assert_eq!(earlier.len(), MAX_DAY_ACTIVITIES);
        let long = (4..19)
            .map(|hour| format!("activity {hour}"))
            .collect::<Vec<_>>();
        earlier.retain(|text| long.iter().any(|kept| kept == text));
        assert_eq!(earlier, long);
    }

    #[test]
    fn an_account_keeps_how_many_activities_the_day_held() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("facets/work/activities")).unwrap();
        fs::write(root.path().join("facets/work/facet.json"), "{}").unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let mut prepared = PreparedTalent::new("pulse".to_owned(), Map::new());
        prepared.config.insert("day".to_owned(), json!("20261003"));
        let counts = |held: usize| {
            let mut rows: Vec<Value> = (0..held)
                .map(|hour| {
                    json!({"id":format!("a{hour}"),"description":"at work","segments":[format!("{hour:02}0000_600")]})
                })
                .collect();
            rows.push(json!({"id":"private","description":"private","hidden":true,"segments":["230000_600"]}));
            fs::write(
                root.path().join("facets/work/activities/20261003.jsonl"),
                rows.iter()
                    .map(|row| format!("{row}\n"))
                    .collect::<String>(),
            )
            .unwrap();
            let window = window_value(&build_packet(&prepared, &context).unwrap().window);
            (
                window["day_activities"].clone(),
                window["day_total"].clone(),
            )
        };
        // The latest, and the longest of the rest up to the cap.
        assert_eq!(counts(20), (json!(MAX_DAY_ACTIVITIES + 1), json!(20)));
        assert_eq!(counts(5), (json!(5), json!(5)));
    }

    fn texts(units: &[Unit]) -> Vec<&str> {
        units
            .iter()
            .map(|unit| unit.value["activity"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn what_reaches_the_journal_late_is_told_where_it_happened() {
        let root = tempfile::tempdir().unwrap();
        let day = "20261003";
        fs::create_dir_all(root.path().join("facets/work/activities")).unwrap();
        fs::write(root.path().join("facets/work/facet.json"), "{}").unwrap();
        fs::write(
            root.path().join("facets/work/activities/20261003.jsonl"),
            [
                json!({"id":"walk","description":"Walked the river path","segments":["080000_600"]}),
                json!({"id":"plan","description":"Planned the workshop","segments":["150000_600"]}),
            ]
            .map(|row| format!("{row}\n"))
            .concat(),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let home = HomeContext::new(root.path(), Timestamp::now());
        let told = |unit_day: &str, segment: &str, text: &str| {
            let dir = format!("chronicle/{unit_day}/phone/{segment}/talents");
            fs::create_dir_all(root.path().join(&dir)).unwrap();
            fs::write(root.path().join(&dir).join("activity.md"), text).unwrap();
            let config = json!({"cadence_window":{"segments":[{"day":unit_day,"stream":"phone","segment":segment,"ts":9}]}});
            let held = day_activities(&home, day);
            let config = config.as_object().unwrap();
            let (units, note) = completed_since(config, &context, day, &held, &mut Vec::new());
            let (recent, earlier) = split_day(units, held);
            let owned = |units: &[Unit]| texts(units).join(" / ");
            (note.input_segments, owned(&recent), owned(&earlier))
        };
        assert_eq!(
            told(day, "073000_300", "Fed the hens"),
            (
                1,
                "Planned the workshop".to_owned(),
                "Fed the hens / Walked the river path".to_owned()
            )
        );
        assert_eq!(
            told(day, "151200_300", "Moved two tables"),
            (
                1,
                "Moved two tables".to_owned(),
                "Walked the river path / Planned the workshop".to_owned()
            )
        );
        // The day before is no news about this one.
        assert_eq!(told("20261002", "235000_300", "Locked up").0, 0);
    }

    #[test]
    fn bounded_batch_preserves_input_counts_and_missing_source_gaps() {
        let root = tempfile::TempDir::new().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let path = root
            .path()
            .join("chronicle/20260907/device/120000_300/talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("activity.md"), "current evidence").unwrap();
        let segments: Vec<_> = (0..10)
            .map(|ts| json!({"day":"20260907","segment":"120000_300","stream":"device","ts":ts}))
            .collect();
        let config = json!({"cadence_window":{"since_ms":1,"segments":segments,"activities":[{"day":"20260907","facet":"missing","activity":"missing","ts":20}]}});
        let mut gaps = Vec::new();
        let config = config.as_object().unwrap();
        let (read, window) = completed_since(config, &context, "20260907", &[], &mut gaps);
        assert_eq!(window.input_segments, 10);
        assert_eq!(window.input_activities, 1);
        assert_eq!(window.segments, MAX_UNITS);
        assert_eq!(window.activities, 0);
        assert_eq!(read.len(), MAX_UNITS);
        assert!(!window.gaps.is_empty());
    }

    #[test]
    fn completed_segment_keeps_named_attribution_beside_subjectless_summary() {
        let root = tempfile::tempdir().unwrap();
        let talents = root
            .path()
            .join("chronicle/20261017/device_audio/231713_12/talents");
        fs::create_dir_all(&talents).unwrap();
        fs::write(talents.join("activity.md"), "Checked the irrigation pump.").unwrap();
        let quote = "Maya checked the orchard irrigation pump this morning.";
        fs::write(
            talents.join("sense.json"),
            json!({
                "entities": [{"name":"Maya", "type":"Person", "source":"voice", "role":"mentioned", "context":"checked the orchard irrigation pump this morning"}],
                "quotes": [{"text":quote, "speaker":"unknown"}],
                "unrelated_field":"not part of the bounded evidence packet"
            })
            .to_string(),
        )
        .unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let config = json!({"cadence_window":{"segments":[{"day":"20261017", "stream":"device_audio", "segment":"231713_12", "ts":1}]}});
        let mut gaps = Vec::new();
        let config = config.as_object().unwrap();
        let (read, window) = completed_since(config, &context, "20261017", &[], &mut gaps);
        let segment = &read[0].value;
        assert_eq!(segment["activity"], "Checked the irrigation pump.");
        assert_eq!(segment["segment"], "231713_12");
        assert_eq!(segment["stream"], "device_audio");
        let evidence = &segment["supporting_evidence"];
        assert_eq!(evidence["quotes"][0]["text"], quote);
        assert_eq!(evidence["quotes"][0]["speaker"], "unknown");
        assert_eq!(evidence["entities"][0]["name"], "Maya");
        assert_eq!(evidence["entities"][0]["role"], "mentioned");
        assert!(!evidence.to_string().contains("unrelated_field"));
        assert_eq!(window.segments, 1);
        assert!(gaps.is_empty());
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_samples_the_recording_and_pulse_rechecks_every_word() {
        let root = tempfile::tempdir().unwrap();
        let dir =
            solstone_core_segment::glow::fixture_frames(root.path(), &[("voice", 0, b"voice")]);
        let talents = dir.join("talents");
        fs::create_dir(&talents).unwrap();
        for (len, expected) in [
            (1, vec![0, 4, 7, 11, 15, 19, 22, 26]),
            (205, vec![0, 7, 19, 26]),
        ] {
            let phrase = |i| format!("{} spoken phrase {i}.", "a".repeat(len));
            let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"state":"analyzed","handler":"transcribe"}});
            let lines = (0..27)
                .map(|i| json!({"text":phrase(i)}).to_string())
                .collect::<Vec<_>>()
                .join("\n");
            let source = dir.join("glow-0.gtext");
            fs::write(&source, format!("{header}\n{lines}\n")).unwrap();
            let quotes = (0..27)
                .rev()
                .chain([22, 22])
                .map(|i| json!({"text":phrase(i)}))
                .collect::<Vec<_>>();
            let mut sense = json!({"quotes":quotes});
            solstone_core_transcripts::ground_glow_quotes(&dir, sense.as_object_mut().unwrap());
            assert_eq!(sense["quotes"].as_array().unwrap().len(), 8);
            fs::write(talents.join("sense.json"), sense.to_string()).unwrap();
            let packet = read_sense_evidence(&dir, "segment", &mut vec![]);
            assert_eq!(
                packet["quotes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|q| q["text"].as_str().unwrap())
                    .collect::<Vec<_>>(),
                expected.into_iter().map(phrase).collect::<Vec<_>>()
            );
            fs::remove_file(source).unwrap();
            assert_eq!(
                read_sense_evidence(&dir, "segment", &mut vec![])["quotes"],
                json!([])
            );
        }
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_quotes_keep_unspaced_writing_as_it_was_said() {
        let root = tempfile::tempdir().unwrap();
        let dir =
            solstone_core_segment::glow::fixture_frames(root.path(), &[("voice", 0, b"voice")]);
        let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"state":"analyzed","handler":"transcribe"}});
        let spoken = [
            "明日の朝、庭のトマトに水をやります。",
            "我们下周把旧自行车修好。",
            "พรุ่งนี้เราจะไปตลาดกัน",
            "We will repaint the shed on Sunday.",
        ];
        let lines = spoken
            .iter()
            .map(|text| json!({"text":text}).to_string())
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(dir.join("glow-0.gtext"), format!("{header}\n{lines}\n")).unwrap();
        let mut sense = json!({"quotes":[
            {"text":"庭のトマトに水をやります"},
            {"text":"把旧自行车修好"},
            {"text":"เราจะไปตลาดกัน"},
            {"text":"repaint the shed on Sunday"},
            {"text":"庭のバラに水をやります"},
        ]});
        solstone_core_transcripts::ground_glow_quotes(&dir, sense.as_object_mut().unwrap());
        assert_eq!(
            sense["quotes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|quote| quote["text"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "庭のトマトに水をやります。",
                "把旧自行车修好。",
                "เราจะไปตลาดกัน",
                "repaint the shed on Sunday.",
            ]
        );
    }

    #[test]
    fn supporting_evidence_is_bounded_without_cutting_quotes_or_inventing_speakers() {
        let root = tempfile::tempdir().unwrap();
        let talents = root.path().join("talents");
        fs::create_dir(&talents).unwrap();
        let mut quotes = vec![json!({"text":"x".repeat(241), "speaker":"Maya"})];
        quotes.extend((0..10).map(|i| json!({"text":format!("Exact quote {i}."), "speaker":null})));
        let entities: Vec<_> = (0..10)
            .map(|i| json!({"name":format!("Person {i}"), "context":"reported a need", "role":"mentioned", "extra":"omit"}))
            .collect();
        fs::write(
            talents.join("sense.json"),
            json!({"quotes":quotes, "entities":entities}).to_string(),
        )
        .unwrap();
        let mut gaps = Vec::new();
        let evidence = read_sense_evidence(root.path(), "segment", &mut gaps);
        assert_eq!(evidence["quotes"].as_array().unwrap().len(), 4);
        assert_eq!(evidence["quotes"][0]["text"], "Exact quote 0.");
        assert!(evidence["quotes"][0]["speaker"].is_null());
        assert_eq!(evidence["entities"].as_array().unwrap().len(), 6);
        assert!(evidence["entities"][0].get("extra").is_none());
        assert!(gaps.is_empty());

        fs::write(talents.join("sense.json"), vec![b' '; SENSE_BYTES_MAX + 1]).unwrap();
        assert!(read_sense_evidence(root.path(), "segment", &mut gaps).is_null());
        assert!(
            gaps.last()
                .unwrap()
                .render(ENGLISH)
                .contains("exceeds the context limit")
        );
        fs::write(talents.join("sense.json"), b"{").unwrap();
        assert!(read_sense_evidence(root.path(), "segment", &mut gaps).is_null());
        fs::remove_file(talents.join("sense.json")).unwrap();
        assert!(read_sense_evidence(root.path(), "segment", &mut gaps).is_null());
    }

    #[test]
    fn without_a_requested_day_the_pulse_takes_the_journals_today() {
        let root = tempfile::TempDir::new().unwrap();
        let instant = "2026-09-30T12:00:00Z".parse::<Timestamp>().unwrap();
        let host_day = instant
            .to_zoned_datetime(solstone_core_journal_config::host_zone())
            .date();
        let (zone, expected) = [
            ("Pacific/Kiritimati", "20261001"),
            ("Etc/GMT+12", "20260930"),
        ]
        .into_iter()
        .map(|(name, expected)| (solstone_core_time::zone(name).unwrap(), expected))
        .find(|(zone, _)| instant.to_zoned_datetime(zone.clone()).date() != host_day)
        .expect("UTC+14 and UTC-12 never share a date");
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            json!({"identity": {"timezone": zone.iana_name().unwrap()}}).to_string(),
        )
        .unwrap();
        let home = HomeContext::new(root.path(), instant);
        let mut prepared = PreparedTalent::new("pulse".to_owned(), Map::new());
        assert_eq!(pulse_day(&prepared, &home), expected);
        prepared.config.insert("day".to_owned(), json!("20260101"));
        assert_eq!(pulse_day(&prepared, &home), "20260101");
    }

    #[test]
    fn normalizes_fenced_output_and_uses_reference_defaults() {
        // Derived from solstone/talent/pulse.py:339-423; Python is not runnable here.
        let summary = normalize_pulse(
            "text {\"title\":\"  A  \",\"one_sentence\":\"B\",\"full_details\":\"C\",\"needs_you\":[\" x \",null]} tail",
            &default_pulse(),
        );
        assert_eq!(summary.title, "A");
        assert_eq!(summary.needs_you, vec!["x"]);
        assert_eq!(
            normalize_pulse("not json", &default_pulse()).title,
            "summary unavailable"
        );
    }

    #[test]
    fn output_override_is_sorted_pretty_json() {
        // Derived from solstone/talent/pulse.py:423; Python is not runnable here.
        let state = PrePostState::Pulse(Box::new(PulsePreState {
            day: "20260907".to_owned(),
            default: default_pulse(),
            window: PulseWindowNote {
                segments: 0,
                activities: 0,
                input_segments: 0,
                input_activities: 0,
                day_activities: 0,
                day_total: 0,
                since_ms: Value::Null,
                gaps: Vec::new(),
            },
            completed_since: String::new(),
            day_so_far: String::new(),
            as_of: "2026-09-07T09:34:00-06:00".to_owned(),
            awareness: String::new(),
            recent_entities: String::new(),
            gaps: String::new(),
            voice: OwnerVoice::load(Path::new("no journal"), &[]),
        }));
        let prepared = PreparedTalent::new("pulse".to_owned(), Map::new());
        assert_eq!(
            output_override(
                r#"{"title":"T","one_sentence":"S","full_details":"D","needs_you":["N"]}"#,
                &prepared,
                &state,
            )
            .unwrap(),
            "{\n  \"full_details\": \"D\",\n  \"needs_you\": [\n    \"N\"\n  ],\n  \"one_sentence\": \"S\",\n  \"title\": \"T\"\n}"
        );
    }
}

#[cfg(test)]
mod empty_tests;
#[cfg(test)]
mod refusal_tests;
