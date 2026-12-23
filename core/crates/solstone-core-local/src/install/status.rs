// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

mod display;
pub use display::display_error;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_cli_copy::MessageDetail;
use solstone_core_time::{Precision, utc_z};
use thiserror::Error;

const STATUS_MODE: u32 = 0o600;
pub const PROGRESS_COALESCE_SECONDS: Duration = Duration::from_secs(1);
static ATTEMPT_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The install-status domain's complete provider allowlist, matching
/// Python's `install_state.PROVIDERS`. `read_status` and `write_status`
/// validate against this and build their rejection message from it, so the
/// accepted set and the message describing it can never drift apart.
pub const PROVIDERS: &[&str] = &["local", "parakeet"];

fn unknown_provider() -> StatusError {
    let mut sorted = PROVIDERS.to_vec();
    sorted.sort_unstable();
    let listed = sorted
        .iter()
        .map(|name| format!("'{name}'"))
        .collect::<Vec<_>>()
        .join(", ");
    StatusError::Diagnostic(MessageDetail::message(
        "journal.cli.install.status.malformed.providers",
        [("listed", &listed)],
    ))
}

#[derive(Debug, Error)]
pub enum StatusError {
    #[error("malformed install status: {0}")]
    Malformed(String),
    #[error("install status conflict: {0}")]
    Conflict(String),
    #[error("{0}")]
    Diagnostic(MessageDetail),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("status lock error: {0}")]
    Lock(String),
}

impl StatusError {
    pub fn into_detail(self) -> MessageDetail {
        match self {
            Self::Diagnostic(detail) => detail,
            Self::Malformed(_) | Self::Conflict(_) => self.to_string().into(),
            Self::Io(error) => super::io_detail(error),
            Self::Json(error) => error.to_string().into(),
            Self::Lock(error) => {
                MessageDetail::message("journal.cli.install.status.lock", [("error", &error)])
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallStatus {
    pub schema_version: u64,
    pub provider: String,
    pub revision: u64,
    pub install_state: String,
    pub attempt_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admission_warning: Option<String>,
    pub target_fingerprint_json: Option<String>,
    pub target_fingerprint_sha256: Option<String>,
    pub started_at: Option<String>,
    pub last_transition_at: Option<String>,
    pub last_progress_at: Option<String>,
    pub completed_at: Option<String>,
    pub progress_bytes_received: Option<u64>,
    pub progress_bytes_total: Option<u64>,
    pub install_error: Option<String>,
    pub error_code: Option<String>,
    pub owner: Option<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObserveAttempt {
    Terminal(InstallStatus),
    DifferentTarget(InstallStatus),
    TimedOut,
}

pub fn status_path(journal: &Path, provider: &str) -> PathBuf {
    journal
        .join("health/providers")
        .join(format!("{provider}.json"))
}

pub fn idle_status(provider: &str) -> InstallStatus {
    InstallStatus {
        schema_version: 1,
        provider: provider.to_owned(),
        revision: 0,
        install_state: "idle".to_owned(),
        attempt_id: None,
        admission_warning: None,
        target_fingerprint_json: None,
        target_fingerprint_sha256: None,
        started_at: None,
        last_transition_at: None,
        last_progress_at: None,
        completed_at: None,
        progress_bytes_received: None,
        progress_bytes_total: None,
        install_error: None,
        error_code: None,
        owner: None,
    }
}

pub fn is_in_flight(state: &str) -> bool {
    matches!(
        state,
        "resolving" | "downloading" | "verifying" | "installing"
    )
}

pub fn is_terminal(state: &str) -> bool {
    matches!(state, "idle" | "installed" | "failed")
}

fn valid_state(state: &str) -> bool {
    is_in_flight(state) || is_terminal(state)
}

fn validate(status: &InstallStatus, provider: &str) -> Result<(), StatusError> {
    if status.schema_version != 1
        || status.provider != provider
        || !valid_state(&status.install_state)
    {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.invalid.provider",
            [("provider", &provider)],
        )));
    }
    if status
        .owner
        .as_ref()
        .is_some_and(|owner| !owner.is_object())
    {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.owner.must.be.an.object.or.null",
            [],
        )));
    }
    Ok(())
}

