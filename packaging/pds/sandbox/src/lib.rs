// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

// Called before the runtime creates its first worker. Never continue on
// an unsupported host or when a restriction cannot be applied.
pub fn enter() -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    linux::restrict()?;
    #[cfg(target_os = "macos")]
    macos::restrict()?;
    #[cfg(windows)]
    windows::restrict()?;
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    compile_error!("unsupported journal PDS platform");

    // A real cross-boundary read is a stronger startup check than a
    // successful call to the platform API alone.
    for path in ["../control.json", "../../../config/journal.json"] {
        for write in [false, true] {
            let result = std::fs::OpenOptions::new()
                .read(!write)
                .write(write)
                .open(path);
            if !matches!(result,Err(err) if err.kind()==std::io::ErrorKind::PermissionDenied) {
                return Err(std::io::Error::other("PDS confinement unavailable"));
            }
        }
    }
    Ok(())
}
