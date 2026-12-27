// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Automatic updates for a Linux tree install, the `curl … | sh` route.
//!
//! A systemd user timer runs the installed updater once a day. That
//! run reads the signed catalogue, fetches the installer copy published beside
//! it, checks the copy against the digest the signed catalogue names, and runs
//! it pinned to that catalogue. It never passes `--yes` and never asks
//! anything. It never starts, stops or restarts the journal: the new version
//! is installed beside the running one and starts the next time the journal
//! does. Two failed runs in a row pause it until the owner tries again.
//!
//! Every request is a bare GET to the update origin. The schedule's random
//! delay is drawn again each day. What this keeps is the owner's own, on this
//! computer: the choice, and the last run's result.

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::catalogue::{CatalogueListing, InstallerCopy, PlatformCatalogue};
use crate::delegate::InstallerRunner;
use crate::fetch::{CopyFetchError, download_installer_copy, update_origin};
use crate::hold::{HoldState, read_hold_state};
use crate::ownership::desktop::DesktopInstall;
use crate::ownership::{
    OwnershipResult, PackageProbe, PositiveOwnership, RouteKind, classify_ownership,
};
use crate::{compare_platform_versions, compare_semver_3part};

/// The owner's choice: `on` or `off`. Missing means never asked.
pub const CHOICE_FILENAME: &str = "automatic-update";
/// The last run's result, kept for the journal to show.
pub const STATE_FILENAME: &str = "automatic-update-state.json";
pub const TIMER_UNIT: &str = "solstone-update.timer";
pub const SERVICE_UNIT: &str = "solstone-update.service";
/// Set for the installer an unattended run starts, and read by the journal's
/// setup: an automatic update never starts or restarts the journal.
pub const UNATTENDED_ENV: &str = "SOLSTONE_UPDATE_UNATTENDED";
/// Failed runs in a row before automatic updates pause.
pub const PAUSE_AFTER_FAILURES: u32 = 2;

const TIMER: &str = "[Unit]\n\
Description=solstone daily update check\n\
\n\
[Timer]\n\
OnCalendar=daily\n\
RandomizedDelaySec=4h\n\
Persistent=true\n\
\n\
[Install]\n\
WantedBy=timers.target\n";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    On,
    Off,
    Unasked,
}

/// What the last unattended run found, kept between runs.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct State {
    #[serde(default)]
    pub last_check_unix: Option<u64>,
    #[serde(default)]
    pub last_result: Option<String>,
    /// The catalogue coordinate the last successful run installed.
    #[serde(default)]
    pub last_installed: Option<String>,
    #[serde(default)]
    pub consecutive_failures: u32,
    #[serde(default)]
    pub paused: bool,
    /// The newest catalogue coordinate any run has accepted. A catalogue below
    /// it is refused: the release rail never moves a coordinate back.
    #[serde(default)]
    pub highest_platform_version: Option<String>,
}

/// What the journal shows about automatic updates.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AutomaticStatus {
    pub choice: Choice,
    /// Whether this install can update itself.
    pub eligible: bool,
    /// Whether the solstone app updates with it.
    pub with_app: bool,
    pub paused: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_check_unix: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_installed: Option<String>,
}

/// One `systemctl --user` call. `Ok(false)` is a nonzero exit.
pub trait Systemctl {
    fn user(&self, args: &[&str]) -> io::Result<bool>;
}

pub struct RealSystemctl;

impl Systemctl for RealSystemctl {
    fn user(&self, args: &[&str]) -> io::Result<bool> {
        std::process::Command::new("systemctl")
            .arg("--user")
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
    }
}

/// Whether this computer's network connection is metered. `None` when
/// nothing says, which is not metered.
pub trait Meter {
    fn metered(&self) -> Option<bool>;
}

/// NetworkManager's own answer, where it runs.
pub struct NetworkManagerMeter;

impl Meter for NetworkManagerMeter {
    fn metered(&self) -> Option<bool> {
        let output = std::process::Command::new("busctl")
            .args([
                "--system",
                "get-property",
                "org.freedesktop.NetworkManager",
                "/org/freedesktop/NetworkManager",
                "org.freedesktop.NetworkManager",
                "Metered",
            ])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        parse_metered(&String::from_utf8_lossy(&output.stdout))
    }
}

/// NetworkManager's `Metered` is `u 1` (yes) or `u 3` (guess yes) when the
/// connection is metered.
fn parse_metered(text: &str) -> Option<bool> {
    match text.trim().strip_prefix("u ")?.trim() {
        "1" | "3" => Some(true),
        "0" | "2" | "4" => Some(false),
        _ => None,
    }
}

/// The installed journal's security floor on Linux, from the signed advisory
/// this computer last verified, if any.
pub trait SecurityFloor {
    fn linux_floor(&self) -> Option<String>;
}

/// Reads the advisory the journal keeps in its own folder.
///
/// On Linux, cached advisories are cryptographically re-authenticated against
/// the stored signed ML-DSA-65 offer, the current persisted `update-auth/`
/// trust policy (catching expiry and leaf revocation), lane watermarks, and the
/// minisign signature — matching Convey's `current()` confidence rule.
pub struct StoredAdvisoryFloor {
    pub journal: PathBuf,
    pub data_dir: PathBuf,
    pub lane: String,
    pub now_unix: u64,
}

impl StoredAdvisoryFloor {
    #[cfg(target_os = "linux")]
    fn linux_floor_with_pin(
        &self,
        pin: &crate::auth::profile::Root,
        key: &crate::advisory::PublicKey,
    ) -> Option<String> {
        let stored_bytes = fs::read(self.journal.join("health/security-advisory.json")).ok();
        let advisory = crate::advisory::resolve_cached_pq_advisory_with_pin(
            &self.data_dir,
            &self.lane,
            pin,
            key,
            self.now_unix,
            stored_bytes.as_deref(),
        )
        .ok()?;
        advisory
            .journal
            .get("linux")
            .map(|floor| floor.fixed_in.clone())
    }
}

impl SecurityFloor for StoredAdvisoryFloor {
    fn linux_floor(&self) -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            let pin = crate::auth::active_root_pin().ok()?;
            let key = crate::advisory::platform_key().ok()?;
            self.linux_floor_with_pin(&pin, &key)
        }
        #[cfg(not(target_os = "linux"))]
        {
            #[derive(Deserialize)]
            struct Stored {
                document: String,
                signature: String,
            }
            let bytes = fs::read(self.journal.join("health/security-advisory.json")).ok()?;
            let stored: Stored = serde_json::from_slice(&bytes).ok()?;
            let key = crate::advisory::platform_key().ok()?;
            let advisory = crate::advisory::verify(
                stored.document.as_bytes(),
                stored.signature.as_bytes(),
                &key,
                self.now_unix,
                None,
            )
            .ok()?;
            advisory
                .journal
                .get("linux")
                .map(|floor| floor.fixed_in.clone())
        }
    }
}

/// Fetches the installer copy a verified catalogue names.
pub trait InstallerCopyFetch {
    fn fetch_copy(
        &self,
        lane: &str,
        coordinate: &str,
        copy: &InstallerCopy,
    ) -> Result<PathBuf, CopyFetchError>;
    fn cleanup(&self, path: &Path) {
        let _ = fs::remove_file(path);
    }
}

pub struct RealInstallerCopyFetch;

impl InstallerCopyFetch for RealInstallerCopyFetch {
    fn fetch_copy(
        &self,
        lane: &str,
        coordinate: &str,
        copy: &InstallerCopy,
    ) -> Result<PathBuf, CopyFetchError> {
        let (origin, host) = update_origin();
        download_installer_copy(
            &format!("{origin}/solstone/{lane}/{coordinate}/{}", copy.filename),
            host,
            &copy.sha256,
        )
    }
}

/// The journal's tree prefix, from the tree receipt, when every recorded
/// component is on the tree route and one is the journal. This is what the
/// journal's own switch reads, including while a newer journal waits for its
/// next start; each unattended run still checks ownership in full first.
pub fn receipt_tree_prefix(data_dir: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(data_dir.join("install.conf")).ok()?;
    let mut section = String::new();
    let (mut platform_prefix, mut journal_prefix) = (None, None);
    let mut has_journal = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.to_owned();
            has_journal |= section == "component:journal" || section == "component:cli";
        } else if let Some(value) = line.strip_prefix("route=") {
            if value != "tree" {
                return None;
            }
        } else if let Some(value) = line.strip_prefix("prefix=") {
            match section.as_str() {
                "solstone" => platform_prefix = Some(value.to_owned()),
                "component:journal" | "component:cli" => journal_prefix = Some(value.to_owned()),
                _ => {}
            }
        }
    }
    let prefix = PathBuf::from(journal_prefix.or(platform_prefix)?);
    (has_journal && prefix.is_absolute()).then_some(prefix)
}

/// Queue a restart of the journal's service, for the owner's press. The caller
/// runs inside that service, and the restart stops its whole control group, so
/// `systemctl` can be ended by that stop before it exits: ended that way, the
/// restart has started.
pub fn restart_journal() -> bool {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    std::process::Command::new("systemctl")
        .args(["--user", "--no-block", "restart", "solstone.service"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| {
            #[cfg(unix)]
            let stopped_by_service = status.signal() == Some(15);
            #[cfg(not(unix))]
            let stopped_by_service = false;
            status.success() || stopped_by_service
        })
}

pub fn read_choice(data_dir: &Path) -> Choice {
    match fs::read_to_string(data_dir.join(CHOICE_FILENAME)) {
        Ok(text) if text.trim() == "on" => Choice::On,
        Ok(text) if text.trim() == "off" => Choice::Off,
        // A choice that can't be read is not a yes.
        Ok(_) => Choice::Off,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Choice::Unasked,
        Err(_) => Choice::Off,
    }
}

fn write_choice(data_dir: &Path, choice: Choice) -> io::Result<()> {
    let text = match choice {
        Choice::On => "on\n",
        Choice::Off => "off\n",
        Choice::Unasked => return remove_if_present(&data_dir.join(CHOICE_FILENAME)),
    };
    write_private(&data_dir.join(CHOICE_FILENAME), text.as_bytes())
}

pub fn read_state(data_dir: &Path) -> State {
    fs::read(data_dir.join(STATE_FILENAME))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn write_state(data_dir: &Path, state: &State) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    write_private(&data_dir.join(STATE_FILENAME), &bytes)
}

fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let next = dir.join(format!(
        ".{}.{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("next"),
        std::process::id()
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(&next)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&next, path)
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub fn unit_dir(home: &Path) -> PathBuf {
    home.join(".config/systemd/user")
}

/// The service runs the newest installed journal's updater, so a fix to the
/// updater itself takes effect on the next run.
fn service_unit(solstone: &Path) -> Option<String> {
    let path = solstone.to_str()?;
    if path.contains(['"', '\\', '\n', '\r']) {
        return None;
    }
    let escaped = path.replace('%', "%%").replace('$', "$$");
    Some(format!(
        "[Unit]\n\
         Description=solstone automatic update\n\
         \n\
         [Service]\n\
         Type=oneshot\n\
         ExecStart=\"{escaped}\" update --unattended\n\
         Nice=10\n\
         IOSchedulingClass=idle\n\
         TimeoutStartSec=2h\n"
    ))
}

/// Whether `pos` is an install that can update itself: a tree install by the
/// platform installer, carrying a journal, with every component on the tree.
pub fn eligible(pos: &PositiveOwnership) -> bool {
    pos.route_kind == RouteKind::PlatformTree
        && pos.prefix.is_some()
        && pos
            .components
            .iter()
            .any(|c| c.name == "journal" || c.name == "cli")
        && pos.components.iter().all(|c| c.route == "tree")
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwitchRefusal {
    pub code: &'static str,
    pub message: String,
}

impl SwitchRefusal {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Only the packaged components can use the system updater. A saved
/// preference can remain on even though the timer skips this installation.
pub fn mixed_tree_message_in(locale: &str, pos: &PositiveOwnership) -> Option<String> {
    (pos.route_kind == RouteKind::PlatformMixed
        && pos
            .components
            .iter()
            .any(|c| matches!(c.name.as_str(), "journal" | "cli") && c.route == "tree"))
    .then(|| {
        solstone_core_cli_copy::render_for(locale, "journal.cli.sol.update.automatic.mixed", &[])
    })
}

/// The words for an install that can't update itself, which also say how a
/// package install gets updates.
pub fn ineligible_message(ownership: &OwnershipResult, has_repository: bool) -> String {
    ineligible_message_in(solstone_core_cli_copy::ENGLISH, ownership, has_repository)
}

pub fn ineligible_message_in(
    locale: &str,
    ownership: &OwnershipResult,
    has_repository: bool,
) -> String {
    if let OwnershipResult::Positive(pos) = ownership
        && let Some(message) = mixed_tree_message_in(locale, pos)
    {
        return message;
    }
    let package = matches!(
        ownership,
        OwnershipResult::Positive(pos)
            if matches!(pos.route_kind, RouteKind::PlatformPackage | RouteKind::PlatformMixed)
    );
    if package {
        if has_repository {
            solstone_core_window_catalog::render(
                locale,
                "journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come",
                &[],
            )
        } else {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.package.add",
                &[],
            )
        }
    } else {
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.automatic.ineligible",
            &[],
        )
    }
}

/// What a package install tells its owner about updates.
pub fn package_route_message(has_repository: bool) -> &'static str {
    if has_repository {
        "installed from a package. updates come through your system's updater."
    } else {
        "installed from a package. to get updates through your system's updater, add the solstone repository: solstone.app/install#linux-packages"
    }
}

/// Turn automatic updates on: write the two units, start the timer, and keep
/// the choice.
pub fn turn_on(
    pos: &PositiveOwnership,
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    turn_on_in(
        solstone_core_cli_copy::ENGLISH,
        pos,
        data_dir,
        home,
        systemctl,
    )
}

pub fn turn_on_in(
    locale: &str,
    pos: &PositiveOwnership,
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    if !eligible(pos) {
        return Err(SwitchRefusal::new(
            "not-eligible",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.ineligible.generic",
                &[],
            ),
        ));
    }
    let prefix = pos.prefix.as_deref().expect("eligible tree has a prefix");
    turn_on_at_in(locale, prefix, data_dir, home, systemctl)
}

/// Turn automatic updates on for the tree at `prefix`.
pub fn turn_on_at(
    prefix: &Path,
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    turn_on_at_in(
        solstone_core_cli_copy::ENGLISH,
        prefix,
        data_dir,
        home,
        systemctl,
    )
}