pub fn read_status(journal: &Path, provider: &str) -> Result<InstallStatus, StatusError> {
    if !PROVIDERS.contains(&provider) {
        return Err(unknown_provider());
    }
    let path = status_path(journal, provider);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(idle_status(provider));
        }
        Err(error) => return Err(error.into()),
    };
    let status: InstallStatus = serde_json::from_slice(&bytes).map_err(|_| {
        StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.file",
            [("path", &path.display())],
        ))
    })?;
    validate(&status, provider)?;
    Ok(status)
}

/// Read a provider's install status as an observer should report it.
///
/// The record says what the last installer wrote; only the provider lease says
/// whether that installer is still running. An in-flight record whose lease is
/// free was left by an installer that exited without a terminal write (killed,
/// crashed, or stopped with its journal), so it reads as interrupted instead of
/// in progress. Nothing is written: the next installer records the
/// interruption when it begins.
pub fn read_observed_status(journal: &Path, provider: &str) -> Result<InstallStatus, StatusError> {
    observed_status(journal, provider, read_status(journal, provider)?)
}

fn observed_status(
    journal: &Path,
    provider: &str,
    first: InstallStatus,
) -> Result<InstallStatus, StatusError> {
    if !is_in_flight(&first.install_state) || super::lease::is_held(journal, provider)? {
        return Ok(first);
    }
    // An installer that finished or began between the two reads moved the
    // revision; report what it wrote rather than the record it replaced.
    let second = read_status(journal, provider)?;
    if second.revision != first.revision || !is_in_flight(&second.install_state) {
        return Ok(second);
    }
    let mut interrupted = second;
    interrupted.install_state = "failed".to_owned();
    interrupted.install_error = Some("install_interrupted".to_owned());
    interrupted.error_code = Some("install_interrupted".to_owned());
    interrupted.progress_bytes_received = None;
    interrupted.progress_bytes_total = None;
    Ok(interrupted)
}

pub fn begin(
    journal: &Path,
    fingerprint_json: String,
    fingerprint_sha256: String,
    owner: Option<Value>,
    state: &str,
    admission_warning: Option<String>,
) -> Result<InstallStatus, StatusError> {
    if !is_in_flight(state) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in",
            [],
        )));
    }
    let mut next = read_status(journal, "local")?;
    next.target_fingerprint_json = Some(fingerprint_json);
    next.target_fingerprint_sha256 = Some(fingerprint_sha256);
    next.attempt_id = Some(new_attempt_id());
    next.owner = owner;
    next.admission_warning = admission_warning;
    write_status(journal, transition(next, state, None, None)?)
}

pub fn assert_current(
    journal: &Path,
    attempt: &InstallStatus,
) -> Result<InstallStatus, StatusError> {
    let current = read_status(journal, &attempt.provider)?;
    if !is_in_flight(&current.install_state) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight",
            [],
        )));
    }
    if current.attempt_id != attempt.attempt_id {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.install.attempt.id.changed",
            [],
        )));
    }
    if current.target_fingerprint_sha256 != attempt.target_fingerprint_sha256 {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.install.target.fingerprint.changed",
            [],
        )));
    }
    Ok(current)
}

pub fn observe_attempt<F>(
    journal: &Path,
    provider: &str,
    target_fingerprint_sha256: &str,
    poll_interval: Duration,
    timeout: Duration,
    progress_interval: Duration,
    mut progress: F,
) -> Result<ObserveAttempt, StatusError>
where
    F: FnMut(&InstallStatus),
{
    let deadline = Instant::now() + timeout;
    let mut last_progress_at = None;
    let mut last_progress_key = None;
    loop {
        let current = read_status(journal, provider)?;
        if current.target_fingerprint_sha256.as_deref() != Some(target_fingerprint_sha256) {
            return Ok(ObserveAttempt::DifferentTarget(current));
        }
        let current = observed_status(journal, provider, current)?;
        if current.target_fingerprint_sha256.as_deref() != Some(target_fingerprint_sha256) {
            return Ok(ObserveAttempt::DifferentTarget(current));
        }
        let key = (
            current.install_state.clone(),
            current.progress_bytes_received,
            current.progress_bytes_total,
            current.install_error.clone(),
            current.error_code.clone(),
        );
        let now = Instant::now();
        if last_progress_key.as_ref() != Some(&key)
            || last_progress_at.is_none_or(|last| now.duration_since(last) >= progress_interval)
        {
            progress(&current);
            last_progress_key = Some(key);
            last_progress_at = Some(now);
        }
        if is_terminal(&current.install_state) {
            return Ok(ObserveAttempt::Terminal(current));
        }
        if now >= deadline {
            return Ok(ObserveAttempt::TimedOut);
        }
        std::thread::sleep(poll_interval);
    }
}

