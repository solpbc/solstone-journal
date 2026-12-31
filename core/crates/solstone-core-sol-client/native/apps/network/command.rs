// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{BufRead, IsTerminal, Write};
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::Offset;
use serde_json::{Value, json};

use crate::args::parse_args_for;
use crate::command::{
    CommandContext, CommandOutput, flush_streaming_stdout, streaming_stdout_is_tty,
};
use crate::decode::decode_response;
use crate::error::{ClientError, service_down_for};
use crate::qr::{QrCode, should_use_ansi_bw};
use crate::transport::{ApiRequest, HttpMethod, QueryParam, TimeoutPolicy};
use solstone_core_cli_copy::{MessageDetail, Value as CopyValue, display_for, render_for};

const VALID_ROLES: &[&str] = &["", "phone", "observer"];
// `subscribing` ends the command, not the turn-on: the journal keeps waiting
// for the purchase on its own.
const PRIVATE_LINK_TERMINAL_PHASES: &[&str] = &[
    "enabled",
    "revoked",
    "error",
    "subscribing",
    "needs_subscription",
];

const LOCAL_NETWORK_ROUTE: &str = "/app/network/api/local-network";
const LOCAL_NETWORK_OPEN_ROUTE: &str = "/app/network/local-network/open";
const LOCAL_NETWORK_CLOSE_ROUTE: &str = "/app/network/local-network/close";

#[must_use]
pub fn authorized_clients(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let devices = match devices(locale, ctx) {
        Ok(devices) => devices,
        Err(error) => return link_error(locale, error),
    };
    if devices.is_empty() {
        return stdout_line(render_for(
            locale,
            "journal.cli.client.network.clients.empty",
            &[],
        ));
    }
    let lines = devices
        .iter()
        .map(|device| {
            let label = display_label(device);
            display_for(
                locale,
                "journal.cli.client.network.clients.seen",
                [
                    ("fingerprint", &string_field(device, "fingerprint")),
                    ("label", &label),
                    ("when", &relative_time_field(ctx, device, "last_seen_at")),
                ],
            )
        })
        .collect::<Vec<_>>();
    stdout(lines)
}

#[must_use]
pub fn list(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let devices = match devices(locale, ctx) {
        Ok(devices) => devices,
        Err(error) => return link_error(locale, error),
    };
    if devices.is_empty() {
        return stdout_line(render_for(
            locale,
            "journal.cli.client.network.devices.empty",
            &[],
        ));
    }
    let mut lines = Vec::new();
    append_device_section(
        ctx,
        &mut lines,
        &render_for(
            locale,
            "journal.cli.client.network.linked.systems.heading",
            &[],
        ),
        &devices,
    );
    stdout(lines)
}

#[must_use]
pub fn observer_pause(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    stdout_line(render_for(
        locale,
        "journal.cli.client.network.observer.pause",
        &[],
    ))
}

#[must_use]
pub fn pair(ctx: CommandContext<'_>) -> CommandOutput {
    let options: &[&str] = &["--device-label", "--as", "--timeout"];
    let locale = ctx.human_locale_with_options(options);
    let parsed = match parse_args_for(
        locale,
        ctx.args,
        options,
        &["--no-wait", "--no-qr", "--qr-ascii"],
    ) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let device_label = parsed.value("--device-label").unwrap_or("");
    let role = parsed.value("--as");
    if let Some(role) = role
        && !VALID_ROLES.contains(&role)
    {
        return stderr(
            render_for(locale, "journal.cli.client.network.role.invalid", &[]),
            2,
        );
    }
    let timeout_seconds = match parsed.value("--timeout") {
        Some(value) => match value.parse::<i64>() {
            Ok(value) => value,
            Err(_error) => {
                return stderr(
                    render_for(locale, "journal.cli.client.network.timeout.integer", &[]),
                    1,
                );
            }
        },
        None => 300,
    };
    let mut payload = serde_json::Map::new();
    payload.insert(
        "device_label".to_string(),
        Value::String(device_label.to_string()),
    );
    if let Some(role) = role {
        payload.insert("role".to_string(), Value::String(role.to_string()));
    }
    let response = match request_json(
        locale,
        ctx,
        HttpMethod::Post,
        "/app/network/pair-start",
        vec![],
        Some(Value::Object(payload)),
    ) {
        Ok(response) => response,
        Err(error) => {
            if error.reason_code() == Some("pairing_request_invalid") {
                return stderr(
                    render_for(
                        locale,
                        "journal.cli.client.network.cli.pair.no.lan.address",
                        &[],
                    ),
                    1,
                );
            }
            if error.reason_code() == Some("local_network_closed") {
                return stderr(
                    render_for(
                        locale,
                        "journal.cli.client.network.cli.pair.local.network.closed",
                        &[],
                    ),
                    1,
                );
            }
            return link_error(locale, error);
        }
    };
    let nonce = string_field_value(&response, "nonce");
    let pair_link = string_field_value(&response, "pair_link");
    let ca_fp = string_field_value(&response, "ca_fingerprint");
    let mark_line = pair_identity_mark_line(locale, ctx);
    let mut out = String::new();
    push_line(
        &mut out,
        display_for(
            locale,
            "journal.cli.client.network.pair.link",
            [("link", &pair_link)],
        ),
    );
    push_line(&mut out, mark_line);
    push_line(
        &mut out,
        render_for(locale, "journal.cli.client.network.cli.pair.join.hint", &[]),
    );
    let mut join_cmd = vec![
        "solstone".to_string(),
        "link".to_string(),
        "join".to_string(),
        "--code".to_string(),
        pair_link.clone(),
    ];
    if !device_label.is_empty() {
        join_cmd.push("--label".to_string());
        join_cmd.push(device_label.to_string());
    }
    push_line(&mut out, format!("  {}", shlex_join(&join_cmd)));
    push_line(
        &mut out,
        display_for(
            locale,
            "journal.cli.client.network.pair.fingerprint",
            [("fingerprint", &ca_fp)],
        ),
    );
    if !device_label.is_empty() {
        push_line(
            &mut out,
            display_for(
                locale,
                "journal.cli.client.network.pair.device",
                [("device", &device_label)],
            ),
        );
    }
    if !parsed.has_flag("--no-qr") && !pair_link.is_empty() {
        push_line(&mut out, "");
        match QrCode::encode(pair_link.as_bytes()) {
            Ok(code) => {
                let rendered = if parsed.has_flag("--qr-ascii") {
                    code.render_ascii()
                } else {
                    let ansi = should_use_ansi_bw(
                        streaming_stdout_is_tty(),
                        ctx.env.get("NO_COLOR").map(String::as_str),
                    );
                    code.render_half_block(ansi)
                };
                push_line(&mut out, rendered);
            }
            Err(_) => {
                push_line(
                    &mut out,
                    render_for(locale, "journal.cli.client.qr.too.large", &[]),
                );
            }
        }
    }
    if parsed.has_flag("--no-wait") {
        return CommandOutput::success(out);
    }
    push_line(&mut out, "");
    push_line(
        &mut out,
        render_for(locale, "journal.cli.client.network.pair.wait", &[]),
    );
    let _ = flush_streaming_stdout(&mut out);

    let before_response = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/devices",
        vec![],
        None,
    ) {
        Ok(response) => response,
        Err(error) => return link_error_preserving_stdout(locale, out, error, 1),
    };
    let before = devices_from_body(&before_response)
        .iter()
        .map(|device| string_field(device, "fingerprint"))
        .collect::<Vec<_>>();
    let deadline = wall_seconds(ctx) + timeout_seconds.max(0) as f64;
    while wall_seconds(ctx) < deadline {
        sleep(ctx, Duration::from_secs(1));
        let devices_response = match request_json(
            locale,
            ctx,
            HttpMethod::Get,
            "/app/network/api/devices",
            vec![],
            None,
        ) {
            Ok(response) => response,
            Err(error) => return link_error_preserving_stdout(locale, out, error, 1),
        };
        let current = devices_from_body(&devices_response);
        let new_entries = current
            .iter()
            .filter(|device| !before.contains(&string_field(device, "fingerprint")))
            .collect::<Vec<_>>();
        if let Some(entry) = new_entries.last() {
            let label = display_label(entry);
            push_line(
                &mut out,
                display_for(
                    locale,
                    "journal.cli.client.network.pair.paired",
                    [("label", &label)],
                ),
            );
            push_line(
                &mut out,
                display_for(
                    locale,
                    "journal.cli.client.network.pair.result.fingerprint",
                    [("fingerprint", &string_field(entry, "fingerprint"))],
                ),
            );
            push_line(
                &mut out,
                display_for(
                    locale,
                    "journal.cli.client.network.pair.result.date",
                    [("date", &string_field(entry, "paired_at"))],
                ),
            );
            return CommandOutput::success(out);
        }
        let nonce_status = match request_json(
            locale,
            ctx,
            HttpMethod::Get,
            "/app/network/api/pair/nonce-status",
            vec![QueryParam::single("nonce", &nonce)],
            None,
        ) {
            Ok(response) => response,
            Err(error) => return link_error_preserving_stdout(locale, out, error, 1),
        };
        if nonce_status
            .get("used")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            push_line(
                &mut out,
                render_for(locale, "journal.cli.client.network.pair.complete", &[]),
            );
            return CommandOutput::success(out);
        }
    }
    push_line(
        &mut out,
        render_for(locale, "journal.cli.client.network.pair.expired", &[]),
    );
    CommandOutput {
        stdout: out,
        stderr: String::new(),
        exit: 2,
    }
}

