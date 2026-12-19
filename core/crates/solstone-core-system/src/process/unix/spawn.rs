// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
#[cfg(debug_assertions)]
use std::ffi::OsStr;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::lifecycle::{
    AdmissionTicket, HOSTED_GENERATION_ENV, HOSTED_LAUNCH_ID_ENV, HOSTED_LAUNCHER_PID_ENV,
    HOSTED_PARENT_LAUNCH_ID_ENV,
};
use crate::partition::partition_for;

use super::super::events::{OutputStream, ProcessEvent, ProcessEventSink};
use super::super::log::DailyLogWriter;
use super::super::{
    DRAIN_JOIN_TIMEOUT, InspectResult, LaunchedProcessIdentity, ProcessInstance,
    ProcessInstanceSource, ProcessTreeSnapshot, SERVICE_SHUTDOWN_TIMEOUT, SignalKind, SpawnError,
    SpawnOptions, SystemProcessInstanceSource, TerminationError, TerminationEvidence,
    TerminationOutcome, require_managed_process_capability,
};
use super::pdeathsig::apply_parent_death_kill;
use super::terminate::{
    signal_exact_instance, terminate, terminate_exact_instance,
    terminate_exact_instance_until_with_snapshot, terminate_exact_instance_with_snapshot,
};

/// A child process with journal-system operational logs and bounded cleanup.
pub struct ManagedProcess {
    child: Child,
    name: String,
    cmd: Vec<String>,
    reference: String,
    started_at: Instant,
    log_writer: Arc<Mutex<DailyLogWriter>>,
    drains: Vec<JoinHandle<()>>,
    sink: Option<Arc<dyn ProcessEventSink>>,
    exit_emitted: bool,
    termination_mode: TerminationMode,
    exact_identity: Option<LaunchedProcessIdentity>,
    last_snapshot: Option<ProcessTreeSnapshot>,
    admission: Option<AdmissionTicket>,
}

/// Remove the parent-loss launch names from a fresh spawn's inherited
/// environment. Call it before applying the request's own environment, so
/// only a launcher that injects them passes them on. A pid-preserving `exec`
/// is not a fresh spawn and keeps them.
pub fn remove_launch_only_environment(command: &mut Command) {
    for name in [
        HOSTED_GENERATION_ENV,
        HOSTED_LAUNCH_ID_ENV,
        HOSTED_PARENT_LAUNCH_ID_ENV,
        HOSTED_LAUNCHER_PID_ENV,
    ] {
        command.env_remove(name);
    }
}

/// Discharge `ticket` once `child` has been reaped. `try_wait` caches the
/// status, so the check is cheap after the first reap.
pub(crate) fn discharge_if_reaped(child: &mut Child, ticket: &mut Option<AdmissionTicket>) {
    if ticket.is_some()
        && matches!(child.try_wait(), Ok(Some(_)))
        && let Some(ticket) = ticket.take()
    {
        let _ = ticket.discharge_reaped();
    }
}

/// How long a launch waits for the exit status of a child already seen gone.
const EXIT_STATUS_TIMEOUT: Duration = Duration::from_secs(1);

/// Poll a child whose launch could not sample its identity. An exiting process
/// leaves the process table before its parent can reap it, so a child observed
/// `Absent` is given a bounded wait for its exit status. A child that could not
/// be verified may still be running and is polled once. `Ok(None)` means no
/// exit was proven.
pub(super) fn poll_unidentified_child<T>(
    observation: InspectResult,
    mut poll: impl FnMut() -> io::Result<Option<T>>,
) -> io::Result<Option<T>> {
    let deadline = Instant::now() + EXIT_STATUS_TIMEOUT;
    loop {
        let status = poll()?;
        if status.is_some() || observation != InspectResult::Absent || Instant::now() >= deadline {
            return Ok(status);
        }
        thread::sleep(Duration::from_millis(1));
    }
}

#[derive(Debug, Clone, Copy)]
enum TerminationMode {
    Legacy,
    Exact(ProcessInstance),
    ExactExited,
    BoundedShutdownDetached,
}

impl ManagedProcess {
    pub fn spawn(cmd: Vec<String>, options: SpawnOptions) -> Result<Self, SpawnError> {
        Self::spawn_with_mode(cmd, options, false)
    }

    pub fn spawn_exact(cmd: Vec<String>, options: SpawnOptions) -> Result<Self, SpawnError> {
        Self::spawn_with_mode(cmd, options, true)
    }

