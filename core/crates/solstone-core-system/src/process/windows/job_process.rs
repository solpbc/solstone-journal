// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Atomic Job-contained Windows process launch and lifecycle ownership.

use std::io;
use std::time::{Duration, Instant};

use crate::process::{ProcessBirth, ProcessInstance};

use super::handle::{JobHandle, MemberProcessHandle, PrimaryThreadHandle, RootProcessHandle};
#[cfg(windows)]
use super::identity::{WindowsFileTime, filetime_value};
#[cfg(any(test, all(windows, feature = "test-hooks")))]
use super::job::JobMembership;
use super::job::WindowsJobApi;
#[cfg(windows)]
use super::job::{JobResourceLimits, SystemWindowsJobApi, create_kill_on_close_job_with_limits};
#[cfg(windows)]
use super::pipes::SystemWindowsPipeApi;
use super::pipes::{PipedStdio, WindowsPipeApi};
#[cfg(windows)]
use super::startup_info::{SystemWindowsStartupInfoApi, WindowsStartupInfo};

/// The separate Job-reap window used after `TerminateJobObject`.
pub(super) const JOB_HARD_STOP_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(windows)]
const JOB_HARD_STOP_EXIT_CODE: u32 = windows_sys::Win32::Foundation::ERROR_PROCESS_ABORTED;
#[cfg(not(windows))]
const JOB_HARD_STOP_EXIT_CODE: u32 = 1067;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ProcessWait {
    Timeout,
    Signaled,
}

fn map_windows_wait_result(result: u32, failed_error: io::Error) -> io::Result<ProcessWait> {
    const WAIT_OBJECT_0_VALUE: u32 = 0;
    const WAIT_TIMEOUT_VALUE: u32 = 258;
    const WAIT_FAILED_VALUE: u32 = u32::MAX;

    match result {
        WAIT_TIMEOUT_VALUE => Ok(ProcessWait::Timeout),
        WAIT_OBJECT_0_VALUE => Ok(ProcessWait::Signaled),
        WAIT_FAILED_VALUE => Err(failed_error),
        unexpected => Err(io::Error::other(format!(
            "WaitForSingleObject returned unexpected value 0x{unexpected:08x}"
        ))),
    }
}

pub(super) trait WindowsProcessControlApi {
    fn wait_for_process(
        &self,
        process: &RootProcessHandle,
        timeout: Duration,
    ) -> io::Result<ProcessWait>;
    fn exit_code(&self, process: &RootProcessHandle) -> io::Result<u32>;
    /// Retain a wait-only handle to a Job member; `None` when it already exited.
    fn open_member(&self, pid: u32) -> io::Result<Option<MemberProcessHandle>>;
    fn wait_for_member(
        &self,
        member: &MemberProcessHandle,
        timeout: Duration,
    ) -> io::Result<ProcessWait>;
}

#[cfg(windows)]
pub(super) struct SystemWindowsProcessControlApi;

#[cfg(windows)]
impl WindowsProcessControlApi for SystemWindowsProcessControlApi {
    fn wait_for_process(
        &self,
        process: &RootProcessHandle,
        timeout: Duration,
    ) -> io::Result<ProcessWait> {
        use windows_sys::Win32::System::Threading::WaitForSingleObject;

        let milliseconds = timeout.as_millis().min(u128::from(u32::MAX)) as u32;
        // SAFETY: `process` owns a live process handle for this synchronous wait.
        #[allow(unsafe_code)]
        let result = unsafe { WaitForSingleObject(process.raw(), milliseconds) };
        map_windows_wait_result(result, io::Error::last_os_error())
    }

    fn exit_code(&self, process: &RootProcessHandle) -> io::Result<u32> {
        use windows_sys::Win32::System::Threading::GetExitCodeProcess;

        let mut exit_code = 0;
        // SAFETY: `process` owns a live process handle and `exit_code` is writable.
        #[allow(unsafe_code)]
        let read = unsafe { GetExitCodeProcess(process.raw(), &raw mut exit_code) };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(exit_code)
    }

    fn open_member(&self, pid: u32) -> io::Result<Option<MemberProcessHandle>> {
        use windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER;
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};

        // SAFETY: OpenProcess takes plain integer arguments; the returned
        // handle becomes owned here and is closed on drop.
        #[allow(unsafe_code)]
        let raw = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if raw.is_null() {
            let error = io::Error::last_os_error();
            // The member finished between enumeration and this open.
            if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
                return Ok(None);
            }
            return Err(error);
        }
        Ok(Some(MemberProcessHandle::new(raw)))
    }

    fn wait_for_member(
        &self,
        member: &MemberProcessHandle,
        timeout: Duration,
    ) -> io::Result<ProcessWait> {
        use windows_sys::Win32::System::Threading::WaitForSingleObject;

        let milliseconds = timeout.as_millis().min(u128::from(u32::MAX)) as u32;
        // SAFETY: `member` owns a live SYNCHRONIZE handle for this wait.
        #[allow(unsafe_code)]
        let result = unsafe { WaitForSingleObject(member.raw(), milliseconds) };
        map_windows_wait_result(result, io::Error::last_os_error())
    }
}

fn map_wait_to_exit(
    wait: ProcessWait,
    exit_code: impl FnOnce() -> io::Result<u32>,
) -> io::Result<Option<i32>> {
    match wait {
        ProcessWait::Timeout => Ok(None),
        ProcessWait::Signaled => {
            exit_code().map(|code| Some(i32::from_ne_bytes(code.to_ne_bytes())))
        }
    }
}

