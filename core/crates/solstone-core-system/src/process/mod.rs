// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod common;
mod events;
mod launch_context;
mod log;
pub use launch_context::ChildLaunchContext;
#[cfg(windows)]
pub use launch_context::{ReadFileGrant, ReadFileGrantKind};
mod observation;
#[cfg(unix)]
#[path = "unix/mod.rs"]
mod platform;
#[cfg(not(unix))]
#[path = "windows/mod.rs"]
mod platform;
mod restart;
#[cfg(unix)]
#[path = "windows/mod.rs"]
pub(crate) mod windows_types;
#[cfg(unix)]
pub use windows_types::{
    IndependentProviderError, IndependentProviderRequest, IndependentProviderResourceLimits,
};

#[cfg(unix)]
use std::process::ExitStatus;

pub use common::CensusRow;
pub(crate) use common::TerminationEvidence;
#[cfg(all(unix, any(test, feature = "test-hooks")))]
pub(crate) use common::hosted_admission_test_fault;
pub(crate) use common::parse_linux_boot_id;
#[cfg(not(windows))]
pub(crate) use common::require_managed_process_capability;
#[cfg(windows)]
pub(crate) use common::windows_filetime_epoch_seconds;
pub use common::{
    BoxedTerminateFn, CAP_TERMINATION_TIMEOUT, CommandLaunchRequest, DRAIN_JOIN_TIMEOUT,
    Descendant, DescendantObservationFailure, DescendantTerminationOutcome, Disposition,
    ExecutionState, HostedLaunchProvenance, InspectResult, InstanceCensus, InstanceVerdict,
    KILL_REAP_GRACE, LaunchError, LaunchedProcessIdentity, ManagedLaunchRequest, ProcessBirth,
    ProcessInstance, ProcessInstanceSource, ProcessOwner, ProcessTreeSnapshot,
    SERVICE_SHUTDOWN_TIMEOUT, SESSION_END_DRAIN_TIMEOUT, SignalKind, SpawnError, SpawnOptions,
    SystemProcessInstanceSource, TASK_QUEUE_SHUTDOWN_TIMEOUT, TableBirth, TerminationError,
    TerminationOutcome,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use common::{
    HostedAdmissionTestFault, closer_skip_test_fault, retirement_skip_test_fault,
    set_closer_skip_test_fault, set_hosted_admission_test_fault, set_retirement_skip_test_fault,
};
pub use events::{OutputStream, ProcessEvent, ProcessEventSink};
pub use log::DailyLogWriter;
pub use observation::{ProcessObservation, ProcessObservationTuple, classify_process_observation};
#[cfg(unix)]
pub(crate) use platform::GenerationChildError;
#[cfg(windows)]
pub(crate) use platform::current_windows_process_instance;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use platform::exact_descendant_tree;
#[cfg(target_os = "linux")]
pub(crate) use platform::hold_while_instance_live;
#[cfg(unix)]
pub(crate) use platform::launch_managed_generation_child;
#[cfg(target_os = "macos")]
pub(crate) use platform::macos_sweep_table;
#[cfg(unix)]
pub use platform::remove_launch_only_environment;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use platform::signal_pid;
#[cfg(windows)]
pub use platform::{
    AdmittedInstalledTaskLaunch, AdmittedWindowsLaunch, InstalledTaskLaunchRequest,
    forward_windows_installed_task, forward_windows_native_command, launch_only_environment_names,
    receive_windows_installed_task_launch, receive_windows_launch,
    stop_standard_handle_inheritance, watch_windows_session_end, windows_session_end_requested,
};
#[cfg(windows)]
pub use platform::{
    BoundedHelperBudget, BoundedHelperCleanup, BoundedHelperError, BoundedHelperFailure,
    BoundedHelperOutput, BoundedHelperRequest, BoundedHelperResourceLimits, BoundedHelperResources,
    BoundedStdoutSink, CaptureError, HelperAdmissionStatus, HelperCleanupStatus,
    copy_bounded_stream, observe_bounded_helper_admission, observe_windows_launch_cleanup,
    retry_bounded_helper_admission_until, retry_windows_launch_cleanup_until, run_bounded_helper,
};
#[cfg(windows)]
pub use platform::{
    IndependentProviderError, IndependentProviderRequest, IndependentProviderResourceLimits,
    launch_independent_provider,
};
pub use platform::{
    LaunchAuthority, ManagedProcess, apply_parent_death_kill, launch, launch_command,
    launch_command_hosted, launch_generation_child, launch_managed, launch_managed_hosted,
    launch_managed_request, launch_managed_with, launch_with, signal_exact_instance, terminate,
    terminate_descendants_exact, terminate_exact_instance,
};
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "android"
))]
pub use platform::{process_owner, process_table_birth};
#[cfg(all(windows, feature = "test-hooks"))]
pub use platform::{
    windows_filetime_value_from_raw_for_test,
    windows_job_duplicate_handle_negative_control_for_test,
    windows_job_process_no_inheritance_premise_for_test,
    windows_job_process_owner_receipt_for_test,
    windows_launch_environment_preparation_receipt_for_test,
    windows_launch_path_preparation_receipt_for_test,
};
pub use restart::{
    EXIT_EMPTY, EXIT_TEMPFAIL, HEALTHY_UPTIME_THRESHOLD, RestartPolicy, STRUGGLING_THRESHOLD,
    TEMPFAIL_DELAY, describe_exit, exit_status_for_code,
};

