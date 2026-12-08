// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Optional signed native speech-worker component manifest schema and on-disk
//! sealed-component verifier.
//!
//! Executable components live in an executable install authority strictly
//! separate from writable model data caches. Every launch verifies member
//! hashes, non-symlink/non-reparse plain regular file types, absence of
//! unexpected files or subdirectories, and strict root disjointness before
//! spawning the worker.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::frame::PROTOCOL_VERSION;
use crate::protocol::{
    AdapterKind, HelperProtocol, ValidationError, is_safe_plain_filename, is_valid_sha256_hex,
};

pub const COMPONENT_MANIFEST_SCHEMA: &str = "solstone.speech-component.v1";
pub const COMPONENT_MANIFEST_FILENAME: &str = "component-manifest.json";
pub const MAX_COMPONENT_MANIFEST_BYTES: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentMemberRole {
    WorkerExecutable,
    OnnxRuntimeLibrary,
    OnnxRuntimeProviderShared,
    CrtRuntimeLibrary,
    ThirdPartyNotices,
    License,
    SourceDirections,
}

impl ComponentMemberRole {
    #[must_use]
    pub const fn is_runtime_member(self) -> bool {
        matches!(
            self,
            Self::WorkerExecutable
                | Self::OnnxRuntimeLibrary
                | Self::OnnxRuntimeProviderShared
                | Self::CrtRuntimeLibrary
        )
    }

