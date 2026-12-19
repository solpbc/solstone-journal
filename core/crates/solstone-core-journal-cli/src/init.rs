// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Browserless cold journal initialization (`solstone journal init`) over the
//! local account-bound transport (`UreqHttpTransport::for_environment`).

use std::ffi::OsString;
use std::io::{self, BufRead, IsTerminal, Write};

use serde_json::{Map, Value, json};
use solstone_core_cli_copy::{display_for, render_for};
use solstone_core_journal_config::{OwnerNameError, validate_owner_name};
use solstone_core_sol_client::convey_port::{EXIT_CONFIG, resolve_convey_port};
use solstone_core_sol_client::decode::decode_response;
use solstone_core_sol_client::error::{ClientError, service_down_for};
use solstone_core_sol_client::mark_text::spoken_mark_from_render_value;
use solstone_core_sol_client::seam::HttpTransport;
use solstone_core_sol_client::transport::{ApiRequest, HttpMethod, TimeoutPolicy, locale_headers};

use crate::Outcome;

const EXIT_FAILED: u8 = 1;
const EXIT_USAGE: u8 = 2;
const VALID_THINKING_CHOICES: &[&str] = &["local", "byo", "spp", "later"];

fn normalize_thinking_choice(raw: &str) -> Option<&'static str> {
    match raw {
        "local" => Some("local"),
        "byo" => Some("byo"),
        "confidential" | "spp" => Some("spp"),
        "later" => Some("later"),
        _ => None,
    }
}

fn display_thinking_choice(choice: &str, locale: &str) -> String {
    match choice {
        "spp" => render_for(
            locale,
            "journal.cli.journal.init.thinking.label.confidential",
            &[],
        ),
        "byo" => render_for(locale, "journal.cli.journal.init.thinking.label.byo", &[]),
        other => other.to_owned(),
    }
}

pub(crate) fn run(args: &[OsString]) -> Outcome {
    let locale = crate::process_language(args);
    let Some(args) = os_args_to_strings(args) else {
        return err_outcome(
            render_for(locale, "journal.cli.journal.init.error.utf8", &[]),
            EXIT_USAGE,
        );
    };
    if is_help(&args) {
        return ok_outcome(render_for(locale, "journal.cli.journal.init.help.v2", &[]));
    }
    let parsed = match parse_command(&args, locale) {
        Ok(cmd) => cmd,
        Err(outcome) => return outcome,
    };
    let port = match resolve_convey_port(locale) {
        Ok(port) => port,
        Err(message) => return err_outcome(message, EXIT_CONFIG),
    };
    let transport = port.transport();
    let is_tty = io::stdin().is_terminal() && io::stdout().is_terminal();
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut stdout = io::stdout();
    execute_command(
        &parsed,
        locale,
        crate::terminal_language(),
        &transport,
        &mut reader,
        &mut stdout,
        is_tty,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InitCommand {
    Status {
        json: bool,
    },
    Name {
        name: String,
        json: bool,
    },
    Mark {
        regenerate: bool,
        json: bool,
    },
    Lock {
        proposal_id: String,
        json: bool,
    },
    Thinking {
        choice: String,
        json: bool,
    },
    Finalize {
        name: Option<String>,
        timezone: Option<String>,
        json: bool,
    },
    Flow {
        name: Option<String>,
        accept_mark: bool,
        proposal_id: Option<String>,
        thinking: Option<String>,
        timezone: Option<String>,
        json: bool,
    },
}

fn is_help(args: &[String]) -> bool {
    matches!(
        args,
        [flag] if flag == "--help" || flag == "-h" || flag == "help"
    ) || (args.len() == 2 && (args[1] == "--help" || args[1] == "-h"))
}

fn os_args_to_strings(args: &[OsString]) -> Option<Vec<String>> {
    args.iter()
        .map(|arg| arg.to_str().map(str::to_owned))
        .collect()
}

fn parse_command(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    match args.first().map(String::as_str) {
        Some("status") => parse_status(&args[1..], locale),
        Some("name") => parse_name(&args[1..], locale),
        Some("mark") => parse_mark(&args[1..], locale),
        Some("lock") => parse_lock(&args[1..], locale),
        Some("thinking") => parse_thinking(&args[1..], locale),
        Some("finalize") => parse_finalize(&args[1..], locale),
        _ => parse_flow(args, locale),
    }
}

fn parse_name(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut name: Option<String> = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(unknown_arg(locale, other)),
            other => {
                if name.replace(other.to_owned()).is_some() {
                    return Err(unknown_arg(locale, other));
                }
            }
        }
    }
    let Some(raw) = name else {
        return Err(err_outcome(
            render_for(locale, "journal.cli.journal.init.usage.missing.name", &[]),
            EXIT_USAGE,
        ));
    };
    let valid = validate_cli_owner_name(&raw, locale)?;
    Ok(InitCommand::Name { name: valid, json })
}

fn parse_status(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut json = false;
    for arg in args {
        if arg == "--json" {
            json = true;
        } else {
            return Err(unknown_arg(locale, arg));
        }
    }
    Ok(InitCommand::Status { json })
}

fn parse_mark(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut regenerate = false;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--regenerate" => regenerate = true,
            "--json" => json = true,
            _ => return Err(unknown_arg(locale, arg)),
        }
    }
    Ok(InitCommand::Mark { regenerate, json })
}

fn parse_lock(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut proposal_id: Option<String> = None;
    let mut json = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--proposal-id" => {
                let value = iter
                    .next()
                    .ok_or_else(|| missing_value(locale, "--proposal-id"))?;
                if proposal_id.replace(value.clone()).is_some() {
                    return Err(unknown_arg(locale, arg));
                }
            }
            other if other.starts_with("--proposal-id=") => {
                let value = &other["--proposal-id=".len()..];
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--proposal-id"));
                }
                if proposal_id.replace(value.to_owned()).is_some() {
                    return Err(unknown_arg(locale, arg));
                }
            }
            other if other.starts_with('-') => return Err(unknown_arg(locale, other)),
            other => {
                if proposal_id.replace(other.to_owned()).is_some() {
                    return Err(unknown_arg(locale, other));
                }
            }
        }
    }
    let Some(proposal_id) = proposal_id.filter(|id| !id.trim().is_empty()) else {
        return Err(err_outcome(
            render_for(
                locale,
                "journal.cli.journal.init.usage.missing.proposal",
                &[],
            ),
            EXIT_USAGE,
        ));
    };
    Ok(InitCommand::Lock { proposal_id, json })
}

fn parse_thinking(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut choice: Option<String> = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(unknown_arg(locale, other)),
            other => {
                if choice.replace(other.to_owned()).is_some() {
                    return Err(unknown_arg(locale, other));
                }
            }
        }
    }
    let Some(choice) = choice else {
        return Err(err_outcome(
            render_for(
                locale,
                "journal.cli.journal.init.usage.missing.thinking",
                &[],
            ),
            EXIT_USAGE,
        ));
    };
    let normalized = validate_thinking_choice(&choice, locale)?;
    Ok(InitCommand::Thinking {
        choice: normalized.to_owned(),
        json,
    })
}

fn parse_finalize(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut name: Option<String> = None;
    let mut timezone: Option<String> = None;
    let mut json = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--name" => {
                let value = iter.next().ok_or_else(|| missing_value(locale, "--name"))?;
                name = Some(validate_cli_owner_name(value, locale)?);
            }
            other if other.starts_with("--name=") => {
                let value = &other["--name=".len()..];
                name = Some(validate_cli_owner_name(value, locale)?);
            }
            "--timezone" => {
                let value = iter
                    .next()
                    .ok_or_else(|| missing_value(locale, "--timezone"))?;
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--timezone"));
                }
                timezone = Some(value.clone());
            }
            other if other.starts_with("--timezone=") => {
                let value = &other["--timezone=".len()..];
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--timezone"));
                }
                timezone = Some(value.to_owned());
            }
            _ => return Err(unknown_arg(locale, arg)),
        }
    }
    Ok(InitCommand::Finalize {
        name,
        timezone,
        json,
    })
}

fn parse_flow(args: &[String], locale: &str) -> Result<InitCommand, Outcome> {
    let mut name: Option<String> = None;
    let mut accept_mark = false;
    let mut proposal_id: Option<String> = None;
    let mut thinking: Option<String> = None;
    let mut timezone: Option<String> = None;
    let mut json = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--accept-mark" => accept_mark = true,
            "--json" => json = true,
            "--name" => {
                let value = iter.next().ok_or_else(|| missing_value(locale, "--name"))?;
                name = Some(validate_cli_owner_name(value, locale)?);
            }
            other if other.starts_with("--name=") => {
                let value = &other["--name=".len()..];
                name = Some(validate_cli_owner_name(value, locale)?);
            }
            "--proposal-id" => {
                let value = iter
                    .next()
                    .ok_or_else(|| missing_value(locale, "--proposal-id"))?;
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--proposal-id"));
                }
                proposal_id = Some(value.clone());
            }
            other if other.starts_with("--proposal-id=") => {
                let value = &other["--proposal-id=".len()..];
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--proposal-id"));
                }
                proposal_id = Some(value.to_owned());
            }
            "--thinking" => {
                let value = iter
                    .next()
                    .ok_or_else(|| missing_value(locale, "--thinking"))?;
                let normalized = validate_thinking_choice(value, locale)?;
                thinking = Some(normalized.to_owned());
            }
            other if other.starts_with("--thinking=") => {
                let value = &other["--thinking=".len()..];
                let normalized = validate_thinking_choice(value, locale)?;
                thinking = Some(normalized.to_owned());
            }
            "--timezone" => {
                let value = iter
                    .next()
                    .ok_or_else(|| missing_value(locale, "--timezone"))?;
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--timezone"));
                }
                timezone = Some(value.clone());
            }
            other if other.starts_with("--timezone=") => {
                let value = &other["--timezone=".len()..];
                if value.trim().is_empty() {
                    return Err(missing_value(locale, "--timezone"));
                }
                timezone = Some(value.to_owned());
            }
            _ => return Err(unknown_arg(locale, arg)),
        }
    }
    if accept_mark && proposal_id.is_some() {
        return Err(err_outcome(
            render_for(locale, "journal.cli.journal.init.usage.flags.conflict", &[]),
            EXIT_USAGE,
        ));
    }
    Ok(InitCommand::Flow {
        name,
        accept_mark,
        proposal_id,
        thinking,
        timezone,
        json,
    })
}

