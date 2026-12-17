// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only MCP connection readiness and local coding-agent setup helper.
//!
//! `solstone mcp` / `solstone journal mcp connect [--json]` inspects journal
//! config, door state records, the loopback protected-resource metadata probe,
//! and the OAuth pairing window without mutating state or emitting secrets.

use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use jiff::{SignedDuration, Timestamp};
use serde::Serialize;
use serde_json::Value;
use solstone_core::{
    OAuthStore, read_byo_door_state, read_lan_door_state, read_local_door_state,
    read_mcp_owner_state,
};
use solstone_core_cli_copy::Value as CopyValue;
use solstone_core_journal_config::{
    ByoHostnameConfigStatus, LocalDoorConfig, MCP_LAN_DOOR_PORT, MCP_LOCAL_DOOR_PORT,
    MCP_LOCAL_DOOR_RESOURCE, McpEndpointCapability, byo_hostname_config, lan_door_enabled,
    local_door_config, mcp_endpoint_capability, read_journal_config,
};

const SCHEMA: &str = "solstone-mcp-connect-v1";
const OPEN_AGENTS_COMMAND: &str = "solstone journal open /app/agents/";
const DOOR_STATE_MIN_AGE: SignedDuration = SignedDuration::from_secs(-5);
const DOOR_STATE_MAX_AGE: SignedDuration = SignedDuration::from_secs(35);
const PROBE_TIMEOUT: Duration = Duration::from_millis(500);
const PROBE_MAX_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct McpConnectReport {
    pub(crate) schema: &'static str,
    pub(crate) journal_initialized: bool,
    pub(crate) local_door: LocalDoorReport,
    pub(crate) pairing_window: PairingWindowReport,
    pub(crate) remote_doors: RemoteDoorsReport,
    pub(crate) open_agents_command: &'static str,
    pub(crate) clients: ClientsReport,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct LocalDoorReport {
    pub(crate) url: String,
    pub(crate) enabled: bool,
    pub(crate) reachable: bool,
    pub(crate) status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct PairingWindowReport {
    pub(crate) open: bool,
    pub(crate) status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) expires_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct RemoteDoorsReport {
    pub(crate) lan: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) solstone_me: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) byo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ClientConnectSpec {
    pub(crate) add: String,
    pub(crate) authenticate: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ClientsReport {
    pub(crate) claude_code: ClientConnectSpec,
    pub(crate) codex: ClientConnectSpec,
    pub(crate) gemini_cli: ClientConnectSpec,
    pub(crate) grok_build: ClientConnectSpec,
}

#[derive(Debug)]
pub(crate) struct McpConnectEvaluation {
    pub(crate) report: McpConnectReport,
    pub(crate) unavailable: bool,
}

pub(crate) fn run(journal_root: &Path, json_output: bool, locale: &str) -> ExitCode {
    let evaluation = evaluate(journal_root, Timestamp::now(), || {
        probe_local_door_prm(MCP_LOCAL_DOOR_PORT, MCP_LOCAL_DOOR_RESOURCE)
    });
    if json_output {
        match serde_json::to_string_pretty(&evaluation.report) {
            Ok(rendered) => println!("{rendered}"),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(crate::EXIT_INTERNAL_FAILURE);
            }
        }
    } else {
        for error in &evaluation.report.errors {
            eprintln!("{error}");
        }
        print!("{}", render_human(&evaluation.report, locale));
    }
    if evaluation.unavailable {
        ExitCode::from(crate::EXIT_UNAVAILABLE)
    } else {
        ExitCode::SUCCESS
    }
}

fn default_clients(local_url: &str) -> ClientsReport {
    ClientsReport {
        claude_code: ClientConnectSpec {
            add: format!("claude mcp add --transport http journal \"{local_url}\""),
            authenticate: "/mcp",
        },
        codex: ClientConnectSpec {
            add: format!("codex mcp add journal --url \"{local_url}\""),
            authenticate: "codex mcp login journal",
        },
        gemini_cli: ClientConnectSpec {
            add: format!("gemini mcp add --transport http journal \"{local_url}\""),
            authenticate: "/mcp auth journal",
        },
        grok_build: ClientConnectSpec {
            add: format!("grok mcp add --scope project --transport http journal \"{local_url}\""),
            authenticate: "/mcps",
        },
    }
}

fn state_is_fresh(observed_at: Timestamp, now: Timestamp) -> bool {
    let age = now.duration_since(observed_at);
    age >= DOOR_STATE_MIN_AGE && age <= DOOR_STATE_MAX_AGE
}

fn format_lan_url(address: &str) -> String {
    match address.parse::<IpAddr>() {
        Ok(IpAddr::V6(v6)) => format!("https://[{v6}]:{MCP_LAN_DOOR_PORT}/mcp"),
        _ => format!("https://{address}:{MCP_LAN_DOOR_PORT}/mcp"),
    }
}

fn format_https_mcp_url(host_or_url: &str) -> Option<String> {
    let trimmed = host_or_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return None;
    }
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let host = without_scheme
        .strip_suffix("/mcp")
        .unwrap_or(without_scheme);
    if host.is_empty() {
        return None;
    }
    Some(format!("https://{host}/mcp"))
}

