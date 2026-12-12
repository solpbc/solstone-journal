// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs::OpenOptions;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;

// Linux UAPI landlock.h. ABI 3 adds truncate. Scope all filesystem
// operations, granting only database operations below the working directory.
const READ: u64 = 1 << 2;
const DIR: u64 = 1 << 3;
const HANDLED: u64 = (1 << 15) - 1;
const DATA: u64 =
    READ | DIR | (1 << 1) | (1 << 4) | (1 << 5) | (1 << 7) | (1 << 8) | (1 << 13) | (1 << 14);

#[repr(C, packed)]
struct PathBeneath {
    access: u64,
    parent: i32,
}

fn check(rc: libc::c_long) -> io::Result<libc::c_long> {
    if rc < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(rc)
    }
}

pub fn restrict() -> io::Result<()> {
    // SAFETY: no borrowed data outlives a syscall. Kernel descriptors are
    // converted to owned handles only after checking the return value.
    unsafe {
        check(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) as _)?;
        check(libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) as _)?;
        let rules = OwnedFd::from_raw_fd(check(libc::syscall(
            libc::SYS_landlock_create_ruleset,
            &HANDLED,
            size_of::<u64>(),
            0u32,
        ))? as i32);
        for path in [
            ".",
            "/etc/resolv.conf",
            "/etc/hosts",
            "/etc/nsswitch.conf",
            "/etc/gai.conf",
            "/etc/host.conf",
            "/etc/ssl/certs",
            "/etc/pki/tls/certs",
            "/etc/pki/ca-trust/extracted",
            "/etc/localtime",
            "/dev/urandom",
            "/dev/random",
        ] {
            let file = match OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_PATH)
                .open(path)
            {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                other => other?,
            };
            let access = if path == "." {
                DATA
            } else if file.metadata()?.is_dir() {
                READ | DIR
            } else {
                READ
            };
            let rule = PathBeneath {
                access,
                parent: file.as_raw_fd(),
            };
            check(libc::syscall(
                libc::SYS_landlock_add_rule,
                rules.as_raw_fd(),
                1u32,
                &rule,
                0u32,
            ))?;
        }
        check(libc::syscall(
            libc::SYS_landlock_restrict_self,
            rules.as_raw_fd(),
            0u32,
        ))?;
    }
    Ok(())
}