pub fn record_interrupted(
    journal: &Path,
    attempt_id: &str,
    target_fingerprint_sha256: Option<&str>,
) -> Result<InstallStatus, StatusError> {
    let current = read_status(journal, "local")?;
    if !is_in_flight(&current.install_state) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted",
            [],
        )));
    }
    if current.attempt_id.as_deref() != Some(attempt_id) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match",
            [],
        )));
    }
    if current.target_fingerprint_sha256.as_deref() != target_fingerprint_sha256 {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match",
            [],
        )));
    }
    write_status(
        journal,
        transition(
            current,
            "failed",
            Some("install_interrupted".to_owned()),
            Some("install_interrupted".to_owned()),
        )?,
    )
}

#[cfg(unix)]
type StatusLock = nix::fcntl::Flock<File>;
#[cfg(not(unix))]
type StatusLock = File;

fn status_lock(path: &Path) -> Result<StatusLock, StatusError> {
    let lock_path = PathBuf::from(format!("{}.lock", path.display()));
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock_path)?;
    set_mode(&file)?;
    #[cfg(unix)]
    {
        nix::fcntl::Flock::lock(file, nix::fcntl::FlockArg::LockExclusive)
            .map_err(|(_file, error)| StatusError::Lock(error.to_string()))
    }
    #[cfg(not(unix))]
    {
        file.lock()
            .map_err(|err| StatusError::Lock(err.to_string()))?;
        Ok(file)
    }
}

fn set_mode(_file: &File) -> Result<(), std::io::Error> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        _file.set_permissions(fs::Permissions::from_mode(STATUS_MODE))?;
    }
    Ok(())
}

fn atomic_replace(path: &Path, status: &InstallStatus) -> Result<(), StatusError> {
    let parent = path.parent().expect("status path has parent");
    fs::create_dir_all(parent)?;
    let mut bytes = serde_json::to_vec_pretty(status)?;
    bytes.push(b'\n');
    solstone_core_journal_io::atomic_replace(
        path,
        &bytes,
        solstone_core_journal_io::AtomicWriteOptions {
            mode: Some(STATUS_MODE),
        },
    )
    .map_err(std::io::Error::other)?;
    Ok(())
}

fn read_unlocked(path: &Path, provider: &str) -> Result<InstallStatus, StatusError> {
    if !path.exists() {
        return Ok(idle_status(provider));
    }
    let status: InstallStatus = serde_json::from_slice(&fs::read(path)?).map_err(|_| {
        StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.file",
            [("path", &path.display())],
        ))
    })?;
    validate(&status, provider)?;
    Ok(status)
}

pub fn write_status(journal: &Path, incoming: InstallStatus) -> Result<InstallStatus, StatusError> {
    write_status_detail(journal, incoming, None)
}

pub(super) fn write_status_detail(
    journal: &Path,
    incoming: InstallStatus,
    detail: Option<&MessageDetail>,
) -> Result<InstallStatus, StatusError> {
    let provider = incoming.provider.clone();
    if !PROVIDERS.contains(&provider.as_str()) {
        return Err(unknown_provider());
    }
    validate(&incoming, &provider)?;
    let path = status_path(journal, &provider);
    let _lock = status_lock(&path)?;
    let current = read_unlocked(&path, &provider)?;
    let accepted = accept_transition(&current, &incoming)?;
    if accepted == current {
        return Ok(current);
    }
    let mut stored = accepted;
    stored.revision = current.revision + 1;
    atomic_replace(&path, &stored)?;
    display::publish(journal, &stored, detail);
    Ok(stored)
}

