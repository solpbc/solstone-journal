// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Hosted encrypted-backup (`spb`) restore CLI over the running journal's local IPC
//! transport (`UreqHttpTransport::for_environment`).
//!
//! Whole-journal restore is offered only during setup (unbound journal) or while paused
//! retrying a pending hosted recovery (`recovery == "pending"`, `source.kind == "hosted"`).
//! Already-set-up journals are refused non-zero without starting a restore.

use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use solstone_core_cli_copy::{display_for, render_for};
use solstone_core_sol_client::convey_port::{EXIT_CONFIG, resolve_convey_port};
use solstone_core_sol_client::decode::decode_response;
use solstone_core_sol_client::error::{ClientError, service_down_for};
use solstone_core_sol_client::qr::{QrCode, should_use_ansi_bw};
use solstone_core_sol_client::seam::HttpTransport;
use solstone_core_sol_client::secret_input::{
    SecretInputError, SecretSource, is_disallowed_argv_secret_flag, read_secret, read_secret_with,
    redact_secrets,
};
use solstone_core_sol_client::transport::{ApiRequest, HttpMethod, TimeoutPolicy, locale_headers};
use solstone_core_window_catalog as window;

use crate::CliRun;

const DEFAULT_WAIT_SECONDS: u64 = 900;
const DEFAULT_POLL_INTERVAL_SECONDS: u64 = 2;
const EXIT_FAILED: i32 = 1;
const EXIT_USAGE: i32 = 2;

/// Return `true` when `args` (`solstone journal backup ...` remainder) targets
/// `restore --hosted`.
#[must_use]
pub(crate) fn is_hosted_restore_invocation(args: &[String]) -> bool {
    let normalized = super::normalize_global_flags(args);
    let Some((command, rest)) = normalized.split_first() else {
        return false;
    };
    if command != "restore" {
        return false;
    }
    rest.iter()
        .take_while(|arg| arg.as_str() != "--")
        .any(|arg| arg == "--hosted")
}

/// Entry point invoked from `solstone journal backup restore --hosted ...`.
///
/// Streams the `services.solstone.app` approval URL (and optional QR) directly and flushes
/// before polling so interactive and SSH owners see it immediately without duplication in
/// the returned `CliRun`.
pub(crate) fn run(args: &[String], journal: &Path) -> CliRun {
    let normalized = super::normalize_global_flags(args);
    let rest = normalized.get(1..).unwrap_or(&[]);
    let locale = if rest.iter().any(|arg| arg == "--json") {
        solstone_core_cli_copy::ENGLISH
    } else {
        solstone_core_cli_copy::cli_locale()
    };
    if rest.iter().any(|arg| arg == "--help" || arg == "-h") {
        return CliRun {
            stdout: format!(
                "{}\n",
                render_for(locale, "journal.cli.backup.restore.hosted.help", &[])
            ),
            stderr: String::new(),
            exit_code: 0,
        };
    }
    let options = match parse_options(rest, locale) {
        Ok(options) => HostedRestoreOptions {
            journal: Some(journal.to_owned()),
            ..options
        },
        Err(run) => return run,
    };
    let port = match resolve_convey_port(locale) {
        Ok(port) => port,
        Err(message) => {
            return CliRun {
                stdout: String::new(),
                stderr: format!("{message}\n"),
                exit_code: i32::from(EXIT_CONFIG),
            };
        }
    };
    let transport = port.transport();
    let stdout_is_tty = io::stdout().is_terminal();
    let stdin_is_tty = io::stdin().is_terminal();
    let no_color = std::env::var("NO_COLOR").ok();
    let stdin = io::stdin();
    let mut stdin_lock = stdin.lock();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    let mut clock = SystemPollClock;
    execute_hosted_restore(
        &options,
        locale,
        &transport,
        &mut stdin_lock,
        &mut stdout,
        &mut stderr,
        stdout_is_tty,
        stdin_is_tty,
        no_color.as_deref(),
        &mut clock,
        |prompt| {
            read_secret(&SecretSource::Prompt, prompt).map(|secret| secret.expose().to_owned())
        },
    )
}

trait PollClock {
    fn elapsed_seconds(&self) -> u64;
    fn sleep(&mut self, duration: Duration);
}

struct SystemPollClock;

impl PollClock for SystemPollClock {
    fn elapsed_seconds(&self) -> u64 {
        0
    }