pub fn turn_on_at_in(
    locale: &str,
    prefix: &Path,
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    let unit = service_unit_for_receipt(&prefix.join("current/bin/solstone"), data_dir);
    let dir = unit_dir(home);
    let had_timer = dir.join(TIMER_UNIT).try_exists().unwrap_or(true);
    activate_service(locale, unit, home, systemctl, had_timer, || {
        let mut state = read_state(data_dir);
        state.paused = false;
        state.consecutive_failures = 0;
        write_state(data_dir, &state)
            .map_err(|e| SwitchRefusal::new("state-write-failed", e.to_string()))?;
        save_enabled_choice(locale, data_dir)
    })
}

fn activate_service(
    locale: &str,
    unit: Option<String>,
    home: &Path,
    systemctl: &dyn Systemctl,
    had_timer: bool,
    finish: impl FnOnce() -> Result<(), SwitchRefusal>,
) -> Result<(), SwitchRefusal> {
    let dir = unit_dir(home);
    let had_service = dir.join(SERVICE_UNIT).try_exists().unwrap_or(true);
    enable_service(locale, unit.clone(), home, systemctl)?;
    let result = finish();
    if result.is_err()
        && !had_timer
        && fs::read_to_string(dir.join(SERVICE_UNIT)).ok() == unit
        && fs::read_to_string(dir.join(TIMER_UNIT)).as_deref().ok() == Some(TIMER)
    {
        if had_service {
            remove_update_files(home, systemctl, &[TIMER_UNIT]);
        } else {
            remove_units(home, systemctl);
        }
    }
    result
}

fn enable_service(
    locale: &str,
    unit: Option<String>,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    let service = unit.ok_or_else(|| {
        SwitchRefusal::new(
            "prefix-unsupported",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.prefix",
                &[],
            ),
        )
    })?;
    let dir = unit_dir(home);
    let wrote = fs::create_dir_all(&dir)
        .and_then(|()| fs::write(dir.join(SERVICE_UNIT), service))
        .and_then(|()| fs::write(dir.join(TIMER_UNIT), TIMER));
    let started = wrote.is_ok()
        && systemctl.user(&["daemon-reload"]).unwrap_or(false)
        && systemctl
            .user(&["enable", "--now", TIMER_UNIT])
            .unwrap_or(false);
    if !started {
        remove_units(home, systemctl);
        return Err(SwitchRefusal::new(
            "systemd-unavailable",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.session",
                &[],
            ),
        ));
    }
    Ok(())
}

fn save_enabled_choice(locale: &str, data_dir: &Path) -> Result<(), SwitchRefusal> {
    // A resume has already committed the cleared pause. Don't report a
    // failed activation because a second, redundant write failed.
    if read_choice(data_dir) == Choice::On {
        return Ok(());
    }
    write_choice(data_dir, Choice::On).map_err(|_| {
        SwitchRefusal::new(
            "write-failed",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.choice",
                &[],
            ),
        )
    })
}

/// Turn automatic updates off. This works on any install, so the off command
/// is always one that works.
pub fn turn_off(
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    turn_off_in(solstone_core_cli_copy::ENGLISH, data_dir, home, systemctl)
}

pub fn turn_off_in(
    locale: &str,
    data_dir: &Path,
    home: &Path,
    systemctl: &dyn Systemctl,
) -> Result<(), SwitchRefusal> {
    remove_units(home, systemctl);
    write_choice(data_dir, Choice::Off).map_err(|_| {
        SwitchRefusal::new(
            "write-failed",
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.automatic.choice",
                &[],
            ),
        )
    })
}

/// Remove the units, the choice and the state, for a clean uninstall.
pub fn remove_all(data_dir: &Path, home: &Path, systemctl: &dyn Systemctl) -> io::Result<()> {
    remove_units(home, systemctl);
    remove_if_present(&data_dir.join(CHOICE_FILENAME))?;
    remove_if_present(&data_dir.join(STATE_FILENAME))
}

fn remove_units(home: &Path, systemctl: &dyn Systemctl) {
    remove_update_files(home, systemctl, &[TIMER_UNIT, SERVICE_UNIT]);
}

fn remove_update_files(home: &Path, systemctl: &dyn Systemctl, units: &[&str]) {
    let dir = unit_dir(home);
    if dir.join(TIMER_UNIT).exists() {
        let _ = systemctl.user(&["disable", "--now", TIMER_UNIT]);
    }
    let removed = units
        .iter()
        .filter(|unit| fs::remove_file(dir.join(unit)).is_ok())
        .count();
    if removed > 0 {
        let _ = systemctl.user(&["daemon-reload"]);
    }
}

/// Clear a pause and run the update now, for the pane's "try again".
pub fn try_again(data_dir: &Path, systemctl: &dyn Systemctl) -> Result<(), SwitchRefusal> {
    let mut state = read_state(data_dir);
    state.paused = false;
    state.consecutive_failures = 0;
    write_state(data_dir, &state)
        .map_err(|_| SwitchRefusal::new("write-failed", "couldn't save the update state."))?;
    if read_choice(data_dir) == Choice::On
        && systemctl
            .user(&["start", "--no-block", SERVICE_UNIT])
            .unwrap_or(false)
    {
        Ok(())
    } else {
        Err(SwitchRefusal::new(
            "systemd-unavailable",
            "couldn't start the update. your systemd user session may not be running.",
        ))
    }
}

/// An update the owner ran themselves succeeded: it ends any pause, and its
/// catalogue counts as accepted.
pub fn record_owner_update(data_dir: &Path, platform_version: Option<&str>) {
    let mut state = read_state(data_dir);
    if state.consecutive_failures == 0 && !state.paused && platform_version.is_none() {
        return;
    }
    state.consecutive_failures = 0;
    state.paused = false;
    if let Some(version) = platform_version {
        raise_highest(&mut state, version);
    }
    let _ = write_state(data_dir, &state);
}

pub fn status(pos: Option<&PositiveOwnership>, data_dir: &Path) -> AutomaticStatus {
    let state = read_state(data_dir);
    AutomaticStatus {
        choice: read_choice(data_dir),
        eligible: pos.is_some_and(eligible),
        with_app: pos.is_some_and(|pos| pos.components.iter().any(|c| c.name == "desktop")),
        paused: state.paused,
        last_check_unix: state.last_check_unix,
        last_result: state.last_result,
        last_installed: state.last_installed,
    }
}

/// What an unattended run did. `failure` counts toward a pause.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RunOutcome {
    pub result: String,
    pub failure: bool,
    pub paused: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed: Option<String>,
}

pub struct UnattendedRun<'a> {
    pub catalogue: &'a dyn PlatformCatalogue,
    pub copy_fetch: &'a dyn InstallerCopyFetch,
    pub runner: &'a dyn InstallerRunner,
    pub probe: &'a dyn PackageProbe,
    pub meter: &'a dyn Meter,
    pub floor: &'a dyn SecurityFloor,
    pub executable: &'a Path,
    pub data_dir: &'a Path,
    pub etc_dir: &'a Path,
    pub now_unix: u64,
}

/// A timer must keep addressing the public link even when its current
/// invocation is still running from a superseded version directory.
pub struct DesktopUpdater<'a> {
    pub executable: &'a Path,
    pub version: &'a str,
    pub data_dir: &'a Path,
    pub etc_dir: &'a Path,
}

fn desktop_state(data_dir: &Path) -> io::Result<State> {
    let path = data_dir.join(STATE_FILENAME);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(State::default()),
        Ok(meta) if meta.is_file() => {
            serde_json::from_slice(&fs::read(path)?).map_err(io::Error::other)
        }
        Ok(_) => Err(io::ErrorKind::InvalidData.into()),
        Err(e) => Err(e),
    }
}

/// Restoring the timer after a component change must not resume a paused
/// installation or turn a previous refusal into consent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DesktopActivation {
    Fresh,
    Restore,
    Manual,
}

/// Bind this service to the same receipt even if the user manager inherited
/// a different XDG_DATA_HOME. Environment= expands specifiers but not dollars.
pub fn desktop_service_unit(public: &Path, data_dir: &Path) -> Option<String> {
    crate::delegate::validate_safe_arg(public.to_str()?).ok()?;
    crate::delegate::validate_safe_arg(data_dir.to_str()?).ok()?;
    service_unit_for_receipt(public, data_dir)
}

fn service_unit_for_receipt(public: &Path, data_dir: &Path) -> Option<String> {
    if !data_dir.is_absolute() || !data_dir.ends_with("solstone") {
        return None;
    }
    let root = data_dir.parent()?.to_str()?;
    if root.contains(['"', '\\', '\n', '\r']) {
        return None;
    }
    let root = root.replace('%', "%%");
    let mut unit = service_unit(public)?;
    unit.push_str(&format!("Environment=\"XDG_DATA_HOME={root}\"\n"));
    Some(unit)
}

impl DesktopUpdater<'_> {
    fn owned(&self) -> Option<DesktopInstall> {
        DesktopInstall::running(self.executable, self.data_dir, self.etc_dir, self.version)
    }

    pub fn status(&self) -> io::Result<AutomaticStatus> {
        let state = desktop_state(self.data_dir)?;
        let eligible = self.owned().is_some();
        Ok(AutomaticStatus {
            choice: read_choice(self.data_dir),
            eligible,
            with_app: eligible,
            paused: state.paused,
            last_check_unix: state.last_check_unix,
            last_result: state.last_result,
            last_installed: state.last_installed,
        })
    }

    // All desktop switches for this user share a timer, even if two
    // commands inherited different data directories. Lock across rollback.
    fn switch_lock(&self, home: &Path, create: bool) -> Result<fs::File, SwitchRefusal> {
        let dir = unit_dir(home);
        if create {
            fs::create_dir_all(&dir)
                .map_err(|e| SwitchRefusal::new("lock-failed", e.to_string()))?;
        }
        let file =
            fs::File::open(dir).map_err(|e| SwitchRefusal::new("lock-failed", e.to_string()))?;
        file.try_lock()
            .map_err(|e| SwitchRefusal::new("busy", e.to_string()))?;
        Ok(file)
    }

    pub fn disable(&self, home: &Path, systemctl: &dyn Systemctl) -> Result<(), SwitchRefusal> {
        let app = self
            .owned()
            .ok_or_else(|| SwitchRefusal::new("not-eligible", "not-eligible"))?;
        let _lock = self.switch_lock(home, true)?;
        self.check_units(home, &app)?;
        turn_off(self.data_dir, home, systemctl)
    }

    /// Only the exact service and timer together can run an unattended check.
    pub fn timer_installed(&self, home: &Path) -> bool {
        let Ok(_lock) = self.switch_lock(home, false) else {
            return false;
        };
        self.owned()
            .is_some_and(|app| self.check_units(home, &app).unwrap_or(false))
    }

    // A switch can repair a missing timer. An unattended run requires both files.
    fn check_units(&self, home: &Path, app: &DesktopInstall) -> Result<bool, SwitchRefusal> {
        let dir = unit_dir(home);
        let service = dir.join(SERVICE_UNIT);
        let timer = dir.join(TIMER_UNIT);
        let absent =
            |p: &Path| fs::symlink_metadata(p).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
        if absent(&service) && absent(&timer) {
            return Ok(false);
        }
        if fs::symlink_metadata(&service).is_ok_and(|m| m.is_file())
            && desktop_service_unit(&app.public(), self.data_dir)
                .is_some_and(|unit| fs::read_to_string(&service).as_deref().ok() == Some(&unit))
        {
            if absent(&timer) {
                return Ok(false);
            }
            if fs::symlink_metadata(&timer).is_ok_and(|m| m.is_file())
                && fs::read_to_string(&timer).as_deref().ok() == Some(TIMER)
            {
                return Ok(true);
            }
        }
        Err(SwitchRefusal::new("ownership-changed", "ownership-changed"))
    }

    /// Only the installer may offer the fresh-install default. An explicit
    /// action by the owner may also resume updates after a pause or opt-out.
    pub fn enable(
        &self,
        locale: &str,
        home: &Path,
        systemctl: &dyn Systemctl,
        activation: DesktopActivation,
    ) -> Result<(), SwitchRefusal> {
        let Some(app) = self.owned() else {
            return Err(SwitchRefusal::new(
                "not-eligible",
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.automatic.ineligible.generic",
                    &[],
                ),
            ));
        };
        let _lock = self.switch_lock(home, true)?;
        let had_timer = self.check_units(home, &app)?;
        let state = desktop_state(self.data_dir)
            .map_err(|e| SwitchRefusal::new("state-invalid", e.to_string()))?;
        let choice = read_choice(self.data_dir);
        let allowed = match activation {
            DesktopActivation::Fresh => {
                !state.paused
                    && choice == Choice::Unasked
                    && app.component.policy == crate::ownership::ServicePolicy::Start
            }
            DesktopActivation::Restore => choice == Choice::On,
            DesktopActivation::Manual => true,
        };
        if !allowed {
            return Err(SwitchRefusal::new(
                "already-configured",
                "already-configured",
            ));
        }
        let service = desktop_service_unit(&app.public(), self.data_dir);
        activate_service(locale, service, home, systemctl, had_timer, || {
            self.finish_activation(locale, &app, state, choice, activation)
        })
    }

    fn finish_activation(
        &self,
        locale: &str,
        app: &DesktopInstall,
        state: State,
        choice: Choice,
        activation: DesktopActivation,
    ) -> Result<(), SwitchRefusal> {
        let mut current = desktop_state(self.data_dir)
            .map_err(|e| SwitchRefusal::new("state-invalid", e.to_string()))?;
        if current != state
            || self.owned().as_ref() != Some(app)
            || read_choice(self.data_dir) != choice
        {
            return Err(SwitchRefusal::new("ownership-changed", "ownership-changed"));
        }
        if activation == DesktopActivation::Restore {
            return Ok(());
        }
        if activation == DesktopActivation::Manual {
            current.paused = false;
            current.consecutive_failures = 0;
            write_state(self.data_dir, &current)
                .map_err(|e| SwitchRefusal::new("state-write-failed", e.to_string()))?;
        }
        save_enabled_choice(locale, self.data_dir)
    }
}

struct InstallTarget<'a> {
    lane: &'a str,
    components: &'a [crate::ownership::RecordedComponent],
    platform_prefix: Option<&'a Path>,
    journal: Option<&'a PositiveOwnership>,
    desktop: Option<&'a DesktopInstall>,
}

fn desktop_newer(
    coordinate: &str,
    version: &str,
    candidate: &str,
    offered: Option<&str>,
) -> Result<bool, &'static str> {
    let platform = compare_platform_versions(candidate, coordinate).ok_or("catalogue-invalid")?;
    let app = compare_semver_3part(offered.ok_or("desktop-missing")?, version)
        .ok_or("catalogue-invalid")?;
    if [platform, app].contains(&Ordering::Less) {
        return Err("downgrade-refused");
    }
    Ok(platform.max(app) == Ordering::Greater)
}