fn accept_transition(
    current: &InstallStatus,
    incoming: &InstallStatus,
) -> Result<InstallStatus, StatusError> {
    let same_attempt = incoming.attempt_id.is_some() && incoming.attempt_id == current.attempt_id;
    if is_terminal(&current.install_state) && same_attempt {
        return Ok(current.clone());
    }
    if is_terminal(&current.install_state) {
        if incoming.revision != current.revision {
            return Err(StatusError::Diagnostic(MessageDetail::message(
                "journal.cli.install.status.conflict.stale.install.status.revision",
                [],
            )));
        }
        if incoming.install_state == "idle" {
            return Ok(incoming.clone());
        }
        if incoming.attempt_id.is_none() {
            return Err(StatusError::Diagnostic(MessageDetail::message(
                "journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id",
                [],
            )));
        }
        if is_in_flight(&incoming.install_state) && incoming.attempt_id == current.attempt_id {
            return Err(StatusError::Diagnostic(MessageDetail::message(
                "journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id",
                [],
            )));
        }
        if is_in_flight(&incoming.install_state)
            || matches!(incoming.install_state.as_str(), "installed" | "failed")
        {
            return Ok(incoming.clone());
        }
    }
    if is_in_flight(&current.install_state) {
        if !same_attempt {
            return Err(StatusError::Diagnostic(MessageDetail::message(
                "journal.cli.install.status.conflict.different.attempt.while.install.in.flight",
                [],
            )));
        }
        if incoming.revision != current.revision {
            return Err(StatusError::Diagnostic(MessageDetail::message(
                "journal.cli.install.status.conflict.stale.install.status.revision",
                [],
            )));
        }
        if is_in_flight(&incoming.install_state) {
            if current.install_state == incoming.install_state
                && current.progress_bytes_total == incoming.progress_bytes_total
                && current.progress_bytes_received == incoming.progress_bytes_received
            {
                return Ok(current.clone());
            }
            if current.install_state == incoming.install_state
                && current.progress_bytes_total == incoming.progress_bytes_total
                && current.progress_bytes_received == incoming.progress_bytes_received
                && current.last_progress_at == incoming.last_progress_at
            {
                return Ok(current.clone());
            }
            return Ok(incoming.clone());
        }
        if matches!(incoming.install_state.as_str(), "installed" | "failed") {
            return Ok(incoming.clone());
        }
    }
    Err(StatusError::Diagnostic(MessageDetail::message(
        "journal.cli.install.status.conflict.illegal.install.status.transition",
        [],
    )))
}

pub fn transition(
    mut current: InstallStatus,
    state: &str,
    error: Option<String>,
    error_code: Option<String>,
) -> Result<InstallStatus, StatusError> {
    if !valid_state(state) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.malformed.state",
            [("state", &state)],
        )));
    }
    let timestamp = now();
    let was_terminal = is_terminal(&current.install_state);
    if was_terminal && is_in_flight(state) {
        current.attempt_id = Some(new_attempt_id());
    }
    if current.attempt_id.is_none() && state != "idle" {
        current.attempt_id = Some(new_attempt_id());
    }
    current.install_state = state.to_owned();
    if state == "idle" {
        current.attempt_id = None;
        current.admission_warning = None;
    }
    if was_terminal && is_in_flight(state) {
        current.started_at = Some(timestamp.clone());
    }
    current.last_transition_at = Some(timestamp.clone());
    current.last_progress_at = is_in_flight(state).then_some(timestamp.clone());
    current.completed_at = (is_terminal(state) && state != "idle").then_some(timestamp);
    if is_terminal(state) {
        current.progress_bytes_received = None;
        current.progress_bytes_total = None;
    }
    current.install_error = (state == "failed").then_some(error).flatten();
    current.error_code = (state == "failed").then_some(error_code).flatten();
    Ok(current)
}

