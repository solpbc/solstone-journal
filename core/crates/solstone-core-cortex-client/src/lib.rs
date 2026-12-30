// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared native Cortex request dispatch and durable use-log waiting.

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender, CallosumSocketConnection};
use solstone_core_journal_io::cortex_use::{allocate_cortex_use_id, talent_directory_name};

mod receipt;
pub use receipt::read_completed_use_events;

const CLAIM_POLL_INTERVAL: Duration = Duration::from_millis(100);
const OUTCOME_POLL_INTERVAL: Duration = Duration::from_millis(500);
const SOCKET_TIMEOUT: Duration = Duration::from_secs(2);
const CLAIM_WINDOW_LADDERS: [&[Duration]; 2] = [
    &[
        Duration::from_secs(1),
        Duration::from_secs(1),
        Duration::from_secs(1),
    ],
    &[
        Duration::from_secs(1),
        Duration::from_secs(2),
        Duration::from_secs(4),
        Duration::from_secs(8),
        Duration::from_secs(15),
    ],
];

/// Explicit dispatch and wait timing for a Cortex caller.
///
/// The claim windows are deliberately constructors rather than a default: the
/// caller must choose either interactive or think behavior.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CortexRequestPolicy {
    claim_windows: Vec<Duration>,
    outcome_deadline: Option<Duration>,
}

impl CortexRequestPolicy {
    /// Fast-fail timing for an interactive request.
    #[must_use]
    pub fn interactive() -> Self {
        Self {
            claim_windows: CLAIM_WINDOW_LADDERS[0].to_vec(),
            outcome_deadline: Some(Duration::from_secs(600)),
        }
    }

    /// Patient timing for a think orchestration request.
    #[must_use]
    pub fn think() -> Self {
        Self {
            claim_windows: CLAIM_WINDOW_LADDERS[1].to_vec(),
            outcome_deadline: Some(Duration::from_secs(610)),
        }
    }

    #[must_use]
    pub fn claim_windows(&self) -> &[Duration] {
        &self.claim_windows
    }

    #[must_use]
    pub fn outcome_deadline(&self) -> Option<Duration> {
        self.outcome_deadline
    }

    /// A no-deadline policy still waits on the bounded 0.5-second poll interval;
    /// it never turns the wait loop into a zero-wait spin.
    #[must_use]
    pub fn without_outcome_deadline(mut self) -> Self {
        self.outcome_deadline = None;
        self
    }
}

/// Whether Cortex has durably created the requested use log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseFileStatus {
    Completed,
    Running,
    NotFound,
}

/// End state of a durable Cortex use log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseEndState {
    Finish,
    Error,
    Running,
    Unknown,
}

impl UseEndState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Finish => "finish",
            Self::Error => "error",
            Self::Running => "running",
            Self::Unknown => "unknown",
        }
    }

    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Finish | Self::Error)
    }
}

/// A timeout identified per requested use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimedOutUse {
    /// No durable use file appeared before the overall deadline.
    LostAtDeadline { use_id: String },
    /// A durable use file exists but it has no terminal event.
    GenuineTimeout { use_id: String },
}

impl TimedOutUse {
    #[must_use]
    pub fn use_id(&self) -> &str {
        match self {
            Self::LostAtDeadline { use_id } | Self::GenuineTimeout { use_id } => use_id,
        }
    }
}

/// Per-use terminal states and deadline outcomes for a batch wait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitForUsesReport {
    pub completed: BTreeMap<String, UseCompletion>,
    pub timed_out: Vec<TimedOutUse>,
}

/// Terminal outcome plus the bool-only fields carried by a Cortex finish event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseCompletion {
    pub end_state: UseEndState,
    pub finish_fields: FinishFields,
}

/// Finish-only fields the reference exposes to orchestration callers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FinishFields {
    /// Present only when the finish event holds a JSON boolean.  Python uses
    /// `isinstance(output_changed, bool)`, so truthy non-bools are discarded.
    pub output_changed: Option<bool>,
}

/// The dispatch failures distinguish a failed bus send from an unclaimed request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispatchError {
    Unavailable,
    NotClaimed { use_id: String },
}

/// Read failures are intentionally surfaced instead of being silently truncated.
#[derive(Debug)]
pub enum CortexClientError {
    Dispatch(DispatchError),
    ReadUseLog(io::Error),
}

impl From<DispatchError> for CortexClientError {
    fn from(error: DispatchError) -> Self {
        Self::Dispatch(error)
    }
}

/// One flat Cortex request. Configuration cannot replace its allocated identity
/// or talent name.
#[derive(Clone, Debug, PartialEq)]
pub struct CortexRequest {
    pub prompt: String,
    pub name: String,
    pub config: Map<String, Value>,
}