fn desktop_offer(app: &DesktopInstall, listing: &CatalogueListing) -> Result<bool, &'static str> {
    let newer = desktop_newer(
        &app.coordinate,
        &app.version,
        &listing.platform_version,
        listing.desktop_version.as_deref(),
    )?;
    // The release catalogue has already authenticated these exact bytes.
    let doc = listing
        .pq
        .as_ref()
        .and_then(|p| p.advisory_document.as_deref())
        .ok_or("advisory-missing")?;
    let advisory: crate::advisory::Advisory =
        serde_json::from_slice(doc).map_err(|_| "advisory-schema-invalid")?;
    if let Some(floor) = advisory.clients.get("solstone-linux")
        && crate::advisory::is_below(&app.version, &floor.fixed_in)
        && crate::advisory::is_below(
            listing
                .desktop_version
                .as_deref()
                .ok_or("desktop-missing")?,
            &floor.fixed_in,
        )
    {
        return Err("security-update-unavailable");
    }
    Ok(newer)
}

impl UnattendedRun<'_> {
    pub fn run(&self) -> RunOutcome {
        self.run_with_compiled_version(None)
    }

    pub fn run_with_compiled_version(&self, compiled_version: Option<&str>) -> RunOutcome {
        self.run_for(compiled_version, None)
    }

    /// Run only for a positively identified desktop-only installation.
    pub fn run_desktop(&self, version: &str) -> RunOutcome {
        if read_choice(self.data_dir) != Choice::On {
            return quiet("off");
        }
        let Some(app) =
            DesktopInstall::running(self.executable, self.data_dir, self.etc_dir, version)
        else {
            return quiet("not-eligible");
        };
        self.run_for(None, Some(&app))
    }

    fn run_for(
        &self,
        compiled_version: Option<&str>,
        desktop: Option<&DesktopInstall>,
    ) -> RunOutcome {
        if read_choice(self.data_dir) != Choice::On {
            return quiet("off");
        }
        let mut state = if desktop.is_some() {
            let Ok(state) = desktop_state(self.data_dir) else {
                return RunOutcome {
                    failure: true,
                    ..quiet("state-invalid")
                };
            };
            state
        } else {
            read_state(self.data_dir)
        };
        if state.paused {
            return RunOutcome {
                result: "paused".to_owned(),
                failure: false,
                paused: true,
                installed: None,
            };
        }
        let before = state.clone();
        let step = self.step(&mut state, compiled_version, desktop);
        if let Some(app) = desktop {
            // A journal may have taken over this timer while we fetched.
            let expected = step.replacement.as_ref().unwrap_or(app);
            if read_choice(self.data_dir) != Choice::On
                || desktop_state(self.data_dir).ok().as_ref() != Some(&before)
                || DesktopInstall::read(self.data_dir, self.etc_dir, &expected.version).as_ref()
                    != Some(expected)
            {
                return if step.failure {
                    RunOutcome {
                        failure: true,
                        ..quiet(&step.result)
                    }
                } else {
                    quiet("ownership-changed")
                };
            }
        }
        state.last_check_unix = Some(self.now_unix);
        state.last_result = Some(step.result.clone());
        if step.failure {
            state.consecutive_failures = state.consecutive_failures.saturating_add(1);
            state.paused = state.consecutive_failures >= PAUSE_AFTER_FAILURES;
        } else if step.counts_as_success {
            state.consecutive_failures = 0;
        }
        if let Some(ref installed) = step.installed {
            state.last_installed = Some(installed.clone());
        }
        if write_state(self.data_dir, &state).is_err() && desktop.is_some() {
            return RunOutcome {
                failure: true,
                ..quiet("state-write-failed")
            };
        }
        RunOutcome {
            result: step.result,
            failure: step.failure,
            paused: state.paused,
            installed: step.installed,
        }
    }

    fn still_owned(&self, app: &DesktopInstall) -> bool {
        DesktopInstall::running(self.executable, self.data_dir, self.etc_dir, &app.version).as_ref()
            == Some(app)
    }

    fn step(
        &self,
        state: &mut State,
        compiled_version: Option<&str>,
        desktop: Option<&DesktopInstall>,
    ) -> Step {
        match read_hold_state(self.data_dir) {
            HoldState::Unheld => {}
            HoldState::Held => return Step::skipped("held"),
            HoldState::Unknown => return Step::skipped("hold-unknown"),
        }
        let journal;
        let pos = if let Some(app) = desktop {
            InstallTarget {
                lane: "release",
                components: std::slice::from_ref(&app.component),
                platform_prefix: Some(&app.prefix),
                journal: None,
                desktop,
            }
        } else {
            let OwnershipResult::Positive(owned) =
                classify_ownership(self.executable, self.data_dir, self.etc_dir, self.probe)
            else {
                return Step::skipped("not-eligible");
            };
            if !eligible(&owned) {
                return Step::skipped("not-eligible");
            }
            journal = owned;
            let owned = &journal;
            InstallTarget {
                lane: &owned.lane,
                components: &owned.components,
                platform_prefix: owned.platform_prefix.as_deref(),
                journal: Some(owned),
                desktop,
            }
        };
        if self.meter.metered() == Some(true) {
            return Step::skipped("metered");
        }
        let Ok(pin) = crate::auth::active_root_pin() else {
            return Step::failed("pin-invalid");
        };
        let listing = match self.catalogue.listing(pos.lane, None) {
            Ok(listing) => listing,
            Err(refusal) if refusal.code == "fetch-failed" => return Step::skipped("offline"),
            Err(refusal) => return Step::failed(refusal.code),
        };
        let Some(ref pq) = listing.pq else {
            return Step::failed("pq-missing");
        };
        let (persisted, offline_floor) =
            match crate::auth::read_state_and_offline_floor(self.data_dir, &pin) {
                Ok(pair) => pair,
                Err(err) => return Step::failed(err.code),
            };
        let entry = persisted
            .as_ref()
            .and_then(|st| st.lane_state(crate::auth::PRODUCT_LINUX_TREE, pos.lane));
        let offline = offline_floor
            .as_ref()
            .and_then(|f| f.lane_entry(crate::auth::PRODUCT_LINUX_TREE, pos.lane));
        if entry.is_some() || offline.is_some() {
            let Some(cand_key) = crate::auth::parse_coordinate_tuple(&listing.platform_version)
            else {
                return Step::failed("catalogue-invalid");
            };
            let Some(cand_journal) = crate::auth::parse_semver_tuple(&listing.journal_version)
            else {
                return Step::failed("catalogue-invalid");
            };
            let cand_desktop = listing
                .desktop_version
                .as_deref()
                .and_then(crate::auth::parse_semver_tuple);
            if let Some(entry) = entry {
                if let Some(ref accepted) = entry.accepted_release
                    && let Err(err) = crate::auth::check_floor_forward(
                        accepted,
                        cand_key,
                        cand_journal,
                        cand_desktop,
                    )
                {
                    return Step::failed(err.code);
                }
                if let Some(ref installed) = entry.installed_release
                    && let Err(err) = crate::auth::check_floor_forward(
                        installed,
                        cand_key,
                        cand_journal,
                        cand_desktop,
                    )
                {
                    return Step::failed(err.code);
                }
            }
            if let Some(offline) = offline
                && let Err(err) = crate::auth::check_floor_forward(
                    &offline.as_release_floor(),
                    cand_key,
                    cand_journal,
                    cand_desktop,
                )
            {
                return Step::failed(err.code);
            }
        }
        if pos
            .journal
            .is_some_and(|j| pq_floor_is_downgrade(j, &listing, compiled_version))
        {
            return Step::failed("downgrade-refused");
        }
        // The release rail never moves a coordinate back, so an older one is
        // refused even if the persisted update-auth floor was not yet written.
        if let Some(ref highest) = state.highest_platform_version
            && matches!(
                compare_platform_versions(&listing.platform_version, highest),
                Some(Ordering::Less) | None
            )
        {
            return Step::failed("downgrade-refused");
        }
        raise_highest(state, &listing.platform_version);
        if let Some(pos) = pos.journal {
            let effective_floor = pq
                .advisory_linux_floor
                .clone()
                .or_else(|| self.floor.linux_floor());
            if let Some(floor) = effective_floor
                && crate::advisory::is_below(&pos.current_journal_version, &floor)
                && crate::advisory::is_below(&listing.journal_version, &floor)
            {
                return Step::failed("security-update-unavailable");
            }
            if !platform_update_available(pos, &listing) {
                return Step::succeeded("up-to-date", None);
            }
        } else if let Some(app) = desktop {
            match desktop_offer(app, &listing) {
                Err(code) => return Step::failed(code),
                Ok(false) => return Step::succeeded("up-to-date", None),
                Ok(true) => {}
            }
        }
        if let Some(prefix) = pos.journal.and_then(|j| j.prefix.as_deref())
            && let Some((_, tree_dir)) = crate::ownership::positive_tree_release(prefix)
            && let Err(err) = crate::auth::check_installed_payload_digest(
                self.data_dir,
                &pin,
                pos.lane,
                &tree_dir,
            )
        {
            return Step::failed(err.code);
        }
        let Some(ref copy) = listing.installer else {
            return Step::skipped("waiting-for-signed-installer");
        };
        let Some(expected_len) = pq.installer_length else {
            return Step::failed("pq-missing");
        };
        let fetched = match self
            .copy_fetch
            .fetch_copy(pos.lane, &listing.platform_version, copy)
        {
            Ok(path) => path,
            Err(CopyFetchError::Offline) => return Step::skipped("offline"),
            Err(CopyFetchError::Unavailable) => return Step::failed("installer-unavailable"),
            Err(CopyFetchError::DigestMismatch) => {
                return Step::failed("installer-digest-mismatch");
            }
        };
        let read_res = crate::auth::profile::read_bounded_regular_file(
            &fetched,
            crate::fetch::MAX_SCRIPT_SIZE as usize,
            "installer copy",
        );
        self.copy_fetch.cleanup(&fetched);
        let Ok(script_bytes) = read_res else {
            return Step::failed("installer-unavailable");
        };
        if script_bytes.len() as u64 != expected_len
            || crate::auth::hex(&crate::auth::sha256(&script_bytes)) != copy.sha256
        {
            return Step::failed("installer-digest-mismatch");
        }
        let (trust_path, offer_path) = match crate::auth::resolve_cached_auth_files(
            self.data_dir,
            pos.lane,
            pq.cached_trust_path.as_deref(),
            pq.cached_offer_path.as_deref(),
            &pq.trust_bytes,
            &pq.offer_bytes,
        ) {
            Ok(paths) => paths,
            Err(err) => return Step::failed(err.code),
        };
        let staged = match crate::auth::write_staged_bytes(
            self.data_dir,
            "unattended-install",
            &script_bytes,
        ) {
            Ok(path) => path,
            Err(err) => return Step::failed(err.code),
        };
        // Canonicalize the running verifier BEFORE any component can flip `current`.
        let verifier = crate::auth::canonical_verifier_path(self.executable);
        let pq_ctx = crate::auth::DelegatedPqContext {
            verifier,
            trust: trust_path,
            offer: offer_path,
            state_dir: Some(self.data_dir.to_path_buf()),
        };
        let pending = crate::auth::PendingInstall {
            coordinate: listing.platform_version.clone(),
            journal_version: listing.journal_version.clone(),
            offer_sha256: pq.offer_sha256.clone(),
            offer_sequence: pq.offer_sequence,
            started_unix: self.now_unix,
            components: pos.components.iter().map(|c| c.name.clone()).collect(),
        };
        let _install_lock = match crate::auth::try_acquire_install_lock(self.data_dir) {
            Ok(Some(lock)) => lock,
            Ok(None) => {
                let _ = fs::remove_file(&staged);
                return Step::skipped("busy");
            }
            Err(err) => {
                let _ = fs::remove_file(&staged);
                return Step::failed(err.code);
            }
        };
        if let Some(app) = desktop
            && (!self.still_owned(app) || read_choice(self.data_dir) != Choice::On)
        {
            let _ = fs::remove_file(&staged);
            return Step::skipped("ownership-changed");
        }
        let prior_pending =
            match crate::auth::record_pending_install(self.data_dir, &pin, pos.lane, pending) {
                Ok(prev) => prev,
                Err(err) => {
                    let _ = fs::remove_file(&staged);
                    return Step::failed(err.code);
                }
            };
        let (result, restore_pending) = self.install(&pos, &listing, &staged, &pq_ctx);
        let _ = fs::remove_file(&staged);
        if restore_pending {
            let _ = crate::auth::restore_pending_install(
                self.data_dir,
                &pin,
                pos.lane,
                &pq.offer_sha256,
                prior_pending,
            );
        }
        if result.installed.is_some()
            && let Some((ver, rev)) = crate::auth::parse_coordinate_tuple(&listing.platform_version)
            && let Some(jver) = crate::auth::parse_semver_tuple(&listing.journal_version)
        {
            let floor = crate::auth::ReleaseFloor {
                coordinate: listing.platform_version.clone(),
                version: ver,
                revision: rev,
                journal_version: jver,
                desktop_version: listing
                    .desktop_version
                    .as_deref()
                    .and_then(crate::auth::parse_semver_tuple),
                offer_sha256: pq.offer_sha256.clone(),
                offer_sequence: pq.offer_sequence,
            };
            let payload = pos
                .journal
                .and_then(|j| j.prefix.as_deref())
                .and_then(crate::auth::measure_installed_payload);
            if let Err(err) =
                crate::auth::record_install_completed(self.data_dir, &pin, pos.lane, floor, payload)
            {
                return Step {
                    replacement: result.replacement,
                    ..Step::failed(err.code)
                };
            }
        }
        result
    }

    fn install(
        &self,
        pos: &InstallTarget<'_>,
        listing: &CatalogueListing,
        script: &Path,
        pq: &crate::auth::DelegatedPqContext,
    ) -> (Step, bool) {
        let Ok(mut invocation) = crate::delegate::build_platform_mutation_invocation(
            script,
            pos.components,
            pos.platform_prefix,
            &listing.platform_version,
            pos.lane,
            crate::delegate::PlatformInvocationMode::Unattended,
            pq,
        ) else {
            return (Step::failed("argv-failed"), true);
        };
        if pos.desktop.is_some() {
            invocation.args.extend(["--route".into(), "tree".into()]);
        }
        let out = match self.runner.run(
            Path::new("/bin/sh"),
            &invocation.args,
            invocation.stdin_mode,
        ) {
            Ok(out) => out,
            Err(_) => return (Step::failed("runner-failed"), true),
        };
        if !out.success {
            let value = serde_json::from_slice::<serde_json::Value>(&out.stdout)
                .unwrap_or(serde_json::Value::Null);
            let code = value["root_code"].as_str().unwrap_or("installer-failed");
            let clear = crate::is_preactivation_refusal(&value);
            // An update the owner started holds the installer's lock.
            if code == "route-busy" {
                return (Step::skipped("busy"), clear);
            }
            return (Step::failed(code), clear);
        }
        let mut completed = Step::succeeded("installed", Some(listing.platform_version.clone()));
        if let Some(before) = pos.desktop {
            let after = listing
                .desktop_version
                .as_deref()
                .and_then(|v| DesktopInstall::read(self.data_dir, self.etc_dir, v));
            if !after.as_ref().is_some_and(|a| {
                a.prefix == before.prefix
                    && a.dual_verified
                    && a.coordinate == listing.platform_version
                    && a.component.policy == before.component.policy
            }) {
                return (Step::failed("installation-unconfirmed"), false);
            }
            completed.replacement = after;
        }
        (completed, false)
    }
}

