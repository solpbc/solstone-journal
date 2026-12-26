// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_cli_copy::{Value as CopyValue, display_for, render_for};
use std::collections::BTreeMap;
use std::fmt::Write as _;
#[cfg(unix)]
use std::os::unix::fs::FileTypeExt;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use solstone_core_assets::canonical_host_pair;
use solstone_core_callosum::{CallosumEnvelope, CallosumSocketConnection};
#[cfg(test)]
use solstone_core_local::install::ced_readiness::CED_READY_DETAIL;
use solstone_core_local::install::ced_readiness::CedVerdict;
#[cfg(test)]
use solstone_core_local::install::rfdetr_readiness::RFDETR_READY_DETAIL;
use solstone_core_local::install::rfdetr_readiness::RfdetrReadiness;
use solstone_core_system::process::SystemProcessInstanceSource;
use solstone_core_system::status_wire::{
    CrashedWireRow, HeldWireRow, QueueHoldWireRow, RecentTaskWireRow, ScheduleWireRow,
    ServiceWireRow, StaleHeartbeatDetailWireRow, TaskWireRow,
};
use solstone_core_system_health::{
    SyncRescanDiagnosis, describe_sync_rescan_in, sanitize_for_terminal,
};
use tokio::time::{Instant, timeout};

const STATUS_TIMEOUT: Duration = Duration::from_secs(10);
const STATUS_SYNC_DIAGNOSTIC_FILENAME: &str = "status-diagnostic.check";

fn deadline_after(limit: Duration) -> Instant {
    Instant::now() + limit
}

pub(super) fn run(verbose: bool, debug: bool) -> std::process::ExitCode {
    let _ = (verbose, debug);
    let journal = match super::resolve_process_journal_path() {
        Ok(journal) => journal.path,
        Err(error) => return super::print_journal_error(error),
    };
    let (os, arch) = canonical_host_pair(std::env::consts::OS, std::env::consts::ARCH);
    let socket_path = journal.join("health").join("callosum.sock");
    let fetch = match inspect_socket(&socket_path) {
        SocketInspection::InvalidUtf8 => Err(PresentedHealthError::InvalidUtf8),
        #[cfg(not(windows))]
        SocketInspection::NotFound => Err(PresentedHealthError::NotFound {
            path: socket_path
                .to_str()
                .expect("checked before inspection")
                .to_owned(),
        }),
        SocketInspection::NotRunning => Err(PresentedHealthError::NotRunning),
        #[cfg(not(windows))]
        SocketInspection::NotInspectable(reason) => {
            Err(PresentedHealthError::NotInspectable { reason })
        }
        SocketInspection::Present => {
            match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime
                    .block_on(fetch_status(&socket_path))
                    .map_err(PresentedHealthError::Fetch),
                Err(error) => Err(PresentedHealthError::RuntimeUnavailable {
                    message: error.to_string(),
                }),
            }
        }
    };
    // Model verification and helper startup are independent of the resident's
    // status exchange. They must not consume its ten-second receive budget.
    #[cfg(windows)]
    let ced = solstone_core_check::evaluate_host_ced_in(crate::host_locale(), &journal, os, arch);
    #[cfg(not(windows))]
    let ced = solstone_core_check::evaluate_host_ced(&journal, os, arch);
    let rfdetr = evaluate_host_rfdetr(&journal, os, arch);
    let sync_diagnosis = should_rescan_sync(&fetch)
        .then(|| no_supervisor_sync_diagnosis(&journal))
        .flatten();
    let (stdout, stderr, code) = present_health(&ced, &rfdetr, fetch, os, arch);
    let (stdout, stderr, code) = match sync_diagnosis {
        Some(message) => (
            stdout,
            format!("{message}\n"),
            std::process::ExitCode::FAILURE,
        ),
        None => (stdout, stderr, code),
    };
    print!("{stdout}");
    eprint!("{stderr}");
    code
}

use solstone_core_check::evaluate_host_rfdetr;

fn no_supervisor_sync_diagnosis(journal: &Path) -> Option<String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |duration| duration.as_secs_f64());
    let process_source = SystemProcessInstanceSource;
    match describe_sync_rescan_in(
        journal,
        STATUS_SYNC_DIAGNOSTIC_FILENAME,
        now,
        &process_source,
        crate::host_locale(),
    ) {
        SyncRescanDiagnosis::Clean(_) => None,
        SyncRescanDiagnosis::Waiting(message)
        | SyncRescanDiagnosis::HeartbeatNeedsAttention(message)
        | SyncRescanDiagnosis::AdmissionWaitNeedsAttention(message)
        | SyncRescanDiagnosis::Unsafe(message) => Some(message),
    }
}

enum PresentedHealthError {
    InvalidUtf8,
    /// Socket-file outcomes; Windows has no socket file (tests still read the copy).
    #[cfg(any(not(windows), test))]
    NotFound {
        path: String,
    },
    /// Windows: no live resident, so there is nothing to ask.
    NotRunning,
    #[cfg(any(not(windows), test))]
    NotInspectable {
        reason: String,
    },
    RuntimeUnavailable {
        message: String,
    },
    Fetch(HealthFetchError),
}

fn should_rescan_sync(fetch: &Result<SupervisorStatus, PresentedHealthError>) -> bool {
    match fetch {
        Err(
            PresentedHealthError::InvalidUtf8
            | PresentedHealthError::NotRunning
            | PresentedHealthError::RuntimeUnavailable { .. },
        ) => true,
        #[cfg(any(not(windows), test))]
        Err(
            PresentedHealthError::NotFound { .. } | PresentedHealthError::NotInspectable { .. },
        ) => true,
        _ => false,
    }
}

fn ced_line(ced: &CedVerdict) -> String {
    match ced {
        CedVerdict::Ready { .. } => render_for(
            crate::host_locale(),
            "journal.cli.host.health.ced.ready",
            &[],
        ),
        CedVerdict::Degraded(status) => {
            let detail = status
                .display_detail(crate::host_locale())
                .unwrap_or_default();
            let cause = status.cause_token().unwrap_or_default();
            format!("{detail} ({cause})")
        }
        CedVerdict::Unsupported { os, arch } => display_for(
            crate::host_locale(),
            "journal.cli.host.health.ced.unsupported",
            [("arch", &(arch)), ("os", &(os))],
        ),
    }
}

fn rfdetr_line(rfdetr: &RfdetrReadiness, os: &str, arch: &str) -> String {
    match rfdetr {
        RfdetrReadiness::Ready { .. } => render_for(
            crate::host_locale(),
            "journal.cli.host.health.rfdetr.ready",
            &[],
        ),
        RfdetrReadiness::Degraded { .. } => rfdetr_guidance(os, arch),
        RfdetrReadiness::Unsupported { os, arch } => display_for(
            crate::host_locale(),
            "journal.cli.host.health.rfdetr.unsupported",
            [("arch", &(arch)), ("os", &(os))],
        ),
    }
}

fn rfdetr_guidance(os: &str, arch: &str) -> String {
    if solstone_core_local::install::rfdetr_install::rfdetr_uses_package_payload(os, arch) {
        render_for(
            crate::host_locale(),
            "journal.cli.host.health.rfdetr.package",
            &[],
        )
    } else {
        render_for(
            crate::host_locale(),
            "journal.cli.host.health.rfdetr.assets",
            &[],
        )
    }
}

