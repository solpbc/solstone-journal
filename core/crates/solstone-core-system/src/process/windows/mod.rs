// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Windows atomic Job ownership, plus conservative fallback stubs elsewhere.

#[cfg(all(not(unix), not(windows)))]
use std::fmt;
#[cfg(all(not(unix), not(windows)))]
use std::io;
#[cfg(all(not(unix), not(windows)))]
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Output};
#[cfg(all(not(unix), not(windows)))]
use std::time::{Duration, Instant};

#[cfg(all(not(unix), not(windows)))]
use super::{
    BoxedTerminateFn, CommandLaunchRequest, DescendantObservationFailure,
    DescendantTerminationOutcome, Disposition, HostedLaunchProvenance, LaunchError,
    LaunchedProcessIdentity, ManagedLaunchRequest, SignalKind, SpawnError, SpawnOptions,
    TerminationError, TerminationOutcome, require_managed_process_capability,
};
#[cfg(not(unix))]
use super::{
    InspectResult, InstanceCensus, InstanceVerdict, ProcessInstance, ProcessInstanceSource,
    SystemProcessInstanceSource,
};

#[cfg(any(windows, test))]
mod bounded;
#[cfg(windows)]
mod bounded_cleanup;
#[cfg(any(windows, test))]
mod command_line;
#[cfg(any(windows, test))]
mod environment;
#[cfg(windows)]
pub use environment::launch_only_environment_names;

/// Keep this process's standard handles out of every child it starts next.
///
/// A process whose own output is read to its end by a parent (Velopack reads
/// its hook's output) must not hand those pipes to a longer-lived child: the
/// parent would wait on a process it never started. A missing or invalid
/// handle only makes the call fail, which leaves nothing to inherit anyway.
#[cfg(windows)]
pub fn stop_standard_handle_inheritance() {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
    for handle in [
        std::io::stdin().as_raw_handle(),
        std::io::stdout().as_raw_handle(),
        std::io::stderr().as_raw_handle(),
    ] {
        #[allow(unsafe_code)]
        // SAFETY: clears one flag on this process's own standard handle; the
        // call reads no caller memory.
        unsafe {
            SetHandleInformation(handle.cast(), HANDLE_FLAG_INHERIT, 0);
        }
    }
}
#[cfg(windows)]
mod forward;
#[cfg(any(windows, test))]
mod handle;
#[cfg(any(windows, test))]
mod identity;
#[cfg(any(windows, test))]
mod job;
#[cfg(any(windows, test))]
mod job_process;
#[cfg(windows)]
pub use forward::{
    forward_windows_installed_task, forward_windows_native_command, watch_windows_session_end,
    windows_session_end_requested,
};
#[cfg(windows)]
mod launch_control;
#[cfg(windows)]
mod launch_diagnostics;
#[cfg(windows)]
mod launch_io;
#[cfg(windows)]
mod launch_pipe;
#[cfg(any(windows, test))]
mod launch_spec;
#[cfg(windows)]
pub use launch_control::{
    AdmittedInstalledTaskLaunch, AdmittedWindowsLaunch, InstalledTaskLaunchRequest,
    receive_windows_installed_task_launch, receive_windows_launch,
};
#[cfg(windows)]
mod command;
#[cfg(windows)]
mod managed;
#[cfg(all(windows, test))]
pub(crate) use managed::format_log_line;
#[cfg(any(windows, test))]
mod path_list;
#[cfg(any(windows, test))]
mod pipes;
mod provider;
#[cfg(any(windows, test))]
mod resolve;
#[cfg(any(windows, test))]
mod startup_info;
#[cfg(any(windows, test))]
mod user_path;
#[cfg(windows)]
pub use bounded::{
    BoundedHelperBudget, BoundedHelperError, BoundedHelperOutput, BoundedHelperRequest,
    BoundedHelperResourceLimits, BoundedHelperResources, BoundedStdoutSink, CaptureError,
    copy_bounded_stream, run_bounded_helper,
};
#[cfg(windows)]
pub use bounded_cleanup::{
    BoundedHelperCleanup, BoundedHelperFailure, HelperAdmissionStatus, HelperCleanupStatus,
    observe_bounded_helper_admission, observe_windows_launch_cleanup,
    retry_bounded_helper_admission_until, retry_windows_launch_cleanup_until,
};
#[cfg(windows)]
pub use managed::{
    LaunchAuthority, ManagedProcess, apply_parent_death_kill, launch, launch_command,
    launch_command_hosted, launch_generation_child, launch_managed, launch_managed_hosted,
    launch_managed_request, launch_managed_with, launch_with, signal_exact_instance, terminate,
    terminate_descendants_exact, terminate_exact_instance,
};
#[cfg(windows)]
pub use provider::launch_independent_provider;
pub use provider::{
    IndependentProviderError, IndependentProviderRequest, IndependentProviderResourceLimits,
};