fn owner_name_error_message(error: OwnerNameError, locale: &str) -> String {
    let key = match error {
        OwnerNameError::Empty => "journal.cli.journal.init.name.error.required",
        OwnerNameError::PathShaped => "journal.cli.journal.init.name.error.path",
        OwnerNameError::ControlChars => "journal.cli.journal.init.name.error.invalid",
        OwnerNameError::Placeholder => "journal.cli.journal.init.name.error.placeholder",
    };
    render_for(locale, key, &[])
}

fn validate_cli_owner_name(raw: &str, locale: &str) -> Result<String, Outcome> {
    validate_owner_name(raw)
        .map_err(|error| err_outcome(owner_name_error_message(error, locale), EXIT_USAGE))
}

fn validate_thinking_choice(choice: &str, locale: &str) -> Result<&'static str, Outcome> {
    normalize_thinking_choice(choice).ok_or_else(|| {
        err_outcome(
            display_for(
                locale,
                "journal.cli.journal.init.usage.invalid.thinking",
                [("choice", &choice)],
            ),
            EXIT_USAGE,
        )
    })
}

fn unknown_arg(locale: &str, arg: &str) -> Outcome {
    err_outcome(
        display_for(
            locale,
            "journal.cli.journal.init.usage.unknown",
            [("arg", &arg)],
        ),
        EXIT_USAGE,
    )
}

