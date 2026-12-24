// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Host-local setup recovery commands (`solstone journal recovery status|retry|stop`)
//! over the local account-bound transport (`UreqHttpTransport::for_environment`).

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::PathBuf;

use serde_json::{Map, Value, json};
use solstone_core_cli_copy::{display_for, render_for};
use solstone_core_sol_client::convey_port::{EXIT_CONFIG, resolve_convey_port};
use solstone_core_sol_client::decode::decode_response;
use solstone_core_sol_client::error::{ClientError, service_down_for};
use solstone_core_sol_client::seam::HttpTransport;
use solstone_core_sol_client::secret_input::{
    ByoCredentialsPayload, SecretInputError, SecretSource, is_disallowed_argv_secret_flag,
    read_secret_with, redact_secrets,
};
use solstone_core_sol_client::transport::{ApiRequest, HttpMethod, TimeoutPolicy, locale_headers};
use solstone_core_window_catalog as window;

use crate::Outcome;

const EXIT_FAILED: u8 = 1;
const EXIT_USAGE: u8 = 64;

pub(crate) fn help_command(args: &[OsString]) -> Outcome {
    let locale = crate::terminal_language();
    let help = format!(
        "{}\n",
        render_for(locale, "journal.cli.journal.recovery.help", &[])
    );
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        Outcome::LocalSuccess {
            stdout: help,
            stderr: String::new(),
        }
    } else {
        Outcome::LocalFailure {
            stdout: String::new(),
            stderr: help,
            exit: EXIT_USAGE,
        }
    }
}

pub(crate) fn status(args: &[OsString]) -> Outcome {
    let locale = crate::process_language(args);
    let Some(args) = os_args_to_strings(args) else {
        return err_outcome(
            render_for(locale, "journal.cli.journal.recovery.error.utf8", &[]),
            EXIT_USAGE,
        );
    };
    if is_help(&args) {
        return ok_outcome(render_for(locale, "journal.cli.journal.recovery.help", &[]));
    }
    let json_out = match parse_json_only(&args, locale) {
        Ok(value) => value,
        Err(outcome) => return outcome,
    };
    let port = match resolve_convey_port(locale) {
        Ok(port) => port,
        Err(message) => return err_outcome(message, EXIT_CONFIG),
    };
    let transport = port.transport();
    run_status(locale, &transport, json_out)
}

pub(crate) fn retry(args: &[OsString]) -> Outcome {
    let locale = crate::process_language(args);
    let Some(args) = os_args_to_strings(args) else {
        return err_outcome(
            render_for(locale, "journal.cli.journal.recovery.error.utf8", &[]),
            EXIT_USAGE,
        );
    };
    if is_help(&args) {
        return ok_outcome(render_for(locale, "journal.cli.journal.recovery.help", &[]));
    }
    let options = match parse_retry_options(&args, locale) {
        Ok(options) => options,
        Err(outcome) => return outcome,
    };
    let port = match resolve_convey_port(locale) {
        Ok(port) => port,
        Err(message) => return err_outcome(message, EXIT_CONFIG),
    };
    let transport = port.transport();
    let mut stdin = io::stdin();
    run_retry_with(locale, &transport, &options, &mut stdin, |prompt| {
        solstone_core_sol_client::secret_input::read_secret(&SecretSource::Prompt, prompt)
            .map(|secret| secret.expose().to_owned())
    })
}

