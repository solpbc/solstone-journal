// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};
use solstone_core_cli_copy::{display_for, render_for};

use crate::args::parse_args_for;
use crate::command::{CommandContext, CommandOutput};
use crate::decode::decode_response;
use crate::error::ClientError;
use crate::json_format::json_pretty_ascii;
use crate::transport::{ApiRequest, HttpMethod, QueryParam, TimeoutPolicy};

const DEFAULT_MAX_BYTES: usize = 16_384;

#[must_use]
pub fn read(ctx: CommandContext<'_>) -> CommandOutput {
    // The page is journal text; the truncation notice on stderr is not.
    let mut output = read_output(ctx);
    let notice = std::mem::take(&mut output.stderr);
    let mut output = crate::agent_output::literal_output(output);
    output.stderr = notice;
    output
}

fn read_output(ctx: CommandContext<'_>) -> CommandOutput {
    let options = [
        "--start",
        "--length",
        "--segment",
        "--segments",
        "--stream",
        "--max",
    ];
    let locale = ctx.human_locale_with_options(&options);
    let parsed = match parse_args_for(
        locale,
        ctx.args,
        &options,
        &[
            "--full",
            "--raw",
            "--transcripts",
            "--audio",
            "--percepts",
            "--screen",
            "--agents",
        ],
    ) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error),
    };
    let day = match resolve_day(locale, parsed.positionals.first().map(String::as_str), ctx) {
        Ok(day) => day,
        Err(output) => return output,
    };
    let segment = parsed
        .value("--segment")
        .map(str::to_string)
        .or_else(|| env_value(ctx, "SOL_SEGMENT"));
    let stream = parsed
        .value("--stream")
        .map(str::to_string)
        .or_else(|| env_value(ctx, "SOL_STREAM"));
    let max_bytes = match parsed.value("--max") {
        Some(value) => match value.parse::<usize>() {
            Ok(value) => value,
            Err(_error) => {
                return stderr(render_for(
                    locale,
                    "journal.cli.sol.call.transcripts.max.integer",
                    &[],
                ));
            }
        },
        None => DEFAULT_MAX_BYTES,
    };

    if parsed.has_flag("--full") && parsed.has_flag("--raw") {
        return stderr(render_for(
            locale,
            "journal.cli.sol.call.transcripts.full.raw",
            &[],
        ));
    }

    let transcript_flag = parsed.has_flag("--transcripts") || parsed.has_flag("--audio");
    let percept_flag = parsed.has_flag("--percepts") || parsed.has_flag("--screen");
    let agent_flag = parsed.has_flag("--agents");
    if (parsed.has_flag("--full") || parsed.has_flag("--raw"))
        && (transcript_flag || percept_flag || agent_flag)
    {
        return stderr(render_for(
            locale,
            "journal.cli.sol.call.transcripts.source.flags",
            &[],
        ));
    }

    let (include_transcripts, include_percepts, include_agents) = if parsed.has_flag("--full") {
        (true, true, true)
    } else if parsed.has_flag("--raw") {
        (true, true, false)
    } else if transcript_flag || percept_flag || agent_flag {
        (transcript_flag, percept_flag, agent_flag)
    } else {
        (true, false, true)
    };

    let range_selected = parsed.value("--start").is_some() || parsed.value("--length").is_some();
    let mode_count = usize::from(segment.is_some())
        + usize::from(parsed.value("--segments").is_some())
        + usize::from(range_selected);
    if mode_count > 1 {
        return stderr(render_for(
            locale,
            "journal.cli.sol.call.transcripts.range.flags",
            &[],
        ));
    }

    let mut params = vec![
        QueryParam::single("transcripts", if include_transcripts { "1" } else { "0" }),
        QueryParam::single("percepts", if include_percepts { "1" } else { "0" }),
        QueryParam::single("agents", if include_agents { "1" } else { "0" }),
    ];
    if range_selected {
        let start = parsed.value("--start").unwrap_or("000000");
        let end = if let Some(length) = parsed.value("--length") {
            match add_minutes_hhmmss(locale, start, length) {
                Ok(end) => end,
                Err(error) => return stderr(error),
            }
        } else {
            "235959".to_string()
        };
        params.push(QueryParam::single("end", end));
        params.push(QueryParam::single("start", start));
        if let Some(stream) = stream.as_deref() {
            params.push(QueryParam::single("stream", stream));
        }
    } else if let Some(segments) = parsed.value("--segments") {
        params.push(QueryParam::single("segments", segments));
        if let Some(stream) = stream.as_deref() {
            params.push(QueryParam::single("stream", stream));
        }
    } else if let Some(segment) = segment.as_deref() {
        params.push(QueryParam::single("segment", segment));
        if let Some(stream) = stream.as_deref() {
            params.push(QueryParam::single("stream", stream));
        }
    }

    let body = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        &format!("/app/transcripts/api/read/{day}"),
        params,
        None,
    ) {
        Ok(body) => body,
        Err(error) => return transcripts_error(locale, error),
    };
    let Some(markdown) = body.get("markdown").and_then(Value::as_str) else {
        return stderr(ClientError::MalformedSuccess { status: None }.message_for(locale));
    };
    truncated_output(locale, markdown, max_bytes)
}

