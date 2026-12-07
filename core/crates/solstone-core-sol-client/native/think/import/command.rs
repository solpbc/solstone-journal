// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use solstone_core_cli_copy::{Value as CopyValue, display_for, render_for};

use crate::command::{CommandContext, CommandOutput};
use crate::decode::decode_response;
use crate::error::ClientError;
use crate::json_format::sorted_json_compact_ascii;
use crate::transport::{
    ApiRequest, FormField, HttpMethod, MultipartFile, TimeoutPolicy, UploadRequest,
};

const IMPORT_API: &str = "/app/import/api";

#[must_use]
pub fn import_top_level(ctx: CommandContext<'_>) -> CommandOutput {
    import_with_preview(ctx, &mut |text, json| {
        use std::io::Write;
        // Keep --json stdout one document. Human progress goes to stderr in that mode.
        let mut output: Box<dyn Write> = if json {
            Box::new(std::io::stderr())
        } else {
            Box::new(std::io::stdout())
        };
        output
            .write_all(text.as_bytes())
            .and_then(|()| output.flush())
    })
}

fn import_with_preview(
    ctx: CommandContext<'_>,
    announce: &mut dyn FnMut(&str, bool) -> std::io::Result<()>,
) -> CommandOutput {
    let locale = ctx.human_locale_before_separator(&[
        "--timestamp",
        "--setting",
        "--source",
        "--sync",
        "--path",
    ]);
    let parsed = match parse_args(locale, ctx.args) {
        Ok(parsed) => parsed,
        Err(error) => return argparse_error(locale, error),
    };
    if parsed.help {
        return CommandOutput::success(render_for(locale, "journal.cli.sol.import.help", &[]));
    }
    if let Some(output) = reject_unsupported_modes(locale, &parsed) {
        return output;
    }
    if !parsed.extra.is_empty() {
        return argparse_error(
            locale,
            display_for(
                locale,
                "journal.cli.sol.import.argument.unexpected",
                [("arguments", &parsed.extra.join(" "))],
            ),
        );
    }
    if parsed.media.is_none() {
        return argparse_error(
            locale,
            render_for(locale, "journal.cli.sol.import.argument.media", &[]),
        );
    }
    run_import(locale, ctx, &parsed, announce)
}