    fn sleep(&mut self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HostedRestoreOptions {
    /// The journal that is restored, to say what the restore left in it.
    journal: Option<PathBuf>,
    key_source: SecretSource,
    snapshot_id: Option<String>,
    subtree: Option<String>,
    wait_seconds: u64,
    poll_interval_seconds: u64,
    no_qr: bool,
    qr_ascii: bool,
    json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RestoreMode {
    SetupUnbound,
    RecoveryHosted {
        snapshot_id: String,
        subtree: String,
    },
}

impl RestoreMode {
    const fn label(&self) -> &'static str {
        match self {
            Self::SetupUnbound => "setup",
            Self::RecoveryHosted { .. } => "recovery",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BackupCandidate {
    id: String,
    time: String,
    subtree: String,
}

fn parse_options(args: &[String], locale: &str) -> Result<HostedRestoreOptions, CliRun> {
    let mut key_file: Option<PathBuf> = None;
    let mut key_stdin = false;
    let mut snapshot_id: Option<String> = None;
    let mut subtree: Option<String> = None;
    let mut wait_seconds = DEFAULT_WAIT_SECONDS;
    let mut poll_interval_seconds = DEFAULT_POLL_INTERVAL_SECONDS;
    let mut no_qr = false;
    let mut qr_ascii = false;
    let mut json = false;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if is_disallowed_argv_secret_flag(arg) {
            return Err(err_run(
                render_for(locale, "journal.cli.journal.recovery.usage.key.argv", &[]),
                EXIT_USAGE,
            ));
        }
        match arg.as_str() {
            "--hosted" => {}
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
            "--wait-seconds" => {
                let value = next_non_empty(&mut iter, locale, "--wait-seconds")?;
                wait_seconds = parse_positive_u64(&value, "--wait-seconds", locale)?;
            }
            other if other.starts_with("--wait-seconds=") => {
                let value = split_non_empty(other, "--wait-seconds=", locale)?;
                wait_seconds = parse_positive_u64(&value, "--wait-seconds", locale)?;
            }
            "--poll-interval" => {
                let value = next_non_empty(&mut iter, locale, "--poll-interval")?;
                poll_interval_seconds = parse_positive_u64(&value, "--poll-interval", locale)?;
            }
            other if other.starts_with("--poll-interval=") => {
                let value = split_non_empty(other, "--poll-interval=", locale)?;
                poll_interval_seconds = parse_positive_u64(&value, "--poll-interval", locale)?;
            }
            "--no-qr" => no_qr = true,
            "--qr-ascii" => qr_ascii = true,
            "--json" => json = true,
            _ => {
                return Err(err_run(
                    display_for(
                        locale,
                        "journal.cli.backup.restore.hosted.usage.unknown",
                        [("arg", &arg.as_str())],
                    ),
                    EXIT_USAGE,
                ));
            }
        }
    }

    if key_stdin && key_file.is_some() {
        return Err(err_run(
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

    Ok(HostedRestoreOptions {
        journal: None,
        key_source,
        snapshot_id,
        subtree,
        wait_seconds,
        poll_interval_seconds,
        no_qr,
        qr_ascii,
        json,
    })
}

/// The journal came back: say too what the restore left for its owner to settle.
fn with_what_is_left(mut run: CliRun, journal: &Option<PathBuf>) -> CliRun {
    if let Some(journal) = journal {
        run.stdout += &super::way_out::left_by_a_restore(journal);
    }
    run
}

fn next_non_empty(
    iter: &mut std::slice::Iter<'_, String>,
    locale: &str,
    flag: &str,
) -> Result<String, CliRun> {
    let Some(value) = iter.next().filter(|value| !value.trim().is_empty()) else {
        return Err(err_run(
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.usage.missing.value",
                [("flag", &flag)],
            ),
            EXIT_USAGE,
        ));
    };
    Ok(value.clone())
}

fn split_non_empty(arg: &str, prefix: &str, locale: &str) -> Result<String, CliRun> {
    let value = &arg[prefix.len()..];
    let flag = prefix.trim_end_matches('=');
    if value.trim().is_empty() {
        return Err(err_run(
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.usage.missing.value",
                [("flag", &flag)],
            ),
            EXIT_USAGE,
        ));
    }
    Ok(value.to_owned())
}

fn parse_positive_u64(raw: &str, flag: &str, locale: &str) -> Result<u64, CliRun> {
    match raw.parse::<u64>() {
        Ok(value) if value > 0 => Ok(value),
        _ => Err(err_run(
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.usage.positive.int",
                [("flag", &flag)],
            ),
            EXIT_USAGE,
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_hosted_restore<R: Read + BufRead, WOut: Write, WErr: Write, C: PollClock, F>(
    options: &HostedRestoreOptions,
    locale: &str,
    transport: &dyn HttpTransport,
    stdin: &mut R,
    live_stdout: &mut WOut,
    live_stderr: &mut WErr,
    stdout_is_tty: bool,
    stdin_is_tty: bool,
    no_color: Option<&str>,
    clock: &mut C,
    prompt_fn: F,
) -> CliRun
where
    F: FnMut(&str) -> Result<String, SecretInputError>,
{
    // Step 1: Probe journal state before prompting or calling `hosted/prepare`.
    let state = match request_json(
        locale,
        transport,
        HttpMethod::Get,
        "/init/api/state",
        None,
        TimeoutPolicy::Api,
    ) {
        Ok(body) => body,
        Err(error) => return client_error_run(locale, options.json, error, &[]),
    };
    let mode = match classify_init_state(&state, options, locale) {
        Ok(mode) => mode,
        Err(run) => return run,
    };

    // Step 2: Read and validate recovery key BEFORE `hosted/prepare` so typing a paper key
    // cannot expire the server's 15-second `Prepared` reclaim window.
    let prompt_label = format!(
        "{} ",
        render_for(locale, "journal.cli.backup.restore.hosted.prompt.key", &[])
    );
    let recovery_key = match read_secret_with(&options.key_source, stdin, &prompt_label, prompt_fn)
    {
        Ok(key) => key,
        Err(err) => return key_error_run(locale, options.json, err),
    };
    let secrets = [recovery_key.expose()];
    let stdin_consumed_by_key = matches!(options.key_source, SecretSource::Stdin);

    // Step 3: Prepare hosted restore lease.
    let prepared = match request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/prepare",
        Some(json!({})),
        TimeoutPolicy::Api,
    ) {
        Ok(body) => body,
        Err(error) => return client_error_run(locale, options.json, error, &secrets),
    };
    let Some(capability) = prepared
        .get("capability")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
    else {
        return failure_run(
            options.json,
            "missing_capability",
            render_for(
                locale,
                "journal.cli.backup.restore.hosted.error.capability",
                &[],
            ),
        );
    };

    // Step 4: Submit recovery key and validate the returned `https://` portal URL.
    let keyed = match request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/key",
        Some(json!({
            "capability": capability,
            "recovery_key": recovery_key.expose(),
        })),
        TimeoutPolicy::Api,
    ) {
        Ok(body) => body,
        Err(error) => {
            best_effort_cancel(locale, transport, &capability);
            return client_error_run(locale, options.json, error, &secrets);
        }
    };
    let Some(portal_url) = keyed
        .get("portal_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|url| is_safe_https_portal_url(url))
        .map(str::to_owned)
    else {
        best_effort_cancel(locale, transport, &capability);
        return failure_run(
            options.json,
            "invalid_portal_url",
            render_for(
                locale,
                "journal.cli.backup.restore.hosted.error.portal.url",
                &[],
            ),
        );
    };

    // Step 5: Flush `portal_url` (and optional QR in human mode) IMMEDIATELY before
    // arming/activating/polling so SSH owners can approve on any phone or laptop.
    // Under `--json`, flush the approval URL to stderr so stdout stays a single JSON document.
    if options.json {
        let _ = writeln!(
            live_stderr,
            "{}",
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.portal",
                [("url", &portal_url)],
            )
        );
        let _ = live_stderr.flush();
    } else {
        let _ = writeln!(
            live_stdout,
            "{}",
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.portal",
                [("url", &portal_url)],
            )
        );
        if !options.no_qr {
            let _ = writeln!(live_stdout);
            match QrCode::encode(portal_url.as_bytes()) {
                Ok(code) => {
                    let rendered = if options.qr_ascii {
                        code.render_ascii()
                    } else {
                        code.render_half_block(should_use_ansi_bw(stdout_is_tty, no_color))
                    };
                    let _ = writeln!(live_stdout, "{rendered}");
                }
                Err(_) => {
                    let _ = writeln!(
                        live_stdout,
                        "{}",
                        render_for(locale, "journal.cli.client.qr.too.large", &[])
                    );
                }
            }
        }
        let _ = writeln!(live_stdout);
        let _ = writeln!(
            live_stdout,
            "{}",
            render_for(locale, "journal.cli.backup.restore.hosted.waiting", &[])
        );
        let _ = live_stdout.flush();
    }

    // Step 6: Arm and activate handoff polling.
    if let Err(error) = request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/arm",
        Some(json!({ "capability": capability })),
        TimeoutPolicy::Api,
    ) {
        best_effort_cancel(locale, transport, &capability);
        return client_error_run(locale, options.json, error, &secrets);
    }
    if let Err(error) = request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/activate",
        Some(json!({ "capability": capability })),
        TimeoutPolicy::Api,
    ) {
        best_effort_cancel(locale, transport, &capability);
        return client_error_run(locale, options.json, error, &secrets);
    }

    // Step 7: Poll `POST /init/api/restore/status` until a terminal phase or timeout.
    // On timeout or pre-terminal error, issue best-effort `hosted/cancel` ONLY —
    // never auto-call destructive `/init/api/restore/abandon`.
    let start_secs = clock.elapsed_seconds();
    let deadline_real =
        std::time::Instant::now().checked_add(Duration::from_secs(options.wait_seconds));
    let mut simulated_elapsed = 0_u64;
    let poll_step = Duration::from_secs(options.poll_interval_seconds);

    loop {
        let status_body = match request_json(
            locale,
            transport,
            HttpMethod::Post,
            "/init/api/restore/status",
            Some(json!({})),
            TimeoutPolicy::Api,
        ) {
            Ok(body) => body,
            Err(error) => {
                best_effort_cancel(locale, transport, &capability);
                return client_error_run(locale, options.json, error, &secrets);
            }
        };

        let Some(operation) = status_body.get("operation").and_then(Value::as_object) else {
            best_effort_cancel(locale, transport, &capability);
            return failure_run(
                options.json,
                "operation_missing",
                render_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.operation.missing",
                    &[],
                ),
            );
        };
        let phase = operation.get("phase").and_then(Value::as_str).unwrap_or("");
        match phase {
            "done" => {
                if options.json {
                    return ok_json(json!({
                        "status": "ok",
                        "mode": mode.label(),
                        "phase": "done",
                        "portal_url": portal_url,
                    }));
                }
                let done = render_for(locale, "journal.cli.backup.restore.hosted.done", &[]);
                return with_what_is_left(ok_text(done), &options.journal);
            }
            "choose_backup" => break,
            "degraded" => {
                let run = operation_failure_run(
                    locale,
                    options.json,
                    "degraded",
                    "journal.cli.backup.restore.hosted.error.degraded",
                    operation,
                    &secrets,
                );
                if options.json {
                    return run;
                }
                return with_what_is_left(run, &options.journal);
            }
            "needs_subscription" => {
                return operation_failure_run(
                    locale,
                    options.json,
                    "needs_subscription",
                    "journal.cli.backup.restore.hosted.error.subscription",
                    operation,
                    &secrets,
                );
            }
            "refused" => {
                return operation_failure_run(
                    locale,
                    options.json,
                    "refused",
                    "journal.cli.backup.restore.hosted.error.refused",
                    operation,
                    &secrets,
                );
            }
            "error" => {
                return operation_failure_run(
                    locale,
                    options.json,
                    "error",
                    "journal.cli.backup.restore.hosted.error.failed",
                    operation,
                    &secrets,
                );
            }
            _ => {}
        }

        let clock_elapsed = clock.elapsed_seconds().saturating_sub(start_secs);
        let timed_out = simulated_elapsed >= options.wait_seconds
            || clock_elapsed >= options.wait_seconds
            || deadline_real.is_some_and(|deadline| std::time::Instant::now() >= deadline);
        if timed_out {
            best_effort_cancel(locale, transport, &capability);
            return failure_run(
                options.json,
                "timeout",
                render_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.timeout",
                    &[],
                ),
            );
        }
        clock.sleep(poll_step);
        simulated_elapsed = simulated_elapsed.saturating_add(options.poll_interval_seconds);
    }

    // Step 8: Fetch `hosted/backups` and validate selection client-side before calling
    // `hosted/choose` so owners receive immediate structured errors with the catalog
    // listing (the server also validates membership and uniqueness before consuming
    // `init_hosted_choice`). Do NOT call `hosted/cancel` once terminal `choose_backup`
    // is reached.
    let backups_body = match request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/backups",
        Some(json!({})),
        TimeoutPolicy::Api,
    ) {
        Ok(body) => body,
        Err(error) => return client_error_run(locale, options.json, error, &secrets),
    };
    let backups = parse_backup_candidates(&backups_body);
    if backups.is_empty() {
        return failure_run(
            options.json,
            "no_backups",
            render_for(
                locale,
                "journal.cli.backup.restore.hosted.choose.empty",
                &[],
            ),
        );
    }

