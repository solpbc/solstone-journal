// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::civil::Time;
use jiff::tz::Offset;
use serde_json::Value;
use solstone_core_window_catalog::{ENGLISH, list, strings, text};

use super::{
    JsonObject, ProducedChunks, capitalize, display_value, json_truthy, recorded_chunk_for_locale,
    truthy_display,
};

/// Plans the retired `schedule` talent wrote among event history before
/// activities existed. They stay in their files but are not indexed or linked.
/// Other writers' `occurred: false` rows are history and stay.
pub fn is_retired_event_plan(record: &JsonObject) -> bool {
    record.get("agent").and_then(Value::as_str) == Some("schedule")
        && record.get("occurred").and_then(Value::as_bool) == Some(false)
}

#[allow(dead_code)]
pub(super) fn render(rel: &str, records: &[JsonObject]) -> ProducedChunks {
    render_for_locale(rel, records, ENGLISH)
}

pub(super) fn render_for_locale(rel: &str, records: &[JsonObject], locale: &str) -> ProducedChunks {
    let mut chunks = Vec::new();
    for event in records.iter().filter(|event| !is_retired_event_plan(event)) {
        let Some(title) = truthy_display(event, "title") else {
            continue;
        };
        let event_type = match truthy_display(event, "type") {
            Some(kind) => capitalize(&kind),
            None => text(locale, "journal.window.content.event.type.default"),
        };
        let occurred = event
            .get("occurred")
            .is_none_or(|value| json_truthy(Some(value)));
        let heading = if occurred {
            strings(
                locale,
                "journal.window.content.event.heading.occurred",
                [("kind", event_type.as_str()), ("title", title.as_str())],
            )
        } else {
            strings(
                locale,
                "journal.window.content.event.heading.planned",
                [("kind", event_type.as_str()), ("title", title.as_str())],
            )
        };
        let mut lines = vec![heading, String::new()];

        let start_time = event.get("start").and_then(Value::as_str).unwrap_or("");
        if !start_time.is_empty() {
            let end_time = event.get("end").and_then(Value::as_str).unwrap_or("");
            let start_display = first_five(start_time);
            if end_time.is_empty() {
                let id = if occurred {
                    "journal.window.content.event.time.occurred"
                } else {
                    "journal.window.content.event.time.scheduled"
                };
                lines.push(strings(locale, id, [("start", start_display.as_str())]));
            } else {
                let end_display = first_five(end_time);
                let id = if occurred {
                    "journal.window.content.event.time.occurred.range"
                } else {
                    "journal.window.content.event.time.scheduled.range"
                };
                lines.push(strings(
                    locale,
                    id,
                    [
                        ("start", start_display.as_str()),
                        ("end", end_display.as_str()),
                    ],
                ));
            }
        }

        if let Some(Value::Array(participants)) = event.get("participants") {
            let names: Vec<String> = participants
                .iter()
                .filter_map(|value| {
                    let display = display_value(value);
                    if display.is_empty() {
                        None
                    } else {
                        Some(display)
                    }
                })
                .collect();
            if !names.is_empty() {
                let id = if occurred {
                    "journal.window.content.event.participants.occurred"
                } else {
                    "journal.window.content.event.participants.planned"
                };
                lines.push(strings(
                    locale,
                    id,
                    [("names", list(locale, &names).as_str())],
                ));
            }
        }

        if !occurred
            && let Some(source) = event.get("source").and_then(Value::as_str)
            && let Some(created) = created_day(source)
        {
            lines.push(strings(
                locale,
                "journal.window.content.event.created",
                [("date", created.as_str())],
            ));
        }

        lines.push(String::new());

        if let Some(summary) = truthy_display(event, "summary") {
            lines.push(summary);
            lines.push(String::new());
        }
        if let Some(details) = truthy_display(event, "details") {
            lines.push(details);
            lines.push(String::new());
        }

        chunks.push(recorded_chunk_for_locale(
            lines.join("\n"),
            event_timestamp(rel, start_time),
            event,
            locale,
        ));
    }
    ProducedChunks {
        chunks,
        agent_override: Some("event".to_string()),
        header: Some(event_header(rel)),
        error: None,
        warnings: Vec::new(),
    }
}

fn event_header(rel: &str) -> String {
    let parts: Vec<&str> = rel.split('/').collect();
    let facet = parts
        .windows(3)
        .find_map(|parts| (parts[0] == "facets" && parts[2] == "events").then_some(parts[1]))
        .unwrap_or("unknown");
    let day = rel
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".jsonl"));
    match day.filter(|value| value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())) {
        Some(day) => format!(
            "# Events for '{facet}' facet on {}-{}-{}",
            &day[..4],
            &day[4..6],
            &day[6..]
        ),
        None => format!("# Events for '{facet}' facet"),
    }
}

fn event_timestamp(rel: &str, start: &str) -> i64 {
    let Some(day) = rel
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".jsonl"))
    else {
        return 0;
    };
    let Some(day) = solstone_core_time::parse_day(day) else {
        return 0;
    };
    let time = Time::strptime("%H:%M:%S", start)
        .or_else(|_| Time::strptime("%H:%M", start))
        .unwrap_or(Time::midnight());
    Offset::UTC
        .to_timestamp(day.to_datetime(time))
        .map_or(0, |instant| instant.as_millisecond())
}

fn first_five(value: &str) -> String {
    value.chars().take(5).collect()
}

fn created_day(source: &str) -> Option<String> {
    let bytes = source.as_bytes();
    if bytes.len() < 9 || bytes[8] != b'/' || !bytes[..8].iter().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(format!(
        "{}-{}-{}",
        &source[..4],
        &source[4..6],
        &source[6..8]
    ))
}
