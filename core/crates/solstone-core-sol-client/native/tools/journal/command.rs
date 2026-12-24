// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value, json};

use crate::args::{ParsedArgs, parse_args};
use crate::command::{CommandContext, CommandOutput};
use crate::decode::decode_response;
use crate::error::ClientError;
use crate::json_format::json_pretty_ascii;
use crate::transport::{ApiRequest, HttpMethod, QueryParam, TimeoutPolicy};

#[must_use]
pub fn agents(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(
        ctx.args,
        &["--day", "-d", "--segment", "-s", "--stream"],
        &[],
    ) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let mut query = query_values(
        &parsed,
        &[
            ("--day", "day"),
            ("-d", "day"),
            ("--segment", "segment"),
            ("-s", "segment"),
            ("--stream", "stream"),
        ],
    );
    if !query.iter().any(|item| item.key == "day")
        && let Some(day) = parsed.positionals.first()
    {
        query.push(QueryParam::single("day", day));
    }
    get(ctx, "/app/search/api/agents", query)
}

#[must_use]
pub fn facet_create(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(
        ctx.args,
        &["--emoji", "--color", "--description", "--icon"],
        &["--consent"],
    ) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(title) = parsed.positionals.first() else {
        return stderr("Error: missing argument TITLE");
    };
    post(
        ctx,
        HttpMethod::Post,
        "/app/settings/api/facet",
        Some(
            json!({"title": title, "emoji": parsed.value("--emoji").unwrap_or("📦"), "color": parsed.value("--color").unwrap_or("#667eea"), "description": parsed.value("--description").unwrap_or(""), "icon": parsed.value("--icon").unwrap_or(""), "consent": parsed.has_flag("--consent")}),
        ),
    )
}

#[must_use]
pub fn facet_delete(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match crate::args::parse_args_for(locale, ctx.args, &[], &["--yes", "--consent"]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(name) = parsed.positionals.first() else {
        return stderr(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.client.missing.argument",
            [("argument", &"NAME")],
        ));
    };
    if !parsed.has_flag("--yes") {
        return stderr(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.journal.facet.delete.yes",
            &[],
        ));
    }
    let answer = match send_request_for(
        locale,
        &ctx,
        HttpMethod::Delete,
        &format!("/app/settings/api/facet/{name}"),
        vec![],
        Some(json!({"consent": true})),
    ) {
        Ok(answer) => answer,
        Err(output) => return output,
    };
    let line = crate::command::moved_to_trash_line_for(
        locale,
        name,
        false,
        crate::command::erase_day_of_for(locale, ctx, &answer).as_deref(),
    );
    CommandOutput::success(format!("{line}\n"))
}

#[must_use]
pub fn facet_mute(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(facet_muted(ctx, true))
}
#[must_use]
pub fn facet_unmute(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(facet_muted(ctx, false))
}

#[must_use]
pub fn facet_rename(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &["--consent"]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let (Some(name), Some(new_name)) = (parsed.positionals.first(), parsed.positionals.get(1))
    else {
        return stderr("Error: NAME and NEW_NAME are required");
    };
    post(
        ctx,
        HttpMethod::Post,
        &format!("/app/settings/api/facet/{name}/rename"),
        Some(json!({"new_name": new_name, "consent": parsed.has_flag("--consent")})),
    )
}

#[must_use]
pub fn facet_show(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(facet_show_output(ctx))
}

fn facet_show_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &[]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(name) = parsed.positionals.first() else {
        return stderr("Error: missing argument NAME");
    };
    get(ctx, &format!("/app/settings/api/facet/{name}"), vec![])
}

#[must_use]
pub fn facet_update(ctx: CommandContext<'_>) -> CommandOutput {
    // The response carries the facet's stored fields, not only those passed.
    crate::agent_output::literal_output(facet_update_output(ctx))
}

fn facet_update_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(
        ctx.args,
        &["--title", "--description", "--emoji", "--color", "--icon"],
        &[],
    ) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(name) = parsed.positionals.first() else {
        return stderr("Error: missing argument NAME");
    };
    let mut body = Map::new();
    for (option, key) in [
        ("--title", "title"),
        ("--description", "description"),
        ("--emoji", "emoji"),
        ("--color", "color"),
        ("--icon", "icon"),
    ] {
        if let Some(value) = parsed.value(option) {
            body.insert(key.to_string(), Value::String(value.to_string()));
        }
    }
    if body.is_empty() {
        return stderr("Error: provide at least one field to update.");
    }
    post(
        ctx,
        HttpMethod::Put,
        &format!("/app/settings/api/facet/{name}"),
        Some(Value::Object(body)),
    )
}

