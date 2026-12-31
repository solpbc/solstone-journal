// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop-only sealed native speech-worker component verification, pre-ORT
//! ONNX external-data inspection, and disjoint component-installer seam.
//!
//! Executable components live under `<data_root>/components/speech-worker/<manifest_sha256>/`,
//! strictly separated from writable model caches (`<cache_root>`). `SpeechComponentPin::production_default()`
//! resolves the compiled release pin only on qualified desktop targets (`linux-x86_64`, `linux-aarch64`,
//! `macos-arm64`, `windows-x86_64`, `windows-aarch64`) and returns `None` on unqualified hosts.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};

use solstone_core_assets::{RuntimeFetchHandle, RuntimeFetchQuery, mint_runtime_fetch};
use solstone_core_speech_component as comp;
use solstone_core_speech_packs as sp;
use solstone_core_speech_wire as wire;

/// Component extraction and staging disk headroom (16 MiB), kept separate from
/// compressed wire transfer estimates.
pub const COMPONENT_DISK_HEADROOM_BYTES: u64 = 16 * 1024 * 1024;

/// Maximum admitted byte size of any staged ONNX `ModelGraph` protobuf file (64 MiB).
pub const MAX_STAGED_ONNX_GRAPH_BYTES: u64 = 64 * 1024 * 1024;

/// Subdirectory layout under `<data_root>`.
pub const COMPONENTS_SUBDIR: &str = "components";
pub const SPEECH_WORKER_SUBDIR: &str = "speech-worker";

/// Map the current host desktop platform to its sealed speech-component target string.
#[must_use]
pub fn host_speech_component_target() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("linux-x86_64"),
        ("linux", "aarch64") => Some("linux-aarch64"),
        ("macos", "aarch64") => Some("macos-arm64"),
        ("windows", "x86_64") => Some("windows-x86_64"),
        ("windows", "aarch64") => Some("windows-aarch64"),
        _ => None,
    }
}

/// Expected archive filename extension for a supported desktop speech-component target.
#[must_use]
pub fn expected_archive_extension_for_target(target: &str) -> Option<&'static str> {
    match target {
        "linux-x86_64" | "linux-aarch64" | "macos-arm64" => Some(".tar.zst"),
        "windows-x86_64" | "windows-aarch64" => Some(".zip"),
        _ => None,
    }
}

/// Derive `<data_root>` from `SpeechPackPaths` (`state_root` is `<data_root>/speech-packs`).
#[must_use]
pub fn speech_component_data_root(paths: &sp::SpeechPackPaths) -> Option<PathBuf> {
    paths
        .state_root
        .parent()
        .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
        .map(Path::to_path_buf)
}

/// Executable speech-component root `<data_root>/components/speech-worker`.
#[must_use]
pub fn speech_components_root(data_root: &Path) -> PathBuf {
    data_root.join(COMPONENTS_SUBDIR).join(SPEECH_WORKER_SUBDIR)
}

/// True when filesystem metadata describes a Unix/Windows symlink or a Windows reparse point
/// (for example NTFS junctions or AppExecLink aliases).
#[must_use]
pub fn is_reparse_or_symlink(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

/// Return `true` only for on-disk component integrity/corruption errors that explicit
/// owner-authorized repair (`POST /install` or `POST /retry`) may remediate.
#[must_use]
pub fn is_repairable_component_integrity_code(code: &str) -> bool {
    matches!(
        code,
        "speech_runtime_manifest_mismatch" | "speech_runtime_component_invalid"
    )
}

/// Map 2A catalog adapter enum onto `solstone-core-speech-wire`. `None` for an adapter the
/// downloaded speech worker doesn't run.
#[must_use]
pub fn map_adapter_kind(adapter: sp::AdapterKind) -> Option<wire::AdapterKind> {
    match adapter {
        sp::AdapterKind::SherpaNemoCtcV1 => Some(wire::AdapterKind::SherpaNemoCtcV1),
        sp::AdapterKind::SherpaNemoTransducerV1 => Some(wire::AdapterKind::SherpaNemoTransducerV1),
        sp::AdapterKind::SherpaZipformerTransducerV1 => {
            Some(wire::AdapterKind::SherpaZipformerTransducerV1)
        }
        sp::AdapterKind::SherpaCohereV1 => Some(wire::AdapterKind::SherpaCohereV1),
        sp::AdapterKind::SherpaOmnilingualCtcV1 => Some(wire::AdapterKind::SherpaOmnilingualCtcV1),
        sp::AdapterKind::FluidAudioCohereV1 => None,
    }
}

/// Map a 2A graph `MemberRole` onto its corresponding `solstone-core-speech-wire::ModelRole`.
#[must_use]
pub fn map_graph_member_role(role: sp::MemberRole) -> Option<wire::ModelRole> {
    match role {
        sp::MemberRole::ModelGraph => Some(wire::ModelRole::Graph),
        sp::MemberRole::EncoderGraph => Some(wire::ModelRole::EncoderGraph),
        sp::MemberRole::DecoderGraph => Some(wire::ModelRole::DecoderGraph),
        sp::MemberRole::JoinerGraph => Some(wire::ModelRole::JoinerGraph),
        sp::MemberRole::Alignment
        | sp::MemberRole::Weights
        | sp::MemberRole::Tokenizer
        | sp::MemberRole::CoreMlModel
        | sp::MemberRole::Notice => None,
    }
}

/// Map 2A catalog helper protocol enum onto `solstone-core-speech-wire`. `None` for the helper
/// that ships with the app.
#[must_use]
pub fn map_helper_protocol(protocol: sp::HelperProtocol) -> Option<wire::HelperProtocol> {
    match protocol {
        sp::HelperProtocol::SpeechWorkerV1 => Some(wire::HelperProtocol::SpeechWorkerV1),
        sp::HelperProtocol::CohereCoreMlHelperV1 => None,
    }
}

/// Whether this family runs in the helper that ships with the app instead of the downloaded
/// speech worker.
#[must_use]
pub fn runs_in_bundled_helper(descriptor: &sp::FamilyDescriptor) -> bool {
    match descriptor.helper_protocol {
        sp::HelperProtocol::SpeechWorkerV1 => false,
        sp::HelperProtocol::CohereCoreMlHelperV1 => true,
    }
}

/// Check `data_root`, `data_root/components`, and `data_root/components/speech-worker`
/// without creating directories or rejecting OS symlinks above `data_root` (such as macOS
/// `/var -> /private/var`).
pub fn check_component_ancestors(data_root: &Path) -> Result<(), &'static str> {
    if !data_root.is_absolute() {
        return Err("speech_runtime_manifest_pin_invalid");
    }
    let components = data_root.join(COMPONENTS_SUBDIR);
    let worker_root = components.join(SPEECH_WORKER_SUBDIR);
    for candidate in [data_root, components.as_path(), worker_root.as_path()] {
        match fs::symlink_metadata(candidate) {
            Ok(meta) => {
                if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
                    return Err("speech_runtime_ancestor_symlink");
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => break,
            Err(_) => return Err("speech_runtime_ancestor_symlink"),
        }
    }
    Ok(())
}

/// Normalize a possibly non-existent absolute path without creating directories:
/// canonicalize the deepest existing ancestor, append remaining normal relative components,
/// and ASCII-lowercase trailing non-existent segments on case-insensitive desktop targets.
fn normalize_path_without_creating(path: &Path) -> Result<PathBuf, &'static str> {
    if !path.is_absolute() {
        return Err("speech_runtime_roots_overlap");
    }
    let mut existing = path.to_path_buf();
    let mut tail: Vec<String> = Vec::new();
    loop {
        if existing.exists() {
            let mut canonical = existing
                .canonicalize()
                .map_err(|_| "speech_runtime_roots_overlap")?;
            for seg in tail.into_iter().rev() {
                canonical.push(seg);
            }
            return Ok(canonical);
        }
        let Some(name) = existing.file_name() else {
            return Err("speech_runtime_roots_overlap");
        };
        let seg = name.to_str().ok_or("speech_runtime_roots_overlap")?;
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err("speech_runtime_roots_overlap");
        }
        #[cfg(any(target_os = "macos", windows))]
        let seg = seg.to_ascii_lowercase();
        #[cfg(not(any(target_os = "macos", windows)))]
        let seg = seg.to_owned();
        tail.push(seg);
        let Some(parent) = existing.parent() else {
            return Err("speech_runtime_roots_overlap");
        };
        existing = parent.to_path_buf();
    }
}

fn path_components_eq_or_nested(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| -> Vec<String> {
        p.components()
            .filter_map(|c| match c {
                Component::Normal(s) => {
                    let s = s.to_string_lossy();
                    #[cfg(any(target_os = "macos", windows))]
                    {
                        Some(s.to_ascii_lowercase())
                    }
                    #[cfg(not(any(target_os = "macos", windows)))]
                    {
                        Some(s.into_owned())
                    }
                }
                Component::RootDir => Some("/".to_owned()),
                Component::Prefix(pre) => {
                    Some(pre.as_os_str().to_string_lossy().to_ascii_lowercase())
                }
                Component::CurDir | Component::ParentDir => None,
            })
            .collect()
    };
    let ca = norm(a);
    let cb = norm(b);
    ca.starts_with(&cb) || cb.starts_with(&ca)
}

/// Pre-download disjointness check between the entire `<data_root>/components/speech-worker`
/// tree and `<cache_root>` (never creating either directory, safe under macOS `/var -> /private/var`).
pub fn verify_components_root_disjoint_from_cache(
    data_root: &Path,
    cache_root: &Path,
) -> Result<(), &'static str> {
    if !cache_root.is_absolute() {
        return Err("speech_runtime_roots_overlap");
    }
    match fs::symlink_metadata(cache_root) {
        Ok(meta) => {
            if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
                return Err("speech_runtime_roots_overlap");
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err("speech_runtime_roots_overlap"),
    }
    let comp_root = speech_components_root(data_root);
    let norm_comp = normalize_path_without_creating(&comp_root)?;
    let norm_cache = normalize_path_without_creating(cache_root)?;
    if path_components_eq_or_nested(&norm_comp, &norm_cache) {
        return Err("speech_runtime_roots_overlap");
    }
    Ok(())
}

fn is_safe_origin_key(origin_key: &str) -> bool {
    if origin_key.is_empty()
        || origin_key.starts_with('/')
        || origin_key.ends_with('/')
        || origin_key.contains('\\')
        || origin_key.contains(':')
        || origin_key.contains('\0')
    {
        return false;
    }
    let mut has_segment = false;
    for seg in origin_key.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return false;
        }
        has_segment = true;
    }
    has_segment
}

/// Single authoritative expected component pin (private fields + read-only getters).
///
/// `production_default()` resolves a pin only for qualified desktop targets admitted in
/// `solstone-core-assets` and returns `None` on unqualified hosts. Delegates manifest digest,
/// schema validation, target-to-archive-format binding, and typed handle cross-checks to
/// `solstone_core_speech_component::SpeechComponentSpec` with zero second pin catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechComponentPin {
    spec: comp::SpeechComponentSpec,
    fetch_handle: Option<RuntimeFetchHandle>,
}

/// Cleared `speech-worker-v2` `component-manifest.json` bytes for all five qualified desktop targets.
const LINUX_X86_64_COMPONENT_MANIFEST: &[u8] = include_bytes!(
    "../../../../distribution/speech-worker/v2/linux-x86_64/component-manifest.json"
);
const LINUX_AARCH64_COMPONENT_MANIFEST: &[u8] = include_bytes!(
    "../../../../distribution/speech-worker/v2/linux-aarch64/component-manifest.json"
);
const MACOS_ARM64_COMPONENT_MANIFEST: &[u8] =
    include_bytes!("../../../../distribution/speech-worker/v2/macos-arm64/component-manifest.json");
const WINDOWS_X86_64_COMPONENT_MANIFEST: &[u8] = include_bytes!(
    "../../../../distribution/speech-worker/v2/windows-x86_64/component-manifest.json"
);
const WINDOWS_AARCH64_COMPONENT_MANIFEST: &[u8] = include_bytes!(
    "../../../../distribution/speech-worker/v2/windows-aarch64/component-manifest.json"
);