pub(crate) fn stop(args: &[OsString]) -> Outcome {
    let locale = crate::process_language(args);
    let Some(args) = os_args_to_strings(args) else {
        return err_outcome(
            render_for(locale, "journal.cli.journal.recovery.error.utf8", &[]),
            EXIT_USAGE,
        );
    };
    if is_help(&args) {
        return ok_outcome(render_for(locale, "journal.cli.journal.recovery.help", &[]));
    }
    let json_out = match parse_json_only(&args, locale) {
        Ok(value) => value,
        Err(outcome) => return outcome,
    };
    let port = match resolve_convey_port(locale) {
        Ok(port) => port,
        Err(message) => return err_outcome(message, EXIT_CONFIG),
    };
    let transport = port.transport();
    run_stop(locale, &transport, json_out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RetryOptions {
    key_source: SecretSource,
    snapshot_id: Option<String>,
    subtree: Option<String>,
    byo_credentials_file: Option<PathBuf>,
    broker_endpoint: Option<String>,
    json: bool,
}

fn is_help(args: &[String]) -> bool {
    matches!(args, [flag] if flag == "--help" || flag == "-h")
}

fn os_args_to_strings(args: &[OsString]) -> Option<Vec<String>> {
    args.iter()
        .map(|arg| arg.to_str().map(str::to_owned))
        .collect()
}

fn parse_json_only(args: &[String], locale: &str) -> Result<bool, Outcome> {
    let mut json = false;
    for arg in args {
        if arg == "--json" {
            json = true;
        } else {
            return Err(unknown_arg(locale, arg));
        }
    }
    Ok(json)
}

fn parse_retry_options(args: &[String], locale: &str) -> Result<RetryOptions, Outcome> {
    let mut key_file: Option<PathBuf> = None;
    let mut key_stdin = false;
    let mut snapshot_id: Option<String> = None;
    let mut subtree: Option<String> = None;
    let mut byo_credentials_file: Option<PathBuf> = None;
    let mut broker_endpoint: Option<String> = None;
    let mut json = false;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if is_disallowed_argv_secret_flag(arg) {
            return Err(err_outcome(
                render_for(locale, "journal.cli.journal.recovery.usage.key.argv", &[]),
                EXIT_USAGE,
            ));
        }
        match arg.as_str() {
            "--json" => json = true,
            "--recovery-key-stdin" => key_stdin = true,
            "--recovery-key-file" => {
                let value = next_non_empty(&mut iter, locale, "--recovery-key-file")?;
                key_file = Some(PathBuf::from(value));
            }
            other if other.starts_with("--recovery-key-file=") => {
                let value = split_non_empty(other, "--recovery-key-file=", locale)?;
                key_file = Some(PathBuf::from(value));
            }
            "--snapshot" => {
                snapshot_id = Some(next_non_empty(&mut iter, locale, "--snapshot")?);
            }
            other if other.starts_with("--snapshot=") => {
                snapshot_id = Some(split_non_empty(other, "--snapshot=", locale)?);
            }
            "--subtree" => {
                subtree = Some(next_non_empty(&mut iter, locale, "--subtree")?);
            }
            other if other.starts_with("--subtree=") => {
                subtree = Some(split_non_empty(other, "--subtree=", locale)?);
            }
            "--byo-credentials-file" => {
                let value = next_non_empty(&mut iter, locale, "--byo-credentials-file")?;
                byo_credentials_file = Some(PathBuf::from(value));
            }
            other if other.starts_with("--byo-credentials-file=") => {
                let value = split_non_empty(other, "--byo-credentials-file=", locale)?;
                byo_credentials_file = Some(PathBuf::from(value));
            }
            "--broker-endpoint" => {
                broker_endpoint = Some(next_non_empty(&mut iter, locale, "--broker-endpoint")?);
            }
            other if other.starts_with("--broker-endpoint=") => {
                broker_endpoint = Some(split_non_empty(other, "--broker-endpoint=", locale)?);
            }
            _ => return Err(unknown_arg(locale, arg)),
        }
    }

    if key_stdin && key_file.is_some() {
        return Err(err_outcome(
            render_for(
                locale,
                "journal.cli.journal.recovery.usage.key.conflict",
                &[],
            ),
            EXIT_USAGE,
        ));
    }
    let key_source = if let Some(path) = key_file {
        SecretSource::File(path)
    } else if key_stdin {
        SecretSource::Stdin
    } else {
        SecretSource::Prompt
    };
    Ok(RetryOptions {
        key_source,
        snapshot_id,
        subtree,
        byo_credentials_file,
        broker_endpoint,
        json,
    })
}

fn next_non_empty(
    iter: &mut std::slice::Iter<'_, String>,
    locale: &str,
    flag: &str,
) -> Result<String, Outcome> {
    let Some(value) = iter.next().filter(|value| !value.trim().is_empty()) else {
        return Err(err_outcome(
            display_for(
                locale,
                "journal.cli.journal.recovery.usage.missing.value",
                [("flag", &flag)],
            ),
            EXIT_USAGE,
        ));
    };
    Ok(value.clone())
}

fn split_non_empty(arg: &str, prefix: &str, locale: &str) -> Result<String, Outcome> {
    let value = &arg[prefix.len()..];
    let flag = prefix.trim_end_matches('=');
    if value.trim().is_empty() {
        return Err(err_outcome(
            display_for(
                locale,
                "journal.cli.journal.recovery.usage.missing.value",
                [("flag", &flag)],
            ),
            EXIT_USAGE,
        ));
    }
    Ok(value.to_owned())
}

fn unknown_arg(locale: &str, arg: &str) -> Outcome {
    err_outcome(
        display_for(
            locale,
            "journal.cli.journal.recovery.usage.unknown",
            [("arg", &arg)],
        ),
        EXIT_USAGE,
    )
}

fn is_not_found(error: &ClientError) -> bool {
    matches!(
        error,
        ClientError::ReasonRejected { status: 404, .. }
            | ClientError::UnreadableServerError { status: Some(404) }
    )
}

fn run_status(locale: &str, transport: &dyn HttpTransport, json_out: bool) -> Outcome {
    let response = transport.request(ApiRequest {
        method: HttpMethod::Get,
        path: "/init/api/recovery".to_owned(),
        params: vec![],
        json: None,
        headers: locale_headers(locale),
        policy: TimeoutPolicy::Api,
    });
    let body = match response.and_then(|resp| decode_response(&resp)) {
        Ok(body) => body,
        Err(ref error) if is_not_found(error) => {
            if json_out {
                return ok_outcome(json!({"paused": false}).to_string());
            }
            return ok_outcome(render_for(
                locale,
                "journal.cli.journal.recovery.not.paused",
                &[],
            ));
        }
        Err(error) => return client_error_outcome(locale, error, &[]),
    };

    if json_out {
        let mut map = match body {
            Value::Object(map) => map,
            other => {
                let mut m = Map::new();
                m.insert("body".to_owned(), other);
                m
            }
        };
        map.insert("paused".to_owned(), Value::Bool(true));
        return ok_outcome(Value::Object(map).to_string());
    }

    let state = body
        .get("recovery")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    if state == "unavailable" {
        let mut lines = vec![window::text(locale, "journal.setup.recovery.unavailable")];
        lines.extend(said_and_help(locale, &body));
        return ok_outcome(lines.join("\n"));
    }
    let mut lines = vec![display_for(
        locale,
        "journal.cli.journal.recovery.status.state",
        [("state", &state)],
    )];
    let active_key = match body.get("in_progress").and_then(Value::as_bool) {
        Some(true) => "journal.cli.journal.recovery.status.active.yes",
        Some(false) => "journal.cli.journal.recovery.status.active.no",
        None => "journal.cli.journal.recovery.status.active.unknown",
    };
    lines.push(render_for(locale, active_key, &[]));
    if let Some(snapshot) = body
        .get("snapshot_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        lines.push(display_for(
            locale,
            "journal.cli.journal.recovery.status.snapshot",
            [("snapshot", &snapshot)],
        ));
    }
    if let Some(subtree) = body
        .get("subtree")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        lines.push(display_for(
            locale,
            "journal.cli.journal.recovery.status.subtree",
            [("subtree", &subtree)],
        ));
    }
    if let Some(source) = body.get("source").and_then(Value::as_object) {
        match source.get("kind").and_then(Value::as_str) {
            Some("hosted") => lines.push(render_for(
                locale,
                "journal.cli.journal.recovery.status.source.hosted",
                &[],
            )),
            Some("byo") => {
                let backend = source
                    .get("backend")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown");
                let repository = source
                    .get("repository")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown");
                lines.push(display_for(
                    locale,
                    "journal.cli.journal.recovery.status.source.byo",
                    [("backend", &backend), ("repository", &repository)],
                ));
            }
            _ => {}
        }
    }
    if let Some(detail) = body
        .get("detail")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        lines.push(detail.to_owned());
    }
    ok_outcome(lines.join("\n"))
}