#[must_use]
pub fn scan(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error),
    };
    let day = match resolve_day(locale, parsed.positionals.first().map(String::as_str), ctx) {
        Ok(day) => day,
        Err(output) => return output,
    };
    let data = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        &format!("/app/transcripts/api/day/{day}"),
        vec![],
        None,
    ) {
        Ok(data) => data,
        Err(error) => return transcripts_error(locale, error),
    };
    let audio = array_field(&data, "audio");
    let screen = array_field(&data, "screen");
    let segments = array_field(&data, "segments");
    let mut pending_slots: Vec<(String, String, Vec<String>)> = Vec::new();
    for segment in segments {
        if segment
            .get("data_state")
            .and_then(|state| state.get("audio"))
            .and_then(Value::as_str)
            == Some("pending")
        {
            let Some(start) = segment.get("start").and_then(Value::as_str) else {
                continue;
            };
            let (slot_start, slot_end) = pending_slot_range(start);
            if let Some((_start, _end, starts)) =
                pending_slots
                    .iter_mut()
                    .find(|(existing_start, existing_end, _starts)| {
                        *existing_start == slot_start && *existing_end == slot_end
                    })
            {
                starts.push(start.to_string());
            } else {
                pending_slots.push((slot_start, slot_end, vec![start.to_string()]));
            }
        }
    }
    for (_start, _end, starts) in &mut pending_slots {
        starts.sort();
    }

    let mut lines = vec![render_for(
        locale,
        "journal.cli.sol.call.transcripts.heading.transcripts",
        &[],
    )];
    if audio.is_empty() {
        lines.push(format!(
            "  {}",
            render_for(locale, "journal.cli.sol.call.transcripts.none", &[])
        ));
    } else {
        for range in audio {
            let start = field(&range, "start");
            let end = field(&range, "end");
            let mut starts = pending_slots
                .iter()
                .filter(|(slot_start, slot_end, _starts)| {
                    slot_overlaps_range((slot_start, slot_end), (&start, &end))
                })
                .flat_map(|(_slot_start, _slot_end, starts)| starts.iter().cloned())
                .collect::<Vec<_>>();
            starts.sort();
            let line = if starts.is_empty() {
                format!("  {start} - {end}")
            } else {
                format_pending_scan_range(locale, &start, &end, &starts)
            };
            lines.push(line);
        }
    }
    lines.push(render_for(
        locale,
        "journal.cli.sol.call.transcripts.heading.percepts",
        &[],
    ));
    if screen.is_empty() {
        lines.push(format!(
            "  {}",
            render_for(locale, "journal.cli.sol.call.transcripts.none", &[])
        ));
    } else {
        for range in screen {
            lines.push(format!(
                "  {} - {}",
                field(&range, "start"),
                field(&range, "end")
            ));
        }
    }
    stdout(lines)
}