#[derive(Debug, Clone, Default)]
struct ParsedArgs {
    media: Option<String>,
    extra: Vec<String>,
    timestamp: Option<String>,
    setting: Option<String>,
    source: Option<String>,
    force: bool,
    auto: AutoArg,
    dry_run: bool,
    json: bool,
    help: bool,
    backends: bool,
    sync: Option<String>,
    save: bool,
    path: Option<String>,
    list_importers: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum AutoArg {
    #[default]
    Absent,
    Bare,
    Guidance,
}

fn parse_args(locale: &str, args: &[String]) -> Result<ParsedArgs, String> {
    let mut parsed = ParsedArgs::default();
    let mut index = 0;
    while index < args.len() {
        let token = &args[index];
        if token == "--" {
            for value in &args[index + 1..] {
                push_positional(&mut parsed, value.clone());
            }
            break;
        }
        if token == "-h" || token == "--help" {
            parsed.help = true;
        } else if token == "--force" {
            parsed.force = true;
        } else if token == "--dry-run" {
            parsed.dry_run = true;
        } else if token == "--json" {
            parsed.json = true;
        } else if token == "-v" || token == "--verbose" {
        } else if token == "--backends" {
            parsed.backends = true;
        } else if token == "--save" {
            parsed.save = true;
        } else if token == "--list-importers" {
            parsed.list_importers = true;
        } else if let Some(value) = token.strip_prefix("--timestamp=") {
            parsed.timestamp = Some(value.to_string());
        } else if token == "--timestamp" {
            parsed.timestamp = Some(take_value(locale, args, &mut index, "--timestamp")?);
        } else if let Some(value) = token.strip_prefix("--setting=") {
            parsed.setting = Some(value.to_string());
        } else if token == "--setting" {
            parsed.setting = Some(take_value(locale, args, &mut index, "--setting")?);
        } else if let Some(value) = token.strip_prefix("--source=") {
            parsed.source = Some(value.to_string());
        } else if token == "--source" {
            parsed.source = Some(take_value(locale, args, &mut index, "--source")?);
        } else if let Some(value) = token.strip_prefix("--sync=") {
            parsed.sync = Some(value.to_string());
        } else if token == "--sync" {
            parsed.sync = Some(take_value(locale, args, &mut index, "--sync")?);
        } else if let Some(value) = token.strip_prefix("--path=") {
            parsed.path = Some(value.to_string());
        } else if token == "--path" {
            parsed.path = Some(take_value(locale, args, &mut index, "--path")?);
        } else if let Some(value) = token.strip_prefix("--auto=") {
            let _ = value;
            parsed.auto = AutoArg::Guidance;
        } else if token == "--auto" {
            if args
                .get(index + 1)
                .is_some_and(|value| !value.starts_with('-'))
            {
                parsed.auto = AutoArg::Guidance;
                index += 1;
            } else {
                parsed.auto = AutoArg::Bare;
            }
        } else if token.starts_with('-') {
            return Err(display_for(
                locale,
                "journal.cli.sol.import.argument.unknown",
                [("token", &token)],
            ));
        } else {
            push_positional(&mut parsed, token.clone());
        }
        index += 1;
    }
    Ok(parsed)
}

fn take_value(
    locale: &str,
    args: &[String],
    index: &mut usize,
    option: &str,
) -> Result<String, String> {
    *index += 1;
    args.get(*index).cloned().ok_or_else(|| {
        display_for(
            locale,
            "journal.cli.sol.link.argument.expected",
            [("option", &option)],
        )
    })
}

fn push_positional(parsed: &mut ParsedArgs, value: String) {
    if parsed.media.is_none() {
        parsed.media = Some(value);
    } else {
        parsed.extra.push(value);
    }
}

fn reject_unsupported_modes(locale: &str, parsed: &ParsedArgs) -> Option<CommandOutput> {
    if parsed.backends {
        return Some(rejected(display_for(
            locale,
            "journal.cli.sol.import.host.option",
            [("option", &"--backends")],
        )));
    }
    if parsed.list_importers {
        return Some(rejected(display_for(
            locale,
            "journal.cli.sol.import.host.option",
            [("option", &"--list-importers")],
        )));
    }
    if parsed.sync.is_some() {
        return Some(rejected(display_for(
            locale,
            "journal.cli.sol.import.host.option",
            [("option", &"--sync")],
        )));
    }
    if parsed.save {
        return Some(rejected(display_for(
            locale,
            "journal.cli.sol.import.host.option",
            [("option", &"--save")],
        )));
    }
    if parsed
        .path
        .as_deref()
        .is_some_and(|value| !value.is_empty())
    {
        return Some(rejected(display_for(
            locale,
            "journal.cli.sol.import.host.option",
            [("option", &"--path")],
        )));
    }
    if matches!(parsed.auto, AutoArg::Guidance) {
        return Some(rejected(render_for(
            locale,
            "journal.cli.sol.import.host.guidance",
            &[],
        )));
    }
    None
}

fn rejected(message: impl AsRef<str>) -> CommandOutput {
    CommandOutput::failure(format!("solstone import: {}\n", message.as_ref()), 2)
}

fn argparse_error(locale: &str, error: String) -> CommandOutput {
    CommandOutput::failure(
        display_for(
            locale,
            "journal.cli.sol.import.usage.error",
            [("error", &error)],
        ),
        2,
    )
}

fn run_import(
    locale: &str,
    ctx: CommandContext<'_>,
    parsed: &ParsedArgs,
    announce: &mut dyn FnMut(&str, bool) -> std::io::Result<()>,
) -> CommandOutput {
    let client_item_id = ctx
        .client_item_ids
        .map(|provider| provider.client_item_id())
        .unwrap_or_else(|| "00000000000000000000000000000000".to_string());
    let save_response = match save_media(locale, ctx, parsed, &client_item_id) {
        Ok(response) => response,
        Err(ImportError::Unreachable) => {
            return CommandOutput::failure(
                render_for(locale, "journal.cli.sol.import.journal.unreachable", &[]),
                1,
            );
        }
        Err(error) => return print_client_error(locale, error),
    };
    if save_response.get("status").and_then(Value::as_str) == Some("duplicate")
        || save_response
            .get("recommended_action")
            .and_then(Value::as_str)
            == Some("do_not_start")
    {
        return print_duplicate(locale, &save_response, parsed.json);
    }
    let staged_path = save_response
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_else(|| parsed.media.as_deref().unwrap_or_default())
        .to_string();
    let start_response = match start_import(locale, ctx, parsed, &save_response, announce) {
        Ok(response) => response,
        Err(ImportError::Unreachable) => {
            return CommandOutput::failure(
                display_for(
                    locale,
                    "journal.cli.sol.import.staged.unreachable",
                    [("staged_path", &staged_path)],
                ),
                1,
            );
        }
        Err(error) => return print_partial_error(locale, &staged_path, error),
    };
    if parsed.dry_run {
        return CommandOutput::success(if parsed.json {
            format!(
                "{}\n",
                sorted_json_compact_ascii(&Value::Object(start_response.clone()))
            )
        } else {
            format_size(locale, &start_response)
        });
    }
    print_success(locale, &save_response, &start_response, parsed.json)
}

#[derive(Debug, Clone)]
enum ImportError {
    Unreachable,
    Malformed,
    Client {
        error: String,
        detail: Option<String>,
    },
}

fn save_media(
    locale: &str,
    ctx: CommandContext<'_>,
    parsed: &ParsedArgs,
    client_item_id: &str,
) -> Result<Map<String, Value>, ImportError> {
    let media = parsed.media.as_deref().unwrap_or_default();
    let media_path = expand_user(media, ctx.env);
    let mut data = save_data(parsed, client_item_id);
    let local_error = |error: std::io::Error| ImportError::Client {
        error: error.to_string(),
        detail: None,
    };
    let source = ctx
        .files
        .map(|files| files.open_upload(&media_path))
        .transpose()
        .map_err(local_error)?
        .flatten();
    let response = if let Some(body) = source {
        let filename = media_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_string();
        ctx.transport
            .upload_stream(UploadRequest {
                path: format!("{IMPORT_API}/save"),
                files: vec![MultipartFile {
                    field_name: "file".to_string(),
                    filename,
                    content_type: Some("application/octet-stream".to_string()),
                    body,
                }],
                data: data
                    .into_iter()
                    .map(|(name, value)| FormField { name, value })
                    .collect(),
                headers: crate::transport::locale_headers(locale),
                boundary: None,
                policy: TimeoutPolicy::StreamingUpload,
            })
            .map_err(|error| match error {
                crate::transport::UploadError::Http(error) => map_transport_error(locale, error),
                crate::transport::UploadError::Source(error) => local_error(error),
            })?
    } else {
        let mut payload = Map::new();
        for (key, value) in data.drain(..) {
            payload.insert(key, Value::String(value));
        }
        payload.insert("path".to_string(), Value::String(path_string(&media_path)));
        ctx.transport
            .request(ApiRequest {
                method: HttpMethod::Post,
                path: format!("{IMPORT_API}/save-path"),
                params: vec![],
                json: Some(Value::Object(payload)),
                headers: crate::transport::locale_headers(locale),
                policy: TimeoutPolicy::Api,
            })
            .map_err(|e| map_transport_error(locale, e))?
    };
    decode_object(locale, response)
}

fn save_data(parsed: &ParsedArgs, client_item_id: &str) -> Vec<(String, String)> {
    let mut data = Vec::new();
    data.push(("imported_via".to_string(), "cli".to_string()));
    data.push(("client_item_id".to_string(), client_item_id.to_string()));
    push_payload_value(&mut data, "setting", parsed.setting.as_deref());
    push_payload_value(&mut data, "source_hint", parsed.source.as_deref());
    data
}

fn push_payload_value(data: &mut Vec<(String, String)>, key: &str, value: Option<&str>) {
    let Some(stripped) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    data.push((key.to_string(), stripped.to_string()));
}

fn start_import(
    locale: &str,
    ctx: CommandContext<'_>,
    parsed: &ParsedArgs,
    save_response: &Map<String, Value>,
    announce: &mut dyn FnMut(&str, bool) -> std::io::Result<()>,
) -> Result<Map<String, Value>, ImportError> {
    let path = save_response
        .get("path")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or(ImportError::Malformed)?;
    let timestamp = parsed
        .timestamp
        .as_deref()
        .or_else(|| {
            save_response
                .get("source_timestamp")
                .and_then(Value::as_str)
        })
        .or_else(|| save_response.get("timestamp").and_then(Value::as_str))
        .filter(|value| !value.is_empty())
        .ok_or(ImportError::Malformed)?;
    let import_id = save_response
        .get("timestamp")
        .and_then(Value::as_str)
        .ok_or(ImportError::Malformed)?;
    let mut payload = json!({ "path": path, "timestamp": timestamp, "import_id": import_id, "force": parsed.force,
        "timestamp_override": parsed.timestamp.is_some(), "resolved_timestamp": save_response.get("resolved_timestamp") });
    let preview = decode_object(
        locale,
        ctx.transport
            .request(ApiRequest {
                method: HttpMethod::Post,
                path: format!("{IMPORT_API}/preview"),
                params: vec![],
                json: Some(payload.clone()),
                headers: crate::transport::locale_headers(locale),
                policy: TimeoutPolicy::Upload,
            })
            .map_err(|e| map_transport_error(locale, e))?,
    )?;
    let token = preview
        .get("preview_token")
        .and_then(Value::as_str)
        .ok_or(ImportError::Malformed)?;
    let size = preview.get("size").ok_or(ImportError::Malformed)?;
    if size["recordings"].as_u64().is_none() || size["days"].as_u64().is_none() {
        return Err(ImportError::Malformed);
    }
    if parsed.dry_run {
        return Ok(preview);
    }
    if let Some(notice) = preview.get("force_notice").and_then(Value::as_str) {
        announce(notice, parsed.json).map_err(|error| ImportError::Client {
            error: display_for(
                locale,
                "journal.cli.sol.import.notice.failed",
                [("error", &error)],
            ),
            detail: None,
        })?;
    }
    announce(&format_size(locale, &preview), parsed.json).map_err(|error| ImportError::Client {
        error: display_for(
            locale,
            "journal.cli.sol.import.size.failed",
            [("error", &error)],
        ),
        detail: None,
    })?;
    payload["preview_token"] = json!(token);
    let response = ctx
        .transport
        .request(ApiRequest {
            method: HttpMethod::Post,
            path: format!("{IMPORT_API}/start"),
            params: vec![],
            json: Some(payload),
            headers: crate::transport::locale_headers(locale),
            policy: TimeoutPolicy::Upload,
        })
        .map_err(|e| map_transport_error(locale, e))?;
    let mut object = decode_object(locale, response)?;
    object.insert(
        "size".to_owned(),
        preview.get("size").cloned().ok_or(ImportError::Malformed)?,
    );
    let task_id = object
        .get("task_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    if task_id.is_none() {
        return Err(ImportError::Malformed);
    }
    Ok(object)
}

fn decode_object(
    locale: &str,
    response: crate::transport::HttpResponse,
) -> Result<Map<String, Value>, ImportError> {
    let value = decode_response(&response).map_err(|e| map_transport_error(locale, e))?;
    value.as_object().cloned().ok_or(ImportError::Malformed)
}

fn map_transport_error(locale: &str, error: ClientError) -> ImportError {
    match error {
        ClientError::Unreachable { .. } => ImportError::Unreachable,
        ClientError::MalformedSuccess { .. } => ImportError::Malformed,
        other => ImportError::Client {
            error: other.message_for(locale),
            detail: other.detail_for(locale),
        },
    }
}

fn print_client_error(locale: &str, error: ImportError) -> CommandOutput {
    match error {
        ImportError::Malformed => CommandOutput::failure(
            render_for(locale, "journal.cli.sol.import.response.malformed", &[]),
            1,
        ),
        ImportError::Client { error, detail } => {
            let mut stderr = display_for(
                locale,
                "journal.cli.sol.import.stage.failed",
                [("error", &error)],
            );
            if let Some(detail) = detail {
                stderr.push_str(&format!("solstone import: {detail}\n"));
            }
            CommandOutput::failure(stderr, 1)
        }
        ImportError::Unreachable => CommandOutput::failure(
            render_for(locale, "journal.cli.sol.import.journal.unreachable", &[]),
            1,
        ),
    }
}

fn print_partial_error(locale: &str, staged_path: &str, error: ImportError) -> CommandOutput {
    match error {
        ImportError::Malformed => CommandOutput::failure(
            display_for(
                locale,
                "journal.cli.sol.import.staged.malformed",
                [("staged_path", &staged_path)],
            ),
            1,
        ),
        ImportError::Client { error, detail } => {
            let mut stderr = display_for(
                locale,
                "journal.cli.sol.import.staged.failed",
                [("staged_path", &staged_path), ("error", &error)],
            );
            if let Some(detail) = detail {
                stderr.push_str(&format!("solstone import: {detail}\n"));
            }
            CommandOutput::failure(stderr, 1)
        }
        ImportError::Unreachable => CommandOutput::failure(
            display_for(
                locale,
                "journal.cli.sol.import.staged.unreachable",
                [("staged_path", &staged_path)],
            ),
            1,
        ),
    }
}

fn format_size(locale: &str, response: &Map<String, Value>) -> String {
    let size = response.get("size").unwrap_or(&Value::Null);
    // The journal counts the segments an import will add; say it as the
    // journal's own import size line does.
    let count = |key: &str, quantity: u64| {
        let text = quantity.to_string();
        render_for(
            locale,
            key,
            &[
                (
                    "quantity",
                    CopyValue::Cardinal(i64::try_from(quantity).unwrap_or(i64::MAX)),
                ),
                ("count", CopyValue::String(&text)),
            ],
        )
    };
    let segments = count(
        "journal.cli.importer.count.segment",
        size["recordings"].as_u64().unwrap_or(0),
    );
    let days = count(
        "journal.cli.importer.count.day",
        size["days"].as_u64().unwrap_or(0),
    );
    let mut output = display_for(
        locale,
        "journal.cli.importer.size.recordings.across",
        [("recordings", &segments), ("days", &days)],
    );
    output.push('\n');
    if let (Some(unit), Some(count)) = (
        size["other_units"][0].as_str(),
        size["other_units"][1].as_u64(),
    ) {
        output.push_str(&format!("{count} {unit}\n"));
    }
    if let Some(skipped) = size["skipped"].as_u64().filter(|count| *count > 0) {
        output.push_str(&display_for(
            locale,
            "journal.cli.sol.import.size.skipped",
            [("skipped", &skipped)],
        ));
    }
    output
}

fn print_success(
    locale: &str,
    save_response: &Map<String, Value>,
    start_response: &Map<String, Value>,
    json_out: bool,
) -> CommandOutput {
    let timestamp = save_response
        .get("timestamp")
        .cloned()
        .unwrap_or(Value::Null);
    let path = save_response.get("path").cloned().unwrap_or(Value::Null);
    let is_replay = start_response
        .get("replay")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if json_out {
        return crate::agent_output::literal_output(CommandOutput::success(format!(
            "{}\n",
            sorted_json_compact_ascii(&json!({
                "status": if is_replay { "replay" } else { "queued" },
                "path": path,
                "timestamp": timestamp,
                "save": Value::Object(save_response.clone()),
                "start": Value::Object(start_response.clone()),
            }))
        )));
    }
    let mut stdout = String::new();
    stdout.push_str(&display_for(
        locale,
        "journal.cli.sol.import.staged.path",
        [("path", &display_value(&path))],
    ));
    if let Some(timestamp) = timestamp.as_str().filter(|value| !value.is_empty()) {
        stdout.push_str(&display_for(
            locale,
            "journal.cli.sol.import.staged.timestamp",
            [("timestamp", &timestamp)],
        ));
    }
    if is_replay {
        if let Some(task_id) = start_response
            .get("task_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            stdout.push_str(&display_for(
                locale,
                "journal.cli.sol.import.task.started",
                [("task_id", &task_id)],
            ));
        } else {
            stdout.push_str(&render_for(
                locale,
                "journal.cli.sol.import.already.started",
                &[],
            ));
        }
    } else if let Some(task_id) = start_response.get("task_id").and_then(Value::as_str) {
        stdout.push_str(&display_for(
            locale,
            "journal.cli.sol.import.task.queued",
            [("task_id", &task_id)],
        ));
    } else {
        stdout.push_str(&render_for(locale, "journal.cli.sol.import.queued", &[]));
    }
    CommandOutput::success(stdout)
}