#[must_use]
pub fn private_link_setup(ctx: CommandContext<'_>) -> CommandOutput {
    let options: &[&str] = &["--wait-seconds", "--poll-interval"];
    let locale = ctx.human_locale_with_options(options);
    let parsed = match parse_args_for(locale, ctx.args, options, &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let wait_seconds = match parse_float_option(locale, parsed.value("--wait-seconds"), 900.0) {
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
    let state = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/state",
        vec![],
        None,
    ) {
        Ok(state) => state,
        Err(error) => return link_error(locale, error),
    };
    if state.get("free_private_network").and_then(Value::as_bool) == Some(true) {
        return private_link_setup_free(locale, ctx);
    }
    let mut out = String::new();
    push_line(
        &mut out,
        render_for(
            locale,
            "journal.cli.client.network.private.link.setting.up",
            &[],
        ),
    );
    let response = match post_private_link(locale, ctx, "/app/network/private-link/enable") {
        Ok(response) => response,
        Err(error) => return link_error(locale, error),
    };
    if let Some(operation) = response.get("operation").and_then(Value::as_object)
        && let Some(portal_url) = operation.get("portal_url").and_then(Value::as_str)
    {
        push_line(
            &mut out,
            display_for(
                locale,
                "journal.cli.client.network.portal.approve",
                [("url", &portal_url)],
            ),
        );
    }
    match poll_private_link_until_terminal(locale, ctx, wait_seconds, poll_interval) {
        Ok((status, phase, guidance)) => {
            private_link_terminal_output(locale, out, &status, phase, guidance)
        }
        Err(error) => link_error_preserving_stdout(locale, out, error, 1),
    }
}

enum InteractiveConfirmOutcome {
    NotInteractive,
    Confirmed,
    Declined,
}

#[cfg(test)]
trait InteractiveConfirmSeam {
    fn stdin_is_tty(&self) -> bool;
    fn write_prompt(&self, text: &str);
    fn flush_prompt(&self);
    fn read_line(&self) -> std::io::Result<Option<String>>;
}

#[cfg(test)]
thread_local! {
    static INTERACTIVE_CONFIRM_SEAM: std::cell::RefCell<Option<std::rc::Rc<dyn InteractiveConfirmSeam>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn with_interactive_confirm_seam<R>(
    seam: std::rc::Rc<dyn InteractiveConfirmSeam>,
    f: impl FnOnce() -> R,
) -> R {
    struct ResetGuard(Option<std::rc::Rc<dyn InteractiveConfirmSeam>>);
    impl Drop for ResetGuard {
        fn drop(&mut self) {
            INTERACTIVE_CONFIRM_SEAM.with(|slot| {
                *slot.borrow_mut() = self.0.take();
            });
        }
    }
    let previous = INTERACTIVE_CONFIRM_SEAM.with(|slot| slot.borrow_mut().replace(seam));
    let _guard = ResetGuard(previous);
    f()
}

fn confirm_free_private_network_enable() -> InteractiveConfirmOutcome {
    const PROMPT: &str = "sol pbc runs this relay and is responsible for it.\nthe connection is end-to-end encrypted; the relay passes along encrypted bytes it can't read.\nsol pbc and Cloudflare can see network addresses, timing, and how much encrypted data moved, and nothing inside.\nturn on private network? [y/N]: ";

    #[cfg(test)]
    if let Some(seam) = INTERACTIVE_CONFIRM_SEAM.with(|slot| slot.borrow().clone()) {
        if !seam.stdin_is_tty() {
            return InteractiveConfirmOutcome::NotInteractive;
        }
        seam.write_prompt(PROMPT);
        seam.flush_prompt();
        return match seam.read_line() {
            Ok(Some(line)) if matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes") => {
                InteractiveConfirmOutcome::Confirmed
            }
            _ => InteractiveConfirmOutcome::Declined,
        };
    }

    let stdin = std::io::stdin();
    if !stdin.is_terminal() {
        return InteractiveConfirmOutcome::NotInteractive;
    }
    let mut stderr_handle = std::io::stderr();
    if stderr_handle.write_all(PROMPT.as_bytes()).is_err() || stderr_handle.flush().is_err() {
        return InteractiveConfirmOutcome::Declined;
    }
    let mut line = String::new();
    match stdin.lock().read_line(&mut line) {
        Ok(0) | Err(_) => InteractiveConfirmOutcome::Declined,
        Ok(_) if matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes") => {
            InteractiveConfirmOutcome::Confirmed
        }
        Ok(_) => InteractiveConfirmOutcome::Declined,
    }
}

fn private_link_setup_free(locale: &str, ctx: CommandContext<'_>) -> CommandOutput {
    match confirm_free_private_network_enable() {
        InteractiveConfirmOutcome::NotInteractive => {
            return stderr(
                "turning on private network requires an interactive terminal confirmation. open Network in the app or run this command in an interactive terminal; private-link status and private-link disable work without a terminal.",
                1,
            );
        }
        InteractiveConfirmOutcome::Declined => {
            return stdout_line("cancelled.");
        }
        InteractiveConfirmOutcome::Confirmed => {}
    }
    let response = match post_private_link(locale, ctx, "/app/network/private-link/enable") {
        Ok(response) => response,
        Err(error) => return link_error(locale, error),
    };
    match response.get("state").and_then(Value::as_str) {
        Some("enabled") => stdout(vec![
            "private network is on. your journal is reachable from anywhere.".to_owned(),
            "already paired a phone at home? the next time it connects on your wifi or VPN, it gets reach from anywhere automatically.".to_owned(),
        ]),
        Some("pending") => {
            let mut lines = vec![
                "private network is waiting to finish turning on and will retry automatically."
                    .to_owned(),
            ];
            if let Some(reason) = response.get("reason_code").and_then(Value::as_str) {
                lines.push(format!("reason: {reason}"));
            }
            lines.push("run `solstone call link private-link cancel` to cancel.".to_owned());
            stdout(lines)
        }
        Some("not_enabled") => stdout_line("cancelled."),
        _ => {
            let status = response.get("status").unwrap_or(&response);
            stdout(render_private_link_status(locale, status))
        }
    }
}