#[must_use]
pub fn segments(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error),
    };
    let day = match resolve_day(locale, parsed.positionals.first().map(String::as_str), ctx) {
        Ok(day) => day,
        Err(output) => return output,
    };
    let data = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        &format!("/app/transcripts/api/segments/{day}"),
        vec![],
        None,
    ) {
        Ok(data) => data,
        Err(error) => return transcripts_error(locale, error),
    };
    let segments = array_field(&data, "segments");
    if segments.is_empty() {
        return stdout_line(render_for(
            locale,
            "journal.cli.sol.call.transcripts.segments.empty",
            &[],
        ));
    }
    stdout(
        segments
            .iter()
            .map(|segment| {
                let types = segment
                    .get("types")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                format!(
                    "{}  {} - {}  [{}]",
                    field(segment, "key"),
                    field(segment, "start"),
                    field(segment, "end"),
                    types
                )
            })
            .collect(),
    )
}

#[must_use]
pub fn speakers(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &["--json"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error),
    };
    let Some(day) = parsed.positionals.first() else {
        return stderr(display_for(
            locale,
            "journal.cli.client.missing.argument",
            [("argument", &"DAY")],
        ));
    };
    let Some(stream) = parsed.positionals.get(1) else {
        return stderr(display_for(
            locale,
            "journal.cli.client.missing.argument",
            [("argument", &"STREAM")],
        ));
    };
    let Some(segment) = parsed.positionals.get(2) else {
        return stderr(display_for(
            locale,
            "journal.cli.client.missing.argument",
            [("argument", &"SEGMENT")],
        ));
    };
    let payload = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        &format!("/app/transcripts/api/segment/{day}/{stream}/{segment}"),
        vec![],
        None,
    ) {
        Ok(payload) => payload,
        Err(error) => return transcripts_error(locale, error),
    };
    let rows = speaker_rows(&payload);
    let result = speaker_result(day, stream, segment, &payload, &rows);
    if parsed.has_flag("--json") {
        return crate::agent_output::literal_output(stdout_line(json_pretty_ascii(&result)));
    }

    let mut lines = vec![display_for(
        locale,
        "journal.cli.sol.call.transcripts.speakers.heading",
        [("day", &day), ("stream", &stream), ("segment", &segment)],
    )];
    if rows.is_empty() {
        lines.push(format!(
            "  {}",
            render_for(locale, "journal.cli.sol.call.transcripts.none", &[])
        ));
    } else {
        for row in &rows {
            let marker = if row.get("actionable").and_then(Value::as_bool) == Some(true) {
                "*"
            } else {
                "-"
            };
            let (speaker_name, confidence) = row_speaker_text(locale, row);
            lines.push(format!(
                "  {marker} #{} {} {} {} [{}] {}",
                display_value(row.get("sentence_id")),
                field(row, "speaker_source"),
                field(row, "time"),
                crate::agent_output::literal_links(&speaker_name),
                confidence,
                crate::agent_output::literal_links(&field(row, "text"))
            ));
        }
    }
    lines.push(String::new());
    lines.push(display_for(
        locale,
        "journal.cli.sol.call.transcripts.actionable",
        [("marker", &"*")],
    ));
    lines.push(display_for(
        locale,
        "journal.cli.sol.call.transcripts.tag.owner",
        [("marker", &"-")],
    ));
    stdout(lines)
}

#[must_use]
pub fn stats(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error),
    };
    let Some(month) = parsed.positionals.first() else {
        return stderr(display_for(
            locale,
            "journal.cli.client.missing.argument",
            [("argument", &"MONTH")],
        ));
    };
    let day_totals = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        &format!("/app/transcripts/api/stats/{month}"),
        vec![],
        None,
    ) {
        Ok(day_totals) => day_totals,
        Err(error) => return transcripts_error(locale, error),
    };
    let mut days = day_totals
        .as_object()
        .map(|object| object.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    days.sort();
    let mut output = Vec::new();
    let mut days_with_data = 0_usize;
    for day in days {
        let ranges = match request_json(
            locale,
            ctx,
            HttpMethod::Get,
            &format!("/app/transcripts/api/ranges/{day}"),
            vec![],
            None,
        ) {
            Ok(ranges) => ranges,
            Err(error) => return transcripts_error_preserving_stdout(locale, error, &output),
        };
        let n_transcripts = array_field(&ranges, "audio").len();
        let n_percepts = array_field(&ranges, "screen").len();
        days_with_data += 1;
        output.push(display_for(
            locale,
            "journal.cli.sol.call.transcripts.day.totals",
            [
                ("day", &day),
                ("n_transcripts", &n_transcripts),
                ("n_percepts", &n_percepts),
            ],
        ));
    }
    if days_with_data == 0 {
        return stdout_line(display_for(
            locale,
            "journal.cli.sol.call.transcripts.month.empty",
            [("month", &month)],
        ));
    }
    output.push(String::new());
    output.push(render_for(
        locale,
        "journal.cli.sol.call.transcripts.total.days",
        &[
            (
                "count",
                crate::command::count_selector(days_with_data as u64),
            ),
            (
                "display_count",
                solstone_core_cli_copy::Value::String(&days_with_data.to_string()),
            ),
        ],
    ));
    stdout(output)
}

