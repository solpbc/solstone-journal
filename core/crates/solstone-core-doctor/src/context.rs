// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::vocabulary::Platform;
use jiff::Timestamp;
#[cfg(not(windows))]
use solstone_core_journal::discover_home;
use solstone_core_journal::{read_config_journal, resolve_journal_path};
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Test seam for the bounded durable Parakeet server state probe.
pub type ParakeetServerProbe = fn(&Path, Duration) -> Result<(), String>;
/// Test seam for the native speakers-analyze installation resolvers.
pub type SpeakersBinaryResolver = fn() -> Result<PathBuf, String>;
/// Test seam for native speakers-analyze model resolution.
pub type SpeakersModelResolver =
    fn(&str) -> Result<PathBuf, solstone_core_transcribe::TranscribeError>;
/// Test seam for the VAD helper launch probe (binary path and deadline).
#[derive(Debug, Clone)]
pub struct VadRuntimeProbeSeam {
    pub binary: PathBuf,
    pub timeout: Duration,
}
/// Test seam that returns a VAD helper path and probe deadline.
pub type VadRuntimeProbeResolver = fn() -> VadRuntimeProbeSeam;

/// What the Windows Task Scheduler holds for this installation's service.
///
/// The doctor cannot read the registration itself -- the Scheduler client is
/// the journal command's -- so the command that owns it answers through
/// [`CheckContext::windows_service_probe`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowsServiceRegistration {
    /// No task is registered for this installation.
    Absent,
    /// A task is registered. `command` is the program it runs; `mismatch`
    /// names the first way it differs from this install, if any.
    Present {
        command: String,
        mismatch: Option<String>,
    },
    /// The registration could not be read; the reason says why.
    Unreadable(String),
}

/// Reads this installation's Windows service registration.
pub type WindowsServiceProbe = fn(&CheckContext) -> WindowsServiceRegistration;
/// Test seam for reading free space on the journal's filesystem.
pub type JournalDiskStatusProbe =
    fn(&Path) -> Option<solstone_core_system_health::JournalDiskStatus>;

#[derive(Debug, Clone)]
pub struct CheckContext {
    pub report_form: crate::vocabulary::ReportForm,
    pub home_dir: PathBuf,
    pub install_bin_dir: PathBuf,
    pub journal_path: PathBuf,
    pub callosum_socket_path: PathBuf,
    pub platform: Platform,
    pub now: Timestamp,
    pub host_arch: String,
    pub hostname: String,
    /// The repository root, when the doctor is running from a source checkout.
    /// This is what the developer journal is resolved against.
    pub checkout_root: Option<PathBuf>,
    /// The shipped payload's root inside that checkout — a different directory
    /// from `checkout_root`, because the payload does not live in the package
    /// tree. Anything joining `solstone/...` wants this one.
    pub payload_root: Option<PathBuf>,
    pub port: u16,
    pub service_status_timeout: Duration,
    pub service_status_command_override: Option<(PathBuf, Vec<String>)>,
    pub parakeet_server_probe_override: Option<ParakeetServerProbe>,
    pub speakers_analyze_resolvers: Option<(SpeakersBinaryResolver, SpeakersModelResolver)>,
    /// Test seam for the VAD helper binary and probe deadline.
    pub vad_runtime_probe: Option<VadRuntimeProbeResolver>,
    /// Test seam for available bytes on the installation filesystem.
    pub free_space_bytes_override: Option<u64>,
    /// Test seam for journal-volume disk status (`None` reads the real filesystem).
    pub journal_disk_status_probe: Option<JournalDiskStatusProbe>,
    /// How the Windows service registration is read. `None` means nobody
    /// supplied a reader, which the service checks report as unreadable.
    pub windows_service_probe: Option<WindowsServiceProbe>,
}
impl CheckContext {
    pub fn production(port: u16) -> Result<Self, String> {
        let executable = env::current_exe().map_err(|error| error.to_string())?;
        let install_bin_dir = executable
            .parent()
            .ok_or_else(|| {
                solstone_core_cli_copy::display(
                    "journal.cli.doctor.executable.directory",
                    [("path", &executable.display())],
                )
            })?
            .to_path_buf();
        #[cfg(windows)]
        let home_dir =
            solstone_core_journal::discover_current_home().map_err(|e| format!("{e:?}"))?;
        #[cfg(not(windows))]
        let home_dir =
            discover_home(env::var_os("HOME").as_deref(), None).map_err(|e| format!("{e:?}"))?;
        let config = read_config_journal(&home_dir).map_err(|e| format!("{e:?}"))?;
        let executable = env::current_exe().map_err(|error| error.to_string())?;
        let cwd = env::current_dir().map_err(|error| error.to_string())?;
        let (checkout_root, payload_root) =
            match checkout_ancestor(&executable).or_else(|| checkout_ancestor(&cwd)) {
                Some((repository, payload)) => (Some(repository), Some(payload)),
                None => (None, None),
            };
        let journal_path = resolve_journal_path(
            env::var_os("SOLSTONE_JOURNAL").as_deref(),
            config.as_deref(),
            checkout_root.as_deref(),
            &home_dir,
        )
        .path;
        let platform = if cfg!(target_os = "macos") {
            Platform::Darwin
        } else if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        };
        // The same name the resident writes into its sync heartbeat. A shell
        // rarely exports HOSTNAME, so reading it named every Linux and macOS
        // machine "unknown".
        let hostname = solstone_core_system::lifecycle::local_hostname();
        Ok(Self {
            report_form: crate::vocabulary::ReportForm::Human,
            callosum_socket_path: journal_path.join("health/callosum.sock"),
            home_dir,
            install_bin_dir,
            journal_path,
            platform,
            now: Timestamp::now(),
            host_arch: env::consts::ARCH.to_owned(),
            hostname,
            checkout_root,
            payload_root,
            port,
            service_status_timeout: Duration::from_secs(10),
            service_status_command_override: None,
            parakeet_server_probe_override: None,
            speakers_analyze_resolvers: None,
            vad_runtime_probe: None,
            free_space_bytes_override: None,
            journal_disk_status_probe: None,
            windows_service_probe: None,
        })
    }
}

/// The repository root and its payload root, together.
///
/// These were one value until the payload left the package tree. Keeping them
/// together here is deliberate: the router-skill sources are found under the
/// payload root, and the developer journal under the repository root, and
/// resolving one from the other after the fact is how the two get confused.
fn checkout_ancestor(path: &Path) -> Option<(PathBuf, PathBuf)> {
    let start = if path.is_dir() { path } else { path.parent()? };
    start.ancestors().find_map(|candidate| {
        let repository = solstone_core_journal::detect_checkout_root(candidate)?;
        let payload = solstone_core_journal::payload_root_in_checkout(&repository)?;
        (payload.join("solstone/talent/solstone/SKILL.md").is_file()
            && payload.join("solstone/talent/journal/SKILL.md").is_file())
        .then_some((repository, payload))
    })
}