fn present_health(
    ced: &CedVerdict,
    rfdetr: &RfdetrReadiness,
    fetch: Result<SupervisorStatus, PresentedHealthError>,
    os: &str,
    arch: &str,
) -> (String, String, std::process::ExitCode) {
    let stdout = format!("{}\n{}\n", ced_line(ced), rfdetr_line(rfdetr, os, arch));
    match fetch {
        Ok(status) if matches!(rfdetr, RfdetrReadiness::Ready { .. }) => (
            format!("{stdout}{}", render_status(&status)),
            String::new(),
            std::process::ExitCode::SUCCESS,
        ),
        Ok(status) => {
            let guidance = rfdetr_guidance(os, arch);
            (
                format!("{stdout}{}", render_status(&status)),
                format!("{guidance}\n"),
                std::process::ExitCode::FAILURE,
            )
        }
        Err(PresentedHealthError::InvalidUtf8) => (
            stdout,
            render_for(
                crate::host_locale(),
                "journal.cli.host.health.socket.encoding",
                &[],
            ),
            std::process::ExitCode::FAILURE,
        ),
        #[cfg(any(not(windows), test))]
        Err(PresentedHealthError::NotFound { path }) => (
            stdout,
            display_for(
                crate::host_locale(),
                "journal.cli.host.health.socket.missing",
                [("path", &(sanitize_for_terminal(&path)))],
            ),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::NotRunning) => (
            stdout,
            render_for(
                crate::host_locale(),
                "journal.cli.host.health.not.running",
                &[],
            ),
            std::process::ExitCode::FAILURE,
        ),
        #[cfg(any(not(windows), test))]
        Err(PresentedHealthError::NotInspectable { reason }) => (
            stdout,
            display_for(
                crate::host_locale(),
                "journal.cli.host.health.socket.inspect",
                [("reason", &(sanitize_for_terminal(&reason)))],
            ),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::RuntimeUnavailable { message }) => (
            stdout,
            display_for(
                crate::host_locale(),
                "journal.cli.host.health.runtime",
                [("message", &(sanitize_for_terminal(&message)))],
            ),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::Fetch(HealthFetchError::TimedOut)) => (
            stdout,
            render_for(crate::host_locale(), "journal.cli.host.health.timeout", &[]),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::Fetch(HealthFetchError::MalformedFrames(count))) => (
            stdout,
            render_for(
                crate::host_locale(),
                "journal.cli.host.health.timeout.malformed.frames",
                &[
                    ("count", CopyValue::String(&count.to_string())),
                    (
                        "quantity",
                        CopyValue::Cardinal(crate::host_count_quantity(count)),
                    ),
                ],
            ),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::Fetch(HealthFetchError::StatusError { service, reason })) => (
            stdout,
            display_for(
                crate::host_locale(),
                "journal.cli.host.health.status.error",
                [
                    ("service", &(sanitize_for_terminal(&service))),
                    ("reason", &(sanitize_for_terminal(&reason))),
                ],
            ),
            std::process::ExitCode::FAILURE,
        ),
        Err(PresentedHealthError::Fetch(HealthFetchError::InvalidStatus { path })) => (
            stdout,
            format!("{}\n", invalid_status_message(&path)),
            std::process::ExitCode::FAILURE,
        ),
    }
}

fn invalid_status_message(path: &str) -> String {
    display_for(
        crate::host_locale(),
        "journal.cli.host.health.status.invalid",
        [("path", &(sanitize_for_terminal(path)))],
    )
}

enum SocketInspection {
    InvalidUtf8,
    #[cfg(not(windows))]
    NotFound,
    #[cfg_attr(not(windows), allow(dead_code))]
    NotRunning,
    #[cfg(not(windows))]
    NotInspectable(String),
    Present,
}

/// ⛔ On Windows the resident serves Callosum on a named pipe and never creates
/// `health/callosum.sock`, so the socket file cannot say whether anything is
/// listening; the resident's recorded process instance can.
#[cfg(windows)]
fn inspect_socket(path: &Path) -> SocketInspection {
    use solstone_core_system::process::InstanceVerdict;
    if path.to_str().is_none() {
        return SocketInspection::InvalidUtf8;
    }
    let Some(journal) = path.parent().and_then(Path::parent) else {
        return SocketInspection::NotRunning;
    };
    match solstone_core_system::lifecycle::recorded_supervisor_verdict(journal) {
        // A process that can't be checked is asked over the pipe: the status
        // fetch then answers, or fails with its own reason.
        InstanceVerdict::SameLive { .. } | InstanceVerdict::Unverifiable => {
            SocketInspection::Present
        }
        InstanceVerdict::NotSameOrExited => SocketInspection::NotRunning,
    }
}

#[cfg(not(windows))]
fn inspect_socket(path: &Path) -> SocketInspection {
    if path.to_str().is_none() {
        return SocketInspection::InvalidUtf8;
    }
    #[cfg(unix)]
    let path = match solstone_core_callosum::endpoint_path(path) {
        Ok(path) => path,
        Err(error) => return SocketInspection::NotInspectable(error.to_string()),
    };
    match std::fs::metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => SocketInspection::NotFound,
        Err(error) => SocketInspection::NotInspectable(error.to_string()),
        Ok(_metadata) => {
            #[cfg(unix)]
            if !_metadata.file_type().is_socket() {
                return SocketInspection::NotInspectable(solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.host.health.socket.type",
                    &[],
                ));
            }
            SocketInspection::Present
        }
    }
}

#[allow(async_fn_in_trait)]
trait StatusListener {
    async fn next_message(&mut self) -> Option<CallosumEnvelope>;
    fn malformed_frame_drops(&self) -> u64;
    async fn stop(&mut self);
}

impl StatusListener for CallosumSocketConnection {
    async fn next_message(&mut self) -> Option<CallosumEnvelope> {
        self.next_message().await
    }

    fn malformed_frame_drops(&self) -> u64 {
        self.malformed_frame_drops()
    }

    async fn stop(&mut self) {
        self.stop().await;
    }
}

async fn fetch_status(socket_path: &Path) -> Result<SupervisorStatus, HealthFetchError> {
    let mut listener = CallosumSocketConnection::new(socket_path, Map::new());
    listener.start();
    fetch_status_with_listener(listener, STATUS_TIMEOUT).await
}

async fn fetch_status_with_listener<L: StatusListener>(
    mut listener: L,
    budget: Duration,
) -> Result<SupervisorStatus, HealthFetchError> {
    let deadline = deadline_after(budget);
    let result = receive_status(&mut listener, deadline).await;
    let remaining = deadline.saturating_duration_since(Instant::now());
    if !remaining.is_zero() {
        let _ = timeout(remaining, listener.stop()).await;
    }
    result
}

async fn receive_status<L: StatusListener>(
    listener: &mut L,
    deadline: Instant,
) -> Result<SupervisorStatus, HealthFetchError> {
    let malformed_before = listener.malformed_frame_drops();
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let Some(message) = timeout(remaining, listener.next_message())
            .await
            .ok()
            .flatten()
        else {
            break;
        };
        if message.tract != "supervisor" {
            continue;
        }
        if message.event == "status-error" {
            let error: StatusError = decode_status(Value::Object(message.extra))?;
            return Err(HealthFetchError::StatusError {
                service: error.service,
                reason: error.reason,
            });
        }
        if message.event == "status" {
            return decode_status(Value::Object(message.extra));
        }
    }
    let dropped = listener
        .malformed_frame_drops()
        .saturating_sub(malformed_before);
    if dropped == 0 {
        Err(HealthFetchError::TimedOut)
    } else {
        Err(HealthFetchError::MalformedFrames(dropped))
    }
}

enum HealthFetchError {
    TimedOut,
    MalformedFrames(u64),
    StatusError { service: String, reason: String },
    InvalidStatus { path: String },
}

fn decode_status<T: DeserializeOwned>(value: Value) -> Result<T, HealthFetchError> {
    let bytes = serde_json::to_vec(&value).expect("received Callosum values serialize");
    let mut deserializer = serde_json::Deserializer::from_slice(&bytes);
    serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
        let path = stable_error_path(error.path().to_string(), &error.inner().to_string());
        HealthFetchError::InvalidStatus {
            path: if path.is_empty() {
                "$".to_owned()
            } else {
                path
            },
        }
    })
}

fn stable_error_path(path: String, detail: &str) -> String {
    let Some(field) = detail
        .strip_prefix("missing field \u{0060}")
        .and_then(|value| value.split('\u{0060}').next())
    else {
        return path;
    };
    if path.is_empty() {
        field.to_owned()
    } else {
        format!("{path}.{field}")
    }
}

#[derive(Deserialize)]
struct StatusError {
    service: String,
    reason: String,
}

// The wire format is additive: serde deliberately ignores future keys.
#[allow(dead_code)]
#[derive(Deserialize)]
struct SupervisorStatus {
    services: Vec<ServiceWireRow>,
    crashed: Vec<CrashedWireRow>,
    tasks: Vec<TaskWireRow>,
    recent_tasks: Vec<RecentTaskWireRow>,
    #[serde(default)]
    held: Vec<HeldWireRow>,
    #[serde(default)]
    queue_hold: Option<QueueHoldWireRow>,
    queues: BTreeMap<String, u64>,
    stale_heartbeats: Vec<String>,
    stale_heartbeat_details: Vec<StaleHeartbeatDetailWireRow>,
    schedules: Vec<ScheduleWireRow>,
    callosum_clients: usize,
    #[serde(default)]
    sense_pending_queue_depth: Option<u64>,
    #[serde(default)]
    sense_pending_age_ms: Option<u64>,
    #[serde(default)]
    sense_pending_received: bool,
}

fn service_line(service: &ServiceWireRow) -> String {
    let name = sanitize_for_terminal(&format!("{:16}", service.name));
    let seconds = service.uptime_seconds;
    let days = seconds / 86_400;
    let hours = seconds % 86_400 / 3_600;
    let minutes = seconds % 3_600 / 60;
    match (days != 0, hours != 0, minutes != 0) {
        (false, false, false) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.seconds",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("seconds", &(seconds)),
            ],
        ),
        (false, false, true) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.minutes",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("minutes", &(minutes)),
            ],
        ),
        (false, true, false) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.hours",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("hours", &(hours)),
            ],
        ),
        (false, true, true) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.hours.minutes",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("hours", &(hours)),
                ("minutes", &(minutes)),
            ],
        ),
        (true, false, false) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.days",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("days", &(days)),
            ],
        ),
        (true, false, true) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.days.minutes",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("days", &(days)),
                ("minutes", &(minutes)),
            ],
        ),
        (true, true, false) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.days.hours",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("days", &(days)),
                ("hours", &(hours)),
            ],
        ),
        (true, true, true) => display_for(
            crate::host_locale(),
            "journal.cli.host.health.service.days.hours.minutes",
            [
                ("name", &(name)),
                ("pid", &(service.pid)),
                ("days", &(days)),
                ("hours", &(hours)),
                ("minutes", &(minutes)),
            ],
        ),
    }
}