// Test-only faults fire at an actual post-CreateProcess boundary. They leave
// the original handle untouched so the normal failure carrier must retain it.
#[cfg(all(windows, feature = "test-hooks"))]
thread_local! {
    static FINALIZATION_FAULT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

#[cfg(all(windows, feature = "test-hooks"))]
pub(super) fn with_finalization_fault<T>(stage: &'static str, run: impl FnOnce() -> T) -> T {
    struct Restore(Option<&'static str>);
    impl Drop for Restore {
        fn drop(&mut self) {
            FINALIZATION_FAULT.with(|slot| slot.set(self.0));
        }
    }
    let _restore = Restore(FINALIZATION_FAULT.with(|slot| slot.replace(Some(stage))));
    run()
}

#[cfg(windows)]
pub(super) fn finalization_boundary(_stage: &'static str) -> io::Result<()> {
    #[cfg(feature = "test-hooks")]
    if FINALIZATION_FAULT.with(|slot| {
        if slot.get() == Some(_stage) {
            slot.set(None);
            true
        } else {
            false
        }
    }) {
        return Err(io::Error::other(format!(
            "injected native finalization failure: {_stage}"
        )));
    }
    Ok(())
}

fn run_create_window<T>(
    pipes: &mut PipedStdio,
    pipe_api: &impl WindowsPipeApi,
    create: impl FnOnce(&PipedStdio) -> io::Result<T>,
) -> io::Result<(T, io::Result<()>)> {
    pipes.make_child_ends_inheritable(pipe_api)?;
    let created = create(pipes);
    let cleanup = pipes.close_child_ends(pipe_api);
    match created {
        // Retain the successful CreateProcess tuple even if endpoint cleanup fails.
        Ok(created) => Ok((created, cleanup)),
        Err(error) => {
            let _ = cleanup;
            Err(error)
        }
    }
}

#[cfg(any(test, all(windows, feature = "test-hooks")))]
fn duplicate_job_for_consuming_transition(
    owner: &WindowsJobProcess,
    duplicate: impl FnOnce(super::handle::RawWindowsHandle) -> io::Result<JobHandle>,
) -> io::Result<JobHandle> {
    duplicate(owner.job()?.raw())
}

/// All process-owned objects retained after a successful atomic launch.
pub(super) struct WindowsJobProcess {
    // Option permits the test-only duplicate-handle negative control to close
    // the original without manufacturing a second production ownership path.
    job: Option<JobHandle>,
    root: RootProcessHandle,
    #[cfg_attr(not(windows), allow(dead_code))]
    identity: ProcessInstance,
    #[cfg_attr(not(windows), allow(dead_code))]
    pipes: Option<PipedStdio>,
    #[cfg_attr(not(windows), allow(dead_code))]
    parent_stdin_open: bool,
    hard_stop_issued: bool,
}

impl WindowsJobProcess {
    #[cfg(windows)]
    pub(super) fn identity(&self) -> ProcessInstance {
        self.identity
    }

    #[cfg(windows)]
    pub(super) fn root_handle(&self) -> std::os::windows::io::BorrowedHandle<'_> {
        // SAFETY: the CreateProcessW root handle stays owned by self throughout
        // this borrow. It is never reopened by PID or handed to a descendant.
        #[allow(unsafe_code)]
        unsafe {
            std::os::windows::io::BorrowedHandle::borrow_raw(self.root.raw())
        }
    }

    fn job(&self) -> io::Result<&JobHandle> {
        self.job
            .as_ref()
            .ok_or_else(|| io::Error::other("Job handle is unavailable"))
    }

    #[cfg(any(test, all(windows, feature = "test-hooks")))]
    pub(super) fn observe_member_with(
        &self,
        jobs: &impl WindowsJobApi,
    ) -> io::Result<JobMembership> {
        jobs.observe_member(self.root.raw(), self.job()?)
    }

    fn poll_with(&self, process: &impl WindowsProcessControlApi) -> io::Result<Option<i32>> {
        map_wait_to_exit(
            process.wait_for_process(&self.root, Duration::ZERO)?,
            || process.exit_code(&self.root),
        )
    }

    fn wait_with(&self, process: &impl WindowsProcessControlApi) -> io::Result<i32> {
        match map_wait_to_exit(
            process.wait_for_process(&self.root, Duration::from_millis(u64::from(u32::MAX)))?,
            || process.exit_code(&self.root),
        )? {
            Some(exit_code) => Ok(exit_code),
            None => Err(io::Error::other("infinite process wait timed out")),
        }
    }

    fn hard_stop_with(
        &mut self,
        jobs: &impl WindowsJobApi,
        process: &impl WindowsProcessControlApi,
        deadline: Instant,
    ) -> io::Result<i32> {
        // Job accounting drops a member before its process object is
        // signalled, so a count of zero alone is not descendant quiescence.
        // Retain every live member before termination and require each
        // object to signal below; a retry after an issued termination can no
        // longer enumerate them and falls back to the count.
        // Enumeration or open failures degrade to the count-only proof; they
        // must never keep the termination itself from being issued.
        let members = if self.hard_stop_issued {
            Vec::new()
        } else {
            let mut retained = Vec::new();
            for pid in jobs.member_process_ids(self.job()?).unwrap_or_default() {
                if pid == self.identity.pid {
                    continue;
                }
                if let Ok(Some(member)) = process.open_member(pid) {
                    retained.push(member);
                }
            }
            retained
        };
        if !self.hard_stop_issued {
            jobs.terminate(self.job()?, JOB_HARD_STOP_EXIT_CODE)
                .map_err(|error| {
                    io::Error::new(error.kind(), format!("TerminateJobObject failed: {error}"))
                })?;
            self.hard_stop_issued = true;
        }

        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "root process did not signal before the hard-stop deadline",
                )
            })?;
        match process
            .wait_for_process(&self.root, remaining)
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("waiting for the hard-stopped root failed: {error}"),
                )
            })? {
            ProcessWait::Signaled => {}
            ProcessWait::Timeout => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "root process did not signal before the hard-stop deadline",
                ));
            }
        }

        loop {
            if jobs
                .accounting(self.job()?)
                .map_err(|error| {
                    io::Error::new(
                        error.kind(),
                        format!("querying hard-stopped Job accounting failed: {error}"),
                    )
                })?
                .active_processes
                == 0
            {
                for member in &members {
                    let remaining =
                        deadline
                            .checked_duration_since(Instant::now())
                            .ok_or_else(|| {
                                io::Error::new(
                                    io::ErrorKind::TimedOut,
                                    "Job member did not signal after hard stop",
                                )
                            })?;
                    match process
                        .wait_for_member(member, remaining)
                        .map_err(|error| {
                            io::Error::new(
                                error.kind(),
                                format!("waiting for a hard-stopped Job member failed: {error}"),
                            )
                        })? {
                        ProcessWait::Signaled => {}
                        ProcessWait::Timeout => {
                            return Err(io::Error::new(
                                io::ErrorKind::TimedOut,
                                "Job member did not signal after hard stop",
                            ));
                        }
                    }
                }
                return process
                    .exit_code(&self.root)
                    .map_err(|error| {
                        io::Error::new(
                            error.kind(),
                            format!("reading hard-stopped root exit code failed: {error}"),
                        )
                    })
                    .map(|code| i32::from_ne_bytes(code.to_ne_bytes()));
            }
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Job did not reach zero active processes after hard stop",
                ));
            };
            std::thread::sleep(remaining.min(Duration::from_millis(20)));
        }
    }

    #[cfg(all(windows, feature = "test-hooks"))]
    pub(super) fn observe_member(&self) -> io::Result<JobMembership> {
        self.observe_member_with(&SystemWindowsJobApi)
    }

    #[cfg(windows)]
    pub(super) fn poll(&self) -> io::Result<Option<i32>> {
        self.poll_with(&SystemWindowsProcessControlApi)
    }

    #[cfg(windows)]
    pub(super) fn wait(&self) -> io::Result<i32> {
        self.wait_with(&SystemWindowsProcessControlApi)
    }

    #[cfg(all(windows, feature = "test-hooks"))]
    pub(super) fn hard_stop(&mut self) -> io::Result<i32> {
        self.hard_stop_with(
            &SystemWindowsJobApi,
            &SystemWindowsProcessControlApi,
            Instant::now() + JOB_HARD_STOP_TIMEOUT,
        )
    }

    /// Terminate the complete Job and require both root reap and Job quiescence
    /// before the caller's already-established deadline.
    #[cfg(windows)]
    pub(super) fn hard_stop_until(&mut self, deadline: Instant) -> io::Result<i32> {
        self.hard_stop_with(
            &SystemWindowsJobApi,
            &SystemWindowsProcessControlApi,
            deadline,
        )
    }

    /// Transfer the two parent-owned output pipe ends to the managed facade.
    /// The pipe handles leave this owner exactly once, after child endpoints
    /// have been closed and atomic Job enrollment has succeeded.
    #[cfg(windows)]
    pub(super) fn take_output_files(&mut self) -> (std::fs::File, std::fs::File) {
        use std::os::windows::io::{FromRawHandle, RawHandle};

        let pipes = self
            .pipes
            .as_mut()
            .expect("managed launch owns piped stdio");
        let stdout = pipes.parent_stdout_read.take_raw();
        let stderr = pipes.parent_stderr_read.take_raw();
        // SAFETY: `take_raw` transfers each uniquely owned pipe handle to its
        // corresponding File, which becomes its sole closer.
        #[allow(unsafe_code)]
        unsafe {
            (
                std::fs::File::from_raw_handle(stdout as RawHandle),
                std::fs::File::from_raw_handle(stderr as RawHandle),
            )
        }
    }

    /// Transfer the explicitly retained parent stdin endpoint to its one user: a
    /// bounded helper invocation, or a managed launch whose sink takes input. Every
    /// other launch closes this endpoint before returning, so a caller cannot
    /// accidentally retain an input channel.
    #[cfg(windows)]
    pub(super) fn take_input_file(&mut self) -> Option<std::fs::File> {
        if !self.parent_stdin_open {
            return None;
        }
        self.parent_stdin_open = false;
        use std::os::windows::io::{FromRawHandle, RawHandle};

        let stdin = self.pipes.as_mut()?.parent_stdin_write.take_raw();
        // SAFETY: `take_raw` transfers this uniquely owned pipe handle to the
        // File, which becomes its sole closer.
        #[allow(unsafe_code)]
        Some(unsafe { std::fs::File::from_raw_handle(stdin as RawHandle) })
    }

    #[cfg(windows)]
    pub(super) fn take_command_files(&mut self, piped: [bool; 3]) -> [Option<std::fs::File>; 3] {
        use std::os::windows::io::FromRawHandle;
        let input = if piped[0] {
            self.take_input_file()
        } else {
            None
        };
        let pipes = self.pipes.as_mut().expect("command owns stdio endpoints");
        let output = if piped[1] {
            // SAFETY: take_raw transfers the unique synchronous pipe ownership.
            #[allow(unsafe_code)]
            Some(unsafe { std::fs::File::from_raw_handle(pipes.parent_stdout_read.take_raw()) })
        } else {
            None
        };
        let error = if piped[2] {
            // SAFETY: take_raw transfers the unique synchronous pipe ownership.
            #[allow(unsafe_code)]
            Some(unsafe { std::fs::File::from_raw_handle(pipes.parent_stderr_read.take_raw()) })
        } else {
            None
        };
        [input, output, error]
    }

    #[cfg(windows)]
    pub(super) fn is_quiescent(&self) -> io::Result<bool> {
        Ok(SystemWindowsJobApi
            .accounting(self.job()?)?
            .active_processes
            == 0)
    }
}

#[cfg(windows)]
fn get_process_birth(process: &RootProcessHandle) -> io::Result<ProcessBirth> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetProcessTimes;

    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: the process handle is live and all four FILETIME outputs are writable.
    #[allow(unsafe_code)]
    let read = unsafe {
        GetProcessTimes(
            process.raw(),
            &raw mut creation,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )
    };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(ProcessBirth::windows(filetime_value(WindowsFileTime {
        high: creation.dwHighDateTime,
        low: creation.dwLowDateTime,
    })))
}

struct CreatedWindowsProcess {
    root: Option<RootProcessHandle>,
    thread: Option<PrimaryThreadHandle>,
    pid: u32,
}

struct FinalizedWindowsProcess {
    root: RootProcessHandle,
    identity: ProcessInstance,
}

struct FinalizeCreatedError {
    error: io::Error,
    created: CreatedWindowsProcess,
}

impl std::fmt::Debug for FinalizeCreatedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FinalizeCreatedError")
            .field("error", &self.error)
            .field("pid", &self.created.pid)
            .finish()
    }
}
impl std::fmt::Display for FinalizeCreatedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(f)
    }
}

fn finalize_created_process(
    mut created: CreatedWindowsProcess,
    pipes: &mut PipedStdio,
    close_thread: impl FnOnce(&mut PrimaryThreadHandle) -> io::Result<()>,
    close_parent_stdin: impl FnOnce(&mut PipedStdio) -> io::Result<()>,
    process_birth: impl FnOnce(&RootProcessHandle) -> io::Result<ProcessBirth>,
) -> Result<FinalizedWindowsProcess, FinalizeCreatedError> {
    let finalized = (|| {
        let thread = created
            .thread
            .as_mut()
            .ok_or_else(|| io::Error::other("CreateProcessW returned no primary thread handle"))?;
        close_thread(thread).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("closing the primary thread handle failed: {error}"),
            )
        })?;
        close_parent_stdin(pipes).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("closing the parent stdin handle failed: {error}"),
            )
        })?;
        let root = created
            .root
            .as_ref()
            .ok_or_else(|| io::Error::other("CreateProcessW returned no root handle"))?;
        if created.pid == 0 {
            return Err(io::Error::other("CreateProcessW returned no process id"));
        }
        process_birth(root).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("capturing the root process birth token failed: {error}"),
            )
        })
    })();
    match finalized {
        Ok(birth) => Ok(FinalizedWindowsProcess {
            root: created.root.take().expect("finalization checked root"),
            identity: ProcessInstance {
                pid: created.pid,
                birth,
            },
        }),
        Err(error) => Err(FinalizeCreatedError { error, created }),
    }
}

/// Native handles retained when post-create finalization did not establish birth.
#[cfg(windows)]
pub(super) struct UnfinalizedWindowsJob {
    job: JobHandle,
    created: CreatedWindowsProcess,
    _pipes: Option<PipedStdio>,
    _forwarding_stdio: Vec<super::handle::PipeEndHandle>,
    hard_stop_issued: bool,
}

