// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Public managed-process facade over atomic Windows Job enrollment.

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Output};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::partition::partition_for;

use super::super::events::{OutputStream, ProcessEvent, ProcessEventSink};
use super::super::log::{DailyLogWriter, drain_output};
use super::super::{
    BoxedTerminateFn, CommandLaunchRequest, DRAIN_JOIN_TIMEOUT, DescendantObservationFailure,
    DescendantTerminationOutcome, Disposition, HostedLaunchProvenance, LaunchError,
    LaunchedProcessIdentity, ManagedLaunchRequest, ProcessInstance, ProcessInstanceSource,
    SERVICE_SHUTDOWN_TIMEOUT, SignalKind, SpawnError, SpawnOptions, TerminationError,
    TerminationOutcome,
};
use super::job::JobResourceLimits;
use super::job_process::{
    JOB_HARD_STOP_TIMEOUT, NativeLaunchError, WindowsJobLaunchOptions, WindowsJobProcess,
    launch_windows_job_process_with_options,
};

/// A process whose root entered an unnamed kill-on-close Job atomically at
/// `CreateProcessW`, together with the ordinary managed-process log contract.
pub struct ManagedProcess {
    owner: Option<WindowsJobProcess>,
    reservation: Option<super::bounded_cleanup::Reservation>,
    resources: super::bounded::BoundedHelperResources,
    name: String,
    cmd: Vec<String>,
    reference: String,
    started_at: Instant,
    log_writer: Arc<Mutex<DailyLogWriter>>,
    drains: Vec<JoinHandle<()>>,
    sink: Option<Arc<dyn ProcessEventSink>>,
    exit_emitted: bool,
    instance: ProcessInstance,
    exact_identity: Option<LaunchedProcessIdentity>,
    bounded_shutdown_detached: bool,
    stop_event: Option<std::os::windows::io::OwnedHandle>,
}

impl ManagedProcess {
    pub fn spawn(cmd: Vec<String>, options: SpawnOptions) -> Result<Self, SpawnError> {
        Self::spawn_with_mode(cmd, options, false)
    }

    /// The Windows primitive captures a birth-bound instance while the root is
    /// atomically enrolled in its Job. Windows does not have the Unix UID that
    /// the legacy `LaunchedProcessIdentity` also carries, so `exact_identity()`
    /// remains absent until a caller with a platform identity binds one.
    pub fn spawn_exact(cmd: Vec<String>, options: SpawnOptions) -> Result<Self, SpawnError> {
        Self::spawn_with_mode(cmd, options, true)
    }

    /// Start a retained provider from an already-admitted package boundary.
    ///
    /// The caller supplies only canonical, package-owned paths and a complete
    /// environment. This method deliberately remains crate-private: public
    /// consumers use the validating independent-provider authority rather
    /// than composing a Job launch from arbitrary paths or inherited state.
    pub(crate) fn spawn_package_owned(
        cmd: Vec<String>,
        options: SpawnOptions,
        current_directory: &std::path::Path,
        resource_limits: Option<(u32, usize)>,
        resources: super::bounded::BoundedHelperResources,
    ) -> Result<Self, SpawnError> {
        if cmd.is_empty() {
            return Err(SpawnError::EmptyCommand);
        }
        let (name, writer, log_path) = prepare_managed_log(&cmd, &options)?;
        let reservation = super::bounded_cleanup::Reservation::track_until(
            Instant::now() + JOB_HARD_STOP_TIMEOUT,
        )
        .map_err(|error| SpawnError::Spawn(io::Error::other(error)))?;
        let owner = match launch_windows_job_process_with_options(
            &cmd,
            &options.environment,
            WindowsJobLaunchOptions {
                current_directory: Some(current_directory),
                resource_limits: resource_limits.map(
                    |(cpu_rate_per_10_000, committed_memory_bytes)| JobResourceLimits {
                        cpu_rate_per_10_000,
                        committed_memory_bytes,
                    },
                ),
                exact_environment: true,
                retain_parent_stdin: false,
                null_stdio: [false; 3],
            },
        ) {
            Ok(owner) => owner,
            Err(failure) => {
                return Err(SpawnError::Spawn(io::Error::other(
                    reservation.launch_failure(failure, resources),
                )));
            }
        };
        Self::from_owned_job(
            cmd,
            options,
            owner,
            name,
            writer,
            log_path,
            reservation,
            resources,
        )
    }