/// Whether `listing` moves any installed component or platform coordinate
/// backward relative to `pos` or `compiled_version`. Omitting retired `tmux`
/// is not a downgrade.
#[must_use]
pub fn pq_floor_is_downgrade(
    pos: &PositiveOwnership,
    listing: &CatalogueListing,
    compiled_version: Option<&str>,
) -> bool {
    let effective_journal = match compiled_version {
        Some(compiled)
            if compare_semver_3part(compiled, &pos.current_journal_version)
                == Some(Ordering::Greater) =>
        {
            compiled
        }
        _ => pos.current_journal_version.as_str(),
    };
    if matches!(
        compare_semver_3part(&listing.journal_version, effective_journal),
        Some(Ordering::Less) | None
    ) {
        return true;
    }
    if let Some(ref current_platform) = pos.current_platform_version
        && matches!(
            compare_platform_versions(&listing.platform_version, current_platform),
            Some(Ordering::Less) | None
        )
    {
        return true;
    }
    if let Some(desktop) = pos.components.iter().find(|c| c.name == "desktop")
        && let Some(current_desktop) = desktop.version.as_deref()
    {
        match listing.desktop_version.as_deref() {
            Some(candidate_desktop) => {
                if matches!(
                    compare_semver_3part(candidate_desktop, current_desktop),
                    Some(Ordering::Less) | None
                ) {
                    return true;
                }
            }
            None => return true,
        }
    }
    false
}

/// Whether the catalogue offers something newer than this platform install.
pub fn platform_update_available(pos: &PositiveOwnership, listing: &CatalogueListing) -> bool {
    // A run that stopped part-way can record the newer catalogue for its
    // header while a component stayed on its older version, so each recorded
    // component is compared too, and a failed component is tried again.
    let platform_newer = pos
        .current_platform_version
        .as_ref()
        .is_some_and(|current| {
            compare_platform_versions(&listing.platform_version, current) == Some(Ordering::Greater)
        });
    let journal_newer =
        compare_semver_3part(&listing.journal_version, &pos.current_journal_version)
            == Some(Ordering::Greater);
    let desktop_newer = pos
        .components
        .iter()
        .find(|c| c.name == "desktop")
        .and_then(|c| c.version.as_deref())
        .zip(listing.desktop_version.as_deref())
        .is_some_and(|(current, latest)| {
            compare_semver_3part(latest, current) == Some(Ordering::Greater)
        });
    platform_newer || journal_newer || desktop_newer
}

fn raise_highest(state: &mut State, version: &str) {
    let higher = state
        .highest_platform_version
        .as_deref()
        .is_none_or(|highest| {
            compare_platform_versions(version, highest) == Some(Ordering::Greater)
        });
    if higher && compare_platform_versions(version, version).is_some() {
        state.highest_platform_version = Some(version.to_owned());
    }
}

fn quiet(result: &str) -> RunOutcome {
    RunOutcome {
        result: result.to_owned(),
        failure: false,
        paused: false,
        installed: None,
    }
}

struct Step {
    result: String,
    failure: bool,
    counts_as_success: bool,
    installed: Option<String>,
    replacement: Option<DesktopInstall>,
}

impl Step {
    fn skipped(result: &str) -> Self {
        Self {
            replacement: None,
            result: result.to_owned(),
            failure: false,
            counts_as_success: false,
            installed: None,
        }
    }
    fn failed(result: &str) -> Self {
        Self {
            replacement: None,
            result: result.to_owned(),
            failure: true,
            counts_as_success: false,
            installed: None,
        }
    }
    fn succeeded(result: &str, installed: Option<String>) -> Self {
        Self {
            replacement: None,
            result: result.to_owned(),
            failure: false,
            counts_as_success: true,
            installed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delegate::StdinMode;
    use crate::ownership::ServicePolicy;

    #[test]
    fn desktop_updates_require_both_coordinates_to_move_forward_or_stay_put() {
        let newer = |coordinate, version| desktop_newer("2.0.80-r2", "2.0.50", coordinate, version);
        assert_eq!(newer("2.0.80-r2", Some("2.0.50")), Ok(false));
        assert_eq!(newer("2.0.80-r10", Some("2.0.50")), Ok(true));
        assert_eq!(newer("2.0.80-r1", Some("2.0.51")), Err("downgrade-refused"));
        assert_eq!(newer("2.0.81", Some("2.0.49")), Err("downgrade-refused"));
        assert_eq!(newer("2.0.81", None), Err("desktop-missing"));
    }

    #[test]
    fn a_metered_connection_is_only_what_networkmanager_says_is_metered() {
        assert_eq!(parse_metered("u 1\n"), Some(true));
        assert_eq!(parse_metered("u 3"), Some(true));
        assert_eq!(parse_metered("u 4"), Some(false));
        assert_eq!(parse_metered("u 0"), Some(false));
        assert_eq!(parse_metered("s \"yes\""), None);
        assert_eq!(parse_metered(""), None);
    }

    #[test]
    fn the_service_runs_the_newest_journal_and_escapes_what_systemd_would_expand() {
        let unit = service_unit(Path::new("/home/o/my 100%$/current/bin/solstone")).unwrap();
        assert!(unit.contains(
            "ExecStart=\"/home/o/my 100%%$$/current/bin/solstone\" update --unattended\n"
        ));
        assert!(unit.contains("Type=oneshot\n"));
        for bad in [
            "/home/o/\"x/solstone",
            "/home/o/a\\b/solstone",
            "/home/o/a\nb/solstone",
        ] {
            assert_eq!(service_unit(Path::new(bad)), None, "{bad:?}");
        }
    }

    #[test]
    fn the_timer_redraws_its_delay_every_day() {
        assert!(TIMER.contains("OnCalendar=daily\n"));
        assert!(TIMER.contains("RandomizedDelaySec=4h\n"));
        assert!(TIMER.contains("Persistent=true\n"));
        // A fixed delay is derived from the machine id: a stable per-computer
        // request time is an identifier.
        assert!(!TIMER.contains("FixedRandomDelay"));
    }

    fn owned(components: &[(&str, ServicePolicy)]) -> PositiveOwnership {
        PositiveOwnership {
            route_kind: RouteKind::PlatformTree,
            prefix: Some(PathBuf::from("/home/o/.local")),
            platform_prefix: Some(PathBuf::from("/home/o/.local")),
            lane: "release".to_owned(),
            current_journal_version: "2.0.80".to_owned(),
            current_platform_version: Some("2.0.80-r1".to_owned()),
            pending_package_coordinate: None,
            components: components
                .iter()
                .map(|(name, policy)| crate::RecordedComponent {
                    name: (*name).to_owned(),
                    route: "tree".to_owned(),
                    policy: *policy,
                    version: Some("2.0.80".to_owned()),
                })
                .collect(),
        }
    }

    #[test]
    fn mixed_update_advice_follows_the_journal_or_cli_route() {
        for role in ["journal", "cli"] {
            let mut pos = owned(&[
                (role, ServicePolicy::NoStart),
                ("desktop", ServicePolicy::Start),
            ]);
            pos.route_kind = RouteKind::PlatformMixed;
            pos.components[1].route = "deb".to_owned();
            for repo in [false, true] {
                let advice =
                    ineligible_message_in("fr", &OwnershipResult::Positive(pos.clone()), repo);
                assert_eq!(
                    advice,
                    solstone_core_cli_copy::render_for(
                        "fr",
                        "journal.cli.sol.update.automatic.mixed",
                        &[]
                    )
                );
            }
            pos.components[0].route = "deb".to_owned();
            pos.components[1].route = "tree".to_owned();
            let mut package = pos.clone();
            package.route_kind = RouteKind::PlatformPackage;
            package.components.pop();
            for repo in [false, true] {
                assert_eq!(
                    ineligible_message(&OwnershipResult::Positive(pos.clone()), repo),
                    ineligible_message(&OwnershipResult::Positive(package.clone()), repo)
                );
            }
        }
    }

    #[test]
    fn an_unattended_install_is_pinned_asks_nothing_and_never_says_yes() {
        let pos = owned(&[
            ("journal", ServicePolicy::Start),
            ("desktop", ServicePolicy::NoStart),
        ]);
        let pq = crate::auth::DelegatedPqContext {
            verifier: PathBuf::from("/home/o/.local/current/bin/solstone"),
            trust: PathBuf::from("/tmp/trust.cbor"),
            offer: PathBuf::from("/tmp/offer.cose"),
            state_dir: Some(PathBuf::from("/tmp/data")),
        };
        let inv = crate::delegate::build_platform_mutation_invocation(
            Path::new("/var/tmp/i.sh"),
            &pos.components,
            pos.platform_prefix.as_deref(),
            "2.0.81-r1",
            &pos.lane,
            crate::delegate::PlatformInvocationMode::Unattended,
            &pq,
        )
        .unwrap();
        let text: Vec<String> = inv
            .args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(inv.stdin_mode, StdinMode::Closed);
        assert_eq!(
            text,
            vec![
                "/var/tmp/i.sh",
                "--upgrade",
                "--json",
                "--no-path",
                "--non-interactive",
                "--lane",
                "release",
                "--version",
                "2.0.81-r1",
                "--components",
                "journal,desktop",
                "--prefix",
                "/home/o/.local",
                "--no-start-components",
                "desktop",
                "--pq-verifier",
                "/home/o/.local/current/bin/solstone",
                "--pq-trust",
                "/tmp/trust.cbor",
                "--pq-offer",
                "/tmp/offer.cose",
                "--pq-state-dir",
                "/tmp/data",
            ]
        );
        assert!(
            text.iter()
                .all(|a| a != "--yes" && a != "-y" && a != "--confirm-package-command")
        );
    }

    #[test]
    fn only_a_tree_install_with_a_journal_updates_itself() {
        assert!(eligible(&owned(&[("journal", ServicePolicy::Start)])));
        assert!(eligible(&owned(&[("cli", ServicePolicy::NoStart)])));
        assert!(!eligible(&owned(&[("desktop", ServicePolicy::Start)])));
        let mut package = owned(&[("journal", ServicePolicy::Start)]);
        package.route_kind = RouteKind::PlatformPackage;
        assert!(!eligible(&package));
        let mut mixed = owned(&[
            ("journal", ServicePolicy::Start),
            ("desktop", ServicePolicy::Start),
        ]);
        mixed.route_kind = RouteKind::PlatformMixed;
        mixed.components[1].route = "deb".to_owned();
        assert!(!eligible(&mixed));
    }

    #[test]
    fn a_component_left_behind_by_a_part_way_run_is_still_an_update() {
        let listing = |platform: &str, desktop: &str| CatalogueListing {
            platform_version: platform.to_owned(),
            journal_version: "2.0.80".to_owned(),
            desktop_version: Some(desktop.to_owned()),
            installer: None,
            bootstrap: None,
            pq: None,
        };
        let mut pos = owned(&[
            ("journal", ServicePolicy::Start),
            ("desktop", ServicePolicy::Start),
        ]);
        assert!(!platform_update_available(
            &pos,
            &listing("2.0.80-r1", "2.0.80")
        ));
        assert!(platform_update_available(
            &pos,
            &listing("2.0.80-r2", "2.0.80")
        ));
        // The header names r4, but the app stayed on its older version.
        pos.current_platform_version = Some("2.0.80-r4".to_owned());
        pos.components[1].version = Some("2.0.46".to_owned());
        assert!(platform_update_available(
            &pos,
            &listing("2.0.80-r4", "2.0.48")
        ));
        pos.components[1].version = Some("2.0.48".to_owned());
        assert!(!platform_update_available(
            &pos,
            &listing("2.0.80-r4", "2.0.48")
        ));
    }

    #[test]
    fn the_highest_coordinate_compares_as_numbers() {
        let mut state = State::default();
        for version in ["2.0.99-r1", "2.0.100-r1", "2.0.99-r9", "2.0.100"] {
            raise_highest(&mut state, version);
        }
        assert_eq!(
            state.highest_platform_version.as_deref(),
            Some("2.0.100-r1")
        );
    }
}

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod run_tests {
    use std::cell::RefCell;
    use std::ffi::OsString;
    use std::sync::Mutex;

    use super::*;
    use crate::catalogue::CatalogueRefusal;
    use crate::delegate::InstallerOutput;
    use crate::delegate::StdinMode;
    use crate::ownership::ServicePolicy;

    struct Probe;
    impl PackageProbe for Probe {
        fn journal_version(&self, _: &Path) -> Option<String> {
            Some("2.0.80".to_owned())
        }
        fn payload_matches(&self, _: &Path, _: &str) -> bool {
            true
        }
        fn owns_journal(&self, _: &Path) -> bool {
            false
        }
    }

    struct Catalogue(Mutex<Vec<Result<CatalogueListing, CatalogueRefusal>>>);
    impl PlatformCatalogue for Catalogue {
        fn listing(&self, _: &str, _: Option<&str>) -> Result<CatalogueListing, CatalogueRefusal> {
            let mut answers = self.0.lock().unwrap();
            if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            }
        }
    }

    struct Copy(Mutex<Vec<Result<PathBuf, CopyFetchError>>>, Mutex<u32>);
    impl InstallerCopyFetch for Copy {
        fn fetch_copy(
            &self,
            _: &str,
            _: &str,
            _: &InstallerCopy,
        ) -> Result<PathBuf, CopyFetchError> {
            *self.1.lock().unwrap() += 1;
            let mut answers = self.0.lock().unwrap();
            if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            }
        }
        fn cleanup(&self, _: &Path) {}
    }

