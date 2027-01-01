// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Filesystem and native-store readers. This module performs no writes.
//!
//! It remains a single reader module until the pure projections are added as
//! separate modules. Those projections will have neither filesystem imports
//! nor a journal-root input, which makes their no-I/O boundary explicit.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use jiff::civil::{DateTime, Time};
use jiff::tz::Offset;
use jiff::{SignedDuration, Span, Timestamp, ZonedDateTime};
use serde_json::{Map, Value, json};
use solstone_core_brain::{brain_status_reply, inspect_brain_state, present_brain_inspection_in};
use solstone_core_entities::{ATTENDANCE_KINDS, ENTITIES_COPY};
use solstone_core_facets::{
    list_declared_facet_names, load_activity_records, load_current, read_facet_declaration,
};
use solstone_core_format::segment::estimate_duration_minutes;
use solstone_core_indexer_query::{NetworkRequest, load_entity_network};
use solstone_core_journal_io::{
    JournalRoot,
    operational_log::{OplogFormat, fold_oplogs},
};
use solstone_core_journal_stats_cli::HomeDayObservation;
use solstone_core_sol_link::client_status::{
    ClientActivityState, ClientAssessment, ClientCaptureState, ClientInspection,
    ConnectionFreshness, SourceDelivery, inspect_clients_at, rollup_client_capture_states,
};
use solstone_core_speaker_resolve::owner_provisional::{OwnerTierOutcome, resolve_owner_tier};
use solstone_core_system_health::{FilesystemHealthLogSource, TerminalEvent, read_terminal_states};
use solstone_core_time::Precision;
use solstone_core_window_catalog::text;

use crate::HomeContext;
use crate::model::{BacklogSource, BacklogValidity, FlowDocument, PulseNarrative};

const BRIEFING_MORNING_END_HOUR: u32 = solstone_core_system_health::OVERNIGHT_WINDOW_END_HOUR;
const BRIEFING_LATENESS_THRESHOLD_HOURS: u32 = 2;
const BRIEFING_EOD_HOUR: u32 = 20;

/// Count elapsed calendar days from the earliest live (non-backfill) chronicle
/// directory, clamped at or after `setup.completed_at` when present so
/// historical imports and backfills never age a brand-new journal past Day 1.
pub fn count_journal_age_days(context: &HomeContext) -> i64 {
    let journal = context.journal_root();
    count_journal_age_days_with(context, |day| {
        solstone_core_segment::day_is_backfill_only(journal, day)
    })
}

fn count_journal_age_days_with(
    context: &HomeContext,
    mut is_backfill_only: impl FnMut(&str) -> bool,
) -> i64 {
    let journal = context.journal_root();
    let Ok(days) = solstone_core_journal_io::day_dirs(journal) else {
        return 0;
    };
    let setup_day = solstone_core_segment::setup_completed_at_ms(journal).and_then(|ms| {
        let ts = jiff::Timestamp::from_millisecond(ms).ok()?;
        Some(context.zone().to_datetime(ts).date())
    });
    let mut days = days.into_keys().collect::<Vec<_>>();
    days.sort_unstable();
    let earliest = match setup_day {
        None => days.iter().find_map(|day| {
            let parsed = solstone_core_time::parse_day(day)?;
            (!is_backfill_only(day)).then_some(parsed)
        }),
        Some(setup) => {
            // Any live day on or before `setup` clamps to `setup`, so probing
            // `<= setup_key` descending first proves `min(live_days) <= setup`
            // without scanning thousands of pre-setup historical days.
            let setup_key = solstone_core_time::day_key(setup);
            let split = days.partition_point(|day| day.as_str() <= setup_key.as_str());
            let has_live_at_or_before_setup = days[..split]
                .iter()
                .rev()
                .any(|day| solstone_core_time::parse_day(day).is_some() && !is_backfill_only(day));
            if has_live_at_or_before_setup {
                Some(setup)
            } else {
                days[split..].iter().find_map(|day| {
                    let parsed = solstone_core_time::parse_day(day)?;
                    (!is_backfill_only(day)).then_some(parsed)
                })
            }
        }
    };
    earliest
        .and_then(|day| context.local_date().since(day).ok())
        .map(|span| i64::from(span.get_days()).max(0))
        .unwrap_or(0)
}

/// Read `chronicle/<day>/talents/flow.md` without creating its parent directories.
pub fn load_flow_md(context: &HomeContext, day: &str, latest: Option<i64>) -> FlowDocument {
    let path = day_root(context, day).join("talents/flow.md");
    match fs::read_to_string(&path) {
        Ok(content) => {
            let modified_at = path
                .metadata()
                .ok()
                .and_then(|metadata| metadata.modified().ok())
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
            let within_time = latest.is_none_or(|latest| {
                modified_at.is_some_and(|time| {
                    i64::try_from(time.as_millis()).is_ok_and(|at| at <= latest)
                })
            });
            FlowDocument {
                content: within_time.then_some(content),
                updated_at: modified_at
                    .filter(|_| within_time)
                    .map(|duration| duration.as_secs_f64()),
            }
        }
        Err(_) => FlowDocument {
            content: None,
            updated_at: None,
        },
    }
}

/// Read the newest valid day-accumulator record for a name, skipping malformed JSONL rows.
pub fn read_latest(
    context: &HomeContext,
    day: &str,
    name: &str,
    lookback_days: u32,
) -> Option<Value> {
    read_latest_at(context, day, name, lookback_days, None)
}

fn read_latest_at(
    context: &HomeContext,
    day: &str,
    name: &str,
    lookback_days: u32,
    latest: Option<i64>,
) -> Option<Value> {
    latest_record(context, day, name, lookback_days, latest).map(|(_, _, row)| Value::Object(row))
}

fn latest_record(
    context: &HomeContext,
    day: &str,
    name: &str,
    lookback_days: u32,
    latest: Option<i64>,
) -> Option<(std::path::PathBuf, usize, Map<String, Value>)> {
    let start = solstone_core_time::parse_day(day)?;
    for offset in 0..=lookback_days {
        let probe = solstone_core_time::day_key(
            start
                .checked_sub(Span::new().days(i64::from(offset)))
                .ok()?,
        );
        let path = day_root(context, &probe)
            .join("talents")
            .join(format!("{name}.jsonl"));
        let row = read_jsonl_objects(&path)
            .into_iter()
            .enumerate()
            .filter(|(_, row)| {
                latest.is_none_or(|latest| {
                    row.get("ts")
                        .and_then(Value::as_i64)
                        .is_some_and(|at| at <= latest)
                })
            })
            .max_by_key(|(index, row)| {
                (row.get("ts").and_then(Value::as_i64).unwrap_or(0), *index)
            });
        if let Some((idx, row)) = row {
            return Some((path, idx, row));
        }
    }
    None
}

/// Read today's pulse narrative from the pulse accumulator.
pub fn load_pulse_narrative(context: &HomeContext, day: &str) -> PulseNarrative {
    load_pulse_narrative_at(context, day, None)
}

pub(crate) fn load_pulse_narrative_at(
    context: &HomeContext,
    day: &str,
    latest: Option<i64>,
) -> PulseNarrative {
    let Some((path, idx, mut record)) = latest_record(context, day, "pulse", 0, latest) else {
        return empty_pulse();
    };
    if context.locale() != "en-US"
        && let Some(receipts) =
            solstone_core_format::talent_display::read(context.journal_root(), &path)
        && let Some(receipt) = receipts.get(idx.to_string())
    {
        solstone_core_format::talent_display::project_pulse(&mut record, receipt, context.locale());
    }
    let Some(content) = record
        .get("full_details")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
    else {
        return empty_pulse();
    };
    let needs = record
        .get("needs_you")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|value| match value {
            Value::String(value) => value.to_owned(),
            value => value.to_string(),
        })
        .filter(|value| !value.trim_matches('"').trim().is_empty())
        .collect();
    let updated_at = record
        .get("ts")
        .and_then(Value::as_i64)
        .and_then(|ms| Timestamp::from_millisecond(ms).ok())
        .map(solstone_core_time::utc_rfc3339);
    PulseNarrative {
        content: Some(content.to_owned()),
        updated_at,
        needs,
        window: record
            .get("window")
            .cloned()
            .and_then(|value| serde_json::from_value(value).ok()),
        run: crate::account_run::pulse_run(context.journal_root(), &record),
    }
}

/// Raw day stats from the corrected chronicle path; no freshness policy is applied.
pub fn load_stats(context: &HomeContext, day: &str) -> Value {
    read_json_value(&day_root(context, day).join("stats.json")).unwrap_or_else(|| json!({}))
}

/// Raw prior-day stats from the corrected chronicle path.
pub fn load_yesterday_stats(context: &HomeContext) -> Option<Value> {
    read_json_value(&day_root(context, &context.yesterday()).join("stats.json"))
}

pub(crate) fn read_home_day(context: &HomeContext, day: &str) -> Option<HomeDayObservation> {
    solstone_core_journal_stats_cli::read_home_day(context.journal_root(), day)
        .ok()
        .flatten()
}

/// Return declared facets, including muted facets and excluding directories without `facet.json`.
pub fn all_facet_names(context: &HomeContext) -> Vec<String> {
    list_declared_facet_names(context.journal_root()).unwrap_or_default()
}

/// Return declared facets whose declaration is not muted.
pub fn enabled_facet_names(context: &HomeContext) -> Vec<String> {
    all_facet_names(context)
        .into_iter()
        .filter(|facet| {
            read_facet_declaration(context.journal_root(), facet)
                .ok()
                .flatten()
                .is_none_or(|declaration| declaration.muted != Some(true))
        })
        .collect()
}

/// The local clock time a segment directory name stands for. `HHMMSS_<length>`
/// is the reference spelling; anything else has no time of its own.
fn segment_clock(segment: &str) -> Option<Time> {
    solstone_core_format::segment::segment_start_and_end_seconds(segment)?
        .0
        .clock()
}

/// When an activity happened: the start of the earliest segment it covers, in
/// the day's own local clock. `created_at` is when the record was written,
/// which is a different fact — a talent run that writes an evening's records at
/// 10:55 PM stamps every one of them 10:55 PM. G1-201.
fn activity_started_at(day: &str, record: &Map<String, Value>) -> Option<DateTime> {
    let date = solstone_core_time::parse_day(day)?;
    let start = record
        .get("segments")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(Value::as_str)
        .filter_map(segment_clock)
        .min()?;
    Some(date.to_datetime(start))
}

/// An activity that spans two facets is written once per facet under one id, so
/// the pulse listed it twice and counted it twice. Collapse the copies onto the
/// first one, keeping every facet it touched and every description written for
/// it rather than dropping one. G1-205.
fn merge_faceted_activity(kept: &mut Map<String, Value>, other: &Map<String, Value>) {
    let mut facets = kept
        .get("facets")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .or_else(|| {
            kept.get("facet")
                .and_then(Value::as_str)
                .map(|facet| vec![facet.to_owned()])
        })
        .unwrap_or_default();
    if let Some(facet) = other.get("facet").and_then(Value::as_str)
        && !facets.iter().any(|known| known == facet)
    {
        facets.push(facet.to_owned());
    }
    kept.insert("facets".to_owned(), facets.into());
    for field in ["description", "title"] {
        let addition = other
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let existing = kept
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if addition.is_empty() || existing.contains(addition) {
            continue;
        }
        let merged = if existing.is_empty() {
            addition.to_owned()
        } else {
            format!("{existing} {addition}")
        };
        kept.insert(field.to_owned(), merged.into());
    }
}

/// Collect the whole day's activity records.
///
/// Each row carries `display_time`: when the activity happened, not when its
/// record was written, and the list is ordered by the same value.
pub fn collect_activities(context: &HomeContext, day: &str, latest: Option<i64>) -> Vec<Value> {
    let zone = context.zone();
    let mut collected: Vec<Map<String, Value>> = Vec::new();
    let mut positions: BTreeMap<String, usize> = BTreeMap::new();
    let day_records = all_facet_names(context)
        .into_iter()
        .flat_map(|facet| {
            displayed_activity_records(context, &facet, day)
                .into_iter()
                .filter(move |record| {
                    latest.is_none_or(|latest| {
                        record
                            .get("created_at")
                            .and_then(Value::as_i64)
                            .is_some_and(|at| at <= latest)
                    })
                })
                .map(move |record| (facet.clone(), record))
        })
        .collect::<Vec<_>>();
    let source_labels = day_source_labels(context, day, &day_records);
    for ((facet, mut record), source_label) in day_records.into_iter().zip(source_labels) {
        let created = record
            .get("created_at")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        if let Some(label) = source_label {
            record.insert("source_label".to_owned(), label.into());
        }
        // One shape for both arms: RFC 3339 in the journal's day
        // coordinate. The segment arm used to emit a naive local time and
        // the write-time arm a UTC instant, so two rows on one list were
        // read on two different clocks (F-6).
        record.insert(
            "display_time".to_owned(),
            activity_started_at(day, &record)
                .and_then(|start| solstone_core_time::from_local(zone, start).earliest())
                .or_else(|| {
                    Timestamp::from_millisecond(created)
                        .ok()
                        .map(|time| time.to_zoned_datetime(zone.clone()))
                })
                .map(|time| solstone_core_time::zoned_rfc3339(&time, Precision::AutoSi, false))
                .unwrap_or_default()
                .into(),
        );
        record.insert("facet".to_owned(), facet.clone().into());
        let id = record
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match positions.get(&id) {
            Some(&position) if !id.is_empty() => {
                let (kept, merged) = (&mut collected[position], &record);
                merge_faceted_activity(kept, merged);
                // Concurrency is per facet, so the copy that ran alongside
                // another stream lends the merged row its source.
                if !kept.contains_key("source_label")
                    && let Some(label) = merged.get("source_label")
                {
                    kept.insert("source_label".to_owned(), label.clone());
                }
            }
            _ => {
                if !id.is_empty() {
                    positions.insert(id, collected.len());
                }
                collected.push(record);
            }
        }
    }
    let mut rows = collected
        .into_iter()
        .map(|record| {
            let ordered = activity_started_at(day, &record)
                .and_then(|start| solstone_core_time::from_local(zone, start).earliest())
                .map(|start| start.timestamp().as_millisecond())
                .or_else(|| record.get("created_at").and_then(Value::as_i64))
                .unwrap_or(0);
            (ordered, Value::Object(record))
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|(ordered, _)| std::cmp::Reverse(*ordered));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// The source phrase for each of a day's records, in order: set only on a
/// record that ran alongside a same-facet record from another capture stream.
fn day_source_labels(
    context: &HomeContext,
    day: &str,
    records: &[(String, Map<String, Value>)],
) -> Vec<Option<String>> {
    let placed = records
        .iter()
        .map(|(facet, record)| crate::sources::Placed { facet, record })
        .collect::<Vec<_>>();
    crate::sources::concurrent_source_labels_in(
        context.journal_root(),
        day,
        &placed,
        context.locale(),
    )
}

fn displayed_activity_records(
    context: &HomeContext,
    facet: &str,
    day: &str,
) -> Vec<Map<String, Value>> {
    let mut records =
        load_activity_records(context.journal_root(), facet, day, false).unwrap_or_default();
    if context.locale() != "en-US" {
        let path =
            solstone_core_format::talent_display::activity_path(context.journal_root(), facet, day);
        if let Some(receipts) =
            solstone_core_format::talent_display::read(context.journal_root(), &path)
        {
            for record in &mut records {
                solstone_core_format::talent_display::project_story(
                    record,
                    &receipts,
                    context.locale(),
                );
            }
        }
    }
    for record in &mut records {
        solstone_core_format::reaction_display::project(record, context.locale());
        solstone_core_format::talent_display::project_numbered_speech(record);
    }
    records
}

/// Collect enabled-facet activity records and use the native duration estimator.
pub fn collect_top_activities_yesterday(context: &HomeContext) -> Vec<Value> {
    let day = context.yesterday();
    let day_records = enabled_facet_names(context)
        .into_iter()
        .flat_map(|facet| {
            displayed_activity_records(context, &facet, &day)
                .into_iter()
                .map(move |record| (facet.clone(), record))
        })
        .collect::<Vec<_>>();
    let source_labels = day_source_labels(context, &day, &day_records);
    let fallback_title = "journal.window.home.activity.title.fallback";
    let mut rows = day_records
        .into_iter()
        .zip(source_labels)
        .map(|((facet, mut record), source_label)| {
            let segments = record
                .get("segments")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let title = record
                .get("description")
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned)
                .or_else(|| {
                    record
                        .get("activity")
                        .and_then(Value::as_str)
                        .filter(|text| !text.trim().is_empty())
                        .map(|text| title_case(&text.replace('_', " ")))
                });
            let untitled = title.is_none();
            let title = title
                .unwrap_or_else(|| text(solstone_core_window_catalog::ENGLISH, fallback_title));
            record.insert("facet".to_owned(), facet.into());
            record.insert("title".to_owned(), title.into());
            record.insert(
                "duration_minutes".to_owned(),
                estimate_duration_minutes(&segments).into(),
            );
            if let Some(label) = source_label {
                record.insert("source_label".to_owned(), label.into());
            }
            (Value::Object(record), untitled)
        })
        .collect::<Vec<_>>();
    rows.sort_by(|(left, _), (right, _)| {
        right
            .get("duration_minutes")
            .and_then(Value::as_u64)
            .cmp(&left.get("duration_minutes").and_then(Value::as_u64))
            .then_with(|| {
                left.get("title")
                    .and_then(Value::as_str)
                    .cmp(&right.get("title").and_then(Value::as_str))
            })
            .then_with(|| {
                left.get("facet")
                    .and_then(Value::as_str)
                    .cmp(&right.get("facet").and_then(Value::as_str))
            })
    });
    rows.into_iter()
        .map(|(mut row, untitled)| {
            if untitled && context.locale() != solstone_core_window_catalog::ENGLISH {
                row["title"] = text(context.locale(), fallback_title).into();
            }
            row
        })
        .collect()
}

/// Read the daily artifact that supplies the requested presentation day.
pub fn morning_briefing_path(context: &HomeContext, day: &str) -> Option<std::path::PathBuf> {
    let presentation = solstone_core_time::parse_day(day)?;
    let dates = crate::briefing::BriefingDates::for_presentation(presentation)?;
    Some(
        day_root(context, &solstone_core_time::day_key(dates.analysis))
            .join("talents/morning_briefing.json"),
    )
}

/// Load only a daily summary document with the required root keys.
pub fn load_briefing(context: &HomeContext, day: &str) -> Option<Value> {
    let briefing = read_json_value(&morning_briefing_path(context, day)?)?;
    let object = briefing.as_object()?;
    ["metadata", "yesterday"]
        .iter()
        .all(|key| object.contains_key(*key))
        .then_some(briefing)
}

/// Render the non-empty daily summary sections without reading the filesystem.
pub fn render_briefing_sections(briefing: &Value) -> BTreeMap<String, String> {
    let mut sections = BTreeMap::new();
    let yesterday = briefing
        .get("yesterday")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| format!("- {text}"))
        .collect::<Vec<_>>()
        .join("\n");
    if !yesterday.is_empty() {
        sections.insert("yesterday".to_owned(), yesterday);
    }
    sections
}
/// Report briefing existence, validity, and optional generated label.
pub fn briefing_freshness(context: &HomeContext, day: &str) -> Value {
    if !morning_briefing_path(context, day).is_some_and(|path| path.is_file()) {
        return json!({"exists": false, "valid": false, "generated_label": null});
    }
    let Some(briefing) = load_briefing(context, day) else {
        return json!({"exists": true, "valid": false, "generated_label": null});
    };
    let label = briefing
        .pointer("/metadata/generated")
        .and_then(Value::as_str)
        .and_then(|value| solstone_core_time::parse_rfc3339(value).ok())
        .map(|time| {
            Offset::UTC
                .to_datetime(time.timestamp())
                .strftime("%-I:%M%p")
                .to_string()
                .to_lowercase()
        });
    json!({"exists": true, "valid": true, "generated_label": label})
}