    fn spawn_with_mode(
        cmd: Vec<String>,
        options: SpawnOptions,
        _exact: bool,
    ) -> Result<Self, SpawnError> {
        if cmd.is_empty() {
            return Err(SpawnError::EmptyCommand);
        }
        let (name, writer, log_path) = prepare_managed_log(&cmd, &options)?;
        let reservation = super::bounded_cleanup::Reservation::track_until(
            Instant::now() + JOB_HARD_STOP_TIMEOUT,
        )
        .map_err(|error| SpawnError::Spawn(io::Error::other(error)))?;
        let owner = match launch_managed_job(&cmd, &options) {
            Ok(owner) => owner,
            Err(failure) => {
                return Err(SpawnError::Spawn(io::Error::other(
                    reservation.launch_failure(failure, Default::default()),
                )));
            }
        };
        Self::from_owned_job(
            cmd,
            options,
            owner,
            name,
            writer,
            log_path,
            reservation,
            Default::default(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn from_owned_job(
        cmd: Vec<String>,
        options: SpawnOptions,
        owner: WindowsJobProcess,
        name: String,
        writer: Arc<Mutex<DailyLogWriter>>,
        log_path: PathBuf,
        reservation: super::bounded_cleanup::Reservation,
        resources: super::bounded::BoundedHelperResources,
    ) -> Result<Self, SpawnError> {
        Self::from_owned_job_with_drain_spawner(
            cmd,
            options,
            owner,
            name,
            writer,
            log_path,
            reservation,
            resources,
            spawn_drain,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn from_owned_job_with_drain_spawner<S>(
        cmd: Vec<String>,
        options: SpawnOptions,
        owner: WindowsJobProcess,
        name: String,
        writer: Arc<Mutex<DailyLogWriter>>,
        log_path: PathBuf,
        reservation: super::bounded_cleanup::Reservation,
        mut resources: super::bounded::BoundedHelperResources,
        mut spawner: S,
    ) -> Result<Self, SpawnError>
    where
        S: FnMut(
            std::fs::File,
            OutputStream,
            Arc<Mutex<DailyLogWriter>>,
            Option<Arc<dyn ProcessEventSink>>,
            String,
            String,
            u32,
        ) -> io::Result<JoinHandle<()>>,
    {
        let instance = owner.identity();
        resources.retain(writer.clone());
        // Install the complete owner before callbacks or fallible worker setup.
        // Unwind uses the same Drop transfer as ordinary incomplete cleanup.
        let mut process = Self {
            owner: Some(owner),
            reservation: Some(reservation),
            resources,
            name,
            cmd,
            reference: options.reference,
            started_at: Instant::now(),
            log_writer: writer,
            drains: Vec::with_capacity(2),
            sink: options.sink,
            exit_emitted: false,
            instance,
            exact_identity: None,
            bounded_shutdown_detached: false,
            stop_event: None,
        };
        // Only a launch whose sink asked for it retained this end.
        if let (Some(sink), Some(input)) =
            (process.sink.clone(), process.owner_mut().take_input_file())
        {
            sink.input(Box::new(input));
        }
        let (stdout, stderr) = process.owner_mut().take_output_files();
        for (reader, stream) in [
            (stdout, OutputStream::Stdout),
            (stderr, OutputStream::Stderr),
        ] {
            match spawner(
                reader,
                stream,
                process.log_writer.clone(),
                process.sink.clone(),
                process.reference.clone(),
                process.name.clone(),
                instance.pid,
            ) {
                Ok(worker) => process.drains.push(worker),
                Err(error) => {
                    let failure = process
                        .retain_cleanup(error.to_string(), Instant::now() + DRAIN_JOIN_TIMEOUT);
                    return Err(SpawnError::Spawn(io::Error::other(failure)));
                }
            }
        }
        emit(
            &process.sink,
            ProcessEvent::Spawned {
                reference: process.reference.clone(),
                name: process.name.clone(),
                pid: instance.pid,
                cmd: process.cmd.clone(),
                log_path,
            },
        );
        Ok(process)
    }

    fn owner(&self) -> &WindowsJobProcess {
        self.owner.as_ref().expect("managed owner retained")
    }
    fn owner_mut(&mut self) -> &mut WindowsJobProcess {
        self.owner.as_mut().expect("managed owner retained")
    }

    fn retain_cleanup(
        &mut self,
        detail: String,
        deadline: Instant,
    ) -> super::bounded_cleanup::BoundedHelperFailure {
        let mut owner = self.owner.take().expect("managed owner transferred once");
        if !self.bounded_shutdown_detached
            && owner.is_quiescent().ok() != Some(true)
            && Instant::now() < deadline
        {
            let _ = owner.hard_stop_until(deadline);
        }
        let mut io = super::bounded_cleanup::HelperIo::unstarted();
        io.workers = std::mem::take(&mut self.drains);
        io.drain_until(deadline);
        let cause = super::bounded::BoundedHelperError::LaunchFinalizationFailed {
            detail,
            process_id: Some(self.instance.pid),
        };
        self.reservation
            .take()
            .expect("managed reservation transferred once")
            .failure(cause, owner, io, std::mem::take(&mut self.resources))
    }

    /// Fault control for descendant-only capability lifetime receipts. This
    /// deliberately removes this successfully admitted launch's parent grant
    /// copies while preserving its original Job, stop, log and drain owners.
    /// Production builds have no resource-release escape.
    #[cfg(feature = "test-hooks")]
    pub fn release_parent_read_file_grants_for_test(&mut self) -> io::Result<()> {
        if self.stop_event.is_none()
            || self.resources.len() != 2
            || self.owner_mut().poll()?.is_some()
        {
            return Err(io::Error::other(
                "expected a live admitted managed test launch",
            ));
        }
        // launch_managed_hosted installs the grant Vec; from_owned_job adds
        // the log writer. This hook is not a generic resource-bag operation.
        let mut retained = super::bounded::BoundedHelperResources::new();
        retained.retain(self.log_writer.clone());
        self.resources = retained;
        Ok(())
    }

    pub fn pid(&self) -> u32 {
        self.instance.pid
    }

    pub fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
        self.exact_identity
    }

    pub(super) fn bind_exact_identity(
        &mut self,
        identity: LaunchedProcessIdentity,
    ) -> io::Result<()> {
        if identity.instance != self.instance {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "provided exact identity does not match the Job-enrolled root",
            ));
        }
        self.exact_identity = Some(identity);
        Ok(())
    }

    pub fn pgid(&self) -> io::Result<i32> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Windows owner scopes use Job Objects, not process groups",
        ))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn cmd(&self) -> &[String] {
        &self.cmd
    }