#[cfg(windows)]
impl UnfinalizedWindowsJob {
    pub(super) fn process_id(&self) -> Option<u32> {
        (self.created.pid != 0).then_some(self.created.pid)
    }
    pub(super) fn is_quiescent(&self) -> io::Result<bool> {
        if SystemWindowsJobApi.accounting(&self.job)?.active_processes != 0 {
            return Ok(false);
        }
        if let Some(root) = &self.created.root {
            return Ok(matches!(
                SystemWindowsProcessControlApi.wait_for_process(root, Duration::ZERO)?,
                ProcessWait::Signaled
            ));
        }
        Ok(true)
    }
    pub(super) fn hard_stop_until(&mut self, deadline: Instant) -> io::Result<()> {
        if !self.hard_stop_issued {
            SystemWindowsJobApi.terminate(&self.job, JOB_HARD_STOP_EXIT_CODE)?;
            self.hard_stop_issued = true;
        }
        if let Some(root) = &self.created.root {
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "post-create cleanup deadline expired",
                ));
            };
            if !matches!(
                SystemWindowsProcessControlApi.wait_for_process(root, remaining)?,
                ProcessWait::Signaled
            ) {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "post-create root did not signal",
                ));
            }
        }
        loop {
            if self.is_quiescent()? {
                return Ok(());
            }
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "post-create Job cleanup incomplete",
                ));
            };
            std::thread::sleep(remaining.min(Duration::from_millis(20)));
        }
    }
}

#[cfg(windows)]
pub(super) enum NativeLaunchError {
    BeforeCreate(io::Error),
    AfterCreate {
        source: io::Error,
        // Boxed so `Result<_, NativeLaunchError>` stays small.
        owner: Box<UnfinalizedWindowsJob>,
    },
}
#[cfg(windows)]
impl From<io::Error> for NativeLaunchError {
    fn from(error: io::Error) -> Self {
        Self::BeforeCreate(error)
    }
}
#[cfg(windows)]
impl std::fmt::Debug for NativeLaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BeforeCreate(error) => f.debug_tuple("BeforeCreate").field(error).finish(),
            Self::AfterCreate { source, owner } => f
                .debug_struct("AfterCreate")
                .field("source", source)
                .field("pid", &owner.process_id())
                .field("identity", &Option::<ProcessInstance>::None)
                .finish(),
        }
    }
}
#[cfg(windows)]
impl std::fmt::Display for NativeLaunchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

#[cfg(windows)]
trait WindowsCreateProcessApi {
    fn create_process(
        &self,
        launch_spec: &mut super::launch_spec::WindowsLaunchSpec,
        startup: &WindowsStartupInfo,
        stdio: Option<[super::handle::RawWindowsHandle; 3]>,
        inherit_handles: bool,
    ) -> io::Result<CreatedWindowsProcess>;
}

#[cfg(windows)]
struct SystemWindowsCreateProcessApi;

#[cfg(windows)]
impl WindowsCreateProcessApi for SystemWindowsCreateProcessApi {
    fn create_process(
        &self,
        launch_spec: &mut super::launch_spec::WindowsLaunchSpec,
        startup: &WindowsStartupInfo,
        stdio: Option<[super::handle::RawWindowsHandle; 3]>,
        inherit_handles: bool,
    ) -> io::Result<CreatedWindowsProcess> {
        self.create_process_on(launch_spec, startup, stdio, inherit_handles, false)
    }
}

#[cfg(windows)]
impl SystemWindowsCreateProcessApi {
    /// `share_console` creates the child on this process's own console instead
    /// of a new hidden one. A forwarded command run in the owner's terminal has
    /// to write there: console handles handed to a child that was given a
    /// console of its own reach nothing, so its output vanished.
    fn create_process_on(
        &self,
        launch_spec: &mut super::launch_spec::WindowsLaunchSpec,
        startup: &WindowsStartupInfo,
        stdio: Option<[super::handle::RawWindowsHandle; 3]>,
        inherit_handles: bool,
        share_console: bool,
    ) -> io::Result<CreatedWindowsProcess> {
        use std::ptr::null;

        use windows_sys::Win32::System::Threading::{
            CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
            EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION,
        };

        let startup_info = startup.as_startup_info(stdio);
        let mut information = PROCESS_INFORMATION::default();
        // SAFETY: every buffer is owned and remains live through the synchronous
        // call; only the three listed child pipe ends are inheritable.
        #[allow(unsafe_code)]
        let created = unsafe {
            CreateProcessW(
                launch_spec.application_name().as_ptr(),
                launch_spec.command_line_mut().as_mut_ptr(),
                null(),
                null(),
                i32::from(inherit_handles),
                EXTENDED_STARTUPINFO_PRESENT
                    | CREATE_UNICODE_ENVIRONMENT
                    | if share_console { 0 } else { CREATE_NO_WINDOW },
                launch_spec.environment().as_ptr().cast(),
                launch_spec
                    .current_directory()
                    .map_or_else(null, |current_directory| current_directory.as_ptr()),
                &raw const startup_info.StartupInfo,
                &raw mut information,
            )
        };
        if created == 0 {
            return Err(io::Error::last_os_error());
        }
        let root =
            (!information.hProcess.is_null()).then(|| RootProcessHandle::new(information.hProcess));
        let thread =
            (!information.hThread.is_null()).then(|| PrimaryThreadHandle::new(information.hThread));
        Ok(CreatedWindowsProcess {
            root,
            thread,
            pid: information.dwProcessId,
        })
    }
}

#[cfg(all(windows, feature = "test-hooks"))]
fn prepare_launch_spec(
    command: &[String],
    environment_overrides: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    current_directory: Option<&std::path::Path>,
    exact_environment: bool,
) -> io::Result<super::launch_spec::WindowsLaunchSpec> {
    let command = command
        .iter()
        .map(std::ffi::OsString::from)
        .collect::<Vec<_>>();
    prepare_native_launch_spec(
        &command,
        environment_overrides,
        current_directory,
        exact_environment,
    )
}

#[cfg(windows)]
fn prepare_native_launch_spec(
    command: &[std::ffi::OsString],
    environment_overrides: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    current_directory: Option<&std::path::Path>,
    exact_environment: bool,
) -> io::Result<super::launch_spec::WindowsLaunchSpec> {
    use super::environment::{
        EmptyInheritedWindowsEnvironment, InheritedWindowsEnvironment,
        SystemInheritedWindowsEnvironment, SystemWindowsOrdinalCompare, SystemWindowsWideEncoder,
    };
    use super::launch_spec::{WindowsLaunchAdapters, prepare_windows_wide_launch_spec};
    use super::resolve::{SystemWindowsCandidateProbe, SystemWindowsDirectoryLookup};
    use super::user_path::SystemWindowsFullPathName;
    use std::os::windows::ffi::OsStrExt;

    let probe = SystemWindowsCandidateProbe;
    let directories = SystemWindowsDirectoryLookup;
    let ordinal = SystemWindowsOrdinalCompare;
    let inherited_environment = SystemInheritedWindowsEnvironment;
    let empty_environment = EmptyInheritedWindowsEnvironment;
    let wide_encoder = SystemWindowsWideEncoder;
    let full_path = SystemWindowsFullPathName;
    let inherited_environment: &dyn InheritedWindowsEnvironment = if exact_environment {
        &empty_environment
    } else {
        &inherited_environment
    };
    let adapters = WindowsLaunchAdapters {
        probe: &probe,
        directories: &directories,
        ordinal: &ordinal,
        inherited_environment,
        wide_encoder: &wide_encoder,
    };
    let (program, arguments) = command
        .split_first()
        .ok_or_else(|| io::Error::other("empty command"))?;
    let program = program.encode_wide().collect::<Vec<_>>();
    let arguments = arguments
        .iter()
        .map(|argument| argument.encode_wide().collect())
        .collect::<Vec<_>>();
    let mut launch_spec = prepare_windows_wide_launch_spec(
        &program,
        &arguments,
        environment_overrides,
        &adapters,
        &full_path,
    )
    .map_err(io::Error::other)?;
    if let Some(current_directory) = current_directory {
        use std::os::windows::ffi::OsStrExt;

        let current_directory = current_directory
            .as_os_str()
            .encode_wide()
            .collect::<Vec<_>>();
        launch_spec
            .set_current_directory(&current_directory, &full_path)
            .map_err(io::Error::other)?;
    }
    Ok(launch_spec)
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct WindowsJobLaunchOptions<'a> {
    /// An explicit absolute current directory for the child.
    pub(super) current_directory: Option<&'a std::path::Path>,
    /// Every requested limit is installed before `CreateProcessW` may execute
    /// the helper's first instruction.
    pub(super) resource_limits: Option<JobResourceLimits>,
    /// Do not copy the parent environment; use only caller-supplied entries.
    pub(super) exact_environment: bool,
    /// Keep the parent input endpoint only for a bounded helper that will
    /// transfer it immediately to a writer under the same deadline, or for a
    /// managed launch that hands it to its sink.
    pub(super) retain_parent_stdin: bool,
    /// Redirect the selected child stream to NUL, matching CommandLaunchRequest.
    pub(super) null_stdio: [bool; 3],
}

#[cfg(all(windows, feature = "test-hooks"))]
pub(super) fn launch_windows_job_process(
    command: &[String],
    environment_overrides: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
) -> Result<WindowsJobProcess, NativeLaunchError> {
    launch_windows_job_process_with_options(
        command,
        environment_overrides,
        WindowsJobLaunchOptions::default(),
    )
}

/// Atomically enroll a helper in its fully configured Job before its first
/// instruction, with explicit current-directory and Job-resource choices.
#[cfg(windows)]
pub(super) fn launch_windows_job_process_with_options(
    command: &[String],
    environment_overrides: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    options: WindowsJobLaunchOptions<'_>,
) -> Result<WindowsJobProcess, NativeLaunchError> {
    let command = command
        .iter()
        .map(std::ffi::OsString::from)
        .collect::<Vec<_>>();
    launch_windows_native_job_process(&command, environment_overrides, options)
}

