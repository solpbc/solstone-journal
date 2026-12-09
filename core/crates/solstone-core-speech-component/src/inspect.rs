// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only component inspection, transfer/disk planning, and RAII shared use leases.

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::fs::{self, File};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::io::{self, Read};
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::sync::Mutex;
use std::time::Duration;

use solstone_core_assets::RuntimeFetchHandle;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use solstone_core_journal_io::{
    FileLock, LockError, LockOptions,
    disk_space::{available_disk_bytes, same_filesystem_volume},
    hold_shared_lock,
};
use solstone_core_speech_wire::VerifiedComponent;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use solstone_core_speech_wire::{
    COMPONENT_MANIFEST_FILENAME, MAX_COMPONENT_MANIFEST_BYTES, sha256_hex, verify_disjoint_roots,
    verify_installed_component,
};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::paths::{
    check_existing_plain_dir, ensure_owned_plain_dir, existing_ancestor, fetch_archive_path,
    fetch_root, is_reparse_or_symlink, use_lock_path, validate_roots_and_ancestors,
};
use crate::spec::SpeechComponentSpec;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::spec::{COMPONENT_DISK_HEADROOM_BYTES, host_component_target};

/// Default timeout for acquiring a shared component use lease (`C2`).
pub const DEFAULT_USE_LEASE_TIMEOUT: Duration = Duration::from_secs(5);

/// Read-only inspection result separating settled installation, clean absence,
/// and integrity/structural invalidity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComponentInspectStatus {
    /// Verified installed component on disk (0 network bytes, 0 disk growth).
    Installed(Box<VerifiedComponent>),
    /// Clean host: target/pin/roots valid, `<manifest_sha256>` absent.
    Absent,
    /// Present-but-corrupt/tampered, or structural/host/root mismatch.
    Invalid {
        code: &'static str,
        /// `true` solely for on-disk corruption/tamper at `<manifest_sha256>`
        /// (`"speech_runtime_manifest_mismatch"`, `"speech_runtime_component_invalid"`).
        /// `false` for structural/config/host mismatches.
        repairable: bool,
    },
}

/// Read-only transfer and disk-space plan for one component specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentInstallPlan {
    pub status: ComponentInspectStatus,
    pub archive_bytes: Option<u64>,
    pub retained_partial_bytes: u64,
    /// `Some(0)` on verified cache hit; `Some(archive_bytes - retained_partial_bytes)`
    /// when `Absent` (or repairable `Invalid`) with known archive size; `None` otherwise.
    pub incremental_network_bytes: Option<u64>,
    /// Uncompressed size of `component-manifest.json` plus all declared members.
    pub unpacked_bytes: u64,
    /// Distinct from wire transfer bytes: `0` when `Installed`; otherwise
    /// `remaining_archive_bytes + unpacked_bytes + COMPONENT_DISK_HEADROOM_BYTES`.
    pub required_disk_bytes: u64,
    pub free_space_bytes: Option<u64>,
    pub same_volume_as_cache: Option<bool>,
}

/// Abstraction over filesystem capacity and volume checks for deterministic tests.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub trait ComponentDiskSpaceProvider: Send + Sync {
    fn available_bytes(&self, path: &Path) -> io::Result<u64>;
    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool>;
}

/// Default OS disk-space provider backed by `solstone-core-journal-io::disk_space`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct OsDiskSpaceProvider;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl ComponentDiskSpaceProvider for OsDiskSpaceProvider {
    fn available_bytes(&self, path: &Path) -> io::Result<u64> {
        let anchor = existing_ancestor(path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no existing ancestor for disk-space check",
            )
        })?;
        available_disk_bytes(&anchor)
    }

    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool> {
        let aa = existing_ancestor(a).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no existing ancestor for component volume check",
            )
        })?;
        let bb = existing_ancestor(b).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no existing ancestor for cache volume check",
            )
        })?;
        same_filesystem_volume(&aa, &bb)
    }
}

/// Shared RAII use lease protecting an installed component generation from
/// concurrent repair/quarantine while a worker session is active.
///
/// Wraps `FileLock` in `Mutex` so the lease is `Send + Sync + 'static` across
/// Linux, macOS, and Windows.
#[derive(Debug)]
pub struct ComponentUseLease {
    manifest_sha256: String,
    component_dir: PathBuf,
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    _guard: Mutex<FileLock>,
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    _guard: (),
}

impl ComponentUseLease {
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    #[must_use]
    pub fn component_dir(&self) -> &Path {
        &self.component_dir
    }
}