    pub fn poll(&mut self) -> io::Result<Option<i32>> {
        self.owner_mut().poll()
    }

    pub fn wait(&mut self) -> io::Result<i32> {
        self.owner_mut().wait()
    }

    pub fn terminate(&mut self, timeout: Duration) -> Result<TerminationOutcome, TerminationError> {
        self.terminate_until(Instant::now() + timeout)
    }

    pub fn terminate_exact(
        &mut self,
        timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError> {
        self.terminate_until(Instant::now() + timeout)
    }

    pub fn terminate_exact_until(
        &mut self,
        deadline: Instant,
    ) -> Result<TerminationOutcome, TerminationError> {
        self.terminate_until(deadline)
    }

    fn terminate_until(
        &mut self,
        deadline: Instant,
    ) -> Result<TerminationOutcome, TerminationError> {
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Windows Job termination deadline already elapsed",
            )
            .into());
        }
        if self.owner().is_quiescent()? {
            return Ok(TerminationOutcome::Graceful {
                exit_code: self.owner_mut().poll()?,
            });
        }
        if let Some(stop) = self.stop_event.as_ref() {
            super::launch_control::signal_stop(stop)?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            let stop_deadline = Instant::now()
                + SERVICE_SHUTDOWN_TIMEOUT.min(remaining.saturating_sub(JOB_HARD_STOP_TIMEOUT));
            while Instant::now() < stop_deadline {
                if self.owner().is_quiescent()? {
                    return Ok(TerminationOutcome::Graceful {
                        exit_code: self.owner_mut().poll()?,
                    });
                }
                thread::sleep(Duration::from_millis(50));
            }
        }
        let exit_code = self.owner_mut().hard_stop_until(deadline)?;
        Ok(TerminationOutcome::EscalatedAndReaped {
            exit_code: Some(exit_code),
        })
    }

    /// Prevent Drop from opening another bounded termination window after the
    /// caller has exhausted its own deadline.
    pub fn detach_after_bounded_shutdown(&mut self) {
        self.bounded_shutdown_detached = true;
        // Drop transfers any unfinished drains and native owner to retained cleanup.
    }

    pub fn signal_exact(&mut self, _signal: SignalKind) -> Result<(), TerminationError> {
        Err(TerminationError::ExactInstanceUnavailable)
    }

    pub fn log_path(&self) -> PathBuf {
        self.log_writer
            .lock()
            .expect("log writer lock poisoned")
            .path()
    }

    pub fn cleanup(&mut self) {
        let _ = self.cleanup_until(Instant::now() + DRAIN_JOIN_TIMEOUT);
    }

    pub fn cleanup_until(&mut self, deadline: Instant) -> bool {
        if self.owner().is_quiescent().ok() != Some(true) {
            return false;
        }
        super::bounded_cleanup::drain_workers_until(&mut self.drains, deadline);
        if !self.drains.is_empty() {
            return false;
        }
        self.emit_exit();
        // Explicitly release generation and log-resource copies on completion,
        // even when the managed facade remains alive for inspection.
        self.resources = Default::default();
        true
    }

    fn emit_exit(&mut self) {
        if self.exit_emitted {
            return;
        }
        let exit_code = self.owner_mut().poll().ok().flatten();
        emit(
            &self.sink,
            ProcessEvent::Exited {
                reference: self.reference.clone(),
                name: self.name.clone(),
                pid: self.pid(),
                exit_code,
                duration: self.started_at.elapsed(),
                cmd: self.cmd.clone(),
                log_path: self.log_path(),
            },
        );
        self.exit_emitted = true;
    }
}

fn launch_managed_job(
    cmd: &[String],
    options: &SpawnOptions,
) -> Result<WindowsJobProcess, NativeLaunchError> {
    launch_windows_job_process_with_options(
        cmd,
        &options.environment,
        WindowsJobLaunchOptions {
            retain_parent_stdin: options.sink.as_ref().is_some_and(|sink| sink.takes_input()),
            ..WindowsJobLaunchOptions::default()
        },
    )
}

fn prepare_managed_log(
    cmd: &[String],
    options: &SpawnOptions,
) -> Result<(String, Arc<Mutex<DailyLogWriter>>, PathBuf), SpawnError> {
    let name = partition_for(cmd).as_str().to_owned();
    let writer = DailyLogWriter::new(
        &options.journal_root,
        &options.reference,
        &name,
        options.day.clone(),
    )
    .map_err(SpawnError::Log)?;
    let log_path = writer.path();
    Ok((name, Arc::new(Mutex::new(writer)), log_path))
}