pub(crate) fn evaluate(
    journal_root: &Path,
    now: Timestamp,
    probe_local: impl FnOnce() -> bool,
) -> McpConnectEvaluation {
    let local_url = MCP_LOCAL_DOOR_RESOURCE.to_owned();
    let clients = default_clients(&local_url);
    if !journal_root.is_dir() {
        return McpConnectEvaluation {
            report: McpConnectReport {
                schema: SCHEMA,
                journal_initialized: false,
                local_door: LocalDoorReport {
                    url: local_url,
                    enabled: false,
                    reachable: false,
                    status: "not_running",
                },
                pairing_window: PairingWindowReport {
                    open: false,
                    status: "closed",
                    expires_at: None,
                },
                remote_doors: RemoteDoorsReport::default(),
                open_agents_command: OPEN_AGENTS_COMMAND,
                clients,
                errors: Vec::new(),
            },
            unavailable: false,
        };
    }

    let mut unavailable = false;
    let mut errors = Vec::new();
    let config_read = read_journal_config(journal_root);

    let local_door = match &config_read {
        Err(error) => {
            unavailable = true;
            errors.push(format!(
                "could not read journal config: {}",
                error.render("en-US")
            ));
            LocalDoorReport {
                url: local_url.clone(),
                enabled: false,
                reachable: false,
                status: "config_error",
            }
        }
        Ok(read) => match local_door_config(read) {
            LocalDoorConfig::Invalid => {
                unavailable = true;
                errors.push("local_door configuration in journal.json is invalid".to_owned());
                LocalDoorReport {
                    url: local_url.clone(),
                    enabled: false,
                    reachable: false,
                    status: "config_error",
                }
            }
            LocalDoorConfig::Off => LocalDoorReport {
                url: local_url.clone(),
                enabled: false,
                reachable: false,
                status: "disabled",
            },
            LocalDoorConfig::On => {
                // Reconcile against this journal's own local-door state record
                // before trusting a loopback probe, so another process holding
                // port 7659 cannot spoof readiness.
                match read_local_door_state(journal_root) {
                    Some(state) if state_is_fresh(state.observed_at, now) => {
                        if state.listening {
                            if probe_local() {
                                LocalDoorReport {
                                    url: local_url.clone(),
                                    enabled: true,
                                    reachable: true,
                                    status: "listening",
                                }
                            } else {
                                LocalDoorReport {
                                    url: local_url.clone(),
                                    enabled: true,
                                    reachable: false,
                                    status: "unreachable",
                                }
                            }
                        } else if state.reason.as_deref() == Some("port_in_use") {
                            LocalDoorReport {
                                url: local_url.clone(),
                                enabled: true,
                                reachable: false,
                                status: "port_in_use",
                            }
                        } else {
                            LocalDoorReport {
                                url: local_url.clone(),
                                enabled: true,
                                reachable: false,
                                status: "not_running",
                            }
                        }
                    }
                    _ => LocalDoorReport {
                        url: local_url.clone(),
                        enabled: true,
                        reachable: false,
                        status: "not_running",
                    },
                }
            }
        },
    };

    let pairing_window = match OAuthStore::open(journal_root).current_pairing_code() {
        Ok(Some(summary)) if summary.expires_at > now => {
            if summary.locked {
                PairingWindowReport {
                    open: false,
                    status: "locked",
                    expires_at: None,
                }
            } else if summary.door.as_deref() == Some("local") {
                PairingWindowReport {
                    open: true,
                    status: "open",
                    expires_at: Some(solstone_core_time::utc_iso(summary.expires_at)),
                }
            } else {
                PairingWindowReport {
                    open: false,
                    status: "other_door",
                    expires_at: None,
                }
            }
        }
        Ok(_) => PairingWindowReport {
            open: false,
            status: "closed",
            expires_at: None,
        },
        Err(error) => {
            unavailable = true;
            errors.push(format!("could not read OAuth store: {error}"));
            PairingWindowReport {
                open: false,
                status: "unavailable",
                expires_at: None,
            }
        }
    };

    let remote_doors = match &config_read {
        Ok(read) => {
            let lan = if lan_door_enabled(read) {
                match read_lan_door_state(journal_root) {
                    Some(state) if state_is_fresh(state.observed_at, now) && state.listening => {
                        state
                            .addresses
                            .unwrap_or_default()
                            .into_iter()
                            .filter(|addr| addr.listening)
                            .map(|addr| format_lan_url(&addr.address))
                            .collect()
                    }
                    _ => Vec::new(),
                }
            } else {
                Vec::new()
            };

            let solstone_me = if matches!(
                mcp_endpoint_capability(read),
                Ok(McpEndpointCapability::Enabled)
            ) {
                read_mcp_owner_state(journal_root)
                    .filter(|state| state_is_fresh(state.observed_at, now) && state.status == "on")
                    .and_then(|state| state.address.as_deref().and_then(format_https_mcp_url))
            } else {
                None
            };

            let byo = match byo_hostname_config(read) {
                ByoHostnameConfigStatus::Configured(cfg) if cfg.enabled => {
                    cfg.hostname.as_deref().and_then(|hostname| {
                        let state = read_byo_door_state(journal_root)?;
                        let fresh = state_is_fresh(state.observed_at, now);
                        if fresh
                            && state.enabled
                            && state.hostname.as_deref() == Some(hostname)
                            && state.generation == cfg.generation
                            && state.socket_listening
                            && state.certificate_active
                        {
                            format_https_mcp_url(hostname)
                        } else {
                            None
                        }
                    })
                }
                _ => None,
            };

            RemoteDoorsReport {
                lan,
                solstone_me,
                byo,
            }
        }
        Err(_) => RemoteDoorsReport::default(),
    };

    McpConnectEvaluation {
        report: McpConnectReport {
            schema: SCHEMA,
            journal_initialized: true,
            local_door,
            pairing_window,
            remote_doors,
            open_agents_command: OPEN_AGENTS_COMMAND,
            clients,
            errors,
        },
        unavailable,
    }
}