    #[allow(clippy::result_large_err)]
    pub(crate) fn spawn_exact_keeping(
        cmd: Vec<String>,
        options: SpawnOptions,
    ) -> Result<Self, (Option<Self>, SpawnError)> {
        Self::spawn_keeping_with_capability(cmd, options, true, require_managed_process_capability)
    }

    fn spawn_with_mode(
        cmd: Vec<String>,
        options: SpawnOptions,
        exact: bool,
    ) -> Result<Self, SpawnError> {
        Self::spawn_with_capability(cmd, options, exact, require_managed_process_capability)
    }

    /// Test seam for proving the capability gate runs before command validation
    /// or child creation.
    pub(crate) fn spawn_with_capability<Capability>(
        cmd: Vec<String>,
        options: SpawnOptions,
        exact: bool,
        capability: Capability,
    ) -> Result<Self, SpawnError>
    where
        Capability: FnOnce() -> Result<(), &'static str>,
    {
        Self::spawn_keeping_with_capability(cmd, options, exact, capability).map_err(|(_, err)| err)
    }

    #[allow(clippy::result_large_err)]
    pub(crate) fn spawn_keeping_with_capability<Capability>(
        cmd: Vec<String>,
        options: SpawnOptions,
        exact: bool,
        capability: Capability,
    ) -> Result<Self, (Option<Self>, SpawnError)>
    where
        Capability: FnOnce() -> Result<(), &'static str>,
    {
        capability().map_err(|needed| (None, SpawnError::CapabilityUnavailable { needed }))?;
        if cmd.is_empty() {
            return Err((None, SpawnError::EmptyCommand));
        }
        let name = partition_for(&cmd).as_str().to_owned();
        let writer = DailyLogWriter::new(
            &options.journal_root,
            &options.reference,
            &name,
            options.day,
        )
        .map_err(|err| (None, SpawnError::Log(err)))?;
        let log_path = writer.path();
        let writer = Arc::new(Mutex::new(writer));

        let mut command = Command::new(&cmd[0]);
        remove_launch_only_environment(&mut command);
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        solstone_core_local_endpoint::prepare_child(&mut command, &options.environment);
        command
            .args(&cmd[1..])
            .envs(&options.environment)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        apply_parent_death_kill(&mut command);
        let mut child = command
            .spawn()
            .map_err(|err| (None, SpawnError::Spawn(err)))?;
        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        emit(
            &options.sink,
            ProcessEvent::Spawned {
                reference: options.reference.clone(),
                name: name.clone(),
                pid,
                cmd: cmd.clone(),
                log_path,
            },
        );

        let mut drains = Vec::new();
        if let Some(stdout) = stdout {
            drains.push(spawn_drain(
                stdout,
                OutputStream::Stdout,
                Arc::clone(&writer),
                options.sink.clone(),
                options.reference.clone(),
                name.clone(),
                pid,
            ));
        }
        if let Some(stderr) = stderr {
            drains.push(spawn_drain(
                stderr,
                OutputStream::Stderr,
                Arc::clone(&writer),
                options.sink.clone(),
                options.reference.clone(),
                name.clone(),
                pid,
            ));
        }

        let mut process = Self {
            child,
            name,
            cmd,
            reference: options.reference,
            started_at: Instant::now(),
            log_writer: writer,
            drains,
            sink: options.sink,
            exit_emitted: false,
            termination_mode: TerminationMode::Legacy,
            exact_identity: None,
            last_snapshot: None,
            admission: None,
        };
        if exact {
            delay_exact_identity_observation_for_test(&options.environment);
            let source = SystemProcessInstanceSource;
            let observation = forced_exact_identity_observation_for_test(&options.environment)
                .unwrap_or_else(|| source.inspect(pid));
            match observation {
                InspectResult::Present { instance, uid, .. } => {
                    process.termination_mode = TerminationMode::Exact(instance);
                    process.exact_identity = Some(LaunchedProcessIdentity { instance, uid });
                }
                _ => match poll_unidentified_child(observation, || process.child.try_wait()) {
                    Ok(Some(_)) => {
                        process.termination_mode = TerminationMode::ExactExited;
                    }
                    Ok(None) => {
                        let _ = process.child.kill();
                        let waited =
                            if force_exact_spawn_wait_failure_for_test(&options.environment) {
                                Err(io::Error::other("test hook forced wait failure"))
                            } else {
                                process.child.wait().map(|_| ())
                            };
                        // `None` promises the child was reaped; without a
                        // confirmed status the caller keeps the process.
                        let kept = waited.is_err().then_some(process);
                        return Err((kept, SpawnError::ExactInstanceUnavailable { pid }));
                    }
                    Err(err) => {
                        return Err((Some(process), SpawnError::Spawn(err)));
                    }
                },
            }
        }
        Ok(process)
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Return the exact PID/birth/UID captured atomically after `spawn_exact`.
    pub fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
        self.exact_identity
    }