#[must_use]
pub fn facets(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(facets_output(ctx))
}

fn facets_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &["--all"]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let query = if parsed.has_flag("--all") {
        vec![QueryParam::single("all", "true")]
    } else {
        vec![]
    };
    get(ctx, "/app/settings/api/facets", query)
}

#[must_use]
pub fn import(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(import_output(ctx))
}

fn import_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &[]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(id) = parsed.positionals.first() else {
        return stderr("Error: missing argument ID");
    };
    get(ctx, &format!("/app/import/api/{id}"), vec![])
}

#[must_use]
pub fn imports(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(imports_output(ctx))
}

fn imports_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--limit", "-n", "--source", "-s"], &["--json"]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let mut query = query_values(
        &parsed,
        &[
            ("--limit", "per_page"),
            ("-n", "per_page"),
            ("--source", "source"),
            ("-s", "source"),
        ],
    );
    if !query.iter().any(|item| item.key == "per_page") {
        query.insert(0, QueryParam::single("per_page", "20"));
    }
    get(ctx, "/app/import/api/list", query)
}

#[must_use]
pub fn read(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(read_output(ctx))
}

fn read_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(
        ctx.args,
        &[
            "--day",
            "-d",
            "--segment",
            "-s",
            "--stream",
            "--max",
            "--path",
            "--idx",
            "--entry-id",
        ],
        &[],
    ) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let mut query = query_values(
        &parsed,
        &[
            ("--day", "day"),
            ("-d", "day"),
            ("--segment", "segment"),
            ("-s", "segment"),
            ("--stream", "stream"),
            ("--max", "max_bytes"),
            ("--path", "path"),
            ("--idx", "idx"),
            ("--entry-id", "entry_id"),
        ],
    );
    if let Some(agent) = parsed.positionals.first() {
        query.push(QueryParam::single("agent", agent));
    }
    get(ctx, "/app/search/api/read", query)
}

#[must_use]
pub fn retention_config(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--mode", "--days", "--stream"], &["--clear"]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let clear = parsed.has_flag("--clear");
    let mode = parsed.value("--mode");
    let days = parsed.value("--days");
    let stream = parsed.value("--stream");
    if clear && stream.is_none() {
        return stderr("Error: --clear requires --stream");
    }
    if clear && (mode.is_some() || days.is_some()) {
        return stderr("Error: --clear cannot be combined with --mode or --days");
    }
    if mode.is_none() && days.is_none() && !clear {
        return get(ctx, "/app/settings/api/storage", vec![]);
    }
    if let Some(mode) = mode
        && !matches!(mode, "keep" | "days" | "processed")
    {
        return stderr(format!(
            "Error: invalid mode: {mode}. Must be keep, days, or processed."
        ));
    }
    if mode == Some("days") && days.is_none() {
        return stderr("Error: --days is required when mode is 'days'.");
    }
    let days = match days {
        Some(value) => match value.parse::<i64>() {
            Ok(value) if value >= 1 => Some(value),
            _ => return stderr("Error: --days must be a positive integer."),
        },
        None => None,
    };
    let mut body = Map::new();
    if let Some(stream) = stream {
        let storage = match get_json(&ctx, "/app/settings/api/storage") {
            Ok(value) => value,
            Err(output) => return output,
        };
        let mut per_stream = storage
            .pointer("/retention/per_stream")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if clear {
            per_stream.remove(stream);
        } else {
            let entry = per_stream
                .entry(stream.to_string())
                .or_insert_with(|| Value::Object(Map::new()));
            if !entry.is_object() {
                *entry = Value::Object(Map::new());
            }
            let entry = entry.as_object_mut().expect("entry is an object");
            if let Some(mode) = mode {
                entry.insert("raw_media".to_string(), Value::String(mode.to_string()));
            }
            if let Some(days) = days {
                entry.insert("raw_media_days".to_string(), Value::from(days));
            }
        }
        body.insert("per_stream".to_string(), Value::Object(per_stream));
    } else {
        if let Some(value) = mode {
            body.insert("raw_media".to_string(), Value::String(value.to_string()));
        }
        if let Some(value) = days {
            body.insert("raw_media_days".to_string(), Value::from(value));
        }
    }
    post(
        ctx,
        HttpMethod::Put,
        "/app/settings/api/storage",
        Some(Value::Object(body)),
    )
}

