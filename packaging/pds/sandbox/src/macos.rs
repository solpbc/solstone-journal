// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    ffi::{CString, c_char},
    io,
    os::unix::ffi::OsStrExt,
};

#[link(name = "sandbox")]
unsafe extern "C" {
    fn sandbox_init_with_parameters(
        profile: *const c_char,
        flags: u64,
        params: *const *const c_char,
        error: *mut *mut c_char,
    ) -> i32;
}

pub fn restrict() -> io::Result<()> {
    let path = CString::new(std::env::current_dir()?.as_os_str().as_bytes())?;
    let params = [c"STORE".as_ptr(), path.as_ptr(), std::ptr::null()];
    let profile = cr#"(version 1)
(deny default)
(import "system.sb")
(allow file-read* file-write* (subpath (param "STORE")))
(allow file-read* (subpath "/System") (subpath "/usr/lib") (subpath "/private/etc/ssl")
    (subpath "/private/var/db/timezone") (subpath "/Library/Keychains")
    (literal "/private/etc/hosts") (literal "/private/etc/resolv.conf") (literal "/private/var/run/resolv.conf") (literal "/dev/urandom"))
(allow sysctl-read)
(allow file-read-metadata)
(allow mach-lookup (global-name "com.apple.trustd") (global-name "com.apple.trustd.agent")
    (global-name "com.apple.SecurityServer") (global-name "com.apple.SystemConfiguration.configd")
    (global-name "com.apple.system.opendirectoryd.libinfo"))
(allow network-outbound (remote tcp) (remote udp) (literal "/private/var/run/mDNSResponder"))
(allow network-bind network-inbound (local ip "localhost:*"))
"#;
    // SAFETY: the NUL terminated parameter array and profile live through the call.
    if unsafe {
        sandbox_init_with_parameters(profile.as_ptr(), 0, params.as_ptr(), std::ptr::null_mut())
    } != 0
    {
        return Err(io::Error::other("PDS sandbox denied"));
    }
    Ok(())
}