    struct Runner(Mutex<Vec<InstallerOutput>>, Mutex<Vec<Vec<OsString>>>);
    impl InstallerRunner for Runner {
        fn run(
            &self,
            _: &Path,
            args: &[OsString],
            stdin: StdinMode,
        ) -> io::Result<InstallerOutput> {
            assert_eq!(stdin, StdinMode::Closed);
            self.1.lock().unwrap().push(args.to_vec());
            let mut answers = self.0.lock().unwrap();
            Ok(if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            })
        }
    }

    struct Meter(Option<bool>);
    impl super::Meter for Meter {
        fn metered(&self) -> Option<bool> {
            self.0
        }
    }

    struct Floor(Option<&'static str>);
    impl SecurityFloor for Floor {
        fn linux_floor(&self) -> Option<String> {
            self.0.map(str::to_owned)
        }
    }

    #[derive(Default)]
    struct Recording(RefCell<Vec<Vec<String>>>, bool);
    impl Systemctl for Recording {
        fn user(&self, args: &[&str]) -> io::Result<bool> {
            self.0
                .borrow_mut()
                .push(args.iter().map(|a| (*a).to_owned()).collect());
            Ok(!self.1)
        }
    }

    fn installed(success: bool, code: &str) -> InstallerOutput {
        InstallerOutput {
            success,
            exit_code: Some(i32::from(!success)),
            stdout: serde_json::to_vec(&serde_json::json!({
                "status": if success { "success" } else { "refusal" },
                "root_code": code,
            }))
            .unwrap(),
            stderr: Vec::new(),
        }
    }

    const TEST_COPY_BYTES: &[u8] = b"#!/bin/sh\necho unattended\n";

    fn listing(platform: &str, journal: &str, copy: bool) -> CatalogueListing {
        let sha = crate::auth::hex(&crate::auth::sha256(TEST_COPY_BYTES));
        CatalogueListing {
            platform_version: platform.to_owned(),
            journal_version: journal.to_owned(),
            desktop_version: None,
            installer: copy.then(|| InstallerCopy {
                filename: "install.sh".to_owned(),
                sha256: sha,
                revision: 24,
            }),
            bootstrap: None,
            pq: Some(crate::auth::VerifiedPqAuthorization {
                trust_bytes: b"fixture-trust".to_vec(),
                offer_bytes: b"fixture-offer".to_vec(),
                offer_sha256: crate::auth::hex(&crate::auth::sha256(b"fixture-offer")),
                offer_sequence: 1,
                policy_generation: 1,
                cached_trust_path: None,
                cached_offer_path: None,
                installer_length: copy.then_some(TEST_COPY_BYTES.len() as u64),
                bootstrap_length: None,
                advisory_sequence: Some(1),
                advisory_path: Some(format!("security/advisories/{}.json", "b".repeat(64))),
                advisory_linux_floor: None,
                advisory_document: None,
                advisory_signature: None,
            }),
        }
    }

    struct Fixture {
        _dir: tempfile::TempDir,
        data: PathBuf,
        etc: PathBuf,
        exe: PathBuf,
        home: PathBuf,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("prefix");
        let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let entry = format!("2.0.80-{}", &digest[..12]);
        let version = prefix.join("versions").join(&entry);
        fs::create_dir_all(version.join("bin")).unwrap();
        fs::write(version.join("bin/solstone"), b"#!/bin/sh\n").unwrap();
        fs::write(version.join(".archive-sha256"), digest).unwrap();
        fs::write(
            version.join(".release"),
            "product=solstone-journal\nversion=2.0.80\n",
        )
        .unwrap();
        fs::write(prefix.join("install-receipt"), "schema_version=1\norigin=https://updates.solstone.app\nroute=tree\njournal_version=2.0.80\nlane=release\nrole=journal\nservice_policy=start\njournal_state=present\nsignature_verification=verified\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(format!("versions/{entry}"), prefix.join("current")).unwrap();
        let data = dir.path().join("data/solstone");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("install.conf"), format!("[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.80-r1\n[component:journal]\nroute=tree\nstatus=installed\n", prefix.display())).unwrap();
        let home = dir.path().join("home");
        fs::write(dir.path().join("copy.sh"), TEST_COPY_BYTES).unwrap();
        Fixture {
            etc: dir.path().join("etc"),
            exe: prefix.join("current/bin/solstone"),
            data,
            home,
            _dir: dir,
        }
    }

    struct Seams {
        catalogue: Catalogue,
        copy: Copy,
        runner: Runner,
        meter: Meter,
        floor: Floor,
    }

    fn seams_for(f: &Fixture, listings: Vec<Result<CatalogueListing, CatalogueRefusal>>) -> Seams {
        Seams {
            catalogue: Catalogue(Mutex::new(listings)),
            copy: Copy(
                Mutex::new(vec![Ok(f._dir.path().join("copy.sh"))]),
                Mutex::new(0),
            ),
            runner: Runner(
                Mutex::new(vec![installed(true, "installed")]),
                Mutex::new(Vec::new()),
            ),
            meter: Meter(None),
            floor: Floor(None),
        }
    }

    fn seams(listings: Vec<Result<CatalogueListing, CatalogueRefusal>>) -> Seams {
        let path =
            std::env::temp_dir().join(format!("solstone-auto-test-copy-{}.sh", std::process::id()));
        let _ = fs::write(&path, TEST_COPY_BYTES);
        Seams {
            catalogue: Catalogue(Mutex::new(listings)),
            copy: Copy(Mutex::new(vec![Ok(path)]), Mutex::new(0)),
            runner: Runner(
                Mutex::new(vec![installed(true, "installed")]),
                Mutex::new(Vec::new()),
            ),
            meter: Meter(None),
            floor: Floor(None),
        }
    }

    fn run(f: &Fixture, s: &Seams) -> RunOutcome {
        UnattendedRun {
            catalogue: &s.catalogue,
            copy_fetch: &s.copy,
            runner: &s.runner,
            probe: &Probe,
            meter: &s.meter,
            floor: &s.floor,
            executable: &f.exe,
            data_dir: &f.data,
            etc_dir: &f.etc,
            now_unix: 1_700_000_000,
        }
        .run()
    }

    fn desktop(f: &Fixture, version: &str, platform: &str, verification: &str) -> PathBuf {
        use std::os::unix::fs::symlink;
        let prefix = f.home.join(".local");
        let root = prefix.join("opt/solstone/desktop");
        let target = format!("{version}-012345abcdef");
        let exe = root.join(&target).join("bin/solstone-linux");
        let arch = crate::auth::compiled_linux_arch().unwrap();
        let sha = crate::auth::hex(&crate::auth::sha256(version.as_bytes()));
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, version).unwrap();
        if root.join("current").is_symlink() {
            fs::remove_file(root.join("current")).unwrap();
        }
        symlink(&target, root.join("current")).unwrap();
        let public = prefix.join("bin/solstone-linux");
        if !public.is_symlink() {
            fs::create_dir_all(public.parent().unwrap()).unwrap();
            symlink(root.join("current/bin/solstone-linux"), &public).unwrap();
        }
        let common = format!(
            "origin=https://updates.solstone.app\nlane=release\narch={arch}\nprefix={}\nplatform_version={platform}\nverification={verification}\ninstaller_revision=37\nroute=tree\n",
            prefix.display()
        );
        fs::write(f.data.join("install.conf"),format!("[solstone]\nschema_version=1\nphase=complete\n{common}[component:desktop]\n{common}role=desktop\nstatus=installed\nversion={version}\nno_start=0\nno_path=0\ncurrent={}/current\ncurrent_target={target}\narchive_sha256=012345abcdefaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nexecutable_relpath=bin/solstone-linux\nexecutable_sha256={sha}\npublic_path={}\n",root.display(),public.display())).unwrap();
        exe
    }

    fn app_listing(coordinate: &str, version: &str, floor: &str) -> CatalogueListing {
        let mut offer = listing(coordinate, "2.0.81", true);
        offer.desktop_version = Some(version.into());
        let pq = offer.pq.as_mut().unwrap();
        pq.advisory_linux_floor = Some("8.0.0".into());
        pq.advisory_document = Some(
            serde_json::to_vec(&serde_json::json!({
                "schema_version":1,"sequence":1,"issued_unix":1,"expires_unix":2,
                "clients":{"solstone-linux":{"fixed_in":floor, "notes":"fixture"}}
            }))
            .unwrap(),
        );
        offer
    }

    fn run_app(f: &Fixture, s: &Seams, runner: &dyn InstallerRunner) -> RunOutcome {
        UnattendedRun {
            catalogue: &s.catalogue,
            copy_fetch: &s.copy,
            runner,
            probe: &Probe,
            meter: &s.meter,
            floor: &s.floor,
            executable: &f.exe,
            data_dir: &f.data,
            etc_dir: &f.etc,
            now_unix: 1_700_000_000,
        }
        .run_desktop("2.0.50")
    }

    #[test]
    fn a_journal_taking_over_during_fetch_keeps_its_result_and_timer() {
        struct Takeover<'a>(&'a Fixture);
        impl InstallerCopyFetch for Takeover<'_> {
            fn fetch_copy(
                &self,
                _: &str,
                _: &str,
                _: &InstallerCopy,
            ) -> Result<PathBuf, CopyFetchError> {
                use std::io::Write;
                let f = self.0;
                let mut receipt = fs::OpenOptions::new()
                    .append(true)
                    .open(f.data.join("install.conf"))
                    .unwrap();
                writeln!(receipt, "[component:journal]\nrole=journal").unwrap();
                turn_on_at(&f.home, &f.data, &f.home, &Recording::default()).unwrap();
                write_state(
                    &f.data,
                    &State {
                        last_result: Some("journal-result".into()),
                        ..Default::default()
                    },
                )
                .unwrap();
                Ok(f._dir.path().join("copy.sh"))
            }
            fn cleanup(&self, _: &Path) {}
        }
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
        on(&f);
        let s = seams_for(&f, vec![Ok(app_listing("2.0.81-r1", "2.0.51", "2.0.51"))]);
        let out = UnattendedRun {
            catalogue: &s.catalogue,
            copy_fetch: &Takeover(&f),
            runner: &s.runner,
            probe: &Probe,
            meter: &s.meter,
            floor: &s.floor,
            executable: &f.exe,
            data_dir: &f.data,
            etc_dir: &f.etc,
            now_unix: 1_700_000_000,
        }
        .run_desktop("2.0.50");
        assert_eq!(out.result, "ownership-changed");
        assert!(s.runner.1.lock().unwrap().is_empty());
        assert_eq!(
            read_state(&f.data).last_result.as_deref(),
            Some("journal-result")
        );
        assert!(
            fs::read_to_string(unit_dir(&f.home).join(SERVICE_UNIT))
                .unwrap()
                .contains("/current/bin/solstone\" update --unattended")
        );
    }

    #[test]
    fn desktop_receipt_must_identify_just_this_signed_current_app() {
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
        on(&f);
        let s = seams_for(&f, vec![]);
        let receipt = f.data.join("install.conf");
        let original = fs::read_to_string(&receipt).unwrap();
        let check = || run_app(&f, &s, &s.runner);
        for changed in [
            original.replace("complete", "pending"),
            original.replace("minisign", "unsigned"),
            original.replace("release", "staging"),
            original.replace("2.0.50", "2.0.49"),
            original.replace("no_start=0", "no_start=2"),
            original.replacen("installer_revision=37", "installer_revision=36", 1),
            original.replace("archive_sha256=0", "archive_sha256=1"),
            original.replace("012345abcdefa", "012345abcdefZ"),
            original.replace("012345abcdefa", "012345abcdefA"),
            original.replace("installer_revision=37", "installer_revision=+37"),
            original.replace("installer_revision=37", "installer_revision=037"),
            original.replace("archive_sha256=", "other="),
            original.replacen("2.0.80-r1", "2.0.79", 1),
            format!("{original}[component:journal]\nrole=journal\n"),
        ] {
            assert_ne!(changed, original);
            fs::write(&receipt, changed).unwrap();
            assert_eq!(check().result, "not-eligible");
            let updater = DesktopUpdater {
                executable: &f.exe,
                version: "2.0.50",
                data_dir: &f.data,
                etc_dir: &f.etc,
            };
            assert_eq!(
                updater
                    .enable(
                        "en-US",
                        &f.home,
                        &Recording::default(),
                        DesktopActivation::Manual
                    )
                    .unwrap_err()
                    .code,
                "not-eligible"
            );
        }
        fs::write(&receipt, original).unwrap();
        for name in ["current", "install-receipt"] {
            let path = f.home.join(".local").join(name);
            std::os::unix::fs::symlink("missing", &path).unwrap();
            assert_eq!(check().result, "not-eligible");
            fs::remove_file(path).unwrap();
        }
        let alias = f.home.join("other");
        std::os::unix::fs::symlink(&f.data, &alias).unwrap();
        assert!(DesktopInstall::read(&alias, &f.etc, "2.0.50").is_none());
        let pkg = f.etc.join("solstone/install.conf");
        fs::create_dir_all(pkg.parent().unwrap()).unwrap();
        fs::write(&pkg, "").unwrap();
        assert_eq!(check().result, "not-eligible");
        fs::remove_file(pkg).unwrap();
        fs::write(&f.exe, b"altered").unwrap();
        assert_eq!(check().result, "not-eligible");
        fs::write(&f.exe, "2.0.50").unwrap();
        let public = f.home.join(".local/bin/solstone-linux");
        fs::remove_file(&public).unwrap();
        std::os::unix::fs::symlink(&f.exe, public).unwrap();
        assert_eq!(check().result, "not-eligible");
        assert_eq!(read_state(&f.data), State::default());
    }

    #[test]
    fn desktop_unit_sets_the_receipts_data_root() {
        let public = Path::new("/home/me/bin/solstone-linux");
        for root in ["/home/me/.local/share", "/home/me/My % data"] {
            let unit = desktop_service_unit(public, &Path::new(root).join("solstone")).unwrap();
            assert!(unit.contains(&format!(
                "Environment=\"XDG_DATA_HOME={}\"\n",
                root.replace('%', "%%")
            )));
        }
        for root in [
            "relative",
            "/bad$root",
            "/bad\nfield",
            "/bad\"field",
            "/bad\\field",
        ] {
            assert!(desktop_service_unit(public, &Path::new(root).join("solstone")).is_none());
        }
    }

    #[test]
    fn competing_switches_cannot_succeed_during_desktop_activation() {
        struct Competing<'a>(&'a DesktopUpdater<'a>, &'a Path, std::cell::Cell<bool>);
        impl Systemctl for Competing<'_> {
            fn user(&self, args: &[&str]) -> std::io::Result<bool> {
                if args.first() == Some(&"enable") {
                    let ctl = Recording::default();
                    assert_eq!(
                        self.0
                            .enable("en-US", self.1, &ctl, DesktopActivation::Manual)
                            .unwrap_err()
                            .code,
                        "busy"
                    );
                    assert_eq!(self.0.disable(self.1, &ctl).unwrap_err().code, "busy");
                    self.2.set(true);
                }
                Ok(true)
            }
        }
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
        let updater = DesktopUpdater {
            executable: &f.exe,
            version: "2.0.50",
            data_dir: &f.data,
            etc_dir: &f.etc,
        };
        assert!(!updater.timer_installed(&f.home));
        assert!(!unit_dir(&f.home).exists());
        let ctl = Competing(&updater, &f.home, std::cell::Cell::new(false));
        updater
            .enable("en-US", &f.home, &ctl, DesktopActivation::Fresh)
            .unwrap();
        assert!(ctl.2.get());
        assert!(updater.timer_installed(&f.home));
        {
            let _detach = updater.switch_lock(&f.home, false).unwrap();
            assert!(!updater.timer_installed(&f.home));
        }
        let timer = unit_dir(&f.home).join(TIMER_UNIT);
        fs::write(
            &timer,
            TIMER.replace("[Timer]", "[Timer]\nUnit=other.service"),
        )
        .unwrap();
        assert!(!updater.timer_installed(&f.home));
        assert!(updater.disable(&f.home, &Recording::default()).is_err());
        fs::write(&timer, TIMER).unwrap();
        fs::write(f.data.join(STATE_FILENAME), "{").unwrap();
        assert_eq!(read_choice(&f.data), Choice::On);
        assert!(unit_dir(&f.home).join(TIMER_UNIT).is_file());
        updater.disable(&f.home, &Recording::default()).unwrap();
        assert_eq!(read_choice(&f.data), Choice::Off);
    }

    #[test]
    fn desktop_activation_preserves_choice_and_pause_until_explicit_opt_in() {
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
        let updater = DesktopUpdater {
            executable: &f.exe,
            version: "2.0.50",
            data_dir: &f.data,
            etc_dir: &f.etc,
        };
        let ctl = Recording::default();
        use DesktopActivation::{Fresh, Manual, Restore};
        let enable = |mode| updater.enable("en-US", &f.home, &ctl, mode);
        assert!(enable(Restore).is_err());
        enable(Fresh).unwrap();
        assert!(updater.status().unwrap().eligible);
        let unit = fs::read_to_string(unit_dir(&f.home).join(SERVICE_UNIT)).unwrap();
        assert!(unit.contains("/.local/bin/solstone-linux\" update --unattended"));
        let state = State {
            paused: true,
            consecutive_failures: 2,
            ..Default::default()
        };
        write_state(&f.data, &state).unwrap();
        assert!(enable(Fresh).is_err());
        remove_units(&f.home, &ctl);
        enable(Restore).unwrap();
        assert!(updater.status().unwrap().paused);
        assert_eq!(read_state(&f.data), state);
        let choice_blocker = f
            .data
            .join(format!(".{CHOICE_FILENAME}.{}", std::process::id()));
        fs::create_dir(&choice_blocker).unwrap();
        enable(Manual).unwrap();
        assert!(!updater.status().unwrap().paused);
        fs::remove_dir(choice_blocker).unwrap();
        write_state(&f.data, &state).unwrap();
        turn_off(&f.data, &f.home, &ctl).unwrap();
        assert!(enable(Fresh).is_err());
        assert!(enable(Restore).is_err());
        assert_eq!(read_choice(&f.data), Choice::Off);
        let blocker = f
            .data
            .join(format!(".{STATE_FILENAME}.{}", std::process::id()));
        fs::create_dir(&blocker).unwrap();
        assert_eq!(enable(Manual).unwrap_err().code, "state-write-failed");
        assert!(!unit_dir(&f.home).join(SERVICE_UNIT).exists());
        assert!(!unit_dir(&f.home).join(TIMER_UNIT).exists());
        assert_eq!(read_choice(&f.data), Choice::Off);
        assert!(read_state(&f.data).paused);
        let service = unit_dir(&f.home).join(SERVICE_UNIT);
        fs::write(&service, &unit).unwrap();
        assert!(!updater.timer_installed(&f.home));
        assert_eq!(enable(Manual).unwrap_err().code, "state-write-failed");
        assert_eq!(fs::read_to_string(&service).unwrap(), unit);
        assert!(!unit_dir(&f.home).join(TIMER_UNIT).exists());
        fs::remove_dir(blocker).unwrap();
        enable(Manual).unwrap();
        assert!(!read_state(&f.data).paused);
        fs::write(f.data.join(STATE_FILENAME), "{").unwrap();
        assert!(updater.status().is_err());
        assert!(enable(Fresh).is_err());
        let s = seams_for(&f, vec![]);
        assert_eq!(run_app(&f, &s, &s.runner).result, "state-invalid");
    }

    #[test]
    fn signed_desktop_offer_requires_its_own_fix_and_proof_of_installation() {
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
        let offer = app_listing("2.0.81-r1", "2.0.51", "2.0.51");
        let s = seams_for(&f, vec![Ok(offer.clone())]);
        assert_eq!(run_app(&f, &s, &s.runner).result, "off");
        on(&f);
        let blocked = seams_for(&f, vec![Ok(app_listing("2.0.81-r1", "2.0.51", "2.0.52"))]);
        assert_eq!(
            run_app(&f, &blocked, &blocked.runner).result,
            "security-update-unavailable"
        );
        assert_eq!(*blocked.copy.1.lock().unwrap(), 0);
        let out = run_app(&f, &s, &s.runner);
        assert_eq!(out.result, "installation-unconfirmed");
        assert!(out.installed.is_none());
        assert!(out.paused);
        assert_eq!(run_app(&f, &s, &s.runner).result, "paused");
        let calls = s.runner.1.lock().unwrap();
        assert_eq!(calls.len(), 1);
        for pair in [
            ["--components", "desktop"],
            ["--route", "tree"],
            ["--version", "2.0.81-r1"],
        ] {
            assert!(calls[0].windows(2).any(|args| args == pair));
        }
        assert!(!calls[0].iter().any(|a| a == "--yes"));
    }

    #[test]
    fn an_incomplete_swap_or_failed_watermark_write_never_reports_success() {
        struct Incomplete<'a>(&'a Fixture, bool);
        impl InstallerRunner for Incomplete<'_> {
            fn run(&self, _: &Path, _: &[OsString], _: StdinMode) -> io::Result<InstallerOutput> {
                let f = self.0;
                if self.1 {
                    desktop(f, "2.0.51", "2.0.81-r1", "minisign+ml-dsa-65");
                    fs::write(f.data.join("update-auth/state.json"), "{")?;
                } else {
                    let path = f.data.join("install.conf");
                    let header_only = fs::read_to_string(&path)?
                        .replacen("2.0.80-r1", "2.0.81-r1", 1)
                        .replacen(
                            "verification=minisign",
                            "verification=minisign+ml-dsa-65",
                            1,
                        );
                    fs::write(path, header_only)?;
                }
                Ok(installed(true, "installed"))
            }
        }
        for swap in [false, true] {
            let mut f = fixture();
            f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign");
            on(&f);
            let proposed = if swap { "2.0.51" } else { "2.0.50" };
            let s = seams_for(&f, vec![Ok(app_listing("2.0.81-r1", proposed, "2.0.50"))]);
            let result = run_app(&f, &s, &Incomplete(&f, swap));
            assert!(result.failure, "{result:?}");
            assert!(result.installed.is_none());
            if swap {
                assert_eq!(read_state(&f.data).consecutive_failures, 1);
            } else {
                assert_eq!(result.result, "installation-unconfirmed");
            }
        }
    }

    #[test]
    fn unchanged_recut_then_an_app_swap_completes_from_the_old_process() {
        struct Replace<'a>(&'a Fixture);
        impl InstallerRunner for Replace<'_> {
            fn run(&self, _: &Path, _: &[OsString], _: StdinMode) -> io::Result<InstallerOutput> {
                desktop(self.0, "2.0.51", "2.0.81-r1", "minisign+ml-dsa-65");
                Ok(installed(true, "installed"))
            }
        }
        let mut f = fixture();
        f.exe = desktop(&f, "2.0.50", "2.0.80-r1", "minisign+ml-dsa-65");
        let path = f.data.join("install.conf");
        let receipt = fs::read_to_string(&path)
            .unwrap()
            .replacen("2.0.80-r1", "2.0.80-r2", 1);
        fs::write(&path, receipt).unwrap();
        on(&f);
        let same = seams_for(&f, vec![Ok(app_listing("2.0.80-r2", "2.0.50", "2.0.50"))]);
        assert_eq!(run_app(&f, &same, &same.runner).result, "up-to-date");
        let s = seams_for(&f, vec![Ok(app_listing("2.0.81-r1", "2.0.51", "2.0.51"))]);
        assert_eq!(
            run_app(&f, &s, &Replace(&f)).installed.as_deref(),
            Some("2.0.81-r1")
        );
        assert_eq!(run_app(&f, &s, &s.runner).result, "not-eligible");
        assert_eq!(
            read_state(&f.data).last_installed.as_deref(),
            Some("2.0.81-r1")
        );
    }

    fn on(f: &Fixture) {
        write_choice(&f.data, Choice::On).unwrap();
    }

    #[test]
    fn nothing_runs_until_the_owner_says_yes() {
        let f = fixture();
        let s = seams(vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        assert_eq!(read_choice(&f.data), Choice::Unasked);
        assert_eq!(run(&f, &s).result, "off");
        write_choice(&f.data, Choice::Off).unwrap();
        assert_eq!(run(&f, &s).result, "off");
        assert_eq!(*s.copy.1.lock().unwrap(), 0);
        assert!(s.runner.1.lock().unwrap().is_empty());
        assert_eq!(read_state(&f.data), State::default());
    }

    #[test]
    fn a_newer_signed_release_is_installed_with_its_own_checked_installer() {
        let f = fixture();
        on(&f);
        let s = seams(vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        let outcome = run(&f, &s);
        assert_eq!(
            (outcome.result.as_str(), outcome.failure),
            ("installed", false)
        );
        assert_eq!(outcome.installed.as_deref(), Some("2.0.81-r1"));
        assert_eq!(*s.copy.1.lock().unwrap(), 1);
        let args = s.runner.1.lock().unwrap();
        assert_eq!(args.len(), 1);
        assert!(
            args[0][0]
                .to_string_lossy()
                .contains("update-auth/staging/unattended-install-")
        );
        assert!(args[0].contains(&OsString::from("--pq-verifier")));
        assert!(args[0].contains(&OsString::from("--pq-trust")));
        assert!(args[0].contains(&OsString::from("--pq-offer")));
        assert!(args[0].contains(&OsString::from("--pq-state-dir")));
        let state = read_state(&f.data);
        assert_eq!(state.last_installed.as_deref(), Some("2.0.81-r1"));
        assert_eq!(state.highest_platform_version.as_deref(), Some("2.0.81-r1"));
        assert_eq!(state.last_check_unix, Some(1_700_000_000));
    }

    #[test]
    fn up_to_date_runs_nothing_and_ends_a_streak_of_failures() {
        let f = fixture();
        on(&f);
        write_state(
            &f.data,
            &State {
                consecutive_failures: 1,
                ..State::default()
            },
        )
        .unwrap();
        let s = seams(vec![Ok(listing("2.0.80-r1", "2.0.80", true))]);
        assert_eq!(run(&f, &s).result, "up-to-date");
        assert_eq!(*s.copy.1.lock().unwrap(), 0);
        assert_eq!(read_state(&f.data).consecutive_failures, 0);
    }

    #[test]
    fn a_tampered_installer_runs_nothing_and_two_failures_pause_until_tried_again() {
        let f = fixture();
        on(&f);
        let mut s = seams(vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        s.copy = Copy(
            Mutex::new(vec![Err(CopyFetchError::DigestMismatch)]),
            Mutex::new(0),
        );
        let first = run(&f, &s);
        assert_eq!(
            (first.result.as_str(), first.failure, first.paused),
            ("installer-digest-mismatch", true, false)
        );
        let second = run(&f, &s);
        assert!(second.paused);
        assert!(s.runner.1.lock().unwrap().is_empty());
        // Paused: nothing is fetched until the owner tries again.
        assert_eq!(run(&f, &s).result, "paused");
        assert_eq!(*s.copy.1.lock().unwrap(), 2);

        let systemctl = Recording::default();
        try_again(&f.data, &systemctl).unwrap();
        assert_eq!(
            systemctl.0.borrow().as_slice(),
            [vec!["start", "--no-block", SERVICE_UNIT]]
        );
        assert!(!read_state(&f.data).paused);
    }

    #[test]
    fn a_refused_catalogue_or_an_installer_refusal_is_a_failure_and_offline_is_not() {
        for (answer, copy, runner, expected, failure) in [
            (
                Err(CatalogueRefusal {
                    code: "signature-invalid",
                    message: String::new(),
                }),
                Ok(PathBuf::new()),
                installed(true, ""),
                "signature-invalid",
                true,
            ),
            (
                Err(CatalogueRefusal {
                    code: "pq-missing",
                    message: String::new(),
                }),
                Ok(PathBuf::new()),
                installed(true, ""),
                "pq-missing",
                true,
            ),
            (
                Err(CatalogueRefusal {
                    code: "pq-unavailable",
                    message: String::new(),
                }),
                Ok(PathBuf::new()),
                installed(true, ""),
                "pq-unavailable",
                true,
            ),
            (
                Err(CatalogueRefusal {
                    code: "fetch-failed",
                    message: String::new(),
                }),
                Ok(PathBuf::new()),
                installed(true, ""),
                "offline",
                false,
            ),
            (
                Ok(listing("2.0.81-r1", "2.0.81", true)),
                Err(CopyFetchError::Offline),
                installed(true, ""),
                "offline",
                false,
            ),
            (
                Ok(listing("2.0.81-r1", "2.0.81", true)),
                Err(CopyFetchError::Unavailable),
                installed(true, ""),
                "installer-unavailable",
                true,
            ),
            (
                Ok(listing("2.0.81-r1", "2.0.81", true)),
                Ok(PathBuf::new()),
                installed(false, "digest-mismatch"),
                "digest-mismatch",
                true,
            ),
            (
                Ok(listing("2.0.81-r1", "2.0.81", true)),
                Ok(PathBuf::new()),
                installed(false, "route-busy"),
                "busy",
                false,
            ),
            (
                Ok(listing("2.0.81-r1", "2.0.81", false)),
                Ok(PathBuf::new()),
                installed(true, ""),
                "waiting-for-signed-installer",
                false,
            ),
        ] {
            let f = fixture();
            on(&f);
            let mut s = seams_for(&f, vec![answer]);
            let copy = copy.map(|p| {
                if p.as_os_str().is_empty() {
                    f._dir.path().join("copy.sh")
                } else {
                    p
                }
            });
            s.copy = Copy(Mutex::new(vec![copy]), Mutex::new(0));
            s.runner = Runner(Mutex::new(vec![runner]), Mutex::new(Vec::new()));
            let outcome = run(&f, &s);
            assert_eq!(
                (outcome.result.as_str(), outcome.failure),
                (expected, failure)
            );
            assert_eq!(read_state(&f.data).consecutive_failures, u32::from(failure));
        }
    }

    #[test]
    fn a_catalogue_older_than_one_already_accepted_is_refused_and_numbers_compare_as_numbers() {
        let f = fixture();
        on(&f);
        for (offered, expected) in [
            ("2.0.99-r1", "installed"),
            ("2.0.100-r1", "installed"),
            ("2.0.100-r1", "up-to-date"),
            ("2.0.99-r9", "downgrade-refused"),
            ("2.0.100", "downgrade-refused"),
        ] {
            // The fixture's journal stays at 2.0.80; only the coordinate moves.
            let s = seams(vec![Ok(listing(offered, "2.0.80", true))]);
            let outcome = run(&f, &s);
            assert_eq!(outcome.result, expected, "{offered}");
            if expected == "installed" {
                // The receipt now names what was installed.
                let receipt = f.data.join("install.conf");
                let text = fs::read_to_string(&receipt).unwrap();
                let current = text
                    .lines()
                    .find(|l| l.starts_with("platform_version="))
                    .unwrap()
                    .to_owned();
                fs::write(
                    &receipt,
                    text.replace(&current, &format!("platform_version={offered}")),
                )
                .unwrap();
            }
            write_state(
                &f.data,
                &State {
                    consecutive_failures: 0,
                    paused: false,
                    ..read_state(&f.data)
                },
            )
            .unwrap();
        }
    }

    #[test]
    fn a_security_floor_the_catalogue_does_not_offer_is_a_failure() {
        let f = fixture();
        on(&f);
        let mut s = seams(vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        s.floor = Floor(Some("2.0.82"));
        assert_eq!(run(&f, &s).result, "security-update-unavailable");
        // A floor the catalogue offers installs as usual.
        let f = fixture();
        on(&f);
        let mut s = seams(vec![Ok(listing("2.0.82-r1", "2.0.82", true))]);
        s.floor = Floor(Some("2.0.82"));
        assert_eq!(run(&f, &s).result, "installed");
    }

    #[test]
    fn a_metered_connection_or_a_hold_waits_without_counting_as_a_failure() {
        let f = fixture();
        on(&f);
        let mut s = seams(vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        s.meter = Meter(Some(true));
        assert_eq!(run(&f, &s).result, "metered");
        crate::set_hold(&f.data).unwrap();
        s.meter = Meter(None);
        assert_eq!(run(&f, &s).result, "held");
        assert_eq!(*s.copy.1.lock().unwrap(), 0);
        assert_eq!(read_state(&f.data).consecutive_failures, 0);
    }

    #[test]
    fn a_failed_journal_resume_keeps_off_or_paused() {
        let f = fixture();
        let ctl = Recording::default();
        let dir = unit_dir(&f.home);
        let resume = || turn_on_at(&f.home, &f.data, &f.home, &ctl);
        let blocker = f
            .data
            .join(format!(".{STATE_FILENAME}.{}", std::process::id()));
        write_choice(&f.data, Choice::Off).unwrap();
        fs::create_dir(&blocker).unwrap();
        assert_eq!(resume().unwrap_err().code, "state-write-failed");
        assert_eq!(read_choice(&f.data), Choice::Off);
        assert!(!dir.join(SERVICE_UNIT).exists());
        assert!(!dir.join(TIMER_UNIT).exists());
        fs::remove_dir(&blocker).unwrap();
        resume().unwrap();
        let unit = fs::read(dir.join(SERVICE_UNIT)).unwrap();
        let paused = State {
            paused: true,
            consecutive_failures: 2,
            ..Default::default()
        };
        write_state(&f.data, &paused).unwrap();
        fs::create_dir(&blocker).unwrap();
        assert_eq!(resume().unwrap_err().code, "state-write-failed");
        assert_eq!(read_choice(&f.data), Choice::On);
        assert_eq!(read_state(&f.data), paused);
        assert_eq!(fs::read(dir.join(SERVICE_UNIT)).unwrap(), unit);
        assert_eq!(fs::read_to_string(dir.join(TIMER_UNIT)).unwrap(), TIMER);

        // Resuming an enabled timer only needs to commit the cleared pause.
        fs::remove_dir(blocker).unwrap();
        let choice_blocker = f
            .data
            .join(format!(".{CHOICE_FILENAME}.{}", std::process::id()));
        fs::create_dir(&choice_blocker).unwrap();
        resume().unwrap();
        assert_eq!(read_choice(&f.data), Choice::On);
        assert!(!read_state(&f.data).paused);
        assert_eq!(fs::read(dir.join(SERVICE_UNIT)).unwrap(), unit);
    }

    #[test]
    fn journal_resume_keeps_the_receipt_root_even_if_the_manager_uses_another() {
        let f = fixture();
        let root = f.home.join("My %h data");
        let data = root.join("solstone");
        fs::create_dir_all(&data).unwrap();
        let paused = State {
            paused: true,
            consecutive_failures: 2,
            ..Default::default()
        };
        write_state(&data, &paused).unwrap();
        let prefix = f.home.join(".local");
        let units = unit_dir(&f.home);
        let systemctl = Recording::default();
        turn_on_at(&prefix, &data, &f.home, &systemctl).unwrap();
        let unit = fs::read_to_string(units.join(SERVICE_UNIT)).unwrap();
        assert_eq!(
            unit,
            format!(
                "{}Environment=\"XDG_DATA_HOME={}/My %%h data\"\n",
                service_unit(&prefix.join("current/bin/solstone")).unwrap(),
                f.home.display()
            )
        );
        assert_eq!(fs::read_to_string(units.join(TIMER_UNIT)).unwrap(), TIMER);
        assert_eq!(read_choice(&data), Choice::On);
        assert!(!read_state(&data).paused);
        assert_eq!(read_state(&data).consecutive_failures, 0);

        let bad = f.home.join("bad\"root/solstone");
        fs::create_dir_all(&bad).unwrap();
        write_state(&bad, &paused).unwrap();
        write_choice(&bad, Choice::Off).unwrap();
        let refused = Recording::default();
        assert!(turn_on_at(&prefix, &bad, &f.home, &refused).is_err());
        assert!(refused.0.borrow().is_empty());
        assert_eq!(read_choice(&bad), Choice::Off);
        assert!(read_state(&bad).paused);
        assert_eq!(fs::read_to_string(units.join(SERVICE_UNIT)).unwrap(), unit);
        assert_eq!(fs::read_to_string(units.join(TIMER_UNIT)).unwrap(), TIMER);
    }

    #[test]
    fn the_switch_writes_both_units_and_off_takes_them_away() {
        let f = fixture();
        let pos = match classify_ownership(&f.exe, &f.data, &f.etc, &Probe) {
            OwnershipResult::Positive(pos) => pos,
            other => panic!("{other:?}"),
        };
        let systemctl = Recording::default();
        turn_on(&pos, &f.data, &f.home, &systemctl).unwrap();
        let units = unit_dir(&f.home);
        assert!(
            fs::read_to_string(units.join(SERVICE_UNIT))
                .unwrap()
                .contains("/current/bin/solstone\" update --unattended")
        );
        assert_eq!(fs::read_to_string(units.join(TIMER_UNIT)).unwrap(), TIMER);
        assert_eq!(read_choice(&f.data), Choice::On);
        assert_eq!(
            systemctl.0.borrow().as_slice(),
            [vec!["daemon-reload"], vec!["enable", "--now", TIMER_UNIT]]
        );

        turn_off(&f.data, &f.home, &systemctl).unwrap();
        assert!(!units.join(SERVICE_UNIT).exists() && !units.join(TIMER_UNIT).exists());
        assert_eq!(read_choice(&f.data), Choice::Off);

        // Without a user session, nothing is left half set up.
        let failing = Recording(RefCell::default(), true);
        assert_eq!(
            turn_on(&pos, &f.data, &f.home, &failing).unwrap_err().code,
            "systemd-unavailable"
        );
        assert!(!units.join(SERVICE_UNIT).exists() && !units.join(TIMER_UNIT).exists());
        assert_eq!(read_choice(&f.data), Choice::Off);
        #[cfg(unix)]
        {
            let mode = std::os::unix::fs::PermissionsExt::mode(
                &fs::metadata(f.data.join(CHOICE_FILENAME))
                    .unwrap()
                    .permissions(),
            );
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn a_journal_waiting_for_its_restart_is_told_from_the_receipt() {
        let f = fixture();
        let prefix = f
            .exe
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let old = fs::canonicalize(&f.exe).unwrap();
        // An update installs 2.0.81 beside the running 2.0.80.
        let digest = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
        let entry = format!("2.0.81-{}", &digest[..12]);
        let new = prefix.join("versions").join(&entry);
        fs::create_dir_all(new.join("bin")).unwrap();
        fs::write(new.join("bin/solstone"), b"#!/bin/sh\n").unwrap();
        fs::write(new.join(".archive-sha256"), digest).unwrap();
        fs::write(
            new.join(".release"),
            "product=solstone-journal\nversion=2.0.81\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            fs::remove_file(prefix.join("current")).unwrap();
            std::os::unix::fs::symlink(format!("versions/{entry}"), prefix.join("current"))
                .unwrap();
        }

        assert_eq!(
            crate::pending_restart(&old, &f.data, "2.0.80").as_deref(),
            Some("2.0.81")
        );
        assert_eq!(
            crate::pending_restart(&prefix.join("current/bin/solstone"), &f.data, "2.0.81"),
            None
        );
        assert_eq!(crate::pending_restart(&old, &f.data, "2.0.81"), None);
        assert_eq!(receipt_tree_prefix(&f.data), Some(prefix.clone()));
        let package = fs::read_to_string(f.data.join("install.conf"))
            .unwrap()
            .replace(
                "[component:journal]\nroute=tree",
                "[component:journal]\nroute=deb",
            );
        fs::write(f.data.join("install.conf"), package).unwrap();
        assert_eq!(receipt_tree_prefix(&f.data), None);
    }

    #[test]
    fn pq_missing_pauses_after_two_runs_and_remove_all_preserves_update_auth() {
        let f = fixture();
        on(&f);
        let mut no_pq = listing("2.0.81-r1", "2.0.81", true);
        no_pq.pq = None;
        let s = seams_for(&f, vec![Ok(no_pq)]);
        let first = run(&f, &s);
        assert_eq!(
            (first.result.as_str(), first.failure, first.paused),
            ("pq-missing", true, false)
        );
        let second = run(&f, &s);
        assert_eq!(
            (second.result.as_str(), second.failure, second.paused),
            ("pq-missing", true, true)
        );

        let auth_file = f.data.join("update-auth/state.json");
        fs::create_dir_all(auth_file.parent().unwrap()).unwrap();
        fs::write(&auth_file, b"{\"v\":1}").unwrap();
        let systemctl = Recording::default();
        remove_all(&f.data, &f.home, &systemctl).unwrap();
        assert!(auth_file.is_file(), "remove_all must preserve update-auth/");
    }

    #[test]
    fn compiled_floor_and_desktop_downgrade_refuse_while_retiring_tmux_succeeds() {
        let f = fixture();
        on(&f);
        // Compiled version 2.0.82 catches tampered lower install-receipt claiming 2.0.80.
        let s = seams_for(&f, vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        let out = UnattendedRun {
            catalogue: &s.catalogue,
            copy_fetch: &s.copy,
            runner: &s.runner,
            probe: &Probe,
            meter: &s.meter,
            floor: &s.floor,
            executable: &f.exe,
            data_dir: &f.data,
            etc_dir: &f.etc,
            now_unix: 1_700_000_000,
        }
        .run_with_compiled_version(Some("2.0.82"));
        assert_eq!(
            (out.result.as_str(), out.failure),
            ("downgrade-refused", true)
        );

        // Add installed desktop 2.0.50 and retired tmux 2.0.20.
        let f2 = fixture();
        on(&f2);
        let mut conf = fs::read_to_string(f2.data.join("install.conf")).unwrap();
        conf.push_str("[component:desktop]\nroute=tree\nstatus=installed\nversion=2.0.50\n");
        conf.push_str("[component:tmux]\nroute=tree\nstatus=installed\nversion=2.0.20\n");
        fs::write(f2.data.join("install.conf"), conf).unwrap();

        let mut down_desktop = listing("2.0.81-r1", "2.0.81", true);
        down_desktop.desktop_version = Some("2.0.49".to_owned());
        let s_down = seams_for(&f2, vec![Ok(down_desktop)]);
        assert_eq!(run(&f2, &s_down).result, "downgrade-refused");

        let mut ok_retire_tmux = listing("2.0.81-r1", "2.0.81", true);
        ok_retire_tmux.desktop_version = Some("2.0.50".to_owned());
        let s_ok = seams_for(&f2, vec![Ok(ok_retire_tmux)]);
        assert_eq!(run(&f2, &s_ok).result, "installed");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn stored_advisory_floor_reauthenticates_pq_offer_and_rejects_forged_or_revoked() {
        use crate::auth::profile::{
            AdvisoryRef, Bundle, DAY, Offer, PRODUCT_LINUX_TREE, Policy, PolicySigner, Release,
            Root, Scope, SigningKey, TYP_POLICY, Target, sha256, sign_offer, sign1,
        };
        let now = 1_800_000_000_u64;
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        let data = dir.path().join("data");
        fs::create_dir_all(journal.join("health")).unwrap();
        let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let root = SigningKey::from_label("saf-root");
        let leaf1 = SigningKey::from_label("saf-leaf1");
        let leaf2 = SigningKey::from_label("saf-leaf2");
        let pin = Root::new(1, root.public_key.clone()).unwrap();
        let scope = vec![Scope {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lanes: vec!["release".to_owned()],
            arches: vec!["aarch64".to_owned(), "x86_64".to_owned()],
        }];
        let doc = format!(
            "{{\"schema_version\":1,\"sequence\":7,\"issued_unix\":{},\"expires_unix\":{},\"journal\":{{\"linux\":{{\"fixed_in\":\"2.0.105\",\"notes\":\"https://solstone.app/security\"}}}},\"clients\":{{}}}}",
            now - 60,
            now + 20 * DAY
        );
        let sig = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            std::io::Cursor::new(doc.as_bytes()),
            Some("solstone security advisory 7"),
            None,
        )
        .unwrap()
        .into_string();
        let doc_sha = sha256(doc.as_bytes());
        let adv_path = format!("security/advisories/{}.json", crate::auth::hex(&doc_sha));

        let pol1 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 1,
            issued: now - 100,
            expires: now + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf1.kid,
                public_key: leaf1.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope.clone(),
            }],
            revoked: vec![],
        };
        let b1 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol1.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (vr1, vp1, vp1_b) =
            crate::auth::profile::verify_bundle_with_policy_bytes(&b1, &pin, now).unwrap();
        crate::auth::commit_verified_trust(&data, &pin, &b1, &vr1, &vp1, &vp1_b).unwrap();

        let offer = Offer {
            product: PRODUCT_LINUX_TREE.to_owned(),
            lane: "release".to_owned(),
            policy_generation: 1,
            sequence: 3,
            issued: now - 30,
            expires: now + 5 * DAY,
            release: Release::new([2, 0, 105], 1),
            targets: vec![Target {
                path: "solstone/release/2.0.105-r1/platform.json".to_owned(),
                kind: "catalogue".to_owned(),
                arch: "any".to_owned(),
                length: 2,
                sha256: sha256(b"{}"),
            }],
            advisories: vec![AdvisoryRef {
                path: adv_path.clone(),
                sequence: 7,
                length: doc.len() as u64,
                sha256: doc_sha,
            }],
        };
        let offer_bytes = sign_offer(&leaf1, &offer).unwrap();
        let offer_sha = crate::auth::hex(&sha256(&offer_bytes));
        let stored_path = journal.join("health/security-advisory.json");

        // Forged cached flags without authentic signed offer bytes return None even with valid minisig.
        fs::write(
            &stored_path,
            serde_json::json!({
                "document": doc,
                "signature": sig,
                "pq_verified": true,
                "lane": "release",
                "advisory_path": adv_path,
                "offer_sha256": offer_sha,
            })
            .to_string(),
        )
        .unwrap();
        let floor = StoredAdvisoryFloor {
            journal: journal.clone(),
            data_dir: data.clone(),
            lane: "release".to_owned(),
            now_unix: now,
        };
        assert_eq!(floor.linux_floor_with_pin(&pin, &kp.pk), None);

        // Full authentic cached offer verifies.
        fs::write(
            &stored_path,
            serde_json::json!({
                "document": doc,
                "signature": sig,
                "pq_verified": true,
                "lane": "release",
                "advisory_path": adv_path,
                "offer_sha256": offer_sha,
                "offer_sequence": 3,
                "offer_hex": crate::auth::hex(&offer_bytes),
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(
            floor.linux_floor_with_pin(&pin, &kp.pk).as_deref(),
            Some("2.0.105")
        );

        // Wrong lane or expired offer returns None.
        let wrong_lane = StoredAdvisoryFloor {
            lane: "staging".to_owned(),
            ..StoredAdvisoryFloor {
                journal: journal.clone(),
                data_dir: data.clone(),
                lane: "release".to_owned(),
                now_unix: now,
            }
        };
        assert_eq!(wrong_lane.linux_floor_with_pin(&pin, &kp.pk), None);
        let expired_offer = StoredAdvisoryFloor {
            journal: journal.clone(),
            data_dir: data.clone(),
            lane: "release".to_owned(),
            now_unix: now + 6 * DAY,
        };
        assert_eq!(expired_offer.linux_floor_with_pin(&pin, &kp.pk), None);

        // Committing a renewed offer (unchanged release, advisory seq 8, floor 2.0.106) over the
        // cached seq-7 journal record resolves the newer floor directly from the lane cache.
        let doc8 = format!(
            "{{\"schema_version\":1,\"sequence\":8,\"issued_unix\":{},\"expires_unix\":{},\"journal\":{{\"linux\":{{\"fixed_in\":\"2.0.106\",\"notes\":\"https://solstone.app/security\"}}}},\"clients\":{{}}}}",
            now - 30,
            now + 20 * DAY
        );
        let sig8 = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            std::io::Cursor::new(doc8.as_bytes()),
            Some("solstone security advisory 8"),
            None,
        )
        .unwrap()
        .into_string();
        let doc8_sha = sha256(doc8.as_bytes());
        let adv8_path = format!("security/advisories/{}.json", crate::auth::hex(&doc8_sha));
        let offer8 = Offer {
            sequence: 4,
            advisories: vec![AdvisoryRef {
                path: adv8_path.clone(),
                sequence: 8,
                length: doc8.len() as u64,
                sha256: doc8_sha,
            }],
            ..offer
        };
        let offer8_bytes = sign_offer(&leaf1, &offer8).unwrap();
        let offer8_sha = crate::auth::hex(&sha256(&offer8_bytes));
        let vo8 =
            crate::auth::verify_offer(&offer8_bytes, &vp1, PRODUCT_LINUX_TREE, "release", now)
                .unwrap();
        crate::auth::commit_verified_offer(
            &data,
            &pin,
            "release",
            &vp1,
            &vp1_b,
            &offer8_bytes,
            &vo8,
            Some(crate::auth::VerifiedAdvisoryCommit {
                sequence: 8,
                document: doc8.as_bytes(),
                signature: sig8.as_bytes(),
            }),
            None,
        )
        .unwrap();
        assert_eq!(
            floor.linux_floor_with_pin(&pin, &kp.pk).as_deref(),
            Some("2.0.106")
        );

        // With a matching same-sequence journal record, tampering lane cache files fails closed
        // without falling back; deleting only the advisory cache file falls back cleanly.
        fs::write(
            &stored_path,
            serde_json::json!({
                "document": doc8,
                "signature": sig8,
                "pq_verified": true,
                "lane": "release",
                "advisory_path": adv8_path,
                "offer_sha256": offer8_sha,
                "offer_sequence": 4,
                "offer_hex": crate::auth::hex(&offer8_bytes),
            })
            .to_string(),
        )
        .unwrap();
        let adv_cache = crate::auth::cached_advisory_path(&data, PRODUCT_LINUX_TREE, "release");
        let sig_cache = crate::auth::cached_advisory_sig_path(&data, PRODUCT_LINUX_TREE, "release");
        let off_cache = crate::auth::cached_offer_path(&data, PRODUCT_LINUX_TREE, "release");
        fs::write(&adv_cache, b"tampered").unwrap();
        assert_eq!(floor.linux_floor_with_pin(&pin, &kp.pk), None);
        fs::write(&adv_cache, doc8.as_bytes()).unwrap();
        fs::write(&sig_cache, b"bad-sig").unwrap();
        assert_eq!(floor.linux_floor_with_pin(&pin, &kp.pk), None);
        fs::write(&sig_cache, sig8.as_bytes()).unwrap();
        fs::write(&off_cache, b"bad-offer").unwrap();
        assert_eq!(floor.linux_floor_with_pin(&pin, &kp.pk), None);
        fs::write(&off_cache, &offer8_bytes).unwrap();
        fs::remove_file(&adv_cache).unwrap();
        assert_eq!(
            floor.linux_floor_with_pin(&pin, &kp.pk).as_deref(),
            Some("2.0.106")
        );
        fs::write(&adv_cache, doc8.as_bytes()).unwrap();
        fs::remove_file(&sig_cache).unwrap();
        assert_eq!(
            floor.linux_floor_with_pin(&pin, &kp.pk).as_deref(),
            Some("2.0.106")
        );
        fs::write(&sig_cache, sig8.as_bytes()).unwrap();

        // Gen-2 policy revoking leaf1 invalidates the cached floor immediately.
        let pol2 = Policy {
            root_generation: 1,
            root_kid: root.kid,
            generation: 2,
            issued: now,
            expires: now + 30 * DAY,
            signers: vec![PolicySigner {
                kid: leaf2.kid,
                public_key: leaf2.public_key.clone(),
                role: "release".to_owned(),
                scopes: scope,
            }],
            revoked: vec![leaf1.kid],
        };
        let b2 = Bundle {
            policy: sign1(&root, TYP_POLICY, &pol2.to_payload()).unwrap(),
            transitions: vec![],
        }
        .encode();
        let (vr2, vp2, vp2_b) =
            crate::auth::profile::verify_bundle_with_policy_bytes(&b2, &pin, now).unwrap();
        crate::auth::commit_verified_trust(&data, &pin, &b2, &vr2, &vp2, &vp2_b).unwrap();
        assert_eq!(floor.linux_floor_with_pin(&pin, &kp.pk), None);
    }

    #[test]
    fn unattended_pq_mixed_service_policies_consolidate_into_one_invocation() {
        let pos = PositiveOwnership {
            route_kind: RouteKind::PlatformTree,
            lane: "release".to_owned(),
            prefix: Some(PathBuf::from("/home/u/.local")),
            platform_prefix: Some(PathBuf::from("/home/u/.local")),
            current_journal_version: "2.0.100".to_owned(),
            current_platform_version: Some("2.0.100-r3".to_owned()),
            pending_package_coordinate: None,
            components: vec![
                crate::ownership::RecordedComponent {
                    name: "journal".to_owned(),
                    route: "tree".to_owned(),
                    policy: ServicePolicy::Start,
                    version: Some("2.0.100".to_owned()),
                },
                crate::ownership::RecordedComponent {
                    name: "desktop".to_owned(),
                    route: "tree".to_owned(),
                    policy: ServicePolicy::NoStart,
                    version: Some("2.0.71".to_owned()),
                },
            ],
        };
        let pq = crate::auth::DelegatedPqContext {
            verifier: PathBuf::from("/home/u/.local/current/bin/solstone-core-sol"),
            trust: PathBuf::from("/tmp/trust.cbor"),
            offer: PathBuf::from("/tmp/offer.cose"),
            state_dir: Some(PathBuf::from("/tmp/data")),
        };
        let inv = crate::delegate::build_platform_mutation_invocation(
            Path::new("/tmp/install.sh"),
            &pos.components,
            pos.platform_prefix.as_deref(),
            "2.0.101-r1",
            &pos.lane,
            crate::delegate::PlatformInvocationMode::Unattended,
            &pq,
        )
        .unwrap();
        assert_eq!(inv.stdin_mode, StdinMode::Closed);
        assert_eq!(inv.components, vec!["journal", "desktop"]);
        assert!(inv.args.windows(2).any(|w| {
            w == [
                OsString::from("--components"),
                OsString::from("journal,desktop"),
            ]
        }));
        assert!(inv.args.windows(2).any(|w| {
            w == [
                OsString::from("--no-start-components"),
                OsString::from("desktop"),
            ]
        }));
        assert!(!inv.args.contains(&OsString::from("--no-start")));
    }

    #[test]
    fn unattended_partial_failure_keeps_new_pending_install() {
        let f = fixture();
        on(&f);
        let pin = crate::auth::active_root_pin().unwrap();
        let prior = crate::auth::PendingInstall {
            coordinate: "2.0.81-r1".to_owned(),
            journal_version: "2.0.81".to_owned(),
            offer_sha256: "c".repeat(64),
            offer_sequence: 1,
            started_unix: 100,
            components: vec!["journal".to_owned()],
        };
        let _ =
            crate::auth::record_pending_install(&f.data, &pin, "release", prior.clone()).unwrap();
        let mut s = seams_for(&f, vec![Ok(listing("2.0.82-r1", "2.0.82", true))]);
        s.runner = Runner(
            Mutex::new(vec![crate::delegate::InstallerOutput {
                success: false,
                exit_code: Some(1),
                stdout: serde_json::to_vec(&serde_json::json!({
                    "status": "failure",
                    "root_code": "component-failed",
                    "mutation_state": "partial",
                }))
                .unwrap(),
                stderr: Vec::new(),
            }]),
            Mutex::new(Vec::new()),
        );
        let step = run(&f, &s);
        assert_eq!(step.result, "component-failed");
        let saved = crate::auth::read_state(&f.data, &pin)
            .unwrap()
            .unwrap()
            .lanes["solstone-linux-tree/release"]
            .pending_install
            .clone()
            .expect("partial failure preserves pending_install for retry");
        assert_eq!(saved.coordinate, "2.0.82-r1");
        assert_ne!(saved, prior);
    }

    #[test]
    fn unattended_skips_busy_when_install_lock_held_and_restores_prior_pending() {
        let f = fixture();
        on(&f);
        let pin = crate::auth::active_root_pin().unwrap();
        let active = crate::auth::PendingInstall {
            coordinate: "2.0.81-r1".to_owned(),
            journal_version: "2.0.81".to_owned(),
            offer_sha256: crate::auth::hex(&crate::auth::sha256(b"fixture-offer")),
            offer_sequence: 1,
            started_unix: 100,
            components: vec!["journal".to_owned()],
        };
        let guard = crate::auth::try_acquire_install_lock(&f.data)
            .unwrap()
            .unwrap();
        let _ =
            crate::auth::record_pending_install(&f.data, &pin, "release", active.clone()).unwrap();
        let s = seams_for(&f, vec![Ok(listing("2.0.81-r1", "2.0.81", true))]);
        let step = run(&f, &s);
        assert_eq!(step.result, "busy");
        assert!(s.runner.1.lock().unwrap().is_empty());
        assert_eq!(
            crate::auth::read_state(&f.data, &pin)
                .unwrap()
                .unwrap()
                .lanes["solstone-linux-tree/release"]
                .pending_install
                .as_ref(),
            Some(&active)
        );
        drop(guard);

        // After active owner dies, a retry returning signature-invalid restores prior pending.
        let prior = crate::auth::PendingInstall {
            coordinate: "2.0.81-r1".to_owned(),
            journal_version: "2.0.81".to_owned(),
            offer_sha256: "c".repeat(64),
            offer_sequence: 1,
            started_unix: 100,
            components: vec!["journal".to_owned()],
        };
        let _ =
            crate::auth::record_pending_install(&f.data, &pin, "release", prior.clone()).unwrap();
        let mut s2 = seams_for(&f, vec![Ok(listing("2.0.82-r1", "2.0.82", true))]);
        s2.runner = Runner(
            Mutex::new(vec![installed(false, "signature-invalid")]),
            Mutex::new(Vec::new()),
        );
        let step2 = run(&f, &s2);
        assert_eq!(step2.result, "signature-invalid");
        assert_eq!(
            crate::auth::read_state(&f.data, &pin)
                .unwrap()
                .unwrap()
                .lanes["solstone-linux-tree/release"]
                .pending_install
                .as_ref(),
            Some(&prior)
        );
    }
}
