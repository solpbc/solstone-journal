// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded launch probe for the sibling VAD helper.

use std::io;
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::{Command, Stdio};
#[cfg(not(windows))]
use std::thread;
use std::time::Duration;
#[cfg(not(windows))]
use std::time::Instant;

use serde_json::Value;
#[cfg(not(windows))]
use solstone_core_system::process::{Disposition, LaunchError, launch};
use solstone_core_system_health::{
    BoundedStderr, classify_loader_failure, read_bounded_stderr,
    sanitize_os_bytes_for_terminal_bounded, unresolved_library,
};

use crate::audio::vad_binary_candidate_from_in;

const ERROR_SCHEMA: &str = "solstone-vad-error-v1";
const MALFORMED_REQUEST: &str = "malformed-request";
#[cfg(not(windows))]
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Closed-stdin probe budget. Measured 2026-08-23 on this host:
/// source-checkout max 1.203ms, installed-package max 1.809ms (14 timed runs,
/// both exit 64 + solstone-vad-error-v1 malformed-request, no loader override).
/// `clamp(max * 4, 1s, 10s)` => 1s.
#[cfg(not(windows))]
pub const VAD_RUNTIME_PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// Distinct launch outcomes for the VAD helper. None of these is a missing
/// provider, missing model, or unready Parakeet server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VadRuntimeStatus {
    Ready,
    Missing {
        path: PathBuf,
    },
    Loader {
        path: PathBuf,
        library: String,
        stderr: String,
    },
    Timeout {
        path: PathBuf,
        timeout: Duration,
        pid: u32,
    },
    Spawn {
        path: PathBuf,
        cause: String,
    },
    Contract {
        path: PathBuf,
        exit_code: Option<i32>,
        stderr: String,
    },
    /// The helper path could not be resolved (no executable, or no parent directory).
    Unresolved {
        cause: String,
    },
}

/// Probe using transcription's resolver from an executable path.
pub fn probe_from_executable(
    current_executable: Result<PathBuf, io::Error>,
    timeout: Duration,
) -> VadRuntimeStatus {
    probe_from_executable_in(current_executable, timeout, solstone_core_cli_copy::ENGLISH)
}

pub fn probe_from_executable_in(
    current_executable: Result<PathBuf, io::Error>,
    timeout: Duration,
    locale: &str,
) -> VadRuntimeStatus {
    match vad_binary_candidate_from_in(current_executable, |name| std::env::var(name).ok(), locale)
    {
        Ok(path) => probe_vad_runtime_in(&path, timeout, locale),
        Err(error) => VadRuntimeStatus::Unresolved {
            cause: error.render(locale),
        },
    }
}

/// Run the closed-stdin launch probe against one helper path.
pub fn probe_vad_runtime(binary: &Path, timeout: Duration) -> VadRuntimeStatus {
    probe_vad_runtime_in(binary, timeout, solstone_core_cli_copy::ENGLISH)
}

#[cfg(not(windows))]
pub fn probe_vad_runtime_in(binary: &Path, timeout: Duration, _locale: &str) -> VadRuntimeStatus {
    let path = binary.to_path_buf();
    if !binary.is_file() {
        return VadRuntimeStatus::Missing { path };
    }
    let mut authority = match launch(
        Disposition::IndependentBoundedHelper { timeout },
        || {
            Command::new(binary)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
        },
        Box::new(|child, _timeout| child.kill().map_err(LaunchError::Terminate)),
    ) {
        Ok(authority) => authority,
        Err(error) => {
            return VadRuntimeStatus::Spawn {
                path,
                cause: error.to_string(),
            };
        }
    };
    let pid = authority.pid();
    let stderr_reader = authority
        .take_stderr()
        .map(|pipe| thread::spawn(move || read_bounded_stderr(pipe)));
    let stdout_reader = authority
        .take_stdout()
        .map(|pipe| thread::spawn(move || read_bounded_stderr(pipe)));
    let start = Instant::now();
    let poll_code = loop {
        match authority.poll() {
            Ok(Some(code)) => break Some(code),
            Ok(None) if start.elapsed() >= timeout => {
                let _ = authority.terminate(timeout);
                drop(join_bounded(stderr_reader));
                drop(join_bounded(stdout_reader));
                return VadRuntimeStatus::Timeout { path, timeout, pid };
            }
            Ok(None) => thread::sleep(POLL_INTERVAL),
            Err(error) => {
                drop(join_bounded(stderr_reader));
                drop(join_bounded(stdout_reader));
                return VadRuntimeStatus::Spawn {
                    path,
                    cause: error.to_string(),
                };
            }
        }
    };
    let stderr = join_bounded(stderr_reader);
    let stdout = join_bounded(stdout_reader);
    let (exit_code, signal) = split_poll_code(poll_code);
    classify_finished(path, exit_code, signal, stdout, stderr)
}

