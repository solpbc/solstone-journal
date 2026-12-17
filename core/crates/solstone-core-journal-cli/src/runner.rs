// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

#[derive(Debug)]
pub enum NativeExecutableError {
    CurrentExe(std::io::Error),
    Missing { path: PathBuf },
    NonExecutable { path: PathBuf },
}

impl NativeExecutableError {
    pub fn detail(&self) -> solstone_core_cli_copy::MessageDetail {
        match self {
            Self::CurrentExe(error) => solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.helper.inspect",
                [("error", error)],
            ),
            Self::Missing { path } | Self::NonExecutable { path } => {
                let id = match (self, cfg!(target_os = "macos")) {
                    (Self::Missing { .. }, true) => "journal.cli.journal.helper.missing.mac",
                    (Self::Missing { .. }, false) => "journal.cli.journal.helper.missing.other",
                    (_, true) => "journal.cli.journal.helper.mode.mac",
                    (_, false) => "journal.cli.journal.helper.mode.other",
                };
                solstone_core_cli_copy::MessageDetail::message(id, [("path", &path.display())])
            }
        }
    }

    pub(crate) fn render(&self, locale: &str) -> String {
        self.detail().render(locale)
    }
}

impl std::fmt::Display for NativeExecutableError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.render(solstone_core_cli_copy::ENGLISH))
    }
}

impl std::error::Error for NativeExecutableError {}

pub(crate) fn sibling_native_for_current_executable(
    binary: &str,
) -> Result<PathBuf, NativeExecutableError> {
    let executable = std::env::current_exe().map_err(NativeExecutableError::CurrentExe)?;
    sibling_native_for_executable(&executable, binary)
}

pub(crate) fn sibling_native_for_executable(
    executable: &Path,
    binary: &str,
) -> Result<PathBuf, NativeExecutableError> {
    sibling_native_in_dir(&executable_dir(executable), binary)
}

pub fn sibling_native_in_dir(dir: &Path, binary: &str) -> Result<PathBuf, NativeExecutableError> {
    let candidate = dir.join(binary);
    if is_executable(&candidate) {
        return Ok(candidate);
    }
    #[cfg(windows)]
    {
        let exe_candidate = dir.join(format!("{binary}.exe"));
        if is_executable(&exe_candidate) {
            return Ok(exe_candidate);
        }
    }
    match fs::metadata(&candidate) {
        Ok(_) if is_executable(&candidate) => Ok(candidate),
        Ok(_) => Err(NativeExecutableError::NonExecutable { path: candidate }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(NativeExecutableError::Missing { path: candidate })
        }
        Err(_) => Err(NativeExecutableError::NonExecutable { path: candidate }),
    }
}

pub(crate) fn native_process_args(
    spec: &crate::processes::NativeProcessSpec,
    owner_argv: &[OsString],
) -> Vec<OsString> {
    // Describe is the default mode, but an explicit frames-only request must
    // reach the child without the conflicting default.
    let preset = if spec.token == "describe" && owner_argv.iter().any(|arg| arg == "--frames-only")
    {
        &[][..]
    } else {
        spec.preset_argv
    };
    preset
        .iter()
        .map(OsString::from)
        .chain(owner_argv.iter().cloned())
        .collect()
}

