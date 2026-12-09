// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Immutable speech component specification, target-to-format mapping, and
//! typed `RuntimeFetchHandle` validation.

use std::path::{Path, PathBuf};

use solstone_core_assets::RuntimeFetchHandle;
use solstone_core_speech_wire::{
    MAX_COMPONENT_MANIFEST_BYTES, SpeechComponentManifest, is_valid_sha256_hex, sha256_hex,
    validate_component_manifest,
};

/// Top-level subdirectory under `<data_root>` for executable components.
pub const COMPONENTS_SUBDIR: &str = "components";
/// Component-family subdirectory under `<data_root>/components/`.
pub const SPEECH_WORKER_SUBDIR: &str = "speech-worker";
/// Safety disk headroom reserved alongside archive remainder and unpacked files (16 MiB).
pub const COMPONENT_DISK_HEADROOM_BYTES: u64 = 16 * 1024 * 1024;
/// Upper bound on Zstandard frame decompression window memory (16 MiB).
pub const MAX_ZSTD_WINDOW_BYTES: u64 = 16 * 1024 * 1024;
/// Upper bound on trailing NUL tar EOF padding bytes drained after archive entries (64 KiB).
pub const MAX_TAR_TRAILING_ZERO_BYTES: u64 = 64 * 1024;

/// Approved host archive container format for an optional native speech component.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ComponentArchiveFormat {
    /// Zstandard-compressed POSIX/PAX tar archive (`.tar.zst`) for Linux and macOS.
    TarZst,
    /// Deflate/Stored ZIP archive (`.zip`) for Windows.
    Zip,
}

impl ComponentArchiveFormat {
    /// Resolve the single approved archive format for a supported target identifier.
    #[must_use]
    pub fn for_target(target: &str) -> Option<Self> {
        match target {
            "linux-x86_64" | "linux-aarch64" | "macos-arm64" => Some(Self::TarZst),
            "windows-x86_64" | "windows-aarch64" => Some(Self::Zip),
            _ => None,
        }
    }

    /// Expected lowercase filename suffix for this archive format.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::TarZst => ".tar.zst",
            Self::Zip => ".zip",
        }
    }

    /// Deterministic local archive filename inside the resumable fetch workspace.
    #[must_use]
    pub const fn fetch_filename(self) -> &'static str {
        match self {
            Self::TarZst => "archive.tar.zst",
            Self::Zip => "archive.zip",
        }
    }
}

/// Target identifier for the current compiled desktop host, or `None` on unsupported targets.
#[must_use]
pub const fn host_component_target() -> Option<&'static str> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("linux-x86_64")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Some("linux-aarch64")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Some("macos-arm64")
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Some("windows-x86_64")
    }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        Some("windows-aarch64")
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
    )))]
    {
        None
    }
}

/// Immutable expected specification for one native speech component generation.
///
/// Constructed from exact raw `component-manifest.json` bytes so manifest digest,
/// byte length, schema validity, target/format binding, and optional archive pin
/// invariants hold by construction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpeechComponentSpec {
    manifest_sha256: String,
    manifest: SpeechComponentManifest,
    manifest_raw_bytes_len: u64,
    archive_format: ComponentArchiveFormat,
    archive_bytes: Option<u64>,
    archive_sha256: Option<String>,
}