fn render_status(status: &SupervisorStatus) -> String {
    let mut output = render_for(
        crate::host_locale(),
        "journal.cli.host.health.services",
        &[],
    );
    for service in &status.services {
        let _ = writeln!(output, "{}", service_line(service));
    }
    if !status.crashed.is_empty() {
        output.push_str(&render_for(
            crate::host_locale(),
            "journal.cli.host.health.crashed",
            &[],
        ));
        for service in &status.crashed {
            let name = sanitize_for_terminal(&format!("{:16}", service.name));
            match service.reason_code.as_deref() {
                None => {
                    let _ = writeln!(
                        output,
                        "{}",
                        render_for(
                            crate::host_locale(),
                            "journal.cli.host.health.crash.attempts",
                            &[
                                (
                                    "name",
                                    CopyValue::String(&(format!("{name:16}")).to_string())
                                ),
                                (
                                    "attempts",
                                    CopyValue::String(&(service.restart_attempts).to_string())
                                ),
                                (
                                    "quantity",
                                    CopyValue::Cardinal(crate::host_count_quantity(u64::from(
                                        service.restart_attempts
                                    )))
                                )
                            ]
                        )
                    );
                }
                Some(code) => {
                    let _ = writeln!(
                        output,
                        "{}",
                        render_for(
                            crate::host_locale(),
                            "journal.cli.host.health.crash.reason",
                            &[
                                (
                                    "name",
                                    CopyValue::String(&(format!("{name:16}")).to_string())
                                ),
                                (
                                    "attempts",
                                    CopyValue::String(&(service.restart_attempts).to_string())
                                ),
                                (
                                    "reason",
                                    CopyValue::String(&(sanitize_for_terminal(code)).to_string())
                                ),
                                (
                                    "quantity",
                                    CopyValue::Cardinal(crate::host_count_quantity(u64::from(
                                        service.restart_attempts
                                    )))
                                )
                            ]
                        )
                    );
                }
            }
        }
    }

    output.push('\n');
    let non_zero_queues: Vec<_> = status
        .queues
        .iter()
        .filter(|(_, count)| **count != 0)
        .collect();
    if status.tasks.is_empty()
        && non_zero_queues.is_empty()
        && status.held.is_empty()
        && status.queue_hold.is_none()
    {
        output.push_str(&render_for(
            crate::host_locale(),
            "journal.cli.host.health.tasks.empty",
            &[],
        ));
    } else {
        output.push_str(&render_for(
            crate::host_locale(),
            "journal.cli.host.health.tasks",
            &[],
        ));
        for task in &status.tasks {
            let name = sanitize_for_terminal(&format!("{:16}", task.name));
            let line = if task.stuck {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.task.stuck",
                    [
                        ("name", &(name)),
                        ("duration", &(task.duration_seconds)),
                        ("limit", &(task.max_runtime_seconds)),
                    ],
                )
            } else if task.slow {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.task.slow",
                    [
                        ("name", &(name)),
                        ("duration", &(task.duration_seconds)),
                        ("limit", &(task.max_runtime_seconds)),
                    ],
                )
            } else {
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.task.running",
                    [("name", &(name)), ("duration", &(task.duration_seconds))],
                )
            };
            let _ = writeln!(output, "{line}");
        }
        for (name, count) in non_zero_queues {
            let _ = writeln!(
                output,
                "{}",
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.queue",
                    [
                        ("name", &(sanitize_for_terminal(&format!("{name:9}")))),
                        ("count", &(count))
                    ]
                )
            );
        }
        for held in &status.held {
            let reason = held.reasons.first().map(|s| s.as_str()).unwrap_or("-");
            let _ = writeln!(
                output,
                "{}",
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.held",
                    [
                        ("partition", &(sanitize_for_terminal(&held.partition))),
                        ("reason", &(sanitize_for_terminal(reason)))
                    ]
                )
            );
        }
        if let Some(queue_hold) = &status.queue_hold {
            let _ = writeln!(
                output,
                "{}",
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.queue.hold",
                    [
                        ("reason", &(sanitize_for_terminal(&queue_hold.reason))),
                        ("details", &(sanitize_for_terminal(&queue_hold.details)))
                    ]
                )
            );
        }
    }
    if status.stale_heartbeats.is_empty() {
        output.push_str(&render_for(
            crate::host_locale(),
            "journal.cli.host.health.heartbeat.ok",
            &[],
        ));
    } else {
        let stale = status
            .stale_heartbeats
            .iter()
            .map(|entry| sanitize_for_terminal(entry))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            output,
            "{}",
            display_for(
                crate::host_locale(),
                "journal.cli.host.health.heartbeat.stale",
                [("stale", &(stale))]
            )
        );
    }
    let _ = writeln!(
        output,
        "{}",
        render_for(
            crate::host_locale(),
            "journal.cli.host.health.callosum.clients",
            &[
                (
                    "clients",
                    CopyValue::String(&(status.callosum_clients).to_string())
                ),
                (
                    "quantity",
                    CopyValue::Cardinal(crate::host_count_quantity(status.callosum_clients as u64))
                )
            ]
        )
    );
    if !status.sense_pending_received {
        let _ = writeln!(
            output,
            "{}",
            render_for(
                crate::host_locale(),
                "journal.cli.host.health.media.absent",
                &[]
            )
        );
    } else if let Some(age_ms) = status.sense_pending_age_ms {
        if age_ms > SENSE_STALENESS_THRESHOLD_MS {
            let s = age_ms / 1000;
            if let Some(depth) = status.sense_pending_queue_depth {
                let _ = writeln!(
                    output,
                    "{}",
                    display_for(
                        crate::host_locale(),
                        "journal.cli.host.health.media.depth.stale",
                        [("depth", &(depth)), ("seconds", &(s))]
                    )
                );
            } else {
                let _ = writeln!(
                    output,
                    "{}",
                    display_for(
                        crate::host_locale(),
                        "journal.cli.host.health.media.stale",
                        [("seconds", &(s))]
                    )
                );
            }
        } else if let Some(depth) = status.sense_pending_queue_depth {
            if depth == 0 {
                let _ = writeln!(
                    output,
                    "{}",
                    render_for(
                        crate::host_locale(),
                        "journal.cli.host.health.media.idle",
                        &[]
                    )
                );
            } else {
                let _ = writeln!(
                    output,
                    "{}",
                    display_for(
                        crate::host_locale(),
                        "journal.cli.host.health.media.pending",
                        [("depth", &(depth))]
                    )
                );
            }
        } else {
            let _ = writeln!(
                output,
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.health.media.idle",
                    &[]
                )
            );
        }
    } else if let Some(depth) = status.sense_pending_queue_depth {
        if depth == 0 {
            let _ = writeln!(
                output,
                "{}",
                render_for(
                    crate::host_locale(),
                    "journal.cli.host.health.media.idle",
                    &[]
                )
            );
        } else {
            let _ = writeln!(
                output,
                "{}",
                display_for(
                    crate::host_locale(),
                    "journal.cli.host.health.media.pending",
                    [("depth", &(depth))]
                )
            );
        }
    } else {
        let _ = writeln!(
            output,
            "{}",
            render_for(
                crate::host_locale(),
                "journal.cli.host.health.media.absent",
                &[]
            )
        );
    }
    output
}