fn request_json(
    locale: &str,
    ctx: CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    params: Vec<QueryParam>,
    json: Option<Value>,
) -> Result<Value, ClientError> {
    let response = ctx.transport.request(ApiRequest {
        method,
        path: path.to_string(),
        params,
        json,
        headers: crate::transport::locale_headers(locale),
        policy: TimeoutPolicy::Api,
    })?;
    decode_response(&response)
}

fn resolve_day(
    locale: &str,
    arg: Option<&str>,
    ctx: CommandContext<'_>,
) -> Result<String, CommandOutput> {
    if let Some(day) = arg.filter(|day| !day.is_empty()) {
        return Ok(day.to_string());
    }
    if let Some(day) = env_value(ctx, "SOL_DAY").filter(|day| !day.is_empty()) {
        return Ok(day);
    }
    Err(stderr(render_for(
        locale,
        "journal.cli.sol.call.activities.day.missing",
        &[],
    )))
}

fn env_value(ctx: CommandContext<'_>, key: &str) -> Option<String> {
    ctx.env.get(key).cloned()
}

fn add_minutes_hhmmss(locale: &str, start: &str, length: &str) -> Result<String, String> {
    let minutes = length.parse::<i64>().map_err(|_error| {
        render_for(
            locale,
            "journal.cli.sol.call.transcripts.length.integer",
            &[],
        )
    })?;
    if start.len() != 6 {
        return Err(render_for(
            locale,
            "journal.cli.sol.call.transcripts.start.invalid",
            &[],
        ));
    }
    let hour = start[0..2].parse::<i64>().map_err(|_error| {
        render_for(
            locale,
            "journal.cli.sol.call.transcripts.start.invalid",
            &[],
        )
    })?;
    let minute = start[2..4].parse::<i64>().map_err(|_error| {
        render_for(
            locale,
            "journal.cli.sol.call.transcripts.start.invalid",
            &[],
        )
    })?;
    let second = start[4..6].parse::<i64>().map_err(|_error| {
        render_for(
            locale,
            "journal.cli.sol.call.transcripts.start.invalid",
            &[],
        )
    })?;
    let mut total = hour * 3600 + minute * 60 + second + minutes * 60;
    total = ((total % 86_400) + 86_400) % 86_400;
    Ok(format!(
        "{:02}{:02}{:02}",
        total / 3600,
        (total % 3600) / 60,
        total % 60
    ))
}

fn truncated_output(locale: &str, text: &str, max_bytes: usize) -> CommandOutput {
    let encoded = text.as_bytes();
    if max_bytes > 0 && encoded.len() > max_bytes {
        let mut end = max_bytes;
        while std::str::from_utf8(&encoded[..end]).is_err() {
            end -= 1;
        }
        let truncated = std::str::from_utf8(&encoded[..end]).expect("valid prefix");
        return CommandOutput {
            stdout: format!("{truncated}\n"),
            stderr: format!(
                "{}\n",
                display_for(
                    locale,
                    "journal.cli.sol.call.transcripts.truncated",
                    [
                        ("total", &comma_usize(locale, encoded.len())),
                        ("maximum", &comma_usize(locale, max_bytes))
                    ]
                )
            ),
            exit: 0,
        };
    }
    stdout_line(text)
}