fn run_retry_with<R: Read, F>(
    locale: &str,
    transport: &dyn HttpTransport,
    options: &RetryOptions,
    stdin: &mut R,
    prompt_fn: F,
) -> Outcome
where
    F: FnMut(&str) -> Result<String, SecretInputError>,
{
    let byo_creds = match &options.byo_credentials_file {
        Some(path) => match ByoCredentialsPayload::from_file(path) {
            Ok(creds) => Some(creds),
            Err(err) => return creds_error_outcome(locale, err),
        },
        None => None,
    };

    let prompt_label = format!(
        "{} ",
        render_for(locale, "journal.cli.journal.recovery.retry.prompt", &[])
    );
    let recovery_key = match read_secret_with(&options.key_source, stdin, &prompt_label, prompt_fn)
    {
        Ok(key) => key,
        Err(err) => return key_error_outcome(locale, err),
    };

    let mut payload = Map::new();
    payload.insert(
        "recovery_key".to_owned(),
        Value::String(recovery_key.expose().to_owned()),
    );
    if let Some(snapshot_id) = &options.snapshot_id {
        payload.insert("snapshot_id".to_owned(), Value::String(snapshot_id.clone()));
    }
    if let Some(subtree) = &options.subtree {
        payload.insert("subtree".to_owned(), Value::String(subtree.clone()));
    }
    if let Some(broker_endpoint) = &options.broker_endpoint {
        payload.insert(
            "broker_endpoint".to_owned(),
            Value::String(broker_endpoint.clone()),
        );
    }
    if let Some(creds) = &byo_creds {
        creds.apply_to_payload(&mut payload);
    }

    let mut secrets: Vec<&str> = vec![recovery_key.expose()];
    if let Some(creds) = &byo_creds {
        secrets.push(creds.secret_key.expose());
    }

    // `POST /init/api/recovery/retry` executes the restore synchronously in `spawn_blocking`.
    let response = transport.request(ApiRequest {
        method: HttpMethod::Post,
        path: "/init/api/recovery/retry".to_owned(),
        params: vec![],
        json: Some(Value::Object(payload)),
        headers: locale_headers(locale),
        policy: TimeoutPolicy::SseOpen,
    });
    let body = match response.and_then(|resp| decode_response(&resp)) {
        Ok(body) => body,
        Err(ref error) if is_not_found(error) => {
            return err_outcome(
                render_for(locale, "journal.cli.journal.recovery.not.paused", &[]),
                EXIT_FAILED,
            );
        }
        Err(error) if error.reason_code() == Some("restore_storage_needed") => {
            return err_outcome(
                render_for(
                    locale,
                    "journal.cli.journal.recovery.retry.storage.needed",
                    &[],
                ),
                EXIT_FAILED,
            );
        }
        Err(error) => return client_error_outcome(locale, error, &secrets),
    };

    if options.json {
        return ok_outcome(redact_secrets(&body.to_string(), &secrets));
    }
    ok_outcome(render_for(
        locale,
        "journal.cli.journal.recovery.retry.accepted",
        &[],
    ))
}