fn missing_value(locale: &str, flag: &str) -> Outcome {
    err_outcome(
        display_for(
            locale,
            "journal.cli.journal.init.usage.missing.value",
            [("flag", &flag)],
        ),
        EXIT_USAGE,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedMark {
    Locked {
        spoken: String,
        proposal_id: Option<String>,
    },
    Proposed {
        spoken: String,
        proposal_id: String,
    },
    /// Cold journal: `GET /init/api/state` returns `state: "unavailable"`,
    /// `proposal_id: null`, `render: null` when no candidate has been created yet.
    Uncommitted,
    /// Present/corrupt/malformed mark that cannot be rendered honestly.
    Unavailable {
        locked: bool,
        proposal_id: Option<String>,
    },
}

fn parse_state_mark(state: &Value) -> ParsedMark {
    let Some(mark_obj) = state.get("mark").and_then(Value::as_object) else {
        return ParsedMark::Unavailable {
            locked: false,
            proposal_id: None,
        };
    };
    let mark_state = mark_obj.get("state").and_then(Value::as_str).unwrap_or("");
    let proposal_id = mark_obj
        .get("proposal_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let render = mark_obj.get("render");
    match mark_state {
        "locked" => match render.and_then(spoken_mark_from_render_value) {
            Some(spoken) => ParsedMark::Locked {
                spoken,
                proposal_id,
            },
            None => ParsedMark::Unavailable {
                locked: true,
                proposal_id,
            },
        },
        "proposed" => match (
            render.and_then(spoken_mark_from_render_value),
            proposal_id.clone(),
        ) {
            (Some(spoken), Some(id)) => ParsedMark::Proposed {
                spoken,
                proposal_id: id,
            },
            _ => ParsedMark::Unavailable {
                locked: false,
                proposal_id,
            },
        },
        "unavailable" if proposal_id.is_none() && render.is_none_or(Value::is_null) => {
            ParsedMark::Uncommitted
        }
        _ => ParsedMark::Unavailable {
            locked: false,
            proposal_id,
        },
    }
}

fn parse_mark_endpoint_response(body: &Value) -> ParsedMark {
    let locked = body.get("locked").and_then(Value::as_bool).unwrap_or(false);
    let availability = body
        .get("availability")
        .and_then(Value::as_str)
        .unwrap_or("");
    let proposal_id = body
        .get("proposal_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let spoken = body.get("mark").and_then(spoken_mark_from_render_value);
    if locked || availability == "ready" {
        match spoken {
            Some(spoken) => ParsedMark::Locked {
                spoken,
                proposal_id,
            },
            None => ParsedMark::Unavailable {
                locked: true,
                proposal_id,
            },
        }
    } else if availability == "candidate" {
        match (spoken, proposal_id.clone()) {
            (Some(spoken), Some(id)) => ParsedMark::Proposed {
                spoken,
                proposal_id: id,
            },
            _ => ParsedMark::Unavailable {
                locked: false,
                proposal_id,
            },
        }
    } else {
        ParsedMark::Unavailable {
            locked,
            proposal_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ParsedIdentity {
    Confirmed(String),
    Suggested(String),
    Unset,
}

fn state_has_identity_contract(state: &Value) -> bool {
    state.get("identity").is_some_and(Value::is_object)
}

fn parse_state_identity(state: &Value) -> ParsedIdentity {
    if let Some(identity) = state.get("identity").and_then(Value::as_object) {
        let confirmed = identity
            .get("confirmed")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let name = identity
            .get("name")
            .and_then(Value::as_str)
            .and_then(|s| validate_owner_name(s).ok());
        let suggested = identity
            .get("suggested_name")
            .and_then(Value::as_str)
            .and_then(|s| validate_owner_name(s).ok());
        let resolved = name.or(suggested);
        let has_valid_name = identity
            .get("has_valid_name")
            .and_then(Value::as_bool)
            .unwrap_or(resolved.is_some());
        if let Some(valid) = resolved.filter(|_| has_valid_name) {
            return if confirmed {
                ParsedIdentity::Confirmed(valid)
            } else {
                ParsedIdentity::Suggested(valid)
            };
        }
        return ParsedIdentity::Unset;
    }
    for key in ["identity_name", "identity_preferred"] {
        if let Some(valid) = state
            .get(key)
            .and_then(Value::as_str)
            .and_then(|s| validate_owner_name(s).ok())
        {
            return ParsedIdentity::Suggested(valid);
        }
    }
    ParsedIdentity::Unset
}

fn state_recovery(state: &Value) -> Option<&str> {
    state
        .get("recovery")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn state_done(state: &Value) -> bool {
    state.get("done").and_then(Value::as_bool).unwrap_or(false)
}

fn state_thinking_choice(state: &Value) -> Option<String> {
    let thinking = state.get("thinking")?;
    let saved = thinking
        .get("saved")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !saved {
        return None;
    }
    thinking
        .get("choice")
        .and_then(Value::as_str)
        .filter(|choice| VALID_THINKING_CHOICES.contains(choice))
        .map(str::to_owned)
}

fn execute_command<R: BufRead, W: Write>(
    command: &InitCommand,
    locale: &str,
    setup_locale: &str,
    transport: &dyn HttpTransport,
    stdin: &mut R,
    stdout: &mut W,
    is_tty: bool,
) -> Outcome {
    match command {
        InitCommand::Status { json } => run_status(locale, transport, *json),
        InitCommand::Name { name, json } => run_name(locale, transport, name, *json),
        InitCommand::Mark { regenerate, json } => run_mark(locale, transport, *regenerate, *json),
        InitCommand::Lock { proposal_id, json } => run_lock(locale, transport, proposal_id, *json),
        InitCommand::Thinking { choice, json } => run_thinking(locale, transport, choice, *json),
        InitCommand::Finalize {
            name,
            timezone,
            json,
        } => run_finalize(
            locale,
            setup_locale,
            transport,
            name.as_deref(),
            timezone.as_deref(),
            *json,
        ),
        InitCommand::Flow {
            name,
            accept_mark,
            proposal_id,
            thinking,
            timezone,
            json,
        } => run_flow(
            locale,
            setup_locale,
            transport,
            stdin,
            stdout,
            is_tty,
            name.as_deref(),
            *accept_mark,
            proposal_id.as_deref(),
            thinking.as_deref(),
            timezone.as_deref(),
            *json,
        ),
    }
}

fn run_status(locale: &str, transport: &dyn HttpTransport, json_out: bool) -> Outcome {
    let state = match get_init_state(locale, transport) {
        Ok(state) => state,
        Err(ClientError::ReasonRejected {
            reason_code: Some(ref code),
            ..
        }) if code == "link_identity_error" => {
            if json_out {
                return Outcome::LocalFailure {
                    stdout: format!(
                        "{}\n",
                        json!({
                            "done": false,
                            "mark_state": "unavailable",
                            "mark": Value::Null,
                            "reason_code": "link_identity_error",
                        })
                    ),
                    stderr: String::new(),
                    exit: EXIT_FAILED,
                };
            }
            return Outcome::LocalFailure {
                stdout: format!(
                    "{}\n",
                    render_for(
                        locale,
                        "journal.cli.journal.init.status.mark.unavailable",
                        &[]
                    )
                ),
                stderr: String::new(),
                exit: EXIT_FAILED,
            };
        }
        Err(error) => return client_error_outcome(locale, error, None),
    };

    if let Some(recovery) = state_recovery(&state) {
        if json_out {
            return ok_outcome(
                json!({
                    "done": false,
                    "recovery": recovery,
                    "in_progress": state.get("in_progress").cloned().unwrap_or(Value::Null),
                    "snapshot_id": state.get("snapshot_id").cloned().unwrap_or(Value::Null),
                    "subtree": state.get("subtree").cloned().unwrap_or(Value::Null),
                    "source": state.get("source").cloned().unwrap_or(Value::Null),
                })
                .to_string(),
            );
        }
        return ok_outcome(display_for(
            locale,
            "journal.cli.journal.init.status.recovery",
            [("state", &recovery)],
        ));
    }

    let done = state_done(&state);
    let mark = parse_state_mark(&state);
    let thinking = state_thinking_choice(&state);
    let identity = parse_state_identity(&state);
    if json_out {
        return ok_outcome(status_json(done, &mark, thinking.as_deref(), &identity).to_string());
    }
    let mut lines = vec![render_for(
        locale,
        if done {
            "journal.cli.journal.init.status.done"
        } else {
            "journal.cli.journal.init.status.pending"
        },
        &[],
    )];
    append_identity_line(&mut lines, locale, &identity);
    append_mark_lines(&mut lines, locale, &mark);
    lines.push(match thinking {
        Some(choice) => {
            let label = display_thinking_choice(&choice, locale);
            display_for(
                locale,
                "journal.cli.journal.init.status.thinking.saved",
                [("choice", &label)],
            )
        }
        None => render_for(
            locale,
            "journal.cli.journal.init.status.thinking.unset",
            &[],
        ),
    });
    ok_outcome(lines.join("\n"))
}

fn run_name(locale: &str, transport: &dyn HttpTransport, name: &str, json_out: bool) -> Outcome {
    if let Err(outcome) = require_mutable_init_state(locale, transport) {
        return outcome;
    }
    let body = match post_init_action(
        locale,
        transport,
        json!({"action": "save_name", "name": name}),
    ) {
        Ok(body) => body,
        Err(error) => return init_action_error_outcome(locale, error, None, None),
    };
    let saved_name = match parse_state_identity(&body) {
        ParsedIdentity::Confirmed(saved) | ParsedIdentity::Suggested(saved) => saved,
        ParsedIdentity::Unset => name.to_owned(),
    };
    if json_out {
        return ok_outcome(json!({"name": saved_name, "name_confirmed": true}).to_string());
    }
    ok_outcome(display_for(
        locale,
        "journal.cli.journal.init.name.saved",
        [("name", &saved_name)],
    ))
}

fn require_mutable_init_state(
    locale: &str,
    transport: &dyn HttpTransport,
) -> Result<Value, Outcome> {
    let state = get_init_state(locale, transport)
        .map_err(|error| client_error_outcome(locale, error, None))?;
    if state_recovery(&state).is_some() {
        return Err(err_outcome(
            render_for(locale, "journal.cli.journal.init.recovery.paused", &[]),
            EXIT_FAILED,
        ));
    }
    if state_done(&state) {
        return Err(err_outcome(
            render_for(locale, "journal.cli.journal.init.already.done", &[]),
            EXIT_FAILED,
        ));
    }
    Ok(state)
}

fn run_mark(
    locale: &str,
    transport: &dyn HttpTransport,
    regenerate: bool,
    json_out: bool,
) -> Outcome {
    let state = match require_mutable_init_state(locale, transport) {
        Ok(state) => state,
        Err(outcome) => return outcome,
    };
    let mark = if regenerate {
        if matches!(
            parse_state_mark(&state),
            ParsedMark::Locked { .. } | ParsedMark::Unavailable { locked: true, .. }
        ) {
            return err_outcome(
                render_for(locale, "journal.cli.journal.init.mark.already.locked", &[]),
                EXIT_FAILED,
            );
        }
        let body = match post_init_action(locale, transport, json!({"action": "regenerate_mark"})) {
            Ok(body) => body,
            Err(error) => return init_action_error_outcome(locale, error, None, None),
        };
        parse_state_mark(&body)
    } else {
        let body = match request_json(locale, transport, HttpMethod::Get, "/init/mark", None) {
            Ok(body) => body,
            Err(error) => return client_error_outcome(locale, error, None),
        };
        parse_mark_endpoint_response(&body)
    };
    if matches!(mark, ParsedMark::Unavailable { .. }) {
        return err_outcome(
            render_for(
                locale,
                "journal.cli.journal.init.status.mark.unavailable",
                &[],
            ),
            EXIT_FAILED,
        );
    }
    if json_out {
        return ok_outcome(mark_json(&mark).to_string());
    }
    let mut lines = Vec::new();
    append_mark_lines(&mut lines, locale, &mark);
    ok_outcome(lines.join("\n"))
}

fn run_lock(
    locale: &str,
    transport: &dyn HttpTransport,
    proposal_id: &str,
    json_out: bool,
) -> Outcome {
    if let Err(outcome) = require_mutable_init_state(locale, transport) {
        return outcome;
    }
    let body = match post_init_action(
        locale,
        transport,
        json!({"action": "commit_mark", "proposal_id": proposal_id}),
    ) {
        Ok(body) => body,
        Err(error) => return init_action_error_outcome(locale, error, None, None),
    };
    let mark = parse_state_mark(&body);
    let ParsedMark::Locked { ref spoken, .. } = mark else {
        if json_out {
            return Outcome::LocalFailure {
                stdout: format!("{}\n", mark_json(&mark)),
                stderr: String::new(),
                exit: EXIT_FAILED,
            };
        }
        return err_outcome(
            render_for(
                locale,
                "journal.cli.journal.init.status.mark.unavailable",
                &[],
            ),
            EXIT_FAILED,
        );
    };
    if json_out {
        return ok_outcome(mark_json(&mark).to_string());
    }
    ok_outcome(display_for(
        locale,
        "journal.cli.journal.init.mark.locked",
        [("mark", spoken)],
    ))
}

fn run_thinking(
    locale: &str,
    transport: &dyn HttpTransport,
    choice: &str,
    json_out: bool,
) -> Outcome {
    if let Err(outcome) = require_mutable_init_state(locale, transport) {
        return outcome;
    }
    if let Err(error) = post_init_action(
        locale,
        transport,
        json!({"action": "save_thinking", "choice": choice}),
    ) {
        return init_action_error_outcome(locale, error, Some(choice), None);
    }
    if json_out {
        return ok_outcome(json!({"thinking": choice, "saved": true}).to_string());
    }
    let label = display_thinking_choice(choice, locale);
    ok_outcome(display_for(
        locale,
        "journal.cli.journal.init.thinking.saved",
        [("choice", &label)],
    ))
}

fn run_finalize(
    locale: &str,
    setup_locale: &str,
    transport: &dyn HttpTransport,
    name: Option<&str>,
    timezone: Option<&str>,
    json_out: bool,
) -> Outcome {
    if let Err(outcome) = require_mutable_init_state(locale, transport) {
        return outcome;
    }
    let mut payload = Map::new();
    payload.insert("action".to_owned(), Value::String("finalize".to_owned()));
    if let Some(name) = name {
        payload.insert("name".to_owned(), Value::String(name.to_owned()));
    }
    if let Some(tz) = timezone {
        payload.insert("timezone".to_owned(), Value::String(tz.to_owned()));
    }
    if setup_locale != solstone_core_cli_copy::ENGLISH {
        payload.insert(
            "language".to_owned(),
            Value::String(setup_locale.to_owned()),
        );
    }
    let body = match post_init_action(locale, transport, Value::Object(payload)) {
        Ok(body) => body,
        Err(error) => return init_action_error_outcome(locale, error, None, None),
    };
    let mark = parse_state_mark(&body);
    let thinking = state_thinking_choice(&body);
    let identity = match parse_state_identity(&body) {
        ParsedIdentity::Unset => name.map_or(ParsedIdentity::Unset, |n| {
            ParsedIdentity::Confirmed(n.to_owned())
        }),
        parsed => parsed,
    };
    if json_out {
        return ok_outcome(status_json(true, &mark, thinking.as_deref(), &identity).to_string());
    }
    let mut lines = vec![render_for(
        locale,
        "journal.cli.journal.init.finalized",
        &[],
    )];
    append_identity_line(&mut lines, locale, &identity);
    append_mark_lines(&mut lines, locale, &mark);
    ok_outcome(lines.join("\n"))
}

#[allow(clippy::too_many_arguments)]
fn run_flow<R: BufRead, W: Write>(
    locale: &str,
    setup_locale: &str,
    transport: &dyn HttpTransport,
    stdin: &mut R,
    stdout: &mut W,
    is_tty: bool,
    requested_name: Option<&str>,
    accept_mark: bool,
    requested_proposal_id: Option<&str>,
    requested_thinking: Option<&str>,
    requested_timezone: Option<&str>,
    json_out: bool,
) -> Outcome {
    let mut state = match require_mutable_init_state(locale, transport) {
        Ok(state) => state,
        Err(outcome) => return outcome,
    };

    let has_identity_contract = state_has_identity_contract(&state);
    let initial_mark = parse_state_mark(&state);
    let current_identity = parse_state_identity(&state);

    match &initial_mark {
        ParsedMark::Locked { proposal_id, .. }
        | ParsedMark::Unavailable {
            locked: true,
            proposal_id,
        } => {
            if let Some(expected) = requested_proposal_id
                && proposal_id.as_deref() != Some(expected)
            {
                let current = proposal_id.as_deref().unwrap_or("unknown");
                return err_outcome(
                    display_for(
                        locale,
                        "journal.cli.journal.init.mark.locked.mismatch",
                        [("current", &current)],
                    ),
                    EXIT_FAILED,
                );
            }
            if matches!(initial_mark, ParsedMark::Unavailable { .. }) {
                return err_outcome(
                    render_for(
                        locale,
                        "journal.cli.journal.init.status.mark.unavailable",
                        &[],
                    ),
                    EXIT_FAILED,
                );
            }
        }
        ParsedMark::Unavailable { locked: false, .. } => {
            return err_outcome(
                render_for(
                    locale,
                    "journal.cli.journal.init.status.mark.unavailable",
                    &[],
                ),
                EXIT_FAILED,
            );
        }
        ParsedMark::Proposed { .. } | ParsedMark::Uncommitted => {}
    }

    let noninteractive = !is_tty || json_out;
    if noninteractive {
        let needs_mark_action = matches!(
            initial_mark,
            ParsedMark::Proposed { .. } | ParsedMark::Uncommitted
        );
        if needs_mark_action && !accept_mark && requested_proposal_id.is_none() {
            return err_outcome(
                render_for(locale, "journal.cli.journal.init.noninteractive.mark", &[]),
                EXIT_USAGE,
            );
        }
        if requested_thinking.is_none() && state_thinking_choice(&state).is_none() {
            return err_outcome(
                render_for(
                    locale,
                    "journal.cli.journal.init.noninteractive.thinking",
                    &[],
                ),
                EXIT_USAGE,
            );
        }
        if requested_name.is_none() && matches!(current_identity, ParsedIdentity::Unset) {
            return err_outcome(
                render_for(locale, "journal.cli.journal.init.noninteractive.name", &[]),
                EXIT_USAGE,
            );
        }
    }

    let name_to_save: Option<String> = if let Some(explicit) = requested_name {
        Some(explicit.to_owned())
    } else {
        match &current_identity {
            ParsedIdentity::Confirmed(_) => None,
            ParsedIdentity::Suggested(default) if !noninteractive => {
                match prompt_name_loop(locale, stdin, stdout, Some(default.as_str())) {
                    Ok(chosen) => Some(chosen),
                    Err(outcome) => return outcome,
                }
            }
            ParsedIdentity::Unset if !noninteractive => {
                match prompt_name_loop(locale, stdin, stdout, None) {
                    Ok(chosen) => Some(chosen),
                    Err(outcome) => return outcome,
                }
            }
            ParsedIdentity::Suggested(suggested) => Some(suggested.clone()),
            ParsedIdentity::Unset => {
                return err_outcome(
                    render_for(locale, "journal.cli.journal.init.noninteractive.name", &[]),
                    EXIT_USAGE,
                );
            }
        }
    };

    let mut deferred_finalize_name: Option<String> = None;
    let mut resolved_identity = current_identity;
    if let Some(name) = name_to_save {
        match post_init_action(
            locale,
            transport,
            json!({"action": "save_name", "name": name}),
        ) {
            Ok(updated) => {
                resolved_identity = match parse_state_identity(&updated) {
                    ParsedIdentity::Unset => ParsedIdentity::Confirmed(name),
                    parsed => parsed,
                };
                state = updated;
            }
            Err(ClientError::ReasonRejected {
                status: 400,
                reason_code: Some(ref code),
                ..
            }) if code == "invalid_operation_for_state" && !has_identity_contract => {
                deferred_finalize_name = Some(name.clone());
                resolved_identity = ParsedIdentity::Confirmed(name);
            }
            Err(error) => return init_action_error_outcome(locale, error, None, None),
        }
    }

    let current_mark = parse_state_mark(&state);
    let mut newly_locked_spoken: Option<String> = None;

    let locked_mark_spoken = match current_mark {
        ParsedMark::Locked {
            spoken,
            proposal_id,
        } => {
            if let Some(expected) = requested_proposal_id
                && proposal_id.as_deref() != Some(expected)
            {
                let current = proposal_id.as_deref().unwrap_or("unknown");
                return err_outcome(
                    display_for(
                        locale,
                        "journal.cli.journal.init.mark.locked.mismatch",
                        [("current", &current)],
                    ),
                    EXIT_FAILED,
                );
            }
            spoken
        }
        ParsedMark::Unavailable {
            locked: true,
            proposal_id,
        } => {
            if let Some(expected) = requested_proposal_id
                && proposal_id.as_deref() != Some(expected)
            {
                let current = proposal_id.as_deref().unwrap_or("unknown");
                return err_outcome(
                    display_for(
                        locale,
                        "journal.cli.journal.init.mark.locked.mismatch",
                        [("current", &current)],
                    ),
                    EXIT_FAILED,
                );
            }
            return err_outcome(
                render_for(
                    locale,
                    "journal.cli.journal.init.status.mark.unavailable",
                    &[],
                ),
                EXIT_FAILED,
            );
        }
        ParsedMark::Unavailable { locked: false, .. } => {
            return err_outcome(
                render_for(
                    locale,
                    "journal.cli.journal.init.status.mark.unavailable",
                    &[],
                ),
                EXIT_FAILED,
            );
        }
        ParsedMark::Proposed {
            spoken,
            proposal_id,
        } => {
            let target_id = if let Some(explicit) = requested_proposal_id {
                explicit.to_owned()
            } else if accept_mark {
                proposal_id
            } else if !noninteractive {
                match prompt_mark_loop(locale, transport, stdin, stdout, spoken, proposal_id) {
                    Ok(id) => id,
                    Err(outcome) => return outcome,
                }
            } else {
                return err_outcome(
                    render_for(locale, "journal.cli.journal.init.noninteractive.mark", &[]),
                    EXIT_USAGE,
                );
            };
            let committed = match post_init_action(
                locale,
                transport,
                json!({"action": "commit_mark", "proposal_id": target_id}),
            ) {
                Ok(body) => body,
                Err(error) => return init_action_error_outcome(locale, error, None, None),
            };
            let spoken_after = match parse_state_mark(&committed) {
                ParsedMark::Locked { spoken, .. } => spoken,
                _ => {
                    return err_outcome(
                        render_for(
                            locale,
                            "journal.cli.journal.init.status.mark.unavailable",
                            &[],
                        ),
                        EXIT_FAILED,
                    );
                }
            };
            newly_locked_spoken = Some(spoken_after.clone());
            spoken_after
        }
        ParsedMark::Uncommitted => {
            let target_id = if let Some(explicit) = requested_proposal_id {
                explicit.to_owned()
            } else if accept_mark || !noninteractive {
                let mark_resp =
                    match request_json(locale, transport, HttpMethod::Get, "/init/mark", None) {
                        Ok(body) => body,
                        Err(error) => return client_error_outcome(locale, error, None),
                    };
                match parse_mark_endpoint_response(&mark_resp) {
                    ParsedMark::Locked { spoken, .. } => {
                        return finish_after_mark(
                            locale,
                            setup_locale,
                            transport,
                            stdin,
                            stdout,
                            is_tty,
                            &state,
                            &resolved_identity,
                            deferred_finalize_name.as_deref(),
                            spoken,
                            None,
                            requested_thinking,
                            requested_timezone,
                            json_out,
                        );
                    }
                    ParsedMark::Proposed {
                        spoken,
                        proposal_id,
                    } => {
                        if accept_mark {
                            proposal_id
                        } else {
                            match prompt_mark_loop(
                                locale,
                                transport,
                                stdin,
                                stdout,
                                spoken,
                                proposal_id,
                            ) {
                                Ok(id) => id,
                                Err(outcome) => return outcome,
                            }
                        }
                    }
                    ParsedMark::Uncommitted | ParsedMark::Unavailable { .. } => {
                        return err_outcome(
                            render_for(
                                locale,
                                "journal.cli.journal.init.status.mark.unavailable",
                                &[],
                            ),
                            EXIT_FAILED,
                        );
                    }
                }
            } else {
                return err_outcome(
                    render_for(locale, "journal.cli.journal.init.noninteractive.mark", &[]),
                    EXIT_USAGE,
                );
            };
            let committed = match post_init_action(
                locale,
                transport,
                json!({"action": "commit_mark", "proposal_id": target_id}),
            ) {
                Ok(body) => body,
                Err(error) => return init_action_error_outcome(locale, error, None, None),
            };
            let spoken_after = match parse_state_mark(&committed) {
                ParsedMark::Locked { spoken, .. } => spoken,
                _ => {
                    return err_outcome(
                        render_for(
                            locale,
                            "journal.cli.journal.init.status.mark.unavailable",
                            &[],
                        ),
                        EXIT_FAILED,
                    );
                }
            };
            newly_locked_spoken = Some(spoken_after.clone());
            spoken_after
        }
    };

    finish_after_mark(
        locale,
        setup_locale,
        transport,
        stdin,
        stdout,
        is_tty,
        &state,
        &resolved_identity,
        deferred_finalize_name.as_deref(),
        locked_mark_spoken,
        newly_locked_spoken.as_deref(),
        requested_thinking,
        requested_timezone,
        json_out,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_after_mark<R: BufRead, W: Write>(
    locale: &str,
    setup_locale: &str,
    transport: &dyn HttpTransport,
    stdin: &mut R,
    stdout: &mut W,
    is_tty: bool,
    initial_state: &Value,
    resolved_identity: &ParsedIdentity,
    deferred_finalize_name: Option<&str>,
    locked_mark_spoken: String,
    newly_locked_spoken: Option<&str>,
    requested_thinking: Option<&str>,
    requested_timezone: Option<&str>,
    json_out: bool,
) -> Outcome {
    let existing_thinking = state_thinking_choice(initial_state);
    let chosen_thinking = if let Some(choice) = requested_thinking {
        if let Err(error) = post_init_action(
            locale,
            transport,
            json!({"action": "save_thinking", "choice": choice}),
        ) {
            return init_action_error_outcome(locale, error, Some(choice), newly_locked_spoken);
        }
        choice.to_owned()
    } else if let Some(saved) = existing_thinking {
        saved
    } else if is_tty && !json_out {
        let choice = match prompt_thinking(locale, stdin, stdout, newly_locked_spoken) {
            Ok(choice) => choice,
            Err(outcome) => return outcome,
        };
        if let Err(error) = post_init_action(
            locale,
            transport,
            json!({"action": "save_thinking", "choice": choice}),
        ) {
            return init_action_error_outcome(locale, error, Some(&choice), newly_locked_spoken);
        }
        choice
    } else {
        let mut msg = render_for(
            locale,
            "journal.cli.journal.init.noninteractive.thinking",
            &[],
        );
        append_locked_note(&mut msg, locale, newly_locked_spoken);
        return err_outcome(msg, EXIT_USAGE);
    };

    let timezone = if let Some(tz) = requested_timezone {
        Some(tz.to_owned())
    } else if is_tty && !json_out && requested_thinking.is_none() {
        match prompt_optional_line(
            stdout,
            stdin,
            &render_for(locale, "journal.cli.journal.init.prompt.timezone", &[]),
        ) {
            Ok(tz) => tz,
            Err(()) => {
                let mut msg = render_for(locale, "journal.cli.journal.init.cancelled", &[]);
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_FAILED);
            }
        }
    } else {
        None
    };

    let mut payload = Map::new();
    payload.insert("action".to_owned(), Value::String("finalize".to_owned()));
    if let Some(name) = deferred_finalize_name {
        payload.insert("name".to_owned(), Value::String(name.to_owned()));
    }
    if let Some(tz) = timezone.as_deref() {
        payload.insert("timezone".to_owned(), Value::String(tz.to_owned()));
    }
    if setup_locale != solstone_core_cli_copy::ENGLISH {
        payload.insert(
            "language".to_owned(),
            Value::String(setup_locale.to_owned()),
        );
    }
    let finalized = match post_init_action(locale, transport, Value::Object(payload)) {
        Ok(body) => body,
        Err(error) => return init_action_error_outcome(locale, error, None, newly_locked_spoken),
    };
    let final_mark = parse_state_mark(&finalized);
    let final_thinking = state_thinking_choice(&finalized).unwrap_or(chosen_thinking);
    let final_identity = match parse_state_identity(&finalized) {
        ParsedIdentity::Unset => resolved_identity.clone(),
        parsed => parsed,
    };

    if json_out {
        return ok_outcome(
            status_json(true, &final_mark, Some(&final_thinking), &final_identity).to_string(),
        );
    }
    let mut lines = vec![render_for(
        locale,
        "journal.cli.journal.init.finalized",
        &[],
    )];
    append_identity_line(&mut lines, locale, &final_identity);
    let display_spoken = match final_mark {
        ParsedMark::Locked { spoken, .. } => spoken,
        _ => locked_mark_spoken,
    };
    lines.push(display_for(
        locale,
        "journal.cli.journal.init.mark.locked",
        [("mark", &display_spoken)],
    ));
    let thinking_label = display_thinking_choice(&final_thinking, locale);
    lines.push(display_for(
        locale,
        "journal.cli.journal.init.status.thinking.saved",
        [("choice", &thinking_label)],
    ));
    ok_outcome(lines.join("\n"))
}

fn prompt_name_loop<R: BufRead, W: Write>(
    locale: &str,
    stdin: &mut R,
    stdout: &mut W,
    default_name: Option<&str>,
) -> Result<String, Outcome> {
    loop {
        let prompt = match default_name {
            Some(default) => display_for(
                locale,
                "journal.cli.journal.init.prompt.name.default",
                [("default", &default)],
            ),
            None => render_for(locale, "journal.cli.journal.init.prompt.name.required", &[]),
        };
        let _ = write!(stdout, "{prompt} ");
        let _ = stdout.flush();
        let mut line = String::new();
        let read = stdin.read_line(&mut line).unwrap_or(0);
        if read == 0 {
            return Err(err_outcome(
                render_for(locale, "journal.cli.journal.init.cancelled", &[]),
                EXIT_FAILED,
            ));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(default) = default_name {
                return Ok(default.to_owned());
            }
            let _ = writeln!(
                stdout,
                "{}",
                owner_name_error_message(OwnerNameError::Empty, locale)
            );
            let _ = stdout.flush();
            continue;
        }
        match validate_owner_name(&line) {
            Ok(valid) => return Ok(valid),
            Err(error) => {
                let _ = writeln!(stdout, "{}", owner_name_error_message(error, locale));
                let _ = stdout.flush();
            }
        }
    }
}

fn prompt_mark_loop<R: BufRead, W: Write>(
    locale: &str,
    transport: &dyn HttpTransport,
    stdin: &mut R,
    stdout: &mut W,
    mut spoken: String,
    mut proposal_id: String,
) -> Result<String, Outcome> {
    loop {
        let _ = writeln!(
            stdout,
            "{}",
            display_for(
                locale,
                "journal.cli.journal.init.status.mark.proposed",
                [("mark", &spoken)],
            )
        );
        let _ = writeln!(
            stdout,
            "{}",
            display_for(
                locale,
                "journal.cli.journal.init.status.proposal",
                [("id", &proposal_id)],
            )
        );
        let _ = write!(
            stdout,
            "{} ",
            render_for(locale, "journal.cli.journal.init.prompt.mark", &[])
        );
        let _ = stdout.flush();
        let mut line = String::new();
        let read = stdin.read_line(&mut line).unwrap_or(0);
        if read == 0 {
            return Err(err_outcome(
                render_for(locale, "journal.cli.journal.init.cancelled", &[]),
                EXIT_FAILED,
            ));
        }
        match line.trim().to_ascii_lowercase().as_str() {
            "l" | "lock" => return Ok(proposal_id),
            "q" | "quit" => {
                return Err(err_outcome(
                    render_for(locale, "journal.cli.journal.init.cancelled", &[]),
                    EXIT_FAILED,
                ));
            }
            "r" | "regen" | "regenerate" => {
                let body =
                    post_init_action(locale, transport, json!({"action": "regenerate_mark"}))
                        .map_err(|error| init_action_error_outcome(locale, error, None, None))?;
                match parse_state_mark(&body) {
                    ParsedMark::Proposed {
                        spoken: next_spoken,
                        proposal_id: next_id,
                    } => {
                        spoken = next_spoken;
                        proposal_id = next_id;
                    }
                    ParsedMark::Locked {
                        proposal_id: Some(id),
                        ..
                    } => return Ok(id),
                    _ => {
                        return Err(err_outcome(
                            render_for(
                                locale,
                                "journal.cli.journal.init.status.mark.unavailable",
                                &[],
                            ),
                            EXIT_FAILED,
                        ));
                    }
                }
            }
            _ => {
                let _ = writeln!(
                    stdout,
                    "{}",
                    render_for(locale, "journal.cli.journal.init.prompt.mark.invalid", &[])
                );
                let _ = stdout.flush();
            }
        }
    }
}

fn prompt_thinking<R: BufRead, W: Write>(
    locale: &str,
    stdin: &mut R,
    stdout: &mut W,
    newly_locked_spoken: Option<&str>,
) -> Result<String, Outcome> {
    loop {
        let _ = write!(
            stdout,
            "{} ",
            render_for(locale, "journal.cli.journal.init.prompt.thinking", &[])
        );
        let _ = stdout.flush();
        let mut line = String::new();
        let read = stdin.read_line(&mut line).unwrap_or(0);
        if read == 0 {
            let mut msg = render_for(locale, "journal.cli.journal.init.cancelled", &[]);
            append_locked_note(&mut msg, locale, newly_locked_spoken);
            return Err(err_outcome(msg, EXIT_FAILED));
        }
        let choice = line.trim().to_ascii_lowercase();
        if let Some(normalized) = normalize_thinking_choice(&choice) {
            return Ok(normalized.to_owned());
        }
        let _ = writeln!(
            stdout,
            "{}",
            display_for(
                locale,
                "journal.cli.journal.init.usage.invalid.thinking",
                [("choice", &choice)],
            )
        );
        let _ = stdout.flush();
    }
}

fn prompt_optional_line<R: BufRead, W: Write>(
    stdout: &mut W,
    stdin: &mut R,
    prompt: &str,
) -> Result<Option<String>, ()> {
    let _ = write!(stdout, "{prompt} ");
    let _ = stdout.flush();
    let mut line = String::new();
    let read = stdin.read_line(&mut line).map_err(|_| ())?;
    if read == 0 {
        return Err(());
    }
    let trimmed = line.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed.to_owned()))
    }
}

fn get_init_state(locale: &str, transport: &dyn HttpTransport) -> Result<Value, ClientError> {
    request_json(locale, transport, HttpMethod::Get, "/init/api/state", None)
}

fn post_init_action(
    locale: &str,
    transport: &dyn HttpTransport,
    payload: Value,
) -> Result<Value, ClientError> {
    request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/action",
        Some(payload),
    )
}

fn request_json(
    locale: &str,
    transport: &dyn HttpTransport,
    method: HttpMethod,
    path: &str,
    json_body: Option<Value>,
) -> Result<Value, ClientError> {
    let response = transport.request(ApiRequest {
        method,
        path: path.to_owned(),
        params: vec![],
        json: json_body,
        headers: locale_headers(locale),
        policy: TimeoutPolicy::Api,
    })?;
    decode_response(&response)
}

fn init_action_error_outcome(
    locale: &str,
    error: ClientError,
    saving_thinking_choice: Option<&str>,
    newly_locked_spoken: Option<&str>,
) -> Outcome {
    if let ClientError::ReasonRejected {
        status,
        reason_code,
        detail,
        ..
    } = &error
    {
        match reason_code.as_deref() {
            Some("proposal_conflict") => {
                let mut msg = render_for(locale, "journal.cli.journal.init.mark.conflict", &[]);
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_FAILED);
            }
            Some("restore_pending") => {
                let mut msg = render_for(locale, "journal.cli.journal.init.recovery.paused", &[]);
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_FAILED);
            }
            Some("local_unavailable") => {
                let mut msg = render_for(
                    locale,
                    "journal.cli.journal.init.thinking.local.unavailable",
                    &[],
                );
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_FAILED);
            }
            Some("start_failed") if *status == 503 && saving_thinking_choice == Some("local") => {
                let detail_text = detail
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("unavailable");
                let mut msg = display_for(
                    locale,
                    "journal.cli.journal.init.thinking.download.failed",
                    [("detail", &detail_text)],
                );
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_FAILED);
            }
            Some(
                "owner_name_required"
                | "owner_name_path"
                | "owner_name_invalid"
                | "owner_name_placeholder",
            ) => {
                let mut msg = detail
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| error.message_for(locale));
                append_locked_note(&mut msg, locale, newly_locked_spoken);
                return err_outcome(msg, EXIT_USAGE);
            }
            _ => {}
        }
    }
    client_error_outcome(locale, error, newly_locked_spoken)
}