fn comma_usize(locale: &str, value: usize) -> String {
    let raw = value.to_string();
    let mut output = String::new();
    for (index, ch) in raw.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            output.push(',');
        }
        output.push(ch);
    }
    let grouped: String = output.chars().rev().collect();
    solstone_core_cli_copy::figure(locale, &grouped)
}

fn pending_slot_range(start: &str) -> (String, String) {
    let hour = start[0..2].parse::<i64>().unwrap_or(0);
    let minute = start[3..5].parse::<i64>().unwrap_or(0);
    let slot_minute = minute - (minute % 15);
    let mut end_hour = hour;
    let mut end_minute = slot_minute + 15;
    // The last slot of the day ends at `24:00`, matching the day's ranges.
    if end_minute >= 60 {
        end_hour += 1;
        end_minute -= 60;
    }
    (
        format!("{hour:02}:{slot_minute:02}"),
        format!("{end_hour:02}:{end_minute:02}"),
    )
}

fn format_pending_scan_range(locale: &str, start: &str, end: &str, starts: &[String]) -> String {
    render_for(
        locale,
        "journal.cli.sol.call.transcripts.pending",
        &[
            ("start", solstone_core_cli_copy::Value::String(start)),
            ("end", solstone_core_cli_copy::Value::String(end)),
            ("count", crate::command::count_selector(starts.len() as u64)),
            (
                "display_count",
                solstone_core_cli_copy::Value::String(&starts.len().to_string()),
            ),
            (
                "starts",
                solstone_core_cli_copy::Value::String(&starts.join(", ")),
            ),
        ],
    )
}

fn slot_overlaps_range(slot: (&str, &str), range: (&str, &str)) -> bool {
    fn to_min(value: &str) -> i64 {
        let (hour, minute) = value.split_once(':').unwrap_or(("0", "0"));
        hour.parse::<i64>().unwrap_or(0) * 60 + minute.parse::<i64>().unwrap_or(0)
    }
    let slot_start = to_min(slot.0);
    let slot_end = to_min(slot.1);
    let range_start = to_min(range.0);
    let range_end = to_min(range.1);
    slot_start < range_end && slot_end > range_start
}

fn speaker_rows(payload: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    for chunk in array_field(payload, "chunks") {
        if chunk.get("type").and_then(Value::as_str) != Some("audio") {
            continue;
        }
        let label = chunk
            .get("speaker_label")
            .cloned()
            .filter(|value| !value.is_null())
            .unwrap_or(Value::Null);
        let mut row = Map::new();
        row.insert(
            "sentence_id".to_string(),
            chunk.get("sentence_id").cloned().unwrap_or(Value::Null),
        );
        row.insert(
            "speaker_source".to_string(),
            chunk.get("speaker_source").cloned().unwrap_or(Value::Null),
        );
        row.insert("time".to_string(), Value::String(field(&chunk, "time")));
        row.insert("text".to_string(), Value::String(field(&chunk, "markdown")));
        row.insert(
            "has_embedding".to_string(),
            Value::Bool(
                chunk
                    .get("has_embedding")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ),
        );
        row.insert(
            "actionable".to_string(),
            Value::Bool(
                chunk
                    .get("speaker_actionable")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ),
        );
        if let Some(candidate) = chunk.get("speaker_candidate") {
            row.insert("candidate".to_owned(), candidate.clone());
        }
        row.insert("speaker".to_string(), label);
        rows.push(Value::Object(row));
    }
    rows
}

fn speaker_result(
    day: &str,
    stream: &str,
    segment: &str,
    payload: &Value,
    rows: &[Value],
) -> Value {
    let mut result = Map::new();
    result.insert("day".to_string(), Value::String(day.to_string()));
    result.insert("stream".to_string(), Value::String(stream.to_string()));
    result.insert(
        "segment_key".to_string(),
        Value::String(segment.to_string()),
    );
    let mut metadata = Map::new();
    if let Some(labels) = payload.get("speaker_labels") {
        for key in [
            "source",
            "present",
            "loaded",
            "ambiguous",
            "who_spoke_present",
        ] {
            if let Some(value) = labels.get(key) {
                metadata.insert(key.to_owned(), value.clone());
            }
        }
    }
    result.insert("speaker_labels".into(), Value::Object(metadata));
    result.insert("sentences".to_string(), Value::Array(rows.to_vec()));
    Value::Object(result)
}