impl CortexRequest {
    #[must_use]
    pub fn new(prompt: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            name: name.into(),
            config: Map::new(),
        }
    }

    #[must_use]
    pub fn with_config(mut self, config: Map<String, Value>) -> Self {
        self.config = config;
        self
    }

    pub fn request_line(&self, ts: i64, use_id: &str) -> Result<String, serde_json::Error> {
        let mut extra = Map::new();
        extra.insert("use_id".to_owned(), Value::String(use_id.to_owned()));
        extra.insert("prompt".to_owned(), Value::String(self.prompt.clone()));
        extra.insert("name".to_owned(), Value::String(self.name.clone()));
        extra.extend(self.config.clone());
        extra.insert("name".to_owned(), Value::String(self.name.clone()));
        extra.insert("use_id".to_owned(), Value::String(use_id.to_owned()));
        let envelope = CallosumEnvelope {
            tract: "cortex".to_owned(),
            event: "request".to_owned(),
            ts: Some(ts),
            extra,
        };
        let mut line = serde_json::to_string(&envelope)?;
        line.push('\n');
        Ok(line)
    }
}

/// Thread-safe monotonic use-id allocation from an injected millisecond clock.
pub struct UseIdAllocator {
    clock: Box<dyn Fn() -> Option<i64> + Send + Sync>,
    previous: Mutex<Option<i64>>,
}

impl UseIdAllocator {
    #[must_use]
    pub fn new(clock: impl Fn() -> Option<i64> + Send + Sync + 'static) -> Self {
        Self {
            clock: Box::new(clock),
            previous: Mutex::new(None),
        }
    }

    #[must_use]
    pub fn system() -> Self {
        Self::new(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|duration| i64::try_from(duration.as_millis()).ok())
        })
    }

    pub fn next(&self) -> Result<i64, DispatchError> {
        let now = (self.clock)().ok_or(DispatchError::Unavailable)?;
        let mut previous = self.previous.lock().expect("use-id mutex is not poisoned");
        let issued = match *previous {
            Some(last) => now.max(last.checked_add(1).ok_or(DispatchError::Unavailable)?),
            None => now,
        };
        *previous = Some(issued);
        Ok(issued)
    }
}

/// Native client shared by identity-health, engage, and the think orchestrator.
pub struct CortexRequestClient {
    journal: PathBuf,
    policy: CortexRequestPolicy,
    use_ids: UseIdAllocator,
}

impl CortexRequestClient {
    #[must_use]
    pub fn new(journal: impl AsRef<Path>, policy: CortexRequestPolicy) -> Self {
        Self::with_allocator(journal, policy, UseIdAllocator::system())
    }

    #[must_use]
    pub fn with_allocator(
        journal: impl AsRef<Path>,
        policy: CortexRequestPolicy,
        use_ids: UseIdAllocator,
    ) -> Self {
        Self {
            journal: journal.as_ref().to_path_buf(),
            policy,
            use_ids,
        }
    }

    pub async fn dispatch(&self, request: &CortexRequest) -> Result<String, DispatchError> {
        self.dispatch_prepared(request, &mut |_| Ok(())).await
    }

    /// Reserve and persist the caller's durable receipt before broadcasting.
    /// A preparation failure sends nothing; retry may safely use the reserved id.
    pub async fn dispatch_prepared(
        &self,
        request: &CortexRequest,
        prepare: &mut (dyn FnMut(&str) -> io::Result<()> + Send),
    ) -> Result<String, DispatchError> {
        let ts = allocate_cortex_use_id(&self.journal, self.use_ids.next()?).map_err(|error| {
            eprintln!("cortex: could not reserve use identity: {error}");
            DispatchError::Unavailable
        })?;
        let use_id = ts.to_string();
        prepare(&use_id).map_err(|error| {
            eprintln!("cortex: could not persist request receipt: {error}");
            DispatchError::Unavailable
        })?;
        self.dispatch_with_use_id(request, ts, use_id).await
    }

    pub async fn dispatch_with_use_id(
        &self,
        request: &CortexRequest,
        ts: i64,
        use_id: String,
    ) -> Result<String, DispatchError> {
        let talents_dir = self.journal.join("talents");
        fs::create_dir_all(&talents_dir).map_err(|_| DispatchError::Unavailable)?;
        let line = request
            .request_line(ts, &use_id)
            .map_err(|_| DispatchError::Unavailable)?;
        let sender = CallosumOneShotSender::new(
            self.journal.join("health").join("callosum.sock"),
            SOCKET_TIMEOUT,
        );

        // Send once per claim window with the same poll interleave. The
        // reference explains why: these windows exist to survive a lost
        // broadcast, not a slow one.
        for window in self.policy.claim_windows() {
            sender
                .send_line(&line)
                .map_err(|_| DispatchError::Unavailable)?;
            if wait_for_durable_claim(&talents_dir, &request.name, &use_id, *window)
                .await
                .map_err(|_| DispatchError::Unavailable)?
            {
                return Ok(use_id);
            }
        }
        Err(DispatchError::NotClaimed { use_id })
    }

    /// Wait for all requested uses, retaining a distinct result for every id.
    pub async fn wait_for_uses(
        &self,
        use_ids: &[String],
    ) -> Result<WaitForUsesReport, CortexClientError> {
        self.wait_for_uses_with_deadline(use_ids, self.policy.outcome_deadline())
            .await
    }