pub(crate) fn render_human(report: &McpConnectReport, locale: &str) -> String {
    let mut out = String::new();
    if !report.journal_initialized {
        let _ = writeln!(
            out,
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.host.mcp.connect.uninitialized",
                &[],
            )
        );
        return out;
    }

    let port_text = MCP_LOCAL_DOOR_PORT.to_string();
    let local_line = match report.local_door.status {
        "listening" => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.listening",
            &[("url", CopyValue::String(&report.local_door.url))],
        ),
        "disabled" => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.disabled",
            &[("url", CopyValue::String(&report.local_door.url))],
        ),
        "port_in_use" => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.port.in.use",
            &[
                ("url", CopyValue::String(&report.local_door.url)),
                ("port", CopyValue::String(&port_text)),
            ],
        ),
        "unreachable" => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.unreachable",
            &[("url", CopyValue::String(&report.local_door.url))],
        ),
        "config_error" => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.config.error",
            &[("url", CopyValue::String(&report.local_door.url))],
        ),
        _ => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.local.not.running",
            &[("url", CopyValue::String(&report.local_door.url))],
        ),
    };
    let _ = writeln!(out, "{local_line}");

    match report.pairing_window.status {
        "open" => {
            let expires_at = report.pairing_window.expires_at.as_deref().unwrap_or("");
            let _ = writeln!(
                out,
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.host.mcp.connect.pairing.open",
                    &[("expires_at", CopyValue::String(expires_at))],
                )
            );
        }
        "locked" => {
            let _ = writeln!(
                out,
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.host.mcp.connect.pairing.locked",
                    &[],
                )
            );
            let _ = writeln!(out, "  {}", report.open_agents_command);
        }
        "other_door" => {
            let _ = writeln!(
                out,
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.host.mcp.connect.pairing.other.door",
                    &[],
                )
            );
            let _ = writeln!(out, "  {}", report.open_agents_command);
        }
        "unavailable" => {
            let _ = writeln!(
                out,
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.host.mcp.connect.pairing.unavailable",
                    &[],
                )
            );
        }
        _ => {
            let _ = writeln!(
                out,
                "{}",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.host.mcp.connect.pairing.closed",
                    &[],
                )
            );
            let _ = writeln!(out, "  {}", report.open_agents_command);
        }
    }

    if !report.remote_doors.lan.is_empty()
        || report.remote_doors.solstone_me.is_some()
        || report.remote_doors.byo.is_some()
    {
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "{}",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.host.mcp.connect.remote.heading",
                &[],
            )
        );
        for url in &report.remote_doors.lan {
            let _ = writeln!(out, "  lan:         {url}");
        }
        if let Some(url) = &report.remote_doors.solstone_me {
            let _ = writeln!(out, "  solstone.me: {url}");
        }
        if let Some(url) = &report.remote_doors.byo {
            let _ = writeln!(out, "  domain:      {url}");
        }
    }

    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "{}",
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.clients.heading",
            &[],
        )
    );
    let _ = writeln!(
        out,
        "  Claude Code: {}  ({})",
        report.clients.claude_code.add, report.clients.claude_code.authenticate
    );
    let _ = writeln!(
        out,
        "  Codex:       {}  ({})",
        report.clients.codex.add, report.clients.codex.authenticate
    );
    let _ = writeln!(
        out,
        "  Gemini CLI:  {}  ({})",
        report.clients.gemini_cli.add, report.clients.gemini_cli.authenticate
    );
    let _ = writeln!(
        out,
        "  Grok Build:  {}  ({})",
        report.clients.grok_build.add, report.clients.grok_build.authenticate
    );
    let _ = writeln!(
        out,
        "{}",
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.host.mcp.connect.clients.footer",
            &[],
        )
    );
    out
}