pub fn begin_or_replace(
    journal: &Path,
    provider: &str,
    fingerprint_json: String,
    fingerprint_sha256: String,
    owner: Option<Value>,
    state: &str,
    admission_warning: Option<String>,
) -> Result<InstallStatus, StatusError> {
    let current = read_status(journal, provider)?;
    let mut next = current;
    if is_in_flight(&next.install_state) {
        next = transition(
            next,
            "failed",
            Some("install_interrupted".to_owned()),
            Some("install_interrupted".to_owned()),
        )?;
        next = write_status(journal, next)?;
    }
    next.target_fingerprint_json = Some(fingerprint_json);
    next.target_fingerprint_sha256 = Some(fingerprint_sha256);
    next.owner = owner;
    next.admission_warning = admission_warning;
    next.attempt_id = Some(new_attempt_id());
    next = transition(next, state, None, None)?;
    write_status(journal, next)
}

pub fn bump_progress(
    mut status: InstallStatus,
    received: Option<u64>,
    total: Option<u64>,
    last_write: &mut Instant,
) -> Result<Option<InstallStatus>, StatusError> {
    if !is_in_flight(&status.install_state) {
        return Err(StatusError::Diagnostic(MessageDetail::message(
            "journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for",
            [],
        )));
    }
    let total_changed = total.is_some_and(|value| Some(value) != status.progress_bytes_total);
    if received.is_some() {
        status.progress_bytes_received = received;
    }
    if total.is_some() {
        status.progress_bytes_total = total;
    }
    status.last_progress_at = Some(now());
    if total_changed || last_write.elapsed() >= PROGRESS_COALESCE_SECONDS {
        *last_write = Instant::now();
        return Ok(Some(status));
    }
    Ok(None)
}