    /// Wait with the caller's explicit overall deadline. `None` retains the
    /// bounded poll interval while removing only the overall deadline.
    pub async fn wait_for_uses_with_deadline(
        &self,
        use_ids: &[String],
        deadline: Option<Duration>,
    ) -> Result<WaitForUsesReport, CortexClientError> {
        wait_for_uses_with(&self.journal, use_ids, deadline, OUTCOME_POLL_INTERVAL).await
    }

    /// Wait for all requested uses, reading status directly from disk without
    /// connecting to the Callosum socket.
    pub fn wait_for_uses_from_disk(
        &self,
        use_ids: &[String],
    ) -> Result<WaitForUsesReport, CortexClientError> {
        let mut pending = use_ids.iter().cloned().collect::<HashSet<_>>();
        let mut report = WaitForUsesReport::default();
        let completed_ids = use_ids
            .iter()
            .filter_map(|id| {
                matches!(
                    use_file_status(&self.journal.join("talents"), id),
                    Ok(UseFileStatus::Completed)
                )
                .then_some(id.clone())
            })
            .collect::<HashSet<_>>();
        let mut completed_pending = completed_ids;
        recover_completed_from_disk(&self.journal, &mut completed_pending, &mut report.completed)?;
        pending.retain(|id| !report.completed.contains_key(id));
        for use_id in pending {
            let timed_out = match use_file_status(&self.journal.join("talents"), &use_id)
                .map_err(CortexClientError::ReadUseLog)?
            {
                UseFileStatus::NotFound => TimedOutUse::LostAtDeadline { use_id },
                UseFileStatus::Completed | UseFileStatus::Running => {
                    TimedOutUse::GenuineTimeout { use_id }
                }
            };
            report.timed_out.push(timed_out);
        }
        report
            .timed_out
            .sort_by(|left, right| left.use_id().cmp(right.use_id()));
        Ok(report)
    }
}

/// Poll for a durable Cortex use file after one broadcast.
async fn wait_for_durable_claim(
    talents_dir: &Path,
    name: &str,
    use_id: &str,
    window: Duration,
) -> Result<bool, io::Error> {
    if request_is_claimed(talents_dir, name, use_id)? {
        return Ok(true);
    }
    let deadline = tokio::time::Instant::now() + window;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return Ok(false);
        }
        tokio::time::sleep(CLAIM_POLL_INTERVAL.min(remaining)).await;
        if request_is_claimed(talents_dir, name, use_id)? {
            return Ok(true);
        }
    }
}