fn run_stop(locale: &str, transport: &dyn HttpTransport, json_out: bool) -> Outcome {
    // Server drain window is 30 s, which exceeds `TimeoutPolicy::Api`'s 20 s read timeout.
    let response = transport.request(ApiRequest {
        method: HttpMethod::Post,
        path: "/init/api/recovery/stop".to_owned(),
        params: vec![],
        json: None,
        headers: locale_headers(locale),
        policy: TimeoutPolicy::Upload,
    });
    let body = match response.and_then(|resp| decode_response(&resp)) {
        Ok(body) => body,
        Err(ref error) if is_not_found(error) => {
            return err_outcome(
                render_for(locale, "journal.cli.journal.recovery.not.paused", &[]),
                EXIT_FAILED,
            );
        }
        Err(error) => return client_error_outcome(locale, error, &[]),
    };

    if json_out {
        return ok_outcome(body.to_string());
    }
    ok_outcome(render_for(
        locale,
        "journal.cli.journal.recovery.stop.done",
        &[],
    ))
}

fn key_error_outcome(locale: &str, err: SecretInputError) -> Outcome {
    let msg = match err {
        SecretInputError::Empty => {
            render_for(locale, "journal.cli.journal.recovery.error.key.empty", &[])
        }
        SecretInputError::TooLarge => {
            render_for(locale, "journal.cli.journal.recovery.error.key.large", &[])
        }
        SecretInputError::NotInteractive => {
            render_for(locale, "journal.cli.journal.recovery.error.key.tty", &[])
        }
        SecretInputError::Cancelled => render_for(
            locale,
            "journal.cli.journal.recovery.error.key.cancelled",
            &[],
        ),
        SecretInputError::ReadFailed(reason) => display_for(
            locale,
            "journal.cli.journal.recovery.error.key.read",
            [("reason", &reason)],
        ),
        SecretInputError::InvalidCredentialsJson | SecretInputError::InvalidCredentialsField(_) => {
            render_for(locale, "journal.cli.journal.recovery.error.key.empty", &[])
        }
    };
    err_outcome(msg, EXIT_FAILED)
}