    /// Return the child's process group on platforms that support process groups.
    pub fn pgid(&self) -> io::Result<i32> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            let pid = i32::try_from(self.child.id())
                .map_err(|_| io::Error::other("invalid child pid"))?;
            nix::unistd::getpgid(Some(nix::unistd::Pid::from_raw(pid)))
                .map(nix::unistd::Pid::as_raw)
                .map_err(io::Error::other)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "process groups unavailable on this platform",
            ))
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn cmd(&self) -> &[String] {
        &self.cmd
    }

    /// Bind this child to its admission entry. The entry is discharged once
    /// this owner observes the child reaped.
    pub(crate) fn set_admission_ticket(&mut self, ticket: AdmissionTicket) {
        self.admission = Some(ticket);
    }

    fn discharge_if_reaped(&mut self) {
        discharge_if_reaped(&mut self.child, &mut self.admission);
    }

    pub fn poll(&mut self) -> io::Result<Option<i32>> {
        let status = self
            .child
            .try_wait()
            .map(|status| status.map(|value| super::super::signal_aware_exit_code(&value)));
        self.discharge_if_reaped();
        status
    }

    pub fn wait(&mut self) -> io::Result<i32> {
        let status = self
            .child
            .wait()
            .map(|status| super::super::signal_aware_exit_code(&status));
        self.discharge_if_reaped();
        status
    }

    pub fn terminate(&mut self, timeout: Duration) -> Result<TerminationOutcome, TerminationError> {
        let outcome = self.terminate_inner(timeout);
        self.discharge_if_reaped();
        outcome
    }

    fn terminate_inner(
        &mut self,
        timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError> {
        match self.termination_mode {
            TerminationMode::Legacy => terminate(&mut self.child, timeout),
            TerminationMode::Exact(expected) => {
                let source = SystemProcessInstanceSource;
                terminate_exact_instance(&mut self.child, expected, timeout, &source)
            }
            TerminationMode::ExactExited => self.exact_exited_outcome(),
            TerminationMode::BoundedShutdownDetached => {
                Err(TerminationError::ExactInstanceUnavailable)
            }
        }
    }

    pub fn terminate_exact(
        &mut self,
        timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError> {
        self.terminate_exact_evidence(timeout).result
    }

    pub(crate) fn terminate_exact_evidence(&mut self, timeout: Duration) -> TerminationEvidence {
        let evidence = self.terminate_exact_evidence_inner(timeout);
        self.discharge_if_reaped();
        evidence
    }

    fn terminate_exact_evidence_inner(&mut self, timeout: Duration) -> TerminationEvidence {
        match self.termination_mode {
            TerminationMode::Exact(expected) => {
                let source = SystemProcessInstanceSource;
                let evidence = terminate_exact_instance_with_snapshot(
                    &mut self.child,
                    expected,
                    timeout,
                    &source,
                );
                self.last_snapshot = evidence.snapshot.clone();
                evidence
            }
            TerminationMode::ExactExited => TerminationEvidence {
                result: self.exact_exited_outcome(),
                snapshot: None,
            },
            TerminationMode::Legacy | TerminationMode::BoundedShutdownDetached => {
                TerminationEvidence {
                    result: Err(TerminationError::ExactInstanceUnavailable),
                    snapshot: None,
                }
            }
        }
    }

    /// Terminate this exact process without waiting beyond one shared phase deadline.
    pub fn terminate_exact_until(
        &mut self,
        deadline: Instant,
    ) -> Result<TerminationOutcome, TerminationError> {
        self.terminate_exact_until_evidence(deadline).result
    }

    pub(crate) fn terminate_exact_until_evidence(
        &mut self,
        deadline: Instant,
    ) -> TerminationEvidence {
        let evidence = self.terminate_exact_until_evidence_inner(deadline);
        self.discharge_if_reaped();
        evidence
    }

    fn terminate_exact_until_evidence_inner(&mut self, deadline: Instant) -> TerminationEvidence {
        match self.termination_mode {
            TerminationMode::Exact(expected) => {
                let source = SystemProcessInstanceSource;
                let evidence = terminate_exact_instance_until_with_snapshot(
                    &mut self.child,
                    expected,
                    deadline,
                    &source,
                );
                self.last_snapshot = evidence.snapshot.clone();
                evidence
            }
            TerminationMode::ExactExited => TerminationEvidence {
                result: self.exact_exited_outcome(),
                snapshot: None,
            },
            TerminationMode::Legacy | TerminationMode::BoundedShutdownDetached => {
                TerminationEvidence {
                    result: Err(TerminationError::ExactInstanceUnavailable),
                    snapshot: None,
                }
            }
        }
    }

    pub(crate) fn last_termination_snapshot(&self) -> Option<&ProcessTreeSnapshot> {
        self.last_snapshot.as_ref()
    }

    /// Prevent drop from opening a new service-length termination window after
    /// a bounded shutdown has returned a forced result.
    pub fn detach_after_bounded_shutdown(&mut self) {
        self.termination_mode = TerminationMode::BoundedShutdownDetached;
        self.drains.clear();
        // A detached child may still be running: its entry stays outstanding.
        self.admission = None;
    }

    pub fn signal_exact(&mut self, signal: SignalKind) -> Result<(), TerminationError> {
        match self.termination_mode {
            TerminationMode::Exact(expected) => {
                let source = SystemProcessInstanceSource;
                signal_exact_instance(expected, signal, &source)
            }
            TerminationMode::Legacy
            | TerminationMode::ExactExited
            | TerminationMode::BoundedShutdownDetached => {
                Err(TerminationError::ExactInstanceUnavailable)
            }
        }
    }

    pub fn log_path(&self) -> PathBuf {
        self.log_writer
            .lock()
            .expect("log writer lock poisoned")
            .path()
    }

    fn exact_exited_outcome(&mut self) -> Result<TerminationOutcome, TerminationError> {
        let Some(status) = self.child.try_wait()? else {
            return Err(TerminationError::ExactInstanceUnavailable);
        };
        Ok(TerminationOutcome::Graceful {
            exit_code: Some(super::super::signal_aware_exit_code(&status)),
        })
    }

    /// Join drains and emit the exit event after a child exits.
    ///
    /// This is a no-op while the child is alive; call it again after `wait` or
    /// `poll` observes the exit so joining an open pipe cannot block forever.
    pub fn cleanup(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            return;
        }
        self.discharge_if_reaped();
        for drain in self.drains.drain(..) {
            join_drain_bounded(drain);
        }
        if self.exit_emitted {
            return;
        }
        let exit_code = self
            .child
            .try_wait()
            .ok()
            .flatten()
            .map(|status| super::super::signal_aware_exit_code(&status));
        let log_path = self.log_path();
        emit(
            &self.sink,
            ProcessEvent::Exited {
                reference: self.reference.clone(),
                name: self.name.clone(),
                pid: self.child.id(),
                exit_code,
                duration: self.started_at.elapsed(),
                cmd: self.cmd.clone(),
                log_path,
            },
        );
        self.exit_emitted = true;
    }

    /// Join output drains only while the caller's shared deadline remains.
    /// Timed-out drain handles detach with their process, matching the existing
    /// bounded cleanup behavior without extending the caller's deadline.
    pub fn cleanup_until(&mut self, deadline: Instant) -> bool {
        if self.child.try_wait().ok().flatten().is_none() {
            return false;
        }
        self.discharge_if_reaped();
        let mut completed = true;
        for drain in self.drains.drain(..) {
            completed &= join_drain_until(drain, deadline);
        }
        if self.exit_emitted {
            return completed;
        }
        let exit_code = self
            .child
            .try_wait()
            .ok()
            .flatten()
            .map(|status| super::super::signal_aware_exit_code(&status));
        let log_path = self.log_path();
        emit(
            &self.sink,
            ProcessEvent::Exited {
                reference: self.reference.clone(),
                name: self.name.clone(),
                pid: self.child.id(),
                exit_code,
                duration: self.started_at.elapsed(),
                cmd: self.cmd.clone(),
                log_path,
            },
        );
        self.exit_emitted = true;
        completed
    }
}