#[must_use]
pub fn private_link_cancel(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    if let Err(error) = parse_args_for(locale, ctx.args, &[], &[]) {
        return stderr(error, 1);
    }
    let response = match post_private_link(locale, ctx, "/app/network/private-link/cancel") {
        Ok(response) => response,
        Err(error) => return link_error(locale, error),
    };
    if truthy(response.get("cancelled")) {
        stdout_line("pending private network setup cancelled.")
    } else {
        stdout_line("no pending private network setup to cancel.")
    }
}

#[must_use]
pub fn private_link_disable(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let response = match post_private_link(locale, ctx, "/app/network/private-link/disable") {
        Ok(response) => response,
        Err(error) => {
            if error.reason_code() == Some("service_operation_failed") {
                return stderr(
                    MessageDetail::window("journal.window.network.private.link.disable.failed", [])
                        .render(locale),
                    1,
                );
            }
            return link_error(locale, error);
        }
    };
    let state = response
        .get("status")
        .and_then(Value::as_object)
        .and_then(|status| status.get("state"))
        .and_then(Value::as_str);
    if state == Some("not_enabled") {
        // "devices connect directly again" is false while the journal is
        // closed to devices on the network.
        let closed = request_json(
            locale,
            ctx,
            HttpMethod::Get,
            LOCAL_NETWORK_ROUTE,
            vec![],
            None,
        )
        .ok()
        .and_then(|body| {
            body.get("listening_on")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|listening| listening == "this_pc");
        return stdout_line(if closed {
            MessageDetail::window(
                "journal.window.network.private.link.disable.success.closed",
                [],
            )
            .render(locale)
        } else {
            MessageDetail::window("journal.window.network.private.link.disable.success", [])
                .render(locale)
        });
    }
    stderr(
        MessageDetail::window("journal.window.network.private.link.needs.repair", [])
            .render(locale),
        1,
    )
}

#[must_use]
pub fn private_link_status(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let status = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/private-link",
        vec![],
        None,
    ) {
        Ok(status) => status,
        Err(error) => return link_error(locale, error),
    };
    stdout(render_private_link_status(locale, &status))
}

#[must_use]
pub fn local_network_status(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &["--json"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 2),
    };
    match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        LOCAL_NETWORK_ROUTE,
        vec![],
        None,
    ) {
        Ok(body) => local_network_output(locale, &body, parsed.has_flag("--json"), false),
        Err(error) => link_error(locale, error),
    }
}

#[must_use]
pub fn local_network_open(ctx: CommandContext<'_>) -> CommandOutput {
    local_network_set(ctx, LOCAL_NETWORK_OPEN_ROUTE, true)
}

#[must_use]
pub fn local_network_close(ctx: CommandContext<'_>) -> CommandOutput {
    local_network_set(ctx, LOCAL_NETWORK_CLOSE_ROUTE, false)
}

fn local_network_set(ctx: CommandContext<'_>, route: &str, opening: bool) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &["--json"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 2),
    };
    match request_json(
        locale,
        ctx,
        HttpMethod::Post,
        route,
        vec![],
        Some(json!({})),
    ) {
        Ok(body) => local_network_output(locale, &body, parsed.has_flag("--json"), opening),
        Err(ClientError::Unreachable { .. }) => stderr(service_down_for(locale), 1),
        Err(error @ ClientError::LocalTargetUnavailable) => stderr(error.message_for(locale), 1),
        Err(error) if error.reason_code() == Some("agents_on_network") => stderr(
            MessageDetail::window("journal.window.network.local.network.agents.on", [])
                .render(locale),
            1,
        ),
        Err(_) => stderr(
            MessageDetail::window("journal.window.network.local.network.failed", []).render(locale),
            1,
        ),
    }
}

fn local_network_output(
    locale: &str,
    body: &Value,
    json_output: bool,
    opening: bool,
) -> CommandOutput {
    if json_output {
        return stdout_line(body.to_string());
    }
    // Agents on your network holds the door open only when the owner's own
    // choice is closed; an owner who chose open stays open after turning it off.
    if body.get("listening_on").and_then(Value::as_str) == Some("local_network")
        && body.get("source").and_then(Value::as_str) == Some("agents_on_network")
    {
        return stdout(vec![
            MessageDetail::window("journal.window.network.local.network.agents.on", [])
                .render(locale),
        ]);
    }
    let mut lines = vec![match body.get("listening_on").and_then(Value::as_str) {
        Some("local_network") => {
            render_for(locale, "journal.cli.client.network.local.network.open", &[])
        }
        Some("this_pc") => render_for(
            locale,
            "journal.cli.client.network.local.network.this.pc",
            &[],
        ),
        _ => MessageDetail::window("journal.window.network.local.network.not.reachable", [])
            .render(locale),
    }];
    if opening && truthy(body.get("windows_asks")) {
        lines.push(render_for(
            locale,
            "journal.cli.client.network.local.network.windows.asks",
            &[],
        ));
    }
    stdout(lines)
}

#[must_use]
pub fn status(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let state = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/status",
        vec![],
        None,
    ) {
        Ok(state) => state,
        Err(error) => return link_error(locale, error),
    };
    let private_link = match request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/private-link",
        vec![],
        None,
    ) {
        Ok(private_link) => private_link,
        Err(error) => return link_error(locale, error),
    };
    let devices = match devices(locale, ctx) {
        Ok(devices) => devices,
        Err(error) => return link_error(locale, error),
    };
    let mut lines = Vec::new();
    if let Some(instance_id) = state
        .get("instance_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        let mark = match crate::mark_text::mark_from_jid(instance_id) {
            Ok(mark) => mark,
            Err(_) => {
                return stderr(
                    render_for(locale, "journal.cli.client.network.mark.unavailable", &[]),
                    1,
                );
            }
        };
        let spec = mark.to_render_spec();
        let spoken = crate::mark_text::spoken_mark(&spec);
        lines.push(spoken);
        lines.push(display_for(
            locale,
            "journal.cli.client.network.journal.id",
            [("id", &instance_id)],
        ));
    } else {
        lines.push(absent_instance_id_line(ctx));
    }
    lines.push(match state.get("relay_url") {
        None | Some(Value::Null) => render_for(
            locale,
            "journal.cli.client.network.status.relay.absent",
            &[],
        ),
        Some(value) => {
            let url = value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| value.to_string());
            display_for(
                locale,
                "journal.cli.client.network.status.relay",
                [("url", &url)],
            )
        }
    });
    lines.push(if truthy(state.get("enrolled")) {
        render_for(locale, "journal.cli.client.network.status.enrolled", &[])
    } else {
        render_for(locale, "journal.cli.client.network.status.unenrolled", &[])
    });
    let posture = if private_link.get("posture").and_then(Value::as_str) == Some("spl") {
        render_for(locale, "journal.cli.client.network.reach.private", &[])
    } else {
        render_for(locale, "journal.cli.client.network.reach.direct", &[])
    };
    lines.push(posture);
    lines.push(
        match private_link
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("")
        {
            "enabled" => render_for(
                locale,
                "journal.cli.client.network.status.network.enabled",
                &[],
            ),
            "not_enabled" => render_for(
                locale,
                "journal.cli.client.network.status.network.not.enabled",
                &[],
            ),
            "inconsistent" => render_for(
                locale,
                "journal.cli.client.network.status.network.inconsistent",
                &[],
            ),
            "" => render_for(
                locale,
                "journal.cli.client.network.status.network.unknown",
                &[],
            ),
            other => display_for(
                locale,
                "journal.cli.client.network.status.network.other",
                [("state", &other)],
            ),
        },
    );
    lines.push(display_for(
        locale,
        "journal.cli.client.network.devices.total",
        [("total", &devices.len())],
    ));
    lines.push(render_for(
        locale,
        "journal.cli.client.network.listen.state",
        &[],
    ));
    stdout(lines)
}

/// The status route gives no instance id both before a mark is locked in and
/// when the link state can't be read. The identity route tells the two apart.
fn absent_instance_id_line(ctx: CommandContext<'_>) -> String {
    let locale = ctx.human_locale();
    let identity = request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/identity",
        vec![],
        None,
    );
    let no_identity_yet =
        identity.is_ok_and(|body| body.get("availability").and_then(Value::as_str) == Some("none"));
    if no_identity_yet {
        render_for(locale, "journal.cli.client.network.mark.none", &[])
    } else {
        render_for(locale, "journal.cli.client.network.mark.unavailable", &[])
    }
}