#[must_use]
pub fn retention_list(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--stream"], &[]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    post(
        ctx,
        HttpMethod::Post,
        "/app/settings/api/storage/list",
        Some(json!({"stream_filter": parsed.value("--stream")})),
    )
}

#[must_use]
pub fn search(ctx: CommandContext<'_>) -> CommandOutput {
    crate::agent_output::literal_output(search_output(ctx))
}

fn search_output(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(
        ctx.args,
        &[
            "--query",
            "-q",
            "--limit",
            "-n",
            "--offset",
            "--day",
            "-d",
            "--day-from",
            "--day-to",
            "--facet",
            "-f",
            "--agent",
            "-a",
            "--stream",
            "--time-bucket",
        ],
        &["--json"],
    ) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };

    let exact_day = last_value(&parsed, &["--day", "-d"]);
    let range_present = parsed.value("--day-from").is_some() || parsed.value("--day-to").is_some();
    if exact_day.is_some() && range_present {
        return stderr("Error: use --day for one day, or --day-from/--day-to for a range.");
    }

    if let Some((spelling, value)) = last_value(&parsed, &["--limit", "-n"])
        && value.parse::<u64>().is_err()
    {
        return stderr(format!("Error: {spelling} must be a non-negative integer."));
    }
    if let Some((spelling, value)) = last_value(&parsed, &["--offset"])
        && value.parse::<u64>().is_err()
    {
        return stderr(format!("Error: {spelling} must be a non-negative integer."));
    }

    let mut query = query_values(
        &parsed,
        &[
            ("--query", "q"),
            ("-q", "q"),
            ("--limit", "limit"),
            ("-n", "limit"),
            ("--offset", "offset"),
            ("--day-from", "day_from"),
            ("--day-to", "day_to"),
            ("--facet", "facet"),
            ("-f", "facet"),
            ("--agent", "agent"),
            ("-a", "agent"),
            ("--stream", "stream"),
            ("--time-bucket", "time_bucket"),
        ],
    );

    if let Some((_, day)) = exact_day {
        let insert_idx = query
            .iter()
            .position(|item| {
                matches!(
                    item.key.as_str(),
                    "day_from" | "day_to" | "facet" | "agent" | "stream" | "time_bucket"
                )
            })
            .unwrap_or(query.len());
        query.insert(insert_idx, QueryParam::single("day_to", day));
        query.insert(insert_idx, QueryParam::single("day_from", day));
    }

    if !query.iter().any(|item| item.key == "limit") {
        query.push(QueryParam::single("limit", "10"));
    }
    if !query.iter().any(|item| item.key == "q")
        && let Some(value) = parsed.positionals.first()
    {
        query.push(QueryParam::single("q", value));
    }
    get(ctx, "/app/search/api/search", query)
}

#[must_use]
pub fn storage_summary(ctx: CommandContext<'_>) -> CommandOutput {
    if let Err(error) = parse_args(ctx.args, &[], &["--json", "--check"]) {
        return stderr(error);
    }
    get(ctx, "/app/settings/api/storage", vec![])
}

fn facet_muted(ctx: CommandContext<'_>, muted: bool) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &[]) {
        Ok(value) => value,
        Err(error) => return stderr(error),
    };
    let Some(name) = parsed.positionals.first() else {
        return stderr("Error: missing argument NAME");
    };
    post(
        ctx,
        HttpMethod::Put,
        &format!("/app/settings/api/facet/{name}"),
        Some(json!({"muted": muted})),
    )
}