    let chosen = match select_backup(
        &mode,
        options,
        &backups,
        locale,
        stdin,
        live_stdout,
        stdin_is_tty && stdout_is_tty && !stdin_consumed_by_key && !options.json,
    ) {
        Ok(chosen) => chosen,
        Err(run) => return run,
    };

    // Step 9: Run `POST /init/api/restore/hosted/choose` with `TimeoutPolicy::SseOpen`
    // because the server runs `run_recorded` synchronously inside `spawn_blocking`.
    if let Err(error) = request_json(
        locale,
        transport,
        HttpMethod::Post,
        "/init/api/restore/hosted/choose",
        Some(json!({ "snapshot_id": chosen.id })),
        TimeoutPolicy::SseOpen,
    ) {
        return client_error_run(locale, options.json, error, &secrets);
    }

    if options.json {
        return ok_json(json!({
            "status": "ok",
            "mode": mode.label(),
            "snapshot_id": chosen.id,
            "time": chosen.time,
            "subtree": chosen.subtree,
            "portal_url": portal_url,
        }));
    }
    let done = display_for(
        locale,
        "journal.cli.backup.restore.hosted.done.snapshot",
        [("snapshot", &chosen.id)],
    );
    with_what_is_left(ok_text(done), &options.journal)
}

fn classify_init_state(
    state: &Value,
    options: &HostedRestoreOptions,
    locale: &str,
) -> Result<RestoreMode, CliRun> {
    if let Some(recovery) = state
        .get("recovery")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        if recovery != "pending" {
            return Err(failure_run(
                options.json,
                "recovery_not_pending",
                display_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.recovery.state",
                    [("state", &recovery)],
                ),
            ));
        }
        let kind = state
            .get("source")
            .and_then(|source| source.get("kind"))
            .and_then(Value::as_str);
        if kind != Some("hosted") {
            return Err(failure_run(
                options.json,
                "recovery_not_hosted",
                render_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.recovery.not.hosted",
                    &[],
                ),
            ));
        }
        let Some(rec_snapshot) = state
            .get("snapshot_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
        else {
            return Err(failure_run(
                options.json,
                "recovery_not_pending",
                display_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.recovery.state",
                    [("state", &recovery)],
                ),
            ));
        };
        let Some(rec_subtree) = state
            .get("subtree")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
        else {
            return Err(failure_run(
                options.json,
                "recovery_not_pending",
                display_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.recovery.state",
                    [("state", &recovery)],
                ),
            ));
        };
        if options
            .snapshot_id
            .as_deref()
            .is_some_and(|given| given != rec_snapshot)
            || options
                .subtree
                .as_deref()
                .is_some_and(|given| given != rec_subtree)
        {
            return Err(failure_run(
                options.json,
                "restore_source_mismatch",
                display_for(
                    locale,
                    "journal.cli.backup.restore.hosted.error.recovery.mismatch",
                    [("snapshot", &rec_snapshot), ("subtree", &rec_subtree)],
                ),
            ));
        }
        return Ok(RestoreMode::RecoveryHosted {
            snapshot_id: rec_snapshot,
            subtree: rec_subtree,
        });
    }

    if state.get("done").and_then(Value::as_bool).unwrap_or(false) {
        return Err(failure_run(
            options.json,
            solstone_core_backup_runtime::restore::RESTORE_REASON_JOURNAL_ALREADY_SET_UP,
            render_for(locale, "journal.cli.backup.restore.already.set.up", &[]),
        ));
    }

    Ok(RestoreMode::SetupUnbound)
}

fn is_safe_https_portal_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if rest.is_empty() || url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && !host.contains('@')
}

fn parse_backup_candidates(body: &Value) -> Vec<BackupCandidate> {
    let Some(items) = body.get("backups").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let id = item.get("id")?.as_str()?.trim();
            let subtree = item.get("subtree")?.as_str()?.trim();
            if id.is_empty() || subtree.is_empty() {
                return None;
            }
            let time = item
                .get("time")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned();
            Some(BackupCandidate {
                id: id.to_owned(),
                time,
                subtree: subtree.to_owned(),
            })
        })
        .collect()
}

fn format_backup_list(locale: &str, backups: &[BackupCandidate]) -> String {
    let mut lines = vec![render_for(
        locale,
        "journal.cli.backup.restore.hosted.choose.heading",
        &[],
    )];
    for (idx, backup) in backups.iter().enumerate() {
        let num = idx + 1;
        if backup.time.is_empty() {
            lines.push(format!("  {num}. {} ({})", backup.id, backup.subtree));
        } else {
            lines.push(format!(
                "  {num}. {}  {}  ({})",
                backup.id, backup.time, backup.subtree
            ));
        }
    }
    lines.join("\n")
}

fn backups_json(backups: &[BackupCandidate]) -> Value {
    Value::Array(
        backups
            .iter()
            .map(|b| {
                json!({
                    "id": b.id,
                    "time": b.time,
                    "subtree": b.subtree,
                })
            })
            .collect(),
    )
}

/// `POST /init/api/restore/hosted/choose` takes only `snapshot_id` and rejects duplicate
/// snapshot IDs with `snapshot_selection_ambiguous`, so refuse any duplicate snapshot ID
/// client-side across all selection modes and enforce an explicit expected subtree when
/// provided.
fn verify_selected_backup<'a>(
    chosen: &'a BackupCandidate,
    expected_subtree: Option<&str>,
    backups: &[BackupCandidate],
    json_out: bool,
    locale: &str,
) -> Result<&'a BackupCandidate, CliRun> {
    if backups.iter().filter(|b| b.id == chosen.id).count() > 1 {
        return Err(failure_run_with_backups(
            json_out,
            solstone_core_backup_runtime::restore::RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS,
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.choose.ambiguous",
                [("snapshot", &chosen.id.as_str())],
            ),
            backups,
            locale,
        ));
    }
    if expected_subtree.is_some_and(|sub| chosen.subtree != sub) {
        return Err(failure_run_with_backups(
            json_out,
            "snapshot_not_found",
            display_for(
                locale,
                "journal.cli.backup.restore.hosted.choose.missing",
                [("snapshot", &chosen.id.as_str())],
            ),
            backups,
            locale,
        ));
    }
    Ok(chosen)
}

fn select_backup<'a, R: BufRead, W: Write>(
    mode: &RestoreMode,
    options: &HostedRestoreOptions,
    backups: &'a [BackupCandidate],
    locale: &str,
    stdin: &mut R,
    live_stdout: &mut W,
    can_prompt: bool,
) -> Result<&'a BackupCandidate, CliRun> {
    match mode {
        RestoreMode::RecoveryHosted {
            snapshot_id,
            subtree,
        } => {
            let Some(found) = backups
                .iter()
                .find(|b| b.id == *snapshot_id && b.subtree == *subtree)
            else {
                return Err(failure_run_with_backups(
                    options.json,
                    "snapshot_not_found",
                    display_for(
                        locale,
                        "journal.cli.backup.restore.hosted.choose.missing",
                        [("snapshot", &snapshot_id.as_str())],
                    ),
                    backups,
                    locale,
                ));
            };
            verify_selected_backup(found, Some(subtree.as_str()), backups, options.json, locale)
        }
        RestoreMode::SetupUnbound => {
            if let Some(wanted) = options.snapshot_id.as_deref() {
                let Some(found) = backups.iter().find(|b| b.id == wanted) else {
                    return Err(failure_run_with_backups(
                        options.json,
                        "snapshot_not_found",
                        display_for(
                            locale,
                            "journal.cli.backup.restore.hosted.choose.missing",
                            [("snapshot", &wanted)],
                        ),
                        backups,
                        locale,
                    ));
                };
                return verify_selected_backup(
                    found,
                    options.subtree.as_deref(),
                    backups,
                    options.json,
                    locale,
                );
            }
            if let [only] = backups {
                return verify_selected_backup(
                    only,
                    options.subtree.as_deref(),
                    backups,
                    options.json,
                    locale,
                );
            }
            if !can_prompt {
                return Err(failure_run_with_backups(
                    options.json,
                    "snapshot_required",
                    render_for(
                        locale,
                        "journal.cli.backup.restore.hosted.choose.noninteractive",
                        &[],
                    ),
                    backups,
                    locale,
                ));
            }
            let _ = writeln!(live_stdout, "{}", format_backup_list(locale, backups));
            loop {
                let _ = write!(
                    live_stdout,
                    "{} ",
                    render_for(
                        locale,
                        "journal.cli.backup.restore.hosted.choose.prompt",
                        &[],
                    )
                );
                let _ = live_stdout.flush();
                let mut line = String::new();
                let bytes = stdin.read_line(&mut line).unwrap_or(0);
                if bytes == 0 {
                    return Err(err_run(
                        render_for(
                            locale,
                            "journal.cli.backup.restore.hosted.choose.cancelled",
                            &[],
                        ),
                        EXIT_FAILED,
                    ));
                }
                let trimmed = line.trim();
                if trimmed.eq_ignore_ascii_case("q") || trimmed.eq_ignore_ascii_case("quit") {
                    return Err(err_run(
                        render_for(
                            locale,
                            "journal.cli.backup.restore.hosted.choose.cancelled",
                            &[],
                        ),
                        EXIT_FAILED,
                    ));
                }
                if let Ok(index) = trimmed.parse::<usize>()
                    && (1..=backups.len()).contains(&index)
                {
                    return verify_selected_backup(
                        &backups[index - 1],
                        options.subtree.as_deref(),
                        backups,
                        options.json,
                        locale,
                    );
                }
                if let Some(found) = backups.iter().find(|b| b.id == trimmed) {
                    return verify_selected_backup(
                        found,
                        options.subtree.as_deref(),
                        backups,
                        options.json,
                        locale,
                    );
                }
                let _ = writeln!(
                    live_stdout,
                    "{}",
                    render_for(
                        locale,
                        "journal.cli.backup.restore.hosted.choose.invalid",
                        &[],
                    )
                );
                let _ = live_stdout.flush();
            }
        }
    }
}