#[cfg(windows)]
pub(super) fn launch_windows_native_job_process(
    command: &[std::ffi::OsString],
    environment_overrides: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
    options: WindowsJobLaunchOptions<'_>,
) -> Result<WindowsJobProcess, NativeLaunchError> {
    let mut launch_spec = prepare_native_launch_spec(
        command,
        environment_overrides,
        options.current_directory,
        options.exact_environment,
    )?;

    let jobs = SystemWindowsJobApi;
    let pipe_api = SystemWindowsPipeApi;
    let startup_api = SystemWindowsStartupInfoApi;
    let job = create_kill_on_close_job_with_limits(&jobs, options.resource_limits)?;
    let mut pipes = PipedStdio::create(&pipe_api)?;
    pipes.redirect_null(options.null_stdio)?;
    let mut startup = WindowsStartupInfo::new(
        &startup_api,
        &job,
        pipes.child_stdin_read(),
        pipes.child_stdout_write(),
        pipes.child_stderr_write(),
    )?;
    // Operator-approved YAGNI residual: while these exact child stdio
    // handles are inheritable, a concurrent list-less bInheritHandles=TRUE
    // child can inherit them. Its accidental hold can exhaust the caller's
    // shared drain deadline. Pending cleanup then retains the actual I/O workers
    // and resources until EOF/completion; it never reports those streams reaped.
    // Containment, Job identity, and the stop ladder do not depend on pipe EOF. Deliberately
    // add no mutex, helper, broker, or other mitigation for this residual.
    let created = run_create_window(&mut pipes, &pipe_api, |pipes| {
        SystemWindowsCreateProcessApi
            .create_process(
                &mut launch_spec,
                &startup,
                Some([
                    pipes.child_stdin_read().raw(),
                    pipes.child_stdout_write().raw(),
                    pipes.child_stderr_write().raw(),
                ]),
                true,
            )
            .map_err(|error| {
                io::Error::new(error.kind(), format!("CreateProcessW failed: {error}"))
            })
    });
    startup.delete_with(&startup_api);
    let (created, child_end_cleanup) = created?;
    if let Err(source) = child_end_cleanup {
        return Err(NativeLaunchError::AfterCreate {
            source,
            owner: Box::new(UnfinalizedWindowsJob {
                job,
                created,
                _pipes: Some(pipes),
                _forwarding_stdio: Vec::new(),
                hard_stop_issued: false,
            }),
        });
    }
    let finalized = match finalize_created_process(
        created,
        &mut pipes,
        |thread| {
            finalization_boundary("primary-thread-close")?;
            thread.close()
        },
        |pipes| {
            if options.retain_parent_stdin || options.null_stdio[0] {
                Ok(())
            } else {
                finalization_boundary("parent-stdin-close")?;
                pipes.close_parent_stdin(&pipe_api)
            }
        },
        |root| {
            finalization_boundary("process-birth")?;
            get_process_birth(root)
        },
    ) {
        Ok(finalized) => finalized,
        Err(failed) => {
            return Err(NativeLaunchError::AfterCreate {
                source: failed.error,
                owner: Box::new(UnfinalizedWindowsJob {
                    job,
                    created: failed.created,
                    _pipes: Some(pipes),
                    _forwarding_stdio: Vec::new(),
                    hard_stop_issued: false,
                }),
            });
        }
    };

    Ok(WindowsJobProcess {
        job: Some(job),
        root: finalized.root,
        identity: finalized.identity,
        pipes: Some(pipes),
        parent_stdin_open: options.retain_parent_stdin && !options.null_stdio[0],
        hard_stop_issued: false,
    })
}

/// A forwarding hop owns the same Job authority while passing only copies of
/// its three standard handles. It has no pipe-drain threads or authority handles
/// in HANDLE_LIST. The ordinary managed/helper pipe path is unchanged.
#[cfg(windows)]
pub(super) fn launch_windows_forwarder(
    command: &[std::ffi::OsString],
    environment: &std::collections::BTreeMap<std::ffi::OsString, std::ffi::OsString>,
) -> Result<WindowsJobProcess, NativeLaunchError> {
    use super::handle::PipeEndHandle;
    use std::os::windows::io::IntoRawHandle;
    use windows_sys::Win32::Foundation::{
        DUPLICATE_SAME_ACCESS, DuplicateHandle, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::System::Console::{
        GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    fn copy_standard(which: u32) -> io::Result<PipeEndHandle> {
        // SAFETY: GetStdHandle borrows the process standard handle; DuplicateHandle
        // makes a private, initially non-inheritable copy without changing it.
        #[allow(unsafe_code)]
        let raw = unsafe { GetStdHandle(which) };
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        if raw.is_null() {
            let file = std::fs::OpenOptions::new()
                .read(which == STD_INPUT_HANDLE)
                .write(which != STD_INPUT_HANDLE)
                .open("NUL")?;
            return Ok(PipeEndHandle::new(file.into_raw_handle()));
        }
        let mut copy = std::ptr::null_mut();
        #[allow(unsafe_code)]
        let duplicated = unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                raw,
                GetCurrentProcess(),
                &mut copy,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            )
        };
        if duplicated == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(PipeEndHandle::new(copy))
    }

    let mut spec = prepare_native_launch_spec(command, environment, None, false)?;
    let jobs = SystemWindowsJobApi;
    let job = create_kill_on_close_job_with_limits(&jobs, None)?;
    let mut handles = [
        copy_standard(STD_INPUT_HANDLE)?,
        copy_standard(STD_OUTPUT_HANDLE)?,
        copy_standard(STD_ERROR_HANDLE)?,
    ];
    let api = SystemWindowsPipeApi;
    let startup_api = SystemWindowsStartupInfoApi;
    let mut startup =
        WindowsStartupInfo::new(&startup_api, &job, &handles[0], &handles[1], &handles[2])?;
    for handle in &handles {
        api.set_inherit(handle)?;
    }
    // The forwarder's child shares its console when there is one (a command
    // typed in the owner's terminal); the installed task detaches from its
    // console first, so its child still gets none.
    // SAFETY: GetConsoleWindow takes no arguments and only reports a handle.
    #[allow(unsafe_code)]
    let share_console =
        !unsafe { windows_sys::Win32::System::Console::GetConsoleWindow() }.is_null();
    let created = SystemWindowsCreateProcessApi.create_process_on(
        &mut spec,
        &startup,
        Some(handles.each_ref().map(PipeEndHandle::raw)),
        true,
        share_console,
    );
    startup.delete_with(&startup_api);
    // Close every private stdio copy even when another close fails. No incoming
    // generation, stop, process, or Job handle was made inheritable.
    let mut close_error = None;
    for handle in &mut handles {
        let close = if created.is_ok() {
            finalization_boundary("child-end-close").and_then(|()| handle.close())
        } else {
            handle.close()
        };
        if let Err(error) = close {
            close_error.get_or_insert(error);
        }
    }
    let mut created = created?;
    let finalize = (|| {
        if let Some(error) = close_error {
            return Err(error);
        }
        finalization_boundary("primary-thread-close")?;
        created
            .thread
            .as_mut()
            .ok_or_else(|| io::Error::other("missing forwarder primary thread handle"))?
            .close()?;
        let root = created
            .root
            .as_ref()
            .ok_or_else(|| io::Error::other("missing forwarder root handle"))?;
        if created.pid == 0 {
            return Err(io::Error::other("missing forwarder process id"));
        }
        finalization_boundary("process-birth")?;
        get_process_birth(root)
    })();
    let birth = match finalize {
        Ok(birth) => birth,
        Err(source) => {
            return Err(NativeLaunchError::AfterCreate {
                source,
                owner: Box::new(UnfinalizedWindowsJob {
                    job,
                    created,
                    _pipes: None,
                    _forwarding_stdio: handles.into(),
                    hard_stop_issued: false,
                }),
            });
        }
    };
    Ok(WindowsJobProcess {
        job: Some(job),
        root: created
            .root
            .take()
            .expect("finalization checked forwarder root"),
        identity: ProcessInstance {
            pid: created.pid,
            birth,
        },
        pipes: None,
        parent_stdin_open: false,
        hard_stop_issued: false,
    })
}

#[cfg(all(windows, feature = "test-hooks"))]
fn test_child_command(mode: &str, arguments: &[String]) -> Result<Vec<String>, String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let fixture = current
        .parent()
        .and_then(|directory| directory.parent())
        .map(|directory| directory.join("solstone-system-test-child.exe"))
        .filter(|candidate| candidate.is_file())
        .ok_or_else(|| {
            "could not locate solstone-system-test-child.exe beside test artifacts".to_owned()
        })?;
    let mut command = vec![fixture.to_string_lossy().into_owned(), mode.to_owned()];
    command.extend(arguments.iter().cloned());
    Ok(command)
}

#[cfg(all(windows, feature = "test-hooks"))]
fn read_pipe_for_test(end: &mut super::handle::PipeEndHandle) -> Result<String, String> {
    use std::io::Read;
    use std::os::windows::io::{FromRawHandle, RawHandle};

    let raw = end.take_raw();
    // SAFETY: ownership was removed from `end`, so this File is the sole closer.
    #[allow(unsafe_code)]
    let mut file = unsafe { std::fs::File::from_raw_handle(raw as RawHandle) };
    let mut output = String::new();
    file.read_to_string(&mut output)
        .map_err(|error| error.to_string())?;
    Ok(output)
}

