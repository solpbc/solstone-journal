// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Account-scoped host storage paths for speech pack data and host-local claim state.
//!
//! Reconstructable model data lives inside the OS account cache directory;
//! durable host-local physical claims, generation inventories, wake watermarks,
//! and operation epochs live separately in durable per-user application data
//! (`state_root`). Neither directory stores authoritative owner intent
//! (`auto_download` / per-language opt-outs travel with each journal's config).
//! Both stay outside journal folders, signed application bundles, and the
//! Windows companion's `%LOCALAPPDATA%\solstone` tree.

use std::io;
use std::path::{Path, PathBuf};

/// Explicit host storage roots for a speech pack store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechPackPaths {
    /// Reconstructable model cache root (`generations/`, `.fetch/`, `damaged/`, `job.json`).
    pub cache_root: PathBuf,
    /// Durable host-local claim, receipt, and operation-epoch state root (`state.json`).
    pub state_root: PathBuf,
}

impl SpeechPackPaths {
    #[must_use]
    pub fn new(cache_root: PathBuf, state_root: PathBuf) -> Self {
        Self {
            cache_root,
            state_root,
        }
    }

    /// Resolve OS-appropriate storage roots for the current account without
    /// creating any directories on disk.
    pub fn for_current_account() -> io::Result<Self> {
        #[cfg(target_os = "linux")]
        {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
            let xdg_cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
            let xdg_data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
            Ok(Self::for_linux_env(
                &home,
                xdg_cache.as_deref(),
                xdg_data.as_deref(),
            ))
        }
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
            Ok(Self::for_macos_home(&home))
        }
        #[cfg(windows)]
        {
            // Reuse solstone-core-installation-identity's spoof-resistant
            // KnownFolder resolution (`<LocalAppData>\solstone-journal\installation-identity\v1`)
            // with zero unsafe code in this crate.
            let owner_base = solstone_core_installation_identity::owner_base()
                .map_err(|err| io::Error::other(err.to_string()))?;
            let journal_root = owner_base
                .path()
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
                .ok_or_else(|| {
                    io::Error::other("installation identity owner_base lacked journal parent")
                })?;
            Ok(Self::for_windows_journal_root(&journal_root))
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "speech pack host storage is unsupported on this target",
            ))
        }
    }

    /// Pure Linux path derivation (accepting explicit env values for parallel-safe testing).
    #[must_use]
    pub fn for_linux_env(
        home: &Path,
        xdg_cache_home: Option<&Path>,
        xdg_data_home: Option<&Path>,
    ) -> Self {
        let is_linux_abs = |p: &Path| {
            !p.as_os_str().is_empty()
                && (p.is_absolute() || p.to_str().is_some_and(|s| s.starts_with('/')))
        };
        let cache_base = xdg_cache_home
            .filter(|p| is_linux_abs(p))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| home.join(".cache"));
        let data_base = xdg_data_home
            .filter(|p| is_linux_abs(p))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| home.join(".local").join("share"));
        Self {
            cache_root: cache_base.join("solstone-journal").join("speech-packs"),
            state_root: data_base.join("solstone-journal").join("speech-packs"),
        }
    }

    /// Pure macOS path derivation.
    #[must_use]
    pub fn for_macos_home(home: &Path) -> Self {
        Self {
            cache_root: home
                .join("Library")
                .join("Caches")
                .join("solstone-journal")
                .join("speech-packs"),
            state_root: home
                .join("Library")
                .join("Application Support")
                .join("solstone-journal")
                .join("speech-packs"),
        }
    }

    /// Pure Windows path derivation rooted under `%LOCALAPPDATA%\solstone-journal`
    /// (distinct from `%LOCALAPPDATA%\solstone`).
    #[must_use]
    pub fn for_windows_journal_root(local_app_data_journal_root: &Path) -> Self {
        Self {
            cache_root: local_app_data_journal_root
                .join("cache")
                .join("speech-packs"),
            state_root: local_app_data_journal_root.join("speech-packs"),
        }
    }

    /// Target path passed to `solstone_core_journal_io::hold_lock` / `lock_is_held`
    /// (which derives the sidecar `<cache_root>/install.lock`).
    #[must_use]
    pub fn install_lock_target(&self) -> PathBuf {
        self.cache_root.join("install")
    }

    /// Path of the durable schema-versioned host-local claim and epoch state file.
    /// Passing this path to `hold_lock` derives `<state_root>/state.json.lock`.
    #[must_use]
    pub fn state_file(&self) -> PathBuf {
        self.state_root.join("state.json")
    }

    /// Advisory active-job progress file paired with `install.lock` liveness.
    #[must_use]
    pub fn job_file(&self) -> PathBuf {
        self.cache_root.join("job.json")
    }

    /// Root directory containing immutable sealed generations (`g-<hash>/`).
    #[must_use]
    pub fn generations_root(&self) -> PathBuf {
        self.cache_root.join("generations")
    }

    /// Root directory containing quarantined damaged generations moved aside by repair.
    #[must_use]
    pub fn damaged_root(&self) -> PathBuf {
        self.cache_root.join("damaged")
    }

    /// Root directory for transfer sidecars (`.part`, `.part.json`, verified pre-seal files).
    #[must_use]
    pub fn fetch_root(&self) -> PathBuf {
        self.cache_root.join(".fetch")
    }

    /// Short, collision-free member transfer destination safe under Windows `MAX_PATH`.
    ///
    /// Uses the first 12 hex characters of the pinned SHA-256 so sibling revisions
    /// with identical filenames (`tokens.txt`, `NOTICE.txt`) never collide while
    /// keeping `resume.rs`'s `.<name>.<64-hex>.part.json` sidecars short. A nested
    /// member is fetched under its own name, without the directories above it.
    #[must_use]
    pub fn fetch_member_destination(&self, sha256: &str, filename: &str) -> PathBuf {
        let prefix_len = sha256.len().min(12);
        let prefix = &sha256[..prefix_len];
        self.fetch_root()
            .join(prefix)
            .join(crate::catalog::member_basename(filename))
    }
}