impl Drop for ManagedProcess {
    fn drop(&mut self) {
        if self.owner.is_none() {
            return;
        }
        let deadline = if self.bounded_shutdown_detached {
            Instant::now()
        } else {
            Instant::now() + DRAIN_JOIN_TIMEOUT
        };
        // The process-lifetime registry retains the original Job, drain handles,
        // and resources on incomplete cleanup, even when this error is dropped.
        let _ = self.retain_cleanup(
            "managed owner dropped before cleanup completed".into(),
            deadline,
        );
    }
}

fn spawn_drain<R>(
    reader: R,
    stream: OutputStream,
    writer: Arc<Mutex<DailyLogWriter>>,
    sink: Option<Arc<dyn ProcessEventSink>>,
    reference: String,
    name: String,
    pid: u32,
) -> io::Result<JoinHandle<()>>
where
    R: Read + Send + 'static,
{
    thread::Builder::new()
        .name("managed-output".into())
        .spawn(move || drain_output(reader, stream, writer, sink, reference, name, pid))
}

fn emit(sink: &Option<Arc<dyn ProcessEventSink>>, event: ProcessEvent) {
    if let Some(sink) = sink {
        sink.emit(event);
    }
}

enum AuthorityProcess {
    Managed(ManagedProcess),
    Command(super::command::CommandProcess),
    #[cfg(any(test, feature = "test-hooks"))]
    Scripted {
        pid: u32,
        poll_fn: Box<dyn FnMut() -> io::Result<Option<i32>> + Send>,
        terminate_fn: Box<dyn FnMut(Duration) -> Result<(), LaunchError> + Send>,
    },
}

/// Retained authority over one atomic Job, independent of extracted stdio files.
pub struct LaunchAuthority {
    process: AuthorityProcess,
    disposition: Disposition,
}

impl std::fmt::Debug for LaunchAuthority {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LaunchAuthority")
            .field("pid", &self.pid())
            .field("disposition", &self.disposition)
            .finish()
    }
}

impl LaunchAuthority {
    /// The birth-bound root retained by this launch's original Job owner.
    pub fn process_instance(&self) -> Option<ProcessInstance> {
        Some(match &self.process {
            AuthorityProcess::Managed(process) => process.instance,
            AuthorityProcess::Command(process) => process.process_instance(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => return None,
        })
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn scripted(
        pid: u32,
        poll_fn: impl FnMut() -> io::Result<Option<i32>> + Send + 'static,
        terminate_fn: impl FnMut(Duration) -> Result<(), LaunchError> + Send + 'static,
    ) -> Self {
        Self {
            process: AuthorityProcess::Scripted {
                pid,
                poll_fn: Box::new(poll_fn),
                terminate_fn: Box::new(terminate_fn),
            },
            disposition: Disposition::IndependentLongLived,
        }
    }

    pub fn pid(&self) -> u32 {
        match &self.process {
            AuthorityProcess::Managed(process) => process.pid(),
            AuthorityProcess::Command(process) => process.pid(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { pid, .. } => *pid,
        }
    }

    pub fn disposition(&self) -> &Disposition {
        &self.disposition
    }

    pub fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
        match &self.process {
            AuthorityProcess::Managed(process) => process.exact_identity(),
            AuthorityProcess::Command(process) => process.exact_identity(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => None,
        }
    }

    pub fn bind_exact_identity(
        &mut self,
        identity: LaunchedProcessIdentity,
    ) -> Result<(), LaunchError> {
        let result = match &mut self.process {
            AuthorityProcess::Managed(process) => process.bind_exact_identity(identity),
            AuthorityProcess::Command(process) => process.bind_exact_identity(identity),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => Ok(()),
        };
        result.map_err(|source| LaunchError::ConfirmationFailed {
            pid: self.pid(),
            source,
        })
    }

    pub fn poll(&mut self) -> io::Result<Option<i32>> {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process.poll(),
            AuthorityProcess::Command(process) => process.poll(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { poll_fn, .. } => poll_fn(),
        }
    }

    pub fn wait(&mut self) -> io::Result<i32> {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process.wait(),
            AuthorityProcess::Command(process) => process.wait(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { poll_fn, .. } => loop {
                if let Some(code) = poll_fn()? {
                    return Ok(code);
                }
                thread::sleep(Duration::from_millis(10));
            },
        }
    }

    pub fn terminate(&mut self, timeout: Duration) -> Result<(), LaunchError> {
        self.terminate_exact_until(Instant::now() + timeout)
    }

    pub fn terminate_exact(&mut self, timeout: Duration) -> Result<(), LaunchError> {
        self.terminate(timeout)
    }

    pub(crate) fn terminate_exact_until(&mut self, deadline: Instant) -> Result<(), LaunchError> {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process
                .terminate_exact_until(deadline)
                .map(|_| ())
                .map_err(|error| LaunchError::Terminate(io::Error::other(error))),
            AuthorityProcess::Command(process) => process
                .terminate_until(deadline)
                .map_err(LaunchError::Terminate),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { terminate_fn, .. } => {
                let timeout = deadline.saturating_duration_since(Instant::now());
                terminate_fn(timeout)
            }
        }
    }

    /// A command's synchronous, noninheritable parent pipe endpoint. Extracting
    /// it transfers only stream ownership; this authority retains the Job.
    pub fn take_stdin(&mut self) -> Option<std::fs::File> {
        self.take_stream(0)
    }
    pub fn take_stdout(&mut self) -> Option<std::fs::File> {
        self.take_stream(1)
    }
    pub fn take_stderr(&mut self) -> Option<std::fs::File> {
        self.take_stream(2)
    }

    fn take_stream(&mut self, index: usize) -> Option<std::fs::File> {
        match &mut self.process {
            AuthorityProcess::Command(process) => process.take_stream(index),
            AuthorityProcess::Managed(_) => None,
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => None,
        }
    }

    pub fn wait_with_output(self) -> Result<Output, LaunchError> {
        match self.process {
            AuthorityProcess::Command(process) => process.output(),
            AuthorityProcess::Managed(_) => Err(LaunchError::OutputUnavailable),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => Err(LaunchError::OutputUnavailable),
        }
    }

    pub fn cleanup(&mut self) {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process.cleanup(),
            AuthorityProcess::Command(process) => process.cleanup(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => {}
        }
    }

    pub fn relinquish_explicitly_unowned(self) -> Result<(), LaunchError> {
        if !matches!(self.disposition, Disposition::ExplicitlyUnowned { .. }) {
            return Err(LaunchError::NotExplicitlyUnowned);
        }
        Err(LaunchError::Admission(
            "Windows launch cannot relinquish its required Job authority".into(),
        ))
    }

    pub fn into_managed(self) -> Result<ManagedProcess, LaunchError> {
        match self.process {
            AuthorityProcess::Managed(process) => Ok(process),
            AuthorityProcess::Command(_) => Err(LaunchError::CapabilityUnavailable {
                needed: "managed operational logging",
            }),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => Err(LaunchError::CapabilityUnavailable {
                needed: "managed operational logging",
            }),
        }
    }

    pub(crate) fn cleanup_until(&mut self, deadline: Instant) -> bool {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process.cleanup_until(deadline),
            AuthorityProcess::Command(process) => process.cleanup_until(deadline),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { poll_fn, .. } => poll_fn().ok().flatten().is_some(),
        }
    }

    pub(crate) fn detach_after_bounded_shutdown(&mut self) {
        match &mut self.process {
            AuthorityProcess::Managed(process) => process.detach_after_bounded_shutdown(),
            AuthorityProcess::Command(process) => process.detach_after_bounded_shutdown(),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => {}
        }
    }

    pub(crate) fn is_quiescent(&self) -> io::Result<bool> {
        match &self.process {
            AuthorityProcess::Managed(process) => process.owner().is_quiescent(),
            AuthorityProcess::Command(process) => process
                .owner_until(None)
                .and_then(|owner| owner.is_quiescent()),
            #[cfg(any(test, feature = "test-hooks"))]
            AuthorityProcess::Scripted { .. } => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "scripted launch authority has no Job quiescence evidence",
            )),
        }
    }
}