fn best_effort_cancel(locale: &str, transport: &dyn HttpTransport, capability: &str) {
    let _ = transport.request(ApiRequest {
        method: HttpMethod::Post,
        path: "/init/api/restore/hosted/cancel".to_owned(),
        params: vec![],
        json: Some(json!({ "capability": capability })),
        headers: locale_headers(locale),
        policy: TimeoutPolicy::Api,
    });
}

fn request_json(
    locale: &str,
    transport: &dyn HttpTransport,
    method: HttpMethod,
    path: &str,
    json_body: Option<Value>,
    policy: TimeoutPolicy,
) -> Result<Value, ClientError> {
    let response = transport.request(ApiRequest {
        method,
        path: path.to_owned(),
        params: vec![],
        json: json_body,
        headers: locale_headers(locale),
        policy,
    })?;
    decode_response(&response)
}

/// Zero-argument window-catalog copy mapped from hosted restore `reason_code` values.
///
/// `no_hosted_backup` and `hosted_backup_expired` inline their brand slot via `protected_slots`
/// (`arguments: []`), so every entry here renders via zero-arg `window::text`.
/// `integrity_failed`, `integrity_unverified`, and `body_rebuild_failed` are intentionally omitted
/// because the backup-view labels state the journal was restored, which overstates an unready setup
/// restore.
const HOSTED_REASON_HINTS: &[(&str, &str)] = &[
    (
        "snapshot_catalog_invalid",
        "journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid",
    ),
    (
        "snapshot_selection_ambiguous",
        "journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous",
    ),
    (
        "invalid_key",
        "journal.window.backup.copy.operation.reason.labels.invalid.key",
    ),
    (
        "auth_failed",
        "journal.window.backup.copy.restore.hosted.errors.auth.failed",
    ),
    (
        "recovery_key_mismatch",
        "journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch",
    ),
    (
        "hosted_entitlement_inactive",
        "journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive",
    ),
    (
        "broker_unreachable",
        "journal.window.backup.copy.operation.reason.labels.broker.unreachable",
    ),
    (
        "broker_error",
        "journal.window.backup.copy.operation.reason.labels.broker.error",
    ),
    (
        "network_error",
        "journal.window.backup.copy.operation.reason.labels.network.error",
    ),
    (
        "portal_error",
        "journal.window.backup.copy.operation.reason.labels.portal.error",
    ),
    (
        "configuration_unconfirmed",
        "journal.setup.restore.reason.configuration.unconfirmed",
    ),
    (
        "restore_prepare_expired",
        "journal.window.backup.copy.operation.reason.labels.restore.prepare.expired",
    ),
    (
        "expired",
        "journal.window.backup.copy.operation.reason.labels.restore.prepare.expired",
    ),
    (
        "locked",
        "journal.window.backup.copy.operation.reason.labels.locked",
    ),
    (
        "timeout",
        "journal.window.backup.copy.operation.reason.labels.timeout",
    ),
    (
        "repo_missing",
        "journal.window.backup.copy.operation.reason.labels.repo.missing",
    ),
    (
        "backup_busy",
        "journal.window.backup.copy.operation.reason.labels.backup.busy",
    ),
    (
        "cancelled",
        "journal.window.backup.copy.restore.hosted.errors.cancelled",
    ),
    (
        "no_hosted_backup",
        "journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup",
    ),
    (
        "hosted_backup_expired",
        "journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired",
    ),
    (
        "missing_required_field",
        "journal.window.backup.copy.operation.reason.labels.missing.required.field",
    ),
];

fn hosted_reason_hint(locale: &str, code: &str) -> Option<String> {
    HOSTED_REASON_HINTS
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(_, copy_id)| window::text(locale, copy_id))
}

#[derive(Clone, Copy)]
enum DetailStyle {
    Colon,
    Parens,
}

fn format_reason_message(
    locale: &str,
    json_out: bool,
    base: &str,
    reason_code: Option<&str>,
    detail: Option<&str>,
    detail_style: DetailStyle,
    secrets: &[&str],
) -> String {
    let clean_base = redact_secrets(base, secrets);
    if let Some(trimmed_detail) = detail.map(str::trim).filter(|s| !s.is_empty()) {
        let clean_detail = redact_secrets(trimmed_detail, secrets);
        if clean_detail != clean_base.trim() {
            return match detail_style {
                DetailStyle::Colon => format!("{clean_base}: {clean_detail}"),
                DetailStyle::Parens => {
                    if json_out {
                        clean_base
                    } else {
                        format!("{clean_base} ({clean_detail})")
                    }
                }
            };
        }
    }
    if let Some(trimmed_code) = reason_code.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(hint) = hosted_reason_hint(locale, trimmed_code) {
            let clean_hint = redact_secrets(&hint, secrets);
            if !clean_hint.trim().is_empty() && clean_hint.trim() != clean_base.trim() {
                return clean_hint;
            }
            return clean_base;
        }
        if !json_out {
            // Redact secrets before bounded terminal sanitization so a secret straddling the
            // 2036-scalar truncation cut cannot leak a leading prefix.
            let redacted_code = redact_secrets(trimmed_code, secrets);
            let safe_code =
                solstone_core_system_health::sanitize_str_for_terminal_bounded(&redacted_code);
            let trimmed_safe = safe_code.trim();
            if !trimmed_safe.is_empty() && clean_base.trim() != trimmed_safe {
                return format!("{clean_base} ({safe_code})");
            }
        }
    }
    clean_base
}

/// Whether the line printed for `reason` is the whole cause, with the step in it.
fn says_it_all(reason: &str) -> bool {
    let reason = reason.trim();
    super::plain_restore_reason(reason)
        && HOSTED_REASON_HINTS.iter().any(|(code, _)| *code == reason)
}

fn operation_failure_run(
    locale: &str,
    json_out: bool,
    phase: &str,
    copy_id: &str,
    operation: &Map<String, Value>,
    secrets: &[&str],
) -> CliRun {
    let base = render_for(locale, copy_id, &[]);
    let raw_reason = operation.get("reason_code").and_then(Value::as_str);
    let reason = raw_reason.map(|s| redact_secrets(s, secrets));
    let raw_detail = operation
        .get("detail")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let detail = raw_detail.map(|s| redact_secrets(s, secrets));
    let message = format_reason_message(
        locale,
        json_out,
        &base,
        raw_reason,
        raw_detail,
        DetailStyle::Parens,
        secrets,
    );
    let error_text = operation
        .get("error_text")
        .and_then(Value::as_str)
        .map(|said| redact_secrets(said, secrets));
    if json_out {
        return CliRun {
            stdout: format!(
                "{}\n",
                json!({
                    "status": "error",
                    "phase": phase,
                    "reason": reason.unwrap_or_else(|| phase.to_owned()),
                    "error": message,
                    "detail": detail,
                    "error_text": error_text,
                })
            ),
            stderr: String::new(),
            exit_code: EXIT_FAILED,
        };
    }
    // A portal that answered "no" said why. Only a failure has more to open.
    if !matches!(phase, "error" | "degraded") || raw_reason.is_some_and(says_it_all) {
        return err_run(message, EXIT_FAILED);
    }
    err_run(with_way_out(locale, message, error_text, None), EXIT_FAILED)
}

