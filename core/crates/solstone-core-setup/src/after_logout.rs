// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keeps a Linux journal running once its owner logs out.
//!
//! The journal is a systemd user service. systemd stops an account's services
//! after its last session ends, and starts them after a restart only once the
//! account logs in, unless lingering is on for the account. Setup turns it on
//! for a new journal. A journal that was already installed keeps the choice it
//! has, and its owner is told.

use std::path::Path;

use rustix::fs::{AtFlags, CWD, StatxAttributes, StatxFlags, statfs, statx};

use crate::steps::{CommandRequest, CommandRunner};

pub const LOGINCTL: &str = "/usr/bin/loginctl";
/// Needs `sudo` only where the system has no rule letting an account choose for
/// itself, and works with it everywhere.
const KEEP_RUNNING_COMMAND: &str = "sudo loginctl enable-linger $USER";
const STOP_KEEPING_COMMAND: &str = "loginctl disable-linger";
const LOGINCTL_TIMEOUT_SECONDS: u64 = 10;

/// Whether the journal stops when its owner logs out, and lingering would keep
/// it running. `loginctl` runs the program with these arguments and returns its
/// standard output, or `None` when it fails. No usable answer is `false`.
pub fn stops_after_logout(
    home: &Path,
    loginctl: &mut dyn FnMut(&[&str]) -> Option<String>,
) -> bool {
    let uid = rustix::process::geteuid().as_raw().to_string();
    !opens_at_login(home)
        && loginctl(&["show-user", &uid, "--property=Linger"])
            .is_some_and(|answer| answer.trim() == "Linger=no")
}

/// Whether the home folder stays closed until its owner logs in, as fscrypt,
/// eCryptfs and systemd-homed keep it. With lingering on, systemd starts the
/// account's services at boot, finds none in a closed home, and doesn't look again
/// at login. Such a journal has to start at login.
fn opens_at_login(home: &Path) -> bool {
    const ECRYPTFS_MAGIC: u32 = 0xf15f;
    // The accounts systemd-homed gives out.
    const HOMED_UIDS: std::ops::RangeInclusive<u32> = 60001..=60513;
    HOMED_UIDS.contains(&rustix::process::geteuid().as_raw())
        || has_attribute(home, StatxAttributes::ENCRYPTED)
        || statfs(home).is_ok_and(|system| system.f_type as u32 == ECRYPTFS_MAGIC)
}

fn has_attribute(home: &Path, attribute: StatxAttributes) -> bool {
    statx(CWD, home, AtFlags::empty(), StatxFlags::empty())
        .is_ok_and(|home| home.stx_attributes.contains(attribute))
}

/// What to tell an owner whose journal stops when they log out.
#[must_use]
pub fn stops_after_logout_line() -> String {
    solstone_core_cli_copy::display(
        "journal.cli.setup.after.logout.stops",
        [("command", &KEEP_RUNNING_COMMAND)],
    )
}

fn loginctl(runner: &mut dyn CommandRunner, args: &[&str]) -> Option<String> {
    runner
        .run(&CommandRequest {
            program: LOGINCTL.into(),
            args: args.iter().map(|value| (*value).to_owned()).collect(),
            timeout_seconds: Some(LOGINCTL_TIMEOUT_SECONDS),
            idle_timeout_seconds: None,
            env: Vec::new(),
        })
        .ok()
        .filter(|output| output.exit_code == 0 && !output.timed_out)
        .map(|output| output.stdout)
}

pub(crate) fn setup_stops_after_logout(home: &Path, runner: &mut dyn CommandRunner) -> bool {
    stops_after_logout(home, &mut |args| loginctl(runner, args))
}

/// Turn lingering on for a new journal, and return what to tell its owner. A
/// system that refuses leaves it off, and setup's closing lines say what to run.
pub(crate) fn keep_new_journal_running(
    home: &Path,
    runner: &mut dyn CommandRunner,
) -> Option<String> {
    // A home that is a mount of its own is usually mounted at boot, but can also be
    // opened by a login, as `pam_mount` does. Setup can't tell, so its owner chooses.
    if has_attribute(home, StatxAttributes::MOUNT_ROOT) || !setup_stops_after_logout(home, runner) {
        return None;
    }
    loginctl(runner, &["--no-ask-password", "enable-linger"])?;
    (!setup_stops_after_logout(home, runner)).then(|| {
        solstone_core_cli_copy::display(
            "journal.cli.setup.after.logout.keeps.running",
            [("command", &STOP_KEEPING_COMMAND)],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lingering_that_is_off_stops_the_journal() {
        let home = tempfile::tempdir().unwrap();
        let ask = |answer: Option<&str>| {
            stops_after_logout(home.path(), &mut |_| answer.map(str::to_owned))
        };
        assert!(ask(Some("Linger=no\n")));
        assert!(!ask(Some("Linger=yes\n")));
        assert!(!ask(Some("{}")));
        assert!(!ask(None));
    }

    #[test]
    fn the_owner_of_a_home_that_is_its_own_mount_is_told_and_chooses() {
        struct Unreachable;
        impl CommandRunner for Unreachable {
            fn run(&mut self, _: &CommandRequest) -> Result<crate::steps::CommandOutput, String> {
                panic!("setup must not change this account");
            }
        }
        // `/proc` is a mount of its own on every Linux system.
        let home = Path::new("/proc");
        assert!(keep_new_journal_running(home, &mut Unreachable).is_none());
        assert!(stops_after_logout(home, &mut |_| Some(
            "Linger=no\n".into()
        )));
    }
}