fn client_error_outcome(
    locale: &str,
    error: ClientError,
    newly_locked_spoken: Option<&str>,
) -> Outcome {
    let mut msg = match &error {
        ClientError::Unreachable { .. } => service_down_for(locale),
        ClientError::LocalAccessClosed => error.message_for(locale),
        // With no selected root, the first reply is to the setup request itself.
        ClientError::ReasonRejected {
            status: 409,
            reason_code: Some(code),
            ..
        } if code == "local_access_closed" => ClientError::LocalAccessClosed.message_for(locale),
        ClientError::ReasonRejected { detail, .. } => {
            let base = error.message_for(locale);
            match detail.as_deref().filter(|s| !s.trim().is_empty()) {
                Some(detail) if detail != base => format!("{base}: {detail}"),
                _ => base,
            }
        }
        _ => {
            let text = error.message_for(locale);
            display_for(
                locale,
                "journal.cli.journal.init.error.request",
                [("message", &text)],
            )
        }
    };
    append_locked_note(&mut msg, locale, newly_locked_spoken);
    err_outcome(msg, EXIT_FAILED)
}

fn append_locked_note(message: &mut String, locale: &str, newly_locked_spoken: Option<&str>) {
    if let Some(spoken) = newly_locked_spoken {
        message.push('\n');
        message.push_str(&display_for(
            locale,
            "journal.cli.journal.init.partial.mark.locked",
            [("mark", &spoken)],
        ));
    }
}