/// Delay exact identity observation only for a debug-test process that opts in
/// through its explicitly supplied child environment. This deterministically
/// covers the short-lived-child race without adding a production control path.
fn delay_exact_identity_observation_for_test(_environment: &BTreeMap<OsString, OsString>) {
    #[cfg(debug_assertions)]
    {
        const DELAY_ENV: &str = "SOLSTONE_TEST_EXACT_SPAWN_INSPECT_DELAY_MS";
        let Some(delay) = _environment
            .get(OsStr::new(DELAY_ENV))
            .and_then(|value| value.to_str())
            .and_then(|value| value.parse::<u64>().ok())
        else {
            return;
        };
        thread::sleep(Duration::from_millis(delay));
    }
}

/// Force the reap after an unverifiable exact spawn to report failure, only
/// for an explicitly opted-in debug test process.
fn force_exact_spawn_wait_failure_for_test(environment: &BTreeMap<OsString, OsString>) -> bool {
    #[cfg(debug_assertions)]
    {
        environment
            .get(OsStr::new("SOLSTONE_TEST_EXACT_SPAWN_FORCE_WAIT_FAILURE"))
            .is_some_and(|value| value == "1")
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = environment;
        false
    }
}

/// Force what an exact spawn observes of its child, only for an explicitly
/// opted-in debug test process: `1` for unverifiable, `absent` for gone.
fn forced_exact_identity_observation_for_test(
    environment: &BTreeMap<OsString, OsString>,
) -> Option<InspectResult> {
    #[cfg(debug_assertions)]
    {
        match environment
            .get(OsStr::new("SOLSTONE_TEST_EXACT_SPAWN_FORCE_UNVERIFIABLE"))?
            .to_str()?
        {
            "1" => Some(InspectResult::Unverifiable),
            "absent" => Some(InspectResult::Absent),
            _ => None,
        }
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = environment;
        None
    }
}

