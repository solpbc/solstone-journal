// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sibling-helper invocation for the out-of-process CED (ambient
//! sound-tagging) engine.
//!
//! `solstone-core-ced-sys` `dlopen`s a dynamically-linked glibc shared object
//! (`libced.so`). A `musl-static`-lane process -- every binary that links
//! this crate -- has no in-process dynamic loader and can never satisfy that
//! call: see the CED out-of-process design brief,
//! measured on a shipped build. `solstone-core-ced-analyze` is the
//! `zig-gnu-2.27` sibling that owns `dlopen`ing CED instead; this module owns
//! resolving and invoking it.
//!
//! Mirrors [`super::super::vulkan`]'s `VulkanProbeProgram`/`resolve_program`
//! shape deliberately: the packaged sibling binary is the only production
//! program, and a test substitutes [`CedAnalyzeProgram::Explicit`] (e.g. a
//! tiny shell script) to exercise the JSON wire contract and error
//! classification without needing a compiled `solstone-core-ced-analyze`.

use solstone_core_cli_copy::MessageDetail;
use std::ffi::OsString;
use std::fmt;
#[cfg(not(windows))]
use std::fs;
#[cfg(not(windows))]
use std::io::{BufReader, Read, Seek, Write};
use std::path::PathBuf;
#[cfg(not(windows))]
use std::process::{Child, Command, Stdio};
#[cfg(not(windows))]
use std::thread;
use std::time::Duration;
#[cfg(not(windows))]
use std::time::Instant;

use serde_json::Value;

#[cfg(not(windows))]
const HELPER: &str = "solstone-core-ced-analyze";
/// The helper's `probe` argv token. Mirrors
/// `solstone_core_ced_analyze::PROBE_COMMAND`, which this crate cannot import:
/// `solstone-core-ced-analyze` owns `solstone-core-ced-sys` and therefore
/// `libloading`, and this crate is linked into `musl-static`-lane binaries that
/// must never reach a `dlopen` dependency (enforced by
/// `distribution_lane_dlopen_purity`). A bare invocation runs the helper in
/// CLASSIFY mode, which rejects a probe-schema request as `unknown-schema` --
/// the exact defect this constant exists to prevent.
pub const CED_PROBE_COMMAND: &str = "probe";
/// A classify request loads the engine and model once, then classifies every
/// window of one decoded audio file -- not a sub-second contract probe like
/// `solstone-core-transcribe::vad_runtime::VAD_RUNTIME_PROBE_TIMEOUT`, but it
/// must still never hang `journal check`, `install-models`, or a
/// transcription pass indefinitely if the helper wedges.
pub const CED_ANALYZE_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(all(test, unix))]
static TEST_HELPER_BASE_DIR: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);
#[cfg(all(test, unix))]
static TEST_HELPER_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Serializes tests that redirect [`CedAnalyzeProgram::SiblingHelper`]
/// resolution to a temporary directory, so parallel `cargo test` threads
/// cannot race the same process-wide override. Dropping the guard restores
/// production (current-executable-relative) resolution.
#[cfg(all(test, unix))]
pub(crate) struct TestHelperGuard {
    _serial: std::sync::MutexGuard<'static, ()>,
}

#[cfg(all(test, unix))]
impl Drop for TestHelperGuard {
    fn drop(&mut self) {
        *TEST_HELPER_BASE_DIR
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }
}

/// Point [`CedAnalyzeProgram::SiblingHelper`] at `dir` for the guard's
/// lifetime, so a test can drop a stub named `solstone-core-ced-analyze`
/// there instead of needing a real compiled cross-lane binary.
#[cfg(all(test, unix))]
pub(crate) fn set_test_helper_base_dir(dir: PathBuf) -> TestHelperGuard {
    let serial = TEST_HELPER_SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *TEST_HELPER_BASE_DIR
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(dir);
    TestHelperGuard { _serial: serial }
}