fn append_identity_line(lines: &mut Vec<String>, locale: &str, identity: &ParsedIdentity) {
    lines.push(match identity {
        ParsedIdentity::Confirmed(name) => display_for(
            locale,
            "journal.cli.journal.init.status.name.confirmed",
            [("name", name)],
        ),
        ParsedIdentity::Suggested(name) => display_for(
            locale,
            "journal.cli.journal.init.status.name.suggested",
            [("name", name)],
        ),
        ParsedIdentity::Unset => {
            render_for(locale, "journal.cli.journal.init.status.name.unset", &[])
        }
    });
}

fn append_mark_lines(lines: &mut Vec<String>, locale: &str, mark: &ParsedMark) {
    match mark {
        ParsedMark::Locked { spoken, .. } => {
            lines.push(display_for(
                locale,
                "journal.cli.journal.init.status.mark.locked",
                [("mark", spoken)],
            ));
        }
        ParsedMark::Proposed {
            spoken,
            proposal_id,
        } => {
            lines.push(display_for(
                locale,
                "journal.cli.journal.init.status.mark.proposed",
                [("mark", spoken)],
            ));
            lines.push(display_for(
                locale,
                "journal.cli.journal.init.status.proposal",
                [("id", proposal_id)],
            ));
        }
        ParsedMark::Uncommitted => {
            lines.push(render_for(
                locale,
                "journal.cli.journal.init.status.mark.uncommitted",
                &[],
            ));
        }
        ParsedMark::Unavailable { .. } => {
            lines.push(render_for(
                locale,
                "journal.cli.journal.init.status.mark.unavailable",
                &[],
            ));
        }
    }
}