impl Drop for ManagedProcess {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = match self.termination_mode {
                TerminationMode::Legacy => self.terminate(SERVICE_SHUTDOWN_TIMEOUT),
                TerminationMode::Exact(_) | TerminationMode::ExactExited => {
                    self.terminate_exact(SERVICE_SHUTDOWN_TIMEOUT)
                }
                TerminationMode::BoundedShutdownDetached => {
                    Ok(TerminationOutcome::Graceful { exit_code: None })
                }
            };
        }
        self.cleanup();
        self.discharge_if_reaped();
    }
}

fn join_drain_bounded(handle: JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = handle.join();
        let _ = tx.send(());
    });
    if rx.recv_timeout(DRAIN_JOIN_TIMEOUT).is_err() {
        eprintln!("managed process: drain join exceeded DRAIN_JOIN_TIMEOUT; detaching");
    }
}

fn join_drain_until(handle: JoinHandle<()>, deadline: Instant) -> bool {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return false;
    }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = handle.join();
        let _ = tx.send(());
    });
    rx.recv_timeout(remaining).is_ok()
}

fn spawn_drain<R>(
    reader: R,
    stream: OutputStream,
    writer: Arc<Mutex<DailyLogWriter>>,
    sink: Option<Arc<dyn ProcessEventSink>>,
    reference: String,
    name: String,
    pid: u32,
) -> JoinHandle<()>
where
    R: Read + Send + 'static,
{
    thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let clean = line.trim_end_matches('\n').to_owned();
                    let formatted = format_log_line(&name, stream, &clean);
                    if let Ok(mut writer) = writer.lock() {
                        writer.write(&formatted);
                    }
                    emit(
                        &sink,
                        ProcessEvent::Line {
                            reference: reference.clone(),
                            name: name.clone(),
                            pid,
                            stream,
                            line: clean,
                        },
                    );
                }
            }
        }
    })
}

pub(crate) fn format_log_line(name: &str, stream: OutputStream, line: &str) -> String {
    let stream = match stream {
        OutputStream::Stdout => "stdout",
        OutputStream::Stderr => "stderr",
    };
    format!(
        "{} [{name}:{stream}] {line}\n",
        // why: milliseconds and the UTC offset let a line be matched against a
        // paired device's own log, which no local second-resolution stamp can.
        jiff::ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%S%.3f%:z")
    )
}

fn emit(sink: &Option<Arc<dyn ProcessEventSink>>, event: ProcessEvent) {
    if let Some(sink) = sink {
        sink.emit(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_refusal_precedes_spawn_validation() {
        let result = ManagedProcess::spawn_with_capability(
            Vec::new(),
            SpawnOptions {
                journal_root: PathBuf::from("unused"),
                reference: "unused".to_owned(),
                day: None,
                sink: None,
                environment: BTreeMap::new(),
            },
            false,
            || Err("process-groups"),
        );

        assert!(matches!(
            result,
            Err(SpawnError::CapabilityUnavailable {
                needed: "process-groups"
            })
        ));
    }
}