/// Program resolution for the isolated CED helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CedAnalyzeProgram {
    /// Resolve the packaged sibling helper beside the current executable.
    SiblingHelper,
    /// Run an explicitly supplied child program for direct protocol tests.
    Explicit {
        executable: PathBuf,
        args: Vec<OsString>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CedAnalyzeError {
    Unresolved {
        detail: MessageDetail,
    },
    Spawn {
        detail: MessageDetail,
    },
    Timeout,
    Io {
        detail: MessageDetail,
    },
    /// Non-zero exit. `stderr`'s first line is typically a
    /// `solstone-ced-error-v1` JSON line the caller can parse further.
    Exit {
        code: Option<i32>,
        stderr: String,
    },
    MalformedResponse {
        detail: MessageDetail,
    },
}

impl CedAnalyzeError {
    pub fn detail(&self) -> MessageDetail {
        match self {
            Self::Unresolved { detail } => detail
                .clone()
                .context("journal.cli.transcribe.sound.helper.unresolved"),
            Self::Spawn { detail } => detail
                .clone()
                .context("journal.cli.transcribe.sound.helper.spawn"),
            Self::Io { detail } => detail
                .clone()
                .context("journal.cli.transcribe.sound.helper.io"),
            Self::MalformedResponse { detail } => detail
                .clone()
                .context("journal.cli.transcribe.sound.helper.response"),
            Self::Timeout => MessageDetail::message(
                "journal.cli.transcribe.sound.helper.timeout.seconds",
                [("seconds", &CED_ANALYZE_TIMEOUT.as_secs())],
            ),
            Self::Exit {
                code: Some(code),
                stderr,
            } => MessageDetail::message(
                "journal.cli.transcribe.sound.helper.exit.code",
                [("code", code), ("stderr", stderr)],
            ),
            // A signal ended it, so there is no code.
            Self::Exit { code: None, stderr } => MessageDetail::message(
                "journal.cli.transcribe.sound.helper.exit.stopped",
                [("stderr", stderr)],
            ),
        }
    }
}

impl fmt::Display for CedAnalyzeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.detail(), f)
    }
}

impl std::error::Error for CedAnalyzeError {}

#[cfg(not(windows))]
struct ResolvedProgram {
    executable: PathBuf,
    args: Vec<OsString>,
}

#[cfg(not(windows))]
fn resolve_program(program: &CedAnalyzeProgram) -> Result<ResolvedProgram, CedAnalyzeError> {
    match program {
        CedAnalyzeProgram::SiblingHelper => {
            #[cfg(all(test, unix))]
            let base_dir = TEST_HELPER_BASE_DIR
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone();
            #[cfg(not(test))]
            let base_dir: Option<PathBuf> = None;
            let base_dir = match base_dir {
                Some(dir) => dir,
                None => {
                    let current =
                        std::env::current_exe().map_err(|error| CedAnalyzeError::Unresolved {
                            detail: MessageDetail::message(
                                "journal.cli.transcribe.error.asset.executable",
                                [("error", &(error))],
                            ),
                        })?;
                    current
                        .parent()
                        .ok_or_else(|| CedAnalyzeError::Unresolved {
                            detail: MessageDetail::message(
                                "journal.cli.transcribe.sound.helper.parent",
                                [],
                            ),
                        })?
                        .to_path_buf()
                }
            };
            let executable = base_dir.join(HELPER);
            let metadata =
                fs::metadata(&executable).map_err(|_error| CedAnalyzeError::Unresolved {
                    detail: MessageDetail::message(
                        "journal.cli.transcribe.sound.helper.missing",
                        [("path", &(executable.display()))],
                    ),
                })?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if metadata.permissions().mode() & 0o111 == 0 {
                    return Err(CedAnalyzeError::Unresolved {
                        detail: MessageDetail::message(
                            "journal.cli.transcribe.sound.helper.executable",
                            [("path", &(executable.display()))],
                        ),
                    });
                }
            }
            #[cfg(not(unix))]
            let _ = metadata;
            Ok(ResolvedProgram {
                executable,
                args: Vec::new(),
            })
        }
        CedAnalyzeProgram::Explicit { executable, args } => Ok(ResolvedProgram {
            executable: executable.clone(),
            args: args.clone(),
        }),
    }
}