fn mark_json(mark: &ParsedMark) -> Value {
    match mark {
        ParsedMark::Locked {
            spoken,
            proposal_id,
        } => json!({
            "mark_state": "locked",
            "locked": true,
            "mark": spoken,
            "proposal_id": proposal_id,
        }),
        ParsedMark::Proposed {
            spoken,
            proposal_id,
        } => json!({
            "mark_state": "proposed",
            "locked": false,
            "mark": spoken,
            "proposal_id": proposal_id,
        }),
        ParsedMark::Uncommitted => json!({
            "mark_state": "uncommitted",
            "locked": false,
            "mark": Value::Null,
            "proposal_id": Value::Null,
        }),
        ParsedMark::Unavailable {
            locked,
            proposal_id,
        } => json!({
            "mark_state": "unavailable",
            "locked": locked,
            "mark": Value::Null,
            "proposal_id": proposal_id,
        }),
    }
}

fn status_json(
    done: bool,
    mark: &ParsedMark,
    thinking: Option<&str>,
    identity: &ParsedIdentity,
) -> Value {
    let mut map = match mark_json(mark) {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    map.insert("done".to_owned(), Value::Bool(done));
    map.insert(
        "thinking".to_owned(),
        thinking.map_or(Value::Null, |choice| Value::String(choice.to_owned())),
    );
    let (name_val, confirmed) = match identity {
        ParsedIdentity::Confirmed(name) => (Value::String(name.clone()), true),
        ParsedIdentity::Suggested(name) => (Value::String(name.clone()), false),
        ParsedIdentity::Unset => (Value::Null, false),
    };
    map.insert("name".to_owned(), name_val);
    map.insert("name_confirmed".to_owned(), Value::Bool(confirmed));
    Value::Object(map)
}

fn ok_outcome(text: String) -> Outcome {
    Outcome::LocalSuccess {
        stdout: format!("{text}\n"),
        stderr: String::new(),
    }
}

fn err_outcome(text: String, exit: u8) -> Outcome {
    Outcome::LocalFailure {
        stdout: String::new(),
        stderr: format!("{text}\n"),
        exit,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use serde_json::json;
    use solstone_core_cli_copy::ENGLISH;
    use solstone_core_sol_client::mark_text::{mark_from_jid, spoken_mark};
    use solstone_core_sol_client::seam::{ExpectedHttpCall, ScriptedHttpTransport};
    use solstone_core_sol_client::transport::HttpResponse;

    use super::*;

    const JID_A: &str = "01234567-89ab-8cde-8f01-23456789abcd";
    const JID_B: &str = "fedcba98-7654-8321-8fed-cba987654321";

    fn render_spec(jid: &str) -> (Value, String) {
        let spec = mark_from_jid(jid).expect("mark").to_render_spec();
        let spoken = spoken_mark(&spec);
        (serde_json::to_value(&spec).expect("json"), spoken)
    }

    fn http_get(path: &str, status: u16, body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: path.to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status,
                headers: vec![],
                body: body.to_string().into_bytes(),
                policy: TimeoutPolicy::Api,
            }),
        }
    }

    fn http_post(path: &str, payload: Value, status: u16, body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: path.to_owned(),
                params: vec![],
                json: Some(payload),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status,
                headers: vec![],
                body: body.to_string().into_bytes(),
                policy: TimeoutPolicy::Api,
            }),
        }
    }

    fn run_args(
        args: &[&str],
        transport: &ScriptedHttpTransport,
        stdin_text: &str,
        is_tty: bool,
    ) -> (Outcome, String) {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let cmd = match parse_command(&owned, ENGLISH) {
            Ok(cmd) => cmd,
            Err(outcome) => return (outcome, String::new()),
        };
        let mut reader = Cursor::new(stdin_text.as_bytes());
        let mut streamed = Vec::new();
        let outcome = execute_command(
            &cmd,
            ENGLISH,
            ENGLISH,
            transport,
            &mut reader,
            &mut streamed,
            is_tty,
        );
        (
            outcome,
            String::from_utf8(streamed).expect("utf-8 streamed stdout"),
        )
    }

    #[test]
    fn closed_port_stops_setup_without_repeating_the_responder_message() {
        let transport = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            409,
            json!({"reason_code": "local_access_closed", "error": "untrusted error", "detail": "untrusted detail"}),
        )]);
        let (outcome, streamed) = run_args(
            &[
                "--name",
                "Synthetic",
                "--accept-mark",
                "--thinking",
                "later",
            ],
            &transport,
            "",
            false,
        );
        let Outcome::LocalFailure {
            stdout,
            stderr,
            exit,
        } = outcome
        else {
            panic!("expected refusal, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        assert!(streamed.is_empty() && stdout.is_empty());
        assert_eq!(
            stderr.trim(),
            ClientError::LocalAccessClosed.message_for(ENGLISH)
        );
        transport.assert_done();
    }

    #[test]
    fn status_treats_cold_unavailable_as_uncommitted_without_creating_candidate() {
        let transport = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "unavailable", "proposal_id": null, "render": null },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&["status", "--json"], &transport, "", false);
        let Outcome::LocalSuccess { stdout, stderr } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(stderr.is_empty());
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["done"], false);
        assert_eq!(parsed["mark_state"], "uncommitted");
        assert!(parsed["mark"].is_null());
        assert!(parsed["name"].is_null());
        assert_eq!(parsed["name_confirmed"], false);
        transport.assert_done();
    }

    #[test]
    fn status_distinguishes_link_identity_error_and_malformed_render_as_unavailable() {
        let transport = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            500,
            json!({
                "error": "identity failed",
                "reason_code": "link_identity_error",
                "detail": "corrupt CA"
            }),
        )]);
        let (outcome, _) = run_args(&["status", "--json"], &transport, "", false);
        let Outcome::LocalFailure { stdout, exit, .. } = outcome else {
            panic!("expected failure, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["mark_state"], "unavailable");
        transport.assert_done();

        let bad_render = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": {} },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&["status", "--json"], &bad_render, "", false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["mark_state"], "unavailable");
        bad_render.assert_done();
    }

    #[test]
    fn status_recognizes_proposed_and_locked_canonical_spoken_mark() {
        let (spec_a, spoken_a) = render_spec(JID_A);
        let transport = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": "later", "saved": true }
            }),
        )]);
        let (outcome, _) = run_args(&["status"], &transport, "", false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(stdout.contains(&spoken_a), "{stdout}");
        assert!(stdout.contains(JID_A), "{stdout}");
        transport.assert_done();
    }

    #[test]
    fn mutating_subcommands_refuse_when_already_initialized() {
        let (spec_a, _) = render_spec(JID_A);
        let done_state = json!({
            "done": true,
            "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
            "thinking": { "choice": "later", "saved": true }
        });
        for argv in [
            vec!["name", "Ada"],
            vec!["mark"],
            vec!["mark", "--regenerate"],
            vec!["lock", JID_A],
            vec!["thinking", "later"],
            vec!["finalize"],
            vec!["--accept-mark", "--thinking", "later"],
        ] {
            let transport = ScriptedHttpTransport::new(vec![http_get(
                "/init/api/state",
                200,
                done_state.clone(),
            )]);
            let (outcome, _) = run_args(&argv, &transport, "", false);
            assert!(
                matches!(outcome, Outcome::LocalFailure { exit: 1, .. }),
                "argv={argv:?} got {outcome:?}"
            );
            transport.assert_done();
        }
    }

    #[test]
    fn one_shot_cold_init_creates_candidate_locks_saves_thinking_and_finalizes() {
        let (spec_a, spoken_a) = render_spec(JID_A);
        let confirmed_identity = json!({
            "name": "Ada",
            "suggested_name": "Ada",
            "confirmed": true,
            "has_valid_name": true
        });
        let transport = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "unavailable", "proposal_id": null, "render": null },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_get(
                "/init/mark",
                200,
                json!({
                    "mark": spec_a,
                    "locked": false,
                    "availability": "candidate",
                    "proposal_id": JID_A
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_A}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_thinking", "choice": "spp"}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "spp", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize", "timezone": "America/Denver"}),
                200,
                json!({
                    "done": true,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "spp", "saved": true }
                }),
            ),
        ]);
        let (outcome, _) = run_args(
            &[
                "--accept-mark",
                "--thinking",
                "confidential",
                "--timezone",
                "America/Denver",
            ],
            &transport,
            "",
            false,
        );
        let Outcome::LocalSuccess { stdout, stderr } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(stderr.is_empty());
        assert!(stdout.contains(&spoken_a), "{stdout}");
        assert!(stdout.contains("confidential processing"), "{stdout}");
        assert!(!stdout.contains("spp"), "{stdout}");
        transport.assert_done();
        assert_eq!(normalize_thinking_choice("spp"), Some("spp"));
        assert_eq!(normalize_thinking_choice("confidential"), Some("spp"));
    }

    #[test]
    fn interactive_init_regenerates_locks_chooses_thinking_and_finalizes() {
        let (spec_a, spoken_a) = render_spec(JID_A);
        let (spec_b, spoken_b) = render_spec(JID_B);
        let confirmed_identity = json!({
            "name": "Ada",
            "suggested_name": "Ada",
            "confirmed": true,
            "has_valid_name": true
        });
        let transport = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "regenerate_mark"}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "proposed", "proposal_id": JID_B, "render": spec_b },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_B}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_B, "render": spec_b },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_thinking", "choice": "later"}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_B, "render": spec_b },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize"}),
                200,
                json!({
                    "done": true,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_B, "render": spec_b },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, streamed) = run_args(&[], &transport, "r\nl\nlater\n\n", true);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(streamed.contains(&spoken_a), "{streamed}");
        assert!(streamed.contains(&spoken_b), "{streamed}");
        assert!(stdout.contains(&spoken_b), "{stdout}");
        transport.assert_done();
    }

    #[test]
    fn partial_failure_after_commit_mark_reports_locked_spoken_mark_and_download_warning() {
        let (spec_a, spoken_a) = render_spec(JID_A);
        let confirmed_identity = json!({
            "name": "Ada",
            "suggested_name": "Ada",
            "confirmed": true,
            "has_valid_name": true
        });
        let transport = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_A}),
                200,
                json!({
                    "done": false,
                    "identity": confirmed_identity,
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_thinking", "choice": "local"}),
                503,
                json!({
                    "error": "download failed",
                    "reason_code": "start_failed",
                    "detail": "disk full"
                }),
            ),
        ]);
        let (outcome, _) = run_args(
            &["--accept-mark", "--thinking", "local"],
            &transport,
            "",
            false,
        );
        let Outcome::LocalFailure { stderr, exit, .. } = outcome else {
            panic!("expected failure, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        assert!(stderr.contains("disk full"), "{stderr}");
        assert!(stderr.contains(&spoken_a), "{stderr}");
        transport.assert_done();
    }

    #[test]
    fn locked_mark_with_wrong_proposal_id_and_mutually_exclusive_flags_fail() {
        let empty = ScriptedHttpTransport::new(vec![]);
        let (conflict, _) = run_args(
            &[
                "--accept-mark",
                "--proposal-id",
                JID_A,
                "--thinking",
                "later",
            ],
            &empty,
            "",
            false,
        );
        assert!(matches!(conflict, Outcome::LocalFailure { exit: 2, .. }));

        let (spec_a, _) = render_spec(JID_A);
        let transport = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": "later", "saved": true }
            }),
        )]);
        let (mismatch, _) = run_args(&["--proposal-id", JID_B], &transport, "", false);
        let Outcome::LocalFailure { stderr, exit, .. } = mismatch else {
            panic!("expected mismatch failure, got {mismatch:?}");
        };
        assert_eq!(exit, 1);
        assert!(stderr.contains(JID_A), "{stderr}");
        transport.assert_done();
    }

    #[test]
    fn lock_409_conflict_recovery_paused_unreachable_and_noninteractive_fail_cleanly() {
        let (spec_a, _) = render_spec(JID_A);
        let conflict = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_B}),
                409,
                json!({"error": "conflict", "reason_code": "proposal_conflict"}),
            ),
        ]);
        let (res, _) = run_args(&["lock", JID_B], &conflict, "", false);
        assert!(matches!(res, Outcome::LocalFailure { exit: 1, .. }));
        conflict.assert_done();

        let paused = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({"done": false, "recovery": "pending"}),
        )]);
        let (res, _) = run_args(&["finalize"], &paused, "", false);
        assert!(matches!(res, Outcome::LocalFailure { exit: 1, .. }));
        paused.assert_done();

        let non_tty = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "unavailable", "proposal_id": null, "render": null },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (res, _) = run_args(&[], &non_tty, "", false);
        assert!(matches!(res, Outcome::LocalFailure { exit: 2, .. }));
        non_tty.assert_done();

        let missing_thinking = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (res, _) = run_args(&["--accept-mark"], &missing_thinking, "", false);
        assert!(matches!(res, Outcome::LocalFailure { exit: 2, .. }));
        missing_thinking.assert_done();

        let down = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/init/api/state".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Err(ClientError::unreachable("connection refused".to_owned())),
        }]);
        let (res, _) = run_args(&["status"], &down, "", false);
        assert!(matches!(res, Outcome::LocalFailure { exit: 1, .. }));
        down.assert_done();
    }

    #[test]
    fn json_finalize_sends_non_english_setup_language_while_keeping_english_headers() {
        let transport = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "mark": { "state": "locked", "proposal_id": null, "render": null },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({ "action": "finalize", "language": "th" }),
                200,
                json!({
                    "done": true,
                    "mark": { "state": "locked", "proposal_id": null, "render": null },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let owned = vec!["finalize".to_owned(), "--json".to_owned()];
        let cmd = parse_command(&owned, ENGLISH).unwrap();
        let mut reader = Cursor::new(&b""[..]);
        let mut streamed = Vec::new();
        let outcome = execute_command(
            &cmd,
            ENGLISH,
            "th",
            &transport,
            &mut reader,
            &mut streamed,
            false,
        );
        assert!(matches!(outcome, Outcome::LocalSuccess { .. }));
        transport.assert_done();
    }

    #[test]
    fn interactive_init_prompts_for_name_before_mark_accepts_default_rejects_invalid_and_cancels_on_eof()
     {
        let (spec_a, _) = render_spec(JID_A);

        // Suggested OS name: Enter keeps default and saves name before committing mark.
        let keep_default = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Ada",
                        "suggested_name": "Ada",
                        "confirmed": false,
                        "has_valid_name": true
                    },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_name", "name": "Ada"}),
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Ada",
                        "suggested_name": "Ada",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_A}),
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Ada",
                        "suggested_name": "Ada",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_thinking", "choice": "later"}),
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Ada",
                        "suggested_name": "Ada",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize"}),
                200,
                json!({
                    "done": true,
                    "identity": {
                        "name": "Ada",
                        "suggested_name": "Ada",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, streamed) = run_args(&[], &keep_default, "\nl\nlater\n\n", true);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(streamed.contains("Ada"), "{streamed}");
        assert!(stdout.contains("Ada"), "{stdout}");
        keep_default.assert_done();

        // Empty identity: rejects empty, placeholder, and path inputs before saving valid name.
        let required_loop = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "",
                        "suggested_name": null,
                        "confirmed": false,
                        "has_valid_name": false
                    },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_name", "name": "Grace"}),
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Grace",
                        "suggested_name": "Grace",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_A}),
                200,
                json!({
                    "done": false,
                    "identity": {
                        "name": "Grace",
                        "suggested_name": "Grace",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize"}),
                200,
                json!({
                    "done": true,
                    "identity": {
                        "name": "Grace",
                        "suggested_name": "Grace",
                        "confirmed": true,
                        "has_valid_name": true
                    },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, _) = run_args(&[], &required_loop, "\nOwner\na/b\nGrace\nl\n\n", true);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        assert!(stdout.contains("Grace"), "{stdout}");
        required_loop.assert_done();

        // EOF at name prompt cancels before locking mark (zero POSTs).
        let eof_cancel = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "identity": {
                    "name": "",
                    "suggested_name": null,
                    "confirmed": false,
                    "has_valid_name": false
                },
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&[], &eof_cancel, "", true);
        assert!(matches!(outcome, Outcome::LocalFailure { exit: 1, .. }));
        eof_cancel.assert_done();
    }

    #[test]
    fn noninteractive_premutation_checks_and_name_validation_prevent_partial_writes() {
        let (spec_a, _) = render_spec(JID_A);

        // Invalid --name fails pre-HTTP with EXIT_USAGE.
        let no_http = ScriptedHttpTransport::new(vec![]);
        for bad in ["a/b", "Owner", "", "Ada\nLovelace"] {
            let (outcome, _) = run_args(
                &["--name", bad, "--accept-mark", "--thinking", "later"],
                &no_http,
                "",
                false,
            );
            assert!(
                matches!(outcome, Outcome::LocalFailure { exit: 2, .. }),
                "bad={bad:?} outcome={outcome:?}"
            );
        }
        no_http.assert_done();

        // --name Ada --json without mark/thinking flags exits EXIT_USAGE with zero POSTs.
        let missing_mark = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "identity": { "name": "", "suggested_name": null, "confirmed": false, "has_valid_name": false },
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&["--name", "Ada", "--json"], &missing_mark, "", false);
        assert!(matches!(outcome, Outcome::LocalFailure { exit: 2, .. }));
        missing_mark.assert_done();

        // --accept-mark --json with OS guess but missing --thinking exits EXIT_USAGE with zero POSTs.
        let missing_thinking = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": false, "has_valid_name": true },
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&["--accept-mark", "--json"], &missing_thinking, "", false);
        assert!(matches!(outcome, Outcome::LocalFailure { exit: 2, .. }));
        missing_thinking.assert_done();

        // --accept-mark --thinking later with empty identity exits EXIT_USAGE with zero POSTs.
        let missing_name = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "identity": { "name": "", "suggested_name": null, "confirmed": false, "has_valid_name": false },
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(
            &["--accept-mark", "--thinking", "later"],
            &missing_name,
            "",
            false,
        );
        assert!(matches!(outcome, Outcome::LocalFailure { exit: 2, .. }));
        missing_name.assert_done();

        // With valid OS-guessed name, non-interactive flow confirms it via save_name before commit_mark.
        let confirm_os_guess = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": false, "has_valid_name": true },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_name", "name": "Ada"}),
                200,
                json!({
                    "done": false,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "commit_mark", "proposal_id": JID_A}),
                200,
                json!({
                    "done": false,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_thinking", "choice": "later"}),
                200,
                json!({
                    "done": false,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize"}),
                200,
                json!({
                    "done": true,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, _) = run_args(
            &["--accept-mark", "--thinking", "later", "--json"],
            &confirm_os_guess,
            "",
            false,
        );
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["done"], true);
        assert_eq!(parsed["name"], "Ada");
        assert_eq!(parsed["name_confirmed"], true);
        confirm_os_guess.assert_done();
    }

    #[test]
    fn init_name_subcommand_finalize_with_name_status_json_and_server_errors() {
        let (spec_a, _) = render_spec(JID_A);

        // Missing/invalid `init name` and `init finalize --name` fail pre-HTTP with EXIT_USAGE.
        let no_http = ScriptedHttpTransport::new(vec![]);
        for argv in [
            vec!["name"],
            vec!["name", ""],
            vec!["name", "Owner"],
            vec!["name", "a/b"],
            vec!["finalize", "--name", "a/b"],
            vec!["finalize", "--name=Speaker 1"],
        ] {
            let (outcome, _) = run_args(&argv, &no_http, "", false);
            assert!(
                matches!(outcome, Outcome::LocalFailure { exit: 2, .. }),
                "argv={argv:?} outcome={outcome:?}"
            );
        }
        no_http.assert_done();

        // `init name Ada --json` posts save_name and returns JSON.
        let save_name_transport = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": { "name": "", "suggested_name": null, "confirmed": false, "has_valid_name": false },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_name", "name": "Ada"}),
                200,
                json!({
                    "done": false,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": null, "saved": false }
                }),
            ),
        ]);
        let (outcome, _) = run_args(&["name", "Ada", "--json"], &save_name_transport, "", false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["name"], "Ada");
        assert_eq!(parsed["name_confirmed"], true);
        save_name_transport.assert_done();

        // `init finalize --name Ada` sends name on finalize payload.
        let finalize_with_name = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": { "name": "", "suggested_name": null, "confirmed": false, "has_valid_name": false },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize", "name": "Ada"}),
                200,
                json!({
                    "done": true,
                    "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": true, "has_valid_name": true },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, _) = run_args(
            &["finalize", "--name", "Ada", "--json"],
            &finalize_with_name,
            "",
            false,
        );
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["done"], true);
        assert_eq!(parsed["name"], "Ada");
        assert_eq!(parsed["name_confirmed"], true);
        finalize_with_name.assert_done();

        // Server `owner_name_required` maps to EXIT_USAGE.
        let server_reject = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity": { "name": "", "suggested_name": null, "confirmed": false, "has_valid_name": false },
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize"}),
                400,
                json!({
                    "error": "bad request",
                    "reason_code": "owner_name_required",
                    "detail": "enter the name you want your journal to use."
                }),
            ),
        ]);
        let (outcome, _) = run_args(&["finalize"], &server_reject, "", false);
        assert!(matches!(outcome, Outcome::LocalFailure { exit: 2, .. }));
        server_reject.assert_done();

        // Older daemon omitting `identity` falls back to top-level `identity_name` and carries name onto finalize if save_name is unknown.
        let legacy_daemon = ScriptedHttpTransport::new(vec![
            http_get(
                "/init/api/state",
                200,
                json!({
                    "done": false,
                    "identity_name": "Ada",
                    "identity_preferred": "jdoe",
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "save_name", "name": "Ada"}),
                400,
                json!({
                    "error": "bad request",
                    "reason_code": "invalid_operation_for_state",
                    "detail": "unknown action"
                }),
            ),
            http_post(
                "/init/api/action",
                json!({"action": "finalize", "name": "Ada"}),
                200,
                json!({
                    "done": true,
                    "identity_name": "Ada",
                    "mark": { "state": "locked", "proposal_id": JID_A, "render": spec_a },
                    "thinking": { "choice": "later", "saved": true }
                }),
            ),
        ]);
        let (outcome, _) = run_args(&["--json"], &legacy_daemon, "", false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected legacy fallback success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["done"], true);
        assert_eq!(parsed["name"], "Ada");
        legacy_daemon.assert_done();

        // Status JSON and text report suggested vs confirmed identity while preserving existing keys.
        let status_suggested = ScriptedHttpTransport::new(vec![http_get(
            "/init/api/state",
            200,
            json!({
                "done": false,
                "identity": { "name": "Ada", "suggested_name": "Ada", "confirmed": false, "has_valid_name": true },
                "mark": { "state": "proposed", "proposal_id": JID_A, "render": spec_a },
                "thinking": { "choice": null, "saved": false }
            }),
        )]);
        let (outcome, _) = run_args(&["status", "--json"], &status_suggested, "", false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected success, got {outcome:?}");
        };
        let parsed: Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(parsed["done"], false);
        assert_eq!(parsed["mark_state"], "proposed");
        assert_eq!(parsed["proposal_id"], JID_A);
        assert!(parsed["thinking"].is_null());
        assert_eq!(parsed["name"], "Ada");
        assert_eq!(parsed["name_confirmed"], false);
        status_suggested.assert_done();
    }
}