/// Read-only inspection of `<data_root>/components/speech-worker/<manifest_sha256>`.
/// Creates zero directories and zero lock files on clean/empty hosts.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub fn inspect_component(
    data_root: &Path,
    spec: &SpeechComponentSpec,
    cache_root: Option<&Path>,
) -> ComponentInspectStatus {
    if host_component_target() != Some(spec.manifest().target.as_str()) {
        return ComponentInspectStatus::Invalid {
            code: "speech_runtime_target_mismatch",
            repairable: false,
        };
    }
    if let Err(code) = validate_roots_and_ancestors(data_root, cache_root) {
        return ComponentInspectStatus::Invalid {
            code,
            repairable: false,
        };
    }

    let dir = spec.component_dir(data_root);
    let dir_meta = match fs::symlink_metadata(&dir) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return ComponentInspectStatus::Absent,
        Err(_) => {
            return ComponentInspectStatus::Invalid {
                code: "speech_runtime_component_invalid",
                repairable: true,
            };
        }
    };
    if !dir_meta.file_type().is_dir() || is_reparse_or_symlink(&dir_meta) {
        return ComponentInspectStatus::Invalid {
            code: "speech_runtime_component_invalid",
            repairable: true,
        };
    }

    if let Err(code) = verify_manifest_raw_bytes(&dir, spec) {
        return ComponentInspectStatus::Invalid {
            code,
            repairable: true,
        };
    }

    let verified = match verify_installed_component(&dir, spec.manifest()) {
        Ok(v) => v,
        Err(_) => {
            return ComponentInspectStatus::Invalid {
                code: "speech_runtime_component_invalid",
                repairable: true,
            };
        }
    };

    if let Some(cache) = cache_root
        && fs::symlink_metadata(cache).is_ok()
        && verify_disjoint_roots(&verified.root, cache).is_err()
    {
        return ComponentInspectStatus::Invalid {
            code: "speech_runtime_roots_overlap",
            repairable: false,
        };
    }

    ComponentInspectStatus::Installed(Box::new(verified))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[must_use]
pub fn inspect_component(
    _data_root: &Path,
    _spec: &SpeechComponentSpec,
    _cache_root: Option<&Path>,
) -> ComponentInspectStatus {
    ComponentInspectStatus::Invalid {
        code: "speech_runtime_target_mismatch",
        repairable: false,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn verify_manifest_raw_bytes(
    component_dir: &Path,
    spec: &SpeechComponentSpec,
) -> Result<(), &'static str> {
    let manifest_path = component_dir.join(COMPONENT_MANIFEST_FILENAME);
    let meta =
        fs::symlink_metadata(&manifest_path).map_err(|_| "speech_runtime_manifest_mismatch")?;
    if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
        return Err("speech_runtime_manifest_mismatch");
    }
    if meta.len() == 0
        || meta.len() > MAX_COMPONENT_MANIFEST_BYTES
        || meta.len() != spec.manifest_raw_bytes_len()
    {
        return Err("speech_runtime_manifest_mismatch");
    }
    let file = File::open(&manifest_path).map_err(|_| "speech_runtime_manifest_mismatch")?;
    let fd_meta = file
        .metadata()
        .map_err(|_| "speech_runtime_manifest_mismatch")?;
    if !fd_meta.file_type().is_file() || fd_meta.len() != spec.manifest_raw_bytes_len() {
        return Err("speech_runtime_manifest_mismatch");
    }
    let mut raw = Vec::with_capacity(spec.manifest_raw_bytes_len() as usize);
    file.take(MAX_COMPONENT_MANIFEST_BYTES.saturating_add(1))
        .read_to_end(&mut raw)
        .map_err(|_| "speech_runtime_manifest_mismatch")?;
    if raw.len() as u64 != spec.manifest_raw_bytes_len()
        || sha256_hex(&raw) != spec.manifest_sha256()
    {
        return Err("speech_runtime_manifest_mismatch");
    }
    Ok(())
}