fn qualified_component_manifest_bytes(target: &str) -> Option<&'static [u8]> {
    match target {
        "linux-x86_64" => Some(LINUX_X86_64_COMPONENT_MANIFEST),
        "linux-aarch64" => Some(LINUX_AARCH64_COMPONENT_MANIFEST),
        "macos-arm64" => Some(MACOS_ARM64_COMPONENT_MANIFEST),
        "windows-x86_64" => Some(WINDOWS_X86_64_COMPONENT_MANIFEST),
        "windows-aarch64" => Some(WINDOWS_AARCH64_COMPONENT_MANIFEST),
        _ => None,
    }
}

fn cohere_manifest(target: &str) -> Option<&'static [u8]> {
    match target {
        "linux-x86_64" => Some(include_bytes!(
            "../../../../distribution/speech-worker/v3/linux-x86_64/component-manifest.json"
        )),
        "linux-aarch64" => Some(include_bytes!(
            "../../../../distribution/speech-worker/v3/linux-aarch64/component-manifest.json"
        )),
        "macos-arm64" => Some(include_bytes!(
            "../../../../distribution/speech-worker/v3/macos-arm64/component-manifest.json"
        )),
        "windows-x86_64" => Some(include_bytes!(
            "../../../../distribution/speech-worker/v3/windows-x86_64/component-manifest.json"
        )),
        "windows-aarch64" => Some(include_bytes!(
            "../../../../distribution/speech-worker/v3/windows-aarch64/component-manifest.json"
        )),
        _ => None,
    }
}

/// Select the same sealed generation for inspection, installation and decoding.
#[derive(Clone, Default)]
pub struct SpeechComponentPins {
    standard: Option<SpeechComponentPin>,
    cohere: Option<SpeechComponentPin>,
}

impl SpeechComponentPins {
    #[must_use]
    pub fn production() -> Self {
        Self {
            standard: SpeechComponentPin::production_default(),
            cohere: SpeechComponentPin::production_cohere(),
        }
    }

    #[must_use]
    pub fn fixed(pin: SpeechComponentPin) -> Self {
        Self {
            standard: Some(pin.clone()),
            cohere: Some(pin),
        }
    }

    /// The program that runs this family, or `None` when there is none to download.
    #[must_use]
    pub fn for_family(&self, family_id: &str) -> Option<&SpeechComponentPin> {
        if family_id == sp::COHERE_NANO_COREML_FAMILY_ID {
            None
        } else if [sp::KO_NANO_EXT_FAMILY_ID, sp::VI_NANO_EXT_FAMILY_ID].contains(&family_id) {
            self.cohere.as_ref()
        } else {
            self.standard.as_ref()
        }
    }
}

impl SpeechComponentPin {
    /// Compiled production pin for the current host target.
    ///
    /// Returns `Some(pin)` backed by the real `solstone-core-assets` minted fetch handle on
    /// qualified desktop targets (`linux-x86_64`, `linux-aarch64`, `macos-arm64`,
    /// `windows-x86_64`, `windows-aarch64`). Returns `None` on unqualified hosts (mobile and
    /// unsupported architectures).
    #[must_use]
    pub fn production_default() -> Option<Self> {
        let target = host_speech_component_target()?;
        Self::production_pin(
            target,
            qualified_component_manifest_bytes(target)?,
            "speech-worker",
        )
    }

    fn production_cohere() -> Option<Self> {
        let target = host_speech_component_target()?;
        Self::production_pin(target, cohere_manifest(target)?, "speech-worker-ko")
    }

    /// The program Korean and Vietnamese ran in on Apple silicon before the bundled helper. It
    /// can't be downloaded there any more; this names it so that it can be removed.
    pub(super) fn retired_macos_cohere() -> Option<Self> {
        Self::from_manifest_json(cohere_manifest("macos-arm64")?)
            .ok()?
            .with_archive_pin(
                8_213_234,
                "66cc3415b0273fb1e9dd84ea22f2094a7eeb6fe839328ee85c40c4a53427524b",
            )
            .ok()
    }

    fn production_pin(target: &str, manifest_bytes: &[u8], unit: &str) -> Option<Self> {
        let handle = mint_runtime_fetch(&RuntimeFetchQuery {
            unit: Some(unit),
            artifact_key: Some(target),
            ..RuntimeFetchQuery::default()
        })
        .ok()?;
        Self::from_manifest_json(manifest_bytes)
            .ok()?
            .with_fetch_handle(handle)
            .ok()
    }

    /// Resolve the compiled production pin for any named target (for cross-target test verification).
    #[cfg(feature = "runtime-fetch-test")]
    #[must_use]
    pub fn production_for_target(target: &str) -> Option<Self> {
        Self::test_pin(
            target,
            qualified_component_manifest_bytes(target)?,
            "speech-worker",
        )
    }

    #[cfg(feature = "runtime-fetch-test")]
    fn test_pin(target: &str, manifest_bytes: &[u8], unit: &str) -> Option<Self> {
        let handle = solstone_core_assets::mint_runtime_fetch_for_target(
            target,
            &RuntimeFetchQuery {
                unit: Some(unit),
                artifact_key: Some(target),
                ..RuntimeFetchQuery::default()
            },
        )
        .ok()?;
        Self::from_manifest_json(manifest_bytes)
            .ok()?
            .with_fetch_handle(handle)
            .ok()
    }

    /// Construct an immutable component pin from exact raw `component-manifest.json` bytes.
    pub fn from_manifest_json(manifest_bytes: &[u8]) -> Result<Self, &'static str> {
        let spec = comp::SpeechComponentSpec::from_manifest_json(manifest_bytes)?;
        Ok(Self {
            spec,
            fetch_handle: None,
        })
    }

    /// Attach pinned compressed archive size and SHA-256 (for read-only transfer projection
    /// when a typed fetch handle is not yet minted).
    pub fn with_archive_pin(
        mut self,
        bytes: u64,
        sha256: impl Into<String>,
    ) -> Result<Self, &'static str> {
        let sha256 = sha256.into();
        if let Some(handle) = &self.fetch_handle
            && (handle.size_bytes() != bytes || handle.sha256() != sha256)
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        self.spec = self.spec.with_archive_pin(bytes, sha256)?;
        Ok(self)
    }

    /// Attach a typed [`RuntimeFetchHandle`] minted by `solstone-core-assets`.
    pub fn with_fetch_handle(mut self, handle: RuntimeFetchHandle) -> Result<Self, &'static str> {
        self.validate_fetch_handle(&handle)?;
        self.spec = self
            .spec
            .with_archive_pin(handle.size_bytes(), handle.sha256())?;
        self.fetch_handle = Some(handle);
        Ok(self)
    }

    /// Validate a typed [`RuntimeFetchHandle`] against this pin's target extension and digests.
    pub fn validate_fetch_handle(&self, handle: &RuntimeFetchHandle) -> Result<(), &'static str> {
        let ext = expected_archive_extension_for_target(&self.spec.manifest().target)
            .ok_or("speech_runtime_manifest_pin_invalid")?;
        if !is_safe_origin_key(handle.origin_key()) || !handle.origin_key().ends_with(ext) {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        self.spec.validate_fetch_handle(handle)
    }

    /// Underlying immutable component specification consumed by `solstone-core-speech-component`.
    #[must_use]
    pub fn spec(&self) -> &comp::SpeechComponentSpec {
        &self.spec
    }

    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        self.spec.manifest_sha256()
    }

    #[must_use]
    pub fn manifest(&self) -> &wire::SpeechComponentManifest {
        self.spec.manifest()
    }

    #[must_use]
    pub fn manifest_raw_bytes_len(&self) -> u64 {
        self.spec.manifest_raw_bytes_len()
    }

    #[must_use]
    pub fn archive_bytes(&self) -> Option<u64> {
        self.spec
            .effective_archive_bytes(self.fetch_handle.as_ref())
    }

    #[must_use]
    pub fn archive_sha256(&self) -> Option<&str> {
        self.spec
            .effective_archive_sha256(self.fetch_handle.as_ref())
    }

    #[must_use]
    pub fn fetch_handle(&self) -> Option<&RuntimeFetchHandle> {
        self.fetch_handle.as_ref()
    }

    /// Sealed component directory `<data_root>/components/speech-worker/<manifest_sha256>`.
    #[must_use]
    pub fn component_dir(&self, data_root: &Path) -> PathBuf {
        self.spec.component_dir(data_root)
    }

    /// Compressed optional helper archive wire transfer size in bytes (when pinned).
    #[must_use]
    pub fn runtime_transfer_bytes(&self) -> Option<u64> {
        self.spec
            .effective_archive_bytes(self.fetch_handle.as_ref())
    }

    /// Exact unpacked component footprint in bytes (all declared members plus manifest bytes).
    #[must_use]
    pub fn unpacked_member_bytes(&self) -> u64 {
        self.spec.unpacked_bytes()
    }

    /// Distinct disk requirement in bytes for acquiring and extracting this component:
    /// remaining compressed archive bytes + unpacked members + staging headroom (`16 MiB`).
    #[must_use]
    pub fn estimated_disk_required_bytes(&self, resumable_archive_bytes: u64) -> u64 {
        let remaining_archive = self
            .runtime_transfer_bytes()
            .map(|total| total.saturating_sub(resumable_archive_bytes))
            .unwrap_or(0);
        remaining_archive
            .saturating_add(self.unpacked_member_bytes())
            .saturating_add(COMPONENT_DISK_HEADROOM_BYTES)
    }

    /// Verify target match, pin validity, non-symlink ancestors, plain component dir, and exact
    /// raw-byte `component-manifest.json` SHA-256 without hashing executable members yet.
    ///
    /// Used before `SpeechWorkerSession::open_verified_with_cancel` so full member verification
    /// runs in a single pass with zero redundant hashing.
    pub fn verify_manifest_bytes_only(&self, data_root: &Path) -> Result<PathBuf, &'static str> {
        if host_speech_component_target() != Some(self.manifest().target.as_str()) {
            return Err("speech_runtime_target_mismatch");
        }
        if !wire::is_valid_sha256_hex(self.manifest_sha256())
            || wire::validate_component_manifest(self.manifest()).is_err()
        {
            return Err("speech_runtime_manifest_pin_invalid");
        }
        check_component_ancestors(data_root)?;
        let dir = self.component_dir(data_root);
        let dir_meta = fs::symlink_metadata(&dir).map_err(|err| {
            if err.kind() == io::ErrorKind::NotFound {
                "speech_runtime_missing"
            } else {
                "speech_runtime_component_invalid"
            }
        })?;
        if !dir_meta.file_type().is_dir() || is_reparse_or_symlink(&dir_meta) {
            return Err("speech_runtime_component_invalid");
        }
        let manifest_path = dir.join(wire::COMPONENT_MANIFEST_FILENAME);
        let manifest_meta =
            fs::symlink_metadata(&manifest_path).map_err(|_| "speech_runtime_manifest_mismatch")?;
        // Require plain regular file before opening (FIFO/symlink/reparse-safe).
        if !manifest_meta.file_type().is_file() || is_reparse_or_symlink(&manifest_meta) {
            return Err("speech_runtime_manifest_mismatch");
        }
        if manifest_meta.len() == 0
            || manifest_meta.len() > wire::MAX_COMPONENT_MANIFEST_BYTES
            || manifest_meta.len() != self.manifest_raw_bytes_len()
        {
            return Err("speech_runtime_manifest_mismatch");
        }
        let raw = fs::read(&manifest_path).map_err(|_| "speech_runtime_manifest_mismatch")?;
        if wire::sha256_hex(&raw) != self.manifest_sha256() {
            return Err("speech_runtime_manifest_mismatch");
        }
        Ok(dir)
    }

    /// Full sealed verification of `<data_root>/components/speech-worker/<manifest_sha256>/`.
    pub fn verify_installed_at(
        &self,
        data_root: &Path,
    ) -> Result<wire::VerifiedComponent, &'static str> {
        let dir = self.verify_manifest_bytes_only(data_root)?;
        wire::verify_installed_component(&dir, self.manifest())
            .map_err(|_| "speech_runtime_component_invalid")
    }

    /// Full sealed verification plus disjointness against a model generation directory.
    pub fn verify_for_generation(
        &self,
        data_root: &Path,
        generation_dir: &Path,
    ) -> Result<wire::VerifiedComponent, &'static str> {
        let verified = self.verify_installed_at(data_root)?;
        wire::verify_disjoint_roots(&verified.root, generation_dir)
            .map_err(|_| "speech_runtime_roots_overlap")?;
        Ok(verified)
    }
}