fn row_speaker_text(locale: &str, row: &Value) -> (String, String) {
    if let Some(name) = row
        .get("candidate")
        .and_then(|candidate| candidate.get("name"))
        .and_then(Value::as_str)
    {
        let is_owner = row["candidate"].get("is_owner").and_then(Value::as_bool) == Some(true);
        return (
            solstone_core_window_catalog::tentative_speaker(locale, name, is_owner),
            "medium".to_owned(),
        );
    }
    let label = row.get("speaker").unwrap_or(&Value::Null);
    if label.is_null()
        || label
            .get("confidence_state")
            .and_then(Value::as_str)
            .is_some_and(|value| value == "unknown")
    {
        return (
            render_for(
                locale,
                "journal.cli.sol.call.transcripts.unknown.voice",
                &[],
            ),
            "unknown".to_string(),
        );
    }
    (
        label
            .get("name")
            .or_else(|| label.get("entity_id"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| {
                render_for(
                    locale,
                    "journal.cli.sol.call.transcripts.unknown.voice",
                    &[],
                )
            }),
        label
            .get("confidence_state")
            .or_else(|| label.get("confidence"))
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string(),
    )
}

fn array_field(value: &Value, key: &str) -> Vec<Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn field(item: &Value, key: &str) -> String {
    display_value(item.get(key))
}

fn display_value(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => value.clone(),
        Some(Value::Bool(true)) => "True".to_string(),
        Some(Value::Bool(false)) => "False".to_string(),
        Some(Value::Null) | None => "None".to_string(),
        Some(other) => other.to_string(),
    }
}

fn transcripts_error(locale: &str, error: ClientError) -> CommandOutput {
    transcripts_error_preserving_stdout(locale, error, &[])
}

fn transcripts_error_preserving_stdout(
    locale: &str,
    error: ClientError,
    stdout_lines: &[String],
) -> CommandOutput {
    let stderr = match error {
        ClientError::Unreachable { .. } => crate::error::service_down_for(locale),
        other => other.message_for(locale),
    };
    CommandOutput {
        stdout: if stdout_lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", stdout_lines.join("\n"))
        },
        stderr: format!("{stderr}\n"),
        exit: 1,
    }
}

fn stdout_line(value: impl AsRef<str>) -> CommandOutput {
    CommandOutput::success(format!("{}\n", value.as_ref()))
}

fn stdout(lines: Vec<String>) -> CommandOutput {
    CommandOutput::success(format!("{}\n", lines.join("\n")))
}

fn stderr(value: impl AsRef<str>) -> CommandOutput {
    CommandOutput::failure(format!("{}\n", value.as_ref()), 1)
}

#[cfg(test)]
mod tests {
    use super::{pending_slot_range, slot_overlaps_range, truncated_output};

    #[test]
    fn a_pending_segment_in_the_last_slot_attaches_to_a_range_ending_at_midnight() {
        let (start, end) = pending_slot_range("23:50");
        assert_eq!((start.as_str(), end.as_str()), ("23:45", "24:00"));
        assert!(slot_overlaps_range((&start, &end), ("21:00", "24:00")));
    }

    #[test]
    fn truncated_output_formats_byte_counts_for_the_readers_locale() {
        let body = "a".repeat(200_005);
        for (locale, expected_total, expected_max) in [
            ("en-US", "200,005", "200,000"),
            ("hi", "2,00,005", "2,00,000"),
            ("mr", "2,00,005", "2,00,000"),
            ("te", "2,00,005", "2,00,000"),
            ("de", "200.005", "200.000"),
            ("fr", "200\u{202f}005", "200\u{202f}000"),
            ("my", "200,005", "200,000"),
        ] {
            let out = truncated_output(locale, &body, 200_000);
            assert!(
                out.stderr.contains(expected_total) && out.stderr.contains(expected_max),
                "{locale}: expected {expected_total}/{expected_max} in {:?}",
                out.stderr
            );
        }
    }
}
