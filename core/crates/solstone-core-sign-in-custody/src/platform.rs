// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-platform key guards.

use crate::guard::KeyGuard;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// Mechanisms worth probing on this host.
pub(crate) fn candidates() -> Vec<Box<dyn KeyGuard>> {
    #[cfg(target_os = "linux")]
    {
        linux::candidates()
    }
    #[cfg(target_os = "macos")]
    {
        macos::candidates()
    }
    #[cfg(windows)]
    {
        windows::candidates()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Vec::new()
    }
}

/// A named mechanism, constructed without probing (to open a saved key).
pub(crate) fn by_name(name: &str) -> Option<Box<dyn KeyGuard>> {
    #[cfg(target_os = "linux")]
    {
        linux::by_name(name)
    }
    #[cfg(target_os = "macos")]
    {
        macos::by_name(name)
    }
    #[cfg(windows)]
    {
        windows::by_name(name)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = name;
        None
    }
}