#[cfg(windows)]
pub(crate) fn installed_task_request(
    args: &[OsString],
    admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
) -> std::io::Result<Option<solstone_core_system::process::InstalledTaskLaunchRequest>> {
    let private_action = args.iter().any(|arg| arg == "--windows-service")
        || (args.iter().take(2).any(|arg| arg == "supervisor")
            && args
                .iter()
                .any(|arg| arg.to_string_lossy().starts_with("--installation-")));
    if !private_action {
        return Ok(None);
    }
    if admitted.is_some() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "installed task cannot also be a hosted launch",
        ));
    }
    let arguments = args
        .iter()
        .map(|arg| {
            arg.to_str().map(str::to_owned).ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "installed task arguments must be Unicode",
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let action = solstone_core_service_unit::WindowsServiceAction::parse(&arguments)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    Ok(Some(
        solstone_core_system::process::InstalledTaskLaunchRequest {
            journal: PathBuf::from(action.journal),
            guard: action.guard,
            arguments,
            // The deadline starts before the forwarder prepares and creates its
            // child. A cold first logon after boot measured 57 s to child
            // creation; 3 s could never cover it. The protocol allows 60 s.
            acknowledgement_timeout: std::time::Duration::from_secs(30),
        },
    ))
}

pub(crate) fn spawn_failure(error: &std::io::Error, locale: &str) -> String {
    #[cfg(windows)]
    if let Some(cause) = error.get_ref().and_then(|cause| {
        cause.downcast_ref::<solstone_core_system::process::BoundedHelperFailure>()
    }) {
        return solstone_core_cli_copy::MessageDetail::from(cause).render(locale);
    }
    let _ = locale;
    error.to_string()
}

pub(crate) fn exec_process(
    program: &OsStr,
    args: &[OsString],
    #[cfg(windows)] admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
    #[cfg(windows)] installed: Option<&solstone_core_system::process::InstalledTaskLaunchRequest>,
) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

        let mut command = Command::new(program);
        command.args(args);
        Err(command.exec())
    }
    #[cfg(windows)]
    {
        let code = if let Some(request) = installed {
            if admitted.is_some()
                || !args
                    .iter()
                    .map(OsString::as_os_str)
                    .eq(request.arguments.iter().map(OsStr::new))
            {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "installed task forwarding differs from original arguments",
                ));
            }
            solstone_core_system::process::forward_windows_installed_task(program, request)?
        } else {
            solstone_core_system::process::forward_windows_native_command(program, args, admitted)?
        };
        // The forwarding function returns only after the owned Job is quiescent.
        // The entry-point owner retains incoming grants until process termination;
        // Windows then closes them after all forwarding-owned descendants exited.
        std::process::exit(code);
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (program, args);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "native journal process replacement is unavailable on this platform",
        ))
    }
}

fn executable_dir(executable: &Path) -> PathBuf {
    executable
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

#[cfg(all(test, windows))]
#[path = "runner_windows_tests.rs"]
mod installed_task_controls;

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

// Every test here exercises unix executable bits or unix OsString encoding.
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::reserve_temp_path;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let path = reserve_temp_path("solstone-core-journal-cli-runner");
            fs::create_dir(&path).expect("create temporary test directory");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[cfg(unix)]
    fn make_executable(path: &Path) {
        use std::os::unix::fs::PermissionsExt;

        fs::write(path, "#!/bin/sh\nexit 0\n").expect("write interpreter fixture");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .expect("make interpreter fixture executable");
    }

    #[cfg(unix)]
    #[test]
    fn sibling_native_requires_the_named_executable() {
        let temp = TempDir::new();
        let executable = temp.path.join("solstone-core-journal");
        fs::write(&executable, "native executable").expect("write executable fixture");
        for binary in ["solstone-core-depict", "solstone-core-describe"] {
            let helper = temp.path.join(binary);
            make_executable(&helper);
            assert_eq!(
                sibling_native_for_executable(&executable, binary)
                    .expect("named native helper should be selected"),
                helper
            );
        }
        assert!(matches!(
            sibling_native_for_executable(&executable, "missing-helper"),
            Err(NativeExecutableError::Missing { path }) if path == temp.path.join("missing-helper")
        ));
    }

    #[test]
    fn supervised_spl_verbose_reaches_the_service_after_its_preset() {
        let spec = crate::processes::native_process_spec_for("spl").expect("spl NativeProcessSpec");
        assert_eq!(
            native_process_args(spec, &[OsString::from("-v")]),
            ["spl", "service", "-v"].map(OsString::from)
        );
    }

    #[cfg(unix)]
    #[test]
    fn native_process_args_preserve_non_utf8_owner_arguments() {
        use std::os::unix::ffi::OsStringExt;

        let spec = crate::processes::native_process_spec_for("schedule")
            .expect("schedule NativeProcessSpec");
        let owner = vec![OsString::from_vec(vec![0xff])];
        let args = native_process_args(spec, &owner);
        assert_eq!(args.first(), Some(&OsString::from("schedule")));
        assert_eq!(args.last(), owner.last());
    }
}