/// Read-only classification of the program a speech pack runs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechComponentStatus {
    /// The program ships with the app and is there: nothing to download, install or lease.
    Bundled(PathBuf),
    /// Unqualified host target or absent `data_root` (`pin` or `data_root` unavailable).
    Unpinned(&'static str),
    /// Sealed component verified on disk (`0 B` incremental helper network or disk bytes).
    Verified(Box<wire::VerifiedComponent>),
    /// Target, adapter, and roots are valid; component directory is absent and eligible for
    /// cold installation (`repair_corrupt: false`).
    EligibleMissing {
        archive_bytes: Option<u64>,
        resumable_bytes: u64,
        disk_required_bytes: u64,
    },
    /// Present-but-corrupt/tampered component, or non-repairable host/root/adapter mismatch.
    IntegrityFailed {
        code: &'static str,
        repairable: bool,
    },
}

impl SpeechComponentStatus {
    /// The verified component's root when the program can run now, with no root for a bundled
    /// one, or why it can't.
    pub fn runnable_root(&self) -> Result<Option<&Path>, &'static str> {
        match self {
            Self::Bundled(_) => Ok(None),
            Self::Verified(verified) => Ok(Some(&verified.root)),
            Self::EligibleMissing { .. } => Err("speech_runtime_missing"),
            Self::Unpinned(code) | Self::IntegrityFailed { code, .. } => Err(*code),
        }
    }
}

/// Read-only inspection result for a missing or repairable component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentMissingPlan {
    pub resumable_bytes: u64,
    pub disk_required_bytes: u64,
}

/// Lifecycle phase emitted during helper component acquisition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentInstallPhase {
    Downloading,
    VerifyingArchive,
    Extracting,
    VerifyingInstalled,
    Publishing,
}

/// Live progress event reported by [`HostSpeechComponentInstaller::ensure_installed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentInstallProgress {
    pub phase: ComponentInstallPhase,
    pub bytes_downloaded: u64,
    pub archive_bytes: Option<u64>,
    pub resumed_bytes: u64,
}

/// Request passed to [`HostSpeechComponentInstaller::ensure_installed`].
pub struct ComponentInstallRequest {
    pub pin: SpeechComponentPin,
    pub data_root: PathBuf,
    pub cache_root: PathBuf,
    pub is_metered: bool,
    pub allow_metered: bool,
    pub repair_corrupt: bool,
    pub additional_same_volume_disk_bytes: u64,
    pub cancel: Arc<AtomicBool>,
    pub on_progress: Option<Arc<dyn Fn(ComponentInstallProgress) + Send + Sync>>,
}

impl fmt::Debug for ComponentInstallRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComponentInstallRequest")
            .field("manifest_sha256", &self.pin.manifest_sha256())
            .field("is_metered", &self.is_metered)
            .field("allow_metered", &self.allow_metered)
            .field("repair_corrupt", &self.repair_corrupt)
            .field(
                "additional_same_volume_disk_bytes",
                &self.additional_same_volume_disk_bytes,
            )
            .finish_non_exhaustive()
    }
}

/// Terminal outcome returned by [`HostSpeechComponentInstaller::ensure_installed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComponentInstallOutcome {
    Installed {
        verified: Box<wire::VerifiedComponent>,
        cache_hit: bool,
        network_bytes_transferred: u64,
    },
    MeteredBlocked,
    LowDisk {
        free_space_bytes: Option<u64>,
        required_space_bytes: u64,
    },
    Offline(&'static str),
    Cancelled,
    /// Explicit repair was refused because an active worker holds the component use lease.
    Busy,
    Failed(&'static str),
}

/// Opaque RAII component use lease held across worker execution until strictly after child reap.
pub type ComponentUseGuard = Box<dyn Send + Sync + 'static>;

/// Injectable host-side optional speech-worker component installer seam.
///
/// Mirrors the disjoint `solstone-core-speech-component` service contract so 2B call sites
/// coordinate cold install, explicit owner-authorized repair, shared-demand coalescing,
/// live progress, per-caller cancellation, and paired use leases without a second catalog.
pub trait HostSpeechComponentInstaller: Send + Sync {
    /// Read-only inspection of any resumable partial archive and unpacked disk requirement.
    /// Must perform zero directory creation, zero lock writes, and zero network I/O.
    fn inspect_missing(&self, pin: &SpeechComponentPin, data_root: &Path) -> ComponentMissingPlan;

    /// Acquire, extract, verify, and atomically publish the pinned component.
    /// Must be invoked with zero `L1`–`L5` locks held.
    fn ensure_installed(&self, request: ComponentInstallRequest) -> ComponentInstallOutcome;

    /// Acquire a shared component use lease held until the worker process exits.
    fn acquire_use_lease(
        &self,
        _pin: &SpeechComponentPin,
        _data_root: &Path,
        _cache_root: Option<&Path>,
    ) -> Result<Option<ComponentUseGuard>, &'static str> {
        Ok(None)
    }
}

/// Concrete [`HostSpeechComponentInstaller`] backed by `solstone-core-speech-component`.
#[derive(Clone, Default)]
pub struct SpeechComponentInstallerAdapter {
    inner: comp::SpeechComponentInstaller,
}

impl SpeechComponentInstallerAdapter {
    /// Production component installer using origin-pinned HTTPS transport and OS disk checks.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: comp::SpeechComponentInstaller::new(),
        }
    }

    /// Wrap an existing configured [`comp::SpeechComponentInstaller`].
    #[must_use]
    pub fn from_installer(inner: comp::SpeechComponentInstaller) -> Self {
        Self { inner }
    }

    /// Controlled-origin loopback installer for integration and qualification tests.
    #[cfg(feature = "runtime-fetch-test")]
    #[must_use]
    pub fn with_loopback(loopback: solstone_core_artifact_download::RuntimeFetchLoopback) -> Self {
        Self {
            inner: comp::SpeechComponentInstaller::with_loopback(loopback),
        }
    }

    /// Controlled-origin loopback installer with deterministic disk-space injection.
    #[cfg(feature = "runtime-fetch-test")]
    #[must_use]
    pub fn with_loopback_and_disk_space(
        loopback: solstone_core_artifact_download::RuntimeFetchLoopback,
        disk_space: Arc<dyn comp::ComponentDiskSpaceProvider>,
    ) -> Self {
        Self {
            inner: comp::SpeechComponentInstaller::with_loopback_and_disk_space(
                loopback, disk_space,
            ),
        }
    }
}

fn map_component_phase(phase: comp::ComponentInstallPhase) -> ComponentInstallPhase {
    match phase {
        comp::ComponentInstallPhase::Downloading => ComponentInstallPhase::Downloading,
        comp::ComponentInstallPhase::VerifyingArchive => ComponentInstallPhase::VerifyingArchive,
        comp::ComponentInstallPhase::Extracting => ComponentInstallPhase::Extracting,
        comp::ComponentInstallPhase::VerifyingInstalled => {
            ComponentInstallPhase::VerifyingInstalled
        }
        comp::ComponentInstallPhase::Publishing => ComponentInstallPhase::Publishing,
    }
}

impl HostSpeechComponentInstaller for SpeechComponentInstallerAdapter {
    fn inspect_missing(&self, pin: &SpeechComponentPin, data_root: &Path) -> ComponentMissingPlan {
        let plan = self
            .inner
            .plan(data_root, pin.spec(), pin.fetch_handle(), None);
        ComponentMissingPlan {
            resumable_bytes: plan.retained_partial_bytes,
            disk_required_bytes: plan.required_disk_bytes,
        }
    }

    fn ensure_installed(&self, request: ComponentInstallRequest) -> ComponentInstallOutcome {
        let Some(fetch_handle) = request.pin.fetch_handle().cloned() else {
            return ComponentInstallOutcome::Failed("speech_runtime_manifest_pin_invalid");
        };
        let on_progress: Option<comp::ComponentProgressCallback> = request.on_progress.map(|cb| {
            let mapped: comp::ComponentProgressCallback =
                Arc::new(move |prog: comp::ComponentInstallProgress| {
                    cb(ComponentInstallProgress {
                        phase: map_component_phase(prog.phase),
                        bytes_downloaded: prog.bytes_downloaded,
                        archive_bytes: Some(prog.archive_bytes),
                        resumed_bytes: prog.resumed_bytes,
                    });
                });
            mapped
        });
        match self.inner.ensure_installed(comp::ComponentInstallRequest {
            data_root: request.data_root,
            cache_root: request.cache_root,
            spec: request.pin.spec().clone(),
            fetch_handle,
            is_metered: request.is_metered,
            allow_metered: request.allow_metered,
            repair_corrupt: request.repair_corrupt,
            additional_same_volume_disk_bytes: request.additional_same_volume_disk_bytes,
            cancel: request.cancel,
            on_progress,
        }) {
            comp::ComponentInstallOutcome::Installed {
                verified,
                cache_hit,
                network_bytes_transferred,
            } => ComponentInstallOutcome::Installed {
                verified,
                cache_hit,
                network_bytes_transferred,
            },
            comp::ComponentInstallOutcome::MeteredBlocked => {
                ComponentInstallOutcome::MeteredBlocked
            }
            comp::ComponentInstallOutcome::LowDisk {
                free_space_bytes,
                required_space_bytes,
            } => ComponentInstallOutcome::LowDisk {
                free_space_bytes,
                required_space_bytes,
            },
            comp::ComponentInstallOutcome::Offline(code) => ComponentInstallOutcome::Offline(code),
            comp::ComponentInstallOutcome::Cancelled => ComponentInstallOutcome::Cancelled,
            comp::ComponentInstallOutcome::Busy => ComponentInstallOutcome::Busy,
            comp::ComponentInstallOutcome::Failed(code) => ComponentInstallOutcome::Failed(code),
        }
    }

    fn acquire_use_lease(
        &self,
        pin: &SpeechComponentPin,
        data_root: &Path,
        cache_root: Option<&Path>,
    ) -> Result<Option<ComponentUseGuard>, &'static str> {
        let (_verified, lease) = self
            .inner
            .acquire_use_lease(data_root, pin.spec(), cache_root)?;
        Ok(Some(Box::new(lease)))
    }
}

/// Typed distinction between runtime component failure and missing/invalid model generation dir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechRuntimeVerifyError {
    RuntimeInvalid(&'static str),
    GenerationMissingOrInvalid(&'static str),
}

impl SpeechRuntimeVerifyError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::RuntimeInvalid(code) | Self::GenerationMissingOrInvalid(code) => code,
        }
    }
}

/// Where a probe looks for the helper that ships with the app.
#[derive(Clone, Debug, PartialEq, Eq)]
enum BundledHelper {
    /// Nowhere.
    None,
    /// In this installation, looked up each time.
    Installed,
    At(PathBuf),
}

impl BundledHelper {
    fn path(&self) -> Result<PathBuf, &'static str> {
        let path = match self {
            Self::None => return Err("speech_runtime_not_pinned"),
            Self::Installed if host_speech_component_target() != Some("macos-arm64") => {
                return Err("speech_runtime_target_mismatch");
            }
            Self::Installed => super::bundled_helper::resolve_cohere_coreml_helper(),
            Self::At(path) => Some(path.clone()),
        };
        path.filter(|path| path.is_file())
            .ok_or("speech_runtime_helper_missing")
    }
}

/// Desktop sealed runtime probe verifying `<data_root>/components/speech-worker/<manifest_sha256>/`,
/// disjoint executable/model roots, and pre-ORT ONNX external-data graphs.
#[derive(Clone)]
pub struct NativeSpeechRuntimeProbe {
    data_root: Option<PathBuf>,
    pins: SpeechComponentPins,
    installer: Option<Arc<dyn HostSpeechComponentInstaller>>,
    bundled_helper: BundledHelper,
    /// A program no pack offered here runs in any more.
    retired: Option<SpeechComponentPin>,
    #[cfg(test)]
    installed_verifications: Arc<AtomicUsize>,
}