/// Per-variant repair guidance. Distinct from Parakeet and speakers-analyze copy.
pub fn vad_runtime_repair_for(status: &VadRuntimeStatus) -> Option<&'static str> {
    match status {
        VadRuntimeStatus::Ready => None,
        VadRuntimeStatus::Missing { .. }
        | VadRuntimeStatus::Loader { .. }
        | VadRuntimeStatus::Spawn { .. }
        | VadRuntimeStatus::Contract { .. }
        | VadRuntimeStatus::Unresolved { .. } => Some(concat!(
            reinstall_repair!(),
            ", then rerun solstone journal doctor"
        )),
        VadRuntimeStatus::Timeout { .. } => Some(concat!(
            "restart ",
            the_journal!(),
            ", then rerun solstone journal doctor; if it still times out, ",
            reinstall_repair!()
        )),
    }
}

pub fn repair_in(status: &VadRuntimeStatus, locale: &str) -> Option<String> {
    match (status, cfg!(target_os = "macos")) {
        (VadRuntimeStatus::Ready, _) => None,
        (VadRuntimeStatus::Timeout { .. }, true) => Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.doctor.vad.repair.restart.app",
            &[],
        )),
        (VadRuntimeStatus::Timeout { .. }, false) => Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.doctor.vad.repair.restart",
            &[],
        )),
        (_, true) => Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.doctor.vad.repair.install.app",
            &[],
        )),
        (_, false) => Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.doctor.vad.repair.install",
            &[],
        )),
    }
}

pub fn status_detail(status: &VadRuntimeStatus) -> String {
    status_detail_in(status, solstone_core_cli_copy::ENGLISH)
}

pub fn status_detail_in(status: &VadRuntimeStatus, locale: &str) -> String {
    match status {
        VadRuntimeStatus::Ready => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.doctor.vad.ready", &[])
        }
        VadRuntimeStatus::Missing { path } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.missing",
            [("path", &path.display())],
        ),
        VadRuntimeStatus::Loader { library, .. } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.loader",
            [("library", &library)],
        ),
        VadRuntimeStatus::Timeout { timeout, .. } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.timeout",
            [("timeout", &(format!("{:?}", timeout)))],
        ),
        VadRuntimeStatus::Spawn { cause, .. } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.spawn",
            [("cause", &cause)],
        ),
        VadRuntimeStatus::Contract {
            exit_code, stderr, ..
        } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.contract",
            [
                ("exit_code", &(format!("{:?}", exit_code))),
                ("stderr", &stderr),
            ],
        ),
        VadRuntimeStatus::Unresolved { cause } => solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.doctor.vad.unresolved",
            [("cause", &cause)],
        ),
    }
}

fn classify_finished(
    path: PathBuf,
    exit_code: Option<i32>,
    signal: Option<i32>,
    stdout: BoundedStderr,
    stderr: BoundedStderr,
) -> VadRuntimeStatus {
    if closed_stdin_usage_contract(exit_code, &stdout.bytes, &stderr.bytes) {
        return VadRuntimeStatus::Ready;
    }
    let named = stderr
        .loader_library
        .clone()
        .or_else(|| stdout.loader_library.clone())
        .or_else(|| unresolved_library(&stderr.bytes))
        .or_else(|| unresolved_library(&stdout.bytes));
    if let Some(library) = classify_loader_failure(exit_code, signal, named.as_deref()) {
        return VadRuntimeStatus::Loader {
            path,
            library,
            stderr: sanitize_os_bytes_for_terminal_bounded(&stderr.bytes),
        };
    }
    VadRuntimeStatus::Contract {
        path,
        exit_code,
        stderr: sanitize_os_bytes_for_terminal_bounded(&stderr.bytes),
    }
}

fn closed_stdin_usage_contract(exit_code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> bool {
    exit_code == Some(64)
        && (reports_malformed_request(stderr) || reports_malformed_request(stdout))
}

fn reports_malformed_request(bytes: &[u8]) -> bool {
    let text = std::str::from_utf8(bytes).unwrap_or("");
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value.get("schema").and_then(Value::as_str) == Some(ERROR_SCHEMA)
            && value.get("reason").and_then(Value::as_str) == Some(MALFORMED_REQUEST)
        {
            return true;
        }
    }
    text.contains(ERROR_SCHEMA) && text.contains(MALFORMED_REQUEST)
}

#[cfg(not(windows))]
fn split_poll_code(code: Option<i32>) -> (Option<i32>, Option<i32>) {
    match code {
        Some(value) if value >= 0 => (Some(value), None),
        Some(value) => (None, Some(-value)),
        None => (None, None),
    }
}