/// The message, what was said underneath it, the step it gives, and where to
/// get help.
fn with_way_out(
    locale: &str,
    message: String,
    error_text: Option<String>,
    guidance: Option<String>,
) -> String {
    [
        Some(message),
        error_text,
        guidance,
        Some(render_for(locale, "journal.cli.backup.step.support", &[])),
    ]
    .into_iter()
    .flatten()
    .filter(|line| !line.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

fn key_error_run(locale: &str, json_out: bool, err: SecretInputError) -> CliRun {
    let (reason, msg) = match err {
        SecretInputError::Empty => (
            "empty_recovery_key",
            render_for(locale, "journal.cli.journal.recovery.error.key.empty", &[]),
        ),
        SecretInputError::TooLarge => (
            "recovery_key_too_large",
            render_for(locale, "journal.cli.journal.recovery.error.key.large", &[]),
        ),
        SecretInputError::NotInteractive => (
            "not_interactive",
            render_for(locale, "journal.cli.journal.recovery.error.key.tty", &[]),
        ),
        SecretInputError::Cancelled => (
            "cancelled",
            render_for(
                locale,
                "journal.cli.journal.recovery.error.key.cancelled",
                &[],
            ),
        ),
        SecretInputError::ReadFailed(reason) => (
            "read_failed",
            display_for(
                locale,
                "journal.cli.journal.recovery.error.key.read",
                [("reason", &reason)],
            ),
        ),
        SecretInputError::InvalidCredentialsJson | SecretInputError::InvalidCredentialsField(_) => {
            (
                "empty_recovery_key",
                render_for(locale, "journal.cli.journal.recovery.error.key.empty", &[]),
            )
        }
    };
    failure_run(json_out, reason, msg)
}

fn client_error_run(locale: &str, json_out: bool, error: ClientError, secrets: &[&str]) -> CliRun {
    let reason = error
        .reason_code()
        .map(|s| redact_secrets(s, secrets))
        .unwrap_or_else(|| "request_failed".to_owned());
    let message = match &error {
        ClientError::Unreachable { .. } => redact_secrets(&service_down_for(locale), secrets),
        ClientError::ReasonRejected {
            reason_code,
            detail,
            ..
        } => {
            let base = error.message_for(locale);
            format_reason_message(
                locale,
                json_out,
                &base,
                reason_code.as_deref(),
                detail.as_deref(),
                DetailStyle::Colon,
                secrets,
            )
        }
        _ => redact_secrets(&error.message_for(locale), secrets),
    };
    let payload = match &error {
        ClientError::ReasonRejected { payload, .. } => payload.as_object(),
        _ => None,
    };
    let field = |name: &str| {
        payload?
            .get(name)?
            .as_str()
            .map(|said| redact_secrets(said, secrets))
    };
    let (error_text, guidance) = (field("error_text"), field("guidance"));
    if payload.is_none()
        || (json_out && error_text.is_none())
        || (guidance.is_none() && says_it_all(&reason))
    {
        return failure_run(json_out, &reason, message);
    }
    if json_out {
        return CliRun {
            stdout: format!(
                "{}\n",
                json!({
                    "status": "error",
                    "reason": reason,
                    "error": message,
                    "error_text": error_text,
                })
            ),
            stderr: String::new(),
            exit_code: EXIT_FAILED,
        };
    }
    err_run(
        with_way_out(locale, message, error_text, guidance),
        EXIT_FAILED,
    )
}

fn failure_run_with_backups(
    json_out: bool,
    reason: &str,
    message: String,
    backups: &[BackupCandidate],
    locale: &str,
) -> CliRun {
    if json_out {
        return CliRun {
            stdout: format!(
                "{}\n",
                json!({
                    "status": "error",
                    "reason": reason,
                    "error": message,
                    "backups": backups_json(backups),
                })
            ),
            stderr: String::new(),
            exit_code: EXIT_FAILED,
        };
    }
    err_run(
        format!("{message}\n{}", format_backup_list(locale, backups)),
        EXIT_FAILED,
    )
}

fn failure_run(json_out: bool, reason: &str, message: String) -> CliRun {
    if json_out {
        return CliRun {
            stdout: format!(
                "{}\n",
                json!({
                    "status": "error",
                    "reason": reason,
                    "error": message,
                })
            ),
            stderr: String::new(),
            exit_code: EXIT_FAILED,
        };
    }
    err_run(message, EXIT_FAILED)
}

fn ok_text(text: String) -> CliRun {
    CliRun {
        stdout: format!("{text}\n"),
        stderr: String::new(),
        exit_code: 0,
    }
}

fn ok_json(value: Value) -> CliRun {
    CliRun {
        stdout: format!("{value}\n"),
        stderr: String::new(),
        exit_code: 0,
    }
}

fn err_run(text: String, exit_code: i32) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: format!("{text}\n"),
        exit_code,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io::Cursor;
    use std::rc::Rc;

    use serde_json::json;
    use solstone_core_cli_copy::ENGLISH;
    use solstone_core_sol_client::seam::{ExpectedHttpCall, ScriptedHttpTransport};
    use solstone_core_sol_client::transport::HttpResponse;

    use super::*;

    const PORTAL_URL: &str =
        "https://services.solstone.app/enable/backup?nonce=abc123&intent=restore-v2";
    const SECRET_KEY: &str = "RK-TEST-NEVER-ECHO-4242";

    #[derive(Debug, PartialEq, Eq)]
    enum Trace {
        PromptKey,
        FlushedStdout(String),
        FlushedStderr(String),
        Slept(u64),
    }

    struct TracingWriter {
        tag_stderr: bool,
        buf: Vec<u8>,
        trace: Rc<RefCell<Vec<Trace>>>,
    }

    impl Write for TracingWriter {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.buf.extend_from_slice(data);
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            if !self.buf.is_empty() {
                let text = String::from_utf8_lossy(&self.buf).into_owned();
                self.buf.clear();
                self.trace.borrow_mut().push(if self.tag_stderr {
                    Trace::FlushedStderr(text)
                } else {
                    Trace::FlushedStdout(text)
                });
            }
            Ok(())
        }
    }

    struct FakeClock {
        elapsed: u64,
        trace: Rc<RefCell<Vec<Trace>>>,
    }

    impl PollClock for FakeClock {
        fn elapsed_seconds(&self) -> u64 {
            self.elapsed
        }

        fn sleep(&mut self, duration: Duration) {
            let secs = duration.as_secs();
            self.elapsed += secs;
            self.trace.borrow_mut().push(Trace::Slept(secs));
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

    fn get_state(body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Get,
                path: "/init/api/state".to_owned(),
                params: vec![],
                json: None,
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(resp(200, body, TimeoutPolicy::Api)),
        }
    }

    fn post_api(path: &str, payload: Value, status: u16, body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: path.to_owned(),
                params: vec![],
                json: Some(payload),
                headers: vec![],
                policy: TimeoutPolicy::Api,
            },
            result: Ok(resp(status, body, TimeoutPolicy::Api)),
        }
    }

    fn post_sse(path: &str, payload: Value, status: u16, body: Value) -> ExpectedHttpCall {
        ExpectedHttpCall::Request {
            expected: ApiRequest {
                method: HttpMethod::Post,
                path: path.to_owned(),
                params: vec![],
                json: Some(payload),
                headers: vec![],
                policy: TimeoutPolicy::SseOpen,
            },
            result: Ok(resp(status, body, TimeoutPolicy::SseOpen)),
        }
    }

    fn run_with(
        argv: &[&str],
        transport: &ScriptedHttpTransport,
        stdin_text: &str,
        tty: bool,
    ) -> (CliRun, Vec<Trace>) {
        run_in(None, argv, transport, stdin_text, tty)
    }

    fn run_in(
        journal: Option<PathBuf>,
        argv: &[&str],
        transport: &ScriptedHttpTransport,
        stdin_text: &str,
        tty: bool,
    ) -> (CliRun, Vec<Trace>) {
        let owned: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
        let mut options = parse_options(&owned, ENGLISH).expect("valid options");
        options.journal = journal;
        let trace = Rc::new(RefCell::new(Vec::new()));
        let mut stdin = Cursor::new(stdin_text.as_bytes());
        let mut out = TracingWriter {
            tag_stderr: false,
            buf: Vec::new(),
            trace: Rc::clone(&trace),
        };
        let mut err = TracingWriter {
            tag_stderr: true,
            buf: Vec::new(),
            trace: Rc::clone(&trace),
        };
        let mut clock = FakeClock {
            elapsed: 0,
            trace: Rc::clone(&trace),
        };
        let prompt_trace = Rc::clone(&trace);
        let run = execute_hosted_restore(
            &options,
            ENGLISH,
            transport,
            &mut stdin,
            &mut out,
            &mut err,
            tty,
            tty,
            None,
            &mut clock,
            |_| {
                prompt_trace.borrow_mut().push(Trace::PromptKey);
                Ok(SECRET_KEY.to_owned())
            },
        );
        let recorded = std::mem::take(&mut *trace.borrow_mut());
        (run, recorded)
    }

    #[test]
    fn refuses_already_set_up_journal_with_existing_copy_without_calling_app_routes() {
        let transport = ScriptedHttpTransport::new(vec![get_state(json!({ "done": true }))]);
        let (run, trace) = run_with(
            &["--hosted", "--recovery-key-stdin"],
            &transport,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.contains("already set up"), "{}", run.stderr);
        assert!(trace.is_empty());
        transport.assert_done();
    }

    #[test]
    fn fails_fast_before_prepare_on_waiting_unavailable_byo_and_snapshot_mismatch_recovery() {
        for state in [
            json!({"done": false, "recovery": "waiting"}),
            json!({"done": false, "recovery": "unavailable"}),
            json!({
                "done": false,
                "recovery": "pending",
                "snapshot_id": "snap-1",
                "subtree": "/journal",
                "source": { "kind": "byo", "backend": "s3", "repository": "s3:x" }
            }),
        ] {
            let transport = ScriptedHttpTransport::new(vec![get_state(state)]);
            let (run, trace) = run_with(&["--hosted"], &transport, "", true);
            assert_eq!(run.exit_code, 1);
            assert!(trace.is_empty(), "must fail before prompting or prepare");
            transport.assert_done();
        }

        let mismatch_transport = ScriptedHttpTransport::new(vec![get_state(json!({
            "done": false,
            "recovery": "pending",
            "snapshot_id": "snap-expected",
            "subtree": "/journal",
            "source": { "kind": "hosted" }
        }))]);
        let (run, trace) = run_with(
            &["--hosted", "--snapshot", "snap-wrong"],
            &mismatch_transport,
            "",
            true,
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.contains("snap-expected"), "{}", run.stderr);
        assert!(trace.is_empty());
        mismatch_transport.assert_done();
    }

    #[test]
    fn setup_unbound_prompts_key_before_prepare_flushes_portal_url_and_qr_before_poll_and_chooses_with_sse_open()
     {
        let transport = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-1"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-1", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-1"}),
                200,
                json!({"success": true}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-1"}),
                200,
                json!({"success": true}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "waiting"}}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "choose_backup"}}),
            ),
            post_api(
                "/init/api/restore/hosted/backups",
                json!({}),
                200,
                json!({"backups": [
                    {"id": "snap-new", "time": "2026-12-05T10:00:00Z", "subtree": "/journal"},
                    {"id": "snap-old", "time": "2026-12-01T10:00:00Z", "subtree": "/journal"}
                ]}),
            ),
            post_sse(
                "/init/api/restore/hosted/choose",
                json!({"snapshot_id": "snap-old"}),
                200,
                json!({"accepted": true}),
            ),
        ]);
        let (journal, place) = with_one_aside();
        let (run, trace) = run_in(
            Some(journal.path().to_owned()),
            &["--hosted", "--poll-interval", "1"],
            &transport,
            "2\n",
            true,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        assert!(run.stdout.contains("snap-old"), "{}", run.stdout);
        assert!(run.stdout.contains(&place), "{}", run.stdout);
        assert!(
            !run.stdout.contains(PORTAL_URL),
            "must not duplicate flushed portal_url"
        );
        assert!(!run.stdout.contains(SECRET_KEY));
        assert!(!run.stderr.contains(SECRET_KEY));
        assert_eq!(trace[0], Trace::PromptKey);
        let Trace::FlushedStdout(ref banner) = trace[1] else {
            panic!("expected flushed portal_url before sleep, got {trace:?}");
        };
        assert!(banner.contains(PORTAL_URL), "{banner}");
        assert!(
            banner.contains("\x1b[30;47m"),
            "TTY should emit contrast QR"
        );
        assert!(!banner.contains(SECRET_KEY));
        assert_eq!(trace[2], Trace::Slept(1));
        transport.assert_done();
    }

    #[test]
    fn recovery_paused_hosted_auto_matches_recorded_snapshot_and_json_flushes_portal_to_stderr() {
        let transport = ScriptedHttpTransport::new(vec![
            get_state(json!({
                "done": false,
                "recovery": "pending",
                "snapshot_id": "snap-rec",
                "subtree": "/journal",
                "source": { "kind": "hosted" }
            })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-r"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-r", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-r"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-r"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "choose_backup"}}),
            ),
            post_api(
                "/init/api/restore/hosted/backups",
                json!({}),
                200,
                json!({"backups": [
                    {"id": "snap-other", "time": "2026-12-05T00:00:00Z", "subtree": "/journal"},
                    {"id": "snap-rec", "time": "2026-12-04T00:00:00Z", "subtree": "/journal"}
                ]}),
            ),
            post_sse(
                "/init/api/restore/hosted/choose",
                json!({"snapshot_id": "snap-rec"}),
                200,
                json!({"accepted": true}),
            ),
        ]);
        let (run, trace) = run_with(
            &["--hosted", "--recovery-key-stdin", "--json"],
            &transport,
            &format!("{SECRET_KEY}\n"),
            false,
        );
        assert_eq!(run.exit_code, 0, "stderr={}", run.stderr);
        let parsed: Value = serde_json::from_str(&run.stdout).expect("single valid JSON object");
        assert_eq!(parsed["status"], "ok");
        assert_eq!(parsed["mode"], "recovery");
        assert_eq!(parsed["snapshot_id"], "snap-rec");
        assert!(matches!(&trace[0], Trace::FlushedStderr(s) if s.contains(PORTAL_URL)));
        assert!(
            run.stderr.is_empty(),
            "must not duplicate stderr portal URL"
        );
        transport.assert_done();
    }

    #[test]
    fn timeout_cancels_lease_and_never_calls_destructive_abandon() {
        let transport = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-t"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-t", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-t"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-t"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "waiting"}}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "waiting"}}),
            ),
            // Must issue ONLY hosted/cancel — never /init/api/restore/abandon!
            post_api(
                "/init/api/restore/hosted/cancel",
                json!({"capability": "cap-t"}),
                200,
                json!({}),
            ),
        ]);
        let (run, _) = run_with(
            &[
                "--hosted",
                "--recovery-key-stdin",
                "--wait-seconds",
                "1",
                "--poll-interval",
                "1",
                "--no-qr",
            ],
            &transport,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        assert!(!run.stdout.contains(PORTAL_URL));
        transport.assert_done();
    }

    /// A journal whose restore set one file aside, and where it is.
    fn with_one_aside() -> (tempfile::TempDir, String) {
        let journal = tempfile::tempdir().unwrap();
        let id = "0123456789abcdef".repeat(2);
        let place = format!("health/offload/20260101.laptop.tmp-offload-{id}.wedged-1770000000-1");
        std::fs::create_dir_all(journal.path().join(&place)).unwrap();
        std::fs::write(journal.path().join(&place).join("audio.flac"), b"raw").unwrap();
        (journal, place)
    }

    #[test]
    fn a_journal_that_came_back_says_which_files_the_restore_set_aside() {
        let (journal, place) = with_one_aside();
        let done = || ok_text("done".to_owned());
        let told = with_what_is_left(done(), &Some(journal.path().to_owned()));
        assert!(told.stdout.starts_with("done\n"));
        assert!(
            told.stdout.contains(&format!("{place}/audio.flac")),
            "{}",
            told.stdout
        );
        assert!(with_what_is_left(done(), &None) == done());
    }

    #[test]
    fn rejects_non_https_portal_url_with_cancel_and_exits_nonzero_on_degraded_refused_subscription_and_null()
     {
        let bad_url = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-u"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-u", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": "http://insecure.example/enable"}),
            ),
            post_api(
                "/init/api/restore/hosted/cancel",
                json!({"capability": "cap-u"}),
                200,
                json!({}),
            ),
        ]);
        let (run, _) = run_with(
            &["--hosted", "--recovery-key-stdin"],
            &bad_url,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        bad_url.assert_done();

        for phase in ["degraded", "needs_subscription", "refused", "error"] {
            let t = ScriptedHttpTransport::new(vec![
                get_state(json!({ "done": false })),
                post_api(
                    "/init/api/restore/hosted/prepare",
                    json!({}),
                    200,
                    json!({"capability": "cap-p"}),
                ),
                post_api(
                    "/init/api/restore/hosted/key",
                    json!({"capability": "cap-p", "recovery_key": SECRET_KEY}),
                    200,
                    json!({"portal_url": PORTAL_URL}),
                ),
                post_api(
                    "/init/api/restore/hosted/arm",
                    json!({"capability": "cap-p"}),
                    200,
                    json!({}),
                ),
                post_api(
                    "/init/api/restore/hosted/activate",
                    json!({"capability": "cap-p"}),
                    200,
                    json!({}),
                ),
                post_api(
                    "/init/api/restore/status",
                    json!({}),
                    200,
                    json!({"operation": {"kind": "restore_hosted", "phase": phase, "detail": format!("saw {SECRET_KEY}")}}),
                ),
            ]);
            let (run, _) = run_with(
                &["--hosted", "--recovery-key-stdin", "--no-qr"],
                &t,
                SECRET_KEY,
                false,
            );
            assert_eq!(run.exit_code, 1, "phase={phase}");
            assert!(
                !run.stderr.contains(SECRET_KEY),
                "phase={phase} leaked secret"
            );
            t.assert_done();
        }

        let null_op = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-n"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-n", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-n"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-n"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": null}),
            ),
            post_api(
                "/init/api/restore/hosted/cancel",
                json!({"capability": "cap-n"}),
                200,
                json!({}),
            ),
        ]);
        let (run, _) = run_with(
            &["--hosted", "--recovery-key-stdin", "--no-qr"],
            &null_op,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        null_op.assert_done();
    }

    #[test]
    fn unknown_snapshot_and_multi_backup_after_key_stdin_fail_without_calling_choose_or_abandon() {
        let missing = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-m"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-m", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-m"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-m"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "choose_backup"}}),
            ),
            post_api(
                "/init/api/restore/hosted/backups",
                json!({}),
                200,
                json!({"backups": [{"id": "snap-only", "time": "2026-12-05T00:00:00Z", "subtree": "/journal"}]}),
            ),
        ]);
        let (run, _) = run_with(
            &[
                "--hosted",
                "--recovery-key-stdin",
                "--snapshot",
                "snap-nope",
                "--no-qr",
            ],
            &missing,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.contains("snap-only"), "{}", run.stderr);
        missing.assert_done();

        let multi = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-2"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-2", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-2"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-2"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "choose_backup"}}),
            ),
            post_api(
                "/init/api/restore/hosted/backups",
                json!({}),
                200,
                json!({"backups": [
                    {"id": "snap-1", "time": "2026-12-05T00:00:00Z", "subtree": "/journal"},
                    {"id": "snap-2", "time": "2026-12-04T00:00:00Z", "subtree": "/journal"}
                ]}),
            ),
        ]);
        // Even with tty=true, `--recovery-key-stdin` exhausted stdin so we must refuse non-interactively.
        let (run, _) = run_with(
            &["--hosted", "--recovery-key-stdin", "--no-qr"],
            &multi,
            SECRET_KEY,
            true,
        );
        assert_eq!(run.exit_code, 1);
        assert!(run.stderr.contains("snap-1") && run.stderr.contains("snap-2"));
        multi.assert_done();

        // Duplicate snapshot ID across different subtrees must be refused even with --subtree,
        // because hosted/choose accepts snapshot_id only.
        let dup = ScriptedHttpTransport::new(vec![
            get_state(json!({ "done": false })),
            post_api(
                "/init/api/restore/hosted/prepare",
                json!({}),
                200,
                json!({"capability": "cap-d"}),
            ),
            post_api(
                "/init/api/restore/hosted/key",
                json!({"capability": "cap-d", "recovery_key": SECRET_KEY}),
                200,
                json!({"portal_url": PORTAL_URL}),
            ),
            post_api(
                "/init/api/restore/hosted/arm",
                json!({"capability": "cap-d"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/hosted/activate",
                json!({"capability": "cap-d"}),
                200,
                json!({}),
            ),
            post_api(
                "/init/api/restore/status",
                json!({}),
                200,
                json!({"operation": {"kind": "restore_hosted", "phase": "choose_backup"}}),
            ),
            post_api(
                "/init/api/restore/hosted/backups",
                json!({}),
                200,
                json!({"backups": [
                    {"id": "snap-dup", "time": "2026-12-05T00:00:00Z", "subtree": "/a"},
                    {"id": "snap-dup", "time": "2026-12-05T00:00:00Z", "subtree": "/b"}
                ]}),
            ),
        ]);
        let (run, _) = run_with(
            &[
                "--hosted",
                "--recovery-key-stdin",
                "--snapshot",
                "snap-dup",
                "--subtree",
                "/b",
                "--no-qr",
                "--json",
            ],
            &dup,
            SECRET_KEY,
            false,
        );
        assert_eq!(run.exit_code, 1);
        let dup_json: Value = serde_json::from_str(&run.stdout).expect("dup json");
        assert_eq!(dup_json["status"], "error");
        assert_eq!(dup_json["reason"], "snapshot_selection_ambiguous");
        assert_eq!(dup_json["backups"].as_array().expect("backups").len(), 2);
        dup.assert_done();
    }

    #[test]
    fn parse_options_rejects_argv_recovery_key_conflict_and_non_positive_durations() {
        for bad in [
            vec!["--hosted", "--recovery-key", "SECRET"],
            vec!["--hosted", "--recovery-key=SECRET"],
            vec![
                "--hosted",
                "--recovery-key-stdin",
                "--recovery-key-file",
                "/tmp/k",
            ],
            vec!["--hosted", "--wait-seconds", "0"],
            vec!["--hosted", "--poll-interval", "0"],
            vec!["--hosted", "--poll-interval", "-5"],
        ] {
            let owned: Vec<String> = bad.iter().map(|s| (*s).to_owned()).collect();
            let err = parse_options(&owned, ENGLISH).expect_err("must reject");
            assert_eq!(err.exit_code, EXIT_USAGE, "{bad:?}");
            assert!(!err.stderr.contains("SECRET"), "{bad:?}");
        }
        let parsed = parse_options(
            &[
                "--hosted".to_owned(),
                "--wait-seconds".to_owned(),
                "18446744073709551615".to_owned(),
            ],
            ENGLISH,
        )
        .expect("u64::MAX wait seconds parses");
        assert_eq!(parsed.wait_seconds, u64::MAX);
        assert!(is_safe_https_portal_url(PORTAL_URL));
        assert!(!is_safe_https_portal_url("https:///path"));
        assert!(!is_safe_https_portal_url(
            "https://user@services.solstone.app/enable/backup"
        ));
    }

    #[test]
    fn hosted_restore_bypasses_local_tool_resolution_while_offline_restore_still_resolves() {
        let hosted: Vec<String> = vec!["restore".into(), "--hosted".into()];
        assert!(is_hosted_restore_invocation(&hosted));
        assert_eq!(crate::classify_tool_resolution(&hosted), None);

        let offline: Vec<String> = vec!["restore".into()];
        assert!(!is_hosted_restore_invocation(&offline));
        assert_eq!(crate::classify_tool_resolution(&offline), Some(false));

        let offline_json: Vec<String> = vec!["restore".into(), "--json".into()];
        assert!(!is_hosted_restore_invocation(&offline_json));
        assert_eq!(crate::classify_tool_resolution(&offline_json), Some(false));
    }

    fn reason_rejected(
        error: &str,
        reason_code: Option<&str>,
        detail: Option<&str>,
    ) -> ClientError {
        ClientError::ReasonRejected {
            status: 409,
            error: error.to_owned(),
            reason_code: reason_code.map(str::to_owned),
            detail: detail.map(str::to_owned),
            payload: Box::new(json!({})),
        }
    }

    fn first_line(run: &CliRun) -> &str {
        run.stderr.lines().next().unwrap_or_default().trim()
    }

    #[test]
    fn client_error_run_renders_every_mapped_hosted_reason_hint_without_panicking() {
        let generic = "the restore didn't complete";
        for (code, copy_id) in HOSTED_REASON_HINTS {
            let expected = window::text(ENGLISH, copy_id);
            assert!(!expected.trim().is_empty(), "empty catalog copy for {code}");
            let human = client_error_run(
                ENGLISH,
                false,
                reason_rejected(generic, Some(code), Some("")),
                &[],
            );
            assert_eq!(human.exit_code, EXIT_FAILED);
            let line = first_line(&human);
            assert_eq!(line, expected, "code={code}");
            // Every failure but one whose words are the whole cause leads to help.
            assert_eq!(
                human.stderr.contains("https://support.solstone.app/"),
                !super::super::plain_restore_reason(code),
                "code={code}"
            );
            assert_ne!(line, generic, "code={code} fell back to generic");
            assert_ne!(line, *code, "code={code} printed raw code");

            let json_run = client_error_run(
                ENGLISH,
                true,
                reason_rejected(generic, Some(code), Some("")),
                &[],
            );
            let parsed: Value = serde_json::from_str(&json_run.stdout).expect("valid json");
            assert_eq!(parsed["reason"], *code);
            assert_eq!(parsed["error"], expected, "json error mismatch for {code}");
        }
    }

    #[test]
    fn operation_failure_run_surfaces_reason_hints_and_keeps_json_free_of_code_suffix() {
        for (code, copy_id) in [
            (
                "no_hosted_backup",
                "journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup",
            ),
            (
                "hosted_backup_expired",
                "journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired",
            ),
        ] {
            let expected = window::text(ENGLISH, copy_id);
            let op = json!({
                "kind": "restore_hosted",
                "phase": "refused",
                "reason_code": code,
                "detail": null,
            })
            .as_object()
            .expect("object")
            .clone();
            let human = operation_failure_run(
                ENGLISH,
                false,
                "refused",
                "journal.cli.backup.restore.hosted.error.refused",
                &op,
                &[],
            );
            assert_eq!(human.stderr.trim(), expected, "code={code}");

            let json_run = operation_failure_run(
                ENGLISH,
                true,
                "refused",
                "journal.cli.backup.restore.hosted.error.refused",
                &op,
                &[],
            );
            let parsed: Value = serde_json::from_str(&json_run.stdout).expect("valid json");
            assert_eq!(parsed["reason"], code);
            assert_eq!(parsed["error"], expected, "json code={code}");
            assert!(parsed["detail"].is_null());
        }

        let base_refused = render_for(
            ENGLISH,
            "journal.cli.backup.restore.hosted.error.refused",
            &[],
        );
        let unmapped_op = json!({
            "kind": "restore_hosted",
            "phase": "refused",
            "reason_code": "custom_refusal",
            "detail": null,
        })
        .as_object()
        .expect("object")
        .clone();
        let human = operation_failure_run(
            ENGLISH,
            false,
            "refused",
            "journal.cli.backup.restore.hosted.error.refused",
            &unmapped_op,
            &[],
        );
        assert_eq!(
            human.stderr.trim(),
            format!("{base_refused} (custom_refusal)")
        );

        let json_run = operation_failure_run(
            ENGLISH,
            true,
            "refused",
            "journal.cli.backup.restore.hosted.error.refused",
            &unmapped_op,
            &[],
        );
        let parsed: Value = serde_json::from_str(&json_run.stdout).expect("valid json");
        assert_eq!(parsed["reason"], "custom_refusal");
        assert_eq!(parsed["error"], base_refused);
    }

    #[test]
    fn a_failure_shows_what_was_said_and_where_to_get_help() {
        let help = "get help: https://support.solstone.app/\n";
        let said = format!("synthetic refusal of {SECRET_KEY}");
        let portal = window::text(
            ENGLISH,
            "journal.window.backup.copy.operation.reason.labels.portal.error",
        );
        let op = json!({"phase": "error", "reason_code": "portal_error", "error_text": said})
            .as_object()
            .expect("object")
            .clone();
        let run = |json_out| {
            operation_failure_run(
                ENGLISH,
                json_out,
                "error",
                "journal.cli.backup.restore.hosted.error.failed",
                &op,
                &[SECRET_KEY],
            )
        };
        assert_eq!(
            run(false).stderr,
            format!("{portal}\nsynthetic refusal of <redacted>\n{help}")
        );
        let parsed: Value = serde_json::from_str(&run(true).stdout).expect("valid json");
        assert_eq!(parsed["error"], portal);
        assert_eq!(parsed["error_text"], "synthetic refusal of <redacted>");

        let refused = |json_out| {
            let error = ClientError::ReasonRejected {
                status: 409,
                error: "synthetic".into(),
                reason_code: Some("portal_error".into()),
                detail: None,
                payload: Box::new(json!({"error_text": said, "guidance": "synthetic step"})),
            };
            client_error_run(ENGLISH, json_out, error, &[SECRET_KEY])
        };
        assert_eq!(
            refused(false).stderr,
            format!("{portal}\nsynthetic refusal of <redacted>\nsynthetic step\n{help}")
        );
        let parsed: Value = serde_json::from_str(&refused(true).stdout).expect("valid json");
        assert_eq!(parsed["error_text"], "synthetic refusal of <redacted>");
    }

    #[test]
    fn unmapped_codes_and_integrity_codes_append_suffix_in_human_mode_only() {
        let generic = "the restore didn't complete";
        for code in [
            "restore_source_mismatch",
            "insufficient_free_space",
            "integrity_failed",
            "integrity_unverified",
            "body_rebuild_failed",
        ] {
            let human = client_error_run(
                ENGLISH,
                false,
                reason_rejected(generic, Some(code), Some("")),
                &[],
            );
            let line = first_line(&human);
            assert_eq!(line, format!("{generic} ({code})"));
            assert!(human.stderr.contains("https://support.solstone.app/"));
            assert!(
                !line.contains("was restored"),
                "{code} must not claim journal was restored: {line}"
            );

            let json_run = client_error_run(
                ENGLISH,
                true,
                reason_rejected(generic, Some(code), Some("")),
                &[],
            );
            let parsed: Value = serde_json::from_str(&json_run.stdout).expect("valid json");
            assert_eq!(parsed["reason"], code);
            assert_eq!(parsed["error"], generic);
        }
    }

    #[test]
    fn client_error_run_redacts_secret_across_truncation_cut_and_escapes_ansi() {
        let generic = "the restore didn't complete";
        let straddling = format!("{}{SECRET_KEY}{}", "a".repeat(2030), "b".repeat(50));
        let human = client_error_run(
            ENGLISH,
            false,
            reason_rejected(generic, Some(&straddling), None),
            &[SECRET_KEY],
        );
        assert!(!human.stderr.contains(SECRET_KEY));
        assert!(
            !human.stderr.contains(&SECRET_KEY[..6]),
            "secret prefix leaked across 2036-scalar truncation boundary: {}",
            human.stderr
        );

        let ansi = client_error_run(
            ENGLISH,
            false,
            reason_rejected(generic, Some("\x1b[31mbad\n"), None),
            &[],
        );
        assert!(
            !ansi.stderr.contains('\x1b'),
            "raw ESC leaked: {:?}",
            ansi.stderr
        );
        assert_eq!(
            ansi.stderr.trim_end_matches('\n').matches('\n').count(),
            1,
            "raw newline leaked: {:?}",
            ansi.stderr
        );
        assert!(ansi.stderr.contains("bad"), "{:?}", ansi.stderr);
    }

    #[test]
    fn client_error_run_handles_whitespace_detail_precedence_and_exact_compare() {
        let generic = "the restore didn't complete";
        let invalid_key_copy = window::text(
            ENGLISH,
            "journal.window.backup.copy.operation.reason.labels.invalid.key",
        );

        // Whitespace-padded reason code resolves mapped hint.
        let padded = client_error_run(
            ENGLISH,
            false,
            reason_rejected(generic, Some(" invalid_key "), None),
            &[],
        );
        assert_eq!(first_line(&padded), invalid_key_copy);

        // Whitespace-only reason code leaves bare base (no empty parens).
        let blank = client_error_run(
            ENGLISH,
            false,
            reason_rejected(generic, Some("   "), None),
            &[],
        );
        assert_eq!(first_line(&blank), generic);
        assert!(!blank.stderr.contains("()"));

        // Whitespace-only detail and detail == base both fall through to reason_code.
        for redundant_detail in ["   ", generic] {
            let run = client_error_run(
                ENGLISH,
                false,
                reason_rejected(generic, Some("invalid_key"), Some(redundant_detail)),
                &[],
            );
            assert_eq!(first_line(&run), invalid_key_copy);
        }

        // Distinct non-empty detail wins over reason_code.
        let distinct = client_error_run(
            ENGLISH,
            false,
            reason_rejected(generic, Some("invalid_key"), Some("specific cause")),
            &[],
        );
        assert_eq!(first_line(&distinct), format!("{generic}: specific cause"));

        // Exact trimmed compare keeps `(failed)` against `"restore failed"`.
        let substr = client_error_run(
            ENGLISH,
            false,
            reason_rejected("restore failed", Some("failed"), None),
            &[],
        );
        assert_eq!(first_line(&substr), "restore failed (failed)");
    }
}