impl fmt::Debug for NativeSpeechRuntimeProbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeSpeechRuntimeProbe")
            .field("has_data_root", &self.data_root.is_some())
            .field("has_pin", &self.pins.standard.is_some())
            .field("has_installer", &self.installer.is_some())
            .finish()
    }
}

impl NativeSpeechRuntimeProbe {
    /// Production probe wired to [`SpeechComponentPin::production_default`] (admitting only
    /// freshly qualified desktop targets; failing closed on unqualified hosts) and the concrete
    /// host component installer.
    #[must_use]
    pub fn production(data_root: Option<PathBuf>) -> Self {
        Self {
            data_root,
            pins: SpeechComponentPins::production(),
            installer: Some(Arc::new(SpeechComponentInstallerAdapter::new())),
            bundled_helper: BundledHelper::Installed,
            retired: (host_speech_component_target() == Some("macos-arm64"))
                .then(SpeechComponentPin::retired_macos_cohere)
                .flatten(),
            #[cfg(test)]
            installed_verifications: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Explicitly unpinned runtime probe (`pin == None`, fails closed with zero component I/O).
    #[must_use]
    pub fn unpinned(data_root: Option<PathBuf>) -> Self {
        Self {
            data_root,
            pins: SpeechComponentPins::default(),
            installer: None,
            bundled_helper: BundledHelper::None,
            retired: None,
            #[cfg(test)]
            installed_verifications: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Construct a pinned runtime probe for controlled qualification or unit tests.
    #[must_use]
    pub fn with_pin(data_root: PathBuf, pin: SpeechComponentPin) -> Self {
        Self {
            data_root: Some(data_root),
            pins: SpeechComponentPins::fixed(pin),
            installer: None,
            bundled_helper: BundledHelper::None,
            retired: None,
            #[cfg(test)]
            installed_verifications: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Attach a disjoint host component installer for cold acquisition, repair, and use leases.
    #[must_use]
    pub fn with_installer(mut self, installer: Arc<dyn HostSpeechComponentInstaller>) -> Self {
        self.installer = Some(installer);
        self
    }

    /// Use this file as the helper that ships with the app.
    #[must_use]
    pub fn with_bundled_helper(mut self, helper: PathBuf) -> Self {
        self.bundled_helper = BundledHelper::At(helper);
        self
    }

    /// Name a program no pack offered here runs in any more.
    #[must_use]
    pub fn with_retired_component(mut self, pin: SpeechComponentPin) -> Self {
        self.retired = Some(pin);
        self
    }

    /// Remove the program no pack offered here runs in any more. `Ok(false)` when there is nothing
    /// to remove, or it is in use and stays for a later call.
    pub(super) fn remove_retired_component(&self) -> Result<bool, &'static str> {
        let (Some(pin), Some(data_root)) = (self.retired.as_ref(), self.data_root.as_deref())
        else {
            return Ok(false);
        };
        comp::remove_component(data_root, pin.spec())
            .map(|found| found == comp::ComponentRemoval::Removed)
    }

    #[must_use]
    pub fn pin(&self) -> Option<&SpeechComponentPin> {
        self.pins.standard.as_ref()
    }

    #[must_use]
    pub fn pin_for_family(&self, family_id: &str) -> Option<&SpeechComponentPin> {
        self.pins.for_family(family_id)
    }

    #[must_use]
    pub fn data_root(&self) -> Option<&Path> {
        self.data_root.as_deref()
    }

    #[must_use]
    pub fn installer(&self) -> Option<&Arc<dyn HostSpeechComponentInstaller>> {
        self.installer.as_ref()
    }

    #[cfg(test)]
    pub(super) fn installed_verification_count(&self) -> usize {
        self.installed_verifications.load(Ordering::Acquire)
    }

    /// Read-only inspection (`0` writes, `0` directory creation, `0` network I/O).
    #[must_use]
    pub fn inspect_component_status(
        &self,
        descriptor: &sp::FamilyDescriptor,
        cache_root: Option<&Path>,
    ) -> SpeechComponentStatus {
        if runs_in_bundled_helper(descriptor) {
            // An app without its helper is a broken install that no download repairs.
            return match self.bundled_helper.path() {
                Ok(path) => SpeechComponentStatus::Bundled(path),
                Err(code) => SpeechComponentStatus::IntegrityFailed {
                    code,
                    repairable: false,
                },
            };
        }
        let (Some(pin), Some(data_root)) = (
            self.pins.for_family(&descriptor.family_id),
            self.data_root.as_deref(),
        ) else {
            return SpeechComponentStatus::Unpinned("speech_runtime_not_pinned");
        };
        if host_speech_component_target() != Some(pin.manifest().target.as_str()) {
            return SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_target_mismatch",
                repairable: false,
            };
        }
        if !wire::is_valid_sha256_hex(pin.manifest_sha256())
            || wire::validate_component_manifest(pin.manifest()).is_err()
        {
            return SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_manifest_pin_invalid",
                repairable: false,
            };
        }
        let expected_proto = map_helper_protocol(descriptor.helper_protocol);
        let expected_adapter = map_adapter_kind(descriptor.adapter);
        if expected_proto != Some(pin.manifest().helper_protocol)
            || !expected_adapter.is_some_and(|kind| pin.manifest().adapters.contains(&kind))
        {
            return SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_adapter_unsupported",
                repairable: false,
            };
        }
        if let Err(code) = check_component_ancestors(data_root) {
            return SpeechComponentStatus::IntegrityFailed {
                code,
                repairable: false,
            };
        }
        if let Some(cache) = cache_root
            && let Err(code) = verify_components_root_disjoint_from_cache(data_root, cache)
        {
            return SpeechComponentStatus::IntegrityFailed {
                code,
                repairable: false,
            };
        }

        let dir = pin.component_dir(data_root);
        match fs::symlink_metadata(&dir) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let plan = match &self.installer {
                    Some(inst) => inst.inspect_missing(pin, data_root),
                    None => ComponentMissingPlan {
                        resumable_bytes: 0,
                        disk_required_bytes: pin.estimated_disk_required_bytes(0),
                    },
                };
                SpeechComponentStatus::EligibleMissing {
                    archive_bytes: pin.runtime_transfer_bytes(),
                    resumable_bytes: plan.resumable_bytes,
                    disk_required_bytes: plan.disk_required_bytes,
                }
            }
            Err(_) => SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_component_invalid",
                repairable: true,
            },
            Ok(_) => {
                #[cfg(test)]
                self.installed_verifications.fetch_add(1, Ordering::AcqRel);
                match pin.verify_installed_at(data_root) {
                    Ok(verified) => {
                        if let Some(cache) = cache_root
                            && cache.exists()
                            && wire::verify_disjoint_roots(&verified.root, cache).is_err()
                        {
                            return SpeechComponentStatus::IntegrityFailed {
                                code: "speech_runtime_roots_overlap",
                                repairable: false,
                            };
                        }
                        SpeechComponentStatus::Verified(Box::new(verified))
                    }
                    Err(code) => SpeechComponentStatus::IntegrityFailed {
                        code,
                        repairable: is_repairable_component_integrity_code(code),
                    },
                }
            }
        }
    }

    /// Strict verification requiring an already-installed, verified component on disk.
    pub fn verify_component_for_descriptor(
        &self,
        descriptor: &sp::FamilyDescriptor,
        cache_root: Option<&Path>,
    ) -> Result<wire::VerifiedComponent, &'static str> {
        match self.inspect_component_status(descriptor, cache_root) {
            SpeechComponentStatus::Verified(verified) => Ok(*verified),
            SpeechComponentStatus::Bundled(_) => Err("speech_runtime_not_pinned"),
            SpeechComponentStatus::EligibleMissing { .. } => Err("speech_runtime_missing"),
            SpeechComponentStatus::Unpinned(code)
            | SpeechComponentStatus::IntegrityFailed { code, .. } => Err(code),
        }
    }

    /// Verify only that `generation_dir` exists as a plain non-symlink directory without
    /// requiring the native component binary to be installed.
    pub fn verify_generation_dir_only(
        generation_dir: &Path,
    ) -> Result<(), SpeechRuntimeVerifyError> {
        let gen_meta = fs::symlink_metadata(generation_dir).map_err(|_| {
            SpeechRuntimeVerifyError::GenerationMissingOrInvalid("generation_dir_missing")
        })?;
        if !gen_meta.file_type().is_dir() || is_reparse_or_symlink(&gen_meta) {
            return Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(
                "generation_dir_invalid",
            ));
        }
        Ok(())
    }

    /// Verify `generation_dir` exists as a plain non-symlink directory strictly disjoint from
    /// an already-verified executable component root. A bundled helper has no such root.
    pub(super) fn verify_generation_beside(
        component_root: Option<&Path>,
        generation_dir: &Path,
    ) -> Result<(), SpeechRuntimeVerifyError> {
        Self::verify_generation_dir_only(generation_dir)?;
        if let Some(root) = component_root {
            wire::verify_disjoint_roots(root, generation_dir).map_err(|_| {
                SpeechRuntimeVerifyError::RuntimeInvalid("speech_runtime_roots_overlap")
            })?;
        }
        Ok(())
    }

    /// Verify the program FIRST, then verify `generation_dir` exists as a plain non-symlink
    /// directory disjoint from the executable component root.
    pub fn verify_runtime_for_family(
        &self,
        descriptor: &sp::FamilyDescriptor,
        generation_dir: &Path,
    ) -> Result<(), SpeechRuntimeVerifyError> {
        let status = self.inspect_component_status(descriptor, None);
        let root = status
            .runnable_root()
            .map_err(SpeechRuntimeVerifyError::RuntimeInvalid)?;
        Self::verify_generation_beside(root, generation_dir)
    }

    /// Acquire a shared component use lease (when an installer is wired) and return the
    /// verified component + optional RAII guard.
    pub fn acquire_use_lease(
        &self,
        descriptor: &sp::FamilyDescriptor,
        cache_root: Option<&Path>,
    ) -> Result<(wire::VerifiedComponent, Option<ComponentUseGuard>), &'static str> {
        let (Some(pin), Some(data_root)) = (
            self.pins.for_family(&descriptor.family_id),
            self.data_root.as_deref(),
        ) else {
            return Err("speech_runtime_not_pinned");
        };
        let guard = match &self.installer {
            Some(inst) => inst.acquire_use_lease(pin, data_root, cache_root)?,
            None => None,
        };
        let verified = self.verify_component_for_descriptor(descriptor, cache_root)?;
        Ok((verified, guard))
    }
}