/// Match Python `Popen.returncode`: normal exits are non-negative and signals
/// are represented by their negative signal number.
#[cfg(unix)]
pub(crate) fn signal_aware_exit_code(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    use std::os::unix::process::ExitStatusExt;

    -status.signal().unwrap_or(0)
}

#[cfg(all(windows, feature = "test-hooks"))]
pub use platform::{
    HelperCleanupObservationFault, run_bounded_helper_with_observation_fault_for_test,
};

/// This process's own birth-bound identity, on every supported platform.
///
/// [`ProcessInstanceSource::inspect`] is a by-PID reader and it is Unix-only:
/// [`InspectResult::Present`] carries `uid`, `ppid` and `pgid`, none of which
/// Windows can answer honestly, so the Windows implementation returns
/// `Unverifiable` for every PID. A caller that needs only *its own* instance —
/// to write an owner record beside a lease, say — must not read that as "this
/// platform has no process identity": Windows does have one, the creation
/// FILETIME the same source already uses to `observe`, and this is the way to
/// ask for it.
pub fn current_process_identity() -> Option<ProcessInstance> {
    #[cfg(windows)]
    {
        current_windows_process_instance().ok()
    }
    #[cfg(not(windows))]
    {
        match SystemProcessInstanceSource.inspect(std::process::id()) {
            InspectResult::Present { instance, .. } => Some(instance),
            InspectResult::Absent | InspectResult::Unverifiable => None,
        }
    }
}

#[cfg(test)]
mod current_process_identity_tests {
    use super::*;

    /// Windows carried an unported `inspect` that made every by-PID read
    /// `Unverifiable`, so an owner record built from it was silently never
    /// written and a contended lease could only say `owner_details=unavailable`.
    /// This asserts the platform can name its own live process.
    #[test]
    fn current_process_identity_names_this_live_process() {
        let instance = current_process_identity().expect("this platform can name its own process");
        assert_eq!(instance.pid, std::process::id());
        assert!(instance.birth.is_verifiable());
        assert!(matches!(
            SystemProcessInstanceSource.observe(&instance),
            InstanceVerdict::SameLive { .. }
        ));
    }
}

/// The supervisor's log prefix is read back by the operational-log parser.
/// One test, through whichever platform writer this target compiles.
#[cfg(all(test, any(unix, windows)))]
mod log_line_tests {
    use super::OutputStream;
    use super::platform::format_log_line;
    use crate::operational_log_parse::parse_health_log_row;

    /// True when `raw` holds `.ddd` then a `+hh:mm` or `-hh:mm` offset.
    fn has_millis_and_offset(raw: &str) -> bool {
        let bytes = raw.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            bytes
                .get(range)
                .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
        };
        (0..bytes.len()).any(|start| {
            bytes[start] == b'.'
                && digits(start + 1..start + 4)
                && matches!(bytes.get(start + 4), Some(b'+' | b'-'))
                && digits(start + 5..start + 7)
                && bytes.get(start + 7) == Some(&b':')
                && digits(start + 8..start + 10)
        })
    }

    #[test]
    fn a_supervised_line_round_trips_through_the_log_parser() {
        let line = format_log_line("spl", OutputStream::Stderr, "spl service: connected");
        let row = parse_health_log_row(&line).expect("the parser reads the line");
        assert_eq!(row.service, "spl");
        assert_eq!(row.stream, "stderr");
        assert_eq!(row.message, "spl service: connected");
        assert!(
            has_millis_and_offset(&row.raw),
            "the stamp carries milliseconds and a UTC offset: {}",
            row.raw
        );
    }
}