pub(crate) fn probe_local_door_prm(port: u16, expected_resource: &str) -> bool {
    let deadline = Instant::now() + PROBE_TIMEOUT;
    let candidates = [
        SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
    ];
    for addr in candidates {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        if remaining.is_zero() {
            break;
        }
        if probe_single_loopback(addr, port, expected_resource, remaining) {
            return true;
        }
    }
    false
}

fn probe_single_loopback(
    addr: SocketAddr,
    port: u16,
    expected_resource: &str,
    timeout: Duration,
) -> bool {
    let deadline = Instant::now() + timeout;
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
        return false;
    };
    if remaining.is_zero() {
        return false;
    }
    let _ = stream.set_write_timeout(Some(remaining));
    let request = format!(
        "GET /.well-known/oauth-protected-resource HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if response.len() >= PROBE_MAX_BYTES {
            break;
        }
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return false;
        };
        if remaining.is_zero() {
            return false;
        }
        let _ = stream.set_read_timeout(Some(remaining));
        let budget = PROBE_MAX_BYTES - response.len();
        let cap = chunk.len().min(budget);
        match stream.read(&mut chunk[..cap]) {
            Ok(0) => break,
            Ok(n) => response.extend_from_slice(&chunk[..n]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
    }
    parse_prm_response(&response, expected_resource)
}