fn last_value<'a>(parsed: &'a ParsedArgs, spellings: &[&str]) -> Option<(&'a str, &'a str)> {
    parsed.values.iter().rev().find_map(|(name, value)| {
        spellings
            .contains(&name.as_str())
            .then_some((name.as_str(), value.as_str()))
    })
}
fn query_values(parsed: &ParsedArgs, values: &[(&str, &str)]) -> Vec<QueryParam> {
    let mut params = Vec::new();
    let mut seen_keys = Vec::new();
    for (_, key) in values {
        if seen_keys.contains(key) {
            continue;
        }
        seen_keys.push(*key);
        let spellings: Vec<&str> = values
            .iter()
            .filter(|(_, k)| k == key)
            .map(|(opt, _)| *opt)
            .collect();
        if let Some((_, value)) = last_value(parsed, &spellings) {
            params.push(QueryParam::single(*key, value));
        }
    }
    params
}
fn get(ctx: CommandContext<'_>, path: &str, params: Vec<QueryParam>) -> CommandOutput {
    request(ctx, HttpMethod::Get, path, params, None)
}
fn get_json(ctx: &CommandContext<'_>, path: &str) -> Result<Value, CommandOutput> {
    send_request(ctx, HttpMethod::Get, path, vec![], None)
}
fn post(
    ctx: CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    json: Option<Value>,
) -> CommandOutput {
    request(ctx, method, path, vec![], json)
}
fn request(
    ctx: CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    params: Vec<QueryParam>,
    json: Option<Value>,
) -> CommandOutput {
    match send_request(&ctx, method, path, params, json) {
        Ok(value) => CommandOutput::success(format!("{}\n", json_pretty_ascii(&value))),
        Err(output) => output,
    }
}
fn send_request(
    ctx: &CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    params: Vec<QueryParam>,
    json: Option<Value>,
) -> Result<Value, CommandOutput> {
    send_request_for(
        solstone_core_cli_copy::ENGLISH,
        ctx,
        method,
        path,
        params,
        json,
    )
}
fn send_request_for(
    locale: &str,
    ctx: &CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    params: Vec<QueryParam>,
    json: Option<Value>,
) -> Result<Value, CommandOutput> {
    match ctx
        .transport
        .request(ApiRequest {
            method,
            path: path.to_string(),
            params,
            json,
            headers: crate::transport::locale_headers(locale),
            policy: TimeoutPolicy::Api,
        })
        .and_then(|response| decode_response(&response))
    {
        Ok(value) => Ok(value),
        Err(ClientError::Unreachable { .. }) => Err(stderr(crate::error::service_down_for(locale))),
        Err(error) => Err(stderr(
            error
                .detail_for(locale)
                .unwrap_or_else(|| error.message_for(locale)),
        )),
    }
}
fn stderr(value: impl AsRef<str>) -> CommandOutput {
    CommandOutput::failure(format!("{}\n", value.as_ref()), 1)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::command::{CommandContext, CommandOutput};
    use crate::error::SERVICE_DOWN_MESSAGE;
    use crate::seam::{ExpectedHttpCall, ScriptedHttpTransport};
    use crate::transport::{ApiRequest, HttpMethod, HttpResponse, QueryParam, TimeoutPolicy};

    fn expected_search(result: Result<HttpResponse, ClientError>) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/search/api/search".to_string(),
                params: vec![
                    QueryParam::single("limit", "10"),
                    QueryParam::single("q", "needle"),
                ],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result,
        }
    }

    fn run_search(transport: &ScriptedHttpTransport) -> CommandOutput {
        let args = vec!["needle".to_string()];
        let env = BTreeMap::new();
        search(CommandContext {
            args: &args,
            env: &env,
            stdin: "".into(),
            transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        })
    }

    fn run_entry(args: &[&str], transport: &ScriptedHttpTransport) -> CommandOutput {
        let (_, handler) = crate::aggregate::handler_for(&["journal", "read"])
            .expect("journal read is a registered native command");
        handler(CommandContext {
            args: &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
            env: &BTreeMap::new(),
            stdin: "".into(),
            transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        })
    }

    #[test]
    fn entry_routes_exact_search_reference_to_bounded_index_reader() {
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/search/api/read".to_owned(),
                params: vec![
                    QueryParam::single("path", "20260905/talents/pulse.jsonl"),
                    QueryParam::single("idx", "99"),
                    QueryParam::single("entry_id", "15744048"),
                ],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: br#"{"content":"one indexed entry"}"#.to_vec(),
                policy: TimeoutPolicy::Api,
            }),
        }]);
        let output = run_entry(
            &[
                "--path",
                "20260905/talents/pulse.jsonl",
                "--idx",
                "99",
                "--entry-id",
                "15744048",
            ],
            &transport,
        );
        assert_eq!(output.exit, 0, "{}", output.stderr);
        assert!(output.stdout.contains("one indexed entry"));
        transport.assert_done();
    }

    #[test]
    fn search_prefers_rejection_detail() {
        let transport =
            ScriptedHttpTransport::new(vec![expected_search(Err(ClientError::ReasonRejected {
                status: 400,
                error: "search rejected".to_string(),
                reason_code: Some("index_unavailable".to_string()),
                detail: Some("journal index is empty".to_string()),
                payload: Box::new(Value::Null),
            }))]);

        assert_eq!(
            run_search(&transport),
            CommandOutput {
                stdout: String::new(),
                stderr: "journal index is empty\n".to_string(),
                exit: 1,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn search_falls_back_to_rejection_message_without_detail() {
        let transport =
            ScriptedHttpTransport::new(vec![expected_search(Err(ClientError::ReasonRejected {
                status: 400,
                error: "search rejected".to_string(),
                reason_code: Some("index_unavailable".to_string()),
                detail: None,
                payload: Box::new(Value::Null),
            }))]);

        assert_eq!(
            run_search(&transport),
            CommandOutput {
                stdout: String::new(),
                stderr: "search rejected\n".to_string(),
                exit: 1,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn search_keeps_the_service_down_message_for_unreachable() {
        let transport = ScriptedHttpTransport::new(vec![expected_search(Err(
            ClientError::unreachable(Some("connection refused".to_string())),
        ))]);

        assert_eq!(
            run_search(&transport),
            CommandOutput {
                stdout: String::new(),
                stderr: format!("{SERVICE_DOWN_MESSAGE}\n"),
                exit: 1,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn search_renders_empty_results_as_success() {
        let transport = ScriptedHttpTransport::new(vec![expected_search(Ok(HttpResponse {
            status: 200,
            headers: vec![],
            body: b"[]".to_vec(),
            policy: TimeoutPolicy::Api,
        }))]);

        assert_eq!(
            run_search(&transport),
            CommandOutput {
                stdout: "[]\n".to_string(),
                stderr: String::new(),
                exit: 0,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn facet_delete_says_what_moved_and_the_day_it_is_erased() {
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Delete,
                    path: "/app/settings/api/facet/work".to_string(),
                    params: vec![],
                    json: Some(json!({"consent": true})),
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: json!({"success": true, "trash": {"id": "t1", "erase_at": "2026-11-17T06:00:00.000Z", "erase_day": "20261116"}})
                        .to_string()
                        .into_bytes(),
                    policy: TimeoutPolicy::Api,
                }),
            },
            crate::command::shell_today_call("20261111"),
        ]);
        let (_, handler) =
            crate::aggregate::handler_for(&["journal", "facet", "delete"]).expect("command");
        let args = vec!["work".to_owned(), "--yes".to_owned()];
        let env = BTreeMap::new();
        let output = handler(CommandContext {
            args: &args,
            env: &env,
            stdin: "".into(),
            transport: &transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        });
        assert_eq!(output.exit, 0, "{}", output.stderr);
        let day = crate::command::format_erase_day("20261116", Some("20261111")).unwrap();
        assert_eq!(
            output.stdout,
            format!(
                "{}\n",
                crate::command::moved_to_trash_line("work", "", Some(&day))
            )
        );
        transport.assert_done();
    }

    fn run_journal(
        command: &str,
        args: &[&str],
        transport: &ScriptedHttpTransport,
    ) -> CommandOutput {
        let (_, handler) = crate::aggregate::handler_for(&["journal", command])
            .unwrap_or_else(|| panic!("journal {command} is a registered native command"));
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let env = BTreeMap::new();
        handler(CommandContext {
            args: &args,
            env: &env,
            stdin: "".into(),
            transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        })
    }

    fn ok_search_call(params: Vec<QueryParam>) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/search/api/search".to_string(),
                params,
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: b"{}".to_vec(),
                policy: TimeoutPolicy::Api,
            }),
        }
    }

    fn ok_agents_call(params: Vec<QueryParam>) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/search/api/agents".to_string(),
                params,
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: b"{}".to_vec(),
                policy: TimeoutPolicy::Api,
            }),
        }
    }

    #[test]
    fn search_exact_day_maps_to_day_from_and_day_to() {
        for flag in ["--day", "-d"] {
            let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
                QueryParam::single("day_from", "20260921"),
                QueryParam::single("day_to", "20260921"),
                QueryParam::single("limit", "10"),
            ])]);
            let output = run_journal("search", &[flag, "20260921"], &transport);
            assert_eq!(output.exit, 0, "{}", output.stderr);
            transport.assert_done();
        }
    }

    #[test]
    fn search_exact_day_and_range_conflicts_refused() {
        for args in [
            &["--day", "20260921", "--day-from", "20260901"][..],
            &["--day", "20260921", "--day-to", "20260905"][..],
            &["-d", "20260921", "--day-from", "20260901"][..],
        ] {
            let transport = ScriptedHttpTransport::new(vec![]);
            let output = run_journal("search", args, &transport);
            assert_eq!(output.exit, 1);
            assert!(output.stdout.is_empty());
            assert!(output.stderr.contains("--day"));
            assert!(output.stderr.contains("--day-from"));
            assert!(output.stderr.contains("--day-to"));
            transport.assert_done();
        }
    }

    #[test]
    fn search_day_range_with_positional_query() {
        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("day_from", "A"),
            QueryParam::single("day_to", "B"),
            QueryParam::single("limit", "10"),
            QueryParam::single("q", "needle"),
        ])]);
        let output = run_journal(
            "search",
            &["--day-from", "A", "--day-to", "B", "needle"],
            &transport,
        );
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn search_limit_aliases_last_wins() {
        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("limit", "5"),
            QueryParam::single("q", "needle"),
        ])]);
        let output = run_journal("search", &["-n", "1", "--limit", "5", "needle"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("limit", "1"),
            QueryParam::single("q", "needle"),
        ])]);
        let output = run_journal("search", &["--limit", "5", "-n", "1", "needle"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn search_limit_only_without_positional() {
        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![QueryParam::single(
            "limit", "3",
        )])]);
        let output = run_journal("search", &["-n", "3"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn search_invalid_integer_options_rejected() {
        for (flag, val) in [
            ("-n", "99999999999999999999"),
            ("-n", "two"),
            ("-n", "-1"),
            ("--offset", "x"),
        ] {
            let transport = ScriptedHttpTransport::new(vec![]);
            let output = run_journal("search", &[flag, val], &transport);
            assert_eq!(output.exit, 1);
            assert!(output.stdout.is_empty());
            assert!(output.stderr.contains(flag));
            transport.assert_done();
        }
    }

    #[test]
    fn search_superseded_invalid_alias_discarded() {
        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![QueryParam::single(
            "limit", "5",
        )])]);
        let output = run_journal("search", &["-n", "two", "--limit", "5"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn search_trailing_invalid_alias_fails() {
        let transport = ScriptedHttpTransport::new(vec![]);
        let output = run_journal("search", &["--limit", "5", "-n", "two"], &transport);
        assert_eq!(output.exit, 1);
        assert!(output.stdout.is_empty());
        assert!(output.stderr.contains("-n"));
        transport.assert_done();
    }

    #[test]
    fn search_query_and_filter_aliases() {
        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("q", "Y"),
            QueryParam::single("limit", "10"),
        ])]);
        let output = run_journal("search", &["-q", "X", "--query", "Y"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("q", "X"),
            QueryParam::single("limit", "10"),
        ])]);
        let output = run_journal("search", &["--query", "Y", "-q", "X"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("q", "X"),
            QueryParam::single("limit", "10"),
        ])]);
        let output = run_journal("search", &["-q", "X", "Y"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("facet", "B"),
            QueryParam::single("limit", "10"),
        ])]);
        let output = run_journal("search", &["-f", "A", "--facet", "B"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_search_call(vec![
            QueryParam::single("agent", "B"),
            QueryParam::single("limit", "10"),
        ])]);
        let output = run_journal("search", &["--agent", "A", "-a", "B"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn agents_and_read_send_the_stream_with_its_segment() {
        let named = || {
            vec![
                QueryParam::single("day", "20260102"),
                QueryParam::single("segment", "090000_300"),
                QueryParam::single("stream", "laptop"),
            ]
        };
        let transport = ScriptedHttpTransport::new(vec![ok_agents_call(named())]);
        let options = ["-d", "20260102", "-s", "090000_300", "--stream", "laptop"];
        let output = run_journal("agents", &options, &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let mut params = named();
        params.push(QueryParam::single("agent", "flow"));
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/search/api/read".to_owned(),
                params,
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 200,
                headers: vec![],
                body: br#"{"content":"flow"}"#.to_vec(),
                policy: TimeoutPolicy::Api,
            }),
        }]);
        let output = run_journal("read", &[&["flow"][..], &options[..]].concat(), &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }

    #[test]
    fn agents_positional_and_option_precedence() {
        let transport = ScriptedHttpTransport::new(vec![ok_agents_call(vec![QueryParam::single(
            "day", "20260102",
        )])]);
        let output = run_journal("agents", &["20260101", "--day", "20260102"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_agents_call(vec![QueryParam::single(
            "day", "20260102",
        )])]);
        let output = run_journal("agents", &["--day", "20260102", "20260101"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();

        let transport = ScriptedHttpTransport::new(vec![ok_agents_call(vec![QueryParam::single(
            "day", "20260101",
        )])]);
        let output = run_journal("agents", &["20260101"], &transport);
        assert_eq!(output.exit, 0, "{}", output.stderr);
        transport.assert_done();
    }
}