fn request_is_claimed(talents_dir: &Path, name: &str, use_id: &str) -> io::Result<bool> {
    let directory = talents_dir.join(talent_directory_name(name));
    for suffix in [".jsonl", "_active.jsonl"] {
        let path = directory.join(format!("{use_id}{suffix}"));
        if read_use_request(&path)?.is_some_and(|request| {
            request.get("use_id").and_then(Value::as_str) == Some(use_id)
                && request.get("name").and_then(Value::as_str) == Some(name)
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// How an event ends a use, if it does. An error marked `"terminal": false`
/// is one the use went on after.
fn end_state_of(kind: Option<&str>, terminal: Option<&Value>) -> Option<UseEndState> {
    match kind {
        Some("finish") => Some(UseEndState::Finish),
        Some("error") if terminal != Some(&Value::Bool(false)) => Some(UseEndState::Error),
        _ => None,
    }
}

/// Read the last recognized terminal event from a durable use log.
pub fn get_use_end_state(journal: &Path, use_id: &str) -> Result<UseEndState, io::Error> {
    let (status, events) = read_use_log(&journal.join("talents"), use_id)?;
    let Some(events) = events else {
        return Ok(UseEndState::Unknown);
    };
    if let Some(event) = events.into_iter().rev().find_map(|event| {
        end_state_of(
            event.get("event").and_then(Value::as_str),
            event.get("terminal"),
        )
    }) {
        return Ok(event);
    }
    Ok(match status {
        UseFileStatus::Running => UseEndState::Running,
        UseFileStatus::Completed | UseFileStatus::NotFound => UseEndState::Unknown,
    })
}

/// Read all valid event JSON values from a durable use log.
pub fn read_use_events(journal: &Path, use_id: &str) -> Result<Vec<Value>, io::Error> {
    read_use_log(&journal.join("talents"), use_id)?
        .1
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("Talent log not found: {use_id}"),
            )
        })
}

/// Resolve and read a use log across Cortex's completion rename.
///
/// The active leaf can be renamed between resolving it and opening it. Completion only ever
/// moves a log from `_active.jsonl` to `.jsonl`, so resolving once more finds it there.
fn read_use_log(
    talents_dir: &Path,
    use_id: &str,
) -> Result<(UseFileStatus, Option<Vec<Value>>), io::Error> {
    read_use_log_with(talents_dir, use_id, find_use_file)
}

fn read_use_log_with(
    talents_dir: &Path,
    use_id: &str,
    mut find: impl FnMut(&Path, &str) -> Result<(UseFileStatus, Option<PathBuf>), io::Error>,
) -> Result<(UseFileStatus, Option<Vec<Value>>), io::Error> {
    let (status, path) = find(talents_dir, use_id)?;
    let Some(path) = path else {
        return Ok((status, None));
    };
    match read_events_at(&path) {
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && status == UseFileStatus::Running =>
        {
            let (status, path) = find(talents_dir, use_id)?;
            match path {
                Some(path) => Ok((status, Some(read_events_at(&path)?))),
                None => Ok((status, None)),
            }
        }
        events => Ok((status, Some(events?))),
    }
}

/// Return the reference's completed/running/not-found durable-file status.
pub fn use_file_status(talents_dir: &Path, use_id: &str) -> Result<UseFileStatus, io::Error> {
    Ok(find_use_file(talents_dir, use_id)?.0)
}

fn find_use_file(
    talents_dir: &Path,
    use_id: &str,
) -> Result<(UseFileStatus, Option<PathBuf>), io::Error> {
    find_use_file_with(talents_dir, use_id, || {})
}

/// The completed scan runs before the active one, so a completion rename landing between
/// them hid the log from both: a terminal error already on disk read as no log, and the
/// failure was recorded as `reason_code=error` (owner's journal, 2026-10-16, a `screen` use
/// whose log ended in `incomplete_json_length`). The rename is one-way, so once the active
/// leaf is gone a second completed scan finds the log.
fn find_use_file_with(
    talents_dir: &Path,
    use_id: &str,
    mut between_scans: impl FnMut(),
) -> Result<(UseFileStatus, Option<PathBuf>), io::Error> {
    if !talents_dir.exists() {
        return Ok((UseFileStatus::NotFound, None));
    }
    let completed = format!("{use_id}.jsonl");
    if let Some(path) = find_use_leaf(talents_dir, use_id, &completed)? {
        return Ok((UseFileStatus::Completed, Some(path)));
    }
    between_scans();
    if let Some(path) = find_use_leaf(talents_dir, use_id, &format!("{use_id}_active.jsonl"))? {
        return Ok((UseFileStatus::Running, Some(path)));
    }
    if let Some(path) = find_use_leaf(talents_dir, use_id, &completed)? {
        return Ok((UseFileStatus::Completed, Some(path)));
    }
    Ok((UseFileStatus::NotFound, None))
}

fn find_use_leaf(talents_dir: &Path, use_id: &str, leaf: &str) -> io::Result<Option<PathBuf>> {
    for entry in fs::read_dir(talents_dir)? {
        let path = entry?.path();
        if path.is_dir() {
            let candidate = path.join(leaf);
            if candidate.is_file() && candidate_matches(&candidate, use_id)? {
                return Ok(Some(candidate));
            }
        }
    }
    Ok(None)
}

fn candidate_matches(path: &Path, use_id: &str) -> io::Result<bool> {
    Ok(read_use_request(path)?
        .is_some_and(|event| event.get("use_id").and_then(Value::as_str) == Some(use_id)))
}

fn read_use_request(path: &Path) -> io::Result<Option<Value>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let Some(line) = BufReader::new(file).lines().next() else {
        return Ok(None);
    };
    let line = line?;
    let line = line.trim();
    if line.is_empty() {
        return Ok(None);
    }
    Ok(serde_json::from_str(line).ok())
}

fn read_events_at(path: &Path) -> Result<Vec<Value>, io::Error> {
    let file = File::open(path)?;
    let mut events = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(event) => events.push(event),
            Err(_) => {
                // The reference skips JSONDecodeError and continues. Its
                // UnicodeDecodeError is a ValueError, not caught by
                // get_use_end_state's except OSError, so it propagates. Surface
                // IO/UTF-8 failures instead of truncating at a bad line or
                // discarding the whole file, per CLAUDE.md §8: fail loudly.
            }
        }
    }
    Ok(events)
}

async fn wait_for_uses_with(
    journal: &Path,
    use_ids: &[String],
    outcome_deadline: Option<Duration>,
    poll_interval: Duration,
) -> Result<WaitForUsesReport, CortexClientError> {
    let mut pending = use_ids.iter().cloned().collect::<HashSet<_>>();
    let mut report = WaitForUsesReport::default();
    let mut listener =
        CallosumSocketConnection::new(journal.join("health").join("callosum.sock"), Map::new());
    listener.start();

    recover_completed_from_disk(journal, &mut pending, &mut report.completed)?;
    let deadline = outcome_deadline.map(|duration| tokio::time::Instant::now() + duration);
    while !pending.is_empty() {
        let Some(wait_for) = wait_interval(deadline, poll_interval) else {
            break;
        };
        if let Ok(Some(message)) = tokio::time::timeout(wait_for, listener.next_message()).await
            && message.tract == "cortex"
            && let Some(use_id) = message.extra.get("use_id").and_then(Value::as_str)
            && pending.contains(use_id)
            && let Some(end_state) =
                end_state_of(Some(message.event.as_str()), message.extra.get("terminal"))
        {
            pending.remove(use_id);
            report.completed.insert(
                use_id.to_owned(),
                UseCompletion {
                    end_state,
                    finish_fields: finish_fields(&message.extra, end_state),
                },
            );
        }
        // Recovery is deliberately here, as well as before and after listener
        // lifetime, matching both old clients' three durable-broadcast positions.
        recover_completed_from_disk(journal, &mut pending, &mut report.completed)?;
    }
    listener.stop().await;
    recover_completed_from_disk(journal, &mut pending, &mut report.completed)?;
    for use_id in pending {
        let timed_out = match use_file_status(&journal.join("talents"), &use_id)
            .map_err(CortexClientError::ReadUseLog)?
        {
            UseFileStatus::NotFound => TimedOutUse::LostAtDeadline { use_id },
            UseFileStatus::Completed | UseFileStatus::Running => {
                TimedOutUse::GenuineTimeout { use_id }
            }
        };
        report.timed_out.push(timed_out);
    }
    report
        .timed_out
        .sort_by(|left, right| left.use_id().cmp(right.use_id()));
    Ok(report)
}