impl SpeechComponentSpec {
    /// Parse and validate an immutable expected component specification from raw
    /// `component-manifest.json` bytes.
    pub fn from_manifest_json(raw: &[u8]) -> Result<Self, &'static str> {
        let raw_len = u64::try_from(raw.len()).unwrap_or(u64::MAX);
        if raw_len == 0 || raw_len > MAX_COMPONENT_MANIFEST_BYTES {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        let manifest: SpeechComponentManifest =
            serde_json::from_slice(raw).map_err(|_| "speech_runtime_manifest_pin_invalid")?;
        validate_component_manifest(&manifest)
            .map_err(|_| "speech_runtime_manifest_pin_invalid")?;
        let Some(archive_format) = ComponentArchiveFormat::for_target(&manifest.target) else {
            return Err("speech_runtime_manifest_pin_invalid");
        };
        let manifest_sha256 = sha256_hex(raw);
        if !is_valid_sha256_hex(&manifest_sha256) {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        Ok(Self {
            manifest_sha256,
            manifest,
            manifest_raw_bytes_len: raw_len,
            archive_format,
            archive_bytes: None,
            archive_sha256: None,
        })
    }

    /// Attach pinned compressed archive size and SHA-256 digest for read-only
    /// transfer estimation and partial-resume detection before a handle is minted.
    pub fn with_archive_pin(
        mut self,
        bytes: u64,
        sha256: impl Into<String>,
    ) -> Result<Self, &'static str> {
        let sha256 = sha256.into();
        if bytes == 0 || !is_valid_sha256_hex(&sha256) {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        if let Some(manifest_cb) = self.manifest.compressed_download_bytes()
            && manifest_cb != bytes
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        self.archive_bytes = Some(bytes);
        self.archive_sha256 = Some(sha256);
        Ok(self)
    }

    /// Lowercase 64-hex SHA-256 digest of the exact raw `component-manifest.json` bytes.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// Validated component manifest.
    #[must_use]
    pub const fn manifest(&self) -> &SpeechComponentManifest {
        &self.manifest
    }

    /// Exact byte length of the pinned raw `component-manifest.json`.
    #[must_use]
    pub const fn manifest_raw_bytes_len(&self) -> u64 {
        self.manifest_raw_bytes_len
    }

    /// Approved archive format bound to `manifest().target`.
    #[must_use]
    pub const fn archive_format(&self) -> ComponentArchiveFormat {
        self.archive_format
    }

    /// Pinned compressed archive byte length if explicitly attached.
    #[must_use]
    pub const fn archive_bytes(&self) -> Option<u64> {
        self.archive_bytes
    }

    /// Pinned compressed archive lowercase 64-hex SHA-256 if explicitly attached.
    #[must_use]
    pub fn archive_sha256(&self) -> Option<&str> {
        self.archive_sha256.as_deref()
    }

    /// Effective compressed archive size from the typed handle, manifest, or explicit pin.
    #[must_use]
    pub fn effective_archive_bytes(&self, handle: Option<&RuntimeFetchHandle>) -> Option<u64> {
        handle
            .map(RuntimeFetchHandle::size_bytes)
            .or_else(|| self.manifest.compressed_download_bytes())
            .or(self.archive_bytes)
    }

    /// Effective compressed archive lowercase 64-hex SHA-256 from the typed handle or explicit pin.
    #[must_use]
    pub fn effective_archive_sha256<'a>(
        &'a self,
        handle: Option<&'a RuntimeFetchHandle>,
    ) -> Option<&'a str> {
        handle
            .map(RuntimeFetchHandle::sha256)
            .or(self.archive_sha256.as_deref())
    }

    /// Total uncompressed bytes of `component-manifest.json` plus all declared members.
    #[must_use]
    pub fn unpacked_bytes(&self) -> u64 {
        self.manifest
            .files
            .iter()
            .fold(self.manifest_raw_bytes_len, |acc, m| {
                acc.saturating_add(m.bytes)
            })
    }

    /// Published content-addressed installation directory for this specification under `<data_root>`.
    #[must_use]
    pub fn component_dir(&self, data_root: &Path) -> PathBuf {
        crate::paths::component_dir(data_root, &self.manifest_sha256)
    }

    /// Verify that a typed `RuntimeFetchHandle` is strictly consistent with this specification.
    pub fn validate_fetch_handle(&self, handle: &RuntimeFetchHandle) -> Result<(), &'static str> {
        let size = handle.size_bytes();
        let sha = handle.sha256();
        if size == 0 || !is_valid_sha256_hex(sha) {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        if let Some(manifest_cb) = self.manifest.compressed_download_bytes()
            && manifest_cb != size
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        if let Some(pin_bytes) = self.archive_bytes
            && pin_bytes != size
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        if let Some(pin_sha) = self.archive_sha256.as_deref()
            && pin_sha != sha
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        validate_origin_key(handle.origin_key(), self.archive_format.extension())
    }
}

fn validate_origin_key(origin_key: &str, required_ext: &str) -> Result<(), &'static str> {
    if origin_key.is_empty()
        || origin_key.starts_with('/')
        || origin_key.ends_with('/')
        || origin_key.contains('\\')
        || origin_key.contains(':')
        || origin_key.contains('\0')
        || origin_key.contains('?')
        || origin_key.contains('#')
        || origin_key.contains('@')
    {
        return Err("speech_runtime_manifest_pin_invalid");
    }
    let mut last_segment = "";
    for segment in origin_key.split('/') {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.bytes().any(|b| b <= 0x20 || b == 0x7f)
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        last_segment = segment;
    }
    if last_segment.len() <= required_ext.len() || !last_segment.ends_with(required_ext) {
        return Err("speech_runtime_manifest_pin_invalid");
    }
    Ok(())
}