fn creds_error_outcome(locale: &str, err: SecretInputError) -> Outcome {
    let msg = match err {
        SecretInputError::InvalidCredentialsJson => {
            render_for(locale, "journal.cli.journal.recovery.error.creds.json", &[])
        }
        SecretInputError::InvalidCredentialsField(field) => display_for(
            locale,
            "journal.cli.journal.recovery.error.creds.field",
            [("field", &field)],
        ),
        SecretInputError::TooLarge => display_for(
            locale,
            "journal.cli.journal.recovery.error.creds.read",
            [("reason", &"file too large")],
        ),
        SecretInputError::ReadFailed(reason) => display_for(
            locale,
            "journal.cli.journal.recovery.error.creds.read",
            [("reason", &reason)],
        ),
        _ => render_for(locale, "journal.cli.journal.recovery.error.creds.json", &[]),
    };
    err_outcome(msg, EXIT_FAILED)
}

fn client_error_outcome(locale: &str, error: ClientError, secrets: &[&str]) -> Outcome {
    let raw = match &error {
        ClientError::Unreachable { .. } => service_down_for(locale),
        ClientError::ReasonRejected {
            detail, payload, ..
        } => {
            let base = error.message_for(locale);
            let said = match detail.as_deref() {
                // The journal is back, so it isn't a restore that didn't complete.
                Some("configuration_unconfirmed") => window::text(
                    locale,
                    "journal.setup.restore.reason.configuration.unconfirmed",
                ),
                _ => match detail.as_deref().filter(|s| !s.trim().is_empty()) {
                    Some(detail) if detail != base => format!("{base}: {detail}"),
                    _ => base,
                },
            };
            // The rest is for a restore that stopped, not a request that was refused.
            if error.reason_code() == Some("restore_failed") {
                let mut lines = vec![said];
                lines.extend(said_and_help(locale, payload));
                lines.join("\n")
            } else {
                said
            }
        }
        _ => {
            let text = error.message_for(locale);
            display_for(
                locale,
                "journal.cli.journal.recovery.error.request",
                [("message", &text)],
            )
        }
    };
    err_outcome(redact_secrets(&raw, secrets), EXIT_FAILED)
}