/// Send `request` to the CED helper (`probe` or bare classify) and parse a
/// single JSON response line from stdout.
pub fn invoke_ced_analyze(
    program: &CedAnalyzeProgram,
    request: &Value,
    timeout: Duration,
) -> Result<Value, CedAnalyzeError> {
    invoke_ced_analyze_with_args(program, &[], request, timeout)
}

/// [`invoke_ced_analyze`] with explicit leading argv tokens.
///
/// The helper dispatches on argv: bare is classify, `probe` is the readiness
/// probe. A probe-schema request sent to a bare invocation is rejected as
/// `unknown-schema`, so the probe caller MUST pass [`CED_PROBE_COMMAND`].
#[cfg(not(windows))]
pub fn invoke_ced_analyze_with_args(
    program: &CedAnalyzeProgram,
    leading_args: &[&str],
    request: &Value,
    timeout: Duration,
) -> Result<Value, CedAnalyzeError> {
    let resolved = resolve_program(program)?;
    // This finite JSON exchange can exceed a pipe's capacity. File-backed stdio
    // lets the helper finish without a reader thread or a write-before-read cycle.
    // Anonymous temporary files are closed on every return, including timeout.
    let mut input = tempfile::tempfile().map_err(helper_io)?;
    input
        .write_all(request.to_string().as_bytes())
        .map_err(helper_io)?;
    input.rewind().map_err(helper_io)?;
    let mut stdout = tempfile::tempfile().map_err(helper_io)?;
    let mut stderr = tempfile::tempfile().map_err(helper_io)?;
    let mut child = HelperChild(
        Command::new(&resolved.executable)
            .args(leading_args.iter().map(OsString::from))
            .args(&resolved.args)
            .stdin(Stdio::from(input))
            .stdout(Stdio::from(stdout.try_clone().map_err(helper_io)?))
            .stderr(Stdio::from(stderr.try_clone().map_err(helper_io)?))
            .spawn()
            .map_err(|error| CedAnalyzeError::Spawn {
                detail: error.to_string().into(),
            })?,
    );
    let started = Instant::now();
    let status = loop {
        match child.0.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= timeout => return Err(CedAnalyzeError::Timeout),
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(error) => return Err(helper_io(error)),
        }
    };
    if !status.success() {
        stderr.rewind().map_err(helper_io)?;
        let mut bytes = Vec::new();
        stderr
            .take(64 * 1024)
            .read_to_end(&mut bytes)
            .map_err(helper_io)?;
        return Err(CedAnalyzeError::Exit {
            code: status.code(),
            stderr: String::from_utf8_lossy(&bytes).into_owned(),
        });
    }
    // A malformed helper must not turn a diagnostic into an unbounded allocation.
    const MAX_RESPONSE_BYTES: u64 = 64 * 1024 * 1024;
    if stdout.metadata().map_err(helper_io)?.len() > MAX_RESPONSE_BYTES {
        return Err(CedAnalyzeError::MalformedResponse {
            detail: MessageDetail::message("journal.cli.transcribe.sound.helper.large", []),
        });
    }
    stdout.rewind().map_err(helper_io)?;
    serde_json::from_reader(BufReader::new(stdout)).map_err(|error| {
        CedAnalyzeError::MalformedResponse {
            detail: error.to_string().into(),
        }
    })
}

#[cfg(not(windows))]
fn helper_io(error: std::io::Error) -> CedAnalyzeError {
    CedAnalyzeError::Io {
        detail: error.to_string().into(),
    }
}

/// Own the child until it is reaped, including an I/O error or timeout.
#[cfg(not(windows))]
struct HelperChild(Child);