fn print_duplicate(
    locale: &str,
    save_response: &Map<String, Value>,
    json_out: bool,
) -> CommandOutput {
    if json_out {
        return crate::agent_output::literal_output(CommandOutput::success(format!(
            "{}\n",
            sorted_json_compact_ascii(&Value::Object(save_response.clone()))
        )));
    }
    let duplicate = save_response.get("duplicate").and_then(Value::as_object);
    let Some(duplicate) = duplicate else {
        return CommandOutput::success(render_for(
            locale,
            "journal.cli.sol.import.duplicate.skipping",
            &[],
        ));
    };
    match duplicate.get("state").and_then(Value::as_str) {
        Some("imported") => {
            let date = duplicate.get("imported_at").and_then(Value::as_str);
            let entries = duplicate
                .get("entry_count")
                .filter(|value| !value.is_null());
            let message = match (date, entries) {
                (Some(date), Some(value)) if value.as_u64().is_some() => {
                    let count = value.as_u64().expect("numeric entry count");
                    let line = render_for(
                        locale,
                        "journal.cli.sol.import.duplicate.entries",
                        &[
                            ("date", CopyValue::String(date)),
                            ("entries", CopyValue::String(&count.to_string())),
                            ("entries_quantity", crate::command::count_selector(count)),
                        ],
                    );
                    format!("{line}\n")
                }
                (Some(date), Some(value)) => display_for(
                    locale,
                    "journal.cli.sol.import.duplicate.entries.literal",
                    [("date", &date), ("entries", &display_value(value))],
                ),
                (Some(date), None) => display_for(
                    locale,
                    "journal.cli.sol.import.duplicate.imported",
                    [("date", &date)],
                ),
                (None, Some(value)) if value.as_u64().is_some() => {
                    let count = value.as_u64().expect("numeric entry count");
                    let line = render_for(
                        locale,
                        "journal.cli.sol.import.duplicate.entries.unknown",
                        &[
                            ("entries", CopyValue::String(&count.to_string())),
                            ("entries_quantity", crate::command::count_selector(count)),
                        ],
                    );
                    format!("{line}\n")
                }
                (None, Some(value)) => display_for(
                    locale,
                    "journal.cli.sol.import.duplicate.entries.literal.unknown",
                    [("entries", &display_value(value))],
                ),
                (None, None) => render_for(
                    locale,
                    "journal.cli.sol.import.duplicate.imported.unknown",
                    &[],
                ),
            };
            CommandOutput::success(message)
        }
        Some("staged") => {
            let message = match duplicate.get("import_id").and_then(Value::as_str) {
                Some(import_id) => display_for(
                    locale,
                    "journal.cli.sol.import.duplicate.staged",
                    [("import_id", &import_id)],
                ),
                None => render_for(
                    locale,
                    "journal.cli.sol.import.duplicate.staged.unknown",
                    &[],
                ),
            };
            CommandOutput::success(message)
        }
        _ => CommandOutput::success(render_for(
            locale,
            "journal.cli.sol.import.duplicate.skipping",
            &[],
        )),
    }
}