/// Read-only transfer and disk-space plan. Creates zero directories and zero lock files.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub fn plan_component_install(
    data_root: &Path,
    spec: &SpeechComponentSpec,
    fetch_handle: Option<&RuntimeFetchHandle>,
    cache_root: Option<&Path>,
    disk_space: &dyn ComponentDiskSpaceProvider,
) -> ComponentInstallPlan {
    let mut status = inspect_component(data_root, spec, cache_root);
    if let Some(handle) = fetch_handle
        && let Err(code) = spec.validate_fetch_handle(handle)
    {
        status = ComponentInspectStatus::Invalid {
            code,
            repairable: false,
        };
    }

    let archive_bytes = spec.effective_archive_bytes(fetch_handle);
    let archive_sha256 = spec.effective_archive_sha256(fetch_handle);
    let unpacked_bytes = spec.unpacked_bytes();
    let comp_root = crate::paths::components_root(data_root);
    let free_space_bytes = disk_space.available_bytes(&comp_root).ok();
    let same_volume_as_cache = cache_root.and_then(|c| disk_space.same_volume(&comp_root, c).ok());

    match &status {
        ComponentInspectStatus::Installed(_) => ComponentInstallPlan {
            status,
            archive_bytes,
            retained_partial_bytes: 0,
            incremental_network_bytes: Some(0),
            unpacked_bytes,
            required_disk_bytes: 0,
            free_space_bytes,
            same_volume_as_cache,
        },
        ComponentInspectStatus::Absent
        | ComponentInspectStatus::Invalid {
            repairable: true, ..
        } => {
            let retained_partial_bytes = match (archive_bytes, archive_sha256) {
                (Some(size), Some(sha)) => {
                    let archive_path = fetch_archive_path(data_root, sha, spec.archive_format());
                    let fetch_dir = fetch_root(data_root);
                    let fetch_safe =
                        check_existing_plain_dir(&fetch_dir, "speech_runtime_ancestor_symlink")
                            .is_ok()
                            && archive_path.parent().is_some_and(|p| {
                                check_existing_plain_dir(p, "speech_runtime_ancestor_symlink")
                                    .is_ok()
                            });
                    if fetch_safe {
                        solstone_core_artifact_download::retained_prefix_bytes_with_cancel(
                            &archive_path,
                            sha,
                            size,
                            None,
                        )
                        .unwrap_or(0)
                        .min(size)
                    } else {
                        0
                    }
                }
                _ => 0,
            };
            let remaining_archive =
                archive_bytes.map(|total| total.saturating_sub(retained_partial_bytes));
            let required_disk_bytes = remaining_archive
                .unwrap_or(0)
                .saturating_add(unpacked_bytes)
                .saturating_add(COMPONENT_DISK_HEADROOM_BYTES);
            ComponentInstallPlan {
                status,
                archive_bytes,
                retained_partial_bytes,
                incremental_network_bytes: remaining_archive,
                unpacked_bytes,
                required_disk_bytes,
                free_space_bytes,
                same_volume_as_cache,
            }
        }
        ComponentInspectStatus::Invalid {
            repairable: false, ..
        } => ComponentInstallPlan {
            status,
            archive_bytes,
            retained_partial_bytes: 0,
            incremental_network_bytes: None,
            unpacked_bytes,
            required_disk_bytes: 0,
            free_space_bytes,
            same_volume_as_cache,
        },
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[must_use]
pub fn plan_component_install(
    _data_root: &Path,
    spec: &SpeechComponentSpec,
    fetch_handle: Option<&RuntimeFetchHandle>,
    _cache_root: Option<&Path>,
) -> ComponentInstallPlan {
    ComponentInstallPlan {
        status: ComponentInspectStatus::Invalid {
            code: "speech_runtime_target_mismatch",
            repairable: false,
        },
        archive_bytes: spec.effective_archive_bytes(fetch_handle),
        retained_partial_bytes: 0,
        incremental_network_bytes: None,
        unpacked_bytes: spec.unpacked_bytes(),
        required_disk_bytes: 0,
        free_space_bytes: None,
        same_volume_as_cache: None,
    }
}

/// Acquire a shared `C2` use lease and verify the installed component once under
/// the held lock so `C2` remains held continuously from verification through worker exit.
///
/// Fails cleanly with `"speech_runtime_missing"` and zero `.locks/` creation when the
/// component directory does not exist.
pub fn acquire_use_lease(
    data_root: &Path,
    spec: &SpeechComponentSpec,
    cache_root: Option<&Path>,
) -> Result<(VerifiedComponent, ComponentUseLease), &'static str> {
    acquire_use_lease_with_timeout(data_root, spec, cache_root, DEFAULT_USE_LEASE_TIMEOUT)
}

/// Variant of [`acquire_use_lease`] with an explicit lock wait budget.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub fn acquire_use_lease_with_timeout(
    data_root: &Path,
    spec: &SpeechComponentSpec,
    cache_root: Option<&Path>,
    timeout: Duration,
) -> Result<(VerifiedComponent, ComponentUseLease), &'static str> {
    if host_component_target() != Some(spec.manifest().target.as_str()) {
        return Err("speech_runtime_target_mismatch");
    }
    validate_roots_and_ancestors(data_root, cache_root)?;

    let dir = spec.component_dir(data_root);
    match fs::symlink_metadata(&dir) {
        Ok(meta) => {
            if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
                return Err("speech_runtime_component_invalid");
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err("speech_runtime_missing");
        }
        Err(_) => return Err("speech_runtime_component_invalid"),
    }

    ensure_owned_plain_dir(data_root, &[".locks"])?;
    let lock_target = use_lock_path(data_root, spec.manifest_sha256());
    let guard = hold_shared_lock(
        &lock_target,
        LockOptions {
            timeout,
            ..LockOptions::default()
        },
    )
    .map_err(|err| match err {
        LockError::Timeout(_) => "speech_runtime_busy",
        _ => "speech_runtime_install_failed",
    })?;

    match inspect_component(data_root, spec, cache_root) {
        ComponentInspectStatus::Installed(verified) => {
            let lease = ComponentUseLease {
                manifest_sha256: spec.manifest_sha256().to_owned(),
                component_dir: verified.root.clone(),
                _guard: Mutex::new(guard),
            };
            Ok((*verified, lease))
        }
        ComponentInspectStatus::Absent => Err("speech_runtime_missing"),
        ComponentInspectStatus::Invalid { code, .. } => Err(code),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub fn acquire_use_lease_with_timeout(
    _data_root: &Path,
    _spec: &SpeechComponentSpec,
    _cache_root: Option<&Path>,
    _timeout: Duration,
) -> Result<(VerifiedComponent, ComponentUseLease), &'static str> {
    Err("speech_runtime_target_mismatch")
}