#[must_use]
pub fn unpair(ctx: CommandContext<'_>) -> CommandOutput {
    let locale = ctx.human_locale();
    let parsed = match parse_args_for(locale, ctx.args, &[], &[]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(target) = parsed.positionals.first() else {
        return stderr(
            display_for(
                locale,
                "journal.cli.client.missing.argument",
                [("argument", &"TARGET")],
            ),
            1,
        );
    };
    let payload = if target.starts_with("sha256:") {
        json!({"fingerprint": target})
    } else {
        json!({"device_label": target})
    };
    match request_json(
        locale,
        ctx,
        HttpMethod::Post,
        "/app/network/unpair",
        vec![],
        Some(payload),
    ) {
        Ok(_) => stdout_line(render_for(
            locale,
            "journal.cli.client.network.unpaired",
            &[],
        )),
        Err(error) => {
            if error.reason_code() == Some("paired_device_not_found") {
                let message = if target.starts_with("sha256:") {
                    display_for(
                        locale,
                        "journal.cli.client.network.device.fingerprint.absent",
                        [("fingerprint", &target)],
                    )
                } else {
                    display_for(
                        locale,
                        "journal.cli.client.network.device.label.absent",
                        [("label", &python_repr(target))],
                    )
                };
                return CommandOutput {
                    stdout: format!("{message}\n"),
                    stderr: String::new(),
                    exit: 1,
                };
            }
            if let Some(promoted) = promote_invalid_state_detail(&error) {
                return link_error(locale, promoted);
            }
            link_error(locale, error)
        }
    }
}

#[must_use]
pub fn set_label(ctx: CommandContext<'_>) -> CommandOutput {
    let options: &[&str] = &["--label"];
    let locale = ctx.human_locale_with_options(options);
    let parsed = match parse_args_for(locale, ctx.args, options, &["--clear"]) {
        Ok(parsed) => parsed,
        Err(error) => return stderr(error, 1),
    };
    let Some(cid) = parsed.positionals.first() else {
        return stderr(
            display_for(
                locale,
                "journal.cli.client.missing.argument",
                [("argument", &"CID")],
            ),
            1,
        );
    };
    let has_label = parsed.value("--label").is_some();
    let has_clear = parsed.has_flag("--clear");
    if has_label == has_clear {
        return stderr(
            render_for(locale, "journal.cli.client.network.label.options", &[]),
            1,
        );
    }
    let label_value = if has_clear {
        Value::Null
    } else {
        match parsed.value("--label") {
            Some(label) if !label.trim().is_empty() => Value::String(label.to_string()),
            _ => Value::Null,
        }
    };
    let payload = json!({"label": label_value});
    let route = format!("/app/network/api/clients/{cid}/label");
    match request_json(
        locale,
        ctx,
        HttpMethod::Patch,
        &route,
        vec![],
        Some(payload),
    ) {
        Ok(response) => stdout_line(match response.get("owner_label").and_then(Value::as_str) {
            Some(label) => display_for(
                locale,
                "journal.cli.client.network.device.label.set",
                [("label", &label)],
            ),
            None => render_for(
                locale,
                "journal.cli.client.network.device.label.cleared",
                &[],
            ),
        }),
        Err(error) => link_error(locale, error),
    }
}

fn devices(locale: &str, ctx: CommandContext<'_>) -> Result<Vec<Value>, ClientError> {
    let body = request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/devices",
        vec![],
        None,
    )?;
    Ok(devices_from_body(&body))
}