fn reject_empty_or_unowned(disposition: &Disposition) -> Result<(), LaunchError> {
    match disposition {
        Disposition::ExplicitlyUnowned { reason } if reason.is_empty() => {
            Err(LaunchError::EmptyUnownedReason)
        }
        Disposition::ExplicitlyUnowned { .. } => Err(LaunchError::Admission(
            "an explicitly unowned request cannot use the Windows managed Job facade".into(),
        )),
        _ => Ok(()),
    }
}

fn raw_launch_unavailable() -> LaunchError {
    LaunchError::CapabilityUnavailable {
        needed: "Windows atomic managed launch request",
    }
}

pub fn launch<F>(
    _disposition: Disposition,
    _spawn: F,
    _terminate_fn: BoxedTerminateFn,
) -> Result<LaunchAuthority, LaunchError>
where
    F: FnOnce() -> io::Result<Child>,
{
    Err(raw_launch_unavailable())
}

pub fn launch_managed<F>(disposition: Disposition, spawn: F) -> Result<LaunchAuthority, LaunchError>
where
    F: FnOnce() -> Result<ManagedProcess, SpawnError>,
{
    reject_empty_or_unowned(&disposition)?;
    let process = spawn().map_err(LaunchError::SpawnManaged)?;
    Ok(LaunchAuthority {
        process: AuthorityProcess::Managed(process),
        disposition,
    })
}

pub fn launch_with<F, Cap, Conf>(
    _disposition: Disposition,
    _spawn: F,
    _terminate_fn: BoxedTerminateFn,
    _capability: Cap,
    _confirm: Conf,
) -> Result<LaunchAuthority, LaunchError>
where
    F: FnOnce() -> io::Result<Child>,
    Cap: FnOnce(&Disposition) -> Result<(), LaunchError>,
    Conf: FnOnce(u32) -> io::Result<()>,
{
    Err(raw_launch_unavailable())
}

pub fn launch_managed_with<F, Cap>(
    disposition: Disposition,
    spawn: F,
    capability: Cap,
) -> Result<LaunchAuthority, LaunchError>
where
    F: FnOnce() -> Result<ManagedProcess, SpawnError>,
    Cap: FnOnce(&Disposition) -> Result<(), LaunchError>,
{
    reject_empty_or_unowned(&disposition)?;
    capability(&disposition)?;
    let process = spawn().map_err(LaunchError::SpawnManaged)?;
    Ok(LaunchAuthority {
        process: AuthorityProcess::Managed(process),
        disposition,
    })
}