#[cfg(all(windows, feature = "test-hooks"))]
pub(super) fn windows_job_process_no_inheritance_premise_for_test() -> Result<(), String> {
    let command = test_child_command("sleep", &["30".to_owned()])?;
    let mut launch_spec = prepare_launch_spec(&command, &Default::default(), None, false)
        .map_err(|error| error.to_string())?;
    let jobs = SystemWindowsJobApi;
    let startup_api = SystemWindowsStartupInfoApi;
    let job =
        create_kill_on_close_job_with_limits(&jobs, None).map_err(|error| error.to_string())?;
    let mut startup =
        WindowsStartupInfo::new_job_only(&startup_api, &job).map_err(|error| error.to_string())?;
    let created =
        SystemWindowsCreateProcessApi.create_process(&mut launch_spec, &startup, None, false);
    startup.delete_with(&startup_api);
    let mut created = created.map_err(|error| error.to_string())?;
    created
        .thread
        .as_mut()
        .ok_or("fixture primary thread missing")?
        .close()
        .map_err(|error| error.to_string())?;
    if jobs
        .observe_member(
            created.root.as_ref().ok_or("fixture root missing")?.raw(),
            &job,
        )
        .map_err(|error| error.to_string())?
        != JobMembership::Member
    {
        return Err(
            "JOB_LIST did not atomically enroll the bInheritHandles=FALSE child".to_owned(),
        );
    }
    jobs.terminate(&job, JOB_HARD_STOP_EXIT_CODE)
        .map_err(|error| error.to_string())?;
    if SystemWindowsProcessControlApi
        .wait_for_process(
            created.root.as_ref().ok_or("fixture root missing")?,
            JOB_HARD_STOP_TIMEOUT,
        )
        .map_err(|error| error.to_string())?
        != ProcessWait::Signaled
    {
        return Err("JOB_LIST premise child did not stop within the receipt bound".to_owned());
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
struct TestProcessObserver {
    process: RootProcessHandle,
    birth: ProcessBirth,
}

#[cfg(all(windows, feature = "test-hooks"))]
fn observe_process_for_test(
    owner: &WindowsJobProcess,
    pid: u32,
) -> Result<TestProcessObserver, String> {
    use windows_sys::Win32::Storage::FileSystem::SYNCHRONIZE;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    // SAFETY: OpenProcess either returns a newly owned process handle or null.
    #[allow(unsafe_code)]
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, pid) };
    if raw.is_null() {
        return Err(format!(
            "opening Job member {pid} failed: {}",
            io::Error::last_os_error()
        ));
    }
    let process = RootProcessHandle::new(raw);
    let birth = get_process_birth(&process)
        .map_err(|error| format!("capturing Job member {pid} birth failed: {error}"))?;
    match SystemWindowsJobApi
        .observe_member(
            process.raw(),
            owner.job().map_err(|error| error.to_string())?,
        )
        .map_err(|error| format!("querying exact Job membership for {pid} failed: {error}"))?
    {
        JobMembership::Member => Ok(TestProcessObserver { process, birth }),
        JobMembership::NotMember => Err(format!("process {pid} is not in the owner's exact Job")),
    }
}

#[cfg(all(windows, feature = "test-hooks"))]
fn receipt_path(label: &str) -> std::path::PathBuf {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("solstone-{label}-{}-{nonce}", std::process::id()))
}