impl sp::PackReadinessProbe for NativeSpeechRuntimeProbe {
    fn verify_staged(
        &self,
        descriptor: &sp::FamilyDescriptor,
        staged_dir: &Path,
    ) -> Result<(), String> {
        descriptor
            .validate()
            .map_err(|_| "staged_descriptor_invalid".to_owned())?;
        sp::StructuralNoticeProbe.verify_staged(descriptor, staged_dir)?;
        self.verify_runtime_for_family(descriptor, staged_dir)
            .map_err(|err| err.code().to_owned())?;

        let staged_meta =
            fs::symlink_metadata(staged_dir).map_err(|_| "staged_dir_missing".to_owned())?;
        if !staged_meta.file_type().is_dir() || is_reparse_or_symlink(&staged_meta) {
            return Err("staged_dir_invalid_type".to_owned());
        }
        let staged_canonical = staged_dir
            .canonicalize()
            .map_err(|_| "staged_dir_canonicalize_failed".to_owned())?;

        // The bundled helper checks every file's digest itself before it opens the model.
        let Some(wire_adapter) = map_adapter_kind(descriptor.adapter) else {
            return Ok(());
        };
        // Pre-ORT staged ONNX graph external-data and adapter-routed metadata verification.
        let mut external_sizes: BTreeMap<String, u64> = BTreeMap::new();
        for member in &descriptor.members {
            if member.role == sp::MemberRole::Weights {
                if !wire::is_safe_plain_filename(&member.filename) {
                    return Err("staged_weights_filename_invalid".to_owned());
                }
                let weights_path = staged_canonical.join(&member.filename);
                let meta = fs::symlink_metadata(&weights_path)
                    .map_err(|_| "staged_weights_missing".to_owned())?;
                if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
                    return Err("staged_weights_invalid_type".to_owned());
                }
                let canonical = weights_path
                    .canonicalize()
                    .map_err(|_| "staged_weights_escape".to_owned())?;
                if canonical.parent() != Some(staged_canonical.as_path()) {
                    return Err("staged_weights_escape".to_owned());
                }
                if meta.len() == 0 || meta.len() != member.size_bytes {
                    return Err("staged_weights_size_invalid".to_owned());
                }
                external_sizes.insert(member.filename.clone(), meta.len());
            }
        }
        for member in &descriptor.members {
            let Some(wire_role) = map_graph_member_role(member.role) else {
                continue;
            };
            if !wire::is_safe_plain_filename(&member.filename) {
                return Err("staged_onnx_graph_filename_invalid".to_owned());
            }
            let graph_path = staged_canonical.join(&member.filename);
            let meta = fs::symlink_metadata(&graph_path)
                .map_err(|_| "staged_onnx_graph_missing".to_owned())?;
            if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
                return Err("staged_onnx_graph_invalid_type".to_owned());
            }
            let canonical = graph_path
                .canonicalize()
                .map_err(|_| "staged_onnx_graph_escape".to_owned())?;
            if canonical.parent() != Some(staged_canonical.as_path()) {
                return Err("staged_onnx_graph_escape".to_owned());
            }
            if meta.len() == 0
                || meta.len() > MAX_STAGED_ONNX_GRAPH_BYTES
                || meta.len() != member.size_bytes
            {
                return Err("staged_onnx_graph_size_invalid".to_owned());
            }
            let mut file = fs::File::open(&canonical)
                .map_err(|_| "staged_onnx_graph_read_failed".to_owned())?;
            let mut bytes = Vec::with_capacity(member.size_bytes as usize);
            std::io::Read::take(&mut file, MAX_STAGED_ONNX_GRAPH_BYTES.saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(|_| "staged_onnx_graph_read_failed".to_owned())?;
            if bytes.len() as u64 != member.size_bytes {
                return Err("staged_onnx_graph_size_invalid".to_owned());
            }
            if wire::sha256_hex(&bytes) != member.sha256 {
                return Err("staged_onnx_graph_digest_mismatch".to_owned());
            }
            let summary = wire::inspect_and_verify_onnx_graph(&bytes, &external_sizes)
                .map_err(|_| "staged_onnx_graph_rejected".to_owned())?;
            wire::verify_adapter_graph_metadata(
                wire_adapter,
                wire_role,
                &summary,
                descriptor.expected_vocab_size,
                descriptor.expected_subsampling_factor,
            )
            .map_err(|_| "staged_onnx_metadata_mismatch".to_owned())?;
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use sp::PackReadinessProbe;
    use tempfile::TempDir;

    fn encode_varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }

    fn encode_len_delim(field_num: u32, payload: &[u8], out: &mut Vec<u8>) {
        encode_varint(((field_num as u64) << 3) | 2, out);
        encode_varint(payload.len() as u64, out);
        out.extend_from_slice(payload);
    }

    fn encode_varint_field(field_num: u32, v: u64, out: &mut Vec<u8>) {
        encode_varint((field_num as u64) << 3, out);
        encode_varint(v, out);
    }

    fn encode_kv(key: &str, value: &str) -> Vec<u8> {
        let mut out = Vec::new();
        encode_len_delim(1, key.as_bytes(), &mut out);
        encode_len_delim(2, value.as_bytes(), &mut out);
        out
    }

    /// Build a minimal valid ONNX `ModelProto` referencing `weights_name` within `weights_len`.
    fn build_minimal_onnx(
        domain: &str,
        weights_name: &str,
        offset: u64,
        length: u64,
        vocab_size: u32,
        subsampling: u32,
    ) -> Vec<u8> {
        // TensorProto: external_data (field 13), data_location=1 (field 14)
        let mut tensor = Vec::new();
        encode_len_delim(13, &encode_kv("location", weights_name), &mut tensor);
        encode_len_delim(13, &encode_kv("offset", &offset.to_string()), &mut tensor);
        encode_len_delim(13, &encode_kv("length", &length.to_string()), &mut tensor);
        encode_varint_field(14, 1, &mut tensor);

        // GraphProto: initializer (field 5)
        let mut graph = Vec::new();
        encode_len_delim(5, &tensor, &mut graph);

        // OperatorSetIdProto: domain (field 1), version (field 2)
        let mut opset = Vec::new();
        if !domain.is_empty() {
            encode_len_delim(1, domain.as_bytes(), &mut opset);
        }
        encode_varint_field(2, 17, &mut opset);

        // ModelProto: ir_version=9 (field 1), graph (field 7), opset_import (field 8), metadata_props (field 14)
        let mut model = Vec::new();
        encode_varint_field(1, 9, &mut model);
        encode_len_delim(7, &graph, &mut model);
        encode_len_delim(8, &opset, &mut model);
        encode_len_delim(
            14,
            &encode_kv("vocab_size", &vocab_size.to_string()),
            &mut model,
        );
        encode_len_delim(
            14,
            &encode_kv("subsampling_factor", &subsampling.to_string()),
            &mut model,
        );
        model
    }