/// What the backup tool or the journal said, the step it gives, and where to
/// get help.
fn said_and_help(locale: &str, answer: &Value) -> Vec<String> {
    ["error_text", "guidance"]
        .iter()
        .filter_map(|field| answer.get(field).and_then(Value::as_str))
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .chain([render_for(locale, "journal.cli.backup.step.support", &[])])
        .collect()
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
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;
    use solstone_core_cli_copy::ENGLISH;
    use solstone_core_sol_client::seam::{ExpectedHttpCall, ScriptedHttpTransport};
    use solstone_core_sol_client::transport::HttpResponse;

    use super::*;

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    struct TempFile {
        path: PathBuf,
    }

    impl TempFile {
        fn write(contents: &str) -> Self {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "solstone-recovery-test-{}-{id}.tmp",
                std::process::id()
            ));
            std::fs::write(&path, contents).expect("write temp file");
            Self { path }
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    fn resp(status: u16, body: Value, policy: TimeoutPolicy) -> HttpResponse {
        HttpResponse {
            status,
            headers: vec![],
            body: body.to_string().into_bytes(),
            policy,
        }
    }

    #[test]
    fn status_handles_404_not_paused_with_exit_0_and_pending_with_fields() {
        let not_paused = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/init/api/recovery".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(resp(
                404,
                json!({"error": "not found", "reason_code": "not_found"}),
                TimeoutPolicy::Api,
            )),
        }]);
        let outcome = run_status(ENGLISH, &not_paused, true);
        let Outcome::LocalSuccess { stdout, stderr } = outcome else {
            panic!("expected exit 0, got {outcome:?}");
        };
        assert!(stderr.is_empty());
        assert_eq!(
            serde_json::from_str::<Value>(&stdout).expect("json")["paused"],
            false
        );
        not_paused.assert_done();

        let pending = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/init/api/recovery".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(resp(
                200,
                json!({
                    "recovery": "pending",
                    "detail": "recovery paused",
                    "in_progress": false,
                    "snapshot_id": "snap-123",
                    "subtree": "/journal",
                    "source": { "kind": "hosted" }
                }),
                TimeoutPolicy::Api,
            )),
        }]);
        let outcome = run_status(ENGLISH, &pending, false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected exit 0, got {outcome:?}");
        };
        assert!(stdout.contains("snap-123"), "{stdout}");
        assert!(stdout.contains("/journal"), "{stdout}");
        pending.assert_done();
    }

    const HELP: &str = "get help: https://support.solstone.app/\n";

    #[test]
    fn a_record_that_cannot_be_used_says_why_and_where_to_get_help() {
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/init/api/recovery".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(resp(
                200,
                json!({
                    "recovery": "unavailable",
                    "error_text": "synthetic: malformed",
                    "detail": "synthetic detail",
                    "in_progress": false
                }),
                TimeoutPolicy::Api,
            )),
        }]);
        let outcome = run_status(ENGLISH, &transport, false);
        let Outcome::LocalSuccess { stdout, .. } = outcome else {
            panic!("expected exit 0, got {outcome:?}");
        };
        let sentence = window::text(ENGLISH, "journal.setup.recovery.unavailable");
        assert_eq!(stdout, format!("{sentence}\nsynthetic: malformed\n{HELP}"));
        transport.assert_done();
    }

    #[test]
    fn a_retry_that_stops_says_what_the_backup_tool_said_and_where_to_get_help() {
        let unconfirmed = window::text(
            ENGLISH,
            "journal.setup.restore.reason.configuration.unconfirmed",
        );
        for (detail, first) in [
            ("snapshot_list_failed", "synthetic: snapshot_list_failed"),
            ("configuration_unconfirmed", unconfirmed.as_str()),
        ] {
            let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/init/api/recovery/retry".to_owned(),
                    params: vec![],
                    json: Some(json!({"recovery_key": "made-up"})),
                    headers: vec![],
                    policy: TimeoutPolicy::SseOpen,
                },
                result: Ok(resp(
                    409,
                    json!({
                        "error": "synthetic",
                        "reason_code": "restore_failed",
                        "detail": detail,
                        "error_text": "synthetic refusal of made-up",
                        "guidance": "synthetic step"
                    }),
                    TimeoutPolicy::SseOpen,
                )),
            }]);
            let options = RetryOptions {
                key_source: SecretSource::Stdin,
                snapshot_id: None,
                subtree: None,
                byo_credentials_file: None,
                broker_endpoint: None,
                json: false,
            };
            let mut stdin = Cursor::new(b"made-up\n".to_vec());
            let outcome = run_retry_with(ENGLISH, &transport, &options, &mut stdin, |_| {
                unreachable!("stdin mode")
            });
            let Outcome::LocalFailure { stderr, .. } = outcome else {
                panic!("expected failure, got {outcome:?}");
            };
            assert_eq!(
                stderr,
                format!("{first}\nsynthetic refusal of <redacted>\nsynthetic step\n{HELP}")
            );
            transport.assert_done();
        }
    }

    #[test]
    fn retry_rejects_argv_key_and_conflicting_sources() {
        for bad in [
            vec!["--recovery-key", "SECRET"],
            vec!["--recovery-key=SECRET"],
            vec!["--recovery-key-stdin", "--recovery-key-file", "/tmp/k"],
        ] {
            let owned: Vec<String> = bad.iter().map(|s| (*s).to_owned()).collect();
            let err = parse_retry_options(&owned, ENGLISH).expect_err("must reject");
            let Outcome::LocalFailure { stderr, exit, .. } = err else {
                panic!("expected failure, got {err:?}");
            };
            assert_eq!(exit, EXIT_USAGE);
            assert!(!stderr.contains("SECRET"), "{stderr}");
        }
    }

    #[test]
    fn a_retry_that_needs_the_storage_again_says_how_to_give_it() {
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/init/api/recovery/retry".to_owned(),
                params: vec![],
                json: Some(json!({"recovery_key": "made-up"})),
                headers: vec![],
                policy: TimeoutPolicy::SseOpen,
            },
            result: Ok(resp(
                409,
                json!({
                    "error": "made for the page",
                    "reason_code": "restore_storage_needed",
                    "detail": ""
                }),
                TimeoutPolicy::SseOpen,
            )),
        }]);
        let options = RetryOptions {
            key_source: SecretSource::Stdin,
            snapshot_id: None,
            subtree: None,
            byo_credentials_file: None,
            broker_endpoint: None,
            json: false,
        };
        let mut stdin = Cursor::new(b"made-up\n".to_vec());
        let outcome = run_retry_with(ENGLISH, &transport, &options, &mut stdin, |_| {
            unreachable!("stdin mode")
        });
        let Outcome::LocalFailure { stderr, exit, .. } = outcome else {
            panic!("expected failure, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        assert!(stderr.contains("--byo-credentials-file"), "{stderr}");
        assert!(!stderr.contains("made for the page"), "{stderr}");
        transport.assert_done();
    }

    #[test]
    fn retry_uses_sse_open_timeout_and_redacts_recovery_key_and_byo_secret_on_error() {
        let key_secret = "RK-TOP-SECRET-9999";
        let s3_secret = "S3-TOP-SECRET-8888";
        let creds_file = TempFile::write(&format!(
            r#"{{
                "kind": "byo",
                "repository": "s3:s3.amazonaws.com/bucket/prefix",
                "backend": "s3",
                "credentials": {{
                    "access_key_id": "AKIA123",
                    "secret_access_key": "{s3_secret}",
                    "region": "us-east-1"
                }}
            }}"#
        ));
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/init/api/recovery/retry".to_owned(),
                params: vec![],
                json: Some(json!({
                    "recovery_key": key_secret,
                    "snapshot_id": "snap-1",
                    "subtree": "/journal",
                    "kind": "byo",
                    "repository": "s3:s3.amazonaws.com/bucket/prefix",
                    "backend": "s3",
                    "credentials": {
                        "access_key_id": "AKIA123",
                        "secret_access_key": s3_secret,
                        "region": "us-east-1"
                    }
                })),
                headers: vec![],
                policy: TimeoutPolicy::SseOpen,
            },
            result: Ok(resp(
                409,
                json!({
                    "error": "restore failed",
                    "reason_code": "restore_failed",
                    "detail": format!("bad key {key_secret} or {s3_secret}")
                }),
                TimeoutPolicy::SseOpen,
            )),
        }]);
        let options = RetryOptions {
            key_source: SecretSource::Stdin,
            snapshot_id: Some("snap-1".to_owned()),
            subtree: Some("/journal".to_owned()),
            byo_credentials_file: Some(creds_file.path.clone()),
            broker_endpoint: None,
            json: false,
        };
        let mut stdin = Cursor::new(format!("{key_secret}\n").into_bytes());
        let outcome = run_retry_with(ENGLISH, &transport, &options, &mut stdin, |_| {
            unreachable!("stdin mode")
        });
        let Outcome::LocalFailure {
            stdout,
            stderr,
            exit,
        } = outcome
        else {
            panic!("expected failure, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        assert!(!stdout.contains(key_secret));
        assert!(!stdout.contains(s3_secret));
        assert!(!stderr.contains(key_secret), "{stderr}");
        assert!(!stderr.contains(s3_secret), "{stderr}");
        assert!(stderr.contains("<redacted>"), "{stderr}");
        transport.assert_done();
    }

    #[test]
    fn retry_rejects_malformed_byo_file_without_leaking_secret() {
        let secret = "LEAK-NEVER-B2-KEY";
        let broken = TempFile::write(&format!(r#"{{"account_key": "{secret}""#));
        let transport = ScriptedHttpTransport::new(vec![]);
        let options = RetryOptions {
            key_source: SecretSource::Stdin,
            snapshot_id: None,
            subtree: None,
            byo_credentials_file: Some(broken.path.clone()),
            broker_endpoint: None,
            json: false,
        };
        let mut stdin = Cursor::new(b"some-key\n".to_vec());
        let outcome = run_retry_with(
            ENGLISH,
            &transport,
            &options,
            &mut stdin,
            |_| unreachable!(),
        );
        let Outcome::LocalFailure { stderr, exit, .. } = outcome else {
            panic!("expected failure, got {outcome:?}");
        };
        assert_eq!(exit, 1);
        assert!(!stderr.contains(secret), "{stderr}");
        transport.assert_done();
    }

    #[test]
    fn retry_and_stop_return_exit_1_on_404_and_stop_uses_upload_timeout() {
        let retry_404 = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/init/api/recovery/retry".to_owned(),
                params: vec![],
                json: Some(json!({"recovery_key": "k-valid"})),
                headers: vec![],
                policy: TimeoutPolicy::SseOpen,
            },
            result: Ok(resp(
                404,
                json!({"error": "not found", "reason_code": "not_found"}),
                TimeoutPolicy::SseOpen,
            )),
        }]);
        let options = RetryOptions {
            key_source: SecretSource::Stdin,
            snapshot_id: None,
            subtree: None,
            byo_credentials_file: None,
            broker_endpoint: None,
            json: false,
        };
        let mut stdin = Cursor::new(b"k-valid\n".to_vec());
        let res = run_retry_with(
            ENGLISH,
            &retry_404,
            &options,
            &mut stdin,
            |_| unreachable!(),
        );
        assert!(matches!(res, Outcome::LocalFailure { exit: 1, .. }));
        retry_404.assert_done();

        let stop_404 = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/init/api/recovery/stop".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Upload,
            },
            result: Ok(resp(
                404,
                json!({"error": "not found", "reason_code": "not_found"}),
                TimeoutPolicy::Upload,
            )),
        }]);
        assert!(matches!(
            run_stop(ENGLISH, &stop_404, false),
            Outcome::LocalFailure { exit: 1, .. }
        ));
        stop_404.assert_done();

        let stop_ok = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/init/api/recovery/stop".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Upload,
            },
            result: Ok(resp(200, json!({"stopped": true}), TimeoutPolicy::Upload)),
        }]);
        assert!(matches!(
            run_stop(ENGLISH, &stop_ok, false),
            Outcome::LocalSuccess { .. }
        ));
        stop_ok.assert_done();
    }

    #[test]
    fn recovery_group_help_and_bare_usage_route_cleanly() {
        let help = help_command(&[OsString::from("--help")]);
        assert!(matches!(help, Outcome::LocalSuccess { .. }));
        let bare = help_command(&[]);
        assert!(matches!(bare, Outcome::LocalFailure { exit: 64, .. }));
    }
}
