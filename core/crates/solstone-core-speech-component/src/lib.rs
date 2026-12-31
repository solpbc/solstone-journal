// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authenticated on-demand installer, bounded archive extractor, and RAII shared
//! use leases for optional native `solstone-speech-worker` components.
//!
//! Executable components live in an account-scoped directory strictly separate
//! from writable model caches and journal folders:
//! `<data_root>/components/speech-worker/<manifest_sha256>/`.
//!
//! This crate contains zero `unsafe` code, zero compiled pin catalogs, and zero
//! desktop download/decompression dependencies on non-desktop targets.

#![forbid(unsafe_code)]

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod extract;
mod inspect;
mod installer;
mod paths;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
mod removal;
mod spec;

#[cfg(test)]
mod tests;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use inspect::{ComponentDiskSpaceProvider, OsDiskSpaceProvider};
pub use inspect::{
    ComponentInspectStatus, ComponentInstallPlan, ComponentUseLease, DEFAULT_USE_LEASE_TIMEOUT,
    acquire_use_lease, acquire_use_lease_with_timeout, inspect_component, plan_component_install,
};
#[cfg(all(
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
pub use installer::LoopbackFetchTransport;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use installer::{ComponentFetchTransport, DownloadReceipt, ProductionFetchTransport};
pub use installer::{
    ComponentInstallOutcome, ComponentInstallPhase, ComponentInstallProgress,
    ComponentInstallRequest, ComponentProgressCallback, SpeechComponentInstaller,
};
pub use paths::{component_dir, components_root};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub use removal::{ComponentRemoval, remove_component};
pub use spec::{
    COMPONENT_DISK_HEADROOM_BYTES, COMPONENTS_SUBDIR, ComponentArchiveFormat,
    MAX_TAR_TRAILING_ZERO_BYTES, MAX_ZSTD_WINDOW_BYTES, SPEECH_WORKER_SUBDIR, SpeechComponentSpec,
    host_component_target,
};

// Compile-time thread-safety contract across Linux, macOS, Windows, and mobile targets.
const _: () = {
    const fn assert_send_sync_static<T: Send + Sync + 'static>() {}
    assert_send_sync_static::<ComponentArchiveFormat>();
    assert_send_sync_static::<SpeechComponentSpec>();
    assert_send_sync_static::<ComponentInspectStatus>();
    assert_send_sync_static::<ComponentInstallPlan>();
    assert_send_sync_static::<ComponentInstallPhase>();
    assert_send_sync_static::<ComponentInstallProgress>();
    assert_send_sync_static::<ComponentInstallOutcome>();
    assert_send_sync_static::<ComponentUseLease>();
    assert_send_sync_static::<SpeechComponentInstaller>();
};