/// Whether the overnight window — the hours in which the overnight review and
/// the morning briefing are produced — has actually passed for the local day.
/// Before it has, nothing overnight can be reported as having failed to finish.
pub fn overnight_window_passed(local_hour: u32) -> bool {
    local_hour >= BRIEFING_MORNING_END_HOUR
}

pub fn compute_briefing_phase(
    segment_count: i64,
    hour: u32,
    briefing_exists: bool,
) -> &'static str {
    if hour >= BRIEFING_EOD_HOUR {
        "eod"
    } else if !briefing_exists && hour < BRIEFING_MORNING_END_HOUR {
        "pending"
    } else if briefing_exists && (segment_count == 0 || hour < BRIEFING_MORNING_END_HOUR) {
        "morning"
    } else if briefing_exists && segment_count > 0 {
        "active"
    } else if !briefing_exists {
        // Between the morning end and the evening a briefing that was never
        // prepared used to fall through to "eod", which renders no card at all.
        // Silence is the worst failure mode: name the gap instead.
        "missing"
    } else {
        "eod"
    }
}

/// The briefing clock is a wall-clock, day-scoped one: `now` is the instant in
/// the journal's local day coordinate, not UTC.
pub fn briefing_lateness_state(now: &ZonedDateTime, phase: &str) -> Value {
    let due = i8::try_from(BRIEFING_MORNING_END_HOUR)
        .ok()
        .and_then(|hour| Time::new(hour, 0, 0, 0).ok())
        .and_then(|due| now.with().time(due).build().ok())
        .expect("valid briefing due time");
    let hour = u32::from(now.hour().unsigned_abs());
    let late = phase == "missing"
        || (phase == "pending"
            && hour > BRIEFING_MORNING_END_HOUR + BRIEFING_LATENESS_THRESHOLD_HOURS);
    json!({"late": late, "late_hours": if late { (now.timestamp().duration_since(due.timestamp()).as_secs() / 3600).max(0) } else { 0 }})
}

/// Read serialized root backlog data without generating it.
pub fn load_backlog_source(context: &HomeContext) -> BacklogSource {
    let saved_lane = solstone_core_journal_config::saved_thinking_lane(context.journal_root());
    let value = match solstone_core_system_health::read_health_observation(context.journal_root()) {
        Ok(value) => value,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let validity = solstone_core_system_health::summary_not_yet(
                context.journal_root(),
                context.now_local().datetime(),
            )
            .map_or(BacklogValidity::Missing, BacklogValidity::NotYet);
            return BacklogSource {
                backlog: None,
                validity,
                generated_at: None,
                saved_lane,
            };
        }
        Err(_) => {
            return BacklogSource {
                backlog: None,
                validity: BacklogValidity::Unparseable,
                generated_at: None,
                saved_lane,
            };
        }
    };
    let Some(object) = value.as_object() else {
        return BacklogSource {
            backlog: None,
            validity: BacklogValidity::Malformed,
            generated_at: None,
            saved_lane,
        };
    };
    let generated_at = object
        .get("generated_at")
        .and_then(Value::as_str)
        .map(str::to_owned);
    match object.get("backlog") {
        None => BacklogSource {
            backlog: None,
            validity: BacklogValidity::NoBacklogKey,
            generated_at,
            saved_lane,
        },
        Some(Value::Object(backlog)) => BacklogSource {
            backlog: Some(backlog.clone()),
            validity: BacklogValidity::Valid,
            generated_at,
            saved_lane,
        },
        _ => BacklogSource {
            backlog: None,
            validity: BacklogValidity::Malformed,
            generated_at,
            saved_lane,
        },
    }
}

/// Produce health-web-compatible rows from serialized backlog day entries.
pub fn stuck_day_rows(backlog: &Map<String, Value>) -> Vec<Value> {
    backlog
        .get("days")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("stuck"))
        .cloned()
        .collect()
}

/// Read current awareness without creating the awareness directory.
pub fn load_awareness(context: &HomeContext) -> Value {
    load_current(context.journal_root()).unwrap_or_else(|_| json!({}))
}

pub(crate) enum Attention {
    RecentImport { context: String },
}

impl Attention {
    pub(crate) fn project(&self, locale: &str) -> Value {
        let (label, context) = match self {
            Self::RecentImport { context } => (
                text(locale, "journal.window.home.attention.import.complete"),
                context,
            ),
        };
        json!({"placeholder_text": label, "context_lines": [context]})
    }
}

/// Return the highest-priority generic attention item (recent import completion).
pub fn resolve_attention(context: &HomeContext, awareness: &Value) -> Option<Value> {
    read_attention(context, awareness).map(|notice| notice.project(context.locale()))
}

pub(crate) fn read_attention(context: &HomeContext, awareness: &Value) -> Option<Attention> {
    let imports = awareness.get("imports")?.as_object()?;
    let (Some(completed), Some(summary)) = (
        imports.get("last_completed").and_then(Value::as_str),
        imports.get("last_result_summary").and_then(Value::as_str),
    ) else {
        return None;
    };
    // The imports block records local wall time (`20260515T12:00:00`), read in
    // the journal's day coordinate; an RFC 3339 instant is accepted as well.
    let completed = DateTime::strptime("%Y%m%dT%H:%M:%S", completed)
        .ok()
        .and_then(|wall| {
            solstone_core_time::from_local(context.zone(), wall)
                .earliest()
                .map(|local| local.timestamp())
        })
        .or_else(|| {
            solstone_core_time::parse_rfc3339(completed)
                .ok()
                .map(|instant| instant.timestamp())
        })?;
    (context.now_utc.duration_since(completed) < SignedDuration::from_hours(1)).then(|| Attention::RecentImport {
        context: format!("System health: import recently completed — {summary}. If user asks what needs attention, mention the new import."),
    })
}

/// Summarize one day of health JSONL without freshness gating. The terminal-state
/// fold is delegated to system-health so outstanding failures remain distinct.
pub fn summarize_pipeline_day(context: &HomeContext, day: &str) -> Value {
    let mut summary = json!({"day":day,"generated_at":context.now_ms(),"status":"healthy","anomalies":[],"runs":{"daily":{"count":0,"duration_ms_total":0},"activity":{"count":0,"duration_ms_total":0},"on_demand":{"count":0,"duration_ms_total":0}},"talents":{"dispatched":0,"completed":0,"failed":0,"outstanding_failed":0,"skipped":0,"capped":0,"failed_list":[],"failed_list_truncated":false},"activities":{"detected":0,"persisted":0,"talents_fired":false},"exhausted_segments":{"count":0,"segments":[]}});
    let directory = day_root(context, day).join("health");
    if !directory.is_dir() {
        if day < context.today().as_str() {
            summary["status"] = "stale".into();
            summary["anomalies"]
                .as_array_mut()
                .unwrap()
                .push(json!({"kind":"segments_not_thought","error":"no_health_dir"}));
        }
        return summary;
    }
    let Ok(logs) = think_oplogs(context, day) else {
        summary["status"] = "unknown".into();
        summary["anomalies"] = json!([{"kind":"pipeline_unavailable","error":"scan_failed"}]);
        return summary;
    };
    for (run, rows) in logs {
        let mode = match run.as_str() {
            "daily" => Some("daily"),
            "activity" => Some("activity"),
            "segment" | "segments" | "settle" => Some("on_demand"),
            _ => None,
        };
        let Some(mode) = mode else {
            continue;
        };
        summary["runs"][mode]["count"] = summary["runs"][mode]["count"]
            .as_i64()
            .unwrap_or(0)
            .saturating_add(1)
            .into();
        for row in rows {
            if row
                .get("day")
                .and_then(Value::as_str)
                .is_some_and(|row_day| row_day != day)
            {
                continue;
            }
            match row.get("event").and_then(Value::as_str) {
                Some("talent.dispatch") => bump(&mut summary, "/talents/dispatched"),
                Some("talent.complete") => bump(&mut summary, "/talents/completed"),
                Some("talent.fail") => bump(&mut summary, "/talents/failed"),
                Some("talent.skip")
                    if row.get("reason").and_then(Value::as_str) == Some("capped") =>
                {
                    bump(&mut summary, "/talents/capped")
                }
                Some("talent.skip") => bump(&mut summary, "/talents/skipped"),
                Some("activity.detected") => bump(&mut summary, "/activities/detected"),
                Some("activity.persisted") => bump(&mut summary, "/activities/persisted"),
                Some("run.complete") => {
                    let duration = row.get("duration_ms").and_then(Value::as_i64).unwrap_or(0);
                    summary["runs"][mode]["duration_ms_total"] =
                        summary["runs"][mode]["duration_ms_total"]
                            .as_i64()
                            .unwrap_or(0)
                            .saturating_add(duration)
                            .into();
                }
                _ => {}
            }
            if row.get("mode").and_then(Value::as_str) == Some("activity")
                && matches!(
                    row.get("event").and_then(Value::as_str),
                    Some("talent.dispatch") | Some("talent.complete") | Some("talent.fail")
                )
            {
                summary["activities"]["talents_fired"] = true.into();
            }
        }
    }
    if summary["activities"]["detected"].as_i64().unwrap_or(0) > 0
        && !summary["activities"]["talents_fired"]
            .as_bool()
            .unwrap_or(false)
    {
        summary["anomalies"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind":"activity_agents_missing"}));
    }
    if day < context.today().as_str()
        && summary["runs"]["daily"]["count"].as_i64().unwrap_or(0) == 0
    {
        summary["anomalies"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind":"daily_agents_missing"}));
    }
    let source = FilesystemHealthLogSource::new(context.journal_root());
    if let Ok(states) = read_terminal_states(&source, day, true) {
        let mut outstanding = states
            .value
            .into_iter()
            .filter(|(_, state)| state.latest_event == TerminalEvent::Fail)
            .map(|(unit, state)| {
                json!({"mode":unit.mode,"name":unit.name,"use_id":state.use_id,"state":state.state})
            })
            .collect::<Vec<_>>();
        outstanding.sort_by(|left, right| {
            left["name"]
                .as_str()
                .cmp(&right["name"].as_str())
                .then_with(|| left["mode"].as_str().cmp(&right["mode"].as_str()))
                .then_with(|| left["use_id"].as_str().cmp(&right["use_id"].as_str()))
        });
        summary["talents"]["outstanding_failed"] = outstanding.len().into();
        summary["talents"]["failed_list"] = outstanding
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .into();
        summary["talents"]["failed_list_truncated"] = (outstanding.len() > 20).into();
        for failure in outstanding.into_iter().take(20) {
            let mut anomaly = failure.as_object().cloned().unwrap_or_default();
            anomaly.insert("kind".to_owned(), "talent_failure".into());
            summary["anomalies"]
                .as_array_mut()
                .unwrap()
                .push(Value::Object(anomaly));
        }
    } else {
        summary["status"] = "unknown".into();
        summary["anomalies"] =
            json!([{"kind":"pipeline_unavailable","error":"terminal_scan_failed"}]);
        return summary;
    }
    if summary["anomalies"]
        .as_array()
        .is_some_and(|rows| !rows.is_empty())
    {
        summary["status"] = "stale".into();
    }
    summary
}

/// Resolve the current capture-health rollup from certificate-authorized clients.
pub fn get_capture_health(context: &HomeContext) -> Value {
    let descriptions = solstone_core_sol_link::read_descriptions(context.journal_root()).ok();
    let declarations =
        solstone_core_sol_link::source_declarations::read(context.journal_root()).ok();
    capture_health_json_with(
        &inspect_clients_at(context.journal_root(), context.now_ms()),
        descriptions.as_ref(),
        declarations.as_ref(),
    )
}

/// The newest import whose content is here, while no device has delivered:
/// until then it is the only thing the owner can have put in. Finding it reads
/// the import's whole record, so it is for the views that say so and not part
/// of every health read.
pub(crate) fn first_import(context: &HomeContext, capture_health: &Value) -> Option<Value> {
    if capture_health["status"] != "no_clients" {
        return None;
    }
    let id = solstone_core_import::import_trash::newest_import_held(context.journal_root())?;
    Some(json!({"id": id, "href": format!("/app/import/{id}")}))
}

#[cfg(test)]
pub(crate) fn capture_health_json(inspection: &ClientInspection) -> Value {
    capture_health_json_with(inspection, None, None)
}

pub(crate) fn capture_health_json_with(
    inspection: &ClientInspection,
    descriptions: Option<
        &std::collections::BTreeMap<String, solstone_core_sol_link::StoredClientDescription>,
    >,
    declarations: Option<
        &std::collections::BTreeMap<
            String,
            solstone_core_sol_link::source_declarations::Declaration,
        >,
    >,
) -> Value {
    let (rows, activity, registry) = match inspection {
        ClientInspection::LedgerUnavailable { .. } => {
            return json!({
                "status": "unknown",
                "clients": [],
                "unassessed": [],
                "registry": "registry_unknown",
            });
        }
        ClientInspection::Empty { clients, activity } => {
            (clients.as_slice(), *activity, "registry_empty")
        }
        ClientInspection::Ready { clients, activity } => {
            (clients.as_slice(), *activity, "registry_complete")
        }
    };
    let canonical_labels = {
        let entries: Vec<_> = rows.iter().map(|row| row.client_entry.clone()).collect();
        let empty = std::collections::BTreeMap::new();
        solstone_core_sol_link::disambiguated_labels(&entries, descriptions.unwrap_or(&empty), "")
    };
    if matches!(
        activity,
        ClientActivityState::Unreadable | ClientActivityState::Malformed
    ) {
        return json!({
            "status": "unknown",
            "clients": [],
            "unassessed": rows
                .iter()
                .map(|row| {
                    unassessed_client_row(row, descriptions, declarations, &canonical_labels)
                })
                .collect::<Vec<_>>(),
            "registry": registry,
        });
    }
    let unassessed = rows
        .iter()
        .filter(|row| {
            row.capture_state == ClientCaptureState::NoCapture
                && !is_cli_no_capture_client(row, descriptions)
        })
        .map(|row| unassessed_client_row(row, descriptions, declarations, &canonical_labels))
        .collect::<Vec<_>>();
    let Some(status) = rollup_client_capture_states(rows) else {
        let effective_registry = if !rows.is_empty() && unassessed.is_empty() {
            "no_eligible_records"
        } else {
            registry
        };
        return json!({
            "status": "no_clients",
            "clients": [],
            "unassessed": unassessed,
            "registry": effective_registry,
        });
    };
    let clients: Vec<Value> = rows
        .iter()
        .filter(|row| is_assessed_capture(row))
        .map(|row| home_client_row(row, descriptions, &canonical_labels))
        .collect();
    json!({
        "status": capture_state_name(status),
        "clients": clients,
        "unassessed": unassessed,
        "registry": registry,
    })
}

fn is_cli_no_capture_client(
    row: &ClientAssessment,
    descriptions: Option<
        &std::collections::BTreeMap<String, solstone_core_sol_link::StoredClientDescription>,
    >,
) -> bool {
    if row.capture_state != ClientCaptureState::NoCapture {
        return false;
    }
    let Some(reported) = descriptions
        .and_then(|map| map.get(&row.cid))
        .and_then(|stored| stored.reported.as_ref())
    else {
        return false;
    };
    (reported.app_id.as_deref() == Some("solstone") && reported.device_type.is_none())
        || reported.platform.as_deref() == Some("cli")
}

fn has_declared_quiet_sources(
    row: &ClientAssessment,
    declarations: Option<
        &std::collections::BTreeMap<
            String,
            solstone_core_sol_link::source_declarations::Declaration,
        >,
    >,
) -> bool {
    declarations
        .and_then(|map| map.get(&row.cid))
        .is_some_and(|decl| {
            decl.sources.iter().any(|source| {
                matches!(
                    source.state,
                    solstone_core_sol_link::source_declarations::State::On
                        | solstone_core_sol_link::source_declarations::State::Paused
                )
            })
        })
}

fn home_client_row(
    row: &ClientAssessment,
    descriptions: Option<
        &std::collections::BTreeMap<String, solstone_core_sol_link::StoredClientDescription>,
    >,
    canonical_labels: &std::collections::BTreeMap<String, String>,
) -> Value {
    let disambiguated = canonical_labels
        .get(&row.cid)
        .filter(|s| !s.is_empty())
        .cloned();
    let mut summary = json!({
        "name": row.display_name(descriptions),
        "disambiguated_label": disambiguated,
        "cid": row.cid,
        "cid_short": solstone_core_sol_link::cid_short_16(&row.cid),
        // One rule for "this device is failing", shared with health's client
        // rows (convey-shell clients.rs): the capture state, and nothing else.
        // Home used to add "has any ingest rejection", so a stale device with an
        // old rejection was named on one surface and not the other (F-8).
        "failing": row.capture_state == ClientCaptureState::Degraded,
        "capture_elapsed_ms": row.capture_elapsed_ms,
        "last_seen": row.last_seen_at,
        "last_accepted_ingest_at": row.last_accepted_ingest_at,
        "last_accepted_segment": row.last_accepted_segment,
        "status": capture_state_name(row.capture_state),
        "reach": reach_name(row),
    });
    if let Some(rejection) = &row.ingest_rejection {
        summary["ingest_rejection"] =
            serde_json::to_value(rejection).expect("rejection serializes");
    }
    if !row.source_delivery.is_empty() {
        summary["source_delivery"] = Value::Object(
            row.source_delivery
                .iter()
                .map(|(source, delivery)| {
                    (
                        source.clone(),
                        json!({
                            "state": source_delivery_name(delivery.state),
                            "elapsed_ms": delivery.elapsed_ms,
                            "ingest_rejection": delivery.ingest_rejection,
                        }),
                    )
                })
                .collect(),
        );
    }
    summary
}

fn source_delivery_name(state: SourceDelivery) -> &'static str {
    match state {
        SourceDelivery::Current => "current",
        SourceDelivery::NeedsAttention => "needs_attention",
        SourceDelivery::Unknown => "unknown",
    }
}

fn unassessed_client_row(
    row: &ClientAssessment,
    descriptions: Option<
        &std::collections::BTreeMap<String, solstone_core_sol_link::StoredClientDescription>,
    >,
    declarations: Option<
        &std::collections::BTreeMap<
            String,
            solstone_core_sol_link::source_declarations::Declaration,
        >,
    >,
    canonical_labels: &std::collections::BTreeMap<String, String>,
) -> Value {
    let disambiguated = canonical_labels
        .get(&row.cid)
        .filter(|s| !s.is_empty())
        .cloned();
    json!({
        "name": row.display_name(descriptions),
        "disambiguated_label": disambiguated,
        "cid": row.cid,
        "cid_short": solstone_core_sol_link::cid_short_16(&row.cid),
        "reason": match row.capture_state {
            ClientCaptureState::NoCapture => {
                if has_declared_quiet_sources(row, declarations) {
                    "declared_quiet"
                } else {
                    "awaiting_first_delivery"
                }
            }
            ClientCaptureState::Unknown => "activity_unavailable",
            ClientCaptureState::Degraded
            | ClientCaptureState::Active
            | ClientCaptureState::Stale
            | ClientCaptureState::Offline => unreachable!("assessed capture state"),
        },
        "reach": reach_name(row),
    })
}

fn is_assessed_capture(row: &ClientAssessment) -> bool {
    matches!(
        row.capture_state,
        ClientCaptureState::Degraded
            | ClientCaptureState::Active
            | ClientCaptureState::Stale
            | ClientCaptureState::Offline
    )
}

fn capture_state_name(state: ClientCaptureState) -> &'static str {
    match state {
        ClientCaptureState::Unknown => "unknown",
        ClientCaptureState::NoCapture => "no_capture",
        ClientCaptureState::Degraded => "degraded",
        ClientCaptureState::Active => "active",
        ClientCaptureState::Stale => "stale",
        ClientCaptureState::Offline => "offline",
    }
}