#[cfg(windows)]
pub(crate) use identity::current_windows_process_instance;
#[cfg(all(windows, feature = "test-hooks"))]
pub use identity::windows_filetime_value_from_raw_for_test;

#[cfg(all(windows, feature = "test-hooks"))]
pub fn windows_launch_environment_preparation_receipt_for_test() -> Result<(), String> {
    use std::cmp::Ordering;
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    use environment::{
        SystemInheritedWindowsEnvironment, SystemWindowsOrdinalCompare, SystemWindowsWideEncoder,
        WindowsOrdinalCompare, WindowsWideEncoder, prepare_environment,
    };

    let lone_surrogate = OsString::from_wide(&[0xd800]);
    let encoder = SystemWindowsWideEncoder;
    let encoded = encoder
        .encode_wide(lone_surrogate.as_os_str())
        .map_err(|error| error.to_string())?;
    if encoded != [0xd800] {
        return Err("production OsString encoding did not preserve a lone surrogate".to_owned());
    }

    let ordinal = SystemWindowsOrdinalCompare;
    let upper = "\u{00c5}ngstr\u{00f6}m".encode_utf16().collect::<Vec<_>>();
    let lower = "\u{00e5}ngstr\u{00f6}m".encode_utf16().collect::<Vec<_>>();
    if ordinal
        .compare_ignore_case(&upper, &lower)
        .map_err(|error| error.to_string())?
        != Ordering::Equal
    {
        return Err("CompareStringOrdinal did not fold a non-ASCII case pair".to_owned());
    }

    let key = OsString::from("SOLSTONE_LONE_SURROGATE_RECEIPT");
    let key_wide = key.encode_wide().collect::<Vec<_>>();
    let mut overrides = BTreeMap::new();
    overrides.insert(key, lone_surrogate);
    let plan = prepare_environment(
        &overrides,
        &ordinal,
        &SystemInheritedWindowsEnvironment,
        &encoder,
    )
    .map_err(|error| error.to_string())?;
    let mut expected = key_wide;
    expected.extend([b'=' as u16, 0xd800, 0]);
    if !plan
        .block
        .windows(expected.len())
        .any(|window| window == expected)
    {
        return Err("production environment block lost the lone surrogate override".to_owned());
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
pub fn windows_launch_path_preparation_receipt_for_test() -> Result<(), String> {
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStrExt;

    use environment::{
        SystemInheritedWindowsEnvironment, SystemWindowsOrdinalCompare, SystemWindowsWideEncoder,
    };
    use launch_spec::{WindowsLaunchAdapters, prepare_windows_launch_spec};
    use resolve::{
        SystemWindowsCandidateProbe, SystemWindowsDirectoryLookup, WindowsCandidateProbe,
    };
    use user_path::{SystemWindowsFullPathName, WindowsFullPathName, get_long_path};

    let split = path_list::split_windows_paths(
        &r#"C:\one;"C:\two;three";C:\four"#.encode_utf16().collect::<Vec<_>>(),
    );
    let expected_split = [r"C:\one", r"C:\two;three", r"C:\four"]
        .map(|value| value.encode_utf16().collect::<Vec<_>>());
    if split != expected_split {
        return Err("production Windows PATH parser mishandled a quoted semicolon".to_owned());
    }

    let full_path = SystemWindowsFullPathName;
    let long_relative = format!("{}tool.exe", r"segment\".repeat(40));
    let terminated = long_relative
        .encode_utf16()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let expanded = full_path
        .get_full_path_name(&terminated)
        .map_err(|error| error.to_string())?;
    if expanded.len() <= 260 {
        return Err("GetFullPathNameW receipt did not exercise buffer growth".to_owned());
    }
    let user_path =
        get_long_path(terminated, false, &full_path).map_err(|error| error.to_string())?;
    let verbatim_prefix = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];
    if !user_path.starts_with(&verbatim_prefix) {
        return Err("long Windows user path did not receive a verbatim prefix".to_owned());
    }

    let current_exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let current_exe_wide = current_exe
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let probe = SystemWindowsCandidateProbe;
    if !probe
        .program_exists(&current_exe_wide)
        .map_err(|error| error.to_string())?
    {
        return Err("GetFileAttributesW did not observe the running executable".to_owned());
    }
    let missing = current_exe.with_extension(format!("u2-missing-{}", std::process::id()));
    let missing_wide = missing
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    if probe
        .program_exists(&missing_wide)
        .map_err(|error| error.to_string())?
    {
        return Err("GetFileAttributesW receipt's absent control unexpectedly exists".to_owned());
    }

    let adapters = WindowsLaunchAdapters {
        probe: &probe,
        directories: &SystemWindowsDirectoryLookup,
        ordinal: &SystemWindowsOrdinalCompare,
        inherited_environment: &SystemInheritedWindowsEnvironment,
        wide_encoder: &SystemWindowsWideEncoder,
    };
    let command = vec!["cmd".to_owned(), "quoted argument".to_owned()];
    let spec = prepare_windows_launch_spec(
        &command,
        &BTreeMap::<OsString, OsString>::new(),
        &adapters,
        &full_path,
    )
    .map_err(|error| error.to_string())?;
    if spec.application_name().units().last() != Some(&0)
        || spec.application_name().units_len() < "cmd.exe\0".encode_utf16().count()
        || spec.command_line().units().last() != Some(&0)
        || !spec.environment().units().ends_with(&[0, 0])
    {
        return Err(
            "production PATH resolution did not return complete owned launch buffers".to_owned(),
        );
    }
    Ok(())
}

#[cfg(all(windows, feature = "test-hooks"))]
pub fn windows_job_process_no_inheritance_premise_for_test() -> Result<(), String> {
    job_process::windows_job_process_no_inheritance_premise_for_test()
}

#[cfg(all(windows, feature = "test-hooks"))]
pub fn windows_job_process_owner_receipt_for_test() -> Result<(), String> {
    job_process::windows_job_process_owner_receipt_for_test()
}

#[cfg(all(windows, feature = "test-hooks"))]
pub fn windows_job_duplicate_handle_negative_control_for_test() -> Result<(), String> {
    job_process::windows_job_duplicate_handle_negative_control_for_test()
}

#[cfg(not(unix))]
impl ProcessInstanceSource for SystemProcessInstanceSource {
    fn inspect(&self, _pid: u32) -> InspectResult {
        #[cfg(target_os = "ios")]
        {
            return InspectResult::Unverifiable;
        }
        #[cfg(not(target_os = "ios"))]
        InspectResult::Unverifiable
    }

    fn census(&self) -> InstanceCensus {
        #[cfg(target_os = "ios")]
        {
            return InstanceCensus::Incomplete(Vec::new());
        }
        #[cfg(not(target_os = "ios"))]
        InstanceCensus::Incomplete(Vec::new())
    }

    fn observe(&self, expected: &ProcessInstance) -> InstanceVerdict {
        #[cfg(windows)]
        {
            identity::verdict_from_windows_probe(
                expected,
                identity::sample_windows_process_with(
                    &identity::SystemWindowsProcessApi,
                    expected.pid,
                ),
            )
        }
        #[cfg(not(windows))]
        {
            let _ = expected;
            InstanceVerdict::Unverifiable
        }
    }
}

/// Platforms other than Windows retain the fail-closed no-owned-process stub.
#[cfg(all(not(unix), not(windows)))]
mod unavailable {
    use super::*;

    /// No owned process can exist until this target supplies a birth-bound
    /// containment primitive.
    #[cfg(not(unix))]
    pub enum ManagedProcess {}

    #[cfg(not(unix))]
    impl ManagedProcess {
        pub fn spawn(_cmd: Vec<String>, _options: SpawnOptions) -> Result<Self, SpawnError> {
            require_managed_process_capability()
                .map_err(|needed| SpawnError::CapabilityUnavailable { needed })?;
            unreachable!("non-Unix managed-process capability unexpectedly available")
        }

        pub fn spawn_exact(_cmd: Vec<String>, _options: SpawnOptions) -> Result<Self, SpawnError> {
            require_managed_process_capability()
                .map_err(|needed| SpawnError::CapabilityUnavailable { needed })?;
            unreachable!("non-Unix managed-process capability unexpectedly available")
        }

        pub fn pid(&self) -> u32 {
            match *self {}
        }

        pub fn pgid(&self) -> io::Result<i32> {
            match *self {}
        }

        pub fn name(&self) -> &str {
            match *self {}
        }

        pub fn cmd(&self) -> &[String] {
            match *self {}
        }

        pub fn poll(&mut self) -> io::Result<Option<i32>> {
            match *self {}
        }

        pub fn wait(&mut self) -> io::Result<i32> {
            match *self {}
        }

        pub fn terminate(
            &mut self,
            _timeout: Duration,
        ) -> Result<TerminationOutcome, TerminationError> {
            match *self {}
        }

        pub fn terminate_exact(
            &mut self,
            _timeout: Duration,
        ) -> Result<TerminationOutcome, TerminationError> {
            match *self {}
        }

        pub fn terminate_exact_until(
            &mut self,
            _deadline: Instant,
        ) -> Result<TerminationOutcome, TerminationError> {
            match *self {}
        }

        pub fn detach_after_bounded_shutdown(&mut self) {
            match *self {}
        }

        pub fn signal_exact(&mut self, _signal: SignalKind) -> Result<(), TerminationError> {
            match *self {}
        }

        pub fn log_path(&self) -> std::path::PathBuf {
            match *self {}
        }

        pub fn cleanup(&mut self) {
            match *self {}
        }

        pub fn cleanup_until(&mut self, _deadline: Instant) -> bool {
            match *self {}
        }
    }

    #[cfg(not(unix))]
    pub enum LaunchAuthority {}

    #[cfg(not(unix))]
    impl fmt::Debug for LaunchAuthority {
        fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            match *self {}
        }
    }

    #[cfg(not(unix))]
    impl LaunchAuthority {
        pub fn process_instance(&self) -> Option<crate::process::ProcessInstance> {
            match *self {}
        }

        pub fn pid(&self) -> u32 {
            match *self {}
        }

        pub fn disposition(&self) -> &Disposition {
            match *self {}
        }

        pub fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
            match *self {}
        }

        pub fn bind_exact_identity(
            &mut self,
            _identity: LaunchedProcessIdentity,
        ) -> Result<(), LaunchError> {
            match *self {}
        }

        pub fn poll(&mut self) -> io::Result<Option<i32>> {
            match *self {}
        }

        pub fn wait(&mut self) -> io::Result<i32> {
            match *self {}
        }

        pub fn terminate(&mut self, _timeout: Duration) -> Result<(), LaunchError> {
            match *self {}
        }

        pub fn terminate_exact(&mut self, _timeout: Duration) -> Result<(), LaunchError> {
            match *self {}
        }

        pub(crate) fn terminate_exact_until(
            &mut self,
            _deadline: Instant,
        ) -> Result<(), LaunchError> {
            match *self {}
        }

        pub fn take_stdin(&mut self) -> Option<ChildStdin> {
            match *self {}
        }

        pub fn take_stdout(&mut self) -> Option<ChildStdout> {
            match *self {}
        }

        pub fn take_stderr(&mut self) -> Option<ChildStderr> {
            match *self {}
        }

        pub fn wait_with_output(self) -> Result<Output, LaunchError> {
            match self {}
        }

        pub fn cleanup(&mut self) {
            match *self {}
        }

        pub fn relinquish_explicitly_unowned(self) -> Result<(), LaunchError> {
            match self {}
        }

        pub fn into_managed(self) -> Result<ManagedProcess, LaunchError> {
            match self {}
        }

        pub(crate) fn cleanup_until(&mut self, _deadline: Instant) -> bool {
            match *self {}
        }

        pub(crate) fn detach_after_bounded_shutdown(&mut self) {
            match *self {}
        }

        pub(crate) fn is_quiescent(&self) -> io::Result<bool> {
            match *self {}
        }
    }

    #[cfg(not(unix))]
    pub fn launch<F>(
        _disposition: Disposition,
        _spawn: F,
        _terminate_fn: BoxedTerminateFn,
    ) -> Result<LaunchAuthority, LaunchError>
    where
        F: FnOnce() -> io::Result<Child>,
    {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_managed<F>(
        _disposition: Disposition,
        _spawn: F,
    ) -> Result<LaunchAuthority, LaunchError>
    where
        F: FnOnce() -> Result<ManagedProcess, SpawnError>,
    {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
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
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_managed_with<F, Cap>(
        _disposition: Disposition,
        _spawn: F,
        _capability: Cap,
    ) -> Result<LaunchAuthority, LaunchError>
    where
        F: FnOnce() -> Result<ManagedProcess, SpawnError>,
        Cap: FnOnce(&Disposition) -> Result<(), LaunchError>,
    {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_command(
        _disposition: Disposition,
        _request: CommandLaunchRequest,
        _terminate_fn: BoxedTerminateFn,
    ) -> Result<LaunchAuthority, LaunchError> {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_command_hosted(
        _disposition: Disposition,
        _request: CommandLaunchRequest,
        _provenance: HostedLaunchProvenance,
        _terminate_fn: BoxedTerminateFn,
    ) -> Result<LaunchAuthority, LaunchError> {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_managed_request(
        _disposition: Disposition,
        _request: ManagedLaunchRequest,
    ) -> Result<LaunchAuthority, LaunchError> {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_managed_hosted(
        _disposition: Disposition,
        _request: ManagedLaunchRequest,
        _provenance: HostedLaunchProvenance,
    ) -> Result<LaunchAuthority, LaunchError> {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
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

    #[cfg(not(unix))]
    pub fn terminate(
        _child: &mut Child,
        _timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError> {
        Err(TerminationError::DescendantCoverageUnavailable)
    }

    #[cfg(not(unix))]
    pub fn terminate_exact_instance(
        _child: &mut Child,
        _expected: ProcessInstance,
        _timeout: Duration,
        _source: &dyn ProcessInstanceSource,
    ) -> Result<TerminationOutcome, TerminationError> {
        Err(TerminationError::DescendantCoverageUnavailable)
    }

    #[cfg(not(unix))]
    pub fn signal_exact_instance(
        _expected: ProcessInstance,
        _signal: SignalKind,
        _source: &dyn ProcessInstanceSource,
    ) -> Result<(), TerminationError> {
        Err(TerminationError::DescendantCoverageUnavailable)
    }

    #[cfg(not(unix))]
    pub fn launch_managed_generation_child(
        _disposition: Disposition,
        _journal: &std::path::Path,
        _launch_id: String,
        _request: ManagedLaunchRequest,
    ) -> Result<LaunchAuthority, LaunchError> {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn launch_generation_child<F>(
        _disposition: Disposition,
        _journal: &std::path::Path,
        _launch_id: String,
        _spawn: F,
        _terminate_fn: BoxedTerminateFn,
    ) -> Result<LaunchAuthority, LaunchError>
    where
        F: FnOnce() -> io::Result<Child>,
    {
        require_managed_process_capability()
            .map_err(|needed| LaunchError::CapabilityUnavailable { needed })?;
        unreachable!("non-Unix managed-process capability unexpectedly available")
    }

    #[cfg(not(unix))]
    pub fn apply_parent_death_kill(_command: &mut Command) {}
}

#[cfg(all(not(unix), not(windows)))]
pub use unavailable::{
    LaunchAuthority, ManagedProcess, apply_parent_death_kill, launch, launch_command,
    launch_command_hosted, launch_generation_child, launch_managed,
    launch_managed_generation_child, launch_managed_hosted, launch_managed_request,
    launch_managed_with, launch_with, signal_exact_instance, terminate,
    terminate_descendants_exact, terminate_exact_instance,
};

#[cfg(all(windows, feature = "test-hooks"))]
pub use bounded_cleanup::{
    HelperCleanupObservationFault, run_bounded_helper_with_observation_fault_for_test,
};