pub fn launch_command(
    disposition: Disposition,
    request: CommandLaunchRequest,
    _terminate_fn: BoxedTerminateFn,
) -> Result<LaunchAuthority, LaunchError> {
    reject_empty_or_unowned(&disposition)?;
    let process = super::command::CommandProcess::launch(&disposition, request, None)?;
    Ok(LaunchAuthority {
        process: AuthorityProcess::Command(process),
        disposition,
    })
}

pub fn launch_command_hosted(
    disposition: Disposition,
    request: CommandLaunchRequest,
    provenance: HostedLaunchProvenance,
    _terminate_fn: BoxedTerminateFn,
) -> Result<LaunchAuthority, LaunchError> {
    reject_empty_or_unowned(&disposition)?;
    let process = super::command::CommandProcess::launch(&disposition, request, Some(provenance))?;
    Ok(LaunchAuthority {
        process: AuthorityProcess::Command(process),
        disposition,
    })
}

pub fn launch_managed_request(
    disposition: Disposition,
    request: ManagedLaunchRequest,
) -> Result<LaunchAuthority, LaunchError> {
    if !request.read_file_grants.is_empty() {
        // Standalone Sense/Think owns its acquired generation too. Its native
        // children borrow through the same launch transaction as hosted work;
        // metadata in the environment never substitutes for a retained grant.
        let parent = super::identity::current_windows_process_instance()
            .map_err(|error| LaunchError::Admission(error.to_string().into()))?;
        let mut nonce = [0_u8; 24];
        getrandom::fill(&mut nonce)
            .map_err(|error| LaunchError::Admission(error.to_string().into()))?;
        let provenance = HostedLaunchProvenance {
            journal: request.options.journal_root.clone(),
            generation: parent.birth.windows_filetime().ok_or_else(|| {
                LaunchError::Admission("Windows process birth is unavailable".into())
            })?,
            launch_id: nonce.iter().map(|byte| format!("{byte:02x}")).collect(),
            service: None,
            parent_launch_id: None,
            acknowledgement_timeout: Duration::from_secs(3),
        };
        return launch_managed_hosted(disposition, request, provenance);
    }
    launch_managed(disposition, move || {
        ManagedProcess::spawn_exact(request.command, request.options)
    })
}

/// Preserve the shared generation-child entry point for raw launches.
///
/// Raw `std::process::Child` launches cannot be atomically enrolled in the
/// Windows Job and therefore remain fail-closed through [`launch`].
pub fn launch_generation_child<F>(
    disposition: Disposition,
    _journal: &std::path::Path,
    _launch_id: String,
    spawn: F,
    terminate_fn: BoxedTerminateFn,
) -> Result<LaunchAuthority, LaunchError>
where
    F: FnOnce() -> io::Result<Child>,
{
    launch(disposition, spawn, terminate_fn)
}

pub fn launch_managed_hosted(
    disposition: Disposition,
    request: ManagedLaunchRequest,
    provenance: HostedLaunchProvenance,
) -> Result<LaunchAuthority, LaunchError> {
    reject_empty_or_unowned(&disposition)?;
    let mut options = request.options;
    let control =
        super::launch_control::LaunchControl::prepare(&provenance, &mut options.environment)
            .map_err(|error| LaunchError::Admission(error.to_string().into()))?;
    let (name, writer, log_path) =
        prepare_managed_log(&request.command, &options).map_err(LaunchError::SpawnManaged)?;
    let mut resources = super::bounded::BoundedHelperResources::new();
    resources.retain(Arc::new(request.read_file_grants.clone()));
    let reservation =
        super::bounded_cleanup::Reservation::track_until(Instant::now() + JOB_HARD_STOP_TIMEOUT)
            .map_err(|error| LaunchError::Spawn(io::Error::other(error)))?;
    let owner = match launch_managed_job(&request.command, &options) {
        Ok(owner) => owner,
        Err(failure) => {
            return Err(LaunchError::Spawn(io::Error::other(
                reservation.launch_failure(failure, resources),
            )));
        }
    };
    let stop = match control.admit(&owner, &request.read_file_grants, None) {
        Ok(stop) => stop,
        Err(error) => {
            return Err(LaunchError::Spawn(io::Error::other(
                reservation.independent_failure(owner, error.to_string(), resources),
            )));
        }
    };
    let mut managed = ManagedProcess::from_owned_job(
        request.command,
        options,
        owner,
        name,
        writer,
        log_path,
        reservation,
        resources,
    )
    .map_err(LaunchError::SpawnManaged)?;
    managed.stop_event = Some(stop);
    Ok(LaunchAuthority {
        process: AuthorityProcess::Managed(managed),
        disposition,
    })
}

pub fn terminate_descendants_exact<F>(
    _root: ProcessInstance,
    _owner_uid: u32,
    _timeout: Duration,
    _source: &dyn ProcessInstanceSource,
    stop_service: F,
) -> Result<DescendantTerminationOutcome, DescendantObservationFailure>
where
    F: FnOnce(),
{
    stop_service();
    Err(DescendantObservationFailure::CensusIncomplete)
}