fn reach_name(row: &ClientAssessment) -> &'static str {
    match row.connection {
        ConnectionFreshness::Unknown => "unknown",
        ConnectionFreshness::Known { reach, .. } => match reach {
            solstone_core_sol_link::client_status::ClientReach::Active => "active",
            solstone_core_sol_link::client_status::ClientReach::Stale => "stale",
            solstone_core_sol_link::client_status::ClientReach::Offline => "offline",
        },
    }
}

/// Newest accepted client ingest timestamp across paired clients.
pub fn last_observe_relative_seconds(context: &HomeContext) -> Option<i64> {
    let rows = match inspect_clients_at(context.journal_root(), context.now_ms()) {
        ClientInspection::Empty { clients, .. } | ClientInspection::Ready { clients, .. } => {
            clients
        }
        ClientInspection::LedgerUnavailable { .. } => return None,
    };
    rows.into_iter()
        .filter_map(|record| record.last_accepted_ingest_at)
        .filter_map(|timestamp| solstone_core_time::parse_rfc3339(&timestamp).ok())
        .map(|timestamp| timestamp.timestamp().as_millisecond())
        .max()
        .map(|last_seen| (context.now_ms() - last_seen) / 1000)
}

/// Read the edge index for an already-resolved principal. Card projection is deliberately phase two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionReadError;

pub fn load_connections_network(
    context: &HomeContext,
    principal: &Value,
    as_of: Option<Timestamp>,
) -> Result<Option<solstone_core_indexer_query::NetworkResponse>, ConnectionReadError> {
    let Some(principal_id) = principal
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    else {
        return Ok(None);
    };
    let request = NetworkRequest {
        limit: 12,
        evidence_limit: 1,
        // The card is about who is in the owner's life. A place that only
        // came up beside them is neither that nor somewhere they were.
        leave_out_came_up: true,
        as_of,
        ..NetworkRequest::default()
    };
    load_entity_network(
        context.journal_root(),
        principal_id,
        &request,
        None,
        &ATTENDANCE_KINDS,
        // The principal's id is its directory, which is what aliases map.
        &solstone_core_entities::edge_aliases(context.journal_root())
            .map_err(|_| ConnectionReadError)?,
    )
    .map(Some)
    .map_err(|_| ConnectionReadError)
}

/// Return owner-visible connection copy from its owning crate without duplication.
pub fn connection_copy() -> Value {
    ENTITIES_COPY.clone()
}

/// Build the injected-clock brain snapshot, using the health-web fallback contract on config failure.
pub fn build_brain_snapshot(context: &HomeContext) -> Value {
    let Ok(config) = solstone_core_thinking::read_config(context.journal_root()) else {
        return brain_fallback(context.locale());
    };
    let inspection = inspect_brain_state(context.journal_root(), &config, context.now_utc);
    let view = present_brain_inspection_in(&inspection, context.now_utc, context.locale());
    let projection = &inspection.projection;
    brain_status_reply(
        &config,
        &inspection,
        &view,
        brain_action(
            &projection.aggregate_state,
            projection.reason_code.as_deref(),
            context.locale(),
        ),
        json!({"generate":brain_component(inspection.record_of_choice(), "generate", context.locale())}),
    )
}

fn day_root(context: &HomeContext, day: &str) -> std::path::PathBuf {
    context.journal_root().join("chronicle").join(day)
}

/// Read validated structured think diagnostics from the canonical oplog namespace.
///
/// Census failures remain distinct from an empty history. Malformed JSON rows
/// are skipped; callers decide whether missing optional projections are useful.
type ThinkLogRows = Vec<(String, Vec<Map<String, Value>>)>;

fn think_oplogs(context: &HomeContext, day: &str) -> Result<ThinkLogRows, ()> {
    let day_key = solstone_core_time::parse_day(day).ok_or(())?;
    let root = JournalRoot::open(context.journal_root()).map_err(|_| ())?;
    fold_oplogs(
        root,
        &[day_key],
        |result: &mut ThinkLogRows, entry, file| {
            let name = entry.name();
            if name.source().display_slug() != "think" || name.format() != OplogFormat::Jsonl {
                return Ok(());
            }
            let mut text = String::new();
            file.read_to_string(&mut text)?;
            let rows = text
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|value| value.as_object().cloned())
                .collect();
            result.push((name.run().display_slug().to_owned(), rows));
            Ok(())
        },
    )
    .map_err(|_| ())
}