fn parse_prm_response(bytes: &[u8], expected_resource: &str) -> bool {
    let Some(split) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let head = match std::str::from_utf8(&bytes[..split]) {
        Ok(text) => text,
        Err(_) => return false,
    };
    let mut lines = head.split("\r\n");
    let Some(status_line) = lines.next() else {
        return false;
    };
    let mut parts = status_line.split_whitespace();
    let Some(version) = parts.next() else {
        return false;
    };
    let Some(code) = parts.next() else {
        return false;
    };
    if !(version == "HTTP/1.1" || version == "HTTP/1.0") || code != "200" {
        return false;
    }
    let is_chunked = lines.any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.trim().eq_ignore_ascii_case("transfer-encoding")
                && value
                    .split(',')
                    .any(|token| token.trim().eq_ignore_ascii_case("chunked"))
        })
    });
    let raw_body = &bytes[split + 4..];
    let decoded;
    let body = if is_chunked {
        let Some(chunks) = decode_chunked(raw_body) else {
            return false;
        };
        decoded = chunks;
        decoded.as_slice()
    } else {
        raw_body
    };
    let Ok(json) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    json.get("resource").and_then(Value::as_str) == Some(expected_resource)
}

fn decode_chunked(mut input: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let line_end = input.windows(2).position(|window| window == b"\r\n")?;
        let size_line = std::str::from_utf8(&input[..line_end]).ok()?;
        let size_hex = size_line.split(';').next()?.trim();
        let size = usize::from_str_radix(size_hex, 16).ok()?;
        input = &input[line_end + 2..];
        if size == 0 {
            return Some(out);
        }
        let chunk_end = size.checked_add(2)?;
        if input.len() < chunk_end || &input[size..chunk_end] != b"\r\n" {
            return None;
        }
        out.extend_from_slice(&input[..size]);
        input = &input[chunk_end..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core::{
        ByoDoorState, LanAddressState, LanDoorState, LocalDoorState, McpOwnerState, TokenStore,
    };
    use tempfile::TempDir;

    fn write_json_file(path: &Path, value: &impl Serialize) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
    }

    fn write_local_state(
        root: &Path,
        listening: bool,
        observed_at: Timestamp,
        reason: Option<&str>,
    ) {
        write_json_file(
            &root.join("mcp-endpoint/local-door-state.json"),
            &LocalDoorState {
                listening,
                observed_at,
                reason: reason.map(str::to_owned),
            },
        );
    }

    #[test]
    fn uninitialized_journal_returns_clean_report() {
        let temp = TempDir::new().unwrap();
        let missing = temp.path().join("does-not-exist");
        let eval = evaluate(&missing, Timestamp::now(), || true);
        assert!(!eval.unavailable);
        assert!(!eval.report.journal_initialized);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "not_running");
        assert!(
            !missing.exists(),
            "mcp connect must never create a journal dir"
        );
    }

    #[test]
    fn local_door_reconciliation_rejects_port_squatter_when_disabled_or_unowned() {
        let now = Timestamp::now();

        // 1. Disabled in config, even if loopback answers 200 PRM.
        let disabled_dir = TempDir::new().unwrap();
        write_json_file(
            &disabled_dir.path().join("config/journal.json"),
            &serde_json::json!({ "mcp_endpoint": { "local_door": false } }),
        );
        write_local_state(disabled_dir.path(), true, now, None);
        let eval = evaluate(disabled_dir.path(), now, || true);
        assert!(!eval.unavailable);
        assert!(!eval.report.local_door.enabled);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "disabled");

        // 2. Fresh state says port_in_use, even if squatter answers 200 PRM.
        let squatted_dir = TempDir::new().unwrap();
        write_local_state(squatted_dir.path(), false, now, Some("port_in_use"));
        let eval = evaluate(squatted_dir.path(), now, || true);
        assert!(!eval.unavailable);
        assert!(eval.report.local_door.enabled);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "port_in_use");

        // 3. State absent or stale, even if loopback answers 200 PRM.
        let absent_dir = TempDir::new().unwrap();
        let eval = evaluate(absent_dir.path(), now, || true);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "not_running");

        let stale_dir = TempDir::new().unwrap();
        write_local_state(
            stale_dir.path(),
            true,
            now - SignedDuration::from_secs(60),
            None,
        );
        let eval = evaluate(stale_dir.path(), now, || true);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "not_running");

        // 4. Fresh listening state + probe succeeds -> listening.
        let live_dir = TempDir::new().unwrap();
        write_local_state(live_dir.path(), true, now, None);
        let eval = evaluate(live_dir.path(), now, || true);
        assert!(eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "listening");

        // 5. Fresh listening state + probe fails -> unreachable.
        let eval = evaluate(live_dir.path(), now, || false);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "unreachable");

        // 6. Corrupt config -> config_error + unavailable.
        let corrupt_dir = TempDir::new().unwrap();
        std::fs::create_dir_all(corrupt_dir.path().join("config")).unwrap();
        std::fs::write(corrupt_dir.path().join("config/journal.json"), "{bad").unwrap();
        let eval = evaluate(corrupt_dir.path(), now, || true);
        assert!(eval.unavailable);
        assert!(!eval.report.local_door.reachable);
        assert_eq!(eval.report.local_door.status, "config_error");
    }

    #[test]
    fn pairing_window_distinguishes_local_locked_other_door_corrupt_and_emits_no_secrets() {
        let now = Timestamp::now();
        let dir = TempDir::new().unwrap();
        write_local_state(dir.path(), true, now, None);

        // Create a real bearer token and a real local pairing code; verify neither
        // plaintext secret appears anywhere in JSON or human output.
        let token = TokenStore::open(dir.path())
            .create("test-script")
            .expect("create bearer token");
        let pairing = OAuthStore::open(dir.path())
            .generate_pairing_code_with_door("local")
            .expect("mint local pairing code");

        let eval = evaluate(dir.path(), now, || true);
        assert!(!eval.unavailable);
        assert!(eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "open");
        assert!(eval.report.pairing_window.expires_at.is_some());

        let json_out = serde_json::to_string(&eval.report).unwrap();
        let human_out = render_human(&eval.report, "en-US");
        for rendered in [&json_out, &human_out] {
            assert!(
                !rendered.contains(&pairing.code),
                "raw pairing code leaked into output"
            );
            assert!(
                !rendered.contains(&token.token),
                "raw bearer token leaked into output"
            );
        }

        // Another door's pairing code (LAN) is NOT open for local loopback.
        let lan_pairing = OAuthStore::open(dir.path())
            .generate_pairing_code_with_door("lan")
            .expect("mint lan pairing code");
        let eval = evaluate(dir.path(), now, || true);
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "other_door");
        assert!(eval.report.pairing_window.expires_at.is_none());
        assert!(
            !serde_json::to_string(&eval.report)
                .unwrap()
                .contains(&lan_pairing.code)
        );

        // Locked local pairing code is NOT open for local loopback.
        let _ = OAuthStore::open(dir.path())
            .generate_pairing_code_with_door("local")
            .expect("mint local pairing code");
        let oauth_path = dir.path().join("mcp-endpoint/oauth.json");
        let mut oauth_doc: Value =
            serde_json::from_slice(&std::fs::read(&oauth_path).unwrap()).unwrap();
        oauth_doc["pairing"]["locked"] = Value::Bool(true);
        std::fs::write(&oauth_path, serde_json::to_vec(&oauth_doc).unwrap()).unwrap();
        let eval = evaluate(dir.path(), now, || true);
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "locked");

        // Unbound pairing code (door: null) is NOT open for local loopback.
        let _ = OAuthStore::open(dir.path())
            .generate_pairing_code_with_door("local")
            .expect("mint local pairing code");
        let mut unbound_doc: Value =
            serde_json::from_slice(&std::fs::read(&oauth_path).unwrap()).unwrap();
        unbound_doc["pairing"]["door"] = Value::Null;
        std::fs::write(&oauth_path, serde_json::to_vec(&unbound_doc).unwrap()).unwrap();
        let eval = evaluate(dir.path(), now, || true);
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "other_door");

        // Expired local pairing code (now >= expires_at) is closed.
        let fresh_pairing = OAuthStore::open(dir.path())
            .generate_pairing_code_with_door("local")
            .expect("mint local pairing code");
        let eval = evaluate(
            dir.path(),
            fresh_pairing.expires_at + SignedDuration::from_secs(1),
            || true,
        );
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "closed");

        // Revoked / absent pairing code -> closed.
        OAuthStore::open(dir.path()).revoke_pairing_code().unwrap();
        let eval = evaluate(dir.path(), now, || true);
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "closed");

        // Corrupt oauth.json -> unavailable + non-zero exit signal.
        std::fs::write(&oauth_path, "{corrupt").unwrap();
        let eval = evaluate(dir.path(), now, || true);
        assert!(eval.unavailable);
        assert!(!eval.report.pairing_window.open);
        assert_eq!(eval.report.pairing_window.status, "unavailable");
    }

    #[test]
    fn remote_doors_honor_freshness_and_active_status() {
        let now = Timestamp::now();
        let stale = now - SignedDuration::from_secs(90);
        let dir = TempDir::new().unwrap();
        write_json_file(
            &dir.path().join("config/journal.json"),
            &serde_json::json!({
                "mcp_endpoint": {
                    "enabled": true,
                    "lan_door": true,
                    "byo_hostname": {
                        "hostname": "journal.example.com",
                        "enabled": true,
                        "generation": 2
                    }
                }
            }),
        );
        // Fresh active remote doors
        write_json_file(
            &dir.path().join("mcp-endpoint/lan-door-state.json"),
            &LanDoorState {
                listening: true,
                observed_at: now,
                reason: None,
                fingerprint: None,
                addresses: Some(vec![
                    LanAddressState {
                        address: "192.168.1.42".to_owned(),
                        listening: true,
                        reason: None,
                    },
                    LanAddressState {
                        address: "10.0.0.9".to_owned(),
                        listening: false,
                        reason: Some("not_bound".to_owned()),
                    },
                ]),
            },
        );
        write_json_file(
            &dir.path().join("mcp-endpoint/owner-state.json"),
            &McpOwnerState {
                schema: 1,
                status: "on".to_owned(),
                address: Some("abc.solstone.me".to_owned()),
                address_leg: "done".to_owned(),
                certificate_leg: "done".to_owned(),
                relay_leg: "done".to_owned(),
                detail: None,
                next_attempt_at: None,
                observed_at: now,
            },
        );
        write_json_file(
            &dir.path().join("mcp-endpoint/byo-door-state.json"),
            &ByoDoorState {
                hostname: Some("journal.example.com".to_owned()),
                enabled: true,
                generation: 2,
                account_uri: None,
                caa: None,
                dns_verdict: Some("admitted".to_owned()),
                dns_observed_at: Some(now),
                socket_listening: true,
                certificate_active: true,
                socket_path: None,
                socket_blocker: None,
                next_action: None,
                relay_state: "connected".to_owned(),
                relay_detail: None,
                relay_observed_at: Some(now),
                dns_addresses: Vec::new(),
                observed_at: now,
            },
        );

        let eval = evaluate(dir.path(), now, || false);
        assert_eq!(
            eval.report.remote_doors.lan,
            vec![format!("https://192.168.1.42:{MCP_LAN_DOOR_PORT}/mcp")]
        );
        assert_eq!(
            eval.report.remote_doors.solstone_me.as_deref(),
            Some("https://abc.solstone.me/mcp")
        );
        assert_eq!(
            eval.report.remote_doors.byo.as_deref(),
            Some("https://journal.example.com/mcp")
        );

        // Stale remote doors must be omitted.
        write_json_file(
            &dir.path().join("mcp-endpoint/lan-door-state.json"),
            &LanDoorState {
                listening: true,
                observed_at: stale,
                reason: None,
                fingerprint: None,
                addresses: Some(vec![LanAddressState {
                    address: "192.168.1.42".to_owned(),
                    listening: true,
                    reason: None,
                }]),
            },
        );
        write_json_file(
            &dir.path().join("mcp-endpoint/owner-state.json"),
            &McpOwnerState {
                schema: 1,
                status: "on".to_owned(),
                address: Some("abc.solstone.me".to_owned()),
                address_leg: "done".to_owned(),
                certificate_leg: "done".to_owned(),
                relay_leg: "done".to_owned(),
                detail: None,
                next_attempt_at: None,
                observed_at: stale,
            },
        );
        write_json_file(
            &dir.path().join("mcp-endpoint/byo-door-state.json"),
            &ByoDoorState {
                hostname: Some("journal.example.com".to_owned()),
                enabled: true,
                generation: 2,
                account_uri: None,
                caa: None,
                dns_verdict: Some("admitted".to_owned()),
                dns_observed_at: Some(stale),
                socket_listening: true,
                certificate_active: true,
                socket_path: None,
                socket_blocker: None,
                next_action: None,
                relay_state: "connected".to_owned(),
                relay_detail: None,
                relay_observed_at: Some(stale),
                dns_addresses: Vec::new(),
                observed_at: stale,
            },
        );
        let eval = evaluate(dir.path(), now, || false);
        assert!(eval.report.remote_doors.lan.is_empty());
        assert!(eval.report.remote_doors.solstone_me.is_none());
        assert!(eval.report.remote_doors.byo.is_none());
    }

    #[test]
    fn parse_prm_response_handles_plain_chunked_and_rejects_mismatch() {
        let plain = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"resource\":\"http://127.0.0.1:7659/mcp\"}";
        assert!(parse_prm_response(plain, MCP_LOCAL_DOOR_RESOURCE));
        assert!(!parse_prm_response(plain, "http://127.0.0.1:9999/mcp"));

        let body = "{\"resource\":\"http://127.0.0.1:7659/mcp\"}";
        let chunked = format!(
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{body}\r\n0\r\n\r\n",
            body.len()
        );
        assert!(parse_prm_response(
            chunked.as_bytes(),
            MCP_LOCAL_DOOR_RESOURCE
        ));

        let overflow_chunk = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\nabc\r\n0\r\n\r\n";
        assert!(!parse_prm_response(overflow_chunk, MCP_LOCAL_DOOR_RESOURCE));

        let not_found =
            b"HTTP/1.1 404 Not Found\r\n\r\n{\"resource\":\"http://127.0.0.1:7659/mcp\"}";
        assert!(!parse_prm_response(not_found, MCP_LOCAL_DOOR_RESOURCE));
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod full_tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn loopback_prm_probe_succeeds_against_live_listener_and_rejects_wrong_resource() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            for body in [
                "{\"resource\":\"http://127.0.0.1:7659/mcp\"}",
                "{\"resource\":\"http://127.0.0.1:9999/mcp\"}",
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut req = [0u8; 512];
                let _ = stream.read(&mut req);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        assert!(probe_local_door_prm(port, MCP_LOCAL_DOOR_RESOURCE));
        assert!(!probe_local_door_prm(port, MCP_LOCAL_DOOR_RESOURCE));
        server.join().unwrap();
    }
}