#[cfg(not(windows))]
fn join_bounded(reader: Option<thread::JoinHandle<io::Result<BoundedStderr>>>) -> BoundedStderr {
    reader
        .and_then(|handle| handle.join().ok())
        .and_then(Result::ok)
        .unwrap_or_default()
}

#[cfg(all(test, unix))]
mod tests {
    #[cfg(all(test, feature = "full-tests"))]
    use std::fs;
    #[cfg(all(test, feature = "full-tests"))]
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;
    #[cfg(not(windows))]
    #[cfg(all(test, feature = "full-tests"))]
    use std::time::Instant;

    use super::{
        VadRuntimeStatus, probe_from_executable, probe_vad_runtime, vad_runtime_repair_for,
    };

    #[cfg(all(test, feature = "full-tests"))]
    fn write_stub(body: &str, mode: u32) -> (tempfile::TempDir, std::path::PathBuf) {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("vad-stub");
        let staging = root.path().join("vad-stub.staging");
        // execve refuses an inode any process holds open for writing. A test
        // that forks while this process holds the stub's write descriptor hands
        // its child a copy, and a rename keeps the inode, so a short-lived
        // child writes the bytes and this process never opens the stub for
        // writing.
        let mut writer = Command::new("/bin/sh")
            .args(["-c", "cat > \"$1\"", "sh"])
            .arg(&staging)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        writer
            .stdin
            .take()
            .expect("stub writer stdin")
            .write_all(body.as_bytes())
            .unwrap();
        assert!(writer.wait().unwrap().success(), "stub writer failed");
        let mut permissions = fs::metadata(&staging).unwrap().permissions();
        permissions.set_mode(mode);
        fs::set_permissions(&staging, permissions).unwrap();
        fs::rename(&staging, &path).unwrap();
        (root, path)
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    fn process_exists(pid: u32) -> bool {
        nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid as i32), None).is_ok()
    }

    #[test]
    fn resolver_failure_is_unresolved_not_spawn() {
        let status = probe_from_executable(
            Err(std::io::Error::other("injected")),
            Duration::from_secs(1),
        );
        match &status {
            VadRuntimeStatus::Unresolved { cause } => {
                assert!(
                    cause.contains("could not determine current executable"),
                    "{cause}"
                );
                assert!(cause.contains("injected"), "{cause}");
            }
            other => panic!("expected Unresolved, got {other:?}"),
        }
        assert!(
            vad_runtime_repair_for(&status).is_some(),
            "an unresolved helper has a repair"
        );
        let rooted =
            probe_from_executable(Ok(std::path::PathBuf::from("/")), Duration::from_secs(1));
        match rooted {
            VadRuntimeStatus::Unresolved { cause } => {
                assert!(cause.contains("no parent directory"), "{cause}");
            }
            other => panic!("expected Unresolved for root path, got {other:?}"),
        }
    }

    #[test]
    fn missing_path_is_missing_not_spawn() {
        let path = std::path::PathBuf::from("/no/such/solstone-core-vad-analyze");
        let status = probe_vad_runtime(&path, Duration::from_secs(1));
        assert!(
            matches!(status, VadRuntimeStatus::Missing { .. }),
            "{status:?}"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn healthy_closed_stdin_contract_is_ready() {
        let (_root, path) = write_stub(
            "#!/bin/sh\nprintf '%s\\n' '{\"schema\":\"solstone-vad-error-v1\",\"reason\":\"malformed-request\",\"detail\":\"empty\"}'\nexit 64\n",
            0o755,
        );
        let status = probe_vad_runtime(&path, Duration::from_secs(2));
        assert!(matches!(status, VadRuntimeStatus::Ready), "{status:?}");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(target_os = "linux")]
    #[test]
    fn loader_stderr_is_loader() {
        let (_root, path) = write_stub(
            "#!/bin/sh\necho 'error while loading shared libraries: libonnxruntime.so.1: cannot open shared object file' >&2\nexit 127\n",
            0o755,
        );
        let status = probe_vad_runtime(&path, Duration::from_secs(2));
        match status {
            VadRuntimeStatus::Loader { library, .. } => {
                assert_eq!(library, "libonnxruntime.so.1");
            }
            other => panic!("expected Loader, got {other:?}"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn eacces_is_spawn_with_the_real_cause() {
        let (_root, path) = write_stub("#!/bin/sh\nexit 64\n", 0o644);
        let status = probe_vad_runtime(&path, Duration::from_secs(2));
        match status {
            VadRuntimeStatus::Spawn { cause, .. } => {
                let lower = cause.to_lowercase();
                assert!(
                    lower.contains("permission")
                        || lower.contains("denied")
                        || cause.contains("13"),
                    "{cause}"
                );
            }
            other => panic!("expected Spawn, got {other:?}"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(target_os = "linux")]
    #[test]
    fn exec_format_is_spawn_with_the_real_cause() {
        let (_root, path) = write_stub("not-an-executable-format\x00\x01\x02", 0o755);
        let status = probe_vad_runtime(&path, Duration::from_secs(2));
        match status {
            VadRuntimeStatus::Spawn { cause, .. } => {
                let lower = cause.to_lowercase();
                assert!(
                    lower.contains("exec")
                        || lower.contains("format")
                        || lower.contains("invalid")
                        || cause.contains("8"),
                    "{cause}"
                );
            }
            other => panic!("expected Spawn, got {other:?}"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn timeout_kills_the_helper_and_returns_within_budget() {
        let (_root, path) = write_stub("#!/bin/sh\nexec sleep 30\n", 0o755);
        let timeout = Duration::from_millis(80);
        let started = Instant::now();
        let status = probe_vad_runtime(&path, timeout);
        let elapsed = started.elapsed();
        match status {
            VadRuntimeStatus::Timeout { pid, .. } => {
                assert!(
                    !process_exists(pid),
                    "helper pid {pid} still exists after timeout"
                );
            }
            other => panic!("expected Timeout, got {other:?}"),
        }
        assert!(
            elapsed <= timeout + Duration::from_millis(500),
            "probe took {elapsed:?}, budget {:?}",
            timeout + Duration::from_millis(500)
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn unexpected_exit_is_contract() {
        // This case needs a native exit status, without shell/staging startup.
        let status = probe_vad_runtime(
            std::path::Path::new("/usr/bin/true"),
            Duration::from_secs(2),
        );
        assert!(
            matches!(
                status,
                VadRuntimeStatus::Contract {
                    exit_code: Some(0),
                    ..
                }
            ),
            "{status:?}"
        );
    }
}

// Windows verifies the complete package before the DLL/API probe. On a SHA-less
// Broadwell guest, the signed 2.0.27 helper read 1.38 GB in 16.1-19.1 seconds
// (2026-09-30), and cold post-install Windows Defender / I/O contention can push
// that past 30 seconds. Allow 60 seconds while staying strictly below setup's
// Windows doctor silence bound (90 seconds) so a real hang still reports cleanly.
#[cfg(windows)]
pub const VAD_RUNTIME_PROBE_TIMEOUT: Duration = Duration::from_secs(60);

#[cfg(windows)]
pub fn probe_vad_runtime_in(binary: &Path, timeout: Duration, locale: &str) -> VadRuntimeStatus {
    use crate::windows_onnx::{
        ONNX_STDERR_LIMIT, ONNX_STDOUT_LIMIT, OnnxHelper, OnnxHelperError, run_onnx_helper_in,
    };
    use solstone_core_system::process::{BoundedHelperBudget, BoundedHelperError};
    let path = binary.to_path_buf();
    match run_onnx_helper_in(
        OnnxHelper::Vad,
        binary,
        &[],
        BoundedHelperBudget {
            timeout,
            stdin_limit_bytes: 1,
            stdout_limit_bytes: ONNX_STDOUT_LIMIT,
            stderr_limit_bytes: ONNX_STDERR_LIMIT,
        },
        solstone_core_system::process::BoundedHelperResources::new(),
        locale,
    ) {
        Ok(output) => classify_finished(
            path,
            Some(output.exit_code),
            None,
            read_bounded_stderr(output.stdout.as_slice()).expect("in-memory stdout read"),
            read_bounded_stderr(output.stderr.as_slice()).expect("in-memory stderr read"),
        ),
        Err(OnnxHelperError::Launch(failure))
            if failure.cleanup().is_none()
                && matches!(
                    failure.cause(),
                    BoundedHelperError::DeadlineExceeded {
                        quiescent: true,
                        ..
                    }
                ) =>
        {
            let BoundedHelperError::DeadlineExceeded { identity, .. } = failure.cause() else {
                unreachable!()
            };
            VadRuntimeStatus::Timeout {
                path,
                timeout,
                pid: identity.pid,
            }
        }
        Err(error) => {
            let debug = match &error {
                OnnxHelperError::Admission(detail) => {
                    format!("Admission({:?})", detail.render(locale))
                }
                other => format!("{other:?}"),
            };
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.doctor.vad.probe.log",
                    [("error", &debug)]
                )
            );
            VadRuntimeStatus::Spawn {
                path,
                cause: error.into_detail().render(locale),
            }
        }
    }
}