fn wait_interval(
    deadline: Option<tokio::time::Instant>,
    poll_interval: Duration,
) -> Option<Duration> {
    match deadline {
        Some(deadline) => {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            (!remaining.is_zero()).then(|| poll_interval.min(remaining))
        }
        // No overall deadline still blocks on this bounded interval, never spins.
        None => Some(poll_interval),
    }
}

fn recover_completed_from_disk(
    journal: &Path,
    pending: &mut HashSet<String>,
    completed: &mut BTreeMap<String, UseCompletion>,
) -> Result<(), CortexClientError> {
    recover_completed_from_disk_with(journal, pending, completed, get_use_end_state)
}

fn recover_completed_from_disk_with(
    journal: &Path,
    pending: &mut HashSet<String>,
    completed: &mut BTreeMap<String, UseCompletion>,
    mut read_end_state: impl FnMut(&Path, &str) -> io::Result<UseEndState>,
) -> Result<(), CortexClientError> {
    for use_id in pending.clone() {
        let end_state = match read_end_state(journal, &use_id) {
            Ok(state) => state,
            // Cortex can rename the active log after resolution but before open.
            // Keep waiting for a terminal event; absence is never completion.
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(CortexClientError::ReadUseLog(error)),
        };
        if end_state.is_terminal() {
            let fields = if end_state == UseEndState::Finish {
                // `get_use_end_state` just resolved and read this very log to learn the
                // use finished. `read_use_events` resolves it a *second* time, and the
                // file can move between the two lookups while cortex finalizes it. That
                // transient NotFound aborted the whole wait -- and the caller's drain
                // then failed every other use in the batch, including ones that had
                // plainly finished. Only the optional finish fields are unavailable
                // here, and they already fall back to the default below.
                let events = match read_use_events(journal, &use_id) {
                    Ok(events) => events,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
                    Err(error) => return Err(CortexClientError::ReadUseLog(error)),
                };
                events
                    .iter()
                    .rev()
                    .find_map(|event| {
                        (event.get("event").and_then(Value::as_str) == Some("finish")).then(|| {
                            event
                                .as_object()
                                .map(|event| finish_fields(event, end_state))
                                .unwrap_or_default()
                        })
                    })
                    .unwrap_or_default()
            } else {
                FinishFields::default()
            };
            completed.insert(
                use_id.clone(),
                UseCompletion {
                    end_state,
                    finish_fields: fields,
                },
            );
            pending.remove(&use_id);
        }
    }
    Ok(())
}

