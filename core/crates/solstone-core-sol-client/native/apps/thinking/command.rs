// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::time::Duration;

use jiff::ZonedDateTime;
use serde_json::{Value, json};
use solstone_core_cli_copy::{ENGLISH, display_for, render_for};

use crate::args::parse_args;
use crate::args::parse_args_for;
use crate::args::unknown_option_for;
use crate::command::{CommandContext, CommandOutput};
use crate::decode::decode_response;
use crate::error::{ClientError, SERVICE_DOWN_MESSAGE};
use crate::json_format::json_pretty_ascii;
use crate::transport::{ApiRequest, HttpMethod, QueryParam, TimeoutPolicy};

const AI_KEY_ENV_VARS: &[&str] = &["GOOGLE_API_KEY", "ANTHROPIC_API_KEY", "OPENAI_API_KEY"];
const PROVIDERS: &[&str] = &["anthropic", "chatgpt", "google", "openai", "local"];
const CONFIDENTIAL_TERMINAL_PHASES: &[&str] = &[
    "not_verified",
    "needs_subscription",
    "revoked",
    "repair_needed",
    "early_access",
    "journal_limit",
];
const CONFIDENTIAL_RECHECK_WAIT_SECONDS: f64 = 15.0;
const CONFIDENTIAL_RECHECK_POLL_INTERVAL_SECONDS: f64 = 5.0;
const CONFIDENTIAL_RECHECK_TIMEOUT_GUIDANCE: &str = "no new confidential attestation result was observed within the wait; run solstone call thinking confidential status.";
const CONFIDENTIAL_RECHECK_NOT_STARTED_GUIDANCE: &str =
    "refresh was not started; run solstone call thinking confidential status.";
const CONFIDENTIAL_RECHECK_POST_REFUSED_GUIDANCE: &str =
    "no accepted refresh to wait for; run solstone call thinking confidential status.";
const CONFIDENTIAL_RECHECK_READ_FAILED_GUIDANCE: &str = "refresh was accepted, but no completed result could be read; run solstone call thinking confidential status.";