#[cfg(not(windows))]
impl Drop for HelperChild {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    // Response and argv checks allow shell startup under parallel test load.
    // The dedicated timeout test below retains its 100 ms deadline.
    #[cfg(all(test, feature = "full-tests"))]
    const RESPONSE_TIMEOUT: Duration = Duration::from_secs(60);

    #[cfg(all(test, feature = "full-tests"))]
    fn write_stub(body: &str) -> (tempfile::TempDir, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(HELPER);
        crate::test_support::write_executable(&path, body.as_bytes());
        (root, path)
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn explicit(executable: PathBuf) -> CedAnalyzeProgram {
        CedAnalyzeProgram::Explicit {
            executable,
            args: Vec::new(),
        }
    }

    #[test]
    fn a_helper_that_ended_says_its_code_or_that_it_was_stopped() {
        let read = |code| {
            CedAnalyzeError::Exit {
                code,
                stderr: "no model".to_owned(),
            }
            .detail()
            .render("en-US")
        };
        let (failed, stopped) = (read(Some(3)), read(None));
        assert!(failed.contains('3') && failed.contains("no model"));
        assert!(!failed.contains("Some"), "{failed}");
        assert!(stopped.contains("no model"));
        assert!(!stopped.contains("None"), "{stopped}");
        let slow = CedAnalyzeError::Timeout.detail().render("en-US");
        assert!(slow.contains("30 "), "{slow}");
    }

    #[test]
    fn sibling_helper_resolves_a_test_base_dir_and_reports_missing_otherwise() {
        let empty = tempfile::tempdir().unwrap();
        let _guard = set_test_helper_base_dir(empty.path().to_path_buf());
        let error = invoke_ced_analyze(
            &CedAnalyzeProgram::SiblingHelper,
            &Value::Null,
            Duration::from_secs(1),
        )
        .unwrap_err();
        assert!(
            matches!(error, CedAnalyzeError::Unresolved { .. }),
            "{error:?}"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn sibling_helper_resolves_a_stub_dropped_at_the_test_base_dir() {
        let (root, _path) = write_stub(
            "#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{\"schema\":\"solstone-ced-probe-response-v1\",\"ok\":true}'\n",
        );
        let _guard = set_test_helper_base_dir(root.path().to_path_buf());
        let response = invoke_ced_analyze(
            &CedAnalyzeProgram::SiblingHelper,
            &Value::Null,
            RESPONSE_TIMEOUT,
        )
        .expect("resolved sibling helper responds");
        assert_eq!(response["ok"], Value::Bool(true));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn happy_path_stub_echoes_a_valid_response() {
        let (_root, path) = write_stub(
            "#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{\"schema\":\"solstone-ced-probe-response-v1\",\"ok\":true}'\n",
        );
        let response = invoke_ced_analyze(&explicit(path), &Value::Null, RESPONSE_TIMEOUT)
            .expect("stub response parses");
        assert_eq!(response["ok"], Value::Bool(true));
    }

    #[cfg(all(test, feature = "full-tests"))]
    /// Regression test. The helper dispatches on argv: bare is CLASSIFY,
    /// `probe` is the readiness probe, and a probe-schema request sent to a
    /// bare invocation is rejected as `unknown-schema`. The readiness probe
    /// shipped without the token, so a correct, loadable engine reported
    /// `Unloadable` on every real install. The existing helper oracle could
    /// not catch it because it invokes the helper directly with the token
    /// rather than through this call path.
    #[test]
    fn leading_args_reach_the_helper_argv() {
        // The stub is the oracle: it succeeds only when argv[1] is `probe`,
        // exactly as the real helper's classify/probe dispatch behaves.
        let (_root, path) = write_stub(
            "#!/bin/sh\ncat >/dev/null\nif [ \"$1\" = \"probe\" ]; then \
printf '%s\\n' '{\"schema\":\"solstone-ced-probe-response-v1\",\"ok\":true}'; exit 0; fi\n\
printf '%s\\n' '{\"schema\":\"solstone-ced-error-v1\",\"reason\":\"unknown-schema\",\"detail\":\"bare invocation\"}' >&2\nexit 64\n",
        );
        let with_token = invoke_ced_analyze_with_args(
            &explicit(path.clone()),
            &[CED_PROBE_COMMAND],
            &Value::Null,
            RESPONSE_TIMEOUT,
        )
        .expect("probe token must reach the helper");
        assert_eq!(with_token.get("ok"), Some(&Value::Bool(true)));

        // Control: the same stub, same request, no token -> the failure an
        // owner's machine actually reported.
        let without = invoke_ced_analyze(&explicit(path), &Value::Null, RESPONSE_TIMEOUT)
            .expect_err("a bare invocation must not satisfy the probe");
        match without {
            CedAnalyzeError::Exit { code, stderr } => {
                assert_eq!(code, Some(64));
                assert!(stderr.contains("unknown-schema"), "{stderr}");
            }
            other => panic!("expected Exit, got {other:?}"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn helper_output_larger_than_pipe_capacity_completes() {
        let (_root, path) = write_stub(
            "#!/bin/sh\ncat >/dev/null\nhead -c 1048576 /dev/zero | tr '\\000' ' ' >&2\nprintf '{\"padding\":\"'\nhead -c 1048576 /dev/zero | tr '\\000' 'x'\nprintf '\"}'\n",
        );
        let response = invoke_ced_analyze(
            &CedAnalyzeProgram::Explicit {
                executable: PathBuf::from("/bin/sh"),
                args: vec![path.into_os_string()],
            },
            &Value::Null,
            RESPONSE_TIMEOUT,
        )
        .unwrap();
        assert_eq!(response["padding"].as_str().unwrap().len(), 1048576);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn nonzero_exit_carries_stderr() {
        let (_root, path) = write_stub(
            "#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{\"schema\":\"solstone-ced-error-v1\",\"reason\":\"library-unloadable\",\"detail\":\"boom\"}' >&2\nexit 69\n",
        );
        let error =
            invoke_ced_analyze(&explicit(path), &Value::Null, RESPONSE_TIMEOUT).unwrap_err();
        match error {
            CedAnalyzeError::Exit { code, stderr } => {
                assert_eq!(code, Some(69));
                assert!(stderr.contains("library-unloadable"), "{stderr}");
            }
            other => panic!("expected Exit, got {other:?}"),
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn malformed_stdout_is_malformed_response() {
        let (_root, path) = write_stub("#!/bin/sh\ncat >/dev/null\nprintf 'not json'\n");
        let error =
            invoke_ced_analyze(&explicit(path), &Value::Null, RESPONSE_TIMEOUT).unwrap_err();
        assert!(matches!(error, CedAnalyzeError::MalformedResponse { .. }));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn timeout_kills_the_helper() {
        let (_root, path) = write_stub("#!/bin/sh\ncat >/dev/null\nexec sleep 30\n");
        let error = invoke_ced_analyze(&explicit(path), &Value::Null, Duration::from_millis(100))
            .unwrap_err();
        assert!(matches!(error, CedAnalyzeError::Timeout));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn missing_explicit_binary_is_a_spawn_error() {
        let error = invoke_ced_analyze(
            &explicit(PathBuf::from("/no/such/solstone-core-ced-analyze")),
            &Value::Null,
            Duration::from_secs(1),
        )
        .unwrap_err();
        assert!(matches!(error, CedAnalyzeError::Spawn { .. }));
    }
}

/// Windows host callers must supply the check-owned signed-payload Job runner.
/// This local crate cannot depend on system, which already depends on local.
#[cfg(windows)]
pub fn invoke_ced_analyze_with_args(
    _program: &CedAnalyzeProgram,
    _leading_args: &[&str],
    _request: &Value,
    _timeout: Duration,
) -> Result<Value, CedAnalyzeError> {
    Err(CedAnalyzeError::Unresolved {
        detail: MessageDetail::message("journal.cli.transcribe.sound.helper.windows", []),
    })
}