#[cfg(all(windows, feature = "test-hooks"))]
fn wait_for_receipt_pid(
    owner: &WindowsJobProcess,
    path: &std::path::Path,
    label: &str,
) -> Result<u32, String> {
    let deadline = Instant::now() + JOB_HARD_STOP_TIMEOUT;
    loop {
        match std::fs::read_to_string(path) {
            Ok(value) => {
                return value
                    .trim()
                    .parse()
                    .map_err(|error| format!("invalid {label} PID receipt: {error}"));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("reading {label} PID receipt failed: {error}")),
        }
        if owner.poll().map_err(|error| error.to_string())?.is_some() {
            return Err(format!("Job tree exited before publishing {label} PID"));
        }
        if Instant::now() >= deadline {
            return Err(format!("timed out waiting for {label} PID receipt"));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(all(windows, feature = "test-hooks"))]
fn wait_for_observer_signal(observer: &TestProcessObserver, label: &str) -> Result<(), String> {
    if SystemWindowsProcessControlApi
        .wait_for_process(&observer.process, JOB_HARD_STOP_TIMEOUT)
        .map_err(|error| format!("waiting for {label} observer failed: {error}"))?
        != ProcessWait::Signaled
    {
        return Err(format!(
            "{label} remained live after the final Job handle closed"
        ));
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
fn post_create_failure_receipt_for_test() -> Result<(), String> {
    let command = test_child_command("sleep", &["30".to_owned()])?;
    let forwarding_command: Vec<std::ffi::OsString> = command.iter().map(Into::into).collect();
    for forwarder in [false, true] {
        for stage in [
            "child-end-close",
            "primary-thread-close",
            "parent-stdin-close",
            "process-birth",
        ] {
            if forwarder && stage == "parent-stdin-close" {
                continue;
            }
            let launched = with_finalization_fault(stage, || {
                if forwarder {
                    launch_windows_forwarder(&forwarding_command, &Default::default())
                } else {
                    launch_windows_job_process_with_options(
                        &command,
                        &Default::default(),
                        WindowsJobLaunchOptions {
                            current_directory: None,
                            resource_limits: None,
                            exact_environment: false,
                            retain_parent_stdin: false,
                            null_stdio: [false; 3],
                        },
                    )
                }
            });
            let (source, mut owner) = match launched {
                Err(NativeLaunchError::AfterCreate { source, owner }) => (source, owner),
                Err(other) => return Err(format!("{stage} failed before CreateProcess: {other}")),
                Ok(mut owner) => {
                    let _ = owner.hard_stop();
                    return Err(format!("{stage} did not intercept the native launch"));
                }
            };
            let retained = (|| {
                if !source.to_string().contains(stage) || owner.process_id().is_none() {
                    return Err(format!(
                        "{stage} lost its finalization error or diagnostic pid"
                    ));
                }
                let root = owner
                    .created
                    .root
                    .as_ref()
                    .ok_or("post-create root missing")?;
                if SystemWindowsJobApi
                    .observe_member(root.raw(), &owner.job)
                    .map_err(|error| error.to_string())?
                    != JobMembership::Member
                    || owner.is_quiescent().map_err(|error| error.to_string())?
                {
                    return Err(format!("{stage} lost the original live Job/root tuple"));
                }
                // Inspect the already-retained handle for this control only. Production
                // failure identity remains unknown; never reopen or fabricate birth.
                get_process_birth(root).map_err(|error| error.to_string())?;
                Ok(())
            })();
            let stopped = owner
                .hard_stop_until(std::time::Instant::now() + JOB_HARD_STOP_TIMEOUT)
                .map_err(|error| format!("{stage} retained-owner stop failed: {error}"));
            let empty = owner.is_quiescent().map_err(|error| error.to_string());
            retained?;
            stopped?;
            if !empty? {
                return Err(format!(
                    "{stage} retained original Job did not become empty"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
pub(super) fn windows_job_process_owner_receipt_for_test() -> Result<(), String> {
    post_create_failure_receipt_for_test()?;
    let jobs = SystemWindowsJobApi;
    let limits = JobResourceLimits {
        cpu_rate_per_10_000: 2_500,
        committed_memory_bytes: 512 * 1024 * 1024,
    };
    let resource_job = create_kill_on_close_job_with_limits(&jobs, Some(limits))
        .map_err(|error| format!("creating limited Job failed: {error}"))?;
    let observed_limits = jobs
        .resource_limits(&resource_job)
        .map_err(|error| format!("reading limited Job configuration failed: {error}"))?;
    if observed_limits.cpu_rate_per_10_000 != limits.cpu_rate_per_10_000
        || observed_limits.committed_memory_bytes != limits.committed_memory_bytes
        || !observed_limits.process_memory_enforced
        || !observed_limits.job_memory_enforced
        || !observed_limits.cpu_hard_cap_enforced
    {
        return Err(format!(
            "limited Job readback did not retain the configured hard limits: {observed_limits:?}"
        ));
    }
    let limited_sleep = test_child_command("sleep", &["30".to_owned()])?;
    let mut limited_launch_spec =
        prepare_launch_spec(&limited_sleep, &Default::default(), None, false)
            .map_err(|error| error.to_string())?;
    let startup_api = SystemWindowsStartupInfoApi;
    let mut limited_startup = WindowsStartupInfo::new_job_only(&startup_api, &resource_job)
        .map_err(|error| error.to_string())?;
    let limited_created = SystemWindowsCreateProcessApi.create_process(
        &mut limited_launch_spec,
        &limited_startup,
        None,
        false,
    );
    limited_startup.delete_with(&startup_api);
    let mut limited_created = limited_created.map_err(|error| error.to_string())?;
    limited_created
        .thread
        .as_mut()
        .ok_or("limited fixture primary thread missing")?
        .close()
        .map_err(|error| error.to_string())?;
    if jobs
        .observe_member(
            limited_created
                .root
                .as_ref()
                .ok_or("fixture root missing")?
                .raw(),
            &resource_job,
        )
        .map_err(|error| error.to_string())?
        != JobMembership::Member
    {
        return Err("limited Job did not atomically enroll its root process".to_owned());
    }
    jobs.terminate(&resource_job, JOB_HARD_STOP_EXIT_CODE)
        .map_err(|error| error.to_string())?;
    if SystemWindowsProcessControlApi
        .wait_for_process(
            limited_created
                .root
                .as_ref()
                .ok_or("limited fixture root missing")?,
            JOB_HARD_STOP_TIMEOUT,
        )
        .map_err(|error| error.to_string())?
        != ProcessWait::Signaled
    {
        return Err("limited Job root did not stop within the receipt bound".to_owned());
    }

    let expected_current_directory =
        std::fs::canonicalize(std::env::temp_dir()).map_err(|error| {
            format!("canonicalizing current-directory receipt root failed: {error}")
        })?;
    if !expected_current_directory.is_absolute() {
        return Err("current-directory receipt root was not absolute".to_owned());
    }
    let current_directory = test_child_command("current-directory", &[])?;
    let mut current_directory_owner = launch_windows_job_process_with_options(
        &current_directory,
        &Default::default(),
        WindowsJobLaunchOptions {
            current_directory: Some(&expected_current_directory),
            resource_limits: None,
            exact_environment: false,
            retain_parent_stdin: false,
            null_stdio: [false; 3],
        },
    )
    .map_err(|error| error.to_string())?;
    if current_directory_owner
        .wait()
        .map_err(|error| error.to_string())?
        != 0
    {
        return Err("current-directory fixture did not exit successfully".to_owned());
    }
    let current_directory_stdout = read_pipe_for_test(
        &mut current_directory_owner
            .pipes
            .as_mut()
            .unwrap()
            .parent_stdout_read,
    )?;
    let current_directory_stderr = read_pipe_for_test(
        &mut current_directory_owner
            .pipes
            .as_mut()
            .unwrap()
            .parent_stderr_read,
    )?;
    if !current_directory_stderr.is_empty() {
        return Err(format!(
            "current-directory fixture wrote stderr: {current_directory_stderr}"
        ));
    }
    let observed_current_directory = std::fs::canonicalize(current_directory_stdout.trim_end())
        .map_err(|error| {
            format!("canonicalizing child current-directory receipt failed: {error}")
        })?;
    if observed_current_directory != expected_current_directory {
        return Err(format!(
            "child current directory did not retain the explicit owned path: expected {}, got {}",
            expected_current_directory.display(),
            observed_current_directory.display()
        ));
    }
    super::bounded::bounded_helper_receipt_for_test()
        .map_err(|error| format!("bounded helper receipt failed: {error}"))?;

    let lines = test_child_command("lines", &[])?;
    let mut lines_owner = launch_windows_job_process(&lines, &Default::default())
        .map_err(|error| error.to_string())?;
    if lines_owner.wait().map_err(|error| error.to_string())? != 0 {
        return Err("line fixture did not exit successfully".to_owned());
    }
    let stdout = read_pipe_for_test(&mut lines_owner.pipes.as_mut().unwrap().parent_stdout_read)?;
    let stderr = read_pipe_for_test(&mut lines_owner.pipes.as_mut().unwrap().parent_stderr_read)?;
    if !stdout.contains("stdout-line") || !stderr.contains("stderr-line") {
        return Err("stdio pipe receipt did not receive both streams".to_owned());
    }

    let exit_259 = test_child_command("exit-code", &["259".to_owned()])?;
    let owner_259 = launch_windows_job_process(&exit_259, &Default::default())
        .map_err(|error| error.to_string())?;
    if owner_259.wait().map_err(|error| error.to_string())? != 259 {
        return Err("signaled process exit code 259 was not retained as terminal".to_owned());
    }

    let sleeping = test_child_command("sleep", &["30".to_owned()])?;
    let mut owner = launch_windows_job_process(&sleeping, &Default::default())
        .map_err(|error| error.to_string())?;
    let identity = owner.identity();
    if identity.pid == 0 || identity.birth.windows_filetime().is_none() {
        return Err("launched root did not retain a PID and Windows birth identity".to_owned());
    }
    if owner.observe_member().map_err(|error| error.to_string())? != JobMembership::Member {
        return Err("launched root was not a Job member".to_owned());
    }
    if !jobs
        .kill_on_close_enabled(owner.job().map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?
    {
        return Err("launched Job does not retain the kill-on-close limit".to_owned());
    }
    if jobs
        .accounting(owner.job().map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?
        .active_processes
        == 0
    {
        return Err("newly launched Job reports no active process".to_owned());
    }
    if owner.poll().map_err(|error| error.to_string())?.is_some() {
        return Err("sleeping child was unexpectedly terminal".to_owned());
    }
    let _ = owner.hard_stop().map_err(|error| error.to_string())?;
    if SystemWindowsJobApi
        .accounting(owner.job().map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?
        .active_processes
        != 0
    {
        return Err("hard-stop returned before the Job reached zero active processes".to_owned());
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
pub(super) fn windows_job_duplicate_handle_negative_control_for_test() -> Result<(), String> {
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let root_ready = receipt_path("job-root");
    let grandchild_ready = receipt_path("job-grandchild");
    let tree = test_child_command(
        "job-tree-root",
        &[
            root_ready.to_string_lossy().into_owned(),
            grandchild_ready.to_string_lossy().into_owned(),
        ],
    )?;
    let mut owner = launch_windows_job_process(&tree, &Default::default())
        .map_err(|error| error.to_string())?;
    let root_pid = wait_for_receipt_pid(&owner, &root_ready, "root")?;
    let grandchild_pid = wait_for_receipt_pid(&owner, &grandchild_ready, "grandchild")?;
    let _ = std::fs::remove_file(&root_ready);
    let _ = std::fs::remove_file(&grandchild_ready);
    // SAFETY: GetCurrentProcess returns a valid non-owning pseudo-handle.
    #[allow(unsafe_code)]
    let current_process = unsafe { GetCurrentProcess() };
    if SystemWindowsJobApi
        .observe_member(
            current_process,
            owner.job().map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?
        != JobMembership::NotMember
    {
        return Err("receipt process unexpectedly belongs to the child's Job".to_owned());
    }
    let root_observer = observe_process_for_test(&owner, root_pid)?;
    let grandchild_observer = observe_process_for_test(&owner, grandchild_pid)?;
    if root_observer.birth != owner.identity().birth {
        return Err("root observer birth token did not match the retained owner".to_owned());
    }
    let duplicate = duplicate_job_for_consuming_transition(&owner, |original_raw| {
        let mut duplicate = null_mut();
        // SAFETY: the source Job handle is live and the output pointer is writable.
        #[allow(unsafe_code)]
        let duplicated = unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                original_raw,
                GetCurrentProcess(),
                &raw mut duplicate,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            )
        };
        if duplicated == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(JobHandle::new(duplicate))
    })
    .map_err(|error| error.to_string())?;
    if SystemWindowsJobApi
        .observe_member(root_observer.process.raw(), &duplicate)
        .map_err(|error| error.to_string())?
        != JobMembership::Member
    {
        return Err("duplicate Job handle did not preserve the membership observation".to_owned());
    }
    let original = owner
        .job
        .take()
        .ok_or_else(|| "owner did not retain the Job handle".to_owned())?;
    drop(original);
    drop(owner);
    for (label, observer) in [
        ("root", &root_observer),
        ("grandchild", &grandchild_observer),
    ] {
        if SystemWindowsProcessControlApi
            .wait_for_process(&observer.process, Duration::ZERO)
            .map_err(|error| error.to_string())?
            != ProcessWait::Timeout
        {
            return Err(format!(
                "{label} died before the final duplicate Job handle closed"
            ));
        }
    }
    drop(duplicate);
    wait_for_observer_signal(&root_observer, "root")?;
    wait_for_observer_signal(&grandchild_observer, "grandchild")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::io;
    use std::time::{Duration, Instant};

    use crate::process::{ProcessBirth, ProcessInstance};

    use super::super::handle::{
        JobHandle, MemberProcessHandle, PipeEndHandle, PrimaryThreadHandle, RawWindowsHandle,
        RootProcessHandle,
    };
    #[cfg(all(windows, feature = "test-hooks"))]
    use super::super::job::JobResourceLimitReceipt;
    use super::super::job::{JobAccounting, JobMembership, JobResourceLimits, WindowsJobApi};
    use super::super::pipes::{PipedStdio, WindowsPipeApi};
    use super::{
        CreatedWindowsProcess, JOB_HARD_STOP_TIMEOUT, ProcessWait, WindowsJobProcess,
        WindowsProcessControlApi, duplicate_job_for_consuming_transition, finalize_created_process,
        map_wait_to_exit, map_windows_wait_result, run_create_window,
    };

    #[derive(Clone, Copy)]
    enum MembershipResult {
        Member,
        NotMember,
        Error,
    }

    struct FakeJobApi {
        terminate_error: Cell<Option<io::ErrorKind>>,
        terminate_calls: Cell<u32>,
        accounting_calls: Cell<u32>,
        accounting: RefCell<VecDeque<u32>>,
        accounting_fallback: u32,
        membership: Cell<MembershipResult>,
        members: RefCell<Vec<u32>>,
    }

    impl FakeJobApi {
        fn new(accounting: impl IntoIterator<Item = u32>, accounting_fallback: u32) -> Self {
            Self {
                terminate_error: Cell::new(None),
                terminate_calls: Cell::new(0),
                accounting_calls: Cell::new(0),
                accounting: RefCell::new(accounting.into_iter().collect()),
                accounting_fallback,
                membership: Cell::new(MembershipResult::Member),
                members: RefCell::new(Vec::new()),
            }
        }

        fn with_members(self, members: impl IntoIterator<Item = u32>) -> Self {
            *self.members.borrow_mut() = members.into_iter().collect();
            self
        }
    }

    impl WindowsJobApi for FakeJobApi {
        fn create_unnamed_job(&self) -> io::Result<JobHandle> {
            Ok(JobHandle::new(1usize as RawWindowsHandle))
        }

        fn enable_kill_on_close(&self, _job: &JobHandle) -> io::Result<()> {
            Ok(())
        }

        fn configure_resource_limits(
            &self,
            _job: &JobHandle,
            _limits: JobResourceLimits,
        ) -> io::Result<()> {
            Ok(())
        }

        #[cfg(all(windows, feature = "test-hooks"))]
        fn resource_limits(&self, _job: &JobHandle) -> io::Result<JobResourceLimitReceipt> {
            Ok(JobResourceLimitReceipt {
                cpu_rate_per_10_000: 0,
                committed_memory_bytes: 0,
                process_memory_enforced: false,
                job_memory_enforced: false,
                cpu_hard_cap_enforced: false,
            })
        }

        #[cfg(all(windows, feature = "test-hooks"))]
        fn kill_on_close_enabled(&self, _job: &JobHandle) -> io::Result<bool> {
            Ok(true)
        }

        fn terminate(&self, _job: &JobHandle, _exit_code: u32) -> io::Result<()> {
            self.terminate_calls.set(self.terminate_calls.get() + 1);
            match self.terminate_error.get() {
                Some(kind) => Err(io::Error::from(kind)),
                None => Ok(()),
            }
        }

        fn accounting(&self, _job: &JobHandle) -> io::Result<JobAccounting> {
            self.accounting_calls.set(self.accounting_calls.get() + 1);
            Ok(JobAccounting {
                active_processes: self
                    .accounting
                    .borrow_mut()
                    .pop_front()
                    .unwrap_or(self.accounting_fallback),
            })
        }

        fn member_process_ids(&self, _job: &JobHandle) -> io::Result<Vec<u32>> {
            // Like the real Job, the list drains once termination is issued,
            // so only a snapshot taken before `terminate` observes members.
            if self.terminate_calls.get() > 0 {
                return Ok(Vec::new());
            }
            Ok(self.members.borrow().clone())
        }

        fn observe_member(
            &self,
            _process: RawWindowsHandle,
            _job: &JobHandle,
        ) -> io::Result<JobMembership> {
            match self.membership.get() {
                MembershipResult::Member => Ok(JobMembership::Member),
                MembershipResult::NotMember => Ok(JobMembership::NotMember),
                MembershipResult::Error => Err(io::Error::other("membership observation failed")),
            }
        }
    }

    struct FakeProcessControlApi {
        wait_results: RefCell<VecDeque<Result<ProcessWait, io::ErrorKind>>>,
        fallback_wait: ProcessWait,
        exit_result: Cell<Result<u32, io::ErrorKind>>,
        wait_calls: Cell<u32>,
        exit_calls: Cell<u32>,
        opened_members: RefCell<Vec<u32>>,
        member_waits: RefCell<VecDeque<Result<ProcessWait, io::ErrorKind>>>,
        member_wait_calls: Cell<u32>,
    }

    impl FakeProcessControlApi {
        fn new(
            wait_results: impl IntoIterator<Item = Result<ProcessWait, io::ErrorKind>>,
            fallback_wait: ProcessWait,
            exit_result: Result<u32, io::ErrorKind>,
        ) -> Self {
            Self {
                wait_results: RefCell::new(wait_results.into_iter().collect()),
                fallback_wait,
                exit_result: Cell::new(exit_result),
                wait_calls: Cell::new(0),
                exit_calls: Cell::new(0),
                opened_members: RefCell::new(Vec::new()),
                member_waits: RefCell::new(VecDeque::new()),
                member_wait_calls: Cell::new(0),
            }
        }

        fn with_member_waits(
            self,
            waits: impl IntoIterator<Item = Result<ProcessWait, io::ErrorKind>>,
        ) -> Self {
            *self.member_waits.borrow_mut() = waits.into_iter().collect();
            self
        }
    }

    impl WindowsProcessControlApi for FakeProcessControlApi {
        fn wait_for_process(
            &self,
            _process: &RootProcessHandle,
            timeout: Duration,
        ) -> io::Result<ProcessWait> {
            self.wait_calls.set(self.wait_calls.get() + 1);
            let _ = timeout;
            match self.wait_results.borrow_mut().pop_front() {
                Some(Ok(wait)) => Ok(wait),
                Some(Err(kind)) => Err(io::Error::from(kind)),
                None => Ok(self.fallback_wait),
            }
        }

        fn exit_code(&self, _process: &RootProcessHandle) -> io::Result<u32> {
            self.exit_calls.set(self.exit_calls.get() + 1);
            match self.exit_result.get() {
                Ok(code) => Ok(code),
                Err(kind) => Err(io::Error::from(kind)),
            }
        }

        fn open_member(&self, pid: u32) -> io::Result<Option<MemberProcessHandle>> {
            self.opened_members.borrow_mut().push(pid);
            Ok(Some(MemberProcessHandle::new(
                pid as usize as RawWindowsHandle,
            )))
        }

        fn wait_for_member(
            &self,
            _member: &MemberProcessHandle,
            _timeout: Duration,
        ) -> io::Result<ProcessWait> {
            self.member_wait_calls.set(self.member_wait_calls.get() + 1);
            match self.member_waits.borrow_mut().pop_front() {
                Some(Ok(wait)) => Ok(wait),
                Some(Err(kind)) => Err(io::Error::from(kind)),
                None => Ok(ProcessWait::Signaled),
            }
        }
    }

    struct FakePipeApi {
        next: Cell<usize>,
    }

    struct WindowPipeApi {
        next: Cell<usize>,
        trace: RefCell<Vec<String>>,
        fail_clear: Cell<Option<usize>>,
    }

    impl WindowPipeApi {
        fn new() -> Self {
            Self {
                next: Cell::new(1),
                trace: RefCell::new(Vec::new()),
                fail_clear: Cell::new(None),
            }
        }
    }

    impl WindowsPipeApi for WindowPipeApi {
        fn create_pipe(&self) -> io::Result<(PipeEndHandle, PipeEndHandle)> {
            let read = self.next.get();
            self.next.set(read + 1);
            let write = self.next.get();
            self.next.set(write + 1);
            Ok((
                PipeEndHandle::new(read as RawWindowsHandle),
                PipeEndHandle::new(write as RawWindowsHandle),
            ))
        }

        fn set_inherit(&self, end: &PipeEndHandle) -> io::Result<()> {
            self.trace
                .borrow_mut()
                .push(format!("set:{}", end.raw() as usize));
            Ok(())
        }

        fn clear_inherit(&self, end: &PipeEndHandle) -> io::Result<()> {
            let raw = end.raw() as usize;
            self.trace.borrow_mut().push(format!("clear:{raw}"));
            if self.fail_clear.get() == Some(raw) {
                return Err(io::Error::other(format!("clear:{raw}")));
            }
            Ok(())
        }

        fn close_end(&self, end: &mut PipeEndHandle) -> io::Result<()> {
            let raw = end.raw() as usize;
            self.trace.borrow_mut().push(format!("close:{raw}"));
            end.release_for_test();
            Ok(())
        }
    }

    impl WindowsPipeApi for FakePipeApi {
        fn create_pipe(&self) -> io::Result<(PipeEndHandle, PipeEndHandle)> {
            let read = self.next.get();
            self.next.set(read + 1);
            let write = self.next.get();
            self.next.set(write + 1);
            Ok((
                PipeEndHandle::new(read as RawWindowsHandle),
                PipeEndHandle::new(write as RawWindowsHandle),
            ))
        }

        fn set_inherit(&self, _end: &PipeEndHandle) -> io::Result<()> {
            Ok(())
        }

        fn clear_inherit(&self, _end: &PipeEndHandle) -> io::Result<()> {
            Ok(())
        }
    }

    fn owner() -> WindowsJobProcess {
        let pipes = PipedStdio::create(&FakePipeApi { next: Cell::new(2) })
            .expect("fake pipes are created");
        WindowsJobProcess {
            job: Some(JobHandle::new(1usize as RawWindowsHandle)),
            root: RootProcessHandle::new(8usize as RawWindowsHandle),
            identity: ProcessInstance {
                pid: 7,
                birth: ProcessBirth::windows(9),
            },
            pipes: Some(pipes),
            parent_stdin_open: false,
            hard_stop_issued: false,
        }
    }

    fn created_process() -> CreatedWindowsProcess {
        CreatedWindowsProcess {
            root: Some(RootProcessHandle::new(8usize as RawWindowsHandle)),
            thread: Some(PrimaryThreadHandle::new(9usize as RawWindowsHandle)),
            pid: 7,
        }
    }

    #[test]
    fn duplicate_failure_preserves_the_complete_owner_for_retry() {
        let owner = owner();
        let result = duplicate_job_for_consuming_transition(&owner, |_| {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "duplicate fault",
            ))
        });
        let error = match result {
            Ok(_) => panic!("duplicate failure did not propagate"),
            Err(error) => error,
        };

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(owner.job.is_some());
        assert_eq!(owner.root.raw() as usize, 8);
        assert_eq!(
            owner.pipes.as_ref().unwrap().parent_stdin_write.raw() as usize,
            3
        );
        assert_eq!(
            owner.pipes.as_ref().unwrap().parent_stdout_read.raw() as usize,
            4
        );
        assert_eq!(
            owner.pipes.as_ref().unwrap().parent_stderr_read.raw() as usize,
            6
        );
    }

    #[test]
    fn created_process_finalization_closes_thread_and_stdin_before_birth_capture() {
        let api = FakePipeApi { next: Cell::new(2) };
        let mut pipes = PipedStdio::create(&api).expect("fake pipes");
        let trace = RefCell::new(Vec::new());
        let finalized = finalize_created_process(
            created_process(),
            &mut pipes,
            |thread| {
                assert_eq!(thread.raw() as usize, 9);
                trace.borrow_mut().push("thread");
                Ok(())
            },
            |_| {
                trace.borrow_mut().push("stdin");
                Ok(())
            },
            |_| {
                trace.borrow_mut().push("birth");
                Ok(ProcessBirth::windows(11))
            },
        )
        .expect("finalization succeeds");

        assert_eq!(*trace.borrow(), ["thread", "stdin", "birth"]);
        assert_eq!(finalized.root.raw() as usize, 8);
        assert_eq!(finalized.identity.pid, 7);
        assert_eq!(finalized.identity.birth, ProcessBirth::windows(11));
    }

    #[test]
    fn each_created_process_finalization_failure_stops_at_the_first_error() {
        for failure in ["thread", "stdin", "birth"] {
            let api = FakePipeApi { next: Cell::new(2) };
            let mut pipes = PipedStdio::create(&api).expect("fake pipes");
            let trace = RefCell::new(Vec::new());
            let result = finalize_created_process(
                created_process(),
                &mut pipes,
                |_| {
                    trace.borrow_mut().push("thread");
                    if failure == "thread" {
                        Err(io::Error::other("thread fault"))
                    } else {
                        Ok(())
                    }
                },
                |_| {
                    trace.borrow_mut().push("stdin");
                    if failure == "stdin" {
                        Err(io::Error::other("stdin fault"))
                    } else {
                        Ok(())
                    }
                },
                |_| {
                    trace.borrow_mut().push("birth");
                    if failure == "birth" {
                        Err(io::Error::other("birth fault"))
                    } else {
                        Ok(ProcessBirth::windows(11))
                    }
                },
            );
            let error = match result {
                Ok(_) => panic!("injected finalization fault did not propagate"),
                Err(error) => error,
            };

            assert!(error.to_string().contains(failure));
            let expected = match failure {
                "thread" => &["thread"][..],
                "stdin" => &["thread", "stdin"][..],
                "birth" => &["thread", "stdin", "birth"][..],
                _ => unreachable!(),
            };
            assert_eq!(&*trace.borrow(), expected);
        }
    }

    #[test]
    fn creation_window_sets_exact_child_bits_calls_once_then_clears_and_closes() {
        let api = WindowPipeApi::new();
        let mut pipes = PipedStdio::create(&api).expect("fake pipes");
        let created = run_create_window(&mut pipes, &api, |_| {
            api.trace.borrow_mut().push("create".to_owned());
            Ok(17)
        })
        .expect("creation window succeeds");

        assert_eq!(created.0, 17);
        assert!(created.1.is_ok());
        assert_eq!(
            *api.trace.borrow(),
            [
                "set:1", "set:4", "set:6", "create", "clear:1", "close:1", "clear:4", "close:4",
                "clear:6", "close:6"
            ]
        );
    }

    #[test]
    fn creation_error_remains_primary_while_all_child_cleanup_runs() {
        let api = WindowPipeApi::new();
        api.fail_clear.set(Some(1));
        let mut pipes = PipedStdio::create(&api).expect("fake pipes");
        let error = run_create_window::<()>(&mut pipes, &api, |_| {
            api.trace.borrow_mut().push("create".to_owned());
            Err(io::Error::other("create failed"))
        })
        .expect_err("creation fails");

        assert_eq!(error.to_string(), "create failed");
        assert_eq!(
            &api.trace.borrow()[4..],
            [
                "clear:1", "close:1", "clear:4", "close:4", "clear:6", "close:6"
            ]
        );
    }

    #[test]
    fn successful_creation_surfaces_the_first_cleanup_error() {
        let api = WindowPipeApi::new();
        api.fail_clear.set(Some(4));
        let mut pipes = PipedStdio::create(&api).expect("fake pipes");
        let (created, cleanup) =
            run_create_window(&mut pipes, &api, |_| Ok(17)).expect("created tuple retained");
        assert_eq!(created, 17);
        let error = cleanup.expect_err("cleanup fails");

        assert_eq!(error.to_string(), "clear:4");
        assert_eq!(
            api.trace
                .borrow()
                .iter()
                .filter(|entry| *entry == "clear:6")
                .count(),
            1
        );
        assert_eq!(
            api.trace
                .borrow()
                .iter()
                .filter(|entry| *entry == "close:6")
                .count(),
            1
        );
    }

    #[test]
    fn signaled_process_with_still_active_value_is_terminal() {
        let mapped = map_wait_to_exit(ProcessWait::Signaled, || Ok(259));
        assert_eq!(mapped.expect("exit code is available"), Some(259));
    }

    #[test]
    fn timeout_is_live_without_reading_an_exit_code() {
        let mapped = map_wait_to_exit(ProcessWait::Timeout, || {
            Err(io::Error::other("exit code must not be read"))
        });
        assert_eq!(mapped.expect("wait maps to live"), None);
    }

    #[test]
    fn raw_wait_mapping_separates_failure_from_unexpected_values() {
        assert_eq!(
            map_windows_wait_result(0, io::Error::other("unused")).expect("signaled"),
            ProcessWait::Signaled
        );
        assert_eq!(
            map_windows_wait_result(258, io::Error::other("unused")).expect("timeout"),
            ProcessWait::Timeout
        );
        let failed = map_windows_wait_result(
            u32::MAX,
            io::Error::new(io::ErrorKind::PermissionDenied, "wait failed"),
        )
        .expect_err("WAIT_FAILED uses last error");
        assert_eq!(failed.kind(), io::ErrorKind::PermissionDenied);
        let unexpected = map_windows_wait_result(17, io::Error::other("stale last error"))
            .expect_err("unexpected raw wait is contextual");
        assert_eq!(
            unexpected.to_string(),
            "WaitForSingleObject returned unexpected value 0x00000011"
        );
    }

    #[test]
    fn poll_with_timeout_is_live_without_reading_an_exit_code() {
        let owner = owner();
        let process = FakeProcessControlApi::new([], ProcessWait::Timeout, Ok(99));

        assert_eq!(owner.poll_with(&process).expect("timeout is live"), None);
        assert_eq!(process.wait_calls.get(), 1);
        assert_eq!(process.exit_calls.get(), 0);
    }

    #[test]
    fn wait_with_signaled_process_preserves_the_full_exit_code_bits() {
        let owner = owner();
        let process = FakeProcessControlApi::new(
            [Ok(ProcessWait::Signaled)],
            ProcessWait::Signaled,
            Ok(0xffff_ff80),
        );

        assert_eq!(owner.wait_with(&process).expect("signaled exit"), -128);
        assert_eq!(process.exit_calls.get(), 1);
    }

    #[test]
    fn wait_with_process_error_preserves_owner_state() {
        let owner = owner();
        let process = FakeProcessControlApi::new(
            [Err(io::ErrorKind::PermissionDenied)],
            ProcessWait::Timeout,
            Ok(0),
        );

        let error = owner
            .wait_with(&process)
            .expect_err("wait error propagates");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(owner.job.is_some());
        assert!(!owner.hard_stop_issued);
    }

    #[test]
    fn hard_stop_retries_until_descendants_are_quiescent() {
        let mut owner = owner();
        let jobs = FakeJobApi::new([2, 1, 0], 0);
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0xf0f0_0001));

        assert_eq!(
            owner
                .hard_stop_with(&jobs, &process, Instant::now() + JOB_HARD_STOP_TIMEOUT,)
                .expect("Job reaches zero"),
            i32::from_ne_bytes(0xf0f0_0001u32.to_ne_bytes())
        );
        assert_eq!(jobs.terminate_calls.get(), 1);
        assert_eq!(jobs.accounting_calls.get(), 3);
        assert_eq!(process.wait_calls.get(), 1);
        assert_eq!(process.exit_calls.get(), 1);
        assert!(owner.hard_stop_issued);
    }

    #[test]
    fn hard_stop_retains_members_before_termination_and_waits_for_each_object() {
        let mut owner = owner();
        // 7 is the root: it has its own handle and is never opened as a member.
        let jobs = FakeJobApi::new([1, 0], 0).with_members([7, 4242, 4243]);
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0))
            .with_member_waits([Ok(ProcessWait::Signaled), Ok(ProcessWait::Signaled)]);

        assert_eq!(
            owner
                .hard_stop_with(&jobs, &process, Instant::now() + JOB_HARD_STOP_TIMEOUT,)
                .expect("members signal after the count reaches zero"),
            0
        );
        assert_eq!(*process.opened_members.borrow(), vec![4242, 4243]);
        assert_eq!(process.member_wait_calls.get(), 2);
        assert_eq!(jobs.terminate_calls.get(), 1);
        assert!(owner.hard_stop_issued);
    }

    #[test]
    fn zero_job_accounting_is_not_quiescence_while_a_member_object_is_unsignalled() {
        let mut owner = owner();
        let jobs = FakeJobApi::new([0], 0).with_members([4242]);
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0))
            .with_member_waits([Ok(ProcessWait::Timeout)]);

        let error = owner
            .hard_stop_with(&jobs, &process, Instant::now() + JOB_HARD_STOP_TIMEOUT)
            .expect_err("an unsignalled member refuses quiescence");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(*process.opened_members.borrow(), vec![4242]);
        assert_eq!(jobs.terminate_calls.get(), 1);
        assert!(owner.hard_stop_issued);
    }

    #[test]
    fn hard_stop_times_out_when_active_processes_never_reach_zero() {
        let mut owner = owner();
        let jobs = FakeJobApi::new([], 1);
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0));
        let started = Instant::now();
        let timeout = Duration::from_millis(25);

        let error = owner
            .hard_stop_with(&jobs, &process, started + timeout)
            .expect_err("active Job must time out");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() >= timeout);
        assert_eq!(jobs.terminate_calls.get(), 1);
        assert!(owner.hard_stop_issued);
    }

    #[test]
    fn hard_stop_retry_after_proof_timeout_does_not_terminate_twice() {
        let mut owner = owner();
        let first_jobs = FakeJobApi::new([], 1);
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0));

        owner
            .hard_stop_with(
                &first_jobs,
                &process,
                Instant::now() + Duration::from_millis(1),
            )
            .expect_err("first proof times out");
        let retry_jobs = FakeJobApi::new([0], 0);
        assert_eq!(
            owner
                .hard_stop_with(
                    &retry_jobs,
                    &process,
                    Instant::now() + JOB_HARD_STOP_TIMEOUT,
                )
                .expect("proof retry succeeds"),
            0
        );
        assert_eq!(first_jobs.terminate_calls.get(), 1);
        assert_eq!(retry_jobs.terminate_calls.get(), 0);
    }

    #[test]
    fn failed_termination_leaves_hard_stop_retryable() {
        let mut owner = owner();
        let jobs = FakeJobApi::new([0], 0);
        jobs.terminate_error
            .set(Some(io::ErrorKind::PermissionDenied));
        let process = FakeProcessControlApi::new([], ProcessWait::Signaled, Ok(0));

        let error = owner
            .hard_stop_with(&jobs, &process, Instant::now() + JOB_HARD_STOP_TIMEOUT)
            .expect_err("terminate failure propagates");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(!owner.hard_stop_issued);

        jobs.terminate_error.set(None);
        assert_eq!(
            owner
                .hard_stop_with(&jobs, &process, Instant::now() + JOB_HARD_STOP_TIMEOUT,)
                .expect("retry succeeds"),
            0
        );
        assert_eq!(jobs.terminate_calls.get(), 2);
    }

    #[test]
    fn observe_member_with_preserves_member_not_member_and_errors() {
        let owner = owner();
        let jobs = FakeJobApi::new([], 0);

        assert_eq!(
            owner.observe_member_with(&jobs).expect("member result"),
            JobMembership::Member
        );
        jobs.membership.set(MembershipResult::NotMember);
        assert_eq!(
            owner.observe_member_with(&jobs).expect("not-member result"),
            JobMembership::NotMember
        );
        jobs.membership.set(MembershipResult::Error);
        assert_eq!(
            owner
                .observe_member_with(&jobs)
                .expect_err("error result")
                .kind(),
            io::ErrorKind::Other
        );
        assert!(owner.job.is_some());
    }
}