fn finish_fields(event: &Map<String, Value>, end_state: UseEndState) -> FinishFields {
    FinishFields {
        output_changed: (end_state == UseEndState::Finish)
            .then(|| event.get("output_changed").and_then(Value::as_bool))
            .flatten(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn active_use(journal: &Path, use_id: &str, body: &str) {
        let path = journal
            .join("talents/test")
            .join(format!("{use_id}_active.jsonl"));
        fs::create_dir_all(path.parent().expect("parent")).expect("create talent dir");
        fs::write(path, body).expect("write use log");
    }

    #[test]
    fn policies_are_explicit_and_match_the_reference_ladders() {
        assert_eq!(
            CortexRequestPolicy::interactive().claim_windows(),
            [Duration::from_secs(1); 3]
        );
        assert_eq!(
            CortexRequestPolicy::interactive().outcome_deadline(),
            Some(Duration::from_secs(600))
        );
        assert_eq!(
            CortexRequestPolicy::think().claim_windows(),
            [1, 2, 4, 8, 15].map(Duration::from_secs)
        );
        assert_eq!(
            CortexRequestPolicy::think().outcome_deadline(),
            Some(Duration::from_secs(610))
        );
    }

    #[test]
    fn think_envelope_is_flat_and_preserves_the_orchestrator_config() {
        let mut config = Map::new();
        config.insert("day".to_owned(), Value::String("20260101".to_owned()));
        config.insert("facet".to_owned(), Value::String("work".to_owned()));
        config.insert("output".to_owned(), Value::String("md".to_owned()));
        config.insert("refresh".to_owned(), Value::Bool(true));
        config.insert("schedule".to_owned(), Value::String("daily".to_owned()));
        let request =
            CortexRequest::new("Run the daily task.", "daily_summary").with_config(config);
        let value: Value = serde_json::from_str(&request.request_line(42, "42").unwrap()).unwrap();
        assert_eq!(value["tract"], "cortex");
        assert_eq!(value["event"], "request");
        assert_eq!(value["ts"], 42);
        assert_eq!(value["use_id"], "42");
        assert_eq!(value["prompt"], "Run the daily task.");
        assert_eq!(value["name"], "daily_summary");
        assert_eq!(value["day"], "20260101");
        assert_eq!(value["facet"], "work");
        assert_eq!(value["output"], "md");
        assert_eq!(value["refresh"], true);
        assert_eq!(value["schedule"], "daily");
    }

    #[test]
    fn request_config_cannot_replace_reserved_identity_or_talent() {
        let config =
            serde_json::from_value(serde_json::json!({"use_id":"other", "name":"other"})).unwrap();
        let request = CortexRequest::new("prompt", "talent").with_config(config);
        let value: Value = serde_json::from_str(&request.request_line(42, "42").unwrap()).unwrap();
        assert_eq!(value["use_id"], "42");
        assert_eq!(value["name"], "talent");
    }

    #[test]
    fn concurrent_allocator_bumps_same_millisecond_ids() {
        const WORKERS: usize = 32;
        let allocator = Arc::new(UseIdAllocator::new(|| Some(42)));
        let start = Arc::new(std::sync::Barrier::new(WORKERS));
        let mut workers = Vec::new();
        for _ in 0..WORKERS {
            let allocator = Arc::clone(&allocator);
            let start = Arc::clone(&start);
            workers.push(std::thread::spawn(move || {
                start.wait();
                allocator.next().unwrap()
            }));
        }
        let mut ids: Vec<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            (42..42 + i64::try_from(WORKERS).unwrap()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn log_rename_during_completion_read_leaves_use_pending_until_durable_finish() {
        let journal = tempfile::tempdir().unwrap();
        active_use(
            journal.path(),
            "moving",
            "{\"use_id\":\"moving\"}\n{\"event\":\"finish\"}\n",
        );
        let mut pending = HashSet::from(["moving".to_owned()]);
        let mut completed = BTreeMap::new();
        recover_completed_from_disk_with(
            journal.path(),
            &mut pending,
            &mut completed,
            |root, id| {
                let (_, path) = find_use_file(&root.join("talents"), id)?;
                let path = path.unwrap();
                fs::rename(&path, path.with_file_name(format!("{id}.jsonl")))?;
                read_events_at(&path)?;
                unreachable!("the resolved active path was renamed before opening")
            },
        )
        .unwrap();
        assert!(pending.contains("moving"));
        assert!(completed.is_empty());
        recover_completed_from_disk(journal.path(), &mut pending, &mut completed).unwrap();
        assert!(pending.is_empty());
        assert_eq!(completed["moving"].end_state, UseEndState::Finish);
    }

    fn terminal_reason(events: &[Value]) -> Option<&str> {
        events.last()?.get("reason_code")?.as_str()
    }

    const FAILED_USE: &str = "{\"use_id\":\"moving\"}\n{\"event\":\"error\",\"reason_code\":\"incomplete_json_length\"}\n";

    #[test]
    fn a_use_completed_between_the_two_scans_keeps_its_terminal_reason() {
        let journal = tempfile::tempdir().unwrap();
        active_use(journal.path(), "moving", FAILED_USE);
        let talents = journal.path().join("talents");
        let active = talents.join("test/moving_active.jsonl");
        let (status, events) = read_use_log_with(&talents, "moving", |dir, id| {
            find_use_file_with(dir, id, || {
                fs::rename(&active, active.with_file_name("moving.jsonl")).unwrap();
            })
        })
        .unwrap();
        assert_eq!(status, UseFileStatus::Completed);
        assert_eq!(
            terminal_reason(&events.unwrap()),
            Some("incomplete_json_length")
        );
    }

    #[test]
    fn a_use_completed_between_resolving_and_opening_keeps_its_terminal_reason() {
        let journal = tempfile::tempdir().unwrap();
        active_use(journal.path(), "moving", FAILED_USE);
        let talents = journal.path().join("talents");
        let mut first = true;
        let (status, events) = read_use_log_with(&talents, "moving", |dir, id| {
            let found = find_use_file(dir, id)?;
            if std::mem::take(&mut first) {
                let active = found.1.clone().unwrap();
                fs::rename(&active, active.with_file_name("moving.jsonl"))?;
            }
            Ok(found)
        })
        .unwrap();
        assert_eq!(status, UseFileStatus::Completed);
        assert_eq!(
            terminal_reason(&events.unwrap()),
            Some("incomplete_json_length")
        );
    }

    #[test]
    fn completion_read_errors_other_than_not_found_still_fail() {
        let journal = tempfile::tempdir().unwrap();
        for kind in [io::ErrorKind::PermissionDenied, io::ErrorKind::InvalidData] {
            let mut pending = HashSet::from(["unreadable".to_owned()]);
            let mut completed = BTreeMap::new();
            let error = recover_completed_from_disk_with(
                journal.path(),
                &mut pending,
                &mut completed,
                |_, _| Err(io::Error::new(kind, "read refused")),
            )
            .unwrap_err();
            assert!(matches!(error, CortexClientError::ReadUseLog(e) if e.kind() == kind));
            assert!(pending.contains("unreadable"));
            assert!(completed.is_empty());
        }
    }

    #[test]
    fn an_error_that_does_not_end_the_run_leaves_it_as_it_was() {
        let journal = tempfile::tempdir().unwrap();
        let passing = r#"{"event":"error","terminal":false}"#;
        for (use_id, events, expected) in [
            ("going", passing.to_owned(), UseEndState::Running),
            (
                "finished",
                format!("{{\"event\":\"finish\"}}\n{passing}"),
                UseEndState::Finish,
            ),
            (
                "ended",
                r#"{"event":"error","terminal":true}"#.to_owned(),
                UseEndState::Error,
            ),
            (
                "ended-unmarked",
                r#"{"event":"error"}"#.to_owned(),
                UseEndState::Error,
            ),
        ] {
            active_use(
                journal.path(),
                use_id,
                &format!("{{\"use_id\":\"{use_id}\"}}\n{events}\n"),
            );
            assert_eq!(
                get_use_end_state(journal.path(), use_id).unwrap(),
                expected,
                "{use_id}"
            );
        }
    }

    #[test]
    fn malformed_json_does_not_hide_a_later_terminal_event() {
        let journal = tempfile::tempdir().unwrap();
        active_use(
            journal.path(),
            "finished",
            "{\"use_id\":\"finished\"}\n{bad json}\n{\"event\":\"finish\"}\n",
        );
        assert_eq!(
            get_use_end_state(journal.path(), "finished").unwrap(),
            UseEndState::Finish
        );
    }

    #[test]
    fn non_utf8_use_log_surfaces_an_error_instead_of_truncating_or_discarding() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path().join("talents/test/non_utf8_active.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            b"{\"event\":\"finish\",\"use_id\":\"non_utf8\"}\n\xff",
        )
        .unwrap();
        let error = get_use_end_state(journal.path(), "non_utf8").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    // AC: `recover_completed_from_disk` tolerates exactly one error kind from
    // `read_use_events` -- NotFound, the transient where the log moved between the two
    // lookups -- and must keep propagating every other. This pins the classification that
    // tolerance keys on: if `find_use_file` ever reports a missing log as something other
    // than NotFound, the match arm would silently stop firing and the batch-failure
    // regression would return without any test going red.
    #[test]
    fn a_missing_use_log_is_reported_as_not_found_and_a_corrupt_one_is_not() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("talents")).unwrap();

        let missing = read_use_events(journal.path(), "never-existed").unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);

        let path = journal.path().join("talents/test/corrupt_active.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            b"{\"event\":\"finish\",\"use_id\":\"corrupt\"}\n\xff",
        )
        .unwrap();
        let corrupt = read_use_events(journal.path(), "corrupt").unwrap_err();
        assert_ne!(
            corrupt.kind(),
            io::ErrorKind::NotFound,
            "a corrupt log must not be swallowed as a missing one"
        );
    }

    #[test]
    fn no_deadline_still_uses_the_bounded_poll_interval() {
        assert_eq!(
            wait_interval(None, OUTCOME_POLL_INTERVAL),
            Some(Duration::from_millis(500))
        );
        assert_eq!(
            CortexRequestPolicy::think()
                .without_outcome_deadline()
                .outcome_deadline(),
            None
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn batch_wait_reports_terminal_and_timeout_per_use() {
        let journal = tempfile::tempdir().unwrap();
        active_use(
            journal.path(),
            "finish",
            "{\"use_id\":\"finish\"}\n{bad}\n{\"event\":\"finish\"}\n",
        );
        active_use(
            journal.path(),
            "pending",
            "{\"event\":\"request\",\"use_id\":\"pending\"}\n",
        );
        let report = wait_for_uses_with(
            journal.path(),
            &["finish".to_owned(), "pending".to_owned()],
            Some(Duration::ZERO),
            Duration::from_millis(1),
        )
        .await
        .unwrap();
        assert_eq!(
            report
                .completed
                .get("finish")
                .map(|completion| completion.end_state),
            Some(UseEndState::Finish)
        );
        assert_eq!(
            report.timed_out,
            vec![TimedOutUse::GenuineTimeout {
                use_id: "pending".to_owned()
            }]
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn finish_fields_preserve_only_boolean_output_changed() {
        let journal = tempfile::tempdir().unwrap();
        active_use(
            journal.path(),
            "changed",
            r#"{"event":"finish","output_changed":true,"use_id":"changed"}"#,
        );
        active_use(
            journal.path(),
            "truthy",
            r#"{"event":"finish","output_changed":"yes","use_id":"truthy"}"#,
        );
        let report = wait_for_uses_with(
            journal.path(),
            &["changed".to_owned(), "truthy".to_owned()],
            Some(Duration::ZERO),
            Duration::from_millis(1),
        )
        .await
        .unwrap();
        assert_eq!(
            report.completed["changed"].finish_fields.output_changed,
            Some(true)
        );
        assert_eq!(
            report.completed["truthy"].finish_fields.output_changed,
            None
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn deadline_without_a_use_file_is_lost_at_deadline() {
        let journal = tempfile::tempdir().unwrap();
        let lost = wait_for_uses_with(
            journal.path(),
            &["lost".to_owned()],
            Some(Duration::ZERO),
            Duration::from_millis(1),
        )
        .await
        .unwrap();
        assert_eq!(
            lost.timed_out,
            vec![TimedOutUse::LostAtDeadline {
                use_id: "lost".to_owned()
            }]
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn deadline_with_a_running_use_file_is_a_genuine_timeout() {
        let journal = tempfile::tempdir().unwrap();
        active_use(
            journal.path(),
            "running",
            "{\"event\":\"request\",\"use_id\":\"running\"}\n",
        );
        let running = wait_for_uses_with(
            journal.path(),
            &["running".to_owned()],
            Some(Duration::ZERO),
            Duration::from_millis(1),
        )
        .await
        .unwrap();
        assert_eq!(
            running.timed_out,
            vec![TimedOutUse::GenuineTimeout {
                use_id: "running".to_owned()
            }]
        );
    }

    #[test]
    fn use_file_status_distinguishes_completed_running_and_missing() {
        let journal = tempfile::tempdir().unwrap();
        let talents = journal.path().join("talents/test");
        fs::create_dir_all(&talents).unwrap();
        fs::write(talents.join("complete.jsonl"), r#"{"use_id":"complete"}"#).unwrap();
        fs::write(
            talents.join("running_active.jsonl"),
            r#"{"use_id":"running"}"#,
        )
        .unwrap();
        assert_eq!(
            use_file_status(&journal.path().join("talents"), "complete").unwrap(),
            UseFileStatus::Completed
        );
        assert_eq!(
            use_file_status(&journal.path().join("talents"), "running").unwrap(),
            UseFileStatus::Running
        );
        assert_eq!(
            use_file_status(&journal.path().join("talents"), "missing").unwrap(),
            UseFileStatus::NotFound
        );
    }

    #[test]
    fn use_file_status_rejects_completed_filename_match_with_wrong_content() {
        let journal = tempfile::tempdir().unwrap();
        let talents = journal.path().join("talents/test");
        fs::create_dir_all(&talents).unwrap();
        fs::write(
            talents.join("wrong_completed.jsonl"),
            r#"{"use_id":"other"}"#,
        )
        .unwrap();
        assert_eq!(
            use_file_status(&journal.path().join("talents"), "wrong_completed").unwrap(),
            UseFileStatus::NotFound
        );
    }

    #[test]
    fn use_file_status_rejects_active_filename_match_with_wrong_content() {
        let journal = tempfile::tempdir().unwrap();
        let talents = journal.path().join("talents/test");
        fs::create_dir_all(&talents).unwrap();
        fs::write(
            talents.join("wrong_running_active.jsonl"),
            r#"{"use_id":"other"}"#,
        )
        .unwrap();
        assert_eq!(
            use_file_status(&journal.path().join("talents"), "wrong_running").unwrap(),
            UseFileStatus::NotFound
        );
    }

    #[test]
    fn candidate_matches_treats_vanished_file_as_non_match() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path().join("ghost.jsonl");
        fs::write(&path, r#"{"use_id":"ghost"}"#).unwrap();
        fs::remove_file(&path).unwrap();
        assert!(!candidate_matches(&path, "ghost").unwrap());
    }

    #[test]
    fn candidate_matches_rejects_malformed_json() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path().join("bad.jsonl");
        fs::write(&path, "not-json\n").unwrap();
        assert!(!candidate_matches(&path, "bad").unwrap());
    }

    #[test]
    fn candidate_matches_rejects_missing_use_id_field() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path().join("noid.jsonl");
        fs::write(&path, r#"{"event":"request"}"#).unwrap();
        assert!(!candidate_matches(&path, "noid").unwrap());
    }

    #[test]
    fn disk_wait_completes_finished_and_reports_missing_as_lost_at_deadline() {
        let journal = tempfile::tempdir().unwrap();
        let client = CortexRequestClient::new(journal.path(), CortexRequestPolicy::think());
        let talents = journal.path().join("talents/test");
        fs::create_dir_all(&talents).unwrap();
        fs::write(
            talents.join("finished.jsonl"),
            "{\"use_id\":\"finished\"}\n{\"event\":\"finish\"}\n",
        )
        .unwrap();

        let report = client
            .wait_for_uses_from_disk(&["finished".to_owned(), "missing".to_owned()])
            .unwrap();

        assert_eq!(report.completed.len(), 1);
        assert_eq!(report.completed["finished"].end_state, UseEndState::Finish);
        assert_eq!(report.timed_out.len(), 1);
        assert_eq!(
            report.timed_out[0],
            TimedOutUse::LostAtDeadline {
                use_id: "missing".to_owned()
            }
        );
    }
}