    #[must_use]
    pub const fn is_notice_member(self) -> bool {
        matches!(
            self,
            Self::License | Self::ThirdPartyNotices | Self::SourceDirections
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentMember {
    pub role: ComponentMemberRole,
    /// Relative path inside the component root (plain filename or `notices/<name>`).
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub executable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechComponentManifest {
    pub schema: String,
    pub component_id: String,
    pub target: String,
    pub helper_protocol: HelperProtocol,
    pub protocol_version: u16,
    pub adapters: Vec<AdapterKind>,
    pub worker_version: String,
    pub sherpa_onnx_version: String,
    pub onnxruntime_version: String,
    pub min_os: String,
    pub compiler: String,
    pub provider: String,
    pub enabled_ops: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compressed_bytes: Option<u64>,
    pub files: Vec<ComponentMember>,
}

impl SpeechComponentManifest {
    /// Sum of uncompressed executable and runtime-library member bytes
    /// (worker executable, ORT library, optional shared provider library, and
    /// Windows app-local MSVC CRT redistributables).
    #[must_use]
    pub fn uncompressed_runtime_bytes(&self) -> u64 {
        self.files
            .iter()
            .filter(|m| m.role.is_runtime_member())
            .fold(0u64, |acc, m| acc.saturating_add(m.bytes))
    }

    /// Sum of uncompressed license, third-party notice, and source-directions bytes.
    #[must_use]
    pub fn notices_bytes(&self) -> u64 {
        self.files
            .iter()
            .filter(|m| m.role.is_notice_member())
            .fold(0u64, |acc, m| acc.saturating_add(m.bytes))
    }

    /// Compressed archive download size in bytes when pinned for this target.
    #[must_use]
    pub const fn compressed_download_bytes(&self) -> Option<u64> {
        self.compressed_bytes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentVerifyError {
    pub message: String,
}

impl ComponentVerifyError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ComponentVerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ComponentVerifyError {}

impl From<ValidationError> for ComponentVerifyError {
    fn from(value: ValidationError) -> Self {
        Self::new(value.message)
    }
}

/// Verified on-disk executable speech component ready for isolated launch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedComponent {
    pub root: PathBuf,
    pub worker_executable: PathBuf,
    pub ort_library: PathBuf,
    pub worker_sha256: String,
    pub ort_sha256: String,
    pub manifest: SpeechComponentManifest,
}

pub fn validate_component_manifest(
    manifest: &SpeechComponentManifest,
) -> Result<(), ValidationError> {
    if manifest.schema != COMPONENT_MANIFEST_SCHEMA {
        return Err(ValidationError::new(
            "unsupported component manifest schema",
        ));
    }
    if manifest.component_id.is_empty()
        || manifest.target.is_empty()
        || manifest.min_os.is_empty()
        || manifest.worker_version.is_empty()
        || manifest.sherpa_onnx_version.is_empty()
        || manifest.onnxruntime_version.is_empty()
        || manifest.compiler.is_empty()
        || manifest.enabled_ops.is_empty()
    {
        return Err(ValidationError::new(
            "component manifest has empty required metadata field",
        ));
    }
    if manifest.helper_protocol != HelperProtocol::SpeechWorkerV1
        || manifest.protocol_version != PROTOCOL_VERSION
    {
        return Err(ValidationError::new(
            "unsupported component helper_protocol or protocol_version",
        ));
    }
    if manifest.provider != "cpu" {
        return Err(ValidationError::new("component provider must be cpu"));
    }
    if manifest.adapters.is_empty() {
        return Err(ValidationError::new(
            "component must declare at least one adapter",
        ));
    }
    if let Some(cb) = manifest.compressed_bytes
        && cb == 0
    {
        return Err(ValidationError::new(
            "compressed_bytes must be positive when present",
        ));
    }

    let mut seen_lower = BTreeSet::new();
    let mut worker_count = 0usize;
    let mut ort_count = 0usize;
    let mut license_count = 0usize;
    let mut notices_count = 0usize;
    let mut source_directions_count = 0usize;

    for member in &manifest.files {
        let parts: Vec<&str> = member.path.split('/').collect();
        let valid_path = match parts.as_slice() {
            [file] => {
                is_safe_plain_filename(file)
                    && !file.eq_ignore_ascii_case(COMPONENT_MANIFEST_FILENAME)
            }
            ["notices", file] => is_safe_plain_filename(file),
            _ => false,
        };
        if !valid_path {
            return Err(ValidationError::new("unsafe component member path"));
        }
        if member.bytes == 0 || !is_valid_sha256_hex(&member.sha256) {
            return Err(ValidationError::new(
                "invalid size or sha256 for component member",
            ));
        }
        if !seen_lower.insert(member.path.to_ascii_lowercase()) {
            return Err(ValidationError::new(
                "duplicate or case-colliding component member",
            ));
        }
        match member.role {
            ComponentMemberRole::WorkerExecutable => {
                if !member.executable {
                    return Err(ValidationError::new(
                        "worker_executable member must have executable == true",
                    ));
                }
                worker_count += 1;
            }
            ComponentMemberRole::OnnxRuntimeLibrary => ort_count += 1,
            ComponentMemberRole::OnnxRuntimeProviderShared
            | ComponentMemberRole::CrtRuntimeLibrary => {}
            ComponentMemberRole::License => {
                if member.executable {
                    return Err(ValidationError::new(
                        "license member must have executable == false",
                    ));
                }
                license_count += 1;
            }
            ComponentMemberRole::ThirdPartyNotices => {
                if member.executable {
                    return Err(ValidationError::new(
                        "third_party_notices member must have executable == false",
                    ));
                }
                notices_count += 1;
            }
            ComponentMemberRole::SourceDirections => {
                if member.executable {
                    return Err(ValidationError::new(
                        "source_directions member must have executable == false",
                    ));
                }
                source_directions_count += 1;
            }
        }
    }
    if worker_count != 1 || ort_count != 1 {
        return Err(ValidationError::new(
            "component manifest must declare exactly 1 worker_executable and 1 onnx_runtime_library",
        ));
    }
    if license_count == 0 || notices_count == 0 || source_directions_count == 0 {
        return Err(ValidationError::new(
            "component manifest must declare license, third_party_notices, and source_directions",
        ));
    }
    Ok(())
}

pub(crate) fn is_reparse_or_symlink(meta: &fs::Metadata) -> bool {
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

fn hash_regular_file(path: &Path) -> Result<(u64, String), ComponentVerifyError> {
    let meta = fs::symlink_metadata(path)
        .map_err(|_| ComponentVerifyError::new("component file unreadable"))?;
    if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
        return Err(ComponentVerifyError::new(
            "component entry is not a plain regular file",
        ));
    }
    let mut file =
        File::open(path).map_err(|_| ComponentVerifyError::new("failed to open component file"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|_| ComponentVerifyError::new("failed reading component file"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok((total, hex))
}

/// Verify an installed sealed component directory against its pinned manifest.
pub fn verify_installed_component(
    component_dir: &Path,
    expected_manifest: &SpeechComponentManifest,
) -> Result<VerifiedComponent, ComponentVerifyError> {
    validate_component_manifest(expected_manifest)?;

    let root_meta = fs::symlink_metadata(component_dir)
        .map_err(|_| ComponentVerifyError::new("component directory missing"))?;
    if !root_meta.file_type().is_dir() || is_reparse_or_symlink(&root_meta) {
        return Err(ComponentVerifyError::new(
            "component root must be a plain non-symlink directory",
        ));
    }
    let canonical_root = component_dir
        .canonicalize()
        .map_err(|_| ComponentVerifyError::new("component root canonicalize failed"))?;

    // Verify component-manifest.json is a plain bounded regular file before opening (FIFO-safe).
    let manifest_path = canonical_root.join(COMPONENT_MANIFEST_FILENAME);
    let manifest_meta = fs::symlink_metadata(&manifest_path)
        .map_err(|_| ComponentVerifyError::new("component-manifest.json missing"))?;
    if !manifest_meta.file_type().is_file() || is_reparse_or_symlink(&manifest_meta) {
        return Err(ComponentVerifyError::new(
            "component-manifest.json must be a plain regular file",
        ));
    }
    if manifest_meta.len() == 0 || manifest_meta.len() > MAX_COMPONENT_MANIFEST_BYTES {
        return Err(ComponentVerifyError::new(
            "component-manifest.json exceeds size cap",
        ));
    }
    let manifest_bytes = fs::read(&manifest_path)
        .map_err(|_| ComponentVerifyError::new("failed reading component-manifest.json"))?;
    let on_disk_manifest: SpeechComponentManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| ComponentVerifyError::new("component-manifest.json failed parsing"))?;
    if &on_disk_manifest != expected_manifest {
        return Err(ComponentVerifyError::new(
            "on-disk component-manifest.json does not match expected pinned manifest",
        ));
    }

    let expected_map: BTreeMap<&str, &ComponentMember> = expected_manifest
        .files
        .iter()
        .map(|m| (m.path.as_str(), m))
        .collect();
    let expects_notices_dir = expected_manifest
        .files
        .iter()
        .any(|m| m.path.starts_with("notices/"));

    // Walk component root and refuse any undeclared files, symlinks, reparse points, or subdirs.
    let mut seen_rel = BTreeSet::new();
    for entry in fs::read_dir(&canonical_root)
        .map_err(|_| ComponentVerifyError::new("failed listing component directory"))?
    {
        let entry =
            entry.map_err(|_| ComponentVerifyError::new("failed reading directory entry"))?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| ComponentVerifyError::new("non-UTF-8 entry in component directory"))?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|_| ComponentVerifyError::new("failed stat on component entry"))?;
        if is_reparse_or_symlink(&meta) {
            return Err(ComponentVerifyError::new(
                "symlink or reparse point forbidden in component directory",
            ));
        }
        if name == COMPONENT_MANIFEST_FILENAME {
            if !meta.file_type().is_file() {
                return Err(ComponentVerifyError::new(
                    "component-manifest.json must be a plain regular file",
                ));
            }
            continue;
        }
        if name == "notices" && meta.file_type().is_dir() {
            if !expects_notices_dir {
                return Err(ComponentVerifyError::new(
                    "unexpected notices directory in component root",
                ));
            }
            for sub in fs::read_dir(&path)
                .map_err(|_| ComponentVerifyError::new("failed listing notices directory"))?
            {
                let sub =
                    sub.map_err(|_| ComponentVerifyError::new("failed reading notices entry"))?;
                let sub_name = sub
                    .file_name()
                    .into_string()
                    .map_err(|_| ComponentVerifyError::new("non-UTF-8 entry in notices"))?;
                let sub_path = sub.path();
                let sub_meta = fs::symlink_metadata(&sub_path)
                    .map_err(|_| ComponentVerifyError::new("failed stat on notices entry"))?;
                if !sub_meta.file_type().is_file() || is_reparse_or_symlink(&sub_meta) {
                    return Err(ComponentVerifyError::new(
                        "notices entry must be a plain regular file",
                    ));
                }
                let rel = format!("notices/{sub_name}");
                if !expected_map.contains_key(rel.as_str()) {
                    return Err(ComponentVerifyError::new(
                        "unexpected file in component notices directory",
                    ));
                }
                seen_rel.insert(rel);
            }
            continue;
        }
        if !meta.file_type().is_file() {
            return Err(ComponentVerifyError::new(
                "unexpected subdirectory or non-file in component root",
            ));
        }
        if !expected_map.contains_key(name.as_str()) {
            return Err(ComponentVerifyError::new(
                "unexpected undeclared file in component root",
            ));
        }
        seen_rel.insert(name);
    }

    if seen_rel.len() != expected_manifest.files.len() {
        return Err(ComponentVerifyError::new(
            "component directory is missing one or more declared members",
        ));
    }

    let mut worker_executable: Option<PathBuf> = None;
    let mut ort_library: Option<PathBuf> = None;
    let mut worker_sha256: Option<String> = None;
    let mut ort_sha256: Option<String> = None;

    for member in &expected_manifest.files {
        let member_path = canonical_root.join(&member.path);
        let meta = fs::symlink_metadata(&member_path)
            .map_err(|_| ComponentVerifyError::new("declared component member missing"))?;
        if !meta.file_type().is_file() || is_reparse_or_symlink(&meta) {
            return Err(ComponentVerifyError::new(
                "declared component member must be a plain regular file",
            ));
        }
        #[cfg(unix)]
        if member.executable {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o111 == 0 {
                return Err(ComponentVerifyError::new(
                    "executable component member lacks execute permission bit",
                ));
            }
        }
        let canonical = member_path
            .canonicalize()
            .map_err(|_| ComponentVerifyError::new("component member canonicalize failed"))?;
        if !canonical.starts_with(&canonical_root) {
            return Err(ComponentVerifyError::new(
                "component member escapes component root",
            ));
        }
        let (actual_bytes, actual_sha) = hash_regular_file(&canonical)?;
        if actual_bytes != member.bytes || actual_sha != member.sha256 {
            return Err(ComponentVerifyError::new(
                "component member size or sha256 mismatch",
            ));
        }
        match member.role {
            ComponentMemberRole::WorkerExecutable => {
                worker_executable = Some(canonical);
                worker_sha256 = Some(actual_sha);
            }
            ComponentMemberRole::OnnxRuntimeLibrary => {
                ort_library = Some(canonical);
                ort_sha256 = Some(actual_sha);
            }
            _ => {}
        }
    }

    Ok(VerifiedComponent {
        root: canonical_root,
        worker_executable: worker_executable
            .ok_or_else(|| ComponentVerifyError::new("missing worker_executable"))?,
        ort_library: ort_library
            .ok_or_else(|| ComponentVerifyError::new("missing onnx_runtime_library"))?,
        worker_sha256: worker_sha256
            .ok_or_else(|| ComponentVerifyError::new("missing worker sha256"))?,
        ort_sha256: ort_sha256.ok_or_else(|| ComponentVerifyError::new("missing ort sha256"))?,
        manifest: on_disk_manifest,
    })
}

/// Enforce strict separation between executable component install authority and
/// writable model data caches. Rejects symlinks, Windows reparse points, and
/// identical, parent, or child overlap after canonicalization.
pub fn verify_disjoint_roots(
    component_root: &Path,
    generation_dir: &Path,
) -> Result<(), ComponentVerifyError> {
    let comp_meta = fs::symlink_metadata(component_root)
        .map_err(|_| ComponentVerifyError::new("component root missing"))?;
    if !comp_meta.file_type().is_dir() || is_reparse_or_symlink(&comp_meta) {
        return Err(ComponentVerifyError::new(
            "component root must be a plain non-symlink directory",
        ));
    }
    let gen_meta = fs::symlink_metadata(generation_dir)
        .map_err(|_| ComponentVerifyError::new("generation_dir missing"))?;
    if !gen_meta.file_type().is_dir() || is_reparse_or_symlink(&gen_meta) {
        return Err(ComponentVerifyError::new(
            "generation_dir must be a plain non-symlink directory",
        ));
    }
    let comp_canon = component_root
        .canonicalize()
        .map_err(|_| ComponentVerifyError::new("component root canonicalize failed"))?;
    let gen_canon = generation_dir
        .canonicalize()
        .map_err(|_| ComponentVerifyError::new("generation_dir canonicalize failed"))?;
    if comp_canon == gen_canon
        || gen_canon.starts_with(&comp_canon)
        || comp_canon.starts_with(&gen_canon)
    {
        return Err(ComponentVerifyError::new(
            "generation_dir must be strictly disjoint from executable component root",
        ));
    }
    Ok(())
}
