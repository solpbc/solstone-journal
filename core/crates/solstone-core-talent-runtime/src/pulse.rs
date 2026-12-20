// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cadence-pulse hook stages.

use std::collections::BTreeMap;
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

const MAX_UNITS: usize = 8;
const MAX_NEEDS: usize = 7;
const TITLE_MAX: usize = 80;
const SENTENCE_MAX: usize = 240;
const DETAILS_MAX: usize = 1800;
const NEED_MAX: usize = 240;
const SENSE_BYTES_MAX: usize = 64 * 1024;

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
    since_ms: Value,
    gaps: Vec<Copy>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PulsePreState {
    day: String,
    default: PulseSummary,
    window: PulseWindowNote,
    completed_since: String,
    as_of: String,
    awareness: String,
    recent_entities: String,
    gaps: String,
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
    build_packet(prepared, context)
        .map(|state| PrePostState::Pulse(Box::new(state)))
        .map_err(|detail| RuntimeOutcome::Skipped {
            stage: "pulse".to_owned(),
            talent: prepared.name.clone(),
            reason: format!("pulse pre-hook failed: {detail}"),
        })
}

/// Missing, deleted or hidden completion references are not activity evidence.
pub fn unavailable_before_generate(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::Pulse(state)
            if state.window.segments == 0 && state.window.activities == 0 =>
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
    if reason != "no_activity" || pulse.window.segments != 0 || pulse.window.activities != 0 {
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
    // Preserve solstone/talent/pulse.py:393-423: normalization is shared with the write.
    serde_json::to_string_pretty(&summary_value(&normalize_pulse(output, &state.default)))
        .map_err(|error| stage_error("output_override", "pulse", prepared, error.to_string()))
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
    let (completed, mut window) = completed_since(&prepared.config, context, &mut gaps);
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
    window.gaps = gaps.clone();
    Ok(PulsePreState {
        day,
        default,
        window,
        completed_since: compact_json(completed),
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
    })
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

fn completed_since(
    config: &Map<String, Value>,
    context: &ExecutionContext,
    gaps: &mut Vec<Copy>,
) -> (Value, PulseWindowNote) {
    let window = config.get("cadence_window").and_then(Value::as_object);
    let mut segment_units = window
        .and_then(|value| value.get("segments"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    segment_units.retain(|unit| {
        !unit["stream"]
            .as_str()
            .is_some_and(|name| name.starts_with("lunchmoney."))
    });
    let activity_units = window
        .and_then(|value| value.get("activities"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let since_ms = window
        .and_then(|value| value.get("since_ms"))
        .cloned()
        .unwrap_or(Value::Null);
    let mut units = segment_units
        .iter()
        .filter_map(|unit| {
            unit.as_object()
                .cloned()
                .map(|unit| (unit_timestamp(&unit), "segment", unit))
        })
        .collect::<Vec<_>>();
    units.extend(activity_units.iter().filter_map(|unit| {
        unit.as_object()
            .cloned()
            .map(|unit| (unit_timestamp(&unit), "activity", unit))
    }));
    units.sort_by_key(|(ts, _, _)| std::cmp::Reverse(*ts));
    let mut segments = Vec::new();
    let mut activities = Vec::new();
    for (_, kind, unit) in units.into_iter().take(MAX_UNITS) {
        let Some(day) = unit.get("day").and_then(Value::as_str) else {
            gaps.push(Copy::MissingDay);
            continue;
        };
        if kind == "segment" {
            if let Some(value) = read_segment_activity(day, &unit, context, gaps) {
                segments.push(value);
            }
        } else if let Some(value) = read_activity(day, &unit, context, gaps) {
            activities.push(value);
        }
    }
    let note = PulseWindowNote {
        segments: segments.len(),
        activities: activities.len(),
        input_segments: segment_units.len(),
        input_activities: activity_units.len(),
        since_ms: since_ms.clone(),
        gaps: gaps.clone(),
    };
    (
        json!({"since_ms": since_ms, "input_segments": segment_units.len(), "input_activities": activity_units.len(), "segments": segments, "activities": activities}),
        note,
    )
}

fn unit_timestamp(unit: &Map<String, Value>) -> i64 {
    unit.get("ts")
        .and_then(Value::as_i64)
        .or_else(|| {
            unit.get("ts")
                .and_then(Value::as_str)
                .and_then(|value| value.parse().ok())
        })
        .unwrap_or(0)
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
    json!({"segments": window.segments, "activities": window.activities, "input_segments": window.input_segments, "input_activities": window.input_activities, "since_ms": window.since_ms, "gaps": window.gaps.iter().map(|gap| gap.render(ENGLISH)).collect::<Vec<_>>()})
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
        let (packet, window) = completed_since(config.as_object().unwrap(), &context, &mut gaps);
        assert_eq!(window.input_segments, 10);
        assert_eq!(window.input_activities, 1);
        assert_eq!(window.segments, 7);
        assert_eq!(window.activities, 0);
        assert_eq!(packet["segments"].as_array().unwrap().len(), 7);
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
        let (packet, window) = completed_since(config.as_object().unwrap(), &context, &mut gaps);
        let segment = &packet["segments"][0];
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
                since_ms: Value::Null,
                gaps: Vec::new(),
            },
            completed_since: String::new(),
            as_of: "2026-09-07T09:34:00-06:00".to_owned(),
            awareness: String::new(),
            recent_entities: String::new(),
            gaps: String::new(),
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