fn display_value(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}

fn expand_user(value: &str, env: &BTreeMap<String, String>) -> PathBuf {
    if value == "~" {
        return env
            .get("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = env.get("HOME")
    {
        return Path::new(home).join(rest);
    }
    PathBuf::from(value)
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::{BTreeMap, HashMap};

    use serde_json::json;

    use crate::command::{CommandContext, CommandOutput};
    use crate::error::ClientError;
    use crate::seam::{
        ExpectedHttpCall, FakeClientItemIdProvider, FixtureFileProvider, ScriptedHttpTransport,
    };
    use crate::transport::{
        ApiRequest, FormField, HttpMethod, HttpResponse, MultipartFile, TimeoutPolicy,
        UploadRequest,
    };

    fn string_args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    fn json_response(value: Value, policy: TimeoutPolicy) -> HttpResponse {
        HttpResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&value).expect("json response"),
            policy,
        }
    }

    fn run_import_case(
        args: &[&str],
        transport: &ScriptedHttpTransport,
        files: &FixtureFileProvider,
        client_item_ids: &FakeClientItemIdProvider,
    ) -> CommandOutput {
        let args = string_args(args);
        let env = BTreeMap::new();
        import_with_preview(
            CommandContext {
                args: &args,
                env: &env,
                stdin: "".into(),
                transport,
                clock: None,
                files: Some(files),
                build_identity: None,
                client_item_ids: Some(client_item_ids),
                notification_sink: None,
                link_pairing: None,
                link_serve: None,
                link_status_probe: None,
            },
            &mut |_, _| Ok(()),
        )
    }

    #[test]
    fn preview_and_failed_size_display_never_queue_processing() {
        for dry_run in [true, false] {
            let args = if dry_run {
                string_args(&["notes.txt", "--dry-run"])
            } else {
                string_args(&["notes.txt"])
            };
            let parsed = parse_args("en-US", &args).unwrap();
            let env = BTreeMap::new();
            let size = json!({"recordings":0,"days":0,"other_units":["other archive files",3],"skipped":2});
            let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: format!("{IMPORT_API}/preview"),
                    params: vec![],
                    json: Some(
                        json!({"path":"/staged/notes.txt","timestamp":"20261011_120000","import_id":"20261011_120000","force":false,"timestamp_override":false,"resolved_timestamp":null}),
                    ),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"token","size":size}),
                    TimeoutPolicy::Upload,
                )),
            }]);
            let context = CommandContext {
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
            };
            let saved = json!({"path":"/staged/notes.txt","timestamp":"20261011_120000"});
            let mut announced = false;
            let result = start_import(
                solstone_core_cli_copy::ENGLISH,
                context,
                &parsed,
                saved.as_object().unwrap(),
                &mut |text, _| {
                    announced = true;
                    assert_eq!(
                        text,
                        "0 segments across 0 days\n3 other archive files\n2 skipped\n"
                    );
                    Err(std::io::Error::other("closed output"))
                },
            );
            assert_eq!(result.is_ok(), dry_run);
            assert_eq!(announced, !dry_run);
            transport.assert_done();
        }
    }

    #[test]
    fn facet_is_rejected_while_setting_remains_a_supported_option() {
        let parsed = parse_args("en-US", &string_args(&["media.txt", "--setting", "office"]))
            .expect("setting parses");
        assert_eq!(parsed.setting.as_deref(), Some("office"));
        assert!(parse_args("en-US", &string_args(&["media.txt", "--facet", "work"])).is_err());
    }

    #[test]
    fn local_file_uses_multipart_upload_with_generated_client_item_id() {
        let mut fixtures = HashMap::new();
        fixtures.insert(PathBuf::from("/tmp/sample.txt"), b"hello".to_vec());
        let files = FixtureFileProvider::new(fixtures);
        let client_item_ids = FakeClientItemIdProvider::new("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Upload {
                expected: UploadRequest {
                    path: "/app/import/api/save".to_string(),
                    files: vec![MultipartFile {
                        field_name: "file".to_string(),
                        filename: "sample.txt".to_string(),
                        content_type: Some("application/octet-stream".to_string()),
                        body: b"hello".to_vec(),
                    }],
                    data: vec![
                        FormField {
                            name: "imported_via".to_string(),
                            value: "cli".to_string(),
                        },
                        FormField {
                            name: "client_item_id".to_string(),
                            value: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
                        },
                        FormField {
                            name: "setting".to_string(),
                            value: "office".to_string(),
                        },
                        FormField {
                            name: "source_hint".to_string(),
                            value: "ics".to_string(),
                        },
                    ],
                    headers: vec![],
                    boundary: None,
                    policy: TimeoutPolicy::StreamingUpload,
                },
                result: Ok(json_response(
                    json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000"
                    }),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/preview".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000",
                        "import_id": "20260101_120000",
                        "force": true, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"preview-1","size":{"recordings":2,"days":1,"skipped":0}}),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/start".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000",
                        "import_id": "20260101_120000",
                        "preview_token": "preview-1",
                        "force": true, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"status": "ok", "task_id": "task-file"}),
                    TimeoutPolicy::Upload,
                )),
            },
        ]);

        let output = run_import_case(
            &[
                "/tmp/sample.txt",
                "--setting",
                " office ",
                "--source",
                " ics ",
                "--force",
            ],
            &transport,
            &files,
            &client_item_ids,
        );

        assert_eq!(
            output,
            CommandOutput {
                stdout: "staged /staged/imports/20260101_120000/sample.txt\ntimestamp 20260101_120000\nqueued processing task task-file\n".to_string(),
                stderr: String::new(),
                exit: 0,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn replay_start_reports_replay_status_and_suppresses_queued_line() {
        let mut fixtures = HashMap::new();
        fixtures.insert(PathBuf::from("/tmp/sample.txt"), b"hello".to_vec());
        let files = FixtureFileProvider::new(fixtures);
        let client_item_ids = FakeClientItemIdProvider::new("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Upload {
                expected: UploadRequest {
                    path: "/app/import/api/save".to_string(),
                    files: vec![MultipartFile {
                        field_name: "file".to_string(),
                        filename: "sample.txt".to_string(),
                        content_type: Some("application/octet-stream".to_string()),
                        body: b"hello".to_vec(),
                    }],
                    data: vec![
                        FormField {
                            name: "imported_via".to_string(),
                            value: "cli".to_string(),
                        },
                        FormField {
                            name: "client_item_id".to_string(),
                            value: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
                        },
                        FormField {
                            name: "setting".to_string(),
                            value: "office".to_string(),
                        },
                        FormField {
                            name: "source_hint".to_string(),
                            value: "ics".to_string(),
                        },
                    ],
                    headers: vec![],
                    boundary: None,
                    policy: TimeoutPolicy::StreamingUpload,
                },
                result: Ok(json_response(
                    json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000"
                    }),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/preview".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000",
                        "import_id": "20260101_120000",
                        "force": true, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"preview-1","size":{"recordings":2,"days":1,"skipped":0}}),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/start".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_120000/sample.txt",
                        "timestamp": "20260101_120000",
                        "import_id": "20260101_120000",
                        "preview_token": "preview-1",
                        "force": true, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"status": "ok", "task_id": "task-file", "replay": true}),
                    TimeoutPolicy::Upload,
                )),
            },
        ]);

        let output = run_import_case(
            &[
                "/tmp/sample.txt",
                "--setting",
                " office ",
                "--source",
                " ics ",
                "--force",
            ],
            &transport,
            &files,
            &client_item_ids,
        );

        assert_eq!(output.exit, 0);
        assert!(!output.stdout.contains("queued processing task"));
        assert!(
            output
                .stdout
                .contains("staged /staged/imports/20260101_120000/sample.txt")
        );
        assert!(output.stdout.contains("timestamp 20260101_120000"));
        assert!(output.stdout.contains("task-file"));
        transport.assert_done();
    }

    #[test]
    fn replay_start_json_status_is_replay() {
        let save_resp = serde_json::from_value(json!({
            "path": "/staged/imports/20260101_120000/sample.txt",
            "timestamp": "20260101_120000"
        }))
        .unwrap();
        let start_resp = serde_json::from_value(json!({
            "status": "ok",
            "task_id": "task-123",
            "replay": true
        }))
        .unwrap();
        let output = print_success("en-US", &save_resp, &start_resp, true);
        assert_eq!(output.exit, 0);
        let parsed: Value = serde_json::from_str(&output.stdout).unwrap();
        assert_eq!(parsed["status"], "replay");
    }

    #[test]
    fn host_path_uses_save_path_and_timestamp_override_for_start() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("bbbbbbbbbbbb4bbb8bbbbbbbbbbbbbbb");
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/save-path".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "imported_via": "cli",
                        "client_item_id": "bbbbbbbbbbbb4bbb8bbbbbbbbbbbbbbb",
                        "path": "/journal-host/media/source-dir"
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(
                    json!({
                        "path": "/staged/imports/20260101_130000/source-dir",
                        "timestamp": "20260101_130000"
                    }),
                    TimeoutPolicy::Api,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/preview".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_130000/source-dir",
                        "timestamp": "20260202_030405",
                        "import_id": "20260101_130000",
                        "force": false, "timestamp_override": true, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"preview-1","size":{"recordings":2,"days":1,"skipped":0}}),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/start".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_130000/source-dir",
                        "timestamp": "20260202_030405",
                        "import_id": "20260101_130000",
                        "preview_token": "preview-1",
                        "force": false, "timestamp_override": true, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"status": "ok", "task_id": "task-path"}),
                    TimeoutPolicy::Upload,
                )),
            },
        ]);

        let output = run_import_case(
            &[
                "/journal-host/media/source-dir",
                "--timestamp",
                "20260202_030405",
            ],
            &transport,
            &files,
            &client_item_ids,
        );

        assert_eq!(
            output.stdout,
            "staged /staged/imports/20260101_130000/source-dir\ntimestamp 20260101_130000\nqueued processing task task-path\n"
        );
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit, 0);
        transport.assert_done();
    }

    #[test]
    fn json_output_is_sorted_and_includes_save_and_start_payloads() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("cccccccccccc4ccc8ccccccccccccccc");
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/save-path".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "imported_via": "cli",
                        "client_item_id": "cccccccccccc4ccc8ccccccccccccccc",
                        "path": "media.txt"
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(
                    json!({
                        "path": "/staged/imports/20260101_140000/media.txt",
                        "timestamp": "20260101_140000"
                    }),
                    TimeoutPolicy::Api,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/preview".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_140000/media.txt",
                        "timestamp": "20260101_140000",
                        "import_id": "20260101_140000",
                        "force": false, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"preview-1","size":{"recordings":2,"days":1,"skipped":0}}),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/start".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_140000/media.txt",
                        "timestamp": "20260101_140000",
                        "import_id": "20260101_140000",
                        "preview_token": "preview-1",
                        "force": false, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"status": "ok", "task_id": "task-json"}),
                    TimeoutPolicy::Upload,
                )),
            },
        ]);

        let output = run_import_case(
            &["media.txt", "--json"],
            &transport,
            &files,
            &client_item_ids,
        );

        assert_eq!(
            output.stdout,
            "{\"path\": \"/staged/imports/20260101_140000/media.txt\", \"save\": {\"path\": \"/staged/imports/20260101_140000/media.txt\", \"timestamp\": \"20260101_140000\"}, \"start\": {\"size\": {\"days\": 1, \"recordings\": 2, \"skipped\": 0}, \"status\": \"ok\", \"task_id\": \"task-json\"}, \"status\": \"queued\", \"timestamp\": \"20260101_140000\"}\n"
        );
        assert_eq!(output.stderr, "");
        assert_eq!(output.exit, 0);
        transport.assert_done();
    }

    #[test]
    fn host_only_modes_reject_with_frozen_messages() {
        let cases: Vec<(Vec<&str>, &str)> = vec![
            (
                vec!["--backends"],
                "solstone import: `--backends` requires the journal host. Run this on the journal host with `solstone journal importer`.\n",
            ),
            (
                vec!["--list-importers"],
                "solstone import: `--list-importers` requires the journal host. Run this on the journal host with `solstone journal importer`.\n",
            ),
            (
                vec!["--sync", "plaud"],
                "solstone import: `--sync` requires the journal host. Run this on the journal host with `solstone journal importer`.\n",
            ),
            (
                vec!["media.txt", "--save"],
                "solstone import: `--save` requires the journal host. Run this on the journal host with `solstone journal importer`.\n",
            ),
            (
                vec!["media.txt", "--path", "/tmp/source"],
                "solstone import: `--path` requires the journal host. Run this on the journal host with `solstone journal importer`.\n",
            ),
            (
                vec!["media.txt", "--auto", "timestamps are Pacific"],
                "solstone import: `--auto <guidance>` requires the journal host. Use `--timestamp` here or run `solstone journal importer`.\n",
            ),
        ];

        for (args, stderr) in cases {
            let files = FixtureFileProvider::default();
            let client_item_ids = FakeClientItemIdProvider::new("11111111111141118111111111111111");
            let transport = ScriptedHttpTransport::new(vec![]);
            let output = run_import_case(&args, &transport, &files, &client_item_ids);
            assert_eq!(
                output,
                CommandOutput {
                    stdout: String::new(),
                    stderr: stderr.to_string(),
                    exit: 2,
                },
                "{args:?}"
            );
            transport.assert_done();
        }
    }

    #[test]
    fn malformed_save_response_uses_frozen_error() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("11111111111141118111111111111111");
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/import/api/save-path".to_string(),
                params: vec![],
                json: Some(json!({
                    "imported_via": "cli",
                    "client_item_id": "11111111111141118111111111111111",
                    "path": "media.txt"
                })),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(json_response(json!([]), TimeoutPolicy::Api)),
        }]);

        let output = run_import_case(&["media.txt"], &transport, &files, &client_item_ids);

        assert_eq!(
            output,
            CommandOutput {
                stdout: String::new(),
                stderr: "solstone import: couldn't read journal response\n".to_string(),
                exit: 1,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn unreachable_save_response_uses_frozen_error() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("11111111111141118111111111111111");
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/import/api/save-path".to_string(),
                params: vec![],
                json: Some(json!({
                    "imported_via": "cli",
                    "client_item_id": "11111111111141118111111111111111",
                    "path": "media.txt"
                })),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Err(ClientError::unreachable(Some(
                "connection refused".to_string(),
            ))),
        }]);

        let output = run_import_case(&["media.txt"], &transport, &files, &client_item_ids);

        assert_eq!(
            output,
            CommandOutput {
                stdout: String::new(),
                stderr: "solstone import: couldn't reach the journal. Start it with 'solstone journal up' and retry.\n".to_string(),
                exit: 1,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn duplicate_save_response_short_circuits_without_start_request() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("11111111111141118111111111111111");
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/import/api/save-path".to_string(),
                params: vec![],
                json: Some(json!({
                    "imported_via": "cli",
                    "client_item_id": "11111111111141118111111111111111",
                    "path": "media.txt"
                })),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(json_response(
                json!({
                    "status": "duplicate",
                    "recommended_action": "do_not_start",
                    "duplicate": {
                        "state": "staged",
                        "import_id": "20260101_150000"
                    }
                }),
                TimeoutPolicy::Api,
            )),
        }]);

        let output = run_import_case(&["media.txt"], &transport, &files, &client_item_ids);

        assert_eq!(
            output,
            CommandOutput {
                stdout: "solstone import: already staged as 20260101_150000; skipping\n"
                    .to_string(),
                stderr: String::new(),
                exit: 0,
            }
        );
        transport.assert_done();
    }

    #[test]
    fn staged_but_not_queued_partial_failure_has_no_success_output() {
        let files = FixtureFileProvider::default();
        let client_item_ids = FakeClientItemIdProvider::new("11111111111141118111111111111111");
        let transport = ScriptedHttpTransport::new(vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/save-path".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "imported_via": "cli",
                        "client_item_id": "11111111111141118111111111111111",
                        "path": "media.txt"
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(
                    json!({
                        "path": "/staged/imports/20260101_160000/media.txt",
                        "timestamp": "20260101_160000"
                    }),
                    TimeoutPolicy::Api,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/preview".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_160000/media.txt",
                        "timestamp": "20260101_160000",
                        "import_id": "20260101_160000",
                        "force": false, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Ok(json_response(
                    json!({"preview_token":"preview-1","size":{"recordings":2,"days":1,"skipped":0}}),
                    TimeoutPolicy::Upload,
                )),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/import/api/start".to_string(),
                    params: vec![],
                    json: Some(json!({
                        "path": "/staged/imports/20260101_160000/media.txt",
                        "timestamp": "20260101_160000",
                        "import_id": "20260101_160000",
                        "preview_token": "preview-1",
                        "force": false, "timestamp_override": false, "resolved_timestamp": null,
                    })),
                    headers: vec![],
                    policy: TimeoutPolicy::Upload,
                },
                result: Err(ClientError::ReasonRejected {
                    status: 500,
                    error: "queue failed".to_string(),
                    reason_code: Some("import_metadata_failed".to_string()),
                    detail: None,
                    payload: Box::new(json!({"error": "queue failed"})),
                }),
            },
        ]);

        let output = run_import_case(&["media.txt"], &transport, &files, &client_item_ids);

        assert_eq!(output.stdout, "");
        assert_eq!(
            output.stderr,
            "solstone import: staged /staged/imports/20260101_160000/media.txt but processing was not queued: queue failed\n"
        );
        assert_eq!(output.exit, 1);
        assert!(!output.stdout.contains("queued processing"));
        transport.assert_done();
    }
}