fn read_json_value(path: &std::path::Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}
pub(crate) fn read_jsonl_objects(path: &std::path::Path) -> Vec<Map<String, Value>> {
    fs::read_to_string(path)
        .ok()
        .into_iter()
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|value| value.as_object().cloned())
                .collect::<Vec<_>>()
        })
        .collect()
}
fn empty_pulse() -> PulseNarrative {
    PulseNarrative {
        content: None,
        updated_at: None,
        needs: Vec::new(),
        window: None,
        run: None,
    }
}
fn title_case(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn bump(summary: &mut Value, pointer: &str) {
    if let Some(value) = summary.pointer_mut(pointer) {
        *value = value.as_i64().unwrap_or(0).saturating_add(1).into();
    }
}
fn brain_fallback(locale: &str) -> Value {
    json!({"state":"unknown","headline":text(locale, "journal.window.health.brain.thinking.status.unavailable"),"reason_code":"brain_record_unavailable","reason_text":text(locale, "journal.window.health.brain.brain.record.unavailable"),"failing_component":null,"action":{"label":text(locale, "journal.window.health.brain.check.again"),"refresh":true},"identity":{"lane":null,"provider":null,"model":null},"evidence":{"observed_at":null,"age_seconds":null,"age_text":null},"components":{"generate":{"status":null,"reason_code":null,"reason_text":text(locale, "journal.window.health.brain.unknown"),"observed_at":null}},"progressing":false})
}
fn brain_component(record: Option<&Value>, name: &str, locale: &str) -> Value {
    let value = record.and_then(|record| record.pointer(&format!("/evidence/{name}")));
    let reason = value
        .and_then(|item| item.get("reason_code"))
        .and_then(Value::as_str);
    json!({"status":value.and_then(|item| item.get("status")).cloned().unwrap_or(Value::Null),"reason_code":reason,"reason_text":reason.map(|text| text.replace('_', " ")).unwrap_or_else(|| text(locale, "journal.window.health.brain.unknown")),"observed_at":value.and_then(|item| item.get("observed_at")).cloned().unwrap_or(Value::Null)})
}
fn brain_action(state: &str, reason: Option<&str>, locale: &str) -> Value {
    if state == "unknown" {
        json!({"label":text(locale, "journal.window.health.brain.check.again"),"refresh":true})
    } else if matches!(state, "blocked" | "unhealthy")
        || (state == "unknown" && reason == Some("configuration_invalid"))
    {
        json!({"label":text(locale, "journal.window.thinking.brain.action.open.thinking"),"href":"/app/thinking/#main"})
    } else {
        Value::Null
    }
}

pub fn transcription_processing_issue(
    journal: &Path,
    config: &Map<String, Value>,
    active_lane: Option<&str>,
    locale: &str,
) -> Option<Value> {
    let view = solstone_core_thinking::brain::applicable_transcription_verification(
        journal,
        config,
        active_lane,
    )?;
    if view.state != "failed" && view.state != "unreachable" {
        return None;
    }
    let text = solstone_core_brain::processing_headline_for_reason_in(&view.reason, locale)?;
    Some(json!({
        "text": text,
        "severity": "amber",
        "href": "/app/thinking/#main",
    }))
}

/// Whether what is said in this journal's new recordings can't become text yet, because speech in
/// its language waits for a release or for the owner.
pub fn speech_waits(journal: &std::path::Path) -> bool {
    solstone_core_system::speech_routing::journal_speech_waits_for_a_change(journal)
}

/// Resolve the owner-voice tier for the journal root, degrading gracefully on error.
pub fn resolve_owner_voice_tier(context: &HomeContext) -> Option<OwnerTierOutcome> {
    match resolve_owner_tier(context.journal_root()) {
        Ok(outcome) => Some(outcome),
        Err(error) => {
            log::error!("failed to resolve owner tier for pulse: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, create_oplog_at},
    };
    use solstone_core_sol_link::client_status::{
        ClientReach, ConnectionGroup, ConnectionState, SourceDelivery, SourceDeliveryRow,
    };
    use solstone_core_sol_link::ledger::ClientEntry;
    use tempfile::TempDir;

    fn context(root: &std::path::Path) -> HomeContext {
        // Pin the day coordinate so these expectations do not depend on the
        // host's zone.
        HomeContext::with_zone(
            root,
            crate::test_time::utc_at(2026, 6, 2, 13, 0, 0),
            jiff::tz::TimeZone::UTC,
        )
    }
    fn write(root: &std::path::Path, relative: &str, text: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn write_oplog(root: &std::path::Path, day: &str, source: &str, run: &str, text: &str) {
        let day = solstone_core_time::parse_day(day).unwrap();
        let opened = solstone_core_time::at_offset(
            Offset::UTC.to_timestamp(day.at(12, 0, 0, 0)).unwrap(),
            Offset::UTC,
        );
        let mut writer = create_oplog_at(
            JournalRoot::open(root).unwrap(),
            source,
            run,
            OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }

    #[test]
    fn stats_reader_uses_raw_chronicle_day_file() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "chronicle/20260602/stats.json",
            r#"{"stats":{"transcript_segments":7},"facet_data":{"right":1}}"#,
        );
        write(
            root.path(),
            "20260602/stats.json",
            r#"{"stats":{"transcript_segments":8},"facet_data":{"wrong":1}}"#,
        );
        write(
            root.path(),
            "stats.json",
            r#"{"stats":{"transcript_segments":9},"facet_data":{"root":1}}"#,
        );
        assert_eq!(
            load_stats(&context, "20260602")["stats"]["transcript_segments"],
            7
        );
        assert_eq!(load_stats(&context, "20260602")["facet_data"]["right"], 1);
    }

    #[test]
    fn home_day_observations_distinguish_no_measurement_from_zero() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert!(read_home_day(&context, "20260602").is_none());
        write(
            root.path(),
            "chronicle/20260602/stats.json",
            r#"{"stats":{"transcript_segments":0,"transcript_duration":0},"daily_coverage":{"units":[1,2,3]},"facet_data":{"work":{"minutes":12}}}"#,
        );
        let observed = read_home_day(&context, "20260602").unwrap();
        assert_eq!(observed.stats.transcript_segments, Some(0));
        assert_eq!(observed.facet_data["work"]["minutes"], 12);
    }

    #[test]
    fn stats_reader_does_not_apply_freshness_gate() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "chronicle/20260602/stats.json",
            r#"{"stats":{"transcript_segments":3}}"#,
        );
        assert_eq!(
            load_stats(&context, "20260602")["stats"]["transcript_segments"],
            3
        );
    }

    #[test]
    fn lateness_uses_supplied_phase() {
        let now = solstone_core_time::at_offset(
            crate::test_time::utc_at(2026, 6, 2, 13, 17, 0),
            jiff::tz::Offset::UTC,
        );
        assert_eq!(
            briefing_lateness_state(&now, "pending"),
            json!({"late":true,"late_hours":3})
        );
    }

    #[test]
    fn awareness_read_does_not_create_its_directory() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(load_awareness(&context), json!({}));
        assert!(!root.path().join("awareness").exists());
    }

    #[test]
    fn backlog_reader_distinguishes_missing_malformed_and_valid_root_documents() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        // No way to think chosen: the nightly run that writes the summary is off.
        let blank = load_backlog_source(&context);
        assert_eq!(
            blank.validity,
            BacklogValidity::NotYet(solstone_core_system_health::NotYet::AwaitingEngine(None))
        );
        assert_eq!(blank.saved_lane, None);

        // With thinking_choice "byo" and no provider and no stats.json:
        // validity is NotYet(AwaitingEngine(Some(Byo))) and saved_lane is Some(Byo).
        write(
            root.path(),
            "config/journal.json",
            r#"{"setup":{"thinking_choice":"byo"}}"#,
        );
        let byo_source = load_backlog_source(&context);
        assert_eq!(
            byo_source.validity,
            BacklogValidity::NotYet(solstone_core_system_health::NotYet::AwaitingEngine(Some(
                solstone_core_journal_config::SavedLane::Byo
            )))
        );
        assert_eq!(
            byo_source.saved_lane,
            Some(solstone_core_journal_config::SavedLane::Byo)
        );

        // With that same choice and a real stats.json, validity is not NotYet and saved_lane is still Some(Byo).
        write(
            root.path(),
            "stats.json",
            r#"{"generated_at":"x","backlog":{"days":[]}}"#,
        );
        let with_stats = load_backlog_source(&context);
        assert_ne!(
            with_stats.validity,
            BacklogValidity::NotYet(solstone_core_system_health::NotYet::AwaitingEngine(Some(
                solstone_core_journal_config::SavedLane::Byo
            )))
        );
        assert_eq!(with_stats.validity, BacklogValidity::Valid);
        assert_eq!(
            with_stats.saved_lane,
            Some(solstone_core_journal_config::SavedLane::Byo)
        );
        fs::remove_file(root.path().join("stats.json")).unwrap();

        // A way to think, and the journal's first night long past: missing is missing.
        write(
            root.path(),
            "config/journal.json",
            r#"{"providers":{"active":{"provider":"local"}}}"#,
        );
        fs::create_dir_all(root.path().join("chronicle/20200101")).unwrap();
        assert_eq!(
            load_backlog_source(&context).validity,
            BacklogValidity::Missing
        );
        write(root.path(), "stats.json", "not json");
        assert_eq!(
            load_backlog_source(&context).validity,
            BacklogValidity::Unparseable
        );
        write(
            root.path(),
            "stats.json",
            r#"{"generated_at":"x","backlog":{"days":[]}}"#,
        );
        let source = load_backlog_source(&context);
        assert_eq!(source.validity, BacklogValidity::Valid);
        assert_eq!(source.generated_at.as_deref(), Some("x"));
    }

    #[test]
    fn day_accumulator_and_briefing_readers_handle_absent_and_malformed_inputs() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert!(read_latest(&context, "20260602", "pulse", 0).is_none());
        assert!(load_briefing(&context, "20260602").is_none());
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            "not json\n{\"ts\":1,\"full_details\":\"ready\"}\n",
        );
        assert_eq!(
            load_pulse_narrative(&context, "20260602")
                .content
                .as_deref(),
            Some("ready")
        );
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            "[]",
        );
        assert!(load_briefing(&context, "20260602").is_none());
    }

    #[test]
    fn journal_and_flow_readers_cover_missing_malformed_and_calendar_boundaries() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(count_journal_age_days(&context), 0);
        write(root.path(), "chronicle/notaday/talents/flow.md", "ignored");
        write(root.path(), "chronicle/20260530/talents/flow.md", "flow");
        assert_eq!(count_journal_age_days(&context), 3);
        assert_eq!(
            load_flow_md(&context, "20260530", None).content.as_deref(),
            Some("flow")
        );
        assert_eq!(load_flow_md(&context, "20260531", None).content, None);
    }

    #[test]
    fn historical_backfill_days_do_not_age_a_new_journal_past_day_one() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        // Day 0: owner imports a 2015 photo and syncs a 2019 Obsidian note.
        write(
            root.path(),
            "streams/mac_obsidian.json",
            r#"{"name":"mac_obsidian","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"source":"obsidian","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
        );
        write(
            root.path(),
            "chronicle/20150412/import.image/080000_0/image_transcript.md",
            "photo",
        );
        write(
            root.path(),
            "chronicle/20190610/mac_obsidian/093000_60/note_transcript.md",
            "note",
        );
        assert_eq!(count_journal_age_days(&context), 0);

        // Once live capture records on 2026-06-01 (yesterday relative to 2026-06-02), age is 1, not 4000+.
        write(
            root.path(),
            "chronicle/20260601/desk/100000_300/audio.jsonl",
            "{}",
        );
        assert_eq!(count_journal_age_days(&context), 1);
    }

    #[test]
    fn stats_readers_treat_missing_and_malformed_as_no_data() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(load_stats(&context, "20260602"), json!({}));
        write(root.path(), "chronicle/20260602/stats.json", "{");
        assert_eq!(load_stats(&context, "20260602"), json!({}));
        assert_eq!(load_yesterday_stats(&context), None);
        write(
            root.path(),
            "chronicle/20260601/stats.json",
            r#"{"stats":{"transcript_segments":2}}"#,
        );
        assert_eq!(
            load_yesterday_stats(&context).unwrap()["stats"]["transcript_segments"],
            2
        );
    }

    #[test]
    fn facet_readers_include_muted_only_where_the_reference_requires() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "facets/visible/facet.json",
            r#"{"muted":false}"#,
        );
        write(root.path(), "facets/muted/facet.json", r#"{"muted":true}"#);
        write(
            root.path(),
            "facets/undeclared/activities/20260602.jsonl",
            r#"{"source":"anticipated","title":"ignored"}"#,
        );
        write(
            root.path(),
            "facets/visible/activities/20260602.jsonl",
            r#"{"source":"anticipated","title":"visible","start":"10:00","end":"11:00"}"#,
        );
        write(
            root.path(),
            "facets/muted/activities/20260602.jsonl",
            r#"{"source":"anticipated","title":"muted","start":"10:00","end":"11:00"}"#,
        );
        assert_eq!(all_facet_names(&context), vec!["muted", "visible"]);
        assert_eq!(enabled_facet_names(&context), vec!["visible"]);
        assert!(collect_top_activities_yesterday(&context).is_empty());
    }

    #[test]
    fn facet_readers_ignore_malformed_declarations_and_activity_rows() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(root.path(), "facets/array/facet.json", "[]");
        write(root.path(), "facets/broken/facet.json", "{");
        write(root.path(), "facets/declared/facet.json", "{}");
        write(
            root.path(),
            "facets/declared/activities/20260602.jsonl",
            "not json\n[]\n",
        );
        assert_eq!(all_facet_names(&context), vec!["declared"]);
        assert!(enabled_facet_names(&context).contains(&"declared".to_owned()));
        assert!(collect_activities(&context, "20260602", None).is_empty());
    }

    #[test]
    fn activity_reader_includes_muted_declared_facets_but_not_undeclared_ones() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        let recent = context.now_ms() - 1;
        write(root.path(), "facets/muted/facet.json", r#"{"muted":true}"#);
        write(
            root.path(),
            "facets/muted/activities/20260602.jsonl",
            &format!(r#"{{"source":"user","created_at":{recent},"title":"muted"}}"#),
        );
        write(
            root.path(),
            "facets/undeclared/activities/20260602.jsonl",
            &format!(r#"{{"source":"user","created_at":{recent},"title":"ignored"}}"#),
        );
        let rows = collect_activities(&context, "20260602", None);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["facet"], "muted");
    }

    #[test]
    fn a_reaction_stored_with_codes_is_shown_in_words() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        let coded = solstone_core_window_catalog::strings(
            "en-US",
            "journal.window.sources.bluesky.activity.repost",
            [("account", "ada.example"), ("subject", "did:plc:abc234")],
        );
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            &serde_json::json!({"id": "a", "activity": "social", "title": coded, "description": coded,
                "stream": format!("import.bluesky.{}", "a".repeat(64))})
            .to_string(),
        );
        let shown = displayed_activity_records(&context, "work", "20260602");
        let words =
            solstone_core_format::reaction_display::sentence(context.locale(), "repost", None);
        assert_eq!(shown[0]["title"].as_str(), words.as_deref());
        assert_eq!(shown[0]["description"].as_str(), words.as_deref());
    }

    #[test]
    fn activity_reader_repairs_an_invalid_created_timestamp_and_keeps_the_whole_day() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            r#"{"source":"user","created_at":1780405200000,"title":"recent"}
{"source":"user","created_at":999999999999999999,"title":"invalid"}
{"source":"user","created_at":1780387199999,"title":"old"}"#,
        );
        let rows = collect_activities(&context, "20260602", None);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["title"], "invalid");
        assert_eq!(rows[0]["display_time"], "");
        assert_eq!(rows[1]["title"], "recent");
        assert_eq!(rows[2]["title"], "old");
        let demo_rows = collect_activities(&context, "20260602", Some(context.now_ms()));
        assert_eq!(demo_rows, rows[1..]);
    }

    /// Two capture streams, one facet, one stretch: the desktop and the
    /// terminal on 2026-06-02 (today) and 2026-06-01 (yesterday).
    fn seed_concurrent_streams(root: &std::path::Path, day: &str) {
        for (stream, key) in [
            ("device_2", "120000_300"),
            ("device_2", "120500_300"),
            ("extro_tmux", "120100_300"),
            ("extro_tmux", "120600_300"),
        ] {
            fs::create_dir_all(root.join("chronicle").join(day).join(stream).join(key)).unwrap();
        }
        for (stream, cid, source) in [
            (
                "device_2",
                "sha256:1111111111111111111111111111111111111111111111111111111111111111",
                "",
            ),
            (
                "extro_tmux",
                "sha256:2222222222222222222222222222222222222222222222222222222222222222",
                "tmux",
            ),
        ] {
            write(
                root,
                &format!("streams/{stream}.json"),
                &json!({"name": stream, "kind": "observer", "host": null, "platform": null,
                        "created_at": 1, "last_day": day, "last_segment": null, "seq": 1,
                        "cid": cid, "source": source})
                .to_string(),
            );
        }
        let reported = |device_type: &str| {
            json!({"protocol_version": 1, "revision": 1, "owner_label": null, "updated_at": null,
                   "reported": {"name": "fedora", "platform": "linux", "device_type": device_type,
                                "app_id": null, "app_version": null}})
        };
        write(
            root,
            "link/client-descriptions.json",
            &json!({
                "sha256:1111111111111111111111111111111111111111111111111111111111111111": reported("desktop"),
                "sha256:2222222222222222222222222222222222222222222222222222222222222222": reported("terminal"),
            })
            .to_string(),
        );
    }

    #[test]
    fn today_names_the_source_of_each_half_of_a_concurrent_pair_and_keeps_both() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        let recent = context.now_ms() - 1;
        seed_concurrent_streams(root.path(), "20260602");
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            &format!(
                r#"{{"id":"email_120000_300","source":"cogitate","created_at":{recent},"segments":["120000_300","120500_300"],"description":"Answered the venue thread."}}
{{"id":"terminal_120100_300","source":"cogitate","created_at":{recent},"segments":["120100_300","120600_300"],"description":"Ran the release checks."}}
{{"id":"meeting_090000_300","source":"cogitate","created_at":{recent},"segments":["090000_300"],"description":"Earlier, alone."}}"#
            ),
        );
        let rows = collect_activities(&context, "20260602", None);
        assert_eq!(rows.len(), 3, "nothing merged or hidden across streams");
        let label = |id: &str| {
            rows.iter()
                .find(|row| row["id"] == id)
                .and_then(|row| row.get("source_label").cloned())
        };
        assert_eq!(
            label("email_120000_300"),
            Some(crate::sources::source_phrase("computer", None).into())
        );
        assert_eq!(
            label("terminal_120100_300"),
            Some(crate::sources::source_phrase("terminal", None).into())
        );
        assert_eq!(label("meeting_090000_300"), None);
    }

    #[test]
    fn yesterday_lines_carry_the_source_of_a_concurrent_pair() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        seed_concurrent_streams(root.path(), "20260601");
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260601.jsonl",
            r#"{"id":"email_120000_300","source":"cogitate","created_at":1,"segments":["120000_300","120500_300"],"description":"Answered the venue thread."}
{"id":"terminal_120100_300","source":"cogitate","created_at":1,"segments":["120100_300","120600_300"],"description":"Ran the release checks."}"#,
        );
        let rows = collect_top_activities_yesterday(&context);
        assert_eq!(rows.len(), 2);
        for row in &rows {
            let expected = if row["id"] == "email_120000_300" {
                crate::sources::source_phrase("computer", None)
            } else {
                crate::sources::source_phrase("terminal", None)
            };
            assert_eq!(row["source_label"], expected.as_str(), "{}", row["id"]);
            assert!(
                crate::formatting::format_activity_label(row).contains(&expected),
                "{}",
                crate::formatting::format_activity_label(row)
            );
        }
    }

    // Captured from GET /app/home/api/pulse on 2026-09-07: three records whose
    // segments run 18:25 to 18:40 and whose talent run wrote all of them within
    // one minute of 21:56, and the two facet copies of one terminal activity.
    #[test]
    fn activity_reader_times_rows_by_their_segments_and_collapses_facet_copies() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        let recent = context.now_ms() - 1;
        write(root.path(), "facets/personal/facet.json", "{}");
        write(root.path(), "facets/solstone/facet.json", "{}");
        write(
            root.path(),
            "facets/personal/activities/20260602.jsonl",
            &format!(
                r#"{{"id":"social_183505_302","source":"cogitate","created_at":{recent},"segments":["183505_302"],"description":"Shared observations about local weather."}}
{{"id":"meeting_182504_302","source":"cogitate","created_at":{recent},"segments":["183005_300","182504_302"],"description":"Discussed switching pickup locations."}}
{{"id":"terminal_184038_305","source":"cogitate","created_at":{recent},"segments":["184038_305"],"description":"Closed an automated sponsor session."}}"#
            ),
        );
        write(
            root.path(),
            "facets/solstone/activities/20260602.jsonl",
            &format!(
                r#"{{"id":"terminal_184038_305","source":"cogitate","created_at":{recent},"segments":["184038_305"],"description":"Monitored H100 VM boot progress."}}"#
            ),
        );
        let rows = collect_activities(&context, "20260602", None);
        // One activity per id, newest first by when it happened, not by when the
        // talent run wrote it — every record here shares one created_at.
        let ids = rows
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            vec![
                "terminal_184038_305",
                "social_183505_302",
                "meeting_182504_302"
            ]
        );
        // F-6: one shape, RFC 3339 in the journal's day coordinate (UTC here).
        assert_eq!(rows[0]["display_time"], "2026-06-02T18:40:38+00:00");
        assert_eq!(rows[1]["display_time"], "2026-06-02T18:35:05+00:00");
        // The earliest segment, not the first one listed.
        assert_eq!(rows[2]["display_time"], "2026-06-02T18:25:04+00:00");
        // The two facet copies collapse and keep both facets and both sentences.
        assert_eq!(rows[0]["facets"], json!(["personal", "solstone"]));
        assert_eq!(
            rows[0]["description"],
            "Closed an automated sponsor session. Monitored H100 VM boot progress."
        );
        assert!(rows[1].get("facets").is_none());
    }

    /// F-6: the segment-derived arm and the write-time arm are one clock, the
    /// journal's day offset. Before this they were a naive local time and a UTC
    /// instant, so two rows in one list were read six hours apart on a -06:00
    /// day and neither said which clock it meant.
    #[test]
    fn activity_display_times_share_the_journals_day_offset_on_both_arms() {
        let root = TempDir::new().unwrap();
        // 19:00Z is 13:00 on a -06:00 day.
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 6, 2, 19, 0, 0),
            solstone_core_time::zone("America/Denver").unwrap(),
        );
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            concat!(
                r#"{"id":"from_segments","source":"user","created_at":1780426800000,"segments":["130000_100"],"title":"timed by its segments"}"#,
                "
",
                r#"{"id":"from_write_time","source":"user","created_at":1780426800000,"segments":["20260602-1300"],"title":"timed by when it was written"}"#,
            ),
        );
        let rows = collect_activities(&context, "20260602", None);
        assert_eq!(rows.len(), 2);
        for row in &rows {
            assert_eq!(
                row["display_time"], "2026-06-02T13:00:00-06:00",
                "{}",
                row["id"]
            );
        }
    }

    #[test]
    fn activity_reader_falls_back_to_the_write_time_without_a_parseable_segment() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(root.path(), "facets/work/facet.json", "{}");
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            r#"{"source":"user","created_at":1780405200000,"segments":["20260602-1000"],"title":"no segment clock"}"#,
        );
        let rows = collect_activities(&context, "20260602", None);
        assert_eq!(rows[0]["display_time"], "2026-06-02T13:00:00+00:00");
    }

    #[test]
    fn briefing_day_mapping_handles_year_and_leap_day_without_stale_fallback() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        for (presentation, analysis) in [("20270101", "20261231"), ("20240301", "20240229")] {
            let path = root.path().join(format!(
                "chronicle/{analysis}/talents/morning_briefing.json"
            ));
            assert_eq!(morning_briefing_path(&context, presentation), Some(path));
        }
        assert!(morning_briefing_path(&context, "invalid").is_none());
        write(
            root.path(),
            "chronicle/20260531/talents/morning_briefing.json",
            r#"{"metadata":{},"yesterday":[],"needs_attention":[]}"#,
        );
        assert!(
            load_briefing(&context, "20260602").is_none(),
            "an older briefing cannot fill a missing day"
        );
    }

    #[test]
    fn briefing_readers_cover_required_shape_and_guard_repairs() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(
            morning_briefing_path(&context, "20260602"),
            Some(
                root.path()
                    .join("chronicle/20260601/talents/morning_briefing.json")
            )
        );
        assert_eq!(
            briefing_freshness(&context, "20260602"),
            json!({"exists":false,"valid":false,"generated_label":null})
        );
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            r#"{"metadata":{"generated":"invalid"},"your_day":[],"yesterday":[],"needs_attention":[],"forward_look":[],"reading":[]}"#,
        );
        assert_eq!(
            load_briefing(&context, "20260602").unwrap()["metadata"]["generated"],
            "invalid"
        );
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            r#"{"metadata":{"generated":"current_shape"},"yesterday":[]}"#,
        );
        assert_eq!(
            load_briefing(&context, "20260602").unwrap()["metadata"]["generated"],
            "current_shape"
        );
        assert_eq!(
            briefing_freshness(&context, "20260602"),
            json!({"exists":true,"valid":true,"generated_label":null})
        );
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            r#"{"metadata":{"generated":"2026-06-02T07:05:00-06:00"},"yesterday":[]}"#,
        );
        assert_eq!(
            briefing_freshness(&context, "20260602"),
            json!({"exists":true,"valid":true,"generated_label":"1:05pm"})
        );
        assert_eq!(
            render_briefing_sections(
                &json!({"yesterday":["done"],"needs_attention":[{"text":"act"}]})
            ),
            BTreeMap::from([("yesterday".to_owned(), "- done".to_owned())])
        );
    }

    #[test]
    fn briefing_phase_and_lateness_cover_both_guard_directions() {
        let now = solstone_core_time::at_offset(
            crate::test_time::utc_at(2026, 6, 2, 13, 0, 0),
            jiff::tz::Offset::UTC,
        );
        assert_eq!(compute_briefing_phase(0, 9, false), "pending");
        assert_eq!(compute_briefing_phase(1, 13, true), "active");
        assert_eq!(
            briefing_lateness_state(&now, "pending"),
            json!({"late":true,"late_hours":3})
        );
        assert_eq!(
            briefing_lateness_state(&now, "active"),
            json!({"late":false,"late_hours":0})
        );
        assert_eq!(
            briefing_lateness_state(
                &solstone_core_time::at_offset(
                    crate::test_time::utc_at(2026, 6, 2, 10, 0, 0),
                    jiff::tz::Offset::UTC
                ),
                "pending"
            ),
            json!({"late":false,"late_hours":0})
        );
    }

    #[test]
    fn backlog_readers_distinguish_missing_malformed_and_value_cases() {
        assert!(stuck_day_rows(&Map::new()).is_empty());
        assert_eq!(
            stuck_day_rows(
                &serde_json::from_str(r#"{"days":[{"state":"stuck"},{"state":"ready"}]}"#).unwrap()
            ),
            vec![json!({"state":"stuck"})]
        );
    }

    #[test]
    fn attention_readers_reject_malformed_records_and_use_recent_imports() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(
            resolve_attention(
                &context,
                &json!({"imports":{"last_completed":"not-a-timestamp","last_result_summary":"done"}})
            ),
            None
        );
        let awareness = json!({"imports":{"last_completed":"2026-06-02T12:30:00Z","last_result_summary":"done"}});
        assert_eq!(
            resolve_attention(&context, &awareness).unwrap()["placeholder_text"],
            "import complete."
        );
    }

    #[test]
    fn attention_reads_the_recorded_local_wall_time_of_a_finished_import() {
        let root = TempDir::new().unwrap();
        // 13:00 UTC is 07:00 at UTC-6.
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 6, 2, 13, 0, 0),
            solstone_core_time::zone("America/Denver").unwrap(),
        );
        let recent = json!({"imports":{"last_completed":"20260602T06:30:00","last_result_summary":"12 notes"}});
        assert_eq!(
            resolve_attention(&context, &recent).unwrap()["placeholder_text"],
            "import complete."
        );
        // An hour and a half ago locally is no longer recent.
        let old = json!({"imports":{"last_completed":"20260602T05:30:00","last_result_summary":"12 notes"}});
        assert_eq!(resolve_attention(&context, &old), None);
    }

    #[test]
    fn attention_sources_and_pipeline_summary_skip_malformed_rows() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(resolve_attention(&context, &json!({})), None);
        write_oplog(
            root.path(),
            "20260602",
            "think",
            "daily",
            "bad\n{\"event\":\"talent.fail\",\"name\":\"writer\"}\n",
        );
        assert_eq!(resolve_attention(&context, &json!({})), None);
        let summary = summarize_pipeline_day(&context, "20260602");
        assert_eq!(summary["talents"]["failed"], 1);
        let missing = summarize_pipeline_day(&context, "20260601");
        assert_eq!(missing["status"], "stale");
    }

    #[test]
    fn capture_health_uses_current_display_label_from_descriptions() {
        let mut row = assessment(
            "cid-1",
            ClientCaptureState::Active,
            Some(1_000),
            ClientReach::Active,
        );
        row.client_entry.device_label = "Old Phone".to_owned();
        let mut description = solstone_core_sol_link::StoredClientDescription::initial();
        description.owner_label = Some("Pocket Phone".to_owned());
        description.updated_at = Some("2026-06-02T12:00:00Z".to_owned());
        let mut descriptions = std::collections::BTreeMap::new();
        descriptions.insert("cid-1".to_owned(), description);
        let inspection = ClientInspection::Ready {
            clients: vec![row],
            activity: ClientActivityState::Present,
        };
        let payload = capture_health_json_with(&inspection, Some(&descriptions), None);
        assert_eq!(payload["clients"][0]["name"], "Pocket Phone");
    }

    #[test]
    fn awareness_reader_covers_absent_malformed_and_value_cases() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(load_awareness(&context), json!({}));
        write(root.path(), "awareness/current.json", "bad");
        assert_eq!(load_awareness(&context), json!({}));
        write(
            root.path(),
            "awareness/current.json",
            r#"{"imports":{"last_result_summary":"ok"}}"#,
        );
        assert_eq!(
            load_awareness(&context)["imports"]["last_result_summary"],
            "ok"
        );
    }

    fn assessment(
        cid: &str,
        capture_state: ClientCaptureState,
        capture_elapsed_ms: Option<i64>,
        reach: ClientReach,
    ) -> ClientAssessment {
        ClientAssessment {
            cid: cid.to_owned(),
            client_entry: ClientEntry::new(
                cid,
                cid,
                "2026-01-01T00:00:00Z",
                "instance",
                Default::default(),
            ),
            last_seen_at: None,
            last_accepted_ingest_at: None,
            last_accepted_segment: None,
            ingest_rejection: None,
            transport_refusal: None,
            connection: ConnectionFreshness::Known {
                state: ConnectionState::Connected,
                group: ConnectionGroup::Active,
                elapsed_ms: Some(1),
                clock_skew: false,
                label: "connected",
                reach,
            },
            capture_state,
            capture_elapsed_ms,
            source_delivery: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn capture_health_projects_client_capture_states() {
        let inspection = ClientInspection::Ready {
            clients: vec![
                assessment(
                    "awaiting",
                    ClientCaptureState::NoCapture,
                    None,
                    ClientReach::Active,
                ),
                assessment(
                    "active",
                    ClientCaptureState::Active,
                    Some(1_000),
                    ClientReach::Active,
                ),
                assessment(
                    "stale",
                    ClientCaptureState::Stale,
                    Some(120_000),
                    ClientReach::Stale,
                ),
            ],
            activity: ClientActivityState::Present,
        };
        let health = capture_health_json(&inspection);
        assert_eq!(health["status"], "stale");
        assert_eq!(health["registry"], "registry_complete");
        assert_eq!(health["clients"].as_array().unwrap().len(), 2);
        assert_eq!(health["unassessed"][0]["name"], "awaiting");
        assert_eq!(health["unassessed"][0]["reason"], "awaiting_first_delivery");

        let degraded = ClientInspection::Ready {
            clients: vec![assessment(
                "failing",
                ClientCaptureState::Degraded,
                None,
                ClientReach::Active,
            )],
            activity: ClientActivityState::Present,
        };
        assert_eq!(capture_health_json(&degraded)["status"], "degraded");
    }

    #[test]
    fn capture_health_keeps_activity_failure_distinct_from_no_capture() {
        let unknown = ClientInspection::Ready {
            clients: vec![assessment(
                "phone",
                ClientCaptureState::Unknown,
                None,
                ClientReach::Offline,
            )],
            activity: ClientActivityState::Malformed,
        };
        let health = capture_health_json(&unknown);
        assert_eq!(health["status"], "unknown");
        assert_eq!(health["registry"], "registry_complete");
        assert_eq!(health["unassessed"][0]["reason"], "activity_unavailable");

        let missing = ClientInspection::Ready {
            clients: vec![assessment(
                "phone",
                ClientCaptureState::NoCapture,
                None,
                ClientReach::Offline,
            )],
            activity: ClientActivityState::Missing,
        };
        assert_eq!(capture_health_json(&missing)["status"], "no_clients");
    }

    #[test]
    fn client_reader_uses_accepted_ingest_for_capture_health_and_last_observe() {
        let root = TempDir::new().unwrap();
        let home_context = context(root.path());
        let now = home_context.now_ms();
        let timestamp =
            solstone_core_time::utc_rfc3339(Timestamp::from_millisecond(now - 29_000).unwrap());
        write(
            root.path(),
            "link/authorized_clients.json",
            r#"[{"fingerprint":"cid","device_label":"phone","paired_at":"2026-01-01T00:00:00Z","instance_id":"instance","kind":"cert"}]"#,
        );
        write(
            root.path(),
            "link/devices.json",
            &json!({"cid": {"last_seen_at": timestamp, "last_accepted_ingest_at": timestamp}})
                .to_string(),
        );
        let health = get_capture_health(&home_context);
        assert_eq!(health["status"], "active");
        assert_eq!(health["clients"][0]["name"], "phone");
        assert!(health["clients"][0].get("source_delivery").is_none());
        assert_eq!(last_observe_relative_seconds(&home_context), Some(29));
    }

    #[test]
    fn capture_health_json_omits_source_delivery_when_empty_and_emits_it_additively() {
        let mut single = assessment(
            "phone",
            ClientCaptureState::Active,
            Some(1_000),
            ClientReach::Active,
        );
        single.source_delivery.insert(
            "audio".to_owned(),
            SourceDeliveryRow {
                state: SourceDelivery::Current,
                elapsed_ms: Some(1_000),
                last_accepted_ingest_at: Some("2026-01-01T00:00:00Z".to_owned()),
                last_accepted_segment: None,
                ingest_rejection: None,
            },
        );
        let empty = assessment(
            "phone",
            ClientCaptureState::Active,
            Some(1_000),
            ClientReach::Active,
        );
        let empty_json = capture_health_json(&ClientInspection::Ready {
            clients: vec![empty],
            activity: ClientActivityState::Present,
        });
        let single_json = capture_health_json(&ClientInspection::Ready {
            clients: vec![single],
            activity: ClientActivityState::Present,
        });
        assert!(empty_json["clients"][0].get("source_delivery").is_none());
        assert_eq!(empty_json["clients"][0]["status"], "active");
        assert_eq!(
            single_json["clients"][0]["source_delivery"]["audio"]["state"],
            "current"
        );
        assert_eq!(
            single_json["clients"][0]["source_delivery"]["audio"]["elapsed_ms"],
            1_000
        );
        assert!(
            single_json["clients"][0]["source_delivery"]["audio"]["ingest_rejection"].is_null()
        );

        let mut unnamed = assessment(
            "phone",
            ClientCaptureState::Active,
            Some(1_000),
            ClientReach::Active,
        );
        unnamed.source_delivery.insert(
            String::new(),
            SourceDeliveryRow {
                state: SourceDelivery::Current,
                elapsed_ms: Some(1_000),
                last_accepted_ingest_at: None,
                last_accepted_segment: None,
                ingest_rejection: None,
            },
        );
        let unnamed_json = capture_health_json(&ClientInspection::Ready {
            clients: vec![unnamed],
            activity: ClientActivityState::Present,
        });
        assert_eq!(
            unnamed_json["clients"][0]["source_delivery"][""]["state"],
            "current"
        );
        assert_eq!(unnamed_json["status"], empty_json["status"]);
        assert_eq!(unnamed_json["clients"][0]["status"], "active");
    }

    #[test]
    fn capture_health_json_projects_multi_source_needs_attention() {
        let mut row = assessment(
            "phone",
            ClientCaptureState::Active,
            Some(1_000),
            ClientReach::Active,
        );
        row.source_delivery.insert(
            "audio".to_owned(),
            SourceDeliveryRow {
                state: SourceDelivery::Current,
                elapsed_ms: Some(1_000),
                last_accepted_ingest_at: None,
                last_accepted_segment: None,
                ingest_rejection: None,
            },
        );
        row.source_delivery.insert(
            "location".to_owned(),
            SourceDeliveryRow {
                state: SourceDelivery::NeedsAttention,
                elapsed_ms: Some(700_000),
                last_accepted_ingest_at: None,
                last_accepted_segment: None,
                ingest_rejection: None,
            },
        );
        let health = capture_health_json(&ClientInspection::Ready {
            clients: vec![row],
            activity: ClientActivityState::Present,
        });
        assert_eq!(health["status"], "active");
        assert_eq!(
            health["clients"][0]["source_delivery"]["location"]["state"],
            "needs_attention"
        );
        assert_eq!(
            health["clients"][0]["source_delivery"]["audio"]["state"],
            "current"
        );
    }

    #[test]
    fn connections_acquisition_and_brain_fallback_have_explicit_contracts() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert!(matches!(
            load_connections_network(&context, &json!({}), None),
            Ok(None)
        ));
        assert!(connection_copy().is_object());
        assert!(build_brain_snapshot(&context).is_object());
        assert_eq!(
            brain_fallback(solstone_core_window_catalog::ENGLISH),
            json!({"state":"unknown","headline":"thinking status unavailable","reason_code":"brain_record_unavailable","reason_text":"brain record unavailable","failing_component":null,"action":{"label":"check again","refresh":true},"identity":{"lane":null,"provider":null,"model":null},"evidence":{"observed_at":null,"age_seconds":null,"age_text":null},"components":{"generate":{"status":null,"reason_code":null,"reason_text":"unknown","observed_at":null}},"progressing":false})
        );
    }

    #[test]
    fn latest_reader_uses_latest_timestamp_and_respects_lookback_boundary() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "chronicle/20260601/talents/pulse.jsonl",
            "bad\n{\"ts\":1,\"value\":\"older\"}\n{\"ts\":2,\"value\":\"latest\"}",
        );
        assert_eq!(read_latest(&context, "20260602", "pulse", 0), None);
        assert_eq!(
            read_latest(&context, "20260602", "pulse", 1).unwrap()["value"],
            "latest"
        );
        assert_eq!(read_latest(&context, "notaday", "pulse", 1), None);
    }

    #[test]
    fn pulse_reader_requires_nonempty_details_and_skips_malformed_rows() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(load_pulse_narrative(&context, "20260602").content, None);
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            "bad\n{\"ts\":1,\"full_details\":\"  \"}\n",
        );
        assert_eq!(load_pulse_narrative(&context, "20260602").content, None);
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            r#"{"ts":1780405200000,"full_details":"details","needs_you":["follow up",""]}"#,
        );
        let pulse = load_pulse_narrative(&context, "20260602");
        assert_eq!(pulse.content.as_deref(), Some("details"));
        assert_eq!(pulse.needs, vec!["follow up"]);
        assert!(pulse.window.is_none());
        let window = json!({"segments": 2, "activities": 1, "input_segments": 10, "input_activities": 4, "since_ms": 1780405100000_i64, "gaps": ["missing source"]});
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            &json!({"ts":1780405200000_i64,"full_details":"details","window":window}).to_string(),
        );
        let projected = load_pulse_narrative(&context, "20260602").window.unwrap();
        assert_eq!(serde_json::to_value(projected).unwrap(), window);
        // How many of the day's activities it was written from, and how many
        // there were, reach home once a record holds them.
        let mut of_day = window;
        of_day["day_activities"] = json!(16);
        of_day["day_total"] = json!(25);
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            &json!({"ts":1780405200000_i64,"full_details":"details","window":of_day}).to_string(),
        );
        let projected = load_pulse_narrative(&context, "20260602").window.unwrap();
        assert_eq!(serde_json::to_value(projected).unwrap(), of_day);
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            &json!({"ts":1780405200000_i64,"full_details":"details","window":{"segments":-1}})
                .to_string(),
        );
        assert!(load_pulse_narrative(&context, "20260602").window.is_none());
    }

    #[test]
    fn pulse_reader_uses_the_last_narrative_by_the_requested_time() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            "{\"ts\":1000,\"full_details\":\"earlier\"}\n{\"ts\":2000,\"full_details\":\"later\"}",
        );
        assert_eq!(
            load_pulse_narrative_at(&context, "20260602", Some(1000))
                .content
                .as_deref(),
            Some("earlier")
        );
        assert_eq!(
            load_pulse_narrative_at(&context, "20260602", Some(999)).content,
            None
        );
        assert_eq!(
            load_pulse_narrative(&context, "20260602")
                .content
                .as_deref(),
            Some("later")
        );
    }

    #[test]
    fn top_activity_reader_excludes_muted_facets_and_uses_native_duration() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(root.path(), "facets/visible/facet.json", "{}");
        write(root.path(), "facets/muted/facet.json", r#"{"muted":true}"#);
        write(
            root.path(),
            "facets/visible/activities/20260601.jsonl",
            r#"{"description":"deep work","segments":["20260601-100000-110000"]}"#,
        );
        write(
            root.path(),
            "facets/muted/activities/20260601.jsonl",
            r#"{"description":"hidden","segments":["20260601-100000-120000"]}"#,
        );
        let rows = collect_top_activities_yesterday(&context);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["title"], "deep work");
        assert_eq!(rows[0]["facet"], "visible");
    }

    #[test]
    fn briefing_load_rejects_malformed_and_incomplete_documents() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert!(load_briefing(&context, "20260602").is_none());
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            "bad",
        );
        assert!(load_briefing(&context, "20260602").is_none());
        write(
            root.path(),
            "chronicle/20260601/talents/morning_briefing.json",
            r#"{"metadata":{}}"#,
        );
        assert!(load_briefing(&context, "20260602").is_none());
    }

    #[test]
    fn briefing_renderer_omits_empty_and_retired_sections() {
        let rendered = render_briefing_sections(
            &json!({"yesterday":[""],"forward_look":["next"],"your_day":[{"start":"9:00","end":"9:00","text":"meeting"}],"reading":[{"facet":"work","summary":"read"}],"needs_attention":[{"text":"act"}]}),
        );
        assert!(rendered.is_empty(), "{rendered:?}");
    }

    #[test]
    fn backlog_reader_preserves_no_key_and_non_object_distinctions() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(root.path(), "stats.json", "[]");
        assert_eq!(
            load_backlog_source(&context).validity,
            BacklogValidity::Malformed
        );
        write(root.path(), "stats.json", r#"{"generated_at":"x"}"#);
        assert_eq!(
            load_backlog_source(&context).validity,
            BacklogValidity::NoBacklogKey
        );
        write(root.path(), "stats.json", r#"{"backlog":[]}"#);
        assert_eq!(
            load_backlog_source(&context).validity,
            BacklogValidity::Malformed
        );
    }

    #[test]
    fn the_connections_card_counts_a_merged_entity_under_its_survivor() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        for (dir, name) in [("me", "Me"), ("ada", "Ada Lovelace")] {
            write(
                root.path(),
                &format!("entities/{dir}/entity.json"),
                &json!({"id": dir, "name": name}).to_string(),
            );
        }
        write(
            root.path(),
            "logs/entity-merges.jsonl",
            "{\"source_id\":\"ada_old\",\"target_id\":\"ada\"}\n",
        );
        let connection = solstone_core_indexer_store::db::open_index(root.path()).unwrap();
        for (dst, day, path) in [("ada_old", "20260530", "a"), ("ada", "20260601", "b")] {
            connection
                .execute(
                    "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES('me',?,'works-with',0,NULL,NULL,?,'work','test',?,NULL,NULL,1,1)",
                    rusqlite::params![dst, day, path],
                )
                .unwrap();
        }
        drop(connection);
        let network = load_connections_network(&context, &json!({"id":"me"}), None)
            .unwrap()
            .unwrap();
        assert_eq!(network.total_neighbors, 1);
        assert_eq!(network.neighbors[0].entity_id, "ada");
        assert_eq!(network.neighbors[0].count, 2);
        assert_eq!(network.neighbors[0].name.as_deref(), Some("Ada Lovelace"));
    }

    #[test]
    fn the_connections_card_leaves_out_a_place_that_only_came_up() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        for (dir, name, kind) in [
            ("me", "Me", "Person"),
            ("ada", "Ada Lovelace", "Person"),
            ("rome", "Rome", "Place"),
        ] {
            write(
                root.path(),
                &format!("entities/{dir}/entity.json"),
                &json!({"id": dir, "name": name, "type": kind}).to_string(),
            );
        }
        let connection = solstone_core_indexer_store::db::open_index(root.path()).unwrap();
        for dst in ["ada", "rome"] {
            connection
                .execute(
                    "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES('me',?,'co-present',0,NULL,NULL,'20260601','work','test',?,NULL,NULL,1,1)",
                    rusqlite::params![dst, dst],
                )
                .unwrap();
        }
        drop(connection);
        let network = load_connections_network(&context, &json!({"id":"me"}), None)
            .unwrap()
            .unwrap();
        let shown: Vec<&str> = network
            .neighbors
            .iter()
            .map(|neighbor| neighbor.entity_id.as_str())
            .collect();
        assert_eq!(shown, ["ada"]);
    }

    /// Reading as of an earlier time adds conditions that bind by position after
    /// the ones that leave a hidden person out.
    #[test]
    fn the_connections_card_leaves_out_a_hidden_person_as_of_an_earlier_time() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        for (dir, name, hidden) in [
            ("me", "Me", false),
            ("ada", "Ada Lovelace", false),
            ("cara", "Cara", true),
        ] {
            write(
                root.path(),
                &format!("entities/{dir}/entity.json"),
                &json!({"id": dir, "name": name, "blocked": hidden}).to_string(),
            );
        }
        let as_of = "2026-06-01T12:00:00Z".parse::<Timestamp>().unwrap();
        let at = as_of.as_millisecond();
        let connection = solstone_core_indexer_store::db::open_index(root.path()).unwrap();
        for (dst, ts, path) in [
            ("ada", at - 1, "before"),
            ("ada", at + 1, "after"),
            ("cara", at - 1, "hidden"),
        ] {
            connection
                .execute(
                    "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES('me',?,'works-with',0,NULL,NULL,'20260601','work','test',?,NULL,NULL,?,1)",
                    rusqlite::params![dst, path, ts],
                )
                .unwrap();
        }
        drop(connection);
        for (as_of, count) in [(Some(as_of), 1), (None, 2)] {
            let network = load_connections_network(&context, &json!({"id":"me"}), as_of)
                .unwrap()
                .unwrap();
            assert_eq!(network.total_neighbors, 1);
            assert_eq!(network.neighbors[0].entity_id, "ada");
            assert_eq!(network.neighbors[0].count, count);
        }
        // Nobody can say who is hidden once entities sit outside the journal.
        #[cfg(unix)]
        {
            let outside = TempDir::new().unwrap();
            let moved = outside.path().join("entities");
            std::fs::rename(root.path().join("entities"), &moved).unwrap();
            std::os::unix::fs::symlink(&moved, root.path().join("entities")).unwrap();
            assert!(load_connections_network(&context, &json!({"id":"me"}), None).is_err());
        }
    }

    #[test]
    fn the_connections_card_falls_back_to_entity_registry_name_for_unnamed_edges() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        for (dir, name) in [("me", "Me"), ("nurse_angela", "Nurse Angela")] {
            write(
                root.path(),
                &format!("entities/{dir}/entity.json"),
                &json!({"id": dir, "name": name}).to_string(),
            );
        }
        let connection = solstone_core_indexer_store::db::open_index(root.path()).unwrap();
        connection
            .execute(
                "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES('me','nurse_angela','scheduled-with',0,NULL,NULL,'20260601','work','test','a',NULL,NULL,1,1)",
                [],
            )
            .unwrap();
        drop(connection);
        let network = load_connections_network(&context, &json!({"id":"me"}), None)
            .unwrap()
            .unwrap();
        assert_eq!(network.total_neighbors, 1);
        assert_eq!(network.neighbors[0].entity_id, "nurse_angela");
        assert_eq!(network.neighbors[0].name.as_deref(), Some("Nurse Angela"));
    }

    #[test]
    fn awareness_and_connections_readers_keep_absence_nonfatal() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        assert_eq!(load_awareness(&context), json!({}));
        assert!(matches!(
            load_connections_network(&context, &json!({}), None),
            Ok(None)
        ));
        assert!(matches!(
            load_connections_network(&context, &json!({"id":""}), None),
            Ok(None)
        ));
    }

    #[test]
    fn pipeline_reader_keeps_settle_activity_events_without_masking_a_missing_daily_run() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write_oplog(
            root.path(),
            "20260601",
            "think",
            "settle",
            r#"{"day":"20260601","event":"run.start","mode":"settle"}
{"day":"20260601","event":"activity.detected","mode":"segment"}
{"day":"20260601","event":"activity.persisted","mode":"segment"}
{"day":"20260601","event":"talent.dispatch","mode":"activity"}
{"day":"20260601","event":"talent.complete","mode":"activity"}
{"day":"20260601","event":"run.complete","mode":"settle","duration_ms":100}"#,
        );
        let summary = summarize_pipeline_day(&context, "20260601");
        assert_eq!(summary["runs"]["daily"]["count"], 0);
        assert_eq!(summary["runs"]["on_demand"]["count"], 1);
        assert_eq!(summary["runs"]["on_demand"]["duration_ms_total"], 100);
        assert_eq!(summary["activities"]["detected"], 1);
        assert_eq!(summary["activities"]["persisted"], 1);
        assert_eq!(summary["activities"]["talents_fired"], true);
        assert_eq!(summary["talents"]["dispatched"], 1);
        assert_eq!(summary["talents"]["completed"], 1);
        assert!(
            summary["anomalies"]
                .as_array()
                .unwrap()
                .iter()
                .any(|anomaly| { anomaly["kind"] == "daily_agents_missing" })
        );
    }

    #[test]
    fn pipeline_reader_ignores_wrong_day_and_unknown_log_modes() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write_oplog(
            root.path(),
            "20260602",
            "heartbeat",
            "pass",
            r#"{"event":"talent.fail"}"#,
        );
        write_oplog(
            root.path(),
            "20260602",
            "think",
            "daily",
            r#"bad
{"day":"20260601","event":"talent.fail"}
{"day":"20260602","event":"talent.complete"}"#,
        );
        let summary = summarize_pipeline_day(&context, "20260602");
        assert_eq!(summary["talents"]["failed"], 0);
        assert_eq!(summary["talents"]["completed"], 1);
        assert_eq!(summary["runs"]["daily"]["count"], 1);
    }

    #[test]
    fn brain_fallback_is_the_health_web_partial_failure_contract() {
        assert_eq!(
            brain_fallback(solstone_core_window_catalog::ENGLISH),
            json!({"state":"unknown","headline":"thinking status unavailable","reason_code":"brain_record_unavailable","reason_text":"brain record unavailable","failing_component":null,"action":{"label":"check again","refresh":true},"identity":{"lane":null,"provider":null,"model":null},"evidence":{"observed_at":null,"age_seconds":null,"age_text":null},"components":{"generate":{"status":null,"reason_code":null,"reason_text":"unknown","observed_at":null}},"progressing":false})
        );
    }

    fn spp_ready_evidence(now: Timestamp) -> Value {
        let observed = solstone_core_time::utc_rfc3339(now);
        let expires = solstone_core_time::utc_rfc3339(now + SignedDuration::from_hours(2));
        json!({
            "configuration": {"status": "ok", "observed_at": observed, "expires_at": expires},
            "generate": {"status": "ok", "observed_at": observed, "expires_at": expires},
            "lane_prerequisites": {
                "status": "ok",
                "observed_at": observed,
                "expires_at": expires,
            }
        })
    }

    #[test]
    fn home_and_thinking_agree_on_the_served_model_and_its_evidence() {
        let config = json!({"providers": {
            "active": {"provider": "local", "model": "local/qwen3.5-4b"},
            "local": {
                "endpoint_url": "http://127.0.0.1:9099",
                "served_model_id": "team-a/model",
                "credential": "synthetic",
            },
        }});
        let journal = tempfile::tempdir().unwrap();
        write(journal.path(), "config/journal.json", &config.to_string());
        let checked: Timestamp = "2026-04-10T12:00:00Z".parse().unwrap();
        let permit =
            solstone_core_brain::begin_refresh(journal.path(), checked, None, None, false, None)
                .unwrap()
                .expect("a check starts");
        let ok = json!({
            "status": "ok",
            "observed_at": "2026-04-10T12:00:00Z",
            "expires_at": "2026-04-10T14:00:00Z",
        });
        solstone_core_brain::finish_refresh(
            journal.path(),
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
            checked,
            None,
        )
        .unwrap();

        let now = checked + SignedDuration::from_mins(5);
        let context = HomeContext::with_zone(journal.path(), now, jiff::tz::TimeZone::UTC);
        let home = build_brain_snapshot(&context);
        let thinking = &solstone_core_thinking::brain::presentation_at(
            journal.path(),
            config.as_object().unwrap(),
            false,
            context.locale(),
            now,
        )["brain"];
        for reply in [&home, thinking] {
            assert_eq!(reply["identity"]["model"], "team-a/model", "{reply}");
            assert_eq!(
                reply["evidence"]["observed_at"], "2026-04-10T12:00:00Z",
                "{reply}"
            );
            assert_eq!(reply["evidence"]["age_seconds"], 300, "{reply}");
        }
        for field in [
            "state",
            "headline",
            "reason_code",
            "reason_text",
            "failing_component",
            "identity",
            "evidence",
            "progressing",
        ] {
            assert_eq!(home[field], thinking[field], "{field}");
        }
    }

    #[test]
    fn build_brain_snapshot_surfaces_confidential_attestation_refusal() {
        let config_json = json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": {"provider": "local", "model": "served"},
                "local": {"endpoint_url": "http://127.0.0.1:9099", "served_model_id": "served", "credential": "endpoint-credential"}
            }
        });
        let config_map = config_json.as_object().unwrap().clone();

        // 1. Ready journal: gateway_unreachable -> blocked / attestation_not_verified
        let ready_temp = tempfile::tempdir().unwrap();
        let ready_path = ready_temp.path();
        write(ready_path, "config/journal.json", &config_json.to_string());
        solstone_core_brain::generate_fingerprint_key(ready_path).unwrap();

        let now = Timestamp::now();
        let ready_permit = solstone_core_brain::begin_refresh(
            ready_path,
            now,
            Some("ready-run".to_owned()),
            None,
            false,
            None,
        )
        .expect("begin_refresh succeeds")
        .expect("permit exists");

        let finish_res = solstone_core_brain::finish_refresh(
            ready_path,
            ready_permit,
            spp_ready_evidence(now),
            now,
            None,
        );
        assert!(finish_res.is_ok());

        solstone_core_brain::record_confidential_attestation_refusal(
            ready_path,
            &config_map,
            "gateway_unreachable",
        );

        // The refusal is stamped by the wall clock when it is written, and a
        // record stamped after the read time projects as invalid. Read after
        // the write, not one second after the test began: the fingerprint
        // work above can take longer than that on a loaded host.
        let now_check = Timestamp::now() + SignedDuration::from_secs(1);
        let context = HomeContext::with_zone(ready_path, now_check, jiff::tz::TimeZone::UTC);
        let snapshot = build_brain_snapshot(&context);
        assert_eq!(snapshot["state"], "blocked");
        assert_eq!(snapshot["reason_code"], "attestation_not_verified");
        assert_eq!(snapshot["identity"]["lane"], "spp");

        let backlog = BacklogSource {
            backlog: None,
            validity: BacklogValidity::Valid,
            generated_at: None,
            saved_lane: None,
        };

        let glance = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &snapshot,
            now_check,
            None,
        );
        let issues = glance["issues"].as_array().expect("issues array");
        let headline = snapshot["headline"]
            .as_str()
            .expect("processing headline")
            .trim();
        assert!(!headline.is_empty());
        assert!(
            issues.iter().any(|issue| issue["text"] == headline),
            "the processing issue is on the glance"
        );

        // 2. Mid-check journal: certificate_invalid -> unhealthy / attestation_rejected
        let mid_check_temp = tempfile::tempdir().unwrap();
        let mid_check_path = mid_check_temp.path();
        write(
            mid_check_path,
            "config/journal.json",
            &config_json.to_string(),
        );
        solstone_core_brain::generate_fingerprint_key(mid_check_path).unwrap();

        let _mid_check_permit = solstone_core_brain::begin_refresh(
            mid_check_path,
            now,
            Some("mid-check-run".to_owned()),
            None,
            false,
            None,
        )
        .expect("begin_refresh succeeds")
        .expect("permit exists");

        solstone_core_brain::record_confidential_attestation_refusal(
            mid_check_path,
            &config_map,
            "certificate_invalid",
        );
        let now_check = Timestamp::now() + SignedDuration::from_secs(1);
        let context2 = HomeContext::with_zone(mid_check_path, now_check, jiff::tz::TimeZone::UTC);
        let snapshot2 = build_brain_snapshot(&context2);
        assert_eq!(snapshot2["state"], "unhealthy");
        assert_eq!(snapshot2["reason_code"], "attestation_rejected");

        let glance2 = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &snapshot2,
            now_check,
            None,
        );
        let issues2 = glance2["issues"].as_array().expect("issues array");
        let headline = snapshot2["headline"]
            .as_str()
            .expect("processing headline")
            .trim();
        assert!(!headline.is_empty());
        assert!(
            issues2.iter().any(|issue| issue["text"] == headline),
            "the processing issue is on the glance"
        );
    }

    #[test]
    fn transcription_processing_issue_and_health_glance() {
        let config_json = json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "env": {"OPENAI_API_KEY": "synthetic-key"},
            "providers": {
                "active": {"provider": "openai", "model": "gpt-4o"},
                "local": {
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served",
                    "credential": "endpoint-credential"
                }
            }
        });
        let config_map = config_json.as_object().unwrap().clone();
        let now = Timestamp::now();
        let backlog = BacklogSource {
            backlog: Some(json!({"stuck_days": 0}).as_object().unwrap().clone()),
            validity: BacklogValidity::Valid,
            generated_at: Some(solstone_core_time::utc_rfc3339(now)),
            saved_lane: None,
        };
        let ready_brain = json!({
            "state": "ready",
            "progressing": false
        });

        // 1. certificate_invalid -> 1 issue with href: /app/thinking/#main and headline for attestation_rejected
        let temp1 = tempfile::tempdir_in("/var/tmp").unwrap();
        let path1 = temp1.path();
        solstone_core_brain::record_transcription_verification(
            path1,
            "certificate_invalid",
            "http://127.0.0.1:9099",
        )
        .unwrap();

        let issue1 = transcription_processing_issue(
            path1,
            &config_map,
            Some("byo-cloud"),
            solstone_core_window_catalog::ENGLISH,
        );
        assert!(issue1.is_some());
        let expected_headline1 =
            solstone_core_brain::processing_headline_for_reason("attestation_rejected").unwrap();
        assert_eq!(issue1.as_ref().unwrap()["text"], expected_headline1);
        assert_eq!(issue1.as_ref().unwrap()["href"], "/app/thinking/#main");

        let glance1 = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &ready_brain,
            now,
            issue1.as_ref(),
        );
        let issues1 = glance1["issues"].as_array().expect("issues array");
        assert_eq!(issues1.len(), 1);
        assert_eq!(issues1[0]["href"], "/app/thinking/#main");
        assert_eq!(issues1[0]["text"], expected_headline1);

        // 2. gateway_unreachable -> text matching attestation_not_verified, href: /app/thinking/#main
        let temp2 = tempfile::tempdir_in("/var/tmp").unwrap();
        let path2 = temp2.path();
        solstone_core_brain::record_transcription_verification(
            path2,
            "gateway_unreachable",
            "http://127.0.0.1:9099",
        )
        .unwrap();

        let issue2 = transcription_processing_issue(
            path2,
            &config_map,
            Some("byo-cloud"),
            solstone_core_window_catalog::ENGLISH,
        );
        assert!(issue2.is_some());
        let expected_headline2 =
            solstone_core_brain::processing_headline_for_reason("attestation_not_verified")
                .unwrap();
        assert_eq!(issue2.as_ref().unwrap()["text"], expected_headline2);
        assert_eq!(issue2.as_ref().unwrap()["href"], "/app/thinking/#main");

        let glance2 = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &ready_brain,
            now,
            issue2.as_ref(),
        );
        let issues2 = glance2["issues"].as_array().expect("issues array");
        assert_eq!(issues2.len(), 1);
        assert_eq!(issues2[0]["href"], "/app/thinking/#main");
        assert_eq!(issues2[0]["text"], expected_headline2);

        // 3. Stored retired code -> stale -> no issue with href /app/thinking/#main
        let temp3 = tempfile::tempdir_in("/var/tmp").unwrap();
        let path3 = temp3.path();
        let tv_path3 = solstone_core_brain::transcription_verification_path(path3);
        std::fs::create_dir_all(tv_path3.parent().unwrap()).unwrap();
        std::fs::write(
            &tv_path3,
            serde_json::to_vec(&serde_json::json!({
                "reason": "nvattest_install_in_progress",
                "observed_at": "2026-01-01T00:00:00Z",
                "endpoint": "http://127.0.0.1:9099",
            }))
            .unwrap(),
        )
        .unwrap();

        let issue3 = transcription_processing_issue(
            path3,
            &config_map,
            Some("byo-cloud"),
            solstone_core_window_catalog::ENGLISH,
        );
        assert!(issue3.is_none());

        let glance3 = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &ready_brain,
            now,
            issue3.as_ref(),
        );
        let issues3 = glance3["issues"].as_array().expect("issues array");
        assert!(
            !issues3
                .iter()
                .any(|i| i.get("href").and_then(Value::as_str) == Some("/app/thinking/#main"))
        );

        // 4. Journal with missing brain record (unknown state snapshot) + certificate_invalid -> glance has no thinking-href issue; snapshot headline appears once
        let temp4 = tempfile::tempdir_in("/var/tmp").unwrap();
        let path4 = temp4.path();
        write(path4, "config/journal.json", &config_json.to_string());
        let context4 = HomeContext::with_zone(path4, now, jiff::tz::TimeZone::UTC);
        let snapshot4 = build_brain_snapshot(&context4);
        let headline4 = snapshot4["headline"]
            .as_str()
            .expect("processing headline")
            .trim();
        assert!(!headline4.is_empty());

        let glance4 = crate::health_glance::build_health_glance(
            &json!({}),
            None,
            &backlog,
            &snapshot4,
            now,
            issue1.as_ref(),
        );
        let issues4 = glance4["issues"].as_array().expect("issues array");
        assert!(
            !issues4
                .iter()
                .any(|i| i.get("href").and_then(Value::as_str) == Some("/app/thinking/#main"))
        );
        assert_eq!(
            issues4
                .iter()
                .filter(|i| i.get("text").and_then(Value::as_str) == Some(headline4))
                .count(),
            1
        );

        // 5. Malformed status file or missing file -> no thinking-href issue
        let temp5 = tempfile::tempdir_in("/var/tmp").unwrap();
        let path5 = temp5.path();
        // Missing file
        assert!(
            transcription_processing_issue(
                path5,
                &config_map,
                Some("byo-cloud"),
                solstone_core_window_catalog::ENGLISH
            )
            .is_none()
        );

        // Array
        write(path5, "health/confidential-transcription.json", "[]");
        assert!(
            transcription_processing_issue(
                path5,
                &config_map,
                Some("byo-cloud"),
                solstone_core_window_catalog::ENGLISH
            )
            .is_none()
        );

        // Raw string
        write(
            path5,
            "health/confidential-transcription.json",
            "\"raw string\"",
        );
        assert!(
            transcription_processing_issue(
                path5,
                &config_map,
                Some("byo-cloud"),
                solstone_core_window_catalog::ENGLISH
            )
            .is_none()
        );

        // Empty fields
        write(
            path5,
            "health/confidential-transcription.json",
            r#"{"reason":"","endpoint":""}"#,
        );
        assert!(
            transcription_processing_issue(
                path5,
                &config_map,
                Some("byo-cloud"),
                solstone_core_window_catalog::ENGLISH
            )
            .is_none()
        );
    }

    #[test]
    fn readers_filter_hidden_and_label_clock_aligned_rows() {
        let root = TempDir::new_in("/var/tmp").unwrap();
        let context = context(root.path());
        let recent = context.now_ms() - 1;
        seed_concurrent_streams(root.path(), "20260602");
        seed_concurrent_streams(root.path(), "20260601");
        write(root.path(), "facets/work/facet.json", "{}");
        write(root.path(), "facets/home/facet.json", "{}");

        // Clock-aligned segment keys under device_2 and extro_tmux
        fs::create_dir_all(root.path().join("chronicle/20260602/device_2/140000_300")).unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260602/extro_tmux/140000_300")).unwrap();

        // 1. Today records under work
        let today_work = format!(
            r#"{{"id":"hid_detected","source":"cogitate","created_at":{recent},"hidden":true,"edits":[{{"actor":"owner:mute","fields":["hidden"],"note":"muted"}}],"description":"Owner hidden detected"}}
{{"id":"cancelled_plan","source":"anticipated","start":"09:00:00","end":"10:00:00","hidden":true,"cancelled":true,"title":"Cancelled plan"}}
{{"id":"replaced_plan","source":"anticipated","start":"11:00:00","end":"12:00:00","hidden":true,"edits":[{{"actor":"schedule","fields":["hidden"],"note":"superseded by newer"}}],"title":"Replaced plan"}}
{{"id":"vis_plan_today","source":"anticipated","start":"10:00:00","end":"11:00:00","hidden":false,"cancelled":false,"title":"Visible plan today"}}
{{"id":"vis_detected_today","source":"cogitate","created_at":{recent},"segments":["160000_300"],"hidden":false,"description":"Visible detected today"}}
{{"id":"concurrent_vis","source":"cogitate","created_at":{recent},"segments":["120000_300"],"description":"Visible partner"}}
{{"id":"concurrent_hid","source":"cogitate","created_at":{recent},"segments":["120100_300"],"hidden":true,"description":"Hidden partner"}}
{{"id":"shared_dup","source":"cogitate","created_at":{recent},"segments":["150000_300"],"hidden":true,"description":"Hidden copy under work"}}
{{"id":"clock_aligned_d2","source":"cogitate","created_at":{recent},"segments":["140000_300"],"stream":"device_2","description":"Aligned desktop"}}
{{"id":"clock_aligned_tmux","source":"cogitate","created_at":{recent},"segments":["140000_300"],"stream":"extro_tmux","description":"Aligned terminal"}}"#
        );
        write(
            root.path(),
            "facets/work/activities/20260602.jsonl",
            &today_work,
        );

        // Under home: visible copy of shared_dup
        let today_home = format!(
            r#"{{"id":"shared_dup","source":"cogitate","created_at":{recent},"segments":["150000_300"],"hidden":false,"description":"Visible copy under home"}}"#
        );
        write(
            root.path(),
            "facets/home/activities/20260602.jsonl",
            &today_home,
        );

        // Yesterday records under work
        let yesterday_work = r#"{"id":"hid_detected_y","source":"cogitate","created_at":1,"hidden":true,"edits":[{"actor":"owner:mute","fields":["hidden"],"note":"muted"}],"description":"Owner hidden detected y"}
{"id":"cancelled_plan_y","source":"anticipated","start":"09:00:00","end":"10:00:00","hidden":true,"cancelled":true,"title":"Cancelled plan y"}
{"id":"replaced_plan_y","source":"anticipated","start":"11:00:00","end":"12:00:00","hidden":true,"edits":[{"actor":"schedule","fields":["hidden"],"note":"superseded by newer"}],"title":"Replaced plan y"}
{"id":"vis_plan_yesterday","source":"anticipated","start":"10:00:00","end":"11:00:00","hidden":false,"cancelled":false,"title":"Visible plan yesterday"}
{"id":"vis_detected_yesterday","source":"cogitate","created_at":1,"segments":["120000_300"],"hidden":false,"description":"Visible detected yesterday"}"#;
        write(
            root.path(),
            "facets/work/activities/20260601.jsonl",
            yesterday_work,
        );

        // Assert absent from collect_activities (recent list)
        let recent_activities = collect_activities(&context, "20260602", None);
        assert!(
            recent_activities
                .iter()
                .any(|r| r["id"] == "vis_detected_today")
        );
        assert!(!recent_activities.iter().any(|r| r["id"] == "hid_detected"));
        assert!(
            !recent_activities
                .iter()
                .any(|r| r["id"] == "cancelled_plan")
        );
        assert!(!recent_activities.iter().any(|r| r["id"] == "replaced_plan"));

        // Assert absent from collect_top_activities_yesterday
        let yesterday_activities = collect_top_activities_yesterday(&context);
        assert!(
            yesterday_activities
                .iter()
                .any(|r| r["id"] == "vis_detected_yesterday")
        );
        assert!(
            !yesterday_activities
                .iter()
                .any(|r| r["id"] == "hid_detected_y")
        );
        assert!(
            !yesterday_activities
                .iter()
                .any(|r| r["id"] == "cancelled_plan_y")
        );
        assert!(
            !yesterday_activities
                .iter()
                .any(|r| r["id"] == "replaced_plan_y")
        );

        // A concurrent pair whose partner is hidden has no source label on the visible row
        let concurrent_vis = recent_activities
            .iter()
            .find(|r| r["id"] == "concurrent_vis")
            .unwrap();
        assert_eq!(concurrent_vis.get("source_label"), None);

        // The same id under work and home, one copy hidden, still appears once from the visible copy
        let shared_dups: Vec<_> = recent_activities
            .iter()
            .filter(|r| r["id"] == "shared_dup")
            .collect();
        assert_eq!(shared_dups.len(), 1);
        assert_eq!(shared_dups[0]["facet"], "home");

        // Clock-aligned rows: the same keys under device_2 and extro_tmux, each record carrying stream,
        // both labeled on the recent list
        let clock_d2 = recent_activities
            .iter()
            .find(|r| r["id"] == "clock_aligned_d2")
            .unwrap();
        let clock_tmux = recent_activities
            .iter()
            .find(|r| r["id"] == "clock_aligned_tmux")
            .unwrap();
        assert_eq!(
            clock_d2.get("source_label").cloned(),
            Some(crate::sources::source_phrase("computer", None).into())
        );
        assert_eq!(
            clock_tmux.get("source_label").cloned(),
            Some(crate::sources::source_phrase("terminal", None).into())
        );
    }

    #[test]
    fn cli_no_capture_exclusion_and_declared_quiet_unassessed_projection() {
        use std::collections::BTreeMap;

        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        use solstone_core_sol_link::source_declarations::{self, Source, State};
        use solstone_core_sol_link::{
            ReportedDescription, StoredClientDescription, client_descriptions_path,
        };

        let write_cli_description =
            |root: &Path, cid: &str, app_id: Option<&str>, platform: Option<&str>| {
                let mut stored = StoredClientDescription::initial();
                stored.revision = 1;
                stored.reported = Some(ReportedDescription {
                    app_id: app_id.map(str::to_owned),
                    platform: platform.map(str::to_owned),
                    device_type: None,
                    ..ReportedDescription::default()
                });
                stored.updated_at = Some("2026-06-02T00:01:00Z".to_owned());
                let mut map = BTreeMap::new();
                map.insert(cid.to_owned(), stored);
                std::fs::write(
                    client_descriptions_path(root),
                    serde_json::to_vec(&map).unwrap(),
                )
                .unwrap();
            };

        // 1. Sole NoCapture CLI client -> status: "no_clients", unassessed: [], registry: "no_eligible_records".
        for (app_id, platform) in [(Some("solstone"), None), (None, Some("cli"))] {
            let root = TempDir::new().unwrap();
            AuthorizationLedger::new(root.path())
                .add(ClientEntry::new(
                    "sha256:cli",
                    "workstation",
                    "2026-06-02T00:00:00Z",
                    "instance",
                    ClientRole::Roleless,
                ))
                .unwrap();
            write_cli_description(root.path(), "sha256:cli", app_id, platform);
            let health = get_capture_health(&context(root.path()));
            assert_eq!(health["status"], "no_clients");
            assert_eq!(health["clients"], json!([]));
            assert_eq!(health["unassessed"], json!([]));
            assert_eq!(health["registry"], "no_eligible_records");
        }

        // 2. Newly paired capture client with reported == None stays in unassessed alongside a CLI client.
        let root = TempDir::new().unwrap();
        let mut ledger = AuthorizationLedger::new(root.path());
        ledger
            .add(ClientEntry::new(
                "sha256:cli",
                "workstation",
                "2026-06-02T00:00:00Z",
                "instance-cli",
                ClientRole::Roleless,
            ))
            .unwrap();
        ledger
            .add(ClientEntry::new(
                "sha256:phone",
                "iPhone",
                "2026-06-02T00:00:00Z",
                "instance-phone",
                ClientRole::Roleless,
            ))
            .unwrap();
        write_cli_description(root.path(), "sha256:cli", Some("solstone"), None);
        let health = get_capture_health(&context(root.path()));
        assert_eq!(health["status"], "no_clients");
        assert_eq!(health["registry"], "registry_complete");
        assert_eq!(health["unassessed"].as_array().unwrap().len(), 1);
        assert_eq!(health["unassessed"][0]["cid"], "sha256:phone");
        assert_eq!(health["unassessed"][0]["reason"], "awaiting_first_delivery");

        // An import counts while the journal holds what it brought in.
        let import = || {
            let context = context(root.path());
            first_import(&context, &get_capture_health(&context))
        };
        let record = json!({"schema": "solstone.import.publication.v2", "status": "success",
            "segments": [{"day": "20200102", "segment": "090000_60", "stream": "import.document",
                "outcome": {"status": "bound", "prev_day": null, "prev_segment": null, "seq": 1}}],
            "indexing": {"queued": [], "declined": [], "errored": []}, "day_markers": []});
        write(
            root.path(),
            "imports/20260531_101500/imported.json",
            &record.to_string(),
        );
        assert_eq!(import(), None);
        let brought_in = root
            .path()
            .join("chronicle/20200102/import.document/090000_60");
        fs::create_dir_all(&brought_in).unwrap();
        fs::write(brought_in.join("document_transcript.md"), "A lease.\n").unwrap();
        assert_eq!(import().unwrap()["href"], "/app/import/20260531_101500");

        // 3. Declared State::On or State::Paused emits reason: "declared_quiet", whereas NeedsAttention alone stays awaiting.
        for state in [State::On, State::Paused] {
            source_declarations::replace(
                root.path(),
                "sha256:phone",
                vec![Source {
                    source: "audio".to_owned(),
                    detail: None,
                    state,
                }],
                "2026-06-02T00:02:00Z".to_owned(),
            )
            .unwrap();
            let quiet_health = get_capture_health(&context(root.path()));
            assert_eq!(quiet_health["unassessed"][0]["reason"], "declared_quiet");
        }
        source_declarations::replace(
            root.path(),
            "sha256:phone",
            vec![Source {
                source: "audio".to_owned(),
                detail: None,
                state: State::NeedsAttention,
            }],
            "2026-06-02T00:03:00Z".to_owned(),
        )
        .unwrap();
        let attention_only = get_capture_health(&context(root.path()));
        assert_eq!(
            attention_only["unassessed"][0]["reason"],
            "awaiting_first_delivery"
        );
    }
    #[test]
    fn days_captured_only_through_a_synced_source_age_the_journal() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "config/journal.json",
            r#"{"identity":{"timezone":"UTC"}}"#,
        );
        // The stream began on 2026-05-28 and every screenshot arrived the day
        // it was taken, so the owner's first day is 2026-05-28.
        write(
            root.path(),
            "streams/phone_shots.json",
            r#"{"name":"phone_shots","kind":"observer","host":null,"platform":null,"created_at":1779969600,"last_day":null,"last_segment":null,"seq":1,"source":"screenshots","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
        );
        // Screenshots from before the stream began are history it brought in.
        for day in ["20250101", "20260528", "20260529", "20260601"] {
            write(
                root.path(),
                &format!("chronicle/{day}/phone_shots/101500_1/screenshot_screen.png"),
                "png",
            );
        }
        assert_eq!(count_journal_age_days(&context), 5);
    }

    #[test]
    fn an_invalid_day_folder_before_the_first_live_day_does_not_reset_the_age() {
        let root = TempDir::new().unwrap();
        let context = context(root.path());
        write(
            root.path(),
            "config/journal.json",
            r#"{"identity":{"timezone":"UTC"}}"#,
        );
        write(
            root.path(),
            "streams/phone_shots.json",
            r#"{"name":"phone_shots","kind":"observer","host":null,"platform":null,"created_at":1779969600,"last_day":null,"last_segment":null,"seq":1,"source":"screenshots","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
        );
        // An empty folder named like a day that isn't one, and history the
        // stream brought in, both sort before the first day the owner lived.
        fs::create_dir_all(root.path().join("chronicle/20241399")).unwrap();
        for day in ["20250101", "20260528", "20260601"] {
            write(
                root.path(),
                &format!("chronicle/{day}/phone_shots/101500_1/screenshot_screen.png"),
                "png",
            );
        }
        assert_eq!(count_journal_age_days(&context), 5);
    }

    #[test]
    fn count_journal_age_days_setup_day_first_scan_matches_reference_and_bounds_probes() {
        use std::collections::BTreeSet;

        let setup_day = jiff::civil::date(2026, 4, 8);
        let setup_ts = crate::test_time::utc_at(2026, 4, 8, 12, 0, 0).as_millisecond();

        let mk_days = |root: &std::path::Path, count_before: i64, extras: &[&str]| {
            for offset in 1..=count_before {
                let d = setup_day
                    .checked_sub(jiff::Span::new().days(offset))
                    .unwrap();
                fs::create_dir_all(root.join("chronicle").join(solstone_core_time::day_key(d)))
                    .unwrap();
            }
            for day in extras {
                fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
            }
        };

        // (f) Empty/missing chronicle returns 0 with zero probes.
        let empty = TempDir::new().unwrap();
        let mut calls = 0usize;
        assert_eq!(
            count_journal_age_days_with(&context(empty.path()), |_| {
                calls += 1;
                false
            }),
            0
        );
        assert_eq!(calls, 0);

        // (c) Live day == setup_day with 50 pre-setup backfill-only days: exactly 1 probe.
        let root_c = TempDir::new().unwrap();
        write(
            root_c.path(),
            "config/journal.json",
            &format!(r#"{{"setup":{{"completed_at":{setup_ts}}}}}"#),
        );
        mk_days(root_c.path(), 50, &["20260408", "20260501"]);
        let live_c = BTreeSet::from(["20260408", "20260501"]);
        let mut calls = 0usize;
        let age = count_journal_age_days_with(&context(root_c.path()), |day| {
            calls += 1;
            !live_c.contains(day)
        });
        assert_eq!(calls, 1, "live setup day must stop on the first probe");
        assert_eq!(age, 55); // 2026-04-08 -> 2026-06-02

        // (b) Live day < setup_day is clamped to setup_day.
        let live_b = BTreeSet::from(["20260405"]);
        let mut calls = 0usize;
        let age_b = count_journal_age_days_with(&context(root_c.path()), |day| {
            calls += 1;
            !live_b.contains(day)
        });
        assert_eq!(age_b, 55);
        assert_eq!(calls, 4); // 20260408, 20260407, 20260406, 20260405

        // (d) Negative twin: all 50 pre-setup days + setup_day backfill-only,
        // live day only after setup -> probes all pre-setup + finds post-setup day.
        let live_d = BTreeSet::from(["20260501"]);
        let mut calls = 0usize;
        let age_d = count_journal_age_days_with(&context(root_c.path()), |day| {
            calls += 1;
            !live_d.contains(day)
        });
        assert!(calls > 1);
        assert_eq!(age_d, 32); // 2026-05-01 -> 2026-06-02

        // (e) All days backfill-only -> 0.
        assert_eq!(
            count_journal_age_days_with(&context(root_c.path()), |_| true),
            0
        );

        // (a) setup_day = None scans ascending from earliest live day.
        let root_a = TempDir::new().unwrap();
        mk_days(root_a.path(), 50, &["20260408", "20260501"]);
        let mut calls = 0usize;
        let age_a = count_journal_age_days_with(&context(root_a.path()), |day| {
            calls += 1;
            !live_c.contains(day)
        });
        assert!(calls > 1, "without setup_day must scan ascending");
        assert_eq!(age_a, 55);

        // (g) Invalid calendar 8-digit dir `20260230` skipped without calling predicate.
        let root_g = TempDir::new().unwrap();
        write(
            root_g.path(),
            "config/journal.json",
            &format!(r#"{{"setup":{{"completed_at":{setup_ts}}}}}"#),
        );
        fs::create_dir_all(root_g.path().join("chronicle/20260230")).unwrap();
        fs::create_dir_all(root_g.path().join("chronicle/20260408")).unwrap();
        fs::create_dir_all(root_g.path().join("chronicle/20260530")).unwrap();
        let mut probed = Vec::new();
        let age_g = count_journal_age_days_with(&context(root_g.path()), |day| {
            probed.push(day.to_owned());
            day != "20260530"
        });
        assert!(!probed.iter().any(|day| day == "20260230"));
        assert_eq!(age_g, 3);

        // (h) setup.completed_at straddling UTC midnight vs HomeContext::zone():
        // 2026-04-09T03:00:00Z is 2026-04-08 21:00 MDT in America/Denver.
        let root_h = TempDir::new().unwrap();
        let straddle_ms = crate::test_time::utc_at(2026, 4, 9, 3, 0, 0).as_millisecond();
        write(
            root_h.path(),
            "config/journal.json",
            &format!(r#"{{"setup":{{"completed_at":{straddle_ms}}}}}"#),
        );
        fs::create_dir_all(root_h.path().join("chronicle/20260408")).unwrap();
        fs::create_dir_all(root_h.path().join("chronicle/20260409")).unwrap();
        let denver = solstone_core_time::zone("America/Denver").unwrap();
        let ctx_denver = HomeContext::with_zone(
            root_h.path(),
            crate::test_time::utc_at(2026, 4, 15, 18, 0, 0),
            denver,
        );
        let mut probed_h = Vec::new();
        let age_h = count_journal_age_days_with(&ctx_denver, |day| {
            probed_h.push(day.to_owned());
            false
        });
        assert_eq!(probed_h, vec!["20260408"]);
        assert_eq!(age_h, 7); // 2026-04-08 -> 2026-04-15

        // (i) Future setup_day > local_date clamps to 0.
        let root_i = TempDir::new().unwrap();
        let future_ms = crate::test_time::utc_at(2026, 7, 1, 12, 0, 0).as_millisecond();
        write(
            root_i.path(),
            "config/journal.json",
            &format!(r#"{{"setup":{{"completed_at":{future_ms}}}}}"#),
        );
        fs::create_dir_all(root_i.path().join("chronicle/20260501")).unwrap();
        assert_eq!(
            count_journal_age_days_with(&context(root_i.path()), |_| false),
            0
        );
    }

    #[test]
    fn off_source_rejection_suppression_clears_capture_health_and_health_glance_to_calm() {
        use solstone_core_sol_link::ledger::{
            AcceptedSegment, AuthorizationLedger, ClientEntry, ClientRole,
        };
        use solstone_core_sol_link::source_declarations::{self, Source, State};

        use crate::health_glance::build_health_glance;
        use crate::model::{BacklogSource, BacklogValidity};

        let now = crate::test_time::utc_at(2026, 6, 2, 13, 0, 0);
        let healthy_backlog = BacklogSource {
            backlog: Some(json!({"stuck_days": 0}).as_object().unwrap().clone()),
            validity: BacklogValidity::Valid,
            generated_at: Some(solstone_core_time::utc_rfc3339(now)),
            saved_lane: None,
        };
        let healthy_brain = Value::Null;

        for (with_prior_accept, expected_cleared_status) in
            [(true, "offline"), (false, "no_clients")]
        {
            let root = TempDir::new().unwrap();
            let cid = "sha256:7777777777777777777777777777777777777777777777777777777777777777";
            let mut ledger = AuthorizationLedger::new(root.path());
            ledger
                .add(ClientEntry::new(
                    cid,
                    "workstation",
                    "2026-06-01T00:00:00Z",
                    "instance",
                    ClientRole::Roleless,
                ))
                .unwrap();
            if with_prior_accept {
                ledger
                    .record_accepted_ingest(
                        cid,
                        "2026-06-01T10:00:00Z",
                        AcceptedSegment {
                            day: "20260601".to_owned(),
                            name: "100000_300".to_owned(),
                        },
                        Some(""),
                    )
                    .unwrap();
            }
            ledger
                .record_ingest_rejection(
                    cid,
                    "2026-06-01T10:10:00Z",
                    "journal_write_failed",
                    Some(""),
                )
                .unwrap();

            // Negative twin: screen declared on -> degraded / attention.
            source_declarations::replace(
                root.path(),
                cid,
                vec![Source {
                    source: "screen".to_owned(),
                    detail: None,
                    state: State::On,
                }],
                "2026-06-01T10:15:00Z".to_owned(),
            )
            .unwrap();
            let degraded_capture = get_capture_health(&context(root.path()));
            assert_eq!(degraded_capture["status"], "degraded");
            let degraded_glance = build_health_glance(
                &degraded_capture,
                None,
                &healthy_backlog,
                &healthy_brain,
                now,
                None,
            );
            assert_eq!(degraded_glance["verdict"], "attention");
            assert_eq!(degraded_glance["issues"].as_array().unwrap().len(), 1);

            // Positive case: screen omitted after rejection.latest -> offline/no_clients + calm.
            source_declarations::replace(
                root.path(),
                cid,
                vec![],
                "2026-06-01T10:20:00Z".to_owned(),
            )
            .unwrap();
            let cleared_capture = get_capture_health(&context(root.path()));
            assert_eq!(cleared_capture["status"], expected_cleared_status);
            let cleared_glance = build_health_glance(
                &cleared_capture,
                None,
                &healthy_backlog,
                &healthy_brain,
                now,
                None,
            );
            assert_eq!(cleared_glance["verdict"], "calm");
            assert!(cleared_glance["issues"].as_array().unwrap().is_empty());
        }
    }

    /// Check one choice, switch to another, and hold Home to what Thinking says.
    #[test]
    fn home_and_thinking_agree_after_a_switch() {
        let own = |url: &str| {
            json!({"providers": {
                "active": {"provider": "local", "model": "local/qwen3.5-4b"},
                "local": {
                    "endpoint_url": url,
                    "served_model_id": "team-a/model",
                    "credential": "synthetic",
                },
            }})
        };
        let first = own("http://127.0.0.1:9099");
        for (next, lane, model) in [
            (json!({"providers": {}}), "none", Value::Null),
            (
                json!({"providers": {"active": {"provider": "local", "model": "local/qwen3.5-4b"}}}),
                "bundled",
                json!("local/qwen3.5-4b"),
            ),
            (
                json!({
                    "env": {"ANTHROPIC_API_KEY": "synthetic"},
                    "providers": {"active": {"provider": "anthropic", "model": "claude-example"}},
                }),
                "byo-cloud",
                json!("claude-example"),
            ),
            (
                own("http://127.0.0.1:9100"),
                "byo-endpoint",
                json!("team-a/model"),
            ),
        ] {
            let journal = tempfile::tempdir().unwrap();
            write(journal.path(), "config/journal.json", &first.to_string());
            let checked: Timestamp = "2026-04-10T12:00:00Z".parse().unwrap();
            let permit = solstone_core_brain::begin_refresh(
                journal.path(),
                checked,
                None,
                None,
                false,
                None,
            )
            .unwrap()
            .expect("a check starts");
            solstone_core_brain::finish_refresh(
                journal.path(),
                permit,
                spp_ready_evidence(checked),
                checked,
                None,
            )
            .unwrap();
            write(journal.path(), "config/journal.json", &next.to_string());

            let now = checked + SignedDuration::from_mins(5);
            let context = HomeContext::with_zone(journal.path(), now, jiff::tz::TimeZone::UTC);
            let home = build_brain_snapshot(&context);
            let thinking = &solstone_core_thinking::brain::presentation_at(
                journal.path(),
                next.as_object().unwrap(),
                false,
                context.locale(),
                now,
            )["brain"];
            for reply in [&home, thinking] {
                assert_eq!(reply["identity"]["lane"], lane, "{reply}");
                assert_eq!(reply["identity"]["model"], model, "{reply}");
                assert_ne!(reply["state"], "ready", "{reply}");
                assert_eq!(reply["evidence"]["observed_at"], Value::Null, "{reply}");
                let generate = &reply["components"]["generate"];
                assert_eq!(generate["status"], Value::Null, "{reply}");
                assert_eq!(generate["observed_at"], Value::Null, "{reply}");
            }
            for field in [
                "state",
                "headline",
                "reason_code",
                "reason_text",
                "failing_component",
                "identity",
                "evidence",
                "progressing",
            ] {
                assert_eq!(home[field], thinking[field], "{lane} {field}");
            }
        }
    }
}