fn now() -> String {
    utc_z(Timestamp::now(), Precision::Micros)
}
fn new_attempt_id() -> String {
    format!(
        "{:016x}{:016x}",
        i64::try_from(Timestamp::now().as_nanosecond()).unwrap_or_default() as u64,
        ATTEMPT_COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

/// Record a fresh early refusal while holding the installer lease. A live
/// install owns its status; an abandoned attempt is retired before replacing it.
pub fn record_terminal_refusal(
    journal: &Path,
    provider: &str,
    reason_code: &str,
    message: &str,
) -> Result<InstallStatus, StatusError> {
    record_terminal_refusal_detail(journal, provider, reason_code, &message.into())
}

pub fn record_terminal_refusal_detail(
    journal: &Path,
    provider: &str,
    reason_code: &str,
    detail: &MessageDetail,
) -> Result<InstallStatus, StatusError> {
    if !PROVIDERS.contains(&provider) {
        return Err(unknown_provider());
    }
    let Some(lease) = super::lease::acquire(journal, provider)? else {
        return read_status(journal, provider);
    };
    record_terminal_refusal_with_lease(journal, provider, reason_code, detail, &lease)
}

pub fn record_terminal_refusal_if_unchanged(
    journal: &Path,
    provider: &str,
    observed_attempt_id: Option<&str>,
    observed_revision: u64,
    reason_code: &str,
    message: &str,
) -> Result<InstallStatus, StatusError> {
    record_terminal_refusal_detail_if_unchanged(
        journal,
        provider,
        observed_attempt_id,
        observed_revision,
        reason_code,
        &message.into(),
    )
}

pub fn record_terminal_refusal_detail_if_unchanged(
    journal: &Path,
    provider: &str,
    observed_attempt_id: Option<&str>,
    observed_revision: u64,
    reason_code: &str,
    detail: &MessageDetail,
) -> Result<InstallStatus, StatusError> {
    if !PROVIDERS.contains(&provider) {
        return Err(unknown_provider());
    }
    let Some(lease) = super::lease::acquire(journal, provider)? else {
        return read_status(journal, provider);
    };
    let current = read_status(journal, provider)?;
    if current.revision != observed_revision || current.attempt_id.as_deref() != observed_attempt_id
    {
        return Ok(current);
    }
    record_terminal_refusal_with_lease(journal, provider, reason_code, detail, &lease)
}

pub(crate) fn record_terminal_refusal_with_lease(
    journal: &Path,
    provider: &str,
    reason_code: &str,
    detail: &MessageDetail,
    _lease: &super::lease::InstallLease,
) -> Result<InstallStatus, StatusError> {
    let mut current = read_status(journal, provider)?;
    if is_in_flight(&current.install_state) {
        current = write_status(
            journal,
            transition(
                current,
                "failed",
                Some("install_interrupted".to_owned()),
                Some("install_interrupted".to_owned()),
            )?,
        )?;
    }
    current.attempt_id = Some(new_attempt_id());
    current.owner = None;
    current.admission_warning = None;
    current.target_fingerprint_json = None;
    current.target_fingerprint_sha256 = None;
    current.started_at = Some(now());
    let failed = transition(
        current,
        "failed",
        Some(detail.to_string()),
        Some(reason_code.to_owned()),
    )?;
    write_status_detail(journal, failed, Some(detail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::lease;

    #[test]
    fn record_terminal_refusal_if_unchanged_cases() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();

        // 1. Writes when matching and not in-flight
        let initial = read_status(journal, "local").unwrap();
        let written = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            initial.attempt_id.as_deref(),
            initial.revision,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(written.install_state, "failed");
        assert_eq!(written.error_code.as_deref(), Some("installer_missing"));
        assert_eq!(written.install_error.as_deref(), Some("sibling missing"));
        assert_eq!(written.revision, initial.revision + 1);

        // 2. Writes nothing on revision mismatch
        let current = read_status(journal, "local").unwrap();
        let unchanged = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            current.attempt_id.as_deref(),
            current.revision + 99,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(unchanged.revision, current.revision);
        assert_eq!(unchanged.attempt_id, current.attempt_id);

        // 3. Writes nothing on attempt-id mismatch
        let unchanged = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            Some("wrong-attempt-id"),
            current.revision,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(unchanged.revision, current.revision);
        assert_eq!(unchanged.attempt_id, current.attempt_id);

        // 4. A live installer retains authority over its in-flight record
        let in_flight = transition(current.clone(), "downloading", None, None).unwrap();
        let in_flight = write_status(journal, in_flight).unwrap();
        let live_lease = lease::acquire(journal, "local").unwrap().unwrap();
        let unchanged = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            in_flight.attempt_id.as_deref(),
            in_flight.revision,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(unchanged.install_state, "downloading");
        assert_eq!(unchanged.revision, in_flight.revision);
        drop(live_lease);

        // Transition back to failed/not in-flight for lease test
        let current = write_status(
            journal,
            transition(in_flight, "failed", None, None).unwrap(),
        )
        .unwrap();

        // 5. Writes nothing when lease already held
        let _lease = lease::acquire(journal, "local").unwrap().unwrap();
        let unchanged = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            current.attempt_id.as_deref(),
            current.revision,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(unchanged.revision, current.revision);
        assert_eq!(unchanged.attempt_id, current.attempt_id);
        drop(_lease);

        // 6. Garbage JSON returns Malformed and bytes stay
        let path = status_path(journal, "local");
        std::fs::write(&path, b"not json").unwrap();
        let err = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            None,
            1,
            "installer_missing",
            "sibling missing",
        )
        .unwrap_err();
        assert!(matches!(err, StatusError::Diagnostic(_)));
        assert_eq!(std::fs::read(&path).unwrap(), b"not json");
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod full_tests {
    use super::*;

    use crate::install::lease;

    #[test]
    fn interrupted_status_publication_does_not_prevent_a_fresh_install() {
        const CHILD: &str = "STATUS_RETRY_FIXTURE";
        if let Some(provider) = std::env::var_os(CHILD) {
            let provider = provider.to_str().unwrap();
            let root = std::env::var_os("STATUS_RETRY_DIR").unwrap();
            let journal = Path::new(&root);
            let _lease = lease::acquire(journal, provider).unwrap().unwrap();
            let path = status_path(journal, provider);
            let abandoned = path.with_file_name(format!(".{provider}.json.2.tmp"));
            fs::write(&abandoned, b"unrelated").unwrap();
            let stored = begin_or_replace(
                journal,
                provider,
                "{}".into(),
                "target".into(),
                None,
                "resolving",
                None,
            )
            .unwrap();
            assert_eq!(stored.revision, 1);
            assert_eq!(stored.install_state, "resolving");
            assert_eq!(fs::read(&abandoned).unwrap(), b"unrelated");
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                format!("{}\n", serde_json::to_string_pretty(&stored).unwrap())
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
            }
            return;
        }
        let mut failed = Vec::new();
        for provider in PROVIDERS {
            let root = tempfile::tempdir().unwrap();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "install::status::full_tests::interrupted_status_publication_does_not_prevent_a_fresh_install"])
                .env(CHILD, provider)
                .env("STATUS_RETRY_DIR", root.path())
                .status()
                .unwrap();
            if !status.success() || !status_path(root.path(), provider).is_file() {
                failed.push(provider);
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    fn status_writers_wait_for_the_owned_lock_then_reject_a_stale_revision() {
        let directory = tempfile::tempdir().unwrap();
        let journal = directory.path();
        let original = begin_or_replace(
            journal,
            "local",
            "{}".into(),
            "fp".into(),
            None,
            "resolving",
            None,
        )
        .unwrap();
        let stale = transition(original.clone(), "verifying", None, None).unwrap();
        let current = write_status(
            journal,
            transition(original, "downloading", None, None).unwrap(),
        )
        .unwrap();
        let lock = status_lock(&status_path(journal, "local")).unwrap();
        let path = journal.to_owned();
        let (entered, ready) = std::sync::mpsc::channel();
        let (completed, result) = std::sync::mpsc::channel();
        let writer = std::thread::spawn(move || {
            entered.send(()).unwrap();
            completed.send(write_status(&path, stale)).unwrap();
        });
        ready.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(matches!(
            result.recv_timeout(Duration::from_millis(50)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ));
        drop(lock);
        assert!(matches!(
            result.recv_timeout(Duration::from_secs(2)).unwrap(),
            Err(StatusError::Diagnostic(_))
        ));
        writer.join().unwrap();
        assert_eq!(read_status(journal, "local").unwrap(), current);
        let installed = write_status(
            journal,
            transition(current, "installed", None, None).unwrap(),
        )
        .unwrap();
        assert_eq!(installed.install_state, "installed");
    }

    #[test]
    fn delayed_local_refusal_loses_to_a_newer_attempt() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();

        let old_attempt = "old-attempt";
        let old_rev = 0;

        let newer = begin_or_replace(
            journal,
            "local",
            "{}".to_string(),
            "fp".to_string(),
            None,
            "downloading",
            None,
        )
        .unwrap();
        let minted_id = newer.attempt_id.clone().unwrap();

        let res = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            Some(old_attempt),
            old_rev,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();

        assert_eq!(res.attempt_id.as_deref(), Some(minted_id.as_str()));
        assert_eq!(res.install_state, "downloading");
        let on_disk = read_status(journal, "local").unwrap();
        assert_eq!(on_disk.attempt_id.as_deref(), Some(minted_id.as_str()));
        assert_eq!(on_disk.install_state, "downloading");

        let _installed = write_status(
            journal,
            transition(on_disk, "installed", None, None).unwrap(),
        )
        .unwrap();

        let res2 = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            Some(old_attempt),
            old_rev,
            "installer_missing",
            "sibling missing",
        )
        .unwrap();
        assert_eq!(res2.attempt_id.as_deref(), Some(minted_id.as_str()));
        assert_eq!(res2.install_state, "installed");

        let on_disk2 = read_observed_status(journal, "local").unwrap();
        assert_eq!(on_disk2.attempt_id.as_deref(), Some(minted_id.as_str()));
        assert_eq!(on_disk2.install_state, "installed");

        let path = status_path(journal, "local");
        std::fs::write(&path, b"corrupt bytes").unwrap();
        let err = record_terminal_refusal_if_unchanged(
            journal,
            "local",
            Some(old_attempt),
            old_rev,
            "installer_missing",
            "sibling missing",
        )
        .unwrap_err();
        assert!(matches!(err, StatusError::Diagnostic(_)));
        assert_eq!(std::fs::read(&path).unwrap(), b"corrupt bytes");
    }
}