#[must_use]
pub fn confidential_status(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking confidential status")
    {
        return refusal;
    }
    match get_confidential_state(ctx) {
        Ok(state) => {
            let operation_phase = state
                .get("confidential_operation")
                .and_then(Value::as_object)
                .and_then(|operation| operation.get("phase"))
                .cloned()
                .unwrap_or(Value::Null);
            stdout_json_value(&json!({
                "confidential_enabled": state.get("confidential_enabled").cloned().unwrap_or(Value::Null),
                "confidential_provenance_configured": state.get("confidential_provenance_configured").cloned().unwrap_or(Value::Null),
                "confidential_operation_phase": operation_phase,
                "confidential_attestation": state.get("confidential_attestation").cloned().unwrap_or(Value::Null),
            }))
        }
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn confidential_enable(ctx: CommandContext<'_>) -> CommandOutput {
    let options = ["--wait-seconds", "--poll-interval"];
    let locale = ctx.human_locale_with_options(&options);
    let parsed = match parse_args_for(locale, ctx.args, &options, &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let wait_seconds = match parse_float_option(locale, parsed.value("--wait-seconds"), 4560.0) {
        Ok(value) => value,
        Err(error) => return stderr(error, 1),
    };
    let poll_interval = match parse_float_option(locale, parsed.value("--poll-interval"), 1.0) {
        Ok(value) => value,
        Err(error) => return stderr(error, 1),
    };
    // A wait of nothing between reads never waits at all.
    if poll_interval <= 0.0 {
        let number = render_for(locale, "journal.cli.client.network.option.float", &[]);
        return stderr(format!("{number} --poll-interval > 0"), 1);
    }
    let response =
        match post_confidential_action_for(locale, ctx, "/app/thinking/api/confidential/enable") {
            Ok(response) => response,
            Err(error) => {
                // A turn-on is already open: show its link so it can be finished.
                if error.reason_code() == Some("service_busy") {
                    let mut out = String::new();
                    if let Ok(state) = get_confidential_state_for(locale, ctx) {
                        maybe_echo_portal(locale, &mut out, state.get("confidential_operation"));
                    }
                    if !out.is_empty() {
                        return thinking_error_preserving_stdout(locale, out, error);
                    }
                }
                return thinking_error_preserving_stdout(locale, String::new(), error);
            }
        };
    let mut out = String::new();
    maybe_echo_portal(locale, &mut out, response.get("operation"));
    if crate::command::streaming_stdout_is_tty() {
        crate::command::flush_streaming_stdout(&mut out);
    }
    let (state, phase, outcome) =
        match poll_confidential_until_terminal(locale, ctx, wait_seconds, poll_interval) {
            Ok(result) => result,
            Err(error) => return thinking_error_preserving_stdout(locale, out, error),
        };
    render_confidential_terminal(locale, &mut out, &state, phase.as_deref());
    if (outcome == "terminal" && phase.as_deref() == Some("not_verified"))
        || outcome == "swept_configured"
    {
        push_line(
            &mut out,
            render_for(locale, "journal.cli.sol.call.thinking.next", &[]),
        );
        return CommandOutput::success(out);
    }
    if outcome == "timeout" {
        push_line(
            &mut out,
            render_for(locale, "journal.cli.sol.call.thinking.continuing", &[]),
        );
    } else if outcome == "swept_unconfigured" {
        push_line(
            &mut out,
            render_for(locale, "journal.cli.sol.call.thinking.ended", &[]),
        );
    }
    CommandOutput {
        stdout: out,
        stderr: String::new(),
        exit: 1,
    }
}

#[must_use]
pub fn confidential_recheck(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking confidential recheck")
    {
        return refusal;
    }
    let baseline = match get_confidential_state(ctx) {
        Ok(state) => state,
        Err(error) => return thinking_error(error),
    };
    let baseline_attestation = baseline
        .get("confidential_attestation")
        .cloned()
        .unwrap_or(Value::Null);
    let baseline_observed_at = parse_attestation_observed_at(&baseline_attestation);
    let response = match post_confidential_action(ctx, "/app/thinking/api/confidential/recheck") {
        Ok(response) => response,
        Err(error) => {
            return thinking_error_with_guidance(error, CONFIDENTIAL_RECHECK_POST_REFUSED_GUIDANCE);
        }
    };
    let build_payload = |attestation: Value| {
        let mut payload = json!({
            "ok": response.get("ok").cloned().unwrap_or(Value::Null),
            "attestation": attestation,
        });
        if let Some(error) = response.get("error")
            && let Some(object) = payload.as_object_mut()
        {
            object.insert("error".to_string(), error.clone());
        }
        payload
    };

    // Only explicit ok=false means the request was accepted but no refresh was started;
    // missing/null ok preserves the existing permissive behavior and proceeds to wait.
    if response.get("ok").and_then(Value::as_bool) == Some(false) {
        let payload = build_payload(baseline_attestation);
        return stdout_json_with_guidance(&payload, CONFIDENTIAL_RECHECK_NOT_STARTED_GUIDANCE, 1);
    }

    let (state, outcome) =
        match poll_confidential_recheck_until_complete(ctx, baseline_observed_at.as_ref()) {
            Ok(result) => result,
            Err(error) => {
                return thinking_error_with_guidance(
                    error,
                    CONFIDENTIAL_RECHECK_READ_FAILED_GUIDANCE,
                );
            }
        };
    let payload = build_payload(
        state
            .get("confidential_attestation")
            .cloned()
            .unwrap_or(Value::Null),
    );
    if outcome == "completed" {
        stdout_json_value(&payload)
    } else {
        stdout_json_with_guidance(&payload, CONFIDENTIAL_RECHECK_TIMEOUT_GUIDANCE, 1)
    }
}

#[must_use]
pub fn confidential_disable(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking confidential disable")
    {
        return refusal;
    }
    match post_confidential_action(ctx, "/app/thinking/api/confidential/disable") {
        Ok(response) => stdout_json_value(&json!({
            "result": response.get("result").cloned().unwrap_or_else(|| json!({})),
        })),
        Err(error) => thinking_error(error),
    }
}

fn strip_credential_binding_fields(mut value: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.remove("binding_version");
        object.remove("credential_hmac");
        for child in object.values_mut() {
            if let Some(child) = child.as_object_mut() {
                child.remove("binding_version");
                child.remove("credential_hmac");
            }
        }
    }
    value
}

#[must_use]
pub fn keys_show(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking keys show") {
        return refusal;
    }
    match get_keys(ctx) {
        Ok(response) => stdout_json_value(&json!({
            "api_keys": response.get("api_keys").cloned().unwrap_or_else(|| json!({})),
            "env": response.get("env").cloned().unwrap_or_else(|| json!({})),
            "key_validation": strip_credential_binding_fields(response.get("key_validation").cloned().unwrap_or_else(|| json!({}))),
        })),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn keys_set(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(env_var) = parsed.positionals.first() else {
        return stderr("Error: missing argument ENV_VAR", 1);
    };
    let Some(value) = parsed.positionals.get(1) else {
        return stderr("Error: missing argument VALUE", 1);
    };
    if let Err(error) = validate_env_var(env_var) {
        return stderr(error, 1);
    }
    match request_json(
        ctx,
        HttpMethod::Put,
        "/app/thinking/api/keys",
        vec![],
        Some(json!({"env_var": env_var, "value": value})),
    ) {
        Ok(response) => {
            let provider = env_provider(env_var);
            stdout_json_value(&json!({
                "env_var": env_var,
                "set": true,
                "validation": strip_credential_binding_fields(response.get("key_validation").and_then(|item| item.get(provider)).cloned().unwrap_or(Value::Null)),
            }))
        }
        Err(error) => invalid_config_detail_error(error),
    }
}

#[must_use]
pub fn keys_clear(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(env_var) = parsed.positionals.first() else {
        return stderr("Error: missing argument ENV_VAR", 1);
    };
    if let Err(error) = validate_env_var(env_var) {
        return stderr(error, 1);
    }
    match request_json(
        ctx,
        HttpMethod::Put,
        "/app/thinking/api/keys",
        vec![],
        Some(json!({"env_var": env_var, "value": ""})),
    ) {
        Ok(_response) => stdout_json_value(&json!({"env_var": env_var, "cleared": true})),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn keys_validate(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &[], &["--cache-result"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let method = if parsed.has_flag("--cache-result") {
        HttpMethod::Post
    } else {
        HttpMethod::Get
    };
    match request_json(ctx, method, "/app/thinking/api/validate-keys", vec![], None) {
        Ok(response) => stdout_json_value(&json!({
            "key_validation": strip_credential_binding_fields(response.get("key_validation").cloned().unwrap_or_else(|| json!({}))),
        })),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn providers_show(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = if ctx.args.iter().any(|arg| arg == "--human") {
        ctx.human_locale()
    } else {
        ENGLISH
    };
    let parsed = match parse_args_for(locale, ctx.args, &[], &["--human"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let response = match get_providers_for(locale, ctx) {
        Ok(response) => response,
        Err(error) => return thinking_error_preserving_stdout(locale, String::new(), error),
    };
    if parsed.has_flag("--human") {
        return render_providers_human(locale, &response);
    }
    stdout_json_value(&json!({
        "providers": response.get("providers").cloned().unwrap_or_else(|| json!([])),
        "provider_status": response.get("provider_status").cloned().unwrap_or_else(|| json!({})),
        "active_lane": response.get("active_lane").cloned().unwrap_or_else(|| json!({})),
        "active": response.get("active").cloned().unwrap_or_else(|| json!({})),
        "local_override": response.get("local_override").cloned().unwrap_or_else(|| json!({})),
        "api_keys": response.get("api_keys").cloned().unwrap_or_else(|| json!({})),
        "key_validation": strip_credential_binding_fields(response.get("key_validation").cloned().unwrap_or_else(|| json!({}))),
    }))
}

#[must_use]
pub fn providers_set_active(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--provider", "--model"], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(provider) = parsed.value("--provider") else {
        return stderr("Error: option --provider is required.", 1);
    };
    if let Err(error) = validate_provider(provider) {
        return stderr(error, 1);
    }
    let model = parsed.value("--model");
    let lane = if provider == "local" {
        if model.is_some() {
            return stderr("--model is only valid for cloud providers.", 1);
        }
        let response = match get_providers(ctx) {
            Ok(response) => response,
            Err(error) => return thinking_error(error),
        };
        if truthy(
            response
                .get("local_override")
                .and_then(|item| item.get("enabled")),
        ) {
            "byo"
        } else {
            "local"
        }
    } else {
        "byo"
    };
    let mut body = json!({"lane": lane, "provider": provider});
    if let Some(model) = model
        && let Some(object) = body.as_object_mut()
    {
        object.insert("model".to_string(), Value::String(model.to_string()));
    }
    match request_json(
        ctx,
        HttpMethod::Post,
        "/app/thinking/api/providers",
        vec![],
        Some(body),
    ) {
        Ok(response) => stdout_json_value(
            response
                .get("active")
                .unwrap_or(&Value::Object(Default::default())),
        ),
        Err(error) => invalid_config_detail_error(error),
    }
}

#[must_use]
pub fn set_local_endpoint(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--url", "--model", "--credential"], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(url) = parsed.value("--url") else {
        return stderr("Error: option --url is required.", 1);
    };
    let Some(model) = parsed.value("--model") else {
        return stderr("Error: option --model is required.", 1);
    };
    let mut body = json!({"endpoint_url": url, "served_model_id": model});
    if let Some(credential) = parsed.value("--credential")
        && let Some(object) = body.as_object_mut()
    {
        object.insert(
            "credential".to_string(),
            Value::String(credential.to_string()),
        );
    }
    match request_json(
        ctx,
        HttpMethod::Post,
        "/app/thinking/api/local/endpoint",
        vec![],
        Some(body),
    ) {
        Ok(response) => stdout_json_value(response.get("local_endpoint").unwrap_or(&response)),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn clear_local_endpoint(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking clear-local-endpoint")
    {
        return refusal;
    }
    match request_json(
        ctx,
        HttpMethod::Delete,
        "/app/thinking/api/local/endpoint",
        vec![],
        None,
    ) {
        Ok(response) => stdout_json_value(response.get("local_endpoint").unwrap_or(&response)),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn local_readiness(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking local readiness") {
        return refusal;
    }
    local_provider_status(ctx)
}

#[must_use]
pub fn local_status(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking local status") {
        return refusal;
    }
    local_provider_status(ctx)
}

#[must_use]
pub fn local_availability(ctx: CommandContext<'_>) -> CommandOutput {
    request_model_query(ctx, HttpMethod::Get, "/app/thinking/api/local/availability")
}

#[must_use]
pub fn local_bootstrap(ctx: CommandContext<'_>) -> CommandOutput {
    request_model_query(ctx, HttpMethod::Post, "/app/thinking/api/local/bootstrap")
}

#[must_use]
pub fn local_bootstrap_cancel(ctx: CommandContext<'_>) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--attempt-id"], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let params = parsed
        .value("--attempt-id")
        .map(|attempt_id| vec![QueryParam::single("attempt_id", attempt_id)])
        .unwrap_or_default();
    match request_json(
        ctx,
        HttpMethod::Post,
        "/app/thinking/api/local/bootstrap/cancel",
        params,
        None,
    ) {
        Ok(value) => stdout_json_value(&value),
        Err(error) => thinking_error(error),
    }
}

#[must_use]
pub fn local_bootstrap_status(ctx: CommandContext<'_>) -> CommandOutput {
    request_model_query(
        ctx,
        HttpMethod::Get,
        "/app/thinking/api/local/bootstrap/status",
    )
}

#[must_use]
pub fn local_models(ctx: CommandContext<'_>) -> CommandOutput {
    if let Some(refusal) = refuse_arguments(ctx.args, "solstone call thinking local models") {
        return refusal;
    }
    match request_json(
        ctx,
        HttpMethod::Get,
        "/app/thinking/api/local/models",
        vec![],
        None,
    ) {
        Ok(response) => stdout_json_value(&response),
        Err(error) => thinking_error(error),
    }
}

fn local_provider_status(ctx: CommandContext<'_>) -> CommandOutput {
    match request_json(
        ctx,
        HttpMethod::Get,
        "/app/thinking/api/providers/local/status",
        vec![],
        None,
    ) {
        Ok(response) => stdout_json_value(&response),
        Err(error) => thinking_error(error),
    }
}

fn request_model_query(ctx: CommandContext<'_>, method: HttpMethod, route: &str) -> CommandOutput {
    let parsed = match parse_args(ctx.args, &["--model"], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let params = parsed
        .value("--model")
        .map(|model| vec![QueryParam::single("model", model)])
        .unwrap_or_default();
    match request_json(ctx, method, route, params, None) {
        Ok(response) => stdout_json_value(&response),
        Err(error) => thinking_error(error),
    }
}

fn get_providers(ctx: CommandContext<'_>) -> Result<Value, ClientError> {
    get_providers_for(ENGLISH, ctx)
}

fn get_providers_for(locale: &str, ctx: CommandContext<'_>) -> Result<Value, ClientError> {
    request_json_for(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/thinking/api/providers",
        vec![],
        None,
    )
}

fn get_keys(ctx: CommandContext<'_>) -> Result<Value, ClientError> {
    request_json(ctx, HttpMethod::Get, "/app/thinking/api/keys", vec![], None)
}

fn get_confidential_state(ctx: CommandContext<'_>) -> Result<Value, ClientError> {
    get_confidential_state_for(ENGLISH, ctx)
}

fn get_confidential_state_for(locale: &str, ctx: CommandContext<'_>) -> Result<Value, ClientError> {
    let response = get_providers_for(locale, ctx)?;
    Ok(response
        .get("active_lane")
        .cloned()
        .unwrap_or_else(|| json!({})))
}

fn post_confidential_action(ctx: CommandContext<'_>, route: &str) -> Result<Value, ClientError> {
    post_confidential_action_for(ENGLISH, ctx, route)
}

fn post_confidential_action_for(
    locale: &str,
    ctx: CommandContext<'_>,
    route: &str,
) -> Result<Value, ClientError> {
    request_json_for(locale, ctx, HttpMethod::Post, route, vec![], None).map_err(action_error)
}

fn action_error(error: ClientError) -> ClientError {
    if matches!(error.reason_code(), Some("invalid_operation_for_state"))
        && error.detail().is_some()
    {
        return ClientError::ReasonRejected {
            status: error.status().unwrap_or(400),
            error: error.detail().unwrap_or(error.message()).to_string(),
            reason_code: error.reason_code().map(str::to_string),
            detail: error.detail().map(str::to_string),
            payload: Box::new(Value::Null),
        };
    }
    error
}

fn parse_attestation_observed_at(attestation: &Value) -> Option<ZonedDateTime> {
    let value = attestation.get("observed_at").and_then(Value::as_str)?;
    solstone_core_time::parse_rfc3339(value).ok()
}

fn attestation_observed_at_newer(attestation: &Value, baseline: Option<&ZonedDateTime>) -> bool {
    let Some(current) = parse_attestation_observed_at(attestation) else {
        return false;
    };
    let Some(baseline) = baseline else {
        return true;
    };
    current > *baseline
}

fn poll_confidential_recheck_until_complete(
    ctx: CommandContext<'_>,
    baseline_observed_at: Option<&ZonedDateTime>,
) -> Result<(Value, &'static str), ClientError> {
    let deadline = monotonic_seconds(ctx) + CONFIDENTIAL_RECHECK_WAIT_SECONDS;
    let interval = Duration::from_secs_f64(CONFIDENTIAL_RECHECK_POLL_INTERVAL_SECONDS);
    let mut saw_verifying = false;
    loop {
        let state = get_confidential_state(ctx)?;
        let attestation = state
            .get("confidential_attestation")
            .unwrap_or(&Value::Null);
        let attestation_state = attestation.get("state").and_then(Value::as_str);
        if attestation_state == Some("verifying") {
            saw_verifying = true;
        } else {
            let known_terminal = matches!(
                attestation_state,
                Some(
                    "off"
                        | "inactive"
                        | "verified"
                        | "unreachable"
                        | "failed"
                        | "stale"
                        | "not_on_platform"
                )
            );
            if (saw_verifying && known_terminal)
                || (!saw_verifying
                    && attestation_observed_at_newer(attestation, baseline_observed_at))
            {
                return Ok((state, "completed"));
            }
        }
        if monotonic_seconds(ctx) >= deadline {
            return Ok((state, "timeout"));
        }
        sleep(ctx, interval);
    }
}

fn poll_confidential_until_terminal(
    locale: &str,
    ctx: CommandContext<'_>,
    wait_seconds: f64,
    poll_interval: f64,
) -> Result<(Value, Option<String>, &'static str), ClientError> {
    let deadline = monotonic_seconds(ctx) + wait_seconds.max(0.0);
    let interval = poll_interval.max(0.0);
    loop {
        let state = get_confidential_state_for(locale, ctx)?;
        let Some(operation) = state
            .get("confidential_operation")
            .and_then(Value::as_object)
        else {
            let outcome = if state
                .get("confidential_provenance_configured")
                .and_then(Value::as_bool)
                == Some(true)
            {
                "swept_configured"
            } else {
                "swept_unconfigured"
            };
            return Ok((state, None, outcome));
        };
        let phase = operation
            .get("phase")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if CONFIDENTIAL_TERMINAL_PHASES.contains(&phase.as_str()) {
            return Ok((state, Some(phase), "terminal"));
        }
        let left = deadline - monotonic_seconds(ctx);
        if left <= 0.0 {
            return Ok((state, None, "timeout"));
        }
        if interval > 0.0 {
            sleep(ctx, Duration::from_secs_f64(interval.min(left)));
        }
    }
}

fn render_confidential_terminal(
    locale: &str,
    out: &mut String,
    state: &Value,
    phase: Option<&str>,
) {
    let empty = json!({});
    let operation = state.get("confidential_operation").unwrap_or(&empty);
    let attestation = state.get("confidential_attestation").unwrap_or(&empty);
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.enabled",
            [("value", &display_value(state.get("confidential_enabled")))],
        ),
    );
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.provenance",
            [(
                "value",
                &display_value(state.get("confidential_provenance_configured")),
            )],
        ),
    );
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.attestation.state",
            [("value", &display_value(attestation.get("state")))],
        ),
    );
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.attestation.reason",
            [("value", &display_value(attestation.get("reason")))],
        ),
    );
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.attestation.observed",
            [("value", &display_value(attestation.get("observed_at")))],
        ),
    );
    push_line(
        out,
        display_for(
            locale,
            "journal.cli.sol.call.thinking.attestation.expires",
            [("value", &display_value(attestation.get("expires_at")))],
        ),
    );
    let operation_phase = phase
        .map(str::to_string)
        .or_else(|| {
            operation
                .get("phase")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    if !operation_phase.is_empty() {
        push_line(
            out,
            display_for(
                locale,
                "journal.cli.sol.call.thinking.operation",
                [("operation_phase", &operation_phase)],
            ),
        );
    }
    if let Some(guidance) = operation.get("guidance").and_then(Value::as_str) {
        push_line(out, guidance);
    }
    if let Some(subscribe_url) = operation.get("subscribe_url").and_then(Value::as_str) {
        push_line(
            out,
            display_for(
                locale,
                "journal.cli.sol.call.thinking.subscribe",
                [("url", &subscribe_url)],
            ),
        );
    }
}

fn render_providers_human(locale: &str, response: &Value) -> CommandOutput {
    let active = response.get("active_lane").unwrap_or(&Value::Null);
    let mut lines = vec![display_for(
        locale,
        "journal.cli.sol.call.thinking.lane",
        [("lane", &display_value(active.get("lane")))],
    )];
    if let Some(statuses) = response.get("provider_status").and_then(Value::as_object) {
        let mut keys = statuses.keys().collect::<Vec<_>>();
        keys.sort();
        for key in keys {
            let status = &statuses[key];
            let issues = status.get("issues").and_then(Value::as_array);
            let status_text = if let Some(first) = issues.and_then(|items| items.first()) {
                display_value(Some(first))
            } else if matches!(key.as_str(), "google" | "openai" | "anthropic")
                && truthy(status.get("configured"))
            {
                // For these the journal knows only that a key is there.
                render_for(locale, "journal.cli.sol.call.thinking.key.set", &[])
            } else if truthy(status.get("generate_ready")) {
                render_for(locale, "journal.cli.sol.call.thinking.ready", &[])
            } else {
                render_for(locale, "journal.cli.sol.call.thinking.not.ready", &[])
            };
            lines.push(format!("{key}: {status_text}"));
        }
    }
    stdout(lines)
}

fn maybe_echo_portal(locale: &str, out: &mut String, operation: Option<&Value>) {
    if let Some(portal_url) = operation
        .and_then(Value::as_object)
        .and_then(|operation| operation.get("portal_url"))
        .and_then(Value::as_str)
    {
        push_line(
            out,
            display_for(
                locale,
                "journal.cli.sol.call.thinking.portal",
                [("url", &portal_url)],
            ),
        );
    }
}

fn request_json(
    ctx: CommandContext<'_>,
    method: HttpMethod,
    path: &str,
    params: Vec<QueryParam>,
    json: Option<Value>,
) -> Result<Value, ClientError> {
    request_json_for(ENGLISH, ctx, method, path, params, json)
}

fn request_json_for(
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

fn parse_float_option(locale: &str, value: Option<&str>, default: f64) -> Result<f64, String> {
    match value {
        Some(value) => value
            .parse::<f64>()
            .ok()
            .filter(|seconds| Duration::try_from_secs_f64(seconds.abs()).is_ok())
            .ok_or_else(|| render_for(locale, "journal.cli.client.network.option.float", &[])),
        None => Ok(default),
    }
}

fn stdout_json_value(value: &Value) -> CommandOutput {
    CommandOutput::success(format!("{}\n", json_pretty_ascii(value)))
}

fn stdout_json_with_guidance(value: &Value, guidance: &str, exit: i32) -> CommandOutput {
    let mut stdout = stdout_json_value(value).stdout;
    push_line(&mut stdout, guidance);
    CommandOutput {
        stdout,
        stderr: String::new(),
        exit,
    }
}

fn stdout(lines: Vec<String>) -> CommandOutput {
    CommandOutput::success(format!("{}\n", lines.join("\n")))
}

/// Refuse every argument, for an action that takes none. An ignored `--dry-run`
/// would otherwise carry out the change it was meant to preview.
fn refuse_arguments(args: &[String], command: &str) -> Option<CommandOutput> {
    let token = args.first()?;
    let error = if token.starts_with('-') {
        unknown_option_for(ENGLISH, token)
    } else {
        display_for(
            ENGLISH,
            "journal.cli.sol.health.argument.unexpected",
            [("token", token)],
        )
    };
    let usage = display_for(
        ENGLISH,
        "journal.cli.sol.help.command.usage",
        [("syntax", &command)],
    );
    Some(stderr(format!("{error}\n{usage}"), 1))
}

fn stderr(value: impl AsRef<str>, exit: i32) -> CommandOutput {
    CommandOutput::failure(format!("{}\n", value.as_ref()), exit)
}

fn thinking_error(error: ClientError) -> CommandOutput {
    match error {
        ClientError::Unreachable { .. } => stderr(SERVICE_DOWN_MESSAGE, 1),
        _ => stderr(error.message(), 1),
    }
}

fn thinking_error_with_guidance(error: ClientError, guidance: &str) -> CommandOutput {
    let mut output = thinking_error(error);
    push_line(&mut output.stderr, guidance);
    output
}

fn thinking_error_preserving_stdout(
    locale: &str,
    stdout: String,
    error: ClientError,
) -> CommandOutput {
    let stderr = match error {
        ClientError::Unreachable { .. } => format!("{}\n", crate::error::service_down_for(locale)),
        _ => format!("{}\n", error.message_for(locale)),
    };
    CommandOutput {
        stdout,
        stderr,
        exit: 1,
    }
}

fn invalid_config_detail_error(error: ClientError) -> CommandOutput {
    if error.reason_code() == Some("invalid_config_value")
        && let Some(detail) = error.detail()
    {
        return stderr(detail, 1);
    }
    if let Some(reason_code) = error.reason_code() {
        if let Some(detail) = error.detail() {
            return stderr(format!("{reason_code}\n{detail}"), 1);
        } else {
            return stderr(format!("{reason_code}\n{}", error.message()), 1);
        }
    }
    thinking_error(error)
}

fn push_line(out: &mut String, value: impl AsRef<str>) {
    out.push_str(value.as_ref());
    out.push('\n');
}

fn validate_env_var(env_var: &str) -> Result<(), String> {
    if AI_KEY_ENV_VARS.contains(&env_var) {
        Ok(())
    } else {
        Err(format!(
            "Invalid env var: {env_var}. Must be one of: {}",
            AI_KEY_ENV_VARS.join(", ")
        ))
    }
}

fn validate_provider(provider: &str) -> Result<(), String> {
    if PROVIDERS.contains(&provider) {
        Ok(())
    } else {
        Err(format!(
            "Invalid provider: {provider}. Must be one of: {}",
            PROVIDERS.join(", ")
        ))
    }
}

fn env_provider(env_var: &str) -> &str {
    match env_var {
        "GOOGLE_API_KEY" => "google",
        "ANTHROPIC_API_KEY" => "anthropic",
        "OPENAI_API_KEY" => "openai",
        _ => "",
    }
}

fn display_value(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => value.clone(),
        Some(Value::Bool(true)) => "True".to_string(),
        Some(Value::Bool(false)) => "False".to_string(),
        Some(Value::Null) | None => "None".to_string(),
        Some(value) => value.to_string(),
    }
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64().is_some_and(|value| value != 0.0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(value)) => !value.is_empty(),
        Some(Value::Object(value)) => !value.is_empty(),
        Some(Value::Null) | None => false,
    }
}

fn monotonic_seconds(ctx: CommandContext<'_>) -> f64 {
    ctx.clock
        .map(|clock| clock.monotonic())
        .unwrap_or_else(|| {
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            START.get_or_init(std::time::Instant::now).elapsed()
        })
        .as_secs_f64()
}

fn sleep(ctx: CommandContext<'_>, duration: Duration) {
    if let Some(clock) = ctx.clock {
        clock.sleep(duration);
    } else {
        std::thread::sleep(duration);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::seam::{ExpectedHttpCall, FakeClock, ScriptedHttpTransport};
    use crate::transport::{ApiRequest, HttpMethod, HttpResponse, TimeoutPolicy};
    use serde_json::json;

    fn json_response(value: Value, policy: TimeoutPolicy) -> HttpResponse {
        HttpResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&value).expect("json response"),
            policy,
        }
    }

    fn scripted_call(method: HttpMethod, path: &str, reply: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method,
                path: path.into(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(json_response(reply, TimeoutPolicy::Api)),
        }
    }

    fn pending_call() -> ExpectedHttpCall {
        scripted_call(
            HttpMethod::Get,
            "/app/thinking/api/providers",
            json!({"active_lane":{"confidential_operation":{"phase":"subscribing"}}}),
        )
    }

    fn shown_providers(args: &[&str], reply: &Value) -> CommandOutput {
        let transport = ScriptedHttpTransport::new(vec![scripted_call(
            HttpMethod::Get,
            "/app/thinking/api/providers",
            reply.clone(),
        )]);
        let args = args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();
        let env = BTreeMap::new();
        let shown = providers_show(CommandContext {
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
        assert_eq!(shown.exit, 0, "{}", shown.stderr);
        shown
    }

    type Handler = fn(CommandContext<'_>) -> CommandOutput;

    const ACTIONS_WITHOUT_ARGUMENTS: [(Handler, &str, HttpMethod, &str); 2] = [
        (
            clear_local_endpoint,
            "solstone call thinking clear-local-endpoint",
            HttpMethod::Delete,
            "/app/thinking/api/local/endpoint",
        ),
        (
            confidential_disable,
            "solstone call thinking confidential disable",
            HttpMethod::Post,
            "/app/thinking/api/confidential/disable",
        ),
    ];

    fn run_action(
        handler: Handler,
        args: &[&str],
        transport: &ScriptedHttpTransport,
    ) -> CommandOutput {
        let args = args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();
        handler(CommandContext {
            args: &args,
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
    fn actions_without_arguments_refuse_any_before_a_request() {
        for (handler, command, _method, _route) in ACTIONS_WITHOUT_ARGUMENTS {
            for (args, error) in [
                (vec!["--dry-run"], "unknown option --dry-run."),
                (vec!["--json"], "unknown option --json."),
                (vec!["--dry-run", "extra"], "unknown option --dry-run."),
                (vec!["--"], "unknown option --."),
                (vec!["--help", "extra"], "unknown option --help."),
                (vec!["extra"], "unexpected argument extra."),
                (vec!["extra", "--dry-run"], "unexpected argument extra."),
                (vec!["extra", "--help"], "unexpected argument extra."),
                (vec![""], "unexpected argument ."),
            ] {
                let transport = ScriptedHttpTransport::new(vec![]);
                assert_eq!(
                    run_action(handler, &args, &transport),
                    CommandOutput::failure(format!("Error: {error}\nUsage: {command}\n"), 1),
                    "{command} {args:?}"
                );
                transport.assert_done();
            }
        }
    }

    #[test]
    fn commands_that_take_no_arguments_refuse_any_before_a_request() {
        let commands: [(Handler, &str); 6] = [
            (confidential_recheck, "confidential recheck"),
            (confidential_status, "confidential status"),
            (keys_show, "keys show"),
            (local_readiness, "local readiness"),
            (local_status, "local status"),
            (local_models, "local models"),
        ];
        for (handler, command) in commands {
            for args in [["--dry-run"], ["extra"]] {
                let transport = ScriptedHttpTransport::new(vec![]);
                let output = run_action(handler, &args, &transport);
                assert_eq!(output.exit, 1, "{command} {args:?}");
                assert_eq!(output.stdout, "", "{command} {args:?}");
                assert!(output.stderr.contains(args[0]), "{}", output.stderr);
                assert!(
                    output
                        .stderr
                        .contains(&format!("solstone call thinking {command}\n")),
                    "{}",
                    output.stderr
                );
                transport.assert_done();
            }
        }
    }

    #[test]
    fn a_turn_on_is_not_sent_with_a_poll_interval_that_never_waits() {
        for interval in ["0", "0.0", "-1", "-0", "nan", "inf"] {
            let transport = ScriptedHttpTransport::new(vec![]);
            let output = run_action(
                confidential_enable,
                &["--poll-interval", interval],
                &transport,
            );
            assert_eq!(output.exit, 1, "{interval}");
            assert_eq!(output.stdout, "", "{interval}");
            assert_ne!(output.stderr, "", "{interval}");
            transport.assert_done();
        }
        let output = run_action(
            confidential_enable,
            &["--poll-interval", "0"],
            &ScriptedHttpTransport::new(vec![]),
        );
        assert!(output.stderr.contains("--poll-interval"));
    }

    #[test]
    fn actions_without_arguments_still_send_their_one_request() {
        for (handler, _command, method, route) in ACTIONS_WITHOUT_ARGUMENTS {
            let (reply, shown) = match method {
                HttpMethod::Delete => (
                    json!({"local_endpoint": {"model": "m"}}),
                    json!({"model": "m"}),
                ),
                _ => (
                    json!({"result": {"model": "m"}, "other": 1}),
                    json!({"result": {"model": "m"}}),
                ),
            };
            let transport = ScriptedHttpTransport::new(vec![scripted_call(method, route, reply)]);
            let output = run_action(handler, &[], &transport);
            transport.assert_done();
            assert_eq!((output.exit, output.stderr.as_str()), (0, ""), "{route}");
            assert_eq!(
                serde_json::from_str::<Value>(&output.stdout).unwrap(),
                shown
            );
        }
    }

    #[test]
    fn a_saved_key_is_shown_as_a_key_and_not_as_ready() {
        let word = |id: &str| render_for(ENGLISH, id, &[]);
        let key_set = word("journal.cli.sol.call.thinking.key.set");
        let ready = word("journal.cli.sol.call.thinking.ready");
        let not_ready = word("journal.cli.sol.call.thinking.not.ready");
        let row = |configured: bool, ready: bool, issues: &[&str]| json!({"configured": configured, "generate_ready": ready, "issues": issues});
        let reply = json!({
            "active_lane": {"lane": "byo-cloud"},
            "provider_status": {
                "anthropic": row(true, true, &[]),
                "chatgpt": row(true, true, &[]),
                "google": row(true, true, &[]),
                "local": row(true, true, &[]),
                "openai": row(true, true, &[]),
            },
        });
        let shown = shown_providers(&["--human"], &reply).stdout;
        let rows = shown.lines().skip(1).collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                format!("anthropic: {key_set}"),
                format!("chatgpt: {ready}"),
                format!("google: {key_set}"),
                format!("local: {ready}"),
                format!("openai: {key_set}"),
            ]
        );

        // An issue comes first, and nothing here says a key is there when none is.
        let warned = json!({"provider_status": {
            "anthropic": row(true, true, &["a synthetic warning", "another"]),
            "chatgpt": row(true, false, &["no model chosen"]),
            "google": row(false, false, &["GOOGLE_API_KEY not set"]),
            "local": row(true, false, &[]),
            "openai": row(false, false, &[]),
        }});
        let shown = shown_providers(&["--human"], &warned).stdout;
        let rows = shown.lines().skip(1).collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                "anthropic: a synthetic warning".to_owned(),
                "chatgpt: no model chosen".to_owned(),
                "google: GOOGLE_API_KEY not set".to_owned(),
                format!("local: {not_ready}"),
                format!("openai: {not_ready}"),
            ]
        );

        // Programs read the reply, which says what it always did.
        for reply in [reply, warned] {
            let machine: Value =
                serde_json::from_str(&shown_providers(&[], &reply).stdout).unwrap();
            assert_eq!(machine["provider_status"], reply["provider_status"]);
        }
    }

    #[test]
    fn approval_link_precedes_the_wait_only_on_a_terminal() {
        use std::cell::RefCell;
        use std::rc::Rc;
        struct Output(Rc<ScriptedHttpTransport>, RefCell<Vec<(usize, String)>>);
        impl crate::command::StdoutFlushSink for Output {
            fn flush_stdout(&self, chunk: &str) {
                self.1
                    .borrow_mut()
                    .push((self.0.recorded().len(), chunk.into()));
            }
        }
        for tty in [true, false] {
            let url = "https://approval.example/fixture";
            let transport = Rc::new(ScriptedHttpTransport::new(vec![
                scripted_call(
                    HttpMethod::Post,
                    "/app/thinking/api/confidential/enable",
                    json!({"operation":{"portal_url":url}}),
                ),
                pending_call(),
                scripted_call(
                    HttpMethod::Get,
                    "/app/thinking/api/providers",
                    json!({"active_lane":{"confidential_operation":{"phase":"not_verified"}}}),
                ),
            ]));
            let clock = FakeClock::at_unix(0);
            let args = vec![];
            let env = BTreeMap::new();
            let sink = Rc::new(Output(transport.clone(), RefCell::new(vec![])));
            let result = crate::command::with_stdout_flush_sink(tty, sink.clone(), || {
                confidential_enable(CommandContext {
                    args: &args,
                    env: &env,
                    stdin: "".into(),
                    transport: transport.as_ref(),
                    clock: Some(&clock),
                    files: None,
                    build_identity: None,
                    client_item_ids: None,
                    notification_sink: None,
                    link_pairing: None,
                    link_serve: None,
                    link_status_probe: None,
                })
            });
            assert_eq!(result.exit, 0);
            assert_eq!(transport.recorded().len(), 3);
            let chunks = sink.1.borrow();
            assert_eq!(chunks.len(), usize::from(tty));
            if tty {
                assert_eq!(chunks[0].0, 1);
                assert_eq!(chunks[0].1.matches(url).count(), 1);
            }
            assert_eq!(result.stdout.matches(url).count(), usize::from(!tty));
            assert!(!result.stderr.contains(url));
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn positive_wait_expires_with_or_without_a_supplied_clock() {
        let clock = FakeClock::at_unix(0);
        let env = BTreeMap::new();
        for injected in [false, true] {
            let transport = ScriptedHttpTransport::new(vec![
                pending_call(),
                pending_call(),
                pending_call(),
                scripted_call(
                    HttpMethod::Get,
                    "/app/thinking/api/providers",
                    json!({"active_lane":{}}),
                ),
            ]);
            let mut ctx = CommandContext {
                args: &[],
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
            if injected {
                ctx.clock = Some(&clock);
            }
            assert_eq!(
                poll_confidential_until_terminal("en-US", ctx, 0.01, 0.02)
                    .unwrap()
                    .2,
                "timeout"
            );
            let transport = ScriptedHttpTransport::new(
                ["verifying", "verified"]
                    .into_iter()
                    .map(|state| {
                        scripted_call(
                            HttpMethod::Get,
                            "/app/thinking/api/providers",
                            json!({"active_lane":{"confidential_attestation":{"state":state}}}),
                        )
                    })
                    .collect(),
            );
            assert_eq!(
                poll_confidential_recheck_until_complete(
                    CommandContext {
                        transport: &transport,
                        ..ctx
                    },
                    None
                )
                .unwrap()
                .1,
                "completed"
            );
        }
    }

    #[test]
    fn test_a_confidential_enable_waits_up_to_new_default_and_stops_at_terminal() {
        let clock = FakeClock::at_unix(0);
        let mut calls = vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/thinking/api/confidential/enable".to_string(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(json_response(json!({}), TimeoutPolicy::Api)),
        }];

        // Four GETs with phase "subscribing" landing at monotonic 0, 1500, 3000, 4500
        for _ in 0..4 {
            calls.push(ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/thinking/api/providers".to_string(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(
                    json!({
                        "active_lane": {
                            "confidential_enabled": false,
                            "confidential_provenance_configured": false,
                            "confidential_operation": {
                                "phase": "subscribing",
                                "subscribe_url": "https://services.solstone.app/confidential-processing"
                            }
                        }
                    }),
                    TimeoutPolicy::Api,
                )),
            });
        }

        // Fifth GET: phase "early_access"
        calls.push(ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/thinking/api/providers".to_string(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(json_response(
                json!({
                    "active_lane": {
                        "confidential_enabled": false,
                        "confidential_provenance_configured": false,
                        "confidential_operation": {
                            "phase": "early_access",
                            "subscribe_url": "https://services.solstone.app/confidential-processing"
                        }
                    }
                }),
                TimeoutPolicy::Api,
            )),
        });

        let transport = ScriptedHttpTransport::new(calls);
        let args = vec!["--poll-interval".to_string(), "1500".to_string()];
        let env = BTreeMap::new();
        let output = confidential_enable(CommandContext {
            args: &args,
            env: &env,
            stdin: "".into(),
            transport: &transport,
            clock: Some(&clock),
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        });

        assert_eq!(output.exit, 1, "exit must be 1; output: {:?}", output);
        assert!(
            output
                .stdout
                .contains("subscribe_url: https://services.solstone.app/confidential-processing"),
            "stdout must contain subscribe_url: {}",
            output.stdout
        );
        assert!(
            output.stdout.contains("operation: early_access"),
            "stdout must contain operation: early_access: {}",
            output.stdout
        );
        assert!(
            !output.stdout.contains("operation continues server-side"),
            "stdout must not contain timeout guidance: {}",
            output.stdout
        );
        transport.assert_done();
    }

    #[test]
    fn test_b_confidential_enable_stops_at_journal_limit_terminal_phase() {
        let clock = FakeClock::at_unix(0);
        let calls = vec![
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/thinking/api/confidential/enable".to_string(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(json!({}), TimeoutPolicy::Api)),
            },
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/thinking/api/providers".to_string(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(json_response(
                    json!({
                        "active_lane": {
                            "confidential_enabled": false,
                            "confidential_provenance_configured": false,
                            "confidential_operation": {
                                "phase": "journal_limit",
                                "subscribe_url": "https://services.solstone.app/confidential-processing"
                            }
                        }
                    }),
                    TimeoutPolicy::Api,
                )),
            },
        ];

        let transport = ScriptedHttpTransport::new(calls);
        let args = vec![];
        let env = BTreeMap::new();
        let output = confidential_enable(CommandContext {
            args: &args,
            env: &env,
            stdin: "".into(),
            transport: &transport,
            clock: Some(&clock),
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        });

        assert_eq!(output.exit, 1, "exit must be 1; output: {:?}", output);
        assert!(
            output.stdout.contains("operation: journal_limit"),
            "stdout must contain operation: journal_limit: {}",
            output.stdout
        );
        assert!(
            output
                .stdout
                .contains("subscribe_url: https://services.solstone.app/confidential-processing"),
            "stdout must contain subscribe_url: {}",
            output.stdout
        );
        assert!(
            !output.stdout.contains("operation continues server-side"),
            "stdout must not contain timeout guidance: {}",
            output.stdout
        );
        transport.assert_done();
    }
}