    pub(in crate::speech_routing) fn write_test_component(
        data_root: &Path,
        target: &str,
        adapters: Vec<wire::AdapterKind>,
        archive_bytes: Option<u64>,
    ) -> (SpeechComponentPin, PathBuf) {
        let worker_bytes = b"#!/bin/sh\n# mock worker binary\n".to_vec();
        let ort_bytes = b"mock-onnxruntime-library-bytes".to_vec();
        let license_bytes = b"AGPL-3.0-only\n".to_vec();
        let notice_bytes = b"Third-party notices\n".to_vec();
        let source_bytes = b"Source directions\n".to_vec();

        let worker_name = if cfg!(windows) {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        };
        let ort_name = if cfg!(windows) {
            "onnxruntime.dll"
        } else if cfg!(target_os = "macos") {
            "libonnxruntime.1.31.0.dylib"
        } else {
            "libonnxruntime.so.1.31.0"
        };

        let manifest = wire::SpeechComponentManifest {
            schema: wire::COMPONENT_MANIFEST_SCHEMA.to_owned(),
            component_id: "speech-worker-v1".to_owned(),
            target: target.to_owned(),
            helper_protocol: wire::HelperProtocol::SpeechWorkerV1,
            protocol_version: wire::PROTOCOL_VERSION,
            adapters,
            worker_version: "0.1.0".to_owned(),
            sherpa_onnx_version: "2.0.3".to_owned(),
            onnxruntime_version: "1.31.0".to_owned(),
            min_os: "test".to_owned(),
            compiler: "test".to_owned(),
            provider: "cpu".to_owned(),
            enabled_ops: "ctc".to_owned(),
            compressed_bytes: None,
            files: vec![
                wire::ComponentMember {
                    role: wire::ComponentMemberRole::WorkerExecutable,
                    path: worker_name.to_owned(),
                    bytes: worker_bytes.len() as u64,
                    sha256: wire::sha256_hex(&worker_bytes),
                    executable: true,
                },
                wire::ComponentMember {
                    role: wire::ComponentMemberRole::OnnxRuntimeLibrary,
                    path: ort_name.to_owned(),
                    bytes: ort_bytes.len() as u64,
                    sha256: wire::sha256_hex(&ort_bytes),
                    executable: cfg!(windows),
                },
                wire::ComponentMember {
                    role: wire::ComponentMemberRole::License,
                    path: "notices/LICENSE.txt".to_owned(),
                    bytes: license_bytes.len() as u64,
                    sha256: wire::sha256_hex(&license_bytes),
                    executable: false,
                },
                wire::ComponentMember {
                    role: wire::ComponentMemberRole::ThirdPartyNotices,
                    path: "notices/THIRD-PARTY-NOTICES.txt".to_owned(),
                    bytes: notice_bytes.len() as u64,
                    sha256: wire::sha256_hex(&notice_bytes),
                    executable: false,
                },
                wire::ComponentMember {
                    role: wire::ComponentMemberRole::SourceDirections,
                    path: "notices/SOURCE-DIRECTIONS.txt".to_owned(),
                    bytes: source_bytes.len() as u64,
                    sha256: wire::sha256_hex(&source_bytes),
                    executable: false,
                },
            ],
        };
        let manifest_bytes = serde_json::to_vec(&manifest).expect("serialize manifest");
        let mut pin = SpeechComponentPin::from_manifest_json(&manifest_bytes).expect("valid pin");
        if let Some(ab) = archive_bytes {
            pin = pin
                .with_archive_pin(ab, wire::sha256_hex(b"mock-archive"))
                .expect("archive pin");
        }
        let dir = pin.component_dir(data_root);
        fs::create_dir_all(dir.join("notices")).expect("create notices dir");
        fs::write(dir.join(wire::COMPONENT_MANIFEST_FILENAME), &manifest_bytes)
            .expect("write manifest");
        let worker_path = dir.join(worker_name);
        fs::write(&worker_path, &worker_bytes).expect("write worker");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&worker_path, fs::Permissions::from_mode(0o755))
                .expect("chmod worker");
        }
        fs::write(dir.join(ort_name), &ort_bytes).expect("write ort");
        fs::write(dir.join("notices/LICENSE.txt"), &license_bytes).expect("write license");
        fs::write(dir.join("notices/THIRD-PARTY-NOTICES.txt"), &notice_bytes)
            .expect("write notices");
        fs::write(dir.join("notices/SOURCE-DIRECTIONS.txt"), &source_bytes).expect("write source");
        (pin, dir)
    }

    fn build_staged_pack(
        staged_dir: &Path,
        onnx_bytes: &[u8],
        weights_bytes: &[u8],
    ) -> sp::FamilyDescriptor {
        let tokens = b"0 <blk>\n1 a\n".to_vec();
        let notice = b"IndicConformer notice\n".to_vec();
        fs::create_dir_all(staged_dir).expect("create staged dir");
        fs::write(staged_dir.join("weights.bin"), weights_bytes).expect("write weights");
        fs::write(staged_dir.join("te.onnx"), onnx_bytes).expect("write onnx");
        fs::write(staged_dir.join("tokens.txt"), &tokens).expect("write tokens");
        fs::write(staged_dir.join("NOTICE.txt"), &notice).expect("write notice");
        let toml = format!(
            r#"
schema = 1
unit = "speech-pack-indic-600m-ext2"
family_id = "indic-600m-ext2"
revision = "r1"
upstream_repo = "example/indic"
upstream_revision = "rev1"
adapter = "sherpa-nemo-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 240000
expected_vocab_size = 5633
expected_subsampling_factor = 8

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.onnx"

[[members]]
filename = "weights.bin"
role = "weights"
origin_key = "assets/speech-pack-indic-600m-ext2/r1/weights.bin"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.onnx"
role = "model_graph"
origin_key = "assets/speech-pack-indic-600m-ext2/r1/te.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/speech-pack-indic-600m-ext2/r1/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/speech-pack-indic-600m-ext2/r1/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
            weights_bytes.len(),
            wire::sha256_hex(weights_bytes),
            onnx_bytes.len(),
            wire::sha256_hex(onnx_bytes),
            tokens.len(),
            wire::sha256_hex(&tokens),
            notice.len(),
            wire::sha256_hex(&notice),
        );
        sp::FamilyDescriptor::from_toml_str(&toml).expect("valid descriptor")
    }

    #[test]
    fn ac1_production_default_admits_only_qualified_targets_and_creates_no_directories() {
        let tmp = TempDir::new().expect("tempdir");
        let data_root = tmp.path().join("data");
        let staged_dir = tmp.path().join("staged");
        let weights = vec![0u8; 1024];
        let onnx = build_minimal_onnx("", "weights.bin", 0, 512, 5633, 8);
        let desc = build_staged_pack(&staged_dir, &onnx, &weights);

        let expected_v2_adapters = vec![
            solstone_core_speech_wire::AdapterKind::SherpaNemoCtcV1,
            solstone_core_speech_wire::AdapterKind::SherpaNemoTransducerV1,
            solstone_core_speech_wire::AdapterKind::SherpaZipformerTransducerV1,
            solstone_core_speech_wire::AdapterKind::SherpaOmnilingualCtcV1,
        ];
        let v2_pins = [
            (
                "linux-x86_64",
                "613d762f6b5f9fc08146c50efd9b661db9b23f3854f7b65bf60ab95ea74094e7",
                "38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76",
                10_863_882_u64,
            ),
            (
                "linux-aarch64",
                "db23c2ed93d443016a5edbbbbb34e1d9bc18dbb85a93ecf4fd6f768bf71c548c",
                "703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf",
                9_856_919_u64,
            ),
            (
                "macos-arm64",
                "34280acb1996fd77508cbea1c5fbc78fd149a2557516ea3fd95c1a8da893fd89",
                "adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709",
                7_338_619_u64,
            ),
            (
                "windows-x86_64",
                "b0a99feb8e1b3db7f1da98f61e8f71e7b8793ba0295dada5958192ee866ebe93",
                "a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4",
                4_980_168_u64,
            ),
            (
                "windows-aarch64",
                "c3c4d76c7e21d00c7209da18599fb5fe87ac10e2eb366a4b0d89ce5293a62635",
                "b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580",
                4_938_674_u64,
            ),
        ];

        // Default-feature check: every embedded manifest pins speech-worker-v2 with all 4 adapters,
        // and the preserved on-disk v1 manifests remain parseable for rollback.
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        for (target, exp_manifest, _exp_archive, _exp_size) in v2_pins {
            let raw = qualified_component_manifest_bytes(target)
                .expect("qualified target embedded manifest");
            let parsed = SpeechComponentPin::from_manifest_json(raw)
                .expect("embedded v2 manifest must parse");
            assert_eq!(parsed.manifest_sha256(), exp_manifest, "{target}");
            assert_eq!(
                parsed.manifest().component_id,
                format!("speech-worker-v2-{target}"),
                "{target}"
            );
            assert_eq!(
                parsed.manifest().adapters,
                expected_v2_adapters,
                "{target} must declare all 4 v2 adapters"
            );

            let v1_path = repo_root.join(format!(
                "core/distribution/speech-worker/v1/{target}/component-manifest.json"
            ));
            let v1_bytes = std::fs::read(&v1_path).expect("preserved v1 manifest readable");
            let v1_parsed = SpeechComponentPin::from_manifest_json(&v1_bytes)
                .expect("preserved v1 manifest remains valid");
            assert_eq!(
                v1_parsed.manifest().component_id,
                format!("speech-worker-v1-{target}"),
                "{target} v1 component_id"
            );
        }

        let probe = NativeSpeechRuntimeProbe::production(Some(data_root.clone()));
        match host_speech_component_target() {
            Some(
                host @ ("linux-x86_64" | "linux-aarch64" | "macos-arm64" | "windows-x86_64"
                | "windows-aarch64"),
            ) => {
                let pin = SpeechComponentPin::production_default()
                    .expect("qualified host must have compiled production pin");
                assert_eq!(
                    pin.manifest().component_id,
                    format!("speech-worker-v2-{host}")
                );
                assert_eq!(pin.manifest().adapters, expected_v2_adapters);
                let handle = pin
                    .fetch_handle()
                    .expect("qualified production pin must carry minted fetch handle");
                assert_eq!(handle.unit(), "speech-worker");
                let catalog =
                    solstone_core_journal_config::speech_language::ReleaseCatalog::default();
                let ko = catalog.offer_for("ko").unwrap().family_id.unwrap();
                let vi = catalog.offer_for("vi").unwrap().family_id.unwrap();
                let downloads_cohere = host != "macos-arm64";
                assert_eq!(
                    [ko, vi],
                    if downloads_cohere {
                        [sp::KO_NANO_EXT_FAMILY_ID, sp::VI_NANO_EXT_FAMILY_ID]
                    } else {
                        [sp::COHERE_NANO_COREML_FAMILY_ID; 2]
                    }
                );
                for family in sp::SpeechPackCatalog::compiled().unwrap().families() {
                    let selected = probe.pin_for_family(&family.family_id);
                    let cohere = [sp::KO_NANO_EXT_FAMILY_ID, sp::VI_NANO_EXT_FAMILY_ID]
                        .contains(&family.family_id.as_str());
                    if runs_in_bundled_helper(family) || (cohere && !downloads_cohere) {
                        assert!(selected.is_none(), "{}", family.family_id);
                        continue;
                    }
                    let selected = selected.unwrap();
                    if cohere {
                        assert_eq!(selected.fetch_handle().unwrap().unit(), "speech-worker-ko");
                        assert_eq!(
                            selected.manifest().component_id,
                            format!("speech-worker-v3-{host}")
                        );
                    } else {
                        assert_eq!(selected.manifest_sha256(), pin.manifest_sha256());
                    }
                }
                assert!(handle.origin_key().starts_with("assets/speech-worker/"));
                assert!(
                    handle
                        .origin_key()
                        .contains(&format!("speech-worker-v2-{host}"))
                );
                assert!(matches!(
                    probe.inspect_component_status(&desc, None),
                    SpeechComponentStatus::EligibleMissing {
                        archive_bytes: Some(sz),
                        resumable_bytes: 0,
                        ..
                    } if sz == handle.size_bytes()
                ));
                let err = probe
                    .verify_staged(&desc, &staged_dir)
                    .expect_err("missing component on clean host must fail closed");
                assert_eq!(err, "speech_runtime_missing");
            }
            _ => {
                assert!(SpeechComponentPin::production_default().is_none());
                assert_eq!(
                    probe.inspect_component_status(&desc, None),
                    SpeechComponentStatus::Unpinned("speech_runtime_not_pinned")
                );
                let err = probe
                    .verify_staged(&desc, &staged_dir)
                    .expect_err("unqualified host probe must fail closed");
                assert_eq!(err, "speech_runtime_not_pinned");
            }
        }
        assert!(
            !data_root.exists(),
            "read-only production probe must never create data_root or components dir"
        );

        #[cfg(feature = "runtime-fetch-test")]
        {
            for (target, exp_manifest, exp_archive, exp_size) in v2_pins {
                let pin = SpeechComponentPin::production_for_target(target)
                    .expect("qualified target pin");
                assert_eq!(pin.manifest_sha256(), exp_manifest, "{target}");
                assert_eq!(pin.manifest().adapters, expected_v2_adapters, "{target}");
                let handle = pin.fetch_handle().expect("minted handle");
                assert_eq!(handle.sha256(), exp_archive, "{target}");
                assert_eq!(handle.size_bytes(), exp_size, "{target}");
                assert!(
                    handle.origin_key().starts_with(&format!(
                        "assets/speech-worker/{exp_archive}/speech-worker-v2-{target}"
                    )),
                    "{target}: {}",
                    handle.origin_key()
                );
            }
            for (target, manifest, archive) in [
                (
                    "linux-x86_64",
                    "5f1393136ccd04234c6871857880e2318e5d8d7b28db3da0dbe2cb28e23f94e5",
                    "6629a3550250896aee236a5bbd535ce4277af5ec3d64bd858964cb4d9a33c8c5",
                ),
                (
                    "linux-aarch64",
                    "4b34f43cef30a281e9fba2130e19be8f291a5febf812c2dca4d472978b000479",
                    "59306b1484443103722673ed7e28ff9bf7729a38530348c2d2a26bbccdbf7746",
                ),
                (
                    "windows-x86_64",
                    "a2f2b191b9f352a096f10c930b56e0cc9fef3687b6a402c062bffeb8844a1955",
                    "1cb7521b2459f38d04703c1b08d5a72f235569d8372f24fa78fee710c505ce80",
                ),
                (
                    "windows-aarch64",
                    "3f407ab7e6b94f11dc0f847dead52ac7dc302756a11513722054c8dfee497c39",
                    "b4abfdd70e322d96f4f505781a7c3e2d2912cf5d4f0794a791e9e9bb0c28cba3",
                ),
            ] {
                let pin = SpeechComponentPin::test_pin(
                    target,
                    cohere_manifest(target).unwrap(),
                    "speech-worker-ko",
                )
                .unwrap();
                assert_eq!(pin.manifest_sha256(), manifest);
                assert!(
                    pin.manifest()
                        .adapters
                        .contains(&wire::AdapterKind::SherpaCohereV1)
                );
                assert_eq!(pin.fetch_handle().unwrap().sha256(), archive);
            }
            // Apple silicon can only name that program, in order to remove it.
            assert!(
                SpeechComponentPin::test_pin(
                    "macos-arm64",
                    cohere_manifest("macos-arm64").unwrap(),
                    "speech-worker-ko",
                )
                .is_none()
            );
            let retired = SpeechComponentPin::retired_macos_cohere().unwrap();
            assert_eq!(
                retired.manifest_sha256(),
                "b610f1abdb9bf47a16d5d34668dd5318a04f88064c07ad76ed9699efe24d8278"
            );
            let row = solstone_core_assets::catalog()
                .iter()
                .find(|row| {
                    row.unit == "speech-worker-ko" && row.artifact_key == Some("macos-arm64")
                })
                .unwrap();
            assert_eq!(retired.archive_sha256(), Some(row.sha256));
            assert_eq!(retired.archive_bytes(), Some(row.size_bytes));
            for denied in ["android-aarch64", "ios-aarch64"] {
                assert!(cohere_manifest(denied).is_none());
                assert!(
                    SpeechComponentPin::production_for_target(denied).is_none(),
                    "unqualified target {denied} must remain unpinned"
                );
            }
        }
    }

    #[test]
    fn ac2_native_probe_verifies_component_disjointness_and_onnx_negative_twins() {
        let Some(target) = host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let staged_dir = tmp.path().join("staged");
        let weights = vec![7u8; 1024];
        let good_onnx = build_minimal_onnx("", "weights.bin", 0, 512, 5633, 8);
        let desc = build_staged_pack(&staged_dir, &good_onnx, &weights);

        let (pin, comp_dir) = write_test_component(
            &data_root,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            Some(10_852_023),
        );
        let probe = NativeSpeechRuntimeProbe::with_pin(data_root.clone(), pin.clone());

        // 1. Happy path verifies cleanly.
        assert!(matches!(
            probe.inspect_component_status(&desc, Some(&cache_root)),
            SpeechComponentStatus::Verified(_)
        ));
        probe
            .verify_staged(&desc, &staged_dir)
            .expect("valid component + valid staged ONNX passes");

        // 2. Missing component dir classifies as EligibleMissing (distinct from IntegrityFailed!)
        //    with distinct transfer vs unpacked disk estimates and zero directory creation.
        let empty_data = tmp.path().join("empty-data");
        let empty_probe = NativeSpeechRuntimeProbe::with_pin(empty_data.clone(), pin.clone());
        match empty_probe.inspect_component_status(&desc, Some(&cache_root)) {
            SpeechComponentStatus::EligibleMissing {
                archive_bytes,
                resumable_bytes,
                disk_required_bytes,
            } => {
                assert_eq!(archive_bytes, Some(10_852_023));
                assert_eq!(resumable_bytes, 0);
                assert!(disk_required_bytes > 10_852_023);
            }
            other => panic!("expected EligibleMissing, got {other:?}"),
        }
        assert!(!empty_data.exists());

        // 3. Whole components_root overlap with cache_root fails closed pre-download without
        //    creating cache_root.
        let overlap_cache = speech_components_root(&empty_data).join(".staging");
        assert_eq!(
            empty_probe.inspect_component_status(&desc, Some(&overlap_cache)),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_roots_overlap",
                repairable: false,
            }
        );
        assert!(!overlap_cache.exists());

        // 4. Re-formatted component-manifest.json (identical JSON, different raw SHA-256) fails.
        let manifest_path = comp_dir.join(wire::COMPONENT_MANIFEST_FILENAME);
        let orig_manifest = fs::read(&manifest_path).expect("read manifest");
        let mut pretty = orig_manifest.clone();
        pretty.push(b'\n');
        fs::write(&manifest_path, &pretty).expect("write reformatted manifest");
        assert_eq!(
            probe.inspect_component_status(&desc, Some(&cache_root)),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_manifest_mismatch",
                repairable: true,
            }
        );
        fs::write(&manifest_path, &orig_manifest).expect("restore manifest");

        // 5. Same-size 1-byte worker tamper fails closed as repairable IntegrityFailed.
        let worker_name = if cfg!(windows) {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        };
        let worker_path = comp_dir.join(worker_name);
        let orig_worker = fs::read(&worker_path).expect("read worker");
        let mut tampered = orig_worker.clone();
        tampered[0] ^= 0xff;
        fs::write(&worker_path, &tampered).expect("write tampered worker");
        assert_eq!(
            probe.inspect_component_status(&desc, Some(&cache_root)),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_component_invalid",
                repairable: true,
            }
        );
        fs::write(&worker_path, &orig_worker).expect("restore worker");

        // 6. Undeclared file inside component dir fails closed.
        let extra = comp_dir.join("undeclared.txt");
        fs::write(&extra, b"extra").expect("write extra");
        assert!(matches!(
            probe.inspect_component_status(&desc, Some(&cache_root)),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_component_invalid",
                repairable: true,
            }
        ));
        fs::remove_file(&extra).expect("remove extra");

        // 7. Missing generation_dir classifies as GenerationMissingOrInvalid, never overlap.
        let missing_gen = tmp.path().join("no-such-gen");
        assert_eq!(
            probe.verify_runtime_for_family(&desc, &missing_gen),
            Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(
                "generation_dir_missing"
            ))
        );

        // 8. Target mismatch fails closed (non-repairable).
        let wrong_target = if target == "linux-x86_64" {
            "macos-arm64"
        } else {
            "linux-x86_64"
        };
        let (wrong_pin, _) = write_test_component(
            &tmp.path().join("wrong-target"),
            wrong_target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            None,
        );
        let wrong_probe =
            NativeSpeechRuntimeProbe::with_pin(tmp.path().join("wrong-target"), wrong_pin);
        assert_eq!(
            wrong_probe.inspect_component_status(&desc, None),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_target_mismatch",
                repairable: false,
            }
        );

        // 9. Pre-ORT ONNX graph negative twins: forbidden domain, out-of-bounds offset, wrong vocab.
        let bad_domain = build_minimal_onnx("com.evil.custom", "weights.bin", 0, 512, 5633, 8);
        let bad_domain_dir = tmp.path().join("staged-bad-domain");
        let desc_bd = build_staged_pack(&bad_domain_dir, &bad_domain, &weights);
        assert_eq!(
            probe.verify_staged(&desc_bd, &bad_domain_dir).unwrap_err(),
            "staged_onnx_graph_rejected"
        );

        let oob = build_minimal_onnx("", "weights.bin", 512, 1024, 5633, 8);
        let oob_dir = tmp.path().join("staged-oob");
        let desc_oob = build_staged_pack(&oob_dir, &oob, &weights);
        assert_eq!(
            probe.verify_staged(&desc_oob, &oob_dir).unwrap_err(),
            "staged_onnx_graph_rejected"
        );

        let bad_vocab = build_minimal_onnx("", "weights.bin", 0, 512, 9999, 8);
        let bv_dir = tmp.path().join("staged-bad-vocab");
        let desc_bv = build_staged_pack(&bv_dir, &bad_vocab, &weights);
        assert_eq!(
            probe.verify_staged(&desc_bv, &bv_dir).unwrap_err(),
            "staged_onnx_metadata_mismatch"
        );
    }

    #[cfg(unix)]
    #[test]
    fn ac2_unix_fifo_and_ancestor_symlink_refusals_do_not_hang() {
        use std::os::unix::fs::symlink;

        let Some(target) = host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let real_parent = tmp.path().join("real-parent");
        fs::create_dir_all(&real_parent).expect("create real parent");
        // Symlink ABOVE data_root (simulating macOS /var -> /private/var) MUST be accepted!
        let sym_parent = tmp.path().join("sym-parent");
        symlink(&real_parent, &sym_parent).expect("symlink above data_root");
        let data_via_sym_parent = sym_parent.join("data");
        let cache_via_sym_parent = sym_parent.join("cache");
        let (pin, comp_dir) = write_test_component(
            &data_via_sym_parent,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            None,
        );
        let weights = vec![0u8; 256];
        let onnx = build_minimal_onnx("", "weights.bin", 0, 128, 5633, 8);
        let desc = build_staged_pack(&tmp.path().join("staged"), &onnx, &weights);
        let probe = NativeSpeechRuntimeProbe::with_pin(data_via_sym_parent, pin.clone());
        assert!(matches!(
            probe.inspect_component_status(&desc, Some(&cache_via_sym_parent)),
            SpeechComponentStatus::Verified(_)
        ));

        // Symlink AT data_root/components MUST be refused (non-repairable).
        let bad_data = tmp.path().join("bad-data");
        fs::create_dir_all(&bad_data).expect("create bad_data");
        let decoy = tmp.path().join("decoy-components");
        fs::create_dir_all(&decoy).expect("create decoy");
        symlink(&decoy, bad_data.join("components")).expect("symlink components");
        let bad_probe = NativeSpeechRuntimeProbe::with_pin(bad_data, pin.clone());
        assert_eq!(
            bad_probe.inspect_component_status(&desc, None),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_ancestor_symlink",
                repairable: false,
            }
        );

        // Replace component-manifest.json with a FIFO -> returns error immediately without blocking!
        let manifest_path = comp_dir.join(wire::COMPONENT_MANIFEST_FILENAME);
        fs::remove_file(&manifest_path).expect("remove manifest");
        let mode = nix::sys::stat::Mode::from_bits_truncate(0o600);
        nix::unistd::mkfifo(&manifest_path, mode).expect("mkfifo");
        assert_eq!(
            probe.inspect_component_status(&desc, None),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_manifest_mismatch",
                repairable: true,
            }
        );
    }

    fn build_minimal_onnx_with_meta(
        domain: &str,
        ext_ref: Option<(&str, u64, u64)>,
        meta: &[(&str, &str)],
    ) -> Vec<u8> {
        let mut graph = Vec::new();
        if let Some((weights_name, offset, length)) = ext_ref {
            let mut tensor = Vec::new();
            encode_len_delim(13, &encode_kv("location", weights_name), &mut tensor);
            encode_len_delim(13, &encode_kv("offset", &offset.to_string()), &mut tensor);
            encode_len_delim(13, &encode_kv("length", &length.to_string()), &mut tensor);
            encode_varint_field(14, 1, &mut tensor);
            encode_len_delim(5, &tensor, &mut graph);
        }
        let mut opset = Vec::new();
        if !domain.is_empty() {
            encode_len_delim(1, domain.as_bytes(), &mut opset);
        }
        encode_varint_field(2, 17, &mut opset);
        let mut model = Vec::new();
        encode_varint_field(1, 9, &mut model);
        encode_len_delim(7, &graph, &mut model);
        encode_len_delim(8, &opset, &mut model);
        for &(k, v) in meta {
            encode_len_delim(14, &encode_kv(k, v), &mut model);
        }
        model
    }

    fn build_staged_thai_pack(
        staged_dir: &Path,
        enc_bytes: &[u8],
        dec_bytes: &[u8],
        joi_bytes: &[u8],
        weights_bytes: &[u8],
    ) -> sp::FamilyDescriptor {
        let tokens = b"<blk> 0\n".to_vec();
        let notice = b"Pathumma notice\n".to_vec();
        fs::create_dir_all(staged_dir).expect("create staged dir");
        fs::write(staged_dir.join("encoder.int8.weights"), weights_bytes).expect("write weights");
        fs::write(staged_dir.join("encoder.int8.onnx"), enc_bytes).expect("write enc");
        fs::write(staged_dir.join("decoder.onnx"), dec_bytes).expect("write dec");
        fs::write(staged_dir.join("joiner.onnx"), joi_bytes).expect("write joi");
        fs::write(staged_dir.join("tokens.txt"), &tokens).expect("write tokens");
        fs::write(staged_dir.join("NOTICE.txt"), &notice).expect("write notice");
        let toml = format!(
            r#"
schema = 1
unit = "speech-pathumma-0.6b-ext2"
family_id = "pathumma-0.6b-ext2"
revision = "r1"
upstream_repo = "nectec/Pathumma-asr-rnnt-0.6b"
upstream_revision = "09950c860c624fbc4a8a94ac7675a85e4c0b4818"
adapter = "sherpa-nemo-transducer-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 480000
expected_vocab_size = 2048
expected_subsampling_factor = 8

[[profiles]]
profile_id = "pathumma-0.6b-ext2-r1-th"
language_tag = "th"
graph_member = "encoder.int8.onnx"
decoder_member = "decoder.onnx"
joiner_member = "joiner.onnx"

[[members]]
filename = "encoder.int8.weights"
role = "weights"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "encoder.int8.onnx"
role = "encoder_graph"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "decoder.onnx"
role = "decoder_graph"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "joiner.onnx"
role = "joiner_graph"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
            weights_bytes.len(),
            wire::sha256_hex(weights_bytes),
            enc_bytes.len(),
            wire::sha256_hex(enc_bytes),
            dec_bytes.len(),
            wire::sha256_hex(dec_bytes),
            joi_bytes.len(),
            wire::sha256_hex(joi_bytes),
            tokens.len(),
            wire::sha256_hex(&tokens),
            notice.len(),
            wire::sha256_hex(&notice),
        );
        sp::FamilyDescriptor::from_toml_str(&toml).expect("valid thai descriptor")
    }

    #[test]
    fn v1_component_rejects_transducer_before_install_and_v2_verifies_all_three_graphs() {
        let Some(target) = host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let data_v1 = tmp.path().join("data-v1");
        let data_v2 = tmp.path().join("data-v2");
        let weights = vec![0u8; 512];
        let enc = build_minimal_onnx_with_meta(
            "",
            Some(("encoder.int8.weights", 0, 512)),
            &[
                ("vocab_size", "2048"),
                ("subsampling_factor", "8"),
                ("model_type", "EncDecRNNTBPEModel"),
            ],
        );
        let dec = build_minimal_onnx_with_meta("", None, &[]);
        let joi = build_minimal_onnx_with_meta("", None, &[]);
        let staged_ok = tmp.path().join("staged-ok");
        let desc = build_staged_thai_pack(&staged_ok, &enc, &dec, &joi, &weights);

        // 1. Old v1 CTC-only helper rejects Thai transducer BEFORE any download/install.
        let (v1_pin, _) = write_test_component(
            &data_v1,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            None,
        );
        let v1_probe = NativeSpeechRuntimeProbe::with_pin(data_v1, v1_pin);
        assert_eq!(
            v1_probe.inspect_component_status(&desc, None),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_adapter_unsupported",
                repairable: false,
            }
        );
        // Same v1 helper still accepts Indic CTC pack cleanly.
        let indic_staged = tmp.path().join("staged-indic");
        let indic_onnx = build_minimal_onnx("", "weights.bin", 0, 256, 5633, 8);
        let indic_desc = build_staged_pack(&indic_staged, &indic_onnx, &weights);
        assert!(matches!(
            v1_probe.inspect_component_status(&indic_desc, None),
            SpeechComponentStatus::Verified(_)
        ));
        v1_probe
            .verify_staged(&indic_desc, &indic_staged)
            .expect("v1 probe accepts Indic CTC");

        // 2. Unified v2 helper verifies all 3 Thai graphs (encoder + empty-meta decoder + joiner).
        let (v2_pin, _) = write_test_component(
            &data_v2,
            target,
            vec![
                wire::AdapterKind::SherpaNemoCtcV1,
                wire::AdapterKind::SherpaNemoTransducerV1,
                wire::AdapterKind::SherpaZipformerTransducerV1,
            ],
            None,
        );
        let v2_probe = NativeSpeechRuntimeProbe::with_pin(data_v2, v2_pin);
        v2_probe
            .verify_staged(&desc, &staged_ok)
            .expect("v2 probe verifies valid 3-graph Thai pack");

        // 3. Contrib op domain (com.microsoft) inside decoder.onnx MUST be rejected pre-ORT.
        let bad_dec = build_minimal_onnx_with_meta("com.microsoft", None, &[]);
        let staged_bad_dec = tmp.path().join("staged-bad-dec");
        let desc_bad_dec = build_staged_thai_pack(&staged_bad_dec, &enc, &bad_dec, &joi, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_bad_dec, &staged_bad_dec),
            Err("staged_onnx_graph_rejected".to_owned())
        );

        // 4. Out-of-bounds external tensor reference in joiner.onnx MUST be rejected pre-ORT.
        let bad_joi =
            build_minimal_onnx_with_meta("", Some(("encoder.int8.weights", 0, 1024)), &[]);
        let staged_bad_joi = tmp.path().join("staged-bad-joi");
        let desc_bad_joi = build_staged_thai_pack(&staged_bad_joi, &enc, &dec, &bad_joi, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_bad_joi, &staged_bad_joi),
            Err("staged_onnx_graph_rejected".to_owned())
        );

        // 5. Missing vocab_size metadata on encoder.int8.onnx MUST be rejected pre-ORT.
        let bad_enc = build_minimal_onnx_with_meta(
            "",
            Some(("encoder.int8.weights", 0, 512)),
            &[("subsampling_factor", "8")],
        );
        let staged_bad_enc = tmp.path().join("staged-bad-enc");
        let desc_bad_enc = build_staged_thai_pack(&staged_bad_enc, &bad_enc, &dec, &joi, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_bad_enc, &staged_bad_enc),
            Err("staged_onnx_metadata_mismatch".to_owned())
        );

        // 6. Tampered graph bytes with matching length MUST be rejected via SHA-256 check.
        let mut tampered_dec = dec.clone();
        tampered_dec[0] ^= 0xFF;
        fs::write(staged_ok.join("decoder.onnx"), &tampered_dec).unwrap();
        assert_eq!(
            v2_probe.verify_staged(&desc, &staged_ok),
            Err("staged_onnx_graph_digest_mismatch".to_owned())
        );
        fs::write(staged_ok.join("decoder.onnx"), &dec).unwrap();

        // 7. Truncated or missing staged weights MUST be rejected before ORT inspection.
        fs::write(staged_ok.join("encoder.int8.weights"), &weights[..16]).unwrap();
        assert_eq!(
            v2_probe.verify_staged(&desc, &staged_ok),
            Err("staged_weights_size_invalid".to_owned())
        );
        fs::write(staged_ok.join("encoder.int8.weights"), &weights).unwrap();
    }

    pub(crate) fn build_omnilingual_onnx(
        domain: &str,
        ext_ref: Option<(&str, u64, u64)>,
        output_dims: &[Option<u64>],
        meta: &[(&str, &str)],
    ) -> Vec<u8> {
        let mut graph = Vec::new();
        if let Some((weights_name, offset, length)) = ext_ref {
            let mut tensor = Vec::new();
            encode_len_delim(13, &encode_kv("location", weights_name), &mut tensor);
            encode_len_delim(13, &encode_kv("offset", &offset.to_string()), &mut tensor);
            encode_len_delim(13, &encode_kv("length", &length.to_string()), &mut tensor);
            encode_varint_field(14, 1, &mut tensor);
            encode_len_delim(5, &tensor, &mut graph);
        }
        let mut shape = Vec::new();
        for dim in output_dims {
            let mut d = Vec::new();
            match dim {
                Some(v) => encode_varint_field(1, *v, &mut d),
                None => encode_len_delim(2, b"frames", &mut d),
            }
            encode_len_delim(1, &d, &mut shape);
        }
        let mut tensor_type = Vec::new();
        encode_varint_field(1, 1, &mut tensor_type);
        encode_len_delim(2, &shape, &mut tensor_type);
        let mut type_proto = Vec::new();
        encode_len_delim(1, &tensor_type, &mut type_proto);
        let mut value_info = Vec::new();
        encode_len_delim(1, b"logits", &mut value_info);
        encode_len_delim(2, &type_proto, &mut value_info);
        encode_len_delim(12, &value_info, &mut graph);

        let mut opset = Vec::new();
        if !domain.is_empty() {
            encode_len_delim(1, domain.as_bytes(), &mut opset);
        }
        encode_varint_field(2, 17, &mut opset);
        let mut model = Vec::new();
        encode_varint_field(1, 8, &mut model);
        encode_len_delim(7, &graph, &mut model);
        encode_len_delim(8, &opset, &mut model);
        for &(k, v) in meta {
            encode_len_delim(14, &encode_kv(k, v), &mut model);
        }
        model
    }

    fn build_staged_burmese_pack(
        staged_dir: &Path,
        graph_bytes: &[u8],
        weights_bytes: &[u8],
    ) -> sp::FamilyDescriptor {
        let tokens = b"<s> 0\n".to_vec();
        let notice = b"Nara SAR Apache-2.0 notice\n".to_vec();
        fs::create_dir_all(staged_dir).expect("create staged dir");
        fs::write(staged_dir.join("acoustic.int8.weights"), weights_bytes).expect("write weights");
        fs::write(staged_dir.join("acoustic.int8.onnx"), graph_bytes).expect("write graph");
        fs::write(staged_dir.join("tokens.txt"), &tokens).expect("write tokens");
        fs::write(staged_dir.join("NOTICE.txt"), &notice).expect("write notice");
        let toml = format!(
            r#"
schema = 1
unit = "speech-nara-sar-ext2"
family_id = "nara-sar-ext2"
revision = "r1"
upstream_repo = "https://huggingface.co/YeeNyunn/nara-sar"
upstream_revision = "d3c838894d9be4f4e8195a7abccaf00ebeb407ef"
adapter = "sherpa-omnilingual-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 160000
expected_vocab_size = 9865

[[profiles]]
profile_id = "nara-sar-ext2-r1-my"
language_tag = "my"
graph_member = "acoustic.int8.onnx"

[[members]]
filename = "acoustic.int8.weights"
role = "weights"
origin_key = "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "acoustic.int8.onnx"
role = "model_graph"
origin_key = "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/speech-nara-sar-ext2/r1/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/speech-nara-sar-ext2/r1/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
            weights_bytes.len(),
            wire::sha256_hex(weights_bytes),
            graph_bytes.len(),
            wire::sha256_hex(graph_bytes),
            tokens.len(),
            wire::sha256_hex(&tokens),
            notice.len(),
            wire::sha256_hex(&notice),
        );
        sp::FamilyDescriptor::from_toml_str(&toml).expect("valid burmese descriptor")
    }

    #[test]
    fn v1_component_rejects_omnilingual_ctc_and_v2_verifies_rank3_primary_output() {
        let Some(target) = host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let data_v1 = tmp.path().join("data-v1-my");
        let data_v2 = tmp.path().join("data-v2-my");
        let weights = vec![0u8; 512];
        let good_graph = build_omnilingual_onnx(
            "",
            Some(("acoustic.int8.weights", 0, 512)),
            &[Some(1), None, Some(9865)],
            &[("onnx.infer", "onnxruntime.quant")],
        );
        let staged_ok = tmp.path().join("staged-my-ok");
        let desc = build_staged_burmese_pack(&staged_ok, &good_graph, &weights);

        // 1. Old v1 CTC-only pin rejects omnilingual CTC as non-repairable unsupported adapter.
        let (v1_pin, _) = write_test_component(
            &data_v1,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            None,
        );
        let v1_probe = NativeSpeechRuntimeProbe::with_pin(data_v1, v1_pin);
        assert_eq!(
            v1_probe.inspect_component_status(&desc, None),
            SpeechComponentStatus::IntegrityFailed {
                code: "speech_runtime_adapter_unsupported",
                repairable: false,
            }
        );

        // 2. Unified v2 4-adapter pin verifies valid rank-3 [1, frames, 9865] graph cleanly.
        let (v2_pin, _) = write_test_component(
            &data_v2,
            target,
            vec![
                wire::AdapterKind::SherpaNemoCtcV1,
                wire::AdapterKind::SherpaNemoTransducerV1,
                wire::AdapterKind::SherpaZipformerTransducerV1,
                wire::AdapterKind::SherpaOmnilingualCtcV1,
            ],
            None,
        );
        let v2_probe = NativeSpeechRuntimeProbe::with_pin(data_v2, v2_pin);
        v2_probe
            .verify_staged(&desc, &staged_ok)
            .expect("v2 probe verifies valid rank-3 omnilingual CTC pack");

        // 3. Rank-2 [1, 9865] graph fails closed pre-ORT.
        let rank2_graph = build_omnilingual_onnx(
            "",
            Some(("acoustic.int8.weights", 0, 512)),
            &[Some(1), Some(9865)],
            &[],
        );
        let staged_rank2 = tmp.path().join("staged-my-rank2");
        let desc_rank2 = build_staged_burmese_pack(&staged_rank2, &rank2_graph, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_rank2, &staged_rank2),
            Err("staged_onnx_metadata_mismatch".to_owned())
        );

        // 4. Wrong static vocab [1, frames, 10288] fails closed pre-ORT.
        let wrong_vocab_graph = build_omnilingual_onnx(
            "",
            Some(("acoustic.int8.weights", 0, 512)),
            &[Some(1), None, Some(10288)],
            &[],
        );
        let staged_wv = tmp.path().join("staged-my-wrong-vocab");
        let desc_wv = build_staged_burmese_pack(&staged_wv, &wrong_vocab_graph, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_wv, &staged_wv),
            Err("staged_onnx_metadata_mismatch".to_owned())
        );

        // 5. Contrib domain fails closed pre-ORT.
        let bad_domain = build_omnilingual_onnx(
            "com.microsoft",
            Some(("acoustic.int8.weights", 0, 512)),
            &[Some(1), None, Some(9865)],
            &[],
        );
        let staged_bd = tmp.path().join("staged-my-bad-domain");
        let desc_bd = build_staged_burmese_pack(&staged_bd, &bad_domain, &weights);
        assert_eq!(
            v2_probe.verify_staged(&desc_bd, &staged_bd),
            Err("staged_onnx_graph_rejected".to_owned())
        );
    }

    #[test]
    fn verify_generation_helper_reuses_verified_component_and_preserves_standalone_checks() {
        let Some(target) = host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let staged_dir = tmp.path().join("staged");
        let weights = vec![9u8; 512];
        let onnx = build_minimal_onnx("", "weights.bin", 0, 256, 5633, 8);
        let desc = build_staged_pack(&staged_dir, &onnx, &weights);

        let (pin, comp_dir) = write_test_component(
            &data_root,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            Some(4_096),
        );
        let probe = NativeSpeechRuntimeProbe::with_pin(data_root, pin);

        let before = probe.installed_verification_count();
        let SpeechComponentStatus::Verified(verified) =
            probe.inspect_component_status(&desc, Some(&cache_root))
        else {
            panic!("expected Verified");
        };
        assert_eq!(probe.installed_verification_count() - before, 1);

        // Reusing Verified performs 0 extra helper hashes while preserving generation & disjoint checks.
        let missing_gen = tmp.path().join("missing-gen");
        NativeSpeechRuntimeProbe::verify_generation_beside(Some(&verified.root), &staged_dir)
            .expect("valid disjoint generation dir");
        assert_eq!(
            NativeSpeechRuntimeProbe::verify_generation_beside(Some(&verified.root), &missing_gen),
            Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(
                "generation_dir_missing"
            ))
        );
        assert_eq!(
            NativeSpeechRuntimeProbe::verify_generation_beside(Some(&verified.root), &comp_dir),
            Err(SpeechRuntimeVerifyError::RuntimeInvalid(
                "speech_runtime_roots_overlap"
            ))
        );
        assert_eq!(probe.installed_verification_count() - before, 1);

        // Standalone verify_runtime_for_family still verifies helper independently (+1 each).
        assert!(probe.verify_runtime_for_family(&desc, &staged_dir).is_ok());
        assert_eq!(
            probe.verify_runtime_for_family(&desc, &missing_gen),
            Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(
                "generation_dir_missing"
            ))
        );
        assert_eq!(
            probe.verify_runtime_for_family(&desc, &comp_dir),
            Err(SpeechRuntimeVerifyError::RuntimeInvalid(
                "speech_runtime_roots_overlap"
            ))
        );
        assert_eq!(probe.installed_verification_count() - before, 4);

        fs::remove_dir_all(&comp_dir).expect("remove comp dir");
        assert_eq!(
            probe.verify_runtime_for_family(&desc, &staged_dir),
            Err(SpeechRuntimeVerifyError::RuntimeInvalid(
                "speech_runtime_missing"
            ))
        );
    }
}