pub fn terminate(
    _child: &mut Child,
    _timeout: Duration,
) -> Result<TerminationOutcome, TerminationError> {
    Err(TerminationError::DescendantCoverageUnavailable)
}

pub fn terminate_exact_instance(
    _child: &mut Child,
    _expected: ProcessInstance,
    _timeout: Duration,
    _source: &dyn ProcessInstanceSource,
) -> Result<TerminationOutcome, TerminationError> {
    Err(TerminationError::DescendantCoverageUnavailable)
}

pub fn signal_exact_instance(
    _expected: ProcessInstance,
    _signal: SignalKind,
    _source: &dyn ProcessInstanceSource,
) -> Result<(), TerminationError> {
    Err(TerminationError::DescendantCoverageUnavailable)
}

pub fn apply_parent_death_kill(_command: &mut Command) {}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    use super::*;
    use crate::operational_log_parse::parse_health_log_row;
    use crate::process::{
        InstanceVerdict, ProcessInstanceSource, SystemProcessInstanceSource,
        observe_windows_launch_cleanup,
    };

    #[derive(Default)]
    struct Collector(Mutex<Vec<ProcessEvent>>);

    impl ProcessEventSink for Collector {
        fn emit(&self, event: ProcessEvent) {
            self.0.lock().expect("collector lock").push(event);
        }
    }

    fn fixture_binary() -> PathBuf {
        let current = std::env::current_exe().expect("test executable path");
        current
            .parent()
            .and_then(|directory| directory.parent())
            .map(|directory| directory.join("solstone-system-test-child.exe"))
            .filter(|candidate| candidate.is_file())
            .expect("solstone-system-test-child.exe must be prebuilt beside test artifacts")
    }

    fn has_anchored_millis_and_offset(raw: &str) -> bool {
        let bytes = raw.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            bytes
                .get(range)
                .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
        };
        bytes.len() >= 30
            && digits(0..4)
            && bytes[4] == b'-'
            && digits(5..7)
            && bytes[7] == b'-'
            && digits(8..10)
            && bytes[10] == b'T'
            && digits(11..13)
            && bytes[13] == b':'
            && digits(14..16)
            && bytes[16] == b':'
            && digits(17..19)
            && bytes[19] == b'.'
            && digits(20..23)
            && matches!(bytes[23], b'+' | b'-')
            && digits(24..26)
            && bytes[26] == b':'
            && digits(27..29)
            && bytes[29] == b' '
    }

    #[test]
    fn managed_process_drains_both_streams_to_log_and_sink() {
        let root = tempfile::tempdir().expect("tempdir");
        let collector = Arc::new(Collector::default());
        let mut process = ManagedProcess::spawn(
            vec![
                fixture_binary().to_string_lossy().into_owned(),
                "lines".to_owned(),
            ],
            SpawnOptions {
                journal_root: root.path().to_path_buf(),
                reference: "win-managed-drain".to_owned(),
                day: Some("20260807".to_owned()),
                sink: Some(collector.clone()),
                environment: Default::default(),
            },
        )
        .expect("spawn Windows lines fixture");

        let name = process.name().to_owned();
        let log_path = process.log_path();
        assert_eq!(process.wait().expect("fixture exits"), 0);
        let cleanup_deadline = Instant::now() + DRAIN_JOIN_TIMEOUT;
        while !process.cleanup_until(cleanup_deadline) {
            assert!(
                Instant::now() < cleanup_deadline,
                "Windows Job did not become quiescent for cleanup within DRAIN_JOIN_TIMEOUT"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(process);

        let events = collector.0.lock().expect("collector");
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ProcessEvent::Spawned { .. }))
                .count(),
            1,
            "expected exactly one Spawned event: {events:?}"
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ProcessEvent::Line {
                        stream: OutputStream::Stdout,
                        line,
                        ..
                    } if line == "stdout-line"
                ))
                .count(),
            1,
            "expected stdout line event: {events:?}"
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ProcessEvent::Line {
                        stream: OutputStream::Stderr,
                        line,
                        ..
                    } if line == "stderr-line"
                ))
                .count(),
            1,
            "expected stderr line event: {events:?}"
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    ProcessEvent::Exited {
                        exit_code: Some(0),
                        ..
                    }
                ))
                .count(),
            1,
            "expected exactly one Exited(0) event: {events:?}"
        );
        assert!(
            matches!(events.last(), Some(ProcessEvent::Exited { .. })),
            "Exited must be emitted after drains finish: {events:?}"
        );

        let content = fs::read_to_string(&log_path).expect("read operational log");
        let mut lines = content.lines();
        let header = lines.next().expect("oplog header line");
        assert!(
            header.starts_with("{\"_solstone_oplog_v\":"),
            "expected oplog header first, got {header:?}"
        );
        let parsed: Vec<_> = lines
            .map(|line| {
                let row = parse_health_log_row(line).expect("parser reads Windows log row");
                assert!(
                    has_anchored_millis_and_offset(&row.raw),
                    "missing anchored millis+offset stamp: {}",
                    row.raw
                );
                row
            })
            .collect();
        assert_eq!(
            parsed.len(),
            2,
            "expected stdout and stderr rows: {parsed:?}"
        );
        assert!(
            parsed.iter().any(|row| row.service == name
                && row.stream == "stdout"
                && row.message == "stdout-line"),
            "stdout log row missing: {parsed:?}"
        );
        assert!(
            parsed.iter().any(|row| row.service == name
                && row.stream == "stderr"
                && row.message == "stderr-line"),
            "stderr log row missing: {parsed:?}"
        );
    }

    #[test]
    fn drain_spawn_failure_runs_retained_cleanup_without_emitting_spawned() {
        for (label, fail_on_stream) in [
            ("stdout-drain-spawn-failure", OutputStream::Stdout),
            ("stderr-drain-spawn-failure", OutputStream::Stderr),
        ] {
            assert!(
                matches!(
                    observe_windows_launch_cleanup(),
                    super::super::bounded_cleanup::HelperAdmissionStatus::Ready
                ),
                "{label}: precondition expects no pending Windows launch cleanup"
            );

            let root = tempfile::tempdir().expect("tempdir");
            let collector = Arc::new(Collector::default());
            let cmd = vec![
                fixture_binary().to_string_lossy().into_owned(),
                "sleep".to_owned(),
            ];
            let options = SpawnOptions {
                journal_root: root.path().to_path_buf(),
                reference: label.to_owned(),
                day: Some("20260807".to_owned()),
                sink: Some(collector.clone()),
                environment: Default::default(),
            };
            let (name, writer, log_path) =
                prepare_managed_log(&cmd, &options).expect("prepare managed log");
            let writer_weak = Arc::downgrade(&writer);

            let sentinel = Arc::new(());
            let sentinel_weak = Arc::downgrade(&sentinel);
            let mut resources = super::super::bounded::BoundedHelperResources::new();
            resources.retain(sentinel);

            let reservation = super::super::bounded_cleanup::Reservation::track_until(
                Instant::now() + JOB_HARD_STOP_TIMEOUT,
            )
            .expect("track reservation");
            let owner = launch_managed_job(&cmd, &options).expect("launch Windows sleep fixture");
            let instance = owner.identity();
            assert!(
                matches!(
                    SystemProcessInstanceSource.observe(&instance),
                    InstanceVerdict::SameLive { .. }
                ),
                "{label}: precondition expects live sleep child"
            );

            let injected_detail = format!("injected {label}");
            let mut spawned_streams = Vec::new();
            let result = ManagedProcess::from_owned_job_with_drain_spawner(
                cmd,
                options,
                owner,
                name,
                writer,
                log_path,
                reservation,
                resources,
                |reader, stream, writer, sink, reference, name, pid| {
                    if stream == fail_on_stream {
                        Err(io::Error::other(injected_detail.clone()))
                    } else {
                        spawned_streams.push(stream);
                        spawn_drain(reader, stream, writer, sink, reference, name, pid)
                    }
                },
            );

            let error = match result {
                Ok(mut unexpected) => {
                    let _ = unexpected.terminate(DRAIN_JOIN_TIMEOUT);
                    unexpected.cleanup();
                    panic!("{label}: drain spawn failure must fail launch");
                }
                Err(error) => error,
            };

            match error {
                SpawnError::Spawn(io_err) => {
                    let failure = io_err
                        .get_ref()
                        .and_then(|inner| {
                            inner.downcast_ref::<super::super::bounded_cleanup::BoundedHelperFailure>()
                        })
                        .expect("wrapped BoundedHelperFailure");
                    assert!(
                        failure.cleanup().is_none(),
                        "{label}: retained cleanup must settle synchronously: {failure:?}"
                    );
                    assert!(
                        matches!(
                            failure.cause(),
                            super::super::bounded::BoundedHelperError::LaunchFinalizationFailed {
                                detail,
                                process_id,
                            } if detail == &injected_detail && *process_id == Some(instance.pid)
                        ),
                        "{label}: unexpected failure cause: {:?}",
                        failure.cause()
                    );
                }
                other => panic!("{label}: expected SpawnError::Spawn, got {other:?}"),
            }

            let expected_spawned = match fail_on_stream {
                OutputStream::Stdout => Vec::new(),
                OutputStream::Stderr => vec![OutputStream::Stdout],
            };
            assert_eq!(spawned_streams, expected_spawned);
            assert!(
                collector.0.lock().expect("collector").is_empty(),
                "{label}: failed launch must emit neither Spawned nor Exited"
            );
            assert_eq!(
                SystemProcessInstanceSource.observe(&instance),
                InstanceVerdict::NotSameOrExited,
                "{label}: child Job must be hard-stopped before failure returns"
            );
            assert!(
                matches!(
                    observe_windows_launch_cleanup(),
                    super::super::bounded_cleanup::HelperAdmissionStatus::Ready
                ),
                "{label}: nonblocking cleanup admission must be Ready immediately on return"
            );
            assert!(
                sentinel_weak.upgrade().is_none(),
                "{label}: caller-retained resource must be released once cleanup settles"
            );
            assert!(
                writer_weak.upgrade().is_none(),
                "{label}: log writer (including any started stdout drain clone) must be released"
            );
        }
    }
}