fn devices_from_body(body: &Value) -> Vec<Value> {
    body.get("devices")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn append_device_section(
    ctx: CommandContext<'_>,
    lines: &mut Vec<String>,
    heading: &str,
    devices: &[Value],
) {
    let locale = ctx.human_locale();
    if devices.is_empty() {
        return;
    }
    if !lines.is_empty() {
        lines.push(String::new());
    }
    lines.push(heading.to_string());
    for device in devices {
        let label = display_label(device);
        lines.push(display_for(
            locale,
            "journal.cli.client.network.devices.seen",
            [
                ("label", &label),
                ("added", &relative_time_field(ctx, device, "paired_at")),
                ("seen", &relative_time_field(ctx, device, "last_seen_at")),
                ("fingerprint", &string_field(device, "fingerprint_short")),
            ],
        ));
    }
}

fn post_private_link(
    locale: &str,
    ctx: CommandContext<'_>,
    path: &str,
) -> Result<Value, ClientError> {
    match request_json(locale, ctx, HttpMethod::Post, path, vec![], None) {
        Ok(response) => Ok(response),
        Err(error) => {
            if let Some(promoted) = promote_invalid_state_detail(&error) {
                return Err(promoted);
            }
            if error.reason_code() == Some("service_busy") {
                return Err(ClientError::ReasonRejected {
                    status: error.status().unwrap_or(503),
                    error: error.detail().map_or_else(
                        || {
                            MessageDetail::window("journal.window.network.operation.busy", [])
                                .render(locale)
                        },
                        str::to_owned,
                    ),
                    reason_code: error.reason_code().map(str::to_string),
                    detail: error.detail().map(str::to_string),
                    payload: Box::new(Value::Null),
                });
            }
            Err(error)
        }
    }
}

fn promote_invalid_state_detail(error: &ClientError) -> Option<ClientError> {
    if error.reason_code() != Some("invalid_operation_for_state") || error.detail().is_none() {
        return None;
    }
    Some(ClientError::ReasonRejected {
        status: error.status().unwrap_or(400),
        error: error.detail().unwrap_or(error.message()).to_string(),
        reason_code: error.reason_code().map(str::to_string),
        detail: error.detail().map(str::to_string),
        payload: Box::new(Value::Null),
    })
}

fn poll_private_link_until_terminal(
    locale: &str,
    ctx: CommandContext<'_>,
    wait_seconds: f64,
    poll_interval: f64,
) -> Result<(Value, Option<String>, Option<String>), ClientError> {
    let deadline = monotonic_seconds(ctx) + wait_seconds.max(0.0);
    let interval = poll_interval.max(0.0);
    loop {
        let status = request_json(
            locale,
            ctx,
            HttpMethod::Get,
            "/app/network/api/private-link",
            vec![],
            None,
        )?;
        let operation = status.get("operation").and_then(Value::as_object);
        let Some(operation) = operation else {
            return Ok((status, None, None));
        };
        let phase = operation
            .get("phase")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if PRIVATE_LINK_TERMINAL_PHASES.contains(&phase.as_str()) {
            let guidance = operation
                .get("guidance")
                .and_then(Value::as_str)
                .map(str::to_string);
            return Ok((status, Some(phase), guidance));
        }
        if monotonic_seconds(ctx) >= deadline {
            return Ok((
                status,
                Some("timeout".to_string()),
                Some(MessageDetail::window("journal.window.network.window.explanation.timed.out.waiting.for.your.private", []).render(locale)),
            ));
        }
        if interval > 0.0 {
            sleep(ctx, Duration::from_secs_f64(interval));
        }
    }
}

fn private_link_terminal_output(
    locale: &str,
    mut out: String,
    status: &Value,
    phase: Option<String>,
    guidance: Option<String>,
) -> CommandOutput {
    match phase.as_deref() {
        Some("enabled") => {
            push_line(
                &mut out,
                MessageDetail::window("journal.window.network.private.link.setup.success", [])
                    .render(locale),
            );
            CommandOutput::success(out)
        }
        Some(phase @ ("subscribing" | "needs_subscription")) => {
            push_line(
                &mut out,
                if phase == "subscribing" {
                    render_for(
                        locale,
                        "journal.cli.client.network.private.link.subscribing",
                        &[],
                    )
                } else {
                    render_for(
                        locale,
                        "journal.cli.client.network.private.link.needs.subscription",
                        &[],
                    )
                },
            );
            if let Some(url) = status
                .get("operation")
                .and_then(Value::as_object)
                .and_then(|operation| operation.get("subscribe_url"))
                .and_then(Value::as_str)
            {
                push_line(&mut out, url);
            }
            CommandOutput::success(out)
        }
        Some("revoked" | "error" | "timeout") => {
            let mut stderr_value = String::new();
            push_line(
                &mut stderr_value,
                MessageDetail::window("journal.window.network.private.link.setup.failed", [])
                    .render(locale),
            );
            if let Some(guidance) = guidance {
                push_line(&mut stderr_value, guidance);
            }
            CommandOutput {
                stdout: out,
                stderr: stderr_value,
                exit: 1,
            }
        }
        _ => {
            for line in render_private_link_status(locale, status) {
                push_line(&mut out, line);
            }
            CommandOutput::success(out)
        }
    }
}

fn render_private_link_status(locale: &str, status: &Value) -> Vec<String> {
    let posture = if status.get("posture").and_then(Value::as_str) == Some("spl") {
        render_for(locale, "journal.cli.client.network.posture.private", &[])
    } else {
        render_for(locale, "journal.cli.client.network.posture.direct", &[])
    };
    let mut lines = vec![
        posture,
        match status.get("state").and_then(Value::as_str).unwrap_or("") {
            "enabled" => render_for(
                locale,
                "journal.cli.client.network.private.state.enabled",
                &[],
            ),
            "not_enabled" => render_for(
                locale,
                "journal.cli.client.network.private.state.not.enabled",
                &[],
            ),
            "inconsistent" => render_for(
                locale,
                "journal.cli.client.network.private.state.inconsistent",
                &[],
            ),
            "" => render_for(
                locale,
                "journal.cli.client.network.private.state.unknown",
                &[],
            ),
            other => display_for(
                locale,
                "journal.cli.client.network.private.state.other",
                [("state", &other)],
            ),
        },
        if truthy(status.get("enrolled")) {
            render_for(locale, "journal.cli.client.network.private.enrolled", &[])
        } else {
            render_for(locale, "journal.cli.client.network.private.unenrolled", &[])
        },
    ];
    if status.get("state").and_then(Value::as_str) == Some("enabled")
        && let Some(relay_url) = status.get("relay_url").and_then(Value::as_str)
    {
        lines.push(display_for(
            locale,
            "journal.cli.client.network.relay.url",
            [("url", &relay_url)],
        ));
    }
    if let Some(operation) = status.get("operation").and_then(Value::as_object) {
        if let Some(phase) = operation.get("phase").and_then(Value::as_str)
            && !phase.is_empty()
        {
            lines.push(display_for(
                locale,
                "journal.cli.client.network.operation",
                [("phase", &phase)],
            ));
        }
        if let Some(guidance) = operation.get("guidance").and_then(Value::as_str)
            && !guidance.is_empty()
        {
            lines.push(guidance.to_string());
        }
    }
    lines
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

fn stdout(lines: Vec<String>) -> CommandOutput {
    CommandOutput::success(format!("{}\n", lines.join("\n")))
}

fn stdout_line(value: impl AsRef<str>) -> CommandOutput {
    CommandOutput::success(format!("{}\n", value.as_ref()))
}

fn stderr(value: impl AsRef<str>, exit: i32) -> CommandOutput {
    CommandOutput::failure(format!("{}\n", value.as_ref()), exit)
}

fn link_error(locale: &str, error: ClientError) -> CommandOutput {
    match error {
        ClientError::Unreachable { .. } => stderr(service_down_for(locale), 1),
        _ => stderr(error.message_for(locale), 1),
    }
}

fn link_error_preserving_stdout(
    locale: &str,
    stdout: String,
    error: ClientError,
    exit: i32,
) -> CommandOutput {
    let stderr = match error {
        ClientError::Unreachable { .. } => format!("{}\n", service_down_for(locale)),
        _ => format!("{}\n", error.message_for(locale)),
    };
    CommandOutput {
        stdout,
        stderr,
        exit,
    }
}

fn push_line(out: &mut String, value: impl AsRef<str>) {
    out.push_str(value.as_ref());
    out.push('\n');
}

fn string_field(object: &Value, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn string_field_value(object: &Value, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn display_label(device: &Value) -> String {
    let display = string_field(device, "display_label");
    if display.is_empty() {
        string_field(device, "device_label")
    } else {
        display
    }
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(value)) => *value,
        Some(Value::Null) | None => false,
        Some(Value::Number(number)) => number.as_i64().is_some_and(|value| value != 0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(value)) => !value.is_empty(),
        Some(Value::Object(value)) => !value.is_empty(),
    }
}

fn relative_time_field(ctx: CommandContext<'_>, object: &Value, key: &str) -> String {
    let Some(value) = object.get(key).and_then(Value::as_str) else {
        return MessageDetail::window("journal.window.network.delivery.checkin.never", [])
            .render(ctx.human_locale());
    };
    if value.is_empty() {
        return MessageDetail::window("journal.window.network.delivery.checkin.never", [])
            .render(ctx.human_locale());
    }
    let Some(then) = DateTime::strptime("%Y-%m-%dT%H:%M:%SZ", value)
        .ok()
        .and_then(|wall| Offset::UTC.to_timestamp(wall).ok())
    else {
        return value.to_string();
    };
    let now = Timestamp::try_from(clock_now(ctx)).expect("the clock is within the supported range");
    let seconds = (now.as_second() - then.as_second()).max(0);
    let days = seconds / 86400;
    let (id, count) = if seconds < 60 {
        ("journal.cli.client.network.time.second", seconds)
    } else if seconds < 3600 {
        ("journal.cli.client.network.time.minute", seconds / 60)
    } else if seconds < 86400 {
        ("journal.cli.client.network.time.hour", seconds / 3600)
    } else if days < 7 {
        ("journal.cli.client.network.time.day", days)
    } else if days < 28 {
        ("journal.cli.client.network.time.week", days / 7)
    } else {
        ("journal.cli.client.network.time.month", (days / 30).max(1))
    };
    render_for(
        ctx.human_locale(),
        id,
        &[("quantity", CopyValue::Cardinal(count))],
    )
}

fn clock_now(ctx: CommandContext<'_>) -> SystemTime {
    ctx.clock.map_or_else(SystemTime::now, |clock| clock.now())
}

fn wall_seconds(ctx: CommandContext<'_>) -> f64 {
    clock_now(ctx)
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs_f64()
}

fn monotonic_seconds(ctx: CommandContext<'_>) -> f64 {
    ctx.clock
        .map(|clock| clock.monotonic())
        .unwrap_or(Duration::ZERO)
        .as_secs_f64()
}

fn sleep(ctx: CommandContext<'_>, duration: Duration) {
    if let Some(clock) = ctx.clock {
        clock.sleep(duration);
    } else {
        std::thread::sleep(duration);
    }
}

fn shlex_join(values: &[String]) -> String {
    values
        .iter()
        .map(|value| shell_quote(value))
        .collect::<Vec<_>>()
        .join(" ")
}

fn shell_quote(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|byte| matches!(byte, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'@' | b'%' | b'+' | b'=' | b':' | b',' | b'.' | b'/' | b'-'))
    {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

fn mark_detail(value: &Value) -> Option<String> {
    let picture = |icon: &Value| -> Option<String> {
        let angle = icon["rot"].as_u64()?;
        let color = icon["color"]["name"].as_str()?;
        let name = icon["name"].as_str()?;
        Some(format!("{color} {name} {angle}°"))
    };
    Some(format!(
        "{} · {} · {} · {}",
        picture(&value["icon1"])?,
        picture(&value["icon2"])?,
        value["words"][0].as_str()?,
        value["words"][1].as_str()?
    ))
}

/// Best-effort canonical spoken mark for an active pairing session.
///
/// Never hides an already-minted `pair-link:` when identity lookup fails or is malformed;
/// distinguishes uncommitted (`availability == "none"`) from unreadable honestly.
fn pair_identity_mark_line(locale: &str, ctx: CommandContext<'_>) -> String {
    let Ok(body) = request_json(
        locale,
        ctx,
        HttpMethod::Get,
        "/app/network/api/identity",
        vec![],
        None,
    ) else {
        return render_for(locale, "journal.cli.client.network.mark.unavailable", &[]);
    };
    if let Some(spoken) = body
        .get("mark")
        .and_then(crate::mark_text::spoken_mark_from_render_value)
    {
        let line = display_for(
            locale,
            "journal.cli.client.network.pair.mark",
            [("mark", &spoken)],
        );
        return match mark_detail(&body["mark"]) {
            Some(details) => format!("{line}\n{details}"),
            None => line,
        };
    }
    let availability = body.get("availability").and_then(Value::as_str);
    if availability == Some("none") {
        return render_for(locale, "journal.cli.client.network.mark.none", &[]);
    }
    if availability != Some("unavailable")
        && let Some(instance_id) = body
            .get("instance_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty())
        && let Ok(mark) = crate::mark_text::mark_from_jid(instance_id)
    {
        let spoken = crate::mark_text::spoken_mark(&mark.to_render_spec());
        return display_for(
            locale,
            "journal.cli.client.network.pair.mark",
            [("mark", &spoken)],
        );
    }
    render_for(locale, "journal.cli.client.network.mark.unavailable", &[])
}

fn python_repr(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
}

#[cfg(test)]
mod pair_and_status_tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use serde_json::json;

    use super::*;
    use crate::command::{StdoutFlushSink, with_stdout_flush_sink};
    use crate::mark_text::{
        MARK_UNAVAILABLE_LINE, NO_IDENTITY_YET_LINE, mark_from_jid, spoken_mark,
    };
    use crate::seam::{Clock, ExpectedHttpCall, ScriptedHttpTransport};
    use crate::transport::HttpResponse;

    const JID: &str = "01234567-89ab-8cde-8f01-23456789abcd";
    const SAMPLE_LINK: &str =
        "solstone://pair?n=nonce123&fp=sha256:abcdef0123456789&h=192.168.1.42:7657";

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        Flushed(String),
        Slept(Duration),
    }

    struct RecordingSink {
        events: Rc<RefCell<Vec<Event>>>,
    }

    impl StdoutFlushSink for RecordingSink {
        fn flush_stdout(&self, chunk: &str) {
            self.events
                .borrow_mut()
                .push(Event::Flushed(chunk.to_owned()));
        }
    }

    struct AdvancingClock {
        now_secs: RefCell<u64>,
        events: Rc<RefCell<Vec<Event>>>,
    }

    impl Clock for AdvancingClock {
        fn now(&self) -> SystemTime {
            UNIX_EPOCH + Duration::from_secs(*self.now_secs.borrow())
        }

        fn monotonic(&self) -> Duration {
            Duration::from_secs(*self.now_secs.borrow())
        }

        fn sleep(&self, duration: Duration) {
            self.events.borrow_mut().push(Event::Slept(duration));
            *self.now_secs.borrow_mut() += duration.as_secs().max(1);
        }
    }

    fn ok_json(body: Value) -> HttpResponse {
        HttpResponse {
            status: 200,
            headers: vec![],
            body: body.to_string().into_bytes(),
            policy: TimeoutPolicy::Api,
        }
    }

    fn pair_start_call() -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/network/pair-start".to_owned(),
                params: vec![],
                json: Some(json!({"device_label": ""})),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(json!({
                "nonce": "nonce123",
                "pair_link": SAMPLE_LINK,
                "ca_fingerprint": "abcdef0123456789"
            }))),
        }
    }

    fn identity_call(status: u16, body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/identity".to_owned(),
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

    fn devices_call(devices: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/devices".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(json!({"devices": devices}))),
        }
    }

    fn ctx<'a>(
        args: &'a [String],
        env: &'a BTreeMap<String, String>,
        transport: &'a ScriptedHttpTransport,
        clock: Option<&'a dyn Clock>,
    ) -> CommandContext<'a> {
        CommandContext {
            args,
            env,
            stdin: "".into(),
            transport,
            clock,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
            link_pairing: None,
            link_serve: None,
            link_status_probe: None,
        }
    }

    #[test]
    fn pair_emits_unstyled_pair_link_canonical_mark_and_qr_modes() {
        let spec = mark_from_jid(JID).expect("mark").to_render_spec();
        let spoken = spoken_mark(&spec);
        let env = BTreeMap::new();

        // Default half-block QR + canonical mark.
        let t_default = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(
                200,
                json!({"committed": true, "availability": "ready", "instance_id": JID, "mark": spec}),
            ),
        ]);
        let args_default = vec!["--no-wait".to_owned()];
        let out = pair(ctx(&args_default, &env, &t_default, None));
        assert_eq!(out.exit, 0);
        let first_line = out.stdout.lines().next().expect("pair-link line");
        assert_eq!(first_line, format!("pair-link: {SAMPLE_LINK}"));
        assert!(!first_line.contains('\x1b'));
        assert!(out.stdout.contains(&spoken), "{}", out.stdout);
        assert!(out.stdout.contains(&format!("{}° ·", spec.icon1.rot)));
        assert!(out.stdout.contains(&spec.icon2.name));
        assert!(
            out.stdout.contains('█') || out.stdout.contains('▀'),
            "{}",
            out.stdout
        );
        t_default.assert_done();

        // ASCII QR mode.
        let t_ascii = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(
                200,
                json!({"committed": false, "availability": "none", "mark": null}),
            ),
        ]);
        let args_ascii = vec!["--no-wait".to_owned(), "--qr-ascii".to_owned()];
        let out_ascii = pair(ctx(&args_ascii, &env, &t_ascii, None));
        assert_eq!(out_ascii.exit, 0);
        assert!(out_ascii.stdout.contains(NO_IDENTITY_YET_LINE));
        assert!(out_ascii.stdout.contains("##"));
        assert!(!out_ascii.stdout.contains('█'));
        t_ascii.assert_done();

        // --no-qr wins over --qr-ascii, and identity HTTP 500 still prints minted pair-link.
        let t_no_qr = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(500, json!({"error": "corrupt"})),
        ]);
        let args_no_qr = vec![
            "--no-wait".to_owned(),
            "--no-qr".to_owned(),
            "--qr-ascii".to_owned(),
        ];
        let out_no_qr = pair(ctx(&args_no_qr, &env, &t_no_qr, None));
        assert_eq!(out_no_qr.exit, 0);
        assert!(
            out_no_qr
                .stdout
                .lines()
                .any(|l| l == format!("pair-link: {SAMPLE_LINK}"))
        );
        assert!(out_no_qr.stdout.contains(MARK_UNAVAILABLE_LINE));
        assert!(!out_no_qr.stdout.contains("##"));
        assert!(!out_no_qr.stdout.contains('█'));
        t_no_qr.assert_done();
    }

    #[test]
    fn pair_flushes_link_mark_and_qr_before_wait_loop_without_duplicating_on_success_error_or_timeout()
     {
        let spec = mark_from_jid(JID).expect("mark").to_render_spec();
        let spoken = spoken_mark(&spec);
        let env = BTreeMap::new();

        // 1. Success path: flush happens before sleep, returned stdout has only tail.
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::new(RecordingSink {
            events: Rc::clone(&events),
        });
        let clock = AdvancingClock {
            now_secs: RefCell::new(1_000),
            events: Rc::clone(&events),
        };
        let t_ok = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(
                200,
                json!({"committed": true, "availability": "ready", "instance_id": JID, "mark": spec}),
            ),
            devices_call(json!([])),
            devices_call(json!([{
                "fingerprint": "sha256:newdev",
                "device_label": "Phone",
                "paired_at": "2026-12-05T00:00:00Z"
            }])),
        ]);
        let args_wait = vec!["--timeout".to_owned(), "5".to_owned()];
        let out = with_stdout_flush_sink(true, sink, || {
            pair(ctx(&args_wait, &env, &t_ok, Some(&clock)))
        });
        assert_eq!(out.exit, 0);
        let recorded = events.borrow();
        assert!(recorded.len() >= 2, "{recorded:?}");
        let Event::Flushed(ref flushed) = recorded[0] else {
            panic!("expected Flushed first, got {recorded:?}");
        };
        assert_eq!(
            flushed.lines().next(),
            Some(format!("pair-link: {SAMPLE_LINK}").as_str())
        );
        assert!(flushed.contains(&spoken), "{flushed}");
        assert!(
            flushed.contains("\x1b[30;47m"),
            "TTY should emit black-on-white SGR"
        );
        assert!(matches!(recorded[1], Event::Slept(_)), "{recorded:?}");
        assert!(
            !out.stdout.contains("pair-link:"),
            "must not duplicate flushed header: {}",
            out.stdout
        );
        assert!(out.stdout.contains("Phone"), "{}", out.stdout);
        t_ok.assert_done();

        // 2. Poll error path: returned stdout must not duplicate flushed header.
        let err_events = Rc::new(RefCell::new(Vec::new()));
        let err_sink = Rc::new(RecordingSink {
            events: Rc::clone(&err_events),
        });
        let t_err = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(200, json!({"committed": false, "availability": "none"})),
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Get,
                    path: "/app/network/api/devices".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Err(ClientError::unreachable("dropped".to_owned())),
            },
        ]);
        let out_err = with_stdout_flush_sink(false, err_sink, || {
            pair(ctx(&args_wait, &env, &t_err, None))
        });
        assert_eq!(out_err.exit, 1);
        assert!(!out_err.stdout.contains("pair-link:"), "{}", out_err.stdout);
        assert_eq!(err_events.borrow().len(), 1);
        t_err.assert_done();

        // 3. Timeout path (exit 2): returned stdout has only timeout line.
        let to_events = Rc::new(RefCell::new(Vec::new()));
        let to_sink = Rc::new(RecordingSink {
            events: Rc::clone(&to_events),
        });
        let to_clock = AdvancingClock {
            now_secs: RefCell::new(2_000),
            events: Rc::clone(&to_events),
        };
        let t_to = ScriptedHttpTransport::new(vec![
            pair_start_call(),
            identity_call(200, json!({"committed": false, "availability": "none"})),
            devices_call(json!([])),
        ]);
        let args_zero = vec!["--timeout".to_owned(), "0".to_owned()];
        let out_to = with_stdout_flush_sink(false, to_sink, || {
            pair(ctx(&args_zero, &env, &t_to, Some(&to_clock)))
        });
        assert_eq!(out_to.exit, 2);
        assert!(!out_to.stdout.contains("pair-link:"), "{}", out_to.stdout);
        assert_eq!(to_events.borrow().len(), 1);
        t_to.assert_done();
    }

    #[test]
    fn status_emits_canonical_mark_and_distinguishes_uncommitted_unreadable_and_not_set_up() {
        let spec = mark_from_jid(JID).expect("mark").to_render_spec();
        let spoken = spoken_mark(&spec);
        let env = BTreeMap::new();
        let empty_args: Vec<String> = vec![];

        let status_call = |body: Value| ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/status".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(body)),
        };
        let private_link_call = || ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/private-link".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(json!({
                "posture": "direct",
                "state": "not_enabled"
            }))),
        };

        let t_committed = ScriptedHttpTransport::new(vec![
            status_call(json!({
                "instance_id": JID,
                "enrolled": false,
                "relay_url": null
            })),
            private_link_call(),
            devices_call(json!([])),
        ]);
        let out = status(ctx(&empty_args, &env, &t_committed, None));
        assert_eq!(out.exit, 0);
        assert!(out.stdout.contains(&spoken), "{}", out.stdout);
        t_committed.assert_done();

        let t_uncommitted = ScriptedHttpTransport::new(vec![
            status_call(json!({ "instance_id": null, "enrolled": false })),
            private_link_call(),
            devices_call(json!([])),
            identity_call(200, json!({"committed": false, "availability": "none"})),
        ]);
        let out_none = status(ctx(&empty_args, &env, &t_uncommitted, None));
        assert_eq!(out_none.exit, 0);
        assert!(out_none.stdout.contains(NO_IDENTITY_YET_LINE));
        t_uncommitted.assert_done();

        let t_unreadable = ScriptedHttpTransport::new(vec![
            status_call(json!({ "instance_id": null, "enrolled": false })),
            private_link_call(),
            devices_call(json!([])),
            identity_call(
                200,
                json!({"committed": true, "availability": "unavailable"}),
            ),
        ]);
        let out_unavail = status(ctx(&empty_args, &env, &t_unreadable, None));
        assert_eq!(out_unavail.exit, 0);
        assert!(out_unavail.stdout.contains(MARK_UNAVAILABLE_LINE));
        t_unreadable.assert_done();

        let t_not_set_up = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/status".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 302,
                headers: vec![("Location".to_owned(), "/init".to_owned())],
                body: vec![],
                policy: TimeoutPolicy::Api,
            }),
        }]);
        let out_redirect = status(ctx(&empty_args, &env, &t_not_set_up, None));
        assert_ne!(out_redirect.exit, 0);
        t_not_set_up.assert_done();
    }

    #[test]
    fn unpair_operates_over_local_transport_for_last_device_and_zero_paired_devices() {
        let env = BTreeMap::new();
        let target_fp = vec!["sha256:lastdev".to_owned()];
        let t_ok = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/network/unpair".to_owned(),
                params: vec![],
                json: Some(json!({"fingerprint": "sha256:lastdev"})),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(json!({"unpaired": true}))),
        }]);
        let out_ok = unpair(ctx(&target_fp, &env, &t_ok, None));
        assert_eq!(out_ok.exit, 0);
        t_ok.assert_done();

        let target_label = vec!["Phone".to_owned()];
        let t_empty = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/network/unpair".to_owned(),
                params: vec![],
                json: Some(json!({"device_label": "Phone"})),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(HttpResponse {
                status: 404,
                headers: vec![],
                body: json!({
                    "error": "paired device not found",
                    "reason_code": "paired_device_not_found"
                })
                .to_string()
                .into_bytes(),
                policy: TimeoutPolicy::Api,
            }),
        }]);
        let out_empty = unpair(ctx(&target_label, &env, &t_empty, None));
        assert_eq!(out_empty.exit, 1);
        t_empty.assert_done();
    }

    #[test]
    fn local_network_open_and_close_distinguish_stopped_unverifiable_and_generic_errors() {
        let env = BTreeMap::new();
        let empty_args: Vec<String> = vec![];
        let locale = solstone_core_cli_copy::ENGLISH;
        let generic_msg =
            MessageDetail::window("journal.window.network.local.network.failed", []).render(locale);
        let target_msg = ClientError::LocalTargetUnavailable.message_for(locale);
        let stopped_msg = service_down_for(locale);

        for (handler, route) in [
            (
                local_network_open as fn(CommandContext<'_>) -> CommandOutput,
                LOCAL_NETWORK_OPEN_ROUTE,
            ),
            (
                local_network_close as fn(CommandContext<'_>) -> CommandOutput,
                LOCAL_NETWORK_CLOSE_ROUTE,
            ),
        ] {
            let expected_req = || ApiRequest {
                method: HttpMethod::Post,
                path: route.to_owned(),
                params: vec![],
                json: Some(json!({})),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            };

            let t_stopped = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: expected_req(),
                result: Err(ClientError::unreachable(None)),
            }]);
            let out_stopped = handler(ctx(&empty_args, &env, &t_stopped, None));
            assert_eq!(out_stopped.exit, 1);
            assert_eq!(out_stopped.stderr, format!("{stopped_msg}\n"));
            t_stopped.assert_done();

            let t_target = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: expected_req(),
                result: Err(ClientError::LocalTargetUnavailable),
            }]);
            let out_target = handler(ctx(&empty_args, &env, &t_target, None));
            assert_eq!(out_target.exit, 1);
            assert_eq!(out_target.stderr, format!("{target_msg}\n"));
            t_target.assert_done();

            let t_generic = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
                expected: expected_req(),
                result: Err(ClientError::UnreadableServerError { status: Some(500) }),
            }]);
            let out_generic = handler(ctx(&empty_args, &env, &t_generic, None));
            assert_eq!(out_generic.exit, 1);
            assert_eq!(out_generic.stderr, format!("{generic_msg}\n"));
            t_generic.assert_done();
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum ConfirmEvent {
        PromptWritten,
        PromptFlushed,
        ReadLine,
    }

    struct ScriptedConfirm {
        is_tty: bool,
        reply: Option<String>,
        events: Rc<RefCell<Vec<ConfirmEvent>>>,
    }

    impl InteractiveConfirmSeam for ScriptedConfirm {
        fn stdin_is_tty(&self) -> bool {
            self.is_tty
        }

        fn write_prompt(&self, text: &str) {
            assert!(!text.is_empty());
            self.events.borrow_mut().push(ConfirmEvent::PromptWritten);
        }

        fn flush_prompt(&self) {
            self.events.borrow_mut().push(ConfirmEvent::PromptFlushed);
        }

        fn read_line(&self) -> std::io::Result<Option<String>> {
            self.events.borrow_mut().push(ConfirmEvent::ReadLine);
            Ok(self.reply.clone())
        }
    }

    fn network_state_call(body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/state".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(body)),
        }
    }

    #[test]
    fn private_link_setup_is_not_sent_with_a_poll_interval_that_never_waits() {
        let env = BTreeMap::new();
        for interval in ["0", "0.0", "-1", "-0", "nan", "inf", "1e300"] {
            let args = ["--poll-interval".to_owned(), interval.to_owned()];
            let transport = ScriptedHttpTransport::new(vec![]);
            let output = private_link_setup(ctx(&args, &env, &transport, None));
            assert_eq!(output.exit, 1, "{interval}");
            assert_eq!(output.stdout, "", "{interval}");
            assert_ne!(output.stderr, "", "{interval}");
            transport.assert_done();
        }

        let args = ["--poll-interval".to_owned(), "0.5".to_owned()];
        let seam = Rc::new(ScriptedConfirm {
            is_tty: false,
            reply: None,
            events: Rc::default(),
        });
        let state = network_state_call(json!({"free_private_network": true}));
        let transport = ScriptedHttpTransport::new(vec![state]);
        let output = with_interactive_confirm_seam(seam, || {
            private_link_setup(ctx(&args, &env, &transport, None))
        });
        assert_eq!(output.exit, 1);
        transport.assert_done();
    }

    #[test]
    fn free_private_link_setup_rejects_non_tty_without_calling_enable() {
        let env = BTreeMap::new();
        let empty_args: Vec<String> = vec![];
        let events = Rc::new(RefCell::new(Vec::new()));
        let seam = Rc::new(ScriptedConfirm {
            is_tty: false,
            reply: Some("y\n".to_owned()),
            events: Rc::clone(&events),
        });
        let transport = ScriptedHttpTransport::new(vec![network_state_call(json!({
            "posture": "direct",
            "free_private_network": true,
        }))]);
        let out = with_interactive_confirm_seam(seam, || {
            private_link_setup(ctx(&empty_args, &env, &transport, None))
        });
        assert_eq!(out.exit, 1);
        assert!(!out.stderr.is_empty());
        assert!(events.borrow().is_empty());
        transport.assert_done();

        // State fetch failure must fail immediately and never fall through to enable.
        let fail_transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/app/network/api/state".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Err(ClientError::unreachable(None)),
        }]);
        let out_err = private_link_setup(ctx(&empty_args, &env, &fail_transport, None));
        assert_eq!(out_err.exit, 1);
        fail_transport.assert_done();
    }

    #[test]
    fn free_private_link_setup_flushes_prompt_before_reading_and_honors_decline_or_confirm() {
        let env = BTreeMap::new();
        let empty_args: Vec<String> = vec![];

        // Decline on TTY: flush precedes read, 0 enable calls, exit 0.
        for reply in [Some("n\n".to_owned()), None] {
            let events = Rc::new(RefCell::new(Vec::new()));
            let seam = Rc::new(ScriptedConfirm {
                is_tty: true,
                reply,
                events: Rc::clone(&events),
            });
            let transport = ScriptedHttpTransport::new(vec![network_state_call(json!({
                "posture": "direct",
                "free_private_network": true,
            }))]);
            let out = with_interactive_confirm_seam(seam, || {
                private_link_setup(ctx(&empty_args, &env, &transport, None))
            });
            assert_eq!(out.exit, 0);
            assert_eq!(
                *events.borrow(),
                vec![
                    ConfirmEvent::PromptWritten,
                    ConfirmEvent::PromptFlushed,
                    ConfirmEvent::ReadLine,
                ]
            );
            transport.assert_done();
        }

        // Confirm on TTY: flush precedes read, POST enable succeeds with 200 enabled.
        let events = Rc::new(RefCell::new(Vec::new()));
        let seam = Rc::new(ScriptedConfirm {
            is_tty: true,
            reply: Some("y\n".to_owned()),
            events: Rc::clone(&events),
        });
        let transport = ScriptedHttpTransport::new(vec![
            network_state_call(json!({
                "posture": "direct",
                "free_private_network": true,
            })),
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/network/private-link/enable".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(ok_json(json!({
                    "success": true,
                    "service": "spl",
                    "state": "enabled",
                }))),
            },
        ]);
        let out = with_interactive_confirm_seam(seam, || {
            private_link_setup(ctx(&empty_args, &env, &transport, None))
        });
        assert_eq!(out.exit, 0);
        assert_eq!(
            *events.borrow(),
            vec![
                ConfirmEvent::PromptWritten,
                ConfirmEvent::PromptFlushed,
                ConfirmEvent::ReadLine,
            ]
        );
        transport.assert_done();

        // Confirm on TTY with 202 pending response succeeds cleanly.
        let events_pending = Rc::new(RefCell::new(Vec::new()));
        let seam_pending = Rc::new(ScriptedConfirm {
            is_tty: true,
            reply: Some("yes\n".to_owned()),
            events: Rc::clone(&events_pending),
        });
        let transport_pending = ScriptedHttpTransport::new(vec![
            network_state_call(json!({
                "posture": "direct",
                "free_private_network": true,
            })),
            ExpectedHttpCall::Request {
                expected: ApiRequest {
                    method: HttpMethod::Post,
                    path: "/app/network/private-link/enable".to_owned(),
                    params: vec![],
                    json: None,
                    headers: vec![],
                    policy: TimeoutPolicy::Api,
                },
                result: Ok(HttpResponse {
                    status: 202,
                    headers: vec![],
                    body: json!({
                        "success": true,
                        "service": "spl",
                        "state": "pending",
                        "reason_code": "enrollments_paused",
                    })
                    .to_string()
                    .into_bytes(),
                    policy: TimeoutPolicy::Api,
                }),
            },
        ]);
        let out_pending = with_interactive_confirm_seam(seam_pending, || {
            private_link_setup(ctx(&empty_args, &env, &transport_pending, None))
        });
        assert_eq!(out_pending.exit, 0);
        transport_pending.assert_done();
    }

    #[test]
    fn private_link_cancel_calls_cancel_route_non_interactively() {
        let env = BTreeMap::new();
        let empty_args: Vec<String> = vec![];
        let transport = ScriptedHttpTransport::new(vec![ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: "/app/network/private-link/cancel".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(ok_json(json!({
                "success": true,
                "service": "spl",
                "cancelled": true,
            }))),
        }]);
        let out = private_link_cancel(ctx(&empty_args, &env, &transport, None));
        assert_eq!(out.exit, 0);
        transport.assert_done();
    }
}
