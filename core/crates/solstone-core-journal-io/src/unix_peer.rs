// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Kernel-recorded peer effective UID checks for connected Unix domain sockets.

use std::io;
use std::os::fd::BorrowedFd;

/// Pure predicate matching an observed peer UID result against `expected`.
///
/// Any error fails closed (`false`).
#[must_use]
pub fn peer_uid_matches(observed: io::Result<u32>, expected: u32) -> bool {
    matches!(observed, Ok(uid) if uid == expected)
}

/// Effective UID of the current process.
#[must_use]
#[allow(unsafe_code)]
pub fn current_effective_uid() -> u32 {
    // SAFETY: `geteuid` is thread-safe, takes no pointers, and cannot fail.
    unsafe { libc::geteuid() }
}

/// Read the kernel-recorded effective UID of the connected Unix stream peer.
///
/// Fails closed on any syscall error or unexpected credential size.
#[allow(unsafe_code)]
pub fn unix_peer_uid(fd: BorrowedFd<'_>) -> io::Result<u32> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::fd::AsRawFd as _;

        let mut cred = libc::ucred {
            pid: 0,
            uid: 0,
            gid: 0,
        };
        let expected_len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let mut len = expected_len;
        // SAFETY: `cred` is initialized and writable for `expected_len` bytes,
        // and `len` is initialized to that exact size for `getsockopt`.
        let rc = unsafe {
            libc::getsockopt(
                fd.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&raw mut cred).cast(),
                &raw mut len,
            )
        };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        if len != expected_len {
            return Err(io::Error::other("unexpected SO_PEERCRED length"));
        }
        Ok(cred.uid)
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        use std::os::fd::AsRawFd as _;

        let mut euid: libc::uid_t = 0;
        let mut egid: libc::gid_t = 0;
        // SAFETY: `euid` and `egid` are valid initialized out-parameters.
        let rc = unsafe { libc::getpeereid(fd.as_raw_fd(), &raw mut euid, &raw mut egid) };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(euid)
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )))]
    {
        let _ = fd;
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}

/// Returns `true` iff the connected Unix socket peer runs with our effective UID.
#[must_use]
pub fn unix_peer_is_current_user(fd: BorrowedFd<'_>) -> bool {
    peer_uid_matches(unix_peer_uid(fd), current_effective_uid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::AsFd as _;
    use std::os::unix::net::UnixStream;

    #[test]
    fn unix_peer_uid_matches_current_user_on_connected_pair() {
        let (a, b) = UnixStream::pair().expect("socket pair");
        let euid = current_effective_uid();
        assert_eq!(unix_peer_uid(a.as_fd()).expect("peer uid a"), euid);
        assert_eq!(unix_peer_uid(b.as_fd()).expect("peer uid b"), euid);
        assert!(unix_peer_is_current_user(a.as_fd()));
        assert!(unix_peer_is_current_user(b.as_fd()));
    }

    #[test]
    fn peer_uid_matches_fails_closed_on_mismatch_or_error() {
        assert!(peer_uid_matches(Ok(1000), 1000));
        assert!(!peer_uid_matches(Ok(1001), 1000));
        assert!(!peer_uid_matches(
            Err(io::Error::from(io::ErrorKind::PermissionDenied)),
            1000
        ));
    }
}