#[cfg(test)]
pub(crate) const SENSE_NOT_RUNNING_LABEL: &str = "Media processor: not reporting";
#[cfg(test)]
pub(crate) const SENSE_IDLE_LABEL: &str = "Media processor: idle";
#[cfg(test)]
pub(crate) const SENSE_STALE_LABEL: &str = "stale";
pub(crate) const SENSE_STALENESS_THRESHOLD_MS: u64 = 15_000;

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::VecDeque;
    #[cfg(unix)]
    use std::ffi::OsString;
    #[cfg(unix)]
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    use serde_json::json;
    use solstone_core_local::install::capability_status::CapabilityStatus;
    use solstone_core_local::install::ced_readiness::CED_CAPABILITY;
    use solstone_core_local::install::rfdetr_readiness::RFDETR_UNAVAILABLE_GUIDANCE;

    use super::*;

    struct FakeListener {
        messages: VecDeque<Option<CallosumEnvelope>>,
        malformed: Cell<u64>,
        add_malformed_on_receive: bool,
        stop_never_resolves: bool,
    }

    #[allow(async_fn_in_trait)]
    impl StatusListener for FakeListener {
        async fn next_message(&mut self) -> Option<CallosumEnvelope> {
            if self.add_malformed_on_receive {
                self.malformed.set(self.malformed.get() + 1);
            }
            self.messages.pop_front().flatten()
        }

        fn malformed_frame_drops(&self) -> u64 {
            self.malformed.get()
        }

        async fn stop(&mut self) {
            if self.stop_never_resolves {
                std::future::pending::<()>().await;
            }
        }
    }

    fn envelope(tract: &str, event: &str, extra: Value) -> CallosumEnvelope {
        CallosumEnvelope {
            tract: tract.to_owned(),
            event: event.to_owned(),
            ts: None,
            extra: extra.as_object().unwrap().clone(),
        }
    }

    fn status_value() -> Value {
        json!({
            "services": [{"name": "convey\n", "pid": 3, "uptime_seconds": 3661,
                "ref": "ref", "phase": "running", "reason_code": null}],
            "crashed": [{"name": "local", "restart_attempts": 2,
                "phase": "failed", "reason_code": null}],
            "tasks": [{"ref": "task", "name": "daily\t", "max_runtime_seconds": 20,
                "duration_seconds": 21, "slow": true, "stuck": false}],
            "recent_tasks": [], "queues": {"z\u{001b}": 1, "zero": 0},
            "stale_heartbeats": ["host (path\r)"], "stale_heartbeat_details": [],
            "schedules": [], "callosum_clients": 2, "new_field": "accepted"
        })
    }

    #[test]
    fn renderer_matches_health_order_and_sanitizes_dynamic_text() {
        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        assert_eq!(
            render_status(&status),
            "Services:\n  convey\\n          pid 3  uptime 1h 1m\n\nCrashed:\n  local            2 restart attempts\n\nTasks:\n  daily\\t           21s  SLOW (cap 20s)\n  queued z\\x1b        1\n\nHeartbeat: STALE (host (path\\r))\nCallosum: 2 clients\nMedia processor: not reporting\n"
        );
    }

    #[test]
    fn renderer_formats_sense_line_variants() {
        let mut value = status_value();
        value["sense_pending_received"] = json!(true);
        value["sense_pending_queue_depth"] = json!(3);
        value["sense_pending_age_ms"] = json!(2000);
        let status: SupervisorStatus = serde_json::from_value(value.clone()).unwrap();
        let rendered = render_status(&status);
        assert!(rendered.ends_with("Media processor: 3 pending\n"));

        value["sense_pending_queue_depth"] = json!(0);
        let status: SupervisorStatus = serde_json::from_value(value.clone()).unwrap();
        let rendered = render_status(&status);
        assert!(rendered.ends_with(&format!("{SENSE_IDLE_LABEL}\n")));

        value["sense_pending_age_ms"] = json!(16000);
        let status: SupervisorStatus = serde_json::from_value(value.clone()).unwrap();
        let rendered = render_status(&status);
        assert!(rendered.ends_with(&format!(
            "Media processor: 0 pending ({SENSE_STALE_LABEL}, 16s since beacon)\n"
        )));

        value["sense_pending_received"] = json!(false);
        let status: SupervisorStatus = serde_json::from_value(value).unwrap();
        let rendered = render_status(&status);
        assert!(rendered.ends_with(&format!("{SENSE_NOT_RUNNING_LABEL}\n")));
    }

    #[test]
    fn status_decodes_v2_stale_heartbeat_identity_without_machine_id_fields() {
        let mut value = status_value();
        value["stale_heartbeat_details"] = json!([
            {
                "hostname": "foreign-host",
                "heartbeat_schema": "v2",
                "legacy_machine_id_prefix": null,
                "writer_id_prefix": "01234567",
                "run_id": "fedcba9876543210fedcba9876543210",
                "journal_path": "/foreign-journal",
                "pid": 42,
                "wall_time": "1234.5",
                "malformed": false,
                "reason_code": "stale-heartbeat"
            }
        ]);

        let status: SupervisorStatus = serde_json::from_value(value).unwrap();
        let detail = &status.stale_heartbeat_details[0];
        assert_eq!(detail.heartbeat_schema, "v2");
        assert_eq!(detail.legacy_machine_id_prefix, None);
        assert_eq!(detail.writer_id_prefix.as_deref(), Some("01234567"));
        assert_eq!(
            detail.run_id.as_deref(),
            Some("fedcba9876543210fedcba9876543210")
        );
    }

    #[test]
    fn present_health_prefixes_ced_on_success() {
        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        let rendered = render_status(&status);
        let ced = CedVerdict::Ready {
            library: PathBuf::from("libced.so"),
            model: PathBuf::from("model.gguf"),
        };
        let rfdetr = RfdetrReadiness::Ready {
            binary: PathBuf::from("rfdetr-cli"),
            model: PathBuf::from("rfdetr-nano-f16.gguf"),
        };
        let (stdout, stderr, code) = present_health(&ced, &rfdetr, Ok(status), "linux", "x86_64");
        assert!(stdout.starts_with(&format!("{CED_READY_DETAIL}\n")));
        assert!(stdout.contains(RFDETR_READY_DETAIL));
        assert!(stdout.contains("Services:"));
        assert!(stderr.is_empty());
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        assert!(stdout.ends_with(&rendered));
    }

    #[test]
    fn present_health_prefixes_ced_on_connection_failure() {
        let ced = CedVerdict::Degraded(CapabilityStatus::Absent {
            capability: CED_CAPABILITY.to_owned(),
            detail: "sidecar missing".into(),
        });
        let rfdetr = RfdetrReadiness::Ready {
            binary: PathBuf::from("rfdetr-cli"),
            model: PathBuf::from("rfdetr-nano-f16.gguf"),
        };
        let (stdout, stderr, code) = present_health(
            &ced,
            &rfdetr,
            Err(PresentedHealthError::NotFound {
                path: "/journal/health/callosum.sock".to_owned(),
            }),
            "linux",
            "x86_64",
        );
        assert_eq!(
            stdout,
            format!("sidecar missing (absent)\n{RFDETR_READY_DETAIL}\n")
        );
        assert_eq!(
            stderr,
            "Cannot connect: callosum socket not found at /journal/health/callosum.sock\n"
        );
        assert_eq!(code, std::process::ExitCode::FAILURE);
    }

    #[test]
    fn rescan_covers_every_pre_connection_failure_but_not_socket_fetch_failures() {
        let not_found: Result<SupervisorStatus, PresentedHealthError> =
            Err(PresentedHealthError::NotFound {
                path: "/journal/health/callosum.sock".to_owned(),
            });
        let not_inspectable = Err(PresentedHealthError::NotInspectable {
            reason: "not a socket".to_owned(),
        });
        let runtime_unavailable = Err(PresentedHealthError::RuntimeUnavailable {
            message: "runtime unavailable".to_owned(),
        });
        let invalid_utf8 = Err(PresentedHealthError::InvalidUtf8);
        let fetch_failed = Err(PresentedHealthError::Fetch(HealthFetchError::TimedOut));

        assert!(should_rescan_sync(&not_found));
        assert!(should_rescan_sync(&not_inspectable));
        assert!(should_rescan_sync(&runtime_unavailable));
        assert!(should_rescan_sync(&invalid_utf8));
        assert!(!should_rescan_sync(&fetch_failed));
    }

    #[test]
    fn present_health_fails_for_degraded_rfdetr_with_a_healthy_supervisor() {
        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        let ced = CedVerdict::Degraded(CapabilityStatus::Absent {
            capability: CED_CAPABILITY.to_owned(),
            detail: "sidecar missing".into(),
        });
        let rfdetr = RfdetrReadiness::Degraded {
            cause: solstone_core_local::install::rfdetr_readiness::RfdetrDegradedCause::Absent,
            detail: "sidecar missing".to_owned(),
        };
        let (_stdout, stderr, code) = present_health(&ced, &rfdetr, Ok(status), "linux", "x86_64");
        assert_eq!(stderr, format!("{RFDETR_UNAVAILABLE_GUIDANCE}\n"));
        assert_eq!(code, std::process::ExitCode::FAILURE);
    }

    #[test]
    fn present_health_fails_for_degraded_windows_rfdetr_with_package_guidance() {
        use solstone_core_local::install::rfdetr_windows::RFDETR_PACKAGE_UNAVAILABLE_GUIDANCE;

        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        let ced = CedVerdict::Ready {
            library: PathBuf::from("ced.dll"),
            model: PathBuf::from("model.gguf"),
        };
        let rfdetr = RfdetrReadiness::Degraded {
            cause: solstone_core_local::install::rfdetr_readiness::RfdetrDegradedCause::Absent,
            detail: "package verification failed".to_owned(),
        };
        let (_stdout, stderr, code) =
            present_health(&ced, &rfdetr, Ok(status), "windows", "x86_64");
        assert_eq!(stderr, format!("{RFDETR_PACKAGE_UNAVAILABLE_GUIDANCE}\n"));
        assert!(!stderr.contains("install-models"));
        assert_eq!(code, std::process::ExitCode::FAILURE);
    }

    #[test]
    fn present_health_keeps_ced_degradation_non_gating_when_rfdetr_is_ready() {
        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        let ced = CedVerdict::Degraded(CapabilityStatus::Absent {
            capability: CED_CAPABILITY.to_owned(),
            detail: "sidecar missing".into(),
        });
        let rfdetr = RfdetrReadiness::Ready {
            binary: PathBuf::from("rfdetr-cli"),
            model: PathBuf::from("rfdetr-nano-f16.gguf"),
        };
        let (_stdout, stderr, code) = present_health(&ced, &rfdetr, Ok(status), "linux", "x86_64");
        assert!(stderr.is_empty());
        assert_eq!(code, std::process::ExitCode::SUCCESS);
    }

    #[test]
    fn present_health_prefixes_ced_on_unsupported_platform() {
        let status: SupervisorStatus = serde_json::from_value(status_value()).unwrap();
        let ced = CedVerdict::Unsupported {
            os: "windows".to_owned(),
            arch: "x86_64".to_owned(),
        };
        let rfdetr = RfdetrReadiness::Ready {
            binary: PathBuf::from("rfdetr-cli"),
            model: PathBuf::from("rfdetr-nano-f16.gguf"),
        };
        let (stdout, stderr, code) = present_health(&ced, &rfdetr, Ok(status), "windows", "x86_64");
        assert!(stdout.starts_with(
            "ced install: unsupported platform windows/x86_64; skipping ced sound-tag assets\n"
        ));
        assert!(stderr.is_empty());
        assert_eq!(code, std::process::ExitCode::SUCCESS);
    }

    #[test]
    fn renderer_appends_sanitized_reason_code_on_the_same_crashed_line() {
        let mut value = status_value();
        value["crashed"] = json!([
            {"name": "local", "restart_attempts": 2, "phase": "failed", "reason_code": null},
            {"name": "convey", "restart_attempts": 5, "phase": "failed", "reason_code": "exit 1"},
            {
                "name": "sense",
                "restart_attempts": 1,
                "phase": "failed",
                "reason_code": "bad\n\u{001b}"
            }
        ]);
        let status: SupervisorStatus = serde_json::from_value(value).unwrap();
        let rendered = render_status(&status);
        assert!(
            rendered.contains("  local            2 restart attempts\n"),
            "null reason_code must keep the existing line: {rendered}"
        );
        assert!(
            rendered.contains("  convey           5 restart attempts  exit 1\n"),
            "plain reason_code must be a same-line suffix: {rendered}"
        );
        assert!(
            rendered.contains("  sense            1 restart attempt  bad\\n\\x1b\n"),
            "hostile reason_code must be sanitized on the same line: {rendered}"
        );
        assert_eq!(
            rendered
                .lines()
                .filter(|line| line.contains(" restart attempt"))
                .count(),
            3,
            "each crashed row stays one line: {rendered}"
        );
    }

    #[test]
    fn renderer_reports_empty_collections_without_optional_sections() {
        let status: SupervisorStatus = serde_json::from_value(json!({
            "services": [], "crashed": [], "tasks": [], "recent_tasks": [],
            "queues": {}, "stale_heartbeats": [], "stale_heartbeat_details": [],
            "schedules": [], "callosum_clients": 0
        }))
        .unwrap();
        assert_eq!(
            render_status(&status),
            "Services:\n\nTasks: none\nHeartbeat: ok\nCallosum: 0 clients\nMedia processor: not reporting\n"
        );
    }

    #[test]
    fn renderer_names_a_held_partition_and_skips_the_none_state() {
        let status: SupervisorStatus = serde_json::from_value(json!({
            "services": [], "crashed": [], "tasks": [], "recent_tasks": [],
            "queues": {}, "stale_heartbeats": [], "stale_heartbeat_details": [],
            "schedules": [], "callosum_clients": 0,
            "held": [{
                "partition": "think",
                "ref": "task-1",
                "refs": ["task-1"],
                "cmd": ["journal", "think"],
                "reasons": ["root_live"],
                "termination_error": null,
                "snapshot_unavailable": false,
                "held_since_unix": 1
            }]
        }))
        .unwrap();
        let rendered = render_status(&status);
        assert!(rendered.contains("think"));
        assert!(rendered.contains("root_live"));
        assert!(!rendered.contains("Tasks: none"));
    }

    #[test]
    fn filters_envelopes_without_a_socket() {
        let mut listener = FakeListener {
            messages: VecDeque::from([
                Some(envelope("other", "status", status_value())),
                Some(envelope("supervisor", "other", status_value())),
                Some(envelope("supervisor", "status", status_value())),
            ]),
            malformed: Cell::new(0),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let result = runtime.block_on(receive_status(
            &mut listener,
            deadline_after(Duration::from_secs(1)),
        ));
        assert!(result.is_ok());
    }

    #[test]
    fn reports_malformed_frames_observed_before_timeout_without_a_socket() {
        let mut listener = FakeListener {
            messages: VecDeque::from([None]),
            malformed: Cell::new(0),
            add_malformed_on_receive: true,
            stop_never_resolves: false,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let result = runtime.block_on(receive_status(
            &mut listener,
            deadline_after(Duration::from_millis(1)),
        ));
        assert!(matches!(result, Err(HealthFetchError::MalformedFrames(1))));
    }

    #[test]
    fn invalid_status_reports_the_first_required_field_path() {
        let mut value = status_value();
        value["services"][0].as_object_mut().unwrap().remove("pid");
        let error = match decode_status::<SupervisorStatus>(value) {
            Ok(_) => panic!("missing field must fail"),
            Err(error) => error,
        };
        let HealthFetchError::InvalidStatus { path } = error else {
            panic!("expected invalid status");
        };
        assert_eq!(path, "services[0].pid");
        assert_eq!(
            invalid_status_message(&path),
            "Cannot connect: supervisor sent an invalid status payload at services[0].pid"
        );
    }

    #[test]
    fn invalid_status_sanitizes_dynamic_map_key_paths_exactly_once() {
        let hostile = "bad\n\u{001b}\u{202e}\\literal";
        let mut value = status_value();
        value["queues"] = json!({hostile: "not-a-count"});
        let error = match decode_status::<SupervisorStatus>(value) {
            Ok(_) => panic!("hostile map value must fail"),
            Err(error) => error,
        };
        let HealthFetchError::InvalidStatus { path } = error else {
            panic!("expected invalid status");
        };
        assert!(path.contains(hostile));
        let rendered = invalid_status_message(&path);
        assert_eq!(rendered.lines().count(), 1);
        assert!(!rendered.contains('\u{001b}'));
        assert!(rendered.contains("\\n\\x1b\\u{202e}\\\\literal"));
        assert!(
            !rendered.contains("\\\\n"),
            "escape must occur exactly once"
        );
    }

    #[test]
    fn expired_deadline_does_not_wait_for_listener_stop() {
        let listener = FakeListener {
            messages: VecDeque::new(),
            malformed: Cell::new(0),
            add_malformed_on_receive: false,
            stop_never_resolves: true,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let result = runtime.block_on(fetch_status_with_listener(listener, Duration::ZERO));
        assert!(matches!(result, Err(HealthFetchError::TimedOut)));
    }

    #[test]
    fn prepared_listener_gets_a_fresh_status_receive_budget() {
        let listener = FakeListener {
            messages: VecDeque::from([Some(envelope("supervisor", "status", status_value()))]),
            malformed: Cell::new(0),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let result = runtime.block_on(fetch_status_with_listener(listener, STATUS_TIMEOUT));
        assert!(result.is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn invalid_utf8_path_is_rejected_before_filesystem_inspection() {
        for bytes in [
            b"socket-\xff".as_slice(),
            b"socket-\n\xff".as_slice(),
            b"socket-\x1b\xff".as_slice(),
        ] {
            let path = PathBuf::from(OsString::from_vec(bytes.to_vec()));
            assert!(matches!(
                inspect_socket(&path),
                SocketInspection::InvalidUtf8
            ));
        }
    }

    #[test]
    fn producer_status_round_trips_through_callosum_envelope_decoder_display_and_exit_policy() {
        use solstone_core_system::lifecycle::SyncPeerIdentity;
        use solstone_core_system::partition::Partition;
        use solstone_core_system::provider_runtime::{ProviderName, ReasonCode, RuntimePhase};
        use solstone_core_system::queue::{
            HeldPartitionStatus, TaskHistoryRecord, TaskQueueStatusSnapshot, TaskStatus,
        };
        use solstone_core_system::queue_hold::{
            QueueHoldReason, QueueHoldStatus, ReasonCode as HoldReasonCode,
        };
        use solstone_core_system::schedule::ScheduleStatus;
        use solstone_core_system::status_wire::{
            CrashedServiceCandidate, ProcessObservation, ServiceCandidate, StaleHeartbeatWireInput,
            SupervisorStatusWireInput, project_supervisor_status,
        };
        use std::time::SystemTime;

        let populated = SupervisorStatusWireInput {
            services: vec![
                ServiceCandidate::SupervisorSelf {
                    reference: "sup-ref".into(),
                    pid: 101,
                    uptime_seconds: 90,
                },
                ServiceCandidate::App {
                    name: "convey".into(),
                    observation: ProcessObservation::Live {
                        reference: "convey-ref".into(),
                        pid: 102,
                        uptime_seconds: 3_660,
                    },
                },
                ServiceCandidate::Provider {
                    provider: ProviderName::Local,
                    observation: ProcessObservation::Live {
                        reference: "local-ref".into(),
                        pid: 103,
                        uptime_seconds: 86_400,
                    },
                    phase: RuntimePhase::CleanupFailed,
                    reason_code: Some(ReasonCode::known("cleanup-attempt-failed")),
                },
                ServiceCandidate::App {
                    name: "absent-app".into(),
                    observation: ProcessObservation::ConfirmedAbsent,
                },
            ],
            crashed: vec![
                CrashedServiceCandidate {
                    name: "sense".into(),
                    restart_attempts: 3,
                    phase: RuntimePhase::Backoff,
                    reason_code: Some(ReasonCode::from_wire("exit-1")),
                },
                CrashedServiceCandidate {
                    name: "parakeet".into(),
                    restart_attempts: 1,
                    phase: RuntimePhase::Failed,
                    reason_code: None,
                },
            ],
            queue: TaskQueueStatusSnapshot {
                thinking_retry_at_ms: Some(1_700_000_000_000),
                tasks: vec![
                    TaskStatus {
                        partition: Partition::new("daily"),
                        reference: "task-slow".into(),
                        command: vec!["solstone".into(), "journal".into(), "think".into()],
                        duration_seconds: 25,
                        cap_seconds: 20,
                        slow: true,
                        stuck: false,
                    },
                    TaskStatus {
                        partition: Partition::new("index"),
                        reference: "task-stuck".into(),
                        command: vec!["solstone".into(), "journal".into(), "indexer".into()],
                        duration_seconds: 90,
                        cap_seconds: 30,
                        slow: true,
                        stuck: true,
                    },
                    TaskStatus {
                        partition: Partition::new("import"),
                        reference: "task-run".into(),
                        command: vec!["solstone".into(), "journal".into(), "importer".into()],
                        duration_seconds: 4,
                        cap_seconds: 60,
                        slow: false,
                        stuck: false,
                    },
                ],
                recent_tasks: vec![
                    TaskHistoryRecord {
                        partition: Partition::new("daily"),
                        command: vec![],
                        reference: "recent-1".into(),
                        ended_at: SystemTime::UNIX_EPOCH,
                        exit_status: "ok".into(),
                        scheduler_name: Some("nightly".into()),
                    },
                    TaskHistoryRecord {
                        partition: Partition::new("index"),
                        command: vec![],
                        reference: "recent-2".into(),
                        ended_at: SystemTime::UNIX_EPOCH,
                        exit_status: "error".into(),
                        scheduler_name: None,
                    },
                ],
                queues: BTreeMap::from([("think".into(), 4), ("idle".into(), 0)]),
                held: vec![
                    HeldPartitionStatus {
                        partition: Partition::new("think"),
                        reference: "held-1".into(),
                        references: vec!["held-1".into(), "held-2".into()],
                        command: vec!["solstone".into(), "journal".into(), "think".into()],
                        reasons: vec![HoldReasonCode::RootLive, HoldReasonCode::BoundLive],
                        termination_error: Some("timeout".into()),
                        snapshot_unavailable: true,
                        persisted: true,
                        held_since_unix: 1_700_000_001,
                    },
                    HeldPartitionStatus {
                        partition: Partition::new("index"),
                        reference: "held-3".into(),
                        references: vec!["held-3".into()],
                        command: vec!["solstone".into(), "journal".into(), "indexer".into()],
                        reasons: vec![HoldReasonCode::GroupMemberLive],
                        termination_error: None,
                        snapshot_unavailable: false,
                        persisted: false,
                        held_since_unix: 1_700_000_002,
                    },
                ],
                queue_hold: Some(QueueHoldStatus {
                    reason: QueueHoldReason::RecordsUnreadable,
                    detail: "cannot inspect scope directory".into(),
                }),
            },
            stale_heartbeats: vec![
                StaleHeartbeatWireInput {
                    source_filename: b"b-v2.check".to_vec(),
                    hostname: "peer-v2".into(),
                    identity: SyncPeerIdentity::V2 {
                        writer_id_prefix: "01234567".into(),
                        run_id: "fedcba9876543210fedcba9876543210".into(),
                    },
                    journal_path: "/peer-v2".into(),
                    pid: Some(42),
                    wall_time: Some("1234.5".into()),
                    malformed: false,
                },
                StaleHeartbeatWireInput {
                    source_filename: b"a-malformed.check".to_vec(),
                    hostname: String::new(),
                    identity: SyncPeerIdentity::Unidentified,
                    journal_path: "/broken".into(),
                    pid: Some(99),
                    wall_time: Some("raw".into()),
                    malformed: true,
                },
                StaleHeartbeatWireInput {
                    source_filename: b"c-v1.check".to_vec(),
                    hostname: String::new(),
                    identity: SyncPeerIdentity::LegacyV1 {
                        legacy_machine_id_prefix: "abcdef01".into(),
                    },
                    journal_path: "/peer-v1".into(),
                    pid: Some(77),
                    wall_time: Some(String::new()),
                    malformed: false,
                },
            ],
            schedules: vec![
                ScheduleStatus {
                    name: "nightly".into(),
                    every: "daily".into(),
                    last_run: Some(1_700_000_000.5),
                    due: true,
                    next_run: 1_700_086_400,
                    daily_time: Some("03:00".into()),
                    weekly_day: None,
                    weekly_time: None,
                },
                ScheduleStatus {
                    name: "weekly".into(),
                    every: "weekly".into(),
                    last_run: None,
                    due: false,
                    next_run: 1_700_600_000,
                    daily_time: None,
                    weekly_day: Some("mon".into()),
                    weekly_time: Some("09:00".into()),
                },
            ],
            callosum_clients: 4,
            sense_pending_queue_depth: Some(7),
            sense_pending_age_ms: Some(18_000),
            sense_pending_received: true,
        };

        let wire_envelope = CallosumEnvelope {
            tract: "supervisor".to_owned(),
            event: "status".to_owned(),
            ts: None,
            extra: project_supervisor_status(populated),
        };
        let encoded = serde_json::to_vec(&wire_envelope).unwrap();
        let decoded_envelope: CallosumEnvelope = serde_json::from_slice(&encoded).unwrap();

        let mut listener = FakeListener {
            messages: VecDeque::from([Some(decoded_envelope)]),
            malformed: Cell::new(3),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let status = runtime
            .block_on(receive_status(
                &mut listener,
                deadline_after(Duration::from_secs(1)),
            ))
            .unwrap_or_else(|_| panic!("projected supervisor status must decode cleanly"));

        assert_eq!(status.services.len(), 3);
        assert_eq!(status.services[0].reference, "sup-ref");
        assert_eq!(status.services[1].name, "convey");
        assert_eq!(status.services[2].phase, "cleanup-failed");
        assert_eq!(
            status.services[2].reason_code.as_deref(),
            Some("cleanup-attempt-failed")
        );
        assert_eq!(status.crashed.len(), 2);
        assert_eq!(status.crashed[0].reason_code.as_deref(), Some("exit-1"));
        assert_eq!(status.crashed[1].reason_code, None);
        assert_eq!(status.tasks.len(), 3);
        assert_eq!(status.tasks[0].reference, "task-slow");
        assert!(status.tasks[1].stuck);
        assert_eq!(status.recent_tasks.len(), 2);
        assert_eq!(status.recent_tasks[0].reference, "recent-1");
        assert_eq!(
            status.recent_tasks[0].scheduler_name.as_deref(),
            Some("nightly")
        );
        assert_eq!(status.recent_tasks[1].scheduler_name, None);
        assert_eq!(status.held.len(), 2);
        assert_eq!(status.held[0].reference, "held-1");
        assert_eq!(status.held[0].references, vec!["held-1", "held-2"]);
        assert_eq!(status.held[0].command, vec!["solstone", "journal", "think"]);
        assert_eq!(status.held[0].termination_error.as_deref(), Some("timeout"));
        assert!(status.held[0].snapshot_unavailable);
        assert!(status.held[0].persisted);
        assert_eq!(status.held[0].held_since_unix, 1_700_000_001);
        assert!(!status.held[1].persisted);
        assert_eq!(status.held[1].termination_error, None);
        assert!(!status.held[1].snapshot_unavailable);
        let qh = status.queue_hold.as_ref().expect("queue_hold present");
        assert_eq!(qh.reason, "records_unreadable");
        assert_eq!(qh.details, "cannot inspect scope directory");
        assert_eq!(status.stale_heartbeat_details.len(), 3);
        assert_eq!(
            status.stale_heartbeat_details[0].reason_code,
            "malformed-heartbeat"
        );
        assert_eq!(status.stale_heartbeat_details[0].pid, None);
        assert_eq!(status.stale_heartbeat_details[1].heartbeat_schema, "v2");
        assert_eq!(
            status.stale_heartbeat_details[1]
                .writer_id_prefix
                .as_deref(),
            Some("01234567")
        );
        assert_eq!(status.stale_heartbeat_details[2].heartbeat_schema, "v1");
        assert_eq!(
            status.stale_heartbeat_details[2]
                .legacy_machine_id_prefix
                .as_deref(),
            Some("abcdef01")
        );
        assert_eq!(status.schedules.len(), 2);
        assert_eq!(status.schedules[0].daily_time.as_deref(), Some("03:00"));
        assert_eq!(status.schedules[1].weekly_day.as_deref(), Some("mon"));
        assert_eq!(status.schedules[1].weekly_time.as_deref(), Some("09:00"));
        assert_eq!(status.callosum_clients, 4);
        assert_eq!(status.sense_pending_queue_depth, Some(7));
        assert_eq!(status.sense_pending_age_ms, Some(18_000));
        assert!(status.sense_pending_received);

        let rendered = render_status(&status);
        for token in [
            "supervisor",
            "convey",
            "local",
            "sense",
            "exit-1",
            "parakeet",
            "daily",
            "index",
            "import",
            "think",
            "root_live",
            "group_member_live",
            "records_unreadable",
            "cannot inspect scope directory",
            "peer-v2 (/peer-v2)",
            "4",
            "7",
            "18s",
        ] {
            assert!(
                rendered.contains(token),
                "rendered status missing `{token}`:\n{rendered}"
            );
        }
        assert!(
            !rendered.contains("absent-app") && !rendered.contains("idle"),
            "absent service and zero-count queue must stay hidden:\n{rendered}"
        );

        let degraded_ced = CedVerdict::Degraded(CapabilityStatus::Absent {
            capability: CED_CAPABILITY.to_owned(),
            detail: "sidecar missing".into(),
        });
        let ready_rfdetr = RfdetrReadiness::Ready {
            binary: PathBuf::from("rfdetr-cli"),
            model: PathBuf::from("rfdetr-nano-f16.gguf"),
        };
        let degraded_rfdetr = RfdetrReadiness::Degraded {
            cause: solstone_core_local::install::rfdetr_readiness::RfdetrDegradedCause::Absent,
            detail: "missing".into(),
        };

        let (stdout, stderr, code) =
            present_health(&degraded_ced, &ready_rfdetr, Ok(status), "linux", "x86_64");
        assert_eq!(code, std::process::ExitCode::SUCCESS);
        assert!(stderr.is_empty());
        assert!(stdout.ends_with(&rendered));

        let quiet_projected = project_supervisor_status(SupervisorStatusWireInput {
            services: vec![],
            crashed: vec![],
            queue: TaskQueueStatusSnapshot {
                thinking_retry_at_ms: None,
                tasks: vec![],
                recent_tasks: vec![],
                queues: BTreeMap::new(),
                held: vec![],
                queue_hold: None,
            },
            stale_heartbeats: vec![],
            schedules: vec![],
            callosum_clients: 0,
            sense_pending_queue_depth: None,
            sense_pending_age_ms: None,
            sense_pending_received: false,
        });
        let quiet: SupervisorStatus = decode_status(Value::Object(quiet_projected))
            .unwrap_or_else(|_| panic!("quiet projected status must decode"));
        assert!(quiet.held.is_empty());
        assert!(quiet.queue_hold.is_none());
        assert_eq!(quiet.sense_pending_queue_depth, None);
        assert_eq!(quiet.sense_pending_age_ms, None);
        assert!(!quiet.sense_pending_received);

        let (_stdout, stderr, code) = present_health(
            &degraded_ced,
            &degraded_rfdetr,
            Ok(quiet),
            "linux",
            "x86_64",
        );
        assert_eq!(code, std::process::ExitCode::FAILURE);
        assert!(!stderr.is_empty());

        let (_stdout, stderr, code) = present_health(
            &degraded_ced,
            &ready_rfdetr,
            Err(PresentedHealthError::Fetch(HealthFetchError::StatusError {
                service: "sense".into(),
                reason: "process-observation-failed".into(),
            })),
            "linux",
            "x86_64",
        );
        assert_eq!(code, std::process::ExitCode::FAILURE);
        assert!(stderr.contains("sense") && stderr.contains("process-observation-failed"));
    }

    #[test]
    fn decode_status_accepts_older_omissions_optional_nulls_and_future_extra_keys() {
        let legacy_no_holds: SupervisorStatus = decode_status(json!({
            "services": [{
                "name": "convey", "pid": 3, "uptime_seconds": 60,
                "ref": "svc-1", "phase": "running", "reason_code": null,
                "future_service_key": {"v": 1}
            }],
            "crashed": [{
                "name": "local", "restart_attempts": 1, "phase": "failed",
                "reason_code": null, "future_crash_key": true
            }],
            "tasks": [{
                "ref": "t-1", "name": "daily", "max_runtime_seconds": 20,
                "duration_seconds": 5, "slow": false, "stuck": false,
                "future_task_key": [1, 2]
            }],
            "recent_tasks": [{
                "ref": "rt-1", "exit_status": "ok", "scheduler_name": null,
                "future_recent_key": "ignored"
            }],
            "queues": {},
            "stale_heartbeats": [],
            "stale_heartbeat_details": [{
                "hostname": "host-a", "heartbeat_schema": "v2",
                "legacy_machine_id_prefix": null, "writer_id_prefix": null,
                "run_id": null, "journal_path": "/j", "pid": null,
                "wall_time": null, "malformed": true,
                "reason_code": "malformed-heartbeat",
                "future_stale_key": 99
            }],
            "schedules": [{
                "name": "daily", "every": "daily", "last_run": null,
                "due": false, "next_run": 100, "daily_time": null,
                "weekly_day": null, "weekly_time": null,
                "future_schedule_key": "x"
            }],
            "callosum_clients": 1,
            "future_envelope_key": "accepted"
        }))
        .unwrap_or_else(|_| panic!("legacy envelope omitting holds and sense fields must decode"));
        assert!(legacy_no_holds.held.is_empty());
        assert!(legacy_no_holds.queue_hold.is_none());
        assert_eq!(legacy_no_holds.sense_pending_queue_depth, None);
        assert_eq!(legacy_no_holds.sense_pending_age_ms, None);
        assert!(!legacy_no_holds.sense_pending_received);
        assert_eq!(legacy_no_holds.services[0].reason_code, None);
        assert_eq!(legacy_no_holds.crashed[0].reason_code, None);
        assert_eq!(legacy_no_holds.recent_tasks[0].scheduler_name, None);
        assert_eq!(legacy_no_holds.schedules[0].last_run, None);
        assert_eq!(legacy_no_holds.stale_heartbeat_details[0].pid, None);

        let legacy_held_without_persisted: SupervisorStatus = decode_status(json!({
            "services": [{
                "name": "convey", "pid": 4, "uptime_seconds": 10,
                "ref": "svc-2", "phase": "running"
            }],
            "crashed": [{
                "name": "sense", "restart_attempts": 2, "phase": "backoff"
            }],
            "tasks": [],
            "recent_tasks": [{
                "ref": "rt-2", "exit_status": "ok"
            }],
            "held": [{
                "ref": "old-held",
                "refs": ["old-held", "old-held-2"],
                "partition": "think",
                "cmd": ["journal", "think"],
                "reasons": ["root_live"],
                "snapshot_unavailable": false,
                "held_since_unix": 55,
                "future_held_key": "ignored"
            }],
            "queue_hold": null,
            "queues": {},
            "stale_heartbeats": [],
            "stale_heartbeat_details": [{
                "hostname": "host-b", "heartbeat_schema": "v1",
                "journal_path": "/j2", "malformed": false,
                "reason_code": "stale-heartbeat"
            }],
            "schedules": [{
                "name": "weekly", "every": "weekly", "due": true, "next_run": 200
            }],
            "callosum_clients": 2,
            "sense_pending_queue_depth": null,
            "sense_pending_age_ms": null,
            "sense_pending_received": false
        }))
        .unwrap_or_else(|_| panic!("legacy held row omitting persisted and optionals must decode"));
        assert_eq!(legacy_held_without_persisted.held.len(), 1);
        let held = &legacy_held_without_persisted.held[0];
        assert!(!held.persisted);
        assert_eq!(held.reference, "old-held");
        assert_eq!(held.references, vec!["old-held", "old-held-2"]);
        assert_eq!(held.command, vec!["journal", "think"]);
        assert_eq!(held.termination_error, None);
        assert_eq!(legacy_held_without_persisted.queue_hold, None);
        assert_eq!(legacy_held_without_persisted.services[0].reason_code, None);
        assert_eq!(legacy_held_without_persisted.crashed[0].reason_code, None);
        assert_eq!(
            legacy_held_without_persisted.recent_tasks[0].scheduler_name,
            None
        );
        assert_eq!(legacy_held_without_persisted.schedules[0].daily_time, None);
        assert_eq!(
            legacy_held_without_persisted.stale_heartbeat_details[0].run_id,
            None
        );
        assert_eq!(
            legacy_held_without_persisted.sense_pending_queue_depth,
            None
        );
        assert_eq!(legacy_held_without_persisted.sense_pending_age_ms, None);

        let with_extra_queue_hold: SupervisorStatus = decode_status(json!({
            "services": [], "crashed": [], "tasks": [], "recent_tasks": [],
            "held": [],
            "queue_hold": {
                "reason": "records_unavailable",
                "details": "disk error",
                "future_queue_hold_key": 7
            },
            "queues": {}, "stale_heartbeats": [], "stale_heartbeat_details": [],
            "schedules": [], "callosum_clients": 0
        }))
        .unwrap_or_else(|_| panic!("queue_hold with additive key must decode"));
        let qh = with_extra_queue_hold.queue_hold.unwrap();
        assert_eq!(qh.reason, "records_unavailable");
        assert_eq!(qh.details, "disk error");
    }

    #[test]
    fn decode_status_and_receive_status_reject_missing_keys_malformed_containers_and_report_drop_deltas()
     {
        let full_valid = || {
            json!({
                "services": [{
                    "name": "convey", "pid": 3, "uptime_seconds": 10,
                    "ref": "svc-ref", "phase": "running", "reason_code": null
                }],
                "crashed": [{
                    "name": "sense", "restart_attempts": 1,
                    "phase": "failed", "reason_code": null
                }],
                "tasks": [{
                    "ref": "task-ref", "name": "daily", "max_runtime_seconds": 20,
                    "duration_seconds": 5, "slow": false, "stuck": false
                }],
                "recent_tasks": [{
                    "ref": "recent-ref", "exit_status": "ok", "scheduler_name": null
                }],
                "held": [{
                    "ref": "held-ref", "refs": ["held-ref"], "partition": "think",
                    "cmd": ["journal", "think"], "reasons": ["root_live"],
                    "termination_error": null, "snapshot_unavailable": false,
                    "persisted": true, "held_since_unix": 10
                }],
                "queue_hold": {
                    "reason": "records_unreadable", "details": "permission denied"
                },
                "queues": {"think": 1},
                "stale_heartbeats": ["host (/j)"],
                "stale_heartbeat_details": [{
                    "hostname": "host", "heartbeat_schema": "v2",
                    "legacy_machine_id_prefix": null, "writer_id_prefix": "01234567",
                    "run_id": "fedcba9876543210fedcba9876543210", "journal_path": "/j",
                    "pid": 12, "wall_time": "100.0", "malformed": false,
                    "reason_code": "stale-heartbeat"
                }],
                "schedules": [{
                    "name": "daily", "every": "daily", "last_run": null,
                    "due": false, "next_run": 100, "daily_time": "03:00",
                    "weekly_day": null, "weekly_time": null
                }],
                "callosum_clients": 2,
                "sense_pending_queue_depth": 1,
                "sense_pending_age_ms": 500,
                "sense_pending_received": true
            })
        };

        let mut failures = Vec::new();
        let mut check_invalid = |label: &str, value: Value, expected_path: &str| match decode_status::<
            SupervisorStatus,
        >(
            value
        ) {
            Ok(_) => failures.push(format!("{label}: unexpectedly decoded")),
            Err(HealthFetchError::InvalidStatus { path }) if path == expected_path => {}
            Err(HealthFetchError::InvalidStatus { path }) => failures.push(format!(
                "{label}: expected path `{expected_path}`, got `{path}`"
            )),
            Err(_) => failures.push(format!("{label}: unexpected error variant")),
        };

        for (array, key, expected_path) in [
            ("services", "ref", "services[0].ref"),
            ("crashed", "restart_attempts", "crashed[0].restart_attempts"),
            ("tasks", "ref", "tasks[0].ref"),
            ("recent_tasks", "ref", "recent_tasks[0].ref"),
            ("recent_tasks", "exit_status", "recent_tasks[0].exit_status"),
            ("held", "ref", "held[0].ref"),
            ("held", "refs", "held[0].refs"),
            ("held", "cmd", "held[0].cmd"),
            ("held", "held_since_unix", "held[0].held_since_unix"),
            ("schedules", "next_run", "schedules[0].next_run"),
            (
                "stale_heartbeat_details",
                "reason_code",
                "stale_heartbeat_details[0].reason_code",
            ),
        ] {
            let mut value = full_valid();
            value[array][0].as_object_mut().unwrap().remove(key);
            check_invalid(&format!("missing {expected_path}"), value, expected_path);
        }

        let mut value = full_valid();
        value["queue_hold"]
            .as_object_mut()
            .unwrap()
            .remove("details");
        check_invalid("missing queue_hold.details", value, "queue_hold.details");

        let mut value = full_valid();
        value.as_object_mut().unwrap().remove("callosum_clients");
        check_invalid("missing callosum_clients", value, "..callosum_clients");

        for (label, mutate, expected_path) in [
            (
                "null held",
                (|v: &mut Value| v["held"] = json!(null)) as fn(&mut Value),
                "held",
            ),
            (
                "non-array held",
                |v| v["held"] = json!("not-an-array"),
                "held",
            ),
            (
                "non-array services",
                |v| v["services"] = json!("not-an-array"),
                "services",
            ),
            (
                "non-array held[0].refs",
                |v| v["held"][0]["refs"] = json!("not-an-array"),
                "held[0].refs",
            ),
            (
                "wrong-type held[0].persisted",
                |v| v["held"][0]["persisted"] = json!("yes"),
                "held[0].persisted",
            ),
            (
                "null held[0].persisted",
                |v| v["held"][0]["persisted"] = json!(null),
                "held[0].persisted",
            ),
            (
                "non-object queue_hold",
                |v| v["queue_hold"] = json!("not-an-object"),
                "queue_hold",
            ),
            (
                "non-object tasks[0]",
                |v| v["tasks"] = json!([42]),
                "tasks[0]",
            ),
        ] {
            let mut value = full_valid();
            mutate(&mut value);
            check_invalid(label, value, expected_path);
        }
        assert!(
            failures.is_empty(),
            "status decode error mismatches:\n{}",
            failures.join("\n")
        );

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();

        let mut delta_listener = FakeListener {
            messages: VecDeque::from([Some(envelope("other", "noise", json!({}))), None]),
            malformed: Cell::new(5),
            add_malformed_on_receive: true,
            stop_never_resolves: false,
        };
        let delta_result = runtime.block_on(receive_status(
            &mut delta_listener,
            deadline_after(Duration::from_secs(1)),
        ));
        assert!(matches!(
            delta_result,
            Err(HealthFetchError::MalformedFrames(2))
        ));

        let mut zero_delta_listener = FakeListener {
            messages: VecDeque::from([None]),
            malformed: Cell::new(5),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let timeout_result = runtime.block_on(receive_status(
            &mut zero_delta_listener,
            deadline_after(Duration::from_secs(1)),
        ));
        assert!(matches!(timeout_result, Err(HealthFetchError::TimedOut)));

        let mut status_error_listener = FakeListener {
            messages: VecDeque::from([Some(envelope(
                "supervisor",
                "status-error",
                json!({"service": "sense", "reason": "process-observation-failed"}),
            ))]),
            malformed: Cell::new(5),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let status_error_result = runtime.block_on(receive_status(
            &mut status_error_listener,
            deadline_after(Duration::from_secs(1)),
        ));
        assert!(matches!(
            status_error_result,
            Err(HealthFetchError::StatusError { ref service, ref reason })
                if service == "sense" && reason == "process-observation-failed"
        ));

        let mut bad_payload = full_valid();
        bad_payload["held"][0]
            .as_object_mut()
            .unwrap()
            .remove("cmd");
        let mut invalid_after_drops_listener = FakeListener {
            messages: VecDeque::from([Some(envelope("supervisor", "status", bad_payload))]),
            malformed: Cell::new(5),
            add_malformed_on_receive: false,
            stop_never_resolves: false,
        };
        let invalid_result = runtime.block_on(receive_status(
            &mut invalid_after_drops_listener,
            deadline_after(Duration::from_secs(1)),
        ));
        assert!(matches!(
            invalid_result,
            Err(HealthFetchError::InvalidStatus { ref path }) if path == "held[0].cmd"
        ));
    }
}
